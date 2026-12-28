//! Reading the input duration from the `Duration:` line of FFmpeg's standard error.
//! The rest of FFmpeg's report is drained so a full pipe cannot stop it.

/// Import the reading helpers for FFmpeg's stderr report.
use std::io::{
    BufRead,
    BufReader,
};
/// Import the type of FFmpeg's standard error pipe.
use std::process::ChildStderr;
/// Import the channel sender that carries the parsed duration.
use std::sync::mpsc::Sender;

/// Seconds in one minute of FFmpeg's `HH:MM:SS` duration text.
const SECONDS_PER_MINUTE: f64 = 60.0;
/// Seconds in one hour of FFmpeg's `HH:MM:SS` duration text.
const SECONDS_PER_HOUR: f64 = SECONDS_PER_MINUTE * 60.0;

/// Read FFmpeg's stderr until its `Duration:` line and keep draining after it.
pub(super) fn report_duration(
    stderr: ChildStderr,
    report: Sender<Option<f64>>,
) {
    let mut reader = BufReader::new(stderr);
    let mut line: Vec<u8> = Vec::new();
    let mut answered = false;
    loop {
        line.clear();
        let Ok(read) = reader.read_until(b'\n', &mut line) else {
            break;
        };
        if read == 0 {
            break;
        }
        if answered {
            continue;
        }
        let text = String::from_utf8_lossy(&line);
        if let Some(after_duration) = text.trim_start().strip_prefix("Duration:") {
            let _ = report.send(parse_reported_duration(after_duration));
            answered = true;
        }
    }
    if !answered {
        let _ = report.send(None);
    }
}

/// Read the `HH:MM:SS.xx` value after FFmpeg's `Duration:` label.
pub(super) fn parse_reported_duration(text: &str) -> Option<f64> {
    let value = text.split(',').next()?.trim();
    let mut fields = value.split(':');
    let hours: f64 = fields.next()?.trim().parse().ok()?;
    let minutes: f64 = fields.next()?.trim().parse().ok()?;
    let seconds: f64 = fields.next()?.trim().parse().ok()?;
    if fields.next().is_some() {
        return None;
    }
    let total = hours * SECONDS_PER_HOUR + minutes * SECONDS_PER_MINUTE + seconds;
    if !total.is_finite() || total < 0.0 {
        return None;
    }
    return Some(total);
}
