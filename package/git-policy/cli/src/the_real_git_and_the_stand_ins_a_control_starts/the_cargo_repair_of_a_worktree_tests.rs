//! The Cargo repair:
//! metadata parsing,
//! one repair per workspace,
//! the plan for each layout,
//! and the clean arguments.

use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_build_state_plan::BuildStatePlan;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_build_state_plan::StateFacts;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_build_state_plan::plan_build_state;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::clean_arguments;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::CargoTool;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::Done;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::repair_workspace_awaiting;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_workspaces::Workspace;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_workspaces::{
    distinct_workspaces,
    parse_metadata,
    read_workspace,
};
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::ToolLimits;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair::repair_copied_folder;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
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
fn facts(_source_build: &str) -> StateFacts {
    return StateFacts {
        source_has_the_workspace: true,
        destination_build_exists: false,
        destination_build_is_inside: true,
        destination_target_is_inside: true,
    };
}

/// An external build directory that the copy did not carry is left alone,
/// because the copy carried no build state there.
#[test]
fn an_external_build_directory_without_copied_state_is_left_alone() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/new", &["app"]);
    let plan: BuildStatePlan =
        plan_build_state(&destination, Path::new("/w/new"), &facts("/cache/old"));
    assert!(
        matches!(plan, BuildStatePlan::Nothing(_)),
        "a worktree without copied build state is left alone: {plan:?}"
    );
}

/// Under the default layout the build directory is inside the worktree and arrived with `target/`:
/// the add cleans the worktree's own crates out of that state,
/// so no build can trust the copy's artifacts.
#[test]
fn an_in_tree_build_directory_the_copy_carried_is_cleaned_here() {
    let destination: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    let mut carried: StateFacts = facts("/w/old/ws/target");
    carried.destination_build_exists = true;
    let plan: BuildStatePlan = plan_build_state(&destination, Path::new("/w/new"), &carried);
    assert_eq!(plan, BuildStatePlan::Clean);
}

/// An in-tree build directory that did not arrive is left alone:
/// the worktree holds no build state a clean could reach,
/// and `cargo-shadow` fills the build folder at the package's first build.
#[test]
fn an_absent_in_tree_state_is_left_alone() {
    let destination: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    let absent: StateFacts = facts("/w/old/ws/target");
    assert!(
        matches!(
            plan_build_state(&destination, Path::new("/w/new"), &absent),
            BuildStatePlan::Nothing(_)
        ),
        "a worktree without copied build state is left alone"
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
/// planBuildState(destination, root, { ...facts, destinationBuildExists: false }) // Nothing
/// ```
#[test]
fn a_worktree_with_no_build_state_of_its_own_is_never_cleaned() {
    let destination: Workspace = workspace("/w/new/ws", "/cache/new", &["app"]);
    let empty: StateFacts = facts("/cache/old");
    assert!(
        matches!(
            plan_build_state(&destination, Path::new("/w/new"), &empty),
            BuildStatePlan::Nothing(_)
        ),
        "a worktree whose build directory is absent holds nothing a clean would reach, so it is not cleaned: {:?}",
        plan_build_state(&destination, Path::new("/w/new"), &empty)
    );
    // An external build directory that already holds state of its own is kept, not cleaned.
    let mut carried: StateFacts = facts("/cache/old");
    carried.destination_build_exists = true;
    assert!(
        matches!(
            plan_build_state(&destination, Path::new("/w/new"), &carried),
            BuildStatePlan::Nothing(_)
        ),
        "state outside the worktree is kept, not cleaned"
    );
    let mut in_tree: StateFacts = facts("/w/old/ws");
    in_tree.destination_build_exists = true;
    let in_tree_workspace: Workspace = workspace("/w/new/ws", "/w/new/ws/target", &["app"]);
    assert_eq!(
        plan_build_state(&in_tree_workspace, Path::new("/w/new"), &in_tree),
        BuildStatePlan::Clean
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
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("cargo-repair-no-clean");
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
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("cargo-metadata-cut");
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
///  A stand-in program part that hands nothing over.
/// Why:
///   These controls need no service process,
///  so the program's part is a value that answers not held.
struct RecordingProgram;

impl TheProgramsOwnPartOfARepair for RecordingProgram {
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
///  A workspace whose copied build folder lies inside the worktree is cleaned before the add answers.
/// Why:
///   A build started at once on the worktree's own copied build state would reuse the source's paths,
///  so the add reads metadata and cleans that state itself before it returns.
#[test]
fn package_repair_a_workspace_with_a_copied_build_folder_inside_is_settled_before_the_answer() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-inside-settled");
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
    let program: std::sync::Arc<RecordingProgram> = std::sync::Arc::new(RecordingProgram);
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
    let staging: PathBuf = monochromatic_cargo_build_folder_copy::copying_a_build_folder::the_names_a_filling_works_in::staging_of(destination.join("target").as_path());
    assert!(
        destination.join("target").exists(),
        "the copied build folder stays in the worktree and is cleaned there"
    );
    assert!(
        !staging.exists(),
        "the copied build folder is never moved aside: {}",
        staging.display()
    );
    assert!(
        recorded.contains("clean "),
        "the copied build folder is cleaned before the answer: {recorded}"
    );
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
///  the findings it answered.
/// Why:
///  The controls below differ in the fixture and the fake Cargo,
///  and each reads the same result from one run.
struct PackageRepairRun {
    findings: Vec<Finding>,
}

/// Run one Cargo repair over the manifest directories with no service answering.
fn package_repair_run(
    root: &Path,
    source: &Path,
    destination: &Path,
    bin: &Path,
    directories: &[PathBuf],
) -> PackageRepairRun {
    let environment: RepairEnvironment = package_repair_environment(root, bin);
    let common_directory: CommonDirectoryAskedAtMostOnce =
        package_repair_common_directory(root.join("git"));
    let program: std::sync::Arc<RecordingProgram> = std::sync::Arc::new(RecordingProgram);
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
    return PackageRepairRun {
        findings: did.findings,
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

/// A package whose path dependency is missing in both checkouts is passed over,
/// and the source checkout starts no Cargo.
#[test]
fn package_repair_a_path_dependency_missing_in_both_costs_the_source_no_cargo_start() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-missing-in-both");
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
        package_repair_run(&root, &source, &destination, &bin, &directories);
    let printed: String = render(destination.as_path(), ran.findings.as_slice(), false);
    assert_eq!(
        printed, "",
        "a package broken in the source too prints no notice: {printed}"
    );
    assert_eq!(
        package_repair_metadata_runs_in(calls.as_path(), destination.join("broken").as_path()),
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
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-missing-in-copy");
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
        package_repair_run(&root, &source, &destination, &bin, &directories);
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
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("package-repair-unreadable-in-both");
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
        package_repair_run(&root, &source, &destination, &bin, &directories);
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
