//! What:
//!  Replays the captured process-label and container-process fixtures.
//! Why:
//!  The corpus freezes the naming and listing branches,
//!  and the native helper supplies the live process observations without Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const c of fixture.cases) expect(actual(c.input)).toEqual(c.expected);
//! ```

use super::gate_child_fixture_support::helper_program;
use super::gate_child_fixture_support::read_fixture;
use super::gate_child_fixture_support::scratch_dir;
use super::gate_child_fixture_support::strings;
use git_policy_cli_container_tests::gate_child_container_processes::container_processes;
use git_policy_cli_container_tests::gate_child_container_processes::process_label_of;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::time::Duration;
use std::time::Instant;

/// Start one helper that waits with the given argument array and program link name,
/// and answer once the kernel shows the helper's own command line.
///
/// Right after a start the kernel can still show the command line of the process that started it,
/// which here is the name of the running test,
/// and then for a moment an empty one.
/// A line that is merely not empty is therefore no proof that the helper runs:
/// the wait ends at a line that closes with the arguments given here.
fn start_waiting_child(
    bin_dir: &Path,
    program_name: &str,
    args: &[&str],
) -> Child {
    let link: PathBuf = bin_dir.join(program_name);
    if !link.exists() {
        std::os::unix::fs::symlink(helper_program(), link.as_path())
            .expect("helper link is made");
    }
    let child: Child = Command::new(link.as_path())
        .args(args)
        .env("GATE_CHILD_SCENARIO", "hang")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("native helper starts");
    let pid: u32 = child.id();
    // The kernel closes every argument with a zero byte.
    let own_words: String = format!("{program_name}\0{}\0", args.join("\0"));
    let mut seen: Vec<u8> = Vec::new();
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok(bytes) = fs::read(format!("/proc/{pid}/cmdline")) {
            if bytes.ends_with(own_words.as_bytes()) {
                return child;
            }
            seen = bytes;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    stop_child(child);
    panic!(
        "the helper {program_name} never showed its own command line; the last one read was {:?}",
        String::from_utf8_lossy(seen.as_slice())
    );
}

/// Stop and reap one helper child.
fn stop_child(mut child: Child) {
    let _killed: std::io::Result<()> = child.kill();
    let _waited: std::io::Result<std::process::ExitStatus> = child.wait();
}

/// The token for a live process number in the captured corpus.
fn pid_token(
    pid: u64,
    live_pids: &[u32],
) -> String {
    if live_pids.contains(&u32::try_from(pid).unwrap_or(0)) {
        return String::from("<live-pid>");
    }
    return String::from("<other-pid>");
}

#[test]
fn process_label_fixture_cases_match() {
    let fixture: Value = read_fixture("process-labels.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("label cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let argv: Vec<String> = strings(&case["input"]["argv"]);
        let expected: &Value = &case["expected"];
        let actual: Value = match process_label_of(argv.as_slice()) {
            Some(label) => {
                let mut map = serde_json::Map::new();
                map.insert(String::from("kind"), Value::String(String::from("label")));
                map.insert(String::from("label"), Value::String(label));
                Value::Object(map)
            }
            None => {
                let mut map = serde_json::Map::new();
                map.insert(
                    String::from("kind"),
                    Value::String(String::from("no-label")),
                );
                Value::Object(map)
            }
        };
        assert_eq!(&actual, expected, "process label case {name}");
    }
}

#[test]
fn container_process_fixture_cases_match() {
    let fixture: Value = read_fixture("container-processes.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("process cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let expected: &Value = &case["expected"];
        let count: usize = case["input"]["count"].as_u64().unwrap_or(8) as usize;
        let tree = scratch_dir("process-case-");
        let scope: PathBuf = tree.path().join("scope.scope");
        let bin_dir: PathBuf = tree.path().join("bin");
        fs::create_dir_all(bin_dir.as_path()).expect("helper bin exists");
        let mut children: Vec<Child> = Vec::new();
        let mut live_pids: Vec<u32> = Vec::new();
        if name == "empty cgroup.procs answers no processes" {
            fs::create_dir_all(scope.as_path()).expect("scope exists");
            fs::write(scope.join("cgroup.procs"), "\n").expect("empty list writes");
        } else if name == "directory in cgroup.procs place reports EISDIR" {
            fs::create_dir_all(scope.join("cgroup.procs")).expect("directory list exists");
        } else if name == "missing process records are skipped" {
            fs::create_dir_all(scope.as_path()).expect("scope exists");
            let child: Child = start_waiting_child(bin_dir.as_path(), "node", &["--no-warnings"]);
            live_pids.push(child.id());
            children.push(child);
            fs::write(
                scope.join("cgroup.procs"),
                format!("{}\n999999999\n", children[0].id()),
            )
            .expect("process list writes");
        } else if name == "both process lists deduplicate one live pid" {
            fs::create_dir_all(scope.join("container")).expect("scope child exists");
            let child: Child = start_waiting_child(
                bin_dir.as_path(),
                "gate_child_test_program",
                &["--exact", "fixture::processes::tests::one"],
            );
            live_pids.push(child.id());
            children.push(child);
            fs::write(
                scope.join("cgroup.procs"),
                format!("{}\n", children[0].id()),
            )
            .expect("scope list writes");
            fs::write(
                scope.join("container/cgroup.procs"),
                format!("{}\n", children[0].id()),
            )
            .expect("child list writes");
        } else if name == "narrows to one of two heaviest-listed live processes" {
            fs::create_dir_all(scope.as_path()).expect("scope exists");
            let first: Child = start_waiting_child(
                bin_dir.as_path(),
                "gate_child_test_program",
                &["--exact", "fixture::processes::tests::same"],
            );
            let second: Child = start_waiting_child(
                bin_dir.as_path(),
                "gate_child_test_program",
                &["--exact", "fixture::processes::tests::same"],
            );
            live_pids.push(first.id());
            live_pids.push(second.id());
            fs::write(
                scope.join("cgroup.procs"),
                format!("{}\n{}\n", first.id(), second.id()),
            )
            .expect("scope lists write");
            children.push(first);
            children.push(second);
        }
        let result = container_processes(scope.as_path(), count);
        for child in children {
            stop_child(child);
        }
        let actual: Value = match result {
            Ok(processes) => {
                let mut entries: Vec<Value> = Vec::new();
                for process in processes {
                    let rss_text: &str = if process.rss_bytes > 0 {
                        "<positive-rss>"
                    } else {
                        "<zero-rss>"
                    };
                    let mut map = serde_json::Map::new();
                    map.insert(
                        String::from("pid"),
                        Value::String(pid_token(process.pid, live_pids.as_slice())),
                    );
                    map.insert(
                        String::from("rssBytes"),
                        Value::String(rss_text.to_owned()),
                    );
                    map.insert(String::from("label"), Value::String(process.label));
                    entries.push(Value::Object(map));
                }
                let mut map = serde_json::Map::new();
                map.insert(String::from("ok"), Value::Bool(true));
                map.insert(String::from("processes"), Value::Array(entries));
                Value::Object(map)
            }
            Err(error) => {
                let code: String = crate::gate_child_fixture_support::error_code_name(&error)
                    .unwrap_or("")
                    .to_owned();
                let mut error_map = serde_json::Map::new();
                error_map.insert(String::from("code"), Value::String(code));
                error_map.insert(String::from("name"), Value::String(String::from("Error")));
                let mut map = serde_json::Map::new();
                map.insert(String::from("ok"), Value::Bool(false));
                map.insert(String::from("error"), Value::Object(error_map));
                Value::Object(map)
            }
        };
        assert_eq!(actual, *expected, "container process case {name}");
    }
}
