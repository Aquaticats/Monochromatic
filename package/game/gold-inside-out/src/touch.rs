//! Fingers on a screen.
//! The left thumb has a stick,
//! the right one a lever for the speed and a button
//! for bombs.
//! Everywhere else you touch what you want to hit,
//! and the guns fire at it for exactly
//! as long as the finger is down.
//!
//! What:
//!     The phone controls:
//!     one stick for steering and climbing,
//!     one lever for the speed,
//!     a bomb button and touches on targets.
//! Why:
//!     A phone has no keyboard or mouse,
//!     so every action maps to a finger placed on the picture,
//!     and the touch messages become the same `Pilot` requests that keys produce.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Each frame, read touch events and set stick, wanted speed, guns and bombs on a Fingers resource.
//! ```
/// What:
///     `Foe` is the Bevy component that holds one enemy machine's state:
///     its kind,
///     hull,
///     position and gun.
/// Why:
///     `find` checks the hull of the enemy that a finger found,
///     so a wrecked enemy stops being followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe } from '../game/foes';
/// ```
use crate::game::foes::Foe;
/// What:
///     Two names from `src/game/planes.rs`:
///     `Plane` is the component with one plane's state,
///     its kind,
///     hull,
///     air and load,
///     and `Status` says whether it is flying,
///     parked on a pad or lost.
/// Why:
///     `feel` looks for the lead plane,
///     reads its air speed and count of planes still in the game.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plane, Status } from '../game/planes';
/// ```
use crate::game::planes::{Plane, Status};
/// What:
///     `throttle_to` returns the throttle setting from -1 to 1 that moves a plane's air speed towards a wanted speed.
/// Why:
///     The speed lever asks for a speed,
///     and `Fingers::throttle` turns that into the throttle that the pilot structs expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { throttleTo } from '../game/think';
/// ```
use crate::game::think::throttle_to;
/// What:
///     `use crate::game::*;` brings the shared names of `src/game/mod.rs` into scope:
///     the `Mode` state enum with `Fly` and `Paused`,
///     the `Body` component with the position of everything in the valley,
///     and the other public types of that module.
/// Why:
///     The touch systems read and write the game state without a list of every rule type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     Four names from `src/input.rs`:
///     `Hand` says which controls are in use,
///     `Pointer` is the place in the valley under the mouse or finger,
///     `land_under` finds the land under a screen position,
///     and `near` finds the enemy whose picture is closest to a screen position.
/// Why:
///     Touch is ignored unless `Hand` is `Touch`,
///     the gun aim is written to `Pointer.at`,
///     and `find` uses `near` and `land_under` to choose an enemy or the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hand, Pointer, landUnder, near } from '../input';
/// ```
use crate::input::{Hand, Pointer, land_under, near};
/// What:
///     Two types from `src/render`:
///     `ScreenCamera` is the marker component on the camera that draws the picture,
///     and `View` is the resource describing where the camera is and how it projects the world onto the screen.
/// Why:
///     `feel` reads the camera viewport to turn physical touch positions into interface units,
///     and `find` projects enemy positions onto the screen with `View`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenCamera, View } from '../render';
/// ```
use crate::render::{ScreenCamera, View};
/// What:
///     `Auto` is a Bevy resource with one Boolean:
///     true while the computer flies your first plane too.
/// Why:
///     The top middle button toggles it,
///     and while it is on a touching finger does not steer or fire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Auto } from '../settings';
/// ```
use crate::settings::Auto;
/// What:
///     `t` is the game's tuning module `src/tuning.rs`,
///     renamed to a short alias.
///     It holds every number worth changing,
///     distances in game units (a plane is 15 wide),
///     times in seconds and speeds in units per second.
/// Why:
///     The lever maps its height to the speeds `SPEED_MIN` and `SPEED_MAX` from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `Terrain` is the Bevy resource holding the valley:
///     its height map,
///     colours and buildings.
///     `surface` at a ground position gives its height.
/// Why:
///     `find` passes it to `land_under`,
///     so a touch that misses every enemy aims at the ground.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Terrain } from '../world/terrain';
/// ```
use crate::world::terrain::Terrain;
/// What:
///     `ButtonState` is Bevy's enum for a button's state:
///     `Pressed` or `Released`.
/// Why:
///     `mouse_finger` reads the state of each left mouse button event,
///     and tracks whether it is `Pressed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ButtonState = 'Pressed' | 'Released';
/// ```
use bevy::input::ButtonState;
/// What:
///     `MouseButtonInput` is Bevy's message for one mouse button change:
///     which `button` it was and its `state`.
/// Why:
///     `mouse_finger` reads these messages to turn the left mouse button into touch start and end events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MouseButtonInput = { button: MouseButton; state: ButtonState; window: Entity };
/// ```
use bevy::input::mouse::MouseButtonInput;
/// What:
///     Two touch types from Bevy:
///     `TouchInput` is the message for one finger event,
///     with `phase`,
///     `position` in physical pixels,
///     `window` and `id`,
///     and `TouchPhase` is the enum `Started`,
///     `Moved`,
///     `Ended` or `Canceled`.
/// Why:
///     `feel` reads `TouchInput` messages,
///     and `mouse_finger` writes them so the mouse can act as one finger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TouchPhase = 'Started' | 'Moved' | 'Ended' | 'Canceled';
/// type TouchInput = { phase: TouchPhase; position: Vec2; window: Entity; force: number | null; id: bigint };
/// ```
use bevy::input::touch::{TouchInput, TouchPhase};
/// What:
///     `bevy::prelude::*` brings Bevy's most used names into scope in one line:
///     the `App` type,
///     `Resource` and `Component` markers,
///     queries such as `Query`,
///     resources `Res` and `ResMut`,
///     message readers and writers,
///     and maths types such as `Vec2`,
///     `Vec3` and `Rect`.
/// Why:
///     This file is a Bevy plugin and system source,
///     so almost every line uses one of those names and a long import list would be noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Query, Res, ResMut, Entity, Vec2, Vec3, Rect } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     Two window types from Bevy:
///     `CursorMoved` is the message that the mouse moved,
///     and `PrimaryWindow` is the marker component on the main game window.
/// Why:
///     `mouse_finger` turns mouse movement while the button is held into touch moves,
///     and both `mouse_finger` and `feel` look up the primary window for its size and cursor position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CursorMoved, PrimaryWindow } from '@bevy/window';
/// ```
use bevy::window::{CursorMoved, PrimaryWindow};

