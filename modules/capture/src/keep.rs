//! A stopped track kept as FLAC (`contracts/session-audio/v3`, *Once stopped, a track kept as FLAC*):
//! written by libFLAC, its verify on, as `<track>.flac.part`; read back from the disk by Symphonia
//! and compared with the WAV sample by sample (ADR-0016); renamed `<track>.flac` once equal; and only
//! then the WAV removed. Killed at any step, each track is a whole WAV, a whole FLAC, or both. What a
//! recording left as WAV is taken up later the same way (`contracts/recording/v1`, *Keeping later*);
//! one program at a time works on a session, `Alone`.

use std::{
    ffi::CString,
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use libflac_sys::*;
use symphonia::{
    core::{
        codecs::audio::{AudioDecoder, AudioDecoderOptions},
        formats::{FormatOptions, FormatReader, TrackType},
        io::MediaSourceStream,
    },
    default::{codecs::FlacDecoder, formats::FlacReader},
};

use crate::v2;

/// Where a track is, told before each step it takes: whoever is told may stop it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// A block of frames is about to be written to the `.flac.part`; told for each.
    Writing,
    /// The `.flac.part`, or the FLAC found beside its WAV, is on the disk, and a block of it is about to be
    /// read back; told for each.
    Checking,
    /// `<track>.flac` is in place, the WAV still beside it.
    Renamed,
    /// The WAV is removed: the track is its FLAC alone.
    Removed,
}

/// What a track is kept as, once `keep` is done with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    Flac,
    /// Its WAV alone, and why: no FLAC could be written whole, or read back equal.
    Wav(String),
    /// A FLAC, and its WAV left beside it, and why: the system refused to remove it, or the FLAC found
    /// there is not its WAV and no other could be made.
    Both(String),
    /// Stopped before its WAV was removed: that WAV, the `.flac.part` removed — or already its FLAC beside it.
    Stopped,
    /// Not begun: another program is compressing the session, and its tracks are left to it.
    Left,
}

/// Frames handed to the encoder at a time: never a whole track in memory.
const BLOCK: u64 = 4_096;

/// The sessions of `sessions` that `keep` may take up, in the order of their names: `session-audio/v3`,
/// and stopped. One of an earlier version, still recording, ended by a crash or unread is not among them.
pub fn stopped(sessions: &Path) -> io::Result<Vec<PathBuf>> {
    let mut folders: Vec<PathBuf> = fs::read_dir(sessions)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|folder| {
            let read = fs::read(folder.join("session.json")).ok();
            let session = read.and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
            session.is_some_and(|session| session["contract"] == v2::V3 && session["stopped"].is_string())
        })
        .collect();
    folders.sort();
    Ok(folders)
}

/// A session held for this program alone while it compresses, by `capture.lock` in its folder, which goes
/// with it: two that shared a `.flac.part` could each remove what the other had just read back equal.
/// Never a lock on a file of the session: on Windows, its readers would be refused.
struct Alone {
    #[cfg_attr(windows, allow(dead_code))]
    path: PathBuf,
    _held: File,
}

impl Alone {
    /// None when another program holds the session.
    #[cfg(not(windows))]
    fn on(folder: &Path) -> io::Result<Option<Alone>> {
        let path = folder.join("capture.lock");
        let held = OpenOptions::new().write(true).create(true).truncate(false).open(&path)?;
        Self::locked(held, path)
    }

