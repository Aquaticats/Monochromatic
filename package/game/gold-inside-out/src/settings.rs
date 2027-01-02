//! What the player chose for the picture,
//! kept in a small text file between games.
//!
//! What:
//!     The settings plugin of the game:
//!     it reads and writes the settings file,
//!     handles the full screen key,
//!     adjusts the picture size and extras to the speed of the computer,
//!     and holds the compare mode that cycles through four ways of drawing.
//! Why:
//!     The player's choices must survive between games,
//!     and on a slow card the game has to keep its frames coming on time by itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // SettingsPlugin adds fullKey, fullScreen, keepPace, compare and save systems
//! ```
/// Import the frame statistics that the automatic settings and the compare mode read and write.
/// What:
///     `self` imports the module itself so its functions are called as `frames::since` and so on,
///     and `Reading` is the record of how the last frames went:
///     how many there were,
///     the share that came late and whether the card told its own time.
/// Why:
///     `keep_pace` asks `frames::since` how the last second went and reports changes with `frames::note`,
///     and `compare` stores the way being tried in `frames::WAY`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as frames from './frames';
/// import type { Reading } from './frames';
/// ```
use crate::frames::{self, Reading};
/// Import the game's top-level mode.
/// What:
///     `Mode` is the enum of what the game is doing at the moment,
///     such as flying a game or showing a menu.
/// Why:
///     `compare` only cycles through the four ways of drawing while the mode is `Mode::Fly`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Mode } from './game';
/// ```
use crate::game::Mode;
/// Import the picture settings and the helpers around them.
/// What:
///     `Quality` is the record of what the player chose for the picture:
///     the land's scale,
///     whether it is automatic,
///     and the want setting of each extra.
///     `Want` is the enum for an extra that is on,
///     off or left to the game.
///     `Extras` holds how much of each extra is shown right now and the order they come in.
///     `between_bars` gives the inside of the window after the black bars that keep the picture's shape.
/// Why:
///     `load` and `read` return a `Quality`,
///     `write` and `save` store one,
///     `keep_pace` adjusts the scale and `Extras` to the frame pace,
///     and `compare` tries all ways of drawing through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Extras, Quality, Want, betweenBars } from './render';
/// ```
use crate::render::{Extras, Quality, Want, between_bars};
/// Import the names that Bevy's prelude offers to every program.
/// What:
///     Here the prelude brings `App`,
///     `Plugin`,
///     `Resource`,
///     `Res`,
///     `ResMut`,
///     `Local`,
///     `Query`,
///     `With`,
///     `ButtonInput`,
///     `KeyCode`,
///     `Window`,
///     `Update`,
///     `resource_changed`,
///     `resource_exists`,
///     `not`,
///     `State`,
///     and `default`.
/// Why:
///     The whole file is a Bevy plugin made of systems that take and change resources and windows through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Plugin, Resource, Res, ResMut, Local, Query, With, ButtonInput, KeyCode, Window, Update } from '@bevy';
/// ```
use bevy::prelude::*;
/// Import Bevy's real-time clock.
/// What:
///     `Real` is the time resource that measures real seconds since the game began,
///     as opposed to the game's own clock that pauses and slows.
/// Why:
///     `keep_pace` and `compare` measure the passing seconds with the real clock,
///     because frame timing must not pause with the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now()-based elapsed seconds from Bevy
/// ```
use bevy::time::Real;
/// Import the window types that the full screen setting changes.
/// What:
///     `MonitorSelection` chooses which screen a full screen window fills,
///     `PrimaryWindow` marks the game's main window in queries,
///     and `WindowMode` is the choice between windowed and full screen.
/// Why:
///     `full_screen` sets the primary window's mode from `Full` using these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MonitorSelection, PrimaryWindow, WindowMode } from '@bevy';
/// ```
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
/// Import the owned file path type.
/// What:
///     `PathBuf` is an owned,
///     growable file path,
///     the sibling of `&Path`,
///     which is a borrowed view of one.
/// Why:
///     `file` builds the settings file's path and returns it,
///     so it has to own the string rather than borrow a temporary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `pub struct Full` is a Bevy resource with one boolean that says whether the window is full screen.
/// Why:
///     The F11 key toggles it,
///     `full_screen` applies it to the window and the settings file stores it as "full screen = on" or "off".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Full = { value: boolean };
/// ```
/// Full screen or a window.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Full(/** Whether the window fills the screen. */ pub bool);