/// Where the controls are for a picture of some size,
/// in the units of the interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Centre of the left thumb stick,
    /// measured in interface units from the picture's top left corner.
    pub stick: Vec2,
    /// Radius in interface units that a push of the stick gives the value 1.
    pub stick_r: f32,
    /// Full speed at the top,
    /// backwards at the bottom.
    pub lever: Rect,
    /// Centre of the bomb button,
    /// measured in interface units from the picture's top left corner.
    pub bombs: Vec2,
    /// Radius of the bomb button in interface units.
    pub bombs_r: f32,
    /// Swap planes,
    /// the computer,
    /// pause.
    pub top: [Rect; 3],
}
/// Share of the lever below the place where the plane stops.
pub const STOP: f32 = 0.24;
/// What:
///     `impl Layout` is an inherent implementation block:
///     Rust puts a type's methods inside `impl Type { ... }`,
///     like methods of a TypeScript class.
/// Why:
///     `of` builds the fixed touch layout from a picture size,
///     and `speed_at` and `share_of` translate between lever height and speed on that same layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Layout {
///   static of(size: Vec2): Layout;
///   speedAt(y: number): number;
///   static shareOf(speed: number): number;
/// }
/// ```
impl Layout {
    /// What:
    ///     `Layout::of` places every touch control for a picture `size` in interface units.
    ///     The stick is 168 units from the left and 128 from the bottom,
    ///     the lever is a rectangle near the right edge,
    ///     the bomb button is beside it,
    ///     and three top buttons sit at the top right.
    /// Why:
    ///     Touch positions come in physical pixels,
    ///     and this layout is in the scaled interface units,
    ///     so the same places hold on screens of different densities.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function of(size: Vec2): Layout {
    ///   const button = (i: number) => rect(size.x - 262 - 122 * i - 112, 16, size.x - 262 - 122 * i, 68);
    ///   return {
    ///     stick: new Vec2(168, size.y - 128), stick_r: 88,
    ///     lever: rect(size.x - 132, size.y - 300, size.x - 84, size.y - 40),
    ///     bombs: new Vec2(size.x - 232, size.y - 104), bombs_r: 54,
    ///     top: [button(2), button(1), button(0)],
    ///   };
    /// }
    /// ```
    pub fn of(size: Vec2) -> Self {
        let button = |i: f32| return Rect::from_corners(Vec2::new(size.x - 262.0 - 122.0 * i - 112.0, 16.0), Vec2::new(size.x - 262.0 - 122.0 * i, 68.0));
        return Layout {
            stick: Vec2::new(168.0, size.y - 128.0),
            stick_r: 88.0,
            lever: Rect::from_corners(Vec2::new(size.x - 132.0, size.y - 300.0), Vec2::new(size.x - 84.0, size.y - 40.0)),
            bombs: Vec2::new(size.x - 232.0, size.y - 104.0),
            bombs_r: 54.0,
            top: [button(2.0), button(1.0), button(0.0)],
        }
    }
    /// The speed for a height on the lever,
    /// and the other way round.
    /// It catches at a standstill.
    fn speed_at(&self, y: f32) -> f32 {
        let k = ((self.lever.max.y - y) / self.lever.height()).clamp(0.0, 1.0);
        let v = if k < STOP { (1.0 - k / STOP) * t::SPEED_MIN } else { (k - STOP) / (1.0 - STOP) * t::SPEED_MAX };
        if (k - STOP).abs() < 0.05 { return 0.0 } else { return v }
    }
    /// How far up the lever a speed is,
    /// from 0 to 1.
    pub fn share_of(speed: f32) -> f32 {
        return if speed < 0.0 { STOP * (1.0 - speed / t::SPEED_MIN) } else { STOP + (1.0 - STOP) * speed / t::SPEED_MAX }.clamp(0.0, 1.0)
    }
}

