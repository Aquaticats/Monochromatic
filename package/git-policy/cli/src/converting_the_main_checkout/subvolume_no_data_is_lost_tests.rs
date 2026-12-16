//! Controls for issue 6420:
//! the four ways the released checkout migration lost a person's data,
//! and the three faults the same issue names beside them.
//!
//! Each control reaches its state through the command's own seam for a change made during a pass
//! (`subvolume_sync::watch_entries`),
//! or through a plain write between two commands,
//! and each asserts the bytes themselves:
//! a person's content is either where the command says it kept it or it is lost,
//! so no assertion here rests on a modification time,
//! on the code's own bookkeeping or on a count.
//!
//! Every control runs twice:
//! once on the stand-in platform (`PlainPlatform`),
//! which copies a tree on a plain directory and exchanges two names with the kernel's own rename,
//! so that arm needs no btrfs;
//! and once on the real platform (`LinuxPlatform`),
//! which makes a real subvolume and swaps it with the kernel's `renameat2`,
//! inside a fixture folder on the mounted btrfs test root named by `CLI_GIT_REAL_BTRFS_ROOT`.
//! The real arm is a `btrfs_` control beside each stand-in control,
//! so a run that never reached a real subvolume says so by name and never claims that coverage.
//!
//! The variable is this file's own and not `CLI_GIT_TEST_ROOT`:
//! that root is set on every run,
//! including the container gate's tmpfs,
//! so only a separate variable can say "this run wants the real subvolume controls".
//! A run that does not set it prints one line per real control naming itself and passes,
//! so an ordinary non-btrfs host or container run stays green;
//! a run that names a directory not on btrfs fails them with the filesystem it found,
//! so a real arm can never pass without a real subvolume under it.

use crate::converting_the_main_checkout::subvolume_arguments::{
    MigrateArguments,
    MigrateMode,
};
use crate::converting_the_main_checkout::subvolume_error::Interrupt;
use crate::converting_the_main_checkout::subvolume_platform::{
    LinuxPlatform,
    Platform,
};
use crate::converting_the_main_checkout::subvolume_test_support_fixtures::{
    make_checkout,
    migrate_arguments,
    run_command,
};
use crate::converting_the_main_checkout::subvolume_test_support_plain_platform::PlainPlatform;
use crate::extra_working_folders_for_one_project::walking_one_directory_of_a_copy_pass::subvolume_sync_directory_visit::watch_entries;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    BTRFS_SUBVOLUME_ROOT_INODE,
    FilesystemKind,
    filesystem_kind,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
/// The wait one command of a control is given,
/// which is the crate's own bound for a child that never answers (`child_test_process`).
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::made_fixture_folder;
/// The wait that runs one command of a control under a ceiling of the crate's own,
/// so a tool that never answers fails the control instead of holding the run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The exit status of a finished run.
const DONE: i32 = 0;

/// The exit status of a failure after the journal began.
const FAILED: i32 = 2;

/// How many bytes of one file a search for a needle reads,
/// so a file of a fixture cannot decide how much memory a control holds.
const READ_LIMIT: u64 = 1 << 20;

/// What:
///  The environment variable that names a mounted btrfs test root,
///  whose fixtures the real-subvolume controls run in.
/// Why:
///   A fixture made on a plain directory cannot make a real subvolume,
/// and `CLI_GIT_TEST_ROOT` is set even where the filesystem is a tmpfs,
/// so this one variable is the run's own statement that it has a btrfs root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_BTRFS_ROOT_VARIABLE = 'CLI_GIT_REAL_BTRFS_ROOT';
/// ```
const REAL_BTRFS_ROOT_VARIABLE: &str = "CLI_GIT_REAL_BTRFS_ROOT";

/// The prefix every real-btrfs fixture folder is named with,
/// which keeps this file's folders apart from the ones the other controls make.
const REAL_BTRFS_FIXTURE_PREFIX: &str = "native-real-btrfs";

/// The arguments of the deletion of the old tree.
fn remove_old_arguments() -> MigrateArguments {
    return MigrateArguments {
        mode: MigrateMode::RemoveOld,
        ..migrate_arguments()
    };
}

/// The arguments of a rollback.
fn rollback_arguments() -> MigrateArguments {
    return MigrateArguments {
        mode: MigrateMode::Rollback,
        ..migrate_arguments()
    };
}

