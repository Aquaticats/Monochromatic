//! macOS against a disk image each test makes,
//! attaches and detaches itself.
//! Ignored unless asked for (`cargo nextest run --run-ignored all`),
//! because it mounts and unmounts.
//! It touches no disk it did not make.

/// Import the watch and what it says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchVolume, type Notice } from './index.ts';
/// ```
use crate::{
    Notice,
    Watch,
    watch_volume,
};
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import running a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::Command;
/// Import lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Longer than any step takes.
const PATIENCE: Duration = Duration::from_secs(30);

/// Run a program and give back whether it succeeded and what it printed.
fn run(
    program: &str,
    arguments: &[&str],
) -> (bool, String) {
    let output = Command::new(program)
        .args(arguments)
        .output()
        .expect("the program starts");
    let mut said = String::from_utf8_lossy(&output.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&output.stderr));
    return (output.status.success(), said);
}

/// An attached disk image in a folder of its own;
/// dropping it detaches and removes it.
struct Image {
    /// The folder holding the image file.
    folder: PathBuf,
    /// The volume's device,
    /// such as `/dev/disk4`.
    device: String,
    /// Where it was first mounted.
    mount_point: PathBuf,
}

/// Clean up even when a test fails.
impl Drop for Image {
    /// Force is safe here:
    /// the image is the test's own.
    fn drop(&mut self) {
        let (detached, said) = run("hdiutil", &["detach", "-force", &self.device]);
        if !detached {
            tracing::warn!(said, "detach");
        }
        if std::fs::remove_dir_all(&self.folder).is_err() {
            tracing::warn!("the image folder stays");
        }
    }
}

/// Make and attach a small HFS+ image with one file on it.
fn image(label: &str) -> Image {
    // In the package's build folder, as the clippy rule asks: the system's temporary folder may be any device.
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-scratch")
        .join(format!("image-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let file = folder.join("image.dmg").display().to_string();
    let volume = format!("DUN{label}{}", std::process::id());
    let (made, said) = run(
        "hdiutil",
        &[
            "create", "-size", "20m", "-fs", "HFS+", "-volname", &volume, &file,
        ],
    );
    assert!(made, "{said}");
    let (attached, table) = run("hdiutil", &["attach", "-nobrowse", &file]);
    assert!(attached, "{table}");
    // What: `lines().find_map` gives the first line's answer that is not nothing.
    // Why: the line of the volume names its device first and its mount point last.
    let (device, mount_point) = table
        .lines()
        .find_map(|line| {
            let at = line.find("/Volumes/")?;
            let device = line.split_whitespace().next()?;
            return Some((device.to_string(), PathBuf::from(line[at..].trim_end())));
        })
        .expect("a mounted volume");
    std::fs::write(mount_point.join("song"), b"music").expect("a file on the image");
    return Image {
        folder,
        device,
        mount_point,
    };
}

/// The next notice.
fn next(watch: &Watch) -> Notice {
    return watch.next_notice_within(PATIENCE).expect("a notice");
}

/// Control without the crate:
/// a held file makes the unmount fail.
/// With the crate:
/// asked,
/// closed,
/// unmounted,
/// mounted again.
#[test]
#[ignore = "makes, unmounts and detaches a disk image"]
fn the_unmount_waits_for_the_word_that_all_is_closed() {
    let image = image("answered");
    let song = image.mount_point.join("song");
    let held = std::fs::File::open(&song).expect("opens");
    let (unmounted, said) = run("diskutil", &["unmount", &image.device]);
    assert!(!unmounted, "the control must be busy: {said}");
    let watch = watch_volume(&song, PATIENCE);
    // Registration is answered by the service a moment later.
    std::thread::sleep(Duration::from_secs(1));
    let device = image.device.clone();
    let unmount = std::thread::spawn(move || return run("diskutil", &["unmount", &device]));
    let Notice::UnmountRequested {
        answer,
        system_waits,
        ..
    } = next(&watch)
    else {
        panic!("expected a question");
    };
    assert!(system_waits);
    drop(held);
    let closed = Instant::now();
    answer.closed();
    let (unmounted_now, said_now) = unmount.join().expect("joins");
    assert!(unmounted_now, "{said_now}");
    assert!(matches!(next(&watch), Notice::Removed { .. }));
    println!("gone {:?} after the answer", closed.elapsed());
    let (mounted, mounting) = run("diskutil", &["mount", &image.device]);
    assert!(mounted, "{mounting}");
    let again = next(&watch);
    assert!(matches!(again, Notice::Mounted { .. }), "{again:?}");
}

/// A silent caller is left behind after the deadline;
/// the still held file then keeps the volume,
/// and the removal is called off after the quiet while.
#[test]
#[ignore = "makes, unmounts and detaches a disk image"]
fn a_silent_caller_does_not_block_and_the_refusal_is_called_off() {
    let image = image("silent");
    let song = image.mount_point.join("song");
    let held = std::fs::File::open(&song).expect("opens");
    let watch = watch_volume(&song, Duration::from_secs(3));
    std::thread::sleep(Duration::from_secs(1));
    let device = image.device.clone();
    let started = Instant::now();
    let unmount = std::thread::spawn(move || return run("diskutil", &["unmount", &device]));
    let question = next(&watch);
    assert!(
        matches!(question, Notice::UnmountRequested { .. }),
        "{question:?}"
    );
    std::mem::forget(question);
    assert!(matches!(next(&watch), Notice::LetGoWithoutAnswer { .. }));
    let (unmounted, said) = unmount.join().expect("joins");
    println!(
        "unmount ended after {:?}, success {unmounted}: {said}",
        started.elapsed()
    );
    assert!(!unmounted);
    assert!(matches!(next(&watch), Notice::RemovalCancelled { .. }));
    drop(held);
}

/// A forced unmount cannot be held up:
/// the drive goes although a file is held,
/// and the removal is told.
/// Which notices came before it is printed,
/// since a forced unmount ignores whatever the call back answers.
#[test]
#[ignore = "makes, unmounts and detaches a disk image"]
fn a_forced_unmount_is_told_at_least_afterwards() {
    let image = image("forced");
    let song = image.mount_point.join("song");
    let held = std::fs::File::open(&song).expect("opens");
    let watch = watch_volume(&song, Duration::from_secs(3));
    std::thread::sleep(Duration::from_secs(1));
    let (unmounted, said) = run("diskutil", &["unmount", "force", &image.device]);
    assert!(unmounted, "{said}");
    loop {
        let notice = next(&watch);
        println!("forced unmount: {notice:?}");
        if matches!(notice, Notice::Removed { .. }) {
            break;
        }
    }
    drop(held);
}
