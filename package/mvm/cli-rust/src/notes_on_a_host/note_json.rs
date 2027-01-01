//! What:
//!     Holds one host note's fields,
//!     checks a parsed JSON value as a note,
//!     parses one note file with today's damage warnings and reads the old notes array.
//! Why:
//!     A damaged note is named in a warning and hides no other note,
//!     and only a whole note is listed or moved to its own file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-note-json.ts and host-note-damaged.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's note reader checks an empty file and trims damage reasons with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type a note parses from.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every unknown shape with its own error.
/// Why:
///     Today's `isHostNote` checks each field by hand and ignores extra fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the host caller that collects warnings.
/// What:
///     `HostSsh` holds the warning lines and the write callback.
///     Its sibling is today's `tagged` logger.
/// Why:
///     A damaged note is named at warn level on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tagged } from '@monochromatic-dev/logger-core/ts';
/// ```
use crate::ssh_to_a_host::HostSsh;

/// Whether a note is a finished machine or one still being made.
/// What:
///     `Ready` means the note carries the machine's identifier,
///     and `Making` means the maker may still be working.
///     Its sibling is today's `state` string union.
/// Why:
///     A ready note is looked up by identifier and ended when gone,
///     while a making note is looked up by its attempt folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoteState = 'ready' | 'making';
/// ```
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum NoteState {
    /// The machine stands and the note names its identifier.
    Ready,
    /// The machine may still be half made.
    Making,
}

/// One whole note read from a host.
/// What:
///     `HostNote` holds the fields listing and clean-up read,
///     and the original parsed JSON that its own file is written from.
///     Its sibling is today's `HostNote` type.
/// Why:
///     Listing prints the name,
///     computer and state while clean-up needs the folder and machine identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostNote = { name: string; attempt: string; folder: string; computer: string; state: 'ready' | 'making'; machineId?: string };
/// ```
#[derive(Clone)]
pub(crate) struct HostNote {
<<<<<<<< HEAD:package/mvm/cli-rust/src/windows_host/note_json.rs
========
    /// Backend that wrote the note.
    pub(crate) backend: String,
>>>>>>>> origin/main:package/mvm/cli-rust/src/notes_on_a_host/note_json.rs
    /// Machine name without mvm's prefix.
    pub(crate) name: String,
    /// Identifier of the create attempt.
    pub(crate) attempt: String,
    /// Attempt folder on the host.
    pub(crate) folder: String,
    /// Computer the note was written on.
    pub(crate) computer: String,
    /// Whether the machine stands or is still being made.
    pub(crate) state: NoteState,
    /// The machine's own identifier when the note carries one.
    pub(crate) machine_id: Option<String>,
    /// The original parsed JSON value,
    /// kept so an old note is written whole into its own file.
    pub(crate) raw: Value,
<<<<<<<< HEAD:package/mvm/cli-rust/src/windows_host/note_json.rs
========
}

/// Keep one JSON string field as an owned value.
/// What:
///     `fn owned_optional_string(text: &str) -> Option<String>` wraps the text in `Some` as an owned `String`.
/// Why:
///     A present string field must be owned by the parsed note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownedOptionalString = (text: string) => text;
/// ```
fn owned_optional_string(text: &str) -> Option<String> {
    return Some(text.to_owned());
>>>>>>>> origin/main:package/mvm/cli-rust/src/notes_on_a_host/note_json.rs
}