/// What:
///  Set the modification and access time of a path to whole seconds after the epoch,
///  a link's own time included.
/// Why:
///   A control whose subject is what a pass decides from a modification time states that time,
/// instead of hoping the clock moved between two of its own calls
/// (`AGENTS.md`'s MGN,
/// and the crate's own rule that a control states the difference it needs).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// utimesSync(path, seconds, seconds, { noFollow: true });
/// ```
fn set_seconds(
    path: &Path,
    seconds: i64,
) {
    let times: [libc::timespec; 2] = [
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: 0,
        },
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: 0,
        },
    ];
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path text");
    // SAFETY: `name` is NUL-terminated and `times` holds two values; both outlive the call.
    let result: libc::c_int = unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            name.as_ptr(),
            times.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    assert_eq!(result, 0, "set the time of {}", path.display());
}

/// What:
///  Whether any regular file anywhere below `below` holds `needle`,
///  read through a bound per file.
/// Why:
///   This is the question the issue asks:
///  do the person's bytes still exist anywhere the command could have put them?
///  It is asked without knowing where the command keeps what it cannot place,
///  so the control passes only when the bytes survive and never because the answer was named in advance.
///  A file this cannot read is skipped:
/// a fixture's files are this user's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stands = (below, needle) => walk(below).some((file) => readFile(file).includes(needle));
/// ```
fn the_bytes_stand_below(
    below: &Path,
    needle: &[u8],
) -> bool {
    let mut pending: Vec<PathBuf> = vec![below.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(listing) = std::fs::read_dir(&directory) else {
            continue;
        };
        for item in listing.flatten() {
            let path: PathBuf = item.path();
            let Ok(kind) = item.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if bytes.len() as u64 <= READ_LIMIT
                && bytes
                    .windows(needle.len())
                    .any(|part| return part == needle)
            {
                return true;
            }
        }
    }
    return false;
}

/// Whether the path holds a loose ref file,
/// which is one regular file and not a directory.
fn is_a_loose_ref_file(path: &Path) -> bool {
    return std::fs::symlink_metadata(path)
        .map(|found| return found.is_file())
        .unwrap_or(false);
}

/// What:
///  The `f_type` the kernel's `statfs` reports for the filesystem holding `path`.
/// Why:
///   A positive control has to say which filesystem it really is,
/// and the number is the kernel's own answer,
/// not the answer of any helper that could have guessed:
/// `BTRFS_SUPER_MAGIC` is `0x9123_683e`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const magic = statfsSync(path).type; // 0x9123683e on btrfs
/// ```
fn filesystem_magic(path: &Path) -> u64 {
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path text");
    // SAFETY: `name` is NUL-terminated and outlives the call, and `facts` is a zeroed `statfs` the call fills.
    let mut facts: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers are valid for the call, which reads the name and writes the buffer.
    let result: libc::c_int = unsafe { libc::statfs(name.as_ptr(), &mut facts) };
    assert_eq!(
        result,
        0,
        "statfs {}: {}",
        path.display(),
        std::io::Error::last_os_error()
    );
    return facts.f_type as u64;
}

