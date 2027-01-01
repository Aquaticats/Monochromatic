//! Building blocks for solid shapes,
//! described by the distance to their surface.
use glam::{Vec2, Vec3, vec2, vec3};

pub type V = Vec3;

pub fn ell(p: V, c: V, r: V) -> f32 {
    let q = (p - c) / r;
    let k0 = q.length();
    let k1 = (q / r).length().max(1e-6);
    k0 * (k0 - 1.0) / k1
}
pub fn ball(p: V, c: V, r: f32) -> f32 {
    (p - c).length() - r
}
pub fn bx(p: V, c: V, b: V, round: f32) -> f32 {
    let q = (p - c).abs() - b + round;
    q.max(V::ZERO).length() + q.max_element().min(0.0) - round
}
pub fn capsule(p: V, a: V, b: V, r: f32) -> f32 {
    cone(p, a, b, r, r)
}
/// A rounded rod whose thickness changes from `ra` to `rb`.
pub fn cone(p: V, a: V, b: V, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
    (pa - ba * h).length() - (ra + (rb - ra) * h)
}
/// Ring around the y axis.
pub fn ring_y(p: V, c: V, r: f32, w: f32) -> f32 {
    let q = p - c;
    vec2(vec2(q.x, q.z).length() - r, q.y).length() - w
}
/// Ring around the z axis.
pub fn ring_z(p: V, c: V, r: f32, w: f32) -> f32 {
    let q = p - c;
    vec2(vec2(q.x, q.y).length() - r, q.z).length() - w
}
/// Ring around the x axis.
pub fn ring_x(p: V, c: V, r: f32, w: f32) -> f32 {
    let q = p - c;
    vec2(vec2(q.y, q.z).length() - r, q.x).length() - w
}
pub fn cyl_y(p: V, c: V, r: f32, half: f32, round: f32) -> f32 {
    let q = p - c;
    let d = vec2(vec2(q.x, q.z).length() - r + round, q.y.abs() - half + round);
    d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - round
}
pub fn cyl_z(p: V, c: V, r: f32, half: f32, round: f32) -> f32 {
    let q = p - c;
    let d = vec2(vec2(q.x, q.y).length() - r + round, q.z.abs() - half + round);
    d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - round
}
pub fn octa(p: V, c: V, r: V) -> f32 {
    let q = (p - c).abs() / r;
    (q.x + q.y + q.z - 1.0) * r.min_element() * 0.62
}
/// Smooth union.
pub fn su(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}
/// A flat wing:
/// thin in z,
/// outline given by leading and trailing edge at the root and the tip.
/// `p.x` must already be mirrored to the positive side.
pub struct Wing {
    pub root: f32,
    pub tip: f32,
    /// y of the front edge at root and tip.
    pub front: (f32, f32),
    pub back: (f32, f32),
    /// z at root and tip.
    pub z: (f32, f32),
    pub thick: (f32, f32),
    /// Bends the outline:
    /// positive bulges the middle forward.
    pub bow: f32,
    /// Share of the span,
    /// from the tip,
    /// over which the outline rounds off.
    pub round: f32,
}
impl Wing {
    /// Front and back edge at a share of the span.
    fn edges(&self, s: f32) -> (f32, f32) {
        let b = self.bow * 4.0 * s * (1.0 - s);
        let f = self.front.0 + (self.front.1 - self.front.0) * s + b;
        let k = self.back.0 + (self.back.1 - self.back.0) * s + b * 0.5;
        let q = ((s - 1.0 + self.round) / self.round.max(1e-3)).max(0.0);
        let half = (f - k) * 0.5 * (1.0 - q * q * 0.94).max(0.0).sqrt();
        ((f + k) * 0.5 + half, (f + k) * 0.5 - half)
    }
    /// Position along the span 0..1 and along the chord 0..1 from the back.
    pub fn uv(&self, p: V) -> (f32, f32) {
        let s = ((p.x - self.root) / (self.tip - self.root)).clamp(0.0, 1.0);
        let (f, k) = self.edges(s);
        (s, (p.y - k) / (f - k).max(1e-3))
    }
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
        let slope = slope + q * q * 1.6;
        let dy = ((p.y - mid).abs() - half) / (1.0 + slope * slope).sqrt();
        let dx = (p.x - self.tip).max(self.root - p.x);
        // Lens-shaped section.
        let c = ((p.y - mid) / half).clamp(-1.0, 1.0);
        let dz = (p.z - z).abs() - th * (1.0 - 0.72 * c * c);
        let q = vec3(dx, dy, dz);
        (q.max(V::ZERO).length() + q.max_element().min(0.0) - 0.006) * 0.82
    }
}

pub fn noise3(p: V) -> f32 {
    let h = |x: i32, y: i32, z: i32| {
        let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ z.wrapping_mul(2_147_483_647 / 3)) as u32;
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0
    };
    let f = p.floor();
    let t = p - f;
    let t = t * t * (V::splat(3.0) - 2.0 * t);
    let (x, y, z) = (f.x as i32, f.y as i32, f.z as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(
        l(l(h(x, y, z), h(x + 1, y, z), t.x), l(h(x, y + 1, z), h(x + 1, y + 1, z), t.x), t.y),
        l(l(h(x, y, z + 1), h(x + 1, y, z + 1), t.x), l(h(x, y + 1, z + 1), h(x + 1, y + 1, z + 1), t.x), t.y),
        t.z,
    )
}
