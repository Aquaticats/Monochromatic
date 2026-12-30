//! Controls of the service's drain of one filling record,
//! of the environment the program builds for every repair it starts,
//! and of the filling those records are drained into:
//! where it stages,
//! what it refuses,
//! and what it never replaces.
//! The filling's own controls stand here rather than beside their subject,
//! because they need the program:
//! its exclusive synced write is the one every fill is handed,
//! and the drain is what drives them.
//! The plan's rule for that case is the same:
//! a test whose subject moves into a lifted library and whose tests need the program does not follow it.

use super::*;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_fill::{
    cargo_for,
    filling_record_line,
    source_build_stale,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_pause_for_a_removal::wait_while_a_removal_pauses_the_copy;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_clean_arguments::manual_command;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolLimits;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::Fill;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::Filled;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::TheNames;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::staging_of;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::target_of;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::{
    BUILD_DIRECTORY_VARIABLE,
    STAGING_SUFFIX,
    TARGET_DIRECTORY_VARIABLE,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::Staged;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::REPAIR_TOOL_CEILING;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::TOOL_QUIET_WINDOW;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    REPAIR_NOTICE_WRITE_CEILING,
    REPAIR_TOOL_NOTICE_AFTER,
    REPAIR_TOOL_START_CEILING,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The program hands every repair the four values it owns,
///  each as the constant that owns it,
///  and the ceiling it hands is past the quiet window,
///  or that window would never end a tool.
/// Why:
///  The four values are read from the process's own values where a caller builds a request,
///  so a figure that drifted there would leave a tool that silence can never end,
///  or a notice that waits for a bound nobody reads:
///  this control names the one owner of each,
///  and the window under the ceiling it must stay below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = theEnvironmentOfThisProcess();
/// expect(environment).toMatchObject({ quietWindow: TOOL_QUIET_WINDOW, ceiling: REPAIR_TOOL_CEILING, noticeAfter: REPAIR_TOOL_NOTICE_AFTER, startCeiling: REPAIR_TOOL_START_CEILING, noticeWriteCeiling: REPAIR_NOTICE_WRITE_CEILING });
/// expect(environment.ceiling > environment.quietWindow).toBe(true);
/// ```
#[test]
fn the_environment_this_process_hands_a_repair_carries_the_four_values_the_program_owns() {
    let environment: RepairEnvironment = the_environment_of_this_process();
    assert_eq!(environment.quiet_window, TOOL_QUIET_WINDOW);
    assert_eq!(environment.ceiling, REPAIR_TOOL_CEILING);
    assert_eq!(environment.notice_after, REPAIR_TOOL_NOTICE_AFTER);
    assert_eq!(environment.start_ceiling, REPAIR_TOOL_START_CEILING);
    assert_eq!(
        environment.notice_write_ceiling,
        REPAIR_NOTICE_WRITE_CEILING
    );
    assert!(
        environment.ceiling > environment.quiet_window,
        "the ceiling {:?} is not past the quiet window {:?}, so silence would never end a tool",
        environment.ceiling,
        environment.quiet_window
    );
}

/// What:
///  Every field of a repair environment reaches the tool's bounds through `limits()`,
///  in the field that carries the same job,
///  so one value cannot stand in another's place.
/// Why:
///  A tool's run reads one `ToolLimits`,
///  and a mapping that put the quiet window where the ceiling belongs would end every tool at silence
///  while every value in the request still read correctly:
///  each field here holds a value no other holds,
///  so a swap is a failure by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = { quietWindow: 1s, connectedWindow: 6s, ceiling: 2s, noticeAfter: 3s, startCeiling: 4s, noticeWriteCeiling: 5s };
/// expect(environment.limits()).toEqual({ window: 1s, connectedWindow: 6s, ceiling: 2s, noticeAfter: 3s, start: 4s, noticeWriteCeiling: 5s });
/// ```
#[test]
fn every_field_of_a_repair_environment_reaches_its_own_bound() {
    // One value per bound, each different from every other, so a swapped pair cannot pass.
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: None,
        quiet_window: std::time::Duration::from_secs(11),
        connected_window: std::time::Duration::from_secs(66),
        ceiling: std::time::Duration::from_secs(22),
        notice_after: std::time::Duration::from_secs(33),
        start_ceiling: std::time::Duration::from_secs(44),
        notice_write_ceiling: std::time::Duration::from_secs(55),
        workers: 1,
        cargo_build_environment_is_set: false,
        last_folder_searched_for_a_manifest_above: None,
        start_directory: Ok(PathBuf::from("/")),
    };
    let limits: ToolLimits = environment.limits();
    assert_eq!(limits.window, environment.quiet_window, "the quiet window");
    assert_eq!(
        limits.connected_window, environment.connected_window,
        "the window a silent open connection is stopped at"
    );
    assert_eq!(limits.ceiling, environment.ceiling, "the ceiling");
    assert_eq!(
        limits.notice_after, environment.notice_after,
        "the notice bound"
    );
    assert_eq!(limits.start, environment.start_ceiling, "the start bound");
    assert_eq!(
        limits.notice_write_ceiling, environment.notice_write_ceiling,
        "the notice's write bound"
    );
}

/// How long one real Cargo run of a fixture workspace here is given.
/// Why 240 s:
///  measured on the rented machine on 2026-12-08,
/// three cold-target `cargo build --offline --quiet` runs of a
///  one-member fixture workspace with one dependency took 1,291,
/// 1,342 and 1,303 ms,
/// and the warm one took 20 ms
///  (`cargo-bounds-measured-on-the-rented-machine-2026-12-08.log`);
///  a fixture workspace compiles its dependency from a cold target directory every time,
/// so this is more than 170 times the longest of them,
///  and it stands under the harness's own five minutes so a Cargo that never answers fails this control by name first.
const A_CARGO_RUN_IS_GIVEN_UP_AT: Duration = Duration::from_secs(240);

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
const NO_NOTICE_INSIDE_A_CONTROL: std::time::Duration = std::time::Duration::from_secs(3600);

/// What:
///  The longest a tool's start is given in these controls,
///  which none of them is about.
/// Why:
///  The fixture programs a control starts answer their start at once,
///  so a bound no control reaches keeps a start's bound out of what a control measures.
const A_START_NO_CONTROL_REACHES: std::time::Duration = std::time::Duration::from_secs(60);

/// What:
///  The longest a notice's write is given in these controls,
///  which none of them is about.
/// Why:
///  No control here stops draining a descriptor,
///  so a write a reader could hold is a state only the notice's own control in
///  `the_real_git_and_the_stand_ins_a_control_starts/the_tool_a_repair_runs_tests.rs` builds.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: std::time::Duration =
    std::time::Duration::from_millis(250);

/// A Cargo program that is not there,
/// so a control reaches the clean and never runs a build.
const NO_CARGO: &str = "/nonexistent/monochromatic-prewarm-control/cargo";

/// What a control fills with when it expects the clean to stop it.
/// This program's own exclusive,
/// synced write,
/// which every fill here is handed as the program hands it,
/// so a control's clean writes the lock's copies the way a run of the service does.
fn the_programs_write() -> monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_lock_keeping_the_bytes::ExclusiveWrite
{
    return crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced;
}

/// This program's own encoder of a path into the name a directory is made from,
/// which every fill here is handed as the program hands it,
/// so a control's clean names the lock's copies directory the way a run of the service does.
fn the_programs_encoder() -> monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_lock_names::EncodedNameOfAPath{
    return crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path;
}

/// The copy of one file the program hands a filling,
/// which is the program's own exclusive copy and the one a real filling runs.
fn the_programs_copy() -> monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_placing::CopyFileExclusively{
    return crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive;
}

fn fill_of_nowhere() -> Fill {
    return Fill {
        cargo: PathBuf::from(NO_CARGO),
        limits: ToolLimits {
            window: std::time::Duration::from_millis(200),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: std::time::Duration::from_secs(5),
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: None,
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
}

/// One workspace whose source build directory holds one dependency build,
/// so a clone has something to copy.
fn entry_of(root: &Path) -> PrewarmEntry {
    return PrewarmEntry {
        root: root.join("package/linter/rust"),
        from: Some(root.join("source-build")),
        to: root.join("worktree-build"),
        members: vec![String::from("monochromatic-lint")],
        staged_in: None,
    };
}

/// What:
///  Write the three records `git worktree add` leaves for one linked worktree:
///  the worktree's `.git` pointer,
///  the registration's back-link to it,
///  and the registration's common directory.
/// Why:
///  The service's filling proves that directory is a registration of this repository before it writes there,
///  so a control whose record names a worktree has to give it one,
///  and this is the shape the relink's own controls write (`package_repair_relink_job_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const registerTheWorktree = (common, worktree, name) => {
///   const admin = join(common, 'worktrees', name);
///   mkdirSync(admin, { recursive: true });
///   writeFileSync(join(worktree, '.git'), `gitdir: ${admin}\n`);
///   writeFileSync(join(admin, 'gitdir'), `${join(worktree, '.git')}\n`);
///   writeFileSync(join(admin, 'commondir'), '../..\n');
/// };
/// ```
fn register_the_worktree(
    common: &Path,
    worktree: &Path,
    name: &str,
) {
    let admin: PathBuf = common.join("worktrees").join(name);
    std::fs::create_dir_all(admin.as_path()).expect("the worktree's administrative directory");
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", admin.display()),
    )
    .expect("the worktree's pointer");
    std::fs::write(
        admin.join("gitdir"),
        format!("{}\n", worktree.join(".git").display()),
    )
    .expect("the registration's back-link");
    std::fs::write(admin.join("commondir"), b"../..\n")
        .expect("the registration's common directory");
}

/// What:
///  The staging directory sits beside the build directory it fills,
/// so publishing it is one rename,
/// and its name is that directory's plus a suffix of this job's own.
/// Why:
///   A name inside the build directory would publish it under the wrong one;
/// a name elsewhere could be on another filesystem,
/// where the rename that never replaces cannot work.
#[test]
fn the_staging_directory_sits_beside_the_build_directory_it_fills() {
    let destination: &Path = Path::new("/var/mnt/encrypted/cargo-build/6f/0123456789abcd");
    let staged: PathBuf = staging_of(destination);
    assert_eq!(
        staged.parent(),
        destination.parent(),
        "{}",
        staged.display()
    );
    assert_eq!(
        staged.file_name().and_then(|name| return name.to_str()),
        Some(format!("0123456789abcd{STAGING_SUFFIX}").as_str())
    );
}

/// What:
///  The clean deletes from directories of this job's own,
/// never from the worktree's target directory.
/// Why:
///  `cargo clean --package` removes a package's final artifacts from the target directory as well as
/// its intermediates,
/// and a worktree's target directory may hold what a build made.
#[test]
fn the_clean_deletes_from_directories_of_its_own() {
    let destination: &Path = Path::new("/var/mnt/encrypted/cargo-build/6f/0123456789abcd");
    let staged: PathBuf = staging_of(destination);
    let target: PathBuf = target_of(staged.as_path());
    assert_eq!(
        target.parent(),
        staged.parent(),
        "{} is not beside {}",
        target.display(),
        staged.display()
    );
    assert_ne!(
        target,
        destination.join("target"),
        "the worktree's own target directory is not the one the clean names"
    );
}

/// What:
///  A destination a build already filled is kept byte for byte,
/// and nothing is staged beside it.
/// Why:
///   The filling only ever adds state a build would otherwise compile;
/// replacing what a build made would discard work the person did not ask anyone to touch.
#[test]
fn a_build_directory_that_exists_is_never_replaced() {
    let root: PathBuf = fixture("prewarm-kept");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.to.as_path()).expect("the build directory a build made");
    std::fs::write(entry.to.join("kept"), b"a build's own artifact").expect("the file");
    let filled: Filled =
        fill_one_in_a_control(&fill_of_nowhere(), &entry).expect("a filled destination is kept");
    assert_eq!(filled, Filled::Kept, "the worktree keeps what it made");
    assert_eq!(
        std::fs::read(entry.to.join("kept")).expect("the file"),
        b"a build's own artifact"
    );
    assert!(
        !staging_of(entry.to.as_path()).exists(),
        "nothing is staged beside a directory that is already there"
    );
    remove(root.as_path());
}

/// What:
///  A staging directory a killed run left is removed before the copy is made,
/// and neither the destination nor the staging directory survives a clean that fails.
/// Why:
///   A killed run leaves the marker that claims the staging name and the target beside it,
/// so what the next filling finds there is its own,
/// and a failure must leave no half-filled directory for a later run to trip over.
#[test]
fn a_failed_clean_leaves_no_staging_directory_and_no_destination() {
    let root: PathBuf = fixture("prewarm-failed-clean");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps"),
    )
    .expect("the source's dependency build");
    std::fs::write(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    let staged: PathBuf = staging_of(entry.to.as_path());
    std::fs::create_dir_all(staged.join("left-by-a-killed-run"))
        .expect("a staging directory an earlier run left");
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::write_marker(
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path()).as_path(),
        the_programs_write(),
    )
    .expect("the marker an earlier run left");
    let failed: Result<Filled, String> = fill_one_in_a_control(&fill_of_nowhere(), &entry);
    assert!(
        failed.is_err(),
        "a clean that could not run is reported: {failed:?}"
    );
    assert!(
        !staged.exists(),
        "the staging directory this job's marker claims is removed"
    );
    assert!(
        !monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path()).exists(),
        "and the marker goes with it"
    );
    assert!(
        !entry.to.exists(),
        "and nothing is published under the worktree's name"
    );
    remove(root.as_path());
}

