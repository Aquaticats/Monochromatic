//! What:
//!     Serializes one provider record into the exact JSON text today's program writes.
//! Why:
//!     A record written by one program must read back from the other unchanged,
//!     keys and their order included.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/provider-record-types.ts: recordText
//! ```

/// Import the JSON value type whose text quotes each string as `JSON.stringify` does.
use serde_json::Value;

/// Import the record type and its state words.
use crate::writing_provider_records::{
    PROVIDER_RECORD_VERSION,
    ProviderRecord,
};

//region Text

/// Append one `"key": value` line to the record text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.push(`  ${JSON.stringify(key)}: ${JSON.stringify(value)}`);
/// ```
fn push_text_field(
    lines: &mut Vec<String>,
    key: &str,
    value: &str,
) {
    // What: the value quoted as JSON text.
    // Why:  today's JSON.stringify quotes strings the same way.
    let quoted: String = Value::from(value).to_string();
    lines.push(format!("  \"{key}\": {quoted}"));
}

/// Append one optional `"key": value` line when the field carries a value.
fn push_optional_field(
    lines: &mut Vec<String>,
    key: &str,
    value: &Option<String>,
) {
    if let Some(text) = value {
        push_text_field(lines, key, text);
    }
}

/// Serialize a record with a trailing newline,
/// dropping absent optional fields.
/// What:
///     `pub(crate) fn record_text` writes the same bytes today's `recordText` does,
///     with the same keys in the same order and two-space indentation.
/// Why:
///     A record written by one program must read back from the other unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordText(record) { const plain = { attempt: record.attempt, createdAt: record.createdAt, name: record.name, pid: record.pid, processStart: record.processStart, provider: record.provider, state: record.state, version: record.version }; if (record.zone !== undefined) plain.zone = record.zone; ...; return `${JSON.stringify(plain, null, 2)}\n`; }
/// ```
pub(crate) fn record_text(record: &ProviderRecord) -> String {
    // What: the lines of the JSON object in today's key order.
    // Why:  a reader comparing the file text expects today's exact bytes.
    let mut lines: Vec<String> = Vec::new();
    push_text_field(&mut lines, "attempt", &record.attempt);
    push_text_field(&mut lines, "createdAt", &record.created_at);
    push_text_field(&mut lines, "name", &record.name);
    lines.push(format!("  \"pid\": {}", record.pid));
    push_text_field(&mut lines, "processStart", &record.process_start);
    push_text_field(&mut lines, "provider", &record.provider);
    push_text_field(&mut lines, "state", record.state.as_str());
    lines.push(format!("  \"version\": {PROVIDER_RECORD_VERSION}"));
    push_optional_field(&mut lines, "zone", &record.zone);
    push_optional_field(&mut lines, "project", &record.project);
    push_optional_field(&mut lines, "providerName", &record.provider_name);
    push_optional_field(&mut lines, "note", &record.note);
    if record.run_owned {
        push_text_field(&mut lines, "owner", "run");
    }
    push_optional_field(&mut lines, "computer", &record.computer);
    push_optional_field(&mut lines, "worktree", &record.worktree);
    push_optional_field(&mut lines, "processNamespace", &record.process_namespace);
    push_optional_field(&mut lines, "host", &record.host);
    push_optional_field(&mut lines, "rental", &record.rental);
    return format!("{{\n{}\n}}\n", lines.join(",\n"));
}

//endregion Text
