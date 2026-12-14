//! The toolchain repair's controls:
//! which launcher records are stale,
//! the order and gating of the two mpm-shadow runs,
//! and the notices a repair leaves for the person.
//!
//! They stand beside `StartDirectory`,
//! because every scene hands the repair a directory of the program's own read,
//! and the notice list one of them reads is the program's own,
//! while a file the placement data places in `fix-packages-after-copying-a-folder` may name neither
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

/// What:
///  The program's own wait for a child,
///  and the library's own deadline for a child of a test.
/// Why:
///  The short-lived `true` below ends by itself,
///  and a bare `wait_with_output()` on one that never did would hold the control for ever;
///  this file is a control of the repair,
///  so the program's wait is the one it takes,
///  and the deadline came with `child_test_process` into the test-folders library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { waitWithin } from '../process/child-waited-for-within-a-ceiling';
/// // import { CHILD_TEST_DEADLINE } from 'monochromatic-disposable-test-folders';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::repair_toolchain;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::repair_toolchain_awaiting;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::launcher_records::stale_launch_records;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::the_commands_a_repair_prints::manual_command;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// Import both lock file names,
/// both program names,
/// and the record byte bound the controls write at.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::{
    CHROMAPM_LOCK_FILE,
    CHROMAPM_PROGRAM,
    EARLIER_LOCK_FILE,
    EARLIER_PROGRAM,
    LONGEST_RECORD,
};
/// Import the one bounded read both readers of the launcher directory take,
/// and the same read refused when its bytes are not text.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::object_identity::{
    read_at_most,
    read_text_at_most,
};

/// What:
///  The bound after which a tool of these controls would be announced,
///  which none of them is about:
///  an hour,
///  so no tool a control here waits for is announced while it waits.
/// Why:
///  A notice inside a control would put a line on the process's standard error and make a run's own output say
///  something no control asked for;
///  one name per value keeps a control that is about something else from carrying a figure of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NOTICE_INSIDE_A_CONTROL = 3_600_000;
/// ```
const NO_NOTICE_INSIDE_A_CONTROL: Duration = Duration::from_secs(3600);

/// What:
///  The longest a tool's start is given in these controls,
///  which none of them is about.
/// Why:
///  The fixture programs a control starts answer their start at once,
///  so a bound no control reaches keeps a start's bound out of what a control measures.
const A_START_NO_CONTROL_REACHES: Duration = Duration::from_secs(60);

/// What:
///  The longest a notice's write is given in these controls,
///  which none of them is about.
/// Why:
///  No control here stops draining a descriptor,
///  so a write a reader could hold is a state only the notice's own control in
///  `the_real_git_and_the_stand_ins_a_control_starts/the_tool_a_repair_runs_tests.rs` builds.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// The launcher directory of a worktree,
/// relative to its root.
const LAUNCHERS: &str = ".cache/toolchain-launchers";

/// Write a launcher record that names `lock`.
fn record(
    destination: &Path,
    name: &str,
    lock: &Path,
) {
    let directory: PathBuf = destination.join(LAUNCHERS);
    std::fs::create_dir_all(&directory).expect("launchers");
    let text: String = format!(
        "{{\"toolId\":\"{name}\",\"lockFile\":\"{}\",\"real\":\"/tools/real\",\"scope\":\"repo\"}}",
        lock.display()
    );
    std::fs::write(directory.join(format!("{name}.launch")), text).expect("record");
}

/// A destination,
/// a fixture directory for tools and the environment that searches it.
fn scene(name: &str) -> (PathBuf, PathBuf, PathBuf, RepairEnvironment) {
    let root: PathBuf = fixture(name);
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(&destination).expect("destination");
    std::fs::create_dir_all(&bin).expect("bin");
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(bin.clone().into_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 1,
        start_directory: Ok(root.to_path_buf()),
    };
    return (root, destination, bin, environment);
}

/// Only records that name another lock are stale;
/// a record of this worktree and a file that is not a record are not.
#[test]
fn finds_the_records_that_name_another_lock() {
    let (root, destination, _bin, _environment) = scene("toolchain-stale");
    record(
        &destination,
        "own",
        destination.join("toolchain.lock.json").as_path(),
    );
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    std::fs::write(destination.join(LAUNCHERS).join("junk.launch"), b"not json").expect("junk");
    std::fs::write(destination.join(LAUNCHERS).join("tool"), b"binary").expect("launcher");
    let stale: Vec<PathBuf> = stale_launch_records(destination.as_path());
    assert_eq!(
        stale,
        vec![destination.join(LAUNCHERS).join("foreign.launch")]
    );
    remove(&root);
}

/// A worktree with no launcher directory has nothing stale.
#[test]
fn a_worktree_without_launchers_has_nothing_stale() {
    let (root, destination, _bin, _environment) = scene("toolchain-none");
    assert!(stale_launch_records(destination.as_path()).is_empty());
    remove(&root);
}

/// The summary line a real `chromapm install` prints on standard output.
///  The counter words are the ones every install of either program prints;
///  only the prefix moved with the rename.
const SUMMARY: &str = "chromapm install: 3 installed, 62 unchanged, 0 failed";

/// The summary line a real `mpm-shadow install` prints,
/// which is the same counter after the prefix of the layout older
/// than the rename.
const EARLIER_SUMMARY: &str = "toolchain install: 3 installed, 62 unchanged, 0 failed";

/// What:
///  A fixture install of `program` that records every start,
///  prints `summary` on standard output,
///  rewrites the record of the launcher named `rewrites` (which is the one an install of a real lock answers for),
///  and exits with `install_status`.
/// Why:
///  A control of this release's layout needs a `chromapm` and one of the older layout needs an `mpm-shadow`,
///  and both write the record under the name the worktree's own lock has,
///  so one body makes either program.
fn fake_install(
    root: &Path,
    bin: &Path,
    destination: &Path,
    program: &str,
    lock_file: &str,
    summary: &str,
    rewrites: &str,
    install_status: i32,
) {
    let script: String = format!(
        // The install's own children read the search path the repair resolved it on, so the fixture rewrites its launcher
        //  record with the shell's own `printf` and reaches no other program.
        "#!/bin/sh\necho \"{program} $* in $(pwd -P) root=$MONOCHROMATIC_WORKTREE_ROOT\" >> '{record}'\necho '{summary}'\nif [ {install_status} -eq 0 ]; then printf '{{\"lockFile\":\"%s\"}}\n' '{own}' > '{launch}'; fi\nexit {install_status}\n",
        record = root.join("record").display(),
        launch = destination
            .join(LAUNCHERS)
            .join(format!("{rewrites}.launch"))
            .display(),
        own = destination.join(lock_file).display(),
    );
    executable(bin.join(program).as_path(), script.as_bytes());
}

/// What:
///  A fixture `chromapm` that installs from `lock_file` and prints this release's summary.
/// Why:
///  Every control whose worktree holds `chromapm.lock.json` is installed by this program,
///  so its start is what those controls read.
fn fake_chromapm(
    root: &Path,
    bin: &Path,
    destination: &Path,
    lock_file: &str,
    rewrites: &str,
    install_status: i32,
) {
    fake_install(
        root,
        bin,
        destination,
        CHROMAPM_PROGRAM,
        lock_file,
        SUMMARY,
        rewrites,
        install_status,
    );
}