/// What a finger came down for.
/// It keeps that until it lifts,
/// wherever it slides.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Job {
    /// Where the thumb came down,
    /// which is the middle of the stick for as long as it stays.
    Stick(/** Centre of the stick where the thumb came down. */ Vec2),
    /// A finger on the speed lever,
    /// which keeps setting the wanted speed until it lifts.
    Lever,
    /// A finger on the bomb button,
    /// which holds it down for as long as it stays.
    Bombs,
    /// A finger touching the world,
    /// which fires at what it touched for as long as it stays down.
    Gun,
    /// A press on a page or a button,
    /// which is over at once.
    Done,
}
/// What:
///     `struct Finger` is one finger that is down now:
///     its touch `id`,
///     the `job` it started,
///     and its last place `at` in interface units.
/// Why:
///     Each finger keeps its job from the moment it lands until it lifts,
///     even while it slides,
///     so the stick does not jump to another control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finger = { id: bigint; job: Job; at: Vec2 };
/// ```
#[derive(Clone, Copy, Debug)]
struct Finger {
    /// The touch id that the screen gives this finger for as long as it stays down.
    /// It is `u64`,
    /// the 64-bit unsigned integer of the sibling widths `u32` and `usize`,
    /// because Bevy's `TouchInput.id` is a `u64` and matching it needs no cast.
    id: u64,
    /// What this finger is doing until it lifts.
    job: Job,
    /// In the units of the interface.
    at: Vec2,
}

/// The enemy or the spot that was touched last.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    /// The enemy last found,
    /// followed while the finger stays near its place.
    foe: Option<Entity>,
    /// Where the finger was when it found the enemy.
    from: Vec2,
    /// The point in the valley that the guns aim at,
    /// either an enemy or the land.
    at: Option<Vec3>,
    /// Seconds for which it still shows after the finger has gone.
    rest: f32,
}

