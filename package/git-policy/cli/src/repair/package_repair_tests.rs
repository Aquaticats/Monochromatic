//! The switches read from a command line,
//! and the orchestration with fixture tools:
//! nothing starts for `--no-checkout`,
//!  the tools run side by side,
//! a failure is reported and never raised,
//! and `--quiet` silences only success.

use super::*;
use crate::landing::work_item_record::work_directory;
/// Import the encoded name of a path a control hands the repair,
/// which stands in for the program's own encoder here.
use crate::repair::package_repair_cargo_lock::tests::the_controls_encoder;
/// What:
///  `finished_within_at` runs work of a control on a thread of its own under a deadline it states,
///  and `FIXTURE_GIT_BOUND` is the span the test-folders library gives one command a control builds.
/// Why:
///  The `git init` below would otherwise hold the whole control when Git never answers;
///  the placement data gives this file to the library that repairs a copied package,
///  and a library names its own items or those of a library the order puts above it,
///  so both come from the test-folders library and neither from the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { finishedWithinAt } from 'monochromatic-disposable-test-folders';
/// // import { FIXTURE_GIT_BOUND } from 'monochromatic-disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_ceiling_a_control_gives_a_child_or_a_command::FIXTURE_GIT_BOUND;
use crate::repair::package_repair_report::{
    Outcome,
    Tool,
    WhatTheRepairDid,
};
use crate::repair::package_repair_request::CommonDirectoryAskedAtMostOnce;
use crate::repair::package_repair_request::RepairEnvironment;
use crate::repair::package_repair_request::RepairRequest;
use crate::repair::package_repair_request::RepairSwitch;
use crate::repair::package_repair_request::workers_for;
use crate::testing::test_support::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::testing::test_support::fixture_notice_sinks::SharedSink;
use crate::testing::test_support::git_context;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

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
///  `package_repair_command_tests.rs` builds.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// The arguments of a command line as the wrapper receives them.
fn words(values: &[&str]) -> Vec<OsString> {
    return values.iter().map(OsString::from).collect();
}

/// What:
///  The record ids a line of the add names:
///  every run of forty hexadecimal digits that stands as one word of the line.
/// Why:
///   A work item's id is forty hexadecimal digits,
/// so a line that names one names a record,
/// and a control about a line that must name none can say so without knowing which record it would be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedRecords = (text: string): string[] => text.split(/[^0-9a-f]+/).filter((run) => run.length === 40);
/// ```
pub(crate) fn named_records(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut run: String = String::new();
    for character in text.chars() {
        if character.is_ascii_hexdigit() {
            run.push(character);
            continue;
        }
        if run.len() == 40 {
            found.push(run.clone());
        }
        run.clear();
    }
    if run.len() == 40 {
        found.push(run);
    }
    return found;
}

/// `--quiet` and `-q` after `worktree add` are quiet;
/// so is a bundle that holds `q`.
#[test]
fn reads_quiet_in_each_spelling() {
    for spelling in ["--quiet", "-q", "-dq"] {
        let found: RepairSwitch =
            RepairSwitch::from_arguments(&words(&["worktree", "add", spelling, "../topic"]));
        assert!(found.quiet, "{spelling}");
        assert!(!found.no_checkout, "{spelling}");
    }
}

/// `--no-checkout` is read,
/// and global options before the subcommand do not hide it.
#[test]
fn reads_no_checkout_behind_global_options() {
    let found: RepairSwitch = RepairSwitch::from_arguments(&words(&[
        "-C",
        "repo",
        "-c",
        "a.b=c",
        "worktree",
        "add",
        "--no-checkout",
        "../topic",
    ]));
    assert!(found.no_checkout);
    assert!(!found.quiet);
}

/// Neither switch is read from a value,
/// an operand after `--`,
/// or another command.
#[test]
fn ignores_look_alikes() {
    assert_eq!(
        RepairSwitch::from_arguments(&words(&["worktree", "add", "-b", "--quiet", "../topic"])),
        RepairSwitch::default()
    );
    assert_eq!(
        RepairSwitch::from_arguments(&words(&["worktree", "add", "--", "--no-checkout"])),
        RepairSwitch::default()
    );
    assert_eq!(
        RepairSwitch::from_arguments(&words(&["status", "--quiet", "--no-checkout"])),
        RepairSwitch::default()
    );
    assert_eq!(RepairSwitch::from_arguments(&[]), RepairSwitch::default());
}

