//! Controls for the inotify watch on a held commit's locks and branch.
use super::*;

fn event_of(name: &[u8]) -> Vec<u8> {
    let name_len: u32 = u32::try_from(name.len() + 1).expect("a short name");
    let mut event: Vec<u8> = vec![
        0;
        std::mem::size_of::<libc::inotify_event>()
            + usize::try_from(name_len).expect("a short name")
    ];
    event[0..4].copy_from_slice(&1i32.to_ne_bytes());
    event[4..8].copy_from_slice(&libc::IN_DELETE.to_ne_bytes());
    event[12..16].copy_from_slice(&name_len.to_ne_bytes());
    event[16..16 + name.len()].copy_from_slice(name);
    return event;
}

fn watch_with_names(names: &[&[u8]]) -> HeldWatch {
    let descriptor: i32 = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
    assert!(descriptor >= 0, "inotify starts");
    return HeldWatch {
        descriptor: unsafe { OwnedFd::from_raw_fd(descriptor) },
        names_by_descriptor: HashMap::from([(
            1,
            names.iter().map(|name| return name.to_vec()).collect(),
        )]),
    };
}

#[test]
fn an_event_of_a_lock_name_or_the_watch_ending_is_a_change() {
    assert!(parse_events(event_of(b"main.lock").as_slice()).len() == 1);
}

#[test]
fn a_lock_ends_no_name_of_its_own() {
    let watch: HeldWatch = watch_with_names(&[b"index.lock", b"main"]);
    assert!(
        !watch.arrived(event_of(b"another-session.lock").as_slice()),
        "a lock of another program starts nothing"
    );
    assert!(
        watch.arrived(event_of(b"index.lock").as_slice()),
        "this record's index lock wakes the service"
    );
    assert!(
        watch.arrived(event_of(b"main").as_slice()),
        "this record's branch wakes the service"
    );
    let mut ending: Vec<u8> = event_of(b"main");
    ending[4..8].copy_from_slice(&libc::IN_IGNORED.to_ne_bytes());
    assert!(
        watch.arrived(ending.as_slice()),
        "the watch ending wakes the service"
    );
}