/// What:
///  A fixture `mpm-shadow` that installs from `lock_file` and prints the summary of the layout older than the rename.
/// Why:
///  A worktree that keeps `toolchain.lock.json` is installed by this program,
///  and its own prefix is what proves the repair still reads the line an older program prints.
fn fake_mpm_shadow(
    root: &Path,
    bin: &Path,
    destination: &Path,
    lock_file: &str,
    rewrites: &str,
    install_status: i32,
) {
    fake_install(
        root,
        bin,
        destination,
        EARLIER_PROGRAM,
        lock_file,
        EARLIER_SUMMARY,
        rewrites,
        install_status,
    );
}

/// What:
///  Write the worktree's toolchain lock under `lock_file`,
///  declaring one tool with these bins,
///  which are the launcher names an install of that lock rewrites.
/// Why:
///  Which file holds the lock is what says which layout the worktree is in,
///  and each layout's controls write their own name.
fn lock(
    destination: &Path,
    lock_file: &str,
    bins: &[&str],
) {
    let declared: Vec<String> = bins.iter().map(|bin| format!("\"{bin}\"")).collect();
    let text: String = format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"cargo:own\":{{\"bins\":[{}]}}}}}}",
        declared.join(",")
    );
    std::fs::write(destination.join(lock_file), text).expect("lock");
}

/// Write the launcher a record sits beside,
/// which is a file an install writes and nothing but a copy leaves behind.
fn launcher(
    destination: &Path,
    name: &str,
) {
    std::fs::create_dir_all(destination.join(LAUNCHERS)).expect("launchers");
    std::fs::write(
        destination.join(LAUNCHERS).join(name),
        b"#!/bin/sh\nexit 0\n",
    )
    .expect("launcher");
}

/// The install runs once,
/// frozen,
/// in the worktree with the worktree as the toolchain root,
/// whether or not the installed tools
///  already match the lock (the owner accepted an online install during an add),
/// and the summary is reported.
#[test]
fn installs_frozen_once_in_the_worktree_and_reports_the_summary() {
    let (root, destination, bin, environment) = scene("toolchain-install");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "foreign", 0);
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    assert_eq!(finding.tool, Tool::Toolchain);
    let Outcome::Repaired {
        detail,
        ..
    } = &finding.outcome
    else {
        panic!("expected a success: {finding:?}")
    };
    assert!(
        detail.contains("3 installed"),
        "the summary of what was installed is kept: {detail}"
    );
    let recorded: String = std::fs::read_to_string(root.join("record")).expect("record");
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(lines.len(), 1, "{recorded}");
    // The program's own name leads the line, so the control proves which of the two programs ran.
    assert!(
        lines[0].starts_with(format!("{CHROMAPM_PROGRAM} install").as_str())
            && lines[0].contains("--frozen-lockfile"),
        "{recorded}"
    );
    assert!(
        lines[0].contains(destination.to_str().expect("utf8")),
        "{recorded}"
    );
    remove(&root);
}

/// What:
///  A worktree that keeps the lock of the layout older than the rename is installed by `mpm-shadow`,
///  and the summary an older program prints is read as the one a newer program prints is.
/// Why:
///  Both layouts are live at once,
///  and a worktree whose lock is `toolchain.lock.json` is read by no `chromapm` at all;
///  handing it to this release's program would leave its launchers naming another checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(destination, EARLIER_LOCK_FILE, ['own']); record('foreign', source); standIn('mpm-shadow');
/// assert(await repairToolchain(destination)).detail.includes('mpm-shadow') && started('mpm-shadow install --frozen-lockfile');
/// ```
#[test]
fn a_worktree_of_the_older_layout_is_installed_by_the_program_that_reads_its_lock() {
    let (root, destination, bin, environment) = scene("toolchain-earlier-layout");
    // The stale record must be a declared launcher for the installer to repair it.
    lock(&destination, EARLIER_LOCK_FILE, &["foreign"]);
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    fake_mpm_shadow(&root, &bin, &destination, EARLIER_LOCK_FILE, "foreign", 0);
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    assert_eq!(finding.tool, Tool::Toolchain);
    let Outcome::Repaired {
        detail,
        ..
    } = &finding.outcome
    else {
        panic!("expected a success: {finding:?}")
    };
    assert!(
        detail.contains(EARLIER_PROGRAM),
        "the finding names the program that rebuilt the links: {detail}"
    );
    assert!(
        detail.contains("3 installed"),
        "the summary of an older program is read: {detail}"
    );
    let recorded: String = std::fs::read_to_string(root.join("record")).expect("record");
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(lines.len(), 1, "{recorded}");
    assert!(
        lines[0].starts_with(format!("{EARLIER_PROGRAM} install").as_str())
            && lines[0].contains("--frozen-lockfile"),
        "the older layout's own program ran: {recorded}"
    );
    remove(&root);
}

/// What:
///  A worktree that keeps this release's lock is installed by `chromapm`
///  even when an `mpm-shadow` sits beside it on the search path,
///  because only this release's program reads that lock.
/// Why:
///  A repair that prefers the other program hands a `chromapm.lock.json` to a program that cannot read it,
///  and the worktree keeps the launchers of the checkout it was copied from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(destination, CHROMAPM_LOCK_FILE, ['own']); record('foreign', source); standIn('chromapm'); standIn('mpm-shadow');
/// assert(started().length === 1 && started()[0].startsWith('chromapm install'));
/// ```
#[test]
fn a_worktree_of_this_layout_is_installed_by_this_releases_program() {
    let (root, destination, bin, environment) = scene("toolchain-this-layout");
    // The stale record must be a declared launcher for the installer to repair it.
    lock(&destination, CHROMAPM_LOCK_FILE, &["foreign"]);
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "foreign", 0);
    // The other layout's program is there and must not be the one that runs.
    fake_mpm_shadow(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "foreign", 1);
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    let recorded: String = std::fs::read_to_string(root.join("record")).expect("record");
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(lines.len(), 1, "{recorded}");
    assert!(
        lines[0].starts_with(format!("{CHROMAPM_PROGRAM} install").as_str()),
        "this release's program ran, and only it: {recorded}"
    );
    assert!(
        matches!(finding.outcome, Outcome::Repaired { .. }),
        "the install this release's program ran repaired the worktree: {finding:?}"
    );
    remove(&root);
}

/// A failing install never fails the add:
/// it is a failure finding with the reason and the person's own command.
#[test]
fn a_failing_install_names_its_reason_and_the_command() {
    let (root, destination, bin, environment) = scene("toolchain-install-fails");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "foreign", 1);
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    let Outcome::Failed {
        reason,
        run_instead,
    } = finding.outcome
    else {
        panic!("expected a failure")
    };
    assert!(reason.contains("exit status"), "{reason}");
    assert!(
        run_instead.contains(manual_command(destination.as_path())),
        "{run_instead}"
    );
    remove(&root);
}

/// An install that leaves a stale record is a failure,
/// not a success.
#[test]
fn a_record_that_stays_stale_is_a_failure() {
    let (root, destination, bin, environment) = scene("toolchain-stays");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    executable(bin.join("mpm-shadow").as_path(), b"#!/bin/sh\nexit 0\n");
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    assert!(
        matches!(finding.outcome, Outcome::Failed { .. }),
        "{finding:?}"
    );
    remove(&root);
}

