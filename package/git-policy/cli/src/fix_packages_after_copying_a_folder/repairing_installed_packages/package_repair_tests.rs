//! The switches read from a command line,
//! and the orchestration with fixture tools:
//! nothing starts for `--no-checkout`,
//!  the tools run side by side,
//! a failure is reported and never raised,
//! and `--quiet` silences only success.

use super::*;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Outcome,
    Tool,
    WhatTheRepairDid,
};
use crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::CommonDirectoryAskedAtMostOnce;
use crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest;
use crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch;
use crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::workers_for;
use crate::testing::disposable_test_folders::{
    fixture,
    remove,
};
use crate::testing::test_support::fixture_executable::executable;
use crate::testing::test_support::fixture_notice_sinks::SharedSink;
use crate::testing::test_support::git_context;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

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
fn named_records(text: &str) -> Vec<String> {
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
/// and the operands of the same command are read that way in `src/extra_working_folders_for_one_project/planning_a_worktree_add_and_what_git_made/worktree_add_plan.rs`),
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
struct Scene {
    /// The fixture root,
    /// removed at the end.
    root: PathBuf,
    /// The source checkout.
    source: PathBuf,
    /// The new worktree.
    destination: PathBuf,
    /// The directory of fixture tools.
    bin: PathBuf,
    /// Where fixture tools append one line per start.
    record: PathBuf,
    /// The repair environment,
    /// searching only the fixture directory.
    environment: RepairEnvironment,
}

/// Build a scene whose destination has pnpm state and no Cargo manifest.
fn scene(name: &str) -> Scene {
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
        quiet_window: Duration::from_secs(60),
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        workers: 2,
        start_directory: crate::understanding_the_git_command_you_typed::the_words_meant_for_this_wrapper::start_directory::StartDirectory::at(root.as_path()),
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
fn fake_pnpm(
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
    context: &crate::running_the_real_git_program::starting_git_and_describing_a_run::what_a_git_run_asks_and_answers::GitContext,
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
            return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::common_directory_awaiting(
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
    let context = git_context();
    let manifest_directories: Option<Result<Vec<PathBuf>, String>> = Some(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::manifest_directories(
            &context,
            scene.destination.as_path(),
        ),
    );
    let common_directory: CommonDirectoryAskedAtMostOnce = CommonDirectoryAskedAtMostOnce::of(
        the_common_directory_ask(&context, scene.destination.as_path()),
    );
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: crate::fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::lent_manifest_directories(
            &manifest_directories,
        ),
        common_directory: &common_directory,
        git_program: context.real_git.as_path(),
        source: scene.source.as_path(),
        destination: scene.destination.as_path(),
        switch,
        environment: &scene.environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
    };
    return repair_copied_folder(&request, sink);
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

/// The pnpm and the toolchain repairs a session no service answers are the add's own,
/// in the order the report has always named them,
/// and the record that hand-over wrote is taken back.
///
/// A worktree whose copy was never relinked would hold the source's links for the person's next command,
/// so the add does that work itself;
/// a record left queued names only a path,
/// and a service draining it later would start the install in whatever directory holds that path by then.
#[test]
fn a_repair_no_service_took_runs_here_and_leaves_no_record() {
    let scene: Scene = scene("repair-relink-record");
    a_repository_at(&scene);
    with_a_recording_stale_launcher(&scene);
    fake_pnpm(&scene, 0);
    let (findings, printed) = repair(&scene, RepairSwitch::default());
    assert_eq!(findings.len(), 2, "{findings:?} {printed}");
    for finding in &findings {
        assert!(
            matches!(finding.outcome, Outcome::Repaired { .. }),
            "{finding:?} {printed}"
        );
    }
    let started: String =
        std::fs::read_to_string(scene.record.as_path()).expect("the tools the add started");
    assert!(
        started.contains("pnpm") && started.contains("mpm-shadow"),
        "{started}"
    );
    let common: PathBuf = scene.destination.join(".git");
    let pending: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    let mut queued: Vec<String> = std::fs::read_dir(pending.as_path())
        .expect("the queue the hand-over wrote")
        .flatten()
        .map(|item| return item.file_name().to_string_lossy().into_owned())
        .collect();
    queued.sort();
    assert_eq!(
        queued,
        Vec::<String>::new(),
        "the record the add did the work for is still queued: {findings:?} {printed}"
    );
    // The line names the add's own work and nothing of a record, because the record it wrote was taken back.
    let work: PathBuf = work_directory(common.as_path());
    assert!(
        !printed.contains(work.to_str().expect("utf8")),
        "a line of a hand-over that left no record names the queue: {printed}"
    );
    assert_eq!(
        named_records(printed.as_str()),
        Vec::<String>::new(),
        "a line of a hand-over that left no record names one: {printed}"
    );
    remove(&scene.root);
}

/// Make the scene's destination a Git repository,
/// so the add can name the common directory a record lives in.
fn a_repository_at(scene: &Scene) {
    let made: std::process::Output =
        std::process::Command::new(crate::testing::test_support::REAL_GIT)
            .args(["init", "--quiet", "--initial-branch=main"])
            .current_dir(scene.destination.as_path())
            .output()
            .expect("git runs");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(made.stderr.as_slice())
    );
}

/// Give the scene's destination a launcher record that names another checkout's lock,
/// which is what a copy leaves behind,
/// and a fixture mpm-shadow that names every start in the scene's record and then rewrites the record as an install does.
fn with_a_recording_stale_launcher(scene: &Scene) {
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
    crate::testing::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_refused_system_is_reported_in_plain_words_and_changes_nothing",
        || {
            // The fixture tools are started as processes of their own, so the limit is lifted while the scene is made and put
            //  back for the part this control measures.
            crate::testing::no_threads_child_test_support::let_threads_start_again()
                .expect("the process limit rises");
            let scene: Scene = scene("repair-refused");
            fake_pnpm(&scene, 0);
            let lockfile: PathBuf = scene.destination.join("pnpm-lock.yaml");
            let before: Vec<u8> = std::fs::read(lockfile.as_path()).expect("the lockfile");
            crate::testing::no_threads_child_test_support::refuse_threads_again()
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
    crate::testing::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_add_s_record_carries_every_step_the_repair_measured",
        || {
            let scene: Scene = scene("repair-steps-in-the-record");
            a_repository_at(&scene);
            fake_pnpm(&scene, 0);
            // The repository's common Git directory, which is the place an add writes its record to.
            let common: PathBuf = scene.destination.join(".git");
            // Quiet, so no notice of the wait is printed into the sink below.
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin(common.clone(), true);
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
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::finish(0);
            assert!(
                !measured.is_empty(),
                "the repair measured no step at all, so this control would hold nothing: {}",
                sink.text()
            );
            let text: String =
                std::fs::read_to_string(common.join(crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE))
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
