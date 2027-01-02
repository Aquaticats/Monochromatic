//! What lies on top of the picture:
//! the flight instruments,
//! the menus and the shop.
//! Everything here is drawn at full sharpness,
//! whatever size the world is drawn at.
/// What:
///     `hud` draws the flight instruments over the picture during a flight:
///     your planes and their gauges,
///     the gold and wreck counts,
///     the open pads,
///     the valley map,
///     news and advice.
/// Why:
///     The player needs to read fuel,
///     hull,
///     shots,
///     bombs,
///     speed,
///     height and the state of the valley while flying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hud from './hud.ts';
/// ```
mod hud;
/// What:
///     `menu` draws the title screen,
///     the pause and result pages,
///     settings and the shop.
/// Why:
///     The player chooses planes,
///     loads and upgrades and takes off from these pages on a pad.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as menu from './menu.ts';
/// ```
mod menu;
/// What:
///     `pads` draws the on-screen stick,
///     speed lever and buttons on a touch screen.
/// Why:
///     A phone has no keyboard or mouse,
///     so the player steers and fires through these controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pads from './pads.ts';
/// ```
mod pads;

/// What:
///     `Hand` is the resource that says which controls the player is using:
///     keys and mouse,
///     a gamepad or a touch screen.
/// Why:
///     `fit` makes the interface larger only on a touch screen,
///     and the pad controls are shown only there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Hand } from '../input';
/// ```
use crate::input::Hand;
/// What:
///     Three names from the render module:
///     `Icons` maps each `Pic` name to a loaded icon texture,
///     `Pic` names the pictures the game can draw,
///     and `ScreenCamera` marks the camera that draws the interface.
/// Why:
///     `icon` looks up an icon by `Pic` in `Icons`,
///     and `fit` and `resized` measure the screen camera's viewport.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Icons, Pic, ScreenCamera } from '../render';
/// ```
use crate::render::{Icons, Pic, ScreenCamera};
/// What:
///     `bevy::prelude::*` brings the Bevy names this file and its UI modules use:
///     `App` and `Plugin` for startup,
///     `Query` and `With` to select entities,
///     `Res` and `ResMut` to read or change resources,
///     `Window` and `Camera` for the screen,
///     and the `Node` and `Text` types that make up the interface.
/// Why:
///     The interface is built from ordinary Bevy bundles and systems,
///     so a glob import keeps those names unqualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Camera, Node, Plugin, Query, Res, ResMut, Text, Window, With } from '@bevy';
/// ```
use bevy::prelude::*;

/// What:
///     `CREAM` is a pale warm cream color for the main writing on plates.
///     `Color::srgb` takes red,
///     green and blue shares from 0 to 1 in the screen's gamma-encoded color space.
/// Why:
///     Every menu and instrument uses the same cream so the interface reads as one design.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREAM = Color.srgb(0.965, 0.925, 0.835);
/// ```
pub const CREAM: Color = Color::srgb(0.965, 0.925, 0.835);
/// What:
///     `DIM` is a muted grey-lilac color for secondary writing and labels.
/// Why:
///     The player's eye goes to the cream and gold values first and reads these as supporting text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIM = Color.srgb(0.70, 0.655, 0.745);
/// ```
pub const DIM: Color = Color::srgb(0.70, 0.655, 0.745);
/// What:
///     `GOLD` is a warm gold color for gold amounts,
///     prices and highlighted values.
/// Why:
///     Gold is the game's currency and this color marks it in the shop and the flight instruments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GOLD = Color.srgb(0.965, 0.725, 0.325);
/// ```
pub const GOLD: Color = Color::srgb(0.965, 0.725, 0.325);
/// What:
///     `TEAL` is a bright cyan-teal accent color for labels and active controls.
/// Why:
///     The interface uses it for hints and for the computer control when it is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEAL = Color.srgb(0.435, 0.905, 0.815);
/// ```
pub const TEAL: Color = Color::srgb(0.435, 0.905, 0.815);
/// What:
///     `ROSE` is a pink-red warning color for bombs,
///     costs you cannot pay and danger.
/// Why:
///     The bombs button and unaffordable choices stand out in this color beside the gold and cream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROSE = Color.srgb(1.0, 0.40, 0.53);
/// ```
pub const ROSE: Color = Color::srgb(1.0, 0.40, 0.53);
/// What:
///     `INK` is a dark purple-black plate color at 0.82 alpha.
///     `Color::srgba` is the same as `srgb` plus an opacity share from 0 to 1.
/// Why:
///     Instrument plates and cards sit on it so writing stays readable over the bright valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INK = Color.srgba(0.050, 0.028, 0.095, 0.82);
/// ```
pub const INK: Color = Color::srgba(0.050, 0.028, 0.095, 0.82);
/// What:
///     `INK_DEEP` is the same dark purple-black at 0.90 alpha,
///     more opaque than `INK`.
/// Why:
///     Menu and shop plates cover more of the picture and need less of it to show through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INK_DEEP = Color.srgba(0.050, 0.028, 0.095, 0.90);
/// ```
pub const INK_DEEP: Color = Color::srgba(0.050, 0.028, 0.095, 0.90);
/// What:
///     `HAIR` is the pale gold border color at 0.38 alpha,
///     a thin hairline edge for plates and tracks.
/// Why:
///     One faint gold edge ties every plate to the same frame without competing with the writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HAIR = Color.srgba(0.965, 0.725, 0.325, 0.38);
/// ```
pub const HAIR: Color = Color::srgba(0.965, 0.725, 0.325, 0.38);

