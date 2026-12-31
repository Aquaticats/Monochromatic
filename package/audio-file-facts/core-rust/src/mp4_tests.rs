//! Native MP4 File details on the shipped fixtures and synthetic metadata.
//! Direct calls exercise this reader even while a fallback remains available.

use super::read;
#[path = "../../../audio-decode/core-rust/src/mp4_audio_fixture_tests.rs"]
mod iso;
use crate::{
    AudioFileFacts,
    invented_container_builders::{
        atom,
        mp4_file,
    },
    tags::MAX_TAG_TEXT_BYTES,
};
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

const HEAD: usize = size_of::<[u32; 2]>();

fn facts(bytes: &[u8]) -> AudioFileFacts {
    return read(&mut Cursor::new(bytes), Some("m4a")).expect("valid MP4");
}

/// The dispatcher's cursor points to ftyp after reading the leading tag.
/// Chunk addresses in the original file remain relative to that point.
#[test]
fn prepended_metadata_preserves_the_movie_audio_and_chapter_offsets() {
    let audio = iso::cases()
        .into_iter()
        .find(|case| return case.name == "MP4 MP3")
        .expect("MP4")
        .bytes;
    let chapters = chapter_movie(false);
    let tagged = mp4_file();
    let prefix = b"ID3\x04\0\0\0\0\0\0";
    for file in [&audio, &chapters, &tagged] {
        let original = facts(file);
        let with_tag = [prefix.as_slice(), file].concat();
        let mut source = Cursor::new(&with_tag);
        source.set_position(prefix.len() as u64);
        let result = read(&mut source, Some("m4a")).expect("after prefix");
        assert_eq!(result.format_name, original.format_name);
        assert_eq!(result.channels, original.channels);
        assert_eq!(result.sample_rate, original.sample_rate);
        assert_eq!(result.duration_secs, original.duration_secs);
        assert_eq!(result.chapters.len(), original.chapters.len());
        assert_eq!(result.tag_records.len(), original.tag_records.len());
        if let Some(first) = result.chapters.first() {
            assert_eq!(first.title.as_deref(), Some("First"));
        }
    }
}

#[test]
fn tag_only_movies_accept_external_footers_but_reject_broken_boxes() {
    let mut file = mp4_file();
    let original = facts(&file);
    let trailer = file.len();
    file.extend_from_slice(b"TAG");
    file.resize(trailer + 128, 0);
    assert_eq!(facts(&file).tag_records.len(), original.tag_records.len());
    // Break the ID3v1 signature. The same oversized root box is now malformed.
    file[trailer] = b'X';
    assert!(read(&mut Cursor::new(file), None).is_err());
}

#[test]
fn codec_labels_survive_when_playback_does_not_support_the_sample_entry() {
    let description = |tag: &[u8; 4], extra: &[u8]| {
        let entry = iso::sound(tag, None, extra);
        return [&[0, 0, 0, 0, 0, 0, 0, 1][..], &entry].concat();
    };
    for (kind, label) in [
        (b"ac-3", "AC-3"),
        (b"ima4", "IMA ADPCM"),
        (b"alaw", "A-law"),
        (b"ulaw", "mu-law"),
    ] {
        let mut result = AudioFileFacts::default();
        let name = super::other::read(&mut result, &description(kind, &[])).expect("entry");
        assert_eq!(name, Some(label));
        assert_eq!(result.channels, Some(2));
        assert_eq!(result.sample_rate, Some(48_000));
    }
    for (tag, bits, float) in [(b"ipcm", 24, false), (b"fpcm", 32, true)] {
        let config = atom(b"pcmC", &[0, 0, 0, 0, 0, bits]);
        let mut result = AudioFileFacts::default();
        assert_eq!(
            super::other::read(&mut result, &description(tag, &config)).expect("PCM"),
            Some("PCM")
        );
        assert_eq!(result.bits_per_sample, Some(u32::from(bits)));
        assert_eq!(result.float_bits, float);
        assert_eq!(
            result.sound_bit_rate_bps,
            Some(48_000 * 2 * u64::from(bits))
        );
    }
}