/// What:
///     `pub struct Auto` is a Bevy resource with one boolean that says whether the computer flies your first plane too.
/// Why:
///     The settings menu changes it and the settings file stores it as "computer flies = on" or "off".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Auto = { value: boolean };
/// ```
/// The computer flies your first plane too.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Auto(/** Whether the computer flies your plane. */ pub bool);

/// What:
///     `pub struct SlowMotion` is an empty Bevy resource whose presence tells the plugin that frames are not drawn at their real pace.
/// Why:
///     When the film is made,
///     frames are stepped one at a time,
///     so the automatic settings must not judge the card by that pace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A marker resource: present or absent.
/// ```
/// Present when frames are not drawn at their real pace,
/// as when a film is made.
#[derive(Resource)]
pub struct SlowMotion;

/// What:
///     `pub struct SettingsPlugin` is the empty marker type of the settings plugin.
/// Why:
///     `app` adds it so the settings systems run in the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SettingsPlugin implements Plugin {}
/// ```
pub struct SettingsPlugin;
/// What:
///     `impl Plugin for SettingsPlugin` registers the settings systems with the Bevy app:
///     `full_key` on every update,
///     `full_screen` when `Full` changed,
///     `keep_pace` when the game is not in slow motion or compare mode,
///     `compare` when the `Compare` resource exists,
///     and `save` at the end,
///     all chained so they run in that order.
/// Why:
///     Chaining them makes each system see the changes that the ones before it made in the same frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SettingsPlugin.build registers the systems in a chain
/// ```
impl Plugin for SettingsPlugin {
    /// What:
    ///     `fn build` adds the systems of the settings plugin to the `Update` schedule in one chain.
    /// Why:
    ///     Every frame the plugin checks the F11 key,
    ///     applies a full screen change,
    ///     adjusts the pace,
    ///     runs the compare cycle if it is on,
    ///     and saves any change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// build(app: App): void {
    ///   app.addSystems(Update, [fullKey, fullScreen, keepPace, compare, save]);
    /// }
    /// ```
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (full_key, full_screen.run_if(resource_changed::<Full>), keep_pace.run_if(not(resource_exists::<SlowMotion>)).run_if(not(resource_exists::<Compare>)), compare.run_if(resource_exists::<Compare>), save).chain());
    }
}

/// What:
///     `fn file` on Android returns the path of `settings.txt` inside the app's own private storage folder,
///     or nothing when Android does not give the game one.
/// Why:
///     Android gives each app a folder of its own and does not use the desktop configuration folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function file(_folder: string): string | null {
///   return androidApp.internalDataPath?.() + '/settings.txt' ?? null;
/// }
/// ```
/// Android gives each app a folder of its own.
#[cfg(target_os = "android")]
fn file(_: &str) -> Option<PathBuf> {
    Some(bevy::android::ANDROID_APP.get()?.internal_data_path()?.join("settings.txt"))
}
/// What:
///     `fn file` on every other system builds the path of `settings.txt` inside the folder `folder` under the user's configuration directory:
///     `XDG_CONFIG_HOME` when it holds an absolute path,
///     otherwise `HOME/.config`.
///     It returns nothing when neither variable gives a home folder.
/// Why:
///     The settings live in `~/.config/gold-inside-out/settings.txt`,
///     and `save`,
///     `load` and the game's own settings menu all find them through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function file(folder: string): string | null {
///   const base = path.join(process.env.HOME ?? '', '.config');
///   return path.join(base, folder, 'settings.txt');
/// }
/// ```
#[cfg(not(target_os = "android"))]
fn file(folder: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| return p.is_absolute()).or_else(|| return Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    return Some(base.join(folder).join("settings.txt"))
}

