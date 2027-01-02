//! What the heavier weapons look like:
//! shells,
//! missiles,
//! bombs and the blade.
/// Import everything the effects module shares.
/// What:
///     This brings the shared types of the show module into scope,
///     such as `Bits`,
///     `Bit`,
///     `Look`,
///     `Fx`,
///     `Sprites`,
///     `Lamps`,
///     `Terrain`,
///     `Shot`,
///     `Sort`,
///     `Swing`,
///     `Vec3`,
///     `Kind`,
///     `FoeKind`,
///     `REDDISH`,
///     `RED`,
///     `GOLD`,
///     `EMBER`,
///     `t` and `*`.
/// Why:
///     Shells,
/// missiles and bombs are drawn as `Sprites`,
///     light their surroundings through `Lamps` and leave `Bits` behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// Import the state of one swing of the Scythe's blade.
/// What:
///     `Swing` holds how long ago the swing began,
///     which way it goes and how it is tilted and sized.
/// Why:
///     `blade` draws the Scythe's arm from the plane's swing state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Swing } from '../game/arms';
/// ```
use crate::game::arms::Swing;

/// Colour of a shell burst or a side gun for each step of "Bursting shells".
const BRASS: [Vec3; 4] = [Vec3::new(1.75, 1.10, 0.35), Vec3::new(1.95, 0.95, 0.30), Vec3::new(2.15, 0.78, 0.28), Vec3::new(2.4, 0.62, 0.36)];
/// The pink of your own Scythe's blade and the light it leaves.
/// What:
///     A three-number colour in the game's linear light scale,
///     where each of red,
///     green and blue may be brighter than one.
/// Why:
///     The blade and its sparks use the same pink,
///     which stands apart from the red of the enemy's copy.
const PINK: Vec3 = Vec3::new(1.5, 0.45, 1.15);

