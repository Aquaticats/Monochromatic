// The last step: smooth the jagged edges, map bright light to screen colours, add a soft frame.
@group(0) @binding(0) var world: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
struct Finish {
    a: vec4<f32>, // hurt, fade to dark, seconds, flash
    b: vec4<f32>, // smoothing on, how much to sharpen
};
@group(0) @binding(2) var<uniform> f: Finish;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
@vertex
fn vertex(@builtin(vertex_index) i: u32) -> VOut {
    var o: VOut;
    let q = vec2(f32(i & 1u), f32(i >> 1u)) * 2.0;
    o.pos = vec4(q * 2.0 - 1.0, 0.5, 1.0);
    o.uv = vec2(q.x, 1.0 - q.y);
    return o;
}

fn curve(x: vec3<f32>) -> vec3<f32> {
    // Filmic curve that keeps colours full in the bright parts.
    let peak = max(max(x.r, x.g), x.b);
    let c = x * 1.06;
    let m = (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14);
    let p = (peak * 1.06 * (2.51 * peak * 1.06 + 0.03)) / (peak * 1.06 * (2.43 * peak * 1.06 + 0.59) + 0.14);
    let hue = x / max(peak, 1e-4) * p;
    return clamp(mix(m, hue, 0.45), vec3(0.0), vec3(1.0));
}
fn luma(c: vec3<f32>) -> f32 { return sqrt(dot(curve(c), vec3(0.30, 0.59, 0.11))); }

@fragment
fn fragment(in: VOut) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(world));
    let e = 1.0 / size;
    var c = textureSampleLevel(world, smp, in.uv, 0.0).rgb;
    if f.b.x > 0.5 {
        // Edge smoothing along the direction of the edge.
        let nw = luma(textureSampleLevel(world, smp, in.uv + vec2(-0.5, -0.5) * e, 0.0).rgb);
        let ne = luma(textureSampleLevel(world, smp, in.uv + vec2(0.5, -0.5) * e, 0.0).rgb);
        let sw = luma(textureSampleLevel(world, smp, in.uv + vec2(-0.5, 0.5) * e, 0.0).rgb);
        let se = luma(textureSampleLevel(world, smp, in.uv + vec2(0.5, 0.5) * e, 0.0).rgb);
        let m = luma(c);
        let lo = min(m, min(min(nw, ne), min(sw, se)));
        let hi = max(m, max(max(nw, ne), max(sw, se)));
        if hi - lo > max(0.045, hi * 0.11) {
            var dir = vec2(-((nw + ne) - (sw + se)), (nw + sw) - (ne + se));
            let red = max((nw + ne + sw + se) * 0.03125, 0.0078);
            let inv = 1.0 / (min(abs(dir.x), abs(dir.y)) + red);
            dir = clamp(dir * inv, vec2(-6.0), vec2(6.0)) * e;
            let a = 0.5 * (textureSampleLevel(world, smp, in.uv + dir * (1.0 / 3.0 - 0.5), 0.0).rgb + textureSampleLevel(world, smp, in.uv + dir * (2.0 / 3.0 - 0.5), 0.0).rgb);
            let b = a * 0.5 + 0.25 * (textureSampleLevel(world, smp, in.uv - dir * 0.5, 0.0).rgb + textureSampleLevel(world, smp, in.uv + dir * 0.5, 0.0).rgb);
            let lb = luma(b);
            c = select(b, a, lb < lo || lb > hi);
        }
    }
    if f.b.y > 0.0 {
        // Sharpen a little, never past what the pixels around show: that would bring specks back.
        let n = textureSampleLevel(world, smp, in.uv + vec2(0.0, -1.0) * e, 0.0).rgb;
        let s = textureSampleLevel(world, smp, in.uv + vec2(0.0, 1.0) * e, 0.0).rgb;
        let w = textureSampleLevel(world, smp, in.uv + vec2(-1.0, 0.0) * e, 0.0).rgb;
        let o = textureSampleLevel(world, smp, in.uv + vec2(1.0, 0.0) * e, 0.0).rgb;
        let lo = min(c, min(min(n, s), min(w, o)));
        let hi = max(c, max(max(n, s), max(w, o)));
        c = clamp(c + (c - (n + s + w + o) * 0.25) * f.b.y, lo, hi);
    }
    let q = in.uv - 0.5;
    let r2 = dot(q, q);
    c *= 1.0 - 0.55 * smoothstep(0.16, 0.62, r2);
    c = curve(c);
    // Cool shadows, warm lights.
    let l = dot(c, vec3(0.30, 0.59, 0.11));
    c = mix(c, c * vec3(0.93, 0.96, 1.10), (1.0 - l) * 0.55);
    c = mix(vec3(l), c, 1.10);
    c = mix(c, vec3(0.75, 0.03, 0.12), f.a.x * smoothstep(0.08, 0.50, r2) * 0.85);
    c = mix(c, vec3(1.0, 0.93, 0.88), f.a.w);
    c *= 1.0 - f.a.y;
    // A little noise hides colour steps.
    let g = fract(sin(dot(in.pos.xy + f.a.z, vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
    c += g / 255.0;
    return vec4(max(c, vec3(0.0)), 1.0);
}
