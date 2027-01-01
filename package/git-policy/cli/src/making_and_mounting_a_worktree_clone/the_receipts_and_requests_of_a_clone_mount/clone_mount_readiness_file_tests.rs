//! What:
//!  Controls of the readiness file:
//!  the designed path,
//!  a whole publish and read,
//!  its absence,
//!  and each file or directory the route must not believe.
//! Why:
//!  The record admits an attach,
//!  so a wrong owner,
//!  mode or shape must be refused before its text is read
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "ZED reconciliation and mount safety").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const file = ReadinessFile.at(fixture('readiness'), process.getuid()); file.publish(record); file.read();
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::{READINESS_DIRECTORY, READINESS_DIRECTORY_MODE, READINESS_NAME, ReadinessFile};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::clone_mount_readiness_file_publish::{READINESS_STAGING_NAME, readiness_staging_name};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::clone_mount_readiness_file_refusals::ReadinessFileRefusal;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::NONCE_HEX_DIGITS;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::{
    READINESS_MODE,
    ReadinessRecord,
    ReadyState,
    SweepState,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The boot every control belongs to.
const BOOT: &str = "0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5b";

/// This account's own number.
fn this_uid() -> u32 {
    // SAFETY: `getuid` takes no argument and changes nothing.
    return unsafe { libc::getuid() };
}

/// A ready record.
fn record() -> ReadinessRecord {
    return ReadinessRecord {
        boot: String::from(BOOT),
        pool_name: String::from("zpcachyos"),
        pool_state: ReadyState::Ready,
        checkout_path: String::from(control_home("user", "Mono")),
        checkout_state: ReadyState::Ready,
        sweep_nonce: RequestNonce::parse("0".repeat(NONCE_HEX_DIGITS).as_str()).ok(),
        sweep_state: SweepState::Finished,
        time: String::from("2026-11-21T15:00:00Z"),
    };
}

/// A fresh fixture folder with the designed directory mode,
/// and the file object that expects this account.
fn live_file(name: &str) -> ReadinessFile {
    let root: PathBuf = fixture(name);
    std::fs::set_permissions(
        root.as_path(),
        std::fs::Permissions::from_mode(READINESS_DIRECTORY_MODE),
    )
    .expect("the fixture takes the directory mode");
    return ReadinessFile::at(root, this_uid());
}

/// The live place is the designed path and requires root.
#[test]
fn the_live_place_is_the_designed_one() {
    let file: ReadinessFile = ReadinessFile::live();
    assert_eq!(file.directory().to_str(), Some(READINESS_DIRECTORY));
    assert_eq!(
        file.record()
            .file_name()
            .and_then(|name| return name.to_str()),
        Some(READINESS_NAME)
    );
    assert_eq!(READINESS_DIRECTORY_MODE, 0o755);
    assert_eq!(READINESS_MODE, 0o644);
}

/// A published record is `0644` and reads back whole,
/// replacing the earlier one.
#[test]
fn a_record_is_published_whole_and_reads_back() {
    let file: ReadinessFile = live_file("readiness-round-trip");
    let record: ReadinessRecord = record();
    file.publish(&record).expect("the record is published");
    let mode: u32 = std::fs::metadata(file.record().as_path())
        .expect("the record exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, READINESS_MODE);
    assert!(!file.staging().exists(), "the staging sibling is renamed");
    assert_eq!(
        file.read().expect("the record is read"),
        Some(record.clone())
    );
    let mut next: ReadinessRecord = record;
    next.checkout_state = ReadyState::NotReady;
    file.publish(&next).expect("the next record is published");
    assert_eq!(file.read().expect("the record is read again"), Some(next));
}

/// A directory with no record reads as absent.
#[test]
fn an_unpublished_record_is_absent() {
    let file: ReadinessFile = live_file("readiness-absent");
    assert_eq!(file.read().expect("a missing record is no refusal"), None);
}

/// A wrong directory mode or owner,
/// and a wrong record mode,
/// are refused before the text is used.
#[test]
fn a_wrong_mode_or_owner_is_refused() {
    let file: ReadinessFile = live_file("readiness-directory-mode");
    file.publish(&record()).expect("the record is published");
    std::fs::set_permissions(file.directory(), std::fs::Permissions::from_mode(0o700))
        .expect("the directory takes another mode");
    assert!(matches!(
        file.read(),
        Err(ReadinessFileRefusal::DirectoryMode {
            found: 0o700,
            ..
        })
    ));
    std::fs::set_permissions(
        file.directory(),
        std::fs::Permissions::from_mode(READINESS_DIRECTORY_MODE),
    )
    .expect("the directory takes its mode back");
    std::fs::set_permissions(
        file.record().as_path(),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("the record takes another mode");
    assert!(matches!(
        file.read(),
        Err(ReadinessFileRefusal::FileMode {
            found: 0o600
        })
    ));
    let wrong_owner: ReadinessFile =
        ReadinessFile::at(file.directory().to_path_buf(), this_uid() + 1);
    assert!(matches!(
        wrong_owner.read(),
        Err(ReadinessFileRefusal::DirectoryOwner { .. })
    ));
}

/// A link named after the record is not a record,
/// and a foreign file or text is refused.
#[test]
fn a_link_or_foreign_file_is_refused() {
    let file: ReadinessFile = live_file("readiness-shapes");
    let elsewhere: PathBuf = file.directory().join("elsewhere");
    std::fs::write(elsewhere.as_path(), record().text()).expect("the other file is written");
    std::fs::set_permissions(
        elsewhere.as_path(),
        std::fs::Permissions::from_mode(READINESS_MODE),
    )
    .expect("the other file takes the mode");
    std::os::unix::fs::symlink(elsewhere.as_path(), file.record()).expect("the link is made");
    assert!(matches!(
        file.read(),
        Err(ReadinessFileRefusal::File { .. })
    ));
    std::fs::remove_file(file.record()).expect("the link is removed");
    std::fs::write(file.record().as_path(), "v1\nkind something-else\n")
        .expect("the foreign file is written");
    // This is a fresh inode after removing the link. Let the reader reach the content check under a private umask.
    std::fs::set_permissions(
        file.record(),
        std::fs::Permissions::from_mode(READINESS_MODE),
    )
    .expect("the foreign file takes the readiness mode");
    assert!(matches!(
        file.read(),
        Err(ReadinessFileRefusal::NotAReadiness { .. })
    ));
    std::fs::write(file.record().as_path(), [0xff_u8]).expect("the binary file is written");
    assert!(matches!(file.read(), Err(ReadinessFileRefusal::NotText)));
}

/// Every refusal says nothing was attached on the record.
#[test]
fn every_refusal_says_nothing_was_attached() {
    let file: ReadinessFile = live_file("readiness-refusal-words");
    std::fs::set_permissions(file.directory(), std::fs::Permissions::from_mode(0o700))
        .expect("the directory takes another mode");
    let refusal: ReadinessFileRefusal = file.read().expect_err("another mode is refused");
    assert!(
        refusal.message().contains("Nothing was attached"),
        "{}",
        refusal.message()
    );
}

/// What:
///  A first publish in an empty parent makes the directory at its designed mode
///  and files the record,
///  which is what a fresh boot needs.
/// Why:
///  Nothing else creates the readiness directory,
///  so a publish that refused without it could not work after a boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = ReadinessFile.at(empty.join('never-made'), uid); file.publish(record); expect(file.read()).toEqual(record);
/// ```
#[test]
fn a_first_publish_makes_its_directory() {
    let parent: PathBuf = fixture("readiness-fresh-boot");
    let directory: PathBuf = parent.join("never-made");
    let file: ReadinessFile = ReadinessFile::at(directory.clone(), this_uid());
    let record: ReadinessRecord = record();
    file.publish(&record)
        .expect("the first publish makes its directory");
    let mode: u32 = std::fs::metadata(directory.as_path())
        .expect("the directory exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, READINESS_DIRECTORY_MODE);
    assert_eq!(file.read().expect("the record is read"), Some(record));
}

/// What:
///  A boot that has published no readiness has no directory either,
///  and its read answers "no record" rather than a refusal.
/// Why:
///   The directory is made by the first publish,
///  so a reader that refused an absent directory would refuse every attach
///  between the boot and the handler's first publish with the wrong reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(ReadinessFile.at(neverMade, uid).read()).toBeNull();
/// ```
#[test]
fn an_unpublished_boot_has_no_directory_and_no_refusal() {
    let file: ReadinessFile = ReadinessFile::at(
        fixture("readiness-no-directory").join("never-made"),
        this_uid(),
    );
    assert_eq!(
        file.read().expect("an absent directory is no record yet"),
        None
    );
}

/// What:
///  Two publishes of one record in one process,
///  at the same time,
///  leave one whole record and no staging sibling.
/// Why:
///   The record has several writers once the boot unit and the sweeps land,
///  and a staging name shared by two publishes would let the second remove the first one's live file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all([file.publish(a), file.publish(b)]); expect(file.staging()).not.toExist();
/// ```
#[test]
fn two_publishes_at_once_leave_one_whole_record() {
    let file: ReadinessFile = live_file("readiness-two-writers");
    assert_ne!(
        readiness_staging_name(),
        readiness_staging_name(),
        "two attempts never share a staging name"
    );
    let mut first: ReadinessRecord = record();
    let mut second: ReadinessRecord = record();
    first.time = String::from("2026-11-21T15:00:01Z");
    second.checkout_state = ReadyState::NotReady;
    second.time = String::from("2026-11-21T15:00:02Z");
    // What: the count of writers that have reached the gate, raised by each one before it waits.
    // Why:  the two writers must publish together, and a `std::sync::Barrier` answers only when the other
    //       arrives, with no bound of its own, so the meeting is a count each waits for under the crate's own
    //       bounded wait (`wait_until`, which gives up when the run stops moving).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ready = new AtomicCounter(0);
    // ```
    let ready: std::sync::Arc<std::sync::atomic::AtomicUsize> =
        std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    // What: the records the two writers publish, and how many writers that is.
    // Why:  the count the gate waits for is the number of writers this control starts, never a typed 2.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = [first, second]; const writers = records.length;
    // ```
    let records: [&ReadinessRecord; 2] = [&first, &second];
    let writers: usize = records.len();
    std::thread::scope(|scope| {
        for record in records {
            let writer: ReadinessFile = file.clone();
            let publishing: ReadinessRecord = record.clone();
            let shared: std::sync::Arc<std::sync::atomic::AtomicUsize> =
                std::sync::Arc::clone(&ready);
            scope.spawn(move || {
                let _arrived: usize = shared.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                assert!(
                    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until(&|| {
                        return shared.load(std::sync::atomic::Ordering::SeqCst) == writers;
                    }),
                    "both writers reached the gate before publishing"
                );
                writer
                    .publish(&publishing)
                    .expect("a writer publishes its record");
            });
        }
    });
    let found: Option<ReadinessRecord> = file.read().expect("the record is read");
    assert!(
        found.as_ref() == Some(&first) || found.as_ref() == Some(&second),
        "one whole record is the answer: {found:?}"
    );
    let left: Vec<PathBuf> = std::fs::read_dir(file.directory())
        .expect("the directory lists")
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| return path.to_string_lossy().contains(".staging."))
        .collect();
    assert!(left.is_empty(), "no staging sibling survives: {left:?}");
}

/// What:
///  Every staging sibling the directory holds right now,
///  under any name a publish could have drawn.
/// Why:
///  A publish's staging name carries a counter,
///  so a control that draws a name of its own asks about a file no publish
///  ever made and stays green with the cleanup removed.
fn staging_siblings(directory: &std::path::Path) -> Vec<PathBuf> {
    return std::fs::read_dir(directory)
        .expect("the directory lists")
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| {
            return path.file_name().is_some_and(|name| {
                return name.to_string_lossy().starts_with(READINESS_STAGING_NAME);
            });
        })
        .collect();
}

/// What:
///  A publish whose rename cannot take the record's name leaves no staging sibling,
///  so this process's next publish is not blocked by one.
/// Why:
///  The writer removes the sibling its failure staged,
///  and this is the only control that reaches that removal:
///  every publish draws a fresh staging name,
///  so a control that names a sibling of its own would ask about a file no
///  publish made and stay green with the cleanup removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(file.record()); expect(() => file.publish(record)).toThrow(); expect(listing(dir).filter(staging)).toEqual([]); rmdir(file.record()); file.publish(record);
/// ```
#[test]
fn a_failed_publish_leaves_no_staging_sibling() {
    let file: ReadinessFile = live_file("readiness-failed-publish");
    let blocker: PathBuf = file.record();
    std::fs::create_dir(blocker.as_path()).expect("a folder stands where the record belongs");
    let refusal: ReadinessFileRefusal = file
        .publish(&record())
        .expect_err("a rename onto a folder fails");
    assert!(
        matches!(refusal, ReadinessFileRefusal::Staging { .. }),
        "{refusal:?}"
    );
    let left: Vec<PathBuf> = staging_siblings(file.directory());
    assert!(
        left.is_empty(),
        "the writer removed the sibling its failure staged: {left:?}"
    );
    std::fs::remove_dir(blocker.as_path()).expect("the folder is removed");
    file.publish(&record())
        .expect("this process's next publish is not blocked");
    assert_eq!(file.read().expect("the record is read"), Some(record()));
}

/// What:
///  A readiness record this route's own reader would refuse is never written,
///  and a leftover staging sibling of this process does not block the retry.
/// Why:
///   A record nobody can read would make this boot look unready for reasons the handler never saw,
///  and a failed publish must not block the same process's next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => file.publish(hostile)).toThrow(); expect(file.publish(record)).toBeUndefined();
/// ```
#[test]
fn a_record_no_reader_accepts_is_not_written_and_a_leftover_does_not_block() {
    let file: ReadinessFile = live_file("readiness-hostile");
    let mut hostile: ReadinessRecord = record();
    hostile.pool_name = String::from("pool name with spaces");
    let refusal: ReadinessFileRefusal = file
        .publish(&hostile)
        .expect_err("a pool name with a space is no record");
    assert!(
        matches!(refusal, ReadinessFileRefusal::NotAReadiness { .. }),
        "{refusal:?}"
    );
    assert!(!file.record().exists(), "nothing was filed");
    std::fs::write(file.staging(), record().text())
        .expect("this process's earlier sibling is planted");
    file.publish(&record())
        .expect("a sibling of this process's own name blocks nothing");
    assert!(
        !file.staging().exists(),
        "the sibling is renamed over the record"
    );
}

/// The root half's own folders record stands beside the readiness record,
/// reads back whole,
/// and is absent before any root half writes one.
#[test]
fn the_root_folders_record_round_trips_beside_the_readiness_record() {
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_folders_record::RootFoldersFile;
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_folders_record_text::RootFoldersRecord;
    let readiness: ReadinessFile = live_file("root-folders-round-trip");
    let folders: RootFoldersFile =
        RootFoldersFile::at(readiness.directory().to_path_buf(), this_uid());
    assert_eq!(
        folders
            .read()
            .expect("a missing folders record is no refusal"),
        None
    );
    let record: RootFoldersRecord = RootFoldersRecord {
        boot: String::from(BOOT),
        state: ReadyState::NotReady,
        detail: String::from(
            "the origin snapshot mount base folder could not be made: create /run/git-worktree-clone-mount-sweeps/origin-snapshots: Permission denied (os error 13). When this program runs under an AppArmor profile such as `zed`, check its local rules under /etc/apparmor.d/local/ as one thing that can refuse a root write",
        ),
        time: String::from("2026-11-21T15:00:00Z"),
    };
    folders
        .publish(&record)
        .expect("the folders record is published");
    assert_eq!(
        folders.read().expect("the folders record is read"),
        Some(record)
    );
    assert_eq!(
        readiness
            .read()
            .expect("the v1 record is untouched by the folders record"),
        None
    );
}
