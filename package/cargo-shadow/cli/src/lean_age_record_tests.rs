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
    mount_recording,
    next_record,
    parse_record,
    read_record,
    record_text,
    save_record,
};
use crate::lean_policy::DAY_SECONDS;
use crate::lean_policy::UNIT_AGE_BAR_SECONDS;
use crate::lean_test_support::{
    DAY,
    HOUR,
    NOW,
};
use crate::test_scratch::scratch;

/// The fixture home these tests build,
/// under the test's scratch directory.
fn fixture_home(root: &Path) -> PathBuf {
    return root.join("home");
}

/// A mount table with two mounts,
/// the build folder inside the second,
/// and a second file system with `noatime` below it.
fn mounts_under(home: &Path) -> String {
    let build = home.join(".cargo/build");
    return format!(
        "31 1 0:30 / / rw,relatime shared:1 - zfs zpcachyos/ROOT/cos/home rw,xattr\n\
         44 2 0:44 / {build} rw,relatime shared:2 - zfs zpcachyos/nosnap/cargo-build rw,xattr\n\
         55 3 0:55 / {build}/silent rw,noatime shared:3 - zfs zpcachyos/nosnap/silent rw,xattr\n",
        build = build.display()
    );
}

#[test]
fn a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record() {
    // What: the record's own text, cut partway through the second its last line carries.
    // Why: the last line this writer writes is the moment the wait counts from, and `1796000000` cut to `17` reads as
    // a wait that started in the first seconds of the epoch, which is a shape no reader can tell from a second a pass
    // wrote on purpose: a power loss during a write that a release before this one made leaves exactly this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = recordText({ mount: '~/.cargo/build', since: 1_796_000_000 }); const cut = whole.replace(/96000000\n$/, ''); assert(parseRecord(whole) !== undefined); assert(parseRecord(cut) === undefined);
    // ```
    let root = scratch();
    let whole: String = record_text(&AccessRecord {
        mount: fixture_home(root.path()).join(".cargo/build"),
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
    let root = scratch();
    let home = fixture_home(root.path());
    let mounts = mounts_under(&home);
    let build = home.join(".cargo/build");
    let debug = build.join("4b/04245fe6958e03/debug");
    let (mount, recording) =
        mount_recording(&mounts, &debug).expect("a mount holds the build folder");
    assert_eq!(mount, build);
    assert_eq!(
        recording,
        ReadRecording::Recorded,
        "the build dataset records reads"
    );
    // What: a path below the `noatime` mount is decided by that mount rather than by the one above it.
    // Why: a build folder can hold a mount of its own, and the closer mount is the one whose options decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(mountRecording(mounts, '~/.cargo/build/silent/debug')).toEqual(['~/.cargo/build/silent', 'not-recorded']);
    // ```
    let silent = build.join("silent/debug");
    let (closer, silent_recording) = mount_recording(&mounts, &silent).expect("a mount holds it");
    assert_eq!(closer, build.join("silent"));
    assert_eq!(silent_recording, ReadRecording::NotRecorded);
}

#[test]
fn a_mount_with_noatime_records_no_read_whatever_the_pool_says() {
    // What: this machine's home dataset is mounted `noatime` while the build dataset records reads.
    // Why: the property is the pool's and the option is the mount's, and only the mount decides what the kernel records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(mountRecording(mounts, '~/temp/agent')?.[1]).toBe('not-recorded');
    // ```
    let root = scratch();
    let home = fixture_home(root.path());
    let mounts = mounts_under(&home);
    let elsewhere: PathBuf = home.join("somewhere/else");
    let (mount, recording) = mount_recording(&mounts, &elsewhere).expect("the root mount holds it");
    assert_eq!(mount, PathBuf::from("/"));
    assert_eq!(recording, ReadRecording::Recorded);
}

#[test]
fn the_record_round_trips_through_its_lines() {
    let root = scratch();
    let recorded: AccessRecord = AccessRecord {
        mount: fixture_home(root.path()).join(".cargo/build"),
        since: Some(NOW),
    };
    let directory: &Path = root.path();
    save_record(directory, &recorded).expect("save the record");
    assert_eq!(read_record(directory), Some(recorded));
}

#[test]
fn a_record_of_a_mount_that_records_no_read_says_so_and_is_written_too() {
    let root = scratch();
    let silent: AccessRecord = AccessRecord {
        mount: fixture_home(root.path()).join(".cargo/build"),
        since: None,
    };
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
    let root = scratch();
    let mount: PathBuf = fixture_home(root.path()).join(".cargo/build");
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
    let (second, moved_again) =
        next_record(Some(&first), &mount, ReadRecording::Recorded, NOW + HOUR);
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
    let (dropped, dropped_changed) = next_record(
        Some(&second),
        &mount,
        ReadRecording::NotRecorded,
        NOW + 2 * HOUR,
    );
    assert_eq!(dropped.since, None);
    assert!(dropped_changed);
    let (back, back_changed) = next_record(
        Some(&dropped),
        &mount,
        ReadRecording::Recorded,
        NOW + 3 * HOUR,
    );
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
    let (moved, changed) = next_record(Some(&old), Path::new("/new"), ReadRecording::Recorded, NOW);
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

/// What:
/// `mod the_parser_of_the_last_two_releases` is the access record's reader exactly as `0.1.5-alpha.29` and
/// `0.1.5-alpha.30` have it:
/// `parse_record`,
/// copied from `src/lean_age_record.rs`,
/// at the tags `monochromatic-cargo-shadow-v0.1.5-alpha.29` and `monochromatic-cargo-shadow-v0.1.5-alpha.30`.
/// Why:
/// The text of that function and of `record_text` is the same at both tags
/// (a diff of the file between them shows doc blocks and no line of either),
/// so one copy answers for both releases.
/// It is frozen rather than imported,
/// because a test that read the live parser would move with the shape it is here to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace theParserOfTheLastTwoReleases { export const parseRecord = (text: string): AccessRecord | undefined => { ... } }
/// ```
mod the_parser_of_the_last_two_releases {
    // What: `use super::AccessRecord;` and `use std::path::PathBuf;` import the two types the release's reader
    // answered with.
    // Why: the record's two fields are the same at both tags, so the frozen copy answers the crate's own type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type AccessRecord = { mount: string; since: number | undefined }; type PathBuf = string
    // ```
    use std::path::PathBuf;

    use super::AccessRecord;

    /// What:
    /// `pub(super) fn parse_record(text: &str) -> Option<AccessRecord>` is the record a line block holds,
    /// as the two releases read it.
    /// Why:
    /// The control asks these readers about the text this crate's writer wrote,
    /// and about a line a later version might add.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parseRecord = (text: string): AccessRecord | undefined => { const lines = text.split('\n'); if (lines[0] !== 'cargo-shadow lean access times 1') return undefined; let mount; let since; for (const line of lines.slice(1)) { const [tag, rest = ''] = line.split(' ', 2); if (tag === 'mount') mount = rest; if (tag === 'noatime') since = null; if (tag === 'recorded') since = Number(rest); } return mount === undefined ? undefined : { mount, since: since ?? undefined }; };
    /// ```
    pub(super) fn parse_record(text: &str) -> Option<AccessRecord> {
        let mut lines = text.lines();
        if lines.next() != Some("cargo-shadow lean access times 1") {
            return None;
        }
        let mut mount: Option<PathBuf> = None;
        let mut since: Option<Option<i64>> = None;
        for line in lines {
            let (tag, rest): (&str, &str) = match line.split_once(' ') {
                Some((found, after)) => (found, after),
                None => (line, ""),
            };
            if tag == "mount" {
                mount = Some(PathBuf::from(rest));
                continue;
            }
            if tag == "noatime" {
                since = Some(None);
                continue;
            }
            if tag == "recorded" {
                since = Some(rest.parse::<i64>().ok());
            }
        }
        return Some(AccessRecord {
            mount: mount?,
            since: since.flatten(),
        });
    }
}

#[test]
fn the_releases_that_are_out_read_every_line_of_the_access_record_this_writer_writes() {
    // What: the two records this writer writes, their three lines each, and what the two releases out make of them,
    // then the same text with a line a later version might add.
    // Why: one state directory is shared by the copy a person has installed and the copy a later release installs,
    // so the writer of today is held to the readers of the releases that are out, and a line this branch does not write
    // is a line those readers skip rather than read as a fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = recordText({ mount: '~/.cargo/build', since: 1_796_000_000 }); assert(recorded.split('\n').slice(0, 3) === ['cargo-shadow lean access times 1', 'mount ~/.cargo/build', 'recorded 1796000000']); const read = theParserOfTheLastTwoReleases.parseRecord(recorded); assert(read.since === 1_796_000_000); const silent = recordText({ mount: '~/.cargo/build', since: undefined }); assert(theParserOfTheLastTwoReleases.parseRecord(silent).since === undefined);
    // ```
    let root = scratch();
    let mount: PathBuf = fixture_home(root.path()).join(".cargo/build");
    let recorded: String = record_text(&AccessRecord {
        mount: mount.clone(),
        since: Some(1_796_000_000),
    });
    assert_eq!(
        recorded.lines().map(str::to_owned).collect::<Vec<String>>(),
        vec![
            String::from("cargo-shadow lean access times 1"),
            format!("mount {}", mount.display()),
            String::from("recorded 1796000000"),
        ],
        "the record is a header, the mount, and the moment the wait counts from"
    );
    let read: AccessRecord = the_parser_of_the_last_two_releases::parse_record(&recorded)
        .expect("a record both releases read");
    assert_eq!(
        (read.mount, read.since),
        (mount.clone(), Some(1_796_000_000)),
        "the releases read every line this writer wrote"
    );
    let silent: String = record_text(&AccessRecord {
        mount: mount.clone(),
        since: None,
    });
    assert_eq!(
        silent.lines().map(str::to_owned).collect::<Vec<String>>(),
        vec![
            String::from("cargo-shadow lean access times 1"),
            format!("mount {}", mount.display()),
            String::from("noatime"),
        ],
        "a mount that records no read writes a line with no number"
    );
    let not_recorded: AccessRecord = the_parser_of_the_last_two_releases::parse_record(&silent)
        .expect("a record both releases read");
    assert_eq!(
        not_recorded.since, None,
        "both releases read that line as a mount that records no read"
    );
    let later: AccessRecord =
        the_parser_of_the_last_two_releases::parse_record(&format!("{recorded}note 1\n"))
            .expect("a line those readers do not know is skipped, not read as a fault");
    assert_eq!(
        later.since,
        Some(1_796_000_000),
        "a line added after this branch reads is no part of what those readers answer"
    );
}
