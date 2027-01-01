//! CAF samples generated from tone.wav and tone.aac in the desktop fixture set.
//! FFmpeg n9.1 encoded tone.wav with -codec:a alac or adpcm_ima_qt and -f caf.
//! The AAC control wraps tone.aac access units in a CAF data chunk and records
//! each length in the packet table.
//! Its cookie is the ES descriptor from
//! tone.aac.m4a after its esds version and flags.

/// Exercise the host-facing probe and the metadata cursor on the same inputs.
use super::details;
use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

const IMA: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-ima.caf");
const ALAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-alac.caf");
const AAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-aac.caf");

/// A single-channel PCM chunk with the canonical 32-byte audio description.
fn linear(
    float: bool,
    little: bool,
    bits: u32,
    bytes: &[u8],
) -> Vec<u8> {
    let mut input = b"caff\0\x01\0\0desc".to_vec();
    input.extend_from_slice(&32_u64.to_be_bytes());
    input.extend_from_slice(&48_000_f64.to_be_bytes());
    input.extend_from_slice(b"lpcm");
    let flags = u32::from(float) + 2 * u32::from(little);
    for field in [flags, bits / 8, 1, 1, bits] {
        input.extend_from_slice(&field.to_be_bytes());
    }
    input.extend_from_slice(b"data");
    input.extend_from_slice(&(bytes.len() as u64 + 4).to_be_bytes());
    input.extend_from_slice(&0_u32.to_be_bytes());
    input.extend_from_slice(bytes);
    return input;
}

/// Every block up to the declared audible end.
fn all<R: Read + Seek>(player: &mut Track<R>) -> Vec<f32> {
    let mut samples = Vec::new();
    loop {
        let block = player.next_chunk().expect("packet");
        if block.is_empty() {
            return samples;
        }
        samples.extend(block);
    }
}

#[test]
fn uncompressed_integer_and_ieee_samples_in_both_byte_orders() {
    for (float, bits, positive, negative) in [
        (false, 16, vec![0x40, 0], vec![0x80, 0]),
        (false, 24, vec![0x40, 0, 0], vec![0x80, 0, 0]),
        (false, 32, vec![0x40, 0, 0, 0], vec![0x80, 0, 0, 0]),
        (
            true,
            32,
            0.5_f32.to_be_bytes().to_vec(),
            (-1.0_f32).to_be_bytes().to_vec(),
        ),
        (
            true,
            64,
            0.5_f64.to_be_bytes().to_vec(),
            (-1.0_f64).to_be_bytes().to_vec(),
        ),
    ] {
        for little in [false, true] {
            let mut raw = [positive.clone(), negative.clone()];
            if little {
                for word in &mut raw {
                    word.reverse();
                }
            }
            let input = linear(float, little, bits, &raw.concat());
            let metadata = details(&mut Cursor::new(&input))
                .expect("probe")
                .expect("PCM");
            assert_eq!(
                (metadata.codec, metadata.bits_per_sample, metadata.is_float),
                ("PCM", Some(bits), float)
            );
            let Opened::Ready(mut player) =
                Opened::open(Cursor::new(input), Access::Held).expect("PCM")
            else {
                panic!("declined");
            };
            assert_eq!(all(&mut player), [0.5, -1.0]);
            player.seek_seconds(1.0 / 48_000.0).expect("subpacket");
            assert_eq!(all(&mut player), [-1.0]);
        }
    }
}

#[test]
fn compressed_frames_replay_after_eof_with_exact_lengths() {
    for (bytes, codec, depth, frames) in [
        (ALAC, "ALAC", Some(16), 14400),
        (AAC, "AAC", None, 16384),
        (IMA, "IMA ADPCM", Some(4), 14400),
    ] {
        let mut input = Cursor::new(bytes);
        let metadata = details(&mut input)
            .expect("CAF metadata")
            .expect("known encoding");
        assert_eq!(input.position(), 0);
        assert_eq!(
            (metadata.codec, metadata.bits_per_sample, metadata.channels),
            (codec, depth, 2)
        );
        assert_eq!(metadata.duration_secs, frames as f64 / 48000.0);
        let Opened::Ready(mut player) = Opened::open(input, Access::Complete).expect("CAF") else {
            panic!("declined {codec}");
        };
        assert!(matches!(*player, Track::Caf(_)));
        let reference = all(&mut player);
        assert_eq!(reference.len(), frames * 2);
        assert!(reference.iter().copied().map(f32::abs).fold(0.0, f32::max) > 0.08);
        let Opened::Ready(mut partial) =
            Opened::open(Cursor::new(bytes), Access::Held).expect("held CAF")
        else {
            panic!("held {codec}");
        };
        assert!(reference == all(&mut partial));
        for target in [frames, frames - 1, frames / 2, 1, 0] {
            let seconds = target as f64 / 48000.0;
            player.seek_seconds(seconds).expect("absolute seek");
            partial.seek_seconds(seconds).expect("held seek");
            let block = player.next_chunk().expect("seeked");
            assert_eq!(block, partial.next_chunk().expect("held seeked"));
            assert_eq!(block.is_empty(), target == frames);
            let expected = &reference[target * 2..target * 2 + block.len()];
            assert!(
                block
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| return (a - b).abs() <= 1.0 / 32768.0)
            );
        }
        player.seek_seconds(-1.0).expect("rewind");
        assert!(all(&mut player) == reference);
        assert_eq!(
            player
                .seek_seconds(f64::NAN)
                .expect_err("invalid time")
                .kind(),
            ErrorKind::InvalidInput
        );
    }
}

