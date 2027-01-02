//! Keys,
//! mouse and gamepad,
//! turned into what the pilot asks for.
//!
//! What:
//!     The input layer:
//!     it reads keys,
//!     mouse,
//!     gamepad and touch fingers,
//!     and writes one `Pilot` resource with a request for the rules.
//! Why:
//!     The rules run at sixty steps a second and must not care which device the player holds,
//!     so every device fills the same `Pilot` struct before each step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Each frame: read devices into Pilot; each fixed step: the rules read Pilot.
//! ```
/// What:
///     `Bot` is the Bevy resource that makes the computer fly your plane,
///     with its own `BotPlugin` systems.
/// Why:
///     When the player turns the computer on,
///     `auto_pilot` inserts this resource,
///     and `fly_keys` does not run while it exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bot } from '../game/bot';
/// ```
use crate::game::bot::Bot;
/// What:
///     `Auto` is a Bevy resource with one Boolean:
///     true while the computer flies your first plane too.
/// Why:
///     `auto_key` flips it with C or the gamepad Select button,
///     and `auto_pilot` adds or removes the `Bot` resource from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Auto } from '../settings';
/// ```
use crate::settings::Auto;
/// What:
///     Three names from `src/touch.rs`:
///     `touch` is the module with the phone controls,
///     `Fingers` is the resource with the current touch state,
///     and `MouseIsFinger` is a marker resource that makes the mouse act as one finger.
/// Why:
///     `InputPlugin` calls `touch::plug` and chains `touch::feel`,
///     `fly_keys` reads `Fingers`,
///     and `which_hand` chooses the `Touch` hand while `MouseIsFinger` exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as touch from '../touch';
/// import { Fingers, MouseIsFinger } from '../touch';
/// ```
use crate::touch::{self, Fingers, MouseIsFinger};
/// What:
///     `Terrain` is the Bevy resource with the valley's height map and buildings.
/// Why:
///     `pointer` calls `land_under` with it to find the ground point under the cursor when no enemy is near.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::Terrain;
/// What:
///     `Player` is the Bevy resource that plays a recorded tape of pilot inputs instead of the keys.
/// Why:
///     `fly_keys` is skipped while a `Player` exists,
///     and `auto_key` does not let C switch to the computer during a replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Player } from '../game/tape';
/// ```
use crate::game::tape::Player;
/// What:
///     `angles_of` turns a direction in the valley into two aim angles in tenths of a degree:
///     one to the right and one up.
/// Why:
///     `fly_keys` converts the mouse target and the gamepad right stick into the pilot's aim angles with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anglesOf } from '../game/sights';
/// ```
use crate::game::sights::angles_of;
/// What:
///     `use crate::game::*;` brings the shared names of `src/game/mod.rs` into scope:
///     the `Pilot` request struct,
///     the `Mode` state,
///     `Upgrades`,
///     `Body`,
///     `Halt`,
///     `Step` and the public modules such as `foes`.
/// Why:
///     This file is the bridge into the rules,
///     so it reads and writes those types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     Two names from `src/render`:
///     `ScreenCamera` is the marker component on the camera that draws the picture,
///     and `View` is the resource with the camera position and its projection.
/// Why:
///     `pointer` reads the camera viewport on `ScreenCamera`
///     and projects enemy and land positions with `View`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenCamera, View } from '../render';
/// ```
use crate::render::{ScreenCamera, View};
/// What:
///     `RunFixedMainLoop` is the Bevy schedule that runs once per frame around the fixed-step loop.
/// Why:
///     `fly_keys` must fill `Pilot` once per frame before the fixed steps run,
///     however many steps that frame has,
///     so it is added to this schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// app.addSystems(RunFixedMainLoop, flyKeys.inSet(RunFixedMainLoopSystems.BeforeFixedMainLoop));
/// ```
use bevy::app::RunFixedMainLoop;
/// What:
///     `RunFixedMainLoopSystems` names the sets inside the `RunFixedMainLoop` schedule:
///     `BeforeFixedMainLoop` runs before the fixed steps of the frame.
/// Why:
///     `fly_keys` is placed in `BeforeFixedMainLoop`,
///     so the rules see the fresh `Pilot` on every fixed step of this frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum RunFixedMainLoopSystems { BeforeFixedMainLoop, FixedMainLoop }
/// ```
use bevy::app::RunFixedMainLoopSystems;
/// What:
///     `GamepadConnectionEvent` is Bevy's message for a gamepad connecting or disconnecting,
///     with a `disconnected()` method that says which happened.
/// Why:
///     `menu_keys` pauses the game when the gamepad that the player was using goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GamepadConnectionEvent = { connected(): boolean; disconnected(): boolean; gamepad: Gamepad };
/// ```
use bevy::input::gamepad::GamepadConnectionEvent;
/// What:
///     `CursorMoved` is Bevy's message that the mouse cursor moved,
///     with its window and new position.
/// Why:
///     `pointer` reads these messages to know the mouse moved,
///     and only lets the aiming pointer appear after a movement or a click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CursorMoved = { window: Entity; position: Vec2 };
/// ```
use bevy::window::CursorMoved;
/// What:
///     `bevy::prelude::*` brings Bevy's most used names into scope:
///     `App`,
///     `Plugin`,
///     `Res` and `ResMut`,
///     `Query`,
///     `Commands`,
///     `Local`,
///     `ButtonInput`,
///     `KeyCode`,
///     `MouseButton`,
///     `Gamepad`,
///     `GamepadButton`,
///     `MessageReader` and the maths types `Vec2` and `Vec3`.
/// Why:
///     This file registers a Bevy plugin and several systems,
///     so almost every line uses one of those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Plugin, Query, Res, ResMut, Commands, Entity, Vec2, Vec3 } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     Three cursor and window names from Bevy:
///     `CursorGrabMode` is the enum `None`,
///     `Confined` or `Locked`,
///     `CursorOptions` is the window component with `visible` and `grab_mode`,
///     and `PrimaryWindow` is the marker on the main game window.
/// Why:
///     `hold_mouse` hides and confines the cursor while flying with keys,
///     and frees it in menus or when the computer flies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CursorGrabMode = 'None' | 'Confined' | 'Locked';
/// type CursorOptions = { visible: boolean; grabMode: CursorGrabMode };
/// import { PrimaryWindow } from '@bevy/window';
/// ```
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

