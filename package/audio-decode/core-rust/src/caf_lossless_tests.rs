//! Controls for variable-size FLAC and companded G.711 samples in CAF.
//! Build the packet table from the stamped native FLAC recording so that
//! both transports must produce the same interleaved audio.

/// The description and tag names use the same format builder as integer PCM.
use super::{
    Access,
    Cursor,
    Opened,
    all,
    details,
    linear,
};

/// One CAF chunk.
/// Its eight-byte length does not include the chunk header.
fn chunk(
    out: &mut Vec<u8>,
    tag: &[u8; 4],
    body: &[u8],
) {
    out.extend_from_slice(tag);
    out.extend_from_slice(&(body.len() as u64).to_be_bytes());
    out.extend_from_slice(body);
}

/// The known packet lengths and durations fit two seven-bit groups.
fn number(
    out: &mut Vec<u8>,
    value: u16,
) {
    assert!(value < 1 << 14);
    if value >= 128 {
        out.push((value >> 7) as u8 | 0x80);
    }
    out.push(value as u8 & 127);
}

/// FFmpeg n9.1 -show_packets on tone.flac reports three full packets and a short final one.
const BLOCKS: [(u16, u16); 4] = [(1282, 4608), (1282, 4608), (1274, 4608), (254, 576)];
const FLAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");

fn flac_caf(
    cookie: bool,
    empty_last: bool,
) -> Vec<u8> {
    let mut out = b"caff\0\x01\0\0".to_vec();
    let mut format = 48000_f64.to_be_bytes().to_vec();
    format.extend_from_slice(b"flac");
    for v in [0_u32, 0, 0, 2, 0] {
        format.extend_from_slice(&v.to_be_bytes());
    }
    chunk(&mut out, b"desc", &format);
    if cookie {
        let mut config = b"\0\0\0\0dfLa\0\0\0\0".to_vec();
        // Skip the native signature and reuse the four-byte block header and STREAMINFO.
        config.extend_from_slice(&FLAC[4..42]);
        chunk(&mut out, b"kuki", &config);
    }
    let size = BLOCKS
        .iter()
        .map(|pair| return usize::from(pair.0))
        .sum::<usize>();
    let mut audio = vec![0; 4];
    audio.extend_from_slice(&FLAC[FLAC.len() - size..]);
    chunk(&mut out, b"data", &audio);
    let mut table = (BLOCKS.len() as u64 + u64::from(empty_last))
        .to_be_bytes()
        .to_vec();
    let total = BLOCKS
        .iter()
        .map(|pair| return u64::from(pair.1))
        .sum::<u64>();
    table.extend_from_slice(&total.to_be_bytes());
    table.extend_from_slice(&[0; 8]);
    for (length, frames) in BLOCKS {
        number(&mut table, length);
        number(&mut table, frames);
    }
    if empty_last {
        table.extend_from_slice(&[0; 2]);
    }
    chunk(&mut out, b"pakt", &table);
    return out;
}

#[test]
fn flac_table_and_embedded_or_explicit_precision_match_the_whole_native_stream() {
    let Opened::Ready(mut native) =
        Opened::open(Cursor::new(FLAC), Access::Complete).expect("native FLAC")
    else {
        panic!("control not playable");
    };
    let reference = all(&mut native);
    for input in [flac_caf(true, false), flac_caf(false, true)] {
        let info = details(&mut Cursor::new(&input))
            .expect("details")
            .expect("recognized");
        assert_eq!((info.codec, info.bits_per_sample), ("FLAC", Some(16)));
        assert_eq!(
            (info.rate, info.channels, info.duration_secs),
            (48000, 2, 0.3)
        );
        for mode in [Access::Held, Access::Complete] {
            let Opened::Ready(mut player) = Opened::open(Cursor::new(&input), mode).expect("open")
            else {
                panic!("CAF declined");
            };
            for offset in [0, 4607, 4608, 9216, 13824, 14399, 14400, 1] {
                player.seek_seconds(offset as f64 / 48000.0).expect("seek");
                assert!(all(&mut player) == reference[2 * offset..]);
            }
        }
    }
}

#[test]
fn variable_packet_table_never_accepts_an_empty_interior_packet() {
    let mut bytes = flac_caf(false, true);
    let table = bytes
        .windows(4)
        .position(|v| return v == b"pakt")
        .expect("table");
    let first = table + 12 + 24;
    bytes[first..first + 2].fill(0);
    assert!(
        details(&mut Cursor::new(&bytes))
            .expect("description")
            .is_some()
    );
    assert!(matches!(
        Opened::open(Cursor::new(bytes), Access::Complete).expect("validate index"),
        Opened::Other(_)
    ));
}

#[test]
fn g711_codewords_match_the_standard_positive_and_negative_endpoints() {
    for (tag, name, code, expected) in [
        (
            b"alaw",
            "A-law",
            [0xd5, 0x55, 0xaa, 0x2a],
            [8, -8, 32256, -32256],
        ),
        (
            b"ulaw",
            "µ-law",
            [0xff, 0x7f, 0x80, 0x00],
            [0, 0, 32124, -32124],
        ),
    ] {
        let mut bytes = linear(false, false, 8, &code);
        bytes[28..32].copy_from_slice(tag);
        let info = details(&mut Cursor::new(&bytes))
            .expect("details")
            .expect("recognized");
        assert_eq!((info.codec, info.bits_per_sample), (name, Some(8)));
        let Opened::Ready(mut player) =
            Opened::open(Cursor::new(bytes), Access::Held).expect("open")
        else {
            panic!("G.711 CAF declined");
        };
        assert_eq!(
            all(&mut player),
            expected.map(|sample| return sample as f32 / 32768.0)
        );
    }
}