/// No stale record,
/// no start;
/// no `mpm-shadow` anywhere,
/// a failure that names the command.
#[test]
fn applies_only_to_stale_records_and_reports_a_missing_tool() {
    let (root, destination, bin, environment) = scene("toolchain-applies");
    executable(
        bin.join("mpm-shadow").as_path(),
        format!(
            "#!/bin/sh\necho started >> '{}'\n",
            root.join("record").display()
        )
        .as_bytes(),
    );
    record(
        &destination,
        "own",
        destination.join("toolchain.lock.json").as_path(),
    );
    assert!(repair_toolchain(destination.as_path(), &environment, &the_program()).is_none());
    assert!(!root.join("record").exists());
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    std::fs::remove_file(bin.join("mpm-shadow")).expect("remove tool");
    let Some(Finding {
        outcome: Outcome::Failed {
            run_instead,
            ..
        },
        ..
    }) = repair_toolchain(destination.as_path(), &environment, &the_program())
    else {
        panic!("expected a failure")
    };
    assert!(
        run_instead.contains(manual_command(destination.as_path())),
        "{run_instead}"
    );
    remove(&root);
}

/// How long an answer that must not wait may take in a control.
const PATIENCE: Duration = Duration::from_secs(10);

/// A named pipe at `path`,
/// which blocks whoever opens it for reading until a writer comes.
fn make_pipe(path: &Path) {
    use std::os::unix::ffi::OsStrExt as _;
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("no NUL in a fixture path");
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    let result: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(result, 0, "mkfifo {}", path.display());
}

/// What:
///  The one bounded read both readers of the launcher directory take,
///  on the four arms it owns:
///  a link it may not follow is refused,
///  the same link followed is read,
///  a file of exactly the bound is read and one byte more is refused,
///  and bytes that are not text are refused where they are read.
/// Why:
///   The repair names no file of the program's reader any more,
///  so the arms that reader held are this file's own now,
///  and every one of them decides whether a record or a lock is read at all:
///  a link at a record's name must not stand for the record,
///  the lock of the person's own may be a link,
///  a file past the bound must not decide how much memory a command reads,
///  and a record is JSON that is parsed from text.
///  A fixture root of this host answers none of these by itself,
///  so each arm is made here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readAtMost(throughALink, LONGEST_RECORD, false)).toReject('ELOOP');
/// expect(readAtMost(throughALink, LONGEST_RECORD, true)).toEqual(bytes);
/// expect(readAtMost(exactlyTheBound, LONGEST_RECORD, false)).toEqual(bytes);
/// expect(readAtMost(onePastTheBound, LONGEST_RECORD, false)).toReject('too large');
/// expect(readTextAtMost(notText, LONGEST_RECORD)).toReject('it is not text');
/// ```
#[test]
fn the_bounded_read_refuses_a_link_it_may_not_follow_and_reads_the_bound_exactly() {
    let root: PathBuf = fixture("toolchain-the-bounded-read");
    let held: PathBuf = root.join("held.launch");
    let through_a_link: PathBuf = root.join("linked.launch");
    let bytes: &[u8] = b"{\"lockFile\":\"/work/toolchain.lock.json\"}";
    std::fs::write(held.as_path(), bytes).expect("the file a link names");
    std::os::unix::fs::symlink(held.as_path(), through_a_link.as_path()).expect("a link");
    // What: the read that refuses a link, which is how a launcher record is read.
    // Why: a name swapped for a link must not stand for the record beside the launcher.
    // In TS: `readAtMost(linked, LONGEST_RECORD, false)` inside a try
    let refused: std::io::Result<Vec<u8>> =
        read_at_most(through_a_link.as_path(), LONGEST_RECORD, false);
    assert!(
        refused.is_err(),
        "a link is refused where a record must be a plain file: {refused:?}"
    );
    // What: the same read with the link followed, which is how the worktree's own lock is read.
    // Why: a lock behind a link of the person's own is the lock the worktree means.
    // In TS: `readAtMost(linked, LONGEST_RECORD, true)`
    let followed: Vec<u8> = read_at_most(through_a_link.as_path(), LONGEST_RECORD, true)
        .expect("a link of the person's own is followed for the lock");
    assert_eq!(followed, bytes, "the link reads the bytes it names");
    // What: a file of exactly the bound, and the same reader given one byte less of a bound.
    // Why: the bound is taken as a count of bytes a file may hold, so the file that holds exactly that many is readable
    //  and the one that holds one more is not.
    // In TS: `readAtMost(exactly, bytes.length, false)` and `readAtMost(exactly, bytes.length - 1, false)`
    let exact: usize = bytes.len();
    let at_the_bound: Vec<u8> = read_at_most(
        held.as_path(),
        u64::try_from(exact).expect("a bound"),
        false,
    )
    .expect("a file of exactly the bound is read");
    assert_eq!(
        at_the_bound, bytes,
        "the file of exactly the bound is read whole"
    );
    let past_the_bound: std::io::Result<Vec<u8>> = read_at_most(
        held.as_path(),
        u64::try_from(exact - 1).expect("a bound"),
        false,
    );
    assert!(
        past_the_bound.is_err(),
        "one byte past the bound is refused: {past_the_bound:?}"
    );
    // What: bytes that are not text, read by the text reader.
    // Why: a record is JSON, so bytes that are not text are refused where they are read and not where they are parsed.
    // In TS: `readTextAtMost(notText, LONGEST_RECORD)` inside a try
    let not_text: PathBuf = root.join("not-text.launch");
    std::fs::write(not_text.as_path(), [0x7b, 0xff, 0xfe, 0x7d]).expect("bytes that are not text");
    let refused_text: std::io::Result<String> =
        read_text_at_most(not_text.as_path(), LONGEST_RECORD);
    let words: String = match refused_text {
        Ok(text) => panic!("bytes that are not text were read as {text:?}"),
        Err(error) => error.to_string(),
    };
    assert!(
        words.contains("it is not text"),
        "the refusal says the bytes are not text: {words}"
    );
    remove(root.as_path());
}

/// What:
///  A launcher record that is a named pipe with no writer is left alone,
///  so the repair answers and the waits beside it keep their deadlines.
/// Why:
///   The toolchain repair shares one task with the pnpm and Cargo repairs (`package_repair.rs`),
/// and a record that is opened by its extension alone blocks the whole task for ever.
/// A copy can leave any entry in the launcher directory,
/// and a pipe with no writer is the one entry that never answers.
#[test]
fn a_record_that_is_a_named_pipe_is_left_alone() {
    let (root, destination, _bin, environment) = scene("toolchain-pipe");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    make_pipe(destination.join(LAUNCHERS).join("stalled.launch").as_path());
    // What: the command this worktree's own layout has, read before the path is handed to the repair task.
    // Why:  the assertion below runs after the move, and this worktree holds no lock, so its layout is this release's.
    // In TS: `const command = manualCommand(destination)`
    let command: &str = manual_command(destination.as_path());
    // Two workers, so a read that blocks on the pipe leaves a worker to time the answer.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    let repair = runtime.spawn(async move {
        return repair_toolchain_awaiting(destination.as_path(), &environment, &the_program())
            .await;
    });
    let answered = runtime.block_on(async {
        return tokio::time::timeout(PATIENCE, repair).await;
    });
    // The runtime is never dropped: a read that did block on the pipe holds a worker for ever, and dropping the runtime
    // would wait for that worker, so a control that caught the defect would hang instead of reporting it.
    std::mem::forget(runtime);
    remove(&root);
    let Ok(joined) = answered else {
        panic!(
            "a launcher record that is a named pipe with no writer stopped the repair and every wait that shares its task, and nothing ended the wait"
        )
    };
    let Some(Finding {
        outcome: Outcome::Failed {
            run_instead,
            ..
        },
        ..
    }) = joined.expect("the repair task")
    else {
        panic!("the stale record beside the pipe is still repaired")
    };
    assert!(run_instead.contains(command), "{run_instead}");
}