/// `--end-of-options` ends the switches exactly as `--` does (Git's `parse-options` ends both,
/// and the operands of the same command are read that way in `src/worktree/worktree_add_plan.rs`),
/// so a destination literally named `--no-checkout` is an operand and the worktree Git checked out is repaired.
#[test]
fn reads_no_switch_after_end_of_options() {
    let quiet_before: RepairSwitch = RepairSwitch::from_arguments(&words(&[
        "worktree",
        "add",
        "--quiet",
        "--end-of-options",
        "--no-checkout",
    ]));
    assert!(
        quiet_before.quiet,
        "a switch before the terminator is still read"
    );
    assert!(
        !quiet_before.no_checkout,
        "the destination after --end-of-options is not the --no-checkout switch"
    );
    assert_eq!(
        RepairSwitch::from_arguments(&words(&[
            "worktree",
            "add",
            "--end-of-options",
            "--no-checkout",
            "--quiet",
            "-b",
            "literal"
        ])),
        RepairSwitch::default(),
        "nothing after --end-of-options is a switch"
    );
}

/// A destination holding a lockfile and a `node_modules`,
/// a source beside it,
/// and a search path of one fixture directory.
pub(crate) struct Scene {
    /// The fixture root,
    /// removed at the end.
    pub(crate) root: PathBuf,
    /// The source checkout.
    pub(crate) source: PathBuf,
    /// The new worktree.
    pub(crate) destination: PathBuf,
    /// The directory of fixture tools.
    pub(crate) bin: PathBuf,
    /// Where fixture tools append one line per start.
    pub(crate) record: PathBuf,
    /// The repair environment,
    /// searching only the fixture directory.
    pub(crate) environment: RepairEnvironment,
}

/// Build a scene whose destination has pnpm state and no Cargo manifest.
pub(crate) fn scene(name: &str) -> Scene {
    let root: PathBuf = fixture(name);
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    for directory in [&source, &destination.join("node_modules"), &bin] {
        std::fs::create_dir_all(directory).expect("directory");
    }
    std::fs::write(
        destination.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("lockfile");
    let record: PathBuf = root.join("record");
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(bin.clone().into_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 2,
        start_directory: Ok(root.to_path_buf()),
    };
    return Scene {
        root,
        source,
        destination,
        bin,
        record,
        environment,
    };
}

/// A fixture `pnpm` that records its start and exits with `status`.
pub(crate) fn fake_pnpm(
    scene: &Scene,
    status: i32,
) {
    executable(
        scene.bin.join("pnpm").as_path(),
        format!(
            "#!/bin/sh\necho \"pnpm $* in $(pwd -P)\" >> '{}'\nexit {status}\n",
            scene.record.display()
        )
        .as_bytes(),
    );
}

/// What:
///  The ask a repair is given for the repository's common Git directory,
///  which runs the real Git for the fixture's destination when a reader of the repair reads it.
/// Why:
///  The repair takes the ask from its caller,
/// so this fixture writes the one the wrapper's `add` callers write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ask = () => commonDirectoryAwaiting(git, destination);
/// ```
fn the_common_directory_ask(
    context: &crate::transaction::transaction_git_request_and_reply_types::GitContext,
    worktree: &std::path::Path,
) -> Box<
    dyn Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<PathBuf, String>> + Send>>
        + Send
        + Sync,
> {
    let the_git = context.clone();
    let the_worktree: PathBuf = worktree.to_path_buf();
    return Box::new(move || {
        let git = the_git.clone();
        let destination: PathBuf = the_worktree.clone();
        return Box::pin(async move {
            return crate::transaction::the_git_facts_a_package_repair_is_given::common_directory_awaiting(
                &git,
                destination.as_path(),
            )
            .await;
        });
    });
}

/// Run a repair of the scene with the switches and collect what it printed.
/// What:
///  Run a repair of the scene with the switches,
///  printing into `sink`,
///  and answer everything it measured and found.
/// Why:
///   A control that asks what the add's record keeps needs both the steps the repair
///   measured and the value the program is handed,
/// so this face keeps them and `repair` below is the same call for the controls
///   that read only the findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRepairOf(scene: Scene, switch: RepairSwitch, sink: SharedSink): WhatTheRepairDid;
/// ```
fn the_repair_of(
    scene: &Scene,
    switch: RepairSwitch,
    sink: &mut SharedSink,
) -> WhatTheRepairDid {
    return the_repair_of_with(scene, switch, sink, &the_program());
}

/// What:
///  `the_repair_of` with the program's own part handed in,
///  so a control can refuse the service's hand-over and watch what the add does then.
/// Why:
///  The value is the seam the library takes from its caller,
///  and one control hands it a value that takes no record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRepairOfWith = (scene, switch, sink, theProgram) => repairCopiedFolder(requestOf(scene, switch), sink, theProgram);
/// ```
pub(crate) fn the_repair_of_with(
    scene: &Scene,
    switch: RepairSwitch,
    sink: &mut SharedSink,
    the_program: &std::sync::Arc<
        dyn crate::repair::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
    >,
) -> WhatTheRepairDid {
    let context = git_context();
    let manifest_directories: Option<Result<Vec<PathBuf>, String>> = Some(
        crate::transaction::the_git_facts_a_package_repair_is_given::manifest_directories(
            &context,
            scene.destination.as_path(),
        ),
    );
    let common_directory: CommonDirectoryAskedAtMostOnce = CommonDirectoryAskedAtMostOnce::of(
        the_common_directory_ask(&context, scene.destination.as_path()),
    );
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: crate::repair::package_repair_request::lent_manifest_directories(
            &manifest_directories,
        ),
        common_directory: &common_directory,
        git_program: context.real_git.as_path(),
        source: scene.source.as_path(),
        destination: scene.destination.as_path(),
        switch,
        environment: &scene.environment,
        exclusive_write: crate::foundation::private_storage::write_exclusive_synced,
        encoded_name_of_a_path: the_controls_encoder,
    };
    return repair_copied_folder(&request, sink, the_program);
}