/// What:
///     `Fingers` is a Bevy resource holding all touch state for the current frame:
///     the fingers that are down,
///     the last mark and target,
///     the lead plane the jobs belong to,
///     the stick vector,
///     the speed the lever asks for,
///     the gun and bomb flags,
///     quick taps and a swap press.
/// Why:
///     `feel` runs before the game rules and turns touch events into this resource,
///     and `fly_keys` reads it during the fixed steps as the same pilot input that keys produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fingers {
///   down: Finger[] = [];
///   mark: Mark = new Mark();
///   who: Entity | null = null;
///   stick = new Vec2(0, 0);
///   want: number | null = null;
///   guns = false;
///   bombs = false;
///   tapped = [false, false];
///   swap = false;
/// }
/// ```
#[derive(Resource, Default)]
pub struct Fingers {
    /// The fingers on the screen now,
    /// each with its job and last place.
    /// It is a `Vec`,
    /// a growable array whose siblings are the borrowed slice `&[Finger]` and fixed array `[Finger; N]`,
    /// because the number of fingers changes while the player touches.
    down: Vec<Finger>,
    /// What the last touch found:
    /// an enemy or a point on the land,
    /// and how long it stays marked.
    mark: Mark,
    /// The lead plane that the current jobs belong to,
    /// so a swap drops them.
    who: Option<Entity>,
    /// The stick,
    /// right and up,
    /// from -1 to 1.
    pub stick: Vec2,
    /// The speed that the lever asks for,
    /// until the plane has it.
    pub want: Option<f32>,
    /// True while a finger touches the world to fire at it.
    pub guns: bool,
    /// True while a finger holds the bomb button.
    pub bombs: bool,
    /// Pressed since the keys were read last,
    /// even if the finger is gone again.
    pub tapped: [bool; 2],
    /// Set when the top swap button was pressed,
    /// for the next key read to take.
    pub swap: bool,
}
/// What:
///     `impl Fingers` is an inherent implementation block:
///     Rust puts a type's methods inside `impl Type { ... }`,
///     like methods of a TypeScript class.
/// Why:
///     Both helpers read the stored touch state:
///     one produces the throttle from the lever,
///     and one says whether the lever is held now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fingers {
///   throttle(p: Plane): number;
///   holdsLever(): boolean;
/// }
/// ```
impl Fingers {
    /// How the throttle has to stand for the lever.
    pub fn throttle(&self, p: &Plane) -> f32 {
        return self.want.map_or(0.0, |v| return throttle_to(&p.air, v))
    }
    /// Whether any finger is on the speed lever right now.
    pub fn holds_lever(&self) -> bool {
        return self.down.iter().any(|f| return f.job == Job::Lever)
    }
}

/// For trying it out without a touch screen:
/// the mouse is a finger.
#[derive(Resource)]
pub struct MouseIsFinger;

/// Closer than this counts as touching an enemy:
/// about six millimetres on a phone,
/// as a share of half the picture's width.
const ROOM: f32 = 0.085;

/// What:
///     `plug` registers the touch part with a Bevy app.
///     It adds the `Fingers` resource,
///     and the `mouse_finger` system in `PreUpdate` before Bevy's input systems,
///     running only while a `MouseIsFinger` resource exists.
/// Why:
///     The touch state must exist before any system reads it,
///     and mouse events have to be turned into touch messages before the input step that reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void {
///   app.resource(Fingers);
///   app.preUpdate(mouseFinger, { before: InputSystems, runIf: hasResource(MouseIsFinger) });
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<Fingers>().add_systems(PreUpdate, mouse_finger.run_if(resource_exists::<MouseIsFinger>).before(bevy::input::InputSystems));
}

