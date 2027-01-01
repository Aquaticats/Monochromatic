//! What:
//! The preparation of a cargo command's shadow step:
//! where cargo will work,
//! the validated catalog and pinned toolchain the steps use,
//! and the trust-base reader a policy check asks for.
//! Why:
//! `shadow_step.rs` decides what runs around a cargo command and keeps the paths callers name;
//! this file finds what those steps need and makes the choices once per run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step-preparation.ts
//! export function startDir(args: string[], cwd: string): string
//! export function prepare(args: string[]): Prepared | undefined
//! export function trustBaseSetup(catalogRoot: string, document: CatalogDocument, inCi: boolean): [string, (() => Reader) | undefined]
//! ```

/// What:
/// `use std::ffi::OsString;` imports `OsString` from the standard library so this file can name it unqualified.
/// Why:
/// `start_dir` reads each command-line argument as the operating system gave it,
/// without requiring UTF-8 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OsString } from 'std/ffi';
/// ```
use std::ffi::OsString;
/// What:
/// `use std::path::{Path, PathBuf};` imports `Path` and `PathBuf` from the standard library so this file can name them unqualified.
/// Why:
/// `start_dir` borrows the working directory as `Path` and answers the place cargo will work as an owned `PathBuf`;
/// `Prepared` keeps the paths it found as owned `PathBuf` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std/path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use std::time::{SystemTime, UNIX_EPOCH};` imports `SystemTime` and `UNIX_EPOCH` from the standard library so this file can name them unqualified.
/// Why:
/// `now_millis` reads the wall clock against the epoch both values name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SystemTime, UNIX_EPOCH } from 'std/time';
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// What:
/// `use monochromatic_dependency_catalog::{CatalogDocument, parse_catalog};` imports the validated catalog and its parser.
/// Why:
/// `Prepared` keeps the parsed `CatalogDocument`,
/// and `prepare` parses `rust-catalog.toml` into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CatalogDocument, parseCatalog } from 'monochromatic-dependency-catalog';
/// ```
use monochromatic_dependency_catalog::{
    CatalogDocument,
    parse_catalog,
};

