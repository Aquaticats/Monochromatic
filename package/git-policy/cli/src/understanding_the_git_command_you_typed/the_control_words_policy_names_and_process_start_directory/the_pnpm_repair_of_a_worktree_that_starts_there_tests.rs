//! The pnpm repair's controls,
//! which every scene names the directory the repair was started in:
//! when the repair applies,
//! how pnpm is started,
//! and what each end is called.
//!
//! They stand in the program beside `StartDirectory`,
//! because every one of their scenes hands the repair a directory of the program's own read,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name none
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_pnpm::repair_pnpm;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Finding;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Outcome;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Tool;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::{
    Path,
    PathBuf,
};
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
///  `the_real_git_and_the_stand_ins_a_control_starts/the_tool_a_repair_runs_tests.rs` builds.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// A destination,
/// a fixture directory for tools,
/// a record file and the environment that searches only that directory.
fn scene(name: &str) -> (PathBuf, PathBuf, PathBuf, RepairEnvironment) {
    let root: PathBuf = fixture(name);
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(destination.join("node_modules")).expect("node_modules");
    std::fs::create_dir_all(&bin).expect("bin");
    std::fs::write(
        destination.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("lockfile");
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(bin.clone().into_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        workers: 1,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        cargo_build_build_dir: None,
        cargo_build_target_dir: None,
        cargo_target_dir: None,
        cargo_home: None,
        start_directory: Ok(root.to_path_buf()),
    };
    return (root, destination, bin, environment);
}

/// pnpm is started in the worktree with the offline and frozen-lockfile switches,
/// the words the owner asked for.
#[test]
fn starts_pnpm_offline_and_frozen_in_the_worktree() {
    let (root, destination, bin, environment) = scene("pnpm-args");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!(
            "#!/bin/sh\necho \"$* in $(pwd -P)\" > '{}'\n",
            record.display()
        )
        .as_bytes(),
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    assert_eq!(finding.tool, Tool::Pnpm);
    assert!(
        matches!(finding.outcome, Outcome::Repaired { .. }),
        "{finding:?}"
    );
    let recorded: String = std::fs::read_to_string(&record).expect("record");
    assert!(
        recorded.contains("install")
            && recorded.contains("--offline")
            && recorded.contains("--frozen-lockfile"),
        "{recorded}"
    );
    assert!(
        recorded
            .trim_end()
            .ends_with(destination.to_str().expect("utf8")),
        "{recorded}"
    );
    remove(&root);
}

/// Without a copied `node_modules` or without a lockfile there is nothing to relink and nothing is started.
#[test]
fn applies_only_with_a_lockfile_and_node_modules() {
    let (root, destination, bin, environment) = scene("pnpm-applies");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!("#!/bin/sh\necho started > '{}'\n", record.display()).as_bytes(),
    );
    std::fs::remove_dir(destination.join("node_modules")).expect("remove node_modules");
    assert!(repair_pnpm(destination.as_path(), &environment).is_none());
    std::fs::create_dir(destination.join("node_modules")).expect("node_modules");
    std::fs::remove_file(destination.join("pnpm-lock.yaml")).expect("remove lockfile");
    assert!(repair_pnpm(destination.as_path(), &environment).is_none());
    assert!(!record.exists());
    remove(&root);
}

/// What:
///  A `node_modules` that is a link out of the worktree starts no install.
/// Why:
///   The copy of the ignored state copies the link,
/// so `pnpm install` in the worktree would rewrite the packages of the directory the link names,
///  which is the source checkout's when both share one.
/// A repair writes only in directories the worktree it serves holds,
/// and the worktree already resolves its packages through the person's own link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(sourceModules, join(destination, 'node_modules')); assert(repairPnpm(destination, environment) === undefined);
/// ```
#[test]
fn a_node_modules_a_link_carries_out_of_the_worktree_is_not_relinked() {
    let (root, destination, bin, environment) = scene("pnpm-linked-modules");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!("#!/bin/sh\necho started > '{}'\n", record.display()).as_bytes(),
    );
    let source_modules: PathBuf = root.join("source/node_modules");
    std::fs::create_dir_all(source_modules.join("leaf")).expect("the source's packages");
    std::fs::remove_dir(destination.join("node_modules")).expect("remove the copied directory");
    std::os::unix::fs::symlink(source_modules.as_path(), destination.join("node_modules"))
        .expect("a link to the source's packages");
    assert!(
        repair_pnpm(destination.as_path(), &environment).is_none(),
        "a link that leaves the worktree starts nothing"
    );
    assert!(
        !record.exists(),
        "pnpm was started against the checkout's packages"
    );
    remove(&root);
}

