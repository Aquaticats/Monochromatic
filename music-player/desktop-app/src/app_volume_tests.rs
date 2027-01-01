//! Tests of the desktop app-volume rules:
//! stored fallbacks,
//! clamping and wording.

/// Import the names under test from the sibling module.
use super::{
    AppVolumeTarget,
    clamp_percent,
    stored_or_full,
    volume_text,
};
/// Import the full percentage for the expected values.
use truepeak_core::app_volume::FULL_APP_VOLUME;

/// A missing field and an explicit null both mean full volume without a warning.
#[test]
fn a_missing_value_is_full_volume() {
    assert_eq!(stored_or_full(None), FULL_APP_VOLUME);
    assert_eq!(
        stored_or_full(Some(&serde_json::Value::Null)),
        FULL_APP_VOLUME
    );
}

/// Every whole percentage in range loads unchanged and a value above full counts as full.
#[test]
fn whole_percentages_load_and_above_full_counts_as_full() {
    for percent in 0..=FULL_APP_VOLUME {
        let value = serde_json::Value::from(percent);
        assert_eq!(stored_or_full(Some(&value)), percent);
    }
    for above in [u64::from(FULL_APP_VOLUME) + 1, 150, 65_535] {
        let value = serde_json::Value::from(above);
        assert_eq!(stored_or_full(Some(&value)), FULL_APP_VOLUME);
    }
}

/// Strings,
/// booleans,
/// negatives and fractions are unreadable and count as full.
#[test]
fn unreadable_values_count_as_full_volume() {
    let mut object = serde_json::Map::new();
    object.insert("percent".to_owned(), serde_json::Value::from(40));
    for value in [
        serde_json::Value::String("40".to_owned()),
        serde_json::Value::Bool(true),
        serde_json::Value::from(-1),
        serde_json::Value::from(12.5),
        serde_json::Value::Array(vec![serde_json::Value::from(40)]),
        serde_json::Value::Object(object),
    ] {
        assert_eq!(stored_or_full(Some(&value)), FULL_APP_VOLUME, "{value}");
    }
}

/// Clamping holds signed values inside zero and full.
#[test]
fn clamping_holds_values_inside_the_slider_ends() {
    assert_eq!(clamp_percent(-15), 0);
    assert_eq!(clamp_percent(0), 0);
    assert_eq!(clamp_percent(40), 40);
    assert_eq!(clamp_percent(100), 100);
    assert_eq!(clamp_percent(140), FULL_APP_VOLUME);
}

/// The wording shows the silent sentence at zero and the percentage elsewhere.
#[test]
fn the_text_shows_silent_only_at_zero() {
    assert_eq!(volume_text(0), "0%, silent");
    assert_eq!(volume_text(1), "1%");
    assert_eq!(volume_text(40), "40%");
    assert_eq!(volume_text(100), "100%");
    assert_eq!(volume_text(140), "100%");
}

/// The shared target stores the cube gain and a clone sees a change made on another handle.
#[test]
fn the_shared_target_stores_and_updates_the_gain() {
    let target = AppVolumeTarget::full();
    assert_eq!(target.gain(), 1.0);
    let clone = target.clone();
    clone.set_percent(40);
    assert_eq!(
        target.gain().to_bits(),
        truepeak_core::app_volume::gain_of_app_volume(40).to_bits()
    );
    clone.set_percent(0);
    assert_eq!(clone.gain(), 0.0);
}