/// What:
/// `use crate::adapt::millis_of;` imports the time conversion used by `now_millis`.
/// Why:
/// `now_millis` maps the duration since the epoch to milliseconds with the crate's named conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { millisOf } from 'crate/adapt';
/// ```
use crate::adapt::millis_of;
/// What:
/// `use crate::adapt::text_of;` imports the text conversion used by `prepare`.
/// Why:
/// `prepare` reports a catalog parse error as owned text with the crate's named conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textOf } from 'crate/adapt';
/// ```
use crate::adapt::text_of;
/// What:
/// `use crate::cargo_run::RealCargo;` imports the real cargo runner the prepared step carries.
/// Why:
/// `Prepared` keeps the `RealCargo` under the pinned toolchain,
/// and `prepare` builds it from the program and toolchain it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RealCargo } from 'crate/cargo_run';
/// ```
use crate::cargo_run::RealCargo;
/// What:
/// `use crate::constants::{CATALOG_MARKER, LOCKFILE_NAME, WARNING_LEAD};` imports the catalog file name,
/// lockfile name and warning lead.
/// Why:
/// `prepare` reads `CATALOG_MARKER`,
/// names `LOCKFILE_NAME` in its stamp path,
/// and prints the toolchain warning with `WARNING_LEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CATALOG_MARKER, LOCKFILE_NAME, WARNING_LEAD } from 'crate/constants';
/// ```
use crate::constants::{
    CATALOG_MARKER,
    LOCKFILE_NAME,
    WARNING_LEAD,
};
/// What:
/// `use crate::git_base::{explicit_base_from_environment, git_lockfiles_at, resolve_trust_base};` imports the trust-base resolution and base lockfile reader.
/// Why:
/// `trust_base_setup` chooses the base with `resolve_trust_base` and builds the reader with `git_lockfiles_at` when `explicit_base_from_environment` offers an explicit spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { explicitBaseFromEnvironment, gitLockfilesAt, resolveTrustBase } from 'crate/git_base';
/// ```
use crate::git_base::{
    explicit_base_from_environment,
    git_lockfiles_at,
    resolve_trust_base,
};
/// What:
/// `use crate::http::UreqFetcher;` imports the HTTP fetcher crates.io lookups use.
/// Why:
/// `prepare` builds the registry with two `UreqFetcher` values that its own cargo calls and policy lookups use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UreqFetcher } from 'crate/http';
/// ```
use crate::http::UreqFetcher;
/// What:
/// `use crate::install::{LockBaseReader, is_continuous_integration, verification_cached};` imports the lockfile reader and install policy questions.
/// Why:
/// `trust_base_setup` builds a `LockBaseReader`,
/// `prepare` reads whether CI runs with `is_continuous_integration`,
/// and asks `verification_cached` on its fast path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LockBaseReader, isContinuousIntegration, verificationCached } from 'crate/install';
/// ```
use crate::install::{
    LockBaseReader,
    is_continuous_integration,
    verification_cached,
};
/// What:
/// `use crate::options::{asks_offline, asserts_lock, cargo_net_offline, change_dir, install_path, manifest_path};` imports the command-line readings this file uses.
/// Why:
/// `asks_offline` and `cargo_net_offline` choose whether the wrapper's own calls may reach the network,
/// `asserts_lock` chooses the frozen check,
/// and `change_dir`,
/// `manifest_path` and `install_path` choose `start_dir`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asksOffline, assertsLock, cargoNetOffline, changeDir, installPath, manifestPath } from 'crate/options';
/// ```
use crate::options::{
    asks_offline,
    asserts_lock,
    cargo_net_offline,
    change_dir,
    install_path,
    manifest_path,
};
/// What:
/// `use crate::real_binary::find_real_cargo;` imports the search for the real cargo on PATH.
/// Why:
/// `prepare` finds the program the install step starts,
/// skipping this shadow,
/// with `find_real_cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findRealCargo } from 'crate/real_binary';
/// ```
use crate::real_binary::find_real_cargo;
/// What:
/// `use crate::registry::CratesIo;` imports the crates.io lookup client.
/// Why:
/// `Prepared` keeps the `CratesIo` client that `prepare` builds for the install step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CratesIo } from 'crate/registry';
/// ```
use crate::registry::CratesIo;
/// What:
/// `use crate::shadow_step::wrapper_offline;` imports the offline choice for the wrapper's own cargo calls.
/// Why:
/// `prepare` sets the install step's offline flag with `wrapper_offline` from the user's request and whether CI runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperOffline } from 'crate/shadow_step';
/// ```
use crate::shadow_step::wrapper_offline;
/// What:
/// `use crate::stamp::{is_fresh, stamp_file};` imports the freshness stamp path and check.
/// Why:
/// `prepare` decides whether its true fast path may skip the Git ignore guard with `is_fresh` over `stamp_file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isFresh, stampFile } from 'crate/stamp';
/// ```
use crate::stamp::{
    is_fresh,
    stamp_file,
};
/// What:
/// `use crate::toolchain::cargo_toolchain;` imports the pinned toolchain lookup.
/// Why:
/// `prepare` reads the repository's pinned toolchain and its warning with `cargo_toolchain`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cargoToolchain } from 'crate/toolchain';
/// ```
use crate::toolchain::cargo_toolchain;
/// What:
/// `use crate::verb::{is_fetch, treatment_of};` imports the command-word classification.
/// Why:
/// `treatment_of` tells `prepare` whether the command is an install step or an update,
/// and `is_fetch` tells it whether the install step may go online.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isFetch, treatmentOf } from 'crate/verb';
/// ```
use crate::verb::{
    is_fetch,
    treatment_of,
};
/// What:
/// `use crate::workspace::{find_cargo_root, find_catalog_root, relative_crate_dir};` imports the catalog and workspace lookups.
/// Why:
/// `prepare` finds the repository with `find_catalog_root`,
/// the workspace with `find_cargo_root`,
/// and names its crate root with `relative_crate_dir`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findCargoRoot, findCatalogRoot, relativeCrateDir } from 'crate/workspace';
/// ```
use crate::workspace::{
    find_cargo_root,
    find_catalog_root,
    relative_crate_dir,
};

