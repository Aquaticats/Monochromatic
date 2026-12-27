//! What:
//! The hidden `apply` command that the hooks run when something changed.
//! Why:
//! It prints plain shell lines on standard output and messages on standard error,
//! and works out the whole difference from the record it inherited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function apply(options: { shell: Shell; folder: string; marker: string | undefined }): number
//! ```

/// Import the file functions used to touch the marker.
/// What:
/// `fs::create_dir_all` and `fs::File::create` make the marker's folder and file.
/// Why:
/// The hook compares the two files' times against the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path types.
/// What:
/// `Path` and `PathBuf` name the folder handed by the hook.
/// Why:
/// The nearest project file is found from that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the ordered map.
/// What:
/// `BTreeMap` holds the value each touched variable has after the old project is taken back.
/// Why:
/// The new project builds on those values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map()
/// ```
use std::collections::BTreeMap;

/// Import the decision of one variable.
/// What:
/// `decide_one` and `Decision` say whether a project variable is set and which entry allowed it.
/// Why:
/// Every project variable is decided before the shell lines are written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decide_one, Decision } from '../deciding/deciding_one_variable';
/// ```
use crate::deciding::deciding_one_variable::{
    Decision,
    decide_one,
};

/// Import the suggested line builder.
/// What:
/// `suggested_line` writes the allowed entry that would allow this name and value here.
/// Why:
/// A refused project variable is told how to allow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { suggested_line } from '../deciding/suggested_line';
/// ```
use crate::deciding::suggested_line::suggested_line;

/// Import the value work-out helpers.
/// What:
/// `work_out` inserts variables and `configDir` into a project value.
/// Why:
/// A project value may use `${NAME}` and `${configDir}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkProblem, looks_like_config_dir_in_another_spelling, work_out } from '../deciding/working_out_values';
/// ```
use crate::deciding::working_out_values::{
    WorkProblem,
    looks_like_config_dir_in_another_spelling,
    work_out,
};

/// Import the home folder lookup.
/// What:
/// `home_folder` reads `HOME` as the person's home.
/// Why:
/// The allowed file path and documented home depend on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { home_folder } from '../deciding/places_on_disk';
/// ```
use crate::deciding::places_on_disk::home_folder;

/// Import the setup loader.
/// What:
/// `load_allowed` and `load_project` read the two JSONC files.
/// Why:
/// Apply and doctor share the same checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { load_allowed, load_project } from './reading_the_setup';
/// ```
use crate::doing_what_is_asked::reading_the_setup::{
    load_allowed,
    load_project,
};

/// Import the record helpers.
/// What:
/// `lines_for_changes`,
/// `read_record`,
/// `take_back_values` and `value_before_project` work the record out.
/// Why:
/// Apply takes the old project back and sets the new one in one difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lines_for_changes, read_record, take_back_values, value_before_project } from './the_record_in_apply';
/// ```
use crate::doing_what_is_asked::the_record_in_apply::{
    lines_for_changes,
    read_record,
    take_back_values,
    value_before_project,
};

/// Import the record types.
/// What:
/// `Record`,
/// `RecordEntry`,
/// `RecordMode` and the record's read outcome are the new record's shape.
/// Why:
/// Apply builds the new record while it decides each variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Record, type RecordEntry, type RecordMode } from '../record_of_managed_variables';
/// ```
use crate::record_of_managed_variables::{
    Record,
    RecordEntry,
    RecordMode,
};

/// Import the shell type.
/// What:
/// `Shell` chooses the plain lines for bash,
/// zsh or fish.
/// Why:
/// Apply prints the chosen shell's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from '../shells';
/// ```
use crate::shells::Shell;

/// Import the project value forms.
/// What:
/// `ProjectValue` tells a set from an append.
/// Why:
/// The two forms are worked out and recorded differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProjectValue } from '../reading_the_texts/the_projects_file';
/// ```
use crate::reading_the_texts::the_projects_file::ProjectValue;

