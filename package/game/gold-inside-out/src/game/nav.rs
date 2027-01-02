//! How tanks and golems find their way.
//! The land is a grid of squares;
//! from time to time the way to
//! your plane is worked out from every square at once,
//! and each machine only has to go where the
//! number gets smaller.
//! Water,
//! cliffs and walls stop them,
//! and nothing is opened for them:
//! where the
//! land ends they come as near to you as it lets them.
/// What:
///     `use super::sites::Sites;` brings the `Sites` resource from `src/game/sites.rs`,
///     which holds the live hull and fall state of every building.
/// Why:
///     `measure` checks those states to keep squares clear of standing buildings,
///     and `look` watches how buildings fall and rise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::*;` brings the shared rules names from `src/game/mod.rs`.
///     That holds the `Body` component,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     the `Clock` resource that counts steps,
///     the `planes` module,
///     the `Step` system sets and the Bevy prelude names.
/// Why:
///     The wayfinding grid is built from the land and its buildings,
///     refreshed on a clock,
///     and follows the lead plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use crate::world::buildings::Kind as Built;` brings the `Kind` enum,
///     the building kinds from `src/world/buildings.rs`,
///     under the shorter name `Built`.
/// Why:
///     `measure` always blocks pads and lets walls and obelisks share a square with a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `use crate::world::terrain::WATER;` brings the water surface height from `src/world/terrain.rs`,
///     in game units.
/// Why:
///     `SHORE` stands a little above the water,
///     so ground machines never choose a square that is wet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// ```
use crate::world::terrain::WATER;

/// Size of a square.
const SIDE: f32 = 4.0;
/// What:
///     `WIDE` is how many squares go from one side of the machine grid to the other,
///     across the valley.
/// Why:
///     Every grid array is flat,
///     so a square is found as its row times `WIDE` plus its column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDE = 32;
/// ```
const WIDE: usize = 32;
/// Steps between two looks at where you are.
const EVERY: u32 = 30;
/// What:
///     `FAR` is the distance value that marks a square no way reaches,
///     the largest a `u16` holds.
/// Why:
///     The flow field starts with every square at `FAR`,
///     and `next` uses it to tell a reachable square from one off the route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAR = 0xffff;
/// ```
const FAR: u16 = u16::MAX;
/// Machines on the ground keep out of the water.
pub const SHORE: f32 = WATER + 0.3;

/// What:
///     `Nav` is the Bevy resource that holds the machine wayfinding grid:
///     which squares can be stood on,
///     which piece of land each belongs to,
///     and how far each is from where ground machines want to be.
/// Why:
///     Tanks and golems ask `Nav::next` where to go next,
///     so the way to the lead plane is worked out from every square at once and shared by all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Nav {
///   long: number; open: boolean[]; piece: number[]; pieces: number;
///   dist: number[]; stood: boolean[]; rings: number[][];
/// }
/// ```
#[derive(Resource, Default)]
pub struct Nav {
    /// How many rows of squares the land has,
    /// from the back of the valley forward.
    long: usize,
    /// Can a machine stand on a square?
    open: Vec<bool>,
    /// Which piece of land a square belongs to:
    /// no way leads from one piece to another.
    piece: Vec<u16>,
    /// How many separate pieces of land there are,
    /// numbered from 1.
    pieces: u16,
    /// How far it is from each square to where they want to be.
    dist: Vec<u16>,
    /// Buildings that stood when the squares were looked at.
    stood: Vec<bool>,
    /// Squares to look at next,
    /// by how far they are.
    rings: Vec<Vec<u32>>,
}

/// What:
///     `plug` registers wayfinding with a Bevy app:
///     it starts the `Nav` resource and adds `look` to the think step.
/// Why:
///     Ground machines need the wayfinding grid refreshed before their thinking step each time it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.initResource(Nav);
///   app.addSystems(FixedUpdate, look, { inSet: Step.Think });
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<Nav>().add_systems(FixedUpdate, look.in_set(Step::Think));
}

/// What:
///     `middle` gives the middle point of a grid square in game units,
///     across the valley and along it.
/// Why:
///     Ground heights are measured at square middle points,
///     and machines steer towards them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function middle(i: number): Vec2 {
///   return Vec2((i % WIDE) * SIDE - 62, Math.floor(i / WIDE) * SIDE + 2);
/// }
/// ```
fn middle(i: usize) -> Vec2 {
    return Vec2::new((i % WIDE) as f32 * SIDE - 62.0, (i / WIDE) as f32 * SIDE + 2.0)
}