/// What:
/// `pub fn start_dir(arguments: &[OsString], current: &Path) -> PathBuf` is where cargo will look for its manifest:
/// the directory of `--manifest-path` when given,
/// else the working directory moved by `-C`.
/// Why:
/// The install step runs for the workspace cargo will use,
/// and `cargo check --manifest-path other/Cargo.toml` uses another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startDir(args: string[], cwd: string): string
/// ```
pub fn start_dir(
    arguments: &[OsString],
    current: &Path,
) -> PathBuf {
    // What:     `match value { pattern => result, ... }` runs the arm whose pattern fits the value and binds the parts the pattern names. The compiler checks that every case is covered.
    // Why:      It separates the success and failure (or present and absent) cases explicitly, with no fall-through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { case "a": ...; case "b": ...; }  // or a type-narrowing if/else
    // ```
    // What:     `let name: Type = value;` declares a variable with an explicit type, written after a colon, as in TS.
    // Why:      The type is stated so the reader sees what the value is without tracing the right-hand side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: Type = value;
    // ```
    let base: PathBuf = match change_dir(arguments) {
        // What:     `Some(value)` is the "present" variant of `Option<T>` and `None` is the "absent" one (siblings: `Result<T, E>`, which carries an error; a TS `T | undefined`).
        // Why:      Absence is a value the caller must check; there is no `null`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Some(value) is  value
        // // None        is  undefined
        // ```
        Some(directory) => current.join(directory),
        // `None`: the present or the absent value of an `Option`.
        None => current.to_path_buf(),
    };
    // `Some`: the present or the absent value of an `Option`.
    // What:     `if let Pattern = value { ... }` runs the block only when the value fits the pattern and binds its parts; `let Pattern = value else { ... }` does the same but must leave the function or loop in its `else` block.
    // Why:      It extracts the inside of an `Option` or `Result` in one step when only one case matters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value !== undefined) { const inner = value; ... }
    // ```
    if let Some(manifest) = manifest_path(arguments) {
        // Typed binding: `full: PathBuf`.
        let full: PathBuf = base.join(manifest);
        // `Some`: the present or the absent value of an `Option`.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        if let Some(parent) = full.parent() {
            return parent.to_path_buf();
        }
    }
    if let Some(path) = install_path(arguments) {
        let full: PathBuf = base.join(path);
        return full;
    }
    return base;
}

/// Milliseconds since 1970 now.
pub fn now_millis() -> i64 {
    // What:     `|a, b| body` is a closure, an anonymous function (a TS arrow function); `|_|` ignores its argument. Closures can use variables from the enclosing function.
    // Why:      Short callbacks for iterator steps, error conversion and lazy defaults stay next to where they are used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (a, b) => body
    // ```
    // What:     `.unwrap_or(x)`, `.unwrap_or_default()` and `.unwrap_or_else(f)` take the value out of an `Option`/`Result` or use a fallback (a given value, the type's empty value, or the result of a function). `.unwrap()`/`.expect()` instead stop the program on absence.
    // Why:      A missing value or a failure becomes a deliberate default here instead of an error.
    // Gotcha:   `unwrap_or*` on a `Result` silently drops its error value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value ?? fallback
    // ```
    // What:     Iterator and `Option` adapters such as `.map(f)`, `.filter(f)` and `.and_then(f)` transform or select items lazily with a closure.
    // Why:      They express one step of a pipeline without an index loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.map(f).filter(g)
    // ```
    // What:     `value as i64` converts a number to another numeric type (siblings: `i32`, `u32`, `u64`, `usize`, `f64`); it truncates silently if the value does not fit.
    // Why:      Time arithmetic and sizes come in different integer widths and must be made equal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Number(value)  // JS has one number type, so no cast is needed
    // ```
    // What:     Integer types are fixed width: `i32`/`i64` signed, `u32`/`u64` unsigned, `usize` as wide as a memory address (siblings of each other); there is no automatic widening.
    // Why:      The width matches the API the value comes from or goes to: `usize` for indexes and lengths, `i64` for milliseconds, `i32` for process exit codes, `u32` for process ids and counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: number
    // ```
    return SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(millis_of)
        .unwrap_or(0);
}

