// Light and air, the same for the land and for the pictures.
// Needs `scene`, `shade_a`, `shade_b`, `grain` and `smp` to be bound.
fn map_uv(p: vec2<f32>, per_unit: f32, texels: f32) -> vec2<f32> {
    return vec2(((p.x + HALF_W) * per_unit + 0.5) / texels, (p.y * per_unit + 0.5) / texels);
}

fn sky(rd: vec3<f32>) -> vec3<f32> {
    let h = clamp((rd.z + 0.12) * 1.6, 0.0, 1.0);
    let c = mix(scene.low_col.rgb, scene.high_col.rgb, pow(h, 0.50));
    let s = max(dot(rd, scene.sun.xyz), 0.0);
    // The sun stands in it. The moon stays out of sight, in the water too.
    return c + scene.sun_col.rgb * (0.30 * pow(s, 6.0) + 0.6 * pow(s, 60.0)) * (1.0 - scene.sun.w);
}

// Which of the smaller copies of a map suits a spot this wide, in units.
fn copy_for(wide: f32, per_unit: f32) -> f32 { return max(log2(wide * per_unit) - scene.misc.w, 0.0); }

fn sun_reach(P: vec3<f32>, wide: f32) -> f32 {
    // Two moments of the moving light, and somewhere between them.
    let uv = map_uv(P.xy, 2.0, 1024.0);
    let lod = copy_for(wide, 2.0);
    let s = mix(textureSampleLevel(shade_a, smp, uv, lod).r, textureSampleLevel(shade_b, smp, uv, lod).r, scene.high_col.w);
    var lit = smoothstep(-0.75 - wide, 0.30, P.z - s);
    // Slow cloud shadows.
    let c = textureSampleLevel(grain, smp, P.xy * 0.0019 + vec2(scene.view.w * 0.0022, 0.0), 0.0).r;
    lit *= 0.62 + 0.38 * smoothstep(0.38, 0.56, c);
    return lit;
}

struct Lamps { soft: vec3<f32>, shine: vec3<f32> };

// What one lamp gives to a spot, before the way the spot faces counts.
fn lamp_at(l: Light, P: vec3<f32>, to: ptr<function, vec3<f32>>) -> vec3<f32> {
    let v = l.pos.xyz - P;
    let d2 = dot(v, v);
    let r2 = l.pos.w * l.pos.w;
    if d2 >= r2 { return vec3(0.0); }
    let k = 1.0 - d2 / r2;
    *to = v / sqrt(d2 + 0.01);
    var c = l.col.rgb * k * k;
    if l.way.w > 0.0 { c *= smoothstep(l.way.w, mix(l.way.w, 1.0, 0.75), -dot(*to, l.way.xyz)); }
    return c;
}

// Every lamp that reaches this spot: soft light, and the shine of it on something smooth.
fn lamps(P: vec3<f32>, n: vec3<f32>, v: vec3<f32>, sharp: f32) -> Lamps {
    var sum = Lamps(vec3(0.0), vec3(0.0));
    let cell = vec2<i32>(floor((P.xy - scene.grid.xy) / LAND_CELL));
    if any(cell < vec2(0)) || any(cell >= LAND_GRID) { return sum; }
    let near = scene.near[cell.y * LAND_GRID.x + cell.x];
    for (var w = 0; w < 4; w++) {
        var bits = near[w];
        while bits != 0u {
            let i = firstTrailingBit(bits);
            bits &= bits - 1u;
            var to = vec3(0.0, 0.0, 1.0);
            let c = lamp_at(scene.lights[u32(w) * 32u + i], P, &to);
            sum.soft += c * (0.35 + 0.65 * max(dot(n, to), 0.0));
            sum.shine += c * pow(max(dot(n, normalize(to + v)), 0.0), sharp);
        }
    }
    return sum;
}

fn add_air(c: vec3<f32>, P: vec3<f32>, rd: vec3<f32>, dist: f32) -> vec3<f32> {
    let far = 1.0 - exp(-max(dist - scene.fog_col.w, 0.0) / scene.misc.y);
    // Mist lies in the low places.
    let low = exp(-max(P.z - WATER, 0.0) / 7.0);
    let drift = textureSampleLevel(grain, smp, P.xy * 0.0042 + vec2(scene.view.w * 0.004, scene.view.w * 0.0016), 0.0).r;
    let mist = low * smoothstep(150.0, 380.0, dist) * smoothstep(0.40, 0.75, drift) * 0.42;
    let s = max(dot(rd, scene.sun.xyz), 0.0);
    let col = scene.fog_col.rgb * (1.0 + 0.6 * s);
    return mix(c, col, clamp(far + mist * (1.0 - far), 0.0, 1.0));
}
