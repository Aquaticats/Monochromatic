//! The side view:
//! the ground ahead,
//! the height line and the speed bar.
//!
//! What:
//!     `side_view.rs` holds the six numbers that place and size the side view
//!     and `side_view`,
//!     which samples the ground ahead of the lead plane into columns
//!     and moves the height line and speed bar.
//! Why:
//!     The side view lets the player judge a climb or dive over ridges and water without looking away from the plane.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const SIDE_FROM = -26; const SIDE_TO = 190; const SIDE_W = 250; const SIDE_H = 78;
//! const SIDE_TOP = 62; const COLUMNS = 78;
//! function sideView(planes, terrain, scroll, columns, line, bar, text): void;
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
///     `SIDE_FROM` is how far behind the plane,
///     in game units,
///     the side view starts.
/// Why:
///     It lets the plane's own height line stand a little in from the left edge of the side view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_FROM = -26.0;
/// ```
pub(super) const SIDE_FROM: f32 = -26.0;
/// What:
///     `SIDE_TO` is how far ahead of the plane,
///     in game units,
///     the side view reaches.
/// Why:
///     The side view shows the ground the plane is about to meet,
///     far enough ahead to plan a climb or dive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_TO = 190.0;
/// ```
pub(super) const SIDE_TO: f32 = 190.0;
/// What:
///     `SIDE_W` is the width of the side view box in pixels.
/// Why:
///     The side view panel and its contents share one width so the height numbers sit over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_W = 250.0;
/// ```
pub(super) const SIDE_W: f32 = 250.0;
/// What:
///     `SIDE_H` is the height of the ground area of the side view in pixels.
/// Why:
///     Ground heights are mapped into this height so the profile fits the panel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_H = 78.0;
/// ```
pub(super) const SIDE_H: f32 = 78.0;
/// What:
///     `SIDE_TOP` is the height in game units that fills the side view from bottom to top.
/// Why:
///     It is a little higher than the highest a plane can fly,
///     so the top of the side view still has room over a plane at the ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDE_TOP = 62.0;
/// ```
pub(super) const SIDE_TOP: f32 = 62.0;
/// What:
///     `COLUMNS` is the number of terrain columns drawn across the side view.
/// Why:
///     One narrow bar per column can follow the ground profile closely enough without drawing a curve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COLUMNS = 78;
/// ```
pub(super) const COLUMNS: usize = 78;

/// What:
///     `side_view` draws the ground profile ahead of the lead plane and its height markers.
///     Each of the `COLUMNS` columns samples the ground along the way from `SIDE_FROM` behind to `SIDE_TO` ahead,
///     and takes the highest ground across the wing span from 6 units left to 6 units right of the plane.
///     Ground is rose when it comes within 1 unit of the plane's height at least 4 units ahead while flying,
///     blue at water height plus 0.02 units,
///     and purple on dry land.
///     Bars have a minimum height of 3 pixels,
///     and heights map through `SIDE_TOP` to the box height.
///     The level line shows the plane's height,
///     the speed bar grows right of zero for forward flight and left for tail-first flight,
///     adding 0.8 percent width so it stays visible at zero,
///     and the text shows height over the ground and speed rounded to whole units.
/// Why:
///     The side view lets the player judge a climb or dive over ridges and water without looking away from the plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sideView(planes, terrain, scroll, columns, line, bar, text): void {
///   // for each column sample terrain, set height and colour; move level line and speed bar; write height and speed.
/// }
/// ```
#[allow(clippy::type_complexity)]
pub(super) fn side_view(
    planes: Query<(Entity, &Plane, &Body)>,
    terrain: Res<Terrain>,
    scroll: Res<Scroll>,
    mut columns: Query<(&Column, &mut Node, &mut BackgroundColor), (Without<LevelLine>, Without<SpeedBar>)>,
    mut line: Query<&mut Node, (With<LevelLine>, Without<Column>, Without<SpeedBar>)>,
    mut bar: Query<&mut Node, (With<SpeedBar>, Without<Column>, Without<LevelLine>)>,
    mut text: Query<(&Word, &mut Text)>,
) {
    let list = sorted(planes.iter());
    let Some((_, p, b)) = list.first() else { return };
    let tall = |z: f32| (z / SIDE_TOP * SIDE_H).clamp(0.0, SIDE_H - 2.0);
    for (c, mut n, mut col) in &mut columns {
        let y = b.pos.y + SIDE_FROM + (SIDE_TO - SIDE_FROM) * (c.0 as f32 + 0.5) / COLUMNS as f32;
        // What the whole wing would meet.
        let z = [-6.0, -3.0, 0.0, 3.0, 6.0].iter().map(|dx| terrain.surface(Vec2::new(b.pos.x + dx, y))).fold(0.0, f32::max);
        n.height = px(tall(z).max(3.0));
        col.0 = if z + 1.0 > b.pos.z && y > b.pos.y + 4.0 && p.flying() {
            ROSE
        } else if z <= WATER + 0.02 {
            Color::srgb(0.25, 0.50, 0.68)
        } else {
            Color::srgb(0.56, 0.49, 0.70)
        };
    }
    for mut n in &mut line {
        n.bottom = px(tall(b.pos.z));
    }
    // Forward to the right of the mark, backward to the left.
    let zero = -t::SPEED_MIN / (t::SPEED_MAX - t::SPEED_MIN);
    let k = scroll.speed / (t::SPEED_MAX - t::SPEED_MIN);
    for mut n in &mut bar {
        n.left = percent((zero + k.min(0.0)) * 100.0);
        n.width = percent(k.abs() * 100.0 + 0.8);
    }
    let room = (b.pos.z - terrain.surface(b.pos.truncate())).max(0.0);
    for (w, mut t) in &mut text {
        match w {
            Word::Height => write(&mut t, &format!("Height {:.0}", room)),
            Word::Speed => write(&mut t, &format!("Speed {:.0}", scroll.speed).replace('-', "\u{2212}")),
            _ => {}
        }
    }
}
