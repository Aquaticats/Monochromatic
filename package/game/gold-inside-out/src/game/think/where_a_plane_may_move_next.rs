//! The ten moves one of your planes may make next,
//! and how open each one still is.
//!
//! What:
//!     `MOVES` counts the moves tried for a plane,
//!     the record `Moves` holds each move and how open it still is,
//!     its `of` builds the records from a mark and the shots on their way,
//!     its `burst` picks the place a burst catches the most moves,
//!     and its `ways` lists the ways to fire,
//!     best first,
//!     with `hull_half` and `near` giving the size of a plane that shots can hit.
//! Why:
//!     The machines choose shots that cover as many of a plane's next moves as they can,
//!     so they need one list of those moves and how open each is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const MOVES = 10; type Moves = { way: Vec3[]; open: number[] };
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/think.rs` into this file:
///     the mark `Mark`,
///     the danger `Danger` and the shot geometry `meet_turning`,
///     the terrain `Terrain`,
///     the tuning table `t`,
///     and the vector and quaternion names `Vec3`,
///     `Quat`.
/// Why:
///     A move's place and openness are worked out from the mark,
///     the shots and the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as think from './index';
/// ```
use super::*;

/// The moves a plane may make next.
pub const MOVES: usize = 10;

/// What one of your planes may do next,
/// and how open each of those moves still is:
/// a move that a
/// shot on its way already takes care of needs no second one.
/// This way the machines cover for each
/// other without a word,
/// and leave as little room as they can.
#[derive(Clone, Copy, Debug)]
pub struct Moves {
    /// The speed and direction of each move a plane may make next.
    way: [Vec3; MOVES],
    /// How open each of those moves still is,
    /// from 0 to 2.
    open: [f32; MOVES],
}

/// What:
///     The `impl Moves` block builds the moves of a plane from the shots on their way,
///     places a plane after a time,
///     finds the place a burst catches the most moves,
///     and lists the ways to fire that cover the most open moves.
/// Why:
///     The machines pick shots and spots from one list of what a plane may do next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Moves.of(mark, shots, terrain); moves.place(); moves.burst(); moves.ways()
/// ```
impl Moves {
    /// What:
    ///     `of(m, shots, terrain)` builds the ten moves for mark `m`:
    ///     going on as now,
    ///     and each mix of steer,
    ///     climb and straight on,
    ///     scored by how far the shots on their way and the land close them.
    /// Why:
    ///     A machine needs to know which places a plane can still reach before it fires.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function movesOf(m: Mark, shots: Danger[], terrain: Terrain): Moves;
    /// ```
    pub fn of(m: &Mark, shots: &[Danger], terrain: &Terrain) -> Moves {
        let mut it = Moves { way: [m.vel; MOVES], open: [0.0; MOVES] };
        let half = hull_half();
        for k in 0..MOVES {
            // Going on as now is the likeliest. Then every mix of left, straight, right and up, level, down.
            let mut w = 2.0;
            if k > 0 {
                let (x, z) = ((k as i32 - 1) % 3 - 1, (k as i32 - 1) / 3 - 1);
                it.way[k] = Vec3::new(x as f32 * t::STEER_SPEED * 0.8, m.vel.y, z as f32 * t::CLIMB_SPEED * 0.8);
                w = if x == 0 && z == 0 { 1.2 } else { 0.8 };
            }
            let p = m.at + it.way[k] * 0.7;
            if p.x.abs() > t::EDGE + 4.0 || p.z > t::CEILING + 4.0 || p.z < terrain.surface(p.truncate()) + 2.0 {
                // There is no room for that.
                w *= 0.2;
            }
            let at = m.at + (m.vel - it.way[k]) * m.lag;
            for s in shots {
                let d = (s.at - at) / (half + s.room);
                let v = (s.vel - it.way[k]) / (half + s.room);
                let time = (-d.dot(v) / v.length_squared().max(1e-6)).clamp(0.0, 1.8);
                w *= 1.0 - 0.8 * near(d + v * time);
            }
            it.open[k] = w;
        }
        return it
    }
    /// Where the plane is after that long if it makes this move.
    fn place(&self, m: &Mark, k: usize, time: f32) -> Vec3 {
        let p = m.at + self.way[k] * time + (m.vel - self.way[k]) * m.lag * (1.0 - (-time / m.lag).expo());
        let side = t::edge(p.z);
        return Vec3::new(p.x.clamp(-side, side), p.y, p.z.min(t::CEILING))
    }
    /// Where a burst after that long catches the most moves:
    /// a place,
    /// and the share it catches.
    pub fn burst(&self, m: &Mark, time: f32, reach: f32) -> Vec3 {
        let spots: [Vec3; MOVES] = std::array::from_fn(|k| return self.place(m, k, time));
        let worth = |p: Vec3| return (0..MOVES).map(|k| return self.open[k] * near((spots[k] - p) / reach)).sum::<f32>();
        let mut best = (f32::MIN, m.at);
        for p in spots {
            let w = worth(p);
            if w > best.0 {
                best = (w, p);
            }
        }
        return best.1
    }
    /// Ways to fire,
    /// best first:
    /// how much of the moves the load catches,
    /// when it meets the plane,
    /// where,
    /// and which way
    /// to point the gun.
    /// `fan` is how many shots leave side by side.
    pub fn ways(&self, from: Vec3, speed: f32, own: Vec3, m: &Mark, fan: u32) -> Vec<(f32, f32, Vec3, Vec3)> {
        let half = hull_half();
        let meets: [Option<(f32, Vec3, Vec3)>; MOVES] = std::array::from_fn(|k| return meet_turning(from, speed, own, m, self.way[k]));
        let all: f32 = self.open.iter().sum::<f32>().max(1e-3);
        let mut list: Vec<(f32, f32, Vec3, Vec3)> = Vec::with_capacity(MOVES);
        // Where the plane is when a shot at each of its moves gets there.
        let there: [Option<(f32, Vec3)>; MOVES] = std::array::from_fn(|k| return meets[k].map(|(time, ..)| return (time, self.place(m, k, time))));
        let shot_count = fan.max(1);
        for (when, spot, way) in meets.iter().flatten() {
            let side = |i: u32| {
                let a = (i as f32 - (shot_count - 1) as f32 * 0.5) * t::FAN.to_radians();
                if a == 0.0 { return *way } else { return Quat::from_xyzw(0.0, 0.0, (a * 0.5).sine(), (a * 0.5).cosine()) * *way }
            };
            let mut most = [0.0f32; MOVES];
            for i in 0..shot_count {
                let go = side(i) * speed + own;
                for (best, arrival) in most.iter_mut().zip(&there) {
                    if let Some((time, at)) = arrival {
                        *best = best.max(near((from + go * *time - *at) / half));
                    }
                }
            }
            let sum: f32 = (0..MOVES).filter(|&k| return there[k].is_some()).map(|k| return self.open[k] * most[k]).fold(0.0, |a, b| return a + b);
            list.push((sum / all, *when, *spot, *way));
        }
        list.sort_by(|a, b| return b.0.total_cmp(&a.0));
        return list
    }
}

/// Half the size of the part of a plane that shots can hit.
fn hull_half() -> Vec3 {
    return Vec3::from(t::SHOT_HIT) * t::PLANE_SIZE
}

/// 1 in the middle,
/// 0 at the edge and outside.
fn near(p: Vec3) -> f32 {
    return (1.15 - p.length_squared()).clamp(0.0, 1.0)
}
