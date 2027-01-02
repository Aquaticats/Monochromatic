//! What:
//!     The light,
//!     smoke and night lights around the valley:
//!     lightning arcs and prism beams,
//!     the smoke,
//!     sparks and flashes of every bit,
//!     the arrows over open pads,
//!     and the embers,
//!     ruins and night lights of the buildings.
//! Why:
//!     These last parts of a frame turn the shared effects and building states into light and smoke,
//!     using the camera,
//!     terrain and night to place and colour them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Draw arcs and beams, the bit list and flashes, pad arrows, then building embers and night lights.
//! ```

/// What:
///     `use super::*;` brings everything the staying `show.rs` holds:
///     the frame lists `Sprites`,
///     `Lamps` and `Bits`,
///     the effect shapes `Look`,
///     `Arc` and `Beam`,
///     the building look `BuildingLook` and `BuildingState`,
///     the helpers `lit`,
///     `led` and `neon_hue`,
///     the valley `Terrain` and the sites `Sites`.
/// Why:
///     The bolt painter reads and rewrites `bits.arcs`,
///     the bit painter switches on every `Look`,
///     and the building painter fills `BuildingLook` and adds night lamps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// What:
///     `use super::harm;` brings the `harm` module of the show folder,
///     which draws the marks of damage on buildings.
/// Why:
///     The building painter asks `harm::share` how much of each building is gone and calls `harm::fires` for the fires of a standing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as harm from './harm';
/// ```
use super::harm;
/// What:
///     `use super::what_a_frame_is_drawn_with::FrameDraw;` brings the borrowed frame record.
/// Why:
///     The four painters read and write the frame's lists and world through this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FrameDraw } from './what_a_frame_is_drawn_with';
/// ```
use super::what_a_frame_is_drawn_with::FrameDraw;

/// What:
///     `arcs_and_beams` draws the lightning arcs and the fading prism beams:
///     each arc's jittered strands and small forks,
///     and each beam's wide glow,
///     halo and row of lamps.
/// Why:
///     Lightning is redrawn with new bends from its fixed corners each frame,
///     so the arcs are taken from `bits` while drawn and put back for the mover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function arcsAndBeams(frame: FrameDraw): void {
///   // take bits.arcs, draw every strand with fresh random bends, restore arcs, then draw beams
/// }
/// ```
pub(super) fn arcs_and_beams(frame: &mut FrameDraw) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let bits = &mut *frame.bits;

    // Lightning, drawn anew each frame so it never stands still.
    let arcs = std::mem::take(&mut bits.arcs);
    for a in &arcs {
        let fade = 1.0 - a.age / 0.11;
        // More jumps show as more strands, a faster rhythm as whiter light, a longer reach as thicker bolts.
        let [jumps, fast, long] = a.level.map(|l| return l as f32 / 3.0);
        let blue = if a.foe { Vec3::new(2.4, 0.16, 0.42) } else { Vec3::new(0.30, 0.75, 1.7).lerp(Vec3::new(1.25, 0.75, 2.3), fast) };
        for w in a.points.windows(2) {
            let d = w[1] - w[0];
            let n = ((d.length() / 6.0) as usize).clamp(3, 14);
            let side = d.normalize_or(Vec3::Y).any_orthonormal_vector();
            let up = d.normalize_or(Vec3::Y).cross(side);
            for strand in 0..2 + a.level[0].div_ceil(2) {
                let mut from = w[0];
                let amp = d.length() * 0.055 * [1.0, 1.5, 0.75, 1.15][strand];
                for i in 1..=n {
                    let f = i as f32 / n as f32;
                    let env = (f * std::f32::consts::PI).sin();
                    let (r1, r2) = (bits.within(-1.0, 1.0), bits.within(-1.0, 1.0));
                    let to = if i == n { w[1] } else { w[0] + d * f + (side * r1 + up * r2) * amp * (0.4 + env) };
                    let wide = if strand == 0 { 0.95 + 0.85 * long } else { [0.5, 0.42, 0.34][strand - 1] + 0.15 * long };
                    out.bolt(from, to, wide, blue, fade * if strand == 0 { 1.0 } else { 0.7 });
                    if strand == 0 && bits.roll() < 0.12 + 0.16 * jumps {
                        let v = to + bits.way() * 6.0 + d.normalize_or(Vec3::Y) * 3.0;
                        out.bolt(to, v, 0.35, blue, fade * 0.8);
                    }
                    from = to;
                }
            }
        }
    }
    bits.arcs = arcs;
    for b in &bits.beams {
        let k = 1.0 - b.age / BEAM_TIME;
        let wide = 0.5 + 2.4 * k * k;
        out.fired(Fired::Beam, b.from, b.to, wide, RED, k.sqrt(), 0.55, 0.0);
        out.halo(b.to, 9.0 * k, REDDISH, k);
        for i in 0..6 {
            lamps.add(b.from.lerp(b.to, i as f32 / 5.0), REDDISH * 4.0 * k, 26.0, 3.0);
        }
    }
}

