//! Puts the parts of the game together,
//! for a computer and for a phone.
/// Import what the player asked for with `--gpu`.
/// What:
///     `Wanted` is the resource that holds part of a graphics card's name from `--gpu` or `WGPU_ADAPTER_NAME`,
///     or nothing when the player did not choose a card.
/// Why:
///     `app` hands it to `cards::prepare`,
///     which picks the card that has this in its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wanted } from './cards';
/// ```
use crate::cards::Wanted;
/// Import the rules of the game and the computer player.
/// What:
///     `RulesPlugin` is the Bevy plugin that adds the game's rules to an app,
///     and `bot` is the module of the computer player,
///     whose `BotPlugin` adds the systems that fly your plane for you.
/// Why:
///     `app` adds both so the game runs its rules and the computer can take the controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RulesPlugin, bot } from './game';
/// ```
use crate::game::{RulesPlugin, bot};
/// Import the drawing plugin and the picture quality.
/// What:
///     `DrawPlugin` is the Bevy plugin that adds the picture drawing systems,
///     and `Quality` is the record of what the player chose for the picture:
///     the land's size and which extras are on.
/// Why:
///     `app` adds `DrawPlugin` and stores the `Quality` value in the app's world,
///     where the settings and drawing code read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DrawPlugin, Quality } from './render';
/// import type { Quality } from './render';
/// ```
use crate::render::{DrawPlugin, Quality};
/// Import the two settings that other parts of the game read from the world.
/// What:
///     `Auto` says whether the computer flies your first plane too,
///     and `Full` says whether the window is full screen.
/// Why:
///     `app` inserts both as Bevy resources so the settings plugin can change them and the rest of the game can read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Auto, Full } from './settings';
/// ```
use crate::settings::{Auto, Full};
/// Import Bevy's schedule container and its single-threaded runner.
/// What:
///     `Schedules` is the collection of all of Bevy's schedules in one app or sub-app,
///     and `SingleThreadedExecutor` runs a schedule's systems one after the other on one thread.
///     The usual executor hands each system to whichever worker thread is free.
/// Why:
///     `OneAfterTheOther` swaps the executor of every schedule for the single-threaded one,
///     because the systems are short and waking a worker thread costs more than most of them need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Schedules, SingleThreadedExecutor } from '@bevy';
/// ```
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
/// Import Bevy's logging plugin.
/// What:
///     `LogPlugin` sets up Bevy's logging to the terminal,
///     including its filter and format.
/// Why:
///     `app` takes it as a parameter and passes it to `DefaultPlugins.set(log)`,
///     so the caller (main) decides how much is logged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LogPlugin } from '@bevy';
/// ```
use bevy::log::LogPlugin;
/// Import the names that Bevy's prelude offers to every program.
/// What:
///     The prelude is one `use bevy::prelude::*` line that brings in the common names.
///     `App` is the whole game application,
///     `Plugin` is the trait that adds behavior to an app,
///     `SubApp` is one of the app's parts such as the render world,
///     `Window` and `WindowPlugin` describe and configure the game window,
///     and `default()` builds a struct from its default values.
/// Why:
///     `app` and `OneAfterTheOther` use these names unqualified throughout the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Plugin, SubApp, Window, WindowPlugin, default } from '@bevy';
/// ```
use bevy::prelude::*;
/// Import Bevy's render app and render plugin.
/// What:
///     `RenderApp` is the name of the separate sub-app that sends orders to the graphics card,
///     and `RenderPlugin` is the plugin that creates it.
/// Why:
///     `app` builds a `RenderPlugin` with the graphics settings from `cards::prepare`,
///     and `OneAfterTheOther` finds the render sub-app by the `RenderApp` name to change its executor too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderApp, RenderPlugin } from '@bevy';
/// ```
use bevy::render::{RenderApp, RenderPlugin};
/// Import the settings that go into asking for a graphics device.
/// What:
///     `WgpuSettings` is the whole group of settings for the graphics library wgpu,
///     which Bevy uses to talk to the card.
///     `MemoryHints` hints how memory should be allocated,
///     and `MemoryHints::MemoryUsage` asks for small allocations.
///     `WgpuFeatures` lists optional graphics features,
///     `WgpuLimits` lists the sizes and counts a device may support,
///     and both have an `all()` or `default()` to take everything or the minimum.
/// Why:
///     `app` fills one `WgpuSettings` so graphics memory is taken in small pieces,
///     and in `plain` mode asks only for what every chip can do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MemoryHints, WgpuFeatures, WgpuLimits, WgpuSettings } from '@bevy';
/// ```
use bevy::render::settings::{MemoryHints, WgpuFeatures, WgpuLimits, WgpuSettings};

