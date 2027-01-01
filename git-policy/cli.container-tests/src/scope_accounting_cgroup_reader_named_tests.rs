//! Sidecar tests named from the TypeScript check-scope accounting unit tests.

use super::*;
use crate::scope_accounting_cgroup_path::{
    CheckScopeCgroupPathInput,
    check_scope_cgroup_path,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The disposable scratch parent under the package build directory.
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Write one stand-in cgroup tree from named figure texts.
fn write_figures(
    cgroup_path: &Path,
    figures: &[(&str, &str)],
) {
    fs::create_dir_all(cgroup_path).expect("stand-in cgroup directory is created");
    for (name, text) in figures {
        fs::write(cgroup_path.join(name), format!("{text}\n"))
            .expect("stand-in cgroup figure is written");
    }
}

/// The captured stand-in figures for one loaded check scope.
fn stand_in_figures() -> Vec<(&'static str, &'static str)> {
    return vec![
        ("pids.current", "30"),
        ("pids.peak", "434"),
        ("pids.max", "1024"),
        ("pids.events", "max 9"),
        ("pids.events.local", "max 6"),
        ("memory.current", "893263872"),
        ("memory.peak", "1953531904"),
        ("memory.max", "4294967296"),
        (
            "memory.events",
            "low 0\nhigh 0\nmax 1\noom 5\noom_kill 5\noom_group_kill 0",
        ),
        (
            "memory.events.local",
            "low 0\nhigh 0\nmax 0\noom 2\noom_kill 2\noom_group_kill 0",
        ),
        ("cpu.max", "800000 100000"),
        (
            "cpu.stat",
            "usage_usec 76928181\nuser_usec 54543767\nsystem_usec 22384414\nnr_periods 160\nnr_throttled 68\nthrottled_usec 97294323",
        ),
    ];
}

#[test]
fn names_the_control_group_a_checks_scope_takes_under_the_slice_the_scope_is_started_in() {
    let actual: PathBuf = check_scope_cgroup_path(CheckScopeCgroupPathInput {
        name: "gpc-check-a-20261127T152200-0500",
        root: None,
        user_id: Some(1000),
    });
    assert_eq!(
        actual,
        PathBuf::from(
            "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/gpc-check-a-20261127T152200-0500.scope"
        )
    );
}

#[test]
fn reads_the_peaks_the_bounds_and_the_events_a_checks_scope_counted() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("app.slice").join("gpc-check-a.scope");
    write_figures(&cgroup_path, &stand_in_figures());
    let reading = read_scope_accounting(&cgroup_path, &ScopeAccountingRead::NotRead)
        .expect("reading succeeds");
    let sample: ScopeAccountingSample = match reading {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => {
            panic!("reader found no control group where the fixture wrote one")
        }
    };
    assert_eq!(sample.pids_peak, Some(434));
    assert_eq!(sample.pids_max, Some(1024));
    assert_eq!(sample.pids_events.get("max"), Some(&6));
    assert_eq!(sample.memory_peak_bytes, Some(1_953_531_904));
    assert_eq!(sample.memory_max_bytes, Some(4_294_967_296));
    assert_eq!(sample.memory_events.get("oom_kill"), Some(&2));
    assert_eq!(sample.cpu_quota_microseconds, Some(800_000));
    assert_eq!(sample.cpu_period_microseconds, Some(100_000));
    assert_eq!(sample.cpu_stat.get("nr_periods"), Some(&160));
    assert_eq!(sample.cpu_stat.get("nr_throttled"), Some(&68));
    assert_eq!(sample.cpu_stat.get("usage_usec"), Some(&76_928_181));
}

#[test]
fn takes_the_counters_of_the_scopes_own_bound_and_the_subtree_counters_only_where_the_kernel_writes_no_local_ones()
 {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let with_local: PathBuf = scratch
        .path()
        .join("app.slice")
        .join("gpc-check-local.scope");
    write_figures(&with_local, &stand_in_figures());
    let subtree_only: PathBuf = scratch
        .path()
        .join("app.slice")
        .join("gpc-check-subtree.scope");
    write_figures(
        &subtree_only,
        &[("pids.events", "max 9"), ("memory.events", "oom_kill 5")],
    );
    let local_read = read_scope_accounting(&with_local, &ScopeAccountingRead::NotRead)
        .expect("local reading succeeds");
    let subtree_read = read_scope_accounting(&subtree_only, &ScopeAccountingRead::NotRead)
        .expect("subtree reading succeeds");
    let local: ScopeAccountingSample = match local_read {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => panic!("local reading missing"),
    };
    let subtree: ScopeAccountingSample = match subtree_read {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => panic!("subtree reading missing"),
    };
    assert_eq!(local.pids_events.get("max"), Some(&6));
    assert_eq!(local.memory_events.get("oom_kill"), Some(&2));
    assert_eq!(subtree.pids_events.get("max"), Some(&9));
    assert_eq!(subtree.memory_events.get("oom_kill"), Some(&5));
}

#[test]
fn answers_that_a_scope_was_never_read_when_its_control_group_is_there_but_holds_no_figures() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("gpc-check-removed.scope");
    fs::create_dir_all(&cgroup_path).expect("empty cgroup directory is created");
    assert_eq!(
        read_scope_accounting(&cgroup_path, &ScopeAccountingRead::NotRead)
            .expect("empty directory is readable"),
        ScopeAccountingRead::NotRead
    );
}

#[test]
fn answers_that_a_scope_was_never_read_when_its_control_group_is_not_there() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("gpc-check-gone.scope");
    assert_eq!(
        read_scope_accounting(&cgroup_path, &ScopeAccountingRead::NotRead)
            .expect("missing directory answers not read"),
        ScopeAccountingRead::NotRead
    );
}

#[test]
fn answers_that_a_scope_was_not_read_when_its_control_group_lost_a_part_of_the_reading_it_would_replace()
 {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("app.slice").join("gpc-check-d.scope");
    write_figures(&cgroup_path, &stand_in_figures());
    let whole = read_scope_accounting(&cgroup_path, &ScopeAccountingRead::NotRead)
        .expect("whole reading succeeds");
    let replaced = read_scope_accounting(&cgroup_path, &whole).expect("replacement read succeeds");
    assert_ne!(replaced, ScopeAccountingRead::NotRead);
    fs::remove_file(cgroup_path.join("cpu.stat")).expect("cpu.stat is removed");
    let partial = read_scope_accounting(&cgroup_path, &whole).expect("partial read succeeds");
    assert_eq!(partial, ScopeAccountingRead::NotRead);
    let fresh = read_scope_accounting(&cgroup_path, &ScopeAccountingRead::NotRead)
        .expect("fresh read succeeds");
    assert_ne!(fresh, ScopeAccountingRead::NotRead);
}