/// A failing pnpm is a failure whose command names the worktree,
/// so it runs from anywhere.
#[test]
fn a_failure_names_a_command_that_runs_from_anywhere() {
    let (root, destination, bin, environment) = scene("pnpm-fails");
    executable(
        bin.join("pnpm").as_path(),
        b"#!/bin/sh\necho 'ERR_PNPM_NO_OFFLINE_TARBALL' >&2\nexit 1\n",
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Failed {
        reason,
        run_instead,
    } = finding.outcome
    else {
        panic!("expected a failure")
    };
    assert!(reason.contains("ERR_PNPM_NO_OFFLINE_TARBALL"), "{reason}");
    assert!(
        run_instead.contains(destination.to_str().expect("utf8")) && run_instead.contains("pnpm"),
        "{run_instead}"
    );
    remove(&root);
}

/// A pnpm that shows no sign of work for its window is stopped and reported,
/// not waited for.
#[test]
fn a_slow_pnpm_is_stopped_and_reported() {
    let (root, destination, bin, mut environment) = scene("pnpm-slow");
    environment.quiet_window = Duration::from_millis(300);
    // The install's own children read the search path the repair resolved it on, so the fixture names what it needs
    //  absolutely and reaches nothing else.
    executable(
        bin.join("pnpm").as_path(),
        b"#!/bin/sh\nexec /usr/bin/sleep 30\n",
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Failed {
        reason,
        ..
    } = finding.outcome
    else {
        panic!("expected a failure")
    };
    assert!(reason.contains("no sign of work"), "{reason}");
    remove(&root);
}

/// What:
///  The package name in a real offline metadata refusal.
/// Why:
///  Every control about missing metadata names the same package pnpm refused,
///  so the stand-in's sentence stays the real producer's.
///  Captured from pnpm 12.30.1 in
///  `.git/monochromatic-git-policy-cli/work/failed/relink-0f9c9c006a63392c5313fcd8f52cc31ede184afa`
///  (`lastFailure`),
///  and the words are the installed pnpm 12.30.1 binary's own strings.
const MISSING_PACKAGE: &str = "@napi-rs/tar-freebsd-x64";

/// What:
///  A stand-in pnpm that records arguments,
///  refuses an offline install with pnpm's missing-metadata sentence,
///  and answers `online_status` for the online install.
/// Why:
///  The four controls need the same real refusal and differ only in what the online install does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingMetadataPnpm(record: string, onlineStatus: number, onlineWords: string): string;
/// ```
fn missing_metadata_pnpm(
    record: &Path,
    online_status: u8,
    online_words: &str,
) -> String {
    return format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{record}'\ncase \" $* \" in\n  *\" --offline \"*)\n    printf '%s\\n' 'Error: ERR_PNPM_META_FETCH_FAIL' '' '  × installing dependencies' '  ╰─▶ ERR_PNPM_NO_OFFLINE_META: Failed to resolve {MISSING_PACKAGE} in package mirror /home/user/.cache/pnpm/v12/metadata/https%3A+registry.npmjs.org/{MISSING_PACKAGE}.jsonl' >&2\n    exit 1\n    ;;\n  *)\n    printf '%s\\n' '{online_words}' >&2\n    exit {online_status}\n    ;;\nesac\n",
        record = record.display()
    );
}

/// What:
///  The argument lines the stand-in pnpm recorded.
/// Why:
///  The controls prove how many installs ran and with which switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedRuns = (record: string): string[] => readFileSync(record, 'utf8').trim().split('\n');
/// ```
fn recorded_runs(record: &Path) -> Vec<String> {
    let text: String = std::fs::read_to_string(record).unwrap_or_default();
    return text
        .lines()
        .map(str::to_owned)
        .filter(|line| return !line.is_empty())
        .collect();
}

/// What:
///  A missing metadata refusal lets exactly one online install finish the relink,
///  and the finding names the package and the network.
/// Why:
///  The owner allowed the network only after this refusal,
///  and both the stderr line and the record must say it happened and for which package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finding = repairPnpm(destination, environment);
/// assert(finding.note.includes(MISSING_PACKAGE) && finding.note.includes('with the network'));
/// ```
#[test]
fn a_missing_metadata_refusal_names_the_package_and_its_online_run_finishes_the_relink() {
    let (root, destination, bin, environment) = scene("pnpm-missing-meta-success");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        missing_metadata_pnpm(&record, 0, "").as_bytes(),
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Repaired {
        detail,
        ..
    } = &finding.outcome
    else {
        panic!("the online install finishes the relink: {finding:?}")
    };
    assert!(detail.contains(MISSING_PACKAGE), "{detail}");
    assert!(detail.contains("with the network"), "{detail}");
    assert_eq!(
        finding.note.as_deref(),
        Some(detail.as_str()),
        "the record keeps the same sentence the report prints"
    );
    remove(&root);
}

/// What:
///  The offline install runs first and the same install runs once online after it.
/// Why:
///  The contract is offline first and one online retry with the frozen lockfile,
///  never the online command first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runs = recordedRuns(record);
/// assert(runs.length === 2); assert(runs[0].includes('--offline')); assert(!runs[1].includes('--offline'));
/// ```
#[test]
fn the_install_runs_offline_first_and_then_once_with_the_network() {
    let (root, destination, bin, environment) = scene("pnpm-missing-meta-order");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        missing_metadata_pnpm(&record, 0, "").as_bytes(),
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    assert!(
        matches!(finding.outcome, Outcome::Repaired { .. }),
        "{finding:?}"
    );
    let runs: Vec<String> = recorded_runs(&record);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(
        runs[0].contains("install --offline --frozen-lockfile"),
        "{runs:?}"
    );
    assert!(
        runs[1].contains("install --frozen-lockfile") && !runs[1].contains("--offline"),
        "{runs:?}"
    );
    remove(&root);
}

/// What:
///  Another offline refusal starts no online install.
/// Why:
///  The owner allowed the network only for missing metadata;
///  an offline tarball refusal,
///  even one that an online run would pass,
///  must stay offline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finding = repairPnpm(destination, environment); assert(recordedRuns(record).length === 1);
/// ```
#[test]
fn another_offline_failure_starts_no_online_install() {
    let (root, destination, bin, environment) = scene("pnpm-other-failure");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nprintf '%s\\n' 'ERR_PNPM_NO_OFFLINE_TARBALL' >&2\nexit 1\n",
            record.display()
        )
        .as_bytes(),
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Failed {
        reason,
        run_instead,
    } = finding.outcome
    else {
        panic!("the offline tarball refusal stays a failure: {finding:?}")
    };
    let runs: Vec<String> = recorded_runs(&record);
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert!(runs[0].contains("--offline"), "{runs:?}");
    assert!(reason.contains("ERR_PNPM_NO_OFFLINE_TARBALL"), "{reason}");
    assert!(
        !reason.contains("install with the network failed"),
        "{reason}"
    );
    assert!(run_instead.contains("--offline"), "{run_instead}");
    remove(&root);
}

