//! Sidecar tests for the captured scope accounting watch.

use super::*;
use crate::scope_accounting_cgroup_reader::{
    ScopeAccountingRead,
    ScopeAccountingSample,
    read_scope_accounting,
};
/// Import the FIFO creation call for the held-read fixture.
/// What:
///     `mkfifoat`,
/// `Mode` and `CWD` make a named pipe at one fixture path;
///     their sibling `std::fs` calls make regular files only.
/// Why:
///     the held read blocks on a pipe until the test releases it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await makeStandInNamedPipe({ path: held });
/// ```
use rustix::fs::{
    CWD,
    Mode,
    mkfifoat,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// Milliseconds between fixture watch reads.
const FIXTURE_POLL_MILLISECONDS: u64 = 20;
/// Milliseconds a fixture watch condition may wait before failing.
const CONDITION_DEADLINE_MILLISECONDS: u64 = 5_000;
/// A fixture cgroup path placeholder used in captured records.
const CGROUP_PLACEHOLDER: &str = "<cgroup-path>";
/// A fixture read-time placeholder used in captured records.
const READ_AT_PLACEHOLDER: &str = "<read-at>";

/// Read the captured watch fixture.
fn fixture_json() -> Value {
    let fixture_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/scope-accounting/watch-accounting.json");
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("watch fixture is readable");
    return serde_json::from_slice(&bytes).expect("watch fixture is valid JSON");
}

/// The disposable scratch parent under the package build directory.
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Write the captured initial entries under one fixture cgroup path.
fn write_entries(
    cgroup_path: &Path,
    entries: &Vec<Value>,
) {
    fs::create_dir_all(cgroup_path).expect("cgroup directory is created");
    for entry in entries {
        let relative_text: &str = entry["path"].as_str().expect("entry path is a string");
        let entry_path: PathBuf = cgroup_path.join(relative_text);
        let parent = entry_path.parent().expect("entry path has a parent");
        fs::create_dir_all(parent).expect("entry parent is created");
        let text: &str = entry["text"].as_str().unwrap_or("");
        fs::write(&entry_path, text).expect("entry file is written");
    }
}

/// Render counters as one captured JSON object.
fn counters_value(counters: &BTreeMap<String, u64>) -> Value {
    let mut object = serde_json::Map::new();
    for (name, number) in counters {
        object.insert(name.clone(), Value::from(*number));
    }
    return Value::Object(object);
}

/// Render one sample as the fixture's camel-case record with placeholders.
fn sample_value(sample: &ScopeAccountingSample) -> Value {
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("cgroupPath"),
        Value::String(String::from(CGROUP_PLACEHOLDER)),
    );
    object.insert(
        String::from("readAt"),
        Value::String(String::from(READ_AT_PLACEHOLDER)),
    );
    for (field_name, maybe_number) in [
        ("pidsCurrent", sample.pids_current),
        ("pidsPeak", sample.pids_peak),
        ("pidsMax", sample.pids_max),
        ("memoryCurrentBytes", sample.memory_current_bytes),
        ("memoryPeakBytes", sample.memory_peak_bytes),
        ("memoryMaxBytes", sample.memory_max_bytes),
        ("cpuQuotaMicroseconds", sample.cpu_quota_microseconds),
        ("cpuPeriodMicroseconds", sample.cpu_period_microseconds),
    ] {
        if let Some(number) = maybe_number {
            object.insert(field_name.to_string(), Value::from(number));
        }
    }
    object.insert(
        String::from("pidsEvents"),
        counters_value(&sample.pids_events),
    );
    object.insert(
        String::from("memoryEvents"),
        counters_value(&sample.memory_events),
    );
    object.insert(String::from("cpuStat"), counters_value(&sample.cpu_stat));
    return Value::Object(object);
}

/// Wait,
/// bounded,
/// until a watch condition holds,
/// panicking with the description when the deadline passes.
fn wait_until(
    description: &str,
    mut condition: impl FnMut() -> bool,
) {
    let deadline: Instant = Instant::now() + Duration::from_millis(CONDITION_DEADLINE_MILLISECONDS);
    while !condition() {
        if Instant::now() >= deadline {
            panic!("{description} timed out");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The captured case with the given name.
fn case_named<'fixture>(
    fixture: &'fixture Value,
    case_name: &str,
) -> &'fixture Value {
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        if test_case["name"].as_str() == Some(case_name) {
            return test_case;
        }
    }
    panic!("fixture case {case_name} is missing");
}

