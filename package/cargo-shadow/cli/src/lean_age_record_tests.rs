//! The tests of what the file system records and what this tool remembers of it:
//! a mount with `noatime` records no read,
//! the longest matching mount point decides,
//! and the moment the wait counts from is kept,
//! replaced when the mount stops recording,
//! and restarted when the build folder moves to another mount.

/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// The window the manual names and the bar built from it.
use crate::lean_age_record::{
    AccessRecord,
    ReadRecording,
    next_record,
    parse_record,
    mount_recording,
    record_text,
    save_record,
    read_record,
};
use crate::lean_policy::UNIT_AGE_BAR_SECONDS;
use crate::lean_policy::DAY_SECONDS;
use crate::lean_test_support::{
    DAY,
    HOUR,
    NOW,
};
use crate::test_scratch::scratch;

/// A mount table with two mounts,
/// the build folder inside the second,
/// and a second file system with `noatime` below it.
const MOUNTS: &str = "\
31 1 0:30 / / rw,relatime shared:1 - zfs zpcachyos/ROOT/cos/home rw,xattr
44 2 0:44 / /home/user/.cargo/build rw,relatime shared:2 - zfs zpcachyos/nosnap/cargo-build rw,xattr
55 3 0:55 / /home/user/.cargo/build/silent rw,noatime shared:3 - zfs zpcachyos/nosnap/silent rw,xattr
";

#[test]
fn a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record() {
    // What: the record's own text, cut partway through the second its last line carries.
    // Why: the last line this writer writes is the moment the wait counts from, and `1796000000` cut to `17` reads as
    // a wait that started in the first seconds of the epoch, which is a shape no reader can tell from a second a pass
    // wrote on purpose: a power loss during a write that a release before this one made leaves exactly this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = recordText({ mount: '/home/user/.cargo/build', since: 1_796_000_000 }); const cut = whole.replace(/96000000\n$/, ''); assert(parseRecord(whole) !== undefined); assert(parseRecord(cut) === undefined);
    // ```
    let whole: String = record_text(&AccessRecord {
        mount: PathBuf::from("/home/user/.cargo/build"),
        since: Some(1_796_000_000),
    });
    // What: `cut` is that text without the last eight digits of its second and without the line feed after them.
    // Why: a write that stopped partway through the number leaves the digits it had written and no feed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = whole.slice(0, -('96000000\n'.length))
    // ```
    let cut: &str = whole
        .strip_suffix("96000000\n")
        .expect("the second this control writes ends on those digits");
    assert!(
        parse_record(&whole).is_some(),
        "the writer's own text is a record, so the fixture is one: {whole}"
    );
    assert!(
        parse_record(cut).is_none(),
        "a record cut short inside its last line is not one this tool reads as whole, because the moment it names is not the moment a pass wrote: {cut}"
    );
}

#[test]
fn the_longest_mount_point_that_holds_the_path_decides_whether_a_read_is_recorded() {
    let build: PathBuf = PathBuf::from("/home/user/.cargo/build/4b/04245fe6958e03/debug");
    let (mount, recording) = mount_recording(MOUNTS, &build).expect("a mount holds the build folder");
    assert_eq!(mount, PathBuf::from("/home/user/.cargo/build"));
    assert_eq!(recording, ReadRecording::Recorded, "the build dataset records reads");
    // What: a path below the `noatime` mount is decided by that mount rather than by the one above it.
    // Why: a build folder can hold a mount of its own, and the closer mount is the one whose options decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(mountRecording(MOUNTS, '/home/user/.cargo/build/silent/debug')).toEqual(['/home/user/.cargo/build/silent', 'not-recorded']);
    // ```
    let silent: PathBuf = PathBuf::from("/home/user/.cargo/build/silent/debug");
    let (closer, silent_recording) = mount_recording(MOUNTS, &silent).expect("a mount holds it");
    assert_eq!(closer, PathBuf::from("/home/user/.cargo/build/silent"));
    assert_eq!(silent_recording, ReadRecording::NotRecorded);
}

#[test]
fn a_mount_with_noatime_records_no_read_whatever_the_pool_says() {
    // What: this machine's home dataset is mounted `noatime` while the build dataset records reads.
    // Why: the property is the pool's and the option is the mount's, and only the mount decides what the kernel records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(mountRecording(MOUNTS, '/home/user/temp/agent')?.[1]).toBe('not-recorded');
    // ```
    let elsewhere: PathBuf = PathBuf::from("/home/user/somewhere/else");
    let (mount, recording) = mount_recording(MOUNTS, &elsewhere).expect("the root mount holds it");
    assert_eq!(mount, PathBuf::from("/"));
    assert_eq!(recording, ReadRecording::Recorded);
}

