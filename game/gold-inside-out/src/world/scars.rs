//! What a fight leaves on the land:
//! craters,
//! burnt ground,
//! burnt trees and ash.
//! It all stays until a new game grows the valley again.
use crate::maths::Same;
use super::buildings::{Kind, profile, rubble};
use super::noise::*;
use super::terrain::*;
use bevy::math::{Vec2, vec2};
use std::collections::VecDeque;

/// How far craters may reach from a spot,
/// for looking them up.
const FAR: f32 = 9.0;
const ROW: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum TreeState {
    #[default]
    Whole,
    /// A black stump stands where it was.
    Burnt,
    Gone,
}

#[derive(Clone, Copy, Debug)]
pub struct Crater {
    pub p: Vec2,
    pub r: f32,
    pub deep: f32,
}
impl Crater {
    /// Change of the ground at a distance from the middle:
    /// a bowl with a raised rim.
    fn shape(&self, p: Vec2) -> f32 {
        let d = p - self.p;
        if d.length_squared() > (self.r * 2.05) * (self.r * 2.05) {
            return 0.0;
        }
        let a = d.y.arctan2(d.x);
        // Not quite round.
        let r = self.r * (1.0 + 0.10 * (a * 3.0 + self.p.x).sine() + 0.06 * (a * 7.0 + self.p.y).sine());
        let q = d.length() / r;
        if q >= 1.75 {
            return 0.0;
        }
        let bowl = if q < 1.0 { -(1.0 - q * q) } else { 0.0 };
        let rim = (-((q - 1.05) / 0.22) * ((q - 1.05) / 0.22)).expo() * 0.26;
        (bowl + rim) * self.deep
    }
}

/// Everything that happened to the land so far.
#[derive(Clone, Default)]
pub struct Scars {
    pub craters: Vec<Crater>,
    /// Trees and craters by stretch of the valley,
    /// for quick look-up.
    pub tree_rows: Vec<Vec<u32>>,
    crater_rows: Vec<Vec<u32>>,
    pub burnt: u32,
    /// Trees that caught fire and have yet to fall in.
    kindled: VecDeque<u32>,
}
impl Scars {
    pub fn index(trees: &[Tree], len: f32) -> Self {
        let n = (len / ROW) as usize + 2;
        let mut s = Scars { tree_rows: vec![Vec::new(); n], crater_rows: vec![Vec::new(); n], ..Default::default() };
        for (i, t) in trees.iter().enumerate() {
            s.tree_rows[(t.p.y / ROW).max(0.0) as usize].push(i as u32);
        }
        s
    }
    fn rows(list: &[Vec<u32>], y0: f32, y1: f32) -> impl Iterator<Item = usize> + '_ {
        let a = ((y0 / ROW).max(0.0) as usize).min(list.len());
        let b = ((y1 / ROW).max(0.0) as usize + 1).min(list.len()).max(a);
        list[a..b].iter().flatten().map(|&i| i as usize)
    }
    pub fn is_empty(&self) -> bool {
        self.craters.is_empty() && self.burnt == 0
    }
    pub fn kindling(&self) -> bool {
        !self.kindled.is_empty()
    }
}

/// A tree that has just caught fire.
#[derive(Clone, Copy, Debug)]
pub struct Lit {
    pub at: bevy::math::Vec3,
    pub tall: f32,
}

type Col = [f32; 3];
fn load(c: [u8; 4]) -> Col {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}
fn store(c: Col, glow: f32) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [q(c[0]), q(c[1]), q(c[2]), q(glow)]
}

impl Terrain {
    /// Trees near a spot,
    /// by number.
    fn trees_near(&self, p: Vec2, reach: f32) -> Vec<usize> {
        Scars::rows(&self.scars.tree_rows, p.y - reach - 4.0, p.y + reach + 4.0).filter(|&i| self.trees[i].p.distance(p) < reach + self.trees[i].r).collect()
    }

    /// Burn the ground around a spot.
    /// `heat` runs from 0 to 1.
    /// Trees caught in it burn down
    /// one after the other,
    /// as `burn_down` is called.
    pub fn burn(&mut self, p: Vec2, r: f32, heat: f32) {
        self.char_ground(p, r, heat, None);
        self.kindle(p, r * 0.92, heat);
    }

    fn kindle(&mut self, p: Vec2, r: f32, heat: f32) {
        if heat < 0.3 {
            return;
        }
        for i in self.trees_near(p, r) {
            let t = &mut self.trees[i];
            if t.state == TreeState::Whole && t.shape < 2 && t.p.distance(p) < r + t.r * 0.35 {
                t.state = TreeState::Burnt;
                self.scars.burnt += 1;
                self.scars.kindled.push_back(i as u32);
            }
        }
    }

    /// Let the next tree that caught fire fall in.
    pub fn burn_down(&mut self) -> Option<Lit> {
        let i = self.scars.kindled.pop_front()? as usize;
        let Tree { p, r, z, tall, state, .. } = self.trees[i];
        if state != TreeState::Burnt {
            return None;
        }
        self.char_ground(p, r * 1.5, 0.95, None);
        self.reshape(p - r - 0.8, p + r + 0.8, false);
        self.paint_stumps(p - r, p + r);
        Some(Lit { at: p.extend(z), tall })
    }

