//! The desktop app's own volume setting (D194):
//! its stored session field,
//! its whole-percentage limits and its visible wording.
//!
//! What:
//! `SESSION_KEY` names the session field beside the memory limit,
//! `stored_or_full` reads one stored value with full volume as its fallback,
//! `clamp_percent` holds a slider or key value inside its ends,
//! and `volume_text` writes the percentage Settings shows.
//! Why:
//! the session file,
//! the Settings row and the window tests all need the same whole-percentage rules,
//! and the shared gain rule stays in `truepeak_core::app_volume`.

/// Import the shared ownership and atomic types for the gain target handed to outputs.
/// What:
///     `Arc` shares the target between the engine and every open output;
///     `AtomicU32` stores the gain's `f32` bits without a lock.
/// Why:
///     A sound callback must read the current gain without a lock or allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics over a SharedArrayBuffer shared by every output.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicU32,
        Ordering,
    },
};

/// Import the full percentage and gain rule the shared crate defines.
/// What:
///     `FULL_APP_VOLUME` is the percentage at the right end of the slider;
///     `gain_of_app_volume` turns a percentage into the factor.
/// Why:
///     The desktop target stores the same gain both apps use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_APP_VOLUME, gainOfAppVolume } from "truepeak-core";
/// ```
use truepeak_core::app_volume::{
    FULL_APP_VOLUME,
    gain_of_app_volume,
};

/// What:
/// `SESSION_KEY` is the session file field that stores the app volume percentage.
/// Why:
/// loading reads the field by name so a corrupt value is reported with its key,
/// and the key sits beside `memory_limit_mb` in the session record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SESSION_KEY = "app_volume_percent";
/// ```
pub const SESSION_KEY: &str = "app_volume_percent";

/// What:
/// `VOLUME_LABEL` names the Settings row and the slider for assistive technology.
/// Why:
/// the title text and the screen-reader name come from one string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOLUME_LABEL = "Volume";
/// ```
pub const VOLUME_LABEL: &str = "Volume";

/// What:
/// `AppVolumeTarget` is the shared atomic that holds the gain of the app's own volume.
/// Why:
/// the engine owns one and hands a clone to every output that opens,
/// so a slider step is heard with the output's next block without a command queue or lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppVolumeTarget = { bits: SharedArrayBuffer };
/// ```
#[derive(Clone)]
pub struct AppVolumeTarget {
    /// What:
    /// `bits: Arc<AtomicU32>` holds the `f32` bits of the current gain.
    /// Why:
    /// outputs on other threads read the gain with one atomic load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bits: Int32Array; // over a SharedArrayBuffer
    /// ```
    bits: Arc<AtomicU32>,
}

/// Methods of the shared gain target.
impl AppVolumeTarget {
    /// What:
    /// `new` makes a target at `percent`.
    /// Why:
    /// an output opened now starts its stage at the kept gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(percent: number): AppVolumeTarget { return { bits: gainOfAppVolume(percent) }; }
    /// ```
    #[must_use]
    pub fn new(percent: u8) -> AppVolumeTarget {
        return AppVolumeTarget {
            bits: Arc::new(AtomicU32::new(gain_of_app_volume(percent).to_bits())),
        };
    }

    /// What:
    /// `full` makes a target at full volume.
    /// Why:
    /// tests and first-run outputs start with the unchanged sound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static full(): AppVolumeTarget { return AppVolumeTarget.new(FULL_APP_VOLUME); }
    /// ```
    #[must_use]
    pub fn full() -> AppVolumeTarget {
        return AppVolumeTarget::new(FULL_APP_VOLUME);
    }

    /// What:
    /// `set_percent` stores the gain of a whole slider percentage.
    /// Why:
    /// the Settings slider writes here and every open output sees it on its next block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPercent(percent: number): void { this.bits.store(gainOfAppVolume(percent)); }
    /// ```
    pub fn set_percent(
        &self,
        percent: u8,
    ) {
        self.bits
            .store(gain_of_app_volume(percent).to_bits(), Ordering::Relaxed);
    }

    /// What:
    /// `gain` reads the current linear gain.
    /// Why:
    /// a sound callback reads it once per block without a lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gain(): number { return this.bits.load(); }
    /// ```
    #[must_use]
    pub fn gain(&self) -> f32 {
        return f32::from_bits(self.bits.load(Ordering::Relaxed));
    }
}

