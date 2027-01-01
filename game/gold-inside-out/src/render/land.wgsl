// The finished ground, put under the planes and shots, together with how near it is.
@group(2) @binding(0) var land: texture_2d<f32>;

@vertex
fn vertex(@location(0) p: vec3<f32>) -> @builtin(position) vec4<f32> { return vec4(p.xy * 2.0, 0.5, 1.0); }

struct FOut { @location(0) col: vec4<f32>, @builtin(frag_depth) depth: f32 };
@fragment
fn fragment(@builtin(position) pos: vec4<f32>) -> FOut {
    let c = textureLoad(land, vec2<i32>(pos.xy), 0);
    var o: FOut;
    // Undo the squeeze of steady.wgsl.
    o.col = vec4(c.rgb / max(1.0 - max(max(c.r, c.g), c.b), 0.02), 1.0);
    o.depth = clamp(c.a, 0.0, 1.0);
    return o;
}
