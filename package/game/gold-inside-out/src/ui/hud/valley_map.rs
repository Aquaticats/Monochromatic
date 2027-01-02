//! The valley map from above and the dots that move on it.
//!
//! What:
//!     `valley_map.rs` holds the map size constants,
//!     `on_map`,
//!     which projects a valley place onto the map,
//!     `valley_picture`,
//!     which draws the height map into a small texture,
//!     `valley`,
//!     which recolours building symbols and moves your plane icons,
//!     and `foe_marks`,
//!     which moves the enemy dots every sixth rendered frame.
//! Why:
//!     The map gives the whole valley at a glance,
//!     shows which pads are left and where the planes and moving enemies are,
//!     without spawning a node for each enemy or spending work on every frame.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const MAP_WIDE = 46; const MAP_TALL = 310;
//! function onMap(p, level): Vec2;
//! function valleyPicture(terrain, level): Image;
//! function valley(planes, sites, terrain, stage, icons, marks, mine): void;
//! function foeMarks(stage, foes, marks, frame): void;
//! ```

/// What:
///     `use super::*;` brings every name that `src/ui/hud.rs` holds or imports:
///     the parent `ui` module's colours and `words`,
///     `plate`,
///     `icon`,
///     `track` and `write` helpers,
///     the names it takes from `crate::game`,
///     `crate::tuning` and `crate::world`,
///     Bevy's prelude,
///     and the HUD node types and sibling parts that `hud.rs` passes on.
/// Why:
///     This file needs no import list of its own;
///     the parent already names every type and helper the instruments share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // See the import block at the top of src/ui/hud.rs.
/// ```
use super::*;

/// What:
///     `MAP_WIDE` is the width of the valley map on the HUD in pixels.
/// Why:
///     The map plate and the map picture share this width,
///     and the map picture is drawn twice as wide in image pixels for sharpness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAP_WIDE = 46.0;
/// ```
pub(super) const MAP_WIDE: f32 = 46.0;
/// What:
///     `MAP_TALL` is the height of the valley map on the HUD in pixels.
/// Why:
///     The map plate and the map picture share this height,
///     and the map picture is drawn twice as tall in image pixels for sharpness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAP_TALL = 310.0;
/// ```
pub(super) const MAP_TALL: f32 = 310.0;

/// What:
///     `on_map` turns a place in the valley into a pixel position on the HUD map.
///     The x coordinate runs from -62 to 62 game units across the map width,
///     and the y coordinate runs from the level start at the bottom to the level end at the top.
/// Why:
///     Building symbols,
///     plane icons and enemy dots all use this projection,
///     so they line up on the map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onMap(p: Vec2, level: Level): Vec2 {
///   const x = (p.x / 62 * 0.5 + 0.5) * MAP_WIDE;
///   const y = (1 - (p.y - level.start) / (level.end - level.start)) * MAP_TALL;
///   return new Vec2(x, y);
/// }
/// ```
pub(super) fn on_map(p: Vec2, level: &crate::world::level::Level) -> Vec2 {
    Vec2::new((p.x / 62.0 * 0.5 + 0.5) * MAP_WIDE, (1.0 - (p.y - level.start) / (level.end - level.start)) * MAP_TALL)
}

/// What:
///     A small picture of the whole valley,
///     start at the bottom.
///     `valley_picture` samples the height map into an RGBA image twice the pixel size of its HUD slot:
///     one sample per image pixel,
///     with x from -62 to 62 game units and y from the level start to the level end.
///     Each sample takes the terrain colour,
///     works out a surface normal from heights 1.5 units to the east and north,
///     and shades it with 0.35 ambient light plus 0.95 times the sun's share.
///     Water within 0.01 units of the water level is blue,
///     land is dimmed to 0.80 of its colour,
///     and the alpha is opaque.
/// Why:
///     The map shows the valley's shape and buildings at a glance,
///     and shading makes the ridges stand out without drawing a second terrain mesh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valleyPicture(terrain: Terrain, level: Level): Image {
///   // for each pixel: sample height, normal, sun light and colour, then return Image RGBA8.
/// }
/// ```
pub(super) fn valley_picture(terrain: &Terrain, level: &crate::world::level::Level) -> Image {
    let (w, h) = (MAP_WIDE as usize * 2, MAP_TALL as usize * 2);
    let mut px = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        for i in 0..w {
            let x = (i as f32 + 0.5) / w as f32 * 124.0 - 62.0;
            let y = level.start + (1.0 - (j as f32 + 0.5) / h as f32) * (level.end - level.start);
            let (mx, my) = (((x + 256.0) * 4.0) as usize, (y * 4.0) as usize);
            let c = terrain.col[(my / 2).min(terrain.rows / 2 - 1) * (MAP_W / 2) + mx / 2];
            let z = terrain.surface(Vec2::new(x, y));
            let (dx, dy) = (terrain.surface(Vec2::new(x + 1.5, y)) - z, terrain.surface(Vec2::new(x, y + 1.5)) - z);
            let n = Vec3::new(-dx, -dy, 1.5).normalize();
            let l = 0.35 + 0.95 * n.dot(SUN.normalize()).max(0.0);
            let col = if z <= WATER + 0.01 { Vec3::new(0.16, 0.33, 0.50) } else { Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0 * l };
            for v in [col.x, col.y, col.z] {
                px.push((v * 0.80 * 255.0).clamp(0.0, 255.0) as u8);
            }
            px.push(255);
        }
    }
    Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// What:
