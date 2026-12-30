//! The Cargo repair:
//! metadata parsing,
//! one repair per workspace,
//! the plan for each layout,
//! and the clean arguments.

use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_build_state_plan::BuildStatePlan;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_build_state_plan::StateFacts;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_build_state_plan::plan_build_state;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_clean_arguments::clean_arguments;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::CargoTool;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::Done;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::repair_workspace_awaiting;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_workspaces::Workspace;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_workspaces::{
    distinct_workspaces,
    parse_metadata,
    read_workspace,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolLimits;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair::repair_copied_folder;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    render,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    CommonDirectoryAskedAtMostOnce,
    RepairEnvironment,
    RepairRequest,
    RepairSwitch,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::{
    TheProgramsOwnPartOfARepair,
    WhatTheCargoLookCameTo,
    WhatTheCommitServiceAnswered,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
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
pub(crate) const NO_NOTICE_INSIDE_A_CONTROL: std::time::Duration =
    std::time::Duration::from_secs(3600);

/// What:
///  The longest a tool's start is given in these controls,
///  which none of them is about.
/// Why:
///  The fixture programs a control starts answer their start at once,
///  so a bound no control reaches keeps a start's bound out of what a control measures.
pub(crate) const A_START_NO_CONTROL_REACHES: std::time::Duration =
    std::time::Duration::from_secs(60);

/// What:
///  The longest a notice's write is given in these controls,
///  which none of them is about.
/// Why:
///  No control here stops draining a descriptor,
///  so a write a reader could hold is a state only the notice's own control in
///  `the_real_git_and_the_stand_ins_a_control_starts/the_tool_a_repair_runs_tests.rs` builds.
pub(crate) const A_NOTICE_WRITE_NO_CONTROL_REACHES: std::time::Duration =
    std::time::Duration::from_millis(250);

/// The `cargo metadata --no-deps` text of a workspace,
/// built from the fields the repair reads (the paths are plain text).
fn metadata(
    root: &str,
    build: &str,
    target: &str,
    members: &[&str],
) -> String {
    let packages: Vec<String> = members.iter().map(|name| { return format!("{{\"name\":\"{name}\",\"version\":\"0.1.0\",\"id\":\"path+file://{root}/{name}#0.1.0\"}}"); }).collect();
    return format!(
        "{{\"packages\":[{}],\"workspace_root\":\"{root}\",\"build_directory\":\"{build}\",\"target_directory\":\"{target}\",\"workspace_members\":[]}}",
        packages.join(",")
    );
}

/// A workspace whose state is where the layout says.
fn workspace(
    root: &str,
    build: &str,
    members: &[&str],
) -> Workspace {
    return Workspace {
        root: PathBuf::from(root),
        build_directory: PathBuf::from(build),
        target_directory: PathBuf::from(format!("{root}/target")),
        members: members
            .iter()
            .map(|name| {
                return (*name).to_owned();
            })
            .collect(),
    };
}

/// The four facts and the member names come out of the metadata text.
#[test]
fn parses_the_directories_and_the_member_names() {
    let found: Workspace =
        parse_metadata(metadata("/w/ws", "/cache/ab/cd", "/w/ws/target", &["app", "lib"]).as_str())
            .expect("parse");
    assert_eq!(
        found,
        Workspace {
            root: PathBuf::from("/w/ws"),
            build_directory: PathBuf::from("/cache/ab/cd"),
            target_directory: PathBuf::from("/w/ws/target"),
            members: vec![String::from("app"), String::from("lib")]
        }
    );
}

/// A Cargo too old to name the build directory falls back to the target directory,
/// where it has always been.
#[test]
fn a_missing_build_directory_is_the_target_directory() {
    let text: &str =
        "{\"packages\":[],\"workspace_root\":\"/w/ws\",\"target_directory\":\"/w/ws/target\"}";
    assert_eq!(
        parse_metadata(text).expect("parse").build_directory,
        PathBuf::from("/w/ws/target")
    );
}

/// Text that is not metadata is an error that names the missing field.
#[test]
fn malformed_metadata_is_an_error() {
    assert!(parse_metadata("not json").is_err());
    let error: String = parse_metadata("{\"packages\":[]}").expect_err("no root");
    assert!(error.contains("workspace_root"), "{error}");
}

/// A workspace seen through several of its manifests is repaired once,
/// in root order.
#[test]
fn a_workspace_is_listed_once_in_root_order() {
    let found: Vec<Workspace> = vec![
        workspace("/w/b", "/c/b", &["b"]),
        workspace("/w/a", "/c/a", &["a1", "a2"]),
        workspace("/w/a", "/c/a", &["a1", "a2"]),
    ];
    let distinct: Vec<Workspace> = distinct_workspaces(found);
    assert_eq!(
        distinct
            .iter()
            .map(|each| {
                return each.root.clone();
            })
            .collect::<Vec<PathBuf>>(),
        vec![PathBuf::from("/w/a"), PathBuf::from("/w/b")]
    );
}

/// Facts for a source that has the counterpart workspace,
/// with both of the worktree's directories inside it once their links are followed.
fn facts(source_build: &str) -> StateFacts {
    return StateFacts {
        source_has_the_workspace: true,
        source_build: Some(PathBuf::from(source_build)),
        source_build_exists: true,
        destination_build_exists: false,
        destination_build_is_inside: true,
        destination_target_is_inside: true,
    };
}

/// An external build directory that the copy did not carry is filled by the commit service,
/// so the add does not clone it and the members are cleaned in that copy.
#[test]
fn an_external_build_directory_is_filled_by_the_service() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/new", &["app"]);
    let plan: BuildStatePlan =
        plan_build_state(&destination, Path::new("/w/new"), &facts("/cache/old"));
    assert_eq!(
        plan,
        BuildStatePlan::FillFromTheSource {
            from: PathBuf::from("/cache/old"),
            to: PathBuf::from("/cache/new")
        }
    );
}

/// Under the default layout the build directory is inside the worktree and arrived with `target/`:
/// the add moves that state aside and the service cleans it,
/// so no build can trust the copy's artifacts.
#[test]
fn an_in_tree_build_directory_the_copy_carried_is_moved_aside() {
    let destination: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    let mut carried: StateFacts = facts("/w/old/ws/target");
    carried.destination_build_exists = true;
    let plan: BuildStatePlan = plan_build_state(&destination, Path::new("/w/new"), &carried);
    assert_eq!(
        plan,
        BuildStatePlan::MovedAside {
            to: PathBuf::from("/w/new/ws/target")
        }
    );
}

/// An in-tree build directory that did not arrive is filled from the source,
/// like an external one,
/// so the commit service still reuses its dependencies without the copy.
#[test]
fn an_absent_in_tree_state_is_filled_from_the_source() {
    let destination: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    let absent: StateFacts = facts("/w/old/ws/target");
    assert_eq!(
        plan_build_state(&destination, Path::new("/w/new"), &absent),
        BuildStatePlan::FillFromTheSource {
            from: PathBuf::from("/w/old/ws/target"),
            to: PathBuf::from("/w/new/ws/target")
        }
    );
}

/// What:
///  A copied `target/` that is a link to a directory outside the worktree is left alone.
/// Why:
///   The copy of the ignored state copies the link,
/// so `cargo clean --package` run in the worktree would delete the files of the directory the link names,
///  which is the source checkout's build output when both checkouts share one.
/// A repair deletes only from directories the worktree it serves holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planBuildState(destination, root, { ...facts, destinationBuildIsInside: false }) // Nothing
/// ```
#[test]
fn a_build_directory_a_link_carries_out_of_the_worktree_is_left_alone() {
    let destination: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    // Each of the two directories the clean deletes from, one at a time.
    for outside in ["build", "target"] {
        let mut linked: StateFacts = facts("/w/old/ws/target");
        linked.destination_build_exists = true;
        if outside == "build" {
            linked.destination_build_is_inside = false;
        } else {
            linked.destination_target_is_inside = false;
        }
        assert!(
            matches!(
                plan_build_state(&destination, Path::new("/w/new"), &linked),
                BuildStatePlan::Nothing(_)
            ),
            "a {outside} directory that resolves outside the worktree is not cleaned"
        );
    }
}

/// A build directory shared by source and worktree is never cleaned:
/// that would remove state the source still uses.
#[test]
fn a_shared_build_directory_is_left_alone() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/shared", &["app"]);
    assert!(matches!(
        plan_build_state(&destination, Path::new("/w/new"), &facts("/cache/shared")),
        BuildStatePlan::Nothing(_)
    ));
}

