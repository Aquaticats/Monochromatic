//! Conversion between the memory limit setting's whole megabytes and the cache's byte budgets.
//!
//! What:
//! `memory_limit_budget` resolves the automatic or chosen limit to one resident cap and transient sort budget,
//! `memory_limit_sizes_megabytes` answers the automatic and largest whole-MB sizes for Settings,
//! and `limit_megabytes_from_jint` maps the JNI integer's automatic sentinel to no chosen size.
//! Why:
//! Service creation and a running limit change must open and resize the library and gain table from the same cap.

/// Import the shared cache budget helpers that compute the cap,
/// split and transient allowance.
/// What:
///     `truepeak_core::cache_budget` owns the automatic cap,
///     chosen whole-MB cap,
///     largest chosen cap,
///     byte split,
///     and transient sort budget shared by both music player apps.
/// Why:
///     The Android settings limit must mean exactly the same bytes as the shared cache rule and desktop app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use truepeak_core::cache_budget;

/// Number of bytes in one whole megabyte used by the settings limit.
/// What:
///     `const MEGABYTE_BYTES: usize = 1 << 20` is 1,048,576 bytes,
///     the unit `cache_budget::CAP_MAX` uses for its 100.
///     `usize` (sibling `u64`) is the byte-count type the budget helpers return.
/// Why:
///     The native sizes call must divide the shared byte caps by the same whole-MB unit the settings control shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEGABYTE_BYTES = 1 << 20;
/// ```
const MEGABYTE_BYTES: usize = 1 << 20;

/// Map the JNI integer limit to an automatic or chosen whole-MB limit.
/// What:
///     `pub(crate) fn limit_megabytes_from_jint(megabytes: i32) -> Option<usize>` returns `None` for zero or
///     negative values (Automatic) and `Some(megabytes)` for a positive whole-MB choice.
///     `Option<usize>` (sibling returning a sentinel integer) keeps Automatic distinct from any allowed one-MB choice.
/// Why:
///     Kotlin sends `0` for Automatic and the typed or stepped whole MB value otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitMegabytesFromJint(megabytes: number): number | undefined {
///   return megabytes <= 0 ? undefined : megabytes;
/// }
/// ```
pub(crate) fn limit_megabytes_from_jint(megabytes: i32) -> Option<usize> {
    // What:     Convert the signed JNI integer to the unsigned whole-MB type after refusing non-positive values.
    // Why:      A negative or zero value is the Automatic sentinel, never a wrap-around huge cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const positive = megabytes > 0 ? megabytes : undefined;
    // ```
    if megabytes <= 0 {
        return None;
    }
    // What:     Convert the positive i32, the signed 32-bit JNI integer, to usize, the platform byte-count type.
    // Why:      `chosen_cap` and the settings range use `usize`; a positive jint always fits on Android and host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return megabytes;
    // ```
    let Ok(value) = usize::try_from(megabytes) else {
        return None;
    };
    return Some(value);
}

/// Resolve a memory limit to the resident cap and transient sort budget in bytes.
/// What:
///     `pub(crate) fn memory_limit_budget(megabytes: Option<usize>) -> (usize, usize)` returns
///     `(cache_budget::chosen_cap(mb), cache_budget::transient_for_cap(cap))` for `Some(mb)`,
///     and `(cache_budget::automatic_cap(), cache_budget::transient_for_cap(cap))` for `None`.
///     The tuple holds the resident cap and transient budget because the library's setter takes both.
/// Why:
///     Service creation and the actor's limit message use one calculation so the cache and gain table never split
///     different caps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryLimitBudget(megabytes: number | undefined): [number, number] {
///   const cap = megabytes === undefined ? cacheBudget.automaticCap() : cacheBudget.chosenCap(megabytes);
///   return [cap, cacheBudget.transientForCap(cap)];
/// }
/// ```
pub(crate) fn memory_limit_budget(megabytes: Option<usize>) -> (usize, usize) {
    // What:     Choose the automatic cap or the chosen whole-MB cap.
    // Why:      Automatic follows the device rule while a chosen value is exactly the whole MB the person entered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = megabytes === undefined ? cacheBudget.automaticCap() : cacheBudget.chosenCap(megabytes);
    // ```
    let cap: usize = match megabytes {
        Some(value) => cache_budget::chosen_cap(value),
        None => cache_budget::automatic_cap(),
    };
    // What:     Derive the transient sorting budget for that same resident cap.
    // Why:      A chosen 1 MB limit must not keep the transient allowance of the automatic 100 MB cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const transient = cacheBudget.transientForCap(cap);
    // ```
    let transient: usize = cache_budget::transient_for_cap(cap);
    // What:     Return the cap and transient budget together as the resolved pair.
    // Why:      Every caller passes both values to the library and derives the table share from the cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [cap, transient];
    // ```
    return (cap, transient);
}

/// Answer the automatic cap and the largest chosen cap in whole megabytes.
/// What:
///     `pub(crate) fn memory_limit_sizes_megabytes() -> (usize, usize)` divides
///     `cache_budget::automatic_cap()` and `cache_budget::largest_chosen_cap()` by `MEGABYTE_BYTES`,
///     returning `(automatic_mb, largest_mb)` for Settings.
///     The tuple holds two `usize` counts because each is a whole-MB number the settings control clamps against.
/// Why:
///     Settings shows Automatic and the largest typed value without opening the cache service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryLimitSizesMegabytes(): [number, number] {
///   return [Math.floor(cacheBudget.automaticCap() / MEGABYTE_BYTES), Math.floor(cacheBudget.largestChosenCap() / MEGABYTE_BYTES)];
/// }
/// ```
pub(crate) fn memory_limit_sizes_megabytes() -> (usize, usize) {
    // What:     Convert the automatic resident cap from bytes to whole megabytes.
    // Why:      The settings screen shows and steps the default in whole-MB choices like every stored value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const automaticMb = Math.floor(cacheBudget.automaticCap() / MEGABYTE_BYTES);
    // ```
    let automatic_mb: usize = cache_budget::automatic_cap() / MEGABYTE_BYTES;
    // What:     Convert the largest allowed chosen cap from bytes to whole megabytes.
    // Why:      The typed field clamps its upper bound to the device's total memory in whole MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largestMb = Math.floor(cacheBudget.largestChosenCap() / MEGABYTE_BYTES);
    // ```
    let largest_mb: usize = cache_budget::largest_chosen_cap() / MEGABYTE_BYTES;
    // What:     Return the automatic and largest sizes together.
    // Why:      One native call carries both numbers Settings needs to render its range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [automaticMb, largestMb];
    // ```
    return (automatic_mb, largest_mb);
}