/// Run a repair of the scene with the switches and collect what it printed.
fn repair(
    scene: &Scene,
    switch: RepairSwitch,
) -> (Vec<Finding>, String) {
    let mut sink: SharedSink = SharedSink::default();
    let did: WhatTheRepairDid = the_repair_of(scene, switch, &mut sink);
    return (did.findings, sink.text());
}

/// `--no-checkout` starts nothing,
/// even though the lockfile and `node_modules` are there.
#[test]
fn no_checkout_starts_nothing() {
    let scene: Scene = scene("repair-no-checkout");
    fake_pnpm(&scene, 0);
    let (findings, printed) = repair(
        &scene,
        RepairSwitch {
            quiet: false,
            no_checkout: true,
        },
    );
    assert!(findings.is_empty());
    assert_eq!(printed, "");
    assert!(
        !scene.record.exists(),
        "a tool was started for a worktree with no files"
    );
    remove(&scene.root);
}

/// A repair that works is one success finding and one printed line;
/// `--quiet` prints nothing.
#[test]
fn a_working_repair_reports_one_line_unless_quiet() {
    let scene: Scene = scene("repair-works");
    fake_pnpm(&scene, 0);
    let (findings, printed) = repair(&scene, RepairSwitch::default());
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].tool, Tool::Pnpm);
    assert!(matches!(findings[0].outcome, Outcome::Repaired { .. }));
    assert_eq!(printed.lines().count(), 1, "{printed}");
    let (_, quiet_printed) = repair(
        &scene,
        RepairSwitch {
            quiet: true,
            no_checkout: false,
        },
    );
    assert_eq!(quiet_printed, "");
    remove(&scene.root);
}

/// A failing tool is a failure finding and a printed line naming the command,
/// even under `--quiet`;
/// nothing is raised.
#[test]
fn a_failing_repair_names_its_command_even_when_quiet() {
    let scene: Scene = scene("repair-fails");
    fake_pnpm(&scene, 1);
    let (findings, printed) = repair(
        &scene,
        RepairSwitch {
            quiet: true,
            no_checkout: false,
        },
    );
    assert!(
        matches!(findings[0].outcome, Outcome::Failed { .. }),
        "{findings:?}"
    );
    assert!(
        printed.contains("pnpm") && printed.contains(scene.destination.to_str().expect("utf8")),
        "{printed}"
    );
    remove(&scene.root);
}

