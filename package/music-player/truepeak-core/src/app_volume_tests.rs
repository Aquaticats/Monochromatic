//! Tests of the app-volume gain rule:
//! its ends,
//! its monotonic rise and its clamp above full.

/// Imports the two names under test from the module under test.
/// What:
///     `FULL_APP_VOLUME` and `gain_of_app_volume` live in `app_volume`.
/// Why:
///     This test module is a child of the crate root,
///     so it names the module explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_APP_VOLUME, gainOfAppVolume } from "./app_volume";
/// ```
use crate::app_volume::{
    FULL_APP_VOLUME,
    gain_of_app_volume,
};

/// Full volume gives exactly one,
/// so samples pass through unchanged.
#[test]
fn full_volume_is_exactly_one() {
    assert_eq!(gain_of_app_volume(FULL_APP_VOLUME), 1.0_f32);
}

/// Zero volume gives exactly zero,
/// so the output is silent.
#[test]
fn zero_volume_is_exactly_zero() {
    assert_eq!(gain_of_app_volume(0), 0.0_f32);
}

/// Every whole percentage is louder than the one before it.
#[test]
fn every_percentage_is_louder_than_the_one_before() {
    let mut previous = gain_of_app_volume(0);
    for percent in 1..=FULL_APP_VOLUME {
        let gain = gain_of_app_volume(percent);
        assert!(
            gain > previous,
            "percentage {percent} gave {gain}, not louder than {previous}"
        );
        previous = gain;
    }
}

/// A percentage above full counts as full,
/// so no caller can amplify past unity.
#[test]
fn a_percentage_above_full_counts_as_full() {
    for percent in [FULL_APP_VOLUME + 1, 150, u8::MAX] {
        assert_eq!(
            gain_of_app_volume(percent),
            gain_of_app_volume(FULL_APP_VOLUME),
            "percentage {percent}"
        );
    }
}
