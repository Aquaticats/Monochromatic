//! The ring producer's app-volume setting,
//! kept beside its own file.
//!
//! What:
//! `set_app_volume_percent` hands a Settings percentage to the app-volume stage.
//! Why:
//! the method is on the producer while the stage lives in a sibling file,
//! and keeping it here leaves `ring_producer.rs` within its code-line budget.

/// Import the producer whose method this block adds.
/// What:
///     `RingProducer` is the write end of the sample ring.
/// Why:
///     The `impl RingProducer` block names the type it extends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RingProducer } from "./ring_producer";
/// ```
use crate::RingProducer;

/// Methods of the producer that set the app's own volume.
impl RingProducer {
    /// What:
    ///     `pub fn set_app_volume_percent(&mut self, percent: u8)` stores the slider percentage for the samples that leave this producer.
    /// Why:
    ///     Settings sends every slider step here,
    ///     and the stage ramps briefly while sound plays or snaps before the first frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setAppVolumePercent(percent: number): void { this.appVolume.setPercent(percent, this.spec?.rate ?? 0); }
    /// ```
    pub fn set_app_volume_percent(
        &mut self,
        percent: u8,
    ) {
        // What:     `let rate = match self.spec { Some(spec) => spec.rate, None => 0 };` reads the stream rate when a track is loaded.
        // Why:      The short ramp length is a hundredth of a second of the stream's rate.
        let rate: u32 = match self.spec {
            Some(spec) => spec.rate,
            None => 0,
        };
        self.app_volume.set_percent(percent, rate);
    }

    /// What:
    ///     `pub fn app_volume_percent(&self) -> u8` reports the capped percentage the producer applies.
    /// Why:
    ///     Tests and logs read the setting the stage holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appVolumePercent(): number { return this.appVolume.percent(); }
    /// ```
    pub fn app_volume_percent(&self) -> u8 {
        return self.app_volume.percent();
    }
}