    /// Blow a crater and burn what is around it.
    pub fn blast(&mut self, p: Vec2, r: f32, deep: f32, burn: f32) {
        // Not under buildings and pads, and not under water.
        let wet = self.solid(p) <= WATER;
        let built = self.sites.iter().zip(&self.state).filter(|x| *x.1 != Built::Planned).any(|(s, _)| {
            let l = s.to_local(p);
            let d = if s.kind == Kind::Wall { vec2((l.x.abs() - s.r).max(0.0), l.y).length() - 3.0 } else { l.length() - s.r * s.kind.reach().min(1.3) };
            d < if s.kind == Kind::Pad { r * 1.2 } else { r * 0.5 }
        });
        if wet {
            return;
        }
        if built {
            return self.burn(p, burn, 1.0);
        }
        // Bombs on the same spot dig a little deeper each time, up to a point.
        let mut c = Crater { p, r, deep };
        let worn: f32 = self.craters_near(p, 0.0).iter().map(|&i| -self.scars.craters[i].shape(p)).sum::<f32>().max(0.0);
        c.deep *= (1.0 - worn / 6.5).clamp(0.12, 1.0);
        let n = self.scars.craters.len() as u32;
        self.scars.craters.push(c);
        let row = ((p.y / ROW).max(0.0) as usize).min(self.scars.crater_rows.len() - 1);
        self.scars.crater_rows[row].push(n);
        for i in self.trees_near(p, r * 1.15) {
            if self.trees[i].p.distance(p) < r * 1.15 + self.trees[i].r * 0.3 {
                self.trees[i].state = TreeState::Gone;
                let t = self.trees[i];
                self.char_ground(t.p, t.r * 1.5, 0.9, None);
            }
        }
        let far = r * 1.75 + 2.6;
        self.reshape(p - far, p + far, true);
        self.char_ground(p, burn, 1.0, Some(c));
        self.kindle(p, burn * 0.92, 1.0);
        self.paint_stumps(p - far, p + far);
    }

    /// Where ash and dead ground lie around a building that came down:
    /// spots and how far out.
    pub fn ash(&self, site: usize) -> Vec<(Vec2, f32)> {
        let s = self.sites[site];
        if s.kind != Kind::Wall {
            return vec![(s.pos, s.r * s.kind.reach().min(1.3) + 13.0)];
        }
        let along = Vec2::from_angle(s.rot);
        let n = (s.r / 7.0).ceil() as i32;
        (-n..=n).map(|k| (s.pos + along * (s.r * k as f32 / n as f32), 13.0)).collect()
    }

    fn craters_near(&self, p: Vec2, reach: f32) -> Vec<usize> {
        let r = reach + FAR * 1.75;
        Scars::rows(&self.scars.crater_rows, p.y - r, p.y + r).filter(|&i| self.scars.craters[i].p.distance(p) < reach + self.scars.craters[i].r * 1.75).collect()
    }

    pub fn trees(&self) -> &[Tree] {
        &self.trees
    }