/// Where a plane's engines burn,
/// as shares of its size,
/// and their colour.
/// What:
///     `fn engines` returns the list of engine places on a plane of kind `k`,
///     in the plane's own axes as shares of `PLANE_SIZE`,
///     and the colour of their light.
/// Why:
///     Each kind of plane has a different number and place of engines,
///     and the display draws them at the back of its picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function engines(k: Kind): [Vec3[], Vec3]
/// ```
pub fn engines(k: Kind) -> (&'static [Vec3], Vec3) {
    /// The engine flame of a plane with one engine at its tail.
    /// What:
    ///     `ONE` is a list of one position,
    ///     on the plane's middle line just before its tail.
    /// Why:
    ///     The Kestrel and the Cinder share this one engine.
    const ONE: [Vec3; 1] = [Vec3::new(0.0, -0.965, 0.02)];
    /// The two engines of the Tempest.
    const TEMPEST: [Vec3; 2] = [Vec3::new(0.085, -0.86, 0.0), Vec3::new(-0.085, -0.86, 0.0)];
    /// The four engines of the Anvil,
    /// two under each wing.
    const ANVIL: [Vec3; 4] = [Vec3::new(0.33, -0.20, 0.075), Vec3::new(-0.33, -0.20, 0.075), Vec3::new(0.62, -0.20, 0.075), Vec3::new(-0.62, -0.20, 0.075)];
    /// The two engines of the Longbow.
    const LONGBOW: [Vec3; 2] = [Vec3::new(0.075, -0.92, 0.01), Vec3::new(-0.075, -0.92, 0.01)];
    /// The two engines of the Scythe.
    const SCYTHE: [Vec3; 2] = [Vec3::new(0.115, -0.75, 0.0), Vec3::new(-0.115, -0.75, 0.0)];
    /// The two engines of the Broadside,
    /// out on its wings.
    const BROADSIDE: [Vec3; 2] = [Vec3::new(0.60, -0.15, 0.19), Vec3::new(-0.60, -0.15, 0.19)];
    /// The two engines of the Falcon.
    const FALCON: [Vec3; 2] = [Vec3::new(0.072, -0.92, 0.0), Vec3::new(-0.072, -0.92, 0.0)];
    match k {
        Kind::Kestrel => return (&ONE, Vec3::new(0.35, 1.1, 1.5)),
        Kind::Tempest => return (&TEMPEST, Vec3::new(0.45, 0.8, 1.9)),
        Kind::Cinder => return (&ONE, Vec3::new(1.7, 0.75, 0.2)),
        Kind::Anvil => return (&ANVIL, Vec3::new(1.5, 1.05, 0.45)),
        Kind::Longbow => return (&LONGBOW, Vec3::new(0.30, 0.95, 1.8)),
        Kind::Scythe => return (&SCYTHE, Vec3::new(1.6, 0.35, 1.2)),
        Kind::Broadside => return (&BROADSIDE, Vec3::new(1.4, 1.15, 0.6)),
        Kind::Falcon => return (&FALCON, Vec3::new(0.35, 1.6, 0.95)),
    }
}
/// Where a copy of a plane glows before its weapon lets go.
/// What:
///     `fn muzzles` returns the places on a plane of kind `k`,
///     in its own axes as shares of its size,
///     where its weapon's glow shows when an enemy copy is about to fire.
/// Why:
///     The player can see a copy's glow before the shot comes,
///     which is the warning the game's rules promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function muzzles(k: Kind): Vec3[]
/// ```
pub fn muzzles(k: Kind) -> &'static [Vec3] {
    /// The two pots of the Cinder's flamethrower,
    /// one under each wing.
    const POTS: [Vec3; 2] = [Vec3::new(0.34, 0.53, -0.02), Vec3::new(-0.34, 0.53, -0.02)];
    /// The muzzle brake of the Longbow's gun,
    /// just below its nose.
    const BRAKE: [Vec3; 1] = [Vec3::new(0.0, 0.99, -0.065)];
    /// The hinge of the Scythe's arm,
    /// on its back.
    const HINGE: [Vec3; 1] = [Vec3::new(0.0, -0.04, 0.20)];
    /// The rows of the Broadside's side guns.
    const ROWS: [Vec3; 4] = [Vec3::new(0.42, 0.35, -0.06), Vec3::new(-0.42, 0.35, -0.06), Vec3::new(0.42, -0.38, -0.06), Vec3::new(-0.42, -0.38, -0.06)];
    /// The rails of the Falcon's missiles.
    const RAILS: [Vec3; 2] = [Vec3::new(0.44, 0.10, -0.08), Vec3::new(-0.44, 0.10, -0.08)];
    /// The nose glow of the planes whose weapon has no glow of its own.
    const NOSE: [Vec3; 1] = [Vec3::new(0.0, 0.92, 0.0)];
    match k {
        Kind::Cinder => return &POTS,
        Kind::Longbow => return &BRAKE,
        Kind::Scythe => return &HINGE,
        Kind::Broadside => return &ROWS,
        Kind::Falcon => return &RAILS,
        _ => return &NOSE,
    }
}

