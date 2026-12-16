//! Computes the next frequency ceiling from one temperature sample.
//!
//! What The ACPI specification moves a cooling level each period by
//! `_TC1 * (current - previous) + _TC2 * (current - trip point)`,
//! so heating lowers the level and cooling raises it.
//! Why A level that reacted only to the distance from the trip point would swing around it,
//! because the sensor answers a frequency change one period late.

/// Millidegrees in one degree Celsius,
/// the unit Linux hwmon reports temperatures in.
use crate::target::MILLIDEGREES;

/// Milliseconds in one second,
/// which scales a per-second gain to a single period.
pub const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// Shortest polling period in milliseconds,
/// the lower end of the 100 to 250 ms the owner's accepted option names
/// (doc/decision/owner-answers-of-2026-12-15-on-the-cpu-temperature-target-and-its-control-law.md).
pub const MIN_PERIOD_MS: u64 = 100;

/// Longest polling period in milliseconds,
/// the upper end of the same owner interval.
pub const MAX_PERIOD_MS: u64 = 250;

/// Default gain on the distance from the aim,
/// in kilohertz per degree Celsius per second.
///
/// Measured on a Ryzen 9 7950X over three hours of real work on 2026-12-15:
/// while the law held the ceiling for ten seconds or more,
/// the temperature mostly stayed within a degree of where it rested,
/// and it never ran past a target of 85 degrees by more than 1.4
/// or for longer than 1.1 seconds
/// (doc/research/linux-cpu-temperature-target.md,
/// "Trial of the ACPI law on the workstation").
/// It is three times the gain the `cputemp` daemon uses on the same sensor.
pub const DEFAULT_ERROR_GAIN: u64 = 60_000;

/// Default gain on the change since the previous reading,
/// in kilohertz per degree Celsius,
/// the same size as [`DEFAULT_ERROR_GAIN`] and measured with it.
pub const DEFAULT_RATE_GAIN: u64 = 60_000;

/// Default delay between passes in milliseconds,
/// chosen inside the 100 to 250 ms the owner named.
pub const DEFAULT_PERIOD_MS: u64 = 200;

/// Default headroom under the target in whole degrees Celsius,
/// which kept the same three hours of real work at or under the target in 99.9% of readings.
pub const DEFAULT_HEADROOM_DEGREES: u16 = 1;

/// What The frequency interval a ceiling is kept in,
/// in kilohertz.
/// Why Linux policies report their own floor and hardware maximum,
/// so the law needs both ends before it can clamp a result.
/// TypeScript pseudocode
/// ```ts
/// type FrequencyRange = { floor: number; maximum: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct FrequencyRange {
    /// Lowest frequency the controller may request.
    pub floor: u64,
    /// Highest frequency any policy reports,
    /// which releases every policy.
    pub maximum: u64,
}

/// What The tuning values and the period of the passive cooling law.
/// Why The owner keeps both gains adjustable,
/// so they can be found from recorded responses to real work.
/// TypeScript pseudocode
/// ```ts
/// type Law = { periodMs: number; errorGain: number; rateGain: number };
/// ```
pub struct Law {
    /// Time between passes in milliseconds.
    pub period_ms: u64,
    /// Kilohertz per degree Celsius per second,
    /// applied to the distance from the aim.
    pub error_gain: u64,
    /// Kilohertz per degree Celsius,
    /// applied to the change since the previous reading.
    pub rate_gain: u64,
}

/// What One pass's inputs to the law.
/// Why Keeping the inputs in one value lets a test call the law directly,
/// and stops the arithmetic from reaching for the service's state.
/// TypeScript pseudocode
/// ```ts
/// type Pass = { previousCeiling: number; previousSample?: number; sample: number;
///   aim: number; running?: number; range: FrequencyRange; elapsedMs?: number };
/// ```
pub struct Pass {
    /// Ceiling the previous pass left,
    /// in kilohertz.
    pub previous_ceiling: u64,
    /// Reading of the previous pass in millidegrees,
    /// or none after a gap or `off`.
    pub previous_sample: Option<i32>,
    /// Reading of this pass in millidegrees.
    pub sample: i32,
    /// Temperature the law aims at in millidegrees,
    /// which is the target less the headroom.
    pub aim: i32,
    /// Highest frequency the policies reported over this pass and the one before in kilohertz,
    /// or none unless both reported one.
    pub running: Option<u64>,
    /// Interval the result is kept in.
    pub range: FrequencyRange,
    /// Time that really passed since the previous pass in milliseconds,
    /// or none when the law should use its configured period.
    pub elapsed_ms: Option<u64>,
}

