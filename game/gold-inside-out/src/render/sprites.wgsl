@group(2) @binding(0) var<uniform> scene: Scene;
@group(2) @binding(1) var shade_a: texture_2d<f32>;
@group(2) @binding(8) var shade_b: texture_2d<f32>;
@group(2) @binding(2) var grain: texture_2d<f32>;
@group(2) @binding(3) var smp: sampler;
@group(2) @binding(4) var sheet: texture_2d_array<f32>;
@group(2) @binding(5) var surface: texture_2d_array<f32>;
@group(2) @binding(6) var sheet_smp: sampler;
struct Inst {
    pos: vec4<f32>, // xyz, size
    rot: vec4<f32>, // turn as a quaternion, or the length vector of a streak
    col: vec4<f32>, // tint, opacity
    par: vec4<f32>, // kind, variant, two values that depend on the kind
};
@group(2) @binding(7) var<storage, read> insts: array<Inst>;
// Larger pictures of what is close (closeups.rs): colours, which way it all faces, glow and depth. The list
// says for each picture where it is: 0 for nowhere, or one more than its layer, from bit 9 on one more than its
// quarter of the layer, and from bit 16 on how much of it shows already. Then the depths of its back and front.
@group(2) @binding(9) var big: texture_2d_array<f32>;
@group(2) @binding(10) var big_faces: texture_2d_array<f32>;
@group(2) @binding(14) var big_glow: texture_2d_array<f32>;
@group(2) @binding(13) var big_depth: texture_2d_array<f32>;
@group(2) @binding(11) var<storage, read> closeups: array<vec2<u32>>;
@group(2) @binding(12) var marks: texture_2d_array<f32>;
//LIGHT
//MARKS

const K_PICTURE = 0u;
const K_GLOW = 1u;
const K_SMOKE = 2u;
const K_STREAK = 3u;
const K_RING = 4u;
const K_BOLT = 5u;
const K_MARK = 6u;
const K_SHOT = 7u;
const K_SWEEP = 8u;
// The smallest an enemy shot gets on the screen, as a share of half its width.
const SHOT_LEAST = 0.0062;
// Room for the glow around its dark edge.
const SHOT_ROOM = 1.75;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) id: u32,
    // Three nearest pictures: grid position and weight.
    @location(3) @interpolate(flat) g0: vec3<f32>,
    @location(4) @interpolate(flat) g1: vec3<f32>,
    @location(5) @interpolate(flat) g2: vec3<f32>,
    // The same among the larger pictures.
    @location(6) @interpolate(flat) h0: vec3<f32>,
    @location(7) @interpolate(flat) h1: vec3<f32>,
    @location(8) @interpolate(flat) h2: vec3<f32>,
};
// The triangle of the grid that holds a place: its corners, and how much each of them counts. The closest
// one is favoured, so edges stay crisp.
fn corners(g: vec2<f32>, last: vec2<f32>) -> array<vec3<f32>, 3> {
    let b = min(floor(g), last - 1.0);
    let t = g - b;
    var w = vec3(t.x + t.y - 1.0, 1.0 - t.y, 1.0 - t.x);
    var a = b + 1.0;
    if t.x + t.y < 1.0 {
        w = vec3(1.0 - t.x - t.y, t.x, t.y);
        a = b;
    }
    w *= w;
    w /= w.x + w.y + w.z;
    return array<vec3<f32>, 3>(vec3(a, w.x), vec3(b + vec2(1.0, 0.0), w.y), vec3(b + vec2(0.0, 1.0), w.z));
}

fn clip_of(p: vec3<f32>) -> vec4<f32> {
    let q = p - scene.cam.xyz;
    let right = cross(scene.fwd.xyz, scene.up.xyz);
    let z = dot(q, scene.fwd.xyz);
    // The hardware divides by w, so the picture stays right in perspective.
    return vec4(dot(q, right) / scene.cam.w, dot(q, scene.up.xyz) / (scene.cam.w * scene.view.z), 0.5 * z, z);
}

@vertex
fn vertex(@location(0) p: vec3<f32>) -> VOut {
    var o: VOut;
    let id = u32(p.z + 0.5);
    o.id = id;
    o.uv = p.xy;
    if id >= arrayLength(&insts) {
        o.pos = vec4(9.0, 9.0, 0.5, 1.0);
        return o;
    }
    let it = insts[id];
    let kind = u32(it.par.x + 0.5);
    let C = it.pos.xyz;
    let R = it.pos.w;
    let to_eye = normalize(scene.cam.xyz - C);
    var w: vec3<f32>;
    if kind == K_SHOT && it.par.y < 5.5 {
        // Tail and head as they appear on the screen, so a shot that comes straight at you is round.
        let right = cross(scene.fwd.xyz, scene.up.xyz);
        let a = C - scene.cam.xyz;
        let b = a + it.rot.xyz;
        let za = max(dot(a, scene.fwd.xyz), 1.0);
        let zb = max(dot(b, scene.fwd.xyz), 1.0);
        let A = vec2(dot(a, right), dot(a, scene.up.xyz)) / za * zb;
        let B = vec2(dot(b, right), dot(b, scene.up.xyz));
        let size = max(R, zb * scene.cam.w * SHOT_LEAST);
        // Longer shots stretch along with the least size.
        let far = (B - A) * size / R;
        let len = length(far);
        let along = select(vec2(0.0, 1.0), far / max(len, 1e-4), len > size * 0.02);
        let side = vec2(along.y, -along.x);
        let y = mix(-SHOT_ROOM, len / size + SHOT_ROOM, p.y * 0.5 + 0.5);
        let at = B + along * (y * size - len) + side * p.x * SHOT_ROOM * size;
        w = scene.cam.xyz + scene.fwd.xyz * zb + right * at.x + scene.up.xyz * at.y;
        o.uv = vec2(p.x * SHOT_ROOM, y);
        o.g0 = vec3(len / size, size, zb);
        o.g1 = vec3(side, 0.0);
        o.g2 = vec3(along, 0.0);
    } else if kind == K_STREAK || kind == K_BOLT || kind == K_SHOT {
        let len = length(it.rot.xyz);
        let along = it.rot.xyz / max(len, 1e-4);
        let side = normalize(cross(along, to_eye) + vec3(1e-5, 0.0, 0.0));
        let y = p.y * 0.5 + 0.5;
        w = C + it.rot.xyz * y + along * p.y * R + side * p.x * R;
        o.uv = vec2(p.x, mix(-R, len + R, y));
    } else if kind == K_RING || kind == K_SWEEP || (kind == K_MARK && it.par.z > 0.5) {
        w = C + qrot(it.rot, vec3(p.xy * R, 0.0));
    } else if kind == K_PICTURE {
        let r = normalize(cross(scene.fwd.xyz, to_eye) * 0.0 + cross(vec3(0.0, 0.0, 1.0), to_eye));
        let u = cross(to_eye, r);
        w = C + (r * p.x + u * p.y) * R * 1.09;
        let model = u32(it.par.y + 0.5) & 63u;
        let seen = qrot(qinv(it.rot), to_eye);
        let place = place_of(model, seen * mirror_of(model, seen));
        let last = vec2<f32>(GRID[model]) - 1.0;
        let g = corners(place * last, last);
        o.g0 = g[0];
        o.g1 = g[1];
        o.g2 = g[2];
        let last_h = vec2<f32>(CLOSE[model].xy) - 1.0;
        let h = corners(place * last_h, last_h);
        o.h0 = h[0];
        o.h1 = h[1];
        o.h2 = h[2];
    } else {
        // Faces the camera, turned by an angle.
        let right = cross(scene.fwd.xyz, scene.up.xyz);
        let c = cos(it.rot.x);
        let s = sin(it.rot.x);
        let q = vec2(p.x * c - p.y * s, p.x * s + p.y * c);
        w = C + (right * q.x + scene.up.xyz * q.y) * R;
    }
    o.world = w;
    o.pos = clip_of(w);
    return o;
}

