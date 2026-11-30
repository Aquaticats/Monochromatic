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
/// Imports the builder of the command a remedy prints.
use super::the_command_a_remedy_prints::the_command;
/// Imports the check that every declared bin name fits the exposure folder's file system.
use super::the_bin_names_the_exposure_folder_can_hold::refuse_bin_names_the_exposure_folder_cannot_hold;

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
/// type Loaded = { plan: Plan; lock?: ParsedLock; lockText?: string; revisions: Revisions };
/// ```
#[derive(Clone, Debug)]
pub struct Loaded {
    /// The decoded plan.
    pub plan: Plan,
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
        return Err(ToolchainError::config(format!(
            "the toolchain plan {} does not exist",
            scope.plan_file.display()
        )));
    };
    let plan_text: String = match String::from_utf8(plan_content.clone()) {
        Ok(text) => text,
        Err(error) => {
            return Err(ToolchainError::config(format!(
                "{} is not valid UTF-8: {error}",
                scope.plan_file.display()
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
                    scope.lock_file.display()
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
        lock,
        lock_text,
        revisions,
    });
}

/// What:
/// The refusal of a command that needs the lock when the file does not exist yet,
/// with the command that resolves the plan's tools and writes it,
/// in the scope of the run that found no lock.
/// Why:
/// `install`, `install --lockfile-only` and `verify-archive` all read the same two files,
/// so they refuse with one sentence;
/// a machine-wide run's sentence must carry `-g`,
/// because `mpm-shadow update` run outside a checkout exits 2 with
/// `no toolchain.plan.jsonc in <dir> or any parent directory` (issue 6402, measured 2026-11-11).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function missingLockSentence(scope: 'repo' | 'global', lockFile: string): Error
/// ```
pub fn missing_lock_sentence(
    scope: ScopeKind,
    lock_file: &Path,
) -> ToolchainError {
    return ToolchainError::drift(format!(
        "{} does not exist; run `{}` to resolve the plan's tools and write it",
        lock_file.display(),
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
///           refuses and names `mpm-shadow install --lockfile-only --offline` or `mpm-shadow update`,
/// in the scope of the run that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function loadAgreeing(scope: Scope): { plan: Plan; lock: Lock }
/// ```
pub fn load_agreeing(scope: &Scope) -> Result<(Plan, Lock), ToolchainError> {
    let loaded: Loaded = load(scope)?;
    let Some(parsed) = loaded.lock else {
        return Err(missing_lock_sentence(scope.kind, &scope.lock_file));
    };
    let verdict = compare(&loaded.plan, &parsed);
    if !verdict.is_empty() {
        return Err(refusal(scope.kind, &verdict));
    }
    return Ok((loaded.plan, parsed.lock));
}
