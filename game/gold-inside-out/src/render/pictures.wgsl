// Finding the right picture of a thing for the side it is seen from.
// The tables below are filled in from the baked sheets: see pictures.rs.
//TABLES
const PAD = 1.06;
const CHASE_ROLL = 1.7453293;  // 100 degrees
const CHASE_LOW = 0.0698132;   // 4
const CHASE_HIGH = 1.3962634;  // 80
const ABOVE_MAX = 1.7453293;   // 100

struct Frame {
    f: vec3<f32>,   // towards the viewer
    u: vec3<f32>,   // right in the picture
    v: vec3<f32>,   // up in the picture
    cell: vec4<f32>, // corner and size in the sheet, 0..1
    layer: f32,
};

// Planes and most machines are the same on both sides, so only the right half is drawn.
// Seen from the left, everything is worked out in a mirror: the thing's own axes times this. A mine turns
// over and over, and there are no pictures from below, but turned inside out it is the same again.
fn mirror_of(model: u32, eye: vec3<f32>) -> vec3<f32> {
    if model == PIC_MINE { return vec3(select(1.0, -1.0, eye.z < 0.0)); }
    return vec3(select(1.0, -1.0, eye.x < 0.0 && MODELS[model].w != 1u), 1.0, 1.0);
}

// Position in the grid of pictures for a (mirrored) view direction, in the thing's own axes.
fn grid_of(model: u32, d: vec3<f32>) -> vec2<f32> {
    return place_of(model, d) * (vec2<f32>(GRID[model]) - 1.0);
}
// The same from 0 to 1.
fn place_of(model: u32, d: vec3<f32>) -> vec2<f32> {
    let m = MODELS[model];
    if m.w == 0u {
        let a = atan2(d.x, d.z);
        let b = asin(clamp(-d.y, -1.0, 1.0));
        return clamp(vec2(a / CHASE_ROLL, (b - CHASE_LOW) / (CHASE_HIGH - CHASE_LOW)), vec2(0.0), vec2(1.0));
    }
    let th = min(acos(clamp(d.z, -1.0, 1.0)), ABOVE_MAX);
    let l = length(d.xy);
    let g = select(vec2(0.0), d.xy / max(l, 1e-6), l > 1e-5) * th / ABOVE_MAX;
    let q = vec2(select(g.x * 0.5 + 0.5, g.x, m.w == 2u), g.y * 0.5 + 0.5);
    return clamp(q, vec2(0.0), vec2(1.0));
}

// The picture at a place in the grid, 0 to 1. It still has to be found: see below.
fn way_at(model: u32, q: vec2<f32>) -> Frame {
    let m = MODELS[model];
    var o: Frame;
    if m.w == 0u {
        let a = q.x * CHASE_ROLL;
        let b = CHASE_LOW + (CHASE_HIGH - CHASE_LOW) * q.y;
        o.f = vec3(sin(a) * cos(b), -sin(b), cos(a) * cos(b));
        o.v = normalize(vec3(0.0, 1.0, 0.0) - o.f * o.f.y);
    } else {
        let g = vec2(select(q.x * 2.0 - 1.0, q.x, m.w == 2u), q.y * 2.0 - 1.0);
        let l = length(g);
        let th = min(l, 1.0) * ABOVE_MAX;
        let dir = select(vec2(1.0, 0.0), g / max(l, 1e-6), l > 1e-5);
        o.f = vec3(sin(th) * dir, cos(th));
        o.v = vec3(0.0, 1.0, 0.0) - (o.f + vec3(0.0, 0.0, 1.0)) * (o.f.y / (1.0 + o.f.z));
    }
    o.u = cross(o.v, o.f);
    return o;
}
fn frame_at(model: u32, ij: vec2<u32>) -> Frame {
    let m = MODELS[model];
    var o = way_at(model, vec2<f32>(ij) / (vec2<f32>(GRID[model]) - 1.0));
    let per = SHEET / m.z;
    let slot = m.y + ij.y * GRID[model].x + ij.x;
    o.layer = f32(m.x + slot / (per * per));
    let s = slot % (per * per);
    let size = 1.0 / f32(per);
    o.cell = vec4(vec2(f32(s % per), f32(s / per)) * size, size, 0.0);
    return o;
}
// How many of the largest sizes a sheet this wide goes without.
fn copies_left_out(wide: u32) -> f32 {
    return log2(f32(SHEET) / f32(wide));
}
fn sheet_uv(f: Frame, uv: vec2<f32>) -> vec2<f32> {
    // Stay half a pixel inside the picture.
    return f.cell.xy + clamp(uv, vec2(0.008), vec2(0.992)) * f.cell.z;
}