/// What the steps around a cargo command need,
/// found once per run.
pub struct Prepared {
    /// Where cargo will work.
    pub start: PathBuf,
    /// The repository root.
    pub catalog_root: PathBuf,
    /// The repo-relative crate root of the workspace,
    /// when it is below the repository.
    pub crate_dir: Option<String>,
    /// The validated catalog.
    pub document: CatalogDocument,
    /// The real cargo under the pinned toolchain.
    pub runner: RealCargo,
    /// crates.io.
    pub registry: CratesIo,
    /// Whether a stale lockfile is a failure:
    /// in CI,
    /// or the user's own command carries `--locked` or `--frozen`.
    pub frozen: bool,
    /// The maker of the base-revision lockfile reader,
    /// present under `trustLockfile`;
    /// git is started only when a check that is not remembered needs the reader.
    pub lock_base: Option<OwnedLockBaseFactory>,
    /// How the base revision is spelled (`CARGO_SHADOW_TRUST_BASE`,
    /// or `HEAD`).
    pub trust_base: String,
    /// Whether the install step's update and verification cargo calls stay offline:
    /// always,
    /// except in CI,
    /// where no registry index is cached yet;
    /// an explicit offline request in the user's command line or `CARGO_NET_OFFLINE` keeps them
    /// offline in CI too.
    pub offline: bool,
    /// Whether the lockfile check keeps cargo offline:
    /// true only when the user's own command or `CARGO_NET_OFFLINE` asked cargo to stay offline,
    /// so a check otherwise fetches what a satisfied lockfile names and the cache lacks,
    /// in CI and outside it.
    pub check_offline: bool,
}

/// What:
/// `fn missing_cargo_message() -> String` words the absence of a real `cargo` on the list of folders the install step searched.
/// Why:
/// The install step needs the real cargo,
/// and without it the shadow reports that instead of looping on itself.
/// The sentence names the state a person is in:
/// a list that was read and holds no real tool,
/// or no list at all (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missingCargoMessage = () => `cargo-shadow: no real cargo found on PATH for the install step`;
/// ```
fn missing_cargo_message() -> String {
    return crate::real_binary::no_real_cargo_line(" for the install step");
}

/// What:
/// `fn catalog_read_failure(error: std::io::Error) -> String` words a failure to read `rust-catalog.toml`.
/// Why:
/// The install step names the file it could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const catalogReadFailure = (error: Error) => `cargo-shadow: rust-catalog.toml: ${error.message}`;
/// ```
fn catalog_read_failure(error: std::io::Error) -> String {
    return format!("cargo-shadow: {CATALOG_MARKER}: {error}");
}

