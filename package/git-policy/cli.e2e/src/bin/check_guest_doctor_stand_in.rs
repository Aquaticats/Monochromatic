//! Inert native stand-in for the ZFS doctor reference cases and CLI tests.

use serde::{
    Deserialize,
    Serialize,
};
use std::collections::BTreeMap;
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
    set_permissions,
    write,
};
use std::io::{
    self,
    Write,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::ExitCode;

const STAND_IN_DIRECTORY_VARIABLE: &str = "CHECK_GUEST_DOCTOR_STAND_IN_DIR";
const SELECTED_ENVIRONMENT: [&str; 13] = [
    "HOME",
    "TMPDIR",
    "TMP",
    "XDG_RUNTIME_DIR",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "CHECK_HOME",
    "DBUS_SESSION_BUS_ADDRESS",
    "MVM_BACKEND",
    "MVM_PROVIDER_RECORDS_DIR",
    "PATH",
];

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StandInAnswer {
    status: Option<i32>,
    stdout: Option<String>,
    stderr: Option<String>,
    write_last: Option<String>,
    write_file_option: Option<String>,
    make_machine_store: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct StandInConfig {
    #[serde(default)]
    answers: BTreeMap<String, Vec<StandInAnswer>>,
}

#[derive(Serialize)]
struct RecordedCall<'call> {
    program: &'call str,
    args: &'call [String],
    env: BTreeMap<String, String>,
}

fn read_config(case_directory: &Path) -> Result<StandInConfig, String> {
    let path: PathBuf = case_directory.join("standin.json");
    let text: String = read_to_string(path.as_path())
        .map_err(|error| return format!("config cannot be read: {error}"))?;
    return serde_json::from_str::<StandInConfig>(text.as_str())
        .map_err(|error| return format!("config is not valid JSON: {error}"));
}

fn earlier_call_count(
    calls_path: &Path,
    program: &str,
) -> Result<usize, String> {
    let text: String = match read_to_string(calls_path) {
        Ok(read) => read,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("calls file cannot be read: {error}")),
    };
    let mut count: usize = 0;
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: serde_json::Value = serde_json::from_str(line)
            .map_err(|error| return format!("calls line is not valid JSON: {error}"))?;
        if parsed["program"].as_str() == Some(program) {
            count = count.saturating_add(1);
        }
    }
    return Ok(count);
}

fn selected_environment() -> BTreeMap<String, String> {
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    for name in SELECTED_ENVIRONMENT {
        if let Some(value) = std::env::var_os(name) {
            variables.insert(
                name.to_owned(),
                value.to_string_lossy().into_owned(),
            );
        }
    }
    return variables;
}

fn record_call(
    calls_path: &Path,
    program: &str,
    arguments: &[String],
) -> Result<(), String> {
    let record = RecordedCall {
        program,
        args: arguments,
        env: selected_environment(),
    };
    let serialized: String = serde_json::to_string(&record)
        .map_err(|error| return error.to_string())?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path)
        .map_err(|error| return format!("calls file cannot be opened: {error}"))?;
    return file
        .write_all(format!("{serialized}\n").as_bytes())
        .map_err(|error| return format!("calls file cannot be written: {error}"));
}

fn write_owner_only(
    destination: &str,
    content: &str,
) -> Result<(), String> {
    let path: &Path = Path::new(destination);
    if let Some(parent) = path.parent() {
        create_dir_all(parent)
            .map_err(|error| return format!("parent cannot be created: {error}"))?;
    }
    write(path, content.as_bytes())
        .map_err(|error| return format!("file cannot be written: {error}"))?;
    set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|error| return format!("mode cannot be set: {error}"))?;
    return Ok(());
}

fn apply_answer(
    answer: &StandInAnswer,
    program: &str,
    arguments: &[String],
) -> Result<(), String> {
    if answer.make_machine_store == Some(true) && program == "node" {
        let mut name: String = String::new();
        let mut index: usize = 0;
        while index < arguments.len() {
            if arguments[index] == "--name" && index + 1 < arguments.len() {
                name = arguments[index + 1].clone();
            }
            index = index.saturating_add(1);
        }
        let home: String = std::env::var("HOME").unwrap_or_default();
        let store: PathBuf = PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("mvm")
            .join("vms")
            .join(name)
            .join("shared");
        create_dir_all(store.as_path())
            .map_err(|error| return format!("machine store cannot be created: {error}"))?;
    }
    if let Some(content) = answer.write_last.as_deref()
        && let Some(last) = arguments.last()
    {
        write_owner_only(last.as_str(), content)?;
    }
    if let Some(content) = answer.write_file_option.as_deref() {
        let mut index: usize = 0;
        while index < arguments.len() {
            if arguments[index] == "--file" && index + 1 < arguments.len() {
                write_owner_only(arguments[index + 1].as_str(), content)?;
            }
            index = index.saturating_add(1);
        }
    }
    return Ok(());
}

fn give_answer(answer: &StandInAnswer) -> Result<ExitCode, String> {
    if let Some(text) = answer.stdout.as_deref() {
        let mut output = io::stdout();
        output
            .write_all(text.as_bytes())
            .map_err(|error| return format!("stdout cannot be written: {error}"))?;
        let _flushed = output.flush();
    }
    if let Some(text) = answer.stderr.as_deref() {
        let mut errors = io::stderr();
        errors
            .write_all(text.as_bytes())
            .map_err(|error| return format!("stderr cannot be written: {error}"))?;
        let _flushed = errors.flush();
    }
    let status: i32 = answer.status.unwrap_or(0);
    let code: u8 = match u8::try_from(status) {
        Ok(value) => value,
        Err(_out_of_range) => 1,
    };
    return Ok(ExitCode::from(code));
}

fn invoked_program_and_arguments() -> (String, Vec<String>) {
    let words: Vec<String> = std::env::args_os()
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    let program: String = match words.first() {
        Some(first) => match PathBuf::from(first).file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => first.clone(),
        },
        None => String::new(),
    };
    let arguments: Vec<String> = if words.len() > 1 {
        words[1..].to_vec()
    } else {
        Vec::new()
    };
    return (program, arguments);
}

fn run_stand_in() -> Result<ExitCode, String> {
    let case_directory: PathBuf = match std::env::var_os(STAND_IN_DIRECTORY_VARIABLE) {
        Some(value) => PathBuf::from(value),
        None => return Err(String::from("stand-in directory is missing")),
    };
    let (program, arguments): (String, Vec<String>) = invoked_program_and_arguments();
    let calls_path: PathBuf = case_directory.join("calls.jsonl");
    let index: usize = earlier_call_count(calls_path.as_path(), program.as_str())?;
    record_call(calls_path.as_path(), program.as_str(), arguments.as_slice())?;
    let config: StandInConfig = read_config(case_directory.as_path())?;
    let answer: StandInAnswer = match config.answers.get(program.as_str()) {
        Some(list) if !list.is_empty() => {
            let chosen_index: usize = index.min(list.len().saturating_sub(1));
            list[chosen_index].clone()
        }
        _ => StandInAnswer::default(),
    };
    apply_answer(&answer, program.as_str(), arguments.as_slice())?;
    return give_answer(&answer);
}

fn main() -> ExitCode {
    return match run_stand_in() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("check guest doctor stand-in: {message}");
            ExitCode::from(1)
        }
    };
}
