//! Reading the keys,
//! gamepad,
//! mouse and touches on a page.
//!
//! What:
//!     `press_pages.rs` holds `turn`,
//!     which opens the page of the current mode,
//!     `press`,
//!     which reads keys,
//!     gamepad,
//!     mouse and touches and queues the actions they pick,
//!     and the small helpers `step_back`,
//!     `n_rows` and `share`.
//! Why:
//!     The page is worked the same way from every device;
//!     `press` only records actions,
//!     so two devices pressed at once cannot fight over the world.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function turn(mode, time, desk): void;
//! function press(desk, keys, mouse, pads, window, cam, rows, bars, bot, time, stick, hand, touches, scale, list): void;
//! function stepBack(desk, sheet): void;
//! function nRows(sheet): number;
//! function share(node, at, p): number;
//! ```
/// What:
///     `use super::*;` brings three names from the parent `src/ui/menu.rs`:
///     `RowMark`,
///     `BarMark` and `Desk`.
/// Why:
///     `press` finds rows and bars by `RowMark` and `BarMark`,
///     and queues the picked actions into `Desk`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BarMark, Desk, RowMark } from './index';
/// ```
use super::*;

/// Open the page that belongs to the mode.
pub(super) fn turn(mode: Res<State<Mode>>, time: Res<Time<Real>>, mut desk: ResMut<Desk>) {
    desk.wait = (desk.wait - time.delta_secs()).max(0.0);
    if mode.is_changed() || !desk.seen {
        desk.seen = true;
        desk.pages = match mode.get() {
            Mode::Title => vec![Page::Title],
            Mode::Paused => vec![Page::Pause],
            Mode::Shop => vec![Page::Shop],
            Mode::Won => vec![Page::Won],
            Mode::Lost => vec![Page::Lost],
            Mode::Fly => vec![],
        };
        desk.pick = usize::MAX;
        desk.wait = if matches!(mode.get(), Mode::Shop | Mode::Won | Mode::Lost) { 0.55 } else { 0.15 };
        desk.todo.clear();
        desk.slid = 0.0;
    }
}
/// What:
///     `fn press(...)` reads the keys,
///     gamepad,
///     mouse and touches and queues what they pick.
///     It moves the picked row,
///     drags a load bar,
///     slides a touched list,
///     and pushes the chosen `Act` with a direction into `Desk.todo`.
/// Why:
///     Every device changes the page only through this one system,
///     so a press means the same thing whichever hand made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function press(desk, keys, mouse, pads, window, cam, rows, bars, bot, time, stick, hand, touches, scale, list): void;
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn press(
    mut desk: ResMut<Desk>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<&Camera, With<ScreenCamera>>,
    rows: Query<(&RowMark, &ComputedNode, &UiGlobalTransform)>,
    bars: Query<(&BarMark, &ComputedNode, &UiGlobalTransform)>,
    bot: Option<Res<Bot>>,
    time: Res<Time<Real>>,
    mut stick: Local<Vec2>,
    (hand, touches, scale): (Res<Hand>, Res<Touches>, Res<UiScale>),
    mut list: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform), With<Slide>>,
) {
    // The computer does its own shopping.
    let shop = desk.pages.first() == Some(&Page::Shop);
    if desk.pages.is_empty() || bot.is_some() && shop {
        return;
    }
    let Some(sheet) = desk.sheet.clone() else { return };
    let n = sheet.rows.len();
    if n == 0 {
        return;
    }
    /// What:
    ///     `use KeyCode::*;` brings the key names (`KeyW`,
    ///     `ArrowDown`,
    ///     `Enter` and the rest) into the body of `press`,
    ///     so the key lists read without the `KeyCode::` prefix.
    /// Why:
    ///     Only this function lists keys;
    ///     the local import keeps those names out of the rest of the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { KeyCode } from 'bevy'; // used unqualified below
    /// ```
    use KeyCode::*;
    let (mut go, mut turn, mut enter, mut back) = (0i32, 0i32, false, false);
    go += keys.any_just_pressed([ArrowDown, KeyS]) as i32 - keys.any_just_pressed([ArrowUp, KeyW]) as i32;
    turn += keys.any_just_pressed([ArrowRight, KeyD]) as i32 - keys.any_just_pressed([ArrowLeft, KeyA]) as i32;
    enter |= keys.any_just_pressed([Enter, NumpadEnter, Space]);
    back |= keys.any_just_pressed([Escape, BrowserBack]);
    for g in &pads {
        /// What:
        ///     `use GamepadButton as B;` brings the gamepad button names (`DPadDown`,
        ///     `South` and the rest) into the loop over gamepads under the short alias `B`.
        /// Why:
        ///     The button names are used only in this loop,
        ///     and the alias keeps the lines that compare them short.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// import { GamepadButton as B } from 'bevy';
        /// ```
        use GamepadButton as B;
        go += g.just_pressed(B::DPadDown) as i32 - g.just_pressed(B::DPadUp) as i32;
        turn += g.just_pressed(B::DPadRight) as i32 - g.just_pressed(B::DPadLeft) as i32;
        // The stick counts once each time it is pushed over.
        let s = g.left_stick();
        go += (s.y < -0.6 && stick.y >= -0.6) as i32 - (s.y > 0.6 && stick.y <= 0.6) as i32;
        turn += (s.x > 0.6 && stick.x <= 0.6) as i32 - (s.x < -0.6 && stick.x >= -0.6) as i32;
        *stick = s;
        enter |= g.just_pressed(B::South);
        back |= g.just_pressed(B::East);
        if g.just_pressed(B::Start) && matches!(sheet.page, Page::Pause) {
            desk.todo.push((Act::GoOn, 0));
        }
    }
    // Holding left or right on a bar keeps it moving.
    let hold = keys.any_pressed([ArrowRight, KeyD]) as i32 - keys.any_pressed([ArrowLeft, KeyA]) as i32 + pads.iter().map(|g| return g.pressed(GamepadButton::DPadRight) as i32 - g.pressed(GamepadButton::DPadLeft) as i32).sum::<i32>() + (stick.x > 0.6) as i32 - (stick.x < -0.6) as i32;
    if hold == 0 {
        desk.held = 0.0;
    } else {
        desk.held += time.delta_secs();
        if desk.held > 0.40 && turn == 0 && matches!(sheet.rows[desk.pick.min(n - 1)].act, Act::Part(..)) {
            desk.held -= 0.05;
            turn = hold.signum();
        }
    }
    if desk.wait > 0.0 {
        return;
    }
    if go != 0 {
        desk.pick = (desk.pick as i32 + go).rem_euclid(n as i32) as usize;
    }
    // The mouse picks what it moves onto.
    let spot = window.iter().next().and_then(|w| return w.physical_cursor_position()).map(|p| return p - cam.iter().next().and_then(|c| return c.viewport.as_ref()).map_or(Vec2::ZERO, |v| return v.physical_position.as_vec2()));
    let over = spot.and_then(|p| return rows.iter().find(|(_, row_node, at)| return row_node.contains_point(**at, p)).map(|(r, ..)| return r.0)).filter(|r| return *r < n);
    if spot != desk.mouse {
        desk.mouse = spot;
        if let Some(r) = over {
            desk.pick = r;
        }
    }
    if *hand == Hand::Touch {
        // Up or down moves the list, sideways a bar, and a tap is a press.
        let from = cam.iter().next().and_then(|c| return c.viewport.as_ref()).map_or(Vec2::ZERO, |v| return v.physical_position.as_vec2());
        let dense = window.iter().next().map_or(1.0, |w| return w.scale_factor());
        let place = |p: Vec2| return p * dense - from;
        let slide = list.iter().next().map(|(_, scroll_node, at)| return (*scroll_node, *at));
        // Rows that are dragged out of the list are not there.
        let row_at = |p: Vec2| return rows.iter().filter(|(r, visible_row_node, at)| return r.0 < n_rows(&sheet) && visible_row_node.contains_point(**at, p)).map(|(r, ..)| return r.0).find(|&r| return pinned(&sheet.rows[r]) || slide.is_none_or(|(slide_node, at)| return slide_node.contains_point(at, p)));
        let bar_at = |p: Vec2| return bars.iter().find(|(b, bar_node_under_pointer, at)| return bar_node_under_pointer.contains_point(**at, p) && row_at(p) == Some(b.0)).map(|(b, bar_panel_under_pointer, at)| return (b.0, share(bar_panel_under_pointer, at, p)));
        if let Some(f) = touches.iter().next() {
            let (start, now) = (place(f.start_position()), place(f.position()));
            let far = f.position() - f.start_position();
            if touches.just_pressed(f.id()) {
                desk.finger = Finger::Rests;
                desk.set = None;
                if let Some(r) = row_at(now) {
                    desk.pick = r;
                }
            }
            if desk.finger == Finger::Rests && far.length() > 9.0 * scale.0 {
                match bar_at(start).filter(|_| return far.x.abs() > far.y.abs()) {
                    Some(b) => {
                        desk.finger = Finger::Holds;
                        desk.set = Some(b);
                    }
                    None => desk.finger = Finger::Slides,
                }
            }
            match (desk.finger, desk.set) {
                (Finger::Slides, _) => {
                    for (mut s, slide_node, _) in &mut list {
                        let most = ((slide_node.content_size().y - slide_node.size().y) * slide_node.inverse_scale_factor()).max(0.0);
                        let to = (s.0.y - f.delta().y / scale.0).clamp(0.0, most);
                        if to != s.0.y {
                            s.0.y = to;
                        }
                        desk.slid = to;
                    }
                }
                (Finger::Holds, Some((row, _))) => {
                    if let Some((_, held_bar_node, at)) = bars.iter().find(|b| return b.0.0 == row) {
                        desk.set = Some((row, share(held_bar_node, at, now)));
                        desk.todo.push((sheet.rows[row].act, 0));
                    }
                }
                _ => {}
            }
        }
        for f in touches.iter_just_released() {
            let p = place(f.position());
            if desk.finger == Finger::Rests && f.distance().length() <= 9.0 * scale.0 {
                if let Some((row, k)) = bar_at(p) {
                    desk.set = Some((row, k));
                    desk.todo.push((sheet.rows[row].act, 0));
                } else if let Some(r) = row_at(p) {
                    desk.set = None;
                    desk.pick = r;
                    desk.todo.push((sheet.rows[r].act, 1));
                }
            }
            desk.finger = Finger::Rests;
        }
        if desk.todo.is_empty() && back {
            step_back(&mut desk, &sheet);
        }
        return;
    }
    let pick = desk.pick.min(n - 1);
    // Drag a bar with the mouse.
    let bar = spot.and_then(|p| return bars.iter().find(|(_, mouse_bar_node, at)| return mouse_bar_node.contains_point(**at, p)).map(|(r, mouse_bar_panel, at)| return (r.0, share(mouse_bar_panel, at, p))));
    if !mouse.pressed(MouseButton::Left) {
        desk.set = None;
    } else if let Some((row, _)) = desk.set {
        // It goes on following, also beside the bar.
        if let (Some(p), Some((_, held_bar_panel, at))) = (spot, bars.iter().find(|b| return b.0.0 == row)) {
            desk.set = Some((row, share(held_bar_panel, at, p)));
            desk.todo.push((sheet.rows[row].act, 0));
        }
        return;
    } else if mouse.just_pressed(MouseButton::Left)
        && let Some((row, k)) = bar
    {
        desk.set = Some((row, k));
        desk.pick = row;
        desk.todo.push((sheet.rows[row].act, 0));
        return;
    }
    if turn != 0 && matches!(sheet.rows[pick].act, Act::Part(..) | Act::Role(_) | Act::Auto | Act::Size | Act::Reflections | Act::Smooth | Act::Steady | Act::Glow | Act::Full) {
        desk.todo.push((sheet.rows[pick].act, turn));
    } else if enter {
        desk.todo.push((sheet.rows[pick].act, 1));
    } else if mouse.just_pressed(MouseButton::Left)
        && let Some(r) = over
    {
        desk.pick = r;
        desk.todo.push((sheet.rows[r].act, 1));
    } else if back {
        step_back(&mut desk, &sheet);
    }
}
/// What:
///     `fn step_back(desk: &mut Desk, sheet: &Sheet)` queues `GoOn` on the pause page
///     and `Back` on the pages opened from the title or the shop.
/// Why:
///     Escape and the gamepad east button go back one step on every page,
///     and this is the one place that says what back means on each page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepBack(desk: Desk, sheet: Sheet): void;
/// ```
fn step_back(desk: &mut Desk, sheet: &Sheet) {
    match sheet.page {
        Page::Pause => desk.todo.push((Act::GoOn, 0)),
        Page::Keys | Page::Settings | Page::Gear | Page::Planes | Page::Gold | Page::Weapon(_) => desk.todo.push((Act::Back, 0)),
        _ => {}
    }
}
/// What:
///     `fn n_rows(s: &Sheet) -> usize` returns how many rows a sheet has.
/// Why:
///     `press` needs the count to wrap the picked row around the list and to clamp it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nRows(s: Sheet): number; return s.rows.length;
/// ```
fn n_rows(s: &Sheet) -> usize {
    return s.rows.len()
}
/// How far along a bar a point is.
fn share(n: &ComputedNode, at: &UiGlobalTransform, p: Vec2) -> f32 {
    let x = at.inverse().transform_point2(p).x;
    return (x / n.size().x.max(1.0) + 0.5).clamp(0.0, 1.0)
}
