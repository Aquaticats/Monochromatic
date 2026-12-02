//! What:
//! The three ripgrep invocations this crate refuses,
//! and the line each one prints.
//! First is the short flag `-r` anywhere (including in clusters like `-rl`):
//! in ripgrep it means `--replace`,
//! not grep's "recursive".
//! Second is a pipe on standard input beside a named search path:
//! ripgrep reads the paths and never the pipe,
//! so the caller's lines are lost.
//! A `-` named where ripgrep reads one of its own inputs is not that case:
//! as a search path (`rg PATTERN -`),
//! or as the value of `-f` / `--file` / `--in` / `--in0`,
//! ripgrep reads the pipe itself.
//! Third is a repository-wide unrestricted walk:
//! a flag that includes hidden or ignored files (`--hidden` / `--no-ignore*` / `-u` / `-.`)
//! with no search path,
//! run from a repository root.
//! A later flag that turns the widening off again (`--no-hidden`,
//! `--ignore`,
//! `--ignore-vcs` and so on) is read the
//! way ripgrep reads it:
//! the last flag for a part of the walk decides.
//! `--files` lists files and reads no standard input,
//! so readable input beside it bounds nothing.
//! Why:
//! `rg -rl pattern` does not list files:
//! it replaces every match with the text `l` in the output,
//! silently.
//! And a wide walk reads hundreds of thousands of files
//! (`.git` / `.cache` / `.claude/worktrees` / `node_modules` / `target`)
//! and stalls the NVMe for every session on the machine.
//! Naming a path makes the walk bounded.
//!
//! What the command line says about the walk is one answer (`walk_reader.rs`),
//! read by all three rules here,
//! and a word this reader could not place is a case it declines on,
//! so no message below is built on a guess.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-refusal.ts
//! export function rgRefusal(name: string, args: string[], allowWide: boolean, inRepositoryRoot: boolean, stdinKind: StdinKind, workingDirectory: string): string | undefined { ... }
//! export function rgRefusalWithRipgrepConfig(name, args, configuration, allowWide, inRepositoryRoot, stdinKind, workingDirectory): string | undefined { ... }
//! ```

/// Imports the escape-hatch variable name for the refusal message.
use crate::constants::ALLOW_WIDE_VARIABLE;

/// What:
/// The next `use` imports the record of ripgrep's configuration file and the module that reads it:
/// the words such a file prepends to a command line,
/// or the answer that the file could not be read.
/// Why:
/// Those words are read before the command line's,
/// so both refusals count them as ripgrep does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RipgrepConfig } from './rg-config.ts';
/// import * as ripgrepConfig from './rg-config.ts';
/// ```
use crate::rg_config::{
    self,
    RipgrepConfig,
};

/// Imports the kind of standard input a tool would read.
use crate::stdin_kind::StdinKind;

/// What:
/// Imports the walk reader's two answers:
/// the record of what the words say about the walk,
/// and the words ripgrep parses for this run.
/// Why:
/// The three rules below decide on that one reading,
/// so none of them parses the argument list a second way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WalkDescription, describeWalk, wordsRipgrepReads } from './walk-reader.ts';
/// ```
use crate::walk_reader::{
    WalkDescription,
    describe_walk,
    words_ripgrep_reads,
};

/// What:
/// `pub fn rg_refusal(...) -> Option<String>` declares a public function returning `Some(message)` when the
/// invocation must be refused and `None` when it may run,
/// for a run whose words are the command line alone.
/// `String` is the owned text type (the sibling `&str` is the borrowed view).
/// Why:
/// Most callers and every case that names no configuration file ask the question this way;
/// `refusal_for` and the cases about a configuration file call
/// `rg_refusal_with_ripgrep_config`,
/// which this function hands the words to.
/// The message is `String` and not `&str` because it is built here and outlives this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rgRefusal(name, args, allowWide, inRepositoryRoot, stdinKind, workingDirectory): string | undefined {
/// return rgRefusalWithRipgrepConfig(name, args, { kind: 'not-read' }, allowWide, inRepositoryRoot, stdinKind, workingDirectory);
/// }
/// ```
pub fn rg_refusal(
    name: &str,
    arguments: &[String],
    allow_wide: bool,
    in_repository_root: bool,
    stdin: StdinKind,
    working_directory: &str,
) -> Option<String> {
    return rg_refusal_with_ripgrep_config(
        name,
        arguments,
        &RipgrepConfig::NotRead,
        allow_wide,
        in_repository_root,
        stdin,
        working_directory,
    );
}

