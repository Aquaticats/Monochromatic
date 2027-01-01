//! What:
//!  The record one worktree's relink is queued as:
//! the reference it carries,
//! the tools a record may ask for,
//! the three answers a search path can be recorded with,
//! which of the two worktree proofs the service must use,
//! the entry itself,
//! and the one text the queue stores it in.
//! Why:
//!   The queue's record holds one text field,
//! so the entry travels as one JSON object,
//! and a path or a search path that no record could name back is refused rather than written lossily.
//! The producer and its controls read this text,
//! so it lives where both can name it and where nothing else of the hand-over is needed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const RELINK_REFERENCE = 'refs/monochromatic/relink';
//! type RelinkTool = 'pnpm' | 'toolchain';
//! type SearchPathOfTheAdd = { kind: 'not-recorded' } | { kind: 'unset' } | { kind: 'set'; path: string };
//! type RelinkProof = 'linked-worktree' | { kind: 'main-checkout'; checkout: ObjectId; repository: ObjectId };
//! type RelinkEntry = { root: string; searchPath: SearchPathOfTheAdd; tools: RelinkTool[]; proof: RelinkProof };
//! const encode = (entry: RelinkEntry) => string;
//! const decode = (payload: string) => RelinkEntry;
//! ```

/// Import the owned,
/// platform-native string a recorded search path is.
use std::ffi::OsString;
/// Import the device,
/// inode and birth time of one filesystem object.
/// What:
///     `ObjectId` is the identity of a directory or file a stat call reports,
///     encoded as one text the record can carry.
/// Why:
///     The main checkout's record outlives the merge that wrote it,
///     so it must name the exact checkout directory and repository directory it proved,
///     and a replacement directory at the same path has another identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectId } from './fs_beneath_identity';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
/// Import the owned filesystem path a record names.
use std::path::PathBuf;
/// The reference a relink record carries.
/// It names no branch:
/// the record is about working state,
/// and a Git reference is only what the queue's record format asks every kind for.
pub const RELINK_REFERENCE: &str = "refs/monochromatic/relink";

/// What:
///  `RelinkTool` is one tool whose copied state is relinked,
///  which the library the split gives the repair owns and this record carries by name.
/// Why:
///  The record asks for the tools the worktree needs,
///  and which tools those are,
///  and how each is run here,
///  is the repair's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RelinkTool } from './package_repair_relink_here';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;

/// What:
///  The search path a record carries.
/// Why:
///   The record must say which programs the add resolved,
/// and "the add held no search path" is not "this record is too old to carry one".
/// With no path,
/// the add selects the worktree's own `.cache/chromapm-bin` link to the toolchain program (`chromapm`),
/// while a record that names none makes the service search its own path and start another program;
/// so the three answers travel as three,
/// not as the two an optional field could carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SearchPathOfTheAdd = { kind: 'not-recorded' } | { kind: 'unset' } | { kind: 'set'; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SearchPathOfTheAdd {
    /// A record written before this release carried the add's environment:
    /// the service searches its own path.
    NotRecorded,
    /// The add's environment held no search path,
    /// so the service's own must not stand in for one.
    Unset,
    /// The directories the add resolved each tool's program on.
    Set(OsString),
}

/// What:
///  Which proof of a worktree the service asks before it runs a relink record's tools.
/// Why:
///   A linked worktree is proved by its `.git` pointer file and its registration,
/// while the main checkout has a `.git` folder and no registration;
/// the record carries the choice so the service checks the shape the producer saw,
/// and a record written by the installed release carries no choice and is proved as a linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelinkProof = 'linked-worktree' | { kind: 'main-checkout'; checkout: ObjectId; repository: ObjectId };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelinkProof {
    /// A linked worktree,
    /// proved by its `.git` pointer and its registration under the common directory.
    LinkedWorktree,
    /// The repository's main checkout,
    /// proved by the identities of the checkout and its repository directory.
    MainCheckout {
        /// The identity the main checkout directory had when the merge queued the record.
        checkout: ObjectId,
        /// The identity the repository's Git directory had when the merge queued the record.
        repository: ObjectId,
    },
}

