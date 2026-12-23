//! Memory budget calculation for the encrypted peak cache (behind `service`).
//!
//! Resident cap is `min(100 MiB, total RAM / 128)`.
//! Transient sorting (whole-view lookups) may use `max(cap / 4, available RAM / 4)` before spilling to bucket files,
//! so even a 2 GiB machine with a massive library finishes cleanly.

/// Import `sysinfo` for cross-platform RAM queries.
/// What:
///     `sysinfo` queries OS total and available memory (`MemTotal` on Linux/Android,
///     `HW_MEMSIZE` on macOS,
/// `ullTotalPhys` on Windows).
///     `MemoryRefreshKind` limits the refresh to RAM only so CPU/process tables are skipped.
///     `System` holds the refreshed snapshot.
/// Why:
///     Sizes the cache cap and transient sort budget to the host machine without guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import os from "node:os"; // totalmem() and freemem()
/// ```
use sysinfo::{
    MemoryRefreshKind,
    System,
};

/// Upper bound on resident cache memory (100 MiB).
pub const CAP_MAX: usize = 100 << 20;

/// What:
///     `CAP_MIN` is the smallest memory cap a person may choose:
///     one MB,
///     where MB means 1,048,576 bytes (1 << 20),
///     the same unit as `CAP_MAX`'s 100.
///     `usize` (sibling `u64`) indexes byte buffers on this platform without casts;
///     `u64` is the type `sysinfo` reports memory sizes in.
/// Why:
///     The settings control offers whole MB values and must clamp zero or smaller choices to one MB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAP_MIN = 1 << 20;
/// ```
pub const CAP_MIN: usize = 1 << 20;

/// Fallback total RAM assumption (2 GiB) if `sysinfo` cannot read system memory.
pub(crate) const FALLBACK_RAM_BYTES: u64 = 2 << 30;

/// Compute the resident cap for a given total RAM size in bytes.
/// What:
///     `pub fn cap_for(total_ram: u64) -> usize`.
/// Why:
///     Enforces `min(100 MiB, total RAM / 128)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function capFor(totalRam: bigint): number { return Number(min(100n * 1024n * 1024n, totalRam / 128n)); }
/// ```
pub fn cap_for(total_ram: u64) -> usize {
    let scaled = total_ram / 128;
    return (CAP_MAX as u64).min(scaled) as usize;
}

/// Compute the transient sort budget from the resident cap and currently available RAM.
pub fn transient_for(
    cap: usize,
    available_ram: u64,
) -> usize {
    let floor = cap / 4;
    let spare = (available_ram / 4) as usize;
    return floor.max(spare);
}

/// Compute the transient sort budget for any chosen resident cap from the device's current memory.
/// What:
///     `pub fn transient_for_cap(cap: usize) -> usize` reads the available memory once
///     and returns `transient_for(cap, available)`,
///     or `cap / 4` when `sysinfo` fails to answer.
/// Why:
///     The settings screen can choose a cap other than the automatic one,
///     and the chosen cap still needs the same transient rule as the automatic cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function transientForCap(cap: number): number {
///   const ram = readRam();
///   return ram === undefined ? Math.floor(cap / 4) : transientFor(cap, ram[1]);
/// }
/// ```
pub fn transient_for_cap(cap: usize) -> usize {
    // What:     Read the current RAM snapshot once.
    // Why:      The chosen cap's transient budget follows the available memory of this device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ram = readRam();
    // ```
    let ram: Option<(u64, u64)> = read_ram();
    // What:     Answer the transient budget through the shared fallback helper.
    // Why:      One helper keeps the automatic and chosen paths' failed-read fallback equal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return transientForCapFor(cap, ram);
    // ```
    return transient_for_cap_for(cap, ram);
}

/// Compute the transient sort budget for a resident cap from a possibly failed RAM snapshot.
/// What:
///     `transient_for_cap_for(cap, Some((total, available)))` returns `transient_for(cap, available)`;
///     `transient_for_cap_for(cap, None)` returns `cap / 4`.
///     The `Option<(u64, u64)>` (sibling returning a sentinel pair) keeps a failed read distinct from a real size.
/// Why:
///     Separating the failed-read case from the OS query lets tests check the fallback without a failing system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function transientForCapFor(cap: number, ram: [bigint, bigint] | undefined): number {
///   return ram === undefined ? Math.floor(cap / 4) : transientFor(cap, ram[1]);
/// }
/// ```
pub(crate) fn transient_for_cap_for(
    cap: usize,
    ram: Option<(u64, u64)>,
) -> usize {
    // What:     Match the RAM snapshot and choose the available-memory or floor budget.
    // Why:      A missing answer must still give the documented quarter-cap floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ram === undefined ? cap / 4 : transient_for(cap, ram[1]);
    // ```
    return match ram {
        Some((_total, available)) => transient_for(cap, available),
        None => cap / 4,
    };
}

