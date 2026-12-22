//! Inert native stand-ins for the forced-act guest driver's captured cases.
//!
//! What:
//!  One executable that acts as `mvm`,
//!  `podman`,
//!  `tar`,
//!  `node` or `cp` from
//!  its argv[0] name,
//!  records the invocation and replays a case config.
//! Why:
//!  The captured TypeScript cases used inert Node stand-ins;
//!  this native helper replays the same answers without Node or shell programs and starts
//!  no guest,
//!  container,
//!  service manager or network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = config[program];
//! ```

use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::exit;
use std::time::Duration;

/// One recorded program invocation.
#[derive(Serialize)]
struct CallRecord<'args> {
    /// The stand-in name the invocation used.
    program: &'args str,
    /// Its complete argument array.
    args: &'args [String],
}

/// Read one optional object from the case config.
fn config_value<'value>(config: &'value Value, key: &str) -> Option<&'value Value> { return config.get(key); }

/// Read one optional string field from a config object.
fn string_field<'value>(
    value: Option<&'value Value>,
    key: &str,
) -> Option<&'value str> {
    return value.and_then(|object| return object.get(key)).and_then(Value::as_str);
}

/// Read one optional integer field from a config object.
fn integer_field(
    value: Option<&Value>,
    key: &str,
) -> Option<i64> {
    return value.and_then(|object| return object.get(key)).and_then(Value::as_i64);
}

/// Read one status value with a default.
fn status_of(value: Option<&Value>, key: &str, fallback: i32) -> i32 {
    return match integer_field(value, key) { Some(found) => found as i32, None => fallback };
}

/// Sleep for a configured duration when positive.
fn sleep_milliseconds(milliseconds: i64) { if milliseconds > 0 { std::thread::sleep(Duration::from_millis(milliseconds as u64)); } }

/// Write one text to a file after making its parent folder.
fn write_file(
    path: &str,
    text: &str,
) -> Result<(), String> {
    let target: &Path = Path::new(path);
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| return error.to_string())?;
    }
    fs::write(target, text.as_bytes()).map_err(|error| return error.to_string())?;
    return Ok(());
}

/// The base name of one path.
fn basename_of(value: &str) -> String {
    let trimmed: &str = value.trim_end_matches('/');
    return match trimmed.rsplit_once('/') {
        Some((_folder, name)) => name.to_owned(),
        None => trimmed.to_owned(),
    };
}