/// What:
///  A filling killed after it published leaves nothing of its own:
/// the marker and the empty staging copy beside a build directory a build now holds are given back by the next filling,
/// and the directory the build made is kept byte for byte.
/// Why:
///   A publish is one rename that leaves no trace of the filling that made it,
/// so a kill between the publish and the giving back of the names stranded a directory and its marker for ever:
/// every later filling answered `Filled::Kept` at the destination and never looked at the names again.
/// A kill at any instruction must leave a worktree the next command completes by itself,
/// and nothing of the wrapper's left behind beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filled = fillOne(fill, entry); expect(filled).toBe('kept'); expect(existsSync(staging)).toBe(false)
/// ```
#[test]
fn a_filling_killed_after_it_published_leaves_nothing_of_its_own() {
    let root: PathBuf = fixture("prewarm-killed-after-publish");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.to.as_path())
        .expect("the build directory the killed filling published");
    std::fs::write(entry.to.join("kept"), b"a build's own artifact").expect("the file");
    let staged: PathBuf = staging_of(entry.to.as_path());
    std::fs::create_dir_all(staged.as_path())
        .expect("the staging directory the publish left empty");
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::write_marker(
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path()).as_path(),
        the_programs_write(),
    )
    .expect("the marker the killed filling wrote first");
    let filled: Filled =
        fill_one_in_a_control(&fill_of_nowhere(), &entry).expect("a filled destination is kept");
    assert_eq!(
        filled,
        Filled::Kept,
        "the worktree keeps what the build made"
    );
    assert_eq!(
        std::fs::read(entry.to.join("kept")).expect("the file"),
        b"a build's own artifact"
    );
    assert!(
        !staged.exists(),
        "the staging directory the killed filling left is given back: {}",
        staged.display()
    );
    assert!(
        !monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path()).exists(),
        "and the marker that claimed it goes with it"
    );
    remove(root.as_path());
}

/// What:
///  The state a worktree's own copy carried is moved aside by the add,
/// and the filling cleans it there and publishes it back,
/// so no build trusts the copy's artifacts and no `cargo clean` ever runs in the add.
/// Why:
///   Cargo treats the copied artifacts of the worktree's own crates as fresh,
///  so a build that started before a clean would reuse them at the wrong paths;
/// the add answers within its bound only if the state is out of the way before it returns.
/// A rename does that in one step,
///  and the clean of that state is the filling's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stageTheWorktreesOwnState(destination); fillOne(fill, { ...entry, staged: true, from: undefined }); expect(published).toBe(true)
/// ```
#[test]
fn a_staged_state_the_add_moved_aside_is_cleaned_and_published() {
    let root: PathBuf = fixture("prewarm-staged-by-the-add");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    // The copy carried the worktree's own build state, which the add moves aside in one rename.
    std::fs::create_dir_all(entry.to.join("debug")).expect("the copied build state");
    std::fs::write(entry.to.join("debug/copied"), b"the copy's state\n")
        .expect("a file of the copy");
    let git_directory: PathBuf = root.join("git-directory");
    let staged: Staged =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::stage_the_worktrees_own_state(
            entry.to.as_path(),
            Some(git_directory.as_path()),
            the_programs_write(),
        )
        .expect("the state is moved aside");
    let Staged::Staged(staged_in) = staged else {
        panic!("the state is moved aside");
    };
    assert!(
        !entry.to.exists(),
        "the worktree's build directory is out of the way before the add answers"
    );
    assert_eq!(
        staged_in,
        staging_of(entry.to.as_path()),
        "the state waits beside the build directory it was taken from"
    );
    assert!(!entry.to.exists(), "and out of the build directory itself");
    let working: PrewarmEntry = PrewarmEntry {
        staged_in: Some(staged_in.clone()),
        from: None,
        ..entry.clone()
    };
    let cargo: PathBuf = root.join("cargo");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        cargo.as_path(),
        b"#!/bin/sh\nexit 0\n",
    );
    let fill: Fill = Fill {
        cargo,
        limits: ToolLimits {
            window: std::time::Duration::from_millis(500),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: std::time::Duration::from_secs(5),
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: None,
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
    let filled: Filled =
        fill_one_in_a_control(&fill, &working).expect("the staged state is cleaned and published");
    assert_eq!(filled, Filled::Published);
    assert!(
        entry.to.join("debug/copied").is_file(),
        "the cleaned copy is published under the worktree's build directory name"
    );
    assert!(!staged_in.exists(), "and the staging name is given back");
    assert!(
        !monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged_in.as_path()).exists(),
        "with the marker that claimed it"
    );
    remove(root.as_path());
}

/// What:
///  A build that made the worktree's build directory while the filling ran keeps everything it made,
/// and the state the add moved aside is given back.
/// Why:
///   The filling only ever adds state a build would otherwise compile,
///  and it must never replace what a build made.
/// A staged entry is the one case where the state it would publish is slower to make than the build itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stageTheWorktreesOwnState(destination); mkdirSync(destination); expect(fillOne(fill, staged)).toBe('kept'); expect(staging).not.toExist()
/// ```
#[test]
fn a_build_that_got_there_first_keeps_its_own_and_the_staged_state_is_given_back() {
    let root: PathBuf = fixture("prewarm-staged-taken");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(entry.to.join("debug")).expect("the copied build state");
    let git_directory: PathBuf = root.join("git-directory");
    let Staged::Staged(staged_in) =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::stage_the_worktrees_own_state(
            entry.to.as_path(),
            Some(git_directory.as_path()),
            the_programs_write(),
        )
        .expect("the state is moved aside")
    else {
        panic!("the state is moved aside");
    };
    let staging: PathBuf = staged_in.clone();
    // A build got there first, in the second between the add's rename and this filling.
    std::fs::create_dir_all(entry.to.join("debug")).expect("the build's own directory");
    std::fs::write(entry.to.join("debug/built"), b"the build's own artifact\n")
        .expect("the build's file");
    let working: PrewarmEntry = PrewarmEntry {
        staged_in: Some(staged_in),
        from: None,
        ..entry.clone()
    };
    let filled: Filled = fill_one_in_a_control(&fill_of_nowhere(), &working)
        .expect("a directory a build made is kept");
    assert_eq!(filled, Filled::Kept);
    assert!(
        entry.to.join("debug/built").is_file(),
        "the build keeps what it made"
    );
    assert!(!staging.exists(), "the staged state is given back");
    remove(root.as_path());
}

/// What:
///  A staging name another writer holds is never renamed over or removed,
/// and the worktree says so instead of leaving state a build would trust wrongly.
/// Why:
///   The names are the job's by convention,
///  and only this job's own marker proves what stands there is its own;
/// anything else is somebody's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(staging); expect(stageTheWorktreesOwnState(destination)).toThrow(); expect(existsSync(destination)).toBe(true)
/// ```
#[test]
fn a_staging_name_another_writer_holds_is_never_renamed_over() {
    let root: PathBuf = fixture("prewarm-staged-taken-name");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.to.join("debug")).expect("the copied build state");
    let git_directory: PathBuf = root.join("git-directory");
    let staging: PathBuf = staging_of(entry.to.as_path());
    std::fs::create_dir_all(staging.as_path())
        .expect("somebody else\'s directory at the staging name");
    let refused: Result<Staged, String> =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::stage_the_worktrees_own_state(
            entry.to.as_path(),
            Some(git_directory.as_path()),
            the_programs_write(),
        );
    assert!(
        refused.is_err(),
        "a name this wrapper did not take is refused: {refused:?}"
    );
    assert!(
        entry.to.join("debug").is_dir(),
        "the copied state stays where it is"
    );
    remove(root.as_path());
}

/// What:
///  A worktree whose build directory is not there has nothing to move aside.
/// Why:
///   The plan asks this before it says the state is staged,
///  and a worktree that never had one must not be sent to the service for a clean of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stageTheWorktreesOwnState(missing)).toBe('nothing')
/// ```
#[test]
fn a_worktree_with_no_build_state_has_nothing_to_move_aside() {
    let root: PathBuf = fixture("prewarm-nothing-to-stage");
    let entry: PrewarmEntry = entry_of(root.as_path());
    let git_directory: PathBuf = root.join("git-directory");
    let staged: Staged =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::stage_the_worktrees_own_state(
            entry.to.as_path(),
            Some(git_directory.as_path()),
            the_programs_write(),
        )
        .expect("nothing is nothing");
    assert_eq!(staged, Staged::Nothing);
    assert!(
        !staging_of(entry.to.as_path()).exists(),
        "and no staging directory is made"
    );
    assert!(
        !git_directory.join("info/exclude").exists(),
        "and no exclude file is written for a worktree with nothing to stage"
    );
    remove(root.as_path());
}

/// What:
///  A build directory whose own folder is not there yet is still filled:
/// the folder Cargo's layout names before the hash is made before the marker and the staging copy beside it.
/// Why:
///  `build.build-dir` writes an external build directory as `<root>/<two characters>/<hash>`,
/// and a worktree that has never been built has neither,
/// so the marker the filling writes first was refused with `No such file or directory` and
///  nothing of the workspace was filled
///  (the binary suite's `package_repair::real_cargo_rebuilds_own_crates_with_an_external_build_directory`,
/// 2026-11-11).
/// What:
///  The repository's exclude file keeps its own lines when a staging name is named in it,
/// and naming them twice adds nothing.
/// Why:
///   The file is the person's,
///  so a write that replaced it would discard what they excluded by hand,
/// and two adds racing to name the same patterns must not lose each other's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(exclude, 'hand-written/\n'); excludeTheStagingNames(gitDir); excludeTheStagingNames(gitDir); expect(readFileSync(exclude)).toContain('hand-written/')
/// ```
#[test]
fn the_exclude_file_keeps_its_own_lines_and_names_the_staging_once() {
    let root: PathBuf = fixture("prewarm-exclude");
    let git_dir: PathBuf = root.join("git-directory");
    std::fs::create_dir_all(git_dir.join("info")).expect("the Git directory's info folder");
    std::fs::write(
        git_dir.join("info/exclude"),
        b"# a person's own line\nhand-written/\n",
    )
    .expect("the person's exclude file");
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::exclude_the_staging_names(
        git_dir.as_path(),
    )
    .expect("the patterns are named");
    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::exclude_the_staging_names(
        git_dir.as_path(),
    )
    .expect("naming them again is nothing");
    let named: String =
        std::fs::read_to_string(git_dir.join("info/exclude")).expect("the exclude file");
    assert!(
        named.contains("hand-written/"),
        "the person's own line stays: {named}"
    );
    assert_eq!(
        named
            .matches(
                monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_staged_state::EXCLUDED_STAGING_PATTERNS
                    [0]
            )
            .count(),
        1,
        "the pattern is named once: {named}"
    );
    remove(root.as_path());
}

#[test]
fn a_build_directory_beside_a_folder_that_is_not_there_yet_is_still_filled() {
    let root: PathBuf = fixture("prewarm-missing-folder");
    let mut entry: PrewarmEntry = entry_of(root.as_path());
    // The two characters Cargo's own layout puts above the hash.
    entry.to = root.join("worktree-build/6f/0123456789abcd");
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps"),
    )
    .expect("the source's dependency build");
    std::fs::write(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    let filled: Result<Filled, String> = fill_one_in_a_control(&fill_of_nowhere(), &entry);
    let Err(reason) = filled else {
        panic!("a clean that cannot run is reported: {filled:?}")
    };
    assert!(
        reason.starts_with("the copy of"),
        "the filing got as far as the clean, so the marker and the staging copy were made: {reason}"
    );
    assert!(!entry.to.exists(), "a clean that failed publishes nothing");
    remove(root.as_path());
}