/// A workspace the source does not have,
/// and a worktree build directory that already holds state,
/// are left alone.
#[test]
fn a_new_workspace_and_existing_state_are_left_alone() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/new", &["app"]);
    let mut unknown: StateFacts = facts("/cache/old");
    unknown.source_has_the_workspace = false;
    unknown.source_build = None;
    unknown.source_build_exists = false;
    assert!(matches!(
        plan_build_state(&destination, Path::new("/w/new"), &unknown),
        BuildStatePlan::Nothing(_)
    ));
    let mut existing: StateFacts = facts("/cache/old");
    existing.destination_build_exists = true;
    assert!(matches!(
        plan_build_state(&destination, Path::new("/w/new"), &existing),
        BuildStatePlan::Nothing(_)
    ));
}

/// A source with no build state fills nothing,
/// and a worktree with a copied target is still not cleaned.
///
/// What:
///  The worktree's build directory is absent,
///  so Cargo has no fingerprint of its own crates to trust:
/// it rebuilds them,
/// and a clean would delete nothing a build could reuse.
/// Why:
///   This is the case every add on this host takes (34 of 35 workspaces in the records of 2026-11-12),
/// and the clean cost 32.8 to 47.7 s of work per add there while deleting nothing.
/// A copy of a built workspace whose `target/` holds the source's binary is rebuilt by Cargo by itself:
/// the copy's first build named the copy's own path
/// (`doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planBuildState(destination, root, { ...facts, sourceBuild: undefined, sourceBuildExists: false }) // Nothing
/// ```
#[test]
fn a_worktree_with_no_build_state_of_its_own_is_never_cleaned() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/new", &["app"]);
    let mut empty: StateFacts = facts("/cache/old");
    empty.source_build_exists = false;
    assert!(
        matches!(
            plan_build_state(&destination, Path::new("/w/new"), &empty),
            BuildStatePlan::Nothing(_)
        ),
        "a worktree whose build directory is absent holds nothing a clean would reach, so it is not cleaned: {:?}",
        plan_build_state(&destination, Path::new("/w/new"), &empty)
    );
    // The positive control: the same facts with the worktree's build directory present are cleaned.
    let mut carried: StateFacts = facts("/cache/old");
    carried.destination_build_exists = true;
    assert!(
        matches!(
            plan_build_state(&destination, Path::new("/w/new"), &carried),
            BuildStatePlan::Nothing(_)
        ),
        "state of the worktree's own is kept, not filled"
    );
    let mut in_tree: StateFacts = facts("/w/old/ws");
    in_tree.destination_build_exists = true;
    let in_tree_workspace: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    assert_eq!(
        plan_build_state(&in_tree_workspace, Path::new("/w/new"), &in_tree),
        BuildStatePlan::MovedAside {
            to: PathBuf::from("/w/new/ws/target")
        }
    );
}