#[test]
fn quicktime_and_mp4_details_use_the_encoded_layout() {
    for case in iso::cases() {
        let found = facts(&case.bytes);
        let (codec, depth) = match case.name {
            "MOV AAC" => ("AAC", None),
            "MOV MP3" | "MP4 MP3" => ("MP3", None),
            "MP4 FLAC" => ("FLAC", Some(16)),
            "MOV sowt" | "MOV twos" => ("PCM", Some(16)),
            "MOV in24" => ("PCM", Some(24)),
            "MOV fl32" => ("PCM", Some(32)),
            _ => panic!("unexpected case"),
        };
        assert!(!case.source.is_empty());
        assert_eq!(found.format_name, format!("{codec} in MP4"));
        assert_eq!(found.sample_rate, Some(48_000));
        assert_eq!(found.channels, Some(2));
        assert_eq!(found.bits_per_sample, depth);
        assert_eq!(found.float_bits, case.name == "MOV fl32");
        if codec == "PCM" {
            assert_eq!(
                found.sound_bit_rate_bps,
                depth.map(|bits| return u64::from(bits) * 48_000 * 2)
            );
        }
    }
}

#[test]
fn the_first_mpeg_header_disambiguates_the_shared_audio_object_type() {
    let mut bytes = iso::cases()
        .into_iter()
        .find(|case| return case.name == "MP4 MP3")
        .expect("MP4")
        .bytes;
    let media = bytes
        .windows(4)
        .position(|part| return part == b"mdat")
        .expect("audio data")
        + 4;
    // Both MPEG-1 tracks use object type 0x6b. Swap only the first header.
    let layer2 = include_bytes!("../../../music-player/desktop-app/fixture/tone.mp2");
    bytes[media..media + 4].copy_from_slice(&layer2[..4]);
    assert_eq!(facts(&bytes).format_name, "MP2 in MP4");
    // A chunk offset pointing at the movie header must never be followed.
    let offset = bytes
        .windows(4)
        .position(|part| return part == b"stco")
        .expect("chunk table")
        + 12;
    bytes[offset..offset + 4].fill(0);
    assert_eq!(facts(&bytes).format_name, "MPEG audio in MP4");
}

fn words(
    tag: &[u8; 4],
    values: &[u32],
) -> Vec<u8> {
    let bytes = values
        .iter()
        .flat_map(|n| return n.to_be_bytes())
        .collect::<Vec<_>>();
    return atom(tag, &bytes);
}

fn text(
    kind: u32,
    value: &[u8],
) -> Vec<u8> {
    return atom(b"data", &[&kind.to_be_bytes()[..], &[0; 4], value].concat());
}

fn init(extra: &[u8]) -> Vec<u8> {
    let head = words(b"mvhd", &[0, 0, 0, 1000, 1200]);
    return atom(b"moov", &[&head[..], extra].concat());
}

fn brand() -> Vec<u8> {
    return atom(b"ftyp", b"M4A \0\0\0\0");
}

