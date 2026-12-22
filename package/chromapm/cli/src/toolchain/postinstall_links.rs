//! What:
//! The record of the postinstall links `install` made,
//! and the retirement of a recorded link once the lock no longer declares it.
//! Why:
//! A link dropped from the plan (or renamed,
//! or moved to another directory) used to stay where it was,
//! and a stale `cargo` link in a directory early on `PATH` kept running a tool the plan had stopped linking.
//! The lock only says what is declared now,
//! so the record is the only memory of what an earlier run made.
//! A link is removed only when it is still the symlink the record names;
//! anything else at that path belongs to a person and stays.
//! A new worktree starts as a snapshot of the checkout it was made from,
//! `.cache` included,
//! so its record can name the links of that other checkout;
//! a repository scope retires only links inside its own checkout,
//! and drops every other recorded path from its record without touching what is there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // postinstall-links.ts
//! export function syncPostinstallLinks(ctx: Context, tools: LockedTool[]): LinkNotices  // throws
//! ```

/// Imports `BTreeMap` from `std::collections`.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Map` and `Value` from `serde_json`.
use serde_json::{
    Map,
    Value,
};

/// Imports the record's read,
/// bounded so a growing file can never hold this command.
use super::a_record_read_with_a_bound::the_text;
/// Imports the lock a read-merge-write of the record takes,
/// so two runs that each add a link never lose one addition.
use super::an_exclusive_lock::{
    AnExclusiveLock,
    take_the_record_of_postinstall_links,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::exposure`.
use super::exposure::{
    MadeLink,
    make_postinstall_links,
};
/// Use the same alias paths as the launcher sweep when reading either lock.
use super::links_and_launchers::the_lock_as_it_stands_on_disk::{
    the_lock_keeps_link,
    the_paths_it_links,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports `write_atomically` from `super::publish`.
use super::publish::write_atomically;
/// Imports `ScopeKind` from `super::scope`.
use super::scope::ScopeKind;
/// The one instant of the record's read-merge-write a control can hold,
/// which a shipped build answers with nothing.
pub(crate) mod a_control_holds_the_record_between_its_read_and_its_write;

/// Imports the instant a control holds,
/// which a shipped build answers with nothing.
use self::a_control_holds_the_record_between_its_read_and_its_write::reached_the_instant_after_the_record_was_read;
/// Imports the name this run's own work goes by in another run's refusal.
use super::an_exclusive_lock::THE_WORK_OF_THE_POSTINSTALL_LINKS as THE_WORK;
/// Imports the rule a path inside a printed sentence obeys,
/// so a link's path cannot add a line to the report its warning and its retirement line stand in.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The file name of the record,
/// inside the scope's launcher directory.
const RECORD_FILE_NAME: &str = ".postinstall-links.json";

/// What:
/// The most bytes of the postinstall record this tool reads.
/// Why:
/// The record is one short line per link,
/// and this machine's record of four links is 561 bytes (measured 2026-12-10);
/// the bound is far above any plan of a few hundred links,
/// and a record larger than it is not read at all rather than read without end.
const THE_RECORD_BYTES: u64 = 64 * 1024;

/// The JSON key holding the links,
/// as an object of link path to link target.
const LINKS_KEY: &str = "links";

/// What a pass of the cleanup did:
/// one line per link retired,
/// and one warning per recorded path left alone.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinkNotices {
    /// One sentence per link removed.
    pub retired: Vec<String>,
    /// One sentence per recorded path that holds something this tool did not make,
    /// and per postinstall link whose source program was not found.
    pub warnings: Vec<String>,
}

/// The record file of a scope.
pub(crate) fn record_file(ctx: &Context) -> PathBuf {
    return ctx.scope.launcher_dir.join(RECORD_FILE_NAME);
}

/// What:
/// The record as it was read:
/// the links it names,
/// whether every entry of it could be validated,
/// and the sentence saying why it could not be read at all.
/// Why:
/// A caller that only retires links can leave an entry it cannot validate out of its map,
/// while a caller that retires a launcher must know whether the record it read is the whole record:
/// an entry nobody could read may name the link that still reaches that launcher,
/// and a launcher retired past such a link leaves it dangling.
#[derive(Debug, Default)]
pub(crate) struct TheRecord {
    /// The recorded links,
    /// path to target.
    pub(crate) links: BTreeMap<PathBuf, PathBuf>,
    /// Whether every entry of the record named a path and a target this tool could read.
    pub(crate) complete: bool,
    /// How the record could not be read at all,
    /// in which case nothing is retired on the strength of it.
    pub(crate) unreadable: Option<String>,
}

/// What:
/// The recorded links (path to target),
/// whether every entry could be validated,
/// and a warning when the record exists but cannot be read,
/// in which case nothing is retired this run.
/// Why:
/// The record is read with a bound,
/// because it stands in a folder a person and another program can write,
/// and a read that followed a growing file would never end.
pub(crate) fn read_record(file: &Path) -> TheRecord {
    let text: String = match the_text(file, THE_RECORD_BYTES) {
        Ok(Some(text)) => text,
        Ok(None) => {
            return TheRecord {
                links: BTreeMap::new(),
                complete: true,
                unreadable: None,
            };
        }
        Err(why) => {
            return TheRecord {
                links: BTreeMap::new(),
                complete: false,
                unreadable: Some(format!(
                    "cannot read {}, so no stale postinstall link is retired: {why}",
                    shown_in_a_sentence(file)
                )),
            };
        }
    };
    let mut links: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();
    let mut complete: bool = true;
    let parsed: Option<Value> = serde_json::from_str(&text).ok();
    let links_value: Option<&Value> = match &parsed {
        Some(value) => value.get(LINKS_KEY),
        None => None,
    };
    let Some(entries) = links_value.and_then(Value::as_object) else {
        return TheRecord {
            links,
            complete: false,
            unreadable: Some(format!(
                "{} is not a record of postinstall links, so no stale postinstall link is retired",
                shown_in_a_sentence(file)
            )),
        };
    };
    for (path, target) in entries {
        match target.as_str() {
            Some(target_text) => {
                links.insert(PathBuf::from(path), PathBuf::from(target_text));
            }
            None => complete = false,
        }
    }
    return TheRecord {
        links,
        complete,
        unreadable: None,
    };
}

/// The record as JSON text.
fn render_record(links: &BTreeMap<PathBuf, PathBuf>) -> Result<String, ToolchainError> {
    let mut entries: Map<String, Value> = Map::new();
    for (path, target) in links {
        entries.insert(
            path.to_string_lossy().to_string(),
            Value::String(target.to_string_lossy().to_string()),
        );
    }
    let mut root: Map<String, Value> = Map::new();
    root.insert(LINKS_KEY.to_string(), Value::Object(entries));
    return match serde_json::to_string_pretty(&Value::Object(root)) {
        Ok(text) => Ok(format!("{text}\n")),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot render the record of postinstall links: {error}"
        ))),
    };
}

/// The path with symbolic links resolved when it exists,
/// otherwise as given.
pub(crate) fn resolved(path: &Path) -> PathBuf {
    return match fs::canonicalize(path) {
        Ok(found) => found,
        Err(_) => path.to_path_buf(),
    };
}

/// The path of a link with its directory resolved and the link itself left as a link
/// (resolving the link would name its target).
pub(crate) fn resolved_beside(link: &Path) -> PathBuf {
    return match (link.parent(), link.file_name()) {
        (Some(directory), Some(name)) => resolved(directory).join(name),
        _ => link.to_path_buf(),
    };
}

/// What:
/// Whether the scope made the link at `path` and may retire it:
/// a repository scope owns the links inside its own checkout and none inside a checkout nested in it;
/// the global scope owns its recorded paths wherever they are,
/// because its record is never copied from another place.
/// Why:
/// The record stores absolute paths,
/// and a worktree made as a snapshot of another checkout starts with that checkout's record.
/// Such a path was never made by this scope,
/// so its link is not this scope's to remove,
/// whatever it points at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOwnLink(ctx: Context, path: string): boolean
/// ```
pub(crate) fn is_own_link(
    ctx: &Context,
    path: &Path,
) -> bool {
    if ctx.scope.kind == ScopeKind::Global {
        return true;
    }
    let root: PathBuf = resolved(&ctx.scope.root);
    let place: PathBuf = resolved_beside(path);
    if !place.starts_with(&root) {
        return false;
    }
    for directory in place.ancestors().skip(1) {
        if directory == root {
            return true;
        }
        // A `.git` entry (a directory, or the file a linked worktree has) marks another checkout between the root and the link.
        if fs::symlink_metadata(directory.join(".git")).is_ok() {
            return false;
        }
    }
    return false;
}

/// What a recorded path holds now.
enum Held {
    /// Nothing.
    Nothing,
    /// The symlink the record names.
    OwnLink,
    /// Something else,
    /// described for the warning.
    Foreign(
        /// What stands at the path in place of the link.
        String,
    ),
}

/// What is at `path`,
/// judged against the target the record names.
fn inspect(
    path: &Path,
    recorded_target: &Path,
) -> Held {
    let metadata: fs::Metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Held::Nothing,
        Err(error) => return Held::Foreign(format!("it cannot be inspected: {error}")),
    };
    if !metadata.file_type().is_symlink() {
        return Held::Foreign("it is not a symlink".to_string());
    }
    return match fs::read_link(path) {
        Ok(target) if target == recorded_target => Held::OwnLink,
        Ok(target) => Held::Foreign(format!("it points at {}", shown_in_a_sentence(&target))),
        Err(error) => Held::Foreign(format!("its target cannot be read: {error}")),
    };
}

