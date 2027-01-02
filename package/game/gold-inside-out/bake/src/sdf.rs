//! Building blocks for solid shapes,
//! described by the distance to their surface.
//!
//! What:
//!     Functions that each measure the signed distance from a point `p` to one simple shape,
//!     and a `Wing` type that does the same for a flat aircraft wing.
//!     Signed distance is negative inside the shape,
//!     zero on its surface,
//!     and positive outside it.
//! Why:
//!     The picture program `bake` builds every plane and machine out of these pieces,
//!     and walking along a ray to find a surface needs only this distance at each step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // each shape is a function distance(point: Vec3): number, negative inside the solid
//! ```

/// What:
///     `glam` is a small and fast linear algebra crate for 2D and 3D vectors,
///     used widely in Rust graphics programs.
///     `Vec2` and `Vec3` are a pair and a triple of 32-bit floats (`f32`),
///     and `vec2` and `vec3` build them.
/// Why:
///     Every shape function works with 3D points,
///     and `Vec2` is enough for a ring's cross-section and the wing's two corners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vector2, Vector3 } from 'three';
/// ```
use glam::{Vec2, Vec3, vec2, vec3};

/// What:
///     `V` is another name for `Vec3`,
///     a point or direction in the model's coordinates:
///     x to the right,
///     y forward,
///     z up.
///     The sibling vector types are `Vec2` (two floats) and `DVec3` (three 64-bit floats).
/// Why:
///     Every shape function takes three such points or directions,
///     and the short name keeps the formulas readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type V = Vec3;
/// ```
pub type V = Vec3;

