//! Tests for the memory-cap helpers in `cache_budget` (behind `service`).
//!
//! What:
//! These tests check the automatic device cap,
//! the chosen cap in whole MB,
//! and the largest chosen cap,
//! including the fallback values when the system memory read fails.
//! Why:
//! The settings screen shows all three numbers and must agree with the cache's own opening cap.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cache_budget.unit.test.ts
//! ```

/// Import the memory-cap helpers under test.
/// What:
///     `cache_budget` computes the automatic cap,
///     the split of a resident cap,
///     the chosen whole-MB cap,
///     and the largest chosen cap.
/// Why:
///     The tests drive those helpers directly with known RAM sizes and fallback answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use crate::cache_budget;

/// A whole-MB chosen size converts to bytes,
/// has a one-MB minimum,
/// and is not limited to `CAP_MAX`.
/// What:
///     `chosen_cap_converts_whole_megabytes_and_is_not_limited_to_cap_max` checks zero and small choices,
///     the 100 MB boundary,
///     and a larger choice above `CAP_MAX`.
/// Why:
///     A person may type any whole MB from one up to the device's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(chosenCap(0)).toBe(1 << 20); expect(chosenCap(1)).toBe(1 << 20); expect(chosenCap(250)).toBe(250 << 20);
/// ```
#[test]
fn chosen_cap_converts_whole_megabytes_and_is_not_limited_to_cap_max() {
    // What:     Check a zero MB choice clamps to the one-MB minimum.
    // Why:      The settings rule says the smallest chosen size is 1 MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(chosenCap(0)).toBe(1 << 20);
    // ```
    assert_eq!(cache_budget::chosen_cap(0), cache_budget::CAP_MIN);
    // What:     Check one MB is exactly 1 << 20 bytes.
    // Why:      MB has the same meaning as `CAP_MAX`'s 100.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(chosenCap(1)).toBe(1 << 20);
    // ```
    assert_eq!(cache_budget::chosen_cap(1), 1 << 20);
    // What:     Check 100 MB matches the existing maximum cap in bytes.
    // Why:      The automatic default's upper bound and a 100 MB choice must mean the same size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(chosenCap(100)).toBe(CAP_MAX);
    // ```
    assert_eq!(cache_budget::chosen_cap(100), cache_budget::CAP_MAX);
    // What:     Check a 250 MB choice is allowed and exceeds the automatic maximum.
    // Why:      A chosen size is not limited to `CAP_MAX`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(chosenCap(250)).toBe(250 << 20); expect(chosenCap(250) > CAP_MAX).toBe(true);
    // ```
    assert_eq!(cache_budget::chosen_cap(250), 250 << 20);
    assert!(cache_budget::chosen_cap(250) > cache_budget::CAP_MAX);
}