/// What:
/// Retires every recorded link the lock no longer declares,
/// keeps every recorded link whose path the lock still declares,
/// then writes the record of the links that remain.
/// Why:
/// A recorded link that is still the symlink the record names is removed;
/// a path that now holds a file of a person's,
/// or a link to somewhere else,
/// is left untouched and named in a warning,
/// and leaves the record so the warning appears once.
/// A recorded path outside this scope's own checkout is neither inspected nor removed,
/// and leaves the record:
/// the record was copied from the checkout that made it.
/// A recorded path the lock still declares keeps its recorded target when a different link fails,
/// because the lock still asks for that path and this run may not have made it again.
/// The read,
/// the merge and the write are one section under the record's own lock,
/// so two runs that each add a link cannot lose one addition.
fn reconcile(
    ctx: &Context,
    made: &[MadeLink],
) -> Result<LinkNotices, ToolchainError> {
    let file: PathBuf = record_file(ctx);
    let held: AnExclusiveLock = take_the_record_of_postinstall_links(&file, THE_WORK)?;
    let read: TheRecord = read_record(&file);
    let mut notices: LinkNotices = LinkNotices::default();
    if let Some(warning) = read.unreadable {
        notices.warnings.push(warning);
        drop(held);
        return Ok(notices);
    }
    let recorded: BTreeMap<PathBuf, PathBuf> = read.links;
    // What: the instant a control holds, between the read of the record and the merge into it.
    // Why: a second run's read slips in here when the record's lock is not held across both,
    //  and its addition is then dropped by whichever write comes second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reachedTheInstantAfterTheRecordWasRead();
    // ```
    reached_the_instant_after_the_record_was_read();
    let declared: BTreeSet<PathBuf> = the_paths_it_links(ctx, ctx.tools);
    let mut kept: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();
    for (path, target) in &recorded {
        if declared.contains(path) {
            kept.insert(path.clone(), target.clone());
            continue;
        }
        if !is_own_link(ctx, path) {
            continue;
        }
        match inspect(path, target) {
            Held::Nothing => {}
            Held::OwnLink => {
                // The launcher may still serve a different alias. Only this path
                // decides whether the recorded link itself remains in the plan.
                match the_lock_keeps_link(ctx, path, None) {
                    Ok(false) => match fs::remove_file(path) {
                        Ok(()) => {
                            notices.retired.push(format!(
                                "retired the postinstall link {} (it pointed at {}) because the lock no longer declares it",
                                shown_in_a_sentence(path),
                                shown_in_a_sentence(target)
                            ));
                            continue;
                        }
                        Err(error) => notices.warnings.push(format!(
                            "cannot remove the stale postinstall link {}: {error}",
                            shown_in_a_sentence(path)
                        )),
                    },
                    Ok(true) => {}
                    Err(why) => notices.warnings.push(why),
                }
                kept.insert(path.clone(), target.clone());
            }
            Held::Foreign(why) => notices.warnings.push(format!(
                "left {} alone: the lock no longer declares a postinstall link there, but {why}, so chromapm did not make what is there now; \
                 remove it yourself if it is stale",
                shown_in_a_sentence(path)
            )),
        }
    }
    for link in made {
        kept.insert(link.path.clone(), link.target.clone());
    }
    if kept == recorded {
        drop(held);
        return Ok(notices);
    }
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    write_atomically(&file, &render_record(&kept)?)?;
    drop(held);
    return Ok(notices);
}