/// Append one call record to the case's JSONL file.
fn record_call(
    case_dir: &Path,
    program: &str,
    args: &[String],
) {
    let record = CallRecord {
        program,
        args,
    };
    let line: String = match serde_json::to_string(&record) {
        Ok(text) => text,
        Err(_) => return,
    };
    let path: PathBuf = case_dir.join("calls.jsonl");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path.as_path()) {
        let _written = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// Answer one mvm invocation from the config.
fn run_mvm(
    config: &Value,
    args: &[String],
) -> i32 {
    let mut subcommand: &str = "";
    for word in args {
        if word == "exec" || word == "pull" || word == "push" {
            subcommand = word.as_str();
            break;
        }
    }
    if subcommand == "push" {
        sleep_milliseconds(integer_field(Some(config), "mvm_push_sleep_ms").unwrap_or(0));
        if let Some(text) = string_field(Some(config), "mvm_push_stdout") {
            print!("{text}");
        }
        if let Some(text) = string_field(Some(config), "mvm_push_stderr") {
            eprint!("{text}");
        }
        return status_of(Some(config), "mvm_push_status", 0);
    }
    if subcommand == "pull" {
        sleep_milliseconds(integer_field(Some(config), "mvm_pull_sleep_ms").unwrap_or(0));
        let host_path: &str = match args.last() {
            Some(word) => word.as_str(),
            None => "",
        };
        let guest_path: &str = match args.len().checked_sub(2).and_then(|index| return args.get(index)) {
            Some(word) => word.as_str(),
            None => "",
        };
        let key: String = basename_of(guest_path);
        let entry: Option<&Value> = config_value(config, "mvm_pull")
            .and_then(|map| return map.get(key.as_str()));
        let Some(chosen_entry) = entry else {
            let _written = write_file(host_path, "");
            return status_of(Some(config), "mvm_pull_status", 0);
        };
        if let Some(text) = chosen_entry.as_str() {
            let _written = write_file(host_path, text);
            return 0;
        }
        let status: i32 = status_of(Some(chosen_entry), "status", 0);
        if status != 0 {
            if let Some(text) = string_field(Some(chosen_entry), "stdout") {
                print!("{text}");
            }
            if let Some(text) = string_field(Some(chosen_entry), "stderr") {
                eprint!("{text}");
            }
            return status;
        }
        let _written = write_file(host_path, string_field(Some(chosen_entry), "text").unwrap_or(""));
        return 0;
    }
    if subcommand == "exec" {
        let has = |word: &str| return args.iter().any(|arg| return arg == word);
        if has("tail") && has("--lines=1") {
            let text: &str = string_field(Some(config), "mvm_tail").unwrap_or("DONE=0\n");
            print!("{text}");
            return status_of(Some(config), "mvm_tail_status", 0);
        }
        if has("test") && has("-e") {
            return status_of(Some(config), "mvm_test_status", 0);
        }
        let last: &str = args.last().map(String::as_str).unwrap_or("");
        if last.ends_with(".launch.sh") {
            return status_of(Some(config), "mvm_launcher_status", 0);
        }
        if last.starts_with("test \"$(hostname)\"") {
            sleep_milliseconds(integer_field(Some(config), "mvm_guest_sleep_ms").unwrap_or(0));
            if let Some(text) = string_field(Some(config), "mvm_guest_stdout") {
                print!("{text}");
            }
            if let Some(text) = string_field(Some(config), "mvm_guest_stderr") {
                eprint!("{text}");
            }
            return status_of(Some(config), "mvm_guest_status", 0);
        }
        if let Some(text) = string_field(Some(config), "mvm_exec_stdout") {
            print!("{text}");
        }
        if let Some(text) = string_field(Some(config), "mvm_exec_stderr") {
            eprint!("{text}");
        }
        return status_of(Some(config), "mvm_exec_status", 0);
    }
    return 0;
}

/// Answer one podman invocation from the config.
fn run_podman(
    config: &Value,
    args: &[String],
) -> i32 {
    if args.first().map(String::as_str) == Some("image")
        && args.get(1).map(String::as_str) == Some("exists")
    {
        if let Some(text) = string_field(Some(config), "podman_image_stdout") {
            print!("{text}");
        }
        if let Some(text) = string_field(Some(config), "podman_image_stderr") {
            eprint!("{text}");
        }
        return status_of(Some(config), "podman_image_exists_status", 0);
    }
    if args.first().map(String::as_str) == Some("run") {
        sleep_milliseconds(integer_field(Some(config), "podman_run_sleep_ms").unwrap_or(0));
        let create: bool = match config.get("podman_create_host_executable").and_then(Value::as_bool) {
            Some(value) => value,
            None => true,
        };
        if create
            && let Some(volume) = args.iter().find(|word| return word.starts_with("--volume="))
        {
            let value: &str = &volume["--volume=".len()..];
            if let Some(split) = value.find(":/opt/forced-act") {
                let context: &str = &value[..split];
                let host_path: String = format!(
                    "{context}/target/release/deps/git_policy_cli-libtest"
                );
                let bytes: &str =
                    string_field(Some(config), "libtest_host_bytes").unwrap_or("libtest-bytes\n");
                let _written = write_file(host_path.as_str(), bytes);
            }
        }
        let default_stdout: &str = "{\"reason\":\"compiler-artifact\",\"executable\":\"/opt/forced-act/target/release/deps/git_policy_cli-libtest\",\"target\":{\"kind\":[\"lib\"]}}\n";
        let stdout: &str =
            string_field(Some(config), "podman_run_stdout").unwrap_or(default_stdout);
        print!("{stdout}");
        if let Some(text) = string_field(Some(config), "podman_run_stderr") {
            eprint!("{text}");
        }
        return status_of(Some(config), "podman_run_status", 0);
    }
    return 0;
}

/// Answer one tar invocation from the config.
fn run_tar(
    config: &Value,
    args: &[String],
) -> i32 {
    for (index, word) in args.iter().enumerate() {
        if word == "--file"
            && let Some(path) = args.get(index + 1)
        {
            let bytes: &str = string_field(Some(config), "tar_bytes").unwrap_or("captured-archive\n");
            let _written = write_file(path.as_str(), bytes);
            break;
        }
    }
    if let Some(text) = string_field(Some(config), "tar_stdout") {
        print!("{text}");
    }
    if let Some(text) = string_field(Some(config), "tar_stderr") {
        eprint!("{text}");
    }
    return status_of(Some(config), "tar_status", 0);
}

/// Answer one node recipe invocation from the config.
fn run_node(
    config: &Value,
    args: &[String],
) -> i32 {
    let step: &str = args.get(1).map(String::as_str).unwrap_or("");
    let by_step: Option<&Value> = config.get("node_status_by_step");
    let status: i32 = match by_step.and_then(|map| return map.get(step)).and_then(Value::as_i64) {
        Some(value) => value as i32,
        None => status_of(Some(config), "node_status", 0),
    };
    if let Some(text) = string_field(Some(config), "node_stdout") {
        print!("{text}");
    }
    if let Some(text) = string_field(Some(config), "node_stderr") {
        eprint!("{text}");
    }
    return status;
}

/// Answer one cp invocation from the config.
fn run_cp(
    config: &Value,
    args: &[String],
) -> i32 {
    let status: i32 = status_of(Some(config), "cp_status", 0);
    if status == 0
        && args.len() >= 2
        && Path::new(args[0].as_str()).exists()
    {
        let _copied = fs::copy(args[0].as_str(), args[1].as_str());
    }
    if let Some(text) = string_field(Some(config), "cp_stdout") {
        print!("{text}");
    }
    if let Some(text) = string_field(Some(config), "cp_stderr") {
        eprint!("{text}");
    }
    return status;
}

/// Replay one invocation and exit with its status.
fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let program: String = match argv.first() {
        Some(word) => basename_of(word.as_str()),
        None => String::from("stand-in"),
    };
    let args: Vec<String> = argv.into_iter().skip(1).collect();
    let case_dir: PathBuf = match std::env::var("CAPTURE_CASE_DIR") {
        Ok(text) => PathBuf::from(text),
        Err(_) => {
            eprintln!("CAPTURE_CASE_DIR missing");
            exit(2);
        }
    };
    let config: Value = match fs::read_to_string(case_dir.join("config.json")) {
        Ok(text) => serde_json::from_str(text.as_str()).unwrap_or(Value::Null),
        Err(_) => Value::Null,
    };
    let delay_key: String = format!("{program}_record_delay_ms");
    sleep_milliseconds(integer_field(Some(&config), delay_key.as_str()).unwrap_or(0));
    record_call(case_dir.as_path(), program.as_str(), args.as_slice());
    let status: i32 = match program.as_str() {
        "mvm" => run_mvm(&config, args.as_slice()),
        "podman" => run_podman(&config, args.as_slice()),
        "tar" => run_tar(&config, args.as_slice()),
        "node" => run_node(&config, args.as_slice()),
        "cp" => run_cp(&config, args.as_slice()),
        _ => 0,
    };
    exit(status);
}