/// What:
///     `const FOLDER: &str` is the name of the folder under the configuration directory where the game keeps its settings,
///     which is `gold-inside-out`.
///     `&str` is a borrowed text slice,
///     the sibling of the owned `String`.
/// Why:
///     `save` writes into this folder,
///     and `load` looks in this folder first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER = 'gold-inside-out';
/// ```
const FOLDER: &str = "gold-inside-out";
/// What:
///     `const OLD_FOLDER: &str` is the game's first name,
///     `skylock`.
///     `&str` is a borrowed text slice,
///     the sibling of `String`.
/// Why:
///     Settings from the old name still count until something is chosen anew,
///     and `load` tries this folder after the current one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_FOLDER = 'skylock';
/// ```
/// The game's first name.
/// What was chosen then still holds,
/// until something is chosen anew.
const OLD_FOLDER: &str = "skylock";

/// What:
///     `pub fn load() -> (Quality, Full, Auto)` reads the settings file of the first folder that has one,
///     the current name first and the old name next,
///     and returns the three settings it holds.
///     It returns the defaults when there is no readable file.
/// Why:
///     The game starts with the player's last choices,
///     and the old folder keeps settings from the game's earlier name working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function load(): [Quality, Full, Auto] {
///   for (const folder of [FOLDER, OLD_FOLDER]) {
///     try { return read(fs.readFileSync(file(folder)!, 'utf8')); } catch {}
///   }
///   return defaults();
/// }
/// ```
pub fn load() -> (Quality, Full, Auto) {
    return [FOLDER, OLD_FOLDER].iter().find_map(|f| return std::fs::read_to_string(file(f)?).ok()).map_or_else(Default::default, |s| return read(&s))
}

/// What:
///     `pub fn read(text: &str) -> (Quality, Full, Auto)` parses the text of a settings file:
///     each line of the form `key = value` is matched to a setting,
///     and unknown lines and odd values are passed over.
///     A file without `NOW` as its version line is read as an old file where "on" means what everybody had rather than a choice.
/// Why:
///     `load` hands the file's text to this function,
///     and the tests check it with small texts of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(text: string): [Quality, Full, Auto] { ... }
/// ```
/// Unknown lines and odd values are passed over.
pub fn read(text: &str) -> (Quality, Full, Auto) {
    // Before there was "auto", "on" was what everybody had, not what somebody chose.
    let old = !text.lines().any(|l| return l.trim() == NOW);
    let want = |v: &str, or: Want| match v {
        "on" if !old => return Want::On,
        "off" => return Want::Off,
        "auto" => return Want::Auto,
        _ => return or,
    };
    let (mut q, mut f, mut a) = (Quality::default(), Full::default(), Auto::default());
    for line in text.lines() {
        let Some((left, right)) = line.split_once('=') else { continue };
        let (k, v) = (left.trim(), right.trim());
        let on = v == "on";
        match k {
            "size" if v == "auto" => (q.auto, q.scale) = (true, Quality::default().scale),
            "size" => {
                if let Some(s) = v.parse::<f32>().ok().filter(|s| return (0.2..=2.0).contains(s)) {
                    (q.auto, q.scale) = (false, s);
                }
            }
            "reflections" => q.reflections = want(v, q.reflections),
            "smooth edges" => q.smooth_edges = on,
            "steady ground" => q.steady = on,
            "glow" => q.glow = want(v, q.glow),
            "full screen" => f.0 = on,
            "computer flies" => a.0 = on,
            _ => {}
        }
    }
    return (q, f, a)
}

/// What:
///     `const NOW: &str` is the first line of the settings file under the current format,
///     `version = 2`.
///     `&str` is a borrowed text slice,
///     the sibling of `String`.
/// Why:
///     `read` looks for it to tell a new file from an old one,
///     and `write` starts every file with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOW = 'version = 2';
/// ```
/// The first line of the file,
/// since extras can be left to the game.
const NOW: &str = "version = 2";

