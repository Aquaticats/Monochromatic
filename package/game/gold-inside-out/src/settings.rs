//! What the player chose for the picture,
//! kept in a small text file between games.
use crate::frames::{self, Reading};
use crate::game::Mode;
use crate::render::{Extras, Quality, Want, between_bars};
use bevy::prelude::*;
use bevy::time::Real;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use std::path::PathBuf;

/// Full screen or a window.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Full(pub bool);

/// The computer flies your first plane too.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Auto(pub bool);

/// Present when frames are not drawn at their real pace,
/// as when a film is made.
#[derive(Resource)]
pub struct SlowMotion;

pub struct SettingsPlugin;
impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (full_key, full_screen.run_if(resource_changed::<Full>), keep_pace.run_if(not(resource_exists::<SlowMotion>)).run_if(not(resource_exists::<Compare>)), compare.run_if(resource_exists::<Compare>), save).chain());
    }
}

/// Android gives each app a folder of its own.
#[cfg(target_os = "android")]
fn file(_: &str) -> Option<PathBuf> {
    Some(bevy::android::ANDROID_APP.get()?.internal_data_path()?.join("settings.txt"))
}
#[cfg(not(target_os = "android"))]
fn file(folder: &str) -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(base.join(folder).join("settings.txt"))
}

const FOLDER: &str = "gold-inside-out";
/// The game's first name.
/// What was chosen then still holds,
/// until something is chosen anew.
const OLD_FOLDER: &str = "skylock";

pub fn load() -> (Quality, Full, Auto) {
    [FOLDER, OLD_FOLDER].iter().find_map(|f| std::fs::read_to_string(file(f)?).ok()).map_or_else(Default::default, |s| read(&s))
}

