//! What:
//!     Controls the record a run writes before asking for its machine:
//!     today's key order,
//!     the attempt a ready record keeps,
//!     and the exclusive claim.
//! Why:
//!     A record written by either program must read back from the other unchanged.

use super::{
    NewRecord,
    ReadyChanges,
    RecordOwnerIdentity,
    WriteRecordError,
    provider_record_of,
    ready_provider_record_of,
    record_owner_identity,
    write_creating,
    write_replacing,
};
use crate::files_and_records_of_this_computer::provider_record::{
    ProviderRecord,
    RECORD_VERSION,
    RecordReading,
    RecordState,
    record_of_value,
    record_text,
};
use crate::files_and_records_of_this_computer::reading_provider_records::{
    computer_mark,
    owner_is_alive,
    records_in,
    sweep_line_waits_for,
};
use serde_json::Value;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

/// A folder of one test,
/// below the empty home its run has.
fn disposable_folder() -> tempfile::TempDir {
    return tempfile::tempdir_in(std::env::var_os("HOME").expect("the empty home of this test"))
        .expect("a disposable folder");
}

/// One identity with fixed words,
/// so both programs write the same record.
fn fixed_identity() -> RecordOwnerIdentity {
    return RecordOwnerIdentity {
        pid: 4242,
        process_start: String::from("start-1"),
        process_namespace: Some(String::from("pid:[4026531836]")),
        computer: Some(String::from("this-computer")),
    };
}

/// One creating record with fixed words.
fn creating() -> ProviderRecord {
    return provider_record_of(
        &fixed_identity(),
        NewRecord {
            attempt: String::from("attempt-1"),
            created_at: String::from("2026-12-19T18:00:00-05:00"),
            host: None,
            name: String::from("dev-01"),
            note: None,
            run_owned: true,
            project: None,
            provider: String::from("beam"),
            provider_name: Some(String::from("mvm-dev-01")),
            rental: Some(String::from("spot")),
            state: RecordState::Creating,
            worktree: Some(String::from("worktree words")),
            zone: None,
        },
    );
}

/// The record text carries today's keys in today's order.
#[test]
fn record_text_matches_todays_key_order() {
    let text: String = record_text(&creating());
    assert!(text.starts_with("{\n  \"attempt\": \"attempt-1\",\n  \"createdAt\": \"2026-12-19T18:00:00-05:00\",\n  \"name\": \"dev-01\",\n  \"pid\": 4242,\n  \"processStart\": \"start-1\",\n  \"provider\": \"beam\",\n  \"state\": \"creating\",\n  \"version\": 1,\n"));
    assert!(text.contains("\"owner\": \"run\""));
    assert!(text.ends_with("}\n"));
}

/// A ready record keeps the creating record's attempt and marks it ready.
#[test]
fn a_ready_record_keeps_the_attempt() {
    let ready: ProviderRecord = ready_provider_record_of(
        &creating(),
        ReadyChanges {
            note: None,
            project: None,
            provider_name: None,
            rental: None,
            zone: Some(String::from("zone-a")),
        },
    );
    assert_eq!(ready.attempt, "attempt-1");
    assert_eq!(ready.state, RecordState::Ready);
    assert_eq!(ready.zone.as_deref(), Some("zone-a"));
    assert_eq!(ready.provider_name.as_deref(), Some("mvm-dev-01"));
}

/// A second creating claim for one name is refused and the first stands.
#[test]
fn a_second_creating_claim_is_refused() {
    let folder = disposable_folder();
    let dir = folder.path();
    write_creating(dir, &creating()).expect("the first claim writes");
    let refused = write_creating(dir, &creating());
    assert_eq!(
        refused.unwrap_err().to_string(),
        "a provider record already stands for dev-01; another create may be making that machine now"
    );
    let on_disk: String = fs::read_to_string(dir.join("dev-01.json")).expect("the record stands");
    assert_eq!(on_disk, record_text(&creating()));
    assert_eq!(creating().version, RECORD_VERSION);
    let ready: ProviderRecord = ready_provider_record_of(
        &creating(),
        ReadyChanges {
            note: None,
            project: None,
            provider_name: None,
            rental: None,
            zone: None,
        },
    );
    write_replacing(dir, &ready).expect("the owning run replaces its record");
}