/// A tool the environment does not provide is a failure finding that names the command,
/// not an error.
#[test]
fn a_missing_tool_names_the_command_to_run() {
    let scene: Scene = scene("repair-missing");
    let (findings, printed) = repair(&scene, RepairSwitch::default());
    let Outcome::Failed {
        reason,
        run_instead,
    } = &findings[0].outcome
    else {
        panic!("expected a failure: {findings:?}")
    };
    assert!(reason.contains("pnpm"), "{reason}");
    assert!(printed.contains(run_instead.as_str()), "{printed}");
    remove(&scene.root);
}

/// How long the fixture `pnpm` of the ceiling controls sleeps:
/// far past any ceiling they give it,
/// so only that ceiling ends it.
const SLOW_SECONDS: u64 = 30;

/// The program the fixture `pnpm` of the ceiling controls sleeps through,
/// named by its whole path because the repair hands the tool the person's search path
/// and this scene's holds the fixture's own `bin` alone.
const THE_SLEEP_PROGRAM: &str = "/bin/sleep";

/// What:
///  A search path entry relative to the add's own directory still starts the program that entry names,
///  even when that directory's absolute name holds a colon.
/// Why:
///   `PATH=bin` names the add's own `bin`,
/// and the commit service works in its own directory,
/// so a record cannot carry that relative entry.
/// Its absolute name holds a colon here,
/// which a search path cannot spell back because a colon separates its entries,
/// so this add writes no record and relinks the worktree itself.
/// The program it starts is the file its own lookup found,
/// which is the add's `bin/pnpm` and never the worktree's `bin/pnpm`:
/// a relative program path is read from the directory the tool runs in,
/// so the tool would never start and the worktree would keep the copied links.
#[test]
fn a_relative_search_entry_starts_the_program_the_add_resolved_here() {
    let mut scene: Scene = scene("repair-relative-search-entry:a-colon");
    a_repository_at(&scene);
    fake_pnpm(&scene, 0);
    // The add's search path is its own `bin`, which is a relative entry of the directory it runs in.
    scene.environment = RepairEnvironment {
        search_path: Some(OsString::from("bin")),
        ..scene.environment.clone()
    };
    let (findings, printed) = repair(&scene, RepairSwitch::default());
    assert_eq!(findings.len(), 1, "{findings:?} {printed}");
    assert!(
        matches!(findings[0].outcome, Outcome::Repaired { .. }),
        "{findings:?} {printed}"
    );
    let ran: String =
        std::fs::read_to_string(scene.record.as_path()).expect("the tool the add started");
    assert!(
        ran.contains(scene.destination.to_str().expect("utf8")),
        "the tool ran outside the worktree: {ran}"
    );
    remove(&scene.root);
}

/// What:
///  The directory a repair searches a relative entry of its search path from is the one its request carries,
///  and a request that carries another directory searches from that one instead.
/// Why:
///  The directory arrives as a value the caller read once where the program begins,
///  because the repair reads no directory of its own,
///  so this control is what shows the value is the one used:
///  the fixture's `bin` is a relative entry of the scene's root,
///  and the same request handed another root names no program at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scene.environment.startDirectory = Ok(root); expect(repair(scene).findings[0].outcome.kind).toBe('repaired');
/// scene.environment.startDirectory = Ok(destination); expect(repair(scene).findings[0].reason).toContain('no `pnpm` could be found');
/// ```
#[test]
fn the_repairs_directory_is_the_one_its_request_carries() {
    let mut scene: Scene = scene("repair-the-directory-the-request-names");
    a_repository_at(&scene);
    fake_pnpm(&scene, 0);
    // The add's search path is its own `bin`, which is a relative entry of the directory the request names.
    scene.environment.search_path = Some(OsString::from("bin"));
    scene.environment.start_directory = Ok(scene.root.clone());
    let (findings, printed) = repair(&scene, RepairSwitch::default());
    assert_eq!(findings.len(), 1, "{findings:?} {printed}");
    assert!(
        matches!(findings[0].outcome, Outcome::Repaired { .. }),
        "the request's own directory was not the one searched: {findings:?} {printed}"
    );
    assert!(
        scene.record.exists(),
        "the tool the search path found through the request's own directory never started"
    );
    // The same relative entry, and a request that names another directory: it holds no `bin`, so no program is found.
    scene.environment.start_directory = Ok(scene.destination.clone());
    let (elsewhere, printed_elsewhere) = repair(&scene, RepairSwitch::default());
    let found: &Outcome = elsewhere
        .first()
        .map(|finding| return &finding.outcome)
        .expect("a repair that found no tool is one finding");
    assert!(
        matches!(found, Outcome::Failed { .. }),
        "a directory holding no tool is no repair: {found:?} {printed_elsewhere}"
    );
    assert!(
        printed_elsewhere.contains("pnpm"),
        "the line names the tool the request's directory did not hold: {printed_elsewhere}"
    );
    remove(&scene.root);
}

