#![allow(dead_code)]
//! What:
//!     Reads process facts and writes made-up provider records for the listing tests.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::{
    PROCESS_START_FIELD_INDEX,
    PROVIDER_RECORD_VERSION,
    Sandbox,
    TestRecord,
};
/// Import a type the helpers in this module use.
use serde_json::Value;
/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::path::PathBuf;
/// Import a type the helpers in this module use.
use std::process::Command;

/// Write one made-up provider record into the sandbox's own records folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeTestRecord = (sandbox, record) => { mkdirSync(sandbox.records); writeFileSync(join(sandbox.records, `${record.name}.json`), JSON.stringify(plain)); };
/// ```
pub(crate) fn write_test_record(
    sandbox: &Sandbox,
    record: &TestRecord<'_>,
) {
    // What: create the case's own record folder before writing into it.
    // Why:  no test touches the account's real provider-record folder.
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the sandbox provider-record folder must be creatable");
    // What: the JSON object with every required record field.
    // Why:  today's `isProviderRecord` accepts only a record with these fields.
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
    object.insert("name".to_owned(), Value::from(record.name));
    object.insert("provider".to_owned(), Value::from(record.provider));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("pid".to_owned(), Value::from(record.pid));
    object.insert("processStart".to_owned(), Value::from(record.process_start));
    if let Some(owner) = record.owner {
        object.insert("owner".to_owned(), Value::from(owner));
    }
    if let Some(computer) = record.computer {
        object.insert("computer".to_owned(), Value::from(computer));
    }
    if let Some(worktree) = record.worktree {
        object.insert("worktree".to_owned(), Value::from(worktree));
    }
    if let Some(process_namespace) = record.process_namespace {
        object.insert(
            "processNamespace".to_owned(),
            Value::from(process_namespace),
        );
    }
    // What: the record file's path, `<name>.json` inside the case's folder.
    // Why:  today's record store reads every `.json` file in its folder.
    let path: PathBuf = sandbox.records.join(format!("{}.json", record.name));
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the test record must be writable");
}

/// Read one process's start field from `/proc/<pid>/stat` as `readProcessStart` reads it.
/// What:
///     The text after the last `)` is trimmed,
/// split on single spaces,
///     and its field at `PROCESS_START_FIELD_INDEX` is answered.
/// Why:
///     A living owner record must carry this exact field for today's liveness check.
pub(crate) fn process_start_of(pid: u32) -> String {
    // What: the whole stat line of the chosen process.
    // Why:  the start field is one field inside it.
    let text: String = fs::read_to_string(format!("/proc/{pid}/stat"))
        .expect("the process stat line must be readable");
    // What: byte position of the last `)`, the end of the parenthesized command name.
    // Why:  the command name may hold spaces and parentheses.
    let close: usize = text
        .rfind(')')
        .expect("a process stat line must close its command name");
    // What: the fields after the command name, starting at field 3.
    // Why:  the start field stands at index 19 among them.
    let fields: Vec<&str> = text[close + 2..].trim().split(' ').collect();
    return fields
        .get(PROCESS_START_FIELD_INDEX)
        .copied()
        .expect("the stat line must hold its start field")
        .to_owned();
}

/// Start and reap one short process and answer its process number.
/// What:
///     The returned number named a process that ended before this function answered.
/// Why:
///     A record whose owner has ended starts a sweep worker in today's program.
pub(crate) fn ended_process_number() -> u32 {
    // What: the short shell process this helper starts and waits for.
    // Why:  its number is a real process number that no live process holds now.
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .spawn()
        .expect("the short helper process must start");
    // What: the number the operating system gave that helper.
    // Why:  the record names it as its owner.
    let pid: u32 = child.id();
    let status = child.wait().expect("the short helper process must end");
    assert!(status.success(), "the short helper process must exit zero");
    return pid;
}

/// Read one process's PID namespace link as `readProcessNamespace` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaceOf = (pid) => readlinkSync(`/proc/${pid}/ns/pid`);
/// ```
pub(crate) fn process_namespace_of(pid: u32) -> String {
    return fs::read_link(format!("/proc/{pid}/ns/pid"))
        .expect("the process PID namespace link must be readable")
        .to_string_lossy()
        .into_owned();
}