/// Turns what a weapon did into the bits and flashes that show it.
/// What:
///     `fn receive` switches on the effects of the heavier weapons:
///     a cannon's shot,
///     its shell piercing something,
///     a missile launch,
///     a blade's cut and a shell bursting,
///     and adds smoke,
///     sparks,
///     glow and rings to the `Bits` value `b`.
///     Every other kind of effect is left for the other handlers in this module.
/// Why:
///     The rules send effects as plain messages,
///     and this is where the shells and blades of the heavier weapons become pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function receive(b: Bits, m: Fx): void {
///   switch (m.kind) {
///     case 'Cannon': { ... break; }
///     case 'Pierce': { ... break; }
///     case 'Launch': { ... break; }
///     case 'Cut': { ... break; }
///     case 'Pop': { ... break; }
///     default: break;
///   }
/// }
/// ```
pub fn receive(b: &mut Bits, m: &Fx) {
    // What: `match m` switches on the shape of the `Fx` value,
    //       and each arm names the fields this effect carries.
    //       `&mut Bits` lends the list of bits read-write,
    //       so the arm can add to it without moving it.
    // Why:  One message of the rules may add many bits and a flash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (m.kind) { case 'Cannon': ... }
    // ```
    match m {
        Fx::Cannon { at, way, vel, big, foe } => {
            let col = if *foe { REDDISH * 1.9 } else { Vec3::new(1.9, 1.35, 0.62) };
            b.flash(*at, col * 2.6 * *big, 46.0 * big, 0.15);
            b.add(Bit::new(Look::Glow { core: 0.65 }, *at + *way * 2.0, *vel, 0.10, (4.6 * big, 6.4 * big), col));
            b.add(Bit::new(Look::Halo, *at, *vel, 0.20, (8.0 * big, 11.0 * big), col * 0.8));
            b.shake = (b.shake + if *foe { 0.10 } else { 0.32 * big }).min(1.2);
            // Fire out of the brake to both sides, and a ring of smoke around the shell.
            let side = way.any_orthonormal_vector();
            let up = way.cross(side);
            let flat = Quat::from_rotation_arc(Vec3::Z, *way);
            b.add(Bit::new(Look::Ring { thick: 0.42, flat }, *at + *way * 3.0, *vel + *way * 26.0, 0.42, (1.2 * big, 6.5 * big), Vec3::new(0.85, 0.80, 0.75)));
            for i in 0..14 {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                let out = side * a.cos() + up * a.sin();
                let ahead = i % 2 == 0;
                let v = *vel * 0.8 + if ahead { *way * b.within(24.0, 70.0) + out * 5.0 } else { out * b.within(12.0, 26.0) };
                let s = b.within(0.9, 1.6) * big;
                let mut p = Bit::new(Look::Smoke { heat: if *foe { 0.9 } else { 1.1 } }, *at + out * 0.6, v, b.within(0.35, 0.85), (s * 0.7, s * 2.6), Vec3::new(0.30, 0.27, 0.30));
                p.drag = 3.4;
                p.alpha = 0.75;
                b.add(p);
            }
        }
        Fx::Pierce { at, way, foe } => {
            let dir = way.normalize_or(Vec3::Y);
            let col = if *foe { REDDISH * 2.0 } else { Vec3::new(1.8, 1.45, 0.9) };
            b.flash(*at, col * 3.0, 26.0, 0.14);
            b.add(Bit::new(Look::Glow { core: 0.6 }, *at, Vec3::ZERO, 0.12, (3.4, 4.6), col));
            b.add(Bit::new(Look::Ring { thick: 0.30, flat: Quat::from_rotation_arc(Vec3::Z, dir) }, *at, Vec3::ZERO, 0.26, (1.0, 6.0), col));
            // A spray in and a longer one out, along its way.
            for i in 0..16 {
                let s = if i % 4 == 0 { -0.35 } else { 1.0 };
                let v = (dir * s * b.within(26.0, 78.0)) + b.way() * b.within(3.0, 13.0);
                let mut p = Bit::new(Look::Spark, *at, v, b.within(0.16, 0.42), (0.34, 0.08), col * 1.2);
                p.fall = 24.0;
                p.drag = 1.6;
                b.add(p);
            }
        }
        Fx::Launch { at, way, vel, foe } => {
            let col = if *foe { REDDISH * 1.6 } else { Vec3::new(1.8, 1.5, 1.0) };
            b.flash(*at, col * 2.2, 26.0, 0.18);
            for _ in 0..7 {
                let v = *vel * 0.7 - *way * b.within(8.0, 34.0) + b.way() * 4.0;
                let s = b.within(0.7, 1.2);
                let mut p = Bit::new(Look::Smoke { heat: 0.6 }, *at, v, b.within(0.4, 0.9), (s, s * 2.6), Vec3::new(0.58, 0.55, 0.58));
                p.drag = 2.6;
                p.alpha = 0.7;
                b.add(p);
            }
        }
        Fx::Cut { at, way, foe } => {
            let col = if *foe { REDDISH * 2.0 } else { PINK * 1.3 };
            b.flash(*at, col * 3.0, 28.0, 0.16);
            b.shake = (b.shake + 0.16).min(1.0);
            // A bright line along the cut, and sparks that the blade throws on its way.
            for k in [-1.0, 1.0] {
                b.add(Bit::new(Look::Glow { core: 0.7 }, *at + *way * k * 1.5, *way * k * 26.0, 0.14, (2.6, 0.8), col));
            }
            for _ in 0..18 {
                let v = *way * b.within(20.0, 62.0) + b.way() * b.within(4.0, 16.0);
                let mut p = Bit::new(Look::Spark, *at, v, b.within(0.18, 0.46), (0.34, 0.07), col.lerp(Vec3::new(2.0, 1.6, 1.0), 0.4));
                p.fall = 30.0;
                b.add(p);
            }
        }
        Fx::Pop { at, size } => {
            let k = size / 8.0;
            let col = BRASS[((size - 3.0) / 1.9).clamp(0.0, 3.0) as usize];
            b.flash(*at, col * 1.8, 12.0 + size * 2.0, 0.12);
            b.add(Bit::new(Look::Glow { core: 0.55 }, *at, Vec3::ZERO, 0.12, (size * 0.35, size * 0.55), col));
            b.add(Bit::new(Look::Ring { thick: 0.30, flat: Quat::IDENTITY }, *at, Vec3::ZERO, 0.20, (size * 0.25, size * 0.95), col * 0.8));
            for _ in 0..3 {
                let s = b.within(1.0, 2.0) * (0.6 + k);
                let v = b.way() * size;
                let mut p = Bit::new(Look::Smoke { heat: 1.0 }, *at, v, b.within(0.25, 0.5), (s * 0.6, s * 1.5), Vec3::new(0.13, 0.10, 0.11));
                p.drag = 2.0;
                b.add(p);
            }
        }
        _ => {}
    }
}

