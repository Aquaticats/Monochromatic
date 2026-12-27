//! What is refused,
//! what fails and what hangs:
//! none of it writes outside the folders,
//! leaves half of anything or stops the notification.

use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use super::of_a_test::*;
use crate::linux::channel_folders::ChannelFolders;
use crate::linux::config_lock::ConfigLock;
use crate::linux::recording_server::{
    Arrived,
    PrivateBus,
};
use crate::what_every_system_shares::notice::{
    Channel,
    Notice,
};
use monochromatic_waiting_in_tests::{
    A_HANG,
    hold_to_the_limit,
};

#[test]
fn a_name_that_would_leave_the_folder_or_break_the_file_is_refused_before_anything_is_written() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let (_service, calls, arrivals) = bus.serve_as_plasma(person.channel_file("unwatched"));
    let hostile = [
        "",
        ".",
        "..",
        ".hidden",
        "-option",
        "../escape",
        "a/b",
        "/etc/passwd",
        "a\\b",
        "a[b",
        "a]b",
        "[$i]",
        "$i",
        "a=b",
        "a b",
        " a",
        "a\nb",
        "a\rb",
        "a\tb",
        "a\0b",
        "a\u{1d}b",
        "a;b",
        "a$(b)",
        "zażółć",
    ];

    for name in hostile {
        post(&bus, person.folders(), &quiet(name));
        assert!(person.has_nothing(), "something was written for {name:?}");
    }

    // Each notification was posted all the same, without a channel.
    let recorded = calls.lock().expect("the recorded calls lock");
    assert_eq!(recorded.len(), hostile.len());
    assert!(recorded.iter().all(|call| return call.channel.is_none()));
    let seen = arrivals.lock().expect("the arrivals lock");
    assert!(!seen.contains(&Arrived::ServerInformationAsked), "{seen:?}");
}

/// Whether the folder of channel files holds nothing,
/// or is not there.
fn no_channel_file_or_leftover(person: &APerson) -> bool {
    return match std::fs::read_dir(person.folder().join("data/knotifications6")) {
        Ok(mut entries) => entries.next().is_none(),
        Err(_) => true,
    };
}

/// KConfig's lock of the person's `plasmanotifyrc`,
/// taken as Qt takes it:
/// a new file,
/// held with `flock`.
fn lock_as_kconfig_takes_it(person: &APerson) -> (std::fs::File, PathBuf) {
    std::fs::create_dir_all(person.folder().join("config")).expect("the folder is made");
    let path = person.folder().join("config/plasmanotifyrc.lock");
    let file = std::fs::File::create_new(&path).expect("nobody holds the lock");
    file.try_lock().expect("the new file is locked");
    return (file, path);
}

#[test]
fn a_lock_another_writer_holds_is_waited_for_no_longer_than_the_longest_wait() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.waiting");
    let (_service, calls, _arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));
    let (held, path) = lock_as_kconfig_takes_it(&person);
    let longest_wait = Duration::from_secs(1);

    let folders = ChannelFolders {
        longest_wait,
        ..person.folders()
    };
    let waiting_channel = channel.clone();
    let (ended_sender, ended) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        let began = Instant::now();
        post(&bus, folders, &waiting_channel);
        let took = began.elapsed();
        let _ = ended_sender.send(took);
        return bus;
    });
    let took = ended
        .recv_timeout(A_HANG)
        .expect("the post ends at the longest wait while another writer holds the lock");
    let shared_bus = handle.join().expect("the post's thread ends");

    assert!(took >= longest_wait, "{took:?}");
    hold_to_the_limit(
        took,
        longest_wait * 10,
        "a post waiting for another writer's lock",
    );
    assert!(
        no_channel_file_or_leftover(&person),
        "without its switch the channel does not exist yet"
    );
    assert!(path.exists(), "the other writer's lock is left alone");
    assert_eq!(calls.lock().expect("the recorded calls lock").len(), 1);

    // The other writer is done, and the next post creates the channel.
    drop(held);
    std::fs::remove_file(&path).expect("the lock is given up");
    post(&shared_bus, person.folders(), &channel);
    assert!(person.channel_file(&channel.name).exists());
    assert_eq!(
        person.switches(),
        "[Services][org.example.waiting]\nShowPopups=false\n"
    );
    assert!(!path.exists(), "the crate gave the lock up");
}

#[test]
fn a_lock_left_behind_by_a_writer_that_is_gone_is_removed() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.after-a-crash");
    let (_service, _calls, _arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));
    let (held, path) = lock_as_kconfig_takes_it(&person);
    // A writer that was killed leaves the file and holds nothing; Qt calls such a lock stale after 30 seconds.
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(60);
    held.set_modified(long_ago).expect("the age is set");
    drop(held);

    post(&bus, person.folders(), &channel);

    assert!(person.channel_file(&channel.name).exists());
    assert_eq!(
        person.switches(),
        "[Services][org.example.after-a-crash]\nShowPopups=false\n"
    );
    assert!(!path.exists());
}

