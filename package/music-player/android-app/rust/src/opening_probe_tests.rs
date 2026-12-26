//! The look at a file before the playing track gives way to it.

use std::io::Seek;
use std::io::SeekFrom;
use std::io::Write;

use super::can_start;
use crate::engine_worker::test_output::wav_track;

// A file under the build folder holding these bytes, its name removed at once.
fn file_of(
    name: &str,
    bytes: &[u8],
) -> std::fs::File {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch");
    std::fs::create_dir_all(&folder).expect("the scratch folder is made");
    let path = folder.join(format!("{name}-{}", std::process::id()));
    let mut file = std::fs::File::options()
        .create(true)
        .truncate(true)
        .read(true)
        .write(true)
        .open(&path)
        .expect("the file is made");
    file.write_all(bytes).expect("the bytes are written");
    file.seek(SeekFrom::Start(0)).expect("the file is rewound");
    std::fs::remove_file(&path).expect("the name is removed");
    return file;
}

#[test]
fn a_track_can_start_and_is_left_at_its_beginning() {
    let track = wav_track(&[1000; 64]);
    let mut shared = track
        .try_clone()
        .expect("the file is shared, as the load shares it");

    assert!(can_start(track));
    assert_eq!(shared.stream_position().expect("the position"), 0);
}

#[test]
fn a_file_that_is_not_audio_cannot_start() {
    assert!(!can_start(file_of(
        "not-audio",
        b"this is a page of text, not a track\n"
    )));
}

#[test]
fn an_empty_file_cannot_start() {
    assert!(!can_start(file_of("empty", b"")));
}