/// The arm of a Scythe:
/// folded along its back,
/// or stretched out in a swing,
/// with a trail of light.
/// `at` and `q` are the plane's.
/// What:
///     `fn blade` draws the Scythe's picture of an arm at the plane's pose,
///     and adds the light and the trail its swing leaves.
///     `early` is how many seconds ahead of the current step the swing is drawn,
///     which keeps the picture in step with the rules.
/// Why:
///     The blade needs no shot to draw it,
///     so its arm and its trail must be drawn from the swing's own state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blade(out: Sprites, lamps: Lamps, s: Swing, early: number, long: number, at: Vec3, q: Quat, foe: boolean, number: number): void
/// ```
#[allow(clippy::too_many_arguments)]
pub fn blade(out: &mut Sprites, lamps: &mut Lamps, s: &Swing, early: f32, long: f32, at: Vec3, q: Quat, foe: bool, number: u32) {
    let hinge = at + q * (Vec3::new(0.0, -0.04, 0.17) * t::PLANE_SIZE);
    let nose = q * Vec3::Y;
    let flat = Vec3::new(nose.x, nose.y, 0.0).normalize_or(Vec3::Y);
    let mut put = |way: Vec3, length: f32| {
        // The picture has its arm along +x. It was drawn from above, so its top stays up.
        let x = way;
        let z = (Vec3::Z - x * x.z).normalize_or(Vec3::Z);
        let turn = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
        let r = length * 0.515;
        let mid = hinge + way * (r * 0.93);
        if foe {
            out.rival(number, Pic::Blade, mid, r, turn, Vec4::ONE, 0.0, 1.2);
        } else {
            out.picture(Pic::Blade, mid, r, turn, Vec4::ONE, 0.0, 1.0);
        }
    };
    if !s.on() {
        // At rest it points back over the tail, small because it is folded.
        put(q * Vec3::new(0.10, -0.99, 0.10).normalize(), long * 0.50);
        return;
    }
    let age = (s.age + early).clamp(0.0, t::SWING_TIME);
    let col = if foe { REDDISH * 1.7 } else { PINK };
    // It unfolds in the first moment, and folds again in the last.
    let f = age / t::SWING_TIME;
    let grown = |part: f32| return 0.5 + 0.5 * (part * 7.0).min((1.0 - part) * 7.0).clamp(0.0, 1.0);
    put(s.arm(flat, s.angle(age)), s.long * grown(f));
    // The light it leaves behind, for the last moment of its way.
    let right = flat.cross(Vec3::Z);
    let up = (flat + Vec3::Z * s.tilt.to_radians().sin()).normalize();
    let plane = Quat::from_mat3(&Mat3::from_cols(right, up, right.cross(up)));
    let back = s.angle((age - 0.13).max(0.0)) - s.angle(age);
    if back.abs() > 0.5 {
        out.sweep(hinge, s.long * grown(f) * 1.02, plane, s.angle(age).to_radians(), back.to_radians(), col * 1.5, 0.9);
    }
    let tip = hinge + s.arm(flat, s.angle(age)) * s.long * 0.8;
    out.halo(tip, 5.0, col, 0.5);
    lamps.add(tip, col * 2.2, 30.0, 2.6);
}