/// What:
///     `pub fn write(q: &Quality, f: &Full, a: &Auto) -> String` turns the three settings into the text of a settings file,
///     one `key = value` line per setting,
///     with the version line first.
/// Why:
///     `save` writes what this returns to disk,
///     and the tests compare its text with what `read` expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write(q: Quality, f: Full, a: Auto): string {
///   return `version = 2\nsize = ...\n...`;
/// }
/// ```
pub fn write(q: &Quality, f: &Full, a: &Auto) -> String {
    let on = |b: bool| if b { return "on" } else { return "off" };
    let size = if q.auto { "auto".to_string() } else { format!("{}", q.scale) };
    return format!("{NOW}\nsize = {size}\nreflections = {}\nsmooth edges = {}\nsteady ground = {}\nglow = {}\nfull screen = {}\ncomputer flies = {}\n", q.reflections.name(), on(q.smooth_edges), on(q.steady), q.glow.name(), on(f.0), on(a.0))
}

/// What:
///     `fn save` is a Bevy system that writes the settings file whenever the three settings change while the game runs.
///     It keeps the last written text in a `Local` so it does nothing while nothing changed,
///     and it never writes the options that came from the command line on the first frame.
/// Why:
///     Changing a setting on screen must be kept for the next game without writing the file every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function save(q: Res<Quality>, full: Res<Full>, auto: Res<Auto>, last: Local<string | null>) {
///   const now = write(q, full, auto);
///   if (last.value === null) { last.value = now; return; }
///   if (last.value !== now) { fs.mkdirSync(dir, { recursive: true }); fs.writeFileSync(path, now); last.value = now; }
/// }
/// ```
fn save(q: Res<Quality>, full: Res<Full>, auto: Res<Auto>, mut last: Local<Option<String>>) {
    let now = write(&q, &full, &auto);
    match &*last {
        // Only what changes while the game runs is written, never the options of the command line.
        None => *last = Some(now),
        Some(l) if *l != now => {
            if let Some(f) = file(FOLDER)
                && let Some(d) = f.parent()
                && std::fs::create_dir_all(d).is_ok()
            {
                let _ = std::fs::write(f, &now);
            }
            *last = Some(now);
        }
        _ => {}
    }
}