/// What the player holds:
/// tips name its keys.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Hand {
    /// Keyboard and mouse.
    #[cfg_attr(not(target_os = "android"), default)]
    Keys,
    /// A gamepad.
    Gamepad,
    /// A touch screen on a phone.
    #[cfg_attr(target_os = "android", default)]
    Touch,
}
/// What:
///     `impl Hand` is an inherent implementation block:
///     Rust puts a type's methods inside `impl Type { ... }`,
///     like methods of a TypeScript class.
/// Why:
///     `word` picks the text that names the right control for whichever hand the player uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Hand { word(keys: string, pad: string, touch: string): string; }
/// ```
impl Hand {
    /// What:
    ///     `Hand::word` returns one of its three `&'static str` arguments.
    ///     `&'static str` is a borrowed string slice that lives for the whole program,
    ///     a sibling of the owned growable `String`;
    ///     here each argument is a string literal baked into the binary.
    ///     It picks `keys` for the keyboard,
    ///     `pad` for a gamepad and `touch` for a touch screen.
    /// Why:
    ///     Tips and menus show the same advice with the key,
    ///     button or finger action that matches the device in use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// word(self: Hand, keys: string, pad: string, touch: string): string {
    ///   return self === 'Keys' ? keys : self === 'Gamepad' ? pad : touch;
    /// }
    /// ```
    pub fn word(self, keys: &'static str, pad: &'static str, touch: &'static str) -> &'static str {
        match self {
            Hand::Keys => return keys,
            Hand::Gamepad => return pad,
            Hand::Touch => return touch,
        }
    }
}
/// What:
///     `which_hand` sets the `Hand` resource from the input that just happened.
///     It chooses `Touch` when a `MouseIsFinger` resource exists,
///     on Android,
///     or when a touch just began;
///     `Keys` for any key or mouse button press;
///     and `Gamepad` for a gamepad button or a left stick pushed past 0.6.
/// Why:
///     Every tip and system that differs by device reads `Hand`,
///     and choosing it on the first input lets a player switch from mouse to gamepad without a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whichHand(hand: Resmut<Hand>, keys, mouse, pads, touches, finger): void {
///   if (finger || isAndroid() || touches.anyJustPressed()) hand.set('Touch');
///   else if (keys.anyJustPressed() || mouse.anyJustPressed()) hand.set('Keys');
///   else if (pads.some((g) => g.anyJustPressed() || g.leftStick().length() > 0.6)) hand.set('Gamepad');
/// }
/// ```
fn which_hand(mut hand: ResMut<Hand>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, touches: Res<Touches>, finger: Option<Res<MouseIsFinger>>) {
    if finger.is_some() || cfg!(target_os = "android") || touches.any_just_pressed() {
        hand.set_if_neq(Hand::Touch);
    } else if keys.get_just_pressed().len() > 0 || mouse.get_just_pressed().len() > 0 {
        hand.set_if_neq(Hand::Keys);
    } else if pads.iter().any(|g| return g.get_just_pressed().next().is_some() || g.left_stick().length() > 0.6) {
        hand.set_if_neq(Hand::Gamepad);
    }
}

/// What:
///     `InputPlugin` is an empty marker struct that is added to a Bevy app as a plugin.
/// Why:
///     Adding it once registers every input resource and system,
///     so the game's startup code only names one plugin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InputPlugin implements Plugin {}
/// ```
pub struct InputPlugin;
/// What:
///     `impl Plugin for InputPlugin` implements Bevy's `Plugin` trait,
///     which is how a bundle of resources and systems joins an app.
///     Bevy calls `build` once when the plugin is added.
/// Why:
///     This plugin owns the whole input path from devices to `Pilot`,
///     so all input systems and their order live in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InputPlugin implements Plugin {
///   build(app: App): void { /* register resources and systems */ }
/// }
/// ```
impl Plugin for InputPlugin {
    /// What:
    ///     `InputPlugin::build` registers the input resources and systems:
    ///     `touch::plug`,
    ///     the `Hand`,
    ///     `Pointer` and `Triggers` resources,
    ///     the `PreUpdate` chain `which_hand`,
    ///     `pointer` and `touch::feel` after Bevy's input systems,
    ///     `seen` after `Step::Last`,
    ///     `fly_keys` in `RunFixedMainLoop` before the fixed steps,
    ///     and the `Update` systems `menu_keys`,
    ///     `auto_key`,
    ///     `auto_pilot` and `hold_mouse`.
    /// Why:
    ///     The order makes the flow one way:
    ///     devices to `Pilot` in `fly_keys`,
    ///     rules read `Pilot` on fixed steps,
    ///     and menus and auto mode handle their own keys each frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// build(app: App): void {
    ///   touch.plug(app);
    ///   app.initResource(Hand); app.initResource(Pointer); app.initResource(Triggers);
    ///   app.addSystems(PreUpdate, chain(whichHand, pointer, touch.feel).after(InputSystems));
    ///   app.addSystems(FixedUpdate, seen.after(Step.Last));
    ///   app.addSystems(RunFixedMainLoop, flyKeys.inSet(BeforeFixedMainLoop).runIf(inState(Mode.Fly) && !hasResource(Bot) && !hasResource(Player)));
    ///   app.addSystems(Update, menuKeys, chain(autoKey, autoPilot), holdMouse);
    /// }
    /// ```
    fn build(&self, app: &mut App) {
        touch::plug(app);
        app.init_resource::<Hand>().init_resource::<Pointer>().init_resource::<Triggers>().add_systems(PreUpdate, (which_hand, pointer, touch::feel).chain().after(bevy::input::InputSystems)).add_systems(FixedUpdate, seen.after(Step::Last)).add_systems(RunFixedMainLoop, fly_keys.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop).run_if(in_state(Mode::Fly).and_then(not(resource_exists::<Bot>)).and_then(not(resource_exists::<Player>)))).add_systems(Update, (menu_keys, (auto_key, auto_pilot).chain(), hold_mouse));
    }
}

