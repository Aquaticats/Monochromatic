//! Bound actual reads and repositioning on files that used to make small
//! field reads expensive on a slow drive or Android content descriptor.

use crate::read_facts;
use std::{
    fs::File,
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
    path::Path,
};

/// Each request that reaches the backing handle counts once.
/// Position
/// queries also reach the drive wrapper unless the header reader tracks them.
struct Counted {
    file: File,
    reads: usize,
    seeks: usize,
    bytes: usize,
}

impl Read for Counted {
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        self.reads += 1;
        let count = self.file.read(output)?;
        self.bytes += count;
        return Ok(count);
    }
}

impl Seek for Counted {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        self.seeks += 1;
        return self.file.seek(to);
    }
}

/// Operations and bytes measured on the same fixture in the previous
/// player.
/// Operations include its file length and seekability queries.
#[test]
fn file_headers_stay_within_the_previous_storage_request_counts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    for (name, requests, bytes) in [
        ("seek.mp3", 9, 1_196),
        ("seek-8khz.mp3", 9, 1_196),
        ("tone.mp3", 9, 1_196),
        ("seek.wav", 16, 1_212),
        ("tone.wav", 19, 1_246),
        ("invented-ima-adpcm-3bits.wav", 21, 1_254),
        ("loud-32-bit-mid-side.flac", 12, 15_532),
        ("tone-cover.flac", 12, 12_800),
        ("tone-alac.caf", 18, 5_923),
    ] {
        let mut input = Counted {
            file: File::open(root.join(name)).expect("generated input"),
            reads: 0,
            seeks: 0,
            bytes: 0,
        };
        let facts = read_facts(&mut input, None).expect("file metadata");
        assert!(facts.audio_duration_secs().is_some(), "{name}");
        let calls = input.reads + input.seeks;
        assert!(
            calls <= requests,
            "{name} needed {calls} requests, previous {requests}"
        );
        assert!(
            input.bytes <= bytes,
            "{name} read {} bytes, previous {bytes}",
            input.bytes
        );
    }
}
