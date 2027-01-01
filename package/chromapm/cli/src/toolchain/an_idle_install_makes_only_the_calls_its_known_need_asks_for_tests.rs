//! What:
//! Controls that an idle install does only the work its known need asks for.
//! Why:
//! A checkout's new worktree runs `install --frozen-lockfile` with every tool already present,
//! and the run must not read the process table,
//! read no other folder's files when it has nothing to do,
//! list one manager's tools once per row or rewrite a link that already matches.

use std::fs;
use std::os::unix::fs::MetadataExt;

use super::context::Host;
use super::fakes::{
    Rig,
    write_executable,
};
use super::install_support::atomic_symlink;
use super::installed_folders::record_folder;
use super::launcher::{
    ensure_launcher,
    record_path,
};
use super::lock::{
    Lock,
    render_lock,
};
use super::manager_installs::{
    Entry,
    Manager,
    Record,
    write_record,
};
use super::model::{
    LockedTool,
    Route,
};
use super::observe::{
    observe_all,
    observe_tool,
};
use super::sync::run_sync;
use super::the_calls_a_run_makes::{
    read_counts,
    reset_read_counts,
};
use super::the_processes_using_a_copy_tests::AProcessTable;

/// A lock naming one pnpm package,
/// as another checkout would have written it.
fn a_lock_naming_a_pnpm_package(package: &str) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"npm:{package}\":{{\"request\":\"npm:{package}@1.2.3\",\
         \"version\":\"1.2.3\",\"route\":\"pnpm\",\"bins\":[\"{package}\"]}}}}}}"
    );
}

/// An empty plan and lock in the rig's checkout,
/// so a run has nothing to install.
fn write_an_empty_project(rig: &Rig) {
    fs::create_dir_all(&rig.scope.exposure_dir)
        .expect("make the exposure folder so the leftovers scan runs");
    fs::write(&rig.scope.plan_file, "{\"schemaVersion\":1,\"tools\":{}}")
        .expect("write the empty plan");
    let lock = Lock {
        tools: Vec::new(),
    };
    fs::write(&rig.scope.lock_file, render_lock(&lock)).expect("write the empty lock");
}

/// Records `count` other folders whose manager install record holds one pnpm package
/// that another folder's lock still names.
fn record_folders_with_one_kept_install(
    rig: &Rig,
    count: usize,
) {
    for index in 0..count {
        let folder = rig._directory.path().join(format!("other-{index}"));
        fs::create_dir_all(folder.join(".cache").join("chromapm-launchers"))
            .expect("make the other folder's launcher folder");
        let package = format!("kept-{index}");
        let entry = format!(
            "{{\"installs\":{{\"npm:{package}\":{{\"id\":\"npm:{package}\",\"scope\":{folder:?},\
             \"route\":\"pnpm\",\"manager\":\"pnpm\",\"package\":\"{package}\",\"version\":\"1.2.3\",\
             \"programs\":[]}}}}}}"
        );
        fs::write(
            folder
                .join(".cache")
                .join("chromapm-launchers")
                .join(".manager-installs.json"),
            entry,
        )
        .expect("write the manager install record");
        let lock = a_lock_naming_a_pnpm_package(&package);
        fs::write(folder.join("chromapm.lock.json"), &lock).expect("write the other lock");
        record_folder(&rig.scope.state_dir, &folder, Some(lock.as_str()))
            .expect("record the other folder");
    }
}

/// Runs one idle install with `folders` other folders and `processes` processes,
/// answering its counts and the programs it started.
fn counts_of_an_idle_install(
    rig: &Rig,
    folders: usize,
    processes: usize,
) -> (super::the_calls_a_run_makes::ReadCounts, Vec<String>) {
    write_an_empty_project(rig);
    record_folders_with_one_kept_install(rig, folders);
    let table = AProcessTable::a_process_table_in(rig._directory.path());
    for pid in 1..=processes {
        table.a_process_mapping(pid as u32, &[]);
    }
    reset_read_counts();
    let host = Host::current();
    run_sync(&rig.scope, &rig.env, &rig.runner, &rig.http, &host)
        .expect("the idle install succeeds");
    return (read_counts(), rig.runner.lines());
}

#[test]
fn an_idle_install_reads_no_other_folder_as_folders_and_processes_grow() {
    let small = Rig::new();
    let (small_counts, small_starts) = counts_of_an_idle_install(&small, 1, 1);
    let large = Rig::new();
    let (large_counts, large_starts) = counts_of_an_idle_install(&large, 4, 20);
    assert!(small_starts.is_empty(), "{small_starts:?}");
    assert!(large_starts.is_empty(), "{large_starts:?}");
    for (folders, counts) in [(1, small_counts), (4, large_counts)] {
        assert_eq!(counts.process_tables, 0, "the process table: {counts:?}");
        assert_eq!(
            counts.folder_entries, 0,
            "no folder record entry read for {folders} other folders: {counts:?}"
        );
        assert_eq!(
            counts.manager_records, 0,
            "no manager record read for {folders} other folders: {counts:?}"
        );
        assert_eq!(
            counts.locks, 0,
            "no lock read to judge {folders} other folders: {counts:?}"
        );
    }
}

