//! What:
//!     The enemy machines of every kind and the wrecks that were shot down:
//!     each machine's picture,
//!     gun,
//!     charge glow,
//!     night lamps,
//!     trail,
//!     wake and height line,
//!     its harm marks,
//!     fire and smoke,
//!     and each wreck still going with its fire and smoke.
//! Why:
//!     Every machine kind has its own parts and lamps,
//!     while all of them share one pass for night lamps,
//!     harm marks and burning,
//!     and wrecks use the picture of what they were.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Draw every enemy machine and its lights and harm, then every wreck still moving.
//! ```

/// What:
///     `use super::*;` brings everything the staying `show.rs` holds:
///     the frame lists `Sprites`,
///     `Lamps` and `Bits`,
///     the machine `Foe`,
///     `FoeKind` and `gun_height`,
///     the wreck `Wreck` and `What`,
///     the gun turn and night helpers `lit`,
///     `led`,
///     `height_cue`,
///     the picture helpers and the tuning module `t`.
/// Why:
///     The machine painter switches on every `FoeKind`,
///     reads its body and stats and appends pictures,
///     lights and smoke to the frame lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// What:
///     `use super::arms;` brings the `arms` module of the show folder,
///     which draws the Scythe's blade and gives a plane's muzzle places.
/// Why:
///     A rival of kind Scythe draws its swinging blade and every rival draws its glowing muzzles through `arms`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './arms';
/// ```
use super::arms;
/// What:
///     `use super::harm;` brings the `harm` module of the show folder,
///     which draws the smoke and marks of damage.
/// Why:
///     Every machine ends its pass with `harm::machine` for its smoke and damage marks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as harm from './harm';
/// ```
use super::harm;
/// What:
///     `use super::what_a_frame_is_drawn_with::{FrameDraw, cast};` brings the borrowed frame record and the shadow caster helper.
/// Why:
///     A machine or wreck appends its sprites and lights through `FrameDraw` and casts its shadow with `cast`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cast, type FrameDraw } from './what_a_frame_is_drawn_with';
/// ```
use super::what_a_frame_is_drawn_with::{FrameDraw, cast};

/// What:
///     `struct MachineLook<'a>` holds the values the kind switch needs to draw one machine:
///     the machine itself,
///     its place and rotation,
///     its stats,
///     its hit flash,
///     gun charge and colour,
///     and how much of its hull is gone.
/// Why:
///     The kind switch reads all of these together,
///     so one small borrowed record keeps its argument list short while the lines of each arm stay where they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineLook = { f: Foe; pos: Vec3; q: Quat; st: FoeStats; fl: number; charge: number; hue: Vec3; harm: number };
/// ```
#[derive(Clone, Copy)]
struct MachineLook<'a> {
    /// What:
    ///     `f` is the machine being drawn.
    /// Why:
    ///     Its kind,
    ///     aim,
    ///     number,
    ///     velocity and charge decide the pictures and marks.
    foe: &'a Foe,
    /// What:
    ///     `pos` is where the machine's body is drawn this frame.
    /// Why:
    ///     Every part of the machine is placed around this point.
    pos: Vec3,
    /// What:
    ///     `turn` is the machine's rotation this frame.
    /// Why:
    ///     Its picture,
    ///     gun and parts are turned by it.
    turn: Quat,
    /// What:
    ///     `stats` is the machine kind's tuned hull,
    ///     size and range.
    /// Why:
    ///     The kind arms scale their pictures and check the prism's reach with it.
    stats: &'static t::FoeStats,
    /// What:
    ///     `flash` is how brightly the machine is lit by a fresh hit.
    /// Why:
    ///     Every kind passes it as the flash of its pictures.
    flash: f32,
    /// What:
    ///     `charge` is how close the gun is to firing,
    ///     squared.
    /// Why:
    ///     Guns and eyes glow brighter with it.
    charge: f32,
    /// What:
    ///     `hue` is the reddish colour of an enemy machine's lights.
    /// Why:
    ///     Most kinds use it for their halo and lamps.
    hue: Vec3,
    /// What:
    ///     `harm` is the share of the machine's hull that is gone.
    /// Why:
    ///     Crystal,
    ///     prism and mine halos fade with it.
    harm: f32,
}