/// The automatic and largest caps follow device RAM and use today's fallback when the read fails.
/// What:
///     `automatic_and_largest_caps_follow_device_memory_and_fall_back_when_read_fails` feeds known RAM
///     totals and the failed-read case to the helpers,
///     then checks the live helpers stay in their valid range.
/// Why:
///     A failed system memory read must keep today's automatic cap and give the fallback memory as the largest choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(automaticCapFor(Some(2 << 30))).toBe(16 << 20);
/// expect(largestChosenCapFor(None)).toBe(FALLBACK_RAM_BYTES);
/// expect(automaticCap()).toBeLessThanOrEqual(CAP_MAX);
/// ```
#[test]
fn automatic_and_largest_caps_follow_device_memory_and_fall_back_when_read_fails() {
    // What:     Check a known small RAM total scales by 1/128 for the automatic cap.
    // Why:      The automatic rule is min(100 MB, total RAM / 128).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(automaticCapFor(Some(2n << 30n))).toBe(16 << 20);
    // ```
    assert_eq!(cache_budget::automatic_cap_for(Some(2 << 30)), 16 << 20);
    // What:     Check a large RAM total reaches the automatic maximum.
    // Why:      More than 100 MB times 128 still caps at 100 MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(automaticCapFor(Some(64n << 30n))).toBe(CAP_MAX);
    // ```
    assert_eq!(
        cache_budget::automatic_cap_for(Some(64 << 30)),
        cache_budget::CAP_MAX
    );
    // What:     Check a failed read keeps today's fallback automatic cap.
    // Why:      The brief says the automatic cap stays what it is today when the system does not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(automaticCapFor(None)).toBe(capFor(FALLBACK_RAM_BYTES));
    // ```
    assert_eq!(
        cache_budget::automatic_cap_for(None),
        cache_budget::cap_for(cache_budget::FALLBACK_RAM_BYTES)
    );
    // What:     Check the largest chosen cap is the device memory passed in.
    // Why:      The settings limit uses the device's total memory, not the automatic cap or `CAP_MAX`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(largestChosenCapFor(Some(12n << 30n))).toBe(12 << 30);
    // ```
    assert_eq!(
        cache_budget::largest_chosen_cap_for(Some(12 << 30)),
        12 << 30
    );
    // What:     Check a failed read makes the largest chosen cap the fallback memory.
    // Why:      The brief says the largest size is that fallback's memory when the system does not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(largestChosenCapFor(None)).toBe(FALLBACK_RAM_BYTES);
    // ```
    assert_eq!(
        cache_budget::largest_chosen_cap_for(None),
        cache_budget::FALLBACK_RAM_BYTES as usize
    );
    // What:     Check the live automatic helper stays within today's caps and matches `current`.
    // Why:      The app opens the cache with `current`, so the settings default must show the same cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(automaticCap()).toBe(current()[0]); expect(automaticCap()).toBeLessThanOrEqual(CAP_MAX);
    // ```
    let automatic: usize = cache_budget::automatic_cap();
    let (current_cap, _current_transient): (usize, usize) = cache_budget::current();
    assert_eq!(automatic, current_cap);
    assert!(automatic <= cache_budget::CAP_MAX);
    // What:     Check the live largest helper is at least one MB and not below the automatic cap.
    // Why:      A device that runs the player has at least the minimum choice and more memory than the automatic cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(largestChosenCap()).toBeGreaterThanOrEqual(CAP_MIN); expect(largestChosenCap() >= automaticCap()).toBe(true);
    // ```
    let largest: usize = cache_budget::largest_chosen_cap();
    assert!(largest >= cache_budget::CAP_MIN);
    assert!(largest >= automatic);
}

/// The transient budget for a chosen cap follows available memory and falls back to a quarter of the cap.
/// What:
///     `transient_for_cap_uses_available_memory_and_falls_back_to_a_quarter_cap` checks known RAM snapshots
///     and the live helper's lower bound.
/// Why:
///     A chosen limit must use the same transient sort rule as the automatic limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(transientForCapFor(16 << 20, Some((8n << 30n, 4n << 30n)))).toBe(1n << 30n);
/// expect(transientForCapFor(16 << 20, undefined)).toBe(4 << 20);
/// ```
#[test]
fn transient_for_cap_uses_available_memory_and_falls_back_to_a_quarter_cap() {
    // What:     Choose a cap and two RAM readings for the deterministic checks.
    // Why:      Explicit byte sizes isolate the helper from the host's changing free memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = 16 << 20; const total = 8n << 30n; const available = 4n << 30n;
    // ```
    let cap: usize = 16 << 20;
    let total: u64 = 8 << 30;
    let available: u64 = 4 << 30;
    // What:     Check the available-memory branch uses one quarter of available RAM.
    // Why:      The chosen cap must not change the documented spare-memory floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(transientForCapFor(cap, [total, available])).toBe(transientFor(cap, available));
    // ```
    assert_eq!(
        cache_budget::transient_for_cap_for(cap, Some((total, available))),
        cache_budget::transient_for(cap, available)
    );
    assert_eq!(
        cache_budget::transient_for_cap_for(cap, Some((total, available))),
        1 << 30
    );
    // What:     Check a failed RAM read uses one quarter of the chosen cap.
    // Why:      A device whose RAM query fails still gets a bounded transient budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(transientForCapFor(cap, undefined)).toBe(4 << 20);
    // ```
    assert_eq!(cache_budget::transient_for_cap_for(cap, None), cap / 4);
    // What:     Check the live helper never goes below the quarter-cap floor.
    // Why:      Available memory is outside the test's control, but the floor is fixed by the cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(transientForCap(cap)).toBeGreaterThanOrEqual(4 << 20);
    // ```
    assert!(cache_budget::transient_for_cap(cap) >= cap / 4);
}
