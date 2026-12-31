//! Check pipe replay,
//! cancellation,
//! progress and memory using real public
//! player inputs.
//! No operating-system seek on the provider is permitted.

use super::{
    MediaSource,
    REPLAY_BYTES,
    Window,
    prepare,
};
use crate::playback::{
    Access,
    Opened,
};
use std::{
    fs::File,
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    sync::{
        Arc,
        atomic::{
            AtomicBool,
            Ordering,
        },
    },
};

struct Provider {
    bytes: Cursor<Vec<u8>>,
    paused: Arc<AtomicBool>,
}

impl MediaSource for Provider {
    fn is_seekable(&self) -> bool {
        return false;
    }
    fn byte_len(&self) -> Option<u64> {
        return None;
    }
}

impl Seek for Provider {
    fn seek(
        &mut self,
        _: SeekFrom,
    ) -> io::Result<u64> {
        panic!("seek on a pipe");
    }
}

impl Read for Provider {
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        if self.paused.load(Ordering::Acquire) {
            return Err(ErrorKind::WouldBlock.into());
        }
        return self.bytes.read(output);
    }
}

fn pipe(
    bytes: Vec<u8>,
    paused: Arc<AtomicBool>,
) -> Box<dyn MediaSource> {
    return Box::new(Provider {
        bytes: Cursor::new(bytes),
        paused,
    });
}

#[test]
fn regular_files_and_memory_preserve_length_and_access_mode() {
    let file = File::open(file!()).expect("current source file");
    let length = file.metadata().expect("metadata").len();
    let (regular, complete) = prepare(Box::new(file), false);
    assert!(regular.is_seekable() && complete == Access::Complete);
    assert_eq!(regular.byte_len(), Some(length));
    let bytes = include_bytes!("source_tests.rs");
    let (memory, held) = prepare(Box::new(Cursor::new(bytes)), true);
    assert!(memory.is_seekable() && held == Access::Held);
    assert_eq!(memory.byte_len(), Some(length));
}

#[test]
fn pipe_replays_its_window_across_wraps_without_reading_ahead() {
    let paused = Arc::new(AtomicBool::new(false));
    let bytes: Vec<u8> = (0..3 * REPLAY_BYTES)
        .map(|position| return (position ^ (position >> u8::BITS)) as u8)
        .collect();
    let mut source = Window::new(pipe(bytes.clone(), paused.clone()));
    assert!(!source.is_seekable());
    assert_eq!(source.byte_len(), None);
    assert_eq!(source.read(&mut []).expect("empty"), 0);
    assert_eq!(
        source
            .seek(SeekFrom::End(0))
            .expect_err("unknown tail")
            .kind(),
        ErrorKind::Unsupported
    );
    assert!(source.seek(SeekFrom::Current(-1)).is_err());
    let half = REPLAY_BYTES / 2;
    let mut first = vec![0; REPLAY_BYTES];
    source.read_exact(&mut first).expect("window");
    source.read_exact(&mut first[..half]).expect("wrap");
    paused.store(true, Ordering::Release);
    assert!(source.seek(SeekFrom::Start((half - 1) as u64)).is_err());
    source
        .seek(SeekFrom::Start(half as u64))
        .expect("oldest cached");
    source
        .read_exact(&mut first)
        .expect("replay before provider resumes");
    assert_eq!(first, bytes[half..half + REPLAY_BYTES]);
    source
        .seek(SeekFrom::Start((2 * REPLAY_BYTES) as u64))
        .expect("defer skip");
    assert_eq!(
        source.read(&mut first).expect_err("cancel").kind(),
        ErrorKind::WouldBlock
    );
    paused.store(false, Ordering::Release);
    source.read_exact(&mut first).expect("retry");
    assert_eq!(first, bytes[2 * REPLAY_BYTES..]);
    assert_eq!(source.read(&mut first).expect("eof"), 0);
    assert_eq!(source.byte_len(), Some(bytes.len() as u64));
    assert_eq!(
        source.seek(SeekFrom::End(-1)).expect("final byte"),
        bytes.len() as u64 - 1
    );
    source.read_exact(&mut first[..1]).expect("cached byte");
    assert_eq!(first[0], bytes[bytes.len() - 1]);
    source.seek(SeekFrom::End(1)).expect("past end");
    assert_eq!(source.read(&mut first).expect("eof"), 0);
    assert_eq!(source.bytes.len(), REPLAY_BYTES);
    assert_eq!(source.bytes.capacity(), REPLAY_BYTES);
}

#[test]
fn provider_playback_matches_the_file_and_rewinds_a_short_track() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../music-player/desktop-app/fixture");
    for name in [
        "tone.wav",
        "tone.mp3",
        "tone.flac",
        "tone.ogg",
        "tone.opus",
        "tone.mka",
        "tone.alac.m4a",
    ] {
        let bytes = std::fs::read(base.join(name)).expect("fixture");
        let (input, access) = prepare(pipe(bytes.clone(), Arc::new(AtomicBool::new(false))), false);
        assert!(access == Access::Held);
        let Opened::Ready(mut stream) = Opened::open(input, access).expect("pipe") else {
            panic!("unclaimed {name}");
        };
        let Opened::Ready(mut file) = Opened::open(Cursor::new(bytes), Access::Held).expect("file")
        else {
            panic!("unclaimed {name}");
        };
        let mut samples = 0;
        loop {
            let expected = file.next_chunk().expect("regular audio");
            let heard = stream.next_chunk().expect("pipe audio");
            assert_eq!(heard, expected, "{name}");
            if heard.is_empty() {
                break;
            }
            samples += heard.len();
        }
        assert!(samples > 0);
        stream.seek_seconds(0.0).expect("replay cached file");
        file.seek_seconds(0.0).expect("rewind");
        assert_eq!(
            stream.next_chunk().expect("again"),
            file.next_chunk().expect("first")
        );
    }
}