struct FOut { @location(0) col: vec4<f32>, @builtin(frag_depth) depth: f32 };

fn view_depth(p: vec3<f32>) -> f32 { return dot(p - scene.cam.xyz, scene.fwd.xyz); }

// Stencilled digits: which of the seven bars each one has, from the lowest bit: top, upper right,
// lower right, bottom, lower left, upper left, middle.
const BARS = array<u32, 10>(63u, 6u, 91u, 79u, 102u, 109u, 125u, 7u, 127u, 111u);
fn bar(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let q = p - a;
    let d = b - a;
    return length(q - d * clamp(dot(q, d) / dot(d, d), 0.0, 1.0));
}
/// Distance to the strokes of a digit in a box from (-1, -2) to (1, 2).
fn digit(p: vec2<f32>, n: u32) -> f32 {
    let m = BARS[n];
    var d = 9.0;
    // Short bars, with the gaps of a stencil between them.
    if (m & 1u) != 0u { d = min(d, bar(p, vec2(-0.6, 1.75), vec2(0.6, 1.75))); }
    if (m & 2u) != 0u { d = min(d, bar(p, vec2(0.8, 1.45), vec2(0.8, 0.3))); }
    if (m & 4u) != 0u { d = min(d, bar(p, vec2(0.8, -0.3), vec2(0.8, -1.45))); }
    if (m & 8u) != 0u { d = min(d, bar(p, vec2(-0.6, -1.75), vec2(0.6, -1.75))); }
    if (m & 16u) != 0u { d = min(d, bar(p, vec2(-0.8, -0.3), vec2(-0.8, -1.45))); }
    if (m & 32u) != 0u { d = min(d, bar(p, vec2(-0.8, 1.45), vec2(-0.8, 0.3))); }
    if (m & 64u) != 0u { d = min(d, bar(p, vec2(-0.55, 0.0), vec2(0.55, 0.0))); }
    return d;
}
/// Where the number of each kind goes: the middle across and along, half the height of a digit, and
/// 1 when it is painted on the front instead of the top. In parts of the picture's radius.
fn plate_of(model: u32) -> vec4<f32> {
    switch model {
        case PIC_RIVAL_TEMPEST: { return vec4(0.0, 0.02, 0.17, 0.0); }
        case PIC_RIVAL_CINDER: { return vec4(0.0, -0.02, 0.17, 0.0); }
        case PIC_RIVAL_LONGBOW: { return vec4(0.0, -0.36, 0.13, 0.0); }
        case PIC_RIVAL_SCYTHE: { return vec4(0.0, 0.16, 0.14, 0.0); }
        case PIC_RIVAL_BROADSIDE: { return vec4(0.0, -0.10, 0.17, 0.0); }
        case PIC_RIVAL_FALCON: { return vec4(0.0, -0.20, 0.17, 0.0); }
        case PIC_WRAITH: { return vec4(0.0, -0.12, 0.27, 0.0); }
        case PIC_SCARAB: { return vec4(0.0, -0.18, 0.24, 0.0); }
        case PIC_CRAWLER: { return vec4(0.0, 0.10, 0.12, 1.0); }
        case PIC_GUNBOAT: { return vec4(0.0, 0.36, 0.13, 0.0); }
        case PIC_MINE: { return vec4(0.0, 0.04, 0.24, 1.0); }
        case PIC_CRYSTAL: { return vec4(0.0, 0.0, 0.20, 1.0); }
        case PIC_PRISM: { return vec4(0.0, -0.22, 0.14, 1.0); }
        case PIC_GOLEM: { return vec4(0.0, 0.10, 0.20, 1.0); }
        case PIC_MANTA: { return vec4(0.0, -0.05, 0.20, 0.0); }
        default: { return vec4(0.0); }
    }
}
/// The enemy's own paint on a copy of one of your planes: black and blood red, with bone edges and red lamps.
fn war_paint(col: vec3<f32>, glow: f32) -> vec3<f32> {
    let lum = dot(col, vec3(0.30, 0.55, 0.15));
    var c = mix(vec3(0.030, 0.018, 0.040), vec3(0.50, 0.030, 0.075), smoothstep(0.03, 0.34, lum));
    c = mix(c, vec3(0.80, 0.62, 0.50), smoothstep(0.42, 0.80, lum));
    return mix(c, vec3(1.0, 0.10, 0.22), smoothstep(0.12, 0.45, glow));
}
/// The plain paint of a factory: one coat of pale grey, and a number. Lamps keep their colour.
fn plain(col: vec3<f32>, glow: f32, at: vec3<f32>, n: vec3<f32>, px: f32, model: u32, number: u32) -> vec3<f32> {
    let lum = dot(col, vec3(0.30, 0.55, 0.15));
    let k = smoothstep(0.015, 0.40, lum);
    var c = mix(vec3(0.085, 0.095, 0.110), vec3(0.50, 0.53, 0.55), k);
    // A crystal and a mine are all lamp: they turn pale.
    let lamp = smoothstep(0.15, 0.5, glow);
    if model == PIC_MINE || model == PIC_CRYSTAL {
        c = mix(c, mix(vec3(lum), col, 0.22) * 1.15, lamp);
    } else {
        c = mix(c, col, lamp);
    }
    let w = plate_of(model);
    if w.z <= 0.0 { return c; }
    // Upright for whoever looks at it from the front, because it comes at you.
    let front = w.w > 0.5;
    let facing = select(n.z, n.y, front);
    let q = select(vec2(-at.x + w.x, -at.y + w.y), vec2(-at.x + w.x, at.z - w.y), front) / (w.z * 0.5);
    let digits = select(select(1u, 2u, number > 9u), 3u, number > 99u);
    let wide = f32(digits) * 1.35;
    if facing < 0.25 || abs(q.y) > 2.7 || abs(q.x) > wide + 0.6 { return c; }
    let soft = max(px / (w.z * 0.5), 0.04);
    // A dark field under pale digits.
    let edge = max(abs(q.x) - wide - 0.1, abs(q.y) - 2.3);
    c = mix(c, vec3(0.045, 0.05, 0.06), 1.0 - smoothstep(-soft, soft, edge));
    let i = clamp(floor((q.x + wide) / 2.7), 0.0, f32(digits) - 1.0);
    let x = q.x + wide - (i + 0.5) * 2.7;
    var v = number;
    for (var j = u32(i); j + 1u < digits; j++) { v /= 10u; }
    let d = digit(vec2(x, q.y), v % 10u);
    return mix(c, vec3(0.92, 0.94, 0.95), 1.0 - smoothstep(0.34 - soft, 0.34 + soft, d));
}