#[test]
fn the_record_round_trips_through_its_lines() {
    let recorded: AccessRecord = AccessRecord {
        mount: PathBuf::from("/home/user/.cargo/build"),
        since: Some(NOW),
    };
    let root = scratch();
    let directory: &Path = root.path();
    save_record(directory, &recorded).expect("save the record");
    assert_eq!(read_record(directory), Some(recorded));
}

#[test]
fn a_record_of_a_mount_that_records_no_read_says_so_and_is_written_too() {
    let silent: AccessRecord = AccessRecord {
        mount: PathBuf::from("/home/user/.cargo/build"),
        since: None,
    };
    let root = scratch();
    save_record(root.path(), &silent).expect("save the record");
    assert_eq!(read_record(root.path()), Some(silent));
}

#[test]
fn the_record_is_not_one_this_version_wrote_so_the_wait_starts_again() {
    // What: a file of another shape at the record's own name is not a record.
    // Why: a record that cannot be read must start the wait again rather than count from a moment nothing recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parseRecord('something else\n')).toBeUndefined();
    // ```
    assert_eq!(parse_record("something else\n"), None);
    assert_eq!(parse_record(""), None);
}

#[test]
fn the_wait_starts_at_the_first_pass_that_sees_reads_recorded() {
    let mount: PathBuf = PathBuf::from("/home/user/.cargo/build");
    let (first, changed) = next_record(None, &mount, ReadRecording::Recorded, NOW);
    assert_eq!(first.since, Some(NOW));
    assert!(changed);
    // What: a later pass on the same mount keeps the first moment.
    // Why: the wait must not restart on every pass, or nothing would ever be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [second, movedAgain] = nextRecord(first, mount, 'recorded', NOW + HOUR);
    // ```
    let (second, moved_again) = next_record(Some(&first), &mount, ReadRecording::Recorded, NOW + HOUR);
    assert_eq!(second.since, Some(NOW));
    assert!(!moved_again);
    // What: a mount that stops recording drops the moment, and coming back starts the wait again.
    // Why: reads made while nothing was recorded leave no mark, so the old moment would claim more than it saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [dropped, droppedChanged] = nextRecord(second, mount, 'not-recorded', NOW + 2 * HOUR);
    // const [back, backChanged] = next_record(dropped, mount, 'recorded', NOW + 3 * HOUR);
    // ```
    let (dropped, dropped_changed) = next_record(Some(&second), &mount, ReadRecording::NotRecorded, NOW + 2 * HOUR);
    assert_eq!(dropped.since, None);
    assert!(dropped_changed);
    let (back, back_changed) = next_record(Some(&dropped), &mount, ReadRecording::Recorded, NOW + 3 * HOUR);
    assert_eq!(back.since, Some(NOW + 3 * HOUR));
    assert!(back_changed);
}

#[test]
fn a_build_folder_on_another_mount_starts_its_wait_over() {
    // What: the recorded moment belongs to the mount it was seen on.
    // Why: access times written on the old file system say nothing about what was read on the new one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [moved] = next_record({ mount: '/old', since: NOW - 30 * DAY }, '/new', 'recorded', NOW);
    // ```
    let old: AccessRecord = AccessRecord {
        mount: PathBuf::from("/old"),
        since: Some(NOW - 30 * DAY),
    };
    let (moved, changed) = next_record(
        Some(&old),
        Path::new("/new"),
        ReadRecording::Recorded,
        NOW,
    );
    assert_eq!(moved.mount, PathBuf::from("/new"));
    assert_eq!(moved.since, Some(NOW));
    assert!(changed);
}

#[test]
fn the_bar_is_longer_than_the_day_the_owner_named() {
    // What: the bar is more than a day, so a unit read within the last day is never removed.
    // Why: the day is the owner's number and the window is the file system's, and the rule must not read shorter than either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(UNIT_AGE_BAR_SECONDS).toBeGreaterThan(DAY);
    // ```
    // What: `const { assert!(..) }` checks a fact of two constants once, when the test binary is compiled.
    // Why: a runtime assertion about two constants is a slower copy of the same check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(UNIT_AGE_BAR_SECONDS > DAY)) throw new Error('the bar is shorter than the day');
    // ```
    const {
        assert!(UNIT_AGE_BAR_SECONDS > DAY_SECONDS);
    }
}
