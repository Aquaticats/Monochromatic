//! What lies on top of the picture:
//! the flight instruments,
//! the menus and the shop.
//! Everything here is drawn at full sharpness,
//! whatever size the world is drawn at.
mod hud;
mod menu;
mod pads;

use crate::input::Hand;
use crate::render::{Icons, Pic, ScreenCamera};
use bevy::prelude::*;

pub const CREAM: Color = Color::srgb(0.965, 0.925, 0.835);
pub const DIM: Color = Color::srgb(0.70, 0.655, 0.745);
pub const GOLD: Color = Color::srgb(0.965, 0.725, 0.325);
pub const TEAL: Color = Color::srgb(0.435, 0.905, 0.815);
pub const ROSE: Color = Color::srgb(1.0, 0.40, 0.53);
pub const INK: Color = Color::srgba(0.050, 0.028, 0.095, 0.82);
pub const INK_DEEP: Color = Color::srgba(0.050, 0.028, 0.095, 0.90);
pub const HAIR: Color = Color::srgba(0.965, 0.725, 0.325, 0.38);

const FONT: Handle<Font> = bevy::asset::uuid_handle!("5f0b0a54-3b8c-4b6e-9b59-1d5b0b7f1a10");

pub struct UiPlugin;
impl Plugin for UiPlugin {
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
/// Screens that
/// are touched are small,
/// so everything is bigger there.
fn fit(cam: Query<&Camera, With<ScreenCamera>>, hand: Res<Hand>, mut scale: ResMut<UiScale>, window: Query<&Window>) {
    let (Some(cam), Some(w)) = (cam.iter().next(), window.iter().next()) else { return };
    let Some(v) = &cam.viewport else { return };
    let size = v.physical_size.as_vec2() / w.scale_factor();
    let want = if *hand == Hand::Touch { (size.y / 560.0).min(size.x / 1080.0) } else { (size.y / 720.0).min(size.x / 1150.0) }.max(0.3);
    if (scale.0 - want).abs() > 0.001 {
        scale.0 = want;
    }
}

pub fn words(s: impl Into<String>, size: f32, col: Color) -> impl Bundle {
    (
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
    (n, BackgroundColor(back), BorderColor::all(HAIR))
}

pub fn icon(icons: &Icons, p: Pic, size: f32) -> impl Bundle {
    (Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() }, ImageNode::new(icons.get(p)))
}

/// A thin bar inside a pale track.
pub fn track(w: Val, h: f32) -> impl Bundle {
    (Node { height: px(h), width: w, border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.13)))
}

/// Change a text only when it differs,
/// so nothing is laid out for no reason.
pub fn write(t: &mut Mut<Text>, s: &str) {
    if t.0 != s {
        t.0 = s.to_string();
    }
}