/// What:
///  The ceiling that ends a tool is the one its request carries,
///  and a request that carries another ceiling ends the tool at that one instead.
/// Why:
///  The ceiling has one owner in the program and arrives as a value,
///  so this control shows the same never-ending tool stopped at one second by one request
///  and at two seconds by the next,
///  where a ceiling read inside the repair could only ever answer one figure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scene.environment.ceiling = 1s; expect(repair(scene).printed).toContain('ran for 1 seconds');
/// scene.environment.ceiling = 2s; expect(repair(scene).printed).toContain('ran for 2 seconds');
/// ```
#[test]
fn the_repairs_ceiling_is_the_one_its_request_carries() {
    let mut scene: Scene = scene("repair-the-ceiling-the-request-names");
    a_repository_at(&scene);
    // What: a `pnpm` that never ends by itself, so only the ceiling ends it.
    // Why:  the tool's own children read the person's path, which this scene gives the fixture's own `bin`, so the one
    //       program it starts is named by its whole path rather than looked up on a path that holds nothing else.
    executable(
        scene.bin.join("pnpm").as_path(),
        format!("#!/bin/sh\nexec {THE_SLEEP_PROGRAM} {SLOW_SECONDS}\n").as_bytes(),
    );
    scene.environment.quiet_window = Duration::from_secs(SLOW_SECONDS);
    scene.environment.ceiling = Duration::from_secs(1);
    let (one_second, printed) = repair(&scene, RepairSwitch::default());
    assert_eq!(one_second.len(), 1, "{one_second:?} {printed}");
    assert!(
        printed.contains("ran for 1 seconds"),
        "the request's own ceiling did not end the tool: {printed}"
    );
    scene.environment.ceiling = Duration::from_secs(2);
    let (two_seconds, printed_later) = repair(&scene, RepairSwitch::default());
    assert_eq!(two_seconds.len(), 1, "{two_seconds:?} {printed_later}");
    assert!(
        printed_later.contains("ran for 2 seconds"),
        "the next request's ceiling did not end the tool: {printed_later}"
    );
    remove(&scene.root);
}

/// A destination with no pnpm state starts no tool and prints nothing,
/// and leaves no record for a person to look for.
#[test]
fn nothing_to_repair_prints_nothing() {
    let scene: Scene = scene("repair-nothing");
    fake_pnpm(&scene, 0);
    std::fs::remove_file(scene.destination.join("pnpm-lock.yaml")).expect("remove lockfile");
    // A repository whose common directory a record could be written beside, if this add had one to write.
    a_repository_at(&scene);
    let (findings, printed) = repair(&scene, RepairSwitch::default());
    assert!(findings.is_empty());
    assert_eq!(printed, "");
    assert!(!scene.record.exists());
    let work: PathBuf = work_directory(scene.destination.join(".git").as_path());
    assert!(
        !work.exists(),
        "a worktree that needs no relink left a queue at {}: {findings:?} {printed}",
        work.display()
    );
    remove(&scene.root);
}

/// The repairs may use as many threads as the host offers,
/// not a fixed few:
/// the work is independent per workspace and per tool.
#[test]
fn the_workers_are_what_the_host_offers() {
    let large_host: usize = 64;
    assert_eq!(workers_for(large_host), large_host);
    assert_eq!(workers_for(1), 1);
    assert_eq!(
        workers_for(0),
        1,
        "a host that reports nothing still runs one worker"
    );
}