/// What:
///  A filling whose source build directory disappeared while it copied retries later.
/// Why:
///  The hourly cleanup of the source build folders can take a workspace away between its build and a filling;
///  a failed record is scanned by nothing and would leave that workspace without build state for ever.
#[test]
fn a_filling_whose_source_disappeared_returns_to_the_queue() {
    let root: PathBuf = fixture("prewarm-source-disappeared");
    let entry: PrewarmEntry = built_workspace(root.as_path());
    register_the_worktree(root.as_path(), entry.root.as_path(), "source-disappeared");
    let item: WorkItem = item_for(root.as_path(), entry.root.as_path(), &entry);
    let source: PathBuf = entry.from.clone().expect("the source's build directory");
    remove(source.as_path());
    let verdict: Verdict =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            super::prewarm_awaiting_with(&item, &an_environment_of_this_process()),
        )
        .expect("the filling runs");
    let Verdict::Retry(reason) = verdict else {
        panic!("a missing source is retried, not failed: {verdict:?}");
    };
    assert!(
        reason.contains("No such file or directory"),
        "the retry keeps the operating system's reason: {reason}"
    );
    assert!(
        !entry.to.exists(),
        "nothing is published from a source that is gone"
    );
    remove(root.as_path());
}

/// What:
///  A staging copy is published under the build directory's name when nothing is there,
/// and a second publish over an existing directory answers that it was not published.
/// Why:
///   Two runs of the filling can overlap when a service restarts,
/// and the second must not replace the first,
/// nor the directory a build made.
#[test]
fn publishing_a_staging_copy_never_replaces_a_directory() {
    let root: PathBuf = fixture("prewarm-publish");
    let destination: PathBuf = root.join("build");
    let staged: PathBuf = staging_of(destination.as_path());
    std::fs::create_dir_all(staged.as_path()).expect("the staging copy");
    std::fs::write(staged.join("a-dependency-build"), b"dependency").expect("the file");
    assert_eq!(
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::publish(
            staged.as_path(),
            destination.as_path()
        ),
        Ok(true),
        "a directory nothing had is published"
    );
    assert_eq!(
        std::fs::read(destination.join("a-dependency-build")).expect("the published file"),
        b"dependency"
    );
    std::fs::create_dir_all(staged.as_path()).expect("a second staging copy");
    assert_eq!(
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::publish(
            staged.as_path(),
            destination.as_path()
        ),
        Ok(false),
        "a directory that exists is not replaced"
    );
    assert_eq!(
        std::fs::read(destination.join("a-dependency-build")).expect("the kept file"),
        b"dependency"
    );
    remove(root.as_path());
}

/// The Cargo this control builds its fixture with,
/// which the gate image provides.
fn cargo_on_the_search_path() -> PathBuf {
    let environment: RepairEnvironment = the_environment_of_this_process();
    return cargo_for(Path::new("/nonexistent"), &environment)
        .expect("this control needs cargo on the search path");
}

/// What:
///  The folder a fixture's own Cargo keeps its caches in:
/// a folder of the fixture's own,
/// made empty,
/// which holds no registry's index.
/// Why:
///   A Cargo left with this process's own home reads the crates.io index it cached there,
/// and a resolution then answers with whatever that registry held the day the index was fetched,
/// which made these two controls red on 2026-12-08 with `version 1.0.229 is yanked`,
/// for a crate no line of the fixture names (`--offline` reaches that cached index too).
///  `cargo(1)` says `$CARGO_HOME/registry/` holds a registry's cached index,
/// and the crates downloaded from it,
/// so a Cargo handed an empty home has no registry to ask,
/// and one that still named a registry dependency would fail by that dependency's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCargoHomeThatHoldsNoRegistry(root: string): string {
///   const home = join(root, 'cargo-home');
///   mkdirSync(home, { recursive: true });
///   return home;
/// }
/// ```
fn a_cargo_home_that_holds_no_registry(root: &Path) -> PathBuf {
    let home: PathBuf = root.join("cargo-home");
    std::fs::create_dir_all(home.as_path()).expect("the fixture's own Cargo home");
    // What: `home` is the folder just made, which the fixture's Cargo is handed as `CARGO_HOME`.
    // Why:  with no `registry/` folder under it, no registry index can answer a version a fixture asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return home;
    // ```
    return home;
}

/// The member the fixture's workspace builds,
/// which the filling must clean out of the copy.
const MEMBER: &str = "own";

/// What:
///  The crate the fixture's workspace depends on,
/// which the copy exists to carry and must keep,
/// and which stands in the fixture's own stand-in registry,
/// so no real registry holds it and none can withdraw it.
/// Why:
///   A version asked of a registry is a registry's to withdraw:
/// both of these controls were red in whole runs on 2026-12-08 with `version 1.0.229 is yanked`,
/// for a `serde = "1"` neither control needs for anything but a dependency build to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPENDENCY = 'carried_dependency';
/// ```
const DEPENDENCY: &str = "carried_dependency";

/// The folder beside a fixture's workspaces that stands in for the registry.
const VENDOR_FOLDER: &str = "vendor";

/// What:
///  One library of the fixture's stand-in registry:
///  its folder below `vendor`,
///  with the manifest,
///  the source and the checksum file a directory source asks for.
/// Why:
///  Cargo reads a directory source as it reads the registry:
///  the package it resolves bears the registry as its source,
///  so it is no local package,
///  and no network or registry index is asked
///  (`cargo(1)`,
///  source replacement).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vendoredLibrary(vendor: string, name: string, manifestExtra: string, source: string): void;
/// ```
fn a_vendored_library(
    vendor: &Path,
    name: &str,
    manifest_extra: &str,
    source: &str,
) {
    let folder: PathBuf = vendor.join(name);
    std::fs::create_dir_all(folder.join("src")).expect("the vendored library's folder");
    std::fs::write(
        folder.join("Cargo.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{manifest_extra}"),
    )
    .expect("the vendored manifest");
    std::fs::write(folder.join("src/lib.rs"), source).expect("the vendored source");
    // What: the checksum file of a directory source; no file is listed, so none is checked.
    // Why:  Cargo refuses a directory source without it.
    std::fs::write(
        folder.join(".cargo-checksum.json"),
        "{\"files\":{},\"package\":\"\"}",
    )
    .expect("the checksum file");
}

/// What:
///  Tell one workspace's Cargo to read the registry from the `vendor` folder.
/// Why:
///  The setting stands in the workspace,
///  so the filling's own Cargo runs read it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheRegistryFrom(workspace: string, vendor: string): void;
/// ```
fn read_the_registry_from(
    workspace: &Path,
    vendor: &Path,
) {
    std::fs::create_dir_all(workspace.join(".cargo")).expect("the Cargo settings folder");
    std::fs::write(
        workspace.join(".cargo/config.toml"),
        format!(
            "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"{}\"\n",
            vendor.display()
        ),
    )
    .expect("the Cargo settings");
}

/// What:
///  Write the one library the fixture's workspace depends on from the stand-in registry,
///  and answer the manifest line that names it.
/// Why:
///  The filling leaves the units of a local package out,
///  so the dependency the copy exists to carry has to come from a registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyFromTheRegistry(workspace: string): string;
/// ```
fn dependency_from_the_registry(workspace: &Path) -> String {
    let vendor: PathBuf = workspace
        .parent()
        .expect("a workspace below the fixture root")
        .join(VENDOR_FOLDER);
    a_vendored_library(
        vendor.as_path(),
        DEPENDENCY,
        "",
        "pub fn carried() -> &'static str { \"carried\" }\n",
    );
    read_the_registry_from(workspace, vendor.as_path());
    return format!("{DEPENDENCY} = \"0.1.0\"\n");
}

/// What:
///  The two Cargo settings the filling is checked under:
///  incremental compilation off,
/// which is what the container gate sets and what leaves a crate's fingerprint and dep-info alone,
///  and on,
/// which leaves a directory of its own per crate as well.
/// Why:
///   The first release of this control looked only where incremental compilation puts a crate's state,
/// so it passed on a host that has incremental on,
/// and failed in the gate's image,
/// which sets `CARGO_INCREMENTAL=0` (`bin/native-test-containerfile.ts`).
/// Both settings are checked here,
/// wherever this runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INCREMENTAL_SETTINGS = ['0', '1'];
/// ```
const INCREMENTAL_SETTINGS: &[&str] = &["0", "1"];

/// What:
///  Every entry of a build directory whose file name starts with `prefix`.
/// Why:
///   The promise is about a crate's artifacts,
/// not about the directory Cargo happens to keep them in:
/// a crate's fingerprint,
/// dep-info and incremental directory are all keyed by its name,
/// and which of them exist depends on settings this control does not own.
/// The walk is one pass over a stack and follows no link,
/// so a copy cannot lead it outside the directory it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesNamed(build: string, prefix: string): string[];
/// ```
fn entries_named(
    build: &Path,
    prefix: &str,
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![build.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(listing) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry in listing.flatten() {
            let path: PathBuf = entry.path();
            if entry.file_name().to_string_lossy().starts_with(prefix) {
                found.push(path.clone());
            }
            // A link is not followed, so the walk stays inside the build directory it was given.
            if entry
                .file_type()
                .is_ok_and(|kind: std::fs::FileType| return kind.is_dir())
            {
                pending.push(path);
            }
        }
    }
    found.sort();
    return found;
}

/// What:
///  A record naming one workspace is filled:
/// the copy is published under the worktree's build directory name,
/// the worktree's own crate is cleaned out of it,
/// the dependency builds it exists for are kept,
/// and the source checkout's build directory is untouched.
/// Why:
///   This is the whole guarantee of the change,
/// end to end and with a real Cargo:
/// the add stopped doing this work,
/// so the service's filling must do the same clean the add used to,
/// and it must never clean the source's own state,
/// which every other worktree of the repository shares.
/// Both incremental settings run,
/// because the gate's image turns incremental compilation off and a host has it on,
/// and the crate's state lives in different places under the two.
#[test]
fn the_filling_publishes_a_clean_copy_and_leaves_the_source_alone() {
    let own_prefix: String = format!("{MEMBER}-");
    for incremental in INCREMENTAL_SETTINGS {
        let root: PathBuf = fixture(format!("prewarm-filling-incremental-{incremental}").as_str());
        let workspace: PathBuf = root.join("worktree/package/own-ws");
        std::fs::create_dir_all(workspace.join("src")).expect("the workspace");
        // What: the workspace's one dependency, from the fixture's stand-in registry.
        // Why:  the build below must need no registry, so no version it resolves is a registry's to withdraw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dependency = dependencyFromTheRegistry(workspace);
        // ```
        let dependency: String = dependency_from_the_registry(workspace.as_path());
        let manifest: String = format!(
            "[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"{MEMBER}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{dependency}"
        );
        std::fs::write(workspace.join("Cargo.toml"), manifest).expect("the manifest");
        std::fs::write(
            workspace.join("src/lib.rs"),
            format!("pub fn {MEMBER}() -> &'static str {{ {DEPENDENCY}::carried() }}\n"),
        )
        .expect("the crate");
        let source_build: PathBuf = root.join("source-build");
        let cargo: PathBuf = cargo_on_the_search_path();
        // What: the fixture's own `CARGO_HOME`, which holds no registry index.
        // Why:  this build must pass with no registry able to answer, so no version it names may come from one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cargoHome = aCargoHomeThatHoldsNoRegistry(root);
        // ```
        let cargo_home: PathBuf = a_cargo_home_that_holds_no_registry(root.as_path());
        let mut command: std::process::Command = std::process::Command::new(cargo);
        command
            .args(["build", "--offline", "--quiet"])
            .current_dir(workspace.as_path())
            .env("CARGO_HOME", cargo_home.as_os_str())
            .env(BUILD_DIRECTORY_VARIABLE, source_build.as_os_str())
            .env(
                TARGET_DIRECTORY_VARIABLE,
                root.join("source-target").as_os_str(),
            )
            .env("CARGO_INCREMENTAL", incremental);
        // The fixture's build is waited for within `A_CARGO_RUN_IS_GIVEN_UP_AT`, so a Cargo that never answers costs this
        //  control one failure instead of the whole run.
        let built: std::process::Output =
            output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT)
                .expect("cargo runs within the bound this file gives it");
        assert!(
            built.status.success(),
            "the fixture builds with CARGO_INCREMENTAL={incremental}: {}",
            String::from_utf8_lossy(built.stderr.as_slice())
        );
        let destination_build: PathBuf = root.join("worktree-build");
        let entry: PrewarmEntry = PrewarmEntry {
            root: workspace.clone(),
            from: Some(source_build.clone()),
            to: destination_build.clone(),
            members: vec![String::from(MEMBER)],
            staged_in: None,
        };
        // The record names a worktree this repository registers, as the add's own record does.
        register_the_worktree(root.as_path(), workspace.as_path(), "own-ws");
        let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::item_of(
            root.as_path(),
            workspace.as_path(),
            std::slice::from_ref(&entry),
        )
        .expect("the record");
        let verdict: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            super::prewarm_awaiting_with(&item, &an_environment_of_this_process()),
        )
        .expect("the filling runs");
        assert_eq!(
            verdict,
            Verdict::Done,
            "the filling published the copy (CARGO_INCREMENTAL={incremental})"
        );
        assert!(
            !entries_named(source_build.as_path(), own_prefix.as_str()).is_empty(),
            "the source checkout's own crate is still built there (CARGO_INCREMENTAL={incremental})"
        );
        assert!(
            entries_named(destination_build.as_path(), own_prefix.as_str()).is_empty(),
            "the copy holds no artifact of the worktree's own crate (CARGO_INCREMENTAL={incremental}): {:?}",
            entries_named(destination_build.as_path(), own_prefix.as_str())
        );
        assert!(
            !entries_named(destination_build.as_path(), DEPENDENCY).is_empty(),
            "the copy keeps the dependency builds it exists for (CARGO_INCREMENTAL={incremental})"
        );
        assert!(
            !staging_of(destination_build.as_path()).exists(),
            "the staging directory is published and gone (CARGO_INCREMENTAL={incremental})"
        );
        remove(root.as_path());
    }
}