/// What:
///     `fn full_key` is a Bevy system that flips the `Full` resource whenever the F11 key is pressed down.
/// Why:
///     F11 is the game's full screen key,
///     and the settings file and the window follow `Full`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullKey(keys: Res<ButtonInput<KeyCode>>, full: ResMut<Full>) {
///   if (keys.justPressed(KeyCode.F11)) full.value = !full.value;
/// }
/// ```
fn full_key(keys: Res<ButtonInput<KeyCode>>, mut full: ResMut<Full>) {
    if keys.just_pressed(KeyCode::F11) {
        full.0 = !full.0;
    }
}
/// What:
///     `fn full_screen` is a Bevy system that sets the primary window's mode to match `Full`:
///     borderless full screen on the current monitor when it is true,
///     and an ordinary window when it is false.
///     It only writes to the window when the mode differs.
/// Why:
///     The player's F11 press and the loaded settings both change `Full`,
///     and this system makes the window follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullScreen(full: Res<Full>, windows: Query<&Window, With<PrimaryWindow>>) {
///   const want = full.value ? WindowMode.BorderlessFullscreen : WindowMode.Windowed;
///   for (const w of windows) if (w.mode !== want) w.mode = want;
/// }
/// ```
fn full_screen(full: Res<Full>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let want = if full.0 { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    for mut w in &mut windows {
        if w.mode != want {
            w.mode = want;
        }
    }
}

/// What:
///     `const LEAST: f32` is the smallest share of the window's size that the automatic setting lets the land be drawn at,
///     which is 0.3 on Android and 0.35 elsewhere.
///     `f32` is the 32-bit floating-point type,
///     the sibling of `f64` with more precision and twice the size.
/// Why:
///     `keep_pace` and `Pace::less` never lower the scale below this,
///     so the picture stays usable on the slowest card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAST = isAndroid ? 0.3 : 0.35;
/// ```
/// Smallest size the automatic setting goes down to.
const LEAST: f32 = if cfg!(target_os = "android") { 0.3 } else { 0.35 };
/// What:
///     `const START: f32` is the number of land pixels that nearly every card can draw in time,
///     which is 0.8 million on Android and 2.1 million elsewhere.
///     `f32` is the 32-bit floating-point type,
///     the sibling of `f64`.
/// Why:
///     The automatic setting starts the land at this many pixels and then grows while frames come on time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const START = isAndroid ? 0.8e6 : 2.1e6;
/// ```
/// Pixels of land that nearly every card can draw in time.
/// The automatic setting starts there and grows.
const START: f32 = if cfg!(target_os = "android") { 0.8e6 } else { 2.1e6 };

/// What:
///     `struct Load` is one state of the drawing that the automatic settings can remember or try:
///     the land's scale and how many extras are on.
/// Why:
///     `Pace` remembers the state before a bold try so it can return to it,
///     and `step` returns the next state to try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Load = { scale: number; extras: number };
/// ```
/// What the drawing is set to right now,
/// as far as the game decides it.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Load {
    /// Size of the land.
    scale: f32,
    /// How many extras are on,
    /// of those that are left to the game.
    extras: usize,
}
/// What:
///     `struct Open` says which of the settings the player left to the game:
///     whether the land's scale is automatic,
///     and how many extras are left to the game.
/// Why:
///     `keep_pace` and `Pace::step` change only what is open,
///     and leave what the player set by hand alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Open = { scale: boolean; extras: number };
/// ```
/// What is left to the game.
#[derive(Clone, Copy, Debug)]
struct Open {
    /// Whether the land's scale is automatic.
    scale: bool,
    /// How many extras the player left to the game,
    /// in the order of `Extras::ORDER`.
    extras: usize,
}
/// What:
///     `const NEEDS: [f32; Extras::ORDER.len()]` gives how big the land has to be before each extra comes,
///     as a scale of the window's size:
///     0.5 before glow and 0.67 before water reflections.
/// Why:
///     A sharp land shows more than mirrors in the water,
///     so the extras are granted in that order as the land gets finer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEEDS = [0.5, 0.67];
/// ```
/// How big the land has to be before each extra comes.
/// A sharp land shows more than mirrors in the water.
const NEEDS: [f32; Extras::ORDER.len()] = [0.5, 0.67];

/// What:
///     `struct Pace` is what the automatic settings remember between frames:
///     how long the pace has been good,
///     how long to wait before trying more,
///     and the state from before the last try while that try is still on probation.
/// Why:
///     It lives in a Bevy `Local` inside `keep_pace`,
///     so the pace logic can keep state without a resource of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pace = { good: number; wait: number; tried: Load | null };
/// ```
/// What the automatic settings remember.
#[derive(Default)]
struct Pace {
    /// Seconds of good pace in a row,
    /// and how many of them it takes before more is tried that may be too much.
    good: f32,
    /// Seconds that must pass before trying more after a late frame,
    /// which grows each time the card falls behind.
    wait: f32,
    /// What it was before the last such try,
    /// while the try is still on probation.
    tried: Option<Load>,
}
/// What:
///     `const FULL: f32 = 0.78` is the share of a beat of the screen that the card may take for its own work,
///     leaving the rest for the desktop and busy moments.
/// Why:
///     `Pace::step` compares the card's time with this share to decide whether there is room to grow the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL = 0.78;
/// ```
/// How much of a beat of the screen the card may take:
/// the rest is for the desktop and for busy moments.
const FULL: f32 = 0.78;

