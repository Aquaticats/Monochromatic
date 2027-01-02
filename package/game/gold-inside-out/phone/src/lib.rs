//! The Android app:
//! the same game,
//! started the way Android does it.
//!
//! What:
//!     The library that Android loads as the game's program.
//!     It builds the same window and game as the desktop program,
//!     adds the phone-only systems that keep the window the size of the screen,
//!     keep the screen on and write down what went wrong,
//!     and runs it.
//! Why:
//!     Android has no terminal for a person to read an error from,
//!     and its window size and screen timeout follow the phone rather than a desktop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // android entry module: build the game, add phone-only systems, run it
//! ```

/// What:
///     `bevy` is a game engine and app framework for Rust,
///     built as an entity-component-system:
///     data lives in components on entities,
///     and systems are plain functions that read and change them each frame.
///     `bevy::prelude::*` brings the most used names of the engine:
///     `App`,
///     `Window`,
///     `Query`,
///     `Res`,
///     `State`,
///     `MessageWriter` and the system schedule names.
/// Why:
///     This file starts a Bevy app with the game's plugin and adds systems to it,
///     so it needs the app and system types of the engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Window, Query, Res, State, MessageWriter } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `trouble` is the module in `phone/src/trouble.rs` that keeps what went wrong in a file on the phone,
///     so the next start can show it.
///     The `#[cfg(target_os = "android")]` attribute compiles this line and the module only for Android.
/// Why:
///     Only Android has no terminal,
///     so only there is a file needed for a failure to be seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.platform === 'android') {
///   const trouble = await import('./trouble');
/// }
/// ```
#[cfg(target_os = "android")]
mod trouble;

/// What:
///     `main` is where the Android app starts.
///     The attribute `#[bevy_main]` above it writes the entry symbol that Android's NativeActivity calls
///     and sets up the engine's startup glue.
///     It begins the trouble log on Android,
///     loads the settings with `gold_inside_out::settings::load`,
///     makes the window and the log plugin,
///     starts the game with `gold_inside_out::start::app`,
///     asks for small pictures on a phone with little memory,
///     adds the phone-only systems,
///     and runs the app.
/// Why:
///     Android starts a game as a native activity and not as a command line program,
///     so the game needs this entry point rather than the desktop `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {
///   trouble?.begin();
///   const game = startApp(window, quality, full, auto, false, Wanted.default(), log);
///   if (!roomy(readFileSync('/proc/meminfo', 'utf8'))) game.insertResource(SmallPictures);
///   game.addSystems(Update, [awake, trouble?.over]);
///   game.run();
/// }
/// ```
#[bevy_main]
fn main() {
    #[cfg(target_os = "android")]
    trouble::begin();
    let (quality, full, auto) = gold_inside_out::settings::load();
    let window = Window { title: "Gold Inside Out".into(), present_mode: bevy::window::PresentMode::Fifo, ..default() };
    let log = bevy::log::LogPlugin {
        #[cfg(target_os = "android")]
        custom_layer: trouble::layer,
        ..default()
    };
    let mut app = gold_inside_out::start::app(window, quality, full, auto, false, gold_inside_out::cards::Wanted::default(), log);
    if !gold_inside_out::start::roomy(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default()) {
        app.insert_resource(gold_inside_out::render::SmallPictures);
    }
    #[cfg(target_os = "android")]
    app.add_systems(Update, (awake.run_if(state_changed::<gold_inside_out::game::Mode>), trouble::over)).add_systems(First, whole_screen);
    app.run();
}

/// What:
///     Android tells of a new size when it likes.
///     The screen itself always knows.
///     `whole_screen` is a Bevy update system that reads the screen's width and height from `ANDROID_APP`
///     and sets every open window to that size when it is different,
///     and sends a `WindowResized` message so the picture follows.
/// Why:
///     After a rotation or a change of split screen the window would keep the old size,
///     and the picture would not fill the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeScreen(window: Query<[Entity, Window]>, out: MessageWriter<WindowResized>): void {
///   const screen = androidApp.nativeWindow();
///   if (screen.width > 0 && win.size !== screen.size) { win.setSize(screen); out.write(new WindowResized(win)); }
/// }
/// ```
#[cfg(target_os = "android")]
fn whole_screen(mut window: Query<(Entity, &mut Window)>, mut out: MessageWriter<bevy::window::WindowResized>) {
    let Some(screen) = bevy::android::ANDROID_APP.get().and_then(|a| return a.native_window()) else { return };
    let (w, h) = (screen.width().max(0) as u32, screen.height().max(0) as u32);
    for (e, mut win) in &mut window {
        if w > 0 && h > 0 && (win.physical_width(), win.physical_height()) != (w, h) {
            win.resolution.set_physical_resolution(w, h);
            out.write(bevy::window::WindowResized { window: e, width: win.width(), height: win.height() });
        }
    }
}

/// What:
///     The screen stays on in flight and in the shop,
///     where you may only watch,
///     and sleeps in the menus.
///     `awake` is a Bevy update system that reads the current `Mode` of the game
///     and sets the Android window flag `KEEP_SCREEN_ON` while the game is in `Mode::Fly` or `Mode::Shop`,
///     clearing it in every other mode.
/// Why:
///     You steer and watch the shop without touching the screen,
///     and the phone would otherwise turn the screen off after a short while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awake(mode: Res<State<Mode>>): void {
///   const on = mode.get() === Mode.Fly || mode.get() === Mode.Shop;
///   androidApp.setWindowFlags(on ? Flags.KEEP_SCREEN_ON : Flags.empty(), on ? Flags.empty() : Flags.KEEP_SCREEN_ON);
/// }
/// ```
#[cfg(target_os = "android")]
fn awake(mode: Res<State<gold_inside_out::game::Mode>>) {
    /// What:
    ///     `WindowManagerFlags` is the set of window flags of the Android activity crate,
    ///     which Bevy re-exports in `bevy::android`.
    ///     `KEEP_SCREEN_ON` stops the phone turning its screen off while it is set,
    ///     and `Flags` is a short alias for the type in this function.
    /// Why:
    ///     `awake` sets that one flag in flight and clears it in the menus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { WindowManagerFlags as Flags } from 'bevy/android';
    /// ```
    use bevy::android::android_activity::WindowManagerFlags as Flags;
    /// What:
    ///     `Mode` is the game's own enum of what the player is doing:
    ///     `Title`,
    ///     `Fly`,
    ///     `Shop`,
    ///     `Paused`,
    ///     `Won` and `Lost`.
    /// Why:
    ///     `awake` keeps the screen on only while flying or in the shop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { Mode } from 'gold-inside-out/game';
    /// ```
    use gold_inside_out::game::Mode;
    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    let (add, drop) = if matches!(mode.get(), Mode::Fly | Mode::Shop) { (Flags::KEEP_SCREEN_ON, Flags::empty()) } else { (Flags::empty(), Flags::KEEP_SCREEN_ON) };
    app.set_window_flags(add, drop);
}
