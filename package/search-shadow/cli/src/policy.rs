//! What:
//! The record a refusal is asked about (`Invocation`)
//! and the rule that answers which tool's refusal a run gets (`refusal_for`):
//! ripgrep's,
//! the `grep` family's,
//! `find` and its clone `bfs`'s,
//! or none at all.
//! Why:
//! One record carries everything a policy may look at,
//! and one function picks the policy by the name the program was started under,
//! so the shim asks one question and never chooses a tool family itself.
//! Every other shadowed tool is only slowed down.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // policy.ts
//! export type Invocation = { name: string; args: string[]; allowWide: boolean; stdin: StdinKind; workingDirectory: string; home: string };
//! export function refusalFor(invocation: Invocation): string | undefined { ... }
//! ```

/// What:
/// Imports `PathBuf`,
/// the owned path type,
/// for the working directory and home of an invocation.
/// Why:
/// Those two are the only fields of the record below that are paths,
/// and each rule reads them without borrowing from a caller's buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Every path is a fresh string; there is no borrowed form to choose.
/// ```
use std::path::PathBuf;

/// Imports the refusal rule for `find` and `bfs`.
use crate::policy_find::find_refusal;

/// Imports the refusal rule for the `grep` family.
use crate::policy_grep::grep_refusal;

/// What:
/// Imports the kind of standard input a tool would read.
/// Why:
/// The record below carries one,
/// and the ripgrep rule decides between a pipe and other input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StdinKind } from './stdin-kind.ts';
/// ```
use crate::stdin_kind::StdinKind;

/// What:
/// The next `use` imports the record of ripgrep's configuration file.
/// Why:
/// Every invocation carries one,
/// because ripgrep reads that file's words before the command line's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RipgrepConfig } from './rg-config.ts';
/// ```
use crate::rg_config::RipgrepConfig;

/// What:
/// Re-exports the walk reader's record and its two answers,
/// so every caller reaches them through this module.
/// Why:
/// The shim's tests and the table's test ask `crate::policy` for them,
/// and `refusal_for` below needs a description exactly as those tests do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WalkDescription, describeWalk, wordsRipgrepReads } from './walk-reader.ts';
/// ```
pub use crate::walk_reader::{
    WalkDescription,
    describe_walk,
    words_ripgrep_reads,
};

/// What:
/// Re-exports the ripgrep refusals,
/// the one for a run whose command line stands alone and the one that also reads a configuration file.
/// Why:
/// `refusal_for` below hands every `rg` run to the second,
/// and a test that names no configuration file asks the first,
/// so both are reachable by the names their callers already use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { rgRefusal, rgRefusalWithRipgrepConfig } from './rg-refusal.ts';
/// ```
pub use crate::rg_refusal::{
    rg_refusal,
    rg_refusal_with_ripgrep_config,
};

/// What:
/// `pub struct Invocation { ... }` declares a record holding everything a policy may look at.
/// Every field is OWNED (`String` / `Vec<String>` / `PathBuf`)
/// and not borrowed (`&str` / `&[String]` / `&Path`).
/// Why:
/// One value to pass instead of a long list of arguments.
/// Owned fields mean no lifetime annotations,
/// which have no TypeScript analogue,
/// and copying a few short texts costs nothing next to the search that follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { name: string; args: string[]; allowWide: boolean; stdin: StdinKind; workingDirectory: string; home: string };
/// ```
pub struct Invocation {
    /// The tool name the binary was started under (`rg` / `grep` / `find` and so on).
    pub name: String,
    /// The tool's arguments as lossy text.
    pub arguments: Vec<String>,
    /// Whether the escape-hatch variable is set to `1`.
    pub allow_wide: bool,
    /// What standard input is attached to:
    /// nothing,
    /// a file,
    /// a pipe,
    /// or a socket.
    pub stdin: StdinKind,
    /// The directory the tool will run in.
    pub working_directory: PathBuf,
    /// The user's home directory.
    pub home: PathBuf,
    /// The ripgrep configuration file ripgrep will read for this run,
    /// and the words it prepends:
    /// none,
    /// the words the shadow could read,
    /// or a file the shadow could not read.
    pub ripgrep_config: RipgrepConfig,
}

/// What:
/// `pub fn refusal_for(invocation: &Invocation) -> Option<String>` declares the public entry the shim calls.
/// `&Invocation` lends the record without giving it away.
/// Why:
/// It picks the policy by tool name:
/// `rg`,
/// the `grep` family,
/// or `find` and its clone `bfs`.
/// Every other shadowed tool is only slowed down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function refusalFor(invocation: Invocation): string | undefined { ... }
/// ```
pub fn refusal_for(invocation: &Invocation) -> Option<String> {
    let name: &str = invocation.name.as_str();

    if name == "rg" {
        let in_repository_root: bool = invocation.working_directory.join(".git").exists();
        let directory_text: String = invocation.working_directory.to_string_lossy().to_string();
        return rg_refusal_with_ripgrep_config(
            name,
            &invocation.arguments,
            &invocation.ripgrep_config,
            invocation.allow_wide,
            in_repository_root,
            invocation.stdin,
            &directory_text,
        );
    }
    if name == "grep" || name == "egrep" || name == "fgrep" {
        return grep_refusal(
            name,
            &invocation.arguments,
            invocation.allow_wide,
            &invocation.working_directory,
            &invocation.home,
        );
    }
    if name == "find" || name == "bfs" {
        return find_refusal(
            name,
            &invocation.arguments,
            invocation.allow_wide,
            &invocation.working_directory,
            &invocation.home,
        );
    }
    return None;
}