/// What:
///     `smoke_and_sparks` draws every bit that is alive:
///     smoke and flames,
///     glows and halos,
///     sparks,
///     rings,
///     rocks and coins,
///     and then turns each light flash into a lamp.
/// Why:
///     One list of bits holds every effect the game keeps between frames,
///     so one switch on its look draws them all in the order they live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smokeAndSparks(frame: FrameDraw): void {
///   // for each bit: switch on its look and append its sprite; then add a lamp for each flash
/// }
/// ```
pub(super) fn smoke_and_sparks(frame: &mut FrameDraw) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let bits = &mut *frame.bits;

    // Smoke and sparks.
    for b in &bits.list {
        if b.age < 0.0 {
            continue;
        }
        let f = b.age / b.life;
        let size = b.size.0 + (b.size.1 - b.size.0) * (1.0 - (1.0 - f) * (1.0 - f));
        match b.look {
            Look::Smoke { heat } => out.smoke(b.pos, size, b.col, b.alpha * (1.0 - f * f), b.turn, b.seed, f, heat * (1.0 - f * 1.7).max(0.0)),
            Look::Flame { heat, hue } => out.flame(b.pos, size, b.col, b.alpha * (1.0 - f * f), b.turn, b.seed, f, heat * (1.0 - f * 1.3).max(0.0), hue),
            Look::Glow { core } => out.glow(b.pos, size, b.col, b.alpha * (1.0 - f), core),
            Look::Halo => out.halo(b.pos, size, b.col, b.alpha * (1.0 - f) * (1.0 - f)),
            Look::Spark => out.streak(b.pos - b.vel * 0.035, b.pos, size.max(0.05), b.col, 1.0 - f * f, 0.0),
            Look::Ring { thick, flat } => out.ring(b.pos, size, flat, b.col, (1.0 - f) * (1.0 - f), thick, b.seed),
            Look::Rock => {
                let q = Quat::from_euler(EulerRot::XYZ, b.turn, b.turn * 0.7 + b.seed, b.seed);
                out.picture(Pic::Rock, b.pos, size, q, (b.col * 0.8).extend((4.0 * (1.0 - f)).min(1.0)), 0.0, 1.0 - f);
            }
            Look::Coin => {
                out.picture(Pic::Coin, b.pos, size, Quat::from_rotation_z(b.turn) * Quat::from_rotation_x(-0.5), Vec4::ONE, 0.0, 1.1);
                out.halo(b.pos, size * 1.7, GOLD, 0.35);
            }
        }
    }
    for f in &bits.flashes {
        let k = 1.0 - f.age / f.life;
        lamps.add(f.pos, f.col * k * k, f.reach, 5.0 + f.reach * 0.1);
    }
}

/// What:
///     `pad_arrows` draws an arrow over every pad that is still open while the game is in flight.
/// Why:
///     An open pad is where a plane can still land,
///     so the arrow shows where to go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function padArrows(frame: FrameDraw): void {
///   // if live: for each pad site not mine, draw a bobbing arrow above it
/// }
/// ```
pub(super) fn pad_arrows(frame: &mut FrameDraw) {
    let out = &mut *frame.out;
    let terrain = frame.terrain;
    let sites = frame.sites;
    let live = frame.live;
    let now = frame.now;

    // Arrows over pads that are still open.
    if live {
        for (i, s) in terrain.sites.iter().enumerate() {
            if s.kind == Built::Pad && !sites.list[i].mine {
                let at = s.pos.extend(s.base + s.tall + 13.0 + (now * 2.6).sin() * 1.6);
                out.mark(3, at, 4.0, false, std::f32::consts::PI, Vec3::new(1.9, 1.05, 0.28), 0.95, false);
            }
        }
    }
}