/// What:
///  The btrfs test root the run named,
/// or nothing after one line saying this control did not run.
/// Why:
///   `None` is the clean skip an ordinary host or container run takes;
/// a named root that is not btrfs fails the control with the filesystem it found,
/// so a control can never pass without a real btrfs filesystem under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realBtrfsTestRoot(control: string): string | undefined;
/// ```
fn real_btrfs_test_root(control: &str) -> Option<PathBuf> {
    // What: `var_os` reads the value as raw OS bytes, and `filter` drops the empty value some shells export.
    // Why:  An empty root would silently mean the current directory, which is not a btrfs root anything named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = process.env.CLI_GIT_REAL_BTRFS_ROOT || undefined;
    // ```
    let stated: Option<std::ffi::OsString> =
        std::env::var_os(REAL_BTRFS_ROOT_VARIABLE).filter(|value| return !value.is_empty());
    // What: `let ... else` binds the present value and leaves the block when it is absent.
    // Why:  The absent case is the clean skip, and the present case is the only one that runs the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named === undefined) { console.error(`REAL BTRFS CONTROL NOT RUN: ${control}`); return undefined; }
    // ```
    let Some(named) = stated else {
        eprintln!(
            "REAL BTRFS CONTROL NOT RUN: {control} ({REAL_BTRFS_ROOT_VARIABLE} is not set; set it to a \
             directory on a mounted btrfs filesystem to run this control on a real subvolume)"
        );
        return None;
    };
    // What: the named root as the owned path type its callers join names under.
    // Why:  `Path` is the borrowed sibling and cannot outlive this function's caller's need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = named;
    // ```
    let root: PathBuf = PathBuf::from(named);
    // What: `filesystem_kind` answers the kernel's kind for the path, or the primitive's error.
    // Why:  A root that is not btrfs cannot host a subvolume, and the control must fail rather than skip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = filesystemKind(root);
    // ```
    let kind: Result<FilesystemKind, _> = filesystem_kind(root.as_path());
    assert_eq!(
        kind,
        Ok(FilesystemKind::Btrfs),
        "the control {control} needs {REAL_BTRFS_ROOT_VARIABLE} to name a directory on btrfs, but {} is \
         on {kind:?}",
        root.display()
    );
    // What: the validated root, wrapped as "yes, there is one".
    // Why:  The caller makes its fixture folder under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return root;
    // ```
    return Some(root);
}

/// What:
///  A fresh fixture folder on the btrfs root the run named,
///  or nothing after the one line that says this control did not run.
/// Why:
///   The folder is made by the same maker every other fixture uses,
/// so its name carries the process's number and this call's number,
/// and two controls never share one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parent = realBtrfsTestRoot(control) && madeFixtureFolder(root, 'native-real-btrfs', name);
/// ```
fn real_btrfs_fixture(
    control: &str,
    name: &str,
) -> Option<PathBuf> {
    let root: PathBuf = real_btrfs_test_root(control)?;
    return Some(made_fixture_folder(
        root.as_path(),
        REAL_BTRFS_FIXTURE_PREFIX,
        name,
    ));
}

/// What:
///  The answer of `btrfs subvolume show` for one path.
/// Why:
///   The kernel's ioctl and the tool's reading of it are two answers,
/// and the positive control wants the tool's,
/// which names a subvolume and refuses a plain directory.
///  The tool is waited for within `CHILD_TEST_DEADLINE`,
/// so a tool that never answers fails the control it stands in instead of holding the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = outputOfWithinBound(command, CHILD_TEST_DEADLINE);   // throws at the ceiling
/// ```
fn btrfs_subvolume_show(path: &Path) -> std::process::Output {
    // What: `Command::new("btrfs")` builds the tool's own command, which the next line gives its words and its path.
    // Why:  the answer the positive control wants is the tool's own reading of the B-tree, so the real `btrfs` runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('btrfs').args(['subvolume', 'show', path]);
    // ```
    let mut command: std::process::Command = std::process::Command::new("btrfs");
    command.args(["subvolume", "show"]).arg(path);
    // What: `Stdio::null()` gives the tool the null device on standard input, which is where `Command::output()` put it.
    // Why:  the tool asks no question of its own, so it must never read the input of the run that started the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdin('ignore');
    // ```
    command.stdin(std::process::Stdio::null());
    // What: `output_of_within_bound` runs the tool and ends it at `CHILD_TEST_DEADLINE`, keeping what it printed.
    // Why:  the tool answered in 5 to 7 ms to the account it refuses and in 22 to 28 ms as root on a loopback mount
    // measured on `bw-wait-1` (btrfs-progs 6.6.3), and the ceiling only stops a hang: a tool that never answered had
    // held the run until the harness ended it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = outputOfWithinBound(command, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    return output_of_within_bound(&mut command, CHILD_TEST_DEADLINE).expect(
        "btrfs-progs is installed, as a mounted btrfs test root needs it, and it answers `btrfs subvolume show` \
         within `CHILD_TEST_DEADLINE`",
    );
}