/// What:
/// `pub fn prepare(arguments: &[OsString]) -> Result<Option<Prepared>, String>` finds the repository,
/// the workspace,
/// the catalog,
/// the real cargo and the toolchain for a command line;
/// `Ok(None)` means the command is not in a catalog repository.
/// Why:
/// The real cargo for the steps is the first `cargo` on PATH that is not this binary,
/// run under the toolchain the repository pins,
/// so every lockfile the shadow writes has one format whatever toolchain the user's own command selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function prepare(args: string[]): Prepared | undefined  // throws
/// ```
pub fn prepare(arguments: &[OsString]) -> Result<Option<Prepared>, String> {
    // What:     `expr?` is the propagation operator: if `expr` is `Err` (or `None`) the whole function returns that failure at once, otherwise the success value is unwrapped and used.
    // Why:      A failure stops the step at its source and reaches the caller as a returned value, with no `try`/`catch` in between.
    // Gotcha:   `?` only works in a function whose own return type is a `Result` (or `Option`) of a compatible kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = await expr;   // throws to the caller on failure
    // ```
    // Closure `|error|`: an anonymous function, like a TS arrow function.
    // What:     `.map_err(f)` converts the error type of a `Result` with the function `f` and leaves a success untouched.
    // Why:      The function's own error type differs from the callee's, and `?` needs them to agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } catch (error) { throw new MyError(String(error)); }
    // ```
    // Typed binding: `current: PathBuf`.
    // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
    // Why:      Text building and printing are written as one call instead of string concatenation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `..${x}..`   // template literal
    // console.error(text);   // eprintln!
    // [a, b]            // vec![a, b]
    // ```
    let current: PathBuf = match std::env::current_dir() {
        Ok(found) => found,
        Err(error) => return Err(format!("cargo-shadow: no working directory: {error}")),
    };
    // What:     `&x` lends `x` read-only to the callee, `&mut x` lends it for changes; nothing is copied and the caller keeps ownership. `*x` reads through such a reference.
    // Why:      Large values (lists, texts, paths) are passed without copying and the callee cannot keep them.
    // Gotcha:   A borrow cannot outlive the value it points to; the compiler rejects code that would keep one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS passes objects by reference already; `&x` is just `x`, `&mut x` is `x` that the callee may mutate
    // ```
    // Typed binding: `start: PathBuf`.
    let start: PathBuf = start_dir(arguments, &current);
    // `match`: picks the arm whose pattern fits the value.
    // Borrow `&start`: lends the value without copying or giving it away.
    // Typed binding: `catalog_root: PathBuf`.
    let catalog_root: PathBuf = match find_catalog_root(&start) {
        // `Some`: the present or the absent value of an `Option`.
        Some(found) => found,
        // What:     `Ok(value)` and `Err(error)` build the two variants of `Result<T, E>`, Rust's success-or-failure value (siblings: `Option<T>`, a value or nothing; a TS function that throws has no value form of this).
        // Why:      Failure is returned as an ordinary value, so the caller must handle or forward it; nothing is thrown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Ok(value)  is  return value;
        // // Err(error) is  throw error;   (the caller sees it as a returned value)
        // ```
        // `None`: the present or the absent value of an `Option`.
        None => return Ok(None),
    };
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Closure `||`: an anonymous function, like a TS arrow function.
    // What:     `.to_string()` (also `.to_owned()`, `String::from`) copies borrowed or displayable text into a new owned `String` (sibling: `&str`, a borrowed view that owns nothing).
    // Why:      A struct field or a returned value must own its text because it may outlive the place the text came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // String(value)  // JS strings are always owned values
    // ```
    // What:     `.ok()` turns a `Result` into an `Option` (dropping the error); `.ok_or(e)` turns an `Option` into a `Result` with the given error.
    // Why:      The next step wants a value-or-nothing, or a value-or-error, not the other form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return compute(); } catch { return undefined; }
    // ```
    // The workspace root is found once and used by both the ignore guard and the crate-dir name below.
    let cargo_root: Option<PathBuf> = find_cargo_root(&start);
    let program: PathBuf = find_real_cargo().ok_or_else(missing_cargo_message)?;
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    // Typed binding: `explicit: String`.
    // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
    // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: string
    // ```
    let explicit: String = std::env::var("RUSTUP_TOOLCHAIN").unwrap_or_default();
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Closure `|message|`: an anonymous function, like a TS arrow function.
    // Borrow `&catalog_root`: lends the value without copying or giving it away.
    // `.map_err(...)`: converts the callee's error into this function's error type.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let (toolchain, warning) = match cargo_toolchain(&catalog_root, &explicit) {
        Ok(found) => found,
        Err(message) => {
            // What: the message already names the lock file that could not be read, which is one of the lock's two names.
            // Why: this line named one of the two files whatever the read actually found.
            return Err(format!("cargo-shadow: {message}"));
        }
    };
    // `Some`: the present or the absent value of an `Option`.
    // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
    if let Some(text) = warning {
        // Macro `eprintln!`: builds or prints text (or a list) from a template.
        eprintln!("{WARNING_LEAD}{text}");
    }
    // Typed binding: `catalog_text: String`.
    let catalog_text: String = std::fs::read_to_string(catalog_root.join(CATALOG_MARKER))
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        // Closure `|error|`: an anonymous function, like a TS arrow function.
        // `.map_err(...)`: converts the callee's error into this function's error type.
        // Macro `format!`: builds or prints text (or a list) from a template.
        .map_err(catalog_read_failure)?;
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Closure `|error|`: an anonymous function, like a TS arrow function.
    // Borrow `&catalog_text`: lends the value without copying or giving it away.
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // `.map_err(...)`: converts the callee's error into this function's error type.
    // Typed binding: `document: CatalogDocument`.
    let document: CatalogDocument =
        parse_catalog(&catalog_text, CATALOG_MARKER).map_err(text_of)?;
    // Borrow `&std`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    // Typed binding: `in_ci: bool`.
    let in_ci: bool = is_continuous_integration(&std::env::var("CI").unwrap_or_default());
    // What: `asks_offline` reads the user's own `--offline`/`--frozen` before any `--`, and cargo's `CARGO_NET_OFFLINE`.
    // Why: the wrapper's cargo calls and its crates.io lookups must make no request when the user asked for none.
    let asked_offline: bool = asks_offline(arguments, cargo_net_offline());
    // Typed binding: `crate_dir: Option<String>`.
    // What: `relative_crate_dir` names the workspace root below the catalog root, or `.` when it IS that root.
    // Why: the update's journal, stamps and printed lines name the crate root by this one text, as the install step does.
    let crate_dir: Option<String> = match &cargo_root {
        Some(found_cargo_root) => relative_crate_dir(&catalog_root, found_cargo_root),
        None => None,
    };
    // Closure `||`: an anonymous function, like a TS arrow function.
    // Typed binding: `frozen: bool`.
    let frozen: bool = in_ci || asserts_lock(arguments);
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Borrow `&str`: lends the value without copying or giving it away.
    // Typed binding: `lock_base: Option<Box<dyn Fn(&str) -> Strin...`.
    // What:     `&dyn Trait` is a borrowed value of any type that implements the trait (a TS interface type); the call goes through a lookup table at run time.
    // Why:      The caller may pass the real implementation or a test fake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function f(registry: Registry) { ... }  // an interface type
    // ```
    let (trust_base, lock_base): (String, Option<OwnedLockBaseFactory>) =
        trust_base_setup(&catalog_root, &document, in_ci);
    // A crate in a directory that git ignores is no lockfile of this repository (a disposable copy a gate stages under `node_modules`
    // is the case that found it): there is no base to compare with, so the command goes to cargo untouched like one outside any catalog.
    if let Some(found_cargo_root) = &cargo_root
        && let Ok(relative) = found_cargo_root.strip_prefix(&catalog_root)
        && !relative.as_os_str().is_empty()
    {
        // A call that would run the policy check or rewrite lockfiles must ask Git again, even on a fresh stamp.
        let fast_path: bool = treatment_of(arguments) == crate::verb::Treatment::InstallStep
            && match &crate_dir {
                Some(crate_dir_text) => {
                    is_fresh(
                        &stamp_file(&catalog_root, crate_dir_text),
                        &found_cargo_root.join(LOCKFILE_NAME),
                    ) && verification_cached(
                        &catalog_root,
                        std::slice::from_ref(crate_dir_text),
                        &document.settings,
                        frozen,
                        &trust_base,
                    )
                }
                None => false,
            };
        if !fast_path
            && crate::git_base::is_git_ignored(
                &catalog_root,
                &relative.to_string_lossy().replace('\\', "/"),
            )
        {
            return Ok(None);
        }
    }
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `Some`: the present or the absent value of an `Option`.
    return Ok(Some(Prepared {
        start,
        lock_base,
        trust_base,
        // What:     `Duration` is a length of time and `Instant` a point on the monotonic clock (siblings: the wall-clock `SystemTime`).
        // Why:      Spacing between requests is a length of time, measured on a clock that never jumps back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // TS has one type for this: T[] / Set / Map / number
        // ```
        runner: RealCargo {
            program,
            toolchain,
            bound: std::time::Duration::from_secs(crate::cargo_run::CARGO_CALL_SECONDS),
        },
        // Borrow `&catalog_root`: lends the value without copying or giving it away.
        // What:     `Vec::new()`, `String::new()` and `BTreeSet::new()` build an empty owned collection; `Box::new(x)` puts a value on the heap behind an owning pointer (siblings: `Rc`/`Arc`, shared ownership; here one owner is enough).
        // Why:      An empty collection is filled below, or a value of a trait type is stored behind one pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const list: string[] = [];   // or new Set() / new Map()
        // ```
        registry: CratesIo::with_defaults(
            &catalog_root,
            Box::new(UreqFetcher::new()),
            Box::new(UreqFetcher::new()),
        )
        .with_network_forbidden(asked_offline),
        catalog_root,
        crate_dir,
        document,
        frozen,
        // What: `cargo fetch` is the one command whose install step goes online on a developer machine too.
        // Why: a stale lockfile may name a crate the cache does not hold, which the offline step cannot resolve;
        // fetching is what the command asks for, and resolving it here puts the release through the policy first.
        offline: if is_fetch(arguments) {
            asked_offline
        } else {
            wrapper_offline(asked_offline, in_ci)
        },
        check_offline: asked_offline,
    }));
}

