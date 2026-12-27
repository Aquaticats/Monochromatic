//! What:
//! The hidden `apply` command that the hooks run when the folder or one of the two files changed.
//! Why:
//! It prints shell code on standard output and messages on standard error,
//! and touches the marker so an unchanged prompt starts nothing.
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

/// Import the environment lookup for inserted variables.
/// What:
/// `std::env::var` reads one variable as text or says it is not set.
/// Why:
/// `${NAME}` stands for the variable as it was before the project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env[name];
/// ```
use std::env;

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

/// Import the decision of one variable.
/// What:
/// `decide_one` and `Decision` say whether a project variable is set and which entry allowed it.
/// Why:
/// Every project variable is decided before the shell code is written.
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

/// Import the shell output helpers.
/// What:
/// `Shell`,
/// `put_line` and `append_line` write shell lines for the chosen shell.
/// Why:
/// Values become quoted shell text only here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { append_line, put_line } from '../shells';
/// ```
use crate::shells::{
    Shell,
    append_line,
    put_line,
};

/// Import the project value forms.
/// What:
/// `ProjectValue` tells a set from an append.
/// Why:
/// The two forms are worked out and emitted differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProjectValue } from '../reading_the_texts/the_projects_file';
/// ```
use crate::reading_the_texts::the_projects_file::ProjectValue;

/// What:
/// What a project variable's value is worked out to before it is emitted.
/// Why:
/// A set uses the finished text,
/// while an append adds its finished text behind the old value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeFor = (value: ProjectValue, finished: string) => value.kind === 'set' ? ... : ...;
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
/// The hooks capture standard output and evaluate it,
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
    let mut script: String = String::new();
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
    if usable_allowed && usable_project {
        for variable in &project.reading.variables {
            let worked_out: Result<ValueOutcome, WorkProblem> =
                work_out_variable(&variable.value, &project.real_folder);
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
                } => match &outcome.append_separator {
                    Some(separator) => script.push_str(&append_line(
                        shell,
                        &variable.name,
                        &outcome.finished,
                        separator,
                    )),
                    None => script.push_str(&put_line(shell, &variable.name, &outcome.finished)),
                },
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
/// while an append keeps its separator for the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workOutVariable(value: ProjectValue, folder: string): ValueOutcome
/// ```
fn work_out_variable(
    value: &ProjectValue,
    folder: &str,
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
    let worked = work_out(text, folder, |name| return env::var(name).ok())?;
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