/// What:
///     `machines` draws every enemy machine on screen:
///     its night lamps,
///     its body according to its kind,
///     the harm marks on what it drew,
///     its burning flames and its damage smoke.
/// Why:
///     All machines share one pass so their pictures and lights are added in query order,
///     and the kind switch is one function of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machines(frame: FrameDraw, foes: Query<(Foe, Body)>): void {
///   // per machine: cull by depth, night lamps, kind picture, harm marks, fire and smoke
/// }
/// ```
pub(super) fn machines(frame: &mut FrameDraw, foes: &Query<(&Foe, &Body)>) {
    let view = frame.view;
    let k = frame.k;
    let live = frame.live;
    let dt = frame.dt;
    let now = frame.now;
    let night = frame.night;

    // Machines.
    for (f, b) in foes {
        let pos = b.prev.lerp(b.pos, k);
        let z = view.project(pos).1;
        if !(10.0..430.0).contains(&z) {
            continue;
        }
        let st = f.stats();
        let q = f.turn();
        // A gun glows brighter the closer it is to firing, and full on while it waits for a shot.
        let ready = ((f.loaded() - 0.55) / 0.45).max(0.0);
        let charge = ready * ready;
        // Enough to see that it was hit, never so much that you can't see what it is.
        let fl = f.flash * if matches!(f.kind, FoeKind::Rival(_)) { 0.42 } else { 0.62 };
        let hue = REDDISH * 1.1;
        // Lamps for the night: one that shows the machine itself, and headlights for what drives or sails.
        let on = lit(night, (b.id as f32 * 0.618).fract());
        if on > 0.0 {
            let own = led(0.62 + 0.30 * (b.id as f32 * 0.377).fract());
            let top = pos + Vec3::new(0.0, -st.size * 0.55, st.size * 0.80);
            if !matches!(f.kind, FoeKind::Mine | FoeKind::Seeker) {
                frame.lamps.add(top, own.lerp(Vec3::splat(0.8), 0.35) * 0.75 * on, st.size * 1.7 + 5.0, 1.6);
            }
            match f.kind {
                FoeKind::Tank | FoeKind::Boat | FoeKind::Golem => {
                    let high = if f.kind == FoeKind::Golem { st.size * 0.35 } else { 2.4 };
                    let nose = pos + q * Vec3::new(0.0, st.size * 0.70, high);
                    frame.lamps.spot(nose, q * Vec3::new(0.0, 0.97, -0.10 - high * 0.02), Vec3::new(1.15, 1.05, 1.40) * on, 62.0, 24.0, 1.7);
                    for side in [-1.0, 1.0] {
                        frame.out.glow(nose + q * Vec3::X * side * st.size * 0.22, 0.9, Vec3::new(1.2, 1.15, 1.5), 0.9 * on, 0.4);
                    }
                }
                FoeKind::Wraith | FoeKind::Scarab | FoeKind::Manta | FoeKind::Rival(_) => frame.lamps.add(pos - Vec3::Z * 3.0, own * 0.8 * on, 30.0, 1.2),
                _ => {}
            }
        }
        let harm = 1.0 - f.hull / st.hull;
        let from = frame.out.list.len();
        machine_picture(frame, MachineLook { foe: f, pos, turn: q, stats: st, flash: fl, charge, hue, harm });
        // Whatever was drawn for it shows what it has taken, of every kind.
        frame.out.worn(from, harm, false, b.id);
        if f.burns.on() {
            ablaze(frame.out, frame.bits, frame.lamps, live, dt, pos, st.size, f.vel, now);
        }
        harm::machine(frame.out, frame.bits, frame.lamps, if live { dt } else { 0.0 }, f, pos, q, harm, now);
    }
}

