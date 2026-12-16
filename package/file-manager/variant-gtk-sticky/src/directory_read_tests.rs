// Unit tests for `crate::directory_read`. Exempt from require-rustdoc/max-lines because the file
// name ends in `_tests.rs`.

use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::thread::{
    self,
    ThreadId,
};
use std::time::Duration;

use file_manager::types::DirectorySnapshot;

use super::start_directory_read_with;

/// Upper bound for a reader waiting for the test's release signal;
///  only a synchronous read reaches this wait,
///  and it ends quickly so the assertion reports the wrong thread.
const RELEASE_TIMEOUT: Duration = Duration::from_millis(500);

#[test]
fn directory_read_runs_on_a_worker_thread() {
    let caller = thread::current().id();
    let read_thread: Arc<Mutex<Option<ThreadId>>> = Arc::new(Mutex::new(None));
    let reader_record = read_thread.clone();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let path = PathBuf::from("/fixture/directory");

    let receiver = start_directory_read_with(
        path.clone(),
        move |owned_path| {
            *reader_record.lock().expect("thread id lock") = Some(thread::current().id());
            let _ = release_rx.recv_timeout(RELEASE_TIMEOUT);
            return Ok(DirectorySnapshot {
                path: owned_path,
                generation: 7,
                entries: Vec::new(),
            });
        },
    );
    let _ = release_tx.send(());
    let result = receiver
        .recv_blocking()
        .expect("worker sends a result")
        .expect("worker read succeeds");

    assert_eq!(result.path, path);
    assert_eq!(result.generation, 7);
    assert!(
        read_thread.lock().expect("thread id lock").is_some(),
        "worker recorded the thread that ran the read"
    );
    assert_ne!(*read_thread.lock().expect("thread id lock"), Some(caller));
}