/// What A method on a struct groups the arithmetic with the values it needs.
/// `i128` holds a signed 128-bit integer,
/// wider than the `i64` that would wrap a large tuning value times a large error.
/// Why A ceiling in kilohertz times a gain times a temperature stays a number even
/// when an operator passes a nonsensical gain,
/// because every product saturates at `i128`'s ends instead of wrapping.
///
/// TypeScript pseudocode
/// ```ts
/// class Law {
///   nextCeiling(pass: Pass): number {
///     const periodMs = pass.elapsedMs ?? this.periodMs;
///     const change = this.errorGain * periodMs / 1000 * (pass.aim - pass.sample) / 1000
///       - this.rateGain * (pass.sample - (pass.previousSample ?? pass.sample)) / 1000;
///     const base = change < 0 && pass.running !== undefined
///       && pass.running > pass.range.floor && pass.running < pass.previousCeiling
///       ? pass.running : pass.previousCeiling;
///     return Math.min(Math.max(base + change, pass.range.floor), pass.range.maximum);
///   }
/// }
/// ```
impl Law {
    /// Move the ceiling by one period of the law and keep it in range.
    pub fn next_ceiling(
        &self,
        pass: Pass,
    ) -> u64 {
        // Name the inputs once so the terms below read as equations.
        let Pass {
            previous_ceiling,
            previous_sample,
            sample,
            aim,
            running,
            range,
            elapsed_ms,
        } = pass;
        // Distance from the aim: positive means the reading is cooler than the aim.
        let error = i128::from(aim) - i128::from(sample);
        // Change since the previous reading: positive means heating.
        let rise = match previous_sample {
            Some(previous) => i128::from(sample) - i128::from(previous),
            None => 0,
        };
        // What
        // `match` opens an optional measured period or falls back to the
        // configured one. A service pass takes time on top of its sleep.
        // Why
        // The error gain is per second, so it must scale by the time that
        // really passed between passes.
        // TypeScript pseudocode
        // const periodMs = pass.elapsedMs ?? this.periodMs;
        let period_ms = match elapsed_ms {
            Some(elapsed) => elapsed,
            None => self.period_ms,
        };
        // What
        // `saturating_mul` and `saturating_sub` stop at the widest value instead
        // of wrapping, which a release build would otherwise do silently.
        // Why
        // The gains come from the command line, so their size is not ours to bound.
        // Kilohertz for the distance from the aim over one period.
        let error_term = i128::from(self.error_gain)
            .saturating_mul(i128::from(period_ms))
            .saturating_mul(error)
            / (i128::from(MILLIDEGREES) * i128::from(MILLISECONDS_PER_SECOND));
        // Kilohertz for the change since the previous reading.
        let rate_term = i128::from(self.rate_gain).saturating_mul(rise) / i128::from(MILLIDEGREES);
        // What
        // A negative change is a cut: the ceiling must come down.
        // Why
        // Positive means the ceiling may rise, and the rate term alone can ask
        // for either direction even while the reading sits on the aim.
        let change = error_term.saturating_sub(rate_term);
        // What
        // The measured state replaces the ceiling as the cut's starting point
        // while the ceiling is above the frequency busy cores run at, and only
        // when the law asks for a cut.
        // Why
        // A cut taken from the ceiling left nothing to constrain whenever the
        // ceiling stayed over the frequency the workload already used. A policy
        // sitting at its floor would cross the whole range in one step, so a
        // reading at or under the floor leaves the ceiling as the starting point.
        // A raise must keep the ceiling as its base, or a busy core under the
        // ceiling would pull the cap down while the reading is cooler than the aim.
        let base = match running {
            Some(frequency)
                if change < 0 && frequency > range.floor && frequency < previous_ceiling =>
            {
                frequency
            }
            _ => previous_ceiling,
        };
        let moved = i128::from(base).saturating_add(change);
        // Clamp the result between the floor and the maximum. If a caller gives
        // a floor above the maximum, the maximum wins because it is applied
        // last; the policy scan refuses such a range.
        let bounded = moved
            .max(i128::from(range.floor))
            .min(i128::from(range.maximum));
        // Both ends are unsigned, so the clamped value converts without loss.
        return u64::try_from(bounded).unwrap_or(range.maximum);
    }
}