/// What:
///     `machine_picture` draws one machine's body and its own parts according to its kind,
///     from crystal and tank to prism,
///     golem,
///     manta,
///     seeker,
///     wraith and scarab,
///     rival and mine,
///     with each kind's glow,
///     lamps and shadow.
/// Why:
///     The kinds have different pictures and parts,
///     so their switch is kept apart from the shared pass over all machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machinePicture(frame: FrameDraw, look: MachineLook): void {
///   // switch on look.foe.kind and draw its pictures, halos, lamps and caster
/// }
/// ```
fn machine_picture(frame: &mut FrameDraw, look: MachineLook) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let bits = &mut *frame.bits;
    let casters = &mut *frame.casters;
    let view = frame.view;
    let terrain = frame.terrain;
    let k = frame.k;
    let live = frame.live;
    let dt = frame.dt;
    let now = frame.now;
    let MachineLook { foe: f, pos, turn: q, stats: st, flash: fl, charge, hue, harm } = look;

    match f.kind {
        FoeKind::Crystal { .. } => {
            out.stamped(f.number, Pic::Crystal, pos, st.size, q, Vec4::ONE, fl, 0.8 + charge * 1.6);
            // It loses its light as it breaks, but still shows when it is about to fire.
            out.halo(pos, 9.0 + charge * 6.0, hue, 0.30 * (1.0 - 0.8 * harm) + charge * 0.6);
            lamps.add(pos, hue * (1.0 - 0.6 * harm + charge * 2.0), 34.0, 2.5);
            cast(view, casters, Pic::Crystal, pos, st.size, q, 0.5);
        }
        FoeKind::Tank => {
            out.stamped(f.number, Pic::Crawler, pos, st.size, q, Vec4::ONE, fl, 1.0);
            let gq = gun_turn(f.aim);
            out.stamped(f.number, Pic::Cannon, pos + q * gun_height(f), st.size * 0.70, gq, Vec4::ONE, fl, 1.0 + charge * 1.5);
            if charge > 0.0 {
                out.halo(pos + q * gun_height(f) + f.aim * st.size * 0.65, 2.0 + charge * 2.6, hue, charge);
            }
            cast(view, casters, Pic::Crawler, pos, st.size, q, 0.75);
        }
        FoeKind::Boat => {
            out.stamped(f.number, Pic::Gunboat, pos + Vec3::Z * 0.9, st.size, q, Vec4::ONE, fl, 1.0);
            let gq = gun_turn(f.aim);
            let seat = pos + q * Vec3::new(0.0, 3.0, 2.3);
            out.stamped(f.number, Pic::Cannon, seat, st.size * 0.32, gq, Vec4::ONE, fl, 1.0 + charge * 1.5);
            if charge > 0.0 {
                out.halo(seat + f.aim * 3.0, 1.6 + charge * 2.4, hue, charge);
            }
            lamps.add(pos + Vec3::Z * 8.0, hue * 0.9, 26.0, 1.5);
            cast(view, casters, Pic::Gunboat, pos + Vec3::Z * 0.9, st.size, q, 0.7);
            // A wake behind it.
            for i in 0..5 {
                let d = 5.5 + i as f32 * 2.4;
                let s = q * Vec3::Y;
                out.ring((pos - s * d).with_z(WATER + 0.1), 1.6 + i as f32 * 0.75, Quat::IDENTITY, Vec3::new(0.30, 0.42, 0.52), 0.55 - i as f32 * 0.10, 0.4, i as f32 + now * 0.05);
            }
        }
        FoeKind::Prism { .. } => {
            let gq = gun_turn(f.aim);
            let heat = f.charge / t::BEAM_CHARGE;
            out.stamped(f.number, Pic::Prism, pos, st.size, gq, Vec4::ONE, fl, 0.9 + charge * 0.6 + heat * 2.2);
            let eye = pos + f.aim * st.size * 0.5;
            out.halo(eye, 5.0 + heat * 9.0, REDDISH, 0.30 * (1.0 - 0.6 * harm) + 0.25 * charge + heat * 0.6);
            lamps.add(pos, REDDISH * (0.8 - 0.5 * harm + heat * 4.0), 34.0, 2.5);
            cast(view, casters, Pic::Prism, pos, st.size, gq, 0.6);
            if f.charge > 0.0 {
                // The line it is about to burn, brighter and steadier as it fills.
                let mut end = eye;
                while eye.distance(end) < st.range * 1.15 && end.z > terrain.surface(end.truncate()) {
                    end += f.aim * 3.0;
                }
                let blink = if heat > 0.7 { 0.75 + 0.25 * (now * 60.0).sin() } else { 1.0 };
                out.fired(Fired::Beam, eye, end, 0.16 + heat * 0.26, RED, (0.35 + heat * 0.65) * blink, heat * 0.42, 0.0);
                // Light gathers at the eye.
                for i in 0..6 {
                    let a = i as f32 * 1.047 + now * 3.0;
                    let r = (1.0 - (heat * 3.0 + i as f32 / 6.0).fract()) * 7.0;
                    let side = f.aim.any_orthonormal_vector();
                    let up = f.aim.cross(side);
                    out.glow(eye + (side * a.cos() + up * a.sin()) * r, 0.7, REDDISH * 1.4, heat, 0.4);
                }
            }
        }
        FoeKind::Golem => {
            // It rocks from foot to foot as it walks.
            let walking = f.vel.length_squared() > 0.5;
            let step = (f.age * 5.2).sin();
            let pose = if walking { q * Quat::from_rotation_y(step * 0.085) * Quat::from_rotation_z(step * 0.06) } else { q };
            let stepped = pos + if walking { Vec3::Z * (f.age * 5.2).cos().abs() * 0.7 } else { Vec3::ZERO };
            out.stamped(f.number, Pic::Golem, stepped, st.size, pose, Vec4::ONE, fl, 0.9 + charge * 1.4);
            let pot = stepped + pose * Vec3::new(0.0, -0.02, 0.78) * st.size;
            out.halo(pot, 3.5 + charge * 5.0, FIRE, 0.35 + charge * 0.65);
            lamps.add(pot, FIRE * (1.0 + charge * 2.5), 32.0, 2.2);
            cast(view, casters, Pic::Golem, stepped, st.size, pose, 0.75);
        }
        FoeKind::Manta => {
            // Its wings beat slowly.
            let flap = q * Quat::from_rotation_x((now * 2.6 + pos.y * 0.01).sin() * 0.05);
            out.stamped(f.number, Pic::Manta, pos, st.size, flap, Vec4::ONE, fl, 0.9 + charge * 0.8);
            cast(view, casters, Pic::Manta, pos, st.size, flap, 0.75);
            for side in [-1.0, 1.0] {
                out.halo(pos + flap * Vec3::new(side * 4.6, 2.4, -1.1), 1.8 + charge * 3.4, LIME, 0.35 + charge * 0.65);
            }
            lamps.add(pos, LIME * (0.6 + charge), 26.0, 1.2);
            height_cue(out, terrain, pos, LIME);
        }
        FoeKind::Seeker => {
            let gq = gun_turn(f.vel.normalize_or(-Vec3::Y));
            out.picture(Pic::Seeker, pos, st.size, gq, Vec4::ONE, fl, 1.4);
            let back = pos - f.vel.normalize_or(Vec3::Y) * st.size * 0.7;
            out.halo(pos, 5.4, LIME, 0.6);
            out.streak(back - f.vel * 0.11, back, 0.8, LIME * 1.2, 0.9, 0.0);
            lamps.add(pos, LIME * 1.6, 20.0, 1.9);
            if live && bits.roll() < dt * 34.0 {
                let mut p = Bit::new(Look::Smoke { heat: 0.2 }, back, Vec3::Z * 1.5, 0.7, (0.6, 1.7), Vec3::new(0.10, 0.16, 0.09));
                p.alpha = 0.6;
                bits.add(p);
            }
            height_cue(out, terrain, pos, LIME);
        }
        FoeKind::Wraith | FoeKind::Scarab => {
            let scarab = f.kind == FoeKind::Scarab;
            let pic = if scarab { Pic::Scarab } else { Pic::Wraith };
            out.stamped(f.number, pic, pos, st.size, q, Vec4::ONE, fl, 1.0 + charge);
            cast(view, casters, pic, pos, st.size, q, 0.7);
            let eye = pos + q * if scarab { Vec3::new(0.0, 5.0, 0.6) } else { Vec3::new(0.0, 2.9, 0.7) };
            let c = if scarab { FIRE } else { hue };
            out.halo(eye, 2.2 + charge * 4.0, c, 0.35 + charge * 0.65);
            if !scarab {
                out.streak(pos + Vec3::Y * 13.0, pos + Vec3::Y * 4.5, 0.6, hue * 0.8, 0.55, 0.0);
            }
            height_cue(out, terrain, pos, c);
        }
        FoeKind::Rival(kind) => {
            let pic = rival_pic(kind);
            out.rival(f.number, pic, pos, st.size, q, Vec4::ONE, fl, 1.0 + charge);
            cast(view, casters, pic, pos, st.size, q, 0.8);
            let tail = pos + q * Vec3::new(0.0, -0.9 * st.size, 0.0);
            out.streak(tail - q * Vec3::Y * 6.0, tail, 0.9, REDDISH * 1.2, 0.9, 0.0);
            // The weapon glows up just before it lets go.
            let hot = (f.charge / t::RIVAL_CHARGE).clamp(0.0, 1.0);
            if kind == Kind::Scythe {
                arms::blade(out, lamps, &f.swing, if live { (k - 1.0) / 60.0 } else { 0.0 }, t::SWING_LONG[0], pos, q, true, f.number);
            }
            for m in arms::muzzles(kind) {
                let at = pos + q * (*m * st.size);
                out.halo(at, 1.8 + 6.5 * hot, REDDISH * 1.3, 0.35 + 0.65 * hot);
                if hot > 0.0 {
                    out.glow(at, 0.8 + 1.8 * hot, REDDISH * 1.5, hot, 0.6);
                }
            }
            lamps.add(pos + q * Vec3::Y * st.size, REDDISH * (0.7 + 2.2 * hot), 24.0 + 8.0 * hot, 1.6);
            height_cue(out, terrain, pos, hue);
        }
        FoeKind::Mine => {
            out.stamped(f.number, Pic::Mine, pos, st.size, q * Quat::from_rotation_x(0.35), Vec4::ONE, fl, 0.8 + 0.5 * (now * 4.0 + pos.x).sin());
            out.halo(pos, 7.0, hue, (0.28 + 0.14 * (now * 4.0 + pos.x).sin()) * (1.0 - 0.5 * harm));
            cast(view, casters, Pic::Mine, pos, st.size, q, 0.7);
            height_cue(out, terrain, pos, hue);
        }
    }
}