/// What:
///     The `Nav` methods look a ground point or square up,
///     list the squares beside one,
///     decide whether a square can be stood on,
///     number the pieces of land,
///     work out the way to a goal from everywhere,
///     and give a machine the next place on the way.
/// Why:
///     Tanks and golems only move through these methods,
///     so they all follow the same grid and reachable land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Nav {
///   at(p: Vec2): number | undefined { ... }
///   beside(i: number): [number, number][] { ... }
///   measure(terrain: Terrain, sites: Sites, i: number): boolean { ... }
///   cut(): void { ... }
///   flow(goal: Vec2): void { ... }
///   next(from: Vec2): Vec2 | undefined { ... }
///   open(p: Vec2): boolean { ... }
/// }
/// ```
impl Nav {
    /// What:
    ///     `at` turns a ground point into the index of the square that holds it,
    ///     or nothing when it lies off the grid.
    /// Why:
    ///     Machines ask `next` and `open` with their ground position,
    ///     so those turn it into a square first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// at(p: Vec2): number | undefined {
    ///   const x = (p.x + 64) / SIDE;
    ///   const y = p.y / SIDE;
    ///   if (x < 0 || y < 0 || x >= WIDE || Math.floor(y) >= this.long) return undefined;
    ///   return Math.floor(y) * WIDE + Math.floor(x);
    /// }
    /// ```
    fn at(&self, p: Vec2) -> Option<usize> {
        let (x, y) = ((p.x + 64.0) / SIDE, p.y / SIDE);
        return (x >= 0.0 && y >= 0.0 && x < WIDE as f32 && (y as usize) < self.long).then(|| return y as usize * WIDE + x as usize)
    }
    /// The squares next to one,
    /// and how much farther it is across a corner.
    fn beside(&self, i: usize) -> impl Iterator<Item = (usize, u16)> + '_ {
        let (x, y) = ((i % WIDE) as i32, (i / WIDE) as i32);
        return [(1, 0, 2), (-1, 0, 2), (0, 1, 2), (0, -1, 2), (1, 1, 3), (-1, 1, 3), (1, -1, 3), (-1, -1, 3)].into_iter().filter_map(move |(dx, dy, w)| {
            let (a, b) = (x + dx, y + dy);
            let ok = a >= 0 && b >= 0 && a < WIDE as i32 && (b as usize) < self.long;
            return ok.then(|| return (b as usize * WIDE + a as usize, w))
        })
    }
    /// What:
    ///     `measure` says whether a ground machine may stand on square `i`:
    ///     its middle and ends are above the shore,
    ///     the ground is level enough,
    ///     and no building or pad stands on it.
    /// Why:
    ///     `look` marks every square open or closed from this test,
    ///     so water,
    ///     cliffs,
    ///     buildings and pads all stay out of the wayfinding grid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// measure(terrain: Terrain, sites: Sites, i: number): boolean { ... }
    /// ```
    fn measure(&self, terrain: &Terrain, sites: &Sites, i: usize) -> bool {
        let c = middle(i);
        let h = |o: Vec2| return terrain.surface(c + o);
        let m = h(Vec2::ZERO);
        let ends = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|o| return h(o * 2.0));
        // Not through what stands, and not over a pad: that would crush your parked plane.
        return c.x.abs() < 57.0
            && m.min(ends.into_iter().fold(m, f32::min)) > SHORE
            && ends.iter().all(|e| return (e - m).abs() < 2.0)
            && !terrain.sites.iter().enumerate().any(|(k, s)| return s.kind != Built::Wall && s.kind != Built::Obelisk && (sites.standing(k) || s.kind == Built::Pad) && s.pos.distance(c) < s.r + 4.5)
    }
    /// Number the pieces of land.
    fn cut(&mut self) {
        self.piece.clear();
        self.piece.resize(self.open.len(), 0);
        self.pieces = 0;
        let mut todo = Vec::new();
        for i in 0..self.open.len() {
            if !self.open[i] || self.piece[i] != 0 {
                continue;
            }
            self.pieces += 1;
            self.piece[i] = self.pieces;
            todo.push(i);
            while let Some(j) = todo.pop() {
                for n in self.beside(j).map(|n| return n.0).collect::<Vec<_>>() {
                    if self.open[n] && self.piece[n] == 0 {
                        self.piece[n] = self.pieces;
                        todo.push(n);
                    }
                }
            }
        }
    }
    /// The way to `goal` from everywhere,
    /// or to the square nearest to it on the same piece of land.
    fn flow(&mut self, goal: Vec2) {
        self.dist.clear();
        self.dist.resize(self.open.len(), FAR);
        let mut nearest = vec![(f32::MAX, 0); self.pieces as usize + 1];
        for i in 0..self.open.len() {
            let (d, best) = (middle(i).distance_squared(goal), &mut nearest[self.piece[i] as usize]);
            if d < best.0 {
                *best = (d, i);
            }
        }
        let mut rings = std::mem::take(&mut self.rings);
        rings.iter_mut().for_each(Vec::clear);
        // No step is longer than three, so four rings are enough to keep them in order.
        rings.resize(4, Vec::new());
        for &(_, first) in &nearest[1..] {
            self.dist[first] = 0;
            rings[0].push(first as u32);
        }
        let (mut d, mut quiet) = (0u32, 0);
        while quiet < 4 && d < FAR as u32 - 4 {
            let ring = std::mem::take(&mut rings[(d % 4) as usize]);
            quiet = if ring.is_empty() { quiet + 1 } else { 0 };
            for &i in &ring {
                if self.dist[i as usize] as u32 != d {
                    continue;
                }
                for (n, w) in self.beside(i as usize).collect::<Vec<_>>() {
                    let to = d + w as u32;
                    if self.open[n] && to < self.dist[n] as u32 {
                        self.dist[n] = to as u16;
                        rings[(to % 4) as usize].push(n as u32);
                    }
                }
            }
            let mut ring = ring;
            ring.clear();
            rings[(d % 4) as usize] = ring;
            d += 1;
        }
        self.rings = rings;
    }
    /// The next place on the way for a machine that is here,
    /// a few squares on.
    /// `None` once it is there,
    /// or when there is no way.
    pub fn next(&self, from: Vec2) -> Option<Vec2> {
        let mut i = self.at(from)?;
        if self.dist[i] == FAR {
            // Beside the way: back to the nearest square that is on it.
            i = self.beside(i).map(|n| return n.0).filter(|&n| return self.dist[n] != FAR).min_by_key(|&n| return self.dist[n])?;
            return Some(middle(i));
        }
        if self.dist[i] < 4 {
            return None;
        }
        for _ in 0..3 {
            let Some((n, _)) = self.beside(i).filter(|n| return self.dist[n.0] < self.dist[i]).min_by_key(|n| return self.dist[n.0]) else { break };
            i = n;
        }
        return Some(middle(i))
    }
    /// Can a machine stand here?
    pub fn open(&self, p: Vec2) -> bool {
        return self.at(p).is_some_and(|i| return self.open[i])
    }
}