#[test]
fn keeps_the_last_figures_a_scope_gave_after_the_scope_and_its_control_group_are_gone() {
    let fixture: Value = fixture_json();
    let test_case: &Value = case_named(
        &fixture,
        "keeps the last figures a scope gave after the control group is gone",
    );
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("app.slice").join("gpc-check-b.scope");
    let entries: &Vec<Value> = test_case["input"]["initialEntries"]
        .as_array()
        .expect("initial entries are a list");
    write_entries(&cgroup_path, entries);
    let watch: ScopeAccountingWatch = watch_scope_accounting(
        &cgroup_path,
        Duration::from_millis(FIXTURE_POLL_MILLISECONDS),
    );
    wait_until("the watch to read the fixture control group", || {
        return watch.last_read() != ScopeAccountingRead::NotRead;
    });
    fs::rename(&cgroup_path, cgroup_path.with_extension("gone"))
        .expect("control group is renamed as gone");
    let gone_path: PathBuf = cgroup_path.with_extension("gone");
    fs::remove_dir_all(&gone_path).expect("gone control group is removed");
    std::thread::sleep(Duration::from_millis(FIXTURE_POLL_MILLISECONDS * 2));
    let kept: ScopeAccountingRead = watch.last_read();
    watch.stop().expect("watch stops cleanly");
    let sample: ScopeAccountingSample = match kept {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => {
            panic!("the watch never read the control group the fixture wrote")
        }
    };
    assert_eq!(sample.pids_peak, Some(434));
    assert_eq!(sample.cpu_stat.get("nr_throttled"), Some(&68));
    assert_eq!(
        sample_value(&sample),
        test_case["outcome"]["read"],
        "the kept reading matches the capture"
    );
}

#[test]
fn never_lets_a_reading_that_lost_its_control_group_part_way_replace_the_whole_reading_before_it() {
    let fixture: Value = fixture_json();
    let test_case: &Value = case_named(
        &fixture,
        "never lets a reading that loses a disk part replace the whole reading before it",
    );
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("app.slice").join("gpc-check-c.scope");
    let entries: &Vec<Value> = test_case["input"]["initialEntries"]
        .as_array()
        .expect("initial entries are a list");
    write_entries(&cgroup_path, entries);
    let whole_read = read_scope_accounting(&cgroup_path, &ScopeAccountingRead::NotRead)
        .expect("subtree-only reading succeeds");
    let whole_sample: ScopeAccountingSample = match whole_read {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => {
            panic!("fixture control group is not whole before the watch")
        }
    };
    let first_read: ScopeAccountingSample = whole_sample.clone();
    let mut delivered: bool = false;
    let watch: ScopeAccountingWatch = watch_scope_accounting_with(
        move |_previous: &ScopeAccountingRead| -> io::Result<ScopeAccountingRead> {
            if !delivered {
                delivered = true;
                return Ok(ScopeAccountingRead::Sample(Box::new(first_read.clone())));
            }
            return Ok(ScopeAccountingRead::NotRead);
        },
        Duration::from_millis(FIXTURE_POLL_MILLISECONDS),
    );
    wait_until("the watch to read the whole control group", || {
        return watch.last_read() != ScopeAccountingRead::NotRead;
    });
    std::thread::sleep(Duration::from_millis(FIXTURE_POLL_MILLISECONDS * 2));
    let kept: ScopeAccountingRead = watch.last_read();
    watch.stop().expect("watch stops cleanly");
    let sample: ScopeAccountingSample = match kept {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => {
            panic!("the watch never kept the whole control group it read")
        }
    };
    assert_eq!(sample.pids_peak, Some(434));
    assert_eq!(sample.pids_events.get("max"), Some(&9));
    assert_eq!(sample.memory_events.get("oom_kill"), Some(&2));
    assert_eq!(sample.cpu_stat.get("nr_throttled"), Some(&68));
    assert_eq!(
        sample_value(&sample),
        test_case["outcome"]["read"],
        "the kept reading matches the capture"
    );
}