/// What:
///     `wrecks` draws what was shot down and is still going:
///     the burnt picture of what it was,
///     its harm marks,
///     its shadow,
///     its fire halo and light,
///     and its smoke while the game is in flight.
/// Why:
///     A wreck keeps moving and burning for a while,
///     so it is drawn from what it was and its body each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrecks(frame: FrameDraw, wrecks: Query<(Wreck, Body)>): void {
///   // for each wreck: burnt picture, shadow, fire halo and light, optional smoke
/// }
/// ```
pub(super) fn wrecks(frame: &mut FrameDraw, wrecks: &Query<(&Wreck, &Body)>) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let bits = &mut *frame.bits;
    let casters = &mut *frame.casters;
    let view = frame.view;
    let k = frame.k;
    let live = frame.live;
    let dt = frame.dt;
    let now = frame.now;

    // What was shot down, still going.
    for (w, b) in wrecks {
        let pos = b.prev.lerp(b.pos, k);
        let pic = match w.what {
            What::Plane(kind) => plane_pic(kind),
            What::Foe(FoeKind::Scarab) => Pic::Scarab,
            What::Foe(FoeKind::Manta) => Pic::Manta,
            What::Foe(FoeKind::Rival(kind)) => rival_pic(kind),
            What::Foe(_) => Pic::Wraith,
        };
        let burnt = Vec4::new(0.42, 0.34, 0.36, 1.0);
        let from = out.list.len();
        if matches!(w.what, What::Foe(FoeKind::Rival(_))) {
            out.rival(w.number, pic, pos, w.size, w.turn, burnt, 0.0, 0.4);
        } else {
            out.stamped(w.number, pic, pos, w.size, w.turn, burnt, 0.0, 0.4);
        }
        out.worn(from, 1.0, false, b.id);
        cast(view, casters, pic, pos, w.size, w.turn, 0.7);
        out.halo(pos, w.size * 0.9, FIRE, 0.55 + 0.2 * (now * 31.0).sin());
        lamps.add(pos, FIRE * 2.0, w.size * 3.4, 2.4);
        if live {
            for _ in 0..(dt * 60.0 + bits.roll()) as i32 {
                let off = bits.way() * w.size * 0.35;
                let mut p = Bit::new(Look::Smoke { heat: 1.0 }, pos + off, w.vel * 0.45 + Vec3::Z * 4.0, bits.within(0.6, 1.3), (w.size * 0.22, w.size * 0.50), Vec3::new(0.07, 0.055, 0.075));
                p.drag = 1.2;
                bits.add(p);
            }
        }
    }
}