/// Gold all through: no colour of the old paint is left, but its light and dark are, so every kind is
/// still itself. Lamps keep their colour.
fn gilded(col: vec3<f32>, glow: f32) -> vec3<f32> {
    let lum = dot(col, vec3(0.30, 0.55, 0.15));
    var c = mix(vec3(0.16, 0.045, 0.002), vec3(0.66, 0.285, 0.012), smoothstep(0.015, 0.30, lum));
    c = mix(c, vec3(0.90, 0.50, 0.055), smoothstep(0.35, 0.95, lum));
    return mix(c, col, smoothstep(0.15, 0.5, glow));
}
fn dice(c: vec2<i32>, s: u32) -> vec4<f32> {
    var h = (u32(c.x) * 0x8da6b343u) ^ (u32(c.y) * 0xd8163841u) ^ ((s + 1u) * 0xcb1ab31fu);
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return vec4<f32>(vec4<u32>(h, h >> 8u, h >> 16u, h >> 24u) & vec4<u32>(255u, 255u, 255u, 255u)) / 255.0;
}
struct Worn { col: vec3<f32>, hot: vec3<f32>, glow: f32 };
/// What fights leave on a body: `harm` is the share of the hull that is gone. First bullet holes and
/// scratches, then soot and torn panels with bare metal under them, in the end edges that glow. The
/// marks sit on the body (`q` is a place on it, `n` which way it faces), and each plane has its own.
/// `thick` armour gets bigger holes and more soot, and glows less.
fn worn(paint: vec3<f32>, glow: f32, q: vec3<f32>, n: vec3<f32>, px: f32, harm: f32, own: u32, gold: bool, thick: bool) -> Worn {
    var o: Worn;
    o.hot = vec3(0.0);
    var c = paint;
    let side = abs(n.x) > 0.8;
    let front = abs(n.y) > 0.75;
    let p = select(select(q.xy, vec2(q.z + 3.7 * sign(n.x), q.y), side), vec2(q.x, q.z + 5.3 * sign(n.y)), front);
    let shift = vec2(f32(own) * 0.173, f32(own) * 0.311);
    let bare = select(vec3(0.38, 0.41, 0.47), vec3(0.95, 0.55, 0.09), gold);
    let deep = select(vec3(0.022, 0.022, 0.028), vec3(0.16, 0.055, 0.005), gold);
    let soft = max(px * 0.75, 0.006);
    let rough = textureSampleLevel(grain, smp, p * 1.9 + shift, 0.0);
    let bent = textureSampleLevel(grain, smp, p * 0.24 + shift.yx, 0.0).g;
    // Scratches down to the metal. Too thin to see from far away.
    let thin = textureSampleLevel(grain, smp, vec2(p.x * 2.6, p.y * 0.17) + shift, 0.0).g;
    let line = 0.90 - 0.12 * harm;
    c = mix(c, bare, smoothstep(line, line + 0.04, thin) * min(harm * 3.0, 0.70) * (1.0 - smoothstep(0.012, 0.028, px)));
    // Bullet holes, with the paint knocked off around them.
    let g = p / 0.15 + shift.yx;
    let spot = floor(g);
    let l = dice(vec2<i32>(spot) + 97, own);
    var ember = 0.0;
    if l.z < 0.14 + harm * select(0.42, 0.22, thick) && l.w < harm * 6.0 + select(0.0, 0.25, thick) {
        let r = max((0.019 + 0.019 * l.x) * select(1.0, 1.45, thick), px * 1.1);
        let d = length((g - spot - 0.29 - 0.42 * l.xy) * 0.15) + (bent - 0.5) * 0.012;
        let rim = r * select(1.75, 1.45, thick);
        c = mix(c, bare * select(1.2, 0.8, thick), 1.0 - smoothstep(rim - soft, rim + soft, d));
        c = mix(c, deep * 0.30, 1.0 - smoothstep(r - soft, r + soft, d));
    }
    // Soot over all of it, in broad tongues along the flight.
    let burnt = smoothstep(0.15, 0.88, harm);
    let cloud = textureSampleLevel(grain, smp, vec2(p.x * 0.42, p.y * 0.20) + shift.yx, 0.0).r;
    let soot = smoothstep(0.02, 0.25, burnt) * smoothstep(0.72 - 0.48 * burnt, 0.92 - 0.44 * burnt, cloud);
    c = mix(c, c * select(0.10, 0.16, gold) + vec3(0.008, 0.007, 0.008), soot * 0.90);
    // Panels torn off: the frame shows, with bright bent edges around it.
    let gone = smoothstep(0.30, 1.0, harm) * 0.46;
    let size = vec2(0.30, 0.23);
    let row = floor(p.y / size.y);
    let at = vec2(p.x / size.x + row * 0.37 + shift.x, p.y / size.y);
    let cell = floor(at);
    let luck = dice(vec2<i32>(cell), own);
    if luck.x < gone {
        let f = (0.5 - abs(at - cell - 0.5)) * size;
        let e = min(f.x, f.y) + (bent - 0.5) * 0.10 - 0.010;
        let inside = smoothstep(-soft, soft, e - 0.016);
        let edge = smoothstep(-soft, soft, e) * (1.0 - inside);
        let rib = abs(fract(p.y / 0.075) - 0.5) * 2.0;
        let post = abs(fract(p.x / 0.13 + luck.y) - 0.5) * 2.0;
        let frame = max(smoothstep(0.66, 0.82, rib), smoothstep(0.80, 0.92, post));
        c = mix(c, mix(deep, bare * mix(0.80, 0.35, soot), frame * (1.0 - smoothstep(0.02, 0.05, px))), inside);
        c = mix(c, bare * mix(1.35, 0.55, soot), edge);
        ember = 1.0 - smoothstep(0.0, 0.045 + px, abs(e - 0.010));
    }
    if thick { c *= 1.0 - 0.60 * smoothstep(0.45, 0.95, harm) * (0.6 + 0.8 * bent); }
    // In the end the torn edges glow, and the soot over them smoulders.
    let hot = smoothstep(0.62, 0.92, harm) * select(1.0, 0.24, thick);
    let beat = 0.62 + 0.38 * sin(scene.view.w * 8.0 + f32(own) + cell.x * 2.1 + cell.y * 1.3);
    let coal = smoothstep(0.55, 0.80, rough.r) * soot * 0.35;
    o.hot = (vec3(3.6, 0.80, 0.06) * ember * ember + vec3(1.3, 0.22, 0.02) * coal) * hot * beat;
    // Lamps are glass: they stay as they are, but in thick armour more and more of them fail.
    let fail = select(0.0, smoothstep(0.80 - 0.85 * harm, 0.92 - 0.80 * harm, cloud) * min(harm * 3.0, 0.82), thick);
    o.col = mix(c, paint * (1.0 - fail), smoothstep(0.35, 0.8, glow));
    o.glow = glow * (1.0 - fail);
    return o;
}