/// What:
///  A launcher record another command replaces with a named pipe at the moment this release reads it
///  is left alone,
///  so the add answers instead of waiting for a writer that never comes.
/// Why:
///  Looking at a record's name and opening it are two steps,
///  so a record swapped for a pipe between the two is opened by the second,
///  and opening a named pipe for reading waits for a writer with no end.
///  The add's own face reads the records on the person's thread (`prepare_install_on_a_caller_thread`),
///  so the command the person ran is the one that never returns,
///  and nothing of the repair or the add has a bound to end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record('foreign', source); beforeTheRead(() => rename(pipe, recordPath));
/// const answered = within(PATIENCE, () => repairToolchain(destination, environment)); assert(answered === undefined);
/// ```
#[test]
fn a_record_replaced_by_a_named_pipe_as_it_is_read_is_left_alone() {
    let (root, destination, _bin, environment) = scene("toolchain-record-replaced-by-a-pipe");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    let launchers: PathBuf = destination.join(LAUNCHERS);
    let record_path: PathBuf = launchers.join("foreign.launch");
    let replacing: PathBuf = launchers.join("foreign.launch.replacing");
    // The other command: make the pipe first, then put it at the record's name in one step, which is what a rename is.
    make_pipe(replacing.as_path());
    let answered: Option<Option<Finding>> =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at(
            PATIENCE,
            move || {
                monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::WHEN_THE_RECORD_IS_OPENED.with(
                |cell: &std::cell::RefCell<Option<Box<dyn FnOnce()>>>| {
                    *cell.borrow_mut() = Some(Box::new(move || {
                        std::fs::rename(replacing.as_path(), record_path.as_path())
                            .expect("the pipe takes the record's name")
                    }));
                },
            );
                return repair_toolchain(destination.as_path(), &environment, &the_program());
            },
        );
    // A thread that did block on the pipe is abandoned with the process, so a control that caught the defect reports it
    //  at its own deadline rather than waiting for that thread for ever.
    remove(&root);
    let Some(answered_with) = answered else {
        panic!(
            "a launcher record replaced by a named pipe with no writer stopped the add's toolchain repair, and nothing ended the wait"
        )
    };
    assert!(
        answered_with.is_none(),
        "the pipe is no record this release reads, so the repair has nothing to do: {answered_with:?}"
    );
}

/// What:
///  A launcher record larger than the bound this release reads is left alone too.
/// Why:
///   A read with no size bound lets the file at a record's name decide how much memory the add reads,
///   and a record is one JSON object whose paths a kernel bounds;
///   a file past `LONGEST_RECORD` is therefore no record,
///   and a record this release cannot read is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeRecord('foreign', source, paddingTo(LONGEST_RECORD + 1));
/// assert(repairToolchain(destination, environment) === undefined);
/// ```
#[test]
fn a_record_larger_than_the_bound_is_left_alone() {
    let (root, destination, _bin, environment) = scene("toolchain-record-too-large");
    let launchers: PathBuf = destination.join(LAUNCHERS);
    std::fs::create_dir_all(launchers.as_path()).expect("launchers");
    // A record that would be stale if it were read: it names another checkout's lock, and JSON allows the padding.
    let named: String = format!(
        "{{\"lockFile\":\"{}\"}}",
        root.join("source/toolchain.lock.json").display()
    );
    let padding: usize =
        usize::try_from(LONGEST_RECORD).expect("a bound that fits this host") + 1 - named.len();
    let too_large: String = format!("{named}{}", " ".repeat(padding));
    let record_path: PathBuf = launchers.join("foreign.launch");
    std::fs::write(record_path.as_path(), too_large.as_bytes()).expect("the oversized record");
    assert_eq!(
        std::fs::metadata(record_path.as_path())
            .expect("the record")
            .len(),
        LONGEST_RECORD + 1,
        "the fixture is past the bound by one byte"
    );
    let answered: Option<Finding> =
        repair_toolchain(destination.as_path(), &environment, &the_program());
    remove(&root);
    assert!(
        answered.is_none(),
        "a record larger than the bound is no record this release reads, so the repair has nothing to do: {answered:?}"
    );
}

/// What:
///  The launcher records are read as a job of the process's blocking pool,
///  never on the task that polls the repairs.
/// Why:
///   A synchronous read on the shared task stops the pnpm repair's quiet window and ceiling for as long as it takes,
/// and a control holds the process's only place,
/// so it proves the read reached the bound by asking for it.
///  The bound belongs to the whole process and is made once,
///  by whichever job asks first,
///  so the body runs in a child of this test binary where this control is that job:
///  in the run's own process another test may have made the budget already,
///  and then the bound this control states changes nothing (issue 6477).
#[test]
fn the_launcher_records_are_read_as_a_job_of_the_pool() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_launcher_records_are_read_as_a_job_of_the_pool",
        || {
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to(1);
            assert_eq!(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::budgeted_blocking_jobs(),
                1,
                "this control is the first to ask for the process's places, so the bound is the one it states"
            );
            let (root, destination, _bin, environment) = scene("toolchain-asks-for-a-place");
            record(
                &destination,
                "foreign",
                root.join("source/toolchain.lock.json").as_path(),
            );
            let (_given_back, finished) =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place();
            let repair = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
                return repair_toolchain_awaiting(
                    destination.as_path(),
                    &environment,
                    &the_program(),
                )
                .await;
            });
            assert!(
                repair.is_some(),
                "this process's runtime has a worker of its own"
            );
            let asked: bool = finished
                .recv_timeout(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE)
                .expect("the control that holds the only place answered");
            remove(&root);
            assert!(
                asked,
                "the launcher records were read without asking for a place of the process's bound on blocking jobs, so the read ran on the task that polls the repairs"
            );
        },
    );
}

/// What:
///  A record for a name this worktree's lock declares nowhere is a copy of an earlier release's layout:
///  no install rewrites it,
///  so the relink removes it and reports the install's own success.
/// Why:
///  An add copies `.cache/toolchain-launchers` from the checkout the worktree was copied from,
///  and `mpm-shadow install` writes a launcher only for the bins the worktree's own lock declares.
///  A record left by a renamed bin was therefore counted as still stale after every install,
///  so every new worktree was reported as not relinked although the install had done everything its lock asked,
///  and the service retried an install that could never change that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(destination, ['own']); record('own', source); record('renamed', source);
/// assert(outcomeOf(repairToolchain(destination)) === 'repaired'); assert(!exists('renamed.launch'));
/// ```
#[test]
fn a_record_the_lock_declares_nowhere_is_removed_instead_of_failing_the_relink() {
    let (root, destination, bin, environment) = scene("toolchain-copy-of-an-older-layout");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "own",
        root.join("source/toolchain.lock.json").as_path(),
    );
    record(
        &destination,
        "renamed",
        root.join("source/toolchain.lock.json").as_path(),
    );
    launcher(&destination, "renamed");
    // The install rewrites the record of the name the lock declares, which is all a real install does.
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "own", 0);
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    assert!(
        matches!(finding.outcome, Outcome::Repaired { .. }),
        "an install that did everything its lock asks is not a failed relink: {finding:?}"
    );
    assert!(
        !destination.join(LAUNCHERS).join("renamed.launch").exists(),
        "the record no install rewrites is left in the worktree"
    );
    assert!(
        !destination.join(LAUNCHERS).join("renamed").exists(),
        "the launcher beside that record is left in the worktree"
    );
    assert!(
        destination.join(LAUNCHERS).join("own.launch").exists(),
        "the record the install rewrote is still there"
    );
    remove(&root);
}

