// Unit tests for `crate::thumbs`. Exempt from require-rustdoc/max-lines because the file name ends
// in `_tests.rs`.

use std::collections::HashMap;
use std::path::{
    Path,
    PathBuf,
};

use super::register_waiter;

#[test]
fn a_failed_thumbnail_send_drops_the_waiting_pictures() {
    let (request_tx, request_rx) = async_channel::unbounded::<PathBuf>();
    drop(request_rx);
    let mut pending: HashMap<PathBuf, Vec<()>> = HashMap::new();
    let path = Path::new("/home/user/photo.png");
    register_waiter(&mut pending, &request_tx, path, ());
    assert!(pending.get(path).is_none());
}

#[test]
fn a_successful_thumbnail_send_keeps_the_waiters_and_sends_once() {
    let (request_tx, request_rx) = async_channel::unbounded::<PathBuf>();
    let mut pending: HashMap<PathBuf, Vec<()>> = HashMap::new();
    let path = Path::new("/home/user/photo.png");
    register_waiter(&mut pending, &request_tx, path, ());
    register_waiter(&mut pending, &request_tx, path, ());
    assert_eq!(pending.get(path).map(Vec::len), Some(2));
    assert_eq!(request_rx.try_recv().ok(), Some(path.to_path_buf()));
    assert!(request_rx.try_recv().is_err());
}
