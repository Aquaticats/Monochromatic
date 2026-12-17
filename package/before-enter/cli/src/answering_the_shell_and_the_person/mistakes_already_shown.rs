//! What:
//! Remembers which mistakes in the rule files a shell session was already told.
//! Why:
//! The program runs again for every Enter,
//! and the same mistake each time would be a nuisance.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function newsFor(program: CompiledProgram, shell: Shell, session?: string): Mistake[];
//! ```

/// Import the set.
/// What:
/// `HashSet` holds each value once and answers whether a value is in it.
/// Unlike a TS `Set` it forgets in which order things were added;
/// its sibling `BTreeSet` keeps them sorted.
/// Why:
/// The only question is whether a mistake was told before,
/// never in which order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// This program runs once for each Enter,
/// so what it remembers has to be in a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the number of the program that started this one.
/// What:
/// `parent_id` asks the operating system which program started this one.
/// It is under `os::unix` because the standard library offers it only where the system is a Unix.
/// Why:
/// When `check` is run without a session token,
/// the program that started it stands for the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const parent: number = process.ppid;
/// ```
use std::os::unix::process::parent_id;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Looking at a path and writing to it only needs it lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function loadDirectory(directory: string): ParsedFiles;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The path of that file is put together from the home folder and the name of the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Each shell has a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that gives a shell's name as text.
/// Why:
/// The file is named after the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellName } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::shell_name;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Those a session was not told yet are given back to be shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

/// What:
/// A rule file's path and a number made from its text.
/// Why:
/// The number of the file changes with its text,
/// so after an edit its mistakes are told again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SourceMeta } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::SourceMeta;

/// What:
/// A function that makes a number from bytes,
/// the same one for the same bytes.
/// Why:
/// A mistake is remembered by a number made from its text,
/// so no text of a rule is stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentHash } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::content_hash;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// It has the mistakes,
/// and for each file a number that changes when the file is edited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A function that words a mistake with the rule or string it is in.
/// Why:
/// The same words in two rules are two mistakes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeWithItsRule } from '../preparing_rules/listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::mistake_with_its_rule;

/// What:
/// What a session has not been told yet.
/// Why:
/// Both kinds of news are remembered in the same file,
/// so they are looked up together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct News {
    /// The mistakes in the rule files.
    pub mistakes: Vec<Mistake>,
    /// Whether the hook of the shell is older than the program.
    pub old_hook: bool,
}

/// What:
/// Picks the mistakes this shell session was not told yet,
/// and remembers them as told.
/// Why:
/// Each line of the file is one mistake told to one session.
/// What a person typed is never part of it.
pub fn news_for(
    program: &CompiledProgram,
    shell: Shell,
    session: Option<&str>,
    has_old_hook: bool,
) -> News {
    // Without a place to remember anything it is better to repeat a mistake than to hide it.
    let Some(path) = state_file(shell) else {
        return News {
            mistakes: program.mistakes.clone(),
            old_hook: has_old_hook,
        };
    };
    let token: String = session_token(session);
    // What:
    // `unwrap_or_default` gives an empty text when the file cannot be read.
    // Why:
    // At the first run there is no file,
    // and a broken one only means that mistakes are told once more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let before = ''; try { before = readFileSync(path, 'utf8'); } catch { /* told again */ }
    // ```
    let before: String = fs::read_to_string(&path).unwrap_or_default();
    let told: HashSet<&str> = before.lines().collect();
    // What:
    // `filter` keeps the lines the small function says yes to.
    // Why:
    // The lines of other open sessions are theirs,
    // and those of ended ones would pile up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = before.split('\n').filter((line) => belongsToAnother(line, token));
    // ```
    let mut kept: Vec<String> = before
        .lines()
        .filter(|line| return belongs_to_another_open_session(line, &token))
        .map(String::from)
        .collect();
    let mut fresh: Vec<Mistake> = Vec::new();
    for mistake in &program.mistakes {
        let line: String = remembered_as(program, mistake, &token);
        if !told.contains(line.as_str()) {
            fresh.push(mistake.clone());
        }
        // A mistake that is gone is not added again,
        // so it is told anew if it ever comes back.
        kept.push(line);
    }
    let old_hook_line: String = format!("{token}\told hook");
    let old_hook: bool = has_old_hook && !told.contains(old_hook_line.as_str());
    if has_old_hook {
        kept.push(old_hook_line.clone());
    }
    let after: String = kept.iter().map(|line| return format!("{line}\n")).collect();
    // Most of the time nothing is new,
    // and then nothing is written while the person waits.
    if after != before {
        remember(&path, &after);
    }
    return News {
        mistakes: fresh,
        old_hook,
    };
}