//region Comparison with today's program

/// Text with a quote,
/// backslash,
/// newline,
/// tab,
/// carriage return and controls.
const HOSTILE_NOTE: &str = "say \"hi\" \\ path\nnew\tline\rret\u{1}\u{b}\u{1f}\u{7f}";

/// Text in Latin,
/// symbol,
/// CJK and astral scripts,
/// with U+2028.
const SCRIPT_WORKTREE: &str = "héllo ☃ 中文 🚀\u{2028}end";

/// One comparison case:
/// the fields it sets,
/// mirroring the driver.
#[derive(Clone, Copy)]
struct ComparisonCase {
    /// Case name,
    /// shared with the driver.
    name: &'static str,
    /// Whether only today's program can hold this case's content.
    ts_only: bool,
    /// Whether the record is run-owned.
    run_owned: bool,
    /// Computer mark.
    computer: Option<&'static str>,
    /// Host alias.
    host: Option<&'static str>,
    /// Note sentence.
    note: Option<&'static str>,
    /// Process namespace link.
    process_namespace: Option<&'static str>,
    /// Google project.
    project: Option<&'static str>,
    /// Provider's own machine name.
    provider_name: Option<&'static str>,
    /// Rental kind word.
    rental: Option<&'static str>,
    /// Worktree words.
    worktree: Option<&'static str>,
    /// Google zone.
    zone: Option<&'static str>,
}

/// One case with every optional field absent.
fn bare_case(name: &'static str) -> ComparisonCase {
    return ComparisonCase {
        name,
        ts_only: false,
        run_owned: false,
        computer: None,
        host: None,
        note: None,
        process_namespace: None,
        project: None,
        provider_name: None,
        rental: None,
        worktree: None,
        zone: None,
    };
}

/// One case with every optional field present.
fn full_case(name: &'static str) -> ComparisonCase {
    let mut full: ComparisonCase = bare_case(name);
    full.run_owned = true;
    full.computer = Some("this-computer");
    full.host = Some("host-a");
    full.note = Some("note-a");
    full.process_namespace = Some("pid:[4026531836]");
    full.project = Some("project-a");
    full.provider_name = Some("mvm-dev-01");
    full.rental = Some("spot");
    full.worktree = Some("worktree words");
    full.zone = Some("zone-a");
    return full;
}

/// Every field absent,
/// every field present,
/// each alone,
/// hostile,
/// empty.
fn comparison_cases() -> Vec<ComparisonCase> {
    let mut only_rental: ComparisonCase = bare_case("only-rental");
    only_rental.rental = Some("spot");
    let mut only_owner: ComparisonCase = bare_case("only-owner");
    only_owner.run_owned = true;
    let mut only_computer: ComparisonCase = bare_case("only-computer");
    only_computer.computer = Some("this-computer");
    let mut only_worktree: ComparisonCase = bare_case("only-worktree");
    only_worktree.worktree = Some("worktree words");
    let mut only_namespace: ComparisonCase = bare_case("only-process-namespace");
    only_namespace.process_namespace = Some("pid:[4026531836]");
    let mut only_zone: ComparisonCase = bare_case("only-zone");
    only_zone.zone = Some("zone-a");
    let mut only_project: ComparisonCase = bare_case("only-project");
    only_project.project = Some("project-a");
    let mut only_provider_name: ComparisonCase = bare_case("only-provider-name");
    only_provider_name.provider_name = Some("mvm-dev-01");
    let mut only_host: ComparisonCase = bare_case("only-host");
    only_host.host = Some("host-a");
    let mut only_note: ComparisonCase = bare_case("only-note");
    only_note.note = Some("note-a");
    let mut hostile_note: ComparisonCase = full_case("hostile-note");
    hostile_note.note = Some(HOSTILE_NOTE);
    let mut hostile_worktree: ComparisonCase = full_case("hostile-worktree");
    hostile_worktree.worktree = Some(SCRIPT_WORKTREE);
    let mut empty_note: ComparisonCase = full_case("empty-note");
    empty_note.note = Some("");
    let mut namespace_empty: ComparisonCase = full_case("namespace-empty");
    namespace_empty.process_namespace = Some("");
    let mut lone_surrogate: ComparisonCase = bare_case("lone-surrogate-note");
    lone_surrogate.ts_only = true;
    return vec![
        bare_case("none"),
        full_case("all"),
        only_rental,
        only_owner,
        only_computer,
        only_worktree,
        only_namespace,
        only_zone,
        only_project,
        only_provider_name,
        only_host,
        only_note,
        hostile_note,
        hostile_worktree,
        empty_note,
        namespace_empty,
        lone_surrogate,
    ];
}