/// What:
///  Whether `btrfs subvolume show` names the path as a subvolume,
///  or `None` where the tool needs root and this run is an ordinary account.
/// Why:
///   The tool searches the filesystem's B-tree and answers `Operation not permitted` to an account that is not root,
///  measured with btrfs-progs 6.6.3 on kernel 6.8,
///  so an ordinary account run says once that the tool did not run and rests on the kernel's own two answers:
///  the filesystem magic and the inode btrfs gives a subvolume root.
///  A tool that refuses for any other reason fails the control,
///  because that answer would be about the subvolume and not about the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function btrfsSubvolumeShowSaysSubvolume(path) {
///   const shown = spawnSync('btrfs', ['subvolume', 'show', path]);
///   if (shown.status === 0) return shown.stdout.includes('Subvolume ID');
///   if (!shown.stderr.includes('Operation not permitted')) throw new Error(shown.stderr);
///   console.error(`BTRFS TOOL NOT RUN: ${path}`);
///   return undefined;
/// }
/// ```
fn btrfs_subvolume_show_says_subvolume(path: &Path) -> Option<bool> {
    let shown: std::process::Output = btrfs_subvolume_show(path);
    if shown.status.success() {
        return Some(String::from_utf8_lossy(shown.stdout.as_slice()).contains("Subvolume ID"));
    }
    let refused: String = String::from_utf8_lossy(shown.stderr.as_slice()).to_string();
    assert!(
        refused.contains("Operation not permitted"),
        "btrfs subvolume show refused {} for a reason that is not the account's privilege: {refused}",
        path.display()
    );
    eprintln!(
        "BTRFS TOOL NOT RUN: btrfs subvolume show needs root on this kernel ({} answered: {}); the kernel's own \
         statfs magic and subvolume root inode prove the subvolume",
        path.display(),
        refused.trim()
    );
    return None;
}

/// A checkout migrated to the end on one platform,
/// inside the fixture folder `parent`.
fn migrated(
    platform: &dyn Platform,
    parent: &Path,
) -> PathBuf {
    let root: PathBuf = make_checkout(parent, "repo");
    let (code, lines) = run_command(
        platform,
        &migrate_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    return root;
}

//region One scenario per control, run on whichever platform the caller names

/// What:
///  The ordinary case the other controls are paired with:
///  a quiet tree's original is deleted at status 0,
///  and nothing is kept beside the checkout but the checkout.
/// Why:
///   A proof that kept something of every tree would pass every control here while making the command useless,
/// so the plain deletion is asserted to finish and to leave nothing beside the checkout.
fn a_quiet_tree_is_deleted_with_nothing_kept_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    let (code, lines) = run_command(
        platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    // The claim file a command leaves beside the checkout records who owns it and needs no cleanup, so only the folders
    //  are compared: what a deletion keeps is a folder, and a quiet tree leaves none.
    let mut beside: Vec<String> = Vec::new();
    for item in std::fs::read_dir(parent).expect("listing").flatten() {
        if item.file_type().expect("type").is_dir() {
            beside.push(item.file_name().to_string_lossy().to_string());
        }
    }
    assert_eq!(beside, vec![String::from("repo")], "{lines:#?}");
    assert_eq!(
        std::fs::read(root.join("README.md")).expect("the checkout"),
        b"readme\n"
    );
    remove(parent);
}

/// What:
///  A file the original tree holds with an older modification time and newer bytes is not lost
///  when the original tree is deleted.
/// Why:
///   This is the first loss of issue 6420:
/// the carry takes the checkout's copy for the newer one because its own time is later,
/// so the original tree's bytes reached neither tree and the deletion took them away at status 0.
fn a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    std::fs::write(
        layout.old_path.join("README.md"),
        b"put back from a backup\n",
    )
    .expect("old tree");
    set_seconds(layout.old_path.join("README.md").as_path(), 1_000_000_000);
    let (code, lines) = run_command(
        platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent, b"put back from a backup\n"),
        "the bytes the checkout did not hold are gone: {lines:#?}"
    );
    assert_eq!(
        std::fs::read(root.join("README.md")).expect("the checkout's own"),
        b"readme\n",
        "the checkout's copy is not replaced by an older time"
    );
    remove(parent);
}