fn uv_of(fr: Frame, X: vec3<f32>) -> vec2<f32> {
    return vec2(dot(X, fr.u), -dot(X, fr.v)) / PAD * 0.5 + 0.5;
}
/// One of the larger pictures: where it lies, which of its sizes are read, and the depths of its back and front.
struct Leaf { fr: Frame, layer: i32, corner: vec2<f32>, size: f32, colour_lod: f32, lod: f32, slab: vec2<f32> };
fn leaf_uv(l: Leaf, uv: vec2<f32>) -> vec2<f32> {
    // Stay half a pixel inside the picture.
    return l.corner + clamp(uv, vec2(0.008), vec2(0.992)) * l.size;
}
fn leaf_depth(l: Leaf, uv: vec2<f32>) -> f32 { return textureSampleLevel(big_depth, sheet_smp, leaf_uv(l, uv), l.layer, l.lod).r; }
fn leaf_face(l: Leaf, uv: vec2<f32>) -> vec2<f32> { return textureSampleLevel(big_faces, sheet_smp, leaf_uv(l, uv), l.layer, l.lod).rg * 2.0 - 1.0; }
fn leaf_glow(l: Leaf, uv: vec2<f32>) -> f32 { return textureSampleLevel(big_glow, sheet_smp, leaf_uv(l, uv), l.layer, l.lod).r; }
fn leaf_colour(l: Leaf, uv: vec2<f32>) -> vec4<f32> { return textureSampleLevel(big, sheet_smp, leaf_uv(l, uv), l.layer, l.colour_lod); }

/// Where a ray meets what a larger picture shows, and the place in the picture. `state` is 1 when it was found
/// and 0 when there is nothing. When the ray went behind something, this picture cannot know what is there:
/// -1 if what lies right next to that probably goes on, which is better than a hole, and -2 if not.
struct Met { t: f32, state: f32, uv: vec2<f32> };
/// From the front on, in steps small enough for a fin or a spike. Tried out in bake/examples/leaves.
fn meet(l: Leaf, ro: vec3<f32>, rd: vec3<f32>) -> Met {
    var o = Met(0.0, 0.0, vec2(0.0));
    // Inside a ball of radius 1, where all of it is, and not in front of its front or behind its back.
    let b = dot(ro, rd);
    let q = b * b - dot(ro, ro) + 1.1;
    if q <= 0.0 { return o; }
    let rf = dot(rd, l.fr.f);
    let off = dot(ro, l.fr.f);
    let near = max(-b - sqrt(q), (l.slab.y + 0.02 - off) / rf);
    let far = min(-b + sqrt(q), (l.slab.x - 0.02 - off) / rf);
    if near >= far { return o; }
    let start = uv_of(l.fr, ro + rd * near);
    let run = uv_of(l.fr, ro + rd * far) - start;
    let n = clamp(ceil(length(run) / 0.017), 2.0, 24.0);
    let e = normalize(run + vec2(1e-6, 0.0)) * 1.2 / (f32(textureDimensions(big_depth).x) * l.size);
    var lo = 0.0;
    var d_lo = max(off + rf * near - leaf_depth(l, start), 0.001);
    for (var i = 1.0; i <= n; i += 1.0) {
        let hi = i / n;
        let d_hi = off + rf * mix(near, far, hi) - leaf_depth(l, start + run * hi);
        if d_hi < 0.0 {
            var m = vec2(hi, d_hi);
            var before = lo;
            if d_lo >= 0.0 {
                // Between these two it went in.
                var p = vec2(lo, d_lo);
                var r = m;
                for (var k = 0; k < 3; k++) {
                    m.x = mix(p.x, r.x, clamp(p.y / max(p.y - r.y, 1e-5), 0.1, 0.9));
                    m.y = off + rf * mix(near, far, m.x) - leaf_depth(l, start + run * m.x);
                    if m.y < 0.0 { r = m; } else { p = m; }
                    if abs(m.y) < 0.006 { break; }
                }
                before = p.x;
            }
            let at = start + run * m.x;
            if leaf_colour(l, at).a > 0.04 {
                // Between something in front and what is far behind it there is no wall, only an edge: a jump that
                // is larger than the slope of the surface itself.
                let ahead = leaf_depth(l, at + e);
                let behind = leaf_depth(l, at - e);
                let face = leaf_face(l, at);
                let slope = abs(dot(face, vec2(e.x, -e.y))) * 4.0 * PAD / max(sqrt(max(1.0 - dot(face, face), 0.0)), 0.03);
                let wall = abs(ahead - behind) > 0.1 + slope * 4.0;
                if abs(m.y) < 0.03 && !wall { return Met(mix(near, far, m.x), 1.0, at); }
                if !wall {
                    if o.state == 0.0 { o.state = -2.0; }
                } else if o.state != -1.0 {
                    // What it was above just before may go on there, but only if it is broad: not a spike.
                    o.uv = start + run * before - e * 2.0;
                    let depth = leaf_depth(l, o.uv);
                    let next = o.uv - normalize(e) * 0.05;
                    o.t = (depth - off) / rf;
                    o.state = select(-2.0, -1.0, leaf_colour(l, next).a > 0.5 && abs(leaf_depth(l, next) - depth) < 0.12);
                }
            }
            // The ray goes on behind it, or where the picture is empty.
        }
        lo = hi;
        d_lo = d_hi;
    }
    return o;
}

