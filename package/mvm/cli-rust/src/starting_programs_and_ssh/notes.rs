//! What:
//!     Reads every note file and the old notes file from one host command,
//!     parses each whole note,
//!     warns on damaged ones,
//!     and moves old notes into files of their own.
//! Why:
//!     One host command reads all notes,
//!     while a damaged file hides no other note and an old file is kept once in the new shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-note-files.ts and host-note.ts
//! ```

/// Import the set that remembers seen and file attempt identifiers.
/// What:
///     `HashSet` answers membership in constant expected time.
///     Its sibling `Vec` would scan each attempt.
/// Why:
///     A note seen twice appears once and a moved old note is not written twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seenAttempts = new Set();
/// ```
use std::collections::HashSet;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's note reader trims legacy text with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the host caller and its command runner.
/// What:
///     `HostSsh` holds settings and warnings,
/// and `run_on_host` runs one command.
///     Their sibling is today's `runHostNotes` with `runOnHost`.
/// Why:
///     Reading notes is one command on the command line and failed reads name the host and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from './ssh-command-run.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    base64_decode_lenient,
    run_on_host,
};

/// Import the host path and PowerShell helpers.
/// What:
///     `host_root_folder`,
/// `notes_folder_path`,
/// `legacy_notes_path`,
/// `note_path`,
///     `windows_power_shell_words`,
/// `power_shell_quote`,
///     `host_file_read_failure_detail`,
/// `create_host_file_exclusively`,
/// `remove_host_file` build one read and the legacy moves.
///     Their sibling is today's `host-files.ts` and `host-note-files.ts`.
/// Why:
///     Paths,
///     quoting and failure words must match today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostNotesFolderPath, hostNotesPath, scriptWords } from './host-files.ts';
/// ```
use super::host_files::{
    HostOs,
    create_host_file_exclusively,
    host_file_read_failure_detail,
    host_root_folder_for,
    legacy_notes_path,
    note_path,
    notes_folder_path,
    posix_quote,
    power_shell_quote,
    remove_host_file,
    windows_power_shell_words,
};

/// Import the note type and parsing functions.
/// What:
///     `HostNote` holds one whole note,
///     `parse_host_note_file` warns and skips damage,
///     `parse_host_notes` reads the old array and `note_text` writes a note file.
///     Their sibling is today's `host-note-json.ts` and `host-note-damaged.ts`.
/// Why:
///     Notes are parsed and moved from this one set of checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseHostNoteFile, parseHostNotes } from './host-note-damaged.ts';
/// ```
use super::note_json::{
    HostNote,
    note_text,
    parse_host_note_file,
    parse_host_notes,
};

/// One text file read from the host's notes folder.
/// What:
///     `NoteFileText` holds the file name and decoded UTF-8 text.
///     Its sibling is today's `HostNoteFileText`.
/// Why:
///     Each file line of the host answer becomes one of these before parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostNoteFileText = { name: string; text: string };
/// ```
struct NoteFileText {
    /// File name inside the notes folder.
    name: String,
    /// Decoded file text.
    text: String,
}

/// Files and old notes text read from the host.
/// What:
///     `NoteSources` holds the folder's files in answer order and the old file's text when it stands.
///     Its sibling is today's `{ files, legacy?: string }` answer.
/// Why:
///     The reader parses files first and then moves old notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sources = { files: HostNoteFileText[]; legacy?: string };
/// ```
struct NoteSources {
    /// Files in the notes folder.
    files: Vec<NoteFileText>,
    /// Text of the old single notes file,
    /// when it stands.
    legacy: Option<String>,
}

/// Build the PowerShell script that reads every note file and the old notes file.
/// What:
///     `fn notes_read_script(folder: &str, legacy_path: &str) -> String` writes today's script producing `F<TAB>name<TAB>base64` and `L<TAB>base64` lines.
///     Its sibling is the `windowsScript` in today's `readHostNoteFiles`.
/// Why:
///     One host command reads every note as base64 text so no host encoding touches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const windowsScript = `if (Test-Path ... ) { ... }`;
/// ```
fn notes_read_script(
    folder: &str,
    legacy_path: &str,
) -> String {
    return format!(
        "if (Test-Path -LiteralPath {} -PathType Container) {{ Get-ChildItem -LiteralPath {} -File -Filter '*.json' | ForEach-Object {{ $f = $_; try {{ [Console]::Out.WriteLine('F' + [char]9 + $f.Name + [char]9 + [Convert]::ToBase64String([IO.File]::ReadAllBytes($f.FullName))) }} catch {{ if (Test-Path -LiteralPath $f.FullName -PathType Leaf) {{ throw }} }} }} }}; if (Test-Path -LiteralPath {} -PathType Leaf) {{ try {{ [Console]::Out.WriteLine('L' + [char]9 + [Convert]::ToBase64String([IO.File]::ReadAllBytes({}))) }} catch {{ if (Test-Path -LiteralPath {} -PathType Leaf) {{ throw }} }} }}",
        power_shell_quote(folder),
        power_shell_quote(folder),
        power_shell_quote(legacy_path),
        power_shell_quote(legacy_path),
        power_shell_quote(legacy_path)
    );
}