/// Whether `program` is still running after `wait`.
fn still_runs_after(
    program: &mut std::process::Child,
    wait: Duration,
) -> bool {
    std::thread::sleep(wait);
    return program.try_wait().expect("the program's state").is_none();
}

#[test]
fn kde_waits_for_the_lock_the_crate_takes() {
    let person = APerson::new();
    // Each write changes the value: KDE saves, and locks, only what differs.
    let write = |value: &str| {
        return person
            .program("kwriteconfig6")
            .args([
                "--file",
                "plasmanotifyrc",
                "--group",
                "Services",
                "--group",
                "x",
                "--key",
                "ShowPopups",
                value,
            ])
            .spawn()
            .expect("kwriteconfig6 is installed for the channel tests");
    };
    // How long one write takes with nobody in the way.
    let began = Instant::now();
    assert!(write("true").wait().expect("it ends").success());
    let unhindered = began.elapsed();

    let lock = ConfigLock::take(
        &person.folder().join("config/plasmanotifyrc"),
        Instant::now() + A_HANG,
    )
    .expect("the lock is free");
    let held = person.switches();
    let mut second = write("false");
    assert!(
        still_runs_after(&mut second, unhindered * 5 + Duration::from_secs(1)),
        "KDE did not wait"
    );
    assert_eq!(
        person.switches(),
        held,
        "KDE wrote while the crate held the lock"
    );
    drop(lock);
    assert!(second.wait().expect("it ends").success());
    assert_ne!(person.switches(), held, "KDE wrote once the lock was free");
}

/// Closes `folder` for writing and opens it again around `work`.
fn while_closed_for_writing(
    folder: &Path,
    work: impl FnOnce(),
) {
    std::fs::create_dir_all(folder).expect("the folder is made");
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o555))
        .expect("it is closed for writing");
    work();
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o755))
        .expect("it is opened again");
}

#[test]
fn a_folder_that_takes_no_file_leaves_no_half_and_never_stops_the_notification() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = quiet("org.example.unwritable");
    let (_service, calls, _arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));

    // A switch without a file would hide the notification from the history too, so none is written.
    while_closed_for_writing(&person.folder().join("data/knotifications6"), || {
        post(&bus, person.folders(), &channel);
    });
    assert!(!person.folder().join("config").exists());

    // Without its switch the channel does not exist yet, so the next post tries again.
    while_closed_for_writing(&person.folder().join("config"), || {
        post(&bus, person.folders(), &channel);
    });
    assert!(no_channel_file_or_leftover(&person));

    // A data folder that is a file: nothing can be read there, so nothing is done.
    let not_a_folder = person.folder().join("a-file");
    std::fs::write(&not_a_folder, "").expect("a file is written");
    post(
        &bus,
        ChannelFolders {
            data: not_a_folder,
            ..person.folders()
        },
        &channel,
    );
    assert_eq!(person.switches(), "");
    assert_eq!(calls.lock().expect("the recorded calls lock").len(), 3);
}

/// The middle value of some times.
fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    return times[times.len() / 2];
}

#[test]
fn a_channel_that_is_there_adds_little_to_a_post() {
    let person = APerson::new();
    let bus = PrivateBus::start();
    let channel = Channel {
        starts_without_pop_up: false,
        ..quiet("org.example.there")
    };
    let (_service, _calls, arrivals) = bus.serve_as_plasma(person.channel_file(&channel.name));
    let mut poster = poster(&bus, person.folders());
    poster
        .post(&notice(Some(channel.clone())), None)
        .expect("the channel is created");
    arrivals.lock().expect("the arrivals lock").clear();
    let mut times_without = Vec::new();
    let mut times_with = Vec::new();
    let mut timed = |notice_of_one: &Notice| {
        let began = Instant::now();
        poster.post(notice_of_one, None).expect("posted");
        return began.elapsed();
    };

    // The two take turns, so a busy computer slows both alike.
    for _ in 0..40 {
        times_without.push(timed(&notice(None)));
        times_with.push(timed(&notice(Some(channel.clone()))));
    }

    let (without, with) = (median(times_without), median(times_with));
    println!("median of 40 turns: without a channel {without:?}, with one that is there {with:?}");
    hold_to_the_limit(
        with,
        without * 3,
        "a post with a channel that is there against one without",
    );
    let seen = arrivals.lock().expect("the arrivals lock");
    assert!(
        !seen.contains(&Arrived::ServerInformationAsked),
        "the server is not asked for a channel that is there"
    );
}