/// What:
///  A write into the original tree that keeps the size and the modification time of its copy is not lost.
/// Why:
///   The carry compares size,
/// modification time and mode,
/// so a write that keeps all three makes the two files equal to it while their bytes differ,
/// and the write went with the old tree (issue 6420).
fn a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    let copy: std::fs::Metadata = std::fs::metadata(root.join("README.md")).expect("the copy");
    std::fs::write(layout.old_path.join("README.md"), b"WEIRD!\n").expect("the same size");
    set_seconds(layout.old_path.join("README.md").as_path(), copy.mtime());
    let (code, lines) = run_command(
        platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent, b"WEIRD!\n"),
        "the write the carry took for an unchanged copy is gone: {lines:#?}"
    );
    remove(parent);
}

/// What:
///  A file written into the original tree while the carry runs is not lost,
///  though the carry read its size and time before the write landed.
/// Why:
///   This is the second loss of issue 6420:
/// the pass lists a folder and then judges each entry by the metadata of that listing,
/// so a write that lands in between leaves the entry looking equal to its copy while its bytes are not there.
/// The write is planted at the seam between the listing and the entry's own turn.
fn a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    let watched: PathBuf = layout.old_path.join("src/main.rs");
    let written: PathBuf = watched.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        if path != watched || done {
            return;
        }
        done = true;
        std::fs::write(&written, b"written while the carry ran\n").expect("the write");
    })));
    let answer = run_command(
        platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent, b"written while the carry ran\n"),
        "the write that landed in the window is gone: {lines:#?}"
    );
    remove(parent);
}

/// What:
///  The bytes of a file with several names,
/// written while the carry runs,
/// are not lost.
/// Why:
///   This is the third loss of issue 6420:
/// the two names share one inode,
/// so the write lands under both,
/// and a pass that judged each name equal to its copy lost the same bytes under two names at once.
fn the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    let first: PathBuf = layout.old_path.join("src/main.rs");
    let second: PathBuf = layout.old_path.join("ignored/main-link.rs");
    assert_eq!(
        std::fs::metadata(&first).expect("first").ino(),
        std::fs::metadata(&second).expect("second").ino(),
        "the fixture holds one file under two names"
    );
    let watched: PathBuf = first.clone();
    let written: PathBuf = first.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        if path != watched || done {
            return;
        }
        done = true;
        std::fs::write(&written, b"written under both names\n").expect("the write");
    })));
    let answer = run_command(
        platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent, b"written under both names\n"),
        "the bytes under the two names are gone: {lines:#?}"
    );
    remove(parent);
}

/// What:
///  A file the checkout holds with other bytes than the original tree's copy,
///  and an older time,
///  is not lost when a rollback deletes the subvolume that holds it.
/// Why:
///   This is the first loss as `--rollback` makes it (issue 6420):
/// the carry-back takes the original tree's copy for the newer one because its time is later,
/// so the checkout's bytes reached neither tree and the rollback deleted the subvolume at status 0.
fn a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    std::fs::write(root.join("README.md"), b"written in the checkout\n").expect("the checkout");
    set_seconds(root.join("README.md").as_path(), 1_000_000_000);
    let (code, lines) = run_command(
        platform,
        &rollback_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent, b"written in the checkout\n"),
        "the checkout's bytes went with the subvolume: {lines:#?}"
    );
    assert_eq!(
        std::fs::read(root.join("README.md")).expect("the restored tree"),
        b"readme\n"
    );
    remove(parent);
}

/// What:
///  A file turned into a named pipe after the folder listing does not wait for a writer,
///  and the migration finishes with no index lock left.
/// Why:
///   This is the fourth loss of issue 6420:
/// the listing said the name held a regular file,
/// the name holds a pipe by the time the copy opens it,
/// and opening a pipe for reading waits for a writer that never comes while the migration holds `.git/index.lock`,
/// so every Git command in the checkout was blocked with nothing said and no end
/// (the round that met it reported 3 h 44 min,
/// which is why this control is run under a bound by its caller).
fn a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = make_checkout(parent, "repo");
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    // A file of one name, because a file with several names is hard-linked to the pass's earlier copy of the same inode
    //  and never opened at all, and the wait this control is about sits inside that open.
    let watched: PathBuf = root.join("README.md");
    let planted: PathBuf = watched.clone();
    // The copy the last delta would take for unchanged is taken away too, because a pass that finds the destination's
    //  entry equal to the listing never opens the source either.
    let copy_taken_away: PathBuf = layout.new_path.join("README.md");
    let lock: PathBuf = root.join(".git/index.lock");
    let lock_in_the_seam: PathBuf = lock.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        // Only the last delta runs under the lock, and only there is the pipe planted: the passes before it copy the file.
        if path != watched || done || !lock_in_the_seam.exists() {
            return;
        }
        done = true;
        std::fs::remove_file(&copy_taken_away).expect("take the copy away");
        std::fs::remove_file(&planted).expect("take the file away");
        crate::converting_the_main_checkout::subvolume_sync_attrs_fifo::make_fifo(
            planted.as_path(),
            0o600,
        )
        .expect("the pipe");
    })));
    let answer = run_command(
        platform,
        &migrate_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        !lock.exists(),
        "the migration gave the index lock back: {lines:#?}"
    );
    remove(parent);
}

