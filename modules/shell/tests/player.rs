//! The loopback server a meeting's page plays from (ADR-0008, ADR-0009): the meeting offered
//! last, its tracks as one sound, whole or by range, to whoever holds the run's token — nothing
//! else of the disk.

use std::{fs, io::Read, path::Path};

use kitokey_shell::{mix::Mix, player::Served};

mod kept;
use kept::kept_as_flac;

fn get(url: &str, method: &str, range: Option<&str>) -> (u16, Vec<(String, String)>, Vec<u8>) {
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
    let mut answer = match (method, range) {
        ("HEAD", _) => agent.head(url).call(),
        (_, Some(range)) => agent.get(url).header("Range", range).call(),
        (_, None) => agent.get(url).call(),
    }
    .unwrap();
    let headers = answer
        .headers()
        .iter()
        .map(|(name, value)| (name.as_str().to_lowercase(), value.to_str().unwrap_or_default().to_string()))
        .collect();
    let mut body = Vec::new();
    answer.body_mut().as_reader().read_to_end(&mut body).unwrap();
    (answer.status().as_u16(), headers, body)
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers.iter().find(|(named, _)| named == name).map(|(_, value)| value.as_str())
}

/// A track of one channel of 16 bits at 48 kHz: a ramp, `frames` long.
fn track(path: &Path, frames: usize, step: i16) {
    let data: Vec<u8> = (0..frames).flat_map(|n| ((n % 200) as i16 * step).to_le_bytes()).collect();
    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&48_000u32.to_le_bytes());
    file.extend_from_slice(&96_000u32.to_le_bytes());
    file.extend_from_slice(&2u16.to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&(data.len() as u32).to_le_bytes());
    file.extend_from_slice(&data);
    fs::write(path, file).unwrap();
}

#[test]
fn the_meeting_offered_is_served_as_one_sound_whole_or_by_range_to_the_token_alone() {
    let folder = tempfile::tempdir().unwrap();
    let (local, remote) = (folder.path().join("local.wav"), folder.path().join("remote.wav"));
    track(&local, 150_000, 10);
    track(&remote, 100_000, 7);
    fs::write(folder.path().join("secret.txt"), b"not a track").unwrap();
    let offered = vec![(local.clone(), 0.0), (remote.clone(), 0.5)];
    let mix = Mix::of(&offered).unwrap();

    let served = Served::start().unwrap();
    let url = served.offer(offered.clone()).unwrap();
    assert!(url.starts_with("http://127.0.0.1:"), "{url}");
    // No path of the disk in the URL.
    assert!(
        !url.contains("local.wav") && !url.contains(folder.path().to_str().unwrap()),
        "{url}"
    );

    let (status, headers, body) = get(&url, "GET", None);
    assert_eq!(status, 200);
    assert!(body == mix.read(0, mix.size()).unwrap(), "the mix, whole, as made here");
    assert_eq!(header(&headers, "content-type"), Some("audio/wav"));
    assert_eq!(header(&headers, "accept-ranges"), Some("bytes"));
    assert_eq!(header(&headers, "content-length"), Some(mix.size().to_string().as_str()));

    // Seeking: a range across pieces, an open end, the last bytes; past the end, refused.
    let (status, headers, body) = get(&url, "GET", Some("bytes=100001-300000"));
    assert_eq!(status, 206);
    assert!(body == mix.read(100_001, 200_000).unwrap());
    assert_eq!(
        header(&headers, "content-range"),
        Some(format!("bytes 100001-300000/{}", mix.size()).as_str())
    );
    let (status, _, body) = get(&url, "GET", Some("bytes=250000-"));
    assert_eq!((status, body.len() as u64), (206, mix.size() - 250_000));
    let (status, _, body) = get(&url, "GET", Some("bytes=-7"));
    assert_eq!((status, body), (206, mix.read(mix.size() - 7, 7).unwrap()));
    assert_eq!(get(&url, "GET", Some(&format!("bytes={}-", mix.size()))).0, 416);
    // Several ranges, another unit: the whole.
    assert_eq!(get(&url, "GET", Some("bytes=0-1,5-9")).0, 200);
    assert_eq!(get(&url, "GET", Some("items=0-1")).0, 200);
    // HEAD says its size and sends nothing.
    let (status, headers, body) = get(&url, "HEAD", None);
    assert!(status == 200 && body.is_empty() && header(&headers, "content-length") == Some(mix.size().to_string().as_str()));

    // Without the token, for another offer, or as a path: nothing.
    let parts: Vec<&str> = url.trim_start_matches("http://").split('/').collect();
    let (base, token, number) = (format!("http://{}", parts[0]), parts[1], parts[2]);
    let next = number.parse::<u64>().unwrap() + 1;
    for refused in [
        format!("{base}/wrong-token/{number}/mix"),
        format!("{base}/{token}/{next}/mix"),
        format!("{base}/{token}/{number}/0"),
        format!("{base}/{token}/{number}/mix/x"),
        format!("{base}/{token}/{number}/../secret.txt"),
        format!("{base}/{token}/{number}/%2e%2e/secret.txt"),
        format!("{base}/secret.txt"),
        format!("{base}/"),
    ] {
        assert_eq!(get(&refused, "GET", None).0, 404, "{refused}");
    }

    // The same meeting drawn again: the same URL, still served — a player may be reading it.
    assert_eq!(served.offer(offered.clone()).as_deref(), Some(url.as_str()));
    assert_eq!(get(&url, "GET", Some("bytes=44-45")).0, 206);
    // The same tracks grown since — a meeting opened while it records, then again: a new offer,
    // as long as they are now; the same tracks placed elsewhere, too.
    let growing = folder.path().join("growing.wav");
    track(&growing, 48_000, 3);
    let short = served.offer(vec![(growing.clone(), 0.0)]).unwrap();
    track(&growing, 480_000, 3);
    let grown = served.offer(vec![(growing.clone(), 0.0)]).unwrap();
    assert_ne!(grown, short);
    assert_eq!(header(&get(&grown, "HEAD", None).1, "content-length"), Some("960044"));
    assert_ne!(served.offer(vec![(growing.clone(), 1.0)]).unwrap(), grown);
    // Beside a longer track, the mix the same size: a short track grown, or moved, still makes
    // another mix.
    let long = folder.path().join("long.wav");
    track(&long, 480_000, 2);
    track(&growing, 48_000, 3);
    let beside = served.offer(vec![(long.clone(), 0.0), (growing.clone(), 0.0)]).unwrap();
    track(&growing, 96_000, 3);
    let grown_beside = served.offer(vec![(long.clone(), 0.0), (growing.clone(), 0.0)]).unwrap();
    assert_ne!(grown_beside, beside);
    assert_ne!(
        served.offer(vec![(long.clone(), 0.0), (growing.clone(), 1.0)]).unwrap(),
        grown_beside
    );
    // Another meeting of the very same form — same place, length and rate: another offer, and
    // its own sound, never the one before.
    let twin = folder.path().join("twin.wav");
    track(&twin, 96_000, 5);
    let first = served.offer(vec![(growing.clone(), 0.0)]).unwrap();
    let other = served.offer(vec![(twin.clone(), 0.0)]).unwrap();
    assert_ne!(other, first);
    let twin_mix = Mix::of(&[(twin.clone(), 0.0)]).unwrap();
    assert!(get(&other, "GET", None).2 == twin_mix.read(0, twin_mix.size()).unwrap());
    served.offer(offered.clone()).unwrap();
    let url = served.offer(offered.clone()).unwrap();
    // Another meeting opened: the earlier offer is gone.
    let again = served.offer(vec![(remote.clone(), 0.0)]).unwrap();
    assert_eq!(get(&url, "GET", None).0, 404);
    let alone = Mix::of(&[(remote.clone(), 0.0)]).unwrap();
    assert!(get(&again, "GET", None).2 == alone.read(0, alone.size()).unwrap());
    // A track replaced by a link meanwhile is not followed — where a test can make a link.
    #[cfg(unix)]
    {
        fs::rename(&remote, folder.path().join("aside.wav")).unwrap();
        std::os::unix::fs::symlink(folder.path().join("aside.wav"), &remote).unwrap();
        assert_eq!(get(&again, "GET", None).0, 404);
    }
    // A track gone meanwhile — freed to the trash — is not found, and the server goes on.
    fs::remove_file(&remote).unwrap();
    assert_eq!(get(&again, "GET", None).0, 404);
    // A meeting with no track that reads as one has no URL.
    assert_eq!(served.offer(vec![(folder.path().join("secret.txt"), 0.0)]), None);
    let last = served.offer(vec![(local, 0.0)]).unwrap();
    assert_eq!(get(&last, "GET", Some("bytes=44-45")).2.len(), 2);
}

