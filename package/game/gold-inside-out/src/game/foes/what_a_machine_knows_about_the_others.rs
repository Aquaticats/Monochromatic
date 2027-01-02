//! What every machine reads of the planes,
//! the shots and its mates during one step.
//!
//! What:
//!     The record `Mate` holds what one machine knows of another,
//!     and the record `Field` holds the terrain,
//!     the sites,
//!     the planes as marks,
//!     the dangers,
//!     the bombs in the air and the viewpoint.
//! Why:
//!     The one step of every machine reads those things before any machine moves,
//!     so every machine of a step sees the same moment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Mate = { id, kind, at, mark };
//! // type Field = { dt, clock, nav, terrain, sites, marks, moves, mates, shots, bombs, eye };
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the machine `Foe` and its kinds `FoeKind`,
///     the thinking `Danger`,
///     `Mark`,
///     `Moves`,
///     `clear`,
///     `meet_turning`,
///     `prefer`,
///     the targets `Aimed` and `Stance`,
///     the sites `Sites` and the navigation `Nav`,
///     and the tuning table `t`.
/// Why:
///     A machine's field is built from those records and its choices read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// What a machine knows about the others.
#[derive(Clone, Copy)]
pub(super) struct Mate {
    /// The arrival number that orders machines in a step.
    pub(super) id: u32,
    /// What kind of machine this mate is.
    pub(super) kind: FoeKind,
    /// Where the mate is now.
    pub(super) at: Vec3,
    /// The plane it is after,
    /// or 0 for none.
    pub(super) mark: u32,
}

/// Everything the machines look at during one step.
pub(super) struct Field<'a> {
    /// The length of this step in seconds.
    pub(super) dt: f32,
    /// The step number since the run began.
    pub(super) clock: u32,
    /// The navigation graph the ground machines follow.
    pub(super) nav: &'a super::nav::Nav,
    /// The land the machines stand on and drive over.
    pub(super) terrain: &'a Terrain,
    /// The buildings standing and the pads still open.
    pub(super) sites: &'a Sites,
    /// Your flying planes as the enemy sees them.
    pub(super) marks: Vec<Mark>,
    /// What each of them may do next.
    pub(super) moves: Vec<Moves>,
    /// Every other machine in this step and who it is after.
    pub(super) mates: Vec<Mate>,
    /// Shots of your planes on their way,
    /// without the size of whoever must dodge.
    pub(super) shots: Vec<Danger>,
    /// Where bombs will land,
    /// how far they reach,
    /// and when they were seen.
    pub(super) bombs: Vec<(Vec3, f32)>,
    /// Height and place of the viewpoint's plane:
    /// nothing off the screen fires.
    pub(super) eye: Vec2,
}

