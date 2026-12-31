//! What:
//!  Sidecar tests for the call recorder and prepared-answer replay shared by stand-in programs.
//! Why:
//!  Every stand-in writes its call file and consumes its scripted answers through these helpers,
//!  so one changed record shape or counter rule would change what the cases read.

/// Import the serializer for one custom recorded call in a test.
use serde::Serialize;
/// Import the filesystem calls the tests use to seed and read case files.
use std::fs;
/// Import the trait that reads a file's mode in a test.
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

use super::{
    OWNER_ONLY_MODE,
    advance_counter,
    answers_of,
    append_json_line_in_directory,
    append_program_call,
    append_record_line,
    append_record_line_owner_only,
    next_answer_of,
    next_call_index,
    program_name_of,
    record_program_call,
    text_at,
    text_field,
    write_live,
    write_stream,
};

/// The stand-in program name every test records.
const PROGRAM: &str = "mvm";
/// The first argument word every test records.
const FIRST_WORD: &str = "push";
/// The second argument word every test records.
const SECOND_WORD: &str = "guest-a";
/// The argument words every test records.
const ARGUMENTS: &[&str] = &[FIRST_WORD, SECOND_WORD];
/// The answers folder name every stand-in reads under its case folder.
const ANSWERS_FOLDER: &str = "standins";
/// The answer file name of [`PROGRAM`].
const ANSWERS_FILE: &str = "mvm.json";
/// The counters file name the shared answer replay reads.
const COUNTERS_FILE: &str = "standin-counters.json";
/// The calls file name the shared call recorder appends to.
const CALLS_FILE: &str = "standin-calls.jsonl";
/// The invocations file name of the directory-recording helper.
const INVOCATIONS_FILE: &str = "invocations.jsonl";

/// Make one disposable scratch folder under the package's build folder.
fn scratch_case() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("scratch parent is made");
    return tempfile::tempdir_in(parent.as_path()).expect("scratch folder is made");
}

/// Read the recorded argument words as owned strings.
fn argument_words() -> Vec<String> {
    return ARGUMENTS
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
}

/// Seed the scripted answers of [`PROGRAM`] in one case folder.
fn write_answers(
    case_dir: &Path,
    answers: &serde_json::Value,
) {
    let folder: PathBuf = case_dir.join(ANSWERS_FOLDER);
    fs::create_dir_all(folder.as_path()).expect("answers folder is made");
    fs::write(
        folder.join(ANSWERS_FILE).as_path(),
        serde_json::to_string(answers).expect("answers serialize"),
    )
    .expect("answers file is written");
}

/// Seed one counters map in a file.
fn write_counters(
    path: &Path,
    key: &str,
    count: usize,
) {
    let mut counters: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    counters.insert(key.to_owned(), count);
    fs::write(
        path,
        serde_json::to_string(&counters).expect("counters serialize"),
    )
    .expect("counters file is written");
}

/// Read the counters map back from a file.
fn read_counters(path: &Path) -> std::collections::BTreeMap<String, usize> {
    let text: String = fs::read_to_string(path).expect("counters file is read");
    return serde_json::from_str(text.as_str()).expect("counters file is JSON");
}

/// Parse one JSON value in a test.
fn parse_json(text: &str) -> serde_json::Value {
    return serde_json::from_str(text).expect("test JSON is valid");
}

#[test]
fn text_field_and_text_at_read_only_string_members() {
    let answer: serde_json::Value = parse_json("{\"stdout\":\"hello\",\"status\":3}");
    assert_eq!(text_field(&answer, "stdout"), Some("hello"));
    assert_eq!(text_field(&answer, "status"), None);
    assert_eq!(text_at(Some(&answer), "stdout"), Some("hello"));
    assert_eq!(text_at(None, "stdout"), None);
}

#[test]
fn answers_of_missing_file_is_empty_and_reads_existing_answers() {
    let scratch: tempfile::TempDir = scratch_case();
    let case_dir: &Path = scratch.path();
    assert!(answers_of(case_dir, PROGRAM).is_empty());
    let answers: serde_json::Value =
        parse_json(format!("[{{\"stdout\":\"{FIRST_WORD}\"}}]").as_str());
    write_answers(case_dir, &answers);
    let read: Vec<serde_json::Value> = answers_of(case_dir, PROGRAM);
    assert_eq!(read.len(), 1);
    assert_eq!(text_field(&read[0], "stdout"), Some(FIRST_WORD));
}