#[test]
fn a_track_kept_as_flac_while_it_is_served_is_still_served_the_same() {
    // Opened right after its stop, the meeting is played from its WAVs while capture keeps them as
    // FLAC (`session-audio/v3`): the same sound, never a sound cut.
    let folder = tempfile::tempdir().unwrap();
    let (local, remote) = (folder.path().join("local.wav"), folder.path().join("remote.wav"));
    track(&local, 150_000, 10);
    track(&remote, 100_000, 7);
    let offered = vec![(local.clone(), 0.0), (remote.clone(), 0.5)];
    let served = Served::start().unwrap();
    let url = served.offer(offered).unwrap();
    let (_, _, whole) = get(&url, "GET", None);
    let local_flac = kept_as_flac(&local);
    let (status, _, body) = get(&url, "GET", None);
    assert!(status == 200 && body == whole, "{status}");
    // Freed — its FLAC to the trash too —: gone.
    fs::remove_file(local_flac).unwrap();
    assert_eq!(get(&url, "GET", None).0, 404);
}

/// D257: the speed a meeting is played at, kept for the next; one the page never offers is 1.
#[test]
fn the_speed_chosen_is_kept_and_only_the_three_offered_are_read() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    let read = |text: &str| {
        std::fs::write(&path, text).unwrap();
        kitokey_shell::settings::read(&path)
            .map(|settings| settings.speed)
            .map_err(|unread| unread.detail)
    };
    assert_eq!(kitokey_shell::settings::Settings::default().speed, 1.0);
    for (text, speed) in [("", 1.0), ("speed = 1.5\n", 1.5), ("speed = 2\n", 2.0), ("speed = 1\n", 1.0)] {
        assert_eq!(read(text), Ok(speed), "{text}");
    }
    for odd in [
        "speed = 0.0\n",
        "speed = -1.5\n",
        "speed = 1.25\n",
        "speed = 3.0\n",
        "speed = nan\n",
        "speed = inf\n",
    ] {
        assert_eq!(read(odd), Ok(1.0), "{odd}");
    }
    assert!(read("speed = \"fast\"\n").is_err());
    std::fs::write(&path, "# mine\n").unwrap();
    let mut settings = kitokey_shell::settings::read(&path).unwrap();
    settings.speed = 1.5;
    kitokey_shell::settings::write(&path, &settings).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("speed = 1.5") && text.contains("# mine"), "{text}");
}