/// The lock file beside a workspace's root manifest.
const LOCK_FILE: &str = "Cargo.lock";

/// What:
///  Write the fixture workspace `entry_of` names,
/// and build it into the source build directory,
/// so the entry has state worth copying.
/// Why:
///  The two controls below need a workspace a real Cargo resolves,
/// and the copy exists only when the source holds dependency builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtWorkspace(root: Path): PrewarmEntry;
/// ```
fn built_workspace(root: &Path) -> PrewarmEntry {
    let named: PrewarmEntry = entry_of(root);
    let entry: PrewarmEntry = PrewarmEntry {
        members: vec![String::from(MEMBER)],
        ..named
    };
    std::fs::create_dir_all(entry.root.join("src")).expect("the workspace");
    // What: the workspace's one dependency, from the fixture's stand-in registry.
    // Why:  the build below must need no registry either, so this fixture carries its dependency as the one above does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dependency = dependencyFromTheRegistry(entry.root);
    // ```
    let dependency: String = dependency_from_the_registry(entry.root.as_path());
    let manifest: String = format!(
        "[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"{MEMBER}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{dependency}"
    );
    std::fs::write(entry.root.join("Cargo.toml"), manifest).expect("the manifest");
    std::fs::write(
        entry.root.join("src/lib.rs"),
        format!("pub fn {MEMBER}() -> &'static str {{ {DEPENDENCY}::carried() }}\n"),
    )
    .expect("the crate");
    let cargo: PathBuf = cargo_on_the_search_path();
    // What: the fixture's own `CARGO_HOME`, which holds no registry index.
    // Why:  the workspace this control builds must need no registry, as the one above must.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cargoHome = aCargoHomeThatHoldsNoRegistry(root);
    // ```
    let cargo_home: PathBuf = a_cargo_home_that_holds_no_registry(root);
    let mut command: std::process::Command = std::process::Command::new(cargo);
    command
        .args(["build", "--offline", "--quiet"])
        .current_dir(entry.root.as_path())
        .env("CARGO_HOME", cargo_home.as_os_str())
        .env(
            BUILD_DIRECTORY_VARIABLE,
            entry
                .from
                .as_ref()
                .expect("the source's build directory")
                .as_os_str(),
        )
        .env(
            TARGET_DIRECTORY_VARIABLE,
            root.join("source-target").as_os_str(),
        );
    // The workspace's build is waited for within `A_CARGO_RUN_IS_GIVEN_UP_AT`, so a Cargo that never answers costs this
    //  fixture one failure instead of the whole run.
    let built: std::process::Output =
        output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT)
            .expect("cargo runs within the bound this file gives it");
    assert!(
        built.status.success(),
        "the fixture builds: {}",
        String::from_utf8_lossy(built.stderr.as_slice())
    );
    return entry;
}

/// What:
///  The record of one worktree,
/// as the add writes it:
/// the repository's common directory,
/// the new worktree,
/// and the workspace it names.
/// Why:
///   The record's repository is the worktree root,
/// which the service resolves the toolchain's Cargo from,
/// and the entry says which workspace below it is filled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itemFor = (common, worktree, entry) => itemOf(common, worktree, [entry]);
/// ```
fn item_for(
    common: &Path,
    worktree: &Path,
    entry: &PrewarmEntry,
) -> WorkItem {
    return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::item_of(
        common,
        worktree,
        std::slice::from_ref(entry),
    )
    .expect("the record");
}

/// What:
///  The worktree's `Cargo.lock` is as checked out after the service's clean,
/// whether it was there and stale or absent,
/// when nothing else writes it.
/// Why:
///   `cargo clean` resolves the worktree's workspace even when it deletes only from directories of this job's own,
/// which rewrites a lock that no longer matches its manifest and creates one that is missing.
/// The add's own clean puts the lock back (`package_repair_cargo_lock.rs`),
/// and the service's clean runs after the add has returned,
/// so a lock it left rewritten would change a tracked file in the person's worktree behind their back.
/// The clean itself is given `--locked`,
/// the rewrite is asked for as a resolution of its own,
/// and the checked-out bytes go back over it.
#[test]
fn the_filling_puts_the_lock_back_as_checked_out() {
    // The two states a checked-out lock can be in.
    const LOCK_STATES: &[&str] = &["stale", "absent"];
    for &state in LOCK_STATES {
        let root: PathBuf = fixture(format!("prewarm-lock-{state}").as_str());
        let entry: PrewarmEntry = built_workspace(root.as_path());
        let lock: PathBuf = entry.root.join(LOCK_FILE);
        let checked_out: Option<Vec<u8>> = if state == "stale" {
            // A manifest that moved on and a lock that did not: the shape several locks in this repository have.
            let built: String =
                std::fs::read_to_string(lock.as_path()).expect("the lock the build wrote");
            let stale: String = built.replace(
                "name = \"own\"\nversion = \"0.1.0\"",
                "name = \"own\"\nversion = \"0.0.9\"",
            );
            std::fs::write(lock.as_path(), stale.as_bytes()).expect("the stale lock");
            Some(stale.into_bytes())
        } else {
            std::fs::remove_file(lock.as_path()).expect("a worktree with no lock");
            None
        };
        // The record names a worktree this repository registers, as the add's own record does.
        register_the_worktree(root.as_path(), entry.root.as_path(), "the-lock");
        let item: WorkItem = item_for(root.as_path(), entry.root.as_path(), &entry);
        let verdict: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            super::prewarm_awaiting_with(&item, &an_environment_of_this_process()),
        )
        .expect("the filling runs");
        assert_eq!(
            verdict,
            Verdict::Done,
            "the filling published the copy ({state})"
        );
        assert!(
            entry.to.exists(),
            "the copy reached the worktree's build directory name ({state})"
        );
        let after: Option<Vec<u8>> = std::fs::read(lock.as_path()).ok();
        let described: String = after.as_ref().map_or(String::from("no lock"), |bytes| {
            return format!("{} bytes", bytes.len());
        });
        assert_eq!(
            after.as_deref(),
            checked_out.as_deref(),
            "the worktree's {LOCK_FILE} is as checked out after the clean ({state}): {described}"
        );
        remove(root.as_path());
    }
}

/// What the clean's own resolution writes into the worktree's lock,
/// and what the person's own `cargo add` writes while that clean runs.
/// Why:
///   The filling's clean runs after the add returned,
/// so the two texts say which one stands in the file afterwards:
/// the person's must.
const THE_RESOLUTIONS_LOCK: &str = "# what the worktree resolution wrote";

/// The text the person's own write leaves,
/// which is never Cargo's rewrite.
const THE_PERSONS_LOCK: &str = "# what the person wrote instead";

/// What:
///  A stand-in Cargo for the controls about the lock:
/// its resolution writes Cargo's rewrite,
/// its first clean refuses the stale lock,
/// and its second clean has the person's own write land while it runs.
/// Why:
///   The sequence is the whole rule:
/// a clean that refuses starts no write,
/// the resolution is what writes the lock,
/// and the clean that runs afterwards cannot write it.
/// None of that needs a real Cargo,
/// and a stand-in makes a person's write land at a known moment inside the clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = standIn({ metadata: resolutionsLock, refusesOnce: true, thenPersonWrites: personsLock });
/// ```
fn cargo_that_takes_the_persons_lock_as_it_runs(root: &Path) -> PathBuf {
    let record: PathBuf = root.join("cargo-record");
    let program: PathBuf = root.join("cargo-that-resolves");
    let body: String = format!(
        "#!/bin/sh\necho \"$*\" >> '{record}'\nif [ \"$1\" = metadata ]; then\n  case \"$*\" in *--locked*) exit 101 ;; esac\n  printf '%s' '{resolved}' > Cargo.lock\n  exit 0\nfi\nif [ ! -e refused-once ]; then\n  : > refused-once\n  echo 'error: cannot update the lock file because --locked was passed to prevent this' >&2\n  exit 101\nfi\nprintf '%s' '{persons}' > Cargo.lock\nexit 0\n",
        record = record.display(),
        resolved = THE_RESOLUTIONS_LOCK,
        persons = THE_PERSONS_LOCK,
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        body.as_bytes(),
    );
    return program;
}

/// The lines a stand-in Cargo recorded.
fn recorded(record: &Path) -> Vec<String> {
    return std::fs::read_to_string(record)
        .map(|text: String| {
            return text.lines().map(str::to_owned).collect();
        })
        .unwrap_or_default();
}

