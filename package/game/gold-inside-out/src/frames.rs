//! What:
//!     Watches how evenly the frames come.
//!     The automatic settings go by these numbers,
//!     the game's clock is evened out with them,
//!     and when the game closes they are told in a few plain lines,
//!     so that two computers can be compared.
//!     This file declares the parts and passes their names on;
//!     the parts build on each other in this order:
//!     `what_a_frame_is_timed_in`,
//!     `the_screen_beat_and_the_even_clock`,
//!     `what_the_game_records_while_it_runs`,
//!     `what_the_drawing_thread_measures`,
//!     `why_a_frame_came_late`,
//!     `what_is_told_when_the_game_closes`.
//! Why:
//!     Each part names what it holds,
//!     and the staying file keeps every path the rest of the game imports under:
//!     `crate::frames`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // frames/index.ts: re-export the timing types and helpers, declare the parts and the plugin.
//! ```

/// What:
///     `mod what_a_frame_is_timed_in;` declares the base part of the folder,
///     which holds the names and the numbers a frame's timing is told in.
/// Why:
///     Every other part reads frames with these types,
///     so it is the first file the folder is built on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_a_frame_is_timed_in';
/// ```
mod what_a_frame_is_timed_in;
/// What:
///     `mod the_screen_beat_and_the_even_clock;` declares the part that reads the screen's beat and evens the game's clock to it.
/// Why:
///     The report counts late frames in beats of the screen and the clock follows those beats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './the_screen_beat_and_the_even_clock';
/// ```
mod the_screen_beat_and_the_even_clock;
/// What:
///     `mod what_the_game_records_while_it_runs;` declares the part that keeps the frame log,
///     the notes and the computer's queues while the game runs.
/// Why:
///     The diagnosis and the end report both read what this part recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_the_game_records_while_it_runs';
/// ```
mod what_the_game_records_while_it_runs;
/// What:
///     `mod what_the_drawing_thread_measures;` declares the part that times the drawing thread's legs and the card's stages.
/// Why:
///     A frame's gap and the card's own times are measured on the drawing thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_the_drawing_thread_measures';
/// ```
mod what_the_drawing_thread_measures;
/// What:
///     `mod why_a_frame_came_late;` declares the part that tells why a frame came late and what the automatic settings read.
/// Why:
///     The report and the automatic picture size both need that diagnosis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './why_a_frame_came_late';
/// ```
mod why_a_frame_came_late;
/// What:
///     `mod what_is_told_when_the_game_closes;` declares the part that builds the end report and collects it on exit.
/// Why:
///     It is the last step of the frame timing and runs only when the game closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_is_told_when_the_game_closes';
/// ```
mod what_is_told_when_the_game_closes;

