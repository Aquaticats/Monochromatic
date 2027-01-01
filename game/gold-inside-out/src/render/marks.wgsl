// What a fight leaves on walls and on crystal. The pictures come from marks.rs.
// Needs `scene`, `marks`, `grain` and `smp` to be bound.
const MARKS_SIDE = 512.0;
const MARKS_FAR = 0.06;
// Width of the picture on a wall, in units.
const WALL_TILE = 26.0;

struct Struck { alb: vec3<f32>, emi: vec3<f32>, gloss: f32 };

// A wall or a roof of a building that has lost `harm` of its hull: first holes, then cracks that spread
// from them, broken edges and lamps that go out, then soot, and in the end fire behind the cracks.
// `at` is a place on it, `lamp` the same counted in lamps, `edge` how sharp a corner is here, `metal` is
// 0 for stone and 1 for sheet metal, `dim` how light walls are now, `own` makes each building different.
fn struck(was: Struck, at: vec2<f32>, lamp: vec2<f32>, edge: f32, px: f32, harm: f32, metal: f32, dim: f32, own: f32) -> Struck {
    var o = was;
    let shift = vec2(own * 0.173, own * 0.311);
    let m = textureSampleLevel(marks, smp, at / WALL_TILE + shift, 0, max(log2(px * MARKS_SIDE / WALL_TILE), 0.0));
    let g = textureSampleLevel(grain, smp, at * 0.017 + shift.yx, 0.0);
    let soft = 0.05 + px * 0.6;
    // What is under the plaster, or under the paint.
    let raw = mix(was.alb * 0.75 + vec3(0.150, 0.132, 0.128) * dim, vec3(0.40, 0.42, 0.47) * dim, metal);
    let deep = mix(vec3(0.016, 0.013, 0.020), vec3(0.020, 0.018, 0.022), metal);

    // Soot, in broad patches.
    let burnt = smoothstep(0.20, 0.95, harm);
    let soot = smoothstep(0.0, 0.2, burnt) * smoothstep(0.80 - 0.72 * burnt, 1.02 - 0.60 * burnt, g.r + (g.g - 0.5) * 0.12);
    o.alb = mix(o.alb, was.alb * 0.15 + vec3(0.012, 0.010, 0.012), soot * 0.90);
    o.gloss *= 1.0 - 0.8 * soot;

    // Holes: dark inside, raw at the rim, scorched around it.
    let come = smoothstep(m.a, m.a + 0.03, harm);
    let d = m.b * 2.0;
    let round = soft * 0.55;
    let halo = (1.0 - smoothstep(0.95, 2.0, d)) * come;
    o.alb = mix(o.alb, o.alb * 0.32, halo * 0.85);
    let rim = (1.0 - smoothstep(1.0 - round, 1.0 + round, d)) * come;
    o.alb = mix(o.alb, raw * mix(1.15, 0.42, soot), rim);
    let hole = (1.0 - smoothstep(0.62 - round, 0.62 + round, d)) * come;
    o.alb = mix(o.alb, deep, hole);

    // Cracks get longer and wider.
    let away = m.r * MARKS_FAR * WALL_TILE;
    let open = clamp((harm - m.g) * 3.2, 0.0, 1.0);
    let wide = open * mix(0.12 + 0.30 * harm, 0.08 + 0.14 * harm, metal);
    let lip = (1.0 - smoothstep(wide + 0.10, wide + 0.34 + px, away)) * step(0.001, open);
    o.alb = mix(o.alb, raw * mix(1.0, 0.45, soot), lip * 0.55);
    let crack = (1.0 - smoothstep(wide - soft * 0.4, wide + soft, away)) * step(0.001, open) * min(wide / max(px * 0.5, 0.02), 1.0);
    o.alb = mix(o.alb, deep, crack);

    // Corners break off.
    let chip = smoothstep(0.20, 0.34, edge) * smoothstep(0.0, 0.10, harm * 0.95 - 0.08 - g.g * 0.35 - m.b * 0.60);
    o.alb = mix(o.alb, raw * mix(1.15, 0.35, soot), chip);

    // Lamps go out one after the other. The next ones flicker.
    let left = hash21(floor(lamp) + own) - (harm * 1.06 - 0.03);
    let shaky = step(0.25, fract(sin(scene.view.w * 9.0 + left * 400.0) * 1.7 + scene.view.w * 1.3));
    let alive = select(select(shaky, 0.0, left < 0.0), 1.0, left > 0.05);
    o.emi *= alive * (1.0 - max(max(hole, crack), chip * 0.8));

    // Fire behind the walls, here and there.
    let hot = smoothstep(0.55, 0.95, harm);
    let beat = 0.72 + 0.28 * sin(scene.view.w * 5.0 + g.r * 40.0);
    let core = (1.0 - smoothstep(wide * 0.25, wide * 0.75 + px * 0.5, away)) * clamp((harm - m.g - 0.22) * 2.4, 0.0, 1.0) + hole * 0.55;
    o.emi += vec3(1.25, 0.21, 0.011) * core * hot * beat * smoothstep(0.70 - 0.10 * hot, 0.92 - 0.10 * hot, g.r);
    // Nearly gone: charred all over.
    o.alb *= 1.0 - 0.62 * smoothstep(0.62, 0.97, harm) * (0.75 + 0.5 * g.g);
    return o;
}

struct Split { col: vec3<f32>, glow: f32 };

// Crystal that has lost `harm` of its hull: straight cracks, and one splinter after the other goes dull.
// `q` is a place on it, `n` which way it faces, both in its own axes.
fn split(col: vec3<f32>, glow: f32, q: vec3<f32>, n: vec3<f32>, px: f32, harm: f32, own: u32) -> Split {
    var o = Split(col, glow);
    let a = abs(n);
    let p = select(select(q.yz, q.xz, a.y > a.x), q.xy, a.z > max(a.x, a.y));
    let k = 0.50;
    let m = textureSampleLevel(marks, smp, p * k + vec2(f32(own) * 0.173, f32(own) * 0.311), 1, max(log2(px * k * MARKS_SIDE), 0.0));
    // The first hit already shows.
    let h = 0.11 + 0.89 * harm;
    let away = m.r * MARKS_FAR / k;
    let open = clamp((h - m.g) * 4.0, 0.0, 1.0);
    let wide = open * (0.010 + 0.034 * harm) + px * 0.35 * step(0.001, open);
    let soft = 0.006 + px * 0.6;
    // A splinter that has come loose lets no more light through.
    let dull = smoothstep(m.b - 0.02, m.b + 0.06, h);
    let lum = dot(col, vec3(0.30, 0.55, 0.15));
    o.col = mix(o.col, (vec3(0.050, 0.045, 0.065) + lum * vec3(0.18, 0.16, 0.20)) * (1.0 - 0.45 * harm), dull * 0.95);
    o.glow *= 1.0 - 0.94 * dull;
    // Light catches the edge of a crack.
    let lip = (1.0 - smoothstep(wide + 0.004, wide + 0.034 + px, away)) * step(0.001, open);
    o.col = mix(o.col, vec3(0.78, 0.70, 0.80), lip * 0.60 * (1.0 - 0.45 * harm));
    let line = (1.0 - smoothstep(wide - soft * 0.4, wide + soft, away)) * step(0.001, open);
    o.col = mix(o.col, vec3(0.012, 0.008, 0.016), line);
    o.glow *= 1.0 - max(line, lip * 0.35);
    return o;
}
