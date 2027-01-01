//! What:
//! The steps that run before and after cargo:
//! the install step that decides whether the command may run and the catalog warning printed after it.
//! Why:
//! `shim.rs` decides whether to run cargo and starts it;
//! this file keeps the work before the start and after a successful run separate from the preparation and lockfile restores it reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step-before-and-after-cargo.ts
//! export function beforeCargo(args: string[]): Preflight | undefined
//! export function warnAfterCargo(args: string[], sink: Sink): void
//! ```

/// What:
/// `use crate::catalog_warning::warn_about_manifest;` imports the warning printed for a manifest outside the catalog.
/// Why:
/// `warn_after_cargo` hands the nearest manifest to `warn_about_manifest`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warnAboutManifest } from 'crate/catalog_warning';
/// ```
use crate::catalog_warning::warn_about_manifest;
/// What:
/// `use crate::constants::MANIFEST_NAME;` imports the manifest file name.
/// Why:
/// `warn_after_cargo` joins `MANIFEST_NAME` to each ancestor directory it searches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MANIFEST_NAME } from 'crate/constants';
/// ```
use crate::constants::MANIFEST_NAME;
/// What:
/// `use crate::install_step::{StepOutcome, StepRequest, run_install_step};` imports the install step and its request and answer.
/// Why:
/// `before_cargo` builds a `StepRequest`,
/// runs `run_install_step` and hands its `StepOutcome` to `preflight_of`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StepOutcome, StepRequest, runInstallStep } from 'crate/install_step';
/// ```
use crate::install_step::{
    StepOutcome,
    StepRequest,
    run_install_step,
};
/// What:
/// `use crate::lockfile_written_without_a_check;` imports the rule that holds back a lockfile written without a policy check.
/// Why:
/// `before_cargo` returns that rule's answer when the install step's preflight holds nothing back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lockfileWrittenWithoutACheck from 'crate/lockfile_written_without_a_check';
/// ```
use crate::lockfile_written_without_a_check;
/// What:
/// `use crate::shadow_step_preflight::{Preflight, preflight_of};` imports what the shim is told to do and the decision from the install step.
/// Why:
/// `before_cargo` turns the install step's outcome into `preflight_of`'s `Preflight` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Preflight, preflightOf } from 'crate/shadow_step_preflight';
/// ```
use crate::shadow_step_preflight::{
    Preflight,
    preflight_of,
};
/// What:
/// `use crate::shadow_step_preparation::{Prepared, now_millis, prepare, start_dir};` imports the prepared step and its clock and start directory.
/// Why:
/// `before_cargo` runs the install step over `prepare`'s answer and stamps it with `now_millis`;
/// `warn_after_cargo` finds the directory cargo will work in with `start_dir`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Prepared, nowMillis, prepare, startDir } from 'crate/shadow_step_preparation';
/// ```
use crate::shadow_step_preparation::{
    Prepared,
    now_millis,
    prepare,
    start_dir,
};
/// What:
/// `use crate::workspace::find_catalog_root;` imports the repository root lookup.
/// Why:
/// `warn_after_cargo` warns only when the start directory lies inside a catalog repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findCatalogRoot } from 'crate/workspace';
/// ```
use crate::workspace::find_catalog_root;
/// What:
/// `use std::ffi::OsString;` imports `OsString` from the standard library so this file can name it unqualified.
/// Why:
/// `before_cargo` and `warn_after_cargo` read the user's command-line arguments unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OsString } from 'std/ffi';
/// ```
use std::ffi::OsString;
/// What:
/// `use std::io::Write;` imports the `Write` trait that adds `write_all` to a sink.
/// Why:
/// `warn_after_cargo` writes the manifest warning into the sink the caller lent it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Write } from 'std/io';
/// ```
use std::io::Write;
/// What:
/// `use std::path::PathBuf;` imports the owned path type (its sibling `Path` borrows one).
/// Why:
/// `warn_after_cargo` builds the current directory,
/// start directory and manifest path as owned `PathBuf` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std/path';
/// ```
use std::path::PathBuf;

/// What:
/// `pub fn before_cargo(arguments: &[OsString]) -> Option<String>` runs the install step for the command line and returns the
/// message to show when the command must not run.
/// Why:
/// `None` means run cargo.
/// In CI,
/// or when the user's own command carries `--locked` or `--frozen`,
/// a stale lock is a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function beforeCargo(args: string[]): string | undefined
/// ```
pub fn before_cargo(arguments: &[OsString]) -> Option<Preflight> {
    // `match`: picks the arm whose pattern fits the value.
    // Typed binding: `prepared: Prepared`.
    let prepared: Prepared = match prepare(arguments) {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // `Some`: the present or the absent value of an `Option`.
        Ok(Some(found)) => found,
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // `None`: the present or the absent value of an `Option`.
        Ok(None) => return None,
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        // `Some`: the present or the absent value of an `Option`.
        Err(message) => return Some(Preflight::Failed(message)),
    };
    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    // Typed binding: `outcome: StepOutcome`.
    let outcome: StepOutcome = run_install_step(&StepRequest {
        // Borrow `&prepared.start`: lends the value without copying or giving it away.
        start_dir: &prepared.start,
        frozen: prepared.frozen,
        offline: prepared.offline,
        check_offline: prepared.check_offline,
        now: now_millis(),
        // Borrow `&prepared.runner`: lends the value without copying or giving it away.
        runner: &prepared.runner,
        // Borrow `&prepared.registry`: lends the value without copying or giving it away.
        registry: &prepared.registry,
        lock_base: prepared.lock_base.as_deref(),
        trust_base: &prepared.trust_base,
    });
    let preflight: Option<Preflight> = preflight_of(outcome, prepared.offline);
    // What: `let ... else` takes the text out of the `Option`, and returns at once when there is none.
    // Why: with no crate root there is no lockfile to hold back.
    let Some(crate_dir) = &prepared.crate_dir else {
        return preflight;
    };
    // A lockfile that `cargo fetch` or `cargo metadata --offline` wrote unchecked is not built while the check
    // still cannot be made (`lockfile_written_without_a_check.rs`).
    return lockfile_written_without_a_check::settle(
        &prepared.catalog_root,
        crate_dir,
        arguments,
        preflight,
    );
}

/// Writes the catalog warning for the manifest cargo worked on:
/// the one named by `--manifest-path`,
/// else the nearest `Cargo.toml` above the start directory.
pub fn warn_after_cargo(
    arguments: &[OsString],
    sink: &mut dyn Write,
) {
    // `match`: picks the arm whose pattern fits the value.
    // Typed binding: `current: PathBuf`.
    let current: PathBuf = match std::env::current_dir() {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(found) => found,
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        Err(_) => return,
    };
    // Borrow `&current`: lends the value without copying or giving it away.
    // Typed binding: `start: PathBuf`.
    let start: PathBuf = start_dir(arguments, &current);
    // Borrow `&start`: lends the value without copying or giving it away.
    if find_catalog_root(&start).is_none() {
        return;
    }
    for directory in start.ancestors() {
        // Typed binding: `manifest: PathBuf`.
        let manifest: PathBuf = directory.join(MANIFEST_NAME);
        if manifest.is_file() {
            // Borrow `&manifest`: lends the value without copying or giving it away.
            warn_about_manifest(&manifest, sink);
            return;
        }
    }
}