/// What:
/// Gives the path of the file for one kind of shell.
/// Why:
/// The standard for these folders has one for what a program remembers,
/// apart from what a person configures.
/// Shells of different kinds never wait for or overwrite each other.
fn state_file(shell: Shell) -> Option<PathBuf> {
    // What:
    // `var_os` gives a variable or `None`,
    // `filter` turns an empty one into `None` as well,
    // and `or_else` tries the next way when there is `None`.
    // The `?` ends the function with `None` when that fails too.
    // Why:
    // The standard says that an empty variable counts as not set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = process.env.XDG_STATE_HOME || (home && join(home, '.local', 'state'));
    // ```
    let state: PathBuf = std::env::var_os("XDG_STATE_HOME")
        .filter(|value| return !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let home = std::env::var_os("HOME")?;
            return Some(PathBuf::from(home).join(".local").join("state"));
        })?;
    return Some(
        state
            .join("monochromatic-dev")
            .join("before-enter")
            .join(format!("{}.state", shell_name(shell))),
    );
}

/// What:
/// Gives the name under which a session is remembered.
/// Why:
/// The hook passes one that begins with the process number of the shell.
/// When a person runs the program by hand,
/// the shell they run it from stands for the session.
fn session_token(session: Option<&str>) -> String {
    let token: &str = session.unwrap_or_default();
    if token.is_empty() {
        return parent_id().to_string();
    }
    // A blank or a line end in it would be read as the end of the name.
    return token.replace(
        |character: char| return character.is_whitespace() || character.is_control(),
        "_",
    );
}

/// What:
/// Whether a line belongs to another session that is still open.
/// Why:
/// A process number that is in use again can keep a few old lines for longer,
/// which harms nobody.
fn belongs_to_another_open_session(
    line: &str,
    token: &str,
) -> bool {
    // What:
    // `split_once` cuts at the first tab and gives both sides,
    // or `None` when there is no tab.
    // Why:
    // A line without one was not written by this program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [owner, rest] = line.split('\t', 2);
    // if (rest === undefined || owner === token) return false;
    // ```
    let Some((owner, _)) = line.split_once('\t') else {
        return false;
    };
    let process: &str = owner.split('-').next().unwrap_or_default();
    let is_a_number: bool =
        !process.is_empty() && process.bytes().all(|byte| return byte.is_ascii_digit());
    // Linux has a folder in `/proc` for every program that runs.
    return owner != token && is_a_number && Path::new("/proc").join(process).exists();
}

/// What:
/// Writes a mistake as the line by which it is recognized.
/// Why:
/// The same mistake in the same rule of an unchanged file gives the same line,
/// and any edit of the file gives another one.
fn remembered_as(
    program: &CompiledProgram,
    mistake: &Mistake,
    token: &str,
) -> String {
    let meta: &SourceMeta = &program.metas[mistake.part.file];
    // What:
    // `{:016x}` writes a number with hexadecimal digits,
    // filled up with zeros to a fixed width.
    // Why:
    // The words themselves can hold tabs and line ends,
    // and their number cannot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [token, meta.path, hex(meta.hash), hex(contentHash(mistakeWithItsRule(mistake)))].join('\t');
    // ```
    return format!(
        "{token}\t{}\t{:016x}\t{:016x}",
        meta.path.display(),
        meta.hash,
        content_hash(mistake_with_its_rule(mistake).as_bytes())
    );
}

/// What:
/// Writes the file,
/// and its folder when there is none yet.
/// Why:
/// When this fails,
/// or when another shell writes at the same moment,
/// a mistake is told once more and nothing else happens.
fn remember(
    path: &Path,
    text: &str,
) {
    // What:
    // `is_some_and` is true when there is a folder in the path and it could be made.
    // `let _ =` says that the result is left unused on purpose.
    // Why:
    // A failure here is no reason to keep a command from running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); } catch { /* told again */ }
    // ```
    if path
        .parent()
        .is_some_and(|folder| return fs::create_dir_all(folder).is_ok())
    {
        let _ = fs::write(path, text);
    }
}
