//! What:
//!  The over-limit stream answer of the inert Podman stand-in role:
//!  it writes past the capture limit,
//!  waits when the scenario says so and leaves its marker.
//! Why:
//!  Keeping this one answer beside the Podman dispatcher leaves each file inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.stdout.write('a'.repeat(bytes)); if (sleepMilliseconds > 0) await sleep(sleepMilliseconds);
//! ```

/// Import filesystem writes for the overflow marker.
use std::fs;
/// Import exit statuses.
use std::process::ExitCode;
/// Import the sleep used by the overflow answer.
use std::time::Duration;
/// Import the shared status reader.
use crate::test_container_workflow_standin_common::status_of;

/// Write one stream past the capture limit,
/// wait,
/// then leave a marker.
pub(super) fn write_overflow_response(config: &serde_json::Value) -> ExitCode {
    let bytes: usize = config
        .get("bytes")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| return usize::try_from(value).ok())
        .unwrap_or(67_108_864 + 8_192);
    let sleep_milliseconds: u64 = config
        .get("sleepMilliseconds")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    let mut output = std::io::stdout().lock();
    let chunk: Vec<u8> = vec![b'a'; 1_048_576];
    let mut remaining: usize = bytes;
    while remaining > 0 {
        let take: usize = remaining.min(chunk.len());
        if std::io::Write::write_all(&mut output, &chunk[..take]).is_err() {
            break;
        }
        remaining -= take;
    }
    let _flushed: std::io::Result<()> = std::io::Write::flush(&mut output);
    drop(output);
    if sleep_milliseconds > 0 {
        std::thread::sleep(Duration::from_millis(sleep_milliseconds));
    }
    if let Some(marker) = config
        .get("markerFile")
        .and_then(serde_json::Value::as_str)
    {
        let _written: std::io::Result<()> = fs::write(marker, b"1");
    }
    return ExitCode::from(u8::try_from(status_of(config.get("status"))).unwrap_or(0));
}