/// Shells,
/// side guns,
/// missiles and the heavy bombs in the air.
/// What:
///     `fn shot` draws one shot of the heavier kinds at its place `pos`:
///     a Longbow's shell,
///     a Broadside's ball,
///     a missile and a big bomb,
///     each with its trail and its light.
///     `near` is how near the shot is to the viewpoint,
///     `live` says whether it is still flying,
///     and `dt` and `now` are the step's time.
/// Why:
///     These kinds of shot have shapes and trails of their own,
///     unlike the plain bullets drawn elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shot(out: Sprites, bits: Bits, lamps: Lamps, terrain: Terrain, s: Shot, id: number, pos: Vec3, near: number, live: boolean, dt: number, now: number): void
/// ```
#[allow(clippy::too_many_arguments)]
pub fn shot(out: &mut Sprites, bits: &mut Bits, lamps: &mut Lamps, terrain: &Terrain, s: &Shot, id: u32, pos: Vec3, near: f32, live: bool, dt: f32, now: f32) {
    let dir = s.vel.normalize_or(Vec3::Y);
    match s.sort {
        Sort::Slug { big, .. } => {
            let size = 1.0 + big as f32 * 0.24;
            // How much of its force is left.
            let k = (s.damage / t::SLUG_DAMAGE[big as usize]).clamp(0.25, 1.0).sqrt();
            if s.foe {
                out.fired(Fired::Dart, pos - dir * 15.0, pos, 1.5, RED, 1.0, 0.40, 0.0);
                shade(out, terrain, pos, 2.2);
                lamps.add(pos, REDDISH * 2.4, 30.0, 3.0);
            } else {
                let col = Vec3::new(1.9, 1.45, 0.75);
                // Not longer than its way so far: nothing glows behind the muzzle.
                let way = (t::SLUG_RANGE / t::SLUG_SPEED - s.life).max(0.0) * s.vel.length();
                out.streak(pos - dir * (26.0 * size).min(way), pos, 1.05 * size * k, col, 1.0, 0.0);
                out.streak(pos - dir * (46.0 * size).min(way + 8.0), pos - dir * 8.0, 0.7 * size, Vec3::new(0.40, 0.95, 1.7), 0.6 * k, 0.6);
                out.glow(pos, 1.6 * size * k, col, 1.0, 0.6);
                out.halo(pos, 5.0 * size * k, col, 0.5);
                lamps.add(pos, col * 3.0, 36.0, 3.0);
            }
            if live {
                // Rings of torn air stay behind.
                let flat = Quat::from_rotation_arc(Vec3::Z, dir);
                if bits.roll() < dt * 46.0 {
                    bits.add(Bit::new(Look::Ring { thick: 0.22, flat }, pos - dir * bits.seed_share() * 6.0, Vec3::ZERO, 0.34, (0.5 * size, 3.2 * size), if s.foe { REDDISH * 0.9 } else { Vec3::new(0.55, 0.75, 0.95) }));
                }
            }
        }
        Sort::Ball { big, .. } => {
            if s.foe {
                out.fired(Fired::Bead, pos, pos, 1.05, RED, 1.0, 0.42, 0.0);
                shade(out, terrain, pos, 1.3);
                lamps.add(pos, REDDISH * 0.8, 12.0, 1.6);
            } else {
                let col = BRASS[big as usize];
                let r = 0.75 + big as f32 * 0.20;
                out.streak(pos - dir * 7.0, pos, r * 0.8, col, 0.95, 0.0);
                out.glow(pos, r * 1.3, col, 1.0, 0.55);
                lamps.add(pos, col * 0.6, 14.0, 1.0 - near * 0.002);
            }
        }
        Sort::Missile { big, mark, .. } => {
            let size = 2.7 + big as f32 * 0.35;
            let q = gun_turn(dir) * Quat::from_rotation_y(now * 3.0 + id as f32);
            let col = if s.foe { REDDISH * 1.5 } else { Vec3::new(1.8, 1.25, 0.55) };
            if s.foe {
                out.rival(0, Pic::Missile, pos, size, q, Vec4::ONE, 0.0, 1.6);
                out.fired(Fired::Hoop, pos, pos, size * 0.95, RED, if mark != 0 { 0.9 } else { 0.35 }, 0.0, 0.0);
                shade(out, terrain, pos, size);
            } else {
                out.picture(Pic::Missile, pos, size, q, Vec4::ONE, 0.0, 1.6);
            }
            let back = pos - dir * size * 0.85;
            let flick = 0.85 + 0.15 * (now * 70.0 + id as f32).sin();
            out.streak(back - dir * (5.0 + s.vel.length() * 0.03) * flick, back, 0.85, col, 1.0, 0.0);
            out.halo(back, 3.4 * flick, col, 0.8);
            lamps.add(back, col * 2.0, 28.0, 2.4);
            if live {
                let n = dt * 70.0;
                for _ in 0..n as i32 + (bits.roll() < n.fract()) as i32 {
                    let from = back - dir * bits.within(0.0, s.vel.length() * dt);
                    let v = Vec3::new(bits.within(-1.0, 1.0), bits.within(-1.0, 1.0), bits.within(0.0, 1.6));
                    let mut p = Bit::new(Look::Smoke { heat: 0.25 }, from, v, bits.within(0.6, 1.1), (0.55, 2.1), if s.foe { Vec3::new(0.20, 0.09, 0.10) } else { Vec3::new(0.62, 0.60, 0.64) });
                    p.alpha = 0.62;
                    bits.add(p);
                }
            }
        }
        Sort::Bomb { big, pull, .. } if big > 0 => {
            // A real bomb with fins, nose down. The fins glow while they steer.
            let r = 2.2 + big as f32 * 0.35;
            let q = gun_turn(dir) * Quat::from_rotation_y(id as f32);
            out.picture(Pic::Missile, pos, r, q, Vec4::new(0.42, 0.50, 0.62, 1.0), 0.0, 0.0);
            let tail = pos - dir * r * 0.8;
            out.halo(tail, 2.0, GOLD, 0.6);
            let hard = (pull.length() / 60.0).min(1.0);
            if hard > 0.03 {
                let side = pull.normalize_or_zero().extend(0.0);
                out.streak(tail, tail - side * 5.0 * hard - dir * 2.0, 0.35, Vec3::new(0.5, 1.4, 1.7), 0.9 * hard.sqrt(), 1.0);
            }
            out.streak(tail - dir * 6.0, tail, 0.4, Vec3::new(0.8, 0.85, 0.95), 0.30, 1.0);
        }
        _ => {}
    }
}