/// What:
///     `pub fn app` builds the whole game application:
///     it creates Bevy's `App`,
///     asks for a graphics card and its pictures,
///     and adds every plugin of the game.
///     `window` is the game window,
///     `quality` is what the player chose for the picture,
///     `full` and `auto` are the two settings that the settings plugin changes,
///     `wanted` is the card name the player asked for or nothing,
///     and `log` is Bevy's logging plugin.
/// Why:
///     `main` starts the game through this one function,
///     so the desktop and the phone build the same set of plugins in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function app(window: Window, quality: Quality, full: Full, auto: Auto, plain: boolean, wanted: Wanted, log: LogPlugin): App {
///   ...
/// }
/// ```
/// `plain`:
/// ask the graphics chip only for what every chip can do,
/// to try on a computer what a phone gets.
pub fn app(window: Window, quality: Quality, full: Full, auto: Auto, plain: bool, wanted: Wanted, log: LogPlugin) -> App {
    let mut app = App::new();
    // Take graphics memory in small pieces: big ones would stay half empty.
    let mut asked = WgpuSettings { memory_hints: MemoryHints::MemoryUsage, ..default() };
    if plain {
        asked.constrained_limits = Some(WgpuLimits::default());
        asked.disabled_features = Some(WgpuFeatures::all());
    }
    #[cfg(target_os = "linux")]
    let (creation, short) = crate::cards::prepare(asked, &wanted);
    #[cfg(not(target_os = "linux"))]
    let (creation, short) = {
        let _ = wanted;
        (asked.into(), false)
    };
    if short {
        app.insert_resource(crate::render::SmallPictures);
    }
    let graphics = RenderPlugin { render_creation: creation, ..default() };
    app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }).set(graphics).set(log))
        .insert_resource(quality)
        .insert_resource(full)
        .insert_resource(auto)
        .add_plugins((DrawPlugin, RulesPlugin, bot::BotPlugin, crate::show::ShowPlugin, crate::input::InputPlugin, crate::settings::SettingsPlugin, crate::frames::FramesPlugin, crate::ui::UiPlugin));
    crate::realtime::plug(&mut app);
    app.add_plugins(OneAfterTheOther);
    return app
}

/// What:
///     `struct OneAfterTheOther` is an empty marker type,
///     a struct with no fields that exists only to carry the plugin behavior in its `impl Plugin`.
/// Why:
///     Adding it to an app swaps every schedule's executor for the single-threaded one,
///     so short systems are not handed from one worker thread to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OneAfterTheOther implements Plugin {}
/// ```
/// Runs the systems of a frame one after the other on the thread that they belong to,
/// instead of handing each one to whichever thread is free.
/// They are short:
/// waking a sleeping thread takes longer than most of them need,
/// and on a busy computer a woken thread may have to wait for its turn,
/// once for every system.
/// The game
/// and the orders for the graphics card still run at the same time,
/// and big jobs still share their work.
struct OneAfterTheOther;
/// What:
///     `impl Plugin for OneAfterTheOther` tells Bevy what to do when the plugin is added:
///     `build` runs while the app is built and `finish` after all plugins are built.
///     Both are methods of the `Plugin` trait,
///     which is Rust's interface that a plugin type implements.
/// Why:
///     Bevy calls `finish` once every schedule exists,
///     which is the first moment at which the executors of all of them can be replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // OneAfterTheOther implements the Plugin interface.
/// ```
impl Plugin for OneAfterTheOther {
    /// What:
    ///     `fn build` is the first plugin hook,
    ///     called while Bevy adds the plugins to the app.
    /// Why:
    ///     Nothing has to be added here;
    ///     the schedules do not exist yet,
    ///     so the work waits for `finish`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// build(app: App): void {}
    /// ```
    fn build(&self, _: &mut App) {}
    /// What:
    ///     `fn finish` is the second plugin hook,
    ///     called once all plugins are built and the schedules exist.
    ///     It runs the closure `all` on the main app and on the render sub-app:
    ///     for every schedule it sets the executor to `SingleThreadedExecutor`.
    /// Why:
    ///     Every schedule of both worlds is swapped here to run its systems in order on one thread,
    ///     which avoids the cost of waking a thread for each short system.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(app: App): void {
    ///   for (const schedule of app.schedules) schedule.setExecutor(new SingleThreadedExecutor());
    ///   const render = app.getSubApp(RenderApp);
    ///   if (render) for (const schedule of render.schedules) schedule.setExecutor(new SingleThreadedExecutor());
    /// }
    /// ```
    fn finish(&self, app: &mut App) {
        let all = |sub_app: &mut SubApp| {
            for (_, s) in sub_app.world_mut().resource_mut::<Schedules>().iter_mut() {
                s.set_executor(SingleThreadedExecutor::new());
            }
        };
        all(app.main_mut());
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            all(render);
        }
    }
}

/// What:
///     `pub fn roomy` reads two numbers out of a copy of `/proc/meminfo`:
///     the total memory and the memory that is free to use right now.
///     It returns true when the phone has more than 5000 MB in all and more than 1500 MB available.
/// Why:
///     The full-size pictures take 360 MB,
///     and 620 MB for the moment in which they are unpacked,
///     so a phone with less than about 5 GB of memory gets them at half size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roomy(meminfo: string): boolean {
///   // parse MemTotal and MemAvailable in kB, divide by 1024 to get MB
///   return total > 5000 && (available === undefined || available > 1500);
/// }
/// ```
/// Is there room on a phone for the pictures at full size?
/// `meminfo` is what the system says in `/proc/meminfo`.
/// They take 360 MB,
/// and 620 for the moment in which they are unpacked.
pub fn roomy(meminfo: &str) -> bool {
    let mb = |name: &str| return meminfo.lines().find_map(|l| return l.strip_prefix(name)?.trim_start_matches(':').trim().strip_suffix("kB")?.trim().parse::<u64>().ok()).map(|kb| return kb / 1024);
    return mb("MemTotal").is_some_and(|all| return all > 5000) && mb("MemAvailable").is_none_or(|free| return free > 1500)
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `start.rs`,
///     and the `#[path]` attribute takes them from the separate file `start_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // start.test.ts beside start.ts
/// ```
#[cfg(test)]
#[path = "start_tests.rs"]
mod tests;
