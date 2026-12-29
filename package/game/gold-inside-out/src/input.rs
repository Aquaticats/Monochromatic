//! Keys,
//! mouse and gamepad,
//! turned into what the pilot asks for.
use crate::game::bot::Bot;
use crate::settings::Auto;
use crate::touch::{self, Fingers, MouseIsFinger};
use crate::world::terrain::Terrain;
use crate::game::tape::Player;
use crate::game::sights::angles_of;
use crate::game::*;
use crate::render::{ScreenCamera, View};
use bevy::app::RunFixedMainLoop;
use bevy::app::RunFixedMainLoopSystems;
use bevy::input::gamepad::GamepadConnectionEvent;
use bevy::window::CursorMoved;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

/// What the player holds:
/// tips name its keys.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Hand {
    #[cfg_attr(not(target_os = "android"), default)]
    Keys,
    Gamepad,
    #[cfg_attr(target_os = "android", default)]
    Touch,
}
impl Hand {
    pub fn word(self, keys: &'static str, pad: &'static str, touch: &'static str) -> &'static str {
        match self {
            Hand::Keys => keys,
            Hand::Gamepad => pad,
            Hand::Touch => touch,
        }
    }
}
fn which_hand(mut hand: ResMut<Hand>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, touches: Res<Touches>, finger: Option<Res<MouseIsFinger>>) {
    if finger.is_some() || cfg!(target_os = "android") || touches.any_just_pressed() {
        hand.set_if_neq(Hand::Touch);
    } else if keys.get_just_pressed().len() > 0 || mouse.get_just_pressed().len() > 0 {
        hand.set_if_neq(Hand::Keys);
    } else if pads.iter().any(|g| g.get_just_pressed().next().is_some() || g.left_stick().length() > 0.6) {
        hand.set_if_neq(Hand::Gamepad);
    }
}

pub struct InputPlugin;
impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        touch::plug(app);
        app.init_resource::<Hand>().init_resource::<Pointer>().init_resource::<Triggers>().add_systems(PreUpdate, (which_hand, pointer, touch::feel).chain().after(bevy::input::InputSystems)).add_systems(FixedUpdate, seen.after(Step::Last)).add_systems(RunFixedMainLoop, fly_keys.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop).run_if(in_state(Mode::Fly).and_then(not(resource_exists::<Bot>)).and_then(not(resource_exists::<Player>)))).add_systems(Update, (menu_keys, (auto_key, auto_pilot).chain(), hold_mouse));
    }
}

/// The place in the valley under the mouse,
/// or under nothing until the mouse has moved.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Pointer {
    pub at: Option<Vec3>,
    used: bool,
}

/// The triggers:
/// whether they are held,
/// and presses that no step of the rules has seen yet.
/// A quick
/// tap can begin and end between two steps,
/// and still has to count as one.
#[derive(Resource, Default)]
struct Triggers {
    held: [bool; 2],
    owed: [bool; 2],
}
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
    let (Some(terrain), Ok(w), Ok(cam)) = (terrain, window.single(), cam.single()) else { return };
    let Some(c) = w.physical_cursor_position().filter(|_| p.used) else { return };
    // The picture can have bars beside it.
    let (from, size) = cam.viewport.as_ref().map_or((Vec2::ZERO, Vec2::new(w.physical_width() as f32, w.physical_height() as f32)), |v| (v.physical_position.as_vec2(), v.physical_size.as_vec2()));
    let ndc = ((c - from) / size * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE) * Vec2::new(1.0, -1.0);
    // An enemy near the pointer, with a little room around each.
    p.at = Some(near(&view, ndc, 0.012, foes.iter()).map_or_else(|| land_under(&view, ndc, &terrain), |b| b.1));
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
        if d < 1.0 && best.is_none_or(|b| d < b.0) {
            best = Some((d, e, b.pos));
        }
    }
    best.map(|b| (b.1, b.2))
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
    view.pos + ray * t
}

fn axis(keys: &ButtonInput<KeyCode>, less: &[KeyCode], more: &[KeyCode]) -> f32 {
    keys.any_pressed(more.iter().copied()) as i32 as f32 - keys.any_pressed(less.iter().copied()) as i32 as f32
}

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
    use KeyCode::*;
    let mut p = Pilot { swap: pilot.swap, ..default() };
    p.steer = axis(&keys, &[KeyA, ArrowLeft], &[KeyD, ArrowRight]);
    p.throttle = axis(&keys, &[KeyS, ArrowDown], &[KeyW, ArrowUp]);
    p.climb = axis(&keys, &[ShiftLeft, ShiftRight, ControlLeft], &[Space]);
    let by_mouse = *hand != Hand::Touch;
    let mut held = [by_mouse && mouse.pressed(MouseButton::Left) || keys.pressed(KeyJ), by_mouse && mouse.pressed(MouseButton::Right) || keys.pressed(KeyK)];
    let mut tapped = [by_mouse && mouse.just_pressed(MouseButton::Left) || keys.just_pressed(KeyJ), by_mouse && mouse.just_pressed(MouseButton::Right) || keys.just_pressed(KeyK)];
    p.swap |= keys.just_pressed(Tab);
    let lead = planes.iter().find(|(p, _)| p.lead);
    if let (Some(to), Some((_, b))) = (pointer.at, lead) {
        p.aim = Some(angles_of((to - b.pos).normalize_or(Vec3::Y)));
    }
    if *hand == Hand::Touch {
        p.steer += fingers.stick.x;
        p.climb += fingers.stick.y;
        p.throttle += lead.map_or(0.0, |(l, _)| fingers.throttle(l));
        held[0] |= fingers.guns;
        held[1] |= fingers.bombs;
        let quick = std::mem::take(&mut fingers.tapped);
        tapped = [tapped[0] || quick[0], tapped[1] || quick[1]];
        p.swap |= std::mem::take(&mut fingers.swap);
    }
    for g in &pads {
        let s = g.left_stick();
        let dead = |v: f32| if v.abs() < 0.18 { 0.0 } else { (v - 0.18 * v.signum()) / 0.82 };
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
    if player.is_none() && (keys.just_pressed(KeyCode::KeyC) || pads.iter().any(|g| g.just_pressed(GamepadButton::Select))) {
        auto.0 = !auto.0;
    }
}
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
    let gone = plugs.read().filter(|e| e.disconnected()).count() > 0 && *hand == Hand::Gamepad;
    let start = pads.iter().any(|g| g.just_pressed(GamepadButton::Start));
    let focused = windows.iter().next().is_none_or(|w| w.focused);
    let lost = *was_focused && !focused;
    *was_focused = focused;
    // A phone puts the game away: a call, another app, the screen off.
    let gone = life.read().filter(|l| matches!(l, bevy::window::AppLifecycle::WillSuspend | bevy::window::AppLifecycle::Suspended)).count() > 0 || gone;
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
