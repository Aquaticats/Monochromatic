// Shared by the ground and the pictures: the scene, the camera and the light.
const PI = 3.14159265;
const WATER = 4.0;
const HALF_W = 256.0;
const CELLS = 4.0;
const RING_UNITS = 512.0;
const RING_MASK = 2047;

struct Light {
    pos: vec4<f32>,   // xyz, reach
    col: vec4<f32>,   // rgb
    way: vec4<f32>,   // of a beam: where it points, cosine of half its width. 0 shines all around
};
// The land in view in squares. Each knows which lamps reach it.
const LAND_GRID = vec2(16, 22);
const LAND_CELL = 20.0;
struct Caster {
    pos: vec4<f32>,   // xyz, radius
    rot: vec4<f32>,   // quaternion
    model: vec4<f32>, // model number, strength
};
struct Scene {
    cam: vec4<f32>,   // xyz, tan of half the horizontal view angle
    fwd: vec4<f32>,   // direction, shift to the right inside the pixel
    up: vec4<f32>,    // direction, shift down inside the pixel
    view: vec4<f32>,  // target width, height, height / width, seconds
    sun: vec4<f32>,   // direction to the sun or the moon, 1 at night
    sun_col: vec4<f32>, // rgb, how wide a pixel of the finished land is, counted in pixels of this picture
    sky_col: vec4<f32>,
    gnd_col: vec4<f32>, // rgb, how strong the mirrors in the water are
    fog_col: vec4<f32>, // rgb, distance where it starts
    low_col: vec4<f32>, // the sky low over the land, how strong lamps look
    high_col: vec4<f32>, // the sky right above, how much of the second shadow picture counts
    misc: vec4<f32>,  // top of the land, fog length, reflections on, how much sharper the maps are read
    counts: vec4<u32>, // beams, casters, buildings, march steps
    grid: vec4<f32>,   // the corner of the first square
    lights: array<Light, 128>,
    beams: array<Light, 2>,
    casters: array<Caster, 16>,
    near: array<vec4<u32>, 352>,
};

// Colours of the night: green, cyan, blue, violet, pink and back. Never red, that is for shots.
fn led(x: f32) -> vec3<f32> {
    let t = abs(fract(x) * 2.0 - 1.0) * 4.0;
    let c = array<vec3<f32>, 6>(vec3(0.06, 1.00, 0.42), vec3(0.03, 0.80, 1.00), vec3(0.10, 0.28, 1.25), vec3(0.50, 0.10, 1.20), vec3(1.10, 0.06, 0.78), vec3(1.10, 0.06, 0.78));
    let i = i32(floor(t));
    return mix(c[i], c[i + 1], fract(t));
}

const NEAR = 1.0;

// Depth for the depth buffer: near is 1, far away goes to 0.
fn depth_of(view_z: f32) -> f32 { return clamp(NEAR / max(view_z, NEAR), 0.0, 1.0); }

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x);
}
fn hash22(p: vec2<f32>) -> vec2<f32> {
    var q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}
fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x);
    let b = mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}
fn qrot(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}
fn qinv(q: vec4<f32>) -> vec4<f32> { return vec4(-q.xyz, q.w); }
