//! What:
//! The two command-argument helpers of the shadow step:
//! the `--offline` choice for the wrapper's own cargo calls,
//! and the `--locked` fallback on the user's command line.
//! Why:
//! They are split out of `shadow_step.rs` so that file keeps its code within the crate's line limit,
//! and they are re-exported there so every caller keeps its path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step-locked-arguments.ts
//! // export function wrapperOffline(explicitlyOffline: boolean, inCi: boolean): boolean
//! // export function withLocked(args: string[]): string[]
//! ```

/// What:
/// `use std::ffi::OsString;` imports `OsString` from the standard library so this file can name it unqualified.
/// Why:
/// `with_locked` keeps every argument as the operating-system text the caller passed,
/// which need not be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has one type for this: string
/// ```
use std::ffi::OsString;

/// What:
/// `use crate::options::asserts_lock;` imports `asserts_lock` from another module of this crate so this file can name it unqualified.
/// Why:
/// `asserts_lock` decides whether the user's command line already carries `--locked` or `--frozen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertsLock } from 'crate/options';
/// ```
use crate::options::asserts_lock;

/// What:
/// `pub(crate) fn wrapper_offline(explicitly_offline: bool, in_ci: bool) -> bool` says whether the wrapper's update and
/// verification cargo calls carry `--offline`.
/// Why:
/// The lockfile check drops `--offline` unless the user asked for it so a fresh cache can be fetched;
/// a developer machine keeps the update and verification offline,
/// and a fresh CI runner may go online,
/// unless the user's own command asked cargo to stay offline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperOffline = (explicitlyOffline: boolean, inCi: boolean) => explicitlyOffline || !inCi;
/// ```
pub(crate) fn wrapper_offline(
    explicitly_offline: bool,
    in_ci: bool,
) -> bool {
    return explicitly_offline || !in_ci;
}

/// What:
/// `pub fn with_locked(arguments: &[OsString]) -> Vec<OsString>` is the user's command line with `--locked` added before any
/// `--`,
/// unless the user already passed `--locked` or `--frozen`.
/// Why:
/// This is the one place the shadow adds an option,
/// and only after a failed or refused install step:
/// pnpm runs the command anyway when its install step fails,
/// because `pnpm run` never rewrites the lockfile;
/// cargo does rewrite a stale lock,
/// so the faithful form of "run it anyway" is to run it with `--locked`,
/// which makes cargo stop with its own lock error where it would have changed the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function withLocked(args: string[]): string[]
/// ```
pub fn with_locked(arguments: &[OsString]) -> Vec<OsString> {
    if asserts_lock(arguments) {
        // What:     `.to_vec()` copies a borrowed slice (`&[T]`) into a new owned growable `Vec<T>`.
        // Why:      The result can be stored or modified independently of the slice it came from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...slice]
        // ```
        return arguments.to_vec();
    }
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    // Typed binding: `result: Vec<OsString>`.
    // Constructor `Vec::new()`: an empty owned collection or a boxed value.
    // What:     `Vec<T>` is an owned growable list; the siblings are `&[T]`, a borrowed view of a list, and `[T; N]`, a fixed-size array.
    // Why:      The list is built or returned here, so `Vec<T>` and not a borrowed slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: T[] / Set / Map / number
    // ```
    let mut result: Vec<OsString> = Vec::new();
    // `let mut`: a binding that may change.
    // Typed binding: `added: bool`.
    let mut added: bool = false;
    for argument in arguments {
        if !added && argument == "--" {
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            result.push(OsString::from("--locked"));
            added = true;
        }
        // What:     `.clone()` makes an independent copy of an owned value (a new `String`, `Vec`, ...), leaving the original usable.
        // Why:      The copy can be stored or moved elsewhere while the original stays in place.
        // Gotcha:   Cloning a large value copies all of it; it is not free like passing a reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // structuredClone(value)  // or [...list] / {...object}
        // ```
        result.push(argument.clone());
    }
    if !added {
        // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
        result.push(OsString::from("--locked"));
    }
    return result;
}
