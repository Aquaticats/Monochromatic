//! What:
//!  `git monochromatic-git-policy-cli migrate-to-subvolume` and the doctor's filesystem section through the built executable.
//! Why:
//!  The command is a promise about the program a caller runs as `git`:
//! its grammar answers without a repository,
//! a refusal and a preview change nothing,
//! a real run on btrfs ends with the checkout as a subvolume root and Git clean,
//!  and the rollback and the deletion of the old tree finish the job.
//! The runs that need btrfs print one loud line and
//!  stop when the fixture root is elsewhere and the run says that is known (`CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`);
//!  without the variable they fail with the filesystem they found.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(run(wrappedGit, ['monochromatic-git-policy-cli', 'migrate-to-subvolume'])).toMatchObject({ status: 0 });
//! ```

use crate::support_btrfs_controls::on_btrfs_or_acknowledged;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
    without_the_zfs_route_section,
};
use git_policy_cli::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem_the_lines_it_prints::SECTION_MARKER;
use git_policy_cli::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use std::ffi::OsStr;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The inode number of the root of every btrfs subvolume.
const SUBVOLUME_ROOT_INODE: u64 = 256;

/// Standard error as text.
fn stderr_text(observed: &Observed) -> String {
    return String::from_utf8_lossy(&observed.stderr).into_owned();
}

/// Standard output as text.
fn stdout_text(observed: &Observed) -> String {
    return String::from_utf8_lossy(&observed.stdout).into_owned();
}

/// A repository with tracked files,
/// a subdirectory and an ignored directory,
/// committed with real Git.
fn populated_repository(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::create_dir_all(repo.join("src/deep")).expect("directories");
    std::fs::write(repo.join("README.md"), b"readme\n").expect("readme");
    std::fs::write(repo.join("src/deep/leaf.txt"), vec![b'x'; 50_000]).expect("leaf");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("gitignore");
    git(fixture, repo.as_path(), &["add", "--all"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    std::fs::create_dir_all(repo.join("ignored/pkg")).expect("ignored directory");
    std::fs::write(repo.join("ignored/pkg/index.js"), b"module.exports = 1;\n")
        .expect("ignored file");
    return repo;
}

/// The inode number of a path.
fn inode(path: &Path) -> u64 {
    return std::fs::metadata(path).expect("metadata").ino();
}

/// The help prints on standard output with status 0 and names every option,
/// in a directory that is no repository.
#[test]
fn the_help_answers_anywhere() {
    let fixture: Fixture = fixture("subvolume-help");
    let help: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--help",
        ],
    );
    assert_eq!(help.code, Some(0), "{}", stderr_text(&help));
    let text: String = stdout_text(&help);
    for option in [
        "--dry-run",
        "--rollback",
        "--remove-old",
        "--discard-unreadable",
        "--no-nested-worktrees",
        "--no-refresh-indexes",
    ] {
        assert!(text.contains(option), "{option} missing from {text}");
    }
    remove(&fixture);
}

/// A malformed invocation exits 2 with the reason and the way to the help;
/// an invocation outside a repository exits 1 with the instruction.
/// Neither creates anything.
#[test]
fn a_malformed_invocation_and_a_run_outside_a_repository_are_refused() {
    let fixture: Fixture = fixture("subvolume-refused");
    let malformed: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--rollback",
            "--remove-old",
        ],
    );
    assert_eq!(malformed.code, Some(2), "{}", stderr_text(&malformed));
    assert!(
        stderr_text(&malformed).contains("exclude each other"),
        "{}",
        stderr_text(&malformed)
    );
    let unknown: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--force",
        ],
    );
    assert_eq!(unknown.code, Some(2));
    assert!(stderr_text(&unknown).contains("unknown argument --force"));
    let outside: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &["monochromatic-git-policy-cli", "migrate-to-subvolume"],
    );
    assert_eq!(outside.code, Some(1), "{}", stderr_text(&outside));
    assert!(
        stderr_text(&outside).contains("not inside a Git working tree")
            && stderr_text(&outside).ends_with("Nothing was changed.\n"),
        "{}",
        stderr_text(&outside)
    );
    assert!(!fixture.root.join("repo.subvol-new").exists());
    remove(&fixture);
}