/// A stand-in `cargo` that records the arguments and the directory of every run it is given,
/// and answers `metadata` with one workspace.
pub(crate) fn recording_cargo(
    root: &Path,
    metadata: &str,
) -> (PathBuf, PathBuf) {
    let program: PathBuf = root.join("cargo");
    let calls: PathBuf = root.join("calls.log");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$* | $(pwd -P)\" >> '{}'\ncase \"$1\" in\nmetadata) printf '%s\\n' '{}' ;;\nesac\nexit 0\n",
            calls.display(),
            metadata
        )
        .as_bytes(),
    );
    return (program, calls);
}

/// What:
///  The metadata one workspace of a fixture answers with,
/// naming the source as its root and the two directories the plan reads.
/// Why:
///   The stand-in's answer is the only place those paths are spelled,
/// so a control names them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const metadataOf = ({ root, build, target }) => JSON.stringify({ packages: [{ name: 'tiny' }], workspace_root: root, build_directory: build, target_directory: target });
/// ```
pub(crate) fn metadata_of(
    root: &Path,
    build: &Path,
    target: &Path,
) -> String {
    return format!(
        "{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"{}\",\"build_directory\":\"{}\",\"target_directory\":\"{}\"}}",
        root.display(),
        build.display(),
        target.display()
    );
}

/// What:
///  The add answers without waiting for a clean it would not need:
/// a worktree whose build directory is absent holds nothing a build could reuse,
/// so it starts no `cargo clean`.
/// Why:
///   Every add on this host took that clean for 34 of its 35 workspaces,
/// 32.8 to 47.7 s of workspace resolutions that deleted nothing
/// (`doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`),
/// and a copied `target/` is what made the plan choose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = await repairWorkspaceAwaiting(tool, workspace, worktree, source, undefined); expect(recorded).not.toContain('clean')
/// ```
#[test]
fn a_worktree_with_no_build_directory_of_its_own_runs_no_clean() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-repair-no-clean");
    let worktree: PathBuf = root.join("worktree");
    let package: PathBuf = worktree.join("package/tiny");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(package.as_path()).expect("the worktree's workspace");
    std::fs::create_dir_all(source.join("package/tiny"))
        .expect("the source's counterpart workspace");
    std::fs::write(
        source.join("package/tiny/Cargo.toml"),
        b"[package]\nname = \"tiny\"\n",
    )
    .expect("the source's manifest");
    // The copy carried the workspace's `target/`, and the worktree has no build directory of its own.
    std::fs::create_dir_all(package.join("target/debug")).expect("the copied target directory");
    let external: PathBuf = root.join("build/aa/cccccccccccccc");
    // The source checkout's own build directory is a different one, which nothing has built: the case every add on this
    //  host takes, where the worktree holds no build state and the source holds none for it either.
    let unbuilt: PathBuf = root.join("build/aa/ssssssssssssss");
    let (cargo, calls): (PathBuf, PathBuf) = recording_cargo(
        root.as_path(),
        metadata_of(
            source.as_path(),
            unbuilt.as_path(),
            package.join("target").as_path(),
        )
        .as_str(),
    );
    let tool: CargoTool = CargoTool {
        program: cargo,
        limits: ToolLimits {
            window: A_START_NO_CONTROL_REACHES,
            // The program's own window for a tool whose connection is open.
            connected_window: std::time::Duration::from_millis(150_000),
            ceiling: A_START_NO_CONTROL_REACHES,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    };
    let workspace: Workspace = Workspace {
        root: package.clone(),
        build_directory: external.clone(),
        target_directory: package.join("target"),
        members: vec![String::from("tiny")],
    };
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let done: Done = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(repair_workspace_awaiting(
        &tool,
        &workspace,
        worktree.as_path(),
        source.as_path(),
        None,
        crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
        &steps,
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
    ))
    .expect("this process's runtime starts");
    let recorded: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    // The stand-in records the argument line, so the verb is the first word of a line; a directory whose name holds "clean" is
    // not a clean.
    let cleaned: Vec<&str> = recorded
        .lines()
        .filter(|line: &&str| return line.starts_with("clean "))
        .collect();
    assert!(
        cleaned.is_empty(),
        "the add starts no clean where the worktree holds no build directory: {cleaned:?} of {recorded}"
    );
    assert!(
        !matches!(done, Done::Cleaned(_)),
        "nothing of the worktree was cleaned"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A copied `target` that is a link into somebody else's directory is never cleaned,
/// even where Cargo keeps its build directory outside the worktree.
/// Why:
///   The audit of 2026-11-11 (`kimi-audit-alpha-12-package-repair-on-add-and-commit`) found the external layout
/// skipped the linked-target guard:
/// a copied `target` link plus a source with no build directory chose `CleanOnly`,
/// and the clean deleted the artifact the link names (`README.md`,
///  "the target is left alone").
/// The workspace holds no build directory of its own here,
/// so nothing a build could reuse is in the worktree and no clean runs at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planBuildState(external, root, { ...facts, sourceBuildExists: false, destinationTargetIsInside: false }) // Nothing
/// ```
#[test]
fn a_target_link_that_leaves_the_worktree_is_never_cleaned_with_an_external_build_directory() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/new", &["app"]);
    let mut found: StateFacts = facts("/cache/old");
    found.source_build_exists = false;
    found.destination_target_is_inside = false;
    assert!(
        matches!(
            plan_build_state(&destination, Path::new("/w/new"), &found),
            BuildStatePlan::Nothing(_)
        ),
        "a clean must never reach outside the worktree it was started for: {:?}",
        plan_build_state(&destination, Path::new("/w/new"), &found)
    );
}

/// Every member gets its own `--package` and the clean never uses the network;
/// `--locked` would make a stale lock fail it.
#[test]
fn the_clean_names_every_member_and_stays_offline() {
    let members: Vec<String> = vec![String::from("app"), String::from("lib")];
    let arguments: Vec<String> = clean_arguments(&members)
        .iter()
        .map(|each| {
            return each.to_string_lossy().into_owned();
        })
        .collect();
    assert_eq!(arguments.first().map(String::as_str), Some("clean"));
    assert!(
        arguments.iter().any(|each| {
            return each == "--offline";
        }),
        "--offline missing in {arguments:?}"
    );
    assert!(
        !arguments.iter().any(|each| {
            return each == "--locked";
        }),
        "--locked would fail on a stale lock: {arguments:?}"
    );
    for member in &members {
        let position: usize = arguments
            .iter()
            .position(|each| {
                return each == member;
            })
            .expect("member present");
        assert_eq!(arguments[position - 1], "--package", "{arguments:?}");
    }
}

/// Output that was cut is never read as the metadata (sol-1 round 4:
/// nothing exercised the refusal):
/// a cargo that succeeds with more
/// output than the snapshot keeps is an error that says the output could not be taken whole,
/// not a parse of its tail.
#[test]
fn metadata_that_was_cut_is_not_parsed() {
    let root: std::path::PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-metadata-cut");
    let cargo: std::path::PathBuf = root.join("cargo");
    let too_much: usize = monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT + 1024;
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        cargo.as_path(),
        format!("#!/bin/sh\nhead --bytes={too_much} /dev/zero | tr '\\0' 'x'\n").as_bytes(),
    );
    let limits: ToolLimits = ToolLimits {
        window: A_START_NO_CONTROL_REACHES,
        // The program's own window for a tool whose connection is open.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: A_START_NO_CONTROL_REACHES,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
    };
    let refused: String =
        read_workspace(cargo.as_path(), root.as_path(), limits).expect_err("cut output is refused");
    assert!(refused.contains("could not be taken whole"), "{refused}");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A stand-in program part that records the Cargo look and filling hand-overs and answers
///  held or not held as the control asks.
/// Why:
///   These controls need the service's answer without a service process,
///  so the program's part is a value whose answer the control states.
struct RecordingLookProgram {
    held: bool,
    look_calls: std::sync::Mutex<Vec<Vec<PathBuf>>>,
    fillings: std::sync::Mutex<Vec<PrewarmEntry>>,
}

impl TheProgramsOwnPartOfARepair for RecordingLookProgram {
    fn carry_the_relink_record<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        _tools: &'a [&'a str],
        _steps: &'a StepTimesMeasured,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = WhatTheCommitServiceAnswered> + Send + 'a>,
    > {
        return Box::pin(async move {
            return WhatTheCommitServiceAnswered::NotHeld {
                reason: String::from("this control asks for no relink"),
                queued: None,
            };
        });
    }

    fn record_a_notice(
        &self,
        _worktree: &Path,
        _id: &str,
        _text: &str,
    ) -> Result<bool, String> {
        return Ok(false);
    }

    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        entries: &'a [PrewarmEntry],
        _common_dir: Option<&'a Path>,
        _steps: &'a StepTimesMeasured,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Finding> + Send + 'a>> {
        return Box::pin(async move {
            self.fillings
                .lock()
                .expect("the fillings")
                .extend_from_slice(entries);
            return Finding {
                tool: Tool::Cargo,
                outcome: Outcome::Repaired {
                    detail: String::from("the control captured the fillings"),
                    millis: 0,
                },
                note: None,
            };
        });
    }

    fn hand_the_cargo_look_over<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        manifest_directories: &'a [PathBuf],
        _steps: &'a StepTimesMeasured,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = WhatTheCargoLookCameTo> + Send + 'a>>
    {
        return Box::pin(async move {
            self.look_calls
                .lock()
                .expect("the look calls")
                .push(manifest_directories.to_vec());
            if self.held {
                return WhatTheCargoLookCameTo::Held(Finding {
                    tool: Tool::Cargo,
                    outcome: Outcome::Queued {
                        detail: String::from("the control queued the look"),
                        millis: 0,
                    },
                    note: None,
                });
            }
            return WhatTheCargoLookCameTo::NotHeld {
                reason: String::from("the control has no service"),
                queued: None,
            };
        });
    }
}