/// What:
///  The work one relink record asks for:
/// the new worktree,
/// the search path the add resolved its programs on,
/// the tools whose state needs relinking there,
/// and which worktree proof decides the service may act there.
/// Why:
///   The first two facts are what the add already read from the worktree and the person's environment,
/// so the service repeats no decision the add made,
/// and the record says exactly what the add would have run.
/// The search path travels because the service is a resident process of another session:
/// its own path may hold no pnpm or another one,
/// and the owner decided the repair starts whatever pnpm is first on the person's path.
/// The proof travels because a record that names the main checkout must not be proved by a linked worktree's pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelinkEntry = { root: string; searchPath: SearchPathOfTheAdd; tools: RelinkTool[]; proof: RelinkProof; sameAllowanceAs?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelinkEntry {
    /// The worktree whose package state is relinked.
    pub root: PathBuf,
    /// The search path the add resolved each tool's program on,
    /// and that the tools' own children inherit.
    pub search_path: SearchPathOfTheAdd,
    /// The tools the service runs there,
    /// in the order the report has always named them.
    pub tools: Vec<RelinkTool>,
    /// Which proof of the worktree the service asks before every tool.
    pub proof: RelinkProof,
    /// The source folder a new worktree may borrow its allowance from;
    /// `Some` marks a record this release's service hands to chromapm in one call,
    /// and `None` one that runs the library's tools for a merge.
    /// The tool list of a record with `Some` names the previous release's two tools,
    /// which its service reads and runs,
    /// and this release's service ignores.
    pub same_allowance_as: Option<PathBuf>,
}

/// What:
///  The name of one tool as the payload carries it.
/// Why:
///   The record's list is one JSON string per tool,
/// and a named function stands where a closure that only forwarded its argument stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameOfTool = (tool) => tool.name();
/// ```
fn name_of_tool(tool: &RelinkTool) -> serde_json::Value {
    return serde_json::Value::from(tool.name());
}

/// What:
///  The entry as the one text a record can carry.
/// Why:
///   The queue's record holds one text field,
/// so the entry travels as one JSON object,
/// and a path or a search path is refused rather than written lossily.
///
/// # Errors
///
/// A path or a search path that is not UTF-8,
/// which no record could name back,
/// and an entry that asks for no tool,
/// which would be a record of nothing.
pub fn encode(entry: &RelinkEntry) -> Result<String, String> {
    if entry.tools.is_empty() {
        return Err(String::from("a relink of no tool is no work"));
    }
    let Some(root) = entry.root.to_str() else {
        return Err(String::from(
            "the path of the relink is not valid UTF-8, so no record can name it",
        ));
    };
    let mut fields: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    fields.insert(String::from("root"), serde_json::Value::from(root));
    if let Some(source) = entry.same_allowance_as.as_ref() {
        let Some(text) = source.to_str() else {
            return Err(String::from(
                "the source folder of the install is not valid UTF-8, so no record can name it",
            ));
        };
        fields.insert(
            String::from("sameAllowanceAs"),
            serde_json::Value::from(text),
        );
    }
    // The three answers are three spellings: no field for a record written before the add's environment travelled,
    // a null for an add that held no search path, and the text for the one it held.
    match entry.search_path {
        SearchPathOfTheAdd::NotRecorded => {}
        SearchPathOfTheAdd::Unset => {
            fields.insert(String::from("searchPath"), serde_json::Value::Null);
        }
        SearchPathOfTheAdd::Set(ref search_path) => {
            let Some(text) = search_path.to_str() else {
                return Err(String::from(
                    "the search path of the relink is not valid UTF-8, so no record can carry it",
                ));
            };
            fields.insert(String::from("searchPath"), serde_json::Value::from(text));
        }
    }
    let names: Vec<serde_json::Value> = entry.tools.iter().map(name_of_tool).collect();
    fields.insert(String::from("tools"), serde_json::Value::Array(names));
    // A linked worktree's proof is the installed release's own shape, so its record omits the proof fields and stays what an installed release wrote; the main checkout's proof carries the two identities the service compares its held directories with.
    match entry.proof {
        RelinkProof::LinkedWorktree => {}
        RelinkProof::MainCheckout {
            checkout,
            repository,
        } => {
            fields.insert(
                String::from("proof"),
                serde_json::Value::from("main-checkout"),
            );
            fields.insert(
                String::from("checkoutIdentity"),
                serde_json::Value::from(checkout.encode()),
            );
            fields.insert(
                String::from("repositoryIdentity"),
                serde_json::Value::from(repository.encode()),
            );
        }
    }
    return Ok(serde_json::Value::Object(fields).to_string());
}