/// Unknown lines and odd values are passed over.
pub fn read(text: &str) -> (Quality, Full, Auto) {
    // Before there was "auto", "on" was what everybody had, not what somebody chose.
    let old = !text.lines().any(|l| l.trim() == NOW);
    let want = |v: &str, or: Want| match v {
        "on" if !old => Want::On,
        "off" => Want::Off,
        "auto" => Want::Auto,
        _ => or,
    };
    let (mut q, mut f, mut a) = (Quality::default(), Full::default(), Auto::default());
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let on = v == "on";
        match k {
            "size" if v == "auto" => (q.auto, q.scale) = (true, Quality::default().scale),
            "size" => {
                if let Some(s) = v.parse::<f32>().ok().filter(|s| (0.2..=2.0).contains(s)) {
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
    (q, f, a)
}

/// The first line of the file,
/// since extras can be left to the game.
const NOW: &str = "version = 2";

pub fn write(q: &Quality, f: &Full, a: &Auto) -> String {
    let on = |b: bool| if b { "on" } else { "off" };
    let size = if q.auto { "auto".to_string() } else { format!("{}", q.scale) };
    format!("{NOW}\nsize = {size}\nreflections = {}\nsmooth edges = {}\nsteady ground = {}\nglow = {}\nfull screen = {}\ncomputer flies = {}\n", q.reflections.name(), on(q.smooth_edges), on(q.steady), q.glow.name(), on(f.0), on(a.0))
}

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

fn full_key(keys: Res<ButtonInput<KeyCode>>, mut full: ResMut<Full>) {
    if keys.just_pressed(KeyCode::F11) {
        full.0 = !full.0;
    }
}
fn full_screen(full: Res<Full>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let want = if full.0 { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    for mut w in &mut windows {
        if w.mode != want {
            w.mode = want;
        }
    }
}

/// Smallest size the automatic setting goes down to.
const LEAST: f32 = if cfg!(target_os = "android") { 0.3 } else { 0.35 };
/// Pixels of land that nearly every card can draw in time.
/// The automatic setting starts there and grows.
const START: f32 = if cfg!(target_os = "android") { 0.8e6 } else { 2.1e6 };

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
/// What is left to the game.
#[derive(Clone, Copy, Debug)]
struct Open {
    scale: bool,
    extras: usize,
}
/// How big the land has to be before each extra comes.
/// A sharp land shows more than mirrors in the water.
const NEEDS: [f32; Extras::ORDER.len()] = [0.5, 0.67];

/// What the automatic settings remember.
#[derive(Default)]
struct Pace {
    /// Seconds of good pace in a row,
    /// and how many of them it takes before more is tried that may be too much.
    good: f32,
    wait: f32,
    /// What it was before the last such try,
    /// while the try is still on probation.
    tried: Option<Load>,
}
/// How much of a beat of the screen the card may take:
/// the rest is for the desktop and for busy moments.
const FULL: f32 = 0.78;

/// Start with a light picture that every card can draw.
/// While frames come on time,
/// make the land finer and add
/// the extras one after the other.
/// As soon as a few frames come late because of the card,
/// take the last of
/// it away again.
/// Planes and shots stay as they are.
/// What the player has set by hand is left alone.
#[allow(clippy::too_many_arguments)]
fn keep_pace(time: Res<Time<Real>>, mut q: ResMut<Quality>, mut x: ResMut<Extras>, beat: Res<frames::Beat>, windows: Query<&Window, With<PrimaryWindow>>, mut p: Local<Pace>, mut from: Local<Option<u32>>, mut left: Local<f32>, mut set: Local<Option<Quality>>) {
    let Some(w) = windows.iter().next() else { return };
    // Changes by the player start it anew. Its own do not.
    if *set != Some(*q) {
        if set.is_none() {
            // The very first picture is the light one: nothing has to fade.
            let on = |want| if want == Want::On { 1.0 } else { 0.0 };
            *x = Extras { glow: on(q.glow), water: on(q.reflections), granted: 0 };
        }
        let sizes = |q: &Quality| (q.auto, if q.auto { 0.0 } else { q.scale });
        if set.is_none_or(|s| sizes(&s) != sizes(&q)) && q.auto {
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
    let beat = beat.0.unwrap_or(1000.0 / 60.0);
    let seen = from.and_then(|f| frames::since(f, beat));
    (*from, *left) = (Some(frames::newest().wrapping_add(1)), 1.0);
    let now = Load { scale: q.scale, extras: x.granted.min(open.extras) };
    if let Some(to) = seen.and_then(|r| p.step(1.0, &r, now, open)) {
        frames::note(if to.extras == now.extras { "the land's size changed" } else { "an extra came or went" });
        if to.scale != q.scale {
            q.scale = to.scale;
        }
        // An extra takes a while until all of it is there.
        *left = if to.extras != now.extras { 1.8 } else { 0.4 };
        (x.granted, *from, *set) = (to.extras, None, Some(*q));
    }
}

/// Goes through four ways of drawing over and over,
/// for finding out on a busy computer what helps there.
#[derive(Resource)]
pub struct Compare;
fn compare(time: Res<Time<Real>>, mode: Res<State<Mode>>, mut q: ResMut<Quality>, mut x: ResMut<Extras>, mut at: Local<(f32, u32)>) {
    use std::sync::atomic::Ordering::Relaxed;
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

impl Pace {
    /// So many seconds have gone by like this.
    /// Gives what to change to.
    fn step(&mut self, seconds: f32, r: &Reading, now: Load, open: Open) -> Option<Load> {
        // One late frame in a second is an accident, three are a pace.
        let slow = r.late * r.frames as f32 >= 2.5 && r.late > 0.035;
        // A card with time to spare is not what makes them late.
        if slow && r.card.is_none_or(|c| c > 0.70) {
            self.good = 0.0;
            self.wait = (self.wait.max(6.0) * if self.tried.is_some() { 3.0 } else { 1.0 }).min(600.0);
            // The time goes mostly with the number of pixels.
            let k = r.card.map_or(0.86, |c| (FULL * 0.94 / c).sqrt().clamp(0.55, 0.94));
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
        let next = NEEDS.get(now.extras).copied().filter(|_| now.extras < open.extras);
        // How far the land may grow before the next extra has its turn.
        let most = next.unwrap_or(1.0).max(now.scale);
        let turn = next.is_some_and(|n| !open.scale || now.scale >= n * 0.98);
        if !turn && (!open.scale || now.scale >= 1.0) {
            return None;
        }
        // It may only be taking its time: cards slow down when they have little to do. So after a while more
        // is tried even when it says that it has none, and taken back if frames come late.
        let patience = if r.card.is_some() { 25.0 } else { 6.0 };
        let brave = self.good >= self.wait.max(patience) && r.card.is_none_or(|c| c < 0.97);
        if turn {
            // Nobody knows what it will take until it is there.
            if brave || r.card.is_some_and(|c| c < FULL * 0.80) && self.good >= self.wait.clamp(2.0, 40.0) {
                self.good = 0.0;
                self.tried = Some(now);
                return Some(Load { extras: now.extras + 1, ..now });
            }
            return None;
        }
        // The card says that there is room: take most of it at once.
        let room = r.card.map_or(1.0, |c| (FULL * 0.92 / c.max(0.02)).sqrt());
        if r.card.is_some() && room > 1.05 && self.good >= self.wait.clamp(1.0, 20.0) {
            self.good = 0.0;
            return Some(Load { scale: (now.scale * room.min(1.35)).min(most), ..now });
        }
        if brave {
            self.good = 0.0;
            self.tried = Some(now);
            return Some(Load { scale: (now.scale * if r.card.is_some() { 1.07 } else { 1.12 }).min(most), ..now });
        }
        None
    }

    /// The land has to get smaller by `k`,
    /// or an extra has to go.
    fn less(&self, now: Load, k: f32, open: Open) -> Load {
        let held = now.extras.checked_sub(1).map(|i| NEEDS[i]);
        match held {
            // An extra goes before the land gets too coarse for it. Nobody knows how much that gives back.
            Some(n) if !open.scale || now.scale * k < n * 0.95 => Load { scale: if open.scale { (now.scale * k.sqrt()).max(LEAST) } else { now.scale }, extras: now.extras - 1 },
            _ if open.scale => Load { scale: (now.scale * k).max(LEAST).min(now.scale), ..now },
            _ => now,
        }
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