/// Read one optional string field from a note's JSON object.
/// What:
///     `fn optional_string` answers present text,
///     absent for a missing field,
///     and nothing for a present non-string.
///     Its sibling is today's `key in value && typeof value[key] === 'string'` checks.
/// Why:
///     Optional fields differ from present wrong-typed fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalString(object, field) { if (!(field in object)) return { ok: true }; const v = object[field]; return typeof v === 'string' ? { ok: true, value: v } : { ok: false }; }
/// ```
fn optional_string(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Option<Option<String>> {
    let Some(value) = object.get(field) else {
        return Some(Option::None);
    };
    return value.as_str().map(owned_optional_string);
}

/// Whether a parsed JSON value is one whole host note.
/// What:
///     `pub(crate) fn host_note_of(value: &Value) -> Option<HostNote>` checks every required field,
///     the optional fields,
///     and the state's identifier rule.
///     Its sibling is today's `isHostNote`.
/// Why:
///     A file with any other shape is damaged and named in a warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostNoteOf(value) { ... }
/// ```
pub(crate) fn host_note_of(value: &Value) -> Option<HostNote> {
    let object = value.as_object()?;
    let name: String = object.get("name").and_then(Value::as_str)?.to_owned();
    let attempt: String = object.get("attempt").and_then(Value::as_str)?.to_owned();
    let folder: String = object.get("folder").and_then(Value::as_str)?.to_owned();
    if folder.is_empty() {
        return Option::None;
    }
    let backend: String = object.get("backend").and_then(Value::as_str)?.to_owned();
    let _created_at: &str = object.get("createdAt").and_then(Value::as_str)?;
    let _pid = object.get("pid").and_then(Value::as_number)?;
    let _process_start: Option<String> = optional_string(object, "processStart")?;
    let computer: String = object.get("computer").and_then(Value::as_str)?.to_owned();
    let _checkout: Option<String> = optional_string(object, "checkout")?;
    let state_word: &str = object.get("state").and_then(Value::as_str)?;
    let machine_id: Option<String> = match state_word {
        "ready" => {
            let id: String = object.get("machineId").and_then(Value::as_str)?.to_owned();
            if id.is_empty() {
                return Option::None;
            }
            Some(id)
        }
        "making" => {
            if !object.contains_key("machineId") {
                Option::None
            } else {
                let id: String = object.get("machineId").and_then(Value::as_str)?.to_owned();
                if id.is_empty() {
                    return Option::None;
                }
                Some(id)
            }
        }
        _other => return Option::None,
    };
    let state: NoteState = if state_word == "ready" {
        NoteState::Ready
    } else {
        NoteState::Making
    };
    return Some(HostNote {
        backend,
        name,
        attempt,
        folder,
        computer,
        state,
        machine_id,
        raw: value.clone(),
    });
}

/// Serialize one note as its own file's text.
/// What:
///     `pub(crate) fn note_text(note: &HostNote) -> String` writes one JSON line ending in a newline.
///     Its sibling is today's `noteText`.
/// Why:
///     A moved old note keeps its fields in its new file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteText = (note) => `${JSON.stringify(note)}\n`;
/// ```
<<<<<<<< HEAD:package/mvm/cli-rust/src/windows_host/note_json.rs
pub(crate) fn note_text(note: &HostNote) -> String {
    let encoded: String =
        serde_json::to_string(&note.raw).unwrap_or_else(|_error| return String::from("null"));
========
pub(super) fn note_text(note: &HostNote) -> String {
    let encoded: String = match serde_json::to_string(&note.raw) {
        Ok(text) => text,
        Err(_error) => String::from("null"),
    };
>>>>>>>> origin/main:package/mvm/cli-rust/src/notes_on_a_host/note_json.rs
    return format!("{encoded}\n");
}

/// Name a damaged note file at warn level without hiding another note.
/// What:
///     `fn warn_damaged_note` writes today's warning with prefix `[mvm] [readHostNotes]`.
///     Its sibling is today's `warnDamagedNote`.
/// Why:
///     A cut note file is named on standard error and the reader goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tagged({ tag: 'readHostNotes', l }).warn(`host ${alias}: note file ${file} is ${why}, so it is named here and hides no other note`);
/// ```
fn warn_damaged_note(
    host: &mut HostSsh,
    alias: &str,
    file: &str,
    why: &str,
) {
    host.warn(
        "[mvm] [readHostNotes]",
        format!(
            "host {alias}: note file {file} is {why}, so it is named here and hides no other note"
        )
        .as_str(),
    );
}

/// Parse one note file and name it when damaged.
/// What:
///     `pub(crate) fn parse_host_note_file` warns for empty text,
///     unparsable JSON,
///     a value that is not a note,
///     or a name that is not the note's attempt.
///     Its sibling is today's `parseHostNoteFile`.
/// Why:
///     Every damaged file is named while every whole note beside it is still read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHostNoteFile({ alias, file, name, text }) { ... }
/// ```
pub(crate) fn parse_host_note_file(
    host: &mut HostSsh,
    alias: &str,
    file: &str,
    name: &str,
    text: &str,
) -> Option<HostNote> {
    let trimmed: String = trim_javascript(text).to_owned();
    if trimmed.is_empty() {
        warn_damaged_note(host, alias, file, "empty");
        return Option::None;
    }
    let parsed: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            warn_damaged_note(host, alias, file, format!("not parsed: {error}").as_str());
            return Option::None;
        }
    };
    let Some(note) = host_note_of(&parsed) else {
        warn_damaged_note(host, alias, file, "not one host note");
        return Option::None;
    };
    let expected_name: String = format!("{}.json", note.attempt);
    if name != expected_name {
        warn_damaged_note(
            host,
            alias,
            file,
            format!("named for another attempt than {}", note.attempt).as_str(),
        );
        return Option::None;
    }
    return Some(note);
}

/// Parse the old single notes file's text.
/// What:
///     `pub(crate) fn parse_host_notes(text: &str) -> Result<Vec<HostNote>, String>` answers no notes for empty text,
///     or an error with today's damaged-file wordings.
///     Its sibling is today's `parseHostNotes`.
/// Why:
///     An old notes file is moved into per-attempt files once it parses whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHostNotes(text) { if (text.trim() === '') return []; const parsed = JSON.parse(text); if (!Array.isArray(parsed)) throw new Error('the notes file must hold an array of notes'); ... }
/// ```
pub(crate) fn parse_host_notes(text: &str) -> Result<Vec<HostNote>, String> {
    let trimmed: String = trim_javascript(text).to_owned();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let parsed: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            return Err(format!("the notes file is damaged: {error}"));
        }
    };
    let Some(entries) = parsed.as_array() else {
        return Err(String::from("the notes file must hold an array of notes"));
    };
    let mut notes: Vec<HostNote> = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(note) = host_note_of(entry) else {
            return Err(String::from(
                "the notes file holds an entry that is not a note",
            ));
        };
        notes.push(note);
    }
    return Ok(notes);
}