/// What:
///  A worktree whose only stale records are such copies starts no install at all,
///  and the copies still go.
/// Why:
///   Nothing an install does would change them,
///   so starting one costs a minute of the add or the service and answers nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(destination, ['own']); record('renamed', source);
/// assert(repairToolchain(destination) === undefined); assert(!exists('renamed.launch'));
/// ```
#[test]
fn a_worktree_whose_only_stale_records_are_copies_starts_no_install() {
    let (root, destination, bin, environment) = scene("toolchain-only-copies");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "renamed",
        root.join("source/toolchain.lock.json").as_path(),
    );
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "own", 0);
    assert!(
        repair_toolchain(destination.as_path(), &environment, &the_program()).is_none(),
        "an install was reported for records no install answers for"
    );
    assert!(
        !root.join("record").exists(),
        "an install was started for records no install answers for"
    );
    assert!(
        !destination.join(LAUNCHERS).join("renamed.launch").exists(),
        "the copy is left in the worktree"
    );
    remove(&root);
}

/// What:
///  A record whose name the worktree's lock does declare is still a failed relink when the install leaves it stale,
///  and the worktree keeps it.
/// Why:
///   This is the state the repair exists to catch:
///   the layout this release writes was not rewritten,
///   and the worktree would run the copied checkout's tool versions.
///   The rule above may never turn that into a success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(destination, ['own', 'declared']); record('own', source); record('declared', source);
/// assert(outcomeOf(repairToolchain(destination)).reason.includes('1 launcher records still name another lock file'));
/// ```
#[test]
fn a_record_the_lock_declares_is_still_a_failed_relink_when_the_install_leaves_it_stale() {
    let (root, destination, bin, environment) = scene("toolchain-declared-stays");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own", "declared"]);
    record(
        &destination,
        "own",
        root.join("source/toolchain.lock.json").as_path(),
    );
    record(
        &destination,
        "declared",
        root.join("source/toolchain.lock.json").as_path(),
    );
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "own", 0);
    let finding: Finding =
        repair_toolchain(destination.as_path(), &environment, &the_program()).expect("a finding");
    let Outcome::Failed {
        reason,
        run_instead,
    } = finding.outcome
    else {
        panic!("a record the lock declares and the install leaves stale is a failure: {finding:?}")
    };
    assert!(
        reason.contains("1 launcher records still name another lock file"),
        "{reason}"
    );
    assert!(
        run_instead.contains(manual_command(destination.as_path())),
        "{run_instead}"
    );
    assert!(
        destination.join(LAUNCHERS).join("declared.launch").exists(),
        "a record the check counts is never removed"
    );
    remove(&root);
}

/// What:
///  The service's own face removes the copies too,
///  so a worktree relinked by the commit service holds nothing another checkout wrote.
/// Why:
///  The add's face and the service's face settle the worktree from the same decision,
///  and the service is the one that runs in production when a service answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await repairToolchainAwaiting(destination); assert(!exists('renamed.launch'));
/// ```
#[test]
fn the_service_face_removes_the_copies_as_well() {
    let (root, destination, bin, environment) = scene("toolchain-service-copies");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "own",
        root.join("source/toolchain.lock.json").as_path(),
    );
    record(
        &destination,
        "renamed",
        root.join("source/toolchain.lock.json").as_path(),
    );
    launcher(&destination, "renamed");
    fake_chromapm(&root, &bin, &destination, CHROMAPM_LOCK_FILE, "own", 0);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .expect("a runtime");
    let finding: Option<Finding> = runtime.block_on(async {
        return repair_toolchain_awaiting(destination.as_path(), &environment, &the_program())
            .await;
    });
    let Some(answered) = finding else {
        panic!("the record the lock declares is still relinked")
    };
    assert!(
        matches!(answered.outcome, Outcome::Repaired { .. }),
        "{answered:?}"
    );
    assert!(
        !destination.join(LAUNCHERS).join("renamed.launch").exists(),
        "the service face leaves the copy in the worktree"
    );
    remove(&root);
}

/// What:
///  A `toolchain.lock.json` that is a named pipe with no writer is refused at once,
///  so the repair answers instead of holding the add's thread,
///  or a job of the service's pool,
///  for ever.
/// Why:
///   The repair reads the lock to learn which launcher names an install answers for,
///   and both faces of it are on a waiting path:
///  the add's own thread,
///  and a job the service awaits with no ceiling.
///  The record beside the lock is already read only when it is a plain file for the same reason
///  (`a_record_that_is_a_named_pipe_is_left_alone`);
///  the lock is a tracked file,
///  so a pipe at its name takes unusual local state,
///  and nothing the wrapper reads may wait without end for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record('foreign', source); mkfifo(join(destination, 'toolchain.lock.json'));
/// const answered = await timeout(PATIENCE, repairToolchainAwaiting(...)); assert(answered.outcome === 'failed');
/// ```
#[test]
fn a_lock_that_is_a_named_pipe_is_refused_without_waiting() {
    let (root, destination, _bin, environment) = scene("toolchain-lock-pipe");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    make_pipe(destination.join(CHROMAPM_LOCK_FILE).as_path());
    // What: the command this worktree's own layout has, read before the path is handed to the repair task.
    // Why:  the assertion below runs after the move, and a pipe at the lock's name still counts as a lock held.
    // In TS: `const command = manualCommand(destination)`
    let command: &str = manual_command(destination.as_path());
    // Two workers, so a read that blocks on the pipe leaves a worker to time the answer.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    let repair = runtime.spawn(async move {
        return repair_toolchain_awaiting(destination.as_path(), &environment, &the_program())
            .await;
    });
    let answered = runtime.block_on(async {
        return tokio::time::timeout(PATIENCE, repair).await;
    });
    // The runtime is never dropped: a read that did block on the pipe holds a worker for ever, and dropping the runtime
    // would wait for that worker, so a control that caught the defect would hang instead of reporting it.
    std::mem::forget(runtime);
    remove(&root);
    let Ok(joined) = answered else {
        panic!(
            "a toolchain.lock.json that is a named pipe with no writer stopped the repair and every wait that shares its task, and nothing ended the wait"
        )
    };
    let Some(Finding {
        outcome: Outcome::Failed {
            run_instead,
            ..
        },
        ..
    }) = joined.expect("the repair task")
    else {
        panic!(
            "a lock that cannot be read leaves every record counted, which is a failure that names the command"
        )
    };
    assert!(run_instead.contains(command), "{run_instead}");
}