/// Make the scene's destination a Git repository,
/// so the add can name the common directory a record lives in.
pub(crate) fn a_repository_at(scene: &Scene) {
    // What: a `Command` names the program and the words it is started with, and a `mut` binding lets the bound below
    //       fill its streams in before it runs.
    // Why:  the fixture Git is started through the crate's own wait so a Git that never answers ends at a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(REAL_GIT);
    // command.args(['init', '--quiet', '--initial-branch=main']).currentDir(scene.destination);
    // ```
    let mut command: std::process::Command =
        std::process::Command::new(crate::testing::test_support::REAL_GIT);
    command
        .args(["init", "--quiet", "--initial-branch=main"])
        .current_dir(scene.destination.as_path());
    // What: `finished_within_at(FIXTURE_GIT_BOUND, move || return command.output())` runs the fixture Git on a thread of
    //       its own under the span the test-folders library gives one command a control builds.
    // Why:  a bare `.output()` waits with no end, and a Git that never answers would hold the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = finishedWithinAt(FIXTURE_GIT_BOUND, () => command.output());
    // ```
    let made: std::process::Output =
        finished_within_at(FIXTURE_GIT_BOUND, move || return command.output())
            .expect("git answers within the span one command a control builds")
            .expect("the fixture Git starts");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(made.stderr.as_slice())
    );
}

/// Give the scene's destination a launcher record that names another checkout's lock,
/// which is what a copy leaves behind,
/// and a fixture mpm-shadow that names every start in the scene's record and then rewrites the record as an install does.
pub(crate) fn with_a_recording_stale_launcher(scene: &Scene) {
    let launchers: PathBuf = scene.destination.join(".cache/toolchain-launchers");
    std::fs::create_dir_all(&launchers).expect("launchers");
    std::fs::write(
        launchers.join("mpm.launch"),
        b"{\"lockFile\":\"/elsewhere/toolchain.lock.json\"}\n",
    )
    .expect("record");
    let record: PathBuf = launchers.join("mpm.launch");
    let own: PathBuf = scene.destination.join("toolchain.lock.json");
    executable(
        scene.bin.join("mpm-shadow").as_path(),
        format!(
            "#!/bin/sh\necho \"mpm-shadow $* in $(pwd -P)\" >> '{started}'\nprintf '{{\"lockFile\":\"%s\"}}\\n' '{own}' > '{record}'\nexit 0\n",
            started = scene.record.display(),
            own = own.display(),
            record = record.display()
        )
        .as_bytes(),
    );
}

/// Where the system gives no thread and no process,
/// the repair reports each tool in plain words,
/// changes nothing,
/// and does not panic.
/// The body runs in a child that is refused every thread.
#[test]
fn a_refused_system_is_reported_in_plain_words_and_changes_nothing() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_refused_system_is_reported_in_plain_words_and_changes_nothing",
        || {
            // The fixture tools are started as processes of their own, so the limit is lifted while the scene is made and put
            //  back for the part this control measures.
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::let_threads_start_again()
                .expect("the process limit rises");
            let scene: Scene = scene("repair-refused");
            fake_pnpm(&scene, 0);
            let lockfile: PathBuf = scene.destination.join("pnpm-lock.yaml");
            let before: Vec<u8> = std::fs::read(lockfile.as_path()).expect("the lockfile");
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::refuse_threads_again()
                .expect("the process limit falls");
            let (findings, printed) = repair(&scene, RepairSwitch::default());
            let Outcome::Failed {
                reason,
                run_instead,
            } = &findings[0].outcome
            else {
                panic!("expected a failure: {findings:?} {printed}")
            };
            assert_eq!(findings[0].tool, Tool::Pnpm, "{findings:?}");
            assert!(reason.contains("pnpm"), "{reason}");
            assert!(printed.contains(run_instead.as_str()), "{printed}");
            assert_eq!(
                std::fs::read(lockfile.as_path()).expect("the lockfile"),
                before,
                "the repair changed the worktree"
            );
            remove(&scene.root);
        },
    );
}

/// What:
///  A list of step names,
///  each once,
///  in order.
/// Why:
///   The record sums a name over every step that took it,
/// so the repair's list may hold one name twice where the record holds it once,
/// and the control compares the names either side,
/// not how often each was noted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unique = (names: string[]): string[] => [...new Set(names)].sort();
/// ```
fn unique(names: &[String]) -> Vec<String> {
    let mut sorted: Vec<String> = names.to_vec();
    sorted.sort();
    sorted.dedup();
    return sorted;
}