/// What:
/// What a project variable's value is worked out to before it is decided.
/// Why:
/// A set uses the finished text,
/// while an append adds its finished text behind the old value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ValueOutcome = { finished: string; patternText: string; appendSeparator: string | undefined };
/// ```
struct ValueOutcome {
    /// The finished text that the allowed pattern checks.
    finished: String,
    /// The value pattern for the suggested line.
    pattern_text: String,
    /// The separator when this is an append.
    append_separator: Option<String>,
}

/// What:
/// Runs `apply` and returns the exit status.
/// Why:
/// The hooks evaluate standard output,
/// while people see standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apply(shell: Shell, folder: string, marker: string | undefined): number
/// ```
pub fn apply(
    shell: Shell,
    folder: &str,
    marker: Option<&str>,
) -> Result<i32, String> {
    let start: PathBuf = PathBuf::from(folder);
    let home: Option<String> = home_folder();
    let allowed = load_allowed(home.as_deref());
    let project = load_project(&start);
    let mut messages: Vec<String> = Vec::new();
    let read = read_record();
    if let Some(problem) = &read.problem {
        messages.push(problem.clone());
    }
    let mut usable_allowed: bool = true;
    if let Some(problem) = &allowed.problem {
        messages.push(problem.clone());
        usable_allowed = false;
    }
    for mistake in &allowed.checked.mistakes {
        messages.push(match &allowed.path {
            Some(path) => format!("{}: {mistake}", path.display()),
            None => mistake.clone(),
        });
        usable_allowed = false;
    }
    let mut usable_project: bool = true;
    if let Some(problem) = &project.problem {
        messages.push(problem.clone());
        usable_project = false;
    }
    for mistake in &project.reading.mistakes {
        messages.push(match &project.file {
            Some(path) => format!("{}: {mistake}", path.display()),
            None => mistake.clone(),
        });
        usable_project = false;
    }
    let mut after_values: BTreeMap<String, Option<String>> = take_back_values(&read.record);
    let mut next_record: Record = Record::default();
    if usable_allowed && usable_project {
        for variable in &project.reading.variables {
            let worked_out: Result<ValueOutcome, WorkProblem> =
                work_out_variable(&variable.value, &project.real_folder, &read.record);
            let outcome: ValueOutcome = match worked_out {
                Ok(outcome) => outcome,
                Err(WorkProblem::MissingVariable {
                    name: missing,
                }) => {
                    let hint: String = if looks_like_config_dir_in_another_spelling(&missing) {
                        String::from("; write ${configDir} for the folder of the project's file")
                    } else {
                        String::new()
                    };
                    messages.push(format!(
                        "{}: line {}: \"{}\" is not set: the variable {missing} it inserts is not set{hint}",
                        project.file.as_ref().map(|path| return path.display().to_string()).unwrap_or_default(),
                        variable.line,
                        variable.name
                    ));
                    continue;
                }
                Err(WorkProblem::UnfinishedInsertion) => {
                    messages.push(format!(
                        "{}: line {}: \"{}\" is not set: a ${{ has no closing brace",
                        project
                            .file
                            .as_ref()
                            .map(|path| return path.display().to_string())
                            .unwrap_or_default(),
                        variable.line,
                        variable.name
                    ));
                    continue;
                }
            };
            let decision = decide_one(
                &variable.name,
                &outcome.finished,
                &allowed.checked.entries,
                &project.real_folder,
            );
            let suggested: String =
                suggested_line(&variable.name, &outcome.pattern_text, &project.real_folder);
            match decision.decision {
                Decision::Set {
                    entry: _,
                } => {
                    let before: Option<String> = match after_values.get(&variable.name) {
                        Some(value) => value.clone(),
                        None => std::env::var(&variable.name).ok(),
                    };
                    let (new_value, mode): (String, RecordMode) = match &outcome.append_separator {
                        Some(separator) => {
                            let appended: String = match &before {
                                Some(current) if !current.is_empty() => {
                                    format!("{current}{separator}{}", outcome.finished)
                                }
                                _ => outcome.finished.clone(),
                            };
                            (
                                appended.clone(),
                                RecordMode::Append {
                                    text: outcome.finished.clone(),
                                    separator: separator.clone(),
                                    value: appended,
                                },
                            )
                        }
                        None => (
                            outcome.finished.clone(),
                            RecordMode::Set {
                                value: outcome.finished.clone(),
                            },
                        ),
                    };
                    after_values.insert(variable.name.clone(), Some(new_value));
                    next_record.entries.push(RecordEntry {
                        name: variable.name.clone(),
                        had_before: before.is_some(),
                        before: before.unwrap_or_default(),
                        mode,
                    });
                }
                Decision::Path => {
                    messages.push(String::from("PATH is not set; chromapm adds folders."));
                }
                Decision::BadName => {
                    messages.push(format!(
                        "\"{}\" is not set: it is not a shell variable name",
                        variable.name
                    ));
                }
                Decision::Sensitive {
                    door,
                    what,
                } => {
                    let reason: &str = match door {
                        crate::names_with_extra_power::Door::Code => {
                            "makes programs run other code"
                        }
                        crate::names_with_extra_power::Door::Connection => {
                            "leads a connection somewhere else"
                        }
                    };
                    messages.push(format!(
                        "\"{}\" is not set: its name {reason} ({what}), so an allowed entry must name it letter by letter; to allow exactly this name and value here, add: {suggested}",
                        variable.name
                    ));
                }
                Decision::OtherFolder {
                    entry,
                } => {
                    messages.push(format!(
                        "\"{}\" is not set: entry {entry} allows this value only in other folders; to allow exactly this name and value here, add: {suggested}",
                        variable.name
                    ));
                }
                Decision::NotAllowed => {
                    if allowed.missing {
                        let where_text: String = match &allowed.path {
                            Some(path) => path.display().to_string(),
                            None => String::from("~/.config/folder-variables/allowed.jsonc"),
                        };
                        messages.push(format!(
                            "\"{}\" is not set: there is no allowed file at {where_text}; to allow exactly this name and value here, add: {suggested}",
                            variable.name
                        ));
                    } else {
                        messages.push(format!(
                            "\"{}\" is not set: no entry allows this name and value here; to allow exactly this name and value here, add: {suggested}",
                            variable.name
                        ));
                    }
                }
            }
        }
    }
    let script: String = lines_for_changes(
        shell,
        &read.record,
        &next_record,
        &after_values,
    );
    touch_marker(marker)?;
    for line in messages {
        eprintln!("{line}");
    }
    print!("{script}");
    return Ok(0);
}