/// What:
///  The add's own face refuses a lock that is a named pipe at once too,
///  so a `git worktree add` is not held by a file it cannot read.
/// Why:
///   The add asks the same question on its own thread (`prepare_install_on_a_caller_thread`),
///   and a blocking read there holds the command the person ran rather than a worker they do not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkfifo(lock); const answer = await within(PATIENCE, () => repairToolchain(destination, environment)); assert(answer);
/// ```
#[test]
fn the_adds_face_refuses_a_lock_that_is_a_named_pipe_without_waiting() {
    let (root, destination, _bin, environment) = scene("toolchain-lock-pipe-add");
    record(
        &destination,
        "foreign",
        root.join("source/toolchain.lock.json").as_path(),
    );
    make_pipe(destination.join(CHROMAPM_LOCK_FILE).as_path());
    // What: the same command, read before the path is handed to the thread that runs the add's own face.
    // Why:  the assertion below runs after the move.
    // In TS: `const command = manualCommand(destination)`
    let command: &str = manual_command(destination.as_path());
    let (answered, answer) = std::sync::mpsc::channel::<Option<Finding>>();
    let thread = std::thread::spawn(move || {
        let finding: Option<Finding> =
            repair_toolchain(destination.as_path(), &environment, &the_program());
        let _sent = answered.send(finding);
    });
    let within_the_patience: Result<Option<Finding>, _> = answer.recv_timeout(PATIENCE);
    // A thread that did block on the pipe is never joined, so a control that caught the defect reports it rather than
    // waiting on that thread for ever.
    if within_the_patience.is_ok() {
        thread.join().expect("the repair thread answers");
    } else {
        std::mem::forget(thread);
    }
    remove(&root);
    let Ok(answered_with) = within_the_patience else {
        panic!(
            "the add's own repair waited for a toolchain.lock.json that is a named pipe, and nothing ended it"
        )
    };
    let Some(Finding {
        outcome: Outcome::Failed {
            run_instead,
            ..
        },
        ..
    }) = answered_with
    else {
        panic!(
            "a lock that cannot be read leaves every record counted, which is a failure that names the command"
        )
    };
    assert!(run_instead.contains(command), "{run_instead}");
}

/// What:
///  A record and launcher a concurrent `toolchain:update` and install write for a name the lock now declares
///  are left exactly as that command wrote them,
///  while a copy that is still a copy when the removal reaches it still goes.
/// Why:
///   The repair classifies records from one read of the lock and the launcher directory,
///   and the removal runs after that:
///   a person's update and install landing in between writes a correct record and launcher for a name the lock
///   declares,
///   and a removal that deletes the paths it classified without looking again discards what that command just made.
///   A launcher beside a record that is already gone is not this pass's to touch either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(destination, ['own']); record('own', source); record('renamed', source); launcher('renamed');
/// whenTheRemovalBegins(() => { lock(destination, ['own', 'renamed']); writeRecord('renamed', ownLock); launcher('renamed'); });
/// repairToolchain(destination, environment);
/// assert(readFile('renamed.launch').includes(ownLock) && exists('renamed') && exists('still-a-copy.launch') === false);
/// ```
#[test]
fn a_record_the_installer_wrote_in_the_removals_window_is_left_as_it_wrote_it() {
    let (root, destination, _bin, environment) = scene("toolchain-removal-window");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "own",
        root.join("source/toolchain.lock.json").as_path(),
    );
    record(
        &destination,
        "renamed",
        root.join("source/toolchain.lock.json").as_path(),
    );
    launcher(&destination, "renamed");
    record(
        &destination,
        "gone",
        root.join("source/toolchain.lock.json").as_path(),
    );
    let own_lock: PathBuf = destination.join(CHROMAPM_LOCK_FILE);
    let launchers: PathBuf = destination.join(LAUNCHERS);
    let installer_lock: PathBuf = own_lock.clone();
    let installer_launchers: PathBuf = launchers.clone();
    // The concurrent update and install: the lock now declares the name, and the record and launcher for it name this
    //  worktree. `ensure_launcher` writes the record first and then the launcher, so the window holds both.
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::WHEN_THE_REMOVAL_BEGINS.with(|cell: &std::cell::RefCell<Option<Box<dyn FnOnce()>>>| {
        *cell.borrow_mut() = Some(Box::new(move || {
            let tools: String = format!(
                "{{\"schemaVersion\":1,\"tools\":{{\"cargo:own\":{{\"bins\":[\"own\"]}},\"cargo:renamed\":{{\"bins\":[\"renamed\"]}}}}}}",
            );
            std::fs::write(installer_lock.as_path(), tools).expect("the installer's lock");
            let fresh: String = format!("{{\"toolId\":\"cargo:renamed\",\"lockFile\":\"{}\",\"real\":\"/tools/renamed\",\"scope\":\"repo\"}}\n", installer_lock.display());
            std::fs::write(installer_launchers.join("renamed.launch"), fresh).expect("the installer's record");
            std::fs::write(installer_launchers.join("renamed"), b"#!/bin/sh\nexit 0\n").expect("the installer's launcher");
        }));
    });
    let _finding: Option<Finding> =
        repair_toolchain(destination.as_path(), &environment, &the_program());
    // The installer's record names this worktree's lock, so nothing in the pass may remove it or the launcher it wrote.
    let fresh_record: String = std::fs::read_to_string(launchers.join("renamed.launch"))
        .expect("the installer's record is gone");
    assert!(
        fresh_record.contains(own_lock.to_str().expect("utf8")),
        "the installer's record was replaced: {fresh_record}"
    );
    assert!(
        launchers.join("renamed").is_file(),
        "the installer's launcher is gone"
    );
    // The copy that was still a copy when the removal reached it is gone, record and launcher.
    assert!(
        !launchers.join("gone.launch").exists(),
        "a copy no install rewrites is left behind"
    );
    remove(&root);
}

/// A process number no process holds now,
/// which is what the name a record is set aside under carries once the pass that set it aside is killed.
fn dead_process_number() -> u32 {
    loop {
        let child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
            &mut std::process::Command::new("true"),
        )
        .expect("a short-lived process");
        let pid: u32 = child.id();
        // What: `wait_within(child, CHILD_TEST_DEADLINE)` reaps the short-lived `true` within the crate's own deadline
        //       for a child of a test.
        // Why:  a bare `wait_with_output()` waits with no end.
        //       No reader of its pipes is owed: this child is started with the standard library's default streams, which
        //       are this process's own and no pipes of its own, so there is nothing of its to drain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitWithin(child, CHILD_TEST_DEADLINE);
        // ```
        let _waited = wait_within(child, CHILD_TEST_DEADLINE);
        if !std::path::Path::new(format!("/proc/{pid}").as_str()).exists() {
            return pid;
        }
    }
}