/// What:
///     `use crate::settings::SlowMotion;` brings `SlowMotion`,
///     the resource that marks a slow-motion test run.
/// Why:
///     The even clock is left out while slow motion is on,
///     because movement must follow the slowed game rather than the screen's beats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SlowMotion } from '../settings';
/// ```
use crate::settings::SlowMotion;
/// What:
///     `use bevy::app::{OnAppExitSystems, RunFixedMainLoopSystems};` brings the two system sets:
///     `OnAppExitSystems` holds the systems that read the exit message,
///     and `RunFixedMainLoopSystems` holds the sets before and after the fixed step.
/// Why:
///     The end report runs in the exit set,
///     and the rules timer wraps the fixed step in its two sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OnAppExitSystems, RunFixedMainLoopSystems } from '@bevy/app';
/// ```
use bevy::app::{OnAppExitSystems, RunFixedMainLoopSystems};
/// What:
///     `use bevy::core_pipeline::{Core2d, Core2dSystems, core_2d::main_opaque_pass_2d, core_2d::main_transparent_pass_2d};` brings the 2D drawing schedule and its stages,
///     including the two passes where the world's opaque and see-through things are drawn.
/// Why:
///     The early giving and the world and glow stamps run in that schedule around those two passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Core2d, Core2dSystems, mainOpaquePass2d, mainTransparentPass2d } from '@bevy/core_pipeline';
/// ```
use bevy::core_pipeline::{Core2d, Core2dSystems, core_2d::main_opaque_pass_2d, core_2d::main_transparent_pass_2d};
/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the plugin trait `Plugin` and the app `App`,
///     the function `default` for empty values,
///     the system set helpers `not` and `resource_exists`,
///     and the math and window types the systems use.
/// Why:
///     The plugin registers systems and resources with those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Plugin } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `use bevy::render::renderer::{RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue};` brings the graphics card as the renderer sees it,
///     the queue that receives its commands,
///     and the render graph schedule with its sets.
/// Why:
///     The card watch is made from the device and queue,
///     and its systems run in the render graph's begin,
///     render and finish sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderGraphSystems } from '@bevy/render/renderer';
/// import type { RenderDevice, RenderGraph, RenderQueue } from '@bevy/render/renderer';
/// ```
use bevy::render::renderer::{RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue};
/// What:
///     `prepare_windows` is the render system that prepares the window's pictures for the card.
/// Why:
///     The free-picture wait is placed around that system in the prepare-views set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepare_windows } from '@bevy/render/view/window';
/// ```
use bevy::render::view::window::prepare_windows;
/// What:
///     `use bevy::render::{ExtractSchedule, Render, RenderApp, RenderSystems};` brings the render app,
///     the render schedule with its sets,
///     the extract schedule,
///     and `Render` itself.
/// Why:
///     The drawing thread's systems are added to the render app's extract,
///     render and graph schedules in those sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExtractSchedule, Render, RenderApp, RenderSystems } from '@bevy/render';
/// ```
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderSystems};
/// What:
///     `use bevy::time::TimeSystems;` brings the system sets that update the game's clocks.
/// Why:
///     The frame begin reads the frame's start time before the clocks update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimeSystems } from '@bevy/time';
/// ```
use bevy::time::TimeSystems;
/// What:
///     `use std::time::Instant;` brings `Instant`,
///     a monotonic point in time.
/// Why:
///     The plugin records the moment it is built as the start of the even clock and of the drawing thread's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now(): milliseconds since start.
/// ```
use std::time::Instant;
/// What:
///     `use the_screen_beat_and_the_even_clock::*;` brings `Beat`,
///     `find_beat`,
///     `Even`,
///     `EvenClock` and `even_out` into this file.
/// Why:
///     The plugin adds `find_beat` and `even_out` to the first systems and creates the `Beat` and `EvenClock` resources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './the_screen_beat_and_the_even_clock';
/// ```
use the_screen_beat_and_the_even_clock::*;
/// What:
///     `use what_the_game_records_while_it_runs::*;` brings the frame log,
///     the notes,
///     the computer's queues,
///     the game's frame clock and the rules timer into this file.
/// Why:
///     The plugin adds those systems and resources,
///     and the tests read their names through `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_the_game_records_while_it_runs';
/// ```
use what_the_game_records_while_it_runs::*;
/// What:
///     `use what_the_drawing_thread_measures::*;` brings `Watch`,
///     `Drawn` and the systems of the drawing thread and the card's stamps into this file.
/// Why:
///     The plugin creates the card watch and adds every drawing-thread system to the render schedules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_the_drawing_thread_measures';
/// ```
use what_the_drawing_thread_measures::*;
/// What:
///     `use what_is_told_when_the_game_closes::*;` brings `Told`,
///     `tell`,
///     `Sizes` and `say` into this file.
/// Why:
///     The plugin adds `say` to the exit systems,
///     and the tests build a `Told` through `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './what_is_told_when_the_game_closes';
/// ```
use what_is_told_when_the_game_closes::*;
/// What:
///     `pub use what_a_frame_is_timed_in::{Frame, Leg, Part, Span, Stage, below, span, spent};` passes the public timing names on under the paths `crate::frames` had before the split.
/// Why:
///     The renderer,
///     the settings,
///     the tests and the command-line tools address them through this module's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Frame, Leg, Part, Span, Stage, below, span, spent } from './what_a_frame_is_timed_in';
/// ```
pub use what_a_frame_is_timed_in::{Frame, Leg, Part, Span, Stage, below, span, spent};
/// What:
///     `pub use the_screen_beat_and_the_even_clock::{Beat, Even};` passes `Beat` and `Even` on under the paths `crate::frames` had before the split.
/// Why:
///     The settings read `crate::frames::Beat`,
///     and the tests step `crate::frames::Even`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Beat, Even } from './the_screen_beat_and_the_even_clock';
/// ```
pub use the_screen_beat_and_the_even_clock::{Beat, Even};
/// What:
///     `pub use what_the_game_records_while_it_runs::{WAY, WAYS, note};` passes the chosen way,
///     its names and `note` on under the paths `crate::frames` had before the split.
/// Why:
///     The settings store `WAY` and write notes through `note`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WAY, WAYS, note } from './what_the_game_records_while_it_runs';
/// ```
pub use what_the_game_records_while_it_runs::{WAY, WAYS, note};
/// What:
///     `pub use what_the_drawing_thread_measures::Watch;` passes `Watch` on under the path `crate::frames::Watch` it had before the split.
/// Why:
///     The renderer's stages stamp their work through `Watch`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Watch } from './what_the_drawing_thread_measures';
/// ```
pub use what_the_drawing_thread_measures::Watch;
/// What:
///     `pub use why_a_frame_came_late::{Reading, Why, newest, reading, repeats, since};` passes the reading,
///     the repeated pictures,
///     the reason of a late frame and the two log readers on under the paths `crate::frames` had before the split.
/// Why:
///     The automatic settings read `Reading` and `since`,
///     the report says `Why`,
///     and the tests read `reading` and `repeats` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { newest, Reading, reading, repeats, since, Why } from './why_a_frame_came_late';
/// ```
pub use why_a_frame_came_late::{Reading, Why, newest, reading, repeats, since};
/// What:
///     `pub use what_is_told_when_the_game_closes::{Told, tell};` passes the session record and the report text on under the paths `crate::frames` had before the split.
/// Why:
///     The tests and any other caller address the report through this module's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { tell, Told } from './what_is_told_when_the_game_closes';
/// ```
pub use what_is_told_when_the_game_closes::{Told, tell};