/// Look at the land again where buildings came or went,
/// and at where you are.
pub fn look(mut nav: ResMut<Nav>, terrain: Res<Terrain>, sites: Res<Sites>, clock: Res<Clock>, planes: Query<(&planes::Plane, &Body)>) {
    if clock.0 % EVERY != 0 {
        return;
    }
    let stand: Vec<bool> = (0..terrain.sites.len()).map(|i| return sites.standing(i)).collect();
    if clock.0 == 0 || nav.stood.len() != stand.len() {
        nav.long = (terrain.length() / SIDE) as usize;
        nav.open = (0..nav.long * WIDE).map(|i| return nav.measure(&terrain, &sites, i)).collect();
        nav.stood = stand;
        nav.cut();
    } else {
        // A fall takes a moment, so the squares are looked at while it lasts and once after it.
        let mut new = false;
        for k in 0..stand.len() {
            let moving = sites.list[k].fall.is_some_and(|f| return f < 1.0) || (0.0..1.0).contains(&sites.list[k].built);
            if stand[k] != nav.stood[k] || moving {
                let s = terrain.sites[k];
                let r = s.reach() + 8.0;
                let (lo, hi) = (((s.pos.y - r) / SIDE).max(0.0) as usize * WIDE, (((s.pos.y + r) / SIDE) as usize + 1).min(nav.long) * WIDE);
                for i in lo..hi {
                    nav.open[i] = nav.measure(&terrain, &sites, i);
                }
                nav.stood[k] = stand[k] && !moving;
                new = true;
            }
        }
        if new {
            nav.cut();
        }
    }
    // They want to be in front of you, where they can see you.
    if let Some((_, b)) = planes.iter().find(|(p, _)| return p.lead && p.status != planes::Status::Lost) {
        nav.flow(Vec2::new(b.pos.x * 0.7, b.pos.y + 62.0));
    }
}