    #[cfg(not(windows))]
    fn locked(held: File, path: PathBuf) -> io::Result<Option<Alone>> {
        use std::os::unix::fs::MetadataExt;
        match held.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return Ok(None),
            Err(fs::TryLockError::Error(error)) => return Err(error),
        }
        // Removed by the one who held it between the open and the lock: this one holds a name no longer
        // there, and a third may hold the new one.
        let ours = held.metadata()?;
        match fs::metadata(&path) {
            Ok(there) if (there.dev(), there.ino()) == (ours.dev(), ours.ino()) => Ok(Some(Alone { path, _held: held })),
            _ => Ok(None),
        }
    }

    /// The same: opened for this program alone, and removed by the system when it closes, killed too.
    #[cfg(windows)]
    fn on(folder: &Path) -> io::Result<Option<Alone>> {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x0400_0000;
        const ERROR_SHARING_VIOLATION: i32 = 32;
        let path = folder.join("capture.lock");
        let opened = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
            .open(&path);
        match opened {
            Ok(held) => Ok(Some(Alone { path, _held: held })),
            Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

#[cfg(not(windows))]
impl Drop for Alone {
    /// Removed while still held: whoever opened it before sees, above, that its name is gone.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Keeps each of `tracks` that has a WAV in `folder` as FLAC, in that order. `go_on` is told each
/// step; false stops there: the `.flac.part` being written is removed, the rest left as it is, and no
/// other track is begun. A FLAC already beside its WAV and equal to it is kept, not written again. Each
/// track begun is returned with what it is kept as; all are `Left` when another program is at work there.
pub fn keep(folder: &Path, tracks: &[&str], mut go_on: impl FnMut(&str, Step) -> bool) -> Vec<(String, Kept)> {
    let mut kept = Vec::new();
    let left: Vec<&str> = tracks
        .iter()
        .copied()
        .filter(|track| folder.join(format!("{track}.wav")).exists())
        .collect();
    if left.is_empty() {
        return kept;
    }
    let all = |outcome: &dyn Fn(&str) -> Kept| left.iter().map(|track| (track.to_string(), outcome(track))).collect();
    let _alone = match Alone::on(folder) {
        Ok(Some(alone)) => alone,
        Ok(None) => return all(&|_| Kept::Left),
        Err(error) => return all(&|track| not_made(folder, track, format!("not held alone: {}", said(&error)))),
    };
    for track in left {
        let wav = folder.join(format!("{track}.wav"));
        if !wav.exists() {
            continue;
        }
        let (part, flac) = (folder.join(format!("{track}.flac.part")), folder.join(format!("{track}.flac")));
        let mut go_on = |step| go_on(track, step);
        // Killed between the rename and the removal, a track has its FLAC already: read back equal, it is
        // the one. Any other is made again from the WAV, which is the track while it is there.
        let there = match flac.exists().then(|| checked(&wav, &flac, &mut go_on)) {
            Some(Ok(false)) => {
                kept.push((track.to_string(), Kept::Stopped));
                break;
            }
            found => matches!(found, Some(Ok(true))),
        };
        let outcome = if there {
            let _ = fs::remove_file(&part);
            Ok(())
        } else {
            let refused = |why| not_made(folder, track, why);
            match written(&wav, &part, &mut go_on).and_then(|go| Ok(go && checked(&wav, &part, &mut go_on)?)) {
                Ok(true) => fs::rename(&part, &flac).map_err(|error| refused(format!("not renamed: {}", said(&error)))),
                Ok(false) => Err(Kept::Stopped),
                Err(error) => Err(refused(error.to_string())),
            }
        };
        if let Err(outcome) = outcome {
            let _ = fs::remove_file(&part);
            let stopped = outcome == Kept::Stopped;
            kept.push((track.to_string(), outcome));
            if stopped {
                break;
            }
            continue;
        }
        synced(folder);
        if !go_on(Step::Renamed) {
            kept.push((track.to_string(), Kept::Stopped));
            break;
        }
        // On Windows, a WAV another program holds open may be refused: both stay, either is the track.
        if let Err(error) = fs::remove_file(&wav) {
            kept.push((track.to_string(), Kept::Both(format!("its WAV not removed: {}", said(&error)))));
            continue;
        }
        synced(folder);
        kept.push((track.to_string(), Kept::Flac));
        if !go_on(Step::Removed) {
            break;
        }
    }
    kept
}

/// A track no FLAC could be made of, as its folder holds it: a FLAC found there stays beside its WAV.
fn not_made(folder: &Path, track: &str, why: String) -> Kept {
    match folder.join(format!("{track}.flac")).exists() {
        true => Kept::Both(why),
        false => Kept::Wav(why),
    }
}

/// What the system answered, its own code beside the kind: several share the kind « uncategorized » (#2038).
fn said(error: &io::Error) -> String {
    match error.raw_os_error() {
        Some(code) => format!("{} (os error {code})", error.kind()),
        None => error.kind().to_string(),
    }
}

/// The folder's names on the disk, where the system can say so: a rename or a removal kept across a
/// power cut. A system that opens no folder as a file — Windows — is left to keep them itself.
fn synced(folder: &Path) {
    if let Ok(folder) = File::open(folder) {
        let _ = folder.sync_all();
    }
}

fn refused<T>(why: impl Into<String>) -> io::Result<T> {
    Err(io::Error::other(why.into()))
}

/// A WAV of 24 bits read as the contract tells a reader: its audio found by its chunks, its
/// lengths ignored, to the end of the file — whole frames alone.
struct Wav {
    file: BufReader<File>,
    rate: u32,
    channels: usize,
    /// Frames not read yet.
    frames: u64,
    bytes: Vec<u8>,
}

impl Wav {
    fn open(path: &Path) -> io::Result<Wav> {
        let mut file = BufReader::new(File::open(path)?);
        let mut head = [0u8; 12];
        file.read_exact(&mut head)?;
        if &head[..4] != b"RIFF" || &head[8..] != b"WAVE" {
            return refused("not a WAV");
        }
        let (mut form, mut at) = (None, 12u64);
        loop {
            let mut chunk = [0u8; 8];
            file.read_exact(&mut chunk)?;
            let size = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            at += 8;
            if &chunk[..4] == b"data" {
                break;
            }
            let mut skipped = i64::from(size);
            if &chunk[..4] == b"fmt " && size >= 16 {
                let mut fmt = [0u8; 16];
                file.read_exact(&mut fmt)?;
                skipped -= 16;
                let tag = u16::from_le_bytes([fmt[0], fmt[1]]);
                let channels = usize::from(u16::from_le_bytes([fmt[2], fmt[3]]));
                let rate = u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]);
                let bits = u16::from_le_bytes([fmt[14], fmt[15]]);
                if !matches!(tag, 1 | 0xFFFE) || bits != 24 || channels == 0 || rate == 0 {
                    return refused(format!("not PCM in 24 bits: {bits} bits"));
                }
                form = Some((rate, channels));
            }
            file.seek_relative(skipped)?;
            at += u64::from(size);
        }
        let Some((rate, channels)) = form else {
            return refused("no form said");
        };
        let end = file.get_mut().seek(SeekFrom::End(0))?;
        file.seek(SeekFrom::Start(at))?;
        let frames = end.saturating_sub(at) / (3 * channels as u64);
        Ok(Wav {
            file,
            rate,
            channels,
            frames,
            bytes: Vec::new(),
        })
    }

    /// The next `frames` frames, interleaved, each sample as it was written.
    fn read(&mut self, frames: u64, samples: &mut Vec<i32>) -> io::Result<()> {
        self.frames -= frames.min(self.frames);
        self.bytes.resize(frames as usize * self.channels * 3, 0);
        self.file.read_exact(&mut self.bytes)?;
        samples.clear();
        samples.extend(
            self.bytes
                .as_chunks::<3>()
                .0
                .iter()
                .map(|b| i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8),
        );
        Ok(())
    }
}

/// Writes the WAV's frames into `part` with libFLAC, its verify on, and syncs it: false when stopped.
fn written(wav: &Path, part: &Path, go_on: &mut impl FnMut(Step) -> bool) -> io::Result<bool> {
    let mut wav = Wav::open(wav)?;
    let Some(path) = part.to_str().and_then(|path| CString::new(path).ok()) else {
        return refused("a path libFLAC cannot be given");
    };
    let mut samples = Vec::new();
    // SAFETY: the encoder is made, used and deleted here, each call on it given samples that outlive it.
    let outcome = unsafe {
        let encoder = FLAC__stream_encoder_new();
        if encoder.is_null() {
            return refused("libFLAC made no encoder");
        }
        let set = FLAC__stream_encoder_set_channels(encoder, wav.channels as u32)
            & FLAC__stream_encoder_set_bits_per_sample(encoder, 24)
            & FLAC__stream_encoder_set_sample_rate(encoder, wav.rate)
            & FLAC__stream_encoder_set_compression_level(encoder, 5)
            & FLAC__stream_encoder_set_verify(encoder, 1)
            & FLAC__stream_encoder_set_total_samples_estimate(encoder, wav.frames);
        let mut outcome = if set == 0 {
            refused("libFLAC refused the track's form")
        } else if FLAC__stream_encoder_init_file(encoder, path.as_ptr(), None, std::ptr::null_mut()) != 0 {
            refused("libFLAC could not open the file")
        } else {
            Ok(true)
        };
        while matches!(outcome, Ok(true)) && wav.frames > 0 {
            if !go_on(Step::Writing) {
                outcome = Ok(false);
                break;
            }
            let frames = wav.frames.min(BLOCK);
            outcome = wav.read(frames, &mut samples).and_then(|()| {
                match FLAC__stream_encoder_process_interleaved(encoder, samples.as_ptr(), frames as u32) {
                    0 => refused(format!(
                        "libFLAC stopped writing (state {})",
                        FLAC__stream_encoder_get_state(encoder)
                    )),
                    _ => Ok(true),
                }
            });
        }
        if matches!(outcome, Ok(true)) && FLAC__stream_encoder_finish(encoder) == 0 {
            outcome = refused(format!(
                "libFLAC could not end the file (state {})",
                FLAC__stream_encoder_get_state(encoder)
            ));
        }
        FLAC__stream_encoder_delete(encoder);
        outcome
    };
    if matches!(outcome, Ok(true)) {
        OpenOptions::new().write(true).open(part)?.sync_all()?;
    }
    outcome
}

/// Reads `part` back from the disk with Symphonia and compares it with the WAV: its form, its frames
/// as STREAMINFO says them, every sample, and the MD5 libFLAC wrote of them. False when stopped.
fn checked(wav: &Path, part: &Path, go_on: &mut impl FnMut(Step) -> bool) -> io::Result<bool> {
    let mut wav = Wav::open(wav)?;
    let unread = |error: symphonia::core::errors::Error| io::Error::other(format!("not read back ({error})"));
    let source = MediaSourceStream::new(Box::new(File::open(part)?), Default::default());
    let mut reader = FlacReader::try_new(source, FormatOptions::default()).map_err(unread)?;
    let Some((said, frames)) = reader
        .default_track(TrackType::Audio)
        .and_then(|track| Some((track.codec_params.as_ref()?.audio()?.clone(), track.num_frames)))
    else {
        return refused("read back, no audio");
    };
    let channels = said.channels.as_ref().map_or(0, |channels| channels.count());
    if (said.sample_rate, channels, said.bits_per_sample, frames) != (Some(wav.rate), wav.channels, Some(24), Some(wav.frames)) {
        return refused("read back in another form or length");
    }
    let mut options = AudioDecoderOptions::default();
    options.verify = true;
    let mut decoder = FlacDecoder::try_new(&said, &options).map_err(unread)?;
    let (mut decoded, mut expected) = (Vec::<i32>::new(), Vec::new());
    while let Some(packet) = reader.next_packet().map_err(unread)? {
        if !go_on(Step::Checking) {
            return Ok(false);
        }
        decoder.decode(&packet).map_err(unread)?.copy_to_vec_interleaved(&mut decoded);
        let frames = (decoded.len() / channels) as u64;
        if frames > wav.frames {
            return refused("read back longer than its WAV");
        }
        wav.read(frames, &mut expected)?;
        // Symphonia gives 24 bits at the full scale of 32.
        if decoded.iter().zip(&expected).any(|(decoded, expected)| decoded >> 8 != *expected) {
            return refused("read back, a sample unequal");
        }
    }
    if wav.frames != 0 || decoder.finalize().verify_ok != Some(true) {
        return refused("read back shorter than its WAV, or not as libFLAC summed it");
    }
    Ok(true)
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    /// Between one program's open of `capture.lock` and its lock, a moment no test can stop from outside.
    #[test]
    fn a_lock_whose_name_went_with_the_one_who_held_it_holds_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("capture.lock");
        let first = Alone::on(folder.path()).unwrap().unwrap();
        let opened = || OpenOptions::new().write(true).open(&path).unwrap();
        let (second, third) = (opened(), opened());
        drop(first);
        // The name gone, then a fourth's: a lock taken on the old file is no hold on the session.
        assert!(Alone::locked(second, path.clone()).unwrap().is_none());
        let fourth = Alone::on(folder.path()).unwrap().unwrap();
        assert!(Alone::locked(third, path.clone()).unwrap().is_none());
        assert!(path.exists(), "the one refused removed the name of the one who holds");
        drop(fourth);
        assert!(!path.exists());
    }
}
