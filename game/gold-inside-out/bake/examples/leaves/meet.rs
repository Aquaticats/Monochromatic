// The way of the larger pictures: `meet` in sprites.wgsl does the same.
fn meet(l: &Pic, ro: Vec3, rd: Vec3) -> (f32, f32, Vec2) {
    let mut o = (0.0, 0.0, Vec2::ZERO);
    let b = ro.dot(rd);
    let q = b * b - ro.dot(ro) + var("B", 1.1);
    if q <= 0.0 {
        return o;
    }
    let (rf, off) = (rd.dot(l.f), ro.dot(l.f));
    // Nor is there anything in front of its front or behind its back.
    let near = (-b - q.sqrt()).max((l.slab.1 + 0.02 - off) / rf);
    let far = (-b + q.sqrt()).min((l.slab.0 - 0.02 - off) / rf);
    if near >= far {
        return o;
    }
    let start = l.uv(ro + rd * near);
    let run = l.uv(ro + rd * far) - start;
    let n = (run.length() / var("D", 0.017)).ceil().clamp(2.0, var("N", 24.0));
    let e = (run + vec2(1e-6, 0.0)).normalize() * 1.2 / (l.side as f32 / 2.0);
    let z = |s: f32| off + rf * (near + (far - near) * s) - l.depth(start + run * s);
    let (mut lo, mut d_lo) = (0.0, z(0.0).max(0.001));
    for i in 1..=n as u32 {
        let hi = i as f32 / n;
        let d_hi = z(hi);
        if d_hi < 0.0 {
            let mut m = vec2(hi, d_hi);
            let mut before = lo;
            if d_lo >= 0.0 {
                let (mut p, mut r) = (vec2(lo, d_lo), m);
                for _ in 0..var("R", 3.0) as u32 {
                    m.x = p.x + (r.x - p.x) * (p.y / (p.y - r.y).max(1e-5)).clamp(0.1, 0.9);
                    m.y = z(m.x);
                    if m.y < 0.0 { r = m } else { p = m }
                    if m.y.abs() < 0.006 {
                        break;
                    }
                }
                before = p.x;
            }
            let at = start + run * m.x;
            if l.colour(at).w > 0.04 {
                let (ahead, behind) = (l.depth(at + e), l.depth(at - e));
                let jump = (ahead - behind).abs();
                // How much the depth changes over that distance if it is the surface itself that is so steep.
                let nn = l.face(at);
                let steep = nn.dot(vec2(e.x, -e.y)).abs() * 4.0 * PAD / (1.0 - nn.length_squared()).max(0.0).sqrt().max(0.03);
                let wall = jump > var("W", 0.1) + steep * var("S", 4.0);
                if m.y.abs() < var("H", 0.03) && !wall {
                    return (near + (far - near) * m.x, 1.0, at);
                }
                if !wall {
                    if o.1 == 0.0 {
                        o.1 = -2.0;
                    }
                } else if o.1 != -1.0 {
                    o.1 = -1.0;
                    o.2 = start + run * before - e * 2.0;
                    o.0 = (l.depth(o.2) - off) / rf;
                    // Only what is broad may go on behind it: not a spike.
                    let far = o.2 - e.normalize() * var("L", 0.05);
                    if l.colour(far).w < 0.5 || (l.depth(far) - l.depth(o.2)).abs() > var("LD", 0.12) {
                        o.1 = -2.0;
                    }
                }
            }
        }
        (lo, d_lo) = (hi, d_hi);
    }
    o
}

/// The numbers can be changed from outside,
/// to try others.
fn var(name: &str, or: f32) -> f32 {
    use std::sync::OnceLock;
    static ALL: OnceLock<HashMap<String, f32>> = OnceLock::new();
    *ALL.get_or_init(|| std::env::vars().filter_map(|(k, v)| Some((k, v.parse().ok()?))).collect()).get(name).unwrap_or(&or)
}
