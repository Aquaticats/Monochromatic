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
use super::sites::Sites;
use super::*;
use crate::world::buildings::Kind as Built;
use crate::world::terrain::WATER;

/// Size of a square.
const SIDE: f32 = 4.0;
const WIDE: usize = 32;
/// Steps between two looks at where you are.
const EVERY: u32 = 30;
const FAR: u16 = u16::MAX;
/// Machines on the ground keep out of the water.
pub const SHORE: f32 = WATER + 0.3;

#[derive(Resource, Default)]
pub struct Nav {
    long: usize,
    /// Can a machine stand on a square?
    open: Vec<bool>,
    /// Which piece of land a square belongs to:
    /// no way leads from one piece to another.
    piece: Vec<u16>,
    pieces: u16,
    /// How far it is from each square to where they want to be.
    dist: Vec<u16>,
    /// Buildings that stood when the squares were looked at.
    stood: Vec<bool>,
    /// Squares to look at next,
    /// by how far they are.
    rings: Vec<Vec<u32>>,
}

pub fn plug(app: &mut App) {
    app.init_resource::<Nav>().add_systems(FixedUpdate, look.in_set(Step::Think));
}

fn middle(i: usize) -> Vec2 {
    Vec2::new((i % WIDE) as f32 * SIDE - 62.0, (i / WIDE) as f32 * SIDE + 2.0)
}

impl Nav {
    fn at(&self, p: Vec2) -> Option<usize> {
        let (x, y) = ((p.x + 64.0) / SIDE, p.y / SIDE);
        (x >= 0.0 && y >= 0.0 && x < WIDE as f32 && (y as usize) < self.long).then(|| y as usize * WIDE + x as usize)
    }
    /// The squares next to one,
    /// and how much farther it is across a corner.
    fn beside(&self, i: usize) -> impl Iterator<Item = (usize, u16)> + '_ {
        let (x, y) = ((i % WIDE) as i32, (i / WIDE) as i32);
        [(1, 0, 2), (-1, 0, 2), (0, 1, 2), (0, -1, 2), (1, 1, 3), (-1, 1, 3), (1, -1, 3), (-1, -1, 3)].into_iter().filter_map(move |(dx, dy, w)| {
            let (a, b) = (x + dx, y + dy);
            let ok = a >= 0 && b >= 0 && a < WIDE as i32 && (b as usize) < self.long;
            ok.then(|| (b as usize * WIDE + a as usize, w))
        })
    }
    fn measure(&self, terrain: &Terrain, sites: &Sites, i: usize) -> bool {
        let c = middle(i);
        let h = |o: Vec2| terrain.surface(c + o);
        let m = h(Vec2::ZERO);
        let ends = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|o| h(o * 2.0));
        // Not through what stands, and not over a pad: that would crush your parked plane.
        c.x.abs() < 57.0
            && m.min(ends.into_iter().fold(m, f32::min)) > SHORE
            && ends.iter().all(|e| (e - m).abs() < 2.0)
            && !terrain.sites.iter().enumerate().any(|(k, s)| s.kind != Built::Wall && s.kind != Built::Obelisk && (sites.standing(k) || s.kind == Built::Pad) && s.pos.distance(c) < s.r + 4.5)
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
                for n in self.beside(j).map(|n| n.0).collect::<Vec<_>>() {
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
            i = self.beside(i).map(|n| n.0).filter(|&n| self.dist[n] != FAR).min_by_key(|&n| self.dist[n])?;
            return Some(middle(i));
        }
        if self.dist[i] < 4 {
            return None;
        }
        for _ in 0..3 {
            let Some((n, _)) = self.beside(i).filter(|n| self.dist[n.0] < self.dist[i]).min_by_key(|n| self.dist[n.0]) else { break };
            i = n;
        }
        Some(middle(i))
    }
    /// Can a machine stand here?
    pub fn open(&self, p: Vec2) -> bool {
        self.at(p).is_some_and(|i| self.open[i])
    }
}

/// Look at the land again where buildings came or went,
/// and at where you are.
pub fn look(mut nav: ResMut<Nav>, terrain: Res<Terrain>, sites: Res<Sites>, clock: Res<Clock>, planes: Query<(&planes::Plane, &Body)>) {
    if clock.0 % EVERY != 0 {
        return;
    }
    let stand: Vec<bool> = (0..terrain.sites.len()).map(|i| sites.standing(i)).collect();
    if clock.0 == 0 || nav.stood.len() != stand.len() {
        nav.long = (terrain.length() / SIDE) as usize;
        nav.open = (0..nav.long * WIDE).map(|i| nav.measure(&terrain, &sites, i)).collect();
        nav.stood = stand;
        nav.cut();
    } else {
        // A fall takes a moment, so the squares are looked at while it lasts and once after it.
        let mut new = false;
        for k in 0..stand.len() {
            let moving = sites.list[k].fall.is_some_and(|f| f < 1.0) || (0.0..1.0).contains(&sites.list[k].built);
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
    if let Some((_, b)) = planes.iter().find(|(p, _)| p.lead && p.status != planes::Status::Lost) {
        nav.flow(Vec2::new(b.pos.x * 0.7, b.pos.y + 62.0));
    }
}