/// What:
///     The `impl Field` block answers questions every machine asks of the moment:
///     is a place on screen,
///     which plane to shoot and which way to aim,
///     whether a gun reaches,
///     which plane is nearest or hidden,
///     how safe a spot is,
///     and whether a ground machine can drive from one place to another.
/// Why:
///     All machines of a step read the same field,
///     so their answers agree about the planes and the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Field.prototype.onScreen(), .aim(), .duel(), .reaches(), .near(), .hidden(), .safety(), .way()
/// ```
impl Field<'_> {
    /// What:
    ///     `on_screen` says whether a place lies within the strip of the valley the screen shows.
    /// Why:
    ///     Nothing off the screen fires at your planes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function onScreen(self: Field, p: Vec3): boolean;
    /// ```
    pub(super) fn on_screen(&self, p: Vec3) -> bool {
        let (lo, hi) = t::seen(p.z, self.eye.y);
        return (lo + 2.0..hi + 2.0).contains(&(p.y - self.eye.x))
    }
    /// The plane to shoot at,
    /// when the shot would meet it and which way to aim,
    /// so that it leaves
    /// the plane as little room as possible.
    pub(super) fn aim(&self, f: &Foe, gun: Vec3, fan: u32) -> Option<(Mark, f32, Vec3)> {
        let st = f.stats();
        let nose = f.nose();
        let mut best: Option<(f32, Mark, f32, Vec3)> = None;
        for (m, moves) in self.marks.iter().zip(&self.moves) {
            if gun.distance(m.at) > st.range * 1.4 {
                continue;
            }
            // A shot keeps the movement of the gun it came from.
            let ways = moves.ways(gun, st.shot_speed, f.vel, m, fan);
            let Some((share, time, _, way)) = ways.into_iter().take(4).find(|(_, _, spot, way)| return (st.cone >= 180.0 || between(*way, nose) <= st.cone) && gun.distance(*spot) <= st.range && clear(self.terrain, gun, *spot, 4.5)) else { continue };
            let score = prefer(m, time, st.shot_damage * st.burst as f32, f.mark == m.id) * (0.3 + share);
            if best.as_ref().is_none_or(|b| return score > b.0) {
                best = Some((score, *m, time, way));
            }
        }
        return best.map(|b| return (b.1, b.2, b.3))
    }
    /// The plane that a rival's weapon can hit from here,
    /// and which way to point it.
    pub(super) fn duel(&self, f: &Foe, kind: Kind, at: Vec3) -> Option<(Mark, Vec3)> {
        let (st, arm, resting_nose) = (f.stats(), kind.arm(), f.nose());
        let muzzle = arm.muzzle(f.turn(), at);
        let new = Upgrades::default();
        let arc = arm.arc(&new);
        let look = |m: &Mark| {
            let nose = arm.mid(&Stance { terrain: self.terrain, at: muzzle, vel: f.vel, nose: resting_nose, to: Some(m.at - muzzle) });
            if let Some((half, long)) = arc {
                // A blade: is it close enough, and as high?
                let d = m.at + m.vel * 0.12 - muzzle - f.vel * 0.12;
                let up = d.z.arctan2(d.truncate().length()).to_degrees();
                let round = between(d.with_z(0.0), nose) <= half * 0.92;
                return (round && up.abs() <= st.cone && d.length() < long + t::PLANE_SIZE * 0.4).then(|| return (prefer(m, 0.0, st.shot_damage, f.mark == m.id), *m, (m.at - muzzle).normalize_or(nose)));
            }
            let (way, time) = match arm.sight(&new) {
                Some((speed, drop, range)) => {
                    let gun = Barrel { at: muzzle, own: f.vel, speed, drop, drag: arm.drag(), range, mid: nose, half: st.cone };
                    let (way, time) = gun.lead(m.at, m.vel);
                    (way, if time * speed > range { f32::INFINITY } else { time })
                }
                None => ((m.at - muzzle).normalize_or(nose), if m.at.distance(muzzle) < st.range - t::PLANE_SIZE { 0.0 } else { f32::INFINITY }),
            };
            return (time.is_finite() && between(way, nose) <= st.cone && clear(self.terrain, muzzle, m.at, 4.5)).then(|| return (prefer(m, time, st.shot_damage * st.burst as f32, f.mark == m.id), *m, way))
        };
        return self.marks.iter().filter_map(look).max_by(|a, b| return a.0.total_cmp(&b.0)).map(|b| return (b.1, b.2))
    }
    /// Could a gun there reach a plane that keeps its course?
    pub(super) fn reaches(&self, f: &Foe, gun: Vec3) -> bool {
        let st = f.stats();
        return self.marks.iter().any(|m| return meet_turning(gun, st.shot_speed, Vec3::ZERO, m, m.vel).is_some_and(|(_, spot, _)| return gun.distance(spot) <= st.range && clear(self.terrain, gun, spot, 4.5)))
    }
    /// The nearest plane,
    /// clear or not.
    pub(super) fn near(&self, at: Vec3) -> Option<&Mark> {
        return self.marks.iter().min_by(|a, b| return a.at.distance_squared(at).total_cmp(&b.at.distance_squared(at)))
    }
    /// What:
    ///     `hidden` returns the share of your planes whose land blocks the view of a place.
    /// Why:
    ///     A machine loads where your planes cannot see it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hidden(self: Field, at: Vec3): number;
    /// ```
    pub(super) fn hidden(&self, at: Vec3) -> f32 {
        if self.marks.is_empty() {
            return 0.0;
        }
        return self.marks.iter().filter(|m| return !clear(self.terrain, m.at, at, 0.0)).count() as f32 / self.marks.len() as f32
    }
    /// What a ground machine thinks of a spot,
    /// apart from its own weapon.
    pub(super) fn safety(&self, q: Vec2, id: u32, size: f32) -> f32 {
        let mut w = 0.0;
        for (b, reach) in &self.bombs {
            let d = b.truncate().distance(q);
            w -= 2.5 * (1.0 - d / (reach + size * 0.6 + 3.0)).max(0.0);
        }
        for m in &self.marks {
            // Out of the path of a plane that could drop something.
            let ahead = q.y - m.at.y;
            if (-6.0..120.0).contains(&ahead) {
                w -= 0.55 * (1.0 - (q.x - m.at.x).abs() / 16.0).max(0.0);
            }
        }
        for o in &self.mates {
            if o.id != id && o.kind.grounded() {
                w -= 0.8 * (1.0 - o.at.truncate().distance(q) / (size + o.kind.stats().size + 3.0)).max(0.0);
            }
        }
        return w
    }
    /// Can a machine drive from here to there?
    /// Not up walls,
    /// into water or through buildings.
    pub(super) fn way(&self, a: Vec2, b: Vec2, steep: f32, wide: f32) -> bool {
        if b.x.abs() > 56.0 {
            return false;
        }
        let n = (a.distance(b) / 2.0).ceil().max(1.0);
        let mut last = self.terrain.surface(a);
        for k in 1..=n as i32 {
            let p = a.lerp(b, k as f32 / n);
            let h = self.terrain.surface(p);
            if (h - last).abs() > steep || h < super::nav::SHORE {
                return false;
            }
            last = h;
        }
        return !self.terrain.sites.iter().enumerate().any(|(i, s)| return (self.sites.standing(i) || s.kind == Built::Pad) && s.kind != Built::Wall && s.pos.distance(b) < s.r + wide)
    }
}