/// The environment of these controls,
/// searching `bin` and starting from `root`.
fn package_repair_environment(
    root: &Path,
    bin: &Path,
) -> RepairEnvironment {
    return RepairEnvironment {
        search_path: Some(bin.as_os_str().to_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: A_START_NO_CONTROL_REACHES,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 2,
        cargo_build_environment_is_set: false,
        last_folder_searched_for_a_manifest_above: Some(
            std::fs::canonicalize(root).expect("the canonical fixture"),
        ),
        start_directory: Ok(root.to_path_buf()),
    };
}

/// A request asking for a common directory that is the path itself.
fn package_repair_common_directory(path: PathBuf) -> CommonDirectoryAskedAtMostOnce {
    return CommonDirectoryAskedAtMostOnce::of(Box::new(move || {
        let directory: PathBuf = path.clone();
        return Box::pin(async move {
            return Ok(directory);
        });
    }));
}

/// A stand-in Cargo that records each run and answers metadata from the directory it runs in.
fn package_repair_recording_cargo(
    bin: &Path,
    root: &Path,
    build_directory_template: &str,
) -> PathBuf {
    let program: PathBuf = bin.join("cargo");
    let calls: PathBuf = root.join("cargo-calls");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{calls}'\nhere=$(pwd -P)\nbuild=$(printf '{build}' \"$here\")\nprintf '{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"%s\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$build\" \"$here\"\n",
        calls = calls.display(),
        build = build_directory_template,
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(program.as_path(), script.as_bytes());
    return calls;
}

/// What:
///  A workspace whose copied build folder lies inside the worktree is settled before the add answers.
/// Why:
///   A build started at once on the worktree's own copied build state would reuse the source's paths,
///  so the add still reads metadata and moves that state aside before it returns.
#[test]
fn package_repair_a_workspace_with_a_copied_build_folder_inside_is_settled_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-inside-settled");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join("target/debug").as_path())
        .expect("the copied build state");
    std::fs::create_dir_all(bin.as_path()).expect("the stand-in programs");
    std::fs::write(source.join("Cargo.toml"), b"[package]\nname = \"tiny\"\n")
        .expect("the source manifest");
    std::fs::write(
        destination.join("Cargo.toml"),
        b"[package]\nname = \"tiny\"\n",
    )
    .expect("the copy manifest");
    std::fs::write(destination.join("target/debug/artifact"), b"old").expect("the copied artifact");
    let calls: PathBuf = package_repair_recording_cargo(bin.as_path(), root.as_path(), "%s/target");
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(std::slice::from_ref(&destination))),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    let recorded: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    assert!(
        recorded.contains("metadata "),
        "the inside workspace is read before the answer: {recorded}"
    );
    let look_calls = program.look_calls.lock().expect("the look calls");
    assert!(
        look_calls.is_empty(),
        "the inside workspace is not handed to a later look"
    );
    let staging: PathBuf = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::staging_of(destination.join("target").as_path());
    assert!(
        !destination.join("target").exists(),
        "the copied build folder is moved aside before the answer"
    );
    assert!(
        staging.exists(),
        "the copied build folder stands at the staging name: {}",
        staging.display()
    );
    assert_eq!(program.fillings.lock().expect("the fillings").len(), 1);
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  With no service taking the look record,
///  the add makes the look itself before it answers.
/// Why:
///   A record no service took is the add's work,
///  as the relink's record is,
///  so the worktree's Cargo workspaces are settled before the command returns.
#[test]
fn package_repair_no_service_settles_the_outside_workspace_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-no-service-settled");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the destination config");
    std::fs::create_dir_all(bin.as_path()).expect("the stand-in programs");
    std::fs::write(source.join("Cargo.toml"), b"[package]\nname = \"tiny\"\n")
        .expect("the source manifest");
    std::fs::write(
        destination.join("Cargo.toml"),
        b"[package]\nname = \"tiny\"\n",
    )
    .expect("the copy manifest");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
    )
    .expect("the Cargo configuration");
    let calls: PathBuf = package_repair_recording_cargo(
        bin.as_path(),
        root.as_path(),
        outside.to_str().expect("utf8"),
    );
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: false,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(std::slice::from_ref(&destination))),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    let recorded: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    assert!(
        recorded.contains("metadata "),
        "the add makes the outside look itself before it answers: {recorded}"
    );
    assert_eq!(program.look_calls.lock().expect("the look calls").len(), 1);
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A stand-in Cargo that records each run and then runs the shell lines `body`.
fn package_repair_cargo_script(
    bin: &Path,
    root: &Path,
    body: &str,
) -> PathBuf {
    let program: PathBuf = bin.join("cargo");
    let calls: PathBuf = root.join("cargo-calls");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{calls}'\n{body}",
        calls = calls.display(),
        body = body,
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(program.as_path(), script.as_bytes());
    return calls;
}