fn picture(in: VOut, it: Inst) -> FOut {
    let code = u32(it.par.y + 0.5);
    let model = code & 63u;
    let number = (code >> 6u) & 1023u;
    let rival = ((code >> 16u) & 1u) == 1u;
    let harm = f32((code >> 17u) & 31u) / 31.0;
    let gold = ((code >> 22u) & 1u) == 1u;
    let own = u32(it.par.w * 0.125);
    let power = it.par.w - f32(own) * 8.0;
    let R = it.pos.w;
    let inv = qinv(it.rot);
    let dir = normalize(in.world - scene.cam.xyz);
    let eye = qrot(inv, scene.cam.xyz - it.pos.xyz) / R;
    let flip = mirror_of(model, eye);
    let ro = eye * flip;
    let rd = qrot(inv, dir) * flip;
    let px = view_depth(in.world) * scene.cam.w * 2.0 / scene.view.x;
    let fine = log2(px / (2.0 * PAD * R));
    let lod = clamp(log2(f32(MODELS[model].z)) + fine, 0.0, 3.0);
    var col = vec3(0.0);
    var nrm = vec3(0.0);
    var a = 0.0;
    var glow = 0.0;
    var t = 0.0;
    // First the larger pictures, as far as they are there. What they leave open comes from the sheets.
    // Far away those are fine enough.
    var open = 1.0;
    // The share of those that can tell what is there.
    var known = 1.0;
    let all = arrayLength(&closeups);
    if lod < 0.4 && all > 1u {
        let h = array<vec3<f32>, 3>(in.h0, in.h1, in.h2);
        let n = CLOSE[model];
        for (var i = 0; i < 3; i++) {
            let there = closeups[min(n.z + u32(h[i].y + 0.5) * n.x + u32(h[i].x + 0.5), all - 1u)];
            if there.x == 0u || h[i].z < 0.02 { continue; }
            var w = h[i].z * f32(there.x >> 16u) / 255.0;
            open -= w;
            var l: Leaf;
            l.fr = way_at(model, h[i].xy / (vec2<f32>(n.xy) - 1.0));
            l.slab = unpack2x16unorm(there.y) * 2.0 - 1.0;
            l.layer = i32(there.x & 0x1ffu) - 1;
            l.size = 1.0;
            let q = (there.x >> 9u) & 7u;
            if q > 0u {
                l.size = 0.5;
                l.corner = vec2(f32((q - 1u) % 2u), f32((q - 1u) / 2u)) * 0.5;
            }
            l.colour_lod = max(log2(f32(textureDimensions(big).x) * l.size) + fine, 0.0);
            l.lod = max(l.colour_lod - 1.0, 0.0);
            let m = meet(l, ro, rd);
            if m.state == 0.0 { continue; }
            if m.state < -1.0 {
                known -= w;
                continue;
            }
            if m.state < 0.0 {
                known -= w * 0.997;
                w *= 0.003;
            }
            let c = leaf_colour(l, m.uv);
            let nn = leaf_face(l, m.uv);
            let k = w * c.a;
            col += c.rgb * k;
            nrm += (l.fr.u * nn.x + l.fr.v * nn.y + l.fr.f * sqrt(max(1.0 - dot(nn, nn), 0.0))) * k;
            glow += leaf_glow(l, m.uv) * k;
            t += m.t * k;
            a += k;
        }
    }
    // Where none of them can tell, the sheets guess: better than a hole. But beside the spikes of a mine there
    // mostly is nothing.
    if model != PIC_MINE && known < 0.05 && a < 0.5 * known {
        open = 1.0;
        known = 1.0;
        a = 0.0;
        col = vec3(0.0);
        nrm = vec3(0.0);
        glow = 0.0;
        t = 0.0;
    }
    if open > 0.02 {
        // The sheets here may be smaller than the ones that were baked.
        let lod_c = max(lod - copies_left_out(textureDimensions(sheet).x), 0.0);
        let lod_s = max(lod - copies_left_out(textureDimensions(surface).x), 0.0);
        let g = array<vec3<f32>, 3>(in.g0, in.g1, in.g2);
        for (var i = 0; i < 3; i++) {
            let w = g[i].z * open;
            if w < 0.02 { continue; }
            let fr = frame_at(model, vec2<u32>(g[i].xy + 0.5));
            let rf = dot(rd, fr.f);
            let off = dot(ro, fr.f);
            // Meet the surface: guess the middle plane, read its depth, step there, twice more.
            var tt = -off / rf;
            var uv = uv_of(fr, ro + rd * tt);
            for (var k = 0; k < 3; k++) {
                let d = textureSampleLevel(surface, sheet_smp, sheet_uv(fr, uv), i32(fr.layer), lod_s).b * 2.0 - 1.0;
                tt = mix(tt, (d - off) / rf, select(0.75, 1.0, k == 0));
                uv = uv_of(fr, ro + rd * tt);
            }
            if any(uv < vec2(0.0)) || any(uv > vec2(1.0)) { continue; }
            let c = textureSampleLevel(sheet, sheet_smp, sheet_uv(fr, uv), i32(fr.layer), lod_c);
            let s = textureSampleLevel(surface, sheet_smp, sheet_uv(fr, uv), i32(fr.layer), lod_s);
            let nn = s.xy * 2.0 - 1.0;
            let k = w * c.a;
            col += c.rgb * k;
            nrm += (fr.u * nn.x + fr.v * nn.y + fr.f * sqrt(max(1.0 - dot(nn, nn), 0.0))) * k;
            glow += s.a * k;
            t += tt * k;
            a += k;
        }
    }
    var o: FOut;
    if a < 0.02 * known || a <= 0.0 { discard; }
    col /= a;
    glow /= a;
    t /= a;
    a = min(a / max(known, 0.003), 1.0);
    let n = normalize(qrot(it.rot, nrm * flip));
    let P = scene.cam.xyz + dir * t * R;
    let v = -dir;
    let lit = sun_reach(P, 0.0);
    let sun = scene.sun.xyz;
    if number == 0u && rival { col = war_paint(col, glow); }
    if number > 0u { col = plain(col, glow, (ro + rd * t) * flip, nrm * flip, px / R, model, number); }
    if gold { col = gilded(col, glow); }
    var hot = vec3(0.0);
    if harm > 0.0 {
        let at = (ro + rd * t) * flip;
        if STUFF[model] == 2u {
            let w = split(col, glow, at, nrm * flip, px / R, harm, own);
            col = w.col;
            glow = w.glow;
        } else {
            // Holes are as big on a small machine as on a plane.
            let s = clamp(R / 8.0, 0.5, 1.2);
            let w = worn(col, glow, at * s, nrm * flip, px / R * s, harm, own, gold, STUFF[model] == 3u);
            col = w.col;
            hot = w.hot;
            glow = w.glow;
        }
    }
    col *= it.col.rgb;
    let ndl = max(dot(n, sun), 0.0);
    var c = col * scene.sun_col.rgb * ndl * lit;
    c += col * mix(scene.gnd_col.rgb, scene.sky_col.rgb, n.z * 0.5 + 0.5) * 1.15;
    // Painted metal: a sharp sun spot and sky along the edges.
    let hv = normalize(sun + v);
    c += scene.sun_col.rgb * pow(max(dot(n, hv), 0.0), 46.0) * lit * 0.55;
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0);
    c += (scene.sky_col.rgb * 0.55 + scene.sun_col.rgb * 0.10 * lit) * rim;
    if gold {
        // Polished: it mirrors the sky and the land, the sun lies on it broadly, and now and then a gleam
        // runs over it. A little of its own light keeps it golden at night.
        let up = reflect(dir, n).z;
        c += col * (mix(scene.gnd_col.rgb, scene.sky_col.rgb, smoothstep(-0.5, 0.7, up)) * 0.9 + scene.sun_col.rgb * pow(max(dot(n, hv), 0.0), 11.0) * lit * 1.1 + 0.085);
        let q = (ro + rd * t) * flip;
        let run = (q.x * 0.8 + q.y - (fract(scene.view.w * 0.30 + f32(own) * 0.13) * 7.0 - 3.5)) * 7.0;
        c += vec3(1.5, 1.00, 0.36) * exp(-run * run) * 0.70;
    }
    let near = lamps(P, n, v, 24.0);
    c += hot;
    c += col * near.soft + near.shine * 0.45;
    for (var i = 0u; i < scene.counts.x; i++) {
        var to = vec3(0.0, 0.0, 1.0);
        c += col * lamp_at(scene.beams[i], P, &to) * max(dot(n, to), 0.0);
    }
    c += col * glow * (1.0 + 3.4 * glow) * power * (1.0 + 0.7 * scene.sun.w);
    c = mix(c, vec3(1.6, 1.3, 1.1), clamp(it.par.z, 0.0, 1.0));
    c = add_air(c, P, dir, t * R);
    let al = smoothstep(0.02, 0.98, a) * it.col.a;
    o.col = vec4(c * al, al);
    o.depth = depth_of(view_depth(P));
    return o;
}