/// What:
///     `ell` is the signed distance to an ellipsoid:
///     a ball stretched by `r` along the x,
///     y and z axes,
///     centred at `c`.
///     `p` is the point measured.
///     The value is a close estimate rather than the exact distance far from the shape.
/// Why:
///     Most bodies are stretched round shapes,
///     such as a fuselage or a tank's hull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ell(p: V, c: V, r: V): number {
///   const q = p.sub(c).div(r);
///   return q.length() * (q.length() - 1) / q.div(r).length();
/// }
/// ```
pub fn ell(p: V, c: V, r: V) -> f32 {
    let q = (p - c) / r;
    let k0 = q.length();
    let k1 = (q / r).length().max(1e-6);
    return k0 * (k0 - 1.0) / k1
}
/// What:
///     `ball` is the exact signed distance to a sphere centred at `c` with radius `r`.
/// Why:
///     Round ends,
///     domes,
///     wheels and lamps are balls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ball(p: V, c: V, r: number): number {
///   return p.sub(c).length() - r;
/// }
/// ```
pub fn ball(p: V, c: V, r: f32) -> f32 {
    return (p - c).length() - r
}
/// What:
///     `bx` is the signed distance to a box centred at `c` whose half size on each axis is `b`,
///     with every edge rounded off by `round`.
/// Why:
///     Boxes with rounded corners make hulls,
///     wings and tail fins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bx(p: V, c: V, b: V, round: number): number {
///   const q = p.sub(c).abs().sub(b).add(round);
///   return q.max(0).length() + Math.min(q.maxComponent(), 0) - round;
/// }
/// ```
pub fn bx(p: V, c: V, b: V, round: f32) -> f32 {
    let q = (p - c).abs() - b + round;
    return q.max(V::ZERO).length() + q.max_element().min(0.0) - round
}
/// What:
///     `capsule` is the signed distance to a rod from `a` to `b` with a half-sphere of radius `r` at each end.
/// Why:
///     Guns,
///     struts and legs are capsules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function capsule(p: V, a: V, b: V, r: number): number {
///   return cone(p, a, b, r, r);
/// }
/// ```
pub fn capsule(p: V, a: V, b: V, r: f32) -> f32 {
    return cone(p, a, b, r, r)
}
/// What:
///     A rounded rod whose thickness changes from `ra` to `rb`.
///     `cone` is the signed distance to a rod from `a` to `b` whose radius is `ra` at `a` and `rb` at `b`,
///     with a half-sphere at each end.
/// Why:
///     Noses,
///     tails and antennae taper,
///     which a cylinder of one radius cannot do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cone(p: V, a: V, b: V, ra: number, rb: number): number {
///   const pa = p.sub(a), ba = b.sub(a);
///   const h = clamp(dot(pa, ba) / dot(ba, ba), 0, 1);
///   return pa.sub(ba.mul(h)).length() - (ra + (rb - ra) * h);
/// }
/// ```
pub fn cone(p: V, a: V, b: V, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
    return (pa - ba * h).length() - (ra + (rb - ra) * h)
}
/// What:
///     Ring around the y axis.
///     `ring_y` is the signed distance to a torus (a doughnut) whose middle circle lies around the y axis through `c`,
///     with `r` the radius of that circle and `w` the radius of the tube.
/// Why:
///     Rings stand for engine cowlings,
///     guards and crosshair slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ringY(p: V, c: V, r: number, w: number): number {
///   const q = p.sub(c);
///   return length2(sqrt(q.x * q.x + q.z * q.z) - r, q.y) - w;
/// }
/// ```
pub fn ring_y(p: V, c: V, r: f32, w: f32) -> f32 {
    let q = p - c;
    return vec2(vec2(q.x, q.z).length() - r, q.y).length() - w
}
/// What:
///     Ring around the z axis.
///     `ring_z` is the signed distance to a torus around the z axis through `c`,
///     with middle circle radius `r` and tube radius `w`.
/// Why:
///     Drones,
///     haloes and turret rings lie flat around the z axis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ringZ(p: V, c: V, r: number, w: number): number {
///   const q = p.sub(c);
///   return length2(sqrt(q.x * q.x + q.y * q.y) - r, q.z) - w;
/// }
/// ```
pub fn ring_z(p: V, c: V, r: f32, w: f32) -> f32 {
    let q = p - c;
    return vec2(vec2(q.x, q.y).length() - r, q.z).length() - w
}
/// What:
///     Ring around the x axis.
///     `ring_x` is the signed distance to a torus around the x axis through `c`,
///     with middle circle radius `r` and tube radius `w`.
/// Why:
///     The gunboat's prow ring and mine slots lie around the x axis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ringX(p: V, c: V, r: number, w: number): number {
///   const q = p.sub(c);
///   return length2(sqrt(q.y * q.y + q.z * q.z) - r, q.x) - w;
/// }
/// ```
pub fn ring_x(p: V, c: V, r: f32, w: f32) -> f32 {
    let q = p - c;
    return vec2(vec2(q.y, q.z).length() - r, q.x).length() - w
}
/// What:
///     `cyl_y` is the signed distance to a cylinder centred at `c` whose axis runs along y,
///     with radius `r`,
///     half-height `half` from its middle to each flat end,
///     and edges rounded by `round`.
/// Why:
///     Engine pods,
///     muzzles and pots stand along y.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cylY(p: V, c: V, r: number, half: number, round: number): number {
///   const q = p.sub(c);
///   const d = vec2(sqrt(q.x * q.x + q.z * q.z) - r + round, abs(q.y) - half + round);
///   return d.max(0).length() + Math.min(d.maxComponent(), 0) - round;
/// }
/// ```
pub fn cyl_y(p: V, c: V, r: f32, half: f32, round: f32) -> f32 {
    let q = p - c;
    let d = vec2(vec2(q.x, q.z).length() - r + round, q.y.abs() - half + round);
    return d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - round
}
/// What:
///     `cyl_z` is the signed distance to a cylinder centred at `c` whose axis runs along z,
///     with radius `r`,
///     half-height `half` from its middle to each flat end,
///     and edges rounded by `round`.
/// Why:
///     Turret bases,
///     seats and drum shapes stand along z.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cylZ(p: V, c: V, r: number, half: number, round: number): number {
///   const q = p.sub(c);
///   const d = vec2(sqrt(q.x * q.x + q.y * q.y) - r + round, abs(q.z) - half + round);
///   return d.max(0).length() + Math.min(d.maxComponent(), 0) - round;
/// }
/// ```
pub fn cyl_z(p: V, c: V, r: f32, half: f32, round: f32) -> f32 {
    let q = p - c;
    let d = vec2(vec2(q.x, q.y).length() - r + round, q.z.abs() - half + round);
    return d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - round
}
/// What:
///     `octa` is the signed distance to an octahedron:
///     a diamond shape with eight flat faces,
///     centred at `c`,
///     with half-width `r` along each axis.
///     The value is scaled a little so far corners stay outside the shape's ball.
/// Why:
///     Lamp covers,
///     crystals and stingers are pointed gems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function octa(p: V, c: V, r: V): number {
///   const q = p.sub(c).abs().div(r);
///   return (q.x + q.y + q.z - 1) * Math.min(r.x, r.y, r.z) * 0.62;
/// }
/// ```
pub fn octa(p: V, c: V, r: V) -> f32 {
    let q = (p - c).abs() / r;
    return (q.x + q.y + q.z - 1.0) * r.min_element() * 0.62
}
/// What:
///     Smooth union.
///     `su` joins two distances `a` and `b` into one shape,
///     with a rounded seam of width `k` where a plain minimum would leave a sharp crease.
/// Why:
///     Plane bodies are two ellipsoids blended into one seamless hull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function su(a: number, b: number, k: number): number {
///   const h = clamp(0.5 + 0.5 * (b - a) / k, 0, 1);
///   return b + (a - b) * h - k * h * (1 - h);
/// }
/// ```
pub fn su(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    return b + (a - b) * h - k * h * (1.0 - h)
}
/// What:
///     A flat wing:
///     thin in z,
///     outline given by leading and trailing edge at the root and the tip.
///     `p.x` must already be mirrored to the positive side.
///     The fields describe that outline and the lens-shaped section,
///     and the methods `d` and `uv` measure a point against it.
/// Why:
///     Every plane and many machines share this one wing shape,
///     so its outline,
///     its thickness and its bend are described here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Wing = {
///   root: number; tip: number;
///   front: [number, number]; back: [number, number];
///   z: [number, number]; thick: [number, number];
///   bow: number; round: number;
/// };
/// ```
pub struct Wing {
    /// x of the wing root in the model.
    pub root: f32,
    /// x of the wing tip in the model.
    pub tip: f32,
    /// y of the front edge at root and tip.
    pub front: (f32, f32),
    /// y of the back edge at root and tip.
    pub back: (f32, f32),
    /// z at root and tip.
    pub z: (f32, f32),
    /// Half the thickness in z at the middle of the chord,
    /// at the root and at the tip.
    pub thick: (f32, f32),
    /// Bends the outline:
    /// positive bulges the middle forward.
    pub bow: f32,
    /// Share of the span,
    /// from the tip,
    /// over which the outline rounds off.
    pub round: f32,
}
/// What:
///     `impl Wing` holds the methods that read a wing's outline and measure a point against it.
/// Why:
///     The shape functions of `models.rs` call `d` and the paint functions call `uv`,
///     so both go through the one outline described by `edges`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Wing { edges(s: number): [number, number]; uv(p: V): [number, number]; d(p: V): number; }
/// ```
impl Wing {
    /// What:
    ///     Front and back edge at a share of the span.
    ///     `edges` returns the y of the front edge and the y of the back edge at share `s` of the span,
    ///     where 0 is the root and 1 the tip.
    ///     The bow bends the middle forward and `round` pulls the last part before the tip to a point.
    /// Why:
    ///     `d` and `uv` both need the outline's y limits at a span position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function edges(s: number): [frontY: number, backY: number];
    /// ```
    fn edges(&self, s: f32) -> (f32, f32) {
        let b = self.bow * 4.0 * s * (1.0 - s);
        let f = self.front.0 + (self.front.1 - self.front.0) * s + b;
        let k = self.back.0 + (self.back.1 - self.back.0) * s + b * 0.5;
        let q = ((s - 1.0 + self.round) / self.round.max(1e-3)).max(0.0);
        let half = (f - k) * 0.5 * (1.0 - q * q * 0.94).max(0.0).sqrt();
        return ((f + k) * 0.5 + half, (f + k) * 0.5 - half)
    }
    /// What:
    ///     Position along the span 0..1 and along the chord 0..1 from the back.
    ///     `uv` returns where point `p` lies on the wing:
    ///     the share of the span from root 0 to tip 1,
    ///     and the share of the chord from the back edge 0 to the front edge 1.
    /// Why:
    ///     The paint functions draw stripes and markings by those two shares.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function uv(p: V): [span: number, chord: number];
    /// ```
    pub fn uv(&self, p: V) -> (f32, f32) {
        let s = ((p.x - self.root) / (self.tip - self.root)).clamp(0.0, 1.0);
        let (f, k) = self.edges(s);
        return (s, (p.y - k) / (f - k).max(1e-3))
    }
    /// What:
    ///     `d` is the signed distance from point `p` to the wing's surface,
    ///     negative inside it and positive outside it.
    ///     The value is scaled down a little because the sloped edges make the raw formula too large.
    /// Why:
    ///     The shape functions take the smallest distance among all parts of a model.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function d(p: V): number {
    ///   // find the outline at p's span position, then the distance to the lens-shaped section
    /// }
    /// ```
    pub fn d(&self, p: V) -> f32 {
        let s = ((p.x - self.root) / (self.tip - self.root)).clamp(0.0, 1.0);
        let (f, k) = self.edges(s);
        let z = self.z.0 + (self.z.1 - self.z.0) * s * s;
        let th = self.thick.0 + (self.thick.1 - self.thick.0) * s;
        let mid = (f + k) * 0.5;
        let half = (f - k) * 0.5;
        // Slopes of the edges make the raw distance too large; scale it back.
        let slope = ((self.front.1 - self.front.0) / (self.tip - self.root)).abs().max(((self.back.1 - self.back.0) / (self.tip - self.root)).abs()) + self.bow.abs() * 3.0;
        let q = ((s - 1.0 + self.round) / self.round.max(1e-3)).clamp(0.0, 1.0);
        let adjusted = slope + q * q * 1.6;
        let dy = ((p.y - mid).abs() - half) / (1.0 + adjusted * adjusted).sqrt();
        let dx = (p.x - self.tip).max(self.root - p.x);
        // Lens-shaped section.
        let c = ((p.y - mid) / half).clamp(-1.0, 1.0);
        let dz = (p.z - z).abs() - th * (1.0 - 0.72 * c * c);
        let offset = vec3(dx, dy, dz);
        return (offset.max(V::ZERO).length() + offset.max_element().min(0.0) - 0.006) * 0.82
    }
}