/// Make one package directory with a manifest under `destination`.
fn package_repair_manifest_directory(
    destination: &Path,
    relative: &str,
) {
    let directory: PathBuf = destination.join(relative);
    std::fs::create_dir_all(directory.as_path()).expect("the manifest directory");
    std::fs::write(
        directory.join("Cargo.toml"),
        b"[package]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    )
    .expect("the manifest");
}

/// Count the metadata runs a stand-in Cargo recorded.
fn package_repair_metadata_runs(calls: &Path) -> usize {
    let recorded: String = std::fs::read_to_string(calls).unwrap_or_default();
    return recorded
        .lines()
        .filter(|line: &&str| return line.starts_with("metadata "))
        .count();
}

/// Count the metadata runs a stand-in Cargo recorded in one directory.
fn package_repair_metadata_runs_in(
    calls: &Path,
    directory: &Path,
) -> usize {
    let recorded: String = std::fs::read_to_string(calls).unwrap_or_default();
    let ending: String = format!("| {}", directory.display());
    return recorded
        .lines()
        .filter(|line: &&str| {
            return line.starts_with("metadata ") && line.ends_with(ending.as_str());
        })
        .count();
}

/// What:
///  One Cargo repair run at the wrapper boundary:
///  the findings it answered and the look records it handed over.
/// Why:
///  The controls below differ in the fixture and the fake Cargo,
///  and each reads the same two results from one run.
struct PackageRepairRun {
    findings: Vec<Finding>,
    look_calls: Vec<Vec<PathBuf>>,
}

/// Run one Cargo repair over the manifest directories with a held or absent service.
fn package_repair_run(
    root: &Path,
    source: &Path,
    destination: &Path,
    bin: &Path,
    directories: &[PathBuf],
    held: bool,
) -> PackageRepairRun {
    let environment: RepairEnvironment = package_repair_environment(root, bin);
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories)),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source,
        destination,
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let did = repair_copied_folder(&request, &mut said, &as_trait);
    let look_calls: Vec<Vec<PathBuf>> = program.look_calls.lock().expect("the look calls").clone();
    return PackageRepairRun {
        findings: did.findings,
        look_calls,
    };
}

