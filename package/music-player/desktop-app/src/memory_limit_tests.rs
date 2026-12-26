//! Tests for the pure memory-limit rules in `memory_limit`.

use super::*;
use serde_json::Value;

/// What:
/// `LARGEST_FOR_TEST` is the device memory a pure test clamps against.
/// Why:
/// 16 GiB in whole MB keeps the expected steps clear of the test machine's own memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGEST_FOR_TEST = 16384;
/// ```
const LARGEST_FOR_TEST: usize = 16 * 1024;

/// Automatic says the automatic size and its device wording,
/// and a chosen size says only the size.
#[test]
fn the_supporting_line_states_automatic_or_the_chosen_size() {
    assert_eq!(
        supporting_line(None, 16),
        "Automatic, up to 16 MB on this device"
    );
    assert_eq!(supporting_line(Some(64), 16), "Up to 64 MB");
}

/// While Automatic holds the number shown is the automatic size;
/// a chosen size shows itself.
#[test]
fn the_shown_number_is_the_automatic_size_until_a_size_is_chosen() {
    assert_eq!(shown_megabytes(None, 16), 16);
    assert_eq!(shown_megabytes(Some(128), 16), 128);
}

/// Minus and plus walk the whole-MB powers of two in both directions and stop at the ends.
#[test]
fn the_buttons_step_between_powers_of_two() {
    assert_eq!(previous_power_of_two_megabytes(1), None);
    assert_eq!(previous_power_of_two_megabytes(2), Some(1));
    assert_eq!(previous_power_of_two_megabytes(3), Some(2));
    assert_eq!(previous_power_of_two_megabytes(100), Some(64));
    assert_eq!(previous_power_of_two_megabytes(128), Some(64));
    assert_eq!(next_power_of_two_megabytes(1, LARGEST_FOR_TEST), Some(2));
    assert_eq!(next_power_of_two_megabytes(3, LARGEST_FOR_TEST), Some(4));
    assert_eq!(
        next_power_of_two_megabytes(100, LARGEST_FOR_TEST),
        Some(128)
    );
    assert_eq!(
        next_power_of_two_megabytes(128, LARGEST_FOR_TEST),
        Some(256)
    );
    assert_eq!(
        next_power_of_two_megabytes(LARGEST_FOR_TEST, LARGEST_FOR_TEST),
        None
    );
    // A device whose memory is between two powers of two has no larger power that fits.
    assert_eq!(next_power_of_two_megabytes(8192, 12000), None);
    assert_eq!(next_power_of_two_megabytes(4096, 12000), Some(8192));
    assert_eq!(next_power_of_two_megabytes(usize::MAX, usize::MAX), None);
}

/// The accessible step is the distance to the next power of two,
/// falling back to the smaller one and then to one MB.
#[test]
fn the_accessible_step_follows_the_powers_of_two() {
    assert_eq!(step_megabytes(1, LARGEST_FOR_TEST), 1);
    assert_eq!(step_megabytes(16, LARGEST_FOR_TEST), 16);
    assert_eq!(step_megabytes(100, LARGEST_FOR_TEST), 28);
    assert_eq!(step_megabytes(LARGEST_FOR_TEST, LARGEST_FOR_TEST), 8192);
}

/// A typed number outside one MB to the device's memory becomes the nearest allowed size.
#[test]
fn a_typed_number_is_clamped_to_the_device_range() {
    assert_eq!(clamp_megabytes(0, LARGEST_FOR_TEST), 1);
    assert_eq!(clamp_megabytes(1, LARGEST_FOR_TEST), 1);
    assert_eq!(clamp_megabytes(500, LARGEST_FOR_TEST), 500);
    assert_eq!(
        clamp_megabytes(LARGEST_FOR_TEST, LARGEST_FOR_TEST),
        LARGEST_FOR_TEST
    );
    assert_eq!(
        clamp_megabytes(LARGEST_FOR_TEST + 99, LARGEST_FOR_TEST),
        LARGEST_FOR_TEST
    );
}

/// The button descriptions name the size each leads to and say when no step is left.
#[test]
fn the_button_descriptions_name_the_size_each_leads_to() {
    assert_eq!(decrease_description(128), "Smaller, to 64 megabytes");
    assert_eq!(
        increase_description(128, LARGEST_FOR_TEST),
        "Larger, to 256 megabytes"
    );
    assert_eq!(
        decrease_description(1),
        "Smaller, already at the smallest size"
    );
    assert_eq!(
        increase_description(LARGEST_FOR_TEST, LARGEST_FOR_TEST),
        "Larger, already at the largest size"
    );
}

/// The reset line says what it restores when a size is chosen and that it does nothing at Automatic.
#[test]
fn the_reset_line_states_what_the_reset_does() {
    assert_eq!(reset_line(None, 16), "Automatic is already in use");
    assert_eq!(
        reset_line(Some(64), 16),
        "Use the automatic limit, up to 16 MB on this device"
    );
}

/// The byte caps come from truepeak-core's `cache_budget` and match its whole-MB conversion.
#[test]
fn the_byte_caps_use_cache_budget() {
    assert_eq!(cap_bytes(Some(1)), cache_budget::chosen_cap(1));
    assert_eq!(cap_bytes(Some(128)), cache_budget::chosen_cap(128));
    assert_eq!(cap_bytes(None), cache_budget::automatic_cap());
    assert!(automatic_megabytes() >= 1);
    assert!(largest_megabytes() >= automatic_megabytes());
    let (cap, transient) = cap_and_transient(Some(64));
    assert_eq!(cap, cache_budget::chosen_cap(64));
    assert!(
        transient >= cap / 4,
        "the transient budget never falls below a quarter of the chosen cap"
    );
    assert_eq!(automatic_megabytes_from(16 << 20), 16);
    assert_eq!(automatic_megabytes_from(0), 1);
    assert_eq!(largest_megabytes_from(12 << 30), 12 * 1024);
}

/// A whole number inside the device's range is kept,
/// and a missing or explicit null is Automatic quietly.
#[test]
fn a_stored_size_inside_the_range_is_kept_and_missing_or_null_is_automatic() {
    for megabytes in [1, 16, 128, LARGEST_FOR_TEST] {
        assert_eq!(
            stored_or_automatic(Some(&Value::from(megabytes)), LARGEST_FOR_TEST),
            Some(megabytes)
        );
    }
    assert_eq!(stored_or_automatic(None, LARGEST_FOR_TEST), None);
    assert_eq!(
        stored_or_automatic(Some(&Value::Null), LARGEST_FOR_TEST),
        None
    );
}

/// Anything that is not a whole number from one MB to the device's memory is Automatic.
#[test]
fn a_corrupt_stored_size_is_automatic() {
    let corrupt = [
        Value::from(0_u64),
        Value::from(LARGEST_FOR_TEST as u64 + 1),
        Value::from(-12),
        Value::from(14.5),
        Value::from("14"),
        Value::from("abc"),
        Value::from(true),
        Value::Array(vec![Value::from(14)]),
    ];
    for value in &corrupt {
        assert_eq!(
            stored_or_automatic(Some(value), LARGEST_FOR_TEST),
            None,
            "{value}"
        );
    }
}
