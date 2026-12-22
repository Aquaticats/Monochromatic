//! An inert native stand-in for the gate program's external programs:
//! `node`,
//! `podman`,
//! `cargo`,
//! `rustup`,
//! `env` and a test fixture program.
//! It records its argument array,
//! reads scripted answers from a scenario JSON file and never reaches
//! a real container engine,
//! registry,
//! toolchain or network.

use std::collections::BTreeMap;
use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use serde::{
    Deserialize,
    Serialize,
};

/// One recorded call written to the JSONL call log.
#[derive(Serialize)]
struct RecordedCall {
    program: String,
    args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cwd: Option<String>,
}

/// One scripted answer of a stand-in program.
#[derive(Deserialize)]
struct Answer {
    kind: String,
    status: Option<i32>,
    stdout: Option<String>,
    stderr: Option<String>,
    milliseconds: Option<u64>,
    rustc: Option<String>,
}

/// Derive the program word from the executable name the test linked.
fn program_name_of(
    arguments: &[String],
) -> String {
    let Some(first) = arguments.first() else {
        return String::from("unknown");
    };
    let Some(name) = Path::new(first.as_str()).file_name() else {
        return String::from(first.as_str());
    };
    return name.to_string_lossy().into_owned();
}

/// Read the next scripted answer for a program and advance its call counter.
fn next_answer(
    program: &str,
    scenario_path: &str,
    state_directory: &str,
) -> Answer {
    let scenario_text: String =
        std::fs::read_to_string(scenario_path).unwrap_or_default();
    let scenario: BTreeMap<String, Vec<Answer>> =
        serde_json::from_str(scenario_text.as_str()).unwrap_or_default();
    let state_path = Path::new(state_directory).join(format!("{program}.count"));
    let index: usize = std::fs::read_to_string(state_path.as_path())
        .ok()
        .and_then(|text| return text.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let _written = std::fs::write(state_path.as_path(), (index + 1).to_string());
    let Some(answers) = scenario.get(program) else {
        return Answer {
            kind: String::from("static"),
            status: Some(0),
            stdout: Some(String::new()),
            stderr: Some(String::new()),
            milliseconds: None,
            rustc: None,
        };
    };
    let Some(answer) = answers.get(index.min(answers.len().saturating_sub(1))) else {
        return Answer {
            kind: String::from("static"),
            status: Some(0),
            stdout: Some(String::new()),
            stderr: Some(String::new()),
            milliseconds: None,
            rustc: None,
        };
    };
    return Answer {
        kind: answer.kind.clone(),
        status: answer.status,
        stdout: answer.stdout.clone(),
        stderr: answer.stderr.clone(),
        milliseconds: answer.milliseconds,
        rustc: answer.rustc.clone(),
    };
}

/// Main program of the inert stand-in.
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().collect();
    let program: String = program_name_of(arguments.as_slice());
    let child_arguments: Vec<String> = arguments.iter().skip(1).cloned().collect();
    let scenario_path: String = env::var("RV_SCENARIO").unwrap_or_default();
    let calls_path: String = env::var("RV_CALLS").unwrap_or_default();
    let state_directory: String = env::var("RV_STATE").unwrap_or_default();
    if !calls_path.is_empty() {
        let cwd: Option<String> = if env::var("RV_LOG_CWD").as_deref() == Ok("1") {
            env::current_dir()
                .ok()
                .map(|path| return path.to_string_lossy().into_owned())
        } else {
            None
        };
        let record = RecordedCall {
            program: program.clone(),
            args: child_arguments.clone(),
            cwd,
        };
        let line: String = format!(
            "{}\n",
            serde_json::to_string(&record).expect("recorded call serializes")
        );
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(calls_path.as_str())
        {
            let _written = file.write_all(line.as_bytes());
        }
    }
    let answer: Answer = next_answer(program.as_str(), scenario_path.as_str(), state_directory.as_str());
    match answer.kind.as_str() {
        "hold" => {
            std::thread::sleep(std::time::Duration::from_millis(
                answer.milliseconds.unwrap_or(5000),
            ));
            return ExitCode::SUCCESS;
        }
        "nextest-pass" => {
            let control: String = child_arguments.last().cloned().unwrap_or_default();
            let line: String = format!(
                "        PASS [   0.091s] (1/1) monochromatic-git-policy-cli {control}\n"
            );
            let _written = std::io::stdout().write_all(line.as_bytes());
            return ExitCode::SUCCESS;
        }
        "cargo-metadata" => {
            let _written = std::io::stdout()
                .write_all(b"{\"packages\":[{\"targets\":[]}]}\n");
            return ExitCode::SUCCESS;
        }
        "cargo-vendor" => {
            let mut vendor: String = String::new();
            for (index, word) in child_arguments.iter().enumerate() {
                if word == "--versioned-dirs"
                    && let Some(value) = child_arguments.get(index + 1)
                {
                    vendor = value.clone();
                }
            }
            let quoted: String =
                serde_json::to_string(vendor.as_str()).expect("vendor path serializes");
            let text: String = format!(
                "[source.vendored-sources]\ndirectory = {quoted}\n"
            );
            let _written = std::io::stdout().write_all(text.as_bytes());
            return ExitCode::SUCCESS;
        }
        "rustup-which" => {
            let rustc: String = answer.rustc.unwrap_or_default();
            let line: String = format!("{rustc}\n");
            let _written = std::io::stdout().write_all(line.as_bytes());
            return ExitCode::SUCCESS;
        }
        _ => {
            let standard_output: String = answer.stdout.unwrap_or_default();
            let standard_error: String = answer.stderr.unwrap_or_default();
            let _out_written = std::io::stdout().write_all(standard_output.as_bytes());
            let _err_written = std::io::stderr().write_all(standard_error.as_bytes());
            let status: i32 = answer.status.unwrap_or(0);
            let code: u8 = u8::try_from(status).unwrap_or(1);
            return ExitCode::from(code);
        }
    }
}