/// What:
///     `FramesPlugin` is the Bevy plugin that adds the frame timing to the game:
///     it creates the frame clock,
///     the rules timer and the even clock,
///     adds the systems that begin and end frames and read the screen's beat,
///     and in the render app adds the drawing thread's systems and the card's timestamp watch.
/// Why:
///     The game adds one plugin and gets the whole measurement of its frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FramesPlugin implements Plugin {
///   build(app: App): void { /* add resources and systems */ }
///   finish(app: App): void { /* add the render app's systems */ }
/// }
/// ```
pub struct FramesPlugin;
/// What:
///     `impl Plugin for FramesPlugin` tells Bevy what to add in the game app and in the render app when the game adds this plugin.
/// Why:
///     The game's systems and the drawing thread's systems live in two different Bevy apps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Bevy's plugin interface: build(app) and finish(app).
/// ```
impl Plugin for FramesPlugin {
    /// What:
    ///     `build` inserts `Now`,
    ///     `RulesAt` and `EvenClock`,
    ///     creates `Beat`,
    ///     adds the frame begin,
    ///     beat search and even clock to the first systems before the clocks update,
    ///     adds `close_after` to the update,
    ///     adds the exit report and the end of the frame to the last systems,
    ///     and wraps the fixed step with the rules timer.
    /// Why:
    ///     Every frame must begin with fresh timers and end with its numbers written down before the report can read them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// app.insertResource(Now, RulesAt, EvenClock).initResource(Beat)
    ///   .addSystems(First, chain(begin, findBeat, evenOut).before(TimeSystems)) ...
    /// ```
    fn build(&self, app: &mut App) {
        let now = Instant::now();
        app.insert_resource(Now(Frame::default(), now))
            .insert_resource(RulesAt(now))
            .insert_resource(EvenClock(Even::default(), now))
            .init_resource::<Beat>()
            .add_systems(First, (begin, find_beat, even_out.run_if(not(resource_exists::<SlowMotion>))).chain().before(TimeSystems))
            .add_systems(Update, close_after)
            .add_systems(Last, (say.in_set(OnAppExitSystems), look_around, end).chain())
            .add_systems(RunFixedMainLoop, (rules_begin.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop), rules_end.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop)));
    }
    /// What:
    ///     `finish` adds the drawing thread's systems and the card's timestamp watch to the render app:
    ///     the watch when the card supports timestamps,
    ///     the sleeping computer-watching thread,
    ///     and the systems that take the game's frame,
    ///     mark its legs,
    ///     give the card its orders and read the card's stamps.
    /// Why:
    ///     The render app runs on its own thread and schedule,
    ///     so its systems can only be added when it exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const render = app.getSubApp(RenderApp); if (!render) return;
    /// // insert Watch, spawn watchTheComputer, insert Drawn and add the render schedules' systems
    /// ```
    fn finish(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        let watch = Watch::new(render.world().resource::<RenderDevice>(), render.world().resource::<RenderQueue>());
        if let Some(w) = watch {
            render.insert_resource(w);
        }
        let now = Instant::now();
        let _ = std::thread::Builder::new().name("watch".into()).spawn(watch_the_computer);
        render
            .insert_resource(Drawn { f: default(), done: now, mark: now, legs: default(), orders: 0.0, runs: false })
            .add_systems(ExtractSchedule, take)
            .add_systems(Render, (draw_begins.before(RenderSystems::ExtractCommands), wait_begins.before(prepare_windows).in_set(RenderSystems::PrepareViews), wait_ends.after(prepare_windows).in_set(RenderSystems::PrepareViews), shown.in_set(RenderSystems::PostCleanup)))
            .add_systems(RenderGraph, (watch_begins.in_set(RenderGraphSystems::Begin), (watch_ends, give).chain().after(RenderGraphSystems::Render).before(RenderGraphSystems::Submit), draw_ends.in_set(RenderGraphSystems::Finish)))
            .add_systems(
                Core2d,
                (give_early.before(main_opaque_pass_2d).in_set(Core2dSystems::Prepass), world_begins.before(main_opaque_pass_2d).in_set(Core2dSystems::MainPass), glow_begins.after(main_transparent_pass_2d).after(Core2dSystems::MainPass).before(Core2dSystems::EarlyPostProcess).before(Core2dSystems::PostProcess)),
            );
    }
}

/// What:
///     `mod tests` declares the unit tests of the frame timing in the sidecar file `frames_tests.rs`.
/// Why:
///     The tests of the report and the even clock live beside the code they test and run only under `cargo test`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // frames.test.ts
/// ```
#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