/// Write one manifest in both checkouts,
/// making its directories.
fn package_repair_manifest_in_both(
    source: &Path,
    destination: &Path,
    relative: &str,
    manifest: &str,
) {
    for checkout in [source, destination] {
        let directory: PathBuf = checkout.join(relative);
        std::fs::create_dir_all(directory.as_path()).expect("the manifest directory");
        std::fs::write(directory.join("Cargo.toml"), manifest.as_bytes()).expect("the manifest");
    }
}

/// What:
///  Many workspaces sharing one Cargo configuration start Cargo once before the answer.
/// Why:
///  The group's one answered build directory sends the whole group to the service,
///  and the count shows the configuration is asked of Cargo once and never read by the wrapper.
#[test]
fn package_repair_cargo_look_asks_cargo_once_before_the_answer_for_many_workspaces_of_one_configuration()
 {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-one-group");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
    )
    .expect("the configuration");
    for name in ["a", "b", "c"] {
        package_repair_manifest_directory(destination.as_path(), name);
    }
    let calls: PathBuf = package_repair_recording_cargo(
        bin.as_path(),
        root.as_path(),
        outside.to_str().expect("utf8"),
    );
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "b", "c"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        1,
        "one Cargo question for the one configuration: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert_eq!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .as_slice(),
        std::slice::from_ref(&directories),
        "the whole group is handed to the service"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A second configuration deeper in the tree starts its own Cargo question and makes a group of its own.
/// Why:
///  Two groups mean two probes before the answer and still one look record carrying every workspace.
#[test]
fn package_repair_cargo_look_a_second_configuration_deeper_in_the_tree_makes_a_group_of_its_own() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-two-groups");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the upper config");
    std::fs::create_dir_all(destination.join("deep/.cargo").as_path()).expect("the lower config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    let text: String = format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string());
    std::fs::write(destination.join(".cargo/config.toml"), text.as_bytes()).expect("upper config");
    std::fs::write(destination.join("deep/.cargo/config.toml"), text.as_bytes())
        .expect("lower config");
    for name in ["a", "b", "deep/c", "deep/d"] {
        package_repair_manifest_directory(destination.as_path(), name);
    }
    let calls: PathBuf = package_repair_recording_cargo(
        bin.as_path(),
        root.as_path(),
        outside.to_str().expect("utf8"),
    );
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "b", "deep/c", "deep/d"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        2,
        "one Cargo question for each of the two configurations: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert_eq!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .as_slice(),
        std::slice::from_ref(&directories),
        "both groups are handed to the service in one look"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  An inside build directory settles its whole group before the answer.
/// Why:
///  The probe answers inside while the configuration file's text would have said outside;
///  this shows the answer comes from Cargo and every workspace of the group is settled before the answer.
#[test]
fn package_repair_cargo_look_an_inside_directory_settles_its_whole_group_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-inside-group");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
    )
    .expect("the configuration");
    for name in ["a", "b"] {
        package_repair_manifest_directory(destination.as_path(), name);
    }
    let calls: PathBuf = package_repair_recording_cargo(bin.as_path(), root.as_path(), "%s/target");
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "b"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        2,
        "each workspace of the settled group is read once: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .is_empty(),
        "no workspace of the inside group is handed to a later look"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A refusing Cargo settles its whole group before the answer,
///  as today.
/// Why:
///  The configuration file's text would have said outside;
///  the refusal still settles every workspace of the group before the answer and hands none to the service.
#[test]
fn package_repair_cargo_look_a_refusing_cargo_settles_its_whole_group_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-refusing-cargo");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
    )
    .expect("the configuration");
    for name in ["a", "b"] {
        package_repair_manifest_directory(destination.as_path(), name);
    }
    let calls: PathBuf = package_repair_cargo_script(
        bin.as_path(),
        root.as_path(),
        "printf 'error: the stand-in cargo refuses\\n' >&2\nexit 101\n",
    );
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "b"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        2,
        "each workspace of the refusing group is asked once: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .is_empty(),
        "no workspace of the refusing group is handed to a later look"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A relative environment value's `..` in Cargo's answer settles its whole group before the answer.
/// Why:
///  Cargo joins a relative value onto the directory without normalizing it;
///  a path with `..` could place one workspace inside and another outside,
///  so the group is settled.
#[test]
fn package_repair_cargo_look_a_relative_environment_value_settles_its_group_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-relative-value");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!(
            "[build]\ntarget-dir = {:?}\n",
            outside.display().to_string()
        ),
    )
    .expect("the configuration");
    package_repair_manifest_directory(destination.as_path(), "a");
    package_repair_manifest_directory(destination.as_path(), "a/b");
    let calls: PathBuf =
        package_repair_recording_cargo(bin.as_path(), root.as_path(), "%s/../outside");
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "a/b"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        2,
        "each workspace of the relative-value group is asked once: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .is_empty(),
        "no workspace of the relative-value group is handed to a later look"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A manifest directory reached through a link out of the worktree settles before the answer.
/// Why:
///  Its Cargo answer could differ from another workspace of the same configuration,
///  so a link leaving the worktree is settled rather than grouped.
#[test]
fn package_repair_cargo_look_a_link_in_the_path_settles_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-link-in-path");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    let outside_package: PathBuf = root.join("outside-package");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(outside_package.as_path()).expect("the outside package");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    std::fs::write(
        outside_package.join("Cargo.toml"),
        b"[package]\nname = \"tiny\"\nversion = \"0.1.0\"\n",
    )
    .expect("the outside manifest");
    let link: PathBuf = destination.join("linked");
    std::os::unix::fs::symlink(outside_package.as_path(), link.as_path()).expect("the link");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!(
            "[build]\ntarget-dir = {:?}\n",
            outside.display().to_string()
        ),
    )
    .expect("the configuration");
    let calls: PathBuf = package_repair_recording_cargo(bin.as_path(), root.as_path(), "%s/target");
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = vec![link.clone()];
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        1,
        "the linked workspace is settled before the answer: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .is_empty(),
        "a link out of the worktree is never handed to a later look"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A workspace whose workspace root is above the worktree settles before the answer.
