//! APEv2 and ID3v1 controls at either end of real audio.
//! The paired APEv2 records use the same flags as FFmpeg n9.1 apetag.c.

/// Exercise the header and footer API independently from playback and Ogg File details.
use super::{
    ape_header,
    locate,
    read_ape_footer,
    read_ape_header,
    trailing_start,
};
use crate::{
    ogg::Description,
    playback::{
        Access,
        Opened,
    },
};
use std::io::Cursor;

/// One text item.
/// The APEv2 size excludes the optional opening record.
fn tag(
    header: bool,
    text: &[u8],
) -> Vec<u8> {
    let mut item = (text.len() as u32).to_le_bytes().to_vec();
    item.extend_from_slice(&0_u32.to_le_bytes());
    item.extend_from_slice(b"Title\0");
    item.extend_from_slice(text);
    let mut field = b"APETAGEX".to_vec();
    field.extend_from_slice(&2000_u32.to_le_bytes());
    field.extend_from_slice(&(32 + item.len() as u32).to_le_bytes());
    field.extend_from_slice(&1_u32.to_le_bytes());
    let flags = if header { 1_u32 << 31 } else { 0 };
    let mut bytes = Vec::new();
    if header {
        bytes.extend_from_slice(&field);
        bytes.extend_from_slice(&(flags | (1_u32 << 29)).to_le_bytes());
        bytes.extend_from_slice(&[0; 8]);
    }
    bytes.extend_from_slice(&item);
    bytes.extend_from_slice(&field);
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&[0; 8]);
    return bytes;
}

#[test]
fn records_match_before_payload_access_and_restore_the_readers_cursor() {
    let text = b"generated title";
    for paired in [true, false] {
        let bytes = tag(paired, text);
        let before = b"recording";
        let mut input = Cursor::new([before.as_slice(), &bytes].concat());
        let start = before.len() as u64;
        let end = start + bytes.len() as u64;
        input.set_position(3);
        let footer = read_ape_footer(&mut input, end)
            .expect("footer")
            .expect("layout");
        assert_eq!(footer.bytes, bytes.len() as u64);
        assert_eq!(footer.has_header, paired);
        assert_eq!(footer.items, 1);
        assert_eq!(
            footer.payload_bytes as usize,
            text.len() + 8 + b"Title\0".len()
        );
        assert_eq!(
            read_ape_header(&mut input, start).expect("header"),
            paired.then_some(footer)
        );
        assert_eq!(ape_header(&bytes), paired.then_some(footer));
        assert_eq!(
            trailing_start(&mut input, start, end).expect("range"),
            start
        );
        assert_eq!(
            trailing_start(&mut input, start + 1, end).expect("outside"),
            end
        );
        assert_eq!(input.position(), 3);
    }
}

#[test]
fn invalid_versions_lengths_counts_flags_and_footer_mismatches_do_not_hide_bytes() {
    let valid = tag(true, b"generated");
    let end = valid.len() as u64;
    let footer = valid.len() - 32;
    for changed in [
        0,
        8,
        12,
        16,
        20,
        23,
        24,
        footer + 8,
        footer + 12,
        footer + 16,
        footer + 20,
    ] {
        let mut data = valid.clone();
        data[changed] ^= 1;
        let mut input = Cursor::new(&data);
        assert!(
            read_ape_header(&mut input, 0)
                .expect("header probe")
                .is_none()
        );
        assert!(
            read_ape_footer(&mut input, end)
                .expect("footer probe")
                .is_none()
        );
        assert_eq!(trailing_start(&mut input, 0, end).expect("invalid"), end);
        assert_eq!(input.position(), 0);
    }
    let mut short = Cursor::new(&valid[..31]);
    assert!(read_ape_header(&mut short, 0).expect("truncated").is_none());
    assert!(read_ape_footer(&mut short, 7).expect("truncated").is_none());
    assert_eq!(trailing_start(&mut short, 0, 31).expect("short"), 31);
}