/// What:
///  A lock the person writes while the filling's clean runs,
///  stale before or not there at all,
///  is left exactly as they wrote it,
/// and the copy is still filled and published.
/// Why:
///   This clean runs after the add returned,
/// so the person is working in the worktree and a write standing there when the clean ends may be theirs,
/// and replacing it or removing it would discard a file they wrote.
/// The clean is `--locked` and the resolution is a step of its own,
/// so the file is only ever put back over bytes that resolution wrote.
#[test]
fn a_lock_the_person_writes_while_a_clean_runs_is_left_exactly_as_they_wrote_it() {
    // The two states the checked-out worktree can be in when the person starts.
    const LOCK_STATES: &[&str] = &["stale", "absent"];
    for &state in LOCK_STATES {
        let root: PathBuf = fixture(format!("prewarm-person-lock-{state}").as_str());
        let entry: PrewarmEntry = entry_of(root.as_path());
        std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
        std::fs::create_dir_all(
            entry
                .from
                .as_ref()
                .expect("the source's build directory")
                .join("debug/deps"),
        )
        .expect("the source's dependency build");
        std::fs::write(
            entry
                .from
                .as_ref()
                .expect("the source's build directory")
                .join("debug/deps/libserde.rlib"),
            b"a dependency build",
        )
        .expect("the dependency");
        let lock: PathBuf = entry.root.join(LOCK_FILE);
        if state == "stale" {
            std::fs::write(
                lock.as_path(),
                b"# a lock that no longer matches its manifest\n",
            )
            .expect("the checked-out lock");
        }
        let program: PathBuf = cargo_that_takes_the_persons_lock_as_it_runs(root.as_path());
        let fill: Fill = Fill {
            cargo: program,
            limits: ToolLimits {
                window: std::time::Duration::from_secs(5),
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: std::time::Duration::from_secs(5),
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
            kept_in: Some(root.join("git-dir")),
            write: the_programs_write(),
            encode: the_programs_encoder(),
            copy: the_programs_copy(),
        };
        let filled: Filled = fill_one_in_a_control(&fill, &entry).expect("the copy is filled");
        assert_eq!(
            filled,
            Filled::Published,
            "the copy is published under the worktree's build directory name ({state})"
        );
        let after: Option<Vec<u8>> = std::fs::read(lock.as_path()).ok();
        assert_eq!(
            after.as_deref(),
            Some(THE_PERSONS_LOCK.as_bytes()),
            "the person's own lock is exactly what stands there ({state})"
        );
        let lines: Vec<String> = recorded(root.join("cargo-record").as_path());
        assert_eq!(
            lines.len(),
            4,
            "the question of the path packages, a refused clean, the resolution, and the clean that runs ({state}): {lines:?}"
        );
        assert!(
            lines[0].starts_with("metadata ")
                && lines[1].starts_with("clean ")
                && lines[2].starts_with("metadata ")
                && lines[3].starts_with("clean "),
            "the lock is resolved between the two cleans ({state}): {lines:?}"
        );
        assert!(
            lines[1].contains("--locked") && lines[3].contains("--locked"),
            "neither clean may write the lock ({state}): {lines:?}"
        );
        remove(root.as_path());
    }
}

/// What:
///  A lock that still matches its manifest costs no resolution and is never written.
/// Why:
///   Most worktrees have a lock Cargo agrees with,
/// and asking for a resolution there would start a second Cargo for nothing;
/// the clean alone runs,
/// with `--locked`,
///  so the person's file is not opened for writing at all.
#[test]
fn a_lock_that_is_current_costs_no_resolution_and_is_never_written() {
    let root: PathBuf = fixture("prewarm-lock-current");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps"),
    )
    .expect("the source's dependency build");
    std::fs::write(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    let lock: PathBuf = entry.root.join(LOCK_FILE);
    std::fs::write(lock.as_path(), THE_RESOLUTIONS_LOCK.as_bytes())
        .expect("a lock the clean agrees with");
    let record: PathBuf = root.join("cargo-record");
    let program: PathBuf = root.join("cargo-that-cleans-once");
    let body: String = format!(
        "#!/bin/sh\necho \"$*\" >> '{record}'\nexit 0\n",
        record = record.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        body.as_bytes(),
    );
    let fill: Fill = Fill {
        cargo: program,
        limits: ToolLimits {
            window: std::time::Duration::from_secs(5),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: std::time::Duration::from_secs(5),
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: Some(root.join("git-dir")),
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
    let filled: Filled = fill_one_in_a_control(&fill, &entry).expect("the copy is filled");
    assert_eq!(
        filled,
        Filled::Published,
        "the copy is published under the worktree's build directory name"
    );
    assert_eq!(
        std::fs::read(lock.as_path()).ok().as_deref(),
        Some(THE_RESOLUTIONS_LOCK.as_bytes()),
        "a current lock is left exactly as it was"
    );
    let lines: Vec<String> = recorded(record.as_path());
    assert_eq!(
        lines.len(),
        2,
        "the question of the path packages, one clean and no resolution: {lines:?}"
    );
    assert!(
        lines[0].starts_with("metadata ") && lines[0].contains("--locked"),
        "the question never writes the lock: {lines:?}"
    );
    assert!(
        lines[1].starts_with("clean ") && lines[1].contains("--locked"),
        "the clean runs with the lock held still: {lines:?}"
    );
    remove(root.as_path());
}

/// A Cargo that succeeds without deleting anything,
/// for a control that is not about the clean.
fn cargo_that_succeeds(root: &Path) -> PathBuf {
    let program: PathBuf = root.join("cargo-that-succeeds");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        b"#!/bin/sh\nexit 0\n",
    );
    return program;
}

/// What:
///  A directory at the staging name that this filling did not make,
/// and a file at the marker name that is not this job's,
/// are never removed,
/// and the worktree is filled anyway.
/// Why:
///   The staging and marker names are this job's by convention,
///   not by proof:
/// only the text this job writes at the marker name says a directory there is its own leftover.
/// Anything else at those names is somebody's work,
/// which "never discard user data" forbids deleting,
/// so the filling stages under a name of its own and leaves what it found alone.
#[test]
fn a_directory_at_the_staging_name_that_this_job_did_not_make_is_never_removed() {
    // What a stranger leaves at each of the two names.
    const STRANGERS: &[&str] = &["staging", "marker"];
    for &stranger in STRANGERS {
        let root: PathBuf = fixture(format!("prewarm-stranger-{stranger}").as_str());
        let entry: PrewarmEntry = entry_of(root.as_path());
        std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
        std::fs::create_dir_all(
            entry
                .from
                .as_ref()
                .expect("the source's build directory")
                .join("debug/deps"),
        )
        .expect("the source's dependency build");
        std::fs::write(
            entry
                .from
                .as_ref()
                .expect("the source's build directory")
                .join("debug/deps/libserde.rlib"),
            b"a dependency build",
        )
        .expect("the dependency");
        let staged: PathBuf = staging_of(entry.to.as_path());
        std::fs::create_dir_all(staged.join("keep-me"))
            .expect("a directory this filling did not make");
        std::fs::write(staged.join("keep-me/a-file"), b"someone's work").expect("the file");
        let marker: PathBuf =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path());
        if stranger == "marker" {
            // A file at the marker name that does not hold this job's text claims nothing.
            std::fs::write(marker.as_path(), b"a person's own note")
                .expect("a file this filling did not make");
        }
        let fill: Fill = Fill {
            cargo: cargo_that_succeeds(root.as_path()),
            limits: ToolLimits {
                window: std::time::Duration::from_secs(5),
                // The program's own window for a tool whose connection is open.
                connected_window: std::time::Duration::from_millis(150_000),
                ceiling: std::time::Duration::from_secs(5),
                notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                start: A_START_NO_CONTROL_REACHES,
                notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
            },
            kept_in: None,
            write: the_programs_write(),
            encode: the_programs_encoder(),
            copy: the_programs_copy(),
        };
        let filled: Filled = fill_one_in_a_control(&fill, &entry).expect("the worktree is filled");
        assert_eq!(
            filled,
            Filled::Published,
            "the copy is published under the worktree's build directory name ({stranger})"
        );
        assert_eq!(
            std::fs::read(staged.join("keep-me/a-file"))
                .expect("the file this filling did not make is still there"),
            b"someone's work"
        );
        assert_eq!(
            std::fs::read(marker.as_path()).unwrap_or_default(),
            if stranger == "marker" {
                b"a person's own note".to_vec()
            } else {
                Vec::new()
            },
            "a file this filling did not make is never removed ({stranger})"
        );
        remove(root.as_path());
    }
}

/// What:
///  A successful filling leaves no directory of its own beside the build directory it fills.
/// Why:
///   The clean is given a target directory of this job's own,
/// so it deletes nothing from the worktree's target directory,
/// and that directory is this job's to remove when the filling ends.
/// A published filling that kept it would leave one behind for every build directory it ever fills.
#[test]
fn a_published_filling_leaves_no_target_directory_of_its_own() {
    let root: PathBuf = fixture("prewarm-target-given-back");
    let entry: PrewarmEntry = entry_of(root.as_path());
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps"),
    )
    .expect("the source's dependency build");
    std::fs::write(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    // A clean that makes the target directory it is given, as a real Cargo does.
    let program: PathBuf = root.join("cargo-that-cleans");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        b"#!/bin/sh\nmkdir --parents \"$CARGO_TARGET_DIR/debug\"\necho cleaned > \"$CARGO_TARGET_DIR/debug/state\"\nexit 0\n",
    );
    let fill: Fill = Fill {
        cargo: program,
        limits: ToolLimits {
            window: std::time::Duration::from_secs(5),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: std::time::Duration::from_secs(5),
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: None,
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
    let filled: Filled =
        fill_one_in_a_control(&fill, &entry).expect("the copy is cleaned and published");
    assert_eq!(
        filled,
        Filled::Published,
        "the copy is published under the worktree's build directory name"
    );
    let staged: PathBuf = staging_of(entry.to.as_path());
    assert!(
        !monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::target_of(staged.as_path()).exists(),
        "the clean's target directory {} is left behind",
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::target_of(staged.as_path()).display()
    );
    assert!(
        entry.to.exists(),
        "the published copy is the worktree's build directory"
    );
    remove(root.as_path());
}

/// What:
///  A worktree's build directory that sits below a directory nothing has made yet is filled:
///  the filling makes the directory the destination and its staging name live in,
///  and publishes the copy there.
/// Why:
///  Cargo keys an external build directory by the workspace's path,
///  and the name it keys it by is two levels below the root the person's configuration names:
///  `build-dir = "~/build/{workspace-path-hash}"` resolves to `~/build/8d/0e503e8832e433`,
///  as the record of a wrapped add names it.
///  Neither level exists before the first build of a new worktree,
///  and the marker that claims the staging name sits beside the destination,
///  so a filling that took its names first failed writing that marker with `ENOENT` and filled nothing
///  (`real_cargo_rebuilds_own_crates_with_an_external_build_directory`,
///  binary tier).
#[test]
fn a_build_directory_below_directories_that_do_not_exist_yet_is_filled() {
    let root: PathBuf = fixture("prewarm-missing-parent");
    let named: PrewarmEntry = entry_of(root.as_path());
    // The shape Cargo resolves an external build directory to, and the source's own build directory beside it.
    let entry: PrewarmEntry = PrewarmEntry {
        to: root.join("cargo-build/8d/0e503e8832e433"),
        ..named
    };
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps"),
    )
    .expect("the source's dependency build");
    std::fs::write(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    std::fs::create_dir_all(root.join("cargo-build"))
        .expect("the root the person's configuration names");
    assert!(
        !entry
            .to
            .parent()
            .expect("the destination has a directory")
            .exists(),
        "the destination's own directory is not there before the filling"
    );
    let fill: Fill = Fill {
        cargo: cargo_that_succeeds(root.as_path()),
        limits: ToolLimits {
            window: std::time::Duration::from_secs(5),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: std::time::Duration::from_secs(5),
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: None,
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
    let filled: Filled = fill_one_in_a_control(&fill, &entry).expect("the worktree is filled");
    assert_eq!(
        filled,
        Filled::Published,
        "the copy is published under the worktree's build directory name"
    );
    assert_eq!(
        std::fs::read(entry.to.join("debug/deps/libserde.rlib")).expect("the published copy"),
        b"a dependency build"
    );
    assert!(
        !staging_of(entry.to.as_path()).exists(),
        "the staging directory is published and gone"
    );
    remove(root.as_path());
}

/// What:
///  The environment this control's own process has,
///  built by the one builder the program uses.
/// Why:
///  These two controls fill a copy with the real Cargo the process finds,
///  and the repair library reads no environment itself,
///  so the value comes from the builder that reads the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEnvironmentOfThisProcess = () => theEnvironmentOfThisProcess();
/// ```
fn an_environment_of_this_process() -> RepairEnvironment {
    return the_environment_of_this_process();
}

/// An environment with nothing on its search path,
/// as the service's own may have,
/// and short bounds so a control never waits.
fn an_environment_with_no_programs() -> RepairEnvironment {
    return RepairEnvironment {
        search_path: None,
        quiet_window: std::time::Duration::from_millis(200),
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: std::time::Duration::from_secs(5),
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 1,
        cargo_build_environment_is_set: false,
        last_folder_searched_for_a_manifest_above: None,
        start_directory: Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    };
}

/// What:
///  A worktree's own link to the toolchain's Cargo is found from the worktree root,
/// whatever workspace the record's first entry names.
/// Why:
///   The link sits at the worktree's root,
///   which the toolchain repair names `TOOLCHAIN_BIN`
///   (`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_names_and_bounds.rs`),
/// and a record's workspaces can be nested anywhere below it,
/// so a lookup at the first workspace's root finds no link and fails the whole filling.
#[test]
fn the_worktrees_own_cargo_link_is_found_from_the_worktree_root_for_a_nested_workspace() {
    let root: PathBuf = fixture("prewarm-own-cargo-link");
    let worktree: PathBuf = root.join("worktree");
    let nested: PathBuf = worktree.join("package/example");
    std::fs::create_dir_all(nested.as_path()).expect("a workspace below the worktree root");
    let own: PathBuf = worktree.join(".cache/chromapm-bin/cargo");
    std::fs::create_dir_all(own.parent().expect("the link has a directory"))
        .expect("the toolchain directory");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        own.as_path(),
        b"#!/bin/sh\nexit 0\n",
    );
    let destination_build: PathBuf = root.join("worktree-build");
    // A build got there first, so nothing is cloned or cleaned and only the lookup is under test.
    std::fs::create_dir_all(destination_build.as_path()).expect("a build directory a build made");
    let entry: PrewarmEntry = PrewarmEntry {
        root: nested.clone(),
        from: Some(root.join("source-build")),
        to: destination_build,
        members: vec![String::from(MEMBER)],
        staged_in: None,
    };
    // The record names a worktree this repository registers, as the add's own record does.
    register_the_worktree(root.as_path(), worktree.as_path(), "nested");
    let item: WorkItem = item_for(root.as_path(), worktree.as_path(), &entry);
    let verdict: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        super::prewarm_awaiting_with(&item, &an_environment_with_no_programs()),
    )
    .expect("the filling runs");
    assert_eq!(
        verdict,
        Verdict::Done,
        "the worktree's own Cargo link is found from the worktree root"
    );
    remove(root.as_path());
}

/// The deadline one control gives a filling whose whole work is a fixture's clone and a stand-in Cargo,
/// so a filling that waits on something it must not wait on fails here instead of holding the suite.
const FILLING_DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);

/// What:
///  Make a named pipe at `path`.
/// Why:
///   A named pipe is the one foreign object whose plain open waits for a writer that may never come,
///   which is what the filling must never do at a name anyone can write.
fn named_pipe_at(path: &Path) {
    /// The bytes of a pathname,
    /// for the C interface.
    use std::os::unix::ffi::OsStrExt as _;
    let named: std::ffi::CString = std::ffi::CString::new(path.as_os_str().as_bytes())
        .expect("a fixture path holds no NUL byte");
    // SAFETY: the string is NUL-terminated and outlives the call, and the name is a fresh path in the fixture.
    let made: libc::c_int = unsafe { libc::mkfifo(named.as_ptr(), 0o600) };
    assert_eq!(
        made,
        0,
        "make a named pipe at {}: {}",
        path.display(),
        std::io::Error::last_os_error()
    );
}

/// What:
///  An entry whose source build directory holds one dependency build,
///  so a clone has something to copy,
///  and whose workspace exists,
///  so the clean has a directory to run in.
/// Why:
///   The controls below are about a name beside the destination,
/// and neither of them reads a manifest.
fn an_entry_with_a_source_build(root: &Path) -> PrewarmEntry {
    let entry: PrewarmEntry = entry_of(root);
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    std::fs::create_dir_all(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps"),
    )
    .expect("the source's dependency build");
    std::fs::write(
        entry
            .from
            .as_ref()
            .expect("the source's build directory")
            .join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    return entry;
}

/// What:
///  A named pipe at the marker name,
///  which this filling did not make,
///  never holds the filling:
///  the copy is published under names of this run's own and the pipe stays where it is.
/// Why:
///   The marker name is this job's by convention,
/// and anyone can put anything there.
/// A reader-less pipe blocks a plain read inside `open` for ever,
/// so one foreign object at that name would hold the service's filling with no end
/// (the owner's "nothing should ever wait forever or indefinitely"),
/// and the worktree would keep waiting for a build directory nothing fills.
#[test]
fn a_named_pipe_at_the_marker_name_never_holds_the_filling() {
    let root: PathBuf = fixture("prewarm-marker-pipe");
    let entry: PrewarmEntry = an_entry_with_a_source_build(root.as_path());
    let staged: PathBuf = staging_of(entry.to.as_path());
    let marker: PathBuf =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path());
    named_pipe_at(marker.as_path());
    let covered: PathBuf = root.clone();
    let waiting: Option<Result<Filled, String>> =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at(
            FILLING_DEADLINE,
            move || {
                let fill: Fill = Fill {
                    cargo: cargo_that_succeeds(root.as_path()),
                    limits: ToolLimits {
                        window: std::time::Duration::from_secs(5),
                        // The program's own window for a tool whose connection is open.
                        connected_window: std::time::Duration::from_millis(150_000),
                        ceiling: FILLING_DEADLINE,
                        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
                        start: A_START_NO_CONTROL_REACHES,
                        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
                    },
                    kept_in: None,
                    write: the_programs_write(),
                    encode: the_programs_encoder(),
                    copy: the_programs_copy(),
                };
                return fill_one_in_a_control(&fill, &entry);
            },
        );
    let filled: Result<Filled, String> =
        waiting.expect("the filling must not wait on a named pipe at the marker name");
    assert_eq!(
        filled,
        Ok(Filled::Published),
        "the copy is published under names of this run's own"
    );
    assert!(
        marker.exists(),
        "the named pipe this filling did not make is left where it is"
    );
    remove(covered.as_path());
}

/// What:
///  A file that another command writes at the marker name,
///  after this filling has looked at the name and before it publishes its own marker there,
///  is never removed,
///  and the worktree is filled under names of this run's own.
/// Why:
///   The filling looks at the three usual names once and then claims the marker by an exclusive write,
/// and another command can create that name in between.
/// An exclusive write that answers "it is there already" proves only that somebody's file is there,
/// never that this run's is,
/// so removing it would delete a file this job never wrote
/// ("never discard user data").
#[test]
fn a_file_that_wins_the_race_to_the_marker_name_is_never_removed() {
    /// What the other command writes at the marker name.
    const ANOTHER_COMMANDS_FILE: &[u8] = b"a person's own note";
    let root: PathBuf = fixture("prewarm-marker-race");
    let entry: PrewarmEntry = an_entry_with_a_source_build(root.as_path());
    let staged: PathBuf = staging_of(entry.to.as_path());
    let marker: PathBuf =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(staged.as_path());
    let planted: PathBuf = marker.clone();
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            std::fs::write(planted.as_path(), ANOTHER_COMMANDS_FILE)?;
            return Ok(());
        }));
    });
    let covered: PathBuf = root.clone();
    let fill: Fill = Fill {
        cargo: cargo_that_succeeds(root.as_path()),
        limits: ToolLimits {
            window: std::time::Duration::from_secs(5),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: FILLING_DEADLINE,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: None,
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
    let filled: Result<Filled, String> = fill_one_in_a_control(&fill, &entry);
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = None;
    });
    assert_eq!(
        filled,
        Ok(Filled::Published),
        "the worktree is filled under names of this run's own"
    );
    assert_eq!(
        std::fs::read(marker.as_path()).expect("the other command's file"),
        ANOTHER_COMMANDS_FILE,
        "a file this filling did not write is never removed"
    );
    remove(covered.as_path());
}

