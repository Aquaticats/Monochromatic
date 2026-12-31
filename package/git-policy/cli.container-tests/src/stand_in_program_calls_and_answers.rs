//! What:
//!  Call recording and prepared-answer replay shared by the stand-in programs.
//! Why:
//!  The inert stand-ins of both Git test packages append the same JSON lines,
//!  advance the same counters and emit the same answer streams,
//!  so one shared module keeps every recorded file's shape and one answer rule.

use serde::Serialize;
use serde_json::Value;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// The owner-only mode the settling stand-in writes its call log with.
pub const OWNER_ONLY_MODE: u32 = 0o600;

pub fn program_name_of(_word: &OsStr) -> String {
    todo!()
}

pub fn required_environment(
    _variable: &str,
    _label: &str,
) -> String {
    todo!()
}

pub fn case_directory(
    _variable: &str,
    _label: &str,
) -> PathBuf {
    todo!()
}

pub fn text_field<'answer>(
    _answer: &'answer Value,
    _key: &str,
) -> Option<&'answer str> {
    todo!()
}

pub fn text_at<'value>(
    _value: Option<&'value Value>,
    _key: &str,
) -> Option<&'value str> {
    todo!()
}

pub fn answers_of(
    _case_dir: &Path,
    _program: &str,
) -> Vec<Value> {
    todo!()
}

pub fn next_call_index(
    _case_dir: &Path,
    _counters_file: &str,
    _key: &str,
) -> usize {
    todo!()
}

pub fn advance_counter(
    _counters_path: &Path,
    _key: &str,
) -> Result<usize, String> {
    todo!()
}

pub fn next_answer(
    _case_dir: &Path,
    _program: &str,
    _answers: &[Value],
) -> Value {
    todo!()
}

pub fn next_answer_of(
    _case_dir: &Path,
    _program: &str,
) -> Value {
    todo!()
}

pub fn append_record_line<T: Serialize>(
    _path: &Path,
    _record: &T,
) -> Result<(), String> {
    todo!()
}

pub fn append_program_call(
    _path: &Path,
    _program: &str,
    _arguments: &[String],
) -> Result<(), String> {
    todo!()
}

pub fn record_program_call(
    _case_dir: &Path,
    _log_name: &str,
    _program: &str,
    _arguments: &[String],
) {
    todo!()
}

pub fn record_program_call_owner_only(
    _case_dir: &Path,
    _log_name: &str,
    _program: &str,
    _arguments: &[String],
) {
    todo!()
}

pub fn try_record_program_call(
    _case_dir: &Path,
    _log_name: &str,
    _program: &str,
    _arguments: &[String],
) -> Result<(), String> {
    todo!()
}

pub fn append_json_line_in_directory<T: Serialize>(
    _directory: &Path,
    _file_name: &str,
    _record: &T,
) {
    todo!()
}

pub fn write_stream(
    _stream: &mut impl Write,
    _text: Option<&str>,
) {
    todo!()
}

pub fn write_live(
    _stream: impl Write,
    _text: &str,
) {
    todo!()
}

pub fn write_line_stream(
    _stream: impl Write,
    _text: &str,
) {
    todo!()
}

/// Sidecar tests for the shared call recorder and prepared-answer replay.
#[cfg(test)]
#[path = "stand_in_program_calls_and_answers_tests.rs"]
mod tests;