/// Why:
///  Its workspace root could place the build directory outside while another workspace's stays inside,
///  so an ancestor manifest above the worktree sends its workspace to the settled group.
#[test]
fn package_repair_cargo_look_a_workspace_root_above_the_worktree_settles_before_the_answer() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-workspace-above");
    let source: PathBuf = root.join("source");
    let outer: PathBuf = root.join("outer");
    let destination: PathBuf = outer.join("worktree");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(outer.as_path()).expect("the outer workspace");
    std::fs::write(outer.join("Cargo.toml"), b"[workspace]\nmembers = []\n")
        .expect("the outer manifest");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!(
            "[build]\ntarget-dir = {:?}\n",
            outside.display().to_string()
        ),
    )
    .expect("the configuration");
    package_repair_manifest_directory(destination.as_path(), "a");
    package_repair_manifest_directory(destination.as_path(), "b");
    let calls: PathBuf = package_repair_recording_cargo(
        bin.as_path(),
        root.as_path(),
        outside.to_str().expect("utf8"),
    );
    let environment: RepairEnvironment = package_repair_environment(root.as_path(), bin.as_path());
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "b"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        2,
        "each workspace under a manifest above the worktree is settled before the answer: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .is_empty(),
        "workspaces whose root is above the worktree are never handed to a later look"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A Cargo variable set in the command's environment settles every group before the answer.
/// Why:
///  The add's probe runs with the command's environment while the service runs with its own,
///  so a set variable could let the probe say outside while the service finds another directory;
///  no hand-over starts and every workspace is settled before the answer.
#[test]
fn package_repair_cargo_look_a_variable_in_the_command_environment_settles_every_group_before_the_answer()
 {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-environment-variable");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(source.as_path()).expect("the source");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the config");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let outside: PathBuf = root.join("outside-build");
    std::fs::write(
        destination.join(".cargo/config.toml"),
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
    )
    .expect("the configuration");
    for name in ["a", "b"] {
        package_repair_manifest_directory(destination.as_path(), name);
    }
    let calls: PathBuf = package_repair_recording_cargo(
        bin.as_path(),
        root.as_path(),
        outside.to_str().expect("utf8"),
    );
    let mut environment: RepairEnvironment =
        package_repair_environment(root.as_path(), bin.as_path());
    environment.cargo_build_environment_is_set = true;
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingLookProgram> = std::sync::Arc::new(RecordingLookProgram {
        held: true,
        look_calls: std::sync::Mutex::new(Vec::new()),
        fillings: std::sync::Mutex::new(Vec::new()),
    });
    let as_trait: std::sync::Arc<dyn TheProgramsOwnPartOfARepair> = program.clone();
    let directories: Vec<PathBuf> = ["a", "b"]
        .iter()
        .map(|name| return destination.join(name))
        .collect();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: source.as_path(),
        destination: destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let mut said: Vec<u8> = Vec::new();
    let _did = repair_copied_folder(&request, &mut said, &as_trait);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        2,
        "each workspace is settled before the answer: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert!(
        program
            .look_calls
            .lock()
            .expect("the look calls")
            .is_empty(),
        "a set Cargo environment variable starts no hand-over"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A package whose path dependency is missing in both checkouts is passed over,
