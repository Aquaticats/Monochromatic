//! Tests for the recorder's refusal to record into a non-empty directory.

use std::path::PathBuf;

use super::prepare_capture_directory;

/// A disposable directory removed at the end of the test.
struct Scratch {
    /// Directory this test prepares and records into.
    directory: PathBuf,
}

impl Scratch {
    /// Create an empty directory named after the test inside the test scratch root.
    fn new(name: &str) -> Scratch {
        let directory = crate::test_scratch::scratch_root()
            .join(format!("recorder-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        return Scratch {
            directory,
        };
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// A missing or empty directory is accepted,
///  and its creation leaves it empty for the encoder workers.
#[test]
fn an_empty_capture_directory_is_accepted() {
    let scratch = Scratch::new("empty");
    prepare_capture_directory(&scratch.directory).expect("preparing a missing directory");
    let entries: Vec<_> = std::fs::read_dir(&scratch.directory)
        .expect("listing the prepared directory")
        .collect();
    assert!(entries.is_empty());
    prepare_capture_directory(&scratch.directory).expect("preparing an existing empty directory");
}

/// A directory that already holds an earlier recording's frame is refused,
///  and that frame is left untouched.
#[test]
fn a_directory_holding_a_frame_is_refused_and_the_frame_is_kept() {
    let scratch = Scratch::new("existing-frame");
    std::fs::create_dir_all(&scratch.directory).expect("creating the capture directory");
    let frame = scratch.directory.join("frame-00000000.png");
    std::fs::write(&frame, b"first recording").expect("writing the earlier frame");
    let error = prepare_capture_directory(&scratch.directory).expect_err("recording over a frame");
    let message = format!("{error:#}");
    assert!(
        message.contains(&scratch.directory.display().to_string()),
        "{message}"
    );
    assert!(message.contains("not empty"), "{message}");
    assert!(message.contains("frame-00000000.png"), "{message}");
    assert_eq!(
        std::fs::read(&frame).expect("reading the earlier frame"),
        b"first recording"
    );
}