/// What:
///  The entry a relink record carries.
/// Why:
///   A payload that is not the object `encode` writes is refused,
/// and so is a tool name this release does not know or a list of no tool:
/// the service must run exactly the tools the add decided on.
/// A record written before this release carried a search path names none,
/// and the service then searches its own path,
/// so such a record still relinks the worktree it was written for.
/// A record whose search path is null names an add that held none,
/// so the service searches nowhere rather than searching its own.
///
/// # Errors
///
/// Text that is not the object,
/// a root that is not named,
/// a tool that cannot be read,
/// a search path that is neither text nor null,
/// and a proof this release cannot read or whose identities are not readable.
pub fn decode(payload: &str) -> Result<RelinkEntry, String> {
    let parsed: serde_json::Value = match serde_json::from_str(payload) {
        Ok(value) => value,
        Err(error) => return Err(format!("the relink payload is not JSON ({error})")),
    };
    let Some(root) = parsed.get("root").and_then(serde_json::Value::as_str) else {
        return Err(String::from("the relink names no worktree"));
    };
    let Some(names) = parsed.get("tools").and_then(serde_json::Value::as_array) else {
        return Err(String::from("the relink names no tools"));
    };
    let mut tools: Vec<RelinkTool> = Vec::with_capacity(names.len());
    for name in names {
        let Some(named) = name.as_str() else {
            return Err(String::from("a tool of the relink is not text"));
        };
        let Some(tool) = RelinkTool::from_name(named) else {
            return Err(format!("this release knows no tool named {named}"));
        };
        tools.push(tool);
    }
    let same_allowance_as: Option<PathBuf> = match parsed.get("sameAllowanceAs") {
        None => None,
        Some(serde_json::Value::String(text)) => Some(PathBuf::from(text)),
        Some(_) => {
            return Err(String::from("the source folder of the install is not text"));
        }
    };
    if tools.is_empty() {
        return Err(String::from("the relink names no tools"));
    }
    let search_path: SearchPathOfTheAdd = match parsed.get("searchPath") {
        None => SearchPathOfTheAdd::NotRecorded,
        Some(serde_json::Value::Null) => SearchPathOfTheAdd::Unset,
        Some(serde_json::Value::String(text)) => SearchPathOfTheAdd::Set(OsString::from(text)),
        Some(_) => {
            return Err(String::from(
                "the search path of the relink is neither text nor null",
            ));
        }
    };
    // An installed release wrote no proof and wrote only linked worktrees, so a missing field is the linked worktree proof; an unknown name is refused rather than guessed.
    let proof: RelinkProof = match parsed.get("proof") {
        None => RelinkProof::LinkedWorktree,
        Some(serde_json::Value::String(text)) if text == "linked-worktree" => {
            RelinkProof::LinkedWorktree
        }
        Some(serde_json::Value::String(text)) if text == "main-checkout" => {
            let Some(checkout_text) = parsed
                .get("checkoutIdentity")
                .and_then(serde_json::Value::as_str)
            else {
                return Err(String::from(
                    "the main-checkout proof names no checkout identity",
                ));
            };
            let Some(checkout) = ObjectId::decode(checkout_text) else {
                return Err(String::from(
                    "the main-checkout proof's checkout identity cannot be read",
                ));
            };
            let Some(repository_text) = parsed
                .get("repositoryIdentity")
                .and_then(serde_json::Value::as_str)
            else {
                return Err(String::from(
                    "the main-checkout proof names no repository identity",
                ));
            };
            let Some(repository) = ObjectId::decode(repository_text) else {
                return Err(String::from(
                    "the main-checkout proof's repository identity cannot be read",
                ));
            };
            RelinkProof::MainCheckout {
                checkout,
                repository,
            }
        }
        Some(serde_json::Value::String(other)) => {
            return Err(format!(
                "this release knows no worktree proof named {other}"
            ));
        }
        Some(_) => {
            return Err(String::from("the worktree proof of the relink is not text"));
        }
    };
    return Ok(RelinkEntry {
        root: PathBuf::from(root),
        search_path,
        tools,
        proof,
        same_allowance_as,
    });
}