#[test]
fn movie_sound_dimensions_and_static_cover_are_read_without_decoding() {
    let picture = facts(include_bytes!(
        "../../../music-player/desktop-app/fixture/tone-cover.m4a"
    ));
    assert_eq!(picture.format_name, "AAC in MP4");
    assert_eq!(picture.sample_rate, Some(48_000));
    assert_eq!(picture.channels, Some(2));
    assert!(!picture.has_moving_picture);
    assert_eq!(picture.pictures.len(), 1);
    let image = &picture.pictures[0];
    assert_eq!(
        (image.kind.as_str(), image.format.as_str()),
        ("Front cover", "PNG")
    );
    assert_eq!((image.width, image.height), (Some(64), Some(64)));
    let he = facts(include_bytes!(
        "../../../music-player/desktop-app/fixture/ticks.he-aac-v2.m4a"
    ));
    assert_eq!((he.channels, he.sample_rate), (Some(2), Some(48_000)));
    // The movie list is empty. This UTF-8 field is attached to the sound track.
    assert!(he.tag_records.iter().any(|tag| {
        return tag.raw_key == "©des" && tag.raw_text == "audiotest wave";
    }));
    let alac = facts(include_bytes!(
        "../../../music-player/desktop-app/fixture/seek.alac.m4a"
    ));
    assert_eq!(alac.format_name, "ALAC in MP4");
    assert_eq!(alac.bits_per_sample, Some(24));
    assert_eq!(alac.channels, Some(1));
    let opus = facts(include_bytes!(
        "../../../music-player/desktop-app/fixture/tone-opus.mp4"
    ));
    assert_eq!(opus.format_name, "Opus in MP4");
    assert_eq!(opus.sample_rate, Some(48_000));
}

#[test]
fn freeform_numeric_utf16_keyed_and_unknown_tags_survive_without_a_sound_track() {
    let simple = facts(&mp4_file());
    assert_eq!(simple.format_name, "MP4");
    assert!(
        simple
            .tag_records
            .iter()
            .any(|tag| return tag.raw_text == "Mp4 Song" && tag.standard.is_some())
    );
    let mean = atom(b"mean", b"\0\0\0\0com.apple.iTunes");
    let name = atom(b"name", b"\0\0\0\0MusicBrainz Track Id");
    let indexed = atom(&1_u32.to_be_bytes(), &text(1, b"Key value"));
    let keys = atom(
        b"keys",
        &[&[0, 0, 0, 0, 0, 0, 0, 1][..], &atom(b"mdta", b"FOO")].concat(),
    );
    let entries = [
        atom(b"----", &[mean, name, text(1, b"name")].concat()),
        atom(b"\xa9nam", &text(2, &[0xfe, 0xff, 0, 65, 0, 66])),
        atom(b"\xa9enc", &text(1, b"Encoded by")),
        atom(b"disk", &text(0, &[0, 0, 0, 1, 0, 2])),
        atom(b"tmpo", &text(21, &130_i16.to_be_bytes())),
        atom(b"gnre", &text(0, &14_u16.to_be_bytes())),
        atom(b"blah", &[text(21, &[255]), text(22, &[255])].concat()),
        atom(b"flot", &text(23, &0.5_f32.to_be_bytes())),
        atom(b"dble", &text(24, &1.5_f64.to_be_bytes())),
        indexed,
    ]
    .concat();
    let metadata = atom(
        b"meta",
        &[vec![0; 4], keys, atom(b"ilst", &entries)].concat(),
    );
    let result = facts(&[brand(), init(&metadata)].concat());
    let values = result
        .tag_records
        .iter()
        .map(|tag| return tag.raw_text.as_str())
        .collect::<Vec<_>>();
    for expected in [
        "name",
        "AB",
        "Encoded by",
        "1",
        "2",
        "130",
        "Pop",
        "-1",
        "255",
        "0.5",
        "1.5",
        "Key value",
    ] {
        assert!(
            values.contains(&expected),
            "{expected} missing from {values:?}"
        );
    }
    assert!(
        result
            .tag_records
            .iter()
            .any(|tag| return tag.raw_key == "FOO")
    );
}

