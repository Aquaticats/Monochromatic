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

/// Fallback total RAM assumption (2 GiB) if `sysinfo` cannot read system memory.
const FALLBACK_RAM_BYTES: u64 = 2 << 30;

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
    match System::new() {
        Ok(mut system) => {
            let kind = MemoryRefreshKind::nothing().with_ram();
            system.refresh_memory_specifics(kind);
            let cap = cap_for(system.total_memory());
            let transient = transient_for(cap, system.available_memory());
            return (cap, transient);
        }
        Err(error) => {
            tracing::warn!(%error, "sysinfo failed; falling back to 2 GiB RAM budget");
            let cap = cap_for(FALLBACK_RAM_BYTES);
            return (cap, cap / 4);
        }
    }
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