/// What:
/// Works out one project variable's value form.
/// Why:
/// Both a set text and an append text insert variables,
/// while an append keeps its separator for the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workOutVariable(value: ProjectValue, folder: string, record: Record): ValueOutcome
/// ```
fn work_out_variable(
    value: &ProjectValue,
    folder: &str,
    record: &Record,
) -> Result<ValueOutcome, WorkProblem> {
    let (text, separator): (&str, Option<String>) = match value {
        ProjectValue::Set {
            text,
        } => (text, None),
        ProjectValue::Append {
            text,
            separator,
        } => (text, Some(separator.clone())),
    };
    let worked = work_out(text, folder, |name| {
        return value_before_project(record, name);
    })?;
    return Ok(ValueOutcome {
        finished: worked.finished,
        pattern_text: worked.pattern_text,
        append_separator: separator,
    });
}

/// What:
/// Makes the marker file whose time the hook compares with the two files.
/// Why:
/// A prompt without a change can then check only times and start no program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchMarker(marker: string | undefined): void {
///   if (!marker) return;
///   mkdirSync(dirname(marker), { recursive: true });
///   writeFileSync(marker, '');
/// }
/// ```
fn touch_marker(marker: Option<&str>) -> Result<(), String> {
    let Some(marker_text) = marker else {
        return Ok(());
    };
    let path: &Path = Path::new(marker_text);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            return format!("cannot make marker folder {}: {error}", parent.display());
        })?;
    }
    fs::File::create(path).map_err(|error| {
        return format!("cannot touch marker {}: {error}", path.display());
    })?;
    return Ok(());
}