/// The whole life of the command through the executable:
/// preview,
/// migration,
/// a repeat,
/// and the deletion of the old tree,
/// each with the status and the words a person sees,
/// on a fixture that is on btrfs.
#[test]
fn the_command_migrates_a_checkout_previews_repeats_and_deletes_the_old_tree() {
    let fixture: Fixture = fixture("subvolume-life");
    if !on_btrfs_or_acknowledged(&fixture, "subvolume-life") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = populated_repository(&fixture);
    let preview: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--dry-run",
        ],
    );
    assert_eq!(preview.code, Some(0), "{}", stderr_text(&preview));
    assert!(
        stderr_text(&preview).contains("dry run complete")
            && !fixture.root.join("repo.before-subvolume").exists()
    );
    assert_ne!(inode(repo.as_path()), SUBVOLUME_ROOT_INODE);
    let migrated: Observed = run_wrapped(
        &fixture,
        repo.as_path().join("src").as_path(),
        &["monochromatic-git-policy-cli", "migrate-to-subvolume"],
    );
    assert_eq!(migrated.code, Some(0), "{}", stderr_text(&migrated));
    let text: String = stderr_text(&migrated);
    assert!(
        text.contains("is now a btrfs subvolume")
            && text.contains("--remove-old")
            && text.contains("migration took"),
        "{text}"
    );
    assert_eq!(inode(repo.as_path()), SUBVOLUME_ROOT_INODE);
    assert_eq!(
        stdout_text(&run_direct(
            &fixture,
            repo.as_path(),
            &["status", "--porcelain"]
        )),
        ""
    );
    assert_eq!(
        std::fs::read(repo.join("ignored/pkg/index.js")).expect("ignored file"),
        b"module.exports = 1;\n"
    );
    let again: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "migrate-to-subvolume"],
    );
    assert_eq!(again.code, Some(0));
    assert!(
        stderr_text(&again).contains("already a btrfs subvolume"),
        "{}",
        stderr_text(&again)
    );
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--remove-old",
        ],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_text(&removed));
    assert!(
        !fixture.root.join("repo.before-subvolume").exists() && repo.join("README.md").exists()
    );
    remove(&fixture);
}

/// The rollback through the executable restores an ordinary directory and leaves Git clean.
#[test]
fn the_rollback_restores_the_ordinary_directory() {
    let fixture: Fixture = fixture("subvolume-rollback");
    if !on_btrfs_or_acknowledged(&fixture, "subvolume-rollback") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = populated_repository(&fixture);
    let migrated: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "migrate-to-subvolume"],
    );
    assert_eq!(migrated.code, Some(0), "{}", stderr_text(&migrated));
    let rolled: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--rollback",
        ],
    );
    assert_eq!(rolled.code, Some(0), "{}", stderr_text(&rolled));
    assert!(
        stderr_text(&rolled).contains("rolled back"),
        "{}",
        stderr_text(&rolled)
    );
    assert_ne!(inode(repo.as_path()), SUBVOLUME_ROOT_INODE);
    assert_eq!(
        stdout_text(&run_direct(
            &fixture,
            repo.as_path(),
            &["status", "--porcelain"]
        )),
        ""
    );
    assert!(
        !fixture.root.join("repo.before-subvolume").exists()
            && !fixture.root.join("repo.subvol-new").exists()
    );
    remove(&fixture);
}

/// The standard error from the first line of the filesystem section on,
/// up to the ZFS route section whose live machine facts another command changes.
fn from_filesystem_section(text: &str) -> String {
    let start: usize = text
        .find(SECTION_MARKER)
        .expect("the filesystem section is on standard error");
    return without_the_zfs_route_section(&text[start..]);
}

/// The doctor reports the filesystem section for the checkout's own filesystem after its fsmonitor line,
/// keeps its exit status,
/// and the section names the command that applies;
/// the live ZFS route section that follows is left out of the comparison because another command changes its machine facts.
#[test]
fn the_doctor_ends_with_the_filesystem_section_and_keeps_its_status() {
    let fixture: Fixture = fixture("subvolume-doctor");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let report: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    assert_eq!(report.code, Some(0), "{}", stderr_text(&report));
    assert_eq!(stdout_text(&report), "");
    // The fsmonitor line comes before the section, which ends the standard error.
    let text: String = from_filesystem_section(stderr_text(&report).as_str());
    assert!(
        text.starts_with(SECTION_MARKER) && text.contains(repo.to_str().expect("UTF-8")),
        "{text}"
    );
    let kind = filesystem_kind(repo.as_path()).expect("kind");
    let expected: &str = match kind {
        FilesystemKind::Btrfs => "btrfs",
        FilesystemKind::Overlayfs => "overlayfs",
        FilesystemKind::Zfs => "a ZFS dataset",
        FilesystemKind::Other => "other than btrfs, overlayfs or ZFS",
    };
    assert!(
        text.lines().next().is_some_and(|line: &str| {
            return line.contains(expected);
        }),
        "{text}"
    );
    // Git chose the repository, so `-C` from a directory that is no repository reports the same section.
    let chosen: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &[
            "-C",
            repo.to_str().expect("UTF-8"),
            "monochromatic-git-policy-cli",
            "doctor",
            "--every-line",
        ],
    );
    assert_eq!(chosen.code, Some(0), "{}", stderr_text(&chosen));
    assert_eq!(from_filesystem_section(stderr_text(&chosen).as_str()), text);
    if kind == FilesystemKind::Btrfs && inode(repo.as_path()) != SUBVOLUME_ROOT_INODE {
        assert!(
            text.contains("git monochromatic-git-policy-cli migrate-to-subvolume --dry-run")
                && text.contains("can help with performance"),
            "{text}"
        );
    }
    remove(&fixture);
}