/// What:
///  A pass that fails while the migration holds the index lock gives the lock back.
/// Why:
///  A lock left in `.git` makes real Git answer "Unable to create index.lock" for every index write
///  until a person removes a file this program made (issue 6420).
///  The failure planted here is a real one,
/// a directory the pass cannot list,
/// and not a simulated kill.
fn a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    // A root account lists every directory, so the failure this control plants cannot be made by one.
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("CONTROL NOT RUN: a root account can list a mode-000 directory");
        return;
    }
    let root: PathBuf = make_checkout(parent, "repo");
    let lock: PathBuf = root.join(".git/index.lock");
    let lock_in_the_seam: PathBuf = lock.clone();
    let closed: PathBuf = root.join("src/deep/er");
    let watched: PathBuf = closed.clone();
    let doomed: PathBuf = closed.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        if path != watched || done || !lock_in_the_seam.exists() {
            return;
        }
        done = true;
        std::fs::set_permissions(&doomed, std::os::unix::fs::PermissionsExt::from_mode(0o000))
            .expect("close the directory");
    })));
    let answer = run_command(
        platform,
        &migrate_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, FAILED, "{lines:#?}");
    std::fs::set_permissions(
        closed.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("open the directory for the removal");
    assert!(
        !lock.exists(),
        "the index lock of a failed pass is given back: {lines:#?}"
    );
    remove(parent);
}

/// What:
///  A rollback says which entries the restored tree holds that the checkout no longer does.
/// Why:
///   A rollback restores the original directory as it was and deletes nothing from it,
/// so every file deleted from the checkout since the migration is there again,
/// and putting it back without a word is what issue 6420 names.
fn the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    std::fs::remove_file(root.join("src/main.rs")).expect("deleted in the checkout");
    let (code, lines) = run_command(
        platform,
        &rollback_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    let said: bool = lines.iter().any(|line: &String| {
        return line.contains("src/main.rs") && line.contains("restored tree");
    });
    assert!(said, "the rollback names what it puts back: {lines:#?}");
    assert!(
        root.join("src/main.rs").exists(),
        "the rollback restores the directory as it was"
    );
    remove(parent);
}

/// What:
///  A rollback reads the ref the checkout packed instead of the loose file the original tree kept,
///  so a branch that moved since the migration is at its new commit afterwards.
/// Why:
///   `git pack-refs` writes the value into `.git/packed-refs` and removes the loose file,
/// and Git reads a loose file before the packed value.
/// The carry-back copies the checkout's `packed-refs` and never deletes,
/// so the original tree's loose file would keep the value the branch had at the migration (issue 6420).
fn a_rollback_reads_the_ref_the_checkout_packed_on(
    platform: &dyn Platform,
    parent: &Path,
) {
    let root: PathBuf = migrated(platform, parent);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    git(
        root.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=after the migration",
        ],
    );
    let moved: String = git_text(root.as_path(), &["rev-parse", "HEAD"]);
    git(root.as_path(), &["pack-refs", "--all"]);
    let branch: String = git_text(root.as_path(), &["symbolic-ref", "--short", "HEAD"]);
    let loose_in_the_checkout: PathBuf = root.join(".git/refs/heads").join(&branch);
    let loose_in_the_original: PathBuf = layout.old_path.join(".git/refs/heads").join(&branch);
    assert!(
        !loose_in_the_checkout.exists(),
        "packing the refs leaves no loose file in the checkout"
    );
    assert!(
        is_a_loose_ref_file(&loose_in_the_original),
        "the original tree keeps the loose file of the migration's commit"
    );
    let (code, lines) = run_command(
        platform,
        &rollback_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert_eq!(
        git_text(root.as_path(), &["rev-parse", "HEAD"]),
        moved,
        "the restored tree reads the commit the checkout packed: {lines:#?}"
    );
    assert!(
        !loose_in_the_checkout.exists(),
        "the loose file the checkout packed no longer shadows the packed value: {lines:#?}"
    );
    remove(parent);
}

