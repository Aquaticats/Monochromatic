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
/// The folders a new terminal begins with and whether `chromapm` is found there.
/// Why:
/// A start-file line that checks `chromapm` does nothing when no folder on that `PATH` holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chromapmIsFoundIn, pathFoldersANewTerminalBeginsWith } from '../the_link_that_puts_chromapm_on_a_new_terminals_path.ts';
/// ```
use super::super::the_link_that_puts_chromapm_on_a_new_terminals_path::{
    THE_PERSONS_BIN_FOLDER_IN_A_START_FILE,
    chromapm_is_found_in,
    path_folders_a_new_terminal_begins_with,
    person_bin_dir,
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
    findings.extend(chromapm_not_found_findings(home, &variable));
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
/// Whether the line of `chromapm` in a start file puts the person's bin folder on `PATH` itself.
/// A file that cannot be read counts as one that does not.
/// Why:
/// `init` leaves that part out where the folder is on `PATH` already,
/// and such a line finds nothing when the folder is gone from `PATH` later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineAddsThePersonsBinFolder = (path: string): boolean =>
///   readFileSync(path, 'utf8').split('\n').some((line) => line.includes('chromapm init ') && line.includes('$HOME/.local/bin'));
/// ```
fn line_adds_the_persons_bin_folder(path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    return text.lines().any(|line| {
        return !line.trim_start().starts_with('#')
            && line.contains("chromapm init ")
            && line.contains(THE_PERSONS_BIN_FOLDER_IN_A_START_FILE);
    });
}

/// What:
/// Names every shell whose start file has the line of `chromapm`
/// while no folder on the `PATH` a new terminal begins with holds the program.
/// Why:
/// The line checks `command -v chromapm` and does nothing silently when the program is missing,
/// so a hook the doctor would call in order must be named as a finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chromapmNotFoundFindings(home, variable): string[] {
///   const folders = pathFoldersANewTerminalBeginsWith(variable);
///   if (chromapmIsFoundIn(folders)) return [];
///   const findings: string[] = [];
///   for (const file of filesOfInstalledShells(tool(), home, variable)) {
///     if (file.hasTheLine(tool())) findings.push(`${file.shell.name()}: ${file.shown(home)} has chromapm's line, but chromapm is not found on the PATH a new terminal begins with; put a link at ~/.local/bin/chromapm to the newest installed copy, or run chromapm init`);
///   }
///   return findings;
/// }
/// ```
fn chromapm_not_found_findings(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Vec<String> {
    if chromapm_is_found_in(&path_folders_a_new_terminal_begins_with(variable)) {
        return Vec::new();
    }
    // The link of `init` helps only a line that puts the person's bin folder on `PATH` itself.
    let is_in_the_persons_bin: bool = chromapm_is_found_in(&[person_bin_dir(home)]);
    let mut findings: Vec<String> = Vec::new();
    let described = tool();
    let files = match monochromatic_putting_a_hook_into_every_shell::installed_shells_and_their_offers::files_of_installed_shells(&described, home, variable) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    for file in files {
        let has_it: bool = match file.has_the_line(&described) {
            Ok(answer) => answer,
            Err(_) => continue,
        };
        if !has_it || (is_in_the_persons_bin && line_adds_the_persons_bin_folder(&file.path)) {
            continue;
        }
        let way_out: &str = if is_in_the_persons_bin {
            "it is in ~/.local/bin, which is not on that PATH; type: chromapm init --no-shell, and then: chromapm init --every-shell"
        } else {
            "put a link at ~/.local/bin/chromapm to the newest installed copy, or run chromapm init"
        };
        findings.push(format!(
            "{}: {} has chromapm's line, but chromapm is not found on the PATH a new terminal begins with; {way_out}",
            file.shell.name(),
            file.shown(home)
        ));
    }
    return findings;
}

/// What:
/// Whether a trimmed line opens a shell block that an old path line stands in.
/// Why:
/// The opening `if` of a guard and the indented lines it holds belong to the same block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const opensABlock = (trimmed: string): boolean =>
///   trimmed.startsWith('if ') || trimmed === 'if(' || trimmed.startsWith('if[') || trimmed.startsWith('if (') || trimmed.startsWith('if -');
/// ```
fn opens_a_block(trimmed: &str) -> bool {
    return trimmed.starts_with("if ")
        || trimmed.starts_with("if(")
        || trimmed.starts_with("if[")
        || trimmed.starts_with("if (")
        || trimmed.starts_with("if-");
}

/// What:
/// Whether a trimmed line closes a shell block.
/// Why:
/// The closing `fi` or `end` belongs to the block the old path line stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closesABlock = (trimmed: string): boolean => ['fi', 'end', '}', 'fi;', 'end;'].includes(trimmed);
/// ```
fn closes_a_block(trimmed: &str) -> bool {
    return trimmed == "fi"
        || trimmed == "end"
        || trimmed == "}"
        || trimmed == "fi;"
        || trimmed == "end;";
}

/// What:
/// The first and last line number of the block an old path line belongs to.
/// Why:
/// A person takes out the whole block,
/// so the finding names every line of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockAround(lines: string[], index: number): [number, number] {
///   let start = index;
///   while (start > 0) {
///     const above = lines[start - 1];
///     const trimmed = above.trim();
///     if (trimmed === '') break;
///     if (trimmed.startsWith('#')) { start -= 1; continue; }
///     if (opensABlock(trimmed)) { start -= 1; continue; }
///     if ((above.startsWith(' ') || above.startsWith('\t')) && !trimmed.startsWith('.')) { start -= 1; continue; }
///     break;
///   }
///   let end = index;
///   while (end + 1 < lines.length) {
///     const below = lines[end + 1];
///     const trimmed = below.trim();
///     if (closesABlock(trimmed)) { end += 1; break; }
///     if (trimmed === '') break;
///     if (below.startsWith(' ') || below.startsWith('\t')) { end += 1; continue; }
///     break;
///   }
///   return [start + 1, end + 1];
/// }
/// ```
fn block_around(
    lines: &[&str],
    index: usize,
) -> (usize, usize) {
    let mut start: usize = index;
    while start > 0 {
        let above: &str = lines[start - 1];
        let trimmed: &str = above.trim();
        if trimmed.is_empty() {
            break;
        }
        if trimmed.contains("chromapm init") {
            break;
        }
        if trimmed.starts_with('#') || opens_a_block(trimmed) {
            start -= 1;
            continue;
        }
        let indented: bool = above.starts_with(' ') || above.starts_with('\t');
        if indented && !trimmed.starts_with('.') {
            start -= 1;
            continue;
        }
        break;
    }
    let mut end: usize = index;
    while end + 1 < lines.len() {
        let below: &str = lines[end + 1];
        let trimmed: &str = below.trim();
        if closes_a_block(trimmed) {
            end += 1;
            break;
        }
        if trimmed.is_empty() {
            break;
        }
        if below.starts_with(' ') || below.starts_with('\t') {
            end += 1;
            continue;
        }
        break;
    }
    return (start + 1, end + 1);
}

/// What:
/// Finds every start-file block that loads an old `.cache/path.bash` or `.cache/path.fish` file.
/// Why:
/// Those files go away,
/// so the doctor names the start file,
/// the lines of the block and which old file it loads,
/// and names `init` only for a shell that has no line of `chromapm`.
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
        let described = tool();
        let has_the_line: bool = file.has_the_line(&described).unwrap_or(false);
        let lines: Vec<&str> = text.lines().collect();
        let mut reported: Vec<usize> = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            let trimmed: &str = line.trim_start();
            if trimmed.starts_with('#') {
                continue;
            }
            let found: Option<&str> = OLD_PATH_FILES
                .iter()
                .copied()
                .find(|old| return trimmed.contains(old));
            let Some(old) = found else {
                continue;
            };
            if reported.contains(&index) {
                continue;
            }
            let (first, last): (usize, usize) = block_around(&lines, index);
            for consumed in (first - 1)..last {
                reported.push(consumed);
            }
            let where_lines: String = if last > first {
                format!("lines {first}-{last}")
            } else {
                format!("line {first}")
            };
            let load_word: &str = if last > first { "load" } else { "loads" };
            let add_init: &str = if has_the_line {
                ""
            } else {
                "; to load chromapm's hook too, type: chromapm init"
            };
            findings.push(format!(
                "{}: {} {where_lines} {load_word} {old}, which is no longer needed; chromapm's hook puts a checkout's folders on PATH after cd, so the {where_lines} can be taken out{add_init}",
                shell.name(),
                file.shown(home)
            ));
        }
    }
    return findings;
}