/// What:
///     `mouse_finger` turns the mouse into one finger with id 0.
///     A left button press writes a `TouchInput` with `TouchPhase::Started` at the cursor position,
///     a release writes one with `TouchPhase::Ended`,
///     and cursor movement while the button is held writes `TouchPhase::Moved`.
///     `held` is a `Local<bool>` that keeps its value between frames for this system only.
/// Why:
///     The `--touch` option and the phone layout can be tried with a mouse on a computer,
///     without a touch screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let held = false;
/// function mouseFinger(out: MessageWriter<TouchInput>, buttons: MessageReader<MouseButtonInput>, moved: MessageReader<CursorMoved>): void {
///   const window = singlePrimaryWindow();
///   const pos = cursorPosition();
///   for (const b of leftButtonEvents()) { held = b.state === 'Pressed'; out.write({ phase: held ? 'Started' : 'Ended', position: pos, id: 0n }); }
///   if (moved.count() > 0 && held) out.write({ phase: 'Moved', position: pos, id: 0n });
/// }
/// ```
fn mouse_finger(mut out: MessageWriter<TouchInput>, mut buttons: MessageReader<MouseButtonInput>, mut moved: MessageReader<CursorMoved>, window: Query<(Entity, &Window), With<PrimaryWindow>>, mut held: Local<bool>) {
    let Ok((window_id, shown)) = window.single() else { return };
    let Some(position) = shown.cursor_position() else { return };
    let mut send = |phase| {
        out.write(TouchInput { phase, position, window: window_id, force: None, id: 0 });
    };
    let stirred = moved.read().count() > 0;
    for b in buttons.read().filter(|b| return b.button == MouseButton::Left) {
        *held = b.state == ButtonState::Pressed;
        send(if *held { TouchPhase::Started } else { TouchPhase::Ended });
    }
    if stirred && *held {
        send(TouchPhase::Moved);
    }
}