//endregion

//region The controls on the stand-in platform, which needs no btrfs

/// A quiet tree's deletion keeps nothing.
#[test]
fn a_quiet_tree_is_deleted_with_nothing_kept() {
    a_quiet_tree_is_deleted_with_nothing_kept_on(
        &PlainPlatform::new(),
        fixture("no-loss-quiet").as_path(),
    );
}

/// A file of the old tree with an older time and newer bytes is not lost.
#[test]
fn a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost() {
    a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost_on(
        &PlainPlatform::new(),
        fixture("no-loss-older-time").as_path(),
    );
}

/// A write that keeps the size and the time of its copy is not lost.
#[test]
fn a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost() {
    a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost_on(
        &PlainPlatform::new(),
        fixture("no-loss-same-size").as_path(),
    );
}

/// A file written into the old tree while the carry runs is not lost.
#[test]
fn a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost() {
    a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost_on(
        &PlainPlatform::new(),
        fixture("no-loss-write-in-window").as_path(),
    );
}

/// The bytes of a hard link written while the carry runs are not lost.
#[test]
fn the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost() {
    the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost_on(
        &PlainPlatform::new(),
        fixture("no-loss-hard-link-window").as_path(),
    );
}

/// A checkout file the original tree holds with other bytes survives a rollback.
#[test]
fn a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback() {
    a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback_on(
        &PlainPlatform::new(),
        fixture("no-loss-rollback-older-time").as_path(),
    );
}

/// A file turned into a named pipe after the listing is not waited for.
#[test]
fn a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for() {
    a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for_on(
        &PlainPlatform::new(),
        fixture("no-loss-named-pipe").as_path(),
    );
}

/// A failure while the migration holds the index lock gives the lock back.
#[test]
fn a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back() {
    a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back_on(
        &PlainPlatform::new(),
        fixture("no-loss-lock-on-failure").as_path(),
    );
}

/// The rollback says which entries it puts back that the checkout deleted.
#[test]
fn the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted() {
    the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted_on(
        &PlainPlatform::new(),
        fixture("no-loss-rollback-says").as_path(),
    );
}

/// A rollback reads the ref the checkout packed.
#[test]
fn a_rollback_reads_the_ref_the_checkout_packed() {
    a_rollback_reads_the_ref_the_checkout_packed_on(
        &PlainPlatform::new(),
        fixture("no-loss-packed-refs").as_path(),
    );
}

//endregion

//region The same controls on the real platform, on the btrfs root the run names

/// The quiet deletion on a real subvolume.
#[test]
fn btrfs_a_quiet_tree_is_deleted_with_nothing_kept() {
    let Some(parent) =
        real_btrfs_fixture("btrfs_a_quiet_tree_is_deleted_with_nothing_kept", "quiet")
    else {
        return;
    };
    a_quiet_tree_is_deleted_with_nothing_kept_on(&LinuxPlatform::default(), parent.as_path());
}

/// The older-time file of the old tree on a real subvolume.
#[test]
fn btrfs_a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost",
        "older-time",
    ) else {
        return;
    };
    a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The same-size write of the old tree on a real subvolume.
#[test]
fn btrfs_a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost",
        "same-size",
    ) else {
        return;
    };
    a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The write that lands in the carry's window on a real subvolume.
#[test]
fn btrfs_a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost",
        "write-in-window",
    ) else {
        return;
    };
    a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The bytes of a hard link on a real subvolume.
#[test]
fn btrfs_the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost",
        "hard-link-window",
    ) else {
        return;
    };
    the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The rollback's carry of a checkout file on a real subvolume.
#[test]
fn btrfs_a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback()
 {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback",
        "rollback-older-time",
    ) else {
        return;
    };
    a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The named pipe planted after the listing,