/// The case with one name.
fn case_named(name: &str) -> ComparisonCase {
    for candidate in comparison_cases() {
        if candidate.name == name {
            return candidate;
        }
    }
    panic!("no comparison case named {name}");
}

/// The creating record of one case,
/// with the driver's fixed identity.
fn creating_of(case: &ComparisonCase) -> ProviderRecord {
    let identity: RecordOwnerIdentity = RecordOwnerIdentity {
        pid: 4242,
        process_start: String::from("start-1"),
        process_namespace: case.process_namespace.map(String::from),
        computer: case.computer.map(String::from),
    };
    return provider_record_of(
        &identity,
        NewRecord {
            attempt: String::from("attempt-1"),
            created_at: String::from("2026-12-19T18:00:00-05:00"),
            host: case.host.map(String::from),
            name: String::from("dev-01"),
            note: case.note.map(String::from),
            run_owned: case.run_owned,
            project: case.project.map(String::from),
            provider: String::from("beam"),
            provider_name: case.provider_name.map(String::from),
            rental: case.rental.map(String::from),
            state: RecordState::Creating,
            worktree: case.worktree.map(String::from),
            zone: case.zone.map(String::from),
        },
    );
}

/// The provider's answer,
/// the same in every case.
fn ready_changes() -> ReadyChanges {
    return ReadyChanges {
        note: Some(String::from("ready note")),
        project: Some(String::from("project-ready")),
        provider_name: Some(String::from("mvm-dev-01-ready")),
        rental: Some(String::from("on-demand")),
        zone: Some(String::from("zone-ready")),
    };
}

/// The ready record of one creating record.
fn ready_of(creating: &ProviderRecord) -> ProviderRecord {
    return ready_provider_record_of(creating, ready_changes());
}

/// Names today's path check must refuse.
fn refused_names() -> Vec<String> {
    let mut names: Vec<String> = vec![
        String::from("../evil"),
        String::from("Upper"),
        String::new(),
        String::from("dev_01"),
        String::from("-dev"),
        String::from("dev-"),
        String::from("déjà-vu"),
    ];
    names.push("a".repeat(60));
    return names;
}

/// Start Node once,
/// send our texts,
/// and keep today's answers.
fn run_today_driver() -> Value {
    // What: the driver script beside this crate's tests.
    // Why:  it imports today's provider-record functions from this checkout.
    let script: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/describing-todays-provider-records.ts");
    let mut sent_cases: Vec<Value> = Vec::new();
    for case in comparison_cases() {
        if case.ts_only {
            continue;
        }
        let mut entry: serde_json::Map<String, Value> = serde_json::Map::new();
        entry.insert(String::from("name"), Value::String(String::from(case.name)));
        entry.insert(
            String::from("creatingText"),
            Value::String(record_text(&creating_of(&case))),
        );
        sent_cases.push(Value::Object(entry));
    }
    let mut names: Vec<Value> = Vec::new();
    for refused in refused_names() {
        names.push(Value::String(refused));
    }
    let mut request: serde_json::Map<String, Value> = serde_json::Map::new();
    request.insert(String::from("cases"), Value::Array(sent_cases));
    request.insert(String::from("refusedNames"), Value::Array(names));
    request.insert(String::from("runStoreCases"), Value::Bool(true));
    let request_text: String =
        serde_json::to_string(&Value::Object(request)).expect("the request serializes");
    // What: Node started on the driver, with pipes both ways.
    // Why:  one start answers every case from today's own functions.
    let mut child = Command::new("node")
        .arg(script.as_os_str())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("node must start for the comparison driver");
    child
        .stdin
        .as_mut()
        .expect("the child's stdin")
        .write_all(request_text.as_bytes())
        .expect("the request reaches the driver");
    let output = child.wait_with_output().expect("the driver ends");
    if !output.status.success() {
        panic!(
            "the comparison driver failed with {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }
    return serde_json::from_slice::<Value>(output.stdout.as_slice())
        .expect("the driver answers one JSON object");
}

/// Today's answers,
/// from the one driver start.
fn today() -> &'static Value {
    static TODAY: OnceLock<Value> = OnceLock::new();
    return TODAY.get_or_init(run_today_driver);
}

/// The answer object with one name in one list of the driver's answer.
fn entry_named<'a>(
    parent: &'a Value,
    key: &str,
    name: &str,
) -> &'a Value {
    let list: &Vec<Value> = parent
        .get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the driver's {key} is a list"));
    for entry in list {
        if entry.get("name").and_then(Value::as_str) == Some(name) {
            return entry;
        }
    }
    panic!("the driver's {key} has no entry named {name}");
}