#[test]
fn next_answer_repeats_the_last_answer_and_advances_the_counter() {
    let scratch: tempfile::TempDir = scratch_case();
    let case_dir: &Path = scratch.path();
    let answers: serde_json::Value = parse_json(
        format!("[{{\"stdout\":\"{FIRST_WORD}\"}},{{\"stdout\":\"{SECOND_WORD}\"}}]").as_str(),
    );
    write_answers(case_dir, &answers);
    assert_eq!(
        text_field(&next_answer_of(case_dir, PROGRAM), "stdout"),
        Some(FIRST_WORD)
    );
    assert_eq!(
        text_field(&next_answer_of(case_dir, PROGRAM), "stdout"),
        Some(SECOND_WORD)
    );
    assert_eq!(
        text_field(&next_answer_of(case_dir, PROGRAM), "stdout"),
        Some(SECOND_WORD)
    );
    let counters = read_counters(case_dir.join(COUNTERS_FILE).as_path());
    assert_eq!(counters.get(PROGRAM), Some(&3));
}

#[test]
fn next_answer_of_a_missing_answers_file_is_null() {
    let scratch: tempfile::TempDir = scratch_case();
    let answer: serde_json::Value = next_answer_of(scratch.path(), PROGRAM);
    assert_eq!(answer, serde_json::Value::Null);
}

#[test]
fn next_call_index_returns_and_advances_the_previous_count() {
    let scratch: tempfile::TempDir = scratch_case();
    let case_dir: &Path = scratch.path();
    let counters_path: PathBuf = case_dir.join(COUNTERS_FILE);
    let seeded: usize = 7;
    write_counters(counters_path.as_path(), PROGRAM, seeded);
    assert_eq!(next_call_index(case_dir, COUNTERS_FILE, PROGRAM), seeded);
    assert_eq!(
        next_call_index(case_dir, COUNTERS_FILE, PROGRAM),
        seeded + 1
    );
    assert_eq!(
        read_counters(counters_path.as_path()).get(PROGRAM),
        Some(&(seeded + 2))
    );
}

#[test]
fn advance_counter_returns_the_previous_count_and_reports_a_failed_write() {
    let scratch: tempfile::TempDir = scratch_case();
    let counters_path: PathBuf = scratch.path().join(COUNTERS_FILE);
    assert_eq!(
        advance_counter(counters_path.as_path(), PROGRAM).expect("counter advances"),
        0
    );
    assert_eq!(
        read_counters(counters_path.as_path()).get(PROGRAM),
        Some(&1)
    );
    let missing: PathBuf = scratch.path().join("missing/counters.json");
    assert!(advance_counter(missing.as_path(), PROGRAM).is_err());
}

#[test]
fn record_program_call_appends_one_json_line_per_call() {
    let scratch: tempfile::TempDir = scratch_case();
    let case_dir: &Path = scratch.path();
    let words: Vec<String> = argument_words();
    record_program_call(case_dir, CALLS_FILE, PROGRAM, words.as_slice(), None);
    record_program_call(case_dir, CALLS_FILE, PROGRAM, words.as_slice(), None);
    let text: String =
        fs::read_to_string(case_dir.join(CALLS_FILE).as_path()).expect("calls file is read");
    let expected_line: String =
        format!("{{\"program\":\"{PROGRAM}\",\"args\":[\"{FIRST_WORD}\",\"{SECOND_WORD}\"]}}\n");
    assert_eq!(text, format!("{expected_line}{expected_line}"));
}

#[test]
fn record_program_call_creates_the_log_owner_only_when_a_mode_is_given() {
    let scratch: tempfile::TempDir = scratch_case();
    let case_dir: &Path = scratch.path();
    let words: Vec<String> = argument_words();
    record_program_call(
        case_dir,
        CALLS_FILE,
        PROGRAM,
        words.as_slice(),
        Some(OWNER_ONLY_MODE),
    );
    let calls_path: PathBuf = case_dir.join(CALLS_FILE);
    let metadata = fs::metadata(calls_path.as_path()).expect("calls file metadata reads");
    assert_eq!(metadata.permissions().mode() & 0o777, OWNER_ONLY_MODE);
}

