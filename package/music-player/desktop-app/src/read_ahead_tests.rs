//! The held files of the desktop player,
//! over the committed fixtures.

/// Everything of the module under test.
use super::*;
/// The two openings compared.
use crate::decode::{
    Source,
    open,
    open_heard,
};
/// Moments and spans of time,
/// for waiting with an end.
use std::time::{
    Duration,
    Instant,
};

/// Waits until `done` answers true;
/// a test that would hang fails instead.
fn until(done: &mut dyn FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < end, "waited too long");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A committed fixture.
fn fixture(name: &str) -> PathBuf {
    return Path::new("fixture").join(name);
}

/// A copy of a fixture that a test may replace or remove.
fn copy(
    name: &str,
    tag: &str,
) -> PathBuf {
    let folder = crate::test_scratch::scratch_root().join(format!("mp-read-ahead-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let target = folder.join(name);
    std::fs::copy(fixture(name), &target).expect("copy the fixture");
    return target;
}

/// All sound of a source from where it stands,
/// and how it ended:
/// a file and its held copy must end alike,
/// also when they end with an error.
fn drain(source: &mut Box<dyn Source>) -> (Vec<f32>, Option<String>) {
    let mut all = Vec::new();
    loop {
        match source.next_chunk() {
            Ok(chunk) if chunk.is_empty() => return (all, None),
            Ok(chunk) => all.extend(chunk),
            Err(error) => return (all, Some(error.to_string())),
        }
    }
}

#[test]
fn every_fixture_sounds_the_same_from_memory_as_from_the_file() {
    let mut compared = 0;
    for entry in std::fs::read_dir("fixture").expect("fixtures") {
        let path = entry.expect("entry").path();
        // A copy, so that no other test's held file is joined.
        let name = path.file_name().expect("name").to_string_lossy().into_owned();
        let own = copy(&name, "same");
        let from_file = open(&own);
        let mut player = ReadAhead::default();
        let held = player.play(&own);
        let from_memory = open_heard(&own, held);
        let (mut file, mut memory) = match (from_file, from_memory) {
            (Ok(file), Ok(memory)) => (file, memory),
            (Err(file), Err(memory)) => {
                assert_eq!(file.to_string(), memory.to_string(), "{name}: the same refusal");
                continue;
            }
            (file, memory) => panic!("{name}: {:?} from the file, {:?} from memory", file.is_ok(), memory.is_ok()),
        };
        let expected = drain(&mut file);
        assert!(expected == drain(&mut memory), "{name}: from the start differs, the file ended with {:?}", expected.1);
        for secs in [0.5, 0.1, 1.5, 0.0] {
            let sought = file.seek(secs).is_ok();
            assert_eq!(sought, memory.seek(secs).is_ok(), "{name}: seek to {secs}");
            if sought {
                assert!(drain(&mut file) == drain(&mut memory), "{name}: after a seek to {secs}");
            }
        }
        compared += 1;
    }
    assert!(compared > 10, "compared {compared} fixtures");
}

#[test]
fn the_next_track_is_whole_before_it_is_asked_for_and_needs_no_drive_then() {
    let first = copy("tone.flac", "next");
    let second = copy("tone.mp3", "next");
    let mut player = ReadAhead::default();
    let playing = player.play(&first);
    until(&mut || return playing.is_whole());
    player.fetch_next(&second);
    let [_, next] = player.held();
    let (path, file) = next.expect("the next track is held");
    assert_eq!(path, second);
    until(&mut || return file.is_whole());
    std::fs::remove_file(&second).expect("take the file away");
    let held = player.play(&second);
    let mut source = open_heard(&second, held).expect("from memory alone");
    assert!(!drain(&mut source).0.is_empty());
    assert_eq!(source.readiness(), truepeak_core::read_ahead::Readiness::Ready);
}

#[test]
fn a_replaced_file_is_read_anew() {
    let path = copy("tone.wav", "replaced");
    let mut player = ReadAhead::default();
    let before = player.play(&path);
    until(&mut || return before.is_whole());
    let mut bytes = std::fs::read(&path).expect("read");
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    std::fs::write(&path, &bytes).expect("replace");
    assert!(join(&path).is_none(), "the old bytes are not joined");
    let after = player.play(&path);
    until(&mut || return after.is_whole());
    assert_eq!(after.held_bytes(), bytes.len());
}

#[test]
fn a_measurement_finds_the_held_bytes() {
    let path = copy("seek.mp3", "measure");
    let mut player = ReadAhead::default();
    let held = player.play(&path);
    until(&mut || return held.is_whole());
    let expected = crate::truepeak::resolve_current(&path).expect("estimate");
    // Without the file on the drive both measurements still answer: they use the held bytes.
    std::fs::remove_file(&path).expect("take the file away");
    assert_eq!(crate::truepeak::resolve_current(&path).expect("estimate").gain, expected.gain);
    assert!(crate::truepeak::resolve_full(&path).is_ok());
    player.clear();
    drop(held);
    assert!(join(&path).is_none(), "nobody holds it any more");
}
