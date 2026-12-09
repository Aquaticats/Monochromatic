//! What:
//!  One workspace whose build state the service fills or cleans,
//!  and the one text a record carries its entries in:
//!  writing the entries as that text,
//!  and reading them back from it.
//! Why:
//!  The repair decides what each workspace needs from `cargo metadata`,
//!  and the queue stores one text field per record for what it needs,
//!  so the entries travel as one JSON array rather than as a struct the queue would have to know.
//!  The producer and its controls both write and read exactly this,
//!  so a control compares a record without reaching a service,
//!  and a payload a later release or a person wrote is refused rather than guessed at.
//!  Both files it needs are the standard library's and `serde_json`,
//!  which is why the repair's own vocabulary stands in the library the split gives the repair
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PrewarmEntry = { root: string; from?: string; to: string; members: string[]; stagedIn?: string };
//! const encode = (entries: PrewarmEntry[]) => string;
//! const decode = (payload: string) => PrewarmEntry[];
//! ```

/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` the owned one that outlives the frame it was built in.
/// Why:
///  An entry keeps its three paths after the metadata read that found them,
///  so they are owned here, and a function that only reads one borrows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path, PathBuf } from './paths';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One workspace whose build state the service fills or cleans:
/// the workspace to ask Cargo about,
/// where the builds worth keeping come from,
/// the new worktree's build directory,
/// the members whose own artifacts must not be carried,
/// and whether the add already moved the worktree's own copied state into the filling's staging name.
/// Why:
///   The facts are what the add already read from `cargo metadata`,
/// so the service runs no metadata read of its own,
/// and the record says exactly what the add would have done.
/// An entry the add staged itself carries no source directory:
/// the state to clean is the worktree's own copy,
/// moved aside in one rename before the add answered so that no build could trust it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrewarmEntry = { root: string; from?: string; to: string; members: string[]; stagedIn?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrewarmEntry {
    /// The workspace root in the new worktree,
    /// where the clean runs.
    pub root: PathBuf,
    /// The source workspace's build directory,
    /// which holds the dependency builds worth keeping;
    /// nothing for an entry the add staged itself.
    pub from: Option<PathBuf>,
    /// The new worktree's build directory,
    /// which does not exist yet.
    pub to: PathBuf,
    /// The package names the clean removes from the copy.
    pub members: Vec<String>,
    /// Where the add moved the worktree's own copied build state before it answered,
    /// or nothing when the filling clones one from `from` instead.
    ///
    /// The path lies beside the build directory it takes,
    /// inside the worktree:
    /// btrfs refuses to rename a directory out of a worktree that is a subvolume (`EXDEV`),
    /// and the repository's `info/exclude` names the staging patterns so the person's `git status`
    /// and `git add -A` never see them.
    pub staged_in: Option<PathBuf>,
}

/// What:
///  One text field of a prewarm record's payload,
/// or nothing when it is missing or is not text.
/// Why:
///   A record written by another release,
/// or damaged,
/// must be refused rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textField = (value, name) => typeof value?.[name] === 'string' ? value[name] : undefined;
/// ```
fn text_field(
    entry: &serde_json::Value,
    name: &str,
) -> Option<PathBuf> {
    return entry
        .get(name)
        .and_then(serde_json::Value::as_str)
        .map(PathBuf::from);
}

/// What:
///  The entries a prewarm record carries.
/// Why:
///   A payload that is not the JSON array `encode` writes is refused,
/// and so is an entry missing a field or carrying no member:
/// there would be nothing to clean,
/// and cleaning nothing would leave the source's own artifacts in the copy.
///
/// # Errors
///
/// Text that is not the array,
/// and an entry whose fields do not say where and what to clean.
pub fn decode(payload: &str) -> Result<Vec<PrewarmEntry>, String> {
    let parsed: serde_json::Value = match serde_json::from_str(payload) {
        Ok(value) => value,
        Err(error) => return Err(format!("the prewarm payload is not JSON ({error})")),
    };
    let Some(list) = parsed.as_array() else {
        return Err(String::from(
            "the prewarm payload is not a list of workspaces",
        ));
    };
    let mut entries: Vec<PrewarmEntry> = Vec::with_capacity(list.len());
    for value in list {
        let (Some(root), Some(to)) = (text_field(value, "root"), text_field(value, "to")) else {
            return Err(String::from(
                "a prewarm entry names no workspace or no destination",
            ));
        };
        let staged_in: Option<PathBuf> = text_field(value, "stagedIn");
        let from: Option<PathBuf> = text_field(value, "from");
        // An entry says where the builds come from, or where the add staged the worktree's own state, and never both:
        // the two are clean-ups of different directories, and a payload that claims both cannot be acted on.
        match (staged_in.is_some(), from.is_some()) {
            (false, false) => {
                return Err(String::from(
                    "a prewarm entry names no source directory to clone",
                ));
            }
            (true, true) => {
                return Err(String::from(
                    "a prewarm entry both stages the worktree's own state and names a source directory",
                ));
            }
            _ => {}
        }
        let Some(members) = value.get("members").and_then(serde_json::Value::as_array) else {
            return Err(String::from("a prewarm entry names no members"));
        };
        let names: Vec<String> = members
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(String::from)
            .collect();
        if names.len() != members.len() || names.is_empty() {
            return Err(String::from("a prewarm entry names no members"));
        }
        entries.push(PrewarmEntry {
            root,
            from,
            to,
            members: names,
            staged_in,
        });
    }
    if entries.is_empty() {
        return Err(String::from("the prewarm payload names no workspaces"));
    }
    return Ok(entries);
}

/// What:
///  The entries as the one text a record can carry.
/// Why:
///   The queue's record holds one text field,
/// so the entries travel as one JSON array,
/// and every path is refused rather than written lossily.
///
/// # Errors
///
/// A path that is not UTF-8,
/// which no record could name back.
pub fn encode(entries: &[PrewarmEntry]) -> Result<String, String> {
    let mut written: Vec<serde_json::Value> = Vec::with_capacity(entries.len());
    for entry in entries {
        let (Some(root), Some(to)) = (entry.root.to_str(), entry.to.to_str()) else {
            return Err(String::from(
                "a path of the prewarm is not valid UTF-8, so no record can name it",
            ));
        };
        let from: Option<&str> = match entry.from.as_ref() {
            None => None,
            Some(path) => match path.to_str() {
                Some(text) => Some(text),
                None => {
                    return Err(String::from(
                        "a path of the prewarm is not valid UTF-8, so no record can name it",
                    ));
                }
            },
        };
        let mut fields: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
        for (name, value) in [("root", root), ("to", to)] {
            fields.insert(String::from(name), serde_json::Value::from(value));
        }
        if let Some(text) = from {
            fields.insert(String::from("from"), serde_json::Value::from(text));
        }
        fields.insert(
            String::from("members"),
            serde_json::Value::from(entry.members.clone()),
        );
        if let Some(staging) = entry.staged_in.as_ref() {
            let Some(text) = staging.to_str() else {
                return Err(String::from(
                    "a path of the prewarm is not valid UTF-8, so no record can name it",
                ));
            };
            fields.insert(String::from("stagedIn"), serde_json::Value::from(text));
        }
        written.push(serde_json::Value::Object(fields));
    }
    return Ok(serde_json::Value::Array(written).to_string());
}

/// The entry's controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_prewarm_entry_tests.rs"]
mod tests;
