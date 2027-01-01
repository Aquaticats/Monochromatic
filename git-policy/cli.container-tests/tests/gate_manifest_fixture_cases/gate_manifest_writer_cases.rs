use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::Barrier;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::manifest_from_value;
use crate::gate_manifest_fixture_support::manifest_to_value;
use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::read_fixture;
use git_policy_cli_container_tests::gate_manifest::GateContainerRecord;
use git_policy_cli_container_tests::gate_manifest::GateFixtureRoot;
use git_policy_cli_container_tests::gate_manifest::GateManifest;
use git_policy_cli_container_tests::gate_manifest::GateManifestError;
use git_policy_cli_container_tests::gate_manifest::GateRun;
use git_policy_cli_container_tests::gate_manifest_io_error::GateManifestIoError;
use git_policy_cli_container_tests::gate_manifest_writer::gate_manifest_writer_with;
use serde_json::Value;

fn empty_manifest() -> GateManifest {
    return GateManifest {
        evidence_directory: String::new(),
        base: String::new(),
        base_tag: String::new(),
        cachyos_image: String::new(),
        cachyos_image_id: String::new(),
        image: String::new(),
        fixture_root: GateFixtureRoot {
            path: String::new(),
            mount: String::new(),
        },
        limits: Vec::new(),
        clippy_limits: Vec::new(),
        run: GateRun {
            id: String::new(),
            label: String::new(),
            containers: Vec::new(),
        },
        user: String::new(),
    };
}

fn events_value(events: &Arc<Mutex<Vec<String>>>) -> Value {
    let guard = events.lock().expect("events lock is held");
    let items: Vec<Value> = guard
        .iter()
        .map(|event| return Value::String(event.clone()))
        .collect();
    return Value::Array(items);
}

fn error_result(error: &GateManifestError) -> Value {
    let error_value = object_value(vec![
        ("name", Value::String(error.name().to_string())),
        ("message", Value::String(error.message())),
    ]);
    return object_value(vec![
        ("status", Value::String("rejected".to_string())),
        ("error", error_value),
    ]);
}

fn fulfilled_result() -> Value {
    return object_value(vec![("status", Value::String("fulfilled".to_string()))]);
}

fn results_of(
    first: Result<(), GateManifestError>,
    second: Result<(), GateManifestError>,
) -> Value {
    let mut results: Vec<Value> = Vec::new();
    match first {
        Ok(()) => results.push(fulfilled_result()),
        Err(error) => results.push(error_result(&error)),
    }
    match second {
        Ok(()) => results.push(fulfilled_result()),
        Err(error) => results.push(error_result(&error)),
    }
    return Value::Array(results);
}

