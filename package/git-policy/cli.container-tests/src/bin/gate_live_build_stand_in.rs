//! Inert Cargo and Podman stand-in for the gate live build corpus tests.
//!
//! What:
//!  Acts as `cargo` or `podman` according to the executable's file name,
//!  records each exact argument array in the case folder's `calls.jsonl`,
//!  and answers from the case folder's `responses.json` templates.
//! Why:
//!  The Rust tests replay exact command ordering and failure branches
//!  without starting real Cargo vendoring or touching any image store.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // An inert fake cargo and podman written for a disposable capture folder.
//! ```

/// Import the file calls of the call log and the response templates.
///
/// What:
///     `OpenOptions` builds how a file is opened (here create and append),
///     `read_to_string` reads one whole text file,
///     and `remove_file` deletes one file;
///     their sibling `std::fs::write` truncates a file and cannot append.
/// Why:
///     the stand-in appends each call to `calls.jsonl`,
///     reads `responses.json`,
///     and removes its own executable when a template asks that the next call fail to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync, unlinkSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    remove_file,
};
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     the stand-in writes the template's output and error text byte for byte,
///     so the replay sees exactly the captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(template.stdout ?? '');
/// ```
use std::io::Write;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned growable one;
///     their sibling `String` cannot join or split path components.
/// Why:
///     the case folder is joined with `calls.jsonl`,
///     `responses.json` and the program's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` returns the template's status as the program's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = template.status ?? 0;
/// ```
use std::process::ExitCode;

/// Import serde's writing and reading traits.
///
/// What:
///     `Serialize` turns a record into JSON and `Deserialize` rebuilds one from JSON text;
///     their sibling a hand-written parser would drift from the captured file shape.
/// Why:
///     `CallRecord` is written to `calls.jsonl`,
///     and `ResponseTemplate` and `Responses` are read from `responses.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(call); JSON.parse(readFileSync('responses.json', 'utf8'));
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// One recorded stand-in invocation.
#[derive(Serialize)]
struct CallRecord {
    /// Executable role selected from the stand-in file name.
    role: String,
    /// Complete argument array passed to the program.
    args: Vec<String>,
}

/// One scripted response template.
#[derive(Deserialize)]
struct ResponseTemplate {
    /// Exit status the stand-in answers,
    /// zero when absent.
    status: Option<i32>,
    /// Standard output text with placeholders,
    /// empty when absent.
    stdout: Option<String>,
    /// Standard error text,
    /// empty when absent.
    stderr: Option<String>,
    /// Remove this executable after answering so the next call fails to start.
    #[serde(rename = "unlinkProgram")]
    unlink_program: Option<bool>,
}

/// Every response template one case folder can script.
#[derive(Deserialize)]
struct Responses {
    /// Response to `cargo metadata`.
    #[serde(rename = "cargoMetadata")]
    cargo_metadata: Option<ResponseTemplate>,
    /// Response to `cargo vendor`.
    #[serde(rename = "cargoVendor")]
    cargo_vendor: Option<ResponseTemplate>,
    /// Responses to consecutive `podman images` calls.
    #[serde(rename = "podmanImages")]
    podman_images: Option<Vec<ResponseTemplate>>,
    /// Response to `podman build`.
    #[serde(rename = "podmanBuild")]
    podman_build: Option<ResponseTemplate>,
    /// Response to `podman image inspect`.
    #[serde(rename = "podmanInspect")]
    podman_inspect: Option<ResponseTemplate>,
    /// Response to `podman image rm`.
    #[serde(rename = "podmanRm")]
    podman_rm: Option<ResponseTemplate>,
    /// Response to any other Cargo call.
    #[serde(rename = "cargoOther")]
    cargo_other: Option<ResponseTemplate>,
}

/// Build one unexpected-call response with status ninety.
fn unexpected(stderr_text: &str) -> ResponseTemplate {
    return ResponseTemplate {
        status: Some(90),
        stdout: Some(String::new()),
        stderr: Some(stderr_text.to_owned()),
        unlink_program: None,
    };
}

/// Derive the build context and crate from a `--manifest-path` argument.
fn manifest_parts(args: &[String]) -> (String, String) {
    let mut manifest: String = String::new();
    for (index, argument) in args.iter().enumerate() {
        if argument == "--manifest-path"
            && let Some(value) = args.get(index + 1)
        {
            manifest = value.clone();
        }
    }
    let marker: &str = "/package/";
    let Some(split) = manifest.rfind(marker) else {
        return (String::new(), String::new());
    };
    let context: String = manifest[..split].to_owned();
    let rest: &str = &manifest[split + marker.len()..];
    let crate_name: String = match rest.strip_suffix("/Cargo.toml") {
        Some(name) => name.to_owned(),
        None => rest.to_owned(),
    };
    return (context, crate_name);
}

/// Replace template placeholders in one response text.
fn substitute(
    text: &str,
    context_path: &str,
    crate_name: &str,
    vendor_json: &str,
) -> String {
    return text
        .replace("<CONTEXT>", context_path)
        .replace("<CRATE>", crate_name)
        .replace("<VENDOR_JSON>", vendor_json);
}