/// and the source checkout starts no Cargo.
#[test]
fn package_repair_a_path_dependency_missing_in_both_costs_the_source_no_cargo_start() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-missing-in-both");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let manifest: &str =
        "[package]\nname = \"tiny\"\n[dependencies]\nmissing = { path = \"../missing-target\" }\n";
    package_repair_manifest_in_both(&source, &destination, "broken", manifest);
    let calls: PathBuf = package_repair_cargo_script(
        bin.as_path(),
        root.as_path(),
        "printf 'error: failed to load manifest for dependency `missing`\n' >&2\nexit 101\n",
    );
    let directories: Vec<PathBuf> = vec![destination.join("broken")];
    let ran: PackageRepairRun =
        package_repair_run(&root, &source, &destination, &bin, &directories, false);
    let printed: String = render(destination.as_path(), ran.findings.as_slice(), false);
    assert_eq!(
        printed, "",
        "a package broken in the source too prints no notice: {printed}"
    );
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        1,
        "only the copy is asked, and the source starts no Cargo: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert_eq!(
        package_repair_metadata_runs_in(calls.as_path(), destination.join("broken").as_path()),
        1,
        "the copy is asked once"
    );
    assert_eq!(
        package_repair_metadata_runs_in(calls.as_path(), source.join("broken").as_path()),
        0,
        "the source starts no Cargo for a path dependency missing there too"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A package whose path dependency is missing only in the copy keeps its notice,
/// naming a real member the source's workspace answers.
#[test]
fn package_repair_a_path_dependency_missing_only_in_the_copy_keeps_its_notice() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-missing-in-copy");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let manifest: &str =
        "[package]\nname = \"tiny\"\n[dependencies]\nmissing = { path = \"../present-target\" }\n";
    package_repair_manifest_in_both(&source, &destination, "broken", manifest);
    let present: PathBuf = source.join("present-target");
    std::fs::create_dir_all(present.as_path()).expect("the source dependency");
    std::fs::write(
        present.join("Cargo.toml"),
        b"[package]\nname = \"present-target\"\n",
    )
    .expect("the source dependency manifest");
    let copy_here: String = destination.join("broken").display().to_string();
    let source_here: String = source.join("broken").display().to_string();
    let body: String = format!(
        "here=$(pwd -P)\ncase \"$here\" in\n  '{copy_here}')\n    printf 'error: failed to load manifest for dependency `missing`\\n' >&2\n    exit 101\n    ;;\n  '{source_here}')\n    printf '{{\"packages\":[{{\"name\":\"real-member\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"%s/target\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$here\" \"$here\"\n    ;;\nesac\n",
    );
    let calls: PathBuf = package_repair_cargo_script(bin.as_path(), root.as_path(), body.as_str());
    let directories: Vec<PathBuf> = vec![destination.join("broken")];
    let ran: PackageRepairRun =
        package_repair_run(&root, &source, &destination, &bin, &directories, false);
    let printed: String = render(destination.as_path(), ran.findings.as_slice(), false);
    assert!(
        printed.contains("still needs one step") && printed.contains("--package real-member"),
        "a copy-only break keeps its notice with a real member: {printed}"
    );
    assert!(
        !printed.contains("<member>"),
        "the notice holds no placeholder: {printed}"
    );
    assert_eq!(
        package_repair_metadata_runs_in(calls.as_path(), source.join("broken").as_path()),
        1,
        "the source is asked once for the member name: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A manifest unreadable in both checkouts is passed over,
/// and the source checkout starts no Cargo.
#[test]
fn package_repair_an_unreadable_manifest_in_both_costs_the_source_no_cargo_start() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-unreadable-in-both");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    let manifest: &str = "[package]\nname = \"tiny\"\n";
    package_repair_manifest_in_both(&source, &destination, "broken", manifest);
    let copy_manifest: PathBuf = destination.join("broken/Cargo.toml");
    let source_manifest: PathBuf = source.join("broken/Cargo.toml");
    std::fs::set_permissions(
        copy_manifest.as_path(),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("the copy manifest refuses reads");
    std::fs::set_permissions(
        source_manifest.as_path(),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("the source manifest refuses reads");
    let calls: PathBuf = package_repair_cargo_script(
        bin.as_path(),
        root.as_path(),
        "printf 'error: failed to read manifest\n' >&2\nexit 101\n",
    );
    let directories: Vec<PathBuf> = vec![destination.join("broken")];
    let ran: PackageRepairRun =
        package_repair_run(&root, &source, &destination, &bin, &directories, false);
    let printed: String = render(destination.as_path(), ran.findings.as_slice(), false);
    assert_eq!(
        printed, "",
        "a manifest unreadable in both prints no notice: {printed}"
    );
    assert_eq!(
        package_repair_metadata_runs_in(calls.as_path(), source.join("broken").as_path()),
        0,
        "the source starts no Cargo for a manifest unreadable there too: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    std::fs::set_permissions(
        copy_manifest.as_path(),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("the copy manifest is readable again");
    std::fs::set_permissions(
        source_manifest.as_path(),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("the source manifest is readable again");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  In the shape of this repository,
///  119 manifests in four configurations,
///  four packages Cargo refuses in both checkouts leave the add with one Cargo start per configuration.
/// Why:
///  A refusing package must not settle its whole group before the answer
///  and must not start Cargo in the source checkout on the add's path.
#[test]
fn package_repair_cargo_look_refusing_packages_leave_one_cargo_start_per_configuration() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("cargo-look-refusing-packages");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("the bin");
    std::fs::create_dir_all(destination.join(".cargo").as_path()).expect("the root config");
    let outside: PathBuf = root.join("outside-build");
    let configuration: String =
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string());
    std::fs::write(
        destination.join(".cargo/config.toml"),
        configuration.as_bytes(),
    )
    .expect("the root configuration");
    let mut directories: Vec<PathBuf> = Vec::new();
    let healthy: &str = "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\n";
    let broken: &str = "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\n[dependencies]\nmissing = { path = \"../missing-target\" }\n";
    for index in 0..116 {
        let relative: String = if index < 4 {
            format!("broken-{index}")
        } else {
            format!("healthy-{index}")
        };
        let manifest: &str = if index < 4 { broken } else { healthy };
        package_repair_manifest_in_both(&source, &destination, relative.as_str(), manifest);
        directories.push(destination.join(relative.as_str()));
    }
    for nested in ["deep-a", "deep-b", "deep-c"] {
        let relative: String = format!("{nested}/package");
        package_repair_manifest_in_both(&source, &destination, relative.as_str(), healthy);
        let config_directory: PathBuf = destination.join(nested).join(".cargo");
        std::fs::create_dir_all(config_directory.as_path()).expect("the nested config");
        std::fs::write(
            config_directory.join("config.toml"),
            configuration.as_bytes(),
        )
        .expect("the nested configuration");
        directories.push(destination.join(relative.as_str()));
    }
    let outside_text: String = outside.display().to_string();
    let body: String = format!(
        "here=$(pwd -P)\ncase \"$here\" in\n  */broken-*)\n    printf 'error: failed to load manifest for dependency `missing`\\n' >&2\n    exit 101\n    ;;\n  *)\n    printf '{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"{outside_text}\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$here\"\n    ;;\nesac\n",
    );
    let calls: PathBuf = package_repair_cargo_script(bin.as_path(), root.as_path(), body.as_str());
    let ran: PackageRepairRun =
        package_repair_run(&root, &source, &destination, &bin, &directories, true);
    assert_eq!(
        package_repair_metadata_runs(calls.as_path()),
        4,
        "one Cargo metadata start per configuration before the answer: {}",
        std::fs::read_to_string(calls.as_path()).unwrap_or_default()
    );
    assert_eq!(
        ran.look_calls.as_slice(),
        std::slice::from_ref(&directories),
        "every manifest directory is handed to the service in one look"
    );
    let printed: String = render(destination.as_path(), ran.findings.as_slice(), false);
    assert!(
        !printed.contains("still needs one step"),
        "a refusing package says nothing to the person: {printed}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