/// One text field of one driver answer.
fn text_field<'a>(
    entry: &'a Value,
    field: &str,
) -> &'a str {
    return entry
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the driver's entry holds text in {field}"));
}

/// Creating and ready texts written here match today's for every case.
#[test]
fn creating_and_ready_texts_match_todays_for_every_field_case() {
    let answers: &Value = today();
    for case in comparison_cases() {
        if case.ts_only {
            continue;
        }
        let own_entry: &Value = entry_named(answers, "cases", case.name);
        let creating: ProviderRecord = creating_of(&case);
        assert_eq!(
            record_text(&creating),
            text_field(own_entry, "creatingText"),
            "creating text for case {}",
            case.name
        );
        assert_eq!(
            record_text(&ready_of(&creating)),
            text_field(own_entry, "readyText"),
            "ready text for case {}",
            case.name
        );
    }
}

/// A record of either program is read whole by the other,
/// both ways.
#[test]
fn records_read_whole_in_both_directions() {
    let answers: &Value = today();
    for case in comparison_cases() {
        if case.ts_only {
            continue;
        }
        let own_entry: &Value = entry_named(answers, "cases", case.name);
        let creating_text: &str = text_field(own_entry, "creatingText");
        // What: today's text parsed here, then read as a record.
        // Why:  completing a record today's program wrote must lose no field.
        let parsed: Value = serde_json::from_str(creating_text).expect("today's text parses here");
        let read_record: ProviderRecord = match record_of_value(&parsed) {
            RecordReading::Plain {
                record,
            } => *record,
            RecordReading::NotARecord => panic!("today's text is no record here: {}", case.name),
            RecordReading::Uncertain => panic!("today's text is uncertain here: {}", case.name),
        };
        assert_eq!(
            record_text(&read_record),
            creating_text,
            "roundtrip of today's text for case {}",
            case.name
        );
        assert_eq!(
            record_text(&ready_of(&read_record)),
            text_field(own_entry, "readyText"),
            "completion of today's text for case {}",
            case.name
        );
        let rust_answer: &Value = entry_named(answers, "answersForRustTexts", case.name);
        assert_eq!(
            rust_answer.get("readOk"),
            Some(&Value::Bool(true)),
            "today reads our text for case {}",
            case.name
        );
        assert_eq!(
            text_field(rust_answer, "roundtripText"),
            record_text(&creating_of(&case)),
            "today's roundtrip of our text for case {}",
            case.name
        );
        assert_eq!(
            text_field(rust_answer, "readyText"),
            text_field(own_entry, "readyText"),
            "today's completion of our text for case {}",
            case.name
        );
    }
}