/// What:
///  A clean stopped because Cargo refused the lock names the lock's own command,
///  the workspace and the clean the add would have run,
///  and a clean stopped for any other reason says only what the tool said.
/// Why:
///   The remedy is chosen from Cargo's own words,
/// and a later Cargo that stops naming the lock there would send every lock refusal to the generic
/// sentence without anything failing,
/// so which words take which branch is pinned here.
#[test]
fn a_stopped_clean_names_the_lock_command_only_when_cargo_named_the_lock() {
    let root: PathBuf = fixture("prewarm-remedy-branches");
    let entry: PrewarmEntry = entry_of(root.as_path());
    // What Cargo prints for a lock it would have had to change, measured on this host.
    let cargo_refusal: String = format!(
        "error: cannot update the lock file {}/{LOCK_FILE} because --locked was passed to prevent this",
        entry.root.display()
    );
    let remedy: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::what_to_do_next(
        &entry,
        cargo_refusal.as_str(),
    );
    let own_clean: String = manual_command(entry.root.as_path(), entry.members.as_slice());
    assert!(
        remedy.contains("cargo update --offline --workspace"),
        "the remedy names the lock's own command: {remedy}"
    );
    assert!(
        remedy.contains(entry.root.to_string_lossy().as_ref()),
        "the remedy names the workspace whose lock it is: {remedy}"
    );
    assert!(
        remedy.contains(own_clean.as_str()),
        "the remedy names the clean the add would have run ({own_clean}): {remedy}"
    );
    let elsewhere: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::what_to_do_next(
        &entry,
        "a program that is not there",
    );
    assert!(
        !elsewhere.contains("cargo update"),
        "a failure that names no lock is not answered with one: {elsewhere}"
    );
    assert!(
        !elsewhere.contains(own_clean.as_str()),
        "a failure that names no lock is not answered with the clean: {elsewhere}"
    );
    assert!(
        elsewhere.contains("the next add fills the copy"),
        "a failure that names no lock still says the copy is filled next time: {elsewhere}"
    );
    remove(root.as_path());
}

/// What:
///  A repository with one linked worktree,
///  and the prewarm record the add of that worktree queues.
/// Why:
///  The two controls below share it,
///  one draining it after a removal took the worktree and the other as it stands,
///  so the first cannot pass by filling nothing.
struct APrewarmedWorktree {
    /// The fixture root,
    /// removed at the end.
    root: PathBuf,
    /// The checkout that registered the worktree,
    /// which is where the command that removes it runs.
    repository: PathBuf,
    /// The linked worktree the record names.
    worktree: PathBuf,
    /// The one workspace the record fills.
    entry: PrewarmEntry,
    /// The record,
    /// as the add queues it.
    item: WorkItem,
}

/// What:
///  Build the scene the two controls below share:
///  a fixture repository with one linked worktree,
///  a stand-in Cargo on the service's own search path,
///  and the prewarm record the add of that worktree queues.
/// Why:
///   The proof this job makes is about a registration Git itself wrote,
///  so the worktree is added by real Git rather than by a hand-written registration file,
///  and the record is the one `item_of` writes for it.
///  The destination sits inside the worktree,
///  which is where a worktree's own build directory stands under the default layout,
///  so the folder a removal frees is the folder a filling would make again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = (name) => { const root = fixture(name); const repository = repositoryAt(root, 'repository'); git(repository, ['worktree', 'add', '--quiet', '--detach', '../worktree']); const entry = { root: join(worktree, 'package/example'), from: join(root, 'source-build'), to: join(worktree, 'target'), members: ['own'], stagedIn: undefined }; return { root, repository, worktree, entry, item: itemOf(join(repository, '.git'), worktree, [entry]) }; };
/// ```
fn a_prewarmed_worktree(name: &str) -> APrewarmedWorktree {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(
        root.as_path(),
        "repository",
    );
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repository.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../worktree"],
    );
    let worktree: PathBuf =
        std::fs::canonicalize(root.join("worktree")).expect("the worktree Git registered");
    let entry: PrewarmEntry = PrewarmEntry {
        root: worktree.join("package/example"),
        from: Some(root.join("source-build")),
        to: worktree.join("target"),
        members: vec![String::from(MEMBER)],
        staged_in: None,
    };
    let source: &Path = entry.from.as_deref().expect("the source's build directory");
    std::fs::create_dir_all(source.join("debug/deps")).expect("the source's dependency build");
    std::fs::write(
        source.join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace the clean runs in");
    // The stand-in Cargo the service's own search path holds, so a refusal this control reads is the proof's and never
    //  a program the service could not find.
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("the service's own search path");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        bin.join("cargo").as_path(),
        b"#!/bin/sh\nexit 0\n",
    );
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::item_of(
        repository.join(".git").as_path(),
        worktree.as_path(),
        std::slice::from_ref(&entry),
    )
    .expect("the record");
    return APrewarmedWorktree {
        root,
        repository,
        worktree,
        entry,
        item,
    };
}

/// What:
///  The environment the service runs this job in:
///  its own search path with the stand-in Cargo on it,
///  and bounds short enough that a control never waits.
/// Why:
///   A service is a user unit of another session,
///  so the program is the one its own path holds and not the worktree's link,
///  and the bounds are the control's rather than the service's hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = (root) => ({ searchPath: join(root, 'bin'), quietWindow: 200, ceiling: 5000, workers: 1, startDirectory: root });
/// ```
fn the_services_environment(root: &Path) -> RepairEnvironment {
    return RepairEnvironment {
        search_path: Some(root.join("bin").into_os_string()),
        quiet_window: std::time::Duration::from_millis(200),
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: std::time::Duration::from_secs(5),
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 1,
        cargo_build_environment_is_set: false,
        last_folder_searched_for_a_manifest_above: None,
        start_directory: Ok(root.to_path_buf()),
    };
}

