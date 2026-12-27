//! What:
//! `folder-variables doctor`:
//! says what is not in order,
//! then what the project gets and why.
//! Why:
//! It changes nothing,
//! and a value that is not allowed is no fault.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function doctor(): number
//! ```

/// Import the environment check for the hook number.
/// What:
/// `std::env::var_os` reads the shell number the hook exports when it is loaded.
/// Why:
/// Doctor says when the hook is not loaded in this terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.FOLDER_VARIABLES_HOOK !== undefined
/// ```
use std::env;

/// Import the parent process number.
/// What:
/// `parent_id` is the number of the process that started this one.
/// Why:
/// A child shell without the hook inherits the record number of the shell that loaded it,
/// so doctor compares the number with the shell it was started from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.ppid
/// ```
use std::os::unix::process::parent_id;

/// Import the current folder.
/// What:
/// `std::env::current_dir` gives the folder the person stands in.
/// Why:
/// Doctor reports the nearest project file from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.cwd()
/// ```
use std::env::current_dir;

/// Import the decision of one variable.
/// What:
/// `decide_one` and `Decision` decide a variable and name the entry that allowed it.
/// Why:
/// Doctor uses the same decision as the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decide_one, Decision } from '../deciding/deciding_one_variable';
/// ```
use crate::deciding::deciding_one_variable::{
    Decision,
    decide_one,
};

/// Import the home folder lookup.
/// What:
/// `home_folder` reads `HOME` as the person's home.
/// Why:
/// Doctor looks for the allowed file there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { home_folder } from '../deciding/places_on_disk';
/// ```
use crate::deciding::places_on_disk::home_folder;

/// Import the suggested line builder.
/// What:
/// `suggested_line` writes the allowed entry for a refused variable.
/// Why:
/// Doctor shows the line that would allow this name and value here.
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
/// Doctor checks what the finished value would be without printing it.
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

/// Import the package that puts the hook into start files.
/// What:
/// `shells_without_the_line` names the shells of this computer whose start file has no line.
/// Why:
/// Doctor says when a shell lacks the line and what to type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellsWithoutTheLine } from './offering_to_every_shell';
/// ```
use crate::doing_what_is_asked::offering_to_every_shell::shells_without_the_line;

/// Import the setup loader.
/// What:
/// `AllowedLoad`,
/// `load_allowed` and `load_project` read the two JSONC files.
/// Why:
/// Doctor reports their mistakes and warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AllowedLoad, load_allowed, load_project } from './reading_the_setup';
/// ```
use crate::doing_what_is_asked::reading_the_setup::{
    AllowedLoad,
    load_allowed,
    load_project,
};

/// Import the door kind of a sensitive name.
/// What:
/// `Door::Code` and `Door::Connection` say why a name must be written letter by letter.
/// Why:
/// Doctor words the reason for a sensitive name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Door } from '../names_with_extra_power';
/// ```
use crate::names_with_extra_power::Door;

/// Import the project value forms.
/// What:
/// `ProjectValue` tells a set from an append.
/// Why:
/// Doctor says which form the project uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProjectValue } from '../reading_the_texts/the_projects_file';
/// ```
use crate::reading_the_texts::the_projects_file::ProjectValue;

/// Import the terminal text shower.
/// What:
/// `shown_for_a_terminal` makes unseen characters visible in a printed line.
/// Why:
/// Every line doctor prints may hold text from either file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shown_for_a_terminal } from '../showing_characters_nobody_can_see';
/// ```
use crate::showing_characters_nobody_can_see::shown_for_a_terminal;

/// Import the record helpers.
/// What:
/// `read_record` reads the exported record and `value_before_project` gives the value from before the project.
/// Why:
/// Doctor inserts variables with the same before values that apply uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_record, value_before_project } from './the_record_in_apply';
/// ```
use crate::doing_what_is_asked::the_record_in_apply::{
    read_record,
    value_before_project,
};

/// Import the writer trait so doctor can write a line without panicking when the reader is gone.
/// What:
/// `Write::write_all` writes the whole line to standard output.
/// Why:
/// Doctor reports through one place that handles a broken pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stdout.write(line)
/// ```
use std::io::Write;