/// What:
///     `FONT` is the handle to the game's embedded font asset.
///     `Handle<Font>` is a light reference to a font in Bevy's asset store,
///     the sibling of `Handle<Image>` for textures.
///     `uuid_handle!` builds that handle from the fixed identifier `5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a10`.
/// Why:
///     The build step inserts the embedded `gold-inside-out.ttf` under this same identifier,
///     so every text maker can name the font without looking it up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FONT = { id: '5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a10' };
/// ```
const FONT: Handle<Font> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a10");

/// What:
///     `UiPlugin` is the Bevy plugin that installs the whole interface.
///     It has no fields because it only registers resources and systems.
/// Why:
///     The game adds one plugin to get the instruments,
///     the menus and the touch pads together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UiPlugin { /* install(): void */ }
/// ```
pub struct UiPlugin;
/// What:
///     The `Plugin` implementation that tells Bevy how to install `UiPlugin`.
/// Why:
///     Bevy calls `build` once when the app starts with this plugin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plugin interface: install(app: App): void
/// ```
impl Plugin for UiPlugin {
    /// What:
    ///     `build` loads the embedded font into Bevy's assets,
    ///     adds the layout system `fit` before every update,
    ///     and plugs in the `hud`,
    ///     `menu` and `pads` modules.
    /// Why:
    ///     All interface text needs the font,
    ///     and the layout must be fixed before any widget reads the screen size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// install(app: App): void {
    ///   app.assets.fonts.insert(FONT.id, Font.fromBytes(includeBytes('../../assets/fonts/gold-inside-out.ttf')));
    ///   app.addSystems(PreUpdate, fit);
    ///   hud.plug(app); menu.plug(app); pads.plug(app);
    /// }
    /// ```
    fn build(&self, app: &mut App) {
        let bytes = include_bytes!("../../assets/fonts/gold-inside-out.ttf").to_vec();
        let _ = app.world_mut().resource_mut::<Assets<Font>>().insert(FONT.id(), Font::from_bytes(bytes));
        app.add_systems(PreUpdate, fit);
        hud::plug(app);
        menu::plug(app);
        pads::plug(app);
    }
}

/// Lay everything out as if the picture were 720 high,
/// or 1150 wide if that is tighter.
/// Screens that are touched are small,
/// so everything is bigger there.
fn fit(cam: Query<&Camera, With<ScreenCamera>>, hand: Res<Hand>, mut scale: ResMut<UiScale>, window: Query<&Window>) {
    let (Some(camera), Some(w)) = (cam.iter().next(), window.iter().next()) else { return };
    let Some(v) = &camera.viewport else { return };
    let size = v.physical_size.as_vec2() / w.scale_factor();
    let want = if *hand == Hand::Touch { (size.y / 560.0).min(size.x / 1080.0) } else { (size.y / 720.0).min(size.x / 1150.0) }.max(0.3);
    if (scale.0 - want).abs() > 0.001 {
        scale.0 = want;
    }
}

/// What:
///     `words(s, size, col)` builds the Bevy bundle for one piece of interface text.
///     `s` is anything that converts into an owned `String`,
///     the owned text sibling of a borrowed `&str`.
///     `size` is the font height in interface pixels,
///     `col` is the text color,
///     and the returned bundle also carries the game font,
///     left justification with word-boundary line breaks,
///     and a small dark shadow below the letters.
/// Why:
///     Every label in the game is made by this one function,
///     so all text shares the font and the same shadow that keeps it readable over the valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function words(s: string, size: number, col: Color): Bundle {
///   return [Text(s), TextFont(FONT, size), TextColor(col), TextLayout('left', 'word'), TextShadow([0, 1.5], dark)];
/// }
/// ```
pub fn words(s: impl Into<String>, size: f32, col: Color) -> impl Bundle {
    return (
        Text::new(s),
        TextFont { font: FONT.into(), font_size: FontSize::Px(size), ..default() },
        TextColor(col),
        TextLayout::new(Justify::Left, LineBreak::WordBoundary),
        TextShadow { offset: Vec2::new(0.0, 1.5), color: Color::srgba(0.02, 0.0, 0.06, 0.75) },
    )
}

/// A dark plate with a thin gold edge.
pub fn plate(mut n: Node, back: Color) -> impl Bundle {
    n.border = UiRect::all(px(1));
    n.border_radius = BorderRadius::all(px(4));
    return (n, BackgroundColor(back), BorderColor::all(HAIR))
}

/// What:
///     `icon(icons, p, size)` builds a square image node of `size` interface pixels showing the picture `p`.
///     `icons` is the loaded icon set,
///     `p` is the `Pic` name to show,
///     and `flex_shrink: 0.0` keeps the row from squeezing the picture narrower than `size`.
/// Why:
///     Cards and menus show coins,
///     planes and gear beside their text,
///     and the picture must keep its square shape in a flex row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function icon(icons: Icons, p: Pic, size: number): Bundle {
///   return [Node({ width: size, height: size, flexShrink: 0 }), ImageNode(icons.get(p))];
/// }
/// ```
pub fn icon(icons: &Icons, p: Pic, size: f32) -> impl Bundle {
    return (Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() }, ImageNode::new(icons.get(p)))
}

/// A thin bar inside a pale track.
pub fn track(w: Val, h: f32) -> impl Bundle {
    return (Node { height: px(h), width: w, border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.13)))
}

/// Change a text only when it differs,
/// so nothing is laid out for no reason.
pub fn write(t: &mut Mut<Text>, s: &str) {
    if t.0 != s {
        t.0 = s.to_string();
    }
}