/// Choose the response for one role and argument array.
fn response_for(
    role: &str,
    args: &[String],
    responses: &Responses,
    case_directory: &Path,
) -> ResponseTemplate {
    let first: &str = args.first().map(String::as_str).unwrap_or("");
    if role == "cargo" && first == "metadata" {
        let (context_path, crate_name) = manifest_parts(args);
        let template: Option<&ResponseTemplate> = responses.cargo_metadata.as_ref();
        return match template {
            Some(found) => render_with_placeholders(found, &context_path, &crate_name, ""),
            None => unexpected("unexpected cargo metadata call\n"),
        };
    }
    if role == "cargo" && first == "vendor" {
        let (context_path, crate_name) = manifest_parts(args);
        let mut vendor_path: String = String::new();
        for (index, argument) in args.iter().enumerate() {
            if argument == "--versioned-dirs"
                && let Some(value) = args.get(index + 1)
            {
                vendor_path = value.clone();
            }
        }
        let vendor_json: String =
            serde_json::to_string(vendor_path.as_str()).unwrap_or_else(|_error| {
                return String::from("\"\"");
            });
        return match responses.cargo_vendor.as_ref() {
            Some(found) => {
                render_with_placeholders(found, &context_path, &crate_name, &vendor_json)
            }
            None => unexpected("unexpected cargo vendor call\n"),
        };
    }
    if role == "podman" && first == "images" {
        let count_path: PathBuf = case_directory.join("podman-images-count.txt");
        let count: usize = read_to_string(count_path.as_path())
            .ok()
            .and_then(|text| return text.trim().parse::<usize>().ok())
            .unwrap_or(0);
        let _written = std::fs::write(count_path.as_path(), (count + 1).to_string());
        let empty: Vec<ResponseTemplate> = Vec::new();
        let list: &Vec<ResponseTemplate> = responses.podman_images.as_ref().unwrap_or(&empty);
        if list.is_empty() {
            return unexpected("unexpected podman images call\n");
        }
        let index: usize = if count < list.len() {
            count
        } else {
            list.len() - 1
        };
        return clone_template(&list[index]);
    }
    if role == "podman" && first == "build" {
        return match responses.podman_build.as_ref() {
            Some(found) => clone_template(found),
            None => unexpected("unexpected podman build call\n"),
        };
    }
    if role == "podman" && first == "image" && args.get(1).map(String::as_str) == Some("inspect") {
        return match responses.podman_inspect.as_ref() {
            Some(found) => clone_template(found),
            None => unexpected("unexpected podman inspect call\n"),
        };
    }
    if role == "podman" && first == "image" && args.get(1).map(String::as_str) == Some("rm") {
        return match responses.podman_rm.as_ref() {
            Some(found) => clone_template(found),
            None => unexpected("unexpected podman rm call\n"),
        };
    }
    if role == "cargo" {
        return match responses.cargo_other.as_ref() {
            Some(found) => clone_template(found),
            None => unexpected("unexpected cargo call\n"),
        };
    }
    return unexpected("unexpected stand-in call\n");
}

/// Clone one response template without applying placeholders.
fn clone_template(template: &ResponseTemplate) -> ResponseTemplate {
    return ResponseTemplate {
        status: template.status,
        stdout: template.stdout.clone(),
        stderr: template.stderr.clone(),
        unlink_program: template.unlink_program,
    };
}

/// Render one response template with its placeholders substituted.
fn render_with_placeholders(
    template: &ResponseTemplate,
    context_path: &str,
    crate_name: &str,
    vendor_json: &str,
) -> ResponseTemplate {
    let stdout: String = match template.stdout.as_ref() {
        Some(text) => substitute(text, context_path, crate_name, vendor_json),
        None => String::new(),
    };
    let stderr: String = match template.stderr.as_ref() {
        Some(text) => substitute(text, context_path, crate_name, vendor_json),
        None => String::new(),
    };
    return ResponseTemplate {
        status: template.status,
        stdout: Some(stdout),
        stderr: Some(stderr),
        unlink_program: template.unlink_program,
    };
}

/// Append one invocation record line to the case folder's call log.
fn record_call(
    case_directory: &Path,
    role: &str,
    args: &[String],
) {
    let record: CallRecord = CallRecord {
        role: role.to_owned(),
        args: args.to_vec(),
    };
    let serialized: String = match serde_json::to_string(&record) {
        Ok(text) => text,
        Err(_error) => return,
    };
    let path: PathBuf = case_directory.join("calls.jsonl");
    let mut file = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(path.as_path())
    {
        Ok(opened) => opened,
        Err(_error) => return,
    };
    let _written = file.write_all(format!("{serialized}\n").as_bytes());
}

/// Answer as the scripted Cargo or Podman stand-in.
fn main() -> ExitCode {
    let executable: PathBuf = match std::env::current_exe() {
        Ok(path) => path,
        Err(_error) => return ExitCode::from(1),
    };
    let role: String = executable
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let case_directory: PathBuf = match executable.parent().and_then(|directory| {
        return directory.parent();
    }) {
        Some(directory) => directory.to_path_buf(),
        None => return ExitCode::from(1),
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    record_call(case_directory.as_path(), role.as_str(), args.as_slice());
    let responses_text: String = match read_to_string(case_directory.join("responses.json")) {
        Ok(text) => text,
        Err(_error) => return ExitCode::from(1),
    };
    let responses: Responses = match serde_json::from_str(responses_text.as_str()) {
        Ok(parsed) => parsed,
        Err(_error) => return ExitCode::from(1),
    };
    let response: ResponseTemplate = response_for(
        role.as_str(),
        args.as_slice(),
        &responses,
        case_directory.as_path(),
    );
    if response.unlink_program == Some(true) {
        let _removed = remove_file(executable.as_path());
    }
    let stdout_text: String = response.stdout.unwrap_or_default();
    let stderr_text: String = response.stderr.unwrap_or_default();
    let mut stdout = std::io::stdout();
    let _stdout_written = stdout.write_all(stdout_text.as_bytes());
    let _stdout_flushed = stdout.flush();
    let mut stderr = std::io::stderr();
    let _stderr_written = stderr.write_all(stderr_text.as_bytes());
    let _stderr_flushed = stderr.flush();
    let status: u8 = u8::try_from(response.status.unwrap_or(0)).unwrap_or(1);
    return ExitCode::from(status);
}