#[test]
fn gate_manifest_writer_cases_match_captured_event_order() {
    let fixture: Value = read_fixture("manifest-writer.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let operation: &str = case["operation"].as_str().expect("operation is text");
        if operation == "writer-concurrent-success" {
            let events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let barrier: Arc<Barrier> = Arc::new(Barrier::new(3));
            let event_writer = Arc::clone(&events);
            let writer = gate_manifest_writer_with(empty_manifest, move |_manifest| {
                event_writer
                    .lock()
                    .expect("events lock is held")
                    .push("start".to_string());
                thread::sleep(Duration::from_millis(10));
                event_writer
                    .lock()
                    .expect("events lock is held")
                    .push("end".to_string());
                return Ok(());
            });
            let statuses: Vec<bool> = thread::scope(|scope| {
                let mut handles = Vec::new();
                for _ in 0..2 {
                    let start_barrier = Arc::clone(&barrier);
                    let borrowed_writer = &writer;
                    handles.push(scope.spawn(move || {
                        start_barrier.wait();
                        return borrowed_writer.write_manifest().is_ok();
                    }));
                }
                barrier.wait();
                let mut collected: Vec<bool> = Vec::new();
                for handle in handles {
                    collected.push(handle.join().expect("writer thread joined"));
                }
                return collected;
            });
            assert_eq!(
                events_value(&events),
                case["expected"]["events"],
                "case {name}"
            );
            let results: Vec<Value> = statuses
                .iter()
                .map(|ok| {
                    return if *ok {
                        fulfilled_result()
                    } else {
                        object_value(vec![("status", Value::String("rejected".to_string()))])
                    };
                })
                .collect();
            assert_eq!(
                Value::Array(results),
                case["expected"]["results"],
                "case {name}"
            );
            continue;
        }
        if operation == "writer-sequential-failure-then-success" {
            let events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let calls = AtomicUsize::new(0);
            let event_writer = Arc::clone(&events);
            let writer = gate_manifest_writer_with(empty_manifest, move |_manifest| {
                let call: usize = calls.fetch_add(1, Ordering::SeqCst) + 1;
                event_writer
                    .lock()
                    .expect("events lock is held")
                    .push(format!("start:{call}"));
                if call == 1 {
                    event_writer
                        .lock()
                        .expect("events lock is held")
                        .push("end:1:error".to_string());
                    return Err(GateManifestError::Write(GateManifestIoError::new(
                        io::Error::other("first write refused"),
                    )));
                }
                event_writer
                    .lock()
                    .expect("events lock is held")
                    .push("end:2:ok".to_string());
                return Ok(());
            });
            let first = writer.write_manifest();
            let second = writer.write_manifest();
            assert_eq!(
                events_value(&events),
                case["expected"]["events"],
                "case {name}"
            );
            assert_eq!(
                results_of(first, second),
                case["expected"]["results"],
                "case {name}"
            );
            continue;
        }
        if operation == "writer-concurrent-failure-then-success" {
            let events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let calls = AtomicUsize::new(0);
            let event_writer = Arc::clone(&events);
            let (started_sender, started_receiver) = mpsc::channel();
            let writer = gate_manifest_writer_with(empty_manifest, move |_manifest| {
                let call: usize = calls.fetch_add(1, Ordering::SeqCst) + 1;
                event_writer
                    .lock()
                    .expect("events lock is held")
                    .push(format!("start:{call}"));
                if call == 1 {
                    started_sender.send(()).expect("started receiver waits");
                    thread::sleep(Duration::from_millis(10));
                    event_writer
                        .lock()
                        .expect("events lock is held")
                        .push("end:1:error".to_string());
                    return Err(GateManifestError::Write(GateManifestIoError::new(
                        io::Error::other("first concurrent write refused"),
                    )));
                }
                event_writer
                    .lock()
                    .expect("events lock is held")
                    .push("end:2:ok".to_string());
                return Ok(());
            });
            let (first, second) = thread::scope(|scope| {
                let borrowed_writer = &writer;
                let handle = scope.spawn(|| return borrowed_writer.write_manifest());
                started_receiver.recv().expect("first write entered");
                let second_outcome = writer.write_manifest();
                let first_outcome = handle.join().expect("first writer joined");
                return (first_outcome, second_outcome);
            });
            assert_eq!(
                events_value(&events),
                case["expected"]["events"],
                "case {name}"
            );
            assert_eq!(
                results_of(first, second),
                case["expected"]["results"],
                "case {name}"
            );
            continue;
        }
        if operation == "writer-current-state-per-call" {
            let expected_manifests = case["expected"]["manifests"]
                .as_array()
                .expect("expected manifests is a list");
            let initial = manifest_from_value(&expected_manifests[0], Path::new("/"));
            let updated = manifest_from_value(&expected_manifests[1], Path::new("/"));
            let manifests: Arc<Mutex<Vec<GateManifest>>> = Arc::new(Mutex::new(Vec::new()));
            let containers: Arc<Mutex<Vec<GateContainerRecord>>> = Arc::new(Mutex::new(Vec::new()));
            let manifest_containers = Arc::clone(&containers);
            let written_manifests = Arc::clone(&manifests);
            let writer = gate_manifest_writer_with(
                move || {
                    let current = manifest_containers
                        .lock()
                        .expect("containers lock is held")
                        .clone();
                    let mut manifest = initial.clone();
                    manifest.run.containers = current;
                    return manifest;
                },
                move |manifest| {
                    written_manifests
                        .lock()
                        .expect("manifests lock is held")
                        .push(manifest);
                    return Ok(());
                },
            );
            writer.write_manifest().expect("first write succeeds");
            containers
                .lock()
                .expect("containers lock is held")
                .extend(updated.run.containers.iter().cloned());
            writer.write_manifest().expect("second write succeeds");
            let collected: Vec<Value> = manifests
                .lock()
                .expect("manifests lock is held")
                .iter()
                .map(|manifest| return manifest_to_value(manifest))
                .collect();
            assert_eq!(
                Value::Array(collected),
                case["expected"]["manifests"],
                "case {name}"
            );
            continue;
        }
        panic!("unknown writer operation {operation}");
    }
}
