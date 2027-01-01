//! What:
//! `chromapm.lock.json` as it stands on disk at the instant a removal decides,
//! and the names and link paths its rows declare.
//! Why:
//! The owner's answer of 2026-11-15 is "read again before each deletion":
//! another run publishes a lock that declares a name between the scan that found the name undeclared
//! and the step that removes it,
//! and a removal decided from the lock this run read at its start would take a launcher,
//! a record or a link that run had just declared.
//! So every removal asks this module again,
//! and a lock that cannot be read at that instant answers a failure rather than "nothing is declared":
//! a record this tool cannot read proves nothing,
//! and nothing is removed on a guess.
//!
//! The names a row declares are its tool id and every bin it declares:
//! a launcher is named after a bin,
//! and the id is what a launcher's own record names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-lock-as-it-stands-on-disk.ts
//! export function theNamesItDeclares(ctx: Context): Set<string>;  // throws
//! export function thePathsItLinks(ctx: Context): Set<string>;
//! export function nothingDeclares(ctx: Context, id: string, name: string): boolean;  // throws
//! ```

/// Imports the two collections the answers are held in.
use std::collections::BTreeSet;
/// The candidate is borrowed and the lock's declared paths are owned.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the record read that is bounded.
use super::super::a_record_read_with_a_bound::the_text;
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Use the same alias rule on the published lock as on the original plan.
use super::super::exposure::link_directory;
/// Imports what the lock's rows are decoded into.
use super::super::lock::{
    Lock,
    parse_lock,
};
/// Imports what a row declares.
use super::super::model::{
    LockedTool,
    Postinstall,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The most bytes of `chromapm.lock.json` this tool reads.
/// Why:
/// This repository's lock is 54,400 bytes (measured 2026-12-10),
/// and the bound is far above a plan of a few hundred rows;
/// a lock larger than it is not read at all rather than read without end.
pub(super) const THE_LOCK_BYTES: u64 = 4 * 1024 * 1024;

/// What:
/// Every name the rows of `tools` declare:
/// each tool id and each declared bin.
/// Why:
/// A launcher is named after a bin and its record names the tool id,
/// so one removal has to ask about both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namesTheRowsDeclare(tools: LockedTool[]): Set<string>
/// ```
pub(super) fn names_the_rows_declare(tools: &[LockedTool]) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for tool in tools {
        names.insert(tool.declaration.id.clone());
        for bin in &tool.declaration.bins {
            names.insert(bin.clone());
        }
    }
    return names;
}

/// What:
/// Every full path a row of `ctx` declares a postinstall link at.
/// Why:
/// A link standing at one of these paths is the lock's,
/// whatever its target is,
/// and the retirement leaves it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function thePathsItLinks(scope: Scope, tools: LockedTool[]): Set<string>
/// ```
pub(in super::super) fn the_paths_it_links(
    ctx: &Context,
    tools: &[LockedTool],
) -> BTreeSet<PathBuf> {
    let mut paths: BTreeSet<PathBuf> = BTreeSet::new();
    for tool in tools {
        if let Some(Postinstall::Link(link)) = &tool.declaration.options.postinstall {
            paths.insert(link_directory(ctx.scope, &link.link_dir).join(&link.link_name));
        }
    }
    return paths;
}

/// What:
/// The lock on disk,
/// decoded,
/// or the sentence saying why it could not be read.
/// Why:
/// One read of the lock answers a whole removal,
/// and every caller has to report the same refusal words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLockOnDisk(ctx: Context): Lock  // throws
/// ```
fn the_lock_on_disk(ctx: &Context) -> Result<Lock, String> {
    let label: String = shown_in_a_sentence(&ctx.scope.lock_file);
    let text: String = match the_text(&ctx.scope.lock_file, THE_LOCK_BYTES)? {
        Some(found) => found,
        None => {
            return Err(format!(
                "{} does not exist, so nothing is retired: the lock that says which names are declared could not be read",
                label
            ));
        }
    };
    return match parse_lock(ctx.scope.kind, &text, &label) {
        Ok(parsed) => Ok(parsed.lock),
        Err(error) => Err(error.text()),
    };
}

/// What:
/// Whether the latest lock claims the link by path or protects the name it serves.
/// Why:
/// The record tracks aliases by path.
/// In the exposure directory a command needs a declared bin.
/// Only a launcher can also be protected by a tool ID.
/// Read only for a candidate that passed the cheaper checks on the original plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theLockKeepsLink(ctx: Context, path: string, name?: string): boolean
/// ```
pub(in super::super) fn the_lock_keeps_link(
    ctx: &Context,
    path: &Path,
    launcher: Option<&str>,
) -> Result<bool, String> {
    // One read gives both decisions the same view of a lock another install can replace.
    let lock: Lock = the_lock_on_disk(ctx)?;
    // An alias can move into the exposure directory between the two installs.
    // Test the command at this path independently of the launcher it reaches.
    if path.parent() == Some(ctx.scope.exposure_dir.as_path())
        && let Some(bin) = path.file_name().and_then(std::ffi::OsStr::to_str)
        && lock.tools.iter().any(|tool| {
            return !ctx.scope.system_tools.contains_key(&tool.declaration.id)
                && tool
                    .declaration
                    .bins
                    .iter()
                    .any(|declared| return declared == bin);
        })
    {
        return Ok(true);
    }
    if let Some(name) = launcher
        && names_the_rows_declare(&lock.tools).contains(name)
    {
        return Ok(true);
    }
    return Ok(the_paths_it_links(ctx, &lock.tools).contains(path));
}

/// What:
/// Every name the lock on disk declares at this instant,
/// or the sentence saying why it could not be read.
/// Why:
/// The scan of the launcher folder asks this once,
/// and each removal asks `nothing_declares` again just before it acts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theNamesItDeclares(ctx: Context): Set<string>  // throws
/// ```
pub(super) fn the_names_it_declares(ctx: &Context) -> Result<BTreeSet<String>, String> {
    let lock: Lock = the_lock_on_disk(ctx)?;
    return Ok(names_the_rows_declare(&lock.tools));
}

/// What:
/// Whether the lock on disk right now declares neither the tool `id` nor the name `name`.
/// Why:
/// This is the question a removal asks at the instant it acts,
/// and a lock that cannot be read is a failure rather than a yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nothingDeclares(ctx: Context, id: string, name: string): boolean  // throws
/// ```
pub(super) fn nothing_declares(
    ctx: &Context,
    id: &str,
    name: &str,
) -> Result<bool, String> {
    let declared: BTreeSet<String> = the_names_it_declares(ctx)?;
    return Ok(!declared.contains(id) && !declared.contains(name));
}