/// The place in the valley under the mouse,
/// or under nothing until the mouse has moved.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Pointer {
    /// The point in the valley under the mouse,
    /// or nothing while the mouse points at nothing.
    pub at: Option<Vec3>,
    /// True once the mouse has moved while flying,
    /// and false again when the mode or the hand leaves that state.
    used: bool,
}

/// The triggers:
/// whether they are held,
/// and presses that no step of the rules has seen yet.
/// A quick tap can begin and end between two steps,
/// and still has to count as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Triggers = { held: [boolean, boolean]; owed: [boolean, boolean] };
/// ```
#[derive(Resource, Default)]
struct Triggers {
    /// A fixed two-element array `[bool; 2]`
    /// that says whether the gun trigger and the bomb trigger are held now.
    held: [bool; 2],
    /// The same two flags for presses not yet taken by a game step.
    owed: [bool; 2],
}
/// What:
///     `seen` runs after the last rule step of a fixed update.
///     When any press is owed it clears the owed flags,
///     and sets the pilot's gun and bomb flags to the held state alone.
/// Why:
///     A quick tap that begins and ends between two steps must fire once,
///     and must not stay switched on after the step that took it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seen(t: Resmut<Triggers>, pilot: Resmut<Pilot>): void {
///   if (t.owed[0] || t.owed[1]) { t.owed = [false, false]; pilot.guns = t.held[0]; pilot.bombs = t.held[1]; }
/// }
/// ```
fn seen(mut t: ResMut<Triggers>, mut pilot: ResMut<Pilot>) {
    if t.owed != [false; 2] {
        t.owed = [false; 2];
        [pilot.guns, pilot.bombs] = t.held;
    }
}