/// Build the Mac shell script that reads every note file and the old notes file.
/// What:
///     `fn mac_notes_read_script(folder: &str, legacy_path: &str) -> String` writes the `sh` loop printing `F<TAB>name<TAB>base64` and `L<TAB>base64` lines.
///     Its sibling is the `macScript` in today's `readHostNoteFiles`.
/// Why:
///     A Mac reads its notes with `sh` and base64 text so no host encoding touches them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const macScript = `if [ -d ${folderQ} ]; then ...; fi`;
/// ```
fn mac_notes_read_script(
    folder: &str,
    legacy_path: &str,
) -> String {
    let folder_q: String = posix_quote(folder);
    let legacy_q: String = posix_quote(legacy_path);
    let mut script: String = String::from(
        r#"if [ -d __FOLDER_Q__ ]; then for f in __FOLDER_Q__/*.json; do [ -f "$f" ] || continue; c=$(base64 < "$f" | tr -d "\n\r"); if [ -n "$c" ] || [ -f "$f" ]; then printf "F\t%s\t%s\n" "${f##*/}" "$c"; fi; done; fi; if [ -f __LEGACY_Q__ ]; then c=$(base64 < __LEGACY_Q__ | tr -d "\n\r"); if [ -n "$c" ] || [ -f __LEGACY_Q__ ]; then printf "L\t%s\n" "$c"; fi; fi"#,
    );
    script = script.replace("__FOLDER_Q__", folder_q.as_str());
    script = script.replace("__LEGACY_Q__", legacy_q.as_str());
    return script;
}