/// What:
/// Writes one line of doctor's answer.
/// Why:
/// A reader that has gone away must not end doctor with a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const say = (line: string) => { try { console.log(line); } catch { /* reader gone */ } };
/// ```
fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let result = out.write_all(format!("{}\n", shown_for_a_terminal(line)).as_bytes());
    if let Err(error) = result
        && error.kind() != std::io::ErrorKind::BrokenPipe
    {
        eprintln!("folder-variables doctor: the answer could not be written: {error}");
    }
}

/// What:
/// The words for the entries that fit a name and folder here.
/// Why:
/// The person sees for each name which values it may have here and which entry allows each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowedWords = (allowedHere: AllowedHere[]) => allowedHere.length === 0 ? 'none' : allowedHere.map(x => `entry ${x.entry}: ${x.values.map(v => `"${v}"`).join(', ')}`).join('; ');
/// ```
fn allowed_words(allowed_here: &[crate::deciding::deciding_one_variable::AllowedHere]) -> String {
    if allowed_here.is_empty() {
        return String::from("none");
    }
    let mut parts: Vec<String> = Vec::new();
    for entry in allowed_here {
        let values: Vec<String> = entry
            .values
            .iter()
            .map(|value| return format!("\"{value}\""))
            .collect();
        parts.push(format!("entry {}: {}", entry.entry, values.join(", ")));
    }
    return parts.join("; ");
}