/// What:
///     `ruins_and_night_lights` fills the building look of this frame and draws what buildings show:
///     each building's ruin,
///     harm and neon state,
///     the fires of standing buildings,
///     the embers of hot ruins,
///     and the night lamps of pads and other buildings with their colours and flicker.
/// Why:
///     The shaders read one `BuildingState` per site,
///     while the visible lamps and fires of the same sites are drawn into the frame's lists here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruinsAndNightLights(frame: FrameDraw, blook: BuildingLook): void {
///   // clear blook, fill each site's state, cull by depth, draw fires, embers and neon lamps
/// }
/// ```
pub(super) fn ruins_and_night_lights(frame: &mut FrameDraw, blook: &mut BuildingLook) {
    let out = &mut *frame.out;
    let lamps = &mut *frame.lamps;
    let terrain = frame.terrain;
    let sites = frame.sites;
    let view = frame.view;
    let night = frame.night;
    let now = frame.now;

    // Embers glow in the ruins.
    blook.0.clear();
    for (i, s) in sites.list.iter().enumerate() {
        let ruin = if s.used { 1.0 - s.power } else { s.fall.map_or(0.0, |f| return (f * 1.6).min(1.0)) };
        let at = terrain.sites[i];
        // The lights of the night go on one building after the other. Hard hits make them flicker.
        let seed = (i as f32 * 0.618).fract();
        let whole = 1.0 - harm::share(s, at.kind);
        let shaky = at.kind != Built::Pad && whole < 0.45 && ((now * 13.0 + i as f32).sin() + (now * 7.3).sin()) > 0.9;
        let neon = lit(night, 0.10 + 0.75 * seed) * (1.0 - ruin) * if at.kind == Built::Pad { if s.used { 0.0 } else { 1.0 } } else { s.power * s.built } * if shaky { 0.15 } else { 1.0 };
        blook.0.push(BuildingState { power: s.power, flash: s.flash, ruin, heat: s.heat, neon, harm: (1.0 - whole) * (1.0 - ruin) });
        let z = view.project(at.pos.extend(at.base)).1;
        if !(20.0..400.0).contains(&z) {
            continue;
        }
        if s.fall.is_none() {
            harm::fires(out, lamps, terrain, i, 1.0 - whole, now);
        }
        if ruin > 0.5 && s.heat > 0.05 {
            lamps.add(at.pos.extend(at.base + 5.0), Vec3::new(1.5, 0.45, 0.10) * s.heat * (0.85 + 0.15 * (now * 9.0 + i as f32).sin()), at.r * 2.2, 0.8);
        }
        if neon <= 0.0 {
            continue;
        }
        let hue = neon_hue(at.kind as u32, i) + now * 0.03;
        match at.kind {
            Built::Pad => {
                let col = if s.mine { Vec3::new(0.85, 0.50, 0.14) } else { Vec3::new(1.00, 0.16, 0.44) };
                lamps.add(at.pos.extend(at.base + at.tall + 5.0), col * neon * (0.9 + 0.1 * (now * 2.4).sin()), at.r * 2.4 + 8.0, 1.6);
            }
            _ => {
                // Two colours, one on each side of the front.
                let r = at.r * if at.kind == Built::Wall { 0.9 } else { 1.05 };
                for (side, turn) in [(-1.0, 0.0), (1.0, 0.28)] {
                    let p = at.pos + Vec2::new(side * r, -r.min(16.0) * 0.8 - 2.0);
                    let height = (at.base + (at.tall * 0.35).min(11.0)).max(terrain.surface(p) + 5.0);
                    lamps.add(p.extend(height), led(hue + turn) * 0.62 * neon, at.r.min(16.0) * 1.7 + 14.0, 1.0);
                }
            }
        }
    }
}
