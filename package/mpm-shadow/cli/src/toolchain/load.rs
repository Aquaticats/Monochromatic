//! What:
//! Reading a scope's plan and lock together,
//! once,
//! so the revisions recorded for the later publish describe
//!           exactly the bytes that were parsed;
//! plus the stricter read `install` and `list` use,
//! which refuses when the
//!           plan and lock disagree.
//! Why:
//! Parsing a second read of a file would let a concurrent write slip between the revision and the contents.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // load.ts
//! export function load(scope: Scope): Loaded
//! export function loadAgreeing(scope: Scope): { plan: Plan; lock: Lock }  // throws when they disagree
//! ```

/// Imports `Path` from `std::path`,
/// the path a missing lock is named by.
use std::path::Path;

/// Imports what this module uses from `super::agree`.
use super::agree::{
    compare,
    refusal,
};
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::lock`.
use super::lock::{
    Lock,
    ParsedLock,
    parse_lock,
};
/// Imports what this module uses from `super::plan`.
use super::plan::{
    Plan,
    parse_plan,
};
/// Imports what this module uses from `super::publish`.
use super::publish::{
    Revisions,
    read_optional,
    revision_of,
};
/// Imports `Scope` from `super::scope`.
use super::scope::{
    Scope,
    ScopeKind,
};
/// Imports the check that every declared bin name fits the exposure folder's file system.
use super::the_bin_names_the_exposure_folder_can_hold::refuse_bin_names_the_exposure_folder_cannot_hold;
/// Imports the builder of the command a remedy prints.
use super::the_command_a_remedy_prints::the_command;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The parsed plan,
/// the parsed lock when the file exists,
/// the lock's exact text,
/// and the revisions of both
///           files as read.
/// Why:
/// One struct carries everything a mutating command needs to later call `publish_lock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Loaded = { plan: Plan; planText: string; lock?: ParsedLock; lockText?: string; revisions: Revisions };
/// ```
#[derive(Clone, Debug)]
pub struct Loaded {
    /// The decoded plan.
    pub plan: Plan,
    /// What:
    /// The plan file's text as read.
    /// Why:
    /// `update <tool id>@<version>` writes one entry's request and keeps every other byte,
    /// so it splices that text rather than rendering the plan again,
    /// and the publish that follows compares against the bytes this field holds.
    pub plan_text: String,
    /// The decoded lock,
    /// or `None` when the file does not exist.
    pub lock: Option<ParsedLock>,
    /// The lock file's text as read,
    /// for "already current" comparisons.
    pub lock_text: Option<String>,
    /// The revisions of the plan and lock bytes that were parsed.
    pub revisions: Revisions,
}

/// Reads and decodes the plan (which must exist) and the lock (which may not).
pub fn load(scope: &Scope) -> Result<Loaded, ToolchainError> {
    let plan_bytes: Option<Vec<u8>> = read_optional(&scope.plan_file)?;
    let Some(plan_content) = &plan_bytes else {
        if scope.root.join("toolchain.plan.jsonc").is_file() {
            return Err(ToolchainError::config(String::from(
                "this folder has the earlier toolchain.plan.jsonc and may have toolchain.lock.json. Migrate them to chromapm.plan.jsonc and chromapm.lock.json together before installing. See the upgrade instructions in the chromapm README",
            )));
        }
        return Err(ToolchainError::config(format!(
            "the toolchain plan {} does not exist",
            shown_in_a_sentence(&scope.plan_file)
        )));
    };
    let plan_text: String = match String::from_utf8(plan_content.clone()) {
        Ok(text) => text,
        Err(error) => {
            return Err(ToolchainError::config(format!(
                "{} is not valid UTF-8: {error}",
                shown_in_a_sentence(&scope.plan_file)
            )));
        }
    };
    let plan: Plan = parse_plan(
        scope.kind,
        &plan_text,
        &scope.plan_file.display().to_string(),
    )?;
    // What:
    // the refusal of a bin name the exposure folder's file system cannot hold a link's temporary name for.
    // Why:
    // The name is refused where the plan is read,
    // before an install downloads anything,
    // and the failure names the row and the bin rather than the temporary link the write would have failed on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseBinNamesTheExposureFolderCannotHold(plan, scope);
    // ```
    refuse_bin_names_the_exposure_folder_cannot_hold(&plan, scope)?;
    let lock_bytes: Option<Vec<u8>> = read_optional(&scope.lock_file)?;
    let mut lock: Option<ParsedLock> = None;
    let mut lock_text: Option<String> = None;
    if let Some(content) = &lock_bytes {
        let text: String = match String::from_utf8(content.clone()) {
            Ok(text) => text,
            Err(error) => {
                return Err(ToolchainError::config(format!(
                    "{} is not valid UTF-8: {error}",
                    shown_in_a_sentence(&scope.lock_file)
                )));
            }
        };
        lock = Some(parse_lock(
            scope.kind,
            &text,
            &scope.lock_file.display().to_string(),
        )?);
        lock_text = Some(text);
    }
    let revisions: Revisions = Revisions {
        plan: revision_of(&plan_bytes),
        lock: revision_of(&lock_bytes),
    };
    return Ok(Loaded {
        plan,
        plan_text,
        lock,
        lock_text,
        revisions,
    });
}

/// What:
/// The refusal a command prints for a scope whose lock is not there at all,
/// naming the file and the command that writes one,
/// in the scope of the run that found no lock.
/// Why:
/// `install`,
/// `list`,
/// `prune` and `store prune` read their own lock before they decide anything,
/// so a scope with no lock is refused rather than read as a lock that names nothing;
/// `store prune` deletes version directories and has to refuse the same state with the same words,
/// because a scope whose lock is missing says nothing about the versions it wants
/// (F5 of the second-pass read of `0.2.7-alpha.29`).
/// The sentence is built once here so every one of them says it the same way,
/// and a machine-wide run's sentence carries `-g`:
/// `chromapm update` run outside a checkout exits 2 with
/// `no chromapm.plan.jsonc in <dir> or any parent directory`,
/// as issue 6402 measured on 2026-11-11.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMissingLockRefusal = (scope: 'repo' | 'global', lock: string): Error =>
///   new DriftError(`${lock} does not exist; run \`${theCommand(scope, 'update', '')}\` to resolve the plan's tools and write it`)
/// ```
pub fn the_missing_lock_refusal(
    scope: ScopeKind,
    lock: &Path,
) -> ToolchainError {
    return ToolchainError::drift(format!(
        "{} does not exist; run `{}` to resolve the plan's tools and write it",
        shown_in_a_sentence(lock),
        the_command(scope, "update", "")
    ));
}

/// What:
/// The plan and the lock for a command that acts on installed tools (`install`,
/// `list`):
/// both must exist,
/// the
///           digest must match,
/// and they must agree on every field.
/// Why:
/// Installing from a lock that does not describe the plan would install the wrong tools,
/// so the command
///           refuses and names `chromapm install --lockfile-only --offline` or `chromapm update`,
/// in the scope of the run that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function loadAgreeing(scope: Scope): { plan: Plan; lock: Lock }
/// ```
pub fn load_agreeing(scope: &Scope) -> Result<(Plan, Lock), ToolchainError> {
    let loaded: Loaded = load(scope)?;
    let Some(parsed) = loaded.lock else {
        return Err(the_missing_lock_refusal(scope.kind, &scope.lock_file));
    };
    let verdict = compare(&loaded.plan, &parsed);
    if !verdict.is_empty() {
        return Err(refusal(scope.kind, &verdict));
    }
    return Ok((loaded.plan, parsed.lock));
}