/// What:
///  Drives a real watch over a fixture cgroup whose pids.events.local is a pipe held across its removal.
/// Why:
///  the partial reading from the filesystem must answer NotRead while the watch keeps the last whole reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writer = await open(held, 'w');
/// await removeStandInCgroup({ cgroupPath });
/// await writer.close();
/// await watch.stop();
/// expect(watch.lastRead().pidsPeak).toBe(434);
/// ```
#[test]
fn never_lets_a_reading_that_lost_its_control_group_part_way_through_a_real_watch_replace_the_whole_reading_before_it() {
    let fixture: Value = fixture_json();
    let test_case: &Value = case_named(
        &fixture,
        "never lets a reading that loses a disk part replace the whole reading before it",
    );
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("app.slice").join("gpc-check-c.scope");
    // What: `held_name` is the counter file the pipe stands in for.
    // Why:  the fixture names which entry the watch must block on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldName = input.heldFile;
    // ```
    let held_name: &str = test_case["input"]["heldFile"]
        .as_str()
        .expect("heldFile is named");
    // What: `entries` are the fixture entries without the held counter file.
    // Why:  the pipe is made at that path after the first whole reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = initialEntries.filter((entry) => entry.path !== heldName);
    // ```
    let entries: Vec<Value> = test_case["input"]["initialEntries"]
        .as_array()
        .expect("initial entries are a list")
        .iter()
        .filter(|entry| return entry["path"].as_str() != Some(held_name))
        .cloned()
        .collect();
    write_entries(&cgroup_path, &entries);
    let watch: ScopeAccountingWatch = watch_scope_accounting(
        &cgroup_path,
        Duration::from_millis(FIXTURE_POLL_MILLISECONDS),
    );
    wait_until("the watch to read the whole fixture control group", || {
        let read: ScopeAccountingRead = watch.last_read();
        let whole: bool = match read {
            ScopeAccountingRead::Sample(sample) => {
                sample.cpu_stat.get("nr_throttled") == Some(&68)
            }
            ScopeAccountingRead::NotRead => false,
        };
        return whole;
    });
    // What: `held_path` is the file where the held pipe is made.
    // Why:  the next watch reading opens this path and waits for the writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = join(cgroupPath, heldName);
    // ```
    let held_path: PathBuf = cgroup_path.join(held_name);
    // What: `mkfifoat` creates a named pipe with owner-only permissions.
    // Why:  opening it for write waits until the watch's reading reaches this point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await makeStandInNamedPipe({ path: held });
    // ```
    mkfifoat(CWD, held_path.as_path(), Mode::RUSR | Mode::WUSR)
        .expect("the held counter pipe is made");
    // What: `writer` is the open writing end held while the cgroup is removed.
    // Why:  the watch blocks in the read until this descriptor closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = await open(held, 'w');
    // ```
    let writer: fs::File = fs::OpenOptions::new()
        .write(true)
        .open(held_path.as_path())
        .expect("the held pipe opens for writing once the watch reads it");
    fs::remove_dir_all(&cgroup_path).expect("the fixture control group is removed");
    drop(writer);
    watch.stop().expect("watch stops cleanly");
    let kept: ScopeAccountingRead = watch.last_read();
    let sample: ScopeAccountingSample = match kept {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => {
            panic!("the watch never kept the whole control group it read")
        }
    };
    assert_eq!(sample.pids_peak, Some(434));
    assert_eq!(sample.pids_events.get("max"), Some(&9));
    assert_eq!(sample.memory_events.get("oom_kill"), Some(&2));
    assert_eq!(sample.cpu_stat.get("nr_throttled"), Some(&68));
    assert_eq!(
        sample_value(&sample),
        test_case["outcome"]["read"],
        "the kept reading matches the capture"
    );
}

#[test]
fn answers_nothing_for_a_scope_whose_control_group_never_existed() {
    let fixture: Value = fixture_json();
    let test_case: &Value = case_named(
        &fixture,
        "answers nothing for a scope whose control group never existed",
    );
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let cgroup_path: PathBuf = scratch.path().join("app.slice").join("missing.scope");
    let watch: ScopeAccountingWatch = watch_scope_accounting(
        &cgroup_path,
        Duration::from_millis(FIXTURE_POLL_MILLISECONDS),
    );
    std::thread::sleep(Duration::from_millis(FIXTURE_POLL_MILLISECONDS * 2));
    let kept: ScopeAccountingRead = watch.last_read();
    watch.stop().expect("watch stops cleanly");
    assert_eq!(kept, ScopeAccountingRead::NotRead);
    assert_eq!(
        test_case["outcome"]["read"]["kind"].as_str(),
        Some("not-read")
    );
}

#[test]
fn stop_is_idempotent_and_a_read_error_reaches_the_caller_at_stop() {
    let failing_watch: ScopeAccountingWatch = watch_scope_accounting_with(
        |_previous: &ScopeAccountingRead| -> io::Result<ScopeAccountingRead> {
            return Err(io::Error::other("fixture read failure"));
        },
        Duration::from_millis(1),
    );
    std::thread::sleep(Duration::from_millis(10));
    let first_stop: io::Result<()> = failing_watch.stop();
    assert!(first_stop.is_err());
    failing_watch.stop().expect("a repeated stop is a no-op");
}