/// What:
/// `pub fn rg_refusal_with_ripgrep_config(...) -> Option<String>` answers the same question with the words a
/// configuration file prepends taken into account.
/// Why:
/// ripgrep reads those words before the command line,
/// so `--hidden` on a line of the file widens a walk exactly as `--hidden` on the command line does,
/// and a refusal that read only the command line would let that walk through (issue 6780).
/// A file that cannot be read adds no word,
/// because ripgrep reads none from it,
/// so the refusals below stand whatever that file's state is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rgRefusalWithRipgrepConfig(name, args, configuration, allowWide, inRepositoryRoot, stdinKind, workingDirectory): string | undefined
/// ```
pub fn rg_refusal_with_ripgrep_config(
    name: &str,
    arguments: &[String],
    configuration: &RipgrepConfig,
    allow_wide: bool,
    in_repository_root: bool,
    stdin: StdinKind,
    working_directory: &str,
) -> Option<String> {
    // Only ripgrep is policed for now; grep and find are only slowed down.
    if name != "rg" {
        return None;
    }

    // What:     `words_ripgrep_reads(arguments, configuration)` gives the word list ripgrep parses: the file's words
    // when it was read, and the command line's alone when it was not.
    // Why:      The walk is described over the words ripgrep reads, and a file that cannot be read adds none
    // (ripgrep warns about it and searches without it), so every refusal below stands on that reading.
    // A pipe or a device holding the file's words is the one state that leaves the reading short, and the two
    // decisions a word of it could turn are guarded on `configuration.words_are_known()`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decisionWords = wordsRipgrepReads(args, configuration);
    // const walk = describeWalk(decisionWords);
    // ```
    let decision_words: Vec<String> = words_ripgrep_reads(arguments, configuration);
    let walk: WalkDescription = describe_walk(&decision_words);
    // The words a person typed, which the message names; a configuration file's words are named beside them.
    let typed: String = arguments.join(" ");
    // What:     `match configuration` splits the record's four cases, and `if !words.is_empty()` runs the first arm
    // only when the file held a word to name.
    // Why:      The refusal message names the file's words when there are any, and otherwise says what became of the
    // file, so a person reading a refusal sees the whole reading it was made on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromTheFile = (configuration) => {
    //   if (configuration.kind === 'words' && configuration.words.length > 0) return ` The file ...`;
    //   if (configuration.kind === 'unreadable') return ` The file ... could not be read ...`;
    //   if (configuration.kind === 'words-cannot-be-known') return ` The file ... is not a regular file ...`;
    //   return '';
    // };
    // ```
    let from_the_file: String = match configuration {
        RipgrepConfig::Words {
            path,
            words,
        } if !words.is_empty() => format!(
            " The file `{}`, named by {}, prepends `{}` to that command line.",
            rg_config::path_text(path),
            rg_config::CONFIG_PATH_VARIABLE,
            words.join(" "),
        ),
        RipgrepConfig::Unreadable {
            path,
        } => format!(
            " The file `{}`, named by {}, could not be read, so ripgrep searches without a word of it.",
            rg_config::path_text(path),
            rg_config::CONFIG_PATH_VARIABLE,
        ),
        RipgrepConfig::WordsCannotBeKnown {
            path,
        } => format!(
            " The file `{}`, named by {}, is not a regular file, so the words it holds are not known here.",
            rg_config::path_text(path),
            rg_config::CONFIG_PATH_VARIABLE,
        ),
        _ => String::new(),
    };

    // The `-r` ban applies everywhere and has no escape hatch: the long `--replace` stays available for real replacement.
    // No word of a configuration file can undo a `-r` a person typed (ripgrep has no flag that turns replacement off:
    // `rg --no-replace` answers `unrecognized flag`), so this refusal is decided even when the file's words are not known.
    if walk.short_replace {
        let replace_message: String = format!(
            "search-shadow: refused `rg {typed}`. In ripgrep `-r` is `--replace`, not grep's \"recursive\" flag: it rewrites each match in the output (`rg -rl PATTERN` prints the text `l` in place of every match, and lists no files). ripgrep already searches directories recursively, so drop `-r`; use `-l` to list file names, or write `--replace TEXT` if you really mean replacement.{from_the_file}",
        );
        return Some(replace_message);
    }

    // The two decisions below turn on how many search paths the words name and which parts of the walk a flag left
    // wide, and a word the shadow never saw may change either. A pipe, a socket or a device holding the file decides
    // nothing: the shadow says so and lets ripgrep run, because a refused search costs the search.
    if !configuration.words_are_known() {
        return None;
    }

    // A pipe on standard input beside a named search path loses the caller's lines: ripgrep reads the paths and never
    // the pipe. This holds in any directory, so it comes before the repository-root question and has no wide-walk escape
    // hatch (`SEARCH_SHADOW_ALLOW_WIDE` names a full walk, not a dropped pipe).
    // A word this file cannot place makes the count of search paths a guess, and a guess is not grounds for refusing:
    // a refused search costs the search, and the flag's value may be the word taken for a path (`rg_flags.rs`).
    let pipe_would_be_ignored: bool = stdin.is_pipe()
        && !walk.informational
        && !walk.files_mode
        && !walk.stdin_marker_named
        && !walk.unknown_flag_seen
        && (walk.path_count > 0 || walk.paths_from_a_flag);
    if pipe_would_be_ignored {
        let pipe_message: String = format!(
            "search-shadow: refused `rg {typed}`. Its standard input is a pipe, and with these arguments ripgrep reads the named search paths and never the pipe, so the piped lines would be dropped. To filter those lines, drop the search path: with no path ripgrep reads its standard input. To search the path, run the same command without a pipe. To read both, name `-` beside the path: ripgrep treats `-` as its standard input. To keep the pipe and still name paths, hand ripgrep a file that is the pipe: `-f -` or `--file=-` reads the patterns from it, and `--in -` or `--in0 -` reads the list of search paths from it.{from_the_file}",
        );
        return Some(pipe_message);
    }

    // The escape hatch for one deliberate full walk.
    if allow_wide {
        return None;
    }
    // Outside a repository root a walk is bounded by the directory itself.
    if !in_repository_root {
        return None;
    }
    // With input to read and no path, ripgrep reads the input and walks nothing; `--files` is the exception, because
    // it lists files and never reads standard input (measured with ripgrep 16.0.0: `printf 'x\n' | rg --hidden --files`
    // lists the hidden files of the whole directory).
    if stdin.reads_input() && !walk.files_mode {
        return None;
    }

    // A word this file cannot place makes the count of search paths a guess, and a guess is not grounds for refusing
    // (`rg_flags.rs`).
    if walk.informational
        || !walk.widened
        || walk.path_count > 0
        || walk.paths_from_a_flag
        || walk.unknown_flag_seen
    {
        return None;
    }

    // What:     `format!("...{}...", value)` builds an owned `String` by filling each `{}` with the next value (a
    // macro, which is why it ends in `!`).
    // Why:      The message names the affected command and directory, then every way to proceed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = `search-shadow: refused ...${workingDirectory}...`;
    // ```
    let message: String = format!(
        "search-shadow: refused `rg {typed}`. With hidden or ignored files included and no search path, it would walk all of {working_directory} (.git, .cache, .claude/worktrees, node_modules and target hold hundreds of thousands of files), which stalls this machine's disk for every session. Name a narrower path, for example `rg --hidden PATTERN .github`, or set {ALLOW_WIDE_VARIABLE}=1 for one deliberate full walk.{from_the_file}",
    );

    // What:     `Some(message)` wraps the text in the "present" case of `Option`.
    // Why:      Tell the shadow to refuse and print this message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return message;
    // ```
    return Some(message);
}