#[test]
fn an_install_with_one_removable_version_removes_it_with_the_same_line_as_before() {
    let rig = Rig::new();
    write_an_empty_project(&rig);
    record_folders_with_one_kept_install(&rig, 4);
    rig.install_binary("pnpm", "pnpm");
    let entry = Entry {
        id: "npm:gone".to_string(),
        scope: rig.scope.root.to_string_lossy().to_string(),
        route: Route::Pnpm,
        manager: Manager::Pnpm,
        package: "gone".to_string(),
        version: "1.0.0".to_string(),
        programs: vec!["gone".to_string()],
    };
    let mut record = Record::default();
    record.installs.insert(entry.id.clone(), entry);
    write_record(&rig.context(), &record).expect("write this folder's record");
    rig.runner.answer(
        "pnpm list --global",
        "[{\"dependencies\":{\"gone\":{\"version\":\"1.0.0\"}}}]",
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\":{}}]",
        0,
    );
    let host = Host::current();
    let report = run_sync(&rig.scope, &rig.env, &rig.runner, &rig.http, &host)
        .expect("the install with one removable version succeeds");
    assert_eq!(
        report.removed_manager_installs,
        vec![
            "removed the pnpm package gone 1.0.0 (it was installed for the row npm:gone, which no row of the lock declares any more)"
                .to_string()
        ],
        "{report:?}"
    );
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line == "pnpm remove --global gone"),
        "the manager removes the package: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_link_that_already_points_at_its_target_is_left_alone() {
    let rig = Rig::new();
    let directory = rig._directory.path().join("links");
    fs::create_dir_all(&directory).expect("make the link folder");
    let link = directory.join("name");
    let target = rig._directory.path().join("program");
    write_executable(&target);
    atomic_symlink(&link, &target).expect("make the link");
    let before = fs::symlink_metadata(&link).expect("the link is there");
    atomic_symlink(&link, &target).expect("the same link again");
    let after = fs::symlink_metadata(&link).expect("the link is still there");
    assert_eq!(
        before.ino(),
        after.ino(),
        "an equal link keeps the inode a reader may hold"
    );
}

#[test]
fn a_launch_record_that_already_matches_is_left_alone() {
    let rig = Rig::new();
    let real = rig._directory.path().join("real-program");
    write_executable(&real);
    let launcher = ensure_launcher(&rig.scope, "tool", "git", &real).expect("make the launcher");
    let record = record_path(&launcher);
    let before = fs::metadata(&record).expect("the record is there");
    ensure_launcher(&rig.scope, "tool", "git", &real).expect("the same launcher again");
    let after = fs::metadata(&record).expect("the record is still there");
    assert_eq!(
        before.ino(),
        after.ino(),
        "an equal launch record keeps the inode a reader may hold"
    );
}

#[test]
fn a_bin_config_record_gives_the_version_without_starting_bin_list() {
    let rig = Rig::new();
    rig.install_binary("bin", "bin");
    fs::write(
        &rig.scope.bin_config_file,
        "{\"bins\":{\"/x/pnpm\":{\"path\":\"/x/pnpm\",\"version\":\"v1.2.3\"}}}",
    )
    .expect("write the bin record");
    let tool = rig.lock.tool("pnpm").expect("the sample bin-sourced tool");
    assert_eq!(
        observe_tool(&rig.context(), tool).expect("the observer answers"),
        Some("1.2.3".to_string())
    );
    assert!(
        rig.runner.calls().is_empty(),
        "the installed record proved the version, so no program started: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn one_pnpm_listing_answers_every_pnpm_row_in_one_run() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner.answer(
        "pnpm list --global",
        "[{\"dependencies\":{\"wrangler\":{\"version\":\"4.1.0\"},\"socket\":{\"version\":\"1.0.0\"}}}]",
        0,
    );
    let first = rig.tool("npm:wrangler");
    let mut second: LockedTool = first.clone();
    second.declaration.id = "npm:socket".to_string();
    second.declaration.package_id = Some("socket".to_string());
    let observations = observe_all(&rig.context(), &[first, second]).expect("both observed");
    assert_eq!(observations.len(), 2);
    let listings = rig
        .runner
        .lines()
        .iter()
        .filter(|line| return line.starts_with("pnpm list"))
        .count();
    assert_eq!(listings, 1, "one listing answers both pnpm rows");
}
