//! Building the menu nodes,
//! the scroll thumb and the picked row.
//!
//! What:
//!     `drawing_pages.rs` holds `build`,
//!     which spawns the nodes of a new sheet,
//!     `thumb`,
//!     which places and shows the small scroll bar beside a sliding list,
//!     and `paint`,
//!     which lights the background and edge of the picked row.
//! Why:
//!     Every page is drawn from its `Sheet` alone,
//!     so a change of page or state needs no other drawing code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function build(commands, desk, icons, hand, q, full, byItself, wallet, up, goals, tally, hangar, sites, terrain, planes, old): void;
//! function thumb(list, thumbs, panels): void;
//! function paint(desk, rows): void;
//! ```
/// What:
///     `use super::*;` brings three names from the parent `src/ui/menu.rs`:
///     `Sheet`,
///     `sheet_of` and `plate`.
/// Why:
///     `build` draws the new `Sheet` from `sheet_of`,
///     wrapping each panel in `plate`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sheet, plate, sheet_of } from './index';
/// ```
use super::*;

/// What:
///     `fn build(...)` rebuilds the menu page nodes when the sheet changed since the last frame.
///     It keeps the picked row on the same action when the list changes,
///     despawns the old `MenuRoot` nodes,
///     and spawns the new panel:
///     title,
///     line,
///     facts,
///     rows,
///     bars,
///     steps,
///     pictures,
///     prices and the scroll thumb,
///     at touch or desktop sizes.
/// Why:
///     The page you see is a picture of `Sheet`,
///     so it changes only when the sheet does and never drifts from the game state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(commands, desk, icons, hand, q, full, byItself, wallet, up, goals, tally, hangar, sites, terrain, planes, old): void;
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn build(
    mut commands: Commands,
    mut desk: ResMut<Desk>,
    icons: Res<Icons>,
    hand: Res<Hand>,
    q: Res<Quality>,
    (full, by_itself): (Res<Full>, Res<Auto>),
    wallet: Res<Wallet>,
    up: Res<Upgrades>,
    goals: Res<Goals>,
    (tally, hangar): (Res<Tally>, Res<Hangar>),
    (sites, terrain): (Res<crate::game::sites::Sites>, Res<crate::world::terrain::Terrain>),
    planes: Query<(Entity, &Plane, &Body)>,
    old: Query<Entity, With<MenuRoot>>,
) {
    let mut list: Vec<_> = planes.iter().map(|(e, p, b)| return (e, p.clone(), b.pos)).collect();
    list.sort_by_key(|x| return x.0);
    list.retain(|x| return x.1.status != Status::Lost);
    let now = desk.pages.last().map(|&p| return sheet_of(p, *hand, &q, &full, &by_itself, &wallet, &up, &goals, &tally, &hangar, &list, &desk.plan, sites.open_pads(&terrain)));
    if now == desk.sheet {
        return;
    }
    if now.as_ref().map(|s| return s.page) != desk.sheet.as_ref().map(|s| return s.page) {
        desk.slid = 0.0;
    }
    // Keep the same row picked when the list changes under it.
    if let Some(s) = &now {
        let was = desk.sheet.as_ref().filter(|o| return o.page == s.page).and_then(|o| return o.rows.get(desk.pick)).map(|r| return r.act);
        let found = was.and_then(|a| return s.rows.iter().position(|r| return r.act == a));
        let back = desk.from.take().and_then(|p| return s.rows.iter().position(|r| return r.act == Act::Open(p)));
        desk.pick = match back.or(found) {
            Some(i) => i,
            None if desk.pick < s.rows.len() && was.is_some() => desk.pick,
            None if s.page == Page::Shop => s.rows.len() - 1,
            None => 0,
        };
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    desk.sheet = now.clone();
    let Some(s) = now else { return };
    let title = s.page == Page::Title;
    let shop = matches!(s.page, Page::Shop | Page::Gear | Page::Planes | Page::Gold | Page::Weapon(_));
    let big = s.touch;
    let wide = match s.page {
        Page::Title => 380.0,
        Page::Keys if big => 860.0,
        Page::Keys => 640.0,
        Page::Settings if big => 640.0,
        Page::Settings => 520.0,
        _ if big && shop => 660.0,
        _ if big => 560.0,
        _ => 440.0,
    };
    // Letters and rows, a little or a lot bigger under a finger.
    let size = |v: f32| if big { return v * 1.12 } else { return v };
    let high = |mouse: f32, finger: f32| return px(if big { finger } else { mouse });
    commands
        .spawn((
            MenuRoot,
            GlobalZIndex(5),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: match s.side {
                    Side::Left => JustifyContent::Start,
                    Side::Middle => JustifyContent::Center,
                    Side::Right => JustifyContent::End,
                },
                padding: if title { UiRect::left(px(84)) } else { UiRect::axes(px(if s.side == Side::Right { 96 } else { 40 }), px(0)) },
                ..default()
            },
            BackgroundColor(if s.side == Side::Middle { Color::srgba(0.03, 0.015, 0.07, 0.50) } else { Color::NONE }),
        ))
        .with_children(|menu| {
            if title {
                // A soft dark edge keeps the words readable over the bright land.
                menu.spawn((
                    Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: px(760), height: percent(100), ..default() },
                    BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::percent(Color::srgba(0.045, 0.02, 0.10, 0.86), 0.0), ColorStop::percent(Color::srgba(0.045, 0.02, 0.10, 0.60), 45.0), ColorStop::percent(Color::srgba(0.045, 0.02, 0.10, 0.0), 100.0)])),
                ));
            }
            let mut n = Node { flex_direction: FlexDirection::Column, width: px(wide), max_height: if big { percent(96) } else { auto() }, ..default() };
            if !title {
                n.padding = UiRect::axes(px(18), px(16));
            }
            let mut b = if title { menu.spawn(n) } else { menu.spawn(plate(n, INK_DEEP)) };
            b.with_children(|panel| {
                panel.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::left(px(if title { 0 } else { 12 })), ..default() }).with_children(|header| {
                    let mut t = header.spawn(words(&s.title, if title { 92.0 } else { 27.0 }, if title { CREAM } else { GOLD }));
                    if title {
                        t.insert((LetterSpacing::Px(6.0), TextLayout::new(Justify::Left, LineBreak::NoWrap)));
                    }
                    if shop {
                        header.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|purse| {
                            purse.spawn(icon(&icons, Pic::Coin, 24.0));
                            purse.spawn(words(wallet.gold.to_string(), 22.0, GOLD));
                        });
                    }
                });
                if !s.line.is_empty() {
                    panel.spawn((Node { margin: UiRect { left: px(if title { 4 } else { 12 }), top: px(if title { 0 } else { 3 }), bottom: px(if title { 34 } else { 10 }), ..default() }, ..default() }, words(&s.line, if title { 18.0 } else { 14.0 }, if title { TEAL } else { DIM })));
                } else {
                    panel.spawn(Node { height: px(10), ..default() });
                }
                for (i, f) in s.facts.iter().enumerate() {
                    let head = s.page == Page::Keys && !big && i == 0;
                    let three = s.page == Page::Keys;
                    panel.spawn(Node { padding: UiRect::axes(px(12), px(if head { 2 } else { 4 })), justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|fact| {
                        for (k, w) in f.iter().enumerate() {
                            if w.is_empty() && !three {
                                continue;
                            }
                            let col = if head { DIM } else if k == 0 { CREAM } else { GOLD };
                            if three && big && k == 2 {
                                continue;
                            }
                            fact.spawn(Node { width: if three && big { percent(if k == 0 { 27 } else { 73 }) } else if three { percent(33) } else { auto() }, ..default() }).with_children(|cell| {
                                cell.spawn(words(w, if head { 13.0 } else { 17.0 }, col));
                            });
                        }
                    });
                }
                if !s.foot.is_empty() {
                    panel.spawn((Node { margin: UiRect::new(px(12), px(12), px(8), px(4)), ..default() }, words(&s.foot, 14.0, DIM)));
                }
                if !s.facts.is_empty() {
                    panel.spawn(Node { height: px(10), ..default() });
                }
                if big {
                    panel.spawn((Thumb, Visibility::Hidden, Node { position_type: PositionType::Absolute, right: px(5), width: px(5), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(GOLD.with_alpha(0.55))));
                }
                // On a small screen the list slides, and the way on stands still below it.
                for below in [false, true] {
                    let mut part_node = Node { flex_direction: FlexDirection::Column, flex_shrink: if below { 0.0 } else { 1.0 }, ..default() };
                    if big && !below {
                        part_node.min_height = px(0);
                        part_node.overflow = Overflow::scroll_y();
                    }
                    let mut part = panel.spawn(part_node);
                    if big && !below {
                        part.insert((Slide, ScrollPosition(Vec2::new(0.0, desk.slid))));
                    }
                    part.with_children(|section| {
                        for (i, r) in s.rows.iter().enumerate().filter(|(_, r)| return below == (big && pinned(r))) {
                            if let Some((have, want)) = r.bar {
                                // Name, bar, number and price in one line.
                                section.spawn((
                                    RowMark(i),
                                    Node { flex_shrink: if big { 0.0 } else { 1.0 }, align_items: AlignItems::Center, column_gap: px(10), height: if s.tight { px(21) } else { high(25.0, 48.0) }, padding: UiRect::axes(px(12), px(0)), border: UiRect::left(px(3)), border_radius: BorderRadius::all(px(3)), ..default() },
                                    BorderColor::all(Color::NONE),
                                    BackgroundColor(Color::NONE),
                                ))
                                .with_children(|bar_row| {
                                    bar_row.spawn(Node { width: px(size(60.0)), ..default() }).with_children(|bar_name| {
                                        bar_name.spawn(words(&r.name, size(15.0), CREAM));
                                    });
                                    bar_row.spawn((BarMark(i), Node { flex_grow: 1.0, height: high(20.0, 46.0), align_items: AlignItems::Center, ..default() })).with_children(|bar_track| {
                                        bar_track.spawn(track(percent(100), if big { 15.0 } else { 9.0 })).with_children(|bar_fill| {
                                            let keep = have.min(want);
                                            bar_fill.spawn((Node { width: percent(keep * 100.0), height: percent(100), ..default() }, BackgroundColor(TEAL)));
                                            bar_fill.spawn((Node { width: percent((want - keep) * 100.0), height: percent(100), ..default() }, BackgroundColor(GOLD)));
                                            // Left behind.
                                            bar_fill.spawn((Node { width: percent((have - keep) * 100.0), height: percent(100), ..default() }, BackgroundColor(ROSE.with_alpha(0.45))));
                                        });
                                    });
                                    bar_row.spawn(Node { width: px(34), justify_content: JustifyContent::End, ..default() }).with_children(|bar_note| {
                                        bar_note.spawn(words(&r.note, size(15.0), CREAM));
                                    });
                                    bar_row.spawn(Node { width: px(54), justify_content: JustifyContent::End, align_items: AlignItems::Center, column_gap: px(4), ..default() }).with_children(|bar_cost| {
                                        if r.coin {
                                            bar_cost.spawn(icon(&icons, Pic::Coin, 15.0));
                                            bar_cost.spawn(words(&r.right, 14.0, GOLD));
                                        }
                                    });
                                });
                                continue;
                            }
                            section.spawn((
                                RowMark(i),
                                Node {
                                    flex_shrink: if big { 0.0 } else { 1.0 },
                                    align_items: AlignItems::Center,
                                    column_gap: px(12),
                                    min_height: if title { high(46.0, 60.0) } else if s.tight { px(28) } else { high(36.0, 54.0) },
                                    padding: UiRect::axes(px(12), px(if s.tight { 2 } else if r.note.is_empty() { 5 } else { 6 })),
                                    margin: UiRect::top(px(if r.gap { 9 } else { 0 })),
                                    border: UiRect::left(px(3)),
                                    border_radius: BorderRadius::all(px(3)),
                                    ..default()
                                },
                                BorderColor::all(Color::NONE),
                                BackgroundColor(Color::NONE),
                            ))
                            .with_children(|row| {
                                if let Some(pic) = r.pic {
                                    row.spawn(icon(&icons, pic, if s.tight && r.note.is_empty() { 26.0 } else if s.page == Page::Shop { 38.0 } else { 46.0 }));
                                }
                                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, row_gap: px(1), ..default() }).with_children(|row_info| {
                                    row_info.spawn(Node { align_items: AlignItems::Center, column_gap: px(10), ..default() }).with_children(|row_title| {
                                        row_title.spawn(words(&r.name, if title { 27.0 } else { size(18.0) }, if r.open || r.right == "Full" { CREAM } else { DIM }));
                                        if let Some((done, all)) = r.steps {
                                            for k in 0..all {
                                                row_title.spawn((
                                                    Node { width: px(8), height: px(8), border: UiRect::all(px(1)), ..default() },
                                                    UiTransform::from_rotation(Rot2::degrees(45.0)),
                                                    BorderColor::all(if k < done { GOLD } else { DIM.with_alpha(0.7) }),
                                                    BackgroundColor(if k < done { GOLD } else { Color::NONE }),
                                                ));
                                            }
                                        }
                                    });
                                    if !r.note.is_empty() {
                                        row_info.spawn(words(&r.note, size(13.0), DIM));
                                    }
                                });
                                if !r.right.is_empty() {
                                    row.spawn(Node { align_items: AlignItems::Center, column_gap: px(5), flex_shrink: 0.0, ..default() }).with_children(|row_right| {
                                        if r.coin {
                                            row_right.spawn(icon(&icons, Pic::Coin, 20.0));
                                        }
                                        let col = if r.coin { if r.open { GOLD } else { ROSE } } else if matches!(r.act, Act::Order(_) | Act::Leave(_)) { DIM } else { TEAL };
                                        row_right.spawn(words(&r.right, size(if r.coin { 18.0 } else { 15.0 }), col));
                                    });
                                }
                            });
                        }
                    });
                }
            });
        });
}
/// A thin bar beside a list that is longer than the screen is high.
pub(super) fn thumb(list: Query<(&ScrollPosition, &ComputedNode, &UiGlobalTransform), With<Slide>>, mut thumbs: Query<(&mut Node, &mut Visibility, &ChildOf), With<Thumb>>, panels: Query<(&ComputedNode, &UiGlobalTransform)>) {
    let (Ok((at, n, place)), Ok((mut bar, mut seen, of))) = (list.single(), thumbs.single_mut()) else { return };
    let Ok((panel, over)) = panels.get(of.parent()) else { return };
    let unit = n.inverse_scale_factor();
    let (all, room) = (n.content_size().y * unit, n.size().y * unit);
    seen.set_if_neq(if all > room + 1.0 { Visibility::Inherited } else { Visibility::Hidden });
    let top = (place.translation.y - over.translation.y + (panel.size().y - n.size().y) * 0.5) * unit;
    let share = (room / all.max(1.0)).min(1.0);
    let to = Node { top: px(top + at.0.y * share), height: px(room * share), ..bar.clone() };
    bar.set_if_neq(to);
}
/// Light up the picked row.
pub(super) fn paint(desk: Res<Desk>, mut rows: Query<(&RowMark, &mut BackgroundColor, &mut BorderColor)>) {
    for (r, mut back, mut edge) in &mut rows {
        let on = r.0 == desk.pick;
        back.set_if_neq(BackgroundColor(if on { Color::srgba(0.965, 0.725, 0.325, 0.17) } else { Color::NONE }));
        edge.set_if_neq(BorderColor::all(if on { GOLD } else { Color::NONE }));
    }
}
