//! What a fight leaves on the land:
//! craters,
//! burnt ground,
//! burnt trees and ash.
//! It all stays until a new game grows the valley again.
/// What:
///     `Same` is the trait that gives `f32` the deterministic sine,
///     cosine,
///     arctangent and `expo` exponential of this game.
/// Why:
///     The ragged crater outline uses `sine` and `arctan2`,
///     and the raised rim uses `expo`,
///     so the scars are the same on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.sin and Math.exp wrappers from '../maths'.
/// ```
use crate::maths::Same;
/// What:
///     Three names from the buildings module:
///     `Kind` names every building kind,
///     `profile` gives a standing building's height above its base,
///     and `rubble` gives the height of its remains after it falls.
/// Why:
///     `blast` checks whether a crater falls under a wall or pad,
///     and `reshape` rebuilds the land under standing and fallen buildings from their shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, profile, rubble } from './buildings';
/// ```
use super::buildings::{Kind, profile, rubble};
/// What:
///     `super::noise::*` brings the land noise functions into scope,
///     here `noise` for irregular patches and `smoothstep` for soft edges.
/// Why:
///     Burnt ground has ragged edges,
///     ash falls off in patches and thrown earth lies in rays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noise, smoothstep } from './noise';
/// ```
use super::noise::*;
/// What:
///     `super::terrain::*` brings the terrain module's names into scope:
///     `Terrain` and `Tree`,
///     the map sizes `CELLS`,
///     `HALF_W` and `MAP_W`,
///     the height scale `H_SCALE`,
///     the water height `WATER`,
///     the `Built` state enum and the colour helpers `hex` and `mix3`.
/// Why:
///     This file adds the scar methods to `Terrain` and reads and writes its height and colour arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as terrain from './terrain';
/// ```
use super::terrain::*;
/// What:
///     Two flat vector names from Bevy's math module:
///     `Vec2` is a point on the valley floor,
///     and `vec2(x, y)` builds one.
/// Why:
///     Crater centres,
///     tree positions and block corners are flat valley coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Vec2 = [number, number]; function vec2(x: number, y: number): Vec2 { return [x, y]; }
/// ```
use bevy::math::{Vec2, vec2};
/// What:
///     `VecDeque` is a growable queue that pushes and pops at both ends in constant time.
///     Its siblings are `Vec`,
///     which pushes and pops only at the back,
///     and `&[T]`,
///     which is a borrowed view that cannot grow.
/// Why:
///     Trees that caught fire wait in order and fall down one by one from the front,
///     so this queue holds the pending tree numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A ring buffer with push and shift in O(1); an array with shift() moves every element.
/// const kindled: number[] = [];
/// ```
use std::collections::VecDeque;

/// How far craters may reach from a spot,
/// for looking them up.
const FAR: f32 = 9.0;
/// What:
///     `ROW` is the height of one strip of the valley in world units,
///     8 units.
/// Why:
///     Trees and craters are indexed into rows by `y / ROW`,
///     so a look-up scans only the few strips around a spot instead of the whole valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROW = 8;
/// ```
const ROW: f32 = 8.0;

/// What:
///     `TreeState` says what remains of one tree,
///     crystal or boulder after the fight:
///     it is whole,
///     a burnt stump or gone.
/// Why:
///     Burning turns a tree into a stump and a later blast can remove it,
///     and the terrain renderer shows each state differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeState = 'Whole' | 'Burnt' | 'Gone';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum TreeState {
    /// A whole tree as it was grown.
    #[default]
    Whole,
    /// A black stump stands where it was.
    Burnt,
    /// Burned down or blasted away with nothing left standing.
    Gone,
}

/// What:
///     `Crater` is one bomb crater:
///     its middle on the valley floor,
///     its radius and its depth.
/// Why:
///     A blast stores it in `Scars` and the terrain lowers the ground by `shape` wherever the crater reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Crater = { p: Vec2; r: number; deep: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Crater {
    /// Middle of the crater on the valley floor in world units.
    pub p: Vec2,
    /// Radius of the bowl in world units.
    pub r: f32,
    /// Depth of the bowl in world units before older craters wear it down.
    pub deep: f32,
}
/// What:
///     The methods of a `Crater`.
/// Why:
///     The terrain asks a crater for its height change at a point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Crater.shape(p: Vec2): number
/// ```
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
        return (bowl + rim) * self.deep
    }
}

