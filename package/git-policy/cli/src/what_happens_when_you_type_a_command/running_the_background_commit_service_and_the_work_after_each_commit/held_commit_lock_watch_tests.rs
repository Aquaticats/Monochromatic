//! Controls for the inotify watch on a held commit's locks and branch.
use super::*;

#[test]
fn an_event_of_a_lock_name_or_the_watch_ending_is_a_change() {
    let mut event: Vec<u8> = vec![0; std::mem::size_of::<libc::inotify_event>() + 8];
    event[4..8].copy_from_slice(&libc::IN_DELETE.to_ne_bytes());
    event[12..16].copy_from_slice(&8u32.to_ne_bytes());
    event[16..21].copy_from_slice(b"main.");
    event[21..26].copy_from_slice(b"lock\0");
    assert!(parse_events(event.as_slice()).len() == 1);
}