/// What:
///  A prewarm whose worktree was removed between the queue and the drain writes nothing under that path:
///  the build directory the record names is absent afterwards,
///  and so is the worktree folder the removal freed.
/// Why:
///   A record outlives the worktree it was written for,
///  and the filling made the destination's own directory before it read anything about the worktree,
///  which put the folder back at the name a removal had freed (issue 6298).
///  The name is read from the filesystem and not from the job's own answer,
///  because an answer that filled nothing would pass every assertion about what the job said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = aPrewarmedWorktree('prewarm-worktree-removed'); git(scene.repository, ['worktree', 'remove', '--force', scene.worktree]); const verdict = prewarmAwaitingWith(scene.item, environment); expect(verdict.skipped).toBeTruthy(); expect(existsSync(scene.entry.to)).toBe(false); expect(existsSync(scene.worktree)).toBe(false);
/// ```
#[test]
fn a_prewarm_whose_worktree_was_removed_before_the_drain_leaves_its_name_absent() {
    let scene: APrewarmedWorktree = a_prewarmed_worktree("prewarm-worktree-removed");
    let named: String = scene.worktree.display().to_string();
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        scene.repository.as_path(),
        &["worktree", "remove", "--force", named.as_str()],
    );
    assert!(
        !scene.worktree.exists(),
        "the removal took the worktree and its build directory"
    );
    let verdict: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        super::prewarm_awaiting_with(&scene.item, &the_services_environment(scene.root.as_path())),
    )
    .expect("the job answers");
    assert!(
        !scene.entry.to.exists(),
        "nothing is published under the name the record carries: {verdict:?}"
    );
    assert!(
        !scene.worktree.exists(),
        "and the folder the removal freed is not made again: {verdict:?}"
    );
    let Verdict::Skipped(reason) = verdict else {
        panic!("a worktree this repository no longer registers is refused: {verdict:?}");
    };
    assert!(
        reason.contains(named.as_str()),
        "the refusal names the worktree the record carries: {reason}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A copy a removal keeps paused gives up at its bound,
///  and one whose removal lets go is told to go on.
/// Why:
///  A removal a person stopped keeps its hold for as long as it stands,
///  so a pause without a bound would keep the filling and its worktree's turn for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removal = lockExclusively(record); expect(await waitWhilePaused(record, bound)).toBe(false); expect(elapsed).toBeGreaterThanOrEqual(bound); removal.close(); expect(await waitWhilePaused(record, bound)).toBe(true);
/// ```
#[test]
fn a_copy_a_removal_keeps_paused_gives_up_at_its_bound_and_goes_on_once_let_go() {
    let folder: PathBuf = fixture("prewarm-pause-bound");
    let record: PathBuf = folder.join("claimed-record");
    std::fs::write(record.as_path(), b"a claimed record").expect("the record is written");
    let removal: std::fs::File =
        std::fs::File::open(record.as_path()).expect("the removal opens the record");
    removal.lock().expect("the removal holds the record");
    let copy: std::fs::File =
        std::fs::File::open(record.as_path()).expect("the copy opens the record");
    // Four looks of the pause: long enough that the wait itself is seen, short enough for a unit test.
    let bound: Duration = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_pause_for_a_removal::COPY_PAUSED_LOOK_PAUSE.saturating_mul(4);
    let began: std::time::Instant = std::time::Instant::now();
    let while_held: bool = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        wait_while_a_removal_pauses_the_copy(Some(&copy), bound),
    )
    .expect("the wait answers");
    let waited: Duration = began.elapsed();
    assert!(
        !while_held,
        "a hold that stands past the bound ends the wait"
    );
    assert!(
        waited >= bound,
        "the copy waited the whole bound of {bound:?}: {waited:?}"
    );
    drop(removal);
    let once_let_go: bool = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        wait_while_a_removal_pauses_the_copy(Some(&copy), Duration::ZERO),
    )
    .expect("the wait answers");
    assert!(
        once_let_go,
        "a hold that is gone lets the copy go on at once"
    );
    remove(folder.as_path());
}

/// What:
///  A prewarm whose worktree still stands fills it:
///  the copy of the source's build directory is published under the worktree's build directory name.
/// Why:
///   The control above cannot pass by filling nothing only if the same record fills a worktree that stands,
///  so this is its other arm,
///  and the proof it passes is the one a real add's record passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = aPrewarmedWorktree('prewarm-worktree-standing'); const verdict = prewarmAwaitingWith(scene.item, environment); expect(verdict).toBe('done'); expect(readFileSync(join(scene.entry.to, 'debug/deps/libserde.rlib'))).toEqual('a dependency build');
/// ```
#[test]
fn a_prewarm_whose_worktree_still_stands_fills_it() {
    let scene: APrewarmedWorktree = a_prewarmed_worktree("prewarm-worktree-standing");
    let verdict: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        super::prewarm_awaiting_with(&scene.item, &the_services_environment(scene.root.as_path())),
    )
    .expect("the job answers");
    assert_eq!(
        verdict,
        Verdict::Done,
        "the worktree a registration names is filled"
    );
    assert_eq!(
        std::fs::read(scene.entry.to.join("debug/deps/libserde.rlib")).expect("the published copy"),
        b"a dependency build",
        "the copy of the source's build directory stands under the worktree's name"
    );
    remove(scene.root.as_path());
}

/// What:
///  The one exclusive write this control hands the marker's claim,
///  using the program's own third way to publish:
///  the file is staged under a name of this run's own and moved there with a rename that refuses a name already taken.
///  A stand-in for the program's `publish_by_checked_rename`,
///  which a file system that answers neither a rename that refuses to replace nor a hard link takes instead.
/// Why:
///  A file system can refuse both of the program's first two ways,
///  and the project decided to keep the third (`doc/planning/cli-git-full-tokio.md`,
///  "Keep the fallback (Recommended)").
///  The marker's claim takes the write a caller hands in,
///  so this control proves the library asks that write and is answered by it,
///  rather than carrying two ways of its own that can drift from the program's three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writer = (path, bytes) => { const staged = `${path}.staged`; writeFileSync(staged, bytes, { flag: 'wx', mode: 0o600 }); if (existsSync(path)) { unlinkSync(staged); throw EEXIST; } renameSync(staged, path); };
/// ```
fn a_write_that_publishes_by_a_checked_rename(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    THE_CALLERS_WRITE_WAS_ASKED.store(true, std::sync::atomic::Ordering::SeqCst);
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let staged: PathBuf = PathBuf::from(format!("{}.staged", path.display()));
    let mut options: std::fs::OpenOptions = std::fs::OpenOptions::new();
    options.write(true).create_new(true).mode(0o600);
    let mut file: std::fs::File = options.open(staged.as_path())?;
    file.write_all(bytes)?;
    drop(file);
    if path.exists() {
        let _removed = std::fs::remove_file(staged.as_path());
        return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists));
    }
    let published: std::io::Result<()> = std::fs::rename(staged.as_path(), path);
    let _removed = std::fs::remove_file(staged.as_path());
    return published;
}

/// Whether the write this control hands in was the one the marker was published with.
/// Why:
///  A marker written by a copy of the library's own would leave this false,
///  and the control's subject is that the library asks its caller's write.
static THE_CALLERS_WRITE_WAS_ASKED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// What:
///  A file system that refuses both of the program's first two ways of publishing is answered by the third,
///  because the marker's claim asks the write its caller hands in.
/// Why:
///  The library kept two of the program's three ways,
///  and on a disk that answers neither of them the marker was never
///  written and the filling reported a failure where it filled before.
///  The write a caller hands in is the program's own,
///  which holds the name and publishes by a checked rename when the file system answers neither the rename that refuses
///  to replace nor a hard link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = namesFor(destination, aWriteThatPublishesByACheckedRename); assert(markerClaims(markerOf(names.staging)))
/// ```
#[test]
fn a_marker_is_written_by_the_write_its_caller_hands_in() {
    let root: PathBuf = fixture("prewarm-marker-third-way");
    let destination: PathBuf = root.join("worktree-build");
    let names: TheNames = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::names_for(
        destination.as_path(),
        a_write_that_publishes_by_a_checked_rename,
    )
    .expect("the marker is written by the write the caller handed in");
    let marker: PathBuf =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_of(names.staging.as_path());
    assert_eq!(
        std::fs::read(marker.as_path()).expect("the marker the caller's write published"),
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::MARKER_TEXT,
        "the marker holds the text this job writes"
    );
    assert!(
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::marker_claims(marker.as_path()),
        "the marker a third-way write published is this job's own"
    );
    assert!(
        THE_CALLERS_WRITE_WAS_ASKED.load(std::sync::atomic::Ordering::SeqCst),
        "the marker is published by the write this control handed in, not by a copy of the library's own"
    );
    remove(root.as_path());
}

/// What:
///  The CMake project a fixture's build script configures into its `OUT_DIR/build`,
///  as `opusic-sys` configures bundled libopus into its own.
/// Why:
///  The fixture needs a build script that leaves the real `CMakeCache.txt` naming the directory it was made in,
///  so the filling's copy can be built again after a variable changes.
fn write_a_cmake_project(workspace: &Path) {
    let source: PathBuf = workspace.join("cmake-src");
    std::fs::create_dir_all(source.as_path()).expect("the CMake source folder");
    std::fs::write(
        source.join("CMakeLists.txt"),
        b"cmake_minimum_required(VERSION 3.16)\nproject(demo C)\nadd_library(demo STATIC demo.c)\n",
    )
    .expect("the CMake project");
    std::fs::write(
        source.join("demo.c"),
        b"int demo_value(void) { return 7; }\n",
    )
    .expect("the C source");
}

/// What:
///  Write the fixture workspace and the registry dependency whose build script runs the real CMake.
/// Why:
///  A Cargo package's own build script output is cleaned out by the filling,
///  while a dependency's stays,
///  so the dependency is where a copied CMake cache is met.
fn write_the_cmake_workspace(root: &Path) {
    let workspace: PathBuf = root.join("worktree");
    std::fs::create_dir_all(workspace.join("src")).expect("the workspace source folder");
    write_a_cmake_project(workspace.as_path());
    let vendor: PathBuf = root.join(VENDOR_FOLDER);
    a_vendored_library(
        vendor.as_path(),
        "cmake-dependency",
        "build = \"build.rs\"\n",
        "pub fn carried() -> &'static str { \"carried\" }\n",
    );
    read_the_registry_from(workspace.as_path(), vendor.as_path());
    let dependency: PathBuf = vendor.join("cmake-dependency");
    let build_script: String = String::from(
        "fn main() {\n\
         println!(\"cargo:rerun-if-env-changed=TEST_CMAKE_FLAG\");\n\
         let out = std::path::PathBuf::from(std::env::var(\"OUT_DIR\").expect(\"OUT_DIR\"));\n\
         let build = out.join(\"build\");\n\
         let source = std::path::PathBuf::from(std::env::var(\"CARGO_MANIFEST_DIR\").expect(\"manifest\")).join(\"../../worktree/cmake-src\");\n\
         let cmake = std::env::var(\"TEST_CMAKE\").expect(\"the cmake program\");\n\
         let flag = std::env::var(\"TEST_CMAKE_FLAG\").unwrap_or_default();\n\
         let configure = std::process::Command::new(&cmake).arg(\"-S\").arg(&source).arg(\"-B\").arg(&build).arg(format!(\"-DTEST_FLAG={flag}\")).status().expect(\"cmake runs\");\n\
         assert!(configure.success(), \"cmake configure failed\");\n\
         let built = std::process::Command::new(&cmake).arg(\"--build\").arg(&build).arg(\"--target\").arg(\"demo\").status().expect(\"cmake builds\");\n\
         assert!(built.success(), \"cmake build failed\");\n\
         println!(\"cargo:rustc-link-search=native={}\", build.display());\n\
         println!(\"cargo:rustc-link-lib=static=demo\");\n\
     }\n",
    );
    std::fs::write(dependency.join("build.rs"), build_script).expect("the build script");
    std::fs::write(
        dependency.join("src/main.rs"),
        b"extern \"C\" { fn demo_value() -> i32; }\nfn main() { let value = unsafe { demo_value() }; println!(\"{value}\"); }\n",
    )
    .expect("a binary that links the library");
    std::fs::write(
        workspace.join("Cargo.toml"),
        b"[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"own\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ncmake-dependency = \"0.1.0\"\n",
    )
    .expect("the workspace manifest");
    std::fs::write(
        workspace.join("src/main.rs"),
        b"fn main() { println!(\"{}\", cmake_dependency::carried()); }\n",
    )
    .expect("the workspace binary");
}

/// What:
///  Run Cargo over the fixture workspace with a chosen build directory and flag,
///  under the bound these controls use.
/// Why:
///  The filling and the two builds must share one target directory and one dependency path,
///  and a Cargo that never answers fails this control by name.
fn run_cargo_in(
    cargo: &Path,
    workspace: &Path,
    cargo_home: &Path,
    build_directory: &Path,
    target_directory: &Path,
    cmake: &Path,
    flag: &str,
    verbose: bool,
) -> std::process::Output {
    let arguments: &[&str] = if verbose {
        &["build", "--offline", "-v"]
    } else {
        &["build", "--offline", "--quiet"]
    };
    let mut command: std::process::Command = std::process::Command::new(cargo);
    command
        .args(arguments)
        .current_dir(workspace)
        .env("CARGO_HOME", cargo_home.as_os_str())
        .env(BUILD_DIRECTORY_VARIABLE, build_directory.as_os_str())
        .env(TARGET_DIRECTORY_VARIABLE, target_directory.as_os_str())
        .env("TEST_CMAKE", cmake.as_os_str())
        .env("TEST_CMAKE_FLAG", flag);
    return output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT)
        .expect("cargo answers within the bound");
}