/// What:
/// `pub type OwnedLockBaseFactory = Box<dyn Fn() -> Result<LockBaseReader, String>>` is an owned maker of the base-revision
/// lockfile reader.
/// Why:
/// The prepared step keeps it beside the other settings and lends it to the install as `&dyn Fn`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedLockBaseFactory = () => (crateDir: string) => string  // throws when the base cannot be read
/// ```
pub type OwnedLockBaseFactory = Box<dyn Fn() -> Result<LockBaseReader, String>>;

/// What:
/// `pub fn trust_base_setup(catalog_root, document, in_ci) -> (String, Option<OwnedLockBaseFactory>)` chooses the trust base
/// under `trustLockfile = true` and returns the key a remembered pass is filed under,
/// with the maker of the lockfile reader.
/// Why:
/// Delegated pick (2026-11-03):
/// a local run compares with the upstream branch,
/// CI keeps its base,
/// and the key is the resolved commit,
/// not how the base is spelled,
/// so a base that moves is a different base.
/// A base that names no commit yields the key `unresolved:<spelling>` and a factory that says why,
/// so only a check that needs the base fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function trustBaseSetup(catalogRoot: string, document: CatalogDocument, inCi: boolean): [string, (() => Reader) | undefined]
/// ```
#[cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "the returned maker keeps the resolved base and the repository root after this function returns"
    )
)]
pub fn trust_base_setup(
    catalog_root: &Path,
    document: &CatalogDocument,
    in_ci: bool,
) -> (String, Option<OwnedLockBaseFactory>) {
    if !document.settings.trust_lockfile {
        // `None`: the present or the absent value of an `Option`.
        // Constructor `String::new()`: an empty owned collection or a boxed value.
        return (String::new(), None);
    }
    let base = resolve_trust_base(
        catalog_root,
        in_ci,
        explicit_base_from_environment().as_deref(),
    );
    // `match`: picks the arm whose pattern fits the value.
    // Borrow `&base.commit`: lends the value without copying or giving it away.
    // Typed binding: `key: String`.
    let key: String = match &base.commit {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // `.clone()`: an independent owned copy.
        Ok(commit) => commit.clone(),
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        // Macro `format!`: builds or prints text (or a list) from a template.
        Err(_) => format!("unresolved:{}", base.spelling),
    };
    // Typed binding: `root: PathBuf`.
    let root: PathBuf = catalog_root.to_path_buf();
    // Typed binding: `factory: OwnedLockBaseFactory`.
    // Constructor `Box::new(`: an empty owned collection or a boxed value.
    let factory: OwnedLockBaseFactory = Box::new(move || {
        // `match`: picks the arm whose pattern fits the value.
        // Borrow `&base.commit`: lends the value without copying or giving it away.
        return match &base.commit {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            Ok(commit) => {
                // Macro `eprintln!`: builds or prints text (or a list) from a template.
                eprintln!(
                    "cargo-shadow: comparing lockfiles with {} ({commit})",
                    base.spelling
                );
                // `Ok(...)`: builds the success or the failure variant of a `Result`.
                // Borrow `&root`: lends the value without copying or giving it away.
                Ok(git_lockfiles_at(&root, commit))
            }
            // `Err(...)`: builds the success or the failure variant of a `Result`.
            // `.clone()`: an independent owned copy.
            Err(message) => Err(message.clone()),
        };
    });
    // `Some`: the present or the absent value of an `Option`.
    return (key, Some(factory));
}