/// What:
///  When the online install fails too,
///  the finding names both failures and the online command.
/// Why:
///  The record and the notice must say both installs failed and offer the one command that fetches the metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finding = repairPnpm(destination, environment);
/// assert(finding.reason.includes('offline install failed') && finding.reason.includes('with the network failed'));
/// ```
#[test]
fn when_the_online_install_fails_too_both_failures_are_reported() {
    let (root, destination, bin, environment) = scene("pnpm-missing-meta-both-fail");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        missing_metadata_pnpm(&record, 1, "ERR_PNPM_RESOLVING_NPM_RESOLVER_NETWORK_ERROR: getaddrinfo ENOTFOUND registry.npmjs.org").as_bytes(),
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Failed {
        reason,
        run_instead,
    } = finding.outcome
    else {
        panic!("both installs failed: {finding:?}")
    };
    let runs: Vec<String> = recorded_runs(&record);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(reason.contains("the offline install failed"), "{reason}");
    assert!(reason.contains("ERR_PNPM_NO_OFFLINE_META"), "{reason}");
    assert!(
        reason.contains("the install with the network failed"),
        "{reason}"
    );
    assert!(
        reason.contains("ERR_PNPM_RESOLVING_NPM_RESOLVER_NETWORK_ERROR"),
        "{reason}"
    );
    assert!(
        run_instead.contains("install --frozen-lockfile") && !run_instead.contains("--offline"),
        "{run_instead}"
    );
    remove(&root);
}