    /// Work out the heights of a block again from land,
    /// craters,
    /// trees and buildings.
    pub fn reshape(&mut self, lo: Vec2, hi: Vec2, sky: bool) {
        let c = CELLS as f32;
        let x0 = ((lo.x + HALF_W) * c).max(0.0) as usize;
        let x1 = (((hi.x + HALF_W) * c) as usize + 2).min(MAP_W);
        let y0 = (lo.y * c).max(0.0) as usize;
        let y1 = ((hi.y * c).max(0.0) as usize + 2).min(self.rows);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let w = x1 - x0;
        let mid = (lo + hi) * 0.5;
        let reach = (hi - lo).length() * 0.5;
        let mut z: Vec<f32> = Vec::with_capacity(w * (y1 - y0));
        let holes: Vec<Crater> = self.craters_near(mid, reach).into_iter().map(|i| self.scars.craters[i]).collect();
        for y in y0..y1 {
            self.bare_row(y, x0, x1, &mut z);
            for (v, x) in z[(y - y0) * w..].iter_mut().zip(x0..) {
                if *v > WATER - 0.2 {
                    let p = vec2(x as f32 / c - HALF_W, y as f32 / c);
                    *v += holes.iter().map(|h| h.shape(p)).sum::<f32>();
                }
            }
        }
        for i in self.trees_near(mid, reach) {
            let t = self.trees[i].shown();
            let Some(t) = t else { continue };
            let r = t.r + 0.5;
            let a = ((((t.p.x - r + HALF_W) * c) as usize).max(x0), (((t.p.y - r) * c).max(0.0) as usize).max(y0));
            let b = ((((t.p.x + r + HALF_W) * c) as usize + 2).min(x1), (((t.p.y + r) * c).max(0.0) as usize + 2).min(y1));
            for y in a.1..b.1 {
                for x in a.0..b.0 {
                    let q = vec2(x as f32 / c - HALF_W, y as f32 / c);
                    let v = &mut z[(y - y0) * w + x - x0];
                    *v = t.over(q, *v);
                }
            }
        }
        for (i, q) in self.sites.iter().enumerate() {
            let r = q.reach();
            if self.state[i] == Built::Planned {
                continue;
            }
            if q.pos.x + r < lo.x || q.pos.x - r > hi.x || q.pos.y + r < lo.y || q.pos.y - r > hi.y {
                continue;
            }
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = q.to_local(vec2(x as f32 / c - HALF_W, y as f32 / c));
                    let up = profile(q, p);
                    if up <= 0.0 {
                        continue;
                    }
                    z[(y - y0) * w + x - x0] = match self.state[i] {
                        Built::Stands => q.base + up,
                        Built::Falls | Built::Rises | Built::Planned => self.h[y * MAP_W + x] as f32 / H_SCALE,
                        Built::Lies => q.base + rubble(q, p),
                    };
                }
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                self.h[y * MAP_W + x] = (z[(y - y0) * w + x - x0].max(0.0) * H_SCALE) as u16;
            }
        }
        self.relight([x0, x1, y0, y1], sky);
    }

    /// Black the ground out to `r`,
    /// with ragged edges.
    /// Inside a crater the raw soil shows.
    fn char_ground(&mut self, p: Vec2, r: f32, heat: f32, hole: Option<Crater>) {
        let far = r * 1.45;
        let x0 = (((p.x - far + HALF_W) * 2.0).max(0.0)) as usize;
        let x1 = (((p.x + far + HALF_W) * 2.0) as usize + 2).min(HALF);
        let y0 = ((p.y - far) * 2.0).max(0.0) as usize;
        let y1 = (((p.y + far) * 2.0).max(0.0) as usize + 2).min(self.rows / 2);
        if x1 <= x0 || y1 <= y0 || self.unseen {
            return;
        }
        let (coal, ash, soil, dust) = (hex(0x17121c), hex(0x4b3f4c), hex(0x3a2a33), hex(0x8a6f72));
        for j in y0..y1 {
            for i in x0..x1 {
                if (self.h[j * 2 * MAP_W + i * 2] as f32) < WATER * H_SCALE {
                    continue;
                }
                let q = vec2(i as f32 * 0.5 - HALF_W, j as f32 * 0.5);
                let d = q.distance(p) / r;
                if d > 1.5 {
                    continue;
                }
                let rag = 0.30 * noise(q.x / 3.1, q.y / 3.1, 71) + 0.24 * noise(q.x / 1.1, q.y / 1.1, 72);
                let k = heat * (1.0 - smoothstep(0.42, 1.0, d + rag));
                if k <= 0.01 {
                    continue;
                }
                let at = j * HALF + i;
                let was = self.col[at];
                // Coal in the middle, ash towards the edge, in patches.
                let pale = (smoothstep(0.15, 0.8, d) * 0.75 + 0.55 * noise(q.x / 1.7, q.y / 1.7, 73)).clamp(0.0, 1.0);
                let mut to = mix3(coal, ash, pale);
                if let Some(h) = hole {
                    let e = q.distance(h.p) / h.r;
                    to = mix3(to, soil, 1.0 - smoothstep(0.75, 1.0, e));
                    // Thrown earth lies in rays on the rim.
                    let a = (q.y - h.p.y).arctan2(q.x - h.p.x);
                    let ray = smoothstep(0.1, 0.6, noise(a * 2.6 + h.p.x, h.p.y, 74) + 0.3 * noise(q.x, q.y, 75));
                    to = mix3(to, dust, smoothstep(0.85, 1.05, e) * (1.0 - smoothstep(1.2, 2.2, e)) * (0.35 + 0.65 * ray) * 0.8);
                }
                self.col[at] = store(mix3(load(was), to, k * 0.94), was[3] as f32 / 255.0 * (1.0 - k) * (1.0 - k));
            }
        }
        self.repaint.push([x0, x1, y0, y1]);
    }

    /// Colour what is left of the trees in a block.
    fn paint_stumps(&mut self, lo: Vec2, hi: Vec2) {
        if self.unseen {
            return;
        }
        let mid = (lo + hi) * 0.5;
        for i in self.trees_near(mid, (hi - lo).length() * 0.5) {
            let Some(t) = self.trees[i].shown().filter(|t| t.state == TreeState::Burnt) else { continue };
            let r = t.r + 0.3;
            for j in ((t.p.y - r) * 2.0).max(0.0) as usize..=((t.p.y + r) * 2.0) as usize {
                for i in ((t.p.x - r + HALF_W) * 2.0).max(0.0) as usize..=(((t.p.x + r + HALF_W) * 2.0) as usize).min(HALF - 1) {
                    if j < self.rows / 2 && vec2(i as f32 * 0.5 - HALF_W, j as f32 * 0.5).distance(t.p) < r {
                        self.col[j * HALF + i] = store(hex(0x120d15), 0.0);
                    }
                }
            }
        }
    }
}