/// What:
///     `noise3` gives a value from 0 to 1 that changes smoothly with the point `p` in 3D.
///     It hashes whole-number points to fixed pseudo-random numbers and blends the eight corners around `p`.
///     The same `p` always gives the same value.
/// Why:
///     Rocks,
///     crystals and paint get uneven surfaces and mottled colour without storing a picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noise3(p: V): number {
///   // hash the 8 lattice corners around p, then trilinearly blend their values
/// }
/// ```
pub fn noise3(p: V) -> f32 {
    let h = |x: i32, y: i32, z: i32| {
        let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ z.wrapping_mul(2_147_483_647 / 3)) as u32;
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        return ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
    };
    let f = p.floor();
    let t = p - f;
    let smooth = t * t * (V::splat(3.0) - 2.0 * t);
    let (x, y, z) = (f.x as i32, f.y as i32, f.z as i32);
    let l = |a: f32, b: f32, along: f32| return a + (b - a) * along;
    return l(
        l(l(h(x, y, z), h(x + 1, y, z), smooth.x), l(h(x, y + 1, z), h(x + 1, y + 1, z), smooth.x), smooth.y),
        l(l(h(x, y, z + 1), h(x + 1, y, z + 1), smooth.x), l(h(x, y + 1, z + 1), h(x + 1, y + 1, z + 1), smooth.x), smooth.y),
        smooth.z,
    )
}
