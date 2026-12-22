//! Sidecar tests for process status parsing and injected process readings.

use super::*;
use std::fs;
use std::path::PathBuf;

/// Make a disposable directory under the package target folder.
fn target_scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
    fs::create_dir_all(&base).expect("gate measurement scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("gate measurement scratch directory is made");
}

#[test]
fn status_field_reads_kilobytes_and_refuses_surplus_or_malformed_lines() {
    let status = "Name:\tcat\nVmRSS:\t   12 kB\nVmSize: 5 kB extra\nVmPeak: x kB\nVmHWM: 9\n";
    assert_eq!(status_field(status, "VmRSS"), Some(12 * 1_024));
    assert_eq!(status_field(status, "VmSize"), None);
    assert_eq!(status_field(status, "VmPeak"), None);
    assert_eq!(status_field(status, "VmHWM"), Some(9));
    assert_eq!(status_field(status, "NoSuchField"), None);
}

#[test]
fn container_processes_with_orders_heaviest_first_and_narrows_to_count() {
    let tree: tempfile::TempDir = target_scratch("process-order-");
    let scope: PathBuf = tree.path().join("scope.scope");
    fs::create_dir_all(&scope).expect("scope directory is made");
    fs::write(scope.join("cgroup.procs"), "10\n20\n30\n").expect("scope process list writes");
    let mut read_process = |pid: &str| -> io::Result<Option<ProcessRead>> {
        let rss: u64 = match pid {
            "10" => 100,
            "20" => 300,
            "30" => 200,
            _ => 0,
        };
        return Ok(Some(ProcessRead {
            label: format!("program {pid}"),
            rss_bytes: rss,
        }));
    };
    let heaviest: Vec<ContainerProcess> = container_processes_with(
        &scope,
        2,
        &mut read_process,
    )
    .expect("container processes read");
    assert_eq!(heaviest.len(), 2);
    assert_eq!(heaviest[0].pid, 20);
    assert_eq!(heaviest[1].pid, 30);
}

#[test]
fn container_processes_with_reads_both_lists_once_in_first_seen_order() {
    let tree: tempfile::TempDir = target_scratch("process-lists-");
    let scope: PathBuf = tree.path().join("scope.scope");
    fs::create_dir_all(scope.join("container")).expect("scope child directory is made");
    fs::write(scope.join("cgroup.procs"), "10\n20\n").expect("scope process list writes");
    fs::write(scope.join("container/cgroup.procs"), "20\n30\n").expect("child process list writes");
    let mut seen: Vec<String> = Vec::new();
    let mut read_process = |pid: &str| -> io::Result<Option<ProcessRead>> {
        seen.push(pid.to_string());
        return Ok(Some(ProcessRead {
            label: String::from("node -e"),
            rss_bytes: 10,
        }));
    };
    let processes: Vec<ContainerProcess> = container_processes_with(
        &scope,
        8,
        &mut read_process,
    )
    .expect("container processes read");
    assert_eq!(seen, vec![String::from("10"), String::from("20"), String::from("30")]);
    assert_eq!(processes.len(), 3);
}