/// What:
///     `fn keep_pace` is a Bevy system that adjusts the land's scale and the extras while the game runs so the frames keep coming on time.
///     It starts from a light picture,
///     grows the land and adds extras while frames are on time,
///     and takes the last step back when frames come late because of the card.
///     Changes the player makes start it over,
///     and it leaves what the player set by hand alone.
/// Why:
///     The README promises that the land gets finer,
///     then lights glow,
///     then water mirrors what stands beside it while frames come on time,
///     and that they go again in the other order when the card falls behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepPace(time, q, x, beat, windows, p, from, left, set) {
///   // once a second: step Pace by the last second's Reading and apply the result
/// }
/// ```
/// Start with a light picture that every card can draw.
/// While frames come on time,
/// make the land finer and add the extras one after the other.
/// As soon as a few frames come late because of the card,
/// take the last of it away again.
/// Planes and shots stay as they are.
/// What the player has set by hand is left alone.
#[allow(clippy::too_many_arguments)]
fn keep_pace(time: Res<Time<Real>>, mut q: ResMut<Quality>, mut x: ResMut<Extras>, beat: Res<frames::Beat>, windows: Query<&Window, With<PrimaryWindow>>, mut p: Local<Pace>, mut from: Local<Option<u32>>, mut left: Local<f32>, mut set: Local<Option<Quality>>) {
    let Some(w) = windows.iter().next() else { return };
    // Changes by the player start it anew. Its own do not.
    if *set != Some(*q) {
        if set.is_none() {
            // The very first picture is the light one: nothing has to fade.
            let on = |want| if want == Want::On { return 1.0 } else { return 0.0 };
            *x = Extras { glow: on(q.glow), water: on(q.reflections), granted: 0 };
        }
        let sizes = |quality: &Quality| return (quality.auto, if quality.auto { 0.0 } else { quality.scale });
        if set.is_none_or(|previous| return sizes(&previous) != sizes(&q)) && q.auto {
            q.scale = (START / between_bars(w.physical_size()).1.element_product() as f32).sqrt().clamp(LEAST, 1.0);
        }
        (*p, *from, *left, *set) = (Pace::default(), None, 1.0, Some(*q));
        return;
    }
    let open = Open { scale: q.auto, extras: Extras::open(&q).len() };
    if !w.focused || time.elapsed_secs() < 2.0 || !open.scale && open.extras == 0 {
        (*from, *left) = (None, 0.5);
        return;
    }
    // Look at one second at a time, and begin a little after every change.
    *left -= time.delta_secs().min(0.25);
    if *left > 0.0 {
        return;
    }
    let beat_ms = beat.0.unwrap_or(1000.0 / 60.0);
    let seen = from.and_then(|f| return frames::since(f, beat_ms));
    (*from, *left) = (Some(frames::newest().wrapping_add(1)), 1.0);
    let now = Load { scale: q.scale, extras: x.granted.min(open.extras) };
    if let Some(to) = seen.and_then(|r| return p.step(1.0, &r, now, open)) {
        frames::note(if to.extras == now.extras { "the land's size changed" } else { "an extra came or went" });
        if to.scale != q.scale {
            q.scale = to.scale;
        }
        // An extra takes a while until all of it is there.
        *left = if to.extras != now.extras { 1.8 } else { 0.4 };
        (x.granted, *from, *set) = (to.extras, None, Some(*q));
    }
}