/// What is under the mouse:
/// an enemy,
/// or else the land with all its heights.
#[allow(clippy::too_many_arguments)]
fn pointer(
    mut p: ResMut<Pointer>,
    mut moved: MessageReader<CursorMoved>,
    mouse: Res<ButtonInput<MouseButton>>,
    (hand, mode, view): (Res<Hand>, Res<State<Mode>>, Res<View>),
    terrain: Option<Res<Terrain>>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<&Camera, With<ScreenCamera>>,
    foes: Query<(Entity, &foes::Foe, &Body)>,
) {
    let stirred = moved.read().count() > 0 || mouse.get_just_pressed().len() > 0;
    p.used = *mode.get() == Mode::Fly && (p.used || stirred) && *hand == Hand::Keys;
    p.at = None;
    let (Some(land), Ok(w), Ok(camera)) = (terrain, window.single(), cam.single()) else { return };
    let Some(c) = w.physical_cursor_position().filter(|_| return p.used) else { return };
    // The picture can have bars beside it.
    let (from, size) = camera.viewport.as_ref().map_or((Vec2::ZERO, Vec2::new(w.physical_width() as f32, w.physical_height() as f32)), |v| return (v.physical_position.as_vec2(), v.physical_size.as_vec2()));
    let ndc = ((c - from) / size * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE) * Vec2::new(1.0, -1.0);
    // An enemy near the pointer, with a little room around each.
    p.at = Some(near(&view, ndc, 0.012, foes.iter()).map_or_else(|| return land_under(&view, ndc, &land), |b| return b.1));
}