#[test]
fn tag_before_audio_and_optional_trailers_preserve_the_last_ogg_page() {
    let leading = tag(true, b"prefix");
    let mut legacy = [0; 128];
    legacy[..3].copy_from_slice(b"TAG");
    // Exercise the second tail lookup when the final page lies outside
    // the physical end's bounded page search window.
    let large = tag(true, &vec![b'x'; crate::ogg::page::MAX_PAGE]);
    let compact = tag(false, b"footer");
    for original in [
        include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga").as_slice(),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg"),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.opus"),
    ] {
        let baseline = Description::read(&mut Cursor::new(original)).expect("original Ogg");
        for trailing in [
            legacy.as_slice(),
            compact.as_slice(),
            large.as_slice(),
            &[large.as_slice(), &legacy].concat(),
        ] {
            let data = [leading.as_slice(), original, trailing].concat();
            let mut input = Cursor::new(data.as_slice());
            let (start, marker) = locate(&mut input).expect("prefix").expect("audio");
            assert_eq!(start, leading.len() as u64);
            assert_eq!(&marker[..4], b"OggS");
            let info = Description::read(&mut input).expect("Ogg after metadata");
            assert_eq!(info.frames, baseline.frames);
            assert_eq!(info.comments(), baseline.comments());
            let Opened::Ready(mut player) =
                Opened::open(Cursor::new(data.as_slice()), Access::Complete)
                    .expect("tagged recording")
            else {
                panic!("declined {}", info.codec);
            };
            let Opened::Ready(mut control) =
                Opened::open(Cursor::new(original), Access::Complete).expect("reference")
            else {
                panic!("declined original");
            };
            loop {
                let expected = control.next_chunk().expect("plain packet");
                assert!(player.next_chunk().expect("tagged packet") == expected);
                if expected.is_empty() {
                    break;
                }
            }
        }
        let junk = [original, b"unrecognized trailer", legacy.as_slice()].concat();
        assert!(matches!(
            Opened::open(Cursor::new(junk), Access::Complete).expect("decline"),
            Opened::Other(_)
        ));
    }
}

/// STREAMINFO defines the end of a native FLAC recording.
/// Trailing tags or
/// another complete file must not erase its short final packet or add samples.
#[test]
fn flac_tag_and_concatenation_preserve_the_stamped_pcm_boundary() {
    let native = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let wave = include_bytes!("../../../music-player/desktop-app/fixture/tone.wav");
    let start = wave
        .windows(4)
        .position(|word| return word == b"data")
        .expect("PCM chunk")
        + 8;
    let reference: Vec<_> = wave[start..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|word| return f32::from(i16::from_le_bytes(*word)) / 32768.0)
        .collect();
    let ape = tag(true, b"suffix");
    let mut id3 = [0; 128];
    id3[..3].copy_from_slice(b"TAG");
    // ffprobe reports a 576-frame last packet at frame 13,824, after three
    // 4,608-frame packets. The input has two channels and a 48 kHz clock.
    let frames = 14_400;
    assert_eq!(reference.len(), 2 * frames);
    for tail in [ape.as_slice(), id3.as_slice(), native.as_slice()] {
        let bytes = [native.as_slice(), tail].concat();
        for access in [Access::Complete, Access::Held] {
            let Opened::Ready(mut player) =
                Opened::open(Cursor::new(&bytes), access).expect("FLAC")
            else {
                panic!("original stream not found");
            };
            for offset in [0, 13_823, 13_824, frames - 1, frames] {
                player.seek_seconds(offset as f64 / 48_000.0).expect("seek");
                let mut actual = Vec::new();
                loop {
                    let block = player.next_chunk().expect("complete audio");
                    if block.is_empty() {
                        break;
                    }
                    actual.extend(block);
                }
                assert!(actual == reference[2 * offset..], "samples from {offset}");
            }
        }
    }
}