/// How far before the clock the fixture puts the record's second,
/// in seconds.
/// Why five:
///   one migration's own steps take well under a second
///  (271 ms from the command's start to its verification,
///  measured on one `c3-16-flex` rented machine and quoted in
///  `package/git-policy/cli/doc/git-policy-cli-the-entry-the-subvolume-carry-finds-absent-is-the-wrappers-own-lock-holder-record.md`,
///  "The writer and the moment"),
///  so five seconds is earlier than any second the catch-up of this control's migration can hold.
const SECONDS_BEFORE_ANY_CATCH_UP: u64 = 5;

/// The lock-holder records a tree's repository holds,
/// sorted,
/// read from the folder the writer keeps them in.
fn records_of(tree: &Path) -> Vec<PathBuf> {
    let folder: PathBuf = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of(&tree.join(".git"));
    let Ok(listing) = std::fs::read_dir(folder.as_path()) else {
        return Vec::new();
    };
    let mut records: Vec<PathBuf> = listing
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .collect();
    records.sort();
    return records;
}

/// The names of a list of records,
/// for a message that says which process wrote each.
fn names_of(records: &[PathBuf]) -> Vec<String> {
    return records
        .iter()
        .map(|record| {
            return record
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
}

/// What:
///  `--remove-old` deletes the old tree when the one entry the carry would leave out is the wrapper's own
///  lock-holder record of the migration.
/// Why:
///  Every start of this program writes one record per process under `<common git dir>/cli-git-lock-holders/`,
///  and the next command in that repository that must take a lock removes the records of processes that have ended
///  (`lock_holder_record_reads.rs`,
///  `RecordedHolders::sweep`).
///  So a command run in the checkout between the migration and the removal,
///  and the removal itself,
///  leaves the old tree holding a record the checkout no longer has,
///  and the carry reads that as a file deleted from the checkout on purpose and refuses
///  (issue 6827).
///  The record is the wrapper's own bookkeeping and never a person's file,
///  so it must not hold the deletion back.
///  The control writes the record with the migration itself and removes the checkout's copy with `git add`,
///  because `git status` judges its own index lock alone and removes no record;
///  it then puts the record's second before the catch-up's,
///  which is where a migration that crossed a second boundary leaves it,
///  so the decision is the same on every run rather than once in two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const migrated = run(`git monochromatic-git-policy-cli migrate-to-subvolume`);
/// expect(recordsIn('.git')).toHaveLength(0);   // the command swept the ended migration's record
/// expect(recordsIn('repo.before-subvolume/.git')).toHaveLength(1);
/// age(record, SECONDS_BEFORE_ANY_CATCH_UP);
/// expect(run(`git monochromatic-git-policy-cli migrate-to-subvolume --remove-old`).status).toBe(0);
/// ```
#[test]
fn the_removal_is_not_held_back_by_the_lock_holder_record_of_the_migration() {
    let fixture: Fixture = fixture("subvolume-lock-holders");
    if !on_btrfs_or_acknowledged(&fixture, "subvolume-lock-holders") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = populated_repository(&fixture);
    let old_tree: PathBuf = fixture.root.join("repo.before-subvolume");
    let migrated: Observed = run_wrapped(
        &fixture,
        repo.join("src").as_path(),
        &["monochromatic-git-policy-cli", "migrate-to-subvolume"],
    );
    assert_eq!(migrated.code, Some(0), "{}", stderr_text(&migrated));
    let written: Vec<PathBuf> = records_of(&old_tree);
    assert_eq!(
        names_of(&written).len(),
        1,
        "the migration wrote one record of itself, and the last copy carried it into the old tree: {:?}",
        names_of(&written)
    );
    assert_eq!(
        names_of(&records_of(&repo)),
        names_of(&written),
        "the last copy carried the record into the checkout as well"
    );
    let swept: Observed = run_wrapped(&fixture, repo.as_path(), &["add", "--", "README.md"]);
    assert_eq!(swept.code, Some(0), "{}", stderr_text(&swept));
    let now: Vec<String> = names_of(&records_of(&repo));
    assert!(
        !now.contains(&names_of(&written)[0]),
        "the command in the checkout removed the record of the migration, which has ended, and left its own: {now:?}"
    );
    assert_eq!(
        names_of(&records_of(&old_tree)),
        names_of(&written),
        "nothing sweeps the old tree, so its copy of the record stands"
    );
    let record: std::fs::File = std::fs::File::options()
        .write(true)
        .open(written[0].as_path())
        .expect("the record opens for the time this control gives it");
    record
        .set_modified(
            std::time::SystemTime::now()
                - std::time::Duration::from_secs(SECONDS_BEFORE_ANY_CATCH_UP),
        )
        .expect("the record's time is set");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "migrate-to-subvolume",
            "--remove-old",
        ],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "the wrapper's own record held the deletion back: {}",
        stderr_text(&removed)
    );
    assert!(
        !old_tree.exists() && repo.join("README.md").exists(),
        "the old tree is deleted and the checkout keeps its files"
    );
    remove(&fixture);
}