#[test]
fn append_program_call_appends_the_shared_record_at_an_explicit_path() {
    let scratch: tempfile::TempDir = scratch_case();
    let path: PathBuf = scratch.path().join(CALLS_FILE);
    let words: Vec<String> = argument_words();
    append_program_call(path.as_path(), PROGRAM, words.as_slice()).expect("call appends");
    let text: String = fs::read_to_string(path.as_path()).expect("calls file is read");
    assert_eq!(
        text,
        format!("{{\"program\":\"{PROGRAM}\",\"args\":[\"{FIRST_WORD}\",\"{SECOND_WORD}\"]}}\n")
    );
}

#[test]
fn append_record_line_appends_a_custom_record_and_reports_a_failed_write() {
    #[derive(Serialize)]
    struct CustomRecord<'call> {
        role: &'call str,
        args: &'call [String],
    }
    let scratch: tempfile::TempDir = scratch_case();
    let path: PathBuf = scratch.path().join(CALLS_FILE);
    let words: Vec<String> = argument_words();
    let record = CustomRecord {
        role: PROGRAM,
        args: words.as_slice(),
    };
    append_record_line(path.as_path(), &record).expect("record appends");
    let text: String = fs::read_to_string(path.as_path()).expect("custom calls file is read");
    assert_eq!(
        text,
        format!("{{\"role\":\"{PROGRAM}\",\"args\":[\"{FIRST_WORD}\",\"{SECOND_WORD}\"]}}\n")
    );
    let missing: PathBuf = scratch.path().join("missing/calls.jsonl");
    assert!(append_record_line(missing.as_path(), &record).is_err());
}

#[test]
fn append_record_line_owner_only_creates_the_file_with_its_mode() {
    let scratch: tempfile::TempDir = scratch_case();
    let path: PathBuf = scratch.path().join(CALLS_FILE);
    let words: Vec<String> = argument_words();
    append_record_line_owner_only(path.as_path(), &words).expect("record appends");
    let metadata = fs::metadata(path.as_path()).expect("record metadata reads");
    assert_eq!(metadata.permissions().mode() & 0o777, OWNER_ONLY_MODE);
}

#[test]
fn append_json_line_in_directory_makes_the_folder_and_appends() {
    let scratch: tempfile::TempDir = scratch_case();
    let directory: PathBuf = scratch.path().join("made/folder");
    let words: Vec<String> = argument_words();
    append_json_line_in_directory(directory.as_path(), INVOCATIONS_FILE, &words);
    let path: PathBuf = directory.join(INVOCATIONS_FILE);
    let text: String = fs::read_to_string(path.as_path()).expect("invocations file is read");
    assert_eq!(text, format!("[\"{FIRST_WORD}\",\"{SECOND_WORD}\"]\n"));
}

#[test]
fn write_stream_writes_only_a_present_stream_and_flushes() {
    let mut absent: Vec<u8> = Vec::new();
    write_stream(&mut absent, None);
    assert!(absent.is_empty());
    let mut present: Vec<u8> = Vec::new();
    write_stream(&mut present, Some(FIRST_WORD));
    assert_eq!(present, FIRST_WORD.as_bytes());
}

#[test]
fn write_live_skips_empty_text_and_adds_a_newline_only_when_asked() {
    let mut empty: Vec<u8> = Vec::new();
    write_live(&mut empty, "", false);
    assert!(empty.is_empty());
    let mut bare: Vec<u8> = Vec::new();
    write_live(&mut bare, FIRST_WORD, false);
    assert_eq!(bare, FIRST_WORD.as_bytes());
    let mut lined: Vec<u8> = Vec::new();
    write_live(&mut lined, SECOND_WORD, true);
    assert_eq!(lined, format!("{SECOND_WORD}\n").as_bytes());
}

#[test]
fn program_name_of_takes_the_last_component() {
    let path: PathBuf = Path::new("/opt/bin").join(PROGRAM);
    assert_eq!(program_name_of(path.as_os_str()), PROGRAM);
    assert_eq!(program_name_of(std::ffi::OsStr::new(PROGRAM)), PROGRAM);
    assert_eq!(program_name_of(std::ffi::OsStr::new("")), "");
}
