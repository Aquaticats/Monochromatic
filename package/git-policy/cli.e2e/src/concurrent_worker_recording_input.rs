//! What:
//!  Construction of the recording process stand-in from one captured launch case.
//! Why:
//!  The launch and foreign tests read head answers,
//!  configured real-Git responses and start behavior from the committed fixture input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only stand-in configured from a captured case input
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_recording_process::{
    FakeResponse,
    FakeStart,
    RecordingProcess,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use serde_json::Value;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::Arc;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::Mutex;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::atomic::AtomicUsize;

/// Build a recording process from one captured launch case input.
pub(crate) fn recording_process_from_input(input: &Value) -> RecordingProcess {
    let head_output: String = input["headOutput"]
        .as_str()
        .expect("launch input names headOutput")
        .to_owned();
    let mut responses: Vec<FakeResponse> = Vec::new();
    for response in input["realGitResponses"]
        .as_array()
        .expect("launch input has realGitResponses")
    {
        let args: Vec<String> = serde_json::from_value(response["args"].clone())
            .expect("response args are a string list");
        let stdout: Option<String> = response["stdout"].as_str().map(str::to_owned);
        let stdout_bytes: Option<Vec<u8>> = if response["stdoutBytes"].is_array() {
            Some(
                serde_json::from_value(response["stdoutBytes"].clone())
                    .expect("response stdoutBytes are a byte array"),
            )
        } else {
            None
        };
        let stderr: String = response["stderr"].as_str().unwrap_or("").to_owned();
        let exit_code: i32 = response["exitCode"]
            .as_i64()
            .map(|code| return i32::try_from(code).unwrap_or(0))
            .unwrap_or(0);
        responses.push(FakeResponse {
            args,
            stdout,
            stdout_bytes,
            stderr,
            exit_code,
        });
    }
    let start_input = &input["start"];
    let kind: &str = start_input["kind"].as_str().expect("start names a kind");
    let start_behavior: FakeStart = match kind {
        "exit" => FakeStart::Exit {
            exit_code: i32::try_from(start_input["exitCode"].as_i64().unwrap_or(0)).unwrap_or(0),
            stdout: start_input["stdout"].as_str().unwrap_or("").to_owned(),
            stderr: start_input["stderr"].as_str().unwrap_or("").to_owned(),
        },
        "hold" => FakeStart::Hold,
        "error" => FakeStart::Error {
            message: start_input["message"].as_str().unwrap_or("").to_owned(),
        },
        _ => panic!("unknown start behavior {kind}"),
    };
    return RecordingProcess {
        head_output,
        real_git_responses: responses,
        start_behavior,
        invocations: Mutex::new(Vec::new()),
        kill_calls: Arc::new(AtomicUsize::new(0)),
    };
}