/// What:
///  A record an install wrote while the removal was looking is put back by the pass after a killed one,
///  so the launcher beside it keeps its record and the tool keeps working.
/// Why:
///   The removal takes a record aside,
///  reads it,
///  and puts it back or removes it.
///   A pass killed between taking and putting back leaves the record under a name of its own,
///   and a concurrent `toolchain:update` plus install can have written that record after the classification:
///   the next pass must read what is there and put it back,
///  never discard it,
///   because a launcher with no record beside it does not run its tool and nothing else recreates the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record('zzz', source); whenTheRemovalBegins(() => writeTheInstallersOwn('zzz')); killAfterTheRecordIsAside();
/// repairToolchain(destination); renameTheAsidesToADeadPid(); repairToolchain(destination);
/// assert(readFile('zzz.launch').includes(ownLock) && exists('zzz'));
/// ```
#[test]
fn a_record_a_killed_pass_took_aside_is_put_back_by_the_next_pass() {
    let (root, destination, _bin, environment) = scene("toolchain-killed-aside");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "own",
        destination.join(CHROMAPM_LOCK_FILE).as_path(),
    );
    record(
        &destination,
        "zzz",
        root.join("source/toolchain.lock.json").as_path(),
    );
    launcher(&destination, "zzz");
    let own_lock: PathBuf = destination.join(CHROMAPM_LOCK_FILE);
    let launchers: PathBuf = destination.join(LAUNCHERS);
    // The install that lands after the classification: the lock declares the name, and a record and launcher for it
    //  name this worktree, as `mpm-shadow` writes them (the record first).
    let installer_lock: PathBuf = own_lock.clone();
    let installer_launchers: PathBuf = launchers.clone();
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::WHEN_THE_REMOVAL_BEGINS.with(|cell: &std::cell::RefCell<Option<Box<dyn FnOnce()>>>| {
        *cell.borrow_mut() = Some(Box::new(move || {
            let tools: String = String::from("{\"schemaVersion\":1,\"tools\":{\"cargo:own\":{\"bins\":[\"own\"]},\"cargo:zzz\":{\"bins\":[\"zzz\"]}}}");
            std::fs::write(installer_lock.as_path(), tools).expect("the installer's lock");
            let fresh: String = format!("{{\"toolId\":\"cargo:zzz\",\"lockFile\":\"{}\",\"real\":\"/tools/zzz\",\"scope\":\"repo\"}}\n", installer_lock.display());
            std::fs::write(installer_launchers.join("zzz.launch"), fresh).expect("the installer's record");
            std::fs::write(installer_launchers.join("zzz"), b"#!/bin/sh\n# the installer's launcher\nexit 0\n").expect("the installer's launcher");
        }));
    });
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::KILLED_AFTER_THE_RECORD_IS_ASIDE
        .with(|killed: &std::cell::Cell<bool>| killed.set(true));
    let _killed_pass: Option<Finding> =
        repair_toolchain(destination.as_path(), &environment, &the_program());
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::KILLED_AFTER_THE_RECORD_IS_ASIDE
        .with(|killed: &std::cell::Cell<bool>| killed.set(false));
    // The pass that took a record aside is gone: what it left carries the name of a dead process, which is how the next
    //  pass tells a finished pass from one still running.
    let dead: u32 = dead_process_number();
    let mut left_aside: usize = 0;
    for entry in std::fs::read_dir(launchers.as_path())
        .expect("the launcher directory")
        .flatten()
    {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let Some((_, owner)) = name.rsplit_once(".removing-") else {
            continue;
        };
        let Some((_written_pid, token)) = owner.split_once('-') else {
            continue;
        };
        let killed_name: String = format!(
            "{}.removing-{dead}-{token}",
            name.rsplit_once(".removing-").expect("split").0
        );
        std::fs::rename(entry.path(), launchers.join(killed_name)).expect("the killed pass's name");
        left_aside += 1;
    }
    assert!(
        left_aside <= 1,
        "one pass leaves one record aside at most: {left_aside}"
    );
    let _next_pass: Option<Finding> =
        repair_toolchain(destination.as_path(), &environment, &the_program());
    let record_after: String =
        std::fs::read_to_string(launchers.join("zzz.launch")).unwrap_or_default();
    assert!(
        record_after.contains(own_lock.to_str().expect("utf8")),
        "the installer's record is not where it belongs: {record_after:?}"
    );
    let launcher_after: String = std::fs::read_to_string(launchers.join("zzz")).unwrap_or_default();
    assert!(
        launcher_after.contains("the installer's launcher"),
        "the installer's launcher is not the one beside it: {launcher_after:?}"
    );
    let leftovers: Vec<String> = std::fs::read_dir(launchers.as_path())
        .expect("the launcher directory")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .filter(|name| return name.contains(".removing-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "a record is still aside after the pass that follows: {leftovers:?}"
    );
    remove(&root);
}

/// What:
///  A record that names this worktree's own lock through a link,
///  or through a path with `..`,
///  is never taken for a copy of another checkout and never removed.
/// Why:
///   One file has many spellings:
///   a link to the worktree,
///  a path through a directory and back,
///  and a bind mount of the same folder all name the same
///   `toolchain.lock.json`,
///  and only the file's identity tells that from a real copy of another checkout's lock.
///   A pass that compares spellings deletes a record an install wrote for a name the lock declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(destination, alias); record('via-link', alias + '/toolchain.lock.json'); record('via-dots', destination + '/sub/../toolchain.lock.json');
/// repairToolchain(destination); assert(exists('via-link.launch') && exists('via-dots.launch'));
/// ```
#[test]
fn a_record_that_names_this_worktrees_lock_by_another_spelling_is_never_removed() {
    let (root, destination, _bin, environment) = scene("toolchain-spellings");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "own",
        destination.join(CHROMAPM_LOCK_FILE).as_path(),
    );
    // The worktree through a link, and through a path that names a directory and comes back out of it.
    let alias: PathBuf = root.join("alias");
    std::os::unix::fs::symlink(&destination, alias.as_path()).expect("a link to the worktree");
    std::fs::create_dir_all(destination.join("sub")).expect("a directory to walk into");
    record(
        &destination,
        "via-link",
        alias.join(CHROMAPM_LOCK_FILE).as_path(),
    );
    launcher(&destination, "via-link");
    record(
        &destination,
        "via-dots",
        destination
            .join("sub/..")
            .join(CHROMAPM_LOCK_FILE)
            .as_path(),
    );
    launcher(&destination, "via-dots");
    let _finding: Option<Finding> =
        repair_toolchain(destination.as_path(), &environment, &the_program());
    let launchers: PathBuf = destination.join(LAUNCHERS);
    for name in ["via-link", "via-dots"] {
        assert!(
            launchers.join(format!("{name}.launch")).is_file(),
            "a record naming this worktree's lock through {name} was removed"
        );
        assert!(
            launchers.join(name).is_file(),
            "the launcher beside {name}'s record was removed"
        );
    }
    remove(&root);
}

/// What:
///  A record a killed pass left aside whose own name holds another record is kept and named for the person,
///  with the command that puts it back,
///  and is never discarded.
/// Why:
///   The pass after a kill cannot tell a copy of an earlier layout from the record an install had just written:
///   both are records,
///  and both were left aside by the killed pass.
///   Putting it back would replace the record that stands at the name by then,
///   so it is kept where it is,
///  and one line in the worktree's own Git directory says which file it is,
///   where it lies,
///  and how to put it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(asideOfADeadPid('zzz.launch'), freshRecord); write('zzz.launch', anotherRecord);
/// repairToolchain(destination); assert(exists(aside)); assert(takeNotices(gitDir)[0].includes('mv --'));
/// ```
#[test]
fn a_record_a_killed_pass_left_where_its_name_is_taken_is_kept_and_named_for_the_person() {
    let (root, destination, _bin, environment) = scene("toolchain-kept-aside");
    std::fs::create_dir_all(destination.join(".git"))
        .expect("a Git directory to leave the words in");
    lock(&destination, CHROMAPM_LOCK_FILE, &["own"]);
    record(
        &destination,
        "own",
        destination.join(CHROMAPM_LOCK_FILE).as_path(),
    );
    let launchers: PathBuf = destination.join(LAUNCHERS);
    // What a killed pass left: the record an install had written, under the name that pass gave it.
    let dead: u32 = dead_process_number();
    let aside: PathBuf = launchers.join(format!("zzz.launch.removing-{dead}-0"));
    let own_lock: PathBuf = destination.join(CHROMAPM_LOCK_FILE);
    let kept: String = format!(
        "{{\"toolId\":\"cargo:zzz\",\"lockFile\":\"{}\",\"real\":\"/tools/zzz\",\"scope\":\"repo\"}}\n",
        own_lock.display()
    );
    std::fs::write(aside.as_path(), kept.as_bytes()).expect("the killed pass's record");
    // Another record stands at the name by the time the next pass reads it.
    record(
        &destination,
        "zzz",
        root.join("source/toolchain.lock.json").as_path(),
    );
    let _finding: Option<Finding> =
        repair_toolchain(destination.as_path(), &environment, &the_program());
    assert!(
        aside.is_file(),
        "the record a killed pass left aside was discarded"
    );
    assert_eq!(
        std::fs::read_to_string(aside.as_path()).expect("the kept record"),
        kept,
        "the kept record is not the one that was left"
    );
    let told: Vec<String> = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(
        destination.join(".git").as_path(),
    );
    assert_eq!(
        told.len(),
        1,
        "the person is not told about the record that was kept: {told:?}"
    );
    let words: &String = &told[0];
    assert!(
        words.contains(aside.to_str().expect("utf8")),
        "the line does not name the file that was kept: {words}"
    );
    assert!(
        words.contains("mv -- "),
        "the line does not name the command that puts it back: {words}"
    );
    assert!(
        words.contains(
            destination
                .join(LAUNCHERS)
                .join("zzz.launch")
                .to_str()
                .expect("utf8")
        ),
        "the line does not name where it belongs: {words}"
    );
    remove(&root);
}

