//! Controls for the Ogg mapping of FLAC.
//! FFmpeg n9.1 copied the existing
//! tone.flac with -map_metadata -1 -codec:a copy -f ogg and the title
//! "Generated FLAC control".
//! The native frames remain bit-identical.

/// The shared reader must select the correct codec and preserve the original source.
use crate::{
    ogg::page::{
        Page,
        checksum,
    },
    playback::{
        Access,
        Opened,
        Track,
    },
};
use std::io::{
    Cursor,
    ErrorKind,
};

/// Complete Ogg FLAC track containing multiple audio packets per page.
const RECORDING: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga");
/// Original PCM from the same FLAC frames.
const NATIVE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");

/// Collect individual blocks until the decoder reports physical end.
fn all(
    bytes: &[u8],
    access: Access,
) -> Vec<f32> {
    let Opened::Ready(mut player) = Opened::open(Cursor::new(bytes), access).expect("FLAC open")
    else {
        panic!("FLAC not recognized");
    };
    let mut out = Vec::new();
    loop {
        let block = player.next_chunk().expect("audio");
        if block.is_empty() {
            return out;
        }
        out.extend(block);
    }
}

/// Construct a valid Ogg checksum around a deliberately varied sequence or payload.
fn page(
    serial: u32,
    number: u32,
    flags: u8,
    granule: i64,
    laces: &[u8],
    bytes: &[u8],
) -> Vec<u8> {
    let mut output = b"OggS\x00".to_vec();
    output.push(flags);
    output.extend_from_slice(&granule.to_le_bytes());
    output.extend_from_slice(&serial.to_le_bytes());
    output.extend_from_slice(&number.to_le_bytes());
    output.extend_from_slice(&[0; 4]);
    output.push(u8::try_from(laces.len()).expect("lace count"));
    output.extend_from_slice(laces);
    output.extend_from_slice(bytes);
    let crc = checksum(&[&output]);
    output[22..26].copy_from_slice(&crc.to_le_bytes());
    return output;
}

/// Split the final page inside a packet or after it.
/// A zero STREAMINFO
/// sample count forces the decoder to discover duration from granules.
fn repage(
    split: usize,
    granule: i64,
    serial_change: bool,
    gap: bool,
) -> Vec<u8> {
    let mut source = RECORDING;
    let mut id = Page::read(&mut source).expect("mapping");
    let tags = Page::read(&mut source).expect("comments");
    let audio = Page::read(&mut source).expect("frames");
    // Within the 34-byte STREAMINFO block, the final 36 bits before the
    // MD5 are the sample count. The mapping prefix occupies seventeen bytes.
    let offset = 17 + 13;
    id.body[offset] &= 0xf0;
    id.body[offset + 1..offset + 5].fill(0);
    let mut file = page(id.serial, 0, 2, 0, &id.laces, &id.body);
    file.extend(page(tags.serial, 1, 0, 0, &tags.laces, &tags.body));
    let bytes = audio.laces[..split]
        .iter()
        .map(|&n| return usize::from(n))
        .sum::<usize>();
    file.extend(page(
        audio.serial,
        2,
        0,
        granule,
        &audio.laces[..split],
        &audio.body[..bytes],
    ));
    let continued = u8::from(audio.laces[split - 1] == u8::MAX);
    file.extend(page(
        audio.serial ^ u32::from(serial_change),
        3 + u32::from(gap),
        4 | continued,
        audio.granule,
        &audio.laces[split..],
        &audio.body[bytes..],
    ));
    return file;
}

#[test]
fn lossless_packets_comments_and_continuations_replay_at_exact_positions() {
    let expected = all(NATIVE, Access::Complete);
    let split = repage(1, -1, false, false);
    // The first 4,608-sample frame has five whole laces and one short lace.
    let divided = repage(6, 4608, false, false);
    for bytes in [RECORDING, &split, &divided] {
        for access in [Access::Complete, Access::Held] {
            assert!(all(bytes, access) == expected);
            let Opened::Ready(mut player) =
                Opened::open(Cursor::new(bytes), access).expect("Ogg FLAC")
            else {
                panic!("lossless route declined");
            };
            assert!(matches!(*player, Track::OggFlac(_)));
            assert_eq!((player.rate(), player.channels()), (48000, 2));
            assert!(player.largest_packet_bytes() > 0);
            for target in [4609, 4607, 14399, 14400, 0, 7200] {
                player.seek_seconds(target as f64 / 48000.0).expect("seek");
                let block = player.next_chunk().expect("seeked block");
                assert_eq!(block.is_empty(), target == 14400);
                assert!(block == expected[2 * target..2 * target + block.len()]);
            }
            assert_eq!(player.duration_secs(), 14400.0 / 48000.0);
            assert_eq!(
                player
                    .seek_seconds(f64::INFINITY)
                    .expect_err("invalid time")
                    .kind(),
                ErrorKind::InvalidInput
            );
        }
    }
}

/// RFC 9639 section 10.1 says the first metadata packet SHOULD be a Vorbis comment block,
/// not MUST.
/// A padding-only metadata section is a valid Ogg FLAC stream with no comments.
#[test]
fn metadata_without_a_vorbis_comment_still_plays_and_has_empty_comments() {
    let expected = all(NATIVE, Access::Complete);
    let mut source = RECORDING;
    let mut rebuilt = Vec::new();
    let mut replaced = false;
    while !source.is_empty() {
        let parsed = Page::read(&mut source).expect("page");
        let mut laces = parsed.laces.clone();
        let mut body = parsed.body.clone();
        if !replaced && parsed.sequence == 1 {
            // A one-packet padding metadata block: header byte type 1 with the last flag set.
            laces = vec![4];
            body = vec![0x81, 0, 0, 0];
            replaced = true;
        }
        let flags = u8::from(parsed.continued)
            | if parsed.first { 2 } else { 0 }
            | if parsed.last { 4 } else { 0 };
        rebuilt.extend(page(
            parsed.serial,
            parsed.sequence,
            flags,
            parsed.granule,
            &laces,
            &body,
        ));
    }
    assert!(replaced, "the fixture had a comment page to replace");
    assert!(all(&rebuilt, Access::Complete) == expected);
    let description = crate::ogg::Description::read(&mut Cursor::new(&rebuilt)).expect("metadata");
    assert_eq!(description.comments(), &[]);
    let baseline = crate::ogg::Description::read(&mut Cursor::new(RECORDING)).expect("baseline");
    assert_eq!(description.frames, baseline.frames);
    assert_eq!(description.bits_per_sample, baseline.bits_per_sample);
}

#[test]
fn malformed_mapping_unfinished_chain_and_damaged_frames_decline_the_probe() {
    let mut source = RECORDING;
    let mut id = Page::read(&mut source).expect("mapping");
    id.body[5] = 2;
    let mut version = page(id.serial, 0, 2, 0, &id.laces, &id.body);
    version.extend_from_slice(source);
    let mut damaged = RECORDING.to_vec();
    damaged[22] ^= 1;
    let mut chained = RECORDING.to_vec();
    chained.extend(&RECORDING[..RECORDING.len() - 1]);
    for bytes in [
        version,
        damaged,
        chained,
        repage(1, -1, true, false),
        repage(1, -1, false, true),
        repage(1, 1, false, false),
    ] {
        let Opened::Other(input) =
            Opened::open(Cursor::new(bytes), Access::Complete).expect("probe")
        else {
            panic!("damaged Ogg claimed");
        };
        assert_eq!(input.position(), 0);
    }
}