/// What:
///     `pub struct Compare` is an empty Bevy resource whose presence turns on the compare mode.
///     In that mode the game goes through four ways of drawing in turn,
///     ten seconds each,
///     and notes each change in the frame report.
/// Why:
///     It is how the game is compared on a busy computer with `--compare`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A marker resource: present when --compare was given.
/// ```
/// Goes through four ways of drawing over and over,
/// for finding out on a busy computer what helps there.
#[derive(Resource)]
pub struct Compare;
/// What:
///     `fn compare` is a Bevy system of the compare mode:
///     every ten seconds while flying it switches to the next of four ways of drawing.
///     Ways 1 and 3 use the full picture and ways 2 and 4 the light one,
///     and ways 3 and 4 hold back real time.
///     It stores which way is current in `frames::WAY` after the first two seconds of each change.
/// Why:
///     Four runs in turn on the same computer show what helps there,
///     and the report adds a line for each way when the game closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compare(time, mode, q, x, at) {
///   // cycle way 1..4 every EACH seconds, set scale, extras and realtime hold
/// }
/// ```
fn compare(time: Res<Time<Real>>, mode: Res<State<Mode>>, mut q: ResMut<Quality>, mut x: ResMut<Extras>, mut at: Local<(f32, u32)>) {
    /// Import the relaxed memory ordering for the frame report's way number.
    /// What:
    ///     `Ordering::Relaxed` is one of Rust's atomic memory orderings:
    ///     it gives no ordering between threads beyond the single number itself being whole,
    ///     which is enough for a number that is only reported.
    /// Why:
    ///     `compare` stores the current way of drawing in `frames::WAY`,
    ///     which the report thread reads without needing to synchronize anything else with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Atomics with relaxed ordering
    /// ```
    use std::sync::atomic::Ordering::Relaxed;
    /// What:
    ///     `const EACH: f32 = 10.0` is how many seconds each way of drawing is tried in the compare mode.
    ///     `f32` is the 32-bit floating-point type,
    ///     the sibling of `f64` with more precision and twice the size.
    /// Why:
    ///     `compare` divides the elapsed time by it to pick the next of the four ways,
    ///     as the README states for `--compare`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const EACH = 10.0;
    /// ```
    const EACH: f32 = 10.0;
    if *mode.get() != Mode::Fly {
        frames::WAY.store(0, Relaxed);
        return;
    }
    at.0 += time.delta_secs().min(0.25);
    let way = (at.0 / EACH) as u32 % 4 + 1;
    if way != at.1 {
        at.1 = way;
        let light = way == 2 || way == 4;
        q.scale = if light { 0.5 } else { 1.0 };
        x.granted = if light { 0 } else { Extras::ORDER.len() };
        if way == 1 || way == 3 {
            crate::realtime::hold(way == 3);
        }
        frames::note("another way of drawing was tried");
    }
    // The first moments still belong to the change.
    frames::WAY.store(if at.0 % EACH > 2.0 { way } else { 0 }, Relaxed);
}

