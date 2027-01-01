//! Play each complete fixture directly and through a handle whose end is unavailable.
//! Compare every sample,
//! then rewind.
//! New audio fixtures join this check automatically.

use crate::playback::{
    Access,
    Opened,
};
use std::{
    fs,
    io::{
        self,
        Cursor,
        Read,
        Seek,
        SeekFrom,
    },
    path::Path,
    time::Instant,
};

/// What:
/// A source with readable data at known offsets but no usable file length.
/// Why:
/// The phone and the desktop can supply a handle without knowing its final size.
/// In TypeScript,
/// `class Held extends Cursor { get end() { throw new Error("unavailable") } }`.
struct Held(Cursor<Vec<u8>>);

impl Read for Held {
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> io::Result<usize> {
        return self.0.read(bytes);
    }
}

impl Seek for Held {
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        assert!(
            !matches!(position, SeekFrom::End(_)),
            "held reader queried the file length"
        );
        return self.0.seek(position);
    }
}

#[derive(Debug, PartialEq)]
struct Playback {
    rate: u32,
    channels: u16,
    samples: Vec<f32>,
}

/// What:
/// Exercise the interface available to a standalone Rust consumer through EOF.
/// Why:
/// Producing a first chunk alone does not check end padding or packet boundaries.
/// In TypeScript,
/// `const samples = drain(open(input, access)); checkRewind(samples)`.
fn play<R: Read + Seek>(
    input: R,
    access: Access,
) -> Option<Playback> {
    let Opened::Ready(mut track) = Opened::open(input, access).expect("probe") else {
        return None;
    };
    let rate = track.rate();
    let channels = track.channels();
    assert!(rate > 0 && channels > 0);
    let mut samples = track.next_chunk().expect("initial sound");
    let first = samples.len();
    assert!(first > 0);
    loop {
        let chunk = track.next_chunk().expect("next packet");
        if chunk.is_empty() {
            break;
        }
        assert!(chunk.len().is_multiple_of(usize::from(channels)));
        samples.extend(chunk);
    }
    assert!(samples.len().is_multiple_of(usize::from(channels)));
    assert!(samples.iter().all(|value| return value.is_finite()));
    track.seek_seconds(0.0).expect("rewind");
    assert_eq!(
        track.next_chunk().expect("restarted sound"),
        &samples[..first]
    );
    return Some(Playback {
        rate,
        channels,
        samples,
    });
}

#[test]
fn every_player_fixture_agrees_with_and_without_a_known_file_length() {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    let mut negatives = vec!["nosound.opus", "picture-only.mkv", "picture-only.webm"];
    let mut played = 0usize;
    for item in fs::read_dir(folder).expect("player fixture set") {
        let path = item.expect("fixture path").path();
        // The player leaves a folder of its own beside the songs of every folder somebody opens in it.
        if path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .expect("fixture")
            .to_str()
            .expect("UTF-8 name");
        let bytes = fs::read(&path).expect("read test file");
        let start = Instant::now();
        let complete = play(Cursor::new(&bytes), Access::Complete);
        let elapsed = start.elapsed();
        let held = play(Held(Cursor::new(bytes)), Access::Held);
        if let Some(index) = negatives.iter().position(|entry| return *entry == name) {
            assert!(
                complete.is_none() && held.is_none(),
                "unexpected sound in {name}"
            );
            negatives.swap_remove(index);
            continue;
        }
        let Some(expected) = complete else {
            panic!("unclaimed complete file {name}")
        };
        let Some(actual) = held else {
            panic!("unclaimed held file {name}")
        };
        assert_eq!(actual.rate, expected.rate, "{name} sample rate");
        assert_eq!(actual.channels, expected.channels, "{name} channel count");
        assert_eq!(
            actual.samples.len(),
            expected.samples.len(),
            "{name} sample count"
        );
        assert_eq!(
            actual
                .samples
                .iter()
                .zip(&expected.samples)
                .position(|(a, b)| return a.to_bits() != b.to_bits()),
            None,
            "{name} first differing sample"
        );
        eprintln!(
            "{name} played and rewound in {elapsed:?}, held source in {:?}",
            start.elapsed() - elapsed
        );
        played += 1;
    }
    assert!(played > 0 && negatives.is_empty());
    eprintln!("{played} playable files matched through EOF and rewind");
}