/// What:
///  The add's timing record carries every step name the repair measured,
///  read from the file the program's own loop writes it to.
/// Why:
///   The repair measures its steps and answers them in its report,
/// and the program is the only writer of the record
/// (`doc/planning/cli-git-source-layout-target-tree.md`,
/// "The repair reports its step times"),
/// so a record read is what proves the names reach the file an add writes.
/// The names come from what the repair reports and never from a list typed here,
/// so a name the repair stops measuring and a name the loop stops noting both fail.
/// The body runs in a child of its own,
/// because the recorder it drives is one fact of the whole process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measured = unique(did.steps.map(([name]) => name));
/// noteTheStepsTheRepairMeasured(did); finishTiming(0);
/// expect(unique(workNamesOf(lastRecordLine(common)))).toEqual(measured);
/// ```
#[test]
fn the_add_s_record_carries_every_step_the_repair_measured() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_add_s_record_carries_every_step_the_repair_measured",
        || {
            let scene: Scene = scene("repair-steps-in-the-record");
            a_repository_at(&scene);
            fake_pnpm(&scene, 0);
            // The repository's common Git directory, which is the place an add writes its record to.
            let common: PathBuf = scene.destination.join(".git");
            // Quiet, so no notice of the wait is printed into the sink below.
            crate::worktree::add_timing_steps::begin(common.clone(), true);
            let mut sink: SharedSink = SharedSink::default();
            let did: WhatTheRepairDid = the_repair_of(&scene, RepairSwitch::default(), &mut sink);
            // What: the names the repair measured, copied out before the value travels to the program's loop.
            // Why:  the loop consumes the report, and this control compares what it was handed with what the record kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const measured: string[] = did.steps.map(([name]) => name);
            // ```
            let measured: Vec<String> = did
                .steps
                .iter()
                .map(|(name, _spent)| {
                    return name.clone();
                })
                .collect();
            crate::worktree_copying::worktree_copy_after_lock::note_the_steps_the_repair_measured(
                did,
            );
            crate::worktree::add_timing::finish(0);
            assert!(
                !measured.is_empty(),
                "the repair measured no step at all, so this control would hold nothing: {}",
                sink.text()
            );
            let text: String =
                std::fs::read_to_string(common.join(crate::worktree::add_timing::ADD_TIMING_FILE))
                    .expect("the add's timing record");
            let line: &str = text.lines().last().expect("a line the recording wrote");
            // What: `serde_json::Value` is the record's line as a tree of JSON values.
            // Why:  the line is JSON, and the names are the keys of its `work` object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const record = JSON.parse(line);
            // ```
            let record: serde_json::Value = serde_json::from_str(line).expect("one JSON object");
            let noted: Vec<String> = record["work"]
                .as_object()
                .expect("the record's work")
                .keys()
                .cloned()
                .collect();
            assert_eq!(
                unique(noted.as_slice()),
                unique(measured.as_slice()),
                "the record must carry every step the repair measured, and only those"
            );
            remove(&scene.root);
        },
    );
}

/// What:
///  The program's own part of a repair, as a stand-in for the controls of this file:
///  it hands nothing of the relink, so the add runs the tools here,
///  and it says every notice was written.
/// Why:
///  The library takes the program's part as a value its caller hands it,
///  and a file of the library may name no file of the program,
///  so the library's own test files hand this stand-in
///  and the control whose subject is the program's part stands beside that file
///  (`package_repair_relink_hand_over_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgram = () => new AStandInForTheProgramsPart();
/// ```
pub(crate) fn the_program() -> std::sync::Arc<
    dyn crate::repair::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
> {
    return std::sync::Arc::new(AServiceThatTakesNothing::default());
}