/// Give every finger its job and see what they all ask for.
#[allow(clippy::too_many_arguments)]
pub fn feel(
    mut f: ResMut<Fingers>,
    mut pointer: ResMut<Pointer>,
    mut touches: MessageReader<TouchInput>,
    (hand, mode, view, scale, time): (Res<Hand>, Res<State<Mode>>, Res<View>, Res<UiScale>, Res<Time>),
    (mut auto, mut next): (ResMut<Auto>, ResMut<NextState<Mode>>),
    terrain: Option<Res<Terrain>>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<&Camera, With<ScreenCamera>>,
    foes: Query<(Entity, &Foe, &Body)>,
    planes: Query<(Entity, &Plane)>,
) {
    if *hand != Hand::Touch {
        *f = Fingers::default();
        return;
    }
    let (Some(land), Ok(w), Ok(camera)) = (terrain, window.single(), cam.single()) else { return };
    let (from, size) = camera.viewport.as_ref().map_or((Vec2::ZERO, Vec2::new(w.physical_width() as f32, w.physical_height() as f32)), |v| return (v.physical_position.as_vec2(), v.physical_size.as_vec2()));
    let unit = w.scale_factor() * scale.0;
    let lay = Layout::of(size / unit);
    let fly = *mode.get() == Mode::Fly;
    let lead = planes.iter().find(|(_, p)| return p.lead);
    if !fly || mode.is_changed() || lead.map(|l| return l.0) != f.who {
        // Whatever was held belongs to what is over now.
        f.want = None;
        f.who = lead.map(|l| return l.0);
        f.mark = Mark::default();
        if !fly || mode.is_changed() {
            f.down.iter_mut().for_each(|d| d.job = Job::Done);
        }
    }
    let two = planes.iter().filter(|(_, p)| return p.status != Status::Lost).count() > 1;
    for e in touches.read() {
        let at = (e.position * w.scale_factor() - from) / unit;
        match e.phase {
            TouchPhase::Started => {
                let job = if !fly {
                    Job::Done
                } else if let Some(i) = lay.top.iter().position(|b| return b.inflate(8.0).contains(at)).filter(|&i| return i > 0 || two) {
                    match i {
                        0 => f.swap = !auto.0,
                        1 => auto.0 = !auto.0,
                        _ => next.set(Mode::Paused),
                    }
                    Job::Done
                } else if auto.0 {
                    // The computer flies.
                    Job::Done
                } else if at.distance(lay.stick) < lay.stick_r * 1.6 {
                    Job::Stick(lay.stick + (at - lay.stick).clamp_length_max(lay.stick_r * 0.5))
                } else if lay.lever.inflate(30.0).contains(at) {
                    Job::Lever
                } else if at.distance(lay.bombs) < lay.bombs_r * 1.2 {
                    f.tapped[1] = true;
                    Job::Bombs
                } else {
                    f.tapped[0] = true;
                    f.mark = Mark::default();
                    Job::Gun
                };
                f.down.retain(|d| return d.id != e.id);
                f.down.push(Finger { id: e.id, job, at });
            }
            TouchPhase::Moved => f.down.iter_mut().filter(|d| return d.id == e.id).for_each(|d| d.at = at),
            TouchPhase::Ended | TouchPhase::Canceled => {}
        }
        // The lever goes where the finger is, also in its last moment.
        if let Some(d) = f.down.iter().find(|d| return d.id == e.id && d.job == Job::Lever) {
            f.want = Some(lay.speed_at(d.at.y));
        }
        if f.down.iter().any(|d| return d.id == e.id && d.job == Job::Gun) {
            find(&mut f.mark, at * unit / size, &view, &land, &foes);
        }
        if matches!(e.phase, TouchPhase::Ended | TouchPhase::Canceled) {
            f.down.retain(|d| return d.id != e.id);
        }
    }
    if auto.0 {
        f.down.iter_mut().for_each(|d| d.job = Job::Done);
        f.want = None;
    }
    f.stick = f.down.iter().find_map(|d| if let Job::Stick(pressed_at) = d.job { return Some((d.at - pressed_at) / lay.stick_r * Vec2::new(1.0, -1.0)) } else { return None }).map_or(Vec2::ZERO, |s| {
        // A little room in the middle where the thumb can rest.
        let far = s.length();
        if far < 0.12 { return Vec2::ZERO } else { return s / far * ((far - 0.12) / 0.80).min(1.0) }
    });
    f.bombs = f.down.iter().any(|d| return d.job == Job::Bombs);
    if !f.holds_lever()
        && let (Some(v), Some((_, p))) = (f.want, lead)
        && p.flying()
        && (p.air.hold - v).abs() < 1.5
        && (p.air.vel.y - v).abs() < 9.0
    {
        // The engine keeps that speed from here on.
        f.want = None;
    }
    // The finger that came last does the aiming.
    let gun = f.down.iter().rev().find(|d| return d.job == Job::Gun).map(|d| return d.at);
    f.guns = gun.is_some();
    if let Some(at) = gun {
        find(&mut f.mark, at * unit / size, &view, &land, &foes);
    } else {
        f.mark.rest -= time.delta_secs();
        if f.mark.rest <= 0.0 && !f.tapped[0] {
            f.mark = Mark::default();
        } else if let Some((_, _, b)) = f.mark.foe.and_then(|e| return foes.get(e).ok()) {
            f.mark.at = Some(b.pos);
        }
    }
    pointer.at = f.mark.at.filter(|_| return fly && !auto.0);
}

/// What is under a finger at `share` of the picture:
/// an enemy close by,
/// which it then follows,
/// or the land with everything that stands on it.
fn find(m: &mut Mark, share: Vec2, view: &View, terrain: &Terrain, foes: &Query<(Entity, &Foe, &Body)>) {
    let ndc = (share * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE) * Vec2::new(1.0, -1.0);
    m.rest = 0.35;
    if let Some((e, f, b)) = m.foe.and_then(|e| return foes.get(e).ok())
        && f.hull > 0.0
        && ndc.distance(m.from) < ROOM * 1.2
        && let (q, z) = view.project(b.pos)
        && z > 5.0
        && q.abs().max_element() < 1.1
    {
        (m.foe, m.at) = (Some(e), Some(b.pos));
        return;
    }
    match near(view, ndc, ROOM, foes.iter()) {
        Some((e, at)) => (m.foe, m.from, m.at) = (Some(e), ndc, Some(at)),
        None => (m.foe, m.at) = (None, Some(land_under(view, ndc, terrain))),
    }
}
