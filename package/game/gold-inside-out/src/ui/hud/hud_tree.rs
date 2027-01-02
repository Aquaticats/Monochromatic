//! The startup system that spawns the whole HUD hierarchy.
//!
//! What:
//!     `hud_tree.rs` holds `build`,
//!     which makes the root node,
//!     two plane cards with their pictures,
//!     gauges and texts,
//!     the spares plate,
//!     the side view with its terrain columns and speed bar,
//!     the gold and wreck panel,
//!     the valley map with its building symbols,
//!     enemy dots and plane icons,
//!     and the news and advice plates.
//! Why:
//!     Every instrument exists once in the UI tree,
//!     so the update systems only change values each frame,
//!     and the map picture is added to the image assets and referenced by its handle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function build(commands, icons, terrain, stage, images): void {
//!   commands.spawn(HudRoot).withChildren(...);
//! }
//! ```

/// What:
///     `use super::*;` brings three names from the parent `src/ui/hud.rs`:
///     `HudRoot`,
///     `Word` and `plate`.
/// Why:
///     `build` marks the root with `HudRoot`,
///     labels each changing text with `Word`,
///     and wraps every panel in `plate`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HudRoot, Word, plate } from './index';
/// ```
use super::*;

/// What:
///     `build` is the startup system that creates the whole HUD hierarchy.
///     It makes the root node,
///     two plane cards with their pictures,
///     gauges and texts,
///     the spares plate,
///     the side view with its terrain columns and speed bar,
///     the gold and wreck panel,
///     the valley map with its building symbols,
///     enemy dots and plane icons,
///     and the news and advice plates.
///     The lead plane card is 268 pixels wide with a 58 pixel picture,
///     and the second card is 226 pixels wide with a 42 pixel picture.
/// Why:
///     Every instrument exists once in the UI tree,
///     so the update systems only change values each frame.
///     The map picture is added to the image assets and referenced by its handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(commands: Commands, icons: Icons, terrain: Terrain, stage: Stage, images: Assets<Image>): void {
///   commands.spawn(HudRoot).withChildren(...);
/// }
/// ```
pub(super) fn build(mut commands: Commands, icons: Res<Icons>, terrain: Res<Terrain>, stage: Res<crate::game::Stage>, mut images: ResMut<Assets<Image>>) {
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((HudRoot, Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|root| {
        // Your planes.
        root.spawn((AirOnly, Node { left: px(20), top: px(18), flex_direction: FlexDirection::Column, row_gap: px(8), ..abs.clone() })).with_children(|planes| {
            for i in 0..2 {
                let big = i == 0;
                planes.spawn((Card(i), plate(Node { width: px(if big { 268 } else { 226 }), padding: UiRect::axes(px(10), px(7)), column_gap: px(10), align_items: AlignItems::Center, ..default() }, INK))).with_children(|card| {
                    card.spawn((CardIcon(i), icon(&icons, Pic::Kestrel, if big { 58.0 } else { 42.0 })));
                    card.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: px(4), ..default() }).with_children(|card_lines| {
                        card_lines.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }).with_children(|name_row| {
                            name_row.spawn((Word::Name(i), words("Kestrel", if big { 19.0 } else { 15.0 }, CREAM)));
                            if big {
                                name_row.spawn((Word::Weapon(i), words("", 12.0, DIM)));
                            } else {
                                name_row.spawn((Word::Key, words("", 12.0, TEAL)));
                            }
                        });
                        card_lines.spawn(track(percent(100), if big { 9.0 } else { 6.0 })).with_children(|hull_track| {
                            hull_track.spawn((Bar::Hull(i), Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(TEAL)));
                        });
                        // Fuel and shots, side by side, and the bombs left.
                        let small = if big { 12.0 } else { 11.0 };
                        card_lines.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|gauges| {
                            for (k, name) in ["Fuel", "Shots"].iter().enumerate() {
                                let mut half = gauges.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(2), ..default() });
                                if k == 1 {
                                    half.insert(ShotsOf(i));
                                }
                                half.with_children(|column| {
                                    column.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|column_head| {
                                        column_head.spawn(words(*name, small, DIM));
                                        if k == 1 {
                                            column_head.spawn((Word::Ammo(i), words("", small, CREAM)));
                                        }
                                    });
                                    column.spawn(track(percent(100), if big { 5.0 } else { 4.0 })).with_children(|column_bar| {
                                        column_bar.spawn((if k == 0 { Bar::Fuel(i) } else { Bar::Ammo(i) }, Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(GOLD)));
                                    });
                                });
                            }
                            gauges.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(0), min_width: px(if big { 38 } else { 34 }), ..default() }).with_children(|bombs| {
                                bombs.spawn(words("Bombs", small, DIM));
                                bombs.spawn((Word::Bombs(i), words("", small + 1.0, CREAM)));
                            });
                        });
                    });
                });
            }
            // Planes that wait on the ground.
            planes.spawn((SparesPlate, plate(Node { padding: UiRect::axes(px(10), px(3)), column_gap: px(6), align_items: AlignItems::Center, display: Display::None, ..default() }, INK))).with_children(|spares| {
                spares.spawn((Word::Spares, words("Spares", 13.0, DIM)));
                for k in 0..crate::game::shop::MOST_SPARES {
                    spares.spawn((SpareIcon(k), icon(&icons, Pic::Kestrel, 24.0)));
                }
            });
            // The way ahead from the side, with speed and height.
            planes.spawn(plate(Node { flex_direction: FlexDirection::Column, padding: UiRect::all(px(8)), row_gap: px(5), ..default() }, INK)).with_children(|side_view| {
                side_view.spawn(Node { justify_content: JustifyContent::SpaceBetween, width: px(SIDE_W), ..default() }).with_children(|side_head| {
                    side_head.spawn((Word::Height, words("", 14.0, CREAM)));
                    side_head.spawn((Word::Speed, words("", 14.0, CREAM)));
                });
                side_view.spawn((Node { width: px(SIDE_W), height: px(SIDE_H), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.30, 0.22, 0.52, 0.30)))).with_children(|side_body| {
                    for i in 0..COLUMNS {
                        let w = SIDE_W / COLUMNS as f32;
                        side_body.spawn((Column(i), Node { left: px(i as f32 * w), bottom: px(0), width: px(w + 0.3), height: px(4), ..abs.clone() }, BackgroundColor(DIM)));
                    }
                    let x = -SIDE_FROM / (SIDE_TO - SIDE_FROM) * SIDE_W;
                    side_body.spawn((LevelLine, Node { left: px(x - 5.0), bottom: px(20), width: px(SIDE_W - x + 5.0), height: px(1), ..abs.clone() }, BackgroundColor(Color::srgba(0.435, 0.905, 0.815, 0.65)))).with_children(|level_line| {
                        level_line.spawn((Node { left: px(0), top: px(-2.5), width: px(11), height: px(5), border_radius: BorderRadius { top_right: px(4).into(), bottom_right: px(2).into(), top_left: px(1).into(), bottom_left: px(1).into() }, ..abs.clone() }, BackgroundColor(CREAM)));
                    });
                });
                side_view.spawn((Node { width: px(SIDE_W), height: px(5), border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.13)))).with_children(|speed_track| {
                    speed_track.spawn((SpeedBar, Node { height: percent(100), ..abs.clone() }, BackgroundColor(GOLD)));
                });
            });
        });

        // Gold and buildings.
        root.spawn((AirOnly, Node { right: px(92), top: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(6), ..abs.clone() })).with_children(|gold_panel| {
            gold_panel.spawn(Node { align_items: AlignItems::Center, column_gap: px(7), ..default() }).with_children(|gold_row| {
                gold_row.spawn(icon(&icons, Pic::Coin, 28.0));
                gold_row.spawn((Word::Gold, words("0", 27.0, GOLD)));
            });
            gold_panel.spawn((Word::Wrecks, words("", 14.0, CREAM)));
            gold_panel.spawn((Node { height: px(5), width: px(150), border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)))).with_children(|wreck_track| {
                wreck_track.spawn((WreckBar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(ROSE)));
            });
            gold_panel.spawn((Word::Pads, words("", 14.0, CREAM)));
        });

        // The valley from above.
        let map = images.add(valley_picture(&terrain, &stage.0));
        root.spawn(plate(Node { right: px(20), top: px(18), width: px(MAP_WIDE + 2.0), height: px(MAP_TALL + 2.0), ..abs.clone() }, INK)).with_children(|map_plate| {
            map_plate.spawn((ValleyMap, Node { width: percent(100), height: percent(100), ..abs.clone() }, ImageNode::new(map)));
            for (i, s) in terrain.sites.iter().enumerate() {
                let pad = s.kind == Built::Pad;
                if !pad && !t::site_stats(s.kind).goal {
                    continue;
                }
                let at = on_map(s.pos, &stage.0);
                let works = s.kind.factory();
                let r = if pad { 9.0 } else if works { 8.0 } else { 6.0 };
                map_plate.spawn((
                    SiteMark(i),
                    Node { left: px(at.x - r * 0.5), top: px(at.y - r * 0.5), width: px(r), height: px(r), border: UiRect::all(px(if pad { 2 } else { 1 })), border_radius: if pad { BorderRadius::MAX } else { BorderRadius::ZERO }, ..abs.clone() },
                    UiTransform::from_rotation(Rot2::degrees(if pad || works { 0.0 } else { 45.0 })),
                    BackgroundColor(if pad { Color::NONE } else if works { WORKS } else { ROSE }),
                    BorderColor::all(if pad { GOLD } else { Color::srgba(0.1, 0.0, 0.1, 0.8) }),
                ));
            }
            // The machines that are after you.
            for i in 0..FOE_MARKS {
                map_plate.spawn((FoeMark(i), Node { width: px(3), height: px(3), display: Display::None, ..abs.clone() }, BackgroundColor(Color::srgb(1.0, 0.86, 0.78))));
            }
            for i in (0..2).rev() {
                map_plate.spawn((PlaneMark(i), icon(&icons, Pic::Kestrel, 24.0)));
            }
        });

        // News and advice.
        root.spawn((Lines::News, Node { width: percent(100), top: px(14), justify_content: JustifyContent::Center, ..abs.clone() })).with_children(|news| {
            news.spawn((NewsPlate, Visibility::Hidden, Node { padding: UiRect::axes(px(22), px(9)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK))).with_children(|news_plate| {
                news_plate.spawn((Word::News, words("", 23.0, CREAM)));
            });
        });
        root.spawn((Lines::Tip, Node { width: percent(100), bottom: px(8), justify_content: JustifyContent::Center, ..abs.clone() })).with_children(|tip| {
            tip.spawn((TipPlate, Visibility::Hidden, Node { padding: UiRect::axes(px(14), px(4)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK))).with_children(|tip_plate| {
                tip_plate.spawn((Word::Tip, words("", 15.0, CREAM)));
            });
        });
    });
}