/// What:
/// Runs `doctor` and returns its exit status.
/// Why:
/// One for something not in order,
/// zero otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctor(): number
/// ```
pub fn doctor() -> Result<i32, String> {
    let mut findings: Vec<String> = Vec::new();
    match env::var("FOLDER_VARIABLES_HOOK") {
        Err(_) => {
            findings.push(String::from("the hook is not loaded in this terminal"));
        }
        Ok(number) => {
            let parent: u32 = parent_id();
            if number != parent.to_string() {
                findings.push(format!(
                    "the hook is not loaded in this terminal: FOLDER_VARIABLES_HOOK names shell {number}, not this shell {parent}"
                ));
            }
        }
    }
    let read = read_record();
    if let Some(problem) = &read.problem {
        findings.push(problem.clone());
    }
    let home: Option<String> = home_folder();
    if let Some(home_text) = &home {
        match shells_without_the_line(std::path::Path::new(home_text)) {
            Ok(missing) => {
                for file in missing {
                    findings.push(format!(
                        "{}: {} has no line that loads folder-variables; add it with: folder-variables init",
                        file.shell.name(),
                        file.shown(std::path::Path::new(home_text))
                    ));
                }
            }
            Err(problem) => findings.push(problem),
        }
    }
    let allowed: AllowedLoad = load_allowed(home.as_deref());
    if allowed.missing {
        let where_text: String = match &allowed.path {
            Some(path) => path.display().to_string(),
            None => String::from("~/.config/folder-variables/allowed.jsonc"),
        };
        findings.push(format!("cannot read {where_text}: there is no such file"));
    }
    if let Some(problem) = &allowed.problem {
        findings.push(problem.clone());
    }
    for mistake in &allowed.checked.mistakes {
        findings.push(match &allowed.path {
            Some(path) => format!("{}: {mistake}", path.display()),
            None => mistake.clone(),
        });
    }
    for warning in &allowed.checked.warnings {
        findings.push(match &allowed.path {
            Some(path) => format!("{}: {warning}", path.display()),
            None => warning.clone(),
        });
    }
    let start = current_dir().map_err(|error| {
        return format!("cannot read the current folder: {error}");
    })?;
    let project = load_project(&start);
    if let Some(problem) = &project.problem {
        findings.push(problem.clone());
    }
    for mistake in &project.reading.mistakes {
        findings.push(match &project.file {
            Some(path) => format!("{}: {mistake}", path.display()),
            None => mistake.clone(),
        });
    }
    if findings.is_empty() {
        say("Everything is in order.");
    } else {
        for finding in &findings {
            say(finding);
        }
    }
    let allowed_usable: bool = allowed.problem.is_none() && allowed.checked.mistakes.is_empty();
    let project_usable: bool = project.problem.is_none() && project.reading.mistakes.is_empty();
    if project.file.is_none() {
        say("no .folder-variables.jsonc in this folder or above");
        return Ok(i32::from(!findings.is_empty()));
    }
    if !project_usable {
        say("nothing is set because the project's file has a mistake");
        return Ok(i32::from(!findings.is_empty()));
    }
    if !allowed_usable {
        say("nothing is set because the allowed file has a mistake");
        return Ok(i32::from(!findings.is_empty()));
    }
    for variable in &project.reading.variables {
        let (text, _separator): (&str, Option<&str>) = match &variable.value {
            ProjectValue::Set {
                text,
            } => (text, None),
            ProjectValue::Append {
                text,
                separator,
            } => (text, Some(separator)),
        };
        let worked_result = work_out(text, &project.real_folder, |name| {
            return value_before_project(&read.record, name);
        });
        let worked = match worked_result {
            Ok(done) => done,
            Err(WorkProblem::MissingVariable {
                name: missing,
            }) => {
                let hint: String = if looks_like_config_dir_in_another_spelling(&missing) {
                    String::from("; write ${configDir} for the folder of the project's file")
                } else {
                    String::new()
                };
                say(&format!(
                    "{}: is not set to \"{text}\": it inserts {missing}, which is not set{hint}",
                    variable.name
                ));
                continue;
            }
            Err(WorkProblem::UnfinishedInsertion) => {
                say(&format!(
                    "{}: is not set to \"{text}\": a ${{ has no closing brace",
                    variable.name
                ));
                continue;
            }
        };
        let decision = decide_one(
            &variable.name,
            &worked.finished,
            &allowed.checked.entries,
            &project.real_folder,
        );
        let allowed_text: String = allowed_words(&decision.allowed_here);
        let suggested: String =
            suggested_line(&variable.name, &worked.pattern_text, &project.real_folder);
        let gap_note: String = if worked.had_variable_insertion {
            String::from(
                " (the line has a gap in words; narrow it to what the inserted variable may be)",
            )
        } else {
            String::new()
        };
        match decision.decision {
            Decision::Set {
                entry,
            } => match &variable.value {
                ProjectValue::Set {
                    ..
                } => say(&format!(
                    "{}: is set to \"{text}\" by entry {entry}. Values allowed here: {allowed_text}.",
                    variable.name
                )),
                ProjectValue::Append {
                    separator,
                    ..
                } => say(&format!(
                    "{}: appends \"{text}\" with separator \"{separator}\" by entry {entry}. Values allowed here: {allowed_text}.",
                    variable.name
                )),
            },
            Decision::Path => {
                say("PATH is not set; chromapm adds folders.");
            }
            Decision::BadName => {
                say(&format!(
                    "{}: is not set: it is not a shell variable name. Values allowed here: {allowed_text}.",
                    variable.name
                ));
            }
            Decision::Sensitive {
                door,
                what,
            } => {
                let reason: &str = match door {
                    Door::Code => "makes programs run other code",
                    Door::Connection => "leads a connection somewhere else",
                };
                say(&format!(
                    "{}: is not set to \"{text}\": its name {reason} ({what}), so an allowed entry must name it letter by letter. Values allowed here: {allowed_text}. To allow exactly this name and value here, add: {suggested}{gap_note}.",
                    variable.name
                ));
            }
            Decision::OtherFolder {
                entry,
            } => {
                say(&format!(
                    "{}: is not set to \"{text}\": entry {entry} allows this value only in other folders. Values allowed here: {allowed_text}. To allow exactly this name and value here, add: {suggested}{gap_note}.",
                    variable.name
                ));
            }
            Decision::NotAllowed => {
                let why: String = if allowed.missing {
                    String::from("there is no allowed file")
                } else {
                    String::from("no entry allows this name and value here")
                };
                say(&format!(
                    "{}: is not set to \"{text}\": {why}. Values allowed here: {allowed_text}. To allow exactly this name and value here, add: {suggested}{gap_note}.",
                    variable.name
                ));
            }
        }
    }
    return Ok(i32::from(!findings.is_empty()));
}