/// Everything that happened to the land so far.
#[derive(Clone, Default)]
pub struct Scars {
    /// Every crater made so far in the order it was made.
    pub craters: Vec<Crater>,
    /// Trees and craters by stretch of the valley,
    /// for quick look-up.
    pub tree_rows: Vec<Vec<u32>>,
    /// Craters by stretch of the valley;
    /// each entry is an index into `craters`.
    crater_rows: Vec<Vec<u32>>,
    /// How many trees have caught fire and turned into a burnt stump.
    pub burnt: u32,
    /// Trees that caught fire and have yet to fall in.
    kindled: VecDeque<u32>,
}
/// What:
///     The methods that build and query the `Scars` lookup rows.
/// Why:
///     The terrain needs to know whether any scar exists and find nearby trees and craters quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scars { static index(trees: Tree[], len: number): Scars; static rows(list, y0, y1); isEmpty(): boolean; kindling(): boolean; }
/// ```
impl Scars {
    /// What:
    ///     `index(trees, len)` builds an empty `Scars` with one row per `ROW` units of valley length `len`.
    ///     It puts the index of every tree into the tree row that holds the tree's `y` coordinate.
    /// Why:
    ///     `Terrain::grow` calls it once after growing trees,
    ///     so later look-ups find nearby trees without scanning them all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static index(trees: Tree[], len: number): Scars {
    ///   const s = new Scars(Math.floor(len / ROW) + 2);
    ///   trees.forEach((t, i) => s.treeRows[Math.max(0, Math.floor(t.p[1] / ROW))].push(i));
    ///   return s;
    /// }
    /// ```
    pub fn index(trees: &[Tree], len: f32) -> Self {
        let n = (len / ROW) as usize + 2;
        let mut s = Scars { tree_rows: vec![Vec::new(); n], crater_rows: vec![Vec::new(); n], ..Default::default() };
        for (i, t) in trees.iter().enumerate() {
            s.tree_rows[(t.p.y / ROW).max(0.0) as usize].push(i as u32);
        }
        return s
    }
    /// What:
    ///     `rows(list, y0, y1)` walks every stored index in the rows that cover the valley stretch from `y0` to `y1`.
    ///     It clamps the row range to the rows that exist and returns an iterator over the numbers.
    /// Why:
    ///     `trees_near` and `craters_near` scan only the rows around a spot instead of every tree or crater.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rows(list: number[][], y0: number, y1: number): Iterable<number> {
    ///   const a = Math.min(list.length, Math.max(0, Math.floor(y0 / ROW)));
    ///   const b = Math.max(a, Math.min(list.length, Math.floor(y1 / ROW) + 1));
    ///   return list.slice(a, b).flat();
    /// }
    /// ```
    fn rows(list: &[Vec<u32>], y0: f32, y1: f32) -> impl Iterator<Item = usize> + '_ {
        let a = ((y0 / ROW).max(0.0) as usize).min(list.len());
        let b = ((y1 / ROW).max(0.0) as usize + 1).min(list.len()).max(a);
        return list[a..b].iter().flatten().map(|&i| return i as usize)
    }
    /// What:
    ///     `is_empty()` is true when no crater exists and no tree has burnt.
    /// Why:
    ///     `Terrain::fresh` uses it to tell whether the valley is still as it was grown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isEmpty(): boolean { return this.craters.length === 0 && this.burnt === 0; }
    /// ```
    pub fn is_empty(&self) -> bool {
        return self.craters.is_empty() && self.burnt == 0
    }
    /// What:
    ///     `kindling()` is true while at least one burnt tree still has to fall down.
    /// Why:
    ///     The scar step asks it each tick before calling `burn_down` to drop up to two trees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kindling(): boolean { return this.kindled.length > 0; }
    /// ```
    pub fn kindling(&self) -> bool {
        return !self.kindled.is_empty()
    }
}

