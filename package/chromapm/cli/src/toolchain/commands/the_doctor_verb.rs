//! What:
//! `chromapm doctor`:
//! names every shell of this computer whose start file has no line of `chromapm`,
//! and every start-file line that still loads a `.cache/path.bash` or `.cache/path.fish` file.
//! Why:
//! A shell without the line gets no folders after `cd`,
//! and the files `file-enforcer` wrote are no longer needed now that the hook puts those folders on `PATH`.
//! The verb changes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function doctorVerb(home: string, env: EnvMap): number
//! ```

/// What:
/// Files.
/// Why:
/// The start files are read to find old path lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// The variable reader hands the package values of that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A start file that exists but cannot be read is a finding,
/// while one that is not there is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The borrowed path type.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The home folder is lent to the package and to `shown`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// The environment of this run and its variable reader.
/// Why:
/// The start files and the installed shells are found from the variables of this run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EnvMap } from '../scope.ts';
/// ```
use super::super::scope::EnvMap;

/// What:
/// What `chromapm` hands the package that writes start files.
/// Why:
/// The list of missing shells and the tool description come from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tool, variableIn } from '../offering_to_every_shell.ts';
/// ```
use super::super::offering_to_every_shell::{
    tool,
    variable_in,
};

/// What:
/// The package that knows each shell's start file and which shells are installed.
/// Why:
/// The doctor asks it for the shells without the line and names the old files the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile, Shell, shellsWhoseFileHasNoLine } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    offering_to_every_shell as package,
    settings_files_of_shells::SettingsFile,
    the_shells::Shell,
};

/// What:
/// The rule-line builder that says which folder-list rule holds at the current folder.
/// Why:
/// A person in a worktree needs to know which rule gives its tools on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleLineWhereStanding } from '../the_rule_that_holds_where_a_person_stands.ts';
/// ```
use super::super::the_rule_that_holds_where_a_person_stands::rule_line_where_standing;
/// What:
/// The directory the command was started in.
/// Why:
/// The rule is reported for the folder a person stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDirectory } from './what_every_verb_prints.ts';
/// ```
use super::what_every_verb_prints::start_directory;

/// What:
/// The names of the files `file-enforcer` used to write for a checkout's `PATH`.
/// Why:
/// A start file that loads one of them is told that it is no longer needed and which one it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_PATH_FILES = ['.cache/path.bash', '.cache/path.fish'];
/// ```
const OLD_PATH_FILES: &[&str] = &[".cache/path.bash", ".cache/path.fish"];

/// What:
/// Runs `chromapm doctor` and returns its exit status.
/// Why:
/// One for any finding,
/// zero when every start file is in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function doctorVerb(home: string, env: EnvMap): number {
///   const findings = shellsWithoutTheLine(home, variableIn(env)).concat(oldPathLines(home, variableIn(env)));
///   if (findings.length === 0) { reportLine('Everything is in order.'); return 0; }
///   for (const finding of findings) reportLine(finding);
///   return 1;
/// }
/// ```
pub(super) fn doctor_verb(
    home: &Path,
    env: &EnvMap,
) -> i32 {
    let variable = variable_in(env);
    let mut findings: Vec<String> = Vec::new();
    match package::shells_whose_file_has_no_line(&tool(), home, &variable) {
        Ok(missing) => {
            for file in missing {
                findings.push(format!(
                    "{}: {} has no line that loads chromapm; add it with: chromapm init",
                    file.shell.name(),
                    file.shown(home)
                ));
            }
        }
        Err(problem) => findings.push(problem),
    }
    findings.extend(old_path_line_findings(home, &variable));
    if let Some(rule_line) = rule_line_where_standing(home, env, &start_directory()) {
        crate::notices::report_line(&rule_line);
    }
    if findings.is_empty() {
        crate::notices::report_line("Everything is in order.");
        return 0;
    }
    for finding in findings {
        crate::notices::report_line(&finding);
    }
    return 1;
}

/// What:
/// Finds every start-file line that loads an old `.cache/path.bash` or `.cache/path.fish` file.
/// Why:
/// Those files go away,
/// so the doctor names the start file,
/// the line number and which old file it loads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldPathLineFindings(home: string, variable: (name: string) => string | undefined): string[] {
///   const findings: string[] = [];
///   for (const shell of Shell.ALL) {
///     const file = SettingsFile.of(shell, home, variable);
///     let text: string;
///     try { text = readFileSync(file.path, 'utf8'); } catch { continue; }
///     for (const [index, line] of text.split('\n').entries()) {
///       const trimmed = line.trimStart();
///       if (trimmed.startsWith('#')) continue;
///       const old = OLD_PATH_FILES.find((name) => trimmed.includes(name));
///       if (old !== undefined) findings.push(`${shell.name()}: ${file.shown(home)} line ${index + 1} loads ${old}, which is no longer needed; chromapm's hook puts a checkout's folders on PATH after cd: type: chromapm init`);
///     }
///   }
///   return findings;
/// }
/// ```
fn old_path_line_findings(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();
    for shell in Shell::ALL {
        // What:
        // The start file of this shell,
        // or the reason the system could not name it.
        // Why:
        // On Windows naming the Documents folder can fail,
        // and the other shells are still checked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let file;
        // try { file = SettingsFile.of(shell, home, variable); }
        // catch (problem) { findings.push(`${shell.name()}: the start file cannot be found: ${problem}`); continue; }
        // ```
        let file: SettingsFile = match SettingsFile::of(shell, home, variable) {
            Ok(found) => found,
            Err(problem) => {
                findings.push(format!(
                    "{}: the start file cannot be found: {problem}",
                    shell.name()
                ));
                continue;
            }
        };
        let text: String = match fs::read_to_string(&file.path) {
            Ok(text) => text,
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => continue,
            Err(problem) => {
                findings.push(format!(
                    "{}: {} cannot be read: {problem}",
                    shell.name(),
                    file.shown(home)
                ));
                continue;
            }
        };
        for (index, line) in text.lines().enumerate() {
            let trimmed: &str = line.trim_start();
            if trimmed.starts_with('#') {
                continue;
            }
            for old in OLD_PATH_FILES {
                if !trimmed.contains(old) {
                    continue;
                }
                findings.push(format!(
                    "{}: {} line {} loads {old}, which is no longer needed; chromapm's hook puts a checkout's folders on PATH after cd: type: chromapm init",
                    shell.name(),
                    file.shown(home),
                    index + 1
                ));
                break;
            }
        }
    }
    return findings;
}