/// Build an audio track that references a chapter text track.
/// Positions,
/// rates and sample widths follow FFmpeg's two-chapter remux
/// of seek.alac.m4a with the disable_chpl flag.
fn chapter_movie(nero: bool) -> Vec<u8> {
    let file_type = brand();
    let payload = atom(b"mdat", b"\0\x05First\0\x06Finish");
    let start = (file_type.len() + HEAD) as u32;
    let handler = |kind: &[u8; 4]| return atom(b"hdlr", &[&[0; 8][..], kind].concat());
    let video = atom(b"trak", &atom(b"mdia", &handler(b"vide")));
    let references = atom(b"tref", &words(b"chap", &[2]));
    let sound = atom(
        b"trak",
        &[references, atom(b"mdia", &handler(b"soun"))].concat(),
    );
    let reference = atom(
        b"dinf",
        &atom(
            b"dref",
            &[&[0, 0, 0, 0, 0, 0, 0, 1][..], &words(b"url ", &[1])].concat(),
        ),
    );
    let table = atom(
        b"stbl",
        &[
            atom(
                b"stsd",
                &[&[0, 0, 0, 0, 0, 0, 0, 1][..], &atom(b"text", &[])].concat(),
            ),
            words(b"stts", &[0, 2, 1, 11_025, 1, 15_435]),
            words(b"stsz", &[0, 0, 2, 7, 8]),
            words(b"stco", &[0, 1, start]),
            words(b"stsc", &[0, 1, 1, 2, 1]),
        ]
        .concat(),
    );
    let info = atom(b"minf", &[reference, table].concat());
    let media = atom(
        b"mdia",
        &[
            words(b"mdhd", &[0, 0, 0, 22_050, 26_460]),
            handler(b"text"),
            info,
        ]
        .concat(),
    );
    let titles = atom(b"trak", &[words(b"tkhd", &[0, 0, 0, 2]), media].concat());
    let mut parts = vec![sound, video, titles];
    if nero {
        let list = [
            &[1, 0, 0, 0, 0, 0, 0, 0, 2][..],
            &0_u64.to_be_bytes(),
            b"\x05First",
            &5_000_000_u64.to_be_bytes(),
            b"\x06Finish",
        ]
        .concat();
        parts.push(atom(b"udta", &atom(b"chpl", &list)));
    }
    return [file_type, payload, init(&parts.concat())].concat();
}

#[test]
fn both_chapter_encodings_and_video_survive_without_duplicate_rows() {
    for nero in [false, true] {
        let result = facts(&chapter_movie(nero));
        assert!(result.has_moving_picture);
        assert_eq!(result.chapters.len(), 2);
        assert_eq!(result.chapters[0].title.as_deref(), Some("First"));
        assert_eq!(result.chapters[1].title.as_deref(), Some("Finish"));
        assert_eq!(result.chapters[1].start_secs, 0.5);
        assert_eq!(result.duration_secs, Some(1.2));
    }
}

/// Stop the test at the first read of payload or padding.
struct Limited<'a> {
    bytes: Cursor<&'a [u8]>,
    left: usize,
}

impl Read for Limited<'_> {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        self.left = self
            .left
            .checked_sub(buffer.len())
            .ok_or(ErrorKind::WouldBlock)?;
        return self.bytes.read(buffer);
    }
}

impl Seek for Limited<'_> {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        return self.bytes.seek(to);
    }
}

#[test]
fn the_range_reader_skips_large_padding_and_returns_io_errors() {
    let padding = atom(b"free", &vec![0; MAX_TAG_TEXT_BYTES]);
    let bytes = [brand(), init(&padding)].concat();
    let mut input = Limited {
        bytes: Cursor::new(&bytes),
        left: bytes.len() - MAX_TAG_TEXT_BYTES,
    };
    let result = read(&mut input, None).expect("read movie without padding");
    assert_eq!(result.duration_secs, Some(1.2));
    // The reader skips both free space and the brand payload. The remaining
    // budget pays for exactly the first header on the second probe.
    assert_eq!(input.left, brand().len() - HEAD);
    input.rewind().expect("position at ftyp for a second probe");
    assert_eq!(
        read(&mut input, None).expect_err("cancelled").kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(input.left, 0);
    for bad in [
        b"".as_slice(),
        &bytes[..HEAD - 1],
        &bytes[..bytes.len() - 1],
    ] {
        assert!(read(&mut Cursor::new(bad), None).is_err());
    }
}