/// A tree that has just caught fire.
#[derive(Clone, Copy, Debug)]
pub struct Lit {
    /// Position of the burning tree's base in the world,
    /// with `x` and `y` on the valley floor and `z` the ground height.
    pub at: bevy::math::Vec3,
    /// Height of the tree in world units.
    pub tall: f32,
}

/// What:
///     `Col` is a type alias for three floats holding a color's red,
///     green and blue channels from 0 to 1.
///     The siblings a reader might expect are `[u8; 3]` for bytes and `[u8; 4]` for bytes plus glow,
///     but this name holds the working floats of a color mix.
/// Why:
///     `load` and `store` convert between the stored byte colors and these floats,
///     and `mix3` and `hex` in the terrain module work in the same floats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Col = [number, number, number];
/// ```
type Col = [f32; 3];
/// What:
///     `load(c)` turns the first three bytes of a stored color into floats from 0 to 1 by dividing by 255.
///     The fourth byte is the glow and is ignored here.
/// Why:
///     `char_ground` blends a new color over the stored ground color with float `mix3`,
///     so the stored bytes must be brought to the same 0 to 1 range first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function load(c: Uint8Array): Col { return [c[0] / 255, c[1] / 255, c[2] / 255]; }
/// ```
fn load(c: [u8; 4]) -> Col {
    return [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}
/// What:
///     `store(c, glow)` turns three color floats and one glow float back into four bytes.
///     Each value is clamped to 0 to 1,
///     scaled by 255,
///     given 0.5 and truncated so it rounds to the nearest byte.
/// Why:
///     `char_ground` and `paint_stumps` write the mixed colors back into the terrain's stored byte buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function store(c: Col, glow: number): Uint8Array {
///   const q = (v: number) => Math.trunc(Math.min(1, Math.max(0, v)) * 255 + 0.5);
///   return Uint8Array.of(q(c[0]), q(c[1]), q(c[2]), q(glow));
/// }
/// ```
fn store(c: Col, glow: f32) -> [u8; 4] {
    let q = |v: f32| return (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    return [q(c[0]), q(c[1]), q(c[2]), q(glow)]
}

/// What:
///     The `Terrain` methods that add the marks of a fight:
///     burning ground,
///     burning trees,
///     craters,
///     ash,
///     reshaping heights and repainting colours.
/// Why:
///     All of them change the terrain's height map,
///     colours and sky blocks,
///     so they live in one block beside those fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Terrain.prototype.burn / burnDown / blast / ash / reshape / charGround / paintStumps
/// ```
impl Terrain {
    /// Trees near a spot,
    /// by number.
    fn trees_near(&self, p: Vec2, reach: f32) -> Vec<usize> {
        return Scars::rows(&self.scars.tree_rows, p.y - reach - 4.0, p.y + reach + 4.0).filter(|&i| return self.trees[i].p.distance(p) < reach + self.trees[i].r).collect()
    }

    /// Burn the ground around a spot.
    /// `heat` runs from 0 to 1.
    /// Trees caught in it burn down one after the other,
    /// as `burn_down` is called.
    pub fn burn(&mut self, p: Vec2, r: f32, heat: f32) {
        self.char_ground(p, r, heat, None);
        self.kindle(p, r * 0.92, heat);
    }

    /// What:
    ///     `kindle(p, r, heat)` sets every whole tree of shape 0 or 1 within reach `r` of `p` on fire.
    ///     It does nothing when `heat` is below 0.3,
    ///     marks each caught tree `Burnt`,
    ///     counts it in `burnt` and queues its number for `burn_down`.
    /// Why:
    ///     A flame spreads to trees around it,
    ///     and they fall in one after the other over the next steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function kindle(p: Vec2, r: number, heat: number): void {
    ///   if (heat < 0.3) return;
    ///   for (const i of this.treesNear(p, r)) {
    ///     const t = this.trees[i];
    ///     if (t.state === TreeState.Whole && t.shape < 2 && dist(t.p, p) < r + t.r * 0.35) {
    ///       t.state = TreeState.Burnt; this.scars.burnt++; this.scars.kindled.push(i);
    ///     }
    ///   }
    /// }
    /// ```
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
        return Some(Lit { at: p.extend(z), tall })
    }

    /// Blow a crater and burn what is around it.
    pub fn blast(&mut self, p: Vec2, r: f32, deep: f32, burn: f32) {
        // Not under buildings and pads, and not under water.
        let wet = self.solid(p) <= WATER;
        let built = self.sites.iter().zip(&self.state).filter(|x| return *x.1 != Built::Planned).any(|(s, _)| {
            let l = s.to_local(p);
            let d = if s.kind == Kind::Wall { vec2((l.x.abs() - s.r).max(0.0), l.y).length() - 3.0 } else { l.length() - s.r * s.kind.reach().min(1.3) };
            return d < if s.kind == Kind::Pad { r * 1.2 } else { r * 0.5 }
        });
        if wet {
            return;
        }
        if built {
            return self.burn(p, burn, 1.0);
        }
        // Bombs on the same spot dig a little deeper each time, up to a point.
        let mut c = Crater { p, r, deep };
        let worn: f32 = self.craters_near(p, 0.0).iter().map(|&i| return -self.scars.craters[i].shape(p)).sum::<f32>().max(0.0);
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
        return (-n..=n).map(|k| return (s.pos + along * (s.r * k as f32 / n as f32), 13.0)).collect()
    }

    /// What:
    ///     `craters_near(p, reach)` lists the numbers of the craters whose middle is within `reach` of `p` plus their own radius times 1.75.
    ///     It scans only the rows around `p` with an extra `FAR * 1.75` margin.
    /// Why:
    ///     `blast` sums their depth at `p` to dig repeated bombs deeper,
    ///     and `reshape` needs every crater that can lower a block of ground.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function cratersNear(p: Vec2, reach: number): number[] {
    ///   const r = reach + FAR * 1.75;
    ///   return [...Scars.rows(this.scars.crater_rows, p.y - r, p.y + r)]
    ///     .filter((i) => dist(this.scars.craters[i].p, p) < reach + this.scars.craters[i].r * 1.75);
    /// }
    /// ```
    fn craters_near(&self, p: Vec2, reach: f32) -> Vec<usize> {
        let r = reach + FAR * 1.75;
        return Scars::rows(&self.scars.crater_rows, p.y - r, p.y + r).filter(|&i| return self.scars.craters[i].p.distance(p) < reach + self.scars.craters[i].r * 1.75).collect()
    }

    /// What:
    ///     `trees()` lends the slice of every tree,
    ///     crystal and boulder grown in the valley.
    /// Why:
    ///     The tests read it to find a tree to burn and to count the trees that are no longer whole.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// trees(): readonly Tree[] { return this.trees; }
    /// ```
    pub fn trees(&self) -> &[Tree] {
        return &self.trees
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
        let holes: Vec<Crater> = self.craters_near(mid, reach).into_iter().map(|i| return self.scars.craters[i]).collect();
        for y in y0..y1 {
            self.bare_row(y, x0, x1, &mut z);
            for (v, x) in z[(y - y0) * w..].iter_mut().zip(x0..) {
                if *v > WATER - 0.2 {
                    let p = vec2(x as f32 / c - HALF_W, y as f32 / c);
                    *v += holes.iter().map(|h| return h.shape(p)).sum::<f32>();
                }
            }
        }
        for i in self.trees_near(mid, reach) {
            let shown = self.trees[i].shown();
            let Some(t) = shown else { continue };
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
            let Some(t) = self.trees[i].shown().filter(|t| return t.state == TreeState::Burnt) else { continue };
            let r = t.r + 0.3;
            for j in ((t.p.y - r) * 2.0).max(0.0) as usize..=((t.p.y + r) * 2.0) as usize {
                for x in ((t.p.x - r + HALF_W) * 2.0).max(0.0) as usize..=(((t.p.x + r + HALF_W) * 2.0) as usize).min(HALF - 1) {
                    if j < self.rows / 2 && vec2(x as f32 * 0.5 - HALF_W, j as f32 * 0.5).distance(t.p) < r {
                        self.col[j * HALF + x] = store(hex(0x120d15), 0.0);
                    }
                }
            }
        }
    }
}
