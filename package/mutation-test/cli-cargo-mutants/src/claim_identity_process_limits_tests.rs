//! What:
//!  Unit controls for case-width arithmetic and process-limit diagnostics.
//! Why:
//!  The TypeScript suite checks the budget bound and the diagnostic words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(casesWithin({ budget: 240, workers: 5, fileTasks: 46, caseTasks: 30, wanted: 4 })).toBe(1);
//! ```

/// Import the process limit functions under test.
use super::{
    CASE_TASKS_VARIABLE,
    CGROUP_ROOT,
    CasesWithinParameters,
    FILE_TASKS_VARIABLE,
    FILE_WORKERS_VARIABLE,
    TASK_BUDGET_VARIABLE,
    cases_within,
    cases_within_run,
    mentions_process_limit,
    nearest_pids_limit,
    own_pids_limit,
    process_limit_message,
};
/// Import filesystem setup calls.
use std::collections::BTreeMap;
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::{
    Builder,
    TempDir,
};

/// Creates a disposable tree under the package build directory.
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix("claim-identity-limits-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// Writes one fixture file after creating its parent directory.
fn write_fixture(
    root: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent");
    }
    fs::write(path, text).expect("fixture file");
}

/// Case width keeps at least one and never exceeds the wanted width.
#[test]
fn sizes_cases_within_budget_bounds() {
    let fixed: CasesWithinParameters = CasesWithinParameters {
        budget: None,
        workers: 8.0,
        file_tasks: 40.0,
        case_tasks: 25.0,
        wanted: 4.0,
    };
    assert_eq!(cases_within(&fixed), 4.0);
    let tiny: CasesWithinParameters = CasesWithinParameters {
        budget: Some(1.0),
        ..fixed
    };
    assert_eq!(cases_within(&tiny), 1.0);
    let huge: CasesWithinParameters = CasesWithinParameters {
        budget: Some(1_000_000.0),
        workers: 1.0,
        ..fixed
    };
    assert_eq!(cases_within(&huge), 4.0);
    for workers in [1.0_f64, 3.0, 8.0] {
        for multiplier in [40.0_f64, 100.0, 1000.0] {
            let budget: f64 = workers * multiplier;
            let parameters: CasesWithinParameters = CasesWithinParameters {
                budget: Some(budget),
                workers,
                file_tasks: 40.0,
                case_tasks: 25.0,
                wanted: 4.0,
            };
            let cases: f64 = cases_within(&parameters);
            assert!((1.0..=4.0).contains(&cases));
            let used: f64 = workers * ((40.0 - 25.0) + (cases * 25.0));
            assert!(used <= budget);
        }
    }
}

/// Environment settings complete the run width or fall back to wanted.
#[test]
fn sizes_run_width_from_environment_map() {
    let mut complete: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    complete.insert(String::from(TASK_BUDGET_VARIABLE), String::from("240"));
    complete.insert(String::from(FILE_WORKERS_VARIABLE), String::from("5"));
    complete.insert(String::from(FILE_TASKS_VARIABLE), String::from("46"));
    complete.insert(String::from(CASE_TASKS_VARIABLE), String::from("30"));
    assert_eq!(cases_within_run(&complete, 4.0), 1.0);
    let mut missing: BTreeMap<String, String> = complete.clone();
    let _removed = missing.remove(TASK_BUDGET_VARIABLE);
    assert_eq!(cases_within_run(&missing, 4.0), 4.0);
    let mut hex: BTreeMap<String, String> = complete;
    hex.insert(String::from(TASK_BUDGET_VARIABLE), String::from("2.4e2"));
    hex.insert(String::from(FILE_WORKERS_VARIABLE), String::from("0x5"));
    assert_eq!(cases_within_run(&hex, 4.0), 1.0);
}

/// The diagnostic names telltale words and ignores near misses.
#[test]
fn recognises_process_limit_failure_words() {
    assert!(mentions_process_limit("Error: spawn podman EAGAIN"));
    assert!(mentions_process_limit(
        "Assertion failed: (0) == (uv_thread_create(t.get(), start_thread, this))"
    ));
    assert!(mentions_process_limit("pthread_create failed"));
    assert!(mentions_process_limit(
        "fork: Resource temporarily unavailable"
    ));
    assert!(mentions_process_limit("ENOENT: no such file or directory") == false);
    assert!(mentions_process_limit("") == false);
    assert!(mentions_process_limit("eagain") == false);
}

/// Control group walks and messages use disposable trees only.
#[test]
fn reads_limits_and_builds_message_from_disposable_tree() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let cgroup_root: &str = CGROUP_ROOT;
    let proc_root: PathBuf = root.join("proc");
    write_fixture(root, "cgroup/user.slice/run.scope/pids.max", "240\n");
    write_fixture(root, "proc/self/cgroup", "0::/user.slice/run.scope\n");
    let leaf: String = format!("{cgroup_root}/user.slice/run.scope");
    let tree_root: String = root.join("cgroup").to_string_lossy().into_owned();
    assert_eq!(
        nearest_pids_limit(tree_root.as_str(), leaf.as_str()).len(),
        0
    );
    let own: Vec<super::PidsLimit> = own_pids_limit(proc_root.as_path(), tree_root.as_str());
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].limit, 240);
    let message: String = process_limit_message("node", proc_root.as_path(), tree_root.as_str());
    assert!(message.contains("pids.max is 240 tasks, threads included"));
    assert!(message.contains(FILE_TASKS_VARIABLE));
    write_fixture(root, "cgroup/pids.max", "64\n");
    let root_limit: Vec<super::PidsLimit> = own_pids_limit(proc_root.as_path(), tree_root.as_str());
    assert_eq!(root_limit.len(), 1);
    assert_eq!(root_limit[0].limit, 240);
    let _missing_root: Vec<super::PidsLimit> =
        nearest_pids_limit(tree_root.as_str(), "/not-under-root");
    assert!(_missing_root.is_empty());
    assert!(
        process_limit_message(
            "node",
            root.join("missing-proc").as_path(),
            tree_root.as_str()
        )
        .contains("no control group sets a limit")
    );
}