///     `valley` refreshes the valley map's building symbols and your plane icons.
///     An open pad is a gold ring,
///     a pad that holds your plane is teal,
///     and a used pad is dim.
///     A standing factory is orange `WORKS`,
///     a standing goal building is rose,
///     and a fallen building is dark.
///     A plane icon is 24 pixels for the plane you fly and 18 pixels for the other,
///     is placed by `on_map`,
///     may hang up to 4 pixels past the map's top or bottom,
///     and uses the plane kind's top view picture.
/// Why:
///     The map gives the whole valley at a glance and shows which pads are left and where the planes are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valley(planes, sites, terrain, stage, icons, marks, mine): void {
///   // recolour site symbols from Sites and move plane icons with on_map.
/// }
/// ```
#[allow(clippy::type_complexity)]
pub(super) fn valley(
    planes: Query<(Entity, &Plane, &Body)>,
    sites: Res<Sites>,
    terrain: Res<Terrain>,
    stage: Res<crate::game::Stage>,
    icons: Res<Icons>,
    mut marks: Query<(&SiteMark, &mut BackgroundColor, &mut BorderColor)>,
    mut mine: Query<(&PlaneMark, &mut Node, &mut ImageNode)>,
) {
    for (m, mut back, mut edge) in &mut marks {
        let s = &sites.list[m.0];
        if terrain.sites[m.0].kind == Built::Pad {
            // Open ones are rings of gold. Yours is filled while a plane stands on it, and dim after that.
            let dim = Color::srgba(0.16, 0.12, 0.20, 0.85);
            edge.set_if_neq(BorderColor::all(if s.used { dim } else if s.mine { TEAL } else { GOLD }));
            back.set_if_neq(BackgroundColor(if s.used { dim } else if s.mine { TEAL.with_alpha(0.6) } else { Color::NONE }));
        } else {
            back.set_if_neq(BackgroundColor(if sites.standing(m.0) { if terrain.sites[m.0].kind.factory() { WORKS } else { ROSE } } else { Color::srgba(0.12, 0.08, 0.16, 0.75) }));
        }
    }
    let list = sorted(planes.iter());
    for (m, mut n, mut i) in &mut mine {
        let Some((_, p, b)) = list.get(m.0) else {
            n.display = Display::None;
            continue;
        };
        let at = on_map(b.pos.truncate(), &stage.0);
        let r = if m.0 == 0 { 24.0 } else { 18.0 };
        n.display = Display::Flex;
        n.position_type = PositionType::Absolute;
        n.width = px(r);
        n.height = px(r);
        n.left = px(at.x - r * 0.5);
        n.top = px((at.y - r * 0.5).clamp(-4.0, MAP_TALL - r + 4.0));
        let h = icons.above(p.kind);
        if i.image != h {
            i.image = h;
        }
    }
}

/// What:
///     Every machine that can move,
///     as a dot.
///     `foe_marks` refreshes the map dots every sixth rendered frame from the enemy machines whose kind can move.
///     Each dot is a 3 pixel square and is kept inside the map with the same 1.5 pixel offset.
/// Why:
///     The dots follow moving enemies without spawning a new node for each one or spending work on every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foeMarks(stage, foes, marks, frame): void {
///   if (frame % 6 !== 0) return;
///   const list = [...foes].filter(([f]) => f.kind.moves()).map(([, b]) => onMap(b.pos, stage));
///   for (const [m, node] of marks) { ... }
/// }
/// ```
pub(super) fn foe_marks(stage: Res<Stage>, foes: Query<(&Foe, &Body)>, mut marks: Query<(&FoeMark, &mut Node)>, frame: Res<bevy::diagnostic::FrameCount>) {
    if frame.0 % 6 != 0 {
        return;
    }
    let list: Vec<Vec2> = foes.iter().filter(|(f, _)| f.kind.moves()).map(|(_, b)| on_map(b.pos.truncate(), &stage.0)).collect();
    for (m, mut n) in &mut marks {
        let at = list.get(m.0);
        n.display = if at.is_some() { Display::Flex } else { Display::None };
        if let Some(at) = at {
            (n.left, n.top) = (px(at.x - 1.5), px((at.y - 1.5).clamp(0.0, MAP_TALL - 3.0)));
        }
    }
}