fn far_fade(p: vec3<f32>) -> f32 {
    let d = length(p - scene.cam.xyz);
    return exp(-max(d - scene.fog_col.w, 0.0) / (scene.misc.y * 1.3));
}

// Enemy fire: a solid body in the valley's sun, with a white heart and a dark edge, so it shows on
// any land. Every kind of enemy has a shape of its own.
fn shot(in: VOut, it: Inst, z: f32) -> FOut {
    var o: FOut;
    let shape = u32(it.par.y + 0.5);
    let T = scene.view.w;
    let right = cross(scene.fwd.xyz, scene.up.xyz);
    var d = 0.0;  // 0 in the heart, 1 at the edge
    var px = 0.0; // a pixel, in the same measure
    var out = vec2(0.0); // from the middle of the body outwards, on the screen
    if shape == 6u {
        // A beam. It is thinner while it only takes aim.
        d = abs(in.uv.x);
        px = z * scene.cam.w * 2.0 / scene.view.x / it.pos.w;
        o.depth = depth_of(z - 0.5);
    } else {
        let L = in.g0.x;
        let q = in.uv;
        let m = vec2(q.x, q.y - L * 0.5);
        let half = L * 0.5 + 1.0;
        let near = vec2(q.x, q.y - clamp(q.y, 0.0, L));
        var way = near;
        px = in.g0.z * scene.cam.w * 2.0 / scene.view.x / in.g0.y;
        switch shape {
            case 0u: { // a splinter of crystal: pointed at both ends
                let e = pow(vec2(abs(m.x) * 1.12, abs(m.y) / half), vec2(1.25));
                d = pow(e.x + e.y, 0.8);
                way = vec2(m.x, m.y / half * 0.5);
            }
            case 1u: { // a slug: thick, with a flat tail
                let e = vec2(abs(m.x) * 1.10, abs(m.y) / half);
                let k = select(2.0, 5.0, m.y < 0.0);
                d = pow(pow(e.x, k) + pow(e.y, k), 1.0 / k);
                way = vec2(m.x, m.y / half);
            }
            case 2u, 4u: { // a hoop with a dot in it, and a bead
                d = length(near);
            }
            case 3u: { // a dart: round head, long thin tail
                let t = clamp(q.y / max(L, 0.01), 0.0, 1.0);
                d = length(near) / mix(0.34, 1.0, sqrt(t));
            }
            default: { // a burr that spins
                let a = atan2(m.y, m.x) + T * 5.0 + it.par.w;
                d = length(m) / (0.80 + 0.20 * cos(a * 6.0));
            }
        }
        out = normalize(in.g1.xy * way.x + in.g2.xy * way.y + vec2(1e-5, 0.0));
        o.depth = depth_of(in.g0.z - in.g0.y * 0.8);
    }
    let edge = 0.76;
    let soft = max(px, 0.02);
    // Rounded: it turns away from you towards the edge.
    let k = min(d / 0.9, 1.0);
    let n = normalize(right * out.x * k + scene.up.xyz * out.y * k - scene.fwd.xyz * sqrt(max(1.0 - k * k, 0.02)));
    let sun = dot(n, scene.sun.xyz);
    var body = it.col.rgb * (0.50 + 0.85 * smoothstep(-0.35, 0.95, sun));
    // Skylight picks out the far side a little, and the sun leaves a bright spot.
    body += vec3(0.10, 0.03, 0.09) * max(n.z, 0.0);
    body += vec3(1.5, 0.55, 0.42) * pow(max(dot(n, normalize(scene.sun.xyz - scene.fwd.xyz)), 0.0), 26.0) * 0.55;
    // White, colour, dark: clean steps, but the heart's heat reaches a little into the red.
    let core = select(it.par.z, 0.27, shape == 2u);
    body += vec3(1.5, 0.42, 0.28) * (1.0 - smoothstep(core, core + 0.24, d)) * 0.55;
    var c = vec3(0.012, 0.004, 0.016);
    var ring = 1.0 - smoothstep(edge - soft * 0.5, edge + soft * 0.5, d);
    if shape == 2u { ring *= smoothstep(0.42 - soft * 0.5, 0.42 + soft * 0.5, d); }
    c = mix(c, body, ring);
    c = mix(c, vec3(3.6, 3.4, 3.3), 1.0 - smoothstep(core - soft * 0.5, core + soft * 0.5, d));
    let solid = 1.0 - smoothstep(1.0 - soft * 0.5, 1.0 + soft * 0.5, d);
    // A breath of dark right outside lifts the edge off bright land; a faint glow lies around that.
    let shade = 0.36 * (1.0 - smoothstep(0.95, 1.28, d));
    let glow = smoothstep(1.0, 1.22, d) * pow(max(1.0 - (d - 1.0) / (SHOT_ROOM - 1.0), 0.0), 2.0) * 0.34;
    let al = max(solid, shade) * it.col.a;
    if al + glow < 0.008 { discard; }
    o.col = vec4((c * solid + it.col.rgb * glow * (1.0 - solid)) * it.col.a, al);
    return o;
}

