//! How strongly the app plays for a percentage of its own volume slider.

/// What:
///     `FULL_APP_VOLUME: u8` is the percentage at the right end of the slider
///     (`u8` holds 0 to 255,
///     its siblings `u16` and `u32` more than a percentage needs).
/// Why:
///     Both apps start with it,
///     and a kept value over it counts as it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FULL_APP_VOLUME = 100;
/// ```
pub const FULL_APP_VOLUME: u8 = 100;

/// What:
///     `gain_of_app_volume` turns a percentage into the factor every sample is multiplied by:
///     the third power of the part it is of the whole.
/// Why:
///     Ears hear ratios,
///     so an even factor would put nearly all of the change into the lowest part of the slider.
///     100 gives exactly 1 and 0 exactly 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gainOfAppVolume(percent: number): number { const part = Math.min(percent, 100) / 100; return part ** 3; }
/// ```
#[must_use]
pub fn gain_of_app_volume(percent: u8) -> f32 {
    // `f32::from` widens the whole number without losing anything.
    let part = f32::from(percent.min(FULL_APP_VOLUME)) / f32::from(FULL_APP_VOLUME);
    return part * part * part;
}
