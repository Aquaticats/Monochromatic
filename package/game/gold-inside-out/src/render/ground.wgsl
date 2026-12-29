@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var height_map: texture_2d<u32>;
@group(0) @binding(2) var normal_map: texture_2d<f32>;
@group(0) @binding(3) var colour_map: texture_2d<f32>;
@group(0) @binding(4) var shade_a: texture_2d<f32>;
@group(0) @binding(11) var shade_b: texture_2d<f32>;
@group(0) @binding(5) var id_map: texture_2d<u32>;
@group(0) @binding(6) var grain: texture_2d<f32>;
@group(0) @binding(7) var smp: sampler;
struct Building {
    a: vec4<f32>, // x, y, base, tall
    b: vec4<f32>, // r, rot, kind, power
    c: vec4<f32>, // flash, ruin, heat, seed
    d: vec4<f32>, // its lights for the night, their colour, the share of its hull that is gone
};
@group(0) @binding(8) var<storage, read> buildings: array<Building>;
@group(0) @binding(9) var sheet: texture_2d_array<f32>;
@group(0) @binding(10) var sheet_smp: sampler;
@group(0) @binding(12) var marks: texture_2d_array<f32>;
//LIGHT
//MARKS

// Shadows of planes and other moving things: look at their picture as the sun sees it.
fn caster_shadow(P: vec3<f32>) -> f32 {
    var lit = 1.0;
    let L = scene.sun.xyz;
    for (var i = 0u; i < scene.counts.y; i++) {
        let c = scene.casters[i];
        let rel = c.pos.xyz - P;
        let s = dot(rel, L);
        let off = L * s - rel;
        let R = c.pos.w;
        if s < 0.0 || dot(off, off) > R * R * 1.1 { continue; }
        let inv = qinv(c.rot);
        var l = qrot(inv, L);
        let flip = mirror_of(u32(c.model.x), l);
        l *= flip;
        let g = grid_of(u32(c.model.x), l);
        let fr = frame_at(u32(c.model.x), vec2<u32>(round(g)));
        let X = qrot(inv, off) * flip / R;
        let uv = vec2(dot(X, fr.u), -dot(X, fr.v)) / PAD * 0.5 + 0.5;
        let a = textureSampleLevel(sheet, sheet_smp, sheet_uv(fr, uv), i32(fr.layer), clamp(log2(1.0 + s * 0.10) - copies_left_out(textureDimensions(sheet).x), 0.0, 3.0)).a;
        lit *= 1.0 - a * c.model.y;
    }
    return lit;
}

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};
// One triangle that covers the screen.
@vertex
fn vertex(@builtin(vertex_index) i: u32) -> VOut {
    var o: VOut;
    o.ndc = vec2(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0;
    o.pos = vec4(o.ndc, 0.5, 1.0);
    return o;
}

const TOP_MIP = 6;

fn cell_top(c: vec2<i32>, mip: i32) -> f32 {
    let q = vec2(clamp(c.x, 0, (2048 >> u32(mip)) - 1), c.y & (RING_MASK >> u32(mip)));
    return f32(textureLoad(height_map, q, mip).g) / 256.0;
}
fn cell_h(c: vec2<i32>) -> f32 {
    return f32(textureLoad(height_map, vec2(clamp(c.x, 0, 2047), c.y & RING_MASK), 0).r) / 256.0;
}

struct Hit { t: f32, hit: bool, n: i32 };

// Walk the ray over the height map. High mips hold the tallest point of a block, so whole
// blocks that lie below the ray are skipped in one step.
fn march(ro: vec3<f32>, rd: vec3<f32>, t_from: f32, t_to: f32, first: i32, steps: i32) -> Hit {
    // Counted from the last whole turn of the ring: small numbers are exact numbers.
    let turn = floor(ro.y * CELLS / 2048.0) * 2048.0;
    let m0 = vec2((ro.x + HALF_W) * CELLS, ro.y * CELLS - turn);
    var dm = rd.xy * CELLS;
    dm = select(dm, vec2(1e-5), abs(dm) < vec2(1e-5));
    let inv = 1.0 / dm;
    let side = select(vec2(0.0), vec2(1.0), dm > vec2(0.0));
    let nudge = sign(dm) * 0.004;
    var t = t_from;
    var lv = first;
    var i = 0;
    for (; i < steps; i++) {
        if t > t_to { return Hit(t_to, false, i); }
        let size = f32(1 << u32(lv));
        let m = m0 + dm * t;
        let cell = floor((m + nudge) / size);
        let te2 = ((cell + side) * size - m0) * inv;
        let te = max(min(te2.x, te2.y), t);
        let z0 = ro.z + rd.z * t;
        let z1 = ro.z + rd.z * te;
        let top = cell_top(vec2<i32>(cell), lv);
        if min(z0, z1) > top {
            t = te;
            lv = min(lv + 1, TOP_MIP);
            continue;
        }
        if lv == 0 {
            let c = vec2<i32>(cell);
            let h00 = cell_h(c);
            let h10 = cell_h(c + vec2(1, 0));
            let h01 = cell_h(c + vec2(0, 1));
            let h11 = cell_h(c + vec2(1, 1));
            let a = clamp(m - cell, vec2(0.0), vec2(1.0));
            let b = clamp(m0 + dm * te - cell, vec2(0.0), vec2(1.0));
            let ha = max(mix(mix(h00, h10, a.x), mix(h01, h11, a.x), a.y), WATER);
            let hb = max(mix(mix(h00, h10, b.x), mix(h01, h11, b.x), b.y), WATER);
            let d0 = z0 - ha;
            let d1 = z1 - hb;
            if d0 <= 0.0 { return Hit(t, true, i); }
            if d1 <= 0.0 { return Hit(t + (te - t) * d0 / (d0 - d1), true, i); }
            t = te;
            continue;
        }
        if rd.z < 0.0 && z0 > top { t = clamp((top - ro.z) / rd.z, t, te); }
        lv -= 1;
    }
    return Hit(t, true, i);
}

// How far each square of pixels sees before land can begin. Drawn first, by `look`.
@group(1) @binding(0) var far_map: texture_2d<f32>;
// The side of such a square. The same number stands in land.rs.
const SQUARE = 8.0;

// Like `march` for a whole bundle of rays, that gets wider by `e` on each side for one unit of depth:
// across, along and down. It stops where land may lie in it, or where it is as wide as the smallest blocks.
fn look_ahead(ro: vec3<f32>, rd: vec3<f32>, e: vec3<f32>, t_from: f32) -> f32 {
    let turn = floor(ro.y * CELLS / 2048.0) * 2048.0;
    let m0 = vec2((ro.x + HALF_W) * CELLS, ro.y * CELLS - turn);
    let dm = rd.xy * CELLS;
    let wide = e.xy * CELLS;
    let fall = rd.z - e.z;
    var t = t_from;
    var lv = 5;
    for (var i = 0; i < 96; i++) {
        if t > 640.0 { return 640.0; }
        let size = f32(1 << u32(lv));
        let room = vec2(size) - wide * 2.0 * t;
        if min(room.x, room.y) < size * 0.2 { return t; }
        // As far as the bundle stays inside of two blocks each way.
        let d = room / (abs(dm) + wide);
        let te = t + min(d.x, d.y) * 0.999;
        let c = vec2<i32>(floor(min(m0 + (dm - wide) * t, m0 + (dm - wide) * te) / size));
        let top = max(max(cell_top(c, lv), cell_top(c + vec2(1, 0), lv)), max(cell_top(c + vec2(0, 1), lv), cell_top(c + vec2(1, 1), lv)));
        if ro.z + fall * te > top {
            t = te;
            lv = min(lv + 1, TOP_MIP);
            continue;
        }
        if fall < 0.0 { t = clamp((top - ro.z) / fall, t, te); }
        if lv == 0 { return t; }
        lv -= 1;
    }
    return t;
}

@fragment
fn look(in: VOut) -> @location(0) vec4<f32> {
    let k = scene.cam.w;
    let right = cross(scene.fwd.xyz, scene.up.xyz);
    let at = in.pos.xy * SQUARE / scene.view.xy * vec2(2.0, -2.0) + vec2(-1.0, 1.0);
    let rd = scene.fwd.xyz + right * at.x * k + scene.up.xyz * at.y * k * scene.view.z;
    // Half a square, and the part of a pixel by which each frame is moved.
    let half = (SQUARE * 0.5 + 0.5) * 2.0 * k / scene.view.xy * vec2(1.0, scene.view.z);
    let e = vec3(half.x, half.y * abs(scene.up.y), half.y * abs(scene.up.z)) * 1.001;
    var t0 = 8.0;
    if rd.z + e.z < 0.0 { t0 = max((scene.misc.x - scene.cam.z) / (rd.z + e.z), t0); }
    return vec4(max(look_ahead(scene.cam.xyz, rd, e, t0) * 0.9995 - 0.02, 8.0), 0.0, 0.0, 1.0);
}

struct Mat { alb: vec3<f32>, emi: vec3<f32>, gloss: f32, bump: f32 };

fn band(x: f32, w: f32, px: f32) -> f32 { return 1.0 - smoothstep(w - px, w + px, abs(x)); }

// Random straight strokes in a small square, read as writing.
fn glyph(uv: vec2<f32>, id: vec2<f32>, px: f32) -> f32 {
    let p = uv * 4.0 - 2.0;
    let r = hash22(id);
    let s = hash22(id + 7.7);
    var v = 0.0;
    if r.x > 0.35 { v = max(v, band(p.x, 0.16, px) * step(abs(p.y), 1.35)); }
    if r.y > 0.40 { v = max(v, band(p.y - 1.0, 0.16, px) * step(abs(p.x), 1.0)); }
    if s.x > 0.45 { v = max(v, band(p.y + 0.35, 0.16, px) * step(abs(p.x + 0.3), 0.75)); }
    if s.y > 0.50 { v = max(v, band(abs(p.x) - abs(p.y) * 0.8, 0.16, px) * step(abs(p.y), 1.2)); }
    if r.x + s.y > 1.1 { v = max(v, band(length(p) - 0.95, 0.15, px)); }
    return v;
}

const GOLD = vec3(1.0, 0.45, 0.10);
const CYAN = vec3(0.10, 0.86, 0.68);
const ROSE = vec3(1.0, 0.16, 0.42);

fn building(i: u32, P: vec3<f32>, n: vec3<f32>, px: f32, edge: f32, was: Mat) -> Mat {
    let bd = buildings[i];
    let T = scene.view.w;
    let r = bd.b.x;
    let tall = bd.a.w;
    let kind = i32(bd.b.z);
    let power = bd.b.w;
    let ruin = bd.c.y;
    let rel = P.xy - bd.a.xy;
    let sn = sin(bd.b.y);
    let cs = cos(bd.b.y);
    let q = vec2(rel.x * cs + rel.y * sn, -rel.x * sn + rel.y * cs);
    let nl = vec2(n.x * cs + n.y * sn, -n.x * sn + n.y * cs);
    let z = P.z - bd.a.z;
    let d = length(q);
    if z < 0.22 && kind != 7 && kind != 6 { return was; }
    let wall = 1.0 - smoothstep(0.45, 0.75, n.z);
    let ang = atan2(q.y, q.x);
    let f = z / tall;
    // Sideways position along the wall.
    var u = select(q.x, q.y, abs(nl.x) > abs(nl.y));
    if kind == 1 || kind == 14 { u = ang * r * 0.8; }
    var m = was;
    m.gloss = 0.15;
    m.bump = 0.35;

    // Courses of stone.
    let course = 1.35;
    let row = floor(z / course);
    let bu = u / 2.3 + 0.5 * (row % 2.0);
    let joint = max(band(fract(z / course) - 0.5 - 0.44, 0.045, px * 0.7), band(fract(bu) - 0.5 - 0.45, 0.03, px * 0.45));
    let fade = 1.0 - smoothstep(0.10, 0.45, px);
    let tone = 0.86 + 0.28 * hash21(vec2(floor(bu), row) + bd.c.w);
    var stone = vec3(0.262, 0.192, 0.480);

    if kind == 1 { // spire
        stone = mix(vec3(0.20, 0.15, 0.42), vec3(0.50, 0.38, 0.72), f);
        m.alb = stone;
        for (var k = 0; k < 4; k++) {
            let hi = array<f32, 4>(0.30, 0.55, 0.76, 0.92)[k];
            // Gold trim under each terrace.
            m.emi += GOLD * 1.5 * band(f - hi + 0.022, 0.007, px / tall) * wall * power;
            let lo = array<f32, 4>(0.07, 0.30, 0.55, 0.76)[k];
            let mid = (lo + hi) * 0.5;
            let cnt = array<f32, 4>(14.0, 12.0, 9.0, 7.0)[k];
            let a = fract(ang / (2.0 * PI) * cnt + 0.25) - 0.5;
            let w = a * 2.0 * PI * r * array<f32, 4>(0.90, 0.72, 0.54, 0.37)[k] / cnt;
            let hz = (f - mid) * tall;
            let arch = max(abs(w) - 0.55, abs(hz) - 1.7 + abs(w) * 0.9);
            let on = step(0.28, hash21(vec2(floor(ang / (2.0 * PI) * cnt + 0.25), f32(k) + bd.c.w)));
            let win = (1.0 - smoothstep(-px, px, arch)) * wall;
            m.alb = mix(m.alb, vec3(0.05, 0.03, 0.10), win);
            m.emi += GOLD * win * on * (2.4 + 0.5 * sin(T * 2.0 + f32(k) * 3.0 + a * 40.0)) * power;
        }
        if n.z > 0.75 { m.alb = mix(stone * 1.15, vec3(0.75, 0.42, 0.62), 0.35); }
        if f > 0.925 { m.alb = vec3(0.80, 0.42, 0.13); m.gloss = 0.6; }
    } else if kind == 2 { // ziggurat
        stone = vec3(0.42, 0.29, 0.17);
        m.alb = mix(stone, vec3(0.62, 0.46, 0.28), f);
        let qm = max(abs(q.x), abs(q.y));
        for (var k = 0; k < 4; k++) {
            let w = r * (1.0 - 0.19 * f32(k));
            let hi = array<f32, 4>(0.17, 0.35, 0.52, 0.68)[k] * tall;
            m.emi += CYAN * 1.3 * band(z - hi + 0.55, 0.16, px) * wall * power;
            if n.z > 0.7 { m.emi += CYAN * 0.5 * band(qm - w + 1.5, 0.13, px) * step(abs(z - hi), 0.6) * power; }
            // Carved panels.
            let hz = (z - hi) / tall + 0.095;
            let gu = vec2(u / 2.6, hz * tall / 2.6 + 0.5);
            let id = vec2(floor(gu.x), f32(k) * 9.0 + bd.c.w);
            if gu.y > 0.0 && gu.y < 1.0 && abs(q.x) > r * 0.24 {
                let g = glyph(vec2(fract(gu.x), gu.y), id, px * 1.6) * wall;
                m.alb *= 1.0 - 0.45 * g;
                m.emi += CYAN * g * (0.55 + 0.45 * sin(T * 1.3 + id.x * 1.7)) * 1.1 * power;
            }
        }
        if abs(q.x) < r * 0.17 && q.y < 0.0 && f < 0.69 { m.alb = vec3(0.70, 0.55, 0.38); }
        if f > 0.69 && wall > 0.5 && f < 0.88 {
            let door = max(abs(u) - 1.5, abs(z - tall * 0.76) - 2.0);
            m.emi += CYAN * 2.6 * (1.0 - smoothstep(-px, px, door)) * power;
        }
        if f > 0.905 { m.alb = vec3(0.85, 0.52, 0.16); m.gloss = 0.6; }
    } else if kind == 3 { // obelisk
        stone = vec3(0.085, 0.080, 0.190);
        m.alb = stone;
        m.gloss = 0.5;
        if f > 0.12 && f < 0.88 {
            let gu = vec2(u / 2.0 + 0.5, z / 2.4);
            if abs(u) < 1.0 {
                let g = glyph(vec2(gu.x, fract(gu.y)), vec2(floor(gu.y), bd.c.w), px * 1.8) * wall;
                let run = 0.5 + 0.5 * sin(z * 0.5 - T * 2.2);
                m.emi += CYAN * g * (0.6 + 2.2 * run * run) * power;
            }
        }
        if f > 0.895 { m.alb = vec3(0.95, 0.60, 0.18); m.gloss = 0.7; m.emi += GOLD * 0.35 * power; }
    } else if kind == 4 { // dome
        stone = vec3(0.56, 0.44, 0.64);
        m.alb = stone;
        let hz = z - tall * 0.42;
        if d < r * 0.80 && f > 0.35 && f < 0.485 {
            let cnt = 20.0;
            let a = (fract(ang / (2.0 * PI) * cnt) - 0.5) * 2.0 * PI * r * 0.74 / cnt;
            let win = (1.0 - smoothstep(-px, px, max(abs(a) - 0.62, abs(hz) - 1.1 + abs(a)))) * wall;
            m.emi += ROSE * 2.2 * win * power;
        }
        if f > 0.12 && f < 0.33 {
            let cu = fract(u / 3.4) - 0.5;
            let arch = max(abs(cu * 3.4) - 0.9, abs(z - tall * 0.205) - 1.9 + abs(cu) * 2.0);
            m.alb = mix(m.alb, vec3(0.06, 0.03, 0.12), (1.0 - smoothstep(-px, px, arch)) * wall);
            m.emi += ROSE * 0.9 * (1.0 - smoothstep(-px, px, arch)) * wall * power;
        }
        if d < r * 0.69 && f > 0.482 {
            m.alb = mix(vec3(0.05, 0.26, 0.40), vec3(0.10, 0.50, 0.58), smoothstep(0.5, 0.9, f));
            m.gloss = 0.85;
            let rib = smoothstep(0.90, 0.95, abs(cos(ang * 6.0)));
            m.alb = mix(m.alb, vec3(0.90, 0.52, 0.16), rib);
            let hoop = band(fract(f * 11.0) - 0.5, 0.05, px / tall * 11.0);
            m.alb = mix(m.alb, vec3(0.90, 0.52, 0.16), hoop * 0.6);
            if d < r * 0.11 { m.alb = vec3(0.95, 0.60, 0.2); m.emi += GOLD * 0.8 * step(0.94, f) * power; }
        }
        let mm = length(abs(q) - vec2(r * 0.86));
        if mm < r * 0.17 && f > 0.38 {
            m.alb = mix(vec3(0.70, 0.56, 0.74), vec3(0.08, 0.42, 0.52), step(0.755, f));
            m.emi += GOLD * 2.0 * band(f - 0.70, 0.016, px / tall) * wall * power;
        }
    } else if kind == 5 { // wall
        stone = vec3(0.235, 0.185, 0.400);
        m.alb = mix(stone, stone * 1.5, f);
        let bx = fract(q.x / 11.0 + 0.5) - 0.5;
        // Banners between the buttresses.
        let hang = max(abs(abs(bx) - 0.5) * 11.0 - 1.5, abs(z - tall * 0.40) - tall * 0.17 - abs(abs(bx) - 0.5) * 4.0);
        if abs(q.x) < r * 0.84 {
            let b = (1.0 - smoothstep(-px, px, hang)) * wall;
            m.alb = mix(m.alb, vec3(0.52, 0.03, 0.13), b);
            let g = glyph(vec2((abs(bx) - 0.5) * 11.0 / 3.0 + 0.5, clamp((z - tall * 0.33) / 3.4, 0.0, 1.0)), vec2(3.0, bd.c.w), px * 1.5);
            m.emi += GOLD * g * b * 0.8 * power;
        }
        let e = length(vec2(abs(q.x) - r * 0.92, q.y));
        if e < 6.2 {
            let a2 = atan2(q.y, abs(q.x) - r * 0.92);
            let cu = (fract(a2 / (2.0 * PI) * 7.0) - 0.5) * 2.0 * PI * 5.4 / 7.0;
            let win = (1.0 - smoothstep(-px, px, max(abs(cu) - 0.5, abs(z - tall * 0.62) - 1.6))) * wall;
            m.emi += GOLD * 2.2 * win * power;
            m.emi += GOLD * 1.3 * band(z - tall * 0.80, 0.20, px) * wall * power;
            if f > 0.90 { m.alb = vec3(0.42, 0.07, 0.17); }
        }
    } else if kind == 6 { // standing stones
        if d < r * 1.02 {
            m.alb = mix(vec3(0.20, 0.17, 0.32), vec3(0.33, 0.28, 0.46), vnoise(q * 1.1));
            if z < 1.2 {
                m.emi += CYAN * 0.7 * band(d - r * 0.62, 0.16, px) * power;
                let k = ang / (2.0 * PI) * 18.0;
                let cu = vec2(fract(k), (d - r * 0.46) / (r * 0.13));
                if cu.y > 0.0 && cu.y < 1.0 { m.emi += CYAN * 0.8 * glyph(cu, vec2(floor(k), bd.c.w), px * 1.3) * power; }
            }
            if d < r * 0.27 {
                let sw = vnoise(vec2(ang * 1.6 + T * 0.9 + d, d * 0.9 - T * 1.4));
                m.alb = vec3(0.02);
                m.emi += mix(CYAN, ROSE, sw) * (0.8 + 2.4 * sw * sw) * power;
            }
            if z > 3.0 {
                m.alb = vec3(0.30, 0.27, 0.42);
                let v = band(fract(z / 2.6) - 0.5, 0.42, 0.02);
                m.emi += CYAN * 1.6 * glyph(vec2(fract((ang / (2.0 * PI) * 9.0) + 0.5) * 2.4 - 0.7, fract(z / 2.6)), vec2(floor(z / 2.6), bd.c.w), px * 1.8) * wall * v * power;
            }
        }
    } else if kind == 7 { // landing pad
        let mine = power;
        let ring = mix(ROSE * 1.0, vec3(1.0, 0.62, 0.16), mine);
        if d < r * 1.13 && z > -0.5 {
            m.alb = vec3(0.042, 0.036, 0.075);
            m.gloss = 0.3;
            if n.z > 0.6 && d < r {
                let pulse = 0.75 + 0.25 * sin(T * 2.4);
                var g = band(d - r * 0.90, r * 0.045, px);
                g = max(g, band(d - r * 0.60, r * 0.022, px));
                g = max(g, max(band(q.x, r * 0.055, px) * step(abs(q.y), r * 0.38), band(q.y, r * 0.055, px) * step(abs(q.x), r * 0.38)));
                // Marks that run inwards.
                let run = fract(T * 0.6);
                let s8 = abs(fract(ang / (2.0 * PI) * 8.0) - 0.5);
                g = max(g, 0.8 * step(0.40, s8) * band(d - r * (0.86 - 0.24 * run), r * 0.018, px) * (1.0 - run));
                m.emi += ring * g * 1.7 * pulse;
                m.alb = mix(m.alb, vec3(0.09, 0.075, 0.15), band(fract(ang / (2.0 * PI) * 16.0) - 0.5, 0.47, 0.01));
            }
            if d > r * 1.0 && z > tall * 0.55 { m.emi += ring * 3.0; }
            else if wall > 0.4 { m.emi += ring * 0.9 * band(z - tall * 0.72, 0.12, px); }
        }
    } else if kind == 8 { // vault
        m.alb = vec3(0.70, 0.40, 0.10);
        m.gloss = 0.75;
        let k = 1.0 - max(abs(q.x), abs(q.y)) / r;
        if f > 0.11 {
            m.emi += GOLD * 0.9 * band(fract(k * 9.0) - 0.08, 0.06, px * 0.7) * power;
            m.emi += GOLD * 3.0 * smoothstep(0.86, 0.90, f) * power;
            let g = glyph(vec2(u / 4.4 + 0.5, (z - tall * 0.34) / 3.6), vec2(bd.c.w, 4.0), px);
            if abs(u) < 2.2 && z > tall * 0.34 && z < tall * 0.34 + 3.6 { m.emi += GOLD * 1.6 * g * power; }
        } else { m.alb = vec3(0.24, 0.18, 0.34); }
    } else if kind == 9 { // tank works: brick, glass teeth, a hot gate
        stone = vec3(0.40, 0.17, 0.15);
        m.alb = mix(stone, vec3(0.30, 0.14, 0.17), f);
        let hq = q - vec2(0.0, r * 0.14);
        let inside = abs(hq.x) < r * 0.97 && abs(hq.y) < r * 0.55;
        if inside && f > 0.40 && f < 0.73 && d > 0.0 {
            // The steep side of each tooth is lit glass, the other one sheet metal.
            let glass = smoothstep(0.35, 0.75, wall);
            m.alb = mix(vec3(0.17, 0.17, 0.25), vec3(0.06, 0.04, 0.07), glass);
            m.gloss = 0.5;
            let pane = max(band(fract(hq.y / 2.2) - 0.5, 0.44, 0.03), 0.0) * glass;
            m.emi += vec3(1.0, 0.42, 0.10) * 1.7 * pane * power;
            m.alb *= mix(0.72 + 0.28 * step(0.5, fract(hq.y / 1.5)), 1.0, glass);
        }
        // The gate.
        if abs(q.x) < r * 0.36 && q.y < -r * 0.6 {
            let gate = max(abs(q.x) - r * 0.23, z - tall * 0.36);
            let g = 1.0 - smoothstep(-px, px, gate);
            let bars = 0.55 + 0.45 * step(0.35, fract(z / 0.9 - T * 0.25));
            m.alb = mix(m.alb, vec3(0.05), g * wall);
            m.emi += vec3(1.0, 0.30, 0.05) * 3.0 * g * wall * bars * power;
            m.emi += GOLD * 1.4 * band(gate - 0.35, 0.16, px) * wall * power;
            // Two tracks as a sign.
            let s = vec2(abs(q.x) - r * 0.13, z - tall * 0.45);
            m.emi += GOLD * 1.5 * (1.0 - smoothstep(-px, px, max(abs(s.x) - r * 0.05, abs(s.y) - 0.55))) * wall * power;
        }
        // Rows of small windows.
        if f > 0.12 && f < 0.36 && wall > 0.4 && q.y > -r * 0.62 {
            let cu = (fract(u / 2.1) - 0.5) * 2.1;
            m.emi += GOLD * 1.5 * (1.0 - smoothstep(-px, px, max(abs(cu) - 0.45, abs(z - tall * 0.25) - 0.85))) * step(0.25, hash21(vec2(floor(u / 2.1), bd.c.w))) * power;
        }
        if f > 0.76 {
            let ring = band(fract(f * 9.0) - 0.5, 0.20, px / tall * 9.0);
            m.alb = mix(vec3(0.44, 0.19, 0.16), vec3(0.72, 0.66, 0.70), ring * step(0.86, f));
            if n.z > 0.6 { m.emi += vec3(1.0, 0.35, 0.06) * 1.6 * power; }
        }
    } else if kind == 10 { // hangar: a ribbed roof, an open mouth, lights to fly out by
        stone = vec3(0.20, 0.22, 0.36);
        let mouth = q.y < -r * 0.66;
        let rib = 1.0 - smoothstep(0.08, 0.14, abs(fract(q.y / (r * 0.29)) - 0.5));
        m.alb = mix(vec3(0.24, 0.30, 0.46), vec3(0.62, 0.40, 0.24), rib);
        m.gloss = 0.55;
        // Wings on the roof, to be seen from far away.
        if f > 0.40 && !mouth {
            let w = vec2(abs(q.x), q.y - r * 0.10);
            let wing = max(abs(w.y + w.x * 0.45) - r * 0.13 * (1.0 - w.x / (r * 0.62)) - 0.2, w.x - r * 0.60);
            let body = max(w.x - r * 0.06, abs(w.y) - r * 0.34);
            let g = 1.0 - smoothstep(-px, px, min(wing, body));
            m.alb = mix(m.alb, vec3(0.85, 0.12, 0.28), g);
            m.emi += ROSE * 0.9 * g * power;
        }
        if mouth && f < 0.95 {
            let w = q.x / (r * 0.80);
            let arch = z - tall * 0.78 * sqrt(max(1.0 - w * w, 0.0));
            let g = (1.0 - smoothstep(-px, px, max(arch, abs(q.x) - r * 0.74))) * wall;
            let deep = 0.35 + 0.65 * smoothstep(0.55, 0.0, f);
            m.alb = mix(vec3(0.55, 0.36, 0.22), vec3(0.03, 0.03, 0.06), g);
            m.emi += ROSE * (0.55 + 1.5 * band(fract(z / 2.4 - T * 0.8) - 0.5, 0.10, 0.06)) * g * deep * power;
            m.emi += GOLD * 2.2 * band(arch + 0.1, 0.30, px) * wall * power;
        }
        // The floor in front.
        if n.z > 0.6 && f < 0.10 {
            m.alb = vec3(0.09, 0.08, 0.14);
            let run = fract(-q.y / 5.0 - T * 0.9);
            m.emi += ROSE * 2.4 * band(abs(q.x) - r * 0.60, 0.35, px) * step(0.55, run) * power;
        }
        if q.x > r * 0.62 && f > 0.70 { m.alb = vec3(0.50, 0.34, 0.26); m.emi += GOLD * 2.4 * band(f - 0.88, 0.030, px / tall) * power; }
    } else if kind == 11 { // shipyard: grey quays, a red boat on the slip, yellow cranes
        stone = vec3(0.30, 0.31, 0.40);
        m.alb = mix(stone, vec3(0.46, 0.45, 0.52), smoothstep(0.1, 0.3, f));
        let slip = abs(q.x) < r * 0.50;
        if slip {
            m.alb = vec3(0.16, 0.13, 0.20);
            let boat = f > 0.12 && abs(q.x) < r * 0.40 && q.y < r * 0.74;
            if boat {
                m.alb = mix(vec3(0.52, 0.08, 0.09), vec3(0.62, 0.42, 0.24), smoothstep(0.55, 0.80, n.z) * step(0.24, f));
                m.emi += GOLD * 1.0 * band(f - 0.225, 0.012, px / tall) * wall * power;
                if f > 0.42 { m.alb = vec3(0.68, 0.55, 0.42); m.emi += GOLD * 2.0 * band(f - 0.47, 0.018, px / tall) * wall * power; }
            } else {
                // Rails down to the water.
                m.emi += CYAN * 1.2 * band(abs(q.x) - r * 0.30, 0.18, px) * step(0.3, fract(q.y / 2.6 + T * 0.35)) * power;
            }
        } else if f > 0.27 {
            let stripe = step(0.5, fract((z + q.x) / 2.6));
            m.alb = mix(vec3(0.85, 0.52, 0.10), vec3(0.08, 0.07, 0.11), stripe * step(0.62, f));
            m.gloss = 0.4;
            if f > 0.90 { m.emi += vec3(1.0, 0.12, 0.10) * 2.4 * (0.5 + 0.5 * sin(T * 3.0)) * power; }
        } else if n.z > 0.6 {
            m.emi += GOLD * 1.6 * band(abs(q.x) - r * 0.58, 0.16, px) * step(0.55, fract(q.y / 3.0)) * power;
        }
    } else if kind == 12 { // mine works: a black ball with hot cracks among small ones
        stone = vec3(0.19, 0.16, 0.30);
        m.alb = stone;
        let small = d > r * 0.58 && f > 0.19;
        if (d < r * 0.52 && f > 0.33) || small {
            m.alb = vec3(0.055, 0.050, 0.085);
            m.gloss = 0.8;
            let v = abs(vnoise(q * 0.55 + z * 0.22 + 3.0) - 0.5);
            let beat = 0.65 + 0.35 * sin(T * 3.2 + d);
            m.emi += vec3(1.0, 0.16, 0.30) * 2.6 * (1.0 - smoothstep(0.02, 0.055 + px * 0.05, v)) * beat * power;
            if !small { m.emi += vec3(1.0, 0.16, 0.30) * 1.6 * band(f - 0.60, 0.016, px / tall) * power; }
            if n.z < 0.45 && f > 0.70 && !small { m.alb = vec3(0.62, 0.50, 0.42); }
        } else if n.z > 0.6 {
            m.emi += ROSE * 0.9 * band(d - r * 0.62, 0.15, px) * power;
            m.emi += ROSE * 0.7 * band(fract(ang / (2.0 * PI) * 12.0) - 0.5, 0.05, 0.02) * step(r * 0.62, d) * step(d, r * 0.92) * power;
        } else if wall > 0.4 {
            m.emi += ROSE * 1.4 * band(z - tall * 0.075, 0.13, px) * power;
        }
    } else if kind == 13 { // tower yard: pale new stone, wood and a grey crane
        stone = vec3(0.46, 0.38, 0.52);
        m.alb = stone;
        if d < r * 0.36 && f > 0.17 {
            m.alb = mix(vec3(0.36, 0.28, 0.58), vec3(0.62, 0.50, 0.78), f);
            m.emi += CYAN * 1.6 * band(f - 0.30, 0.012, px / tall) * wall * power;
            m.emi += CYAN * 1.6 * band(f - 0.44, 0.012, px / tall) * wall * power;
            if n.z > 0.6 && d < r * 0.24 { m.alb = vec3(0.03); m.emi += CYAN * (1.2 + 0.6 * sin(T * 2.0)) * power; }
        } else if f > 0.36 && d < r * 0.66 {
            m.alb = mix(vec3(0.42, 0.24, 0.12), vec3(0.24, 0.13, 0.08), step(0.5, fract(z / 1.7)));
        } else if f > 0.36 {
            m.alb = mix(vec3(0.80, 0.48, 0.12), vec3(0.10, 0.09, 0.12), step(0.5, fract(z / 2.2)));
            if f > 0.93 { m.emi += vec3(1.0, 0.12, 0.10) * 2.2 * (0.5 + 0.5 * sin(T * 3.0)) * power; }
        } else if n.z > 0.6 && f < 0.07 {
            m.alb = vec3(0.30, 0.22, 0.30);
            // The plan of the tower, drawn on the ground.
            m.emi += CYAN * 0.9 * max(band(d - r * 0.52, 0.12, px), band(d - r * 0.70, 0.10, px) * step(0.5, fract(ang * 6.0))) * power;
        }
    } else if kind == 14 { // small tower
        stone = mix(vec3(0.34, 0.24, 0.56), vec3(0.66, 0.52, 0.82), f);
        m.alb = stone;
        m.emi += CYAN * 1.7 * band(f - 0.13, 0.014, px / tall) * wall * power;
        m.emi += CYAN * 1.7 * band(f - 0.72, 0.014, px / tall) * wall * power;
        let a = fract(ang / (2.0 * PI) * 6.0 + T * 0.02) - 0.5;
        let slit = max(abs(a) * r * 0.85 - 0.28, abs(z - tall * 0.45) - 2.4);
        m.emi += CYAN * 2.0 * (1.0 - smoothstep(-px, px, slit)) * wall * power;
        if f > 0.84 { m.alb = vec3(0.80, 0.42, 0.13); m.gloss = 0.6; }
    }
    if kind != 7 && kind != 8 && kind != 3 && kind != 10 && kind != 11 && kind != 12 { m.alb *= mix(1.0, tone * (1.0 - 0.42 * joint), fade * mix(0.35, 1.0, wall)); }

    // The lights of the night: every trim changes its colour, and strips run along the edges.
    let neon = bd.d.x;
    if neon > 0.0 {
        let hue = bd.d.y + T * 0.03;
        let own = max(max(m.emi.r, m.emi.g), m.emi.b);
        if kind == 7 {
            // Around the pad runs a ring of its own.
            let run = fract(ang / (2.0 * PI) * 2.0 - T * 0.35);
            m.emi += led(hue + ang / (2.0 * PI) * 2.0) * band(d - r * 0.76, r * 0.022, px) * step(0.25, fract(ang / (2.0 * PI) * 48.0)) * (0.5 + 2.2 * run * run) * step(0.6, n.z) * neon;
        } else {
            m.emi = mix(m.emi, led(hue + f * 0.35 + hash21(vec2(floor(u / 2.2), floor(z / 3.0))) * 0.10) * own * 1.15, 0.80 * neon);
            let chase = 0.55 + 0.75 * smoothstep(0.55, 1.0, fract((u + z) * 0.045 - T * 0.45 + bd.c.w));
            m.emi += led(hue + 0.18 + f * 0.30) * smoothstep(0.42, 0.75, edge) * smoothstep(0.30, 0.50, n.z) * chase * 1.8 * neon * (1.0 - smoothstep(0.5, 1.6, px));
            // Boards of small lamps on the walls that look your way, with a wave running through.
            let q2 = vec2(u, z) / 0.62;
            let dot_at = length(fract(q2) - 0.5);
            let id2 = floor(q2);
            let wave = sin(id2.x * 0.42 + T * 2.1 + bd.c.w) * 0.5 + sin(id2.x * 0.17 - T * 1.3) * 0.5;
            let board = smoothstep(0.55, 0.62, wall) * step(n.y, -0.35) * band(f - 0.20, 0.075, 0.002) * step(z, 8.0 + tall * 0.1);
            let up = step((f - 0.125) / 0.15, 0.30 + 0.65 * abs(wave));
            m.emi += led(hue + 0.45 + id2.y * 0.03 + id2.x * 0.012) * mix(1.0 - smoothstep(0.24, 0.40, dot_at), 0.35, smoothstep(0.25, 0.7, px)) * board * up * 1.5 * neon;
            // The walls themselves are dark, so that the strips stand out.
            m.alb *= 1.0 - 0.68 * neon;
        }
    }

    // What it has taken so far.
    let harm = bd.d.z;
    if harm > 0.0 {
        let up = n.z > 0.62;
        let metal = smoothstep(0.30, 0.45, m.gloss) * select(1.0, 0.0, kind == 3);
        let s = struck(Struck(m.alb, m.emi, m.gloss), select(vec2(u, z), q, up), select(vec2(u / 2.2, z / 3.0), q / 2.6, up), edge, px, harm, metal, 1.0 - 0.68 * neon, bd.c.w);
        m.alb = s.alb;
        m.emi = s.emi;
        m.gloss = s.gloss;
    }

    // What is left after the fall: scorched stone with embers.
    if ruin > 0.0 {
        let c = vnoise(q * 1.4) * 0.6 + vnoise(q * 4.1) * 0.4;
        m.alb = mix(m.alb, vec3(0.060, 0.050, 0.075) * (0.6 + c) + stone * 0.16 * (0.4 + c), ruin);
        m.emi = m.emi * (1.0 - ruin) + vec3(1.0, 0.24, 0.04) * bd.c.z * smoothstep(0.56, 0.80, c) * (1.6 + sin(T * 5.0 + c * 30.0) * 0.6);
        m.gloss = mix(m.gloss, 0.0, ruin);
        if kind == 7 && n.z > 0.6 && d < r {
            // A pad that had its landing: cracked, dark, and crossed out as a closed runway is.
            let crack = abs(vnoise(q * 0.55 + bd.c.w) - 0.5);
            m.alb = mix(m.alb, vec3(0.105, 0.095, 0.115) * (0.65 + 0.6 * c), 0.85 * ruin);
            m.alb = mix(m.alb, vec3(0.012), (1.0 - smoothstep(0.010, 0.030 + px * 0.12, crack)) * 0.8 * ruin);
            let arm = band(abs(q.x) - abs(q.y), r * 0.115, px) * step(d, r * 0.80) * smoothstep(0.30, 0.42, c + crack);
            m.alb = mix(m.alb, vec3(0.62, 0.58, 0.55), arm * ruin);
        }
    }
    m.emi += vec3(1.0, 0.75, 0.6) * bd.c.x * 0.38 * (1.0 - 0.7 * scene.sun.w);
    m.alb = mix(m.alb, vec3(1.0, 0.8, 0.7), bd.c.x * (0.42 - 0.24 * scene.sun.w));
    return m;
}



// How wide the spot is that a pixel covers on ground that is seen at a slant.
fn spot(px: f32, facing: f32) -> f32 { return px / sqrt(max(facing, 0.06)); }

fn shade(P: vec3<f32>, v: vec3<f32>, across: f32, full: bool) -> vec3<f32> {
    let uv4 = map_uv(P.xy, 4.0, 2048.0);
    let lie = textureSampleLevel(normal_map, smp, uv4, 2.0).xy * 2.0 - 1.0;
    let px = spot(across, dot(vec3(lie, sqrt(max(1.0 - dot(lie, lie), 0.0025))), v));
    let nt = textureSampleLevel(normal_map, smp, uv4, copy_for(px, 4.0));
    var n = vec3(nt.xy * 2.0 - 1.0, 0.0);
    n.z = sqrt(max(1.0 - dot(n.xy, n.xy), 0.0025));
    n = normalize(n);
    let ao = nt.z;
    let ct = textureSampleLevel(colour_map, smp, map_uv(P.xy, 2.0, 1024.0), copy_for(px, 2.0));
    var m = Mat(ct.rgb, ct.rgb * ct.a * 3.2, 0.0, 1.0);
    let cell = vec2<i32>(floor(vec2(P.x + HALF_W + 0.5, P.y + 0.5)));
    let id = textureLoad(id_map, vec2(clamp(cell.x, 0, 511), cell.y & 511), 0).r;
    // What shines in nature sleeps at night.
    m.emi *= 1.0 - scene.sun.w;
    if id > 0u { m = building(id - 1u, P, n, px, (nt.w - 0.5) * 2.0, m); }

    if full {
        // Fine grain, laid flat on the ground and upright on walls.
        var guv = P.xy * 0.085;
        if n.z < 0.55 { guv = vec2(dot(P.xy, normalize(vec2(-n.y, n.x) + 1e-4)), P.z) * 0.085; }
        let g = textureSampleLevel(grain, smp, guv, copy_for(px, 0.085 * 256.0));
        m.alb *= 1.0 + (g.r - 0.5) * 0.75 * m.bump;
        n = normalize(n + vec3((g.zw - 0.5) * 0.55 * m.bump, 0.0));
        // Worn edges are light, creases are dark.
        let edge = (nt.w - 0.5) * 2.0;
        m.alb *= 1.0 + clamp(edge * 0.9, -0.35, 0.65);
    }

    let sun = scene.sun.xyz;
    var lit = sun_reach(P, px);
    if full { lit *= caster_shadow(P); }
    let ndl = max(dot(n, sun), 0.0);
    var c = m.alb * scene.sun_col.rgb * ndl * lit;
    let hemi = mix(scene.gnd_col.rgb, scene.sky_col.rgb, n.z * 0.5 + 0.5);
    c += m.alb * hemi * ao * (0.55 + 0.45 * ao);
    if full {
        let rim = pow(1.0 - max(dot(n, v), 0.0), 4.0);
        c += scene.sky_col.rgb * rim * 0.30 * ao;
        let hv = normalize(sun + v);
        let e = mix(8.0, 90.0, m.gloss);
        c += scene.sun_col.rgb * pow(max(dot(n, hv), 0.0), e) * m.gloss * lit * 0.9;
        let near = lamps(P, n, v, mix(14.0, 70.0, m.gloss));
        c += m.alb * near.soft + near.shine * (0.05 + 0.10 * scene.sun.w + 0.5 * m.gloss);
        c += (m.alb * 1.1 + 0.012) * beams(P, n);
    }
    return c + m.emi * scene.low_col.w;
}

// The lamps in the noses of your planes. What stands in their way throws a shadow.
fn beams(P: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = vec3(0.0);
    for (var i = 0u; i < scene.counts.x; i++) {
        let l = scene.beams[i];
        var to = vec3(0.0, 0.0, 1.0);
        let c = lamp_at(l, P, &to) * (0.12 + 0.88 * max(dot(n, to), 0.0));
        if max(max(c.r, c.g), c.b) < 0.004 { continue; }
        let far = distance(l.pos.xyz, P);
        let hit = march(P + n * 0.35 + to * 0.4, to, 0.0, far - 9.0, 2, 56);
        if !hit.hit { sum += c; }
    }
    return sum;
}

fn water(P: vec3<f32>, rd: vec3<f32>, across: f32) -> vec3<f32> {
    let T = scene.view.w;
    let px = spot(across, -rd.z);
    let bed = textureSampleLevel(normal_map, smp, map_uv(P.xy, 4.0, 2048.0), copy_for(px, 4.0));
    let cell = vec2<i32>(floor(vec2((P.x + HALF_W) * CELLS, P.y * CELLS)));
    let f = fract(vec2((P.x + HALF_W) * CELLS, P.y * CELLS));
    let h = mix(mix(cell_h(cell), cell_h(cell + vec2(1, 0)), f.x), mix(cell_h(cell + vec2(0, 1)), cell_h(cell + vec2(1, 1)), f.x), f.y);
    let deep = max(WATER - h, 0.0);
    // Two moving layers of ripples.
    let lod = copy_for(px, 0.05 * 256.0);
    let w1 = textureSampleLevel(grain, smp, P.xy * 0.046 + vec2(T * 0.010, -T * 0.021), lod);
    let w2 = textureSampleLevel(grain, smp, P.yx * 0.019 + vec2(-T * 0.012, T * 0.007), lod);
    var n = vec3((w1.zw - 0.5) * 0.62 + (w2.zw - 0.5) * 0.52, 1.0);
    n = normalize(n);
    let v = -rd;
    let fres = 0.04 + 0.70 * pow(1.0 - max(dot(n, v), 0.0), 4.0);
    var refl_dir = reflect(rd, n);
    refl_dir.z = abs(refl_dir.z);
    var refl = sky(refl_dir);
    if scene.misc.z > 0.5 {
        let hit = march(P + vec3(0.0, 0.0, 0.05), refl_dir, 0.3, 120.0, 2, i32(scene.misc.z));
        // A ray that ran out of steps has found nothing.
        if hit.hit && hit.t < 119.0 && hit.n < i32(scene.misc.z) {
            let Q = P + refl_dir * hit.t;
            // Small waves blur what lies further away, and nothing in the water outshines the sky.
            let seen = shade(Q, -refl_dir, px * 3.0 + hit.t * 0.09, false);
            refl = mix(refl, min(seen, vec3(1.3)), scene.gnd_col.w * (1.0 - smoothstep(60.0, 120.0, hit.t)));
        }
    }
    let lit = sun_reach(vec3(P.xy, WATER), px) * caster_shadow(P);
    let shallow = vec3(0.050, 0.400, 0.400);
    let dark = vec3(0.004, 0.055, 0.170);
    let ct = textureSampleLevel(colour_map, smp, map_uv(P.xy + n.xy * 1.5, 2.0, 1024.0), copy_for(px, 2.0));
    var body = mix(shallow, dark, 1.0 - exp(-deep * 0.75));
    body = mix(ct.rgb * 0.75, body, 1.0 - exp(-deep * 1.5));
    let light = scene.sky_col.rgb * bed.z * 1.1 + scene.sun_col.rgb * lit * 0.42;
    var c = body * light;
    c = mix(c, refl, clamp(fres + 0.06, 0.0, 1.0));
    // Wave tops catch the light.
    let web = 1.0 - abs(textureSampleLevel(grain, smp, P.xy * 0.021 + n.xy * 0.05 + vec2(T * 0.006, T * 0.004), lod).r * 2.0 - 1.0);
    let web2 = 1.0 - abs(textureSampleLevel(grain, smp, P.yx * 0.034 - n.xy * 0.05 + vec2(-T * 0.007, T * 0.005), lod).r * 2.0 - 1.0);
    let near = 1.0 - smoothstep(0.10, 0.42, across);
    c += (body * 1.2 + vec3(0.02, 0.07, 0.09)) * pow(web * web2, 9.0) * light * 2.6 * near;
    c *= 0.86 + 0.30 * w2.r;
    // Sun sparkle.
    let hv = normalize(scene.sun.xyz + v);
    c += scene.sun_col.rgb * pow(max(dot(n, hv), 0.0), 220.0) * lit * 2.2;
    let near_by = lamps(P, n, v, 90.0);
    c += body * near_by.soft * 1.2 + near_by.soft * 0.05 + near_by.shine * (0.15 + 0.75 * scene.sun.w);
    c += (body * 0.8 + 0.01) * beams(P, n);
    // Foam that laps at the shore.
    let wave = sin(deep * 5.5 - T * 1.7 + w2.r * 7.0) * 0.5 + 0.5;
    let foam = (1.0 - smoothstep(0.0, 0.95, deep)) * smoothstep(0.52, 0.80, wave * 0.55 + w1.r * 0.62) + (1.0 - smoothstep(0.02, 0.16, deep)) * 0.7;
    c += vec3(0.85, 0.80, 0.95) * clamp(foam, 0.0, 1.0) * (light * 0.55);
    return c;
}

// Colour, and how near it is in the fourth number.
@fragment
fn fragment(in: VOut) -> @location(0) vec4<f32> {
    let k = scene.cam.w;
    let right = cross(scene.fwd.xyz, scene.up.xyz);
    // Not normalised: one step of t is one unit of view depth.
    // Each frame looks through a slightly different spot of the pixel; steady.wgsl blends them.
    let at = in.ndc + vec2(scene.fwd.w, -scene.up.w) * 2.0 / scene.view.xy;
    let rd = scene.fwd.xyz + right * at.x * k + scene.up.xyz * at.y * k * scene.view.z;
    let len = length(rd);
    let ro = vec3(scene.cam.x, scene.cam.y, scene.cam.z);
    let t0 = textureLoad(far_map, vec2<i32>(in.pos.xy / SQUARE), 0).r;
    let hit = march(ro, rd, t0, 640.0, 1, i32(scene.counts.w));
    let dir = rd / len;
    let P = ro + rd * hit.t;
    let dist = hit.t * len;
    if !hit.hit {
        return vec4(add_air(sky(dir), ro + rd * 640.0, dir, 640.0 * len), 0.0);
    }
    // A pixel of the finished land: this one may be bigger.
    let px = hit.t * k * 2.0 / scene.view.x * scene.sun_col.w;
    var c: vec3<f32>;
    if P.z <= WATER + 0.004 { c = water(P, dir, px); } else { c = shade(P, -dir, px, true); }
    c = add_air(c, P, dir, dist);
    //DEBUG c = vec3(f32(hit.n) / 64.0);
    return vec4(c, depth_of(hit.t));
}