/// What:
///  Fill a copied build directory holding a real CMake cache and build the copy after a variable changed.
/// Why:
///  CMake refuses a build tree whose `CMakeCache.txt` names another directory,
///  so the filling must remove that cache before the copy is published and keep the built library Cargo and the linker reuse.
#[test]
fn a_copied_cmake_cache_naming_another_folder_is_removed_and_the_copy_builds_again() {
    let environment: RepairEnvironment = the_environment_of_this_process();
    let Some(cmake) = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_finding_the_program::find_program(
        "cmake",
        environment.path(),
        &environment.start_directory,
    ) else {
        println!("CMAKE CONTROL NOT RUN: no cmake program is on this machine's search path");
        return;
    };
    let root: PathBuf = fixture("prewarm-cmake-cache");
    write_the_cmake_workspace(root.as_path());
    let workspace: PathBuf = root.join("worktree");
    let cargo: PathBuf = cargo_on_the_search_path();
    let cargo_home: PathBuf = a_cargo_home_that_holds_no_registry(root.as_path());
    let source_build: PathBuf = root.join("source-build");
    let target: PathBuf = root.join("target");
    let first: std::process::Output = run_cargo_in(
        cargo.as_path(),
        workspace.as_path(),
        cargo_home.as_path(),
        source_build.as_path(),
        target.as_path(),
        cmake.as_path(),
        "first",
        false,
    );
    assert!(
        first.status.success(),
        "the fixture builds with real cmake: {}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    let destination_build: PathBuf = root.join("worktree-build");
    let entry: PrewarmEntry = PrewarmEntry {
        root: workspace.clone(),
        from: Some(source_build.clone()),
        to: destination_build.clone(),
        members: vec![String::from("own")],
        staged_in: None,
    };
    let fill: Fill = Fill {
        cargo: cargo.clone(),
        limits: ToolLimits {
            window: std::time::Duration::from_secs(5),
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: A_CARGO_RUN_IS_GIVEN_UP_AT,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
        kept_in: None,
        write: the_programs_write(),
        encode: the_programs_encoder(),
        copy: the_programs_copy(),
    };
    let filled: Filled = fill_one_in_a_control(&fill, &entry).expect("the copy is filled");
    assert_eq!(filled, Filled::Published);
    let fresh: std::process::Output = run_cargo_in(
        cargo.as_path(),
        workspace.as_path(),
        cargo_home.as_path(),
        destination_build.as_path(),
        target.as_path(),
        cmake.as_path(),
        "first",
        true,
    );
    assert!(
        fresh.status.success(),
        "the copy builds before a variable changes: {}",
        String::from_utf8_lossy(fresh.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(fresh.stderr.as_slice()).contains("Fresh cmake-dependency"),
        "Cargo still calls the copied dependency fresh: {}",
        String::from_utf8_lossy(fresh.stderr.as_slice())
    );
    let rebuilt: std::process::Output = run_cargo_in(
        cargo.as_path(),
        workspace.as_path(),
        cargo_home.as_path(),
        destination_build.as_path(),
        target.as_path(),
        cmake.as_path(),
        "second",
        false,
    );
    assert!(
        rebuilt.status.success(),
        "the copy builds after a variable changed: {}",
        String::from_utf8_lossy(rebuilt.stderr.as_slice())
    );
    remove(root.as_path());
}

/// The controls of what a filling leaves out before it clones,
/// which use this file's fixtures.
#[cfg(test)]
#[path = "a_filling_leaves_out_what_a_new_worktree_cannot_use_tests.rs"]
mod a_filling_leaves_out_what_a_new_worktree_cannot_use_tests;

/// What:
///  The filling's one record line names every field and the stale check reads one look at the source build folder.
/// Why:
///   A person reads one line to learn how a filling ended,
///   and each count,
///  duration and stale answer must keep its own name and place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(line).toContain("published=2"); ... expect(sourceBuildStale(entry)).toBe(true)
/// ```
#[test]
fn the_filling_record_names_every_field_and_the_stale_source() {
    let line: String = filling_record_line(Path::new("/a/worktree"), 2, 3, 4, 5, 6, 7, 8, true);
    for field in [
        "/a/worktree",
        "published=2",
        "kept=3",
        "failed=4",
        "entries=5",
        "bytes=6",
        "waited_ms=7",
        "worked_ms=8",
        "source_stale=true",
    ] {
        assert!(
            line.contains(field),
            "the filling record line names {field}: {line}"
        );
    }
    let root: PathBuf = fixture("prewarm-stale-source");
    let workspace: PathBuf = root.join("workspace");
    let build: PathBuf = root.join("build");
    let profile: PathBuf = build.join("debug");
    std::fs::create_dir_all(workspace.as_path()).expect("the workspace");
    std::fs::create_dir_all(profile.as_path()).expect("the profile");
    let manifest: PathBuf = workspace.join("Cargo.toml");
    std::fs::write(manifest.as_path(), b"[workspace]\n").expect("the manifest");
    let lock: PathBuf = profile.join(".cargo-build-lock");
    std::fs::write(lock.as_path(), b"").expect("the build record");
    let entry: PrewarmEntry = PrewarmEntry {
        root: workspace.clone(),
        from: Some(build.clone()),
        to: root.join("destination"),
        members: vec![String::from("own")],
        staged_in: None,
    };
    let set_time = |path: &Path, time: std::time::SystemTime| {
        let file: std::fs::File = std::fs::File::open(path).expect("open for its time");
        let times: std::fs::FileTimes = std::fs::FileTimes::new().set_modified(time);
        file.set_times(times).expect("set the time");
    };
    let now: std::time::SystemTime = std::time::SystemTime::now();
    let old: std::time::SystemTime = now - std::time::Duration::from_secs(120);
    set_time(lock.as_path(), old);
    set_time(profile.as_path(), old);
    set_time(manifest.as_path(), now);
    assert!(
        source_build_stale(&entry),
        "a manifest newer than the last build record makes the source stale"
    );
    set_time(manifest.as_path(), old);
    assert!(
        !source_build_stale(&entry),
        "a manifest older than the last build record is not stale"
    );
    remove(root.as_path());
}

/// What:
///  A removal that starts while the service holds a claimed Cargo look record is not held up by it.
/// Why:
///  The service keeps the claimed record open only to notice a removal's exclusive hold;
///  it locks the record nowhere,
///  so the removal's own hold is taken at once and the look pauses on it.
#[test]
fn a_removal_that_starts_while_the_service_holds_the_look_is_not_held_up_by_it() {
    let root: PathBuf = fixture("cargo-look-removal-not-held-up");
    let common: PathBuf = root.join("common");
    let target: PathBuf = root.join("worktree");
    let claimed: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(common.as_path()).as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::CLAIMED,
    );
    std::fs::create_dir_all(target.as_path()).expect("the worktree");
    std::fs::create_dir_all(claimed.as_path()).expect("the claimed folder");
    let created: &str = "2026-12-29T00:00:00+00:00";
    let item: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Prewarm,
        repository: target.clone(),
        git_dir: common.clone(),
        branch_ref: String::from(crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::PREWARM_REFERENCE),
        oid: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::object_name_of(target.as_path(), created),
        parent: String::new(),
        created: String::from(created),
        tries: 0,
        transport: false,
    };
    let record: PathBuf = claimed.join(item.id());
    std::fs::write(record.as_path(), item.encode()).expect("the claimed record");
    let service: std::fs::File =
        std::fs::File::open(record.as_path()).expect("the service opens the claimed record");
    service
        .try_lock_shared()
        .expect("the service looks at the hold without keeping it");
    service.unlock().expect("the service releases its look");
    let pause: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::CopyPause =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::CopyPause::hold_prewarm_records(common.as_path(), target.as_path());
    let observer: std::fs::File =
        std::fs::File::open(record.as_path()).expect("a second opener of the record");
    assert!(
        matches!(observer.try_lock(), Err(std::fs::TryLockError::WouldBlock)),
        "the removal took the record exclusively while the service kept it open"
    );
    let paused: bool = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        wait_while_a_removal_pauses_the_copy(Some(&service), Duration::ZERO),
    )
    .expect("the look's pause answers");
    assert!(!paused, "the look sees the removal's hold");
    drop(pause);
    let goes_on: bool = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        wait_while_a_removal_pauses_the_copy(Some(&service), Duration::ZERO),
    )
    .expect("the look's pause answers after the removal");
    assert!(goes_on, "the look goes on once the removal ends");
    remove(root.as_path());
}

/// What:
///  A service look that finds a build directory inside the worktree leaves that workspace alone and says so.
/// Why:
///  The add promised that the service only takes what lies outside the worktree;
///  the service runs with its own environment and must neither move nor clean an inside directory,
///  and its journal line names the workspace and the directory it found.
#[test]
fn a_service_look_that_finds_an_inside_build_directory_leaves_the_workspace_alone_and_says_so() {
    let root: PathBuf = fixture("cargo-look-service-inside");
    let common: PathBuf = root.join("common");
    let worktree: PathBuf = root.join("worktree");
    let source: PathBuf = root.join("source");
    let workspace: PathBuf = worktree.join("package/tiny");
    let source_workspace: PathBuf = source.join("package/tiny");
    let target: PathBuf = workspace.join("target");
    let bin: PathBuf = root.join("bin");
    for directory in [&workspace, &source_workspace, &target.join("debug"), &bin] {
        std::fs::create_dir_all(directory.as_path()).expect("a fixture directory");
    }
    std::fs::write(
        workspace.join("Cargo.toml"),
        b"[package]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    )
    .expect("the workspace manifest");
    std::fs::write(
        source_workspace.join("Cargo.toml"),
        b"[package]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    )
    .expect("the source manifest");
    std::fs::write(target.join("debug/kept"), b"a build artifact").expect("the build artifact");
    register_the_worktree(common.as_path(), worktree.as_path(), "look-inside");
    let calls: PathBuf = root.join("cargo-calls");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{calls}'\nprintf '{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"{workspace}\",\"build_directory\":\"{build}\",\"target_directory\":\"{build}\"}}\\n'\n",
        calls = calls.display(),
        workspace = workspace.display(),
        build = target.display(),
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        bin.join("cargo").as_path(),
        script.as_bytes(),
    );
    let look: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::CargoLookRequest =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::CargoLookRequest {
            source: source.clone(),
            manifest_directories: vec![workspace.clone()],
        };
    let payload: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::encode(&look)
        .expect("the look encodes");
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::item_of_payload(
        common.as_path(),
        worktree.as_path(),
        payload,
    );
    let environment: RepairEnvironment = the_services_environment(root.as_path());
    let mut verdict: Option<Verdict> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        verdict = Some(
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_cargo_look_job::look_awaiting_with(&item, &environment),
            )
            .expect("the service look answers"),
        );
    });
    assert_eq!(
        verdict,
        Some(Verdict::Done),
        "the look leaves the inside workspace alone and finishes"
    );
    let workspace_text: String = workspace.display().to_string();
    let target_text: String = target.display().to_string();
    let said: Vec<String> = entries
        .iter()
        .map(|entry| return entry.message.clone())
        .collect();
    assert!(
        entries.iter().any(|entry| {
            return entry.message.contains(workspace_text.as_str())
                && entry.message.contains(target_text.as_str());
        }),
        "a journal line names the workspace and its build directory: {said:?}"
    );
    let recorded: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    assert!(
        recorded
            .lines()
            .all(|line| return line.starts_with("metadata ")),
        "the service runs no clean or other Cargo command for an inside workspace: {recorded}"
    );
    assert_eq!(
        recorded.lines().count(),
        1,
        "the workspace is read once and not cleaned: {recorded}"
    );
    assert_eq!(
        std::fs::read(target.join("debug/kept")).expect("the build artifact"),
        b"a build artifact",
        "the inside build directory keeps its artifact"
    );
    assert!(
        !staging_of(target.as_path()).exists(),
        "nothing stages the inside build directory"
    );
    remove(root.as_path());
}
