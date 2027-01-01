//! Fingers on a screen.
//! The left thumb has a stick,
//! the right one a lever for the speed and a button
//! for bombs.
//! Everywhere else you touch what you want to hit,
//! and the guns fire at it for exactly
//! as long as the finger is down.
use crate::game::foes::Foe;
use crate::game::planes::{Plane, Status};
use crate::game::think::throttle_to;
use crate::game::*;
use crate::input::{Hand, Pointer, land_under, near};
use crate::render::{ScreenCamera, View};
use crate::settings::Auto;
use crate::tuning as t;
use crate::world::terrain::Terrain;
use bevy::input::ButtonState;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow};

/// Where the controls are for a picture of some size,
/// in the units of the interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub stick: Vec2,
    pub stick_r: f32,
    /// Full speed at the top,
    /// backwards at the bottom.
    pub lever: Rect,
    pub bombs: Vec2,
    pub bombs_r: f32,
    /// Swap planes,
    /// the computer,
    /// pause.
    pub top: [Rect; 3],
}
/// Share of the lever below the place where the plane stops.
pub const STOP: f32 = 0.24;
impl Layout {
    pub fn of(size: Vec2) -> Self {
        let button = |i: f32| Rect::from_corners(Vec2::new(size.x - 262.0 - 122.0 * i - 112.0, 16.0), Vec2::new(size.x - 262.0 - 122.0 * i, 68.0));
        Layout {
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
        if (k - STOP).abs() < 0.05 { 0.0 } else { v }
    }
    /// How far up the lever a speed is,
    /// from 0 to 1.
    pub fn share_of(speed: f32) -> f32 {
        if speed < 0.0 { STOP * (1.0 - speed / t::SPEED_MIN) } else { STOP + (1.0 - STOP) * speed / t::SPEED_MAX }.clamp(0.0, 1.0)
    }
}

/// What a finger came down for.
/// It keeps that until it lifts,
/// wherever it slides.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Job {
    /// Where the thumb came down,
    /// which is the middle of the stick for as long as it stays.
    Stick(Vec2),
    Lever,
    Bombs,
    Gun,
    /// A press on a page or a button,
    /// which is over at once.
    Done,
}
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    job: Job,
    /// In the units of the interface.
    at: Vec2,
}

/// The enemy or the spot that was touched last.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    foe: Option<Entity>,
    /// Where the finger was when it found the enemy.
    from: Vec2,
    at: Option<Vec3>,
    /// Seconds for which it still shows after the finger has gone.
    rest: f32,
}

#[derive(Resource, Default)]
pub struct Fingers {
    down: Vec<Finger>,
    mark: Mark,
    who: Option<Entity>,
    /// The stick,
    /// right and up,
    /// from -1 to 1.
    pub stick: Vec2,
    /// The speed that the lever asks for,
    /// until the plane has it.
    pub want: Option<f32>,
    pub guns: bool,
    pub bombs: bool,
    /// Pressed since the keys were read last,
    /// even if the finger is gone again.
    pub tapped: [bool; 2],
    pub swap: bool,
}
impl Fingers {
    /// How the throttle has to stand for the lever.
    pub fn throttle(&self, p: &Plane) -> f32 {
        self.want.map_or(0.0, |v| throttle_to(&p.air, v))
    }
    pub fn holds_lever(&self) -> bool {
        self.down.iter().any(|f| f.job == Job::Lever)
    }
}

/// For trying it out without a touch screen:
/// the mouse is a finger.
#[derive(Resource)]
pub struct MouseIsFinger;

/// Closer than this counts as touching an enemy:
/// about six millimetres on a phone,
/// as a share of
/// half the picture's width.
const ROOM: f32 = 0.085;

pub fn plug(app: &mut App) {
    app.init_resource::<Fingers>().add_systems(PreUpdate, mouse_finger.run_if(resource_exists::<MouseIsFinger>).before(bevy::input::InputSystems));
}