/// What:
///  A program's own part of a repair whose hand-over no service takes:
///  it notes that it was asked,
///  answers that no service took the record,
///  and hands back a record that notes when it is taken back.
/// Why:
///   The add must relink a worktree itself when no service takes its record,
///   and the record it wrote must be taken back then,
///   so a control that answers this way shows both in one run
///   without a service and without the queue of a real hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AServiceThatTakesNothing { asked = false; takenBack = { value: false }; async carryTheRelinkRecord() { this.asked = true; return { kind: 'not-held', reason: '...', queued: { takeBack: () => { this.takenBack.value = true; } } }; } }
/// ```
#[derive(Default)]
struct AServiceThatTakesNothing {
    /// Whether the repair asked this value to hand the record over.
    asked: std::sync::atomic::AtomicBool,
    /// Whether the record this value left queued was taken back,
    /// shared with that record so the control reads the note it makes.
    taken_back: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl crate::repair::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair
    for AServiceThatTakesNothing
{
    /// Answer that no service took the record,
    /// and leave one queued that notes the taking back.
    fn carry_the_relink_record<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        _tools: &'a [&'a str],
        _steps: &'a crate::repair::package_repair_step_times::StepTimesMeasured,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = crate::repair::package_repair_the_programs_own_part::WhatTheCommitServiceAnswered,
                > + Send
                + 'a,
        >,
    >{
        self.asked.store(true, std::sync::atomic::Ordering::SeqCst);
        // The record notes the taking back in the cell this control reads after the repair, so the record it leaves
        //  queued is the control's own and no queue file is written.
        let answer = crate::repair::package_repair_the_programs_own_part::WhatTheCommitServiceAnswered::NotHeld {
            reason: String::from("this control's service takes no record"),
            queued: Some(Box::new(AQueuedRecordThatNotesItsTakingBack {
                noted: std::sync::Arc::clone(&self.taken_back),
            })),
        };
        return Box::pin(async move {
            return answer;
        });
    }

    /// Say that the words were written,
    /// which no control of this file asks for.
    fn record_a_notice(
        &self,
        _worktree: &std::path::Path,
        _id: &str,
        _text: &str,
    ) -> Result<bool, String> {
        return Ok(true);
    }
}

/// What:
///  The record a control's refusing service left queued,
///  which notes that the add took it back after its own run.
/// Why:
///   The add's own relink takes the record back only once it has finished,
///   so the note is what a control reads to tell that the order held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AQueuedRecordThatNotesItsTakingBack { takeBack() { this.noted.value = true; } }
/// ```
struct AQueuedRecordThatNotesItsTakingBack {
    /// The flag the control reads,
    /// which the record sets when it is taken back.
    noted: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl crate::repair::package_repair_the_programs_own_part::TakingBackTheRecord
    for AQueuedRecordThatNotesItsTakingBack
{
    /// Take the record back,
    /// which the control reads as the add having done the work itself.
    fn take_back(&self) {
        self.noted.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

/// A repair whose service takes no record relinks the worktree here and takes the record back.
/// Why:
///   A worktree whose copy was never relinked would hold the source's links for the person's next command,
///   and a record left queued names only a path a service would relink again later,
///   so the add runs both tools itself and leaves no record behind.
#[test]
fn the_repair_relinks_a_worktree_itself_when_no_service_took_the_record() {
    let scene: Scene = scene("repair-service-takes-nothing");
    a_repository_at(&scene);
    with_a_recording_stale_launcher(&scene);
    fake_pnpm(&scene, 0);
    let served: std::sync::Arc<AServiceThatTakesNothing> =
        std::sync::Arc::new(AServiceThatTakesNothing::default());
    let as_the_library_takes_it: std::sync::Arc<
        dyn crate::repair::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
    > = served.clone();
    let mut sink: SharedSink = SharedSink::default();
    let did: WhatTheRepairDid = the_repair_of_with(
        &scene,
        RepairSwitch::default(),
        &mut sink,
        &as_the_library_takes_it,
    );
    assert!(
        served.asked.load(std::sync::atomic::Ordering::SeqCst),
        "the repair never asked its caller's value to hand the record over: {:?}",
        did.findings
    );
    assert!(
        served.taken_back.load(std::sync::atomic::Ordering::SeqCst),
        "the record the add did the work for was never taken back: {:?}",
        did.findings
    );
    let started: String =
        std::fs::read_to_string(scene.record.as_path()).expect("the tools the add started");
    assert!(
        started.contains("pnpm") && started.contains("mpm-shadow"),
        "the add did not relink the worktree itself: {started}"
    );
    let printed: String = sink.text();
    assert!(
        !printed.contains("because the commit service runs it after this command returns"),
        "a line names the service's work, which no service took: {printed}"
    );
    remove(&scene.root);
}