/// A second creating claim and each refused name match today's words.
#[test]
fn second_writer_and_refused_names_match_todays() {
    let answers: &Value = today();
    let folder = disposable_folder();
    let dir = folder.path();
    let creating: ProviderRecord = creating_of(&case_named("none"));
    write_creating(dir, &creating).expect("the first claim writes");
    let refused: Result<(), WriteRecordError> = write_creating(dir, &creating);
    let error: WriteRecordError = refused.unwrap_err();
    let store_answers: &Value = answers
        .get("storeAnswers")
        .expect("the driver ran the store cases");
    let second_writer: &Value = store_answers
        .get("secondWriter")
        .expect("the driver answered the second writer");
    assert_eq!(
        text_field(second_writer, "errorName"),
        "ProviderRecordExistsError"
    );
    match &error {
        WriteRecordError::RecordExists {
            name,
        } => assert_eq!(name, "dev-01"),
        other => panic!("a second claim gave {other}"),
    }
    assert_eq!(error.to_string(), text_field(second_writer, "errorMessage"));
    let on_disk: String =
        fs::read_to_string(dir.join("dev-01.json")).expect("the first record stands");
    assert_eq!(on_disk, text_field(second_writer, "onDisk"));
    for entry in answers
        .get("refusals")
        .and_then(Value::as_array)
        .expect("the driver answered the refusals")
    {
        let refused_name: &str = text_field(entry, "name");
        let mut bad_record: ProviderRecord = creating.clone();
        bad_record.name = String::from(refused_name);
        let refusal: WriteRecordError =
            write_creating(dir, &bad_record).expect_err("the name must be refused");
        assert_eq!(
            refusal.to_string(),
            text_field(entry, "message"),
            "refusal for name {refused_name:?}"
        );
    }
}

/// A temporary file a killed writer left is cleared as today clears it.
#[test]
fn temporary_file_left_by_a_killed_writer_matches_todays() {
    let answers: &Value = today();
    let folder = disposable_folder();
    let dir = folder.path();
    fs::write(dir.join(".dev-01.crashed.tmp"), "half a record").expect("plant the dead temp file");
    fs::write(dir.join("dev-02.json"), "{ this is not json").expect("plant the corrupt record");
    let store_answers: &Value = answers
        .get("storeAnswers")
        .expect("the driver ran the store cases");
    let temporary: &Value = store_answers
        .get("temporaryFile")
        .expect("the driver answered the temporary file case");
    assert_eq!(temporary.get("dev01ReadAbsent"), Some(&Value::Bool(true)));
    assert_eq!(temporary.get("dev02ReadAbsent"), Some(&Value::Bool(true)));
    assert_eq!(records_in(dir), Some(Vec::new()));
    let creating: ProviderRecord = creating_of(&case_named("none"));
    write_replacing(dir, &creating).expect("the replacement writes");
    let mut names_here: Vec<String> = Vec::new();
    for entry in fs::read_dir(dir).expect("the folder reads") {
        let item = entry.expect("one folder entry reads");
        names_here.push(item.file_name().to_string_lossy().into_owned());
    }
    names_here.sort();
    let mut names_today: Vec<String> = Vec::new();
    for entry in temporary
        .get("after")
        .and_then(Value::as_array)
        .expect("today answered the folder contents")
    {
        names_today.push(String::from(entry.as_str().expect("a file name")));
    }
    assert_eq!(names_here, names_today);
    let on_disk: String = fs::read_to_string(dir.join("dev-01.json")).expect("the record stands");
    assert_eq!(on_disk, record_text(&creating));
    let listed: Vec<ProviderRecord> = records_in(dir).expect("the folder reads plainly");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "dev-01");
}

/// This process's record identity names this process.
#[test]
fn owner_identity_names_this_process() {
    let identity: RecordOwnerIdentity = record_owner_identity();
    assert_eq!(identity.pid, i64::from(std::process::id()));
    assert_eq!(identity.computer, computer_mark());
    if let Some(namespace) = identity.process_namespace.as_deref() {
        assert!(namespace.starts_with("pid:["));
    }
}

/// One parsed JSON value's record reading as a word.
fn reading_word(reading: RecordReading) -> &'static str {
    return match reading {
        RecordReading::Plain {
            record: _,
        } => "plain",
        RecordReading::NotARecord => "not-a-record",
        RecordReading::Uncertain => "uncertain",
    };
}

/// One valid all-fields record's parsed JSON object.
fn all_fields_object() -> serde_json::Map<String, Value> {
    // What: today's text of the all-fields case, parsed as JSON.
    // Why:  the cases mutate one field of a record every check accepts.
    let text: String = record_text(&creating_of(&case_named("all")));
    let parsed: Value = serde_json::from_str(text.as_str()).expect("our record text parses");
    let Value::Object(object) = parsed else {
        panic!("a record is a JSON object");
    };
    return object;
}