fn mouse_finger(mut out: MessageWriter<TouchInput>, mut buttons: MessageReader<MouseButtonInput>, mut moved: MessageReader<CursorMoved>, window: Query<(Entity, &Window), With<PrimaryWindow>>, mut held: Local<bool>) {
    let Ok((window, w)) = window.single() else { return };
    let Some(position) = w.cursor_position() else { return };
    let mut send = |phase| {
        out.write(TouchInput { phase, position, window, force: None, id: 0 });
    };
    let stirred = moved.read().count() > 0;
    for b in buttons.read().filter(|b| b.button == MouseButton::Left) {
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
    let f = &mut *f;
    if *hand != Hand::Touch {
        *f = Fingers::default();
        return;
    }
    let (Some(terrain), Ok(w), Ok(cam)) = (terrain, window.single(), cam.single()) else { return };
    let (from, size) = cam.viewport.as_ref().map_or((Vec2::ZERO, Vec2::new(w.physical_width() as f32, w.physical_height() as f32)), |v| (v.physical_position.as_vec2(), v.physical_size.as_vec2()));
    let unit = w.scale_factor() * scale.0;
    let lay = Layout::of(size / unit);
    let fly = *mode.get() == Mode::Fly;
    let lead = planes.iter().find(|(_, p)| p.lead);
    if !fly || mode.is_changed() || lead.map(|l| l.0) != f.who {
        // Whatever was held belongs to what is over now.
        f.want = None;
        f.who = lead.map(|l| l.0);
        f.mark = Mark::default();
        if !fly || mode.is_changed() {
            f.down.iter_mut().for_each(|d| d.job = Job::Done);
        }
    }
    let two = planes.iter().filter(|(_, p)| p.status != Status::Lost).count() > 1;
    for e in touches.read() {
        let at = (e.position * w.scale_factor() - from) / unit;
        match e.phase {
            TouchPhase::Started => {
                let job = if !fly {
                    Job::Done
                } else if let Some(i) = lay.top.iter().position(|b| b.inflate(8.0).contains(at)).filter(|&i| i > 0 || two) {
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
                f.down.retain(|d| d.id != e.id);
                f.down.push(Finger { id: e.id, job, at });
            }
            TouchPhase::Moved => f.down.iter_mut().filter(|d| d.id == e.id).for_each(|d| d.at = at),
            TouchPhase::Ended | TouchPhase::Canceled => {}
        }
        // The lever goes where the finger is, also in its last moment.
        if let Some(d) = f.down.iter().find(|d| d.id == e.id && d.job == Job::Lever) {
            f.want = Some(lay.speed_at(d.at.y));
        }
        if f.down.iter().any(|d| d.id == e.id && d.job == Job::Gun) {
            find(&mut f.mark, at * unit / size, &view, &terrain, &foes);
        }
        if matches!(e.phase, TouchPhase::Ended | TouchPhase::Canceled) {
            f.down.retain(|d| d.id != e.id);
        }
    }
    if auto.0 {
        f.down.iter_mut().for_each(|d| d.job = Job::Done);
        f.want = None;
    }
    f.stick = f.down.iter().find_map(|d| if let Job::Stick(from) = d.job { Some((d.at - from) / lay.stick_r * Vec2::new(1.0, -1.0)) } else { None }).map_or(Vec2::ZERO, |s| {
        // A little room in the middle where the thumb can rest.
        let far = s.length();
        if far < 0.12 { Vec2::ZERO } else { s / far * ((far - 0.12) / 0.80).min(1.0) }
    });
    f.bombs = f.down.iter().any(|d| d.job == Job::Bombs);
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
    let gun = f.down.iter().rev().find(|d| d.job == Job::Gun).map(|d| d.at);
    f.guns = gun.is_some();
    if let Some(at) = gun {
        find(&mut f.mark, at * unit / size, &view, &terrain, &foes);
    } else {
        f.mark.rest -= time.delta_secs();
        if f.mark.rest <= 0.0 && !f.tapped[0] {
            f.mark = Mark::default();
        } else if let Some((_, _, b)) = f.mark.foe.and_then(|e| foes.get(e).ok()) {
            f.mark.at = Some(b.pos);
        }
    }
    pointer.at = f.mark.at.filter(|_| fly && !auto.0);
}

/// What is under a finger at `share` of the picture:
/// an enemy close by,
/// which it then follows,
/// or the
/// land with everything that stands on it.
fn find(m: &mut Mark, share: Vec2, view: &View, terrain: &Terrain, foes: &Query<(Entity, &Foe, &Body)>) {
    let ndc = (share * 2.0 - 1.0).clamp(Vec2::NEG_ONE, Vec2::ONE) * Vec2::new(1.0, -1.0);
    m.rest = 0.35;
    if let Some((e, f, b)) = m.foe.and_then(|e| foes.get(e).ok())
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