/// Read total and available RAM from the operating system.
/// What:
///     `read_ram` returns `Some((total, available))` in bytes when `sysinfo` answers,
///     or `None` after logging a warning when it fails.
///     `Option<(u64, u64)>` (sibling returning a sentinel tuple) distinguishes a failed read from a real size.
/// Why:
///     The automatic cap,
/// the largest chosen size,
/// and the transient budget all need the same one memory snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRam(): [bigint, bigint] | undefined { ... }
/// ```
fn read_ram() -> Option<(u64, u64)> {
    // What:     Ask `sysinfo` for a RAM-only snapshot.
    // Why:      CPU and process tables are not needed and refreshing only RAM is cheaper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return [totalmem(), freemem()]; } catch { return undefined; }
    // ```
    match System::new() {
        Ok(mut system) => {
            let kind = MemoryRefreshKind::nothing().with_ram();
            system.refresh_memory_specifics(kind);
            // What:     Wrap the two byte totals in the present `Option` variant.
            // Why:      The caller distinguishes a successful read from a failed one without guessing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [system.totalMemory(), system.availableMemory()];
            // ```
            return Some((system.total_memory(), system.available_memory()));
        }
        Err(error) => {
            tracing::warn!(%error, "sysinfo failed; falling back to 2 GiB RAM budget");
            // What:     Answer the absent `Option` variant after logging the failure.
            // Why:      Each caller then applies the documented fallback memory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
    }
}

/// Read `(cap, transient)` for the current machine.
/// What:
///     `pub fn current() -> (usize, usize)`.
/// Why:
///     Gives callers sensible defaults without duplicating `sysinfo` boilerplate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function current(): [number, number] { ... }
/// ```
pub fn current() -> (usize, usize) {
    match read_ram() {
        Some((total, available)) => {
            let cap = cap_for(total);
            let transient = transient_for(cap, available);
            return (cap, transient);
        }
        None => {
            let cap = cap_for(FALLBACK_RAM_BYTES);
            return (cap, cap / 4);
        }
    }
}

/// Compute the automatic cap for a machine whose total RAM read may have failed.
/// What:
///     `automatic_cap_for(Some(total))` is `cap_for(total)`;
///     `automatic_cap_for(None)` is today's fallback cap,
/// `cap_for(2 GiB)`.
/// Why:
///     Separating the failed-read case from the OS query lets tests check the fallback without a failing system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function automaticCapFor(totalRam: bigint | undefined): number {
///   return capFor(totalRam ?? FALLBACK_RAM_BYTES);
/// }
/// ```
pub(crate) fn automatic_cap_for(total_ram: Option<u64>) -> usize {
    return match total_ram {
        Some(total) => cap_for(total),
        None => cap_for(FALLBACK_RAM_BYTES),
    };
}

/// What:
///     `pub fn automatic_cap() -> usize` is the automatic memory cap for this device:
///     `min(100 MB, total RAM / 128)`,
///     or today's fallback cap when the system does not answer.
///     `usize` (sibling `u64`) is the byte-count type the cap consumers use.
/// Why:
///     The settings screen shows Automatic as the default and needs the same number the cache opens with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function automaticCap(): number { return automaticCapFor(readRam()?.[0]); }
/// ```
pub fn automatic_cap() -> usize {
    return automatic_cap_for(read_ram().map(|(total, _available)| return total));
}

/// What:
///     `pub fn chosen_cap(megabytes: usize) -> usize` converts a person's whole-MB choice to bytes.
///     MB means 1,048,576 bytes (1 << 20),
///     the unit `CAP_MAX` means by its 100;
///     the smallest choice is 1 MB and the result is not limited to `CAP_MAX`.
///     `usize` (sibling `u64`) is the byte-count type callers pass to the library cap setter.
/// Why:
///     The settings field accepts whole MB values above the automatic 100 MB maximum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function chosenCap(megabytes: number): number { return Math.max(1, megabytes) * (1 << 20); }
/// ```
pub fn chosen_cap(megabytes: usize) -> usize {
    // What:     Clamp any zero or smaller whole-MB choice up to the one-MB minimum.
    // Why:      The settings rule says the smallest chosen size is 1 MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wholeMegabytes = Math.max(1, megabytes);
    // ```
    let whole_megabytes: usize = megabytes.max(1);
    // What:     Scale whole MB to bytes with saturating multiplication.
    // Why:      A very large typed number must not wrap to a tiny cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return wholeMegabytes * CAP_MIN;
    // ```
    return whole_megabytes.saturating_mul(CAP_MIN);
}

/// Compute the largest chosen cap from a total RAM read that may have failed.
/// What:
///     `largest_chosen_cap_for(Some(total))` is `total` bytes;
///     `largest_chosen_cap_for(None)` is the fallback memory,
/// 2 GiB.
/// Why:
///     The settings screen limits the typed number to the device's memory without repeating the fallback rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function largestChosenCapFor(totalRam: bigint | undefined): number {
///   return Number(totalRam ?? FALLBACK_RAM_BYTES);
/// }
/// ```
pub(crate) fn largest_chosen_cap_for(total_ram: Option<u64>) -> usize {
    // What:     Use the reported total memory, or the fallback memory when the read failed.
    // Why:      A missing system answer must still give one largest allowed size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = totalRam ?? FALLBACK_RAM_BYTES;
    // ```
    let bytes: u64 = total_ram.unwrap_or(FALLBACK_RAM_BYTES);
    // What:     Narrow the byte count to `usize`, capping at the platform's largest addressable value.
    // Why:      On a platform narrower than `u64`, a huge reported size must not truncate to a small cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(bytes, Number.MAX_SAFE_INTEGER);
    // ```
    return bytes.min(usize::MAX as u64) as usize;
}

/// What:
///     `pub fn largest_chosen_cap() -> usize` is the largest cap a person may choose:
///     the device's total memory read from the system at run time,
///     or the fallback memory when the system does not answer.
/// Why:
///     The settings control clamps typed MB values against the device's own memory,
///     not `CAP_MAX`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function largestChosenCap(): number { return largestChosenCapFor(readRam()?.[0]); }
/// ```
pub fn largest_chosen_cap() -> usize {
    return largest_chosen_cap_for(read_ram().map(|(total, _available)| return total));
}

/// How the resident cap is divided across stores so the total stays within `cap`.
/// What:
///     `pub struct Split` holds byte budgets for each cache slice,
///     including the in-memory table of track gains.
/// Why:
///     Chunk caches take the remaining half of the cap (split 30:78 matching record byte widths),
/// locks take 1/16,
///     the sort floor takes 1/4,
/// unsaved write buffers take 1/16,
/// and the in-memory gain table takes 1/8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Split = { idsCache: number; measureCache: number; locksCache: number; sortFloor: number; unsaved: number; gainTable: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Split {
    /// Byte budget for the `ids/` (size+name) chunk cache.
    pub ids_cache: usize,
    /// Byte budget for the `measure/` (measurement + size+time) chunk cache.
    pub measure_cache: usize,
    /// Byte budget for the `locks/` chunk cache.
    pub locks_cache: usize,
    /// Minimum byte budget for whole-view sorting before spilling to buckets.
    pub sort_floor: usize,
    /// Byte threshold at which unsaved records trigger a save.
    pub unsaved: usize,
    /// What:
    ///     `gain_table` is the byte budget for the in-memory table of measured track gains
    ///     in `gains_of_tracks_held_in_memory`.
    /// Why:
    ///     The table's entry bound is its share of the cache cap divided by the measured size per track;
    ///     one eighth of the maximum 100 MiB cap is 12.5 MiB (13,107,200 bytes),
    ///     and the built 4,500-track table measured 54,368 bytes,
    ///     12.081 bytes per track,
    ///     so the reserved 13 bytes per track let that share hold a million tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainTable: number; // 1/8 of cap, covering a million tracks at ~12.1 B each plus part overhead
    /// ```
    pub gain_table: usize,
}

/// Split a resident cap into store budgets.
/// What:
///     `pub fn split(cap: usize) -> Split`.
/// Why:
///     Centralizes the ratios so `Cache`,
/// `Library` and the in-memory gain table never drift apart,
///     and every named share including the gain table adds up to no more than `cap`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function split(cap: number): Split { ... }
/// ```
pub fn split(cap: usize) -> Split {
    let locks_cache = cap / 16;
    let sort_floor = cap / 4;
    let unsaved = cap / 16;
    let gain_table = cap / 8;
    let caches = cap.saturating_sub(locks_cache + sort_floor + unsaved + gain_table);
    // Record sizes with u16 version: Name 30 B, Measure 31 B, Stat 47 B (30 + 78 = 108 B).
    let ids_cache = caches * 30 / 108;
    let measure_cache = caches * 78 / 108;
    return Split {
        ids_cache,
        measure_cache,
        locks_cache,
        sort_floor,
        unsaved,
        gain_table,
    };
}
