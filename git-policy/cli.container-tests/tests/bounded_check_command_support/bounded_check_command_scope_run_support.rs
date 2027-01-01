//! Shared helpers for replaying the captured capped scope run cases.

use git_policy_cli_container_tests::bounded_check_command_scope_caps::ScopeCaps;
use git_policy_cli_container_tests::scope_accounting_cgroup_reader::ScopeAccountingRead;
use rustix::process::{
    Pid,
    Signal,
    kill_process,
    test_kill_process,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{
    Child,
    Command,
    Stdio,
};

pub fn caps_from(value: &Value) -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: value["unitCpuQuota"].as_str().expect("quota").to_string(),
        unit_memory_max: value["unitMemoryMax"].as_str().expect("memory").to_string(),
        unit_tasks_max: value["unitTasksMax"].as_f64().expect("tasks"),
        unit_io_weight: value["unitIoWeight"].as_f64().expect("weight"),
    };
}

fn map_value(map: &BTreeMap<String, u64>) -> Value {
    let mut object = serde_json::Map::new();
    for (name, number) in map {
        object.insert(name.clone(), Value::from(*number));
    }
    return Value::Object(object);
}

fn optional_number(value: Option<u64>) -> Value {
    return match value {
        Some(number) => Value::from(number),
        None => Value::Null,
    };
}

pub fn accounting_value(read: &ScopeAccountingRead) -> Value {
    let mut object = serde_json::Map::new();
    match read {
        ScopeAccountingRead::NotRead => {
            object.insert(
                String::from("kind"),
                Value::String(String::from("not-read")),
            );
        }
        ScopeAccountingRead::Sample(sample) => {
            object.insert(String::from("kind"), Value::String(String::from("sample")));
            object.insert(String::from("pidsPeak"), optional_number(sample.pids_peak));
            object.insert(String::from("pidsMax"), optional_number(sample.pids_max));
            object.insert(String::from("pidsEvents"), map_value(&sample.pids_events));
            object.insert(
                String::from("memoryPeakBytes"),
                optional_number(sample.memory_peak_bytes),
            );
            object.insert(
                String::from("memoryMaxBytes"),
                optional_number(sample.memory_max_bytes),
            );
            object.insert(
                String::from("memoryEvents"),
                map_value(&sample.memory_events),
            );
            object.insert(
                String::from("cpuQuotaMicroseconds"),
                optional_number(sample.cpu_quota_microseconds),
            );
            object.insert(
                String::from("cpuPeriodMicroseconds"),
                optional_number(sample.cpu_period_microseconds),
            );
            object.insert(String::from("cpuStat"), map_value(&sample.cpu_stat));
        }
    }
    return Value::Object(object);
}

pub fn process_alive(pid: u32) -> bool {
    let raw: i32 = match i32::try_from(pid) {
        Ok(found) => found,
        Err(_error) => return false,
    };
    let process_id = match Pid::from_raw(raw) {
        Some(found) => found,
        None => return false,
    };
    return test_kill_process(process_id).is_ok();
}

pub fn kill_quietly(pid: u32) {
    if let Ok(raw) = i32::try_from(pid)
        && let Some(process_id) = Pid::from_raw(raw)
    {
        let _sent: Result<(), rustix::io::Errno> = kill_process(process_id, Signal::KILL);
    }
}

pub struct OutsideChild {
    pub child: Child,
}

impl Drop for OutsideChild {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

pub fn start_outside_child(
    program: &str,
    ready_file: &Path,
    environment: &BTreeMap<String, String>,
) -> OutsideChild {
    let mut outside_environment: BTreeMap<String, String> = environment.clone();
    outside_environment.insert(
        String::from("CHECK_TEST_CHILD_READY"),
        ready_file.to_string_lossy().into_owned(),
    );
    let mut child: Child = Command::new(program)
        .args(["-e", "child-ignores-term"])
        .env_clear()
        .envs(&outside_environment)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("outside child starts");
    for _attempt in 0..500 {
        if ready_file.exists() {
            return OutsideChild {
                child,
            };
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let _killed = child.kill();
    let _waited = child.wait();
    panic!("outside child never became ready");
}

pub fn prefix_through_separator(call: &[String]) -> Vec<String> {
    let split: usize = match call.iter().position(|word| return word == "--") {
        Some(index) => index + 1,
        None => call.len(),
    };
    return call[..split].to_vec();
}