/// What:
/// Makes every independent postinstall link of `tools`,
/// retires the recorded links the lock no longer declares,
/// records what was made,
/// and returns the first link failure after reconciling the record.
/// Why:
/// This is the one place `install` handles postinstall links,
/// so a link made by an earlier run and dropped from the lock since is removed by the next run.
/// A partial run (`tools` is a subset) keeps the recorded links of the others.
/// One failed link does not skip the record merge,
/// so links made after it are recorded and recorded targets still declared stay protected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function syncPostinstallLinks(ctx: Context, tools: LockedTool[]): LinkNotices  // throws
/// ```
pub fn sync_postinstall_links(
    ctx: &Context,
    tools: &[&LockedTool],
) -> Result<LinkNotices, ToolchainError> {
    let outcome = make_postinstall_links(ctx, tools);
    // What: reconciles the record under its own lock even when one link failed.
    // Why: the links made before and after the failure still exist,
    //  a recorded target the lock still declares must stay,
    //  and the stale links no longer declared must still be retired independently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reconciled = reconcile(ctx, outcome.made);
    // if (outcome.error !== undefined) throw outcome.error;
    // ```
    let reconciled: Result<LinkNotices, ToolchainError> = reconcile(ctx, &outcome.made);
    // What: keeps the link failure first, before any reconcile error.
    // Why: the first link that failed is the cause a person acts on,
    //  and reconcile ran anyway so the shared record is not left unreconciled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.error !== undefined) return Err(outcome.error);
    // ```
    if let Some(error) = outcome.error {
        return Err(error);
    }
    let mut notices: LinkNotices = reconciled?;
    notices.warnings.extend(outcome.warnings);
    return Ok(notices);
}