/// A data source that cannot report an end position and pauses inside a packet.
struct Paused {
    cursor: Cursor<&'static [u8]>,
    stop: Option<u64>,
}

impl Read for Paused {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        let position = self.cursor.position();
        if self.stop == Some(position) {
            self.stop = None;
            return Err(ErrorKind::WouldBlock.into());
        }
        let mut amount = buffer.len().min(7);
        if let Some(stop) = self.stop
            && stop > position
        {
            amount = amount.min((stop - position) as usize);
        }
        return self.cursor.read(&mut buffer[..amount]);
    }
}

impl Seek for Paused {
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        assert!(!matches!(position, SeekFrom::End(_)));
        return self.cursor.seek(position);
    }
}

#[test]
fn a_paused_held_ima_block_resumes_from_its_verified_offset() {
    let start = IMA
        .windows(4)
        .position(|tag| return tag == b"data")
        .expect("data")
        + 16;
    let stop = (start + 2 * 34 + 3) as u64;
    let paused = Paused {
        cursor: Cursor::new(IMA),
        stop: Some(stop),
    };
    let Opened::Ready(mut player) = Opened::open(paused, Access::Held).expect("open") else {
        panic!("held IMA");
    };
    let mut output = player.next_chunk().expect("first");
    assert_eq!(
        player.next_chunk().expect_err("pause").kind(),
        ErrorKind::WouldBlock
    );
    output.extend(all(&mut player));
    player.seek_seconds(0.0).expect("restart");
    assert!(output == all(&mut player));
}

#[test]
fn invalid_descriptions_cookies_and_tables_restore_the_original_handle() {
    let mut count = ALAC.to_vec();
    let table = count
        .windows(4)
        .position(|tag| return tag == b"pakt")
        .expect("packet table")
        + 12;
    count[table..table + 8].fill(255);
    let mut corrupt = ALAC.to_vec();
    corrupt[table + 24..].fill(255);
    let mut short = ALAC.to_vec();
    short.pop();
    let mut reserved = AAC.to_vec();
    reserved[28..32].copy_from_slice(b"none");
    let mut mismatch = IMA.to_vec();
    mismatch[36..40].copy_from_slice(&1_u32.to_be_bytes());
    let unsupported = linear(false, false, 12, &[1, 2]);
    // File details uses the fixed counts even if the variable packet
    // lengths are damaged. Playback must reject both defective indices.
    for bytes in [corrupt, short] {
        let mut input = Cursor::new(bytes);
        let info = details(&mut input)
            .expect("metadata")
            .expect("valid descriptor");
        assert_eq!((info.codec, info.duration_secs), ("ALAC", 0.3));
        let Opened::Other(original) = Opened::open(input, Access::Complete).expect("corrupt index")
        else {
            panic!("invalid CAF index claimed");
        };
        assert_eq!(original.position(), 0);
    }
    for bytes in [count, reserved, mismatch, unsupported] {
        let mut input = Cursor::new(bytes);
        assert!(
            details(&mut input)
                .expect("unrecognized metadata")
                .is_none()
        );
        let Opened::Other(original) = Opened::open(input, Access::Complete).expect("decline")
        else {
            panic!("malformed CAF claimed");
        };
        assert_eq!(original.position(), 0);
    }
}

/// Make cookie and packet length reads fail.
/// File details must still be
/// available from the descriptor and fixed packet counts on a slow source.
#[test]
fn aac_metadata_needs_neither_a_codec_configuration_read_nor_packet_lengths() {
    let cookie = AAC
        .windows(4)
        .position(|v| return v == b"kuki")
        .expect("cookie")
        + 12;
    let table = AAC
        .windows(4)
        .position(|v| return v == b"pakt")
        .expect("table")
        + 12
        + 24;
    for stop in [cookie, table] {
        let mut source = Paused {
            cursor: Cursor::new(AAC),
            stop: Some(stop as u64),
        };
        let info = details(&mut source).expect("available").expect("valid");
        assert_eq!(
            (info.codec, info.rate, info.channels, info.duration_secs),
            ("AAC", 48000, 2, 16384.0 / 48000.0)
        );
        assert_eq!(source.cursor.position(), 0);
        assert_eq!(source.stop, Some(stop as u64));
    }
}

#[path = "caf_lossless_tests.rs"]
mod flac_and_g711;