/// The stored read checks accept a plain record;
/// every other shape is refused or handed over as today decides.
#[test]
fn record_of_value_decides_every_checked_shape() {
    let plain: &str = "plain";
    assert_eq!(reading_word(record_of_value(&Value::Null)), "not-a-record");
    assert_eq!(
        reading_word(record_of_value(&Value::String(String::from("{}")))),
        "not-a-record"
    );
    for field in [
        "attempt",
        "createdAt",
        "name",
        "pid",
        "processStart",
        "provider",
        "state",
        "version",
    ] {
        let mut object = all_fields_object();
        object.remove(field);
        assert_eq!(
            reading_word(record_of_value(&Value::Object(object))),
            "not-a-record",
            "missing {field} is no record"
        );
    }
    for (field, value) in [
        ("version", Value::from(2)),
        ("provider", Value::String(String::from("nope"))),
        ("owner", Value::String(String::from("other"))),
        ("rental", Value::String(String::from("other"))),
        ("state", Value::String(String::from("other"))),
        ("pid", Value::String(String::from("1"))),
        ("name", Value::Bool(true)),
    ] {
        let mut object = all_fields_object();
        object.insert(String::from(field), value);
        assert_eq!(
            reading_word(record_of_value(&Value::Object(object))),
            "not-a-record",
            "bad {field} is no record"
        );
    }
    for field in ["computer", "processNamespace", "worktree", "host"] {
        let mut object = all_fields_object();
        object.insert(String::from(field), Value::Bool(true));
        assert_eq!(
            reading_word(record_of_value(&Value::Object(object))),
            "not-a-record",
            "bad {field} is no record"
        );
    }
    for field in ["note", "zone", "project", "providerName"] {
        let mut object = all_fields_object();
        object.insert(String::from(field), Value::Bool(true));
        assert_eq!(
            reading_word(record_of_value(&Value::Object(object))),
            "uncertain",
            "bad {field} hands over"
        );
    }
    let mut fractional_pid = all_fields_object();
    fractional_pid.insert(String::from("pid"), Value::from(1.5));
    assert_eq!(
        reading_word(record_of_value(&Value::Object(fractional_pid))),
        "uncertain"
    );
    let mut huge_pid = all_fields_object();
    huge_pid.insert(String::from("pid"), Value::from(2_147_483_648_i64));
    assert_eq!(
        reading_word(record_of_value(&Value::Object(huge_pid))),
        "uncertain"
    );
    let mut extra = all_fields_object();
    extra.insert(String::from("extra"), Value::Bool(true));
    assert_eq!(reading_word(record_of_value(&Value::Object(extra))), plain);
    assert_eq!(
        reading_word(record_of_value(&Value::Object(all_fields_object()))),
        plain
    );
}

/// The reader's pending sweep check and owner check answer the plain cases.
#[test]
fn sweep_and_owner_checks_answer_the_plain_cases() {
    let folder = disposable_folder();
    let dir = folder.path();
    assert_eq!(sweep_line_waits_for(dir, "beam"), Some(false));
    let messages = dir.join("run-sweep-messages");
    fs::create_dir_all(messages.as_path()).expect("the messages folder creates");
    fs::write(messages.join("beam.one.txt"), "line").expect("the pending line writes");
    assert_eq!(sweep_line_waits_for(dir, "beam"), Some(true));
    assert_eq!(sweep_line_waits_for(dir, "aws"), Some(false));
    let identity: RecordOwnerIdentity = record_owner_identity();
    let mut record: ProviderRecord = creating_of(&case_named("none"));
    record.pid = identity.pid;
    record.process_start = identity.process_start;
    record.process_namespace = identity.process_namespace;
    assert_eq!(owner_is_alive(&record), Some(true));
    record.process_start = String::from("another-start");
    assert_eq!(owner_is_alive(&record), Some(false));
}

/// A record holding a lone surrogate hands over instead of vanishing.
#[test]
fn lone_surrogate_record_hands_over() {
    let answers: &Value = today();
    let entry: &Value = entry_named(answers, "cases", "lone-surrogate-note");
    assert_eq!(entry.get("isRecord"), Some(&Value::Bool(true)));
    let creating_text: &str = text_field(entry, "creatingText");
    assert!(creating_text.contains("\\ud800"));
    let folder = disposable_folder();
    fs::write(folder.path().join("dev-01.json"), creating_text).expect("the record file writes");
    assert_eq!(records_in(folder.path()), None);
}

//endregion Comparison with today's program