/// The enemy whose picture is closest to a place on the screen,
/// if that is within `room` of it.
pub fn near<'a>(view: &View, ndc: Vec2, room: f32, foes: impl Iterator<Item = (Entity, &'a foes::Foe, &'a Body)>) -> Option<(Entity, Vec3)> {
    let mut best: Option<(f32, Entity, Vec3)> = None;
    for (e, f, b) in foes {
        let (q, z) = view.project(b.pos);
        if z < 5.0 || f.hull <= 0.0 {
            continue;
        }
        let off = (q - ndc) * Vec2::new(1.0, view.aspect);
        let d = off.length() / (f.stats().size / (z * view.k) + room);
        if d < 1.0 && best.is_none_or(|best_so_far| return d < best_so_far.0) {
            best = Some((d, e, b.pos));
        }
    }
    return best.map(|b| return (b.1, b.2))
}
/// The land,
/// with its buildings,
/// under a place on the screen.
pub fn land_under(view: &View, ndc: Vec2, terrain: &Terrain) -> Vec3 {
    let ray = view.fwd + view.right * ndc.x * view.k + view.up * ndc.y * view.k * view.aspect;
    let mut t = 6.0;
    while t < 640.0 {
        let q = view.pos + ray * t;
        let over = q.z - terrain.surface(q.truncate());
        if over <= 0.0 {
            return q;
        }
        t += (over * 0.4).clamp(0.6, 6.0);
    }
    return view.pos + ray * t
}

/// What:
///     `axis` returns -1,
///     0 or 1 from two lists of keys.
///     It adds one when any key in `more` is held and subtracts one when any key in `less` is held,
///     converting the Boolean results through `i32` to `f32`.
/// Why:
///     Each pilot control needs one number from two opposing keys,
///     such as D and A for steering or Space and Shift for climbing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function axis(keys: ButtonInput<KeyCode>, less: KeyCode[], more: KeyCode[]): number {
///   return Number(more.some((k) => keys.pressed(k))) - Number(less.some((k) => keys.pressed(k)));
/// }
/// ```
fn axis(keys: &ButtonInput<KeyCode>, less: &[KeyCode], more: &[KeyCode]) -> f32 {
    return keys.any_pressed(more.iter().copied()) as i32 as f32 - keys.any_pressed(less.iter().copied()) as i32 as f32
}