/// Read every note file and the old notes file in one host command.
/// What:
///     `fn read_note_sources` runs the notes script on the command line,
///     refuses a failed read with today's sentence and parses its `F` and `L` lines.
///     Its sibling is today's `readHostNoteFiles`.
/// Why:
///     One call gives every source text,
/// so parsing needs no further host call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readHostNoteFiles({ alias, folder, legacyPath }) { ... }
/// ```
fn read_note_sources(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    legacy_path: &str,
    os: HostOs,
) -> Result<NoteSources, String> {
    let words: Vec<String> = if os == HostOs::Macos {
        let script: String = mac_notes_read_script(folder, legacy_path);
        vec![
            String::from("sh"),
            String::from("-c"),
            posix_quote(script.as_str()),
        ]
    } else {
        let script: String = notes_read_script(folder, legacy_path);
        windows_power_shell_words(script.as_str())
    };
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host(host, alias, words.as_slice(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    if answer.status != 0 {
        let detail: String = host_file_read_failure_detail(answer.stderr.as_str());
        return Err(format!(
            "reading the notes on host {alias} failed with status {}{detail}",
            answer.status
        ));
    }
    let mut sources: NoteSources = NoteSources {
        files: Vec::new(),
        legacy: Option::None,
    };
    for raw_line in answer.stdout.split('\n') {
        let line: &str = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        let kind: &str = parts[0];
        let fields: &[&str] = &parts[1..];
        if kind == "F" {
            let name: Option<&&str> = fields.first();
            let encoded: &[&str] = if fields.is_empty() { &[] } else { &fields[1..] };
            if name.is_none() || encoded.is_empty() {
                return Err(format!(
                    "reading the notes on host {alias} answered a file line this reader does not understand"
                ));
            }
            let joined: String = encoded.join("\t");
            let bytes: Vec<u8> = base64_decode_lenient(joined.as_str());
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            sources.files.push(NoteFileText {
                name: (*name.unwrap_or(&"")).to_owned(),
                text,
            });
            continue;
        }
        if kind == "L" {
            if fields.is_empty() {
                return Err(format!(
                    "reading the notes on host {alias} answered a legacy line this reader does not understand"
                ));
            }
            let joined: String = fields.join("\t");
            let bytes: Vec<u8> = base64_decode_lenient(joined.as_str());
            sources.legacy = Some(String::from_utf8_lossy(bytes.as_slice()).into_owned());
            continue;
        }
        return Err(format!(
            "reading the notes on host {alias} answered a line this reader does not understand"
        ));
    }
    return Ok(sources);
}

/// Name a damaged old notes file at warn level when its parse threw.
/// What:
///     `fn warn_legacy_damage` writes today's warning for an unparsable old file.
///     Its sibling is today's `warnDamagedNote` call in `readHostNotes`.
/// Why:
///     A damaged old file is named and does not stop the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// warnDamagedNote({ alias, file: legacyPath, why: `not parsed: ${caughtValueText(error)}` });
/// ```
fn warn_legacy_damage(
    host: &mut HostSsh,
    alias: &str,
    legacy_path: &str,
    why: &str,
) {
    host.warn(
        "[mvm] [readHostNotes]",
        format!(
            "host {alias}: note file {legacy_path} is {why}, so it is named here and hides no other note"
        )
        .as_str(),
    );
}

/// Read every note standing on one host.
/// What:
///     `pub(super) fn read_host_notes` reads the sources,
///     parses each file's note,
///     moves old notes into their own files and removes the old file when all moves succeeded.
///     Its sibling is today's `readHostNotes`.
/// Why:
///     The listing lists these notes and their state answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readHostNotes({ alias, os }) { ... }
/// ```
pub(crate) fn read_host_notes(
    host: &mut HostSsh,
    alias: &str,
    os: HostOs,
) -> Result<Vec<HostNote>, String> {
    let root: String = host_root_folder_for(&host.who, os);
    let folder: String = notes_folder_path(root.as_str());
    let legacy_path: String = legacy_notes_path(root.as_str());
    let sources: NoteSources =
        read_note_sources(host, alias, folder.as_str(), legacy_path.as_str(), os)?;
    let mut notes: Vec<HostNote> = Vec::new();
    let mut seen_attempts: HashSet<String> = HashSet::new();
    let mut file_attempts: HashSet<String> = HashSet::new();
    for file in sources.files.iter() {
        let attempt: String = file
            .name
            .strip_suffix(".json")
            .unwrap_or(file.name.as_str())
            .to_owned();
        file_attempts.insert(attempt);
        let display_file: String = format!("{folder}/{}", file.name);
        let parsed: Option<HostNote> = parse_host_note_file(
            host,
            alias,
            display_file.as_str(),
            file.name.as_str(),
            file.text.as_str(),
        );
        let Some(note) = parsed else {
            continue;
        };
        if seen_attempts.contains(&note.attempt) {
            continue;
        }
        notes.push(note.clone());
        seen_attempts.insert(note.attempt.clone());
    }
    if let Some(legacy_text) = sources.legacy.as_ref() {
        let trimmed: String = trim_javascript(legacy_text.as_str()).to_owned();
        if trimmed.is_empty() {
            warn_legacy_damage(host, alias, legacy_path.as_str(), "empty");
        }
        if !trimmed.is_empty() {
            let parsed_legacy: Result<Vec<HostNote>, String> =
                parse_host_notes(legacy_text.as_str());
            let legacy_notes: Option<Vec<HostNote>> = match parsed_legacy {
                Ok(found) => Some(found),
                Err(error_text) => {
                    warn_legacy_damage(
                        host,
                        alias,
                        legacy_path.as_str(),
                        format!("not parsed: {error_text}").as_str(),
                    );
                    Option::None
                }
            };
            if let Some(found_notes) = legacy_notes {
                let mut to_move: Vec<HostNote> = Vec::new();
                for note in found_notes {
                    if file_attempts.contains(&note.attempt) {
                        continue;
                    }
                    to_move.push(note.clone());
                    if seen_attempts.contains(&note.attempt) {
                        continue;
                    }
                    notes.push(note.clone());
                    seen_attempts.insert(note.attempt.clone());
                }
                let mut moved_all: bool = true;
                for note in to_move {
                    let path: String = note_path(folder.as_str(), note.attempt.as_str());
                    let text: String = note_text(&note);
                    if let Err(error_text) = create_host_file_exclusively(
                        host,
                        alias,
                        os,
                        root.as_str(),
                        path.as_str(),
                        text.as_str(),
                    ) {
                        moved_all = false;
                        warn_legacy_damage(
                            host,
                            alias,
                            legacy_path.as_str(),
                            format!(
                                "not moved to its own file for {}: {error_text}",
                                note.attempt
                            )
                            .as_str(),
                        );
                    }
                }
                if moved_all
                    && let Err(error_text) = remove_host_file(host, alias, os, legacy_path.as_str())
                {
                    warn_legacy_damage(
                        host,
                        alias,
                        legacy_path.as_str(),
                        format!("not removed after its notes were moved: {error_text}").as_str(),
                    );
                }
            }
        }
    }
    return Ok(notes);
}
