//! What:
//!     The beat of the screen and the even clock made from it:
//!     the `Beat` resource holds how many milliseconds one picture of the screen lasts,
//!     `find_beat` reads it from the monitor,
//!     `Even` turns ragged frame times into even times the screen can show,
//!     and `even_out` sets the game's clock to those times.
//! Why:
//!     Movement that goes by the ragged times at which frames begin trembles,
//!     while the screen can only show whole beats.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The monitor's refresh beat and the clock step that snaps frames to it.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the resource handles `Res` and `ResMut`,
///     the query `Query`,
///     the window `Window`,
///     `With`,
///     and the `Resource` derive.
/// Why:
///     The two systems here are Bevy systems whose arguments are those handles,
///     and `Beat` and `EvenClock` are Bevy resources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Res, ResMut, Query, Window, With } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `TimeUpdateStrategy` tells Bevy how the time of the next update is chosen:
///     automatically from the clock,
///     or from a fixed instant the game hands it.
/// Why:
///     The even clock sets the game's update time to the even time so movement follows the screen's beats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimeUpdateStrategy } from '@bevy/time';
/// ```
use bevy::time::TimeUpdateStrategy;
/// What:
///     Four names about windows come from Bevy's window module:
///     `Monitor` is one screen the window may be on,
///     `OnMonitor` says which screen a window is on,
///     `PrimaryWindow` marks the main window,
///     and `PresentMode` says how the picture is handed to the screen,
///     where `Fifo` and `AutoVsync` wait for the screen's beat.
/// Why:
///     `find_beat` reads the refresh rate of the screen the main window is on,
///     and `even_out` only evens the clock when the screen waits for its beat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Monitor, OnMonitor, PresentMode, PrimaryWindow } from '@bevy/window';
/// ```
use bevy::window::{Monitor, OnMonitor, PresentMode, PrimaryWindow};
/// What:
///     `Instant` is a monotonic point in time,
///     and `Duration` is a length of time.
/// Why:
///     The even clock stores the moment the game began and hands Bevy that moment plus the even time as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() for Instant; a number of seconds for Duration.
/// ```
use std::time::{Duration, Instant};

/// Milliseconds between two pictures of the screen that the window is on.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Beat(/** How many milliseconds one beat of the screen lasts when the screen says. */pub Option<f32>);
/// What:
///     `find_beat` asks the monitor of the main window,
///     or the first monitor when the window does not say,
///     for its refresh rate and stores the time of one beat in milliseconds.
/// Why:
///     The report counts late frames and the automatic settings judge the card in beats of the screen,
///     and without a refresh rate above 20 Hz the screen is taken as not telling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findBeat(beat: Beat, monitors: Query<Monitor>, windows: Query<OnMonitor>): void {
///   const m = monitorOf(windows) ?? monitors[0];
///   if (m && m.refreshRateMillihertz > 20000) beat.ms = 1e6 / m.refreshRateMillihertz;
/// }
/// ```
pub(super) fn find_beat(mut beat: ResMut<Beat>, monitors: Query<&Monitor>, windows: Query<Option<&OnMonitor>, With<PrimaryWindow>>) {
    let on = windows.iter().next().flatten();
    if let Some(m) = on.and_then(|o| return monitors.get(o.0).ok()).or_else(|| return monitors.iter().next())
        && let Some(r) = m.refresh_rate_millihertz.filter(|r| return *r > 20_000)
    {
        beat.0 = Some(1e6 / r as f32);
    }
}

/// Turns the ragged times at which frames begin into the even ones at which the screen shows them.
/// The processor starts a frame a little early or late,
/// but the screen shows every picture for a
/// whole number of its beats.
/// Movement that goes by the ragged times trembles.
#[derive(Default, Debug)]
pub struct Even {
    /// The even time of the last picture,
    /// none before the first step.
    pub(super) at: Option<f64>,
    /// How far frames are from whole beats on average,
    /// in beats.
    off: f64,
}
/// What:
///     `impl Even` steps the even clock from one frame to the next.
/// Why:
///     Each frame must follow the screen's beat even though the processor starts it early or late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Even {
///   export function step(e: Even, now: number, beat: number): number;
/// }
/// ```
impl Even {
    /// `now` and `beat` in seconds.
    /// Gives the time to show.
    pub fn step(&mut self, now: f64, beat: f64) -> f64 {
        let Some(at) = self.at else {
            self.at = Some(now);
            return now;
        };
        let gone = (now - at) / beat;
        let whole = gone.round().max(1.0);
        let off = gone - whole;
        self.off += (off.abs().min(1.0) - self.off) * 0.04;
        // After a long wait, or when the screen does not keep to its beat, the plain time is right.
        let to = if gone > 12.0 || off.abs() > 1.6 || self.off > 0.22 {
            // Never back.
            now.max(at)
        } else {
            // The screen's beat is never quite the number it says: follow it slowly.
            at + (whole + off * 0.04) * beat
        };
        self.at = Some(to);
        return to
    }
}
/// What:
///     `EvenClock` is the even clock as a Bevy resource:
///     the `Even` state and the moment the game began.
/// Why:
///     The clock is created once with the app and stepped by a system every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EvenClock = { even: Even; start: number };
/// ```
#[derive(Resource)]
pub(super) struct EvenClock(/** The even time of the last picture. */pub(super) Even, /** When the game began. */pub(super) Instant);
/// What:
///     `even_out` sets the game's update time to the even time of this frame when the window waits for the screen's beat,
///     and puts the automatic strategy back when it does not.
/// Why:
///     Movement follows the screen's beat only when Bevy's clock goes by the even times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evenOut(e: EvenClock, beat: Beat, windows: Query<Window>, how: TimeUpdateStrategy): void {
///   const waits = windows[0]?.presentMode === Fifo || windows[0]?.presentMode === AutoVsync;
///   if (beat.ms === undefined || !waits) { how = Automatic; return; }
///   how = ManualInstant(e.start + e.even.step(e.start.elapsed(), beat.ms / 1000));
/// }
/// ```
pub(super) fn even_out(mut e: ResMut<EvenClock>, beat: Res<Beat>, windows: Query<&Window, With<PrimaryWindow>>, mut how: ResMut<TimeUpdateStrategy>) {
    let waits = windows.iter().next().is_some_and(|w| matches!(w.present_mode, PresentMode::Fifo | PresentMode::AutoVsync));
    let (Some(beat_ms), true) = (beat.0, waits) else {
        if matches!(*how, TimeUpdateStrategy::ManualInstant(_)) {
            *how = TimeUpdateStrategy::Automatic;
        }
        return;
    };
    let start = e.1;
    let to = e.0.step(start.elapsed().as_secs_f64(), beat_ms as f64 / 1000.0);
    *how = TimeUpdateStrategy::ManualInstant(start + Duration::from_secs_f64(to));
}