/// What:
///     `fly_keys` fills the `Pilot` resource once per frame from every input device.
///     It reads the keyboard axes for steering,
///     throttle and climbing,
///     the mouse buttons and J and K for guns and bombs,
///     adds the touch stick,
///     lever and buttons from `Fingers`,
///     adds gamepad sticks,
///     triggers and buttons,
///     aims at the point under the mouse or along the right stick,
///     and keeps the `Triggers` taps so a press between two steps still fires.
///     A `menu` local flag swallows the press that closed a menu until both triggers are released.
/// Why:
///     The rules read `Pilot` on every fixed step and must see one combined request from whichever devices are active.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flyKeys(keys, mouse, pads, hand, fingers, pilot, triggers, pointer, up, planes, mode, menu): void {
///   const p: Pilot = { swap: pilot.swap };
///   p.steer = axis(keys, [A, ArrowLeft], [D, ArrowRight]); // and throttle, climb likewise
///   // read mouse, touch and gamepad buttons into held/tapped and aim
///   pilot.value = p;
/// }
/// ```
#[allow(clippy::too_many_arguments)]
fn fly_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    (hand, mut fingers): (Res<Hand>, ResMut<Fingers>),
    mut pilot: ResMut<Pilot>,
    mut triggers: ResMut<Triggers>,
    pointer: Res<Pointer>,
    up: Res<Upgrades>,
    planes: Query<(&planes::Plane, &Body)>,
    mode: Res<State<Mode>>,
    mut menu: Local<bool>,
) {
    /// What:
    ///     `use KeyCode::*;` brings every variant of Bevy's `KeyCode` enum into this function's scope,
    ///     so a key can be named as `KeyA` or `Tab` rather than `KeyCode::KeyA`.
    /// Why:
    ///     The key lists below name several keys each and the short names keep them readable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { KeyA, ArrowLeft, KeyD, ArrowRight, KeyS, Tab, Space } = KeyCode;
    /// ```
    use KeyCode::*;
    let mut p = Pilot { swap: pilot.swap, ..default() };
    p.steer = axis(&keys, &[KeyA, ArrowLeft], &[KeyD, ArrowRight]);
    p.throttle = axis(&keys, &[KeyS, ArrowDown], &[KeyW, ArrowUp]);
    p.climb = axis(&keys, &[ShiftLeft, ShiftRight, ControlLeft], &[Space]);
    let by_mouse = *hand != Hand::Touch;
    let mut held = [by_mouse && mouse.pressed(MouseButton::Left) || keys.pressed(KeyJ), by_mouse && mouse.pressed(MouseButton::Right) || keys.pressed(KeyK)];
    let mut tapped = [by_mouse && mouse.just_pressed(MouseButton::Left) || keys.just_pressed(KeyJ), by_mouse && mouse.just_pressed(MouseButton::Right) || keys.just_pressed(KeyK)];
    p.swap |= keys.just_pressed(Tab);
    let lead = planes.iter().find(|(plane, _)| return plane.lead);
    if let (Some(to), Some((_, b))) = (pointer.at, lead) {
        p.aim = Some(angles_of((to - b.pos).normalize_or(Vec3::Y)));
    }
    if *hand == Hand::Touch {
        p.steer += fingers.stick.x;
        p.climb += fingers.stick.y;
        p.throttle += lead.map_or(0.0, |(l, _)| return fingers.throttle(l));
        held[0] |= fingers.guns;
        held[1] |= fingers.bombs;
        let quick = std::mem::take(&mut fingers.tapped);
        tapped = [tapped[0] || quick[0], tapped[1] || quick[1]];
        p.swap |= std::mem::take(&mut fingers.swap);
    }
    for g in &pads {
        let s = g.left_stick();
        let dead = |v: f32| if v.abs() < 0.18 { return 0.0 } else { return (v - 0.18 * v.signum()) / 0.82 };
        let d = g.dpad();
        p.steer += dead(s.x) + d.x;
        // Push up to climb.
        p.climb += dead(s.y);
        // The right stick turns the guns, all the way over to the edge of what they can reach.
        let r = g.right_stick();
        if r.length() > 0.15
            && let Some((l, _)) = lead
        {
            p.aim = Some((r.clamp_length_max(1.0) * l.kind.arm().cone(&up) * 10.0).round() / 10.0);
        }
        p.throttle += g.get(GamepadButton::RightTrigger2).unwrap_or(0.0) - g.get(GamepadButton::LeftTrigger2).unwrap_or(0.0) + d.y;
        for (i, b) in [[GamepadButton::South, GamepadButton::RightTrigger], [GamepadButton::East, GamepadButton::LeftTrigger]].into_iter().enumerate() {
            held[i] |= g.any_pressed(b);
            tapped[i] |= g.any_just_pressed(b);
        }
        p.swap |= g.just_pressed(GamepadButton::North);
    }
    p.steer = p.steer.clamp(-1.0, 1.0);
    p.climb = p.climb.clamp(-1.0, 1.0);
    p.throttle = p.throttle.clamp(-1.0, 1.0);
    // The press that closed a menu is no shot: let go first.
    *menu = (*menu || mode.is_changed()) && held != [false; 2];
    if *menu {
        *triggers = Triggers::default();
    } else {
        triggers.held = held;
        triggers.owed = [triggers.owed[0] || tapped[0], triggers.owed[1] || tapped[1]];
        [p.guns, p.bombs] = [held[0] || triggers.owed[0], held[1] || triggers.owed[1]];
    }
    *pilot = p;
}

