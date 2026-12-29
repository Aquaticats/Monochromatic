// Puts the land together at the full size of the window. Every frame draws it smaller, or just as big, and
// looks through another spot of its pixels. Here each of them is blended with what the frames before it
// showed at the same spot of the land. So after a few frames the picture is as sharp as the window can
// show, the edges are smooth, and the ground holds still.
@group(0) @binding(0) var now: texture_2d<f32>;
@group(0) @binding(1) var past: texture_2d<f32>;
@group(0) @binding(2) var past_smp: sampler;
struct Steady {
    cam: vec4<f32>,  // xyz, tan of half the horizontal view angle
    fwd: vec4<f32>,  // direction, shift to the right inside the pixel
    up: vec4<f32>,   // direction, shift down inside the pixel
    was_cam: vec4<f32>,
    was_fwd: vec4<f32>,
    was_up: vec4<f32>,
    b: vec4<f32>,    // share of the new frame (1: only the new frame), height / width, width and height of the finished land
};
@group(0) @binding(3) var<uniform> s: Steady;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};
@vertex
fn vertex(@builtin(vertex_index) i: u32) -> VOut {
    var o: VOut;
    o.ndc = vec2(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0;
    o.pos = vec4(o.ndc, 0.5, 1.0);
    return o;
}

// Very bright spots are squeezed while blending, so that one of them cannot take over a pixel.
fn squeeze(c: vec3<f32>) -> vec3<f32> { return c / (1.0 + max(max(c.r, c.g), c.b)); }

// Bright and dark apart from the colour, so clipping keeps the hue.
fn split(c: vec3<f32>) -> vec3<f32> { return vec3(dot(c, vec3(0.25, 0.5, 0.25)), dot(c, vec3(0.5, 0.0, -0.5)), dot(c, vec3(-0.25, 0.5, -0.25))); }
fn join(c: vec3<f32>) -> vec3<f32> { return vec3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }

// The picture so far, read sharply between its pixels.
fn past_at(uv: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
    let p = uv * size;
    let c = floor(p - 0.5) + 0.5;
    let f = p - c;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let a = (c - 1.0) / size;
    let b = (c + w2 / w12) / size;
    let d = (c + 2.0) / size;
    var sum = vec4(textureSampleLevel(past, past_smp, vec2(b.x, b.y), 0.0).rgb, 1.0) * w12.x * w12.y;
    sum += vec4(textureSampleLevel(past, past_smp, vec2(b.x, a.y), 0.0).rgb, 1.0) * w12.x * w0.y;
    sum += vec4(textureSampleLevel(past, past_smp, vec2(a.x, b.y), 0.0).rgb, 1.0) * w0.x * w12.y;
    sum += vec4(textureSampleLevel(past, past_smp, vec2(d.x, b.y), 0.0).rgb, 1.0) * w3.x * w12.y;
    sum += vec4(textureSampleLevel(past, past_smp, vec2(b.x, d.y), 0.0).rgb, 1.0) * w12.x * w3.y;
    return max(sum.rgb / sum.w, vec3(0.0));
}

@fragment
fn fragment(in: VOut) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(now));
    let last = vec2<i32>(size) - 1;
    // How many pixels of the finished land go into one of this frame's, along one side.
    let grow = max(s.b.z / size.x, 1.0);
    // Where this pixel lies among this frame's pixels. Each of them looked at its middle, moved by `shift`.
    let shift = vec2(s.fwd.w, s.up.w);
    let p = in.pos.xy / s.b.zw * size - shift;
    let ip = vec2<i32>(floor(p));
    let here = textureLoad(now, clamp(ip, vec2(0), last), 0);

    var sum = vec4(0.0);
    var m1 = vec3(0.0);
    var m2 = vec3(0.0);
    var lo = vec3(9.0);
    var hi = vec3(-9.0);
    var near = 0.0;
    var depths = array<f32, 9>();
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let q = ip + vec2(x, y);
            let t = textureLoad(now, clamp(q, vec2(0), last), 0);
            let c = split(squeeze(t.rgb));
            let off = vec2<f32>(q) + 0.5 - p;
            sum += vec4(c, 1.0) * exp(-2.8 * grow * dot(off, off));
            m1 += c;
            m2 += c * c;
            lo = min(lo, c);
            hi = max(hi, c);
            near = max(near, t.a);
            depths[(y + 1) * 3 + x + 1] = t.a;
        }
    }
    let fresh = sum.rgb / sum.w;
    if s.b.x >= 1.0 { return vec4(join(fresh), here.a); }
    let mean = m1 / 9.0;
    let dev = sqrt(max(m2 / 9.0 - mean * mean, vec3(0.0)));
    // What this frame knows about this pixel counts more the closer it looked.
    let miss = (vec2<f32>(ip) + 0.5 - p) * grow;
    let sure = exp(-1.1 * dot(miss, miss));

    // Where was this spot of the land in the last frame?
    let right = cross(s.fwd.xyz, s.up.xyz);
    let ray = s.fwd.xyz + right * in.ndc.x * s.cam.w + s.up.xyz * in.ndc.y * s.cam.w * s.b.y;
    let P = s.cam.xyz + ray / max(near, 1e-4);
    let rel = P - s.was_cam.xyz;
    let z = max(dot(rel, s.was_fwd.xyz), 0.1);
    let at = vec2(dot(rel, cross(s.was_fwd.xyz, s.was_up.xyz)), dot(rel, s.was_up.xyz) / s.b.y) / (z * s.was_cam.w);
    let uv = vec2(at.x, -at.y) * 0.5 + 0.5;
    if any(uv < vec2(0.0)) || any(uv > vec2(1.0)) { return vec4(join(fresh), here.a); }

    // The last frame may have been put together at another size.
    let size_was = vec2<f32>(textureDimensions(past));
    var old = split(past_at(uv, size_was));
    // What lies far outside of what this frame shows around here is no longer true.
    let reach = mix(1.5, 1.9, clamp(grow - 1.0, 0.0, 1.0));
    old = clamp(old, max(lo, mean - dev * reach), min(hi, mean + dev * reach));
    // Land that was hidden until now has no past.
    let g = textureGather(3, past, past_smp, uv);
    let was = max(max(g.x, g.y), max(g.z, g.w));
    let same = 1.0 - smoothstep(0.03, 0.10, abs(was * z - 1.0));
    // On average as much of the new frame as was asked for, wherever it looked.
    let usual = mix(1.0, 0.42, clamp(grow - 1.0, 0.0, 1.0));
    let share = mix(0.5, min(s.b.x * mix(1.0, sure / usual, clamp(grow - 1.0, 0.0, 1.0)), 0.5), same);

    // How near the land is here. Edges of ridges stay as fine as the finished picture: a pixel keeps the
    // side of the edge that it was on, for as long as this frame still sees that side close by.
    let before = textureLoad(past, clamp(vec2<i32>(uv * size_was), vec2(0), vec2<i32>(size_was) - 1), 0).a;
    let kept = 1.0 / max(1.0 / max(before, 1e-4) + 1.0 / max(near, 1e-4) - z, 1.0);
    var depth = here.a;
    if abs(kept / max(here.a, 1e-5) - 1.0) < 0.03 {
        depth = mix(kept, here.a, clamp(share * 2.0, 0.0, 1.0));
    } else if sure < 0.6 {
        for (var i = 0; i < 9; i++) {
            if abs(kept / max(depths[i], 1e-5) - 1.0) < 0.03 { depth = kept; break; }
        }
    }
    return vec4(join(mix(old, fresh, share)), depth);
}