/// on a real subvolume.
#[test]
fn btrfs_a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for",
        "named-pipe",
    ) else {
        return;
    };
    a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The index lock given back by a failed pass,
/// on a real subvolume.
#[test]
fn btrfs_a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back",
        "lock-on-failure",
    ) else {
        return;
    };
    a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The rollback's naming of restored entries,
/// on a real subvolume.
#[test]
fn btrfs_the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted",
        "rollback-says",
    ) else {
        return;
    };
    the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted_on(
        &LinuxPlatform::default(),
        parent.as_path(),
    );
}

/// The packed ref read by a rollback,
/// on a real subvolume.
#[test]
fn btrfs_a_rollback_reads_the_ref_the_checkout_packed() {
    let Some(parent) = real_btrfs_fixture(
        "btrfs_a_rollback_reads_the_ref_the_checkout_packed",
        "packed-refs",
    ) else {
        return;
    };
    a_rollback_reads_the_ref_the_checkout_packed_on(&LinuxPlatform::default(), parent.as_path());
}

//endregion

/// What:
///  The positive control the real arm rests on:
///  the root the run named is the btrfs superblock magic itself,
///  and a subvolume the platform makes there is a real one
///  that the kernel's exchange moves and the platform's destroy removes.
/// Why:
///   A control that made a plain directory would pass every byte assertion here while proving nothing about btrfs,
/// so this one asks the kernel for the filesystem's `f_type`,
/// asks `btrfs subvolume show` to name the subvolume,
/// and reads the subvolume root inode both before and after the exchange.
#[test]
fn btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes() {
    let control: &str = "btrfs_the_real_root_is_btrfs_and_exchanges_real_subvolumes";
    let Some(root) = real_btrfs_test_root(control) else {
        return;
    };
    let magic: u64 = filesystem_magic(root.as_path());
    assert_eq!(
        magic,
        libc::BTRFS_SUPER_MAGIC as u64,
        "the root {} the run named is on the filesystem magic {magic:#x}, not on BTRFS_SUPER_MAGIC",
        root.display()
    );
    assert_eq!(
        filesystem_kind(root.as_path()),
        Ok(FilesystemKind::Btrfs),
        "the root {} is on btrfs",
        root.display()
    );
    let fixture: PathBuf = made_fixture_folder(
        root.as_path(),
        REAL_BTRFS_FIXTURE_PREFIX,
        "positive-control",
    );
    let platform: LinuxPlatform = LinuxPlatform::default();
    let subvolume: PathBuf = fixture.join("left");
    let plain: PathBuf = fixture.join("right");
    platform
        .create_subvolume(subvolume.as_path())
        .expect("the kernel makes a subvolume");
    std::fs::create_dir(plain.as_path()).expect("a plain directory beside it");
    assert_eq!(platform.is_subvolume_root(subvolume.as_path()), Ok(true));
    assert_eq!(platform.is_subvolume_root(plain.as_path()), Ok(false));
    assert_ne!(
        btrfs_subvolume_show_says_subvolume(subvolume.as_path()),
        Some(false),
        "btrfs subvolume show names {}",
        subvolume.display()
    );
    assert_eq!(
        std::fs::metadata(subvolume.as_path())
            .expect("the subvolume")
            .ino(),
        BTRFS_SUBVOLUME_ROOT_INODE,
        "a subvolume root is the inode btrfs gives it"
    );
    platform
        .exchange(subvolume.as_path(), plain.as_path())
        .expect("the kernel exchanges a subvolume with a directory");
    assert_eq!(
        platform.is_subvolume_root(plain.as_path()),
        Ok(true),
        "the subvolume stands where the exchange put it"
    );
    assert_eq!(
        platform.is_subvolume_root(subvolume.as_path()),
        Ok(false),
        "the exchanged directory is no subvolume"
    );
    assert_ne!(
        btrfs_subvolume_show_says_subvolume(plain.as_path()),
        Some(false),
        "btrfs subvolume show names {}",
        plain.display()
    );
    platform
        .destroy_subvolume(plain.as_path())
        .expect("the kernel destroys the subvolume");
    assert!(
        std::fs::symlink_metadata(plain.as_path()).is_err(),
        "the destroyed subvolume is gone"
    );
    remove(fixture.as_path());
}