/// One key hands the plane to the computer and takes it back,
/// also in the middle of a flight.
fn auto_key(keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, player: Option<Res<Player>>, mut auto: ResMut<Auto>) {
    if player.is_none() && (keys.just_pressed(KeyCode::KeyC) || pads.iter().any(|g| return g.just_pressed(GamepadButton::Select))) {
        auto.0 = !auto.0;
    }
}
/// What:
///     `auto_pilot` adds a `Bot` resource while `Auto` is true and removes it when `Auto` turns false.
///     The new bot pauses 40 steps over each shop choice so a watching player can follow it,
///     and taking the controls back clears the `Pilot` requests.
/// Why:
///     The computer flies only while its `Bot` resource exists,
///     and the C key or the settings menu toggles `Auto` without touching the bot directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function autoPilot(commands: Commands, auto: Res<Auto>, bot: Option<Res<Bot>>, pilot: Resmut<Pilot>): void {
///   if (auto.value && !bot) { const b = Bot.new(); b.pause = 40; commands.insertResource(b); }
///   else if (!auto.value && bot) { commands.removeResource(Bot); pilot.value = Pilot.default(); }
/// }
/// ```
fn auto_pilot(mut commands: Commands, auto: Res<Auto>, bot: Option<Res<Bot>>, mut pilot: ResMut<Pilot>) {
    if auto.0 && bot.is_none() {
        // It thinks for a moment over each choice in the shop, so that you can follow.
        let mut b = Bot::new();
        b.pause = 40;
        commands.insert_resource(b);
    } else if !auto.0 && bot.is_some() {
        commands.remove_resource::<Bot>();
        *pilot = Pilot::default();
    }
}

/// Pause.
/// The menus see to the rest.
fn menu_keys(keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mode: Res<State<Mode>>, halt: Res<Halt>, mut next: ResMut<NextState<Mode>>, windows: Query<&Window, With<PrimaryWindow>>, mut was_focused: Local<bool>, hand: Res<Hand>, (mut plugs, mut life): (MessageReader<GamepadConnectionEvent>, MessageReader<bevy::window::AppLifecycle>)) {
    // The gamepad you fly with went away.
    let pad_gone = plugs.read().filter(|e| return e.disconnected()).count() > 0 && *hand == Hand::Gamepad;
    let start = pads.iter().any(|g| return g.just_pressed(GamepadButton::Start));
    let focused = windows.iter().next().is_none_or(|w| return w.focused);
    let lost = *was_focused && !focused;
    *was_focused = focused;
    // A phone puts the game away: a call, another app, the screen off.
    let gone = life.read().filter(|l| matches!(l, bevy::window::AppLifecycle::WillSuspend | bevy::window::AppLifecycle::Suspended)).count() > 0 || pad_gone;
    match mode.get() {
        // Not on the very moment a landing or a loss ends the flight.
        Mode::Fly if halt.0 => {}
        Mode::Fly if keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyP, KeyCode::BrowserBack]) || start || lost || gone => next.set(Mode::Paused),
        _ => {}
    }
}

/// Keep the mouse inside the window while flying,
/// and free it in menus.
fn hold_mouse(mode: Res<State<Mode>>, hand: Res<Hand>, bot: Option<Res<Bot>>, mut was: Local<bool>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if !mode.is_changed() && bot.is_some() == *was {
        return;
    }
    *was = bot.is_some();
    let fly = *mode.get() == Mode::Fly && bot.is_none() && *hand != Hand::Touch;
    for mut c in &mut cursor {
        c.visible = !fly;
        c.grab_mode = if fly { CursorGrabMode::Confined } else { CursorGrabMode::None };
    }
}