/// What:
/// `stored_or_full` reads one session field:
/// a whole number from zero to full is that percentage,
/// a whole number above full counts as full,
/// and a missing field is full quietly;
/// anything else is logged and becomes full.
/// Why:
/// one unreadable field must never cost the other session settings,
/// and a file written before the setting existed still loads at full volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedOrFull(stored: JsonValue | undefined): number {
///   if (stored === undefined || stored === null) return FULL_APP_VOLUME;
///   if (typeof stored === "number" && Number.isInteger(stored) && stored >= 0) return Math.min(stored, FULL_APP_VOLUME);
///   console.warn(`app_volume_percent: ${stored} is not a whole percentage; using 100`);
///   return FULL_APP_VOLUME;
/// }
/// ```
pub fn stored_or_full(stored: Option<&serde_json::Value>) -> u8 {
    // What:     Answer full volume quietly when the file has no field.
    // Why:      An old session file has none and must load unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stored === undefined) return FULL_APP_VOLUME;
    // ```
    let Some(value) = stored else {
        return FULL_APP_VOLUME;
    };
    // What:     Treat an explicit null as full volume as quietly as a missing key.
    // Why:      Null is the natural way to write "not set".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === null) return FULL_APP_VOLUME;
    // ```
    if value.is_null() {
        return FULL_APP_VOLUME;
    }
    // What:     Read the stored JSON number as a non-negative whole number, if it is one.
    // Why:      Strings, booleans, fractions and negative numbers are unreadable values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = typeof value === "number" && Number.isInteger(value) && value >= 0 ? value : null;
    // ```
    if let Some(number) = value.as_u64() {
        // What:     Hold any whole number above full at full, then narrow to `u8`.
        // Why:      `u8` holds every percentage and the shared rule counts above full as full.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.min(number, FULL_APP_VOLUME);
        // ```
        let held: u64 = number.min(u64::from(FULL_APP_VOLUME));
        return u8::try_from(held).unwrap_or(FULL_APP_VOLUME);
    }
    // What:     Log the unreadable field with its key and value.
    // Why:      A person can find and fix the stored value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(`app_volume_percent is not a whole percentage; using 100`);
    // ```
    tracing::warn!(
        key = SESSION_KEY,
        %value,
        "the saved app volume is not a whole percentage; using full volume",
    );
    // What:     Answer full volume after the warning. Tail expression.
    // Why:      An unreadable value counts as 100%.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return FULL_APP_VOLUME;
    // ```
    return FULL_APP_VOLUME;
}

/// What:
/// `clamp_percent` holds a slider or key value between zero and full.
/// Why:
/// every pointer step and key press arrives as a signed integer and must stay a whole percentage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clampPercent(value: number): number { return Math.max(0, Math.min(value, FULL_APP_VOLUME)); }
/// ```
pub fn clamp_percent(value: i32) -> u8 {
    // What:     `value.clamp(0, i32::from(FULL_APP_VOLUME))` holds the number inside both ends.
    // Why:      A step past an end lands exactly on zero or full, and a signed value is narrowed safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = Math.max(0, Math.min(value, FULL_APP_VOLUME));
    // ```
    let held: i32 = value.clamp(0, i32::from(FULL_APP_VOLUME));
    return u8::try_from(held).unwrap_or(0);
}

/// What:
/// `volume_text` writes the percentage the Settings row shows:
/// `0%, silent` at zero and the whole percentage with a percent sign otherwise.
/// Why:
/// one wording keeps the row and the window tests the same,
/// and zero says out loud that the player is silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumeText(percent: number): string { const held = Math.min(percent, 100); return held === 0 ? "0%, silent" : `${held}%`; }
/// ```
pub fn volume_text(percent: u8) -> String {
    // What:     `percent.min(FULL_APP_VOLUME)` counts a value above full as full.
    // Why:      The text never shows more than the right end of the slider.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = Math.min(percent, FULL_APP_VOLUME);
    // ```
    let held: u8 = percent.min(FULL_APP_VOLUME);
    // What:     `if held == 0` returns the silent wording and ends the function.
    // Why:      Zero is the one value that says the player is silent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held === 0) return "0%, silent";
    // ```
    if held == 0 {
        return "0%, silent".to_owned();
    }
    // What:     `format!("{held}%")` writes the whole percentage with its sign. Tail expression.
    // Why:      Every other value is shown as the plain percentage text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${held}%`;
    // ```
    return format!("{held}%");
}

/// Unit tests of the app-volume setting rules,
/// in the sidecar file `app_volume_tests.rs`.
/// Role of the module:
/// the desktop app's own volume setting and its session field.
#[cfg(test)]
#[path = "app_volume_tests.rs"]
mod tests;