/// What:
///     `impl Pace` holds the pace logic of the automatic settings:
///     `step` decides what to change to after a second of frames,
///     and `less` chooses the next smaller state when the card falls behind.
/// Why:
///     `keep_pace` calls `step` once a second and keeps the state in a `Pace` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Pace {
///   step(seconds: number, r: Reading, now: Load, open: Open): Load | null;
///   less(now: Load, k: number, open: Open): Load;
/// }
/// ```
impl Pace {
    /// What:
    ///     `fn step(&mut self, seconds: f32, r: &Reading, now: Load, open: Open) -> Option<Load>` decides the next drawing state after `seconds` of frames measured in `r`:
    ///     it tells late frames from a card that has time to spare and from a slow card,
    ///     grows the land or adds an extra when there is room,
    ///     and falls back to the state before a failed try or a smaller one when frames come late.
    ///     It returns `None` when nothing should change.
    /// Why:
    ///     This is the whole automatic quality rule,
    ///     kept apart from Bevy so it can be tested with plain `Reading` values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step(seconds: number, r: Reading, now: Load, open: Open): Load | null { ... }
    /// ```
    /// So many seconds have gone by like this.
    /// Gives what to change to.
    fn step(&mut self, seconds: f32, r: &Reading, now: Load, open: Open) -> Option<Load> {
        // One late frame in a second is an accident, three are a pace.
        let slow = r.late * r.frames as f32 >= 2.5 && r.late > 0.035;
        // A card with time to spare is not what makes them late.
        if slow && r.card.is_none_or(|c| return c > 0.70) {
            self.good = 0.0;
            self.wait = (self.wait.max(6.0) * if self.tried.is_some() { 3.0 } else { 1.0 }).min(600.0);
            // The time goes mostly with the number of pixels.
            let k = r.card.map_or(0.86, |c| return (FULL * 0.94 / c).sqrt().clamp(0.55, 0.94));
            let to = match self.tried.take() {
                Some(t) if t.extras < now.extras || t.scale < now.scale * k * 1.1 => t,
                _ => self.less(now, k, open),
            };
            return (to != now).then_some(to);
        }
        if r.late > 0.02 {
            self.good = 0.0;
            return None;
        }
        self.good += seconds;
        if self.good >= 6.0 && self.tried.take().is_some() {
            // What was tried holds, so the next step is worth a try soon.
            self.wait = 0.0;
        }
        let next = NEEDS.get(now.extras).copied().filter(|_| return now.extras < open.extras);
        // How far the land may grow before the next extra has its turn.
        let most = next.unwrap_or(1.0).max(now.scale);
        let turn = next.is_some_and(|n| return !open.scale || now.scale >= n * 0.98);
        if !turn && (!open.scale || now.scale >= 1.0) {
            return None;
        }
        // It may only be taking its time: cards slow down when they have little to do. So after a while more
        // is tried even when it says that it has none, and taken back if frames come late.
        let patience = if r.card.is_some() { 25.0 } else { 6.0 };
        let brave = self.good >= self.wait.max(patience) && r.card.is_none_or(|c| return c < 0.97);
        if turn {
            // Nobody knows what it will take until it is there.
            if brave || r.card.is_some_and(|c| return c < FULL * 0.80) && self.good >= self.wait.clamp(2.0, 40.0) {
                self.good = 0.0;
                self.tried = Some(now);
                return Some(Load { extras: now.extras + 1, ..now });
            }
            return None;
        }
        // The card says that there is room: take most of it at once.
        let room = r.card.map_or(1.0, |c| return (FULL * 0.92 / c.max(0.02)).sqrt());
        if r.card.is_some() && room > 1.05 && self.good >= self.wait.clamp(1.0, 20.0) {
            self.good = 0.0;
            return Some(Load { scale: (now.scale * room.min(1.35)).min(most), ..now });
        }
        if brave {
            self.good = 0.0;
            self.tried = Some(now);
            return Some(Load { scale: (now.scale * if r.card.is_some() { 1.07 } else { 1.12 }).min(most), ..now });
        }
        return None
    }

    /// What:
    ///     `fn less(&self, now: Load, k: f32, open: Open) -> Load` chooses the next smaller drawing state when frames came late:
    ///     it drops an extra before the land gets too coarse for it,
    ///     and otherwise shrinks the land by `k`.
    ///     It changes only what the player left to the game and never goes below `LEAST`.
    /// Why:
    ///     `step` calls it when the state after the last change is still too much for the card.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// less(now: Load, k: number, open: Open): Load { ... }
    /// ```
    /// The land has to get smaller by `k`,
    /// or an extra has to go.
    fn less(&self, now: Load, k: f32, open: Open) -> Load {
        let held = now.extras.checked_sub(1).map(|i| return NEEDS[i]);
        match held {
            // An extra goes before the land gets too coarse for it. Nobody knows how much that gives back.
            Some(n) if !open.scale || now.scale * k < n * 0.95 => return Load { scale: if open.scale { (now.scale * k.sqrt()).max(LEAST) } else { now.scale }, extras: now.extras - 1 },
            _ if open.scale => return Load { scale: (now.scale * k).max(LEAST).min(now.scale), ..now },
            _ => return now,
        }
    }
}

/// Import the tests of this file.
/// What:
///     `mod tests` is the module that holds the unit tests of `settings.rs`,
///     and the `#[path]` attribute takes them from the separate file `settings_tests.rs`.
///     It is compiled only in test builds,
///     as `#[cfg(test)]` says.
/// Why:
///     The tests live in their own file beside the code,
///     so the code file stays short and the tests are built only by the test task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settings.test.ts beside settings.rs
/// ```
#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