/// What:
///  The program's own part of a repair,
///  as a stand-in for a control whose subject is the library's lane:
///  it records every notice it is asked for and hands nothing of the relink,
///  which these controls never ask of it.
/// Why:
///  A control of the toolchain lane asks the library's repair,
///  and the library takes the program's part as a value;
///  a stand-in keeps the library's own test files naming no file of the program,
///  and what the program does with a notice is the program's own control's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStandInForTheProgramsPart { recordANotice() { return { written: true }; } carryTheRelinkRecord() { return { kind: 'not-held', reason: 'a stand-in takes no record' }; } }
/// ```
#[derive(Default)]
struct AStandInForTheProgramsPart;

impl monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair
    for AStandInForTheProgramsPart
{
    /// Hand nothing of the relink,
    /// which no control of this file asks for.
    fn carry_the_relink_record<'a>(
        &'a self,
        _request: &'a monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest<'_>,
        _tools: &'a [&'a str],
        _steps: &'a monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::WhatTheCommitServiceAnswered,
                > + Send
                + 'a,
        >,
    >{
        return Box::pin(async move {
            return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::WhatTheCommitServiceAnswered::NotHeld {
                reason: String::from("a stand-in takes no record"),
                queued: None,
            };
        });
    }

    /// Say that the words were written,
    /// because no control of this file reads them.
    fn record_a_notice(
        &self,
        worktree: &std::path::Path,
        id: &str,
        text: &str,
    ) -> Result<bool, String> {
        // What the program's own part writes: the words under the worktree's Git directory, where the next command in
        //  that worktree shows them once.
        let directory: std::path::PathBuf = worktree
            .join(".git")
            .join(monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_words::NOTICE_DIRECTORY);
        std::fs::create_dir_all(directory.as_path()).map_err(|error| {
            return format!("{} could not be made ({error})", directory.display());
        })?;
        return match std::fs::write(directory.join(id), text.as_bytes()) {
            Ok(()) => Ok(true),
            Err(error) => Err(format!("the notice {id} could not be written ({error})")),
        };
    }

    /// Hand no filling to the service,
    /// which no control of this file asks for.
    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        _request: &'a monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest<'_>,
        _entries: &'a [monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry],
        _common_dir: Option<&'a std::path::Path>,
        _steps: &'a monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Finding>
                + Send
                + 'a,
        >,
    > {
        return Box::pin(async move {
            return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Finding {
                tool: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Tool::Cargo,
                outcome: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Outcome::Repaired {
                    detail: String::from("a stand-in hands no filling to the service"),
                    millis: 0,
                },
            };
        });
    }
}

/// What:
///  The program's part of one repair,
///  as a control of this file hands it to the library.
/// Why:
///  The value is a shared pointer because a repair's waits run on the runtime and one of them is a job of the blocking
///  pool;
///  the stand-in is a unit value,
///  so one per call is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgram = () => new AStandInForTheProgramsPart();
/// ```
fn the_program() -> std::sync::Arc<
    dyn monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
>{
    return std::sync::Arc::new(AStandInForTheProgramsPart);
}

/// Both locks can coexist while an account updates its checkout.
/// A launcher from either generation still belongs to this worktree when the file is reached through an alias.
#[test]
fn both_layouts_recognize_same_worktree_records_during_an_upgrade() {
    let (root, destination, _bin, environment) = scene("chromapm-both-layouts");
    std::fs::create_dir_all(destination.join("sub")).expect("directory");
    for (name, file) in [
        ("previous", EARLIER_LOCK_FILE),
        ("current", CHROMAPM_LOCK_FILE),
    ] {
        lock(&destination, file, &["declared"]);
        record(&destination, name, &destination.join("sub/..").join(file));
        launcher(&destination, name);
    }
    let _finding = repair_toolchain(&destination, &environment, &the_program());
    for name in ["previous", "current"] {
        assert!(destination.join(LAUNCHERS).join(name).is_file());
        assert!(
            destination
                .join(LAUNCHERS)
                .join(format!("{name}.launch"))
                .is_file()
        );
    }
    remove(&root);
}

/// A different generation cannot read the selected plan and must never receive this repair.
#[test]
fn a_missing_matching_program_never_starts_the_other_layouts_installer() {
    for (case, lock_name, other) in [
        ("only-previous-reader", CHROMAPM_LOCK_FILE, EARLIER_PROGRAM),
        ("only-current-reader", EARLIER_LOCK_FILE, CHROMAPM_PROGRAM),
    ] {
        let (root, destination, bin, environment) = scene(case);
        lock(&destination, lock_name, &["foreign"]);
        record(
            &destination,
            "foreign",
            &root.join("sibling").join(lock_name),
        );
        fake_install(
            &root,
            &bin,
            &destination,
            other,
            lock_name,
            "unrelated",
            "foreign",
            0,
        );
        let finding = repair_toolchain(&destination, &environment, &the_program())
            .expect("missing installer");
        assert!(
            !root.join("record").exists(),
            "started {other} for {lock_name}"
        );
        assert!(!matches!(finding.outcome, Outcome::Repaired { .. }));
        remove(&root);
    }
}

/// A broken current lock never authorizes deletion using a different lock's binary list.
#[test]
fn an_unreadable_primary_lock_cannot_retire_launchers_from_the_previous_layout() {
    let (root, destination, _bin, environment) = scene("chromapm-conflict");
    lock(&destination, EARLIER_LOCK_FILE, &["unrelated"]);
    std::fs::write(destination.join(CHROMAPM_LOCK_FILE), "<<<<<<< conflict\n")
        .expect("conflicted lock");
    record(
        &destination,
        "foreign",
        &root.join("elsewhere").join(CHROMAPM_LOCK_FILE),
    );
    launcher(&destination, "foreign");
    let result = repair_toolchain(&destination, &environment, &the_program());
    let launchers = destination.join(LAUNCHERS);
    assert!(
        launchers.join("foreign.launch").is_file(),
        "the launch record was dropped"
    );
    assert!(
        launchers.join("foreign").is_file(),
        "the launcher was dropped"
    );
    assert!(result.is_some(), "the unresolved repair must be reported");
    remove(&root);
}