@fragment
fn fragment(in: VOut) -> FOut {
    let it = insts[in.id];
    let kind = u32(it.par.x + 0.5);
    if kind == K_PICTURE { return picture(in, it); }
    var o: FOut;
    let T = scene.view.w;
    let r = length(in.uv);
    let z = view_depth(in.world);
    o.depth = depth_of(z);
    if kind == K_GLOW {
        if r > 1.0 { discard; }
        // A hot middle in a soft halo. Variant 1 is a plain halo.
        let k = 1.0 - r;
        let core = smoothstep(1.0 - it.par.z, 1.0 - it.par.z * 0.45, k) * (1.0 - step(0.5, it.par.y));
        let halo = k * k * k;
        let c = it.col.rgb * halo * 1.1 + (it.col.rgb * 0.5 + vec3(1.0)) * core * 2.0;
        o.col = vec4(c * it.col.a * far_fade(in.world), core * 0.6 * it.col.a);
        o.depth = depth_of(z - it.pos.w * 0.35);
        return o;
    }
    if kind == K_SMOKE && it.rot.w > 0.0 {
        // A tongue of fire that stands on something: wide and hot below, pointed and restless above.
        let y = in.uv.y;
        if abs(y) > 1.0 { discard; }
        let seed = it.par.y;
        let up = y * 0.5 + 0.5;
        let flow = textureSampleLevel(grain, smp, vec2(seed * 0.37 + in.uv.x * 0.10, seed * 0.71 + y * 0.11 - T * 0.42), 0.0);
        let fine = textureSampleLevel(grain, smp, vec2(seed * 0.13 + in.uv.x * 0.32, seed * 0.29 + y * 0.24 - T * 0.80), 0.0);
        let x = in.uv.x + (flow.r - 0.5) * 1.5 * up;
        let half = 0.74 * sqrt(max(1.0 - y, 0.0)) * smoothstep(-1.0, -0.62, y) * (0.72 + 0.28 * fine.g) * 0.75;
        let k = 1.0 - abs(x) / max(half, 0.01);
        let body = k - up * up * 0.55 - (fine.r - 0.5) * 0.9 * up;
        let a = smoothstep(0.0, 0.32, body) * it.col.a;
        if a < 0.01 { discard; }
        let hot = clamp(k * 1.25 - up * 0.55 + (fine.r - 0.5) * 0.5, 0.0, 1.2) * it.par.w;
        var c = mix(vec3(0.85, 0.10, 0.012), vec3(1.9, 0.62, 0.06), smoothstep(0.05, 0.45, hot));
        c = mix(c, vec3(3.0, 1.9, 0.60), smoothstep(0.45, 0.95, hot));
        o.col = vec4(c * a, a * 0.55);
        o.depth = depth_of(z - it.pos.w * 0.25);
        return o;
    }
    if kind == K_SMOKE {
        if r > 1.0 { discard; }
        let seed = it.par.y;
        let age = it.par.z;
        let bulge = sqrt(1.0 - r * r);
        var n = vec3(in.uv, bulge);
        let q = in.uv * 0.16 + vec2(seed * 0.37, seed * 0.71) + vec2(0.0, -T * 0.02);
        let w = textureSampleLevel(grain, smp, q, 0.0);
        let w2 = textureSampleLevel(grain, smp, q * 2.3 + 0.4, 0.0);
        let lump = w.r * 0.65 + w2.r * 0.35;
        // The edge crumbles as the puff gets old.
        let body = bulge * 1.15 + (lump - 0.5) * 1.5 - 0.30 - age * 0.75;
        let al = smoothstep(0.0, 0.42, body) * it.col.a;
        if al < 0.004 { discard; }
        n = normalize(n + vec3((w.zw - 0.5) * 1.3 + (w2.zw - 0.5) * 0.9, 0.0));
        let right = cross(scene.fwd.xyz, scene.up.xyz);
        let nw = right * n.x + scene.up.xyz * n.y - scene.fwd.xyz * n.z;
        let P = in.world - scene.fwd.xyz * bulge * it.pos.w * 0.8;
        let lit = sun_reach(P, 0.0);
        var c = it.col.rgb * (scene.sun_col.rgb * (0.12 + 0.88 * max(dot(nw, scene.sun.xyz), 0.0)) * lit + mix(scene.gnd_col.rgb, scene.sky_col.rgb, nw.z * 0.5 + 0.5) * 1.2);
        c += it.col.rgb * lamps(P, nw, -scene.fwd.xyz, 8.0).soft;
        // Fire inside, showing through the thin parts.
        // White hot where it is thick, then yellow, orange and dark red as it cools.
        let hot = it.par.w * (0.25 + 1.35 * lump) - r * 0.30 - (1.0 - max(dot(n, normalize(vec3(-0.3, 0.6, 0.7))), 0.0)) * 0.16;
        var fire = mix(vec3(0.55, 0.035, 0.01), vec3(3.4, 0.72, 0.06), smoothstep(0.16, 0.50, hot));
        fire = mix(fire, vec3(6.0, 3.1, 0.75), smoothstep(0.55, 1.05, hot));
        // A blowtorch burns white, then blue.
        var torch = mix(vec3(0.10, 0.10, 0.9), vec3(0.35, 0.95, 4.2), smoothstep(0.16, 0.50, hot));
        torch = mix(torch, vec3(3.2, 4.6, 7.0), smoothstep(0.45, 0.95, hot));
        fire = mix(mix(fire, fire * 1.25 + vec3(0.5, 0.7, 0.8) * smoothstep(0.3, 0.8, hot), smoothstep(0.0, 0.4, it.rot.y)), torch, smoothstep(0.35, 1.0, it.rot.y));
        if it.rot.z > 0.0 {
            // Thin burning fuel: puffs shine through each other, so a jet is white hot where they are
            // dense, orange at its edge, and dark where it burns out.
            let k = (1.0 - r * r) * (0.55 + 0.9 * lump);
            let warm = mix(mix(vec3(0.75, 0.10, 0.012), vec3(1.55, 0.50, 0.05), smoothstep(0.15, 0.75, it.par.w * k)), vec3(2.3, 1.35, 0.42), smoothstep(0.65, 1.15, it.par.w * k));
            let cold = mix(vec3(0.02, 0.06, 0.85), vec3(0.25, 1.15, 3.2), smoothstep(0.2, 0.9, it.par.w * k));
            let foul = mix(mix(vec3(0.42, 0.0, 0.10), vec3(1.55, 0.06, 0.20), smoothstep(0.15, 0.70, it.par.w * k)), vec3(2.6, 1.0, 1.1), smoothstep(0.65, 1.15, it.par.w * k));
            let burn = select(mix(mix(warm, warm * vec3(1.1, 1.6, 2.6), smoothstep(0.0, 0.5, it.rot.y) * smoothstep(0.25, 0.85, it.par.w * k)), cold, smoothstep(0.45, 1.0, it.rot.y)), foul, it.rot.y < 0.0) * smoothstep(0.02, 0.30, it.par.w);
            let a = smoothstep(0.0, 0.55, body) * it.col.a;
            c = mix(c * 0.6, burn * 1.2, smoothstep(0.10, 0.40, it.par.w * (0.4 + k)));
            o.col = vec4(c * a * it.rot.z, a * mix(0.70, 0.46, smoothstep(0.3, 1.0, it.par.w)));
            o.depth = depth_of(view_depth(P));
            return o;
        }
        c = mix(c, fire, smoothstep(0.08, 0.34, hot));
        c = add_air(c, P, normalize(P - scene.cam.xyz), length(P - scene.cam.xyz));
        o.col = vec4(c * al, al);
        o.depth = depth_of(view_depth(P));
        return o;
    }
    if kind == K_SHOT { return shot(in, it, z); }
    if kind == K_STREAK || kind == K_BOLT {
        let R = it.pos.w;
        let len = length(it.rot.xyz);
        let y = in.uv.y;
        let over = max(max(-y, y - len), 0.0) / R;
        let d = length(vec2(in.uv.x, over));
        if d > 1.0 { discard; }
        let k = 1.0 - d;
        var c: vec3<f32>;
        var al = 0.0;
        if kind == K_STREAK {
            // Bright head, fading tail.
            let head = mix(it.par.z, 1.0, clamp(y / max(len, 0.01), 0.0, 1.0));
            let core = smoothstep(0.52, 0.80, k);
            c = (it.col.rgb * (k * k * 1.4) + (it.col.rgb * 0.6 + vec3(0.9)) * core * 1.8) * head;
            al = core * 0.7 * head;
        } else {
            let core = smoothstep(0.70, 0.86, k);
            c = it.col.rgb * k * k * k * 1.6 + vec3(2.2, 2.5, 2.8) * core;
            al = core * 0.8;
        }
        o.col = vec4(c * it.col.a * far_fade(in.world), al * it.col.a);
        o.depth = depth_of(z - R * 0.4);
        return o;
    }
    if kind == K_RING {
        if r > 1.0 { discard; }
        let th = it.par.z;
        let w = textureSampleLevel(grain, smp, in.uv * 0.4 + it.par.y, 0.0).r;
        let e = (r - (1.0 - th)) / th;
        if e < 0.0 { discard; }
        let k = e * (1.0 - smoothstep(0.80, 1.0, e)) * (0.55 + 0.9 * w);
        o.col = vec4(it.col.rgb * k * it.col.a * far_fade(in.world), 0.0);
        o.depth = depth_of(z - 0.6);
        return o;
    }
    if kind == K_SWEEP {
        // Where a blade has just been: `par.y` is where it is now, clockwise from straight ahead, and
        // `par.z` how far back the light goes, with its side as the sign.
        if r > 1.0 { discard; }
        let back = (atan2(in.uv.x, in.uv.y) - it.par.y) * sign(it.par.z);
        let gone = (back - floor(back / 6.283185) * 6.283185) / abs(it.par.z);
        if gone > 1.0 { discard; }
        let fade = (1.0 - gone) * (1.0 - gone);
        let line = smoothstep(0.90, 0.955, r) * (1.0 - smoothstep(0.965, 1.0, r));
        // Fine scratches along the way of the blade.
        let w = textureSampleLevel(grain, smp, vec2(r * 2.3, gone * 0.05 + it.par.w), 0.0).r;
        let sheet = smoothstep(0.42, 0.95, r) * (1.0 - smoothstep(0.95, 1.0, r)) * (0.25 + 0.75 * w);
        let k = fade * (line * 1.5 + sheet * sheet * 0.75) * smoothstep(0.0, 0.03, gone);
        o.col = vec4(it.col.rgb * k * it.col.a * far_fade(in.world), 0.0);
        o.depth = depth_of(z - 0.6);
        return o;
    }
    // Marks that help with aiming and height.
    let px = z * scene.cam.w * 2.0 / scene.view.x / it.pos.w;
    let shape = u32(it.par.y + 0.5);
    var m = 0.0;
    if shape == 0u { // gun sight: four corners and a dot
        let a = abs(in.uv);
        let q = max(a.x, a.y);
        m = (1.0 - smoothstep(0.045, 0.045 + px * 1.5, abs(q - 0.80))) * step(0.42, min(a.x, a.y));
        m = max(m, 1.0 - smoothstep(0.09, 0.09 + px * 1.5, r));
    } else if shape == 1u { // bomb mark: broken circle and cross
        let ang = atan2(in.uv.y, in.uv.x);
        m = (1.0 - smoothstep(0.05, 0.05 + px * 1.5, abs(r - 0.82))) * step(0.12, abs(fract(ang / (2.0 * PI) * 4.0 + T * 0.12) - 0.5));
        m = max(m, (1.0 - smoothstep(0.04, 0.04 + px * 1.5, min(abs(in.uv.x), abs(in.uv.y)))) * step(max(abs(in.uv.x), abs(in.uv.y)), 0.22));
    } else if shape == 2u { // spot right below the plane
        m = 1.0 - smoothstep(0.10, 0.10 + px * 1.5, abs(r - 0.80));
        m = max(m, 0.35 * (1.0 - smoothstep(0.0, 0.8, r)));
    } else if shape == 4u { // the shade of a shot, right below it
        m = 1.0 - smoothstep(0.55, 1.0, r);
    } else { // arrow head
        let y = in.uv.y;
        m = step(-0.5, y) * (1.0 - smoothstep(0.0, px * 2.0, abs(in.uv.x) - (0.62 - y) * 0.62)) * step(y, 0.62);
    }
    if m < 0.01 { discard; }
    o.col = vec4(it.col.rgb * m * it.col.a, m * it.col.a * 0.55);
    // Marks sit a little in front, and ghost through the land when asked to.
    o.depth = select(depth_of(z - 1.2), 0.9999, it.par.w > 0.5);
    return o;
}
