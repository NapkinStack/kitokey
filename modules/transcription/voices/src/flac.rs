//! A sound made a FLAC in memory, to send a service: written by libFLAC, its verify on, as capture keeps a
//! track (ADR-0016). Lossless: what is read back is the samples given.

use std::{
    ffi::c_void,
    io::{self, Cursor, Seek, SeekFrom, Write},
    slice,
};

use libflac_sys::*;

/// Samples handed to the encoder at a time.
const BLOCK: usize = 4_096;

type Encoder = *const FLAC__StreamEncoder;

unsafe extern "C" fn write(
    _: Encoder,
    bytes: *const FLAC__byte,
    length: usize,
    _: u32,
    _: u32,
    out: *mut c_void,
) -> FLAC__StreamEncoderWriteStatus {
    // SAFETY: `out` is the cursor `flac` lent the encoder, and libFLAC gives `length` bytes at `bytes`.
    let written = unsafe { (*out.cast::<Cursor<Vec<u8>>>()).write_all(slice::from_raw_parts(bytes, length)) };
    match written {
        Ok(()) => FLAC__STREAM_ENCODER_WRITE_STATUS_OK,
        Err(_) => FLAC__STREAM_ENCODER_WRITE_STATUS_FATAL_ERROR,
    }
}

/// Once it is done, the encoder goes back to the head, to say the samples' sum.
unsafe extern "C" fn seek(_: Encoder, to: FLAC__uint64, out: *mut c_void) -> FLAC__StreamEncoderSeekStatus {
    // SAFETY: as in `write`.
    match unsafe { (*out.cast::<Cursor<Vec<u8>>>()).seek(SeekFrom::Start(to)) } {
        Ok(_) => FLAC__STREAM_ENCODER_SEEK_STATUS_OK,
        Err(_) => FLAC__STREAM_ENCODER_SEEK_STATUS_ERROR,
    }
}

unsafe extern "C" fn tell(_: Encoder, at: *mut FLAC__uint64, out: *mut c_void) -> FLAC__StreamEncoderTellStatus {
    // SAFETY: as in `write`; `at` is libFLAC's own.
    unsafe { *at = (*out.cast::<Cursor<Vec<u8>>>()).position() };
    FLAC__STREAM_ENCODER_TELL_STATUS_OK
}

/// One channel of 16-bit samples as a FLAC.
pub fn flac(samples: &[i16], rate: u32) -> io::Result<Vec<u8>> {
    let mut out = Cursor::new(Vec::<u8>::new());
    // SAFETY: the encoder is made, used and deleted here; `out` and each block given to it outlive its calls.
    let written = unsafe {
        let encoder = FLAC__stream_encoder_new();
        if encoder.is_null() {
            return Err(io::Error::other("libFLAC made no encoder"));
        }
        let set = FLAC__stream_encoder_set_channels(encoder, 1)
            & FLAC__stream_encoder_set_bits_per_sample(encoder, 16)
            & FLAC__stream_encoder_set_sample_rate(encoder, rate)
            & FLAC__stream_encoder_set_compression_level(encoder, 5)
            & FLAC__stream_encoder_set_verify(encoder, 1);
        let begun = set != 0
            && FLAC__stream_encoder_init_stream(encoder, Some(write), Some(seek), Some(tell), None, (&raw mut out).cast::<c_void>())
                == FLAC__STREAM_ENCODER_INIT_STATUS_OK;
        let given = begun
            && samples.chunks(BLOCK).all(|block| {
                let block: Vec<i32> = block.iter().map(|sample| i32::from(*sample)).collect();
                FLAC__stream_encoder_process_interleaved(encoder, block.as_ptr(), block.len() as u32) != 0
            });
        // Its state is read before it ends: ending puts it back to the start.
        let state = FLAC__stream_encoder_get_state(encoder);
        let ended = given && FLAC__stream_encoder_finish(encoder) != 0;
        FLAC__stream_encoder_delete(encoder);
        if ended { Ok(()) } else { Err(state) }
    };
    match written {
        Ok(()) => Ok(out.into_inner()),
        Err(state) => Err(io::Error::other(format!("libFLAC stopped writing (state {state})"))),
    }
}
