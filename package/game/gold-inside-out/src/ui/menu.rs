//! Title,
//! pause,
//! picture settings,
//! the shop on a pad,
//! and the end of the stage.
//! Every page is a short list,
//! worked with the mouse,
//! the keys,
//! a gamepad or a finger.
use super::*;
use crate::game::bot::Bot;
use crate::game::planes::{KINDS, Kind, Load, Plane, Status};
use crate::game::shop::{GEAR, Offer, Order, fill, here, planes_for_sale, price_of};
use crate::game::*;
use crate::input::Hand;
use crate::render::{Quality, Want};
use crate::settings::{Auto, Full};
use crate::show::plane_pic;
use crate::tuning as t;
use bevy::ui::UiGlobalTransform;
use bevy::text::LetterSpacing;
use bevy::time::Real;
use bevy::window::PrimaryWindow;

pub fn plug(app: &mut App) {
    app.init_resource::<Desk>().add_systems(Update, (turn, press, act, keep_plan, build, paint, thumb).chain());
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Title,
    Pause,
    Shop,
    Won,
    Lost,
    Keys,
    Settings,
    /// Better gear,
    /// from the shop.
    Gear,
    /// The weapon of one kind of plane,
    /// from there.
    Weapon(Kind),
    /// More planes,
    /// from the shop.
    Planes,
    /// Gold paint,
    /// from the shop.
    Gold,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Start,
    GoOn,
    Open(Page),
    Back,
    ToTitle,
    Quit,
    Order(Order),
    /// Who flies:
    /// goes round for one plane.
    Role(usize),
    /// One part of the load of one plane:
    /// fuel,
    /// shots,
    /// bombs or repairs.
    Part(usize, usize),
    /// Buy the loads and go,
    /// with the plane on the pad or with the other one.
    Leave(bool),
    Auto,
    Size,
    Reflections,
    Smooth,
    Steady,
    Glow,
    Full,
}
#[derive(Clone, PartialEq, Debug)]
struct Row {
    act: Act,
    name: String,
    note: String,
    /// A price,
    /// a setting or nothing.
    right: String,
    coin: bool,
    /// Steps taken,
    /// and how many there are.
    steps: Option<(usize, usize)>,
    pic: Option<Pic>,
    /// What is on board and what it will be,
    /// as shares of what fits.
    bar: Option<(f32, f32)>,
    open: bool,
    /// Room above,
    /// to set a group apart.
    gap: bool,
}
impl Row {
    fn new(act: Act, name: impl Into<String>) -> Self {
        Row { act, name: name.into(), note: String::new(), right: String::new(), coin: false, steps: None, pic: None, bar: None, open: true, gap: false }
    }
    fn note(mut self, s: impl Into<String>) -> Self {
        self.note = s.into();
        self
    }
    fn right(mut self, s: impl Into<String>) -> Self {
        self.right = s.into();
        self
    }
    fn gap(mut self) -> Self {
        self.gap = true;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Left,
    Middle,
    Right,
}
/// Everything a page shows.
/// The page is built again only when this changes.
#[derive(Clone, PartialEq, Debug)]
struct Sheet {
    page: Page,
    title: String,
    line: String,
    facts: Vec<[String; 3]>,
    rows: Vec<Row>,
    foot: String,
    side: Side,
    /// Lower rows,
    /// so that many planes fit.
    tight: bool,
    /// Rows as high as a finger is wide.
    /// What does not fit is dragged into view.
    touch: bool,
}

/// The open pages,
/// last on top,
/// and the row that is picked.
#[derive(Resource, Default)]
struct Desk {
    pages: Vec<Page>,
    pick: usize,
    sheet: Option<Sheet>,
    /// Presses count only after this,
    /// so a fire button still held buys nothing.
    wait: f32,
    todo: Vec<(Act, i32)>,
    mouse: Option<Vec2>,
    seen: bool,
    plan: Plan,
    /// A place on a bar that the mouse holds:
    /// the row,
    /// and the share.
    set: Option<(usize, f32)>,
    /// The page just left,
    /// so that its row is picked again.
    from: Option<Page>,
    /// How long left or right has been held.
    held: f32,
    /// What the finger on the page does.
    finger: Finger,
    /// How far the list has been dragged up.
    slid: f32,
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Finger {
    /// Up,
    /// or not yet clear what it wants.
    #[default]
    Rests,
    /// It moves the list.
    Slides,
    /// It holds a bar.
    Holds,
}

/// What you have put together on the loading screen.
/// Nothing is paid until you leave.
#[derive(Clone, Default, PartialEq, Debug)]
struct Plan {
    first: usize,
    second: Option<usize>,
    loads: Vec<Load>,
}
const PARTS: [&str; 4] = ["Fuel", "Shots", "Bombs", "Hull"];
fn part(l: &mut Load, i: usize) -> &mut u32 {
    match i {
        0 => &mut l.fuel,
        1 => &mut l.ammo,
        2 => &mut l.bombs,
        _ => &mut l.hull,
    }
}
impl Plan {
    fn cost(&self, planes: &[Plane]) -> u32 {
        planes.iter().zip(&self.loads).map(|(p, l)| p.cost(l)).sum()
    }
    /// Change one part,
    /// as far as the gold goes.
    /// Repairs cannot be undone.
    fn set(&mut self, planes: &[Plane], up: &Upgrades, gold: u32, who: usize, i: usize, want: u32) {
        let Some(p) = planes.get(who) else { return };
        let (mut m, mut now) = (Load::most(p.kind, up), p.load());
        let least = if i == 3 { *part(&mut now, 3) } else { 0 };
        *part(&mut self.loads[who], i) = want.clamp(least, (*part(&mut m, i)).max(least));
        self.trim_part(planes, gold, who, i, least);
    }
    /// Take back from one part until the rest can be paid.
    fn trim_part(&mut self, planes: &[Plane], gold: u32, who: usize, i: usize, least: u32) {
        let (mut lo, mut hi) = (least, *part(&mut self.loads[who], i));
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            *part(&mut self.loads[who], i) = mid;
            if self.cost(planes) <= gold { lo = mid } else { hi = mid - 1 }
        }
        *part(&mut self.loads[who], i) = lo;
    }
}

/// The plan follows what happens in the shop:
/// planes that are bought,
/// gold that is spent.
fn keep_plan(world: &mut World) {
    let mode = *world.resource::<State<Mode>>().get();
    let mut plan = std::mem::take(&mut world.resource_mut::<Desk>().plan);
    if mode == Mode::Shop {
        let list = here(world);
        let (up, gold) = (*world.resource::<Upgrades>(), world.resource::<Wallet>().gold);
        let out = world.query::<&Plane>().iter(world).filter(|p| p.status != Status::Lost).count() > 1;
        let auto = world.contains_resource::<Bot>();
        let fresh = plan.loads.is_empty();
        if fresh || auto {
            plan = Plan { first: 0, second: if out || list.len() < 2 { None } else { Some(1) }, loads: list.iter().map(|p| p.load()).collect() };
            if !auto {
                let fly: Vec<usize> = std::iter::once(0).chain(plan.second).collect();
                plan.loads = fill(&list, &fly, &up, gold, 1.0);
            }
        }
        while plan.loads.len() < list.len() {
            // Just bought. It flies along if there is room, with what the gold is good for.
            let i = plan.loads.len();
            plan.loads.push(list[i].load());
            if !out && plan.second.is_none() {
                plan.second = Some(i);
                let mut fly = fill(&list[..=i], &[i], &up, gold.saturating_sub(plan.cost(&list)), 1.0);
                plan.loads[i] = fly.pop().unwrap();
            }
        }
        plan.loads.truncate(list.len());
        // Never more than you can pay, and never less hull than there is.
        for i in 0..list.len() {
            plan.loads[i].hull = plan.loads[i].hull.max(list[i].load().hull);
        }
        for i in [2, 3, 1, 0] {
            for who in (0..list.len()).rev() {
                if plan.cost(&list) > gold {
                    let mut now = list[who].load();
                    let least = (*part(&mut now, i)).min(*part(&mut plan.loads[who], i));
                    plan.trim_part(&list, gold, who, i, least);
                }
            }
        }
    } else if !plan.loads.is_empty() {
        plan = Plan::default();
    }
    world.resource_mut::<Desk>().plan = plan;
}

#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
struct RowMark(usize);
/// The bar of a row,
/// for the mouse.
#[derive(Component)]
struct BarMark(usize);
/// The part of a page that can be dragged up and down.
#[derive(Component)]
struct Slide;
/// Shows how much more of the list there is.
#[derive(Component)]
struct Thumb;

/// Open the page that belongs to the mode.
fn turn(mode: Res<State<Mode>>, time: Res<Time<Real>>, mut desk: ResMut<Desk>) {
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

#[allow(clippy::too_many_arguments)]
fn press(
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
    use KeyCode::*;
    let (mut go, mut turn, mut enter, mut back) = (0i32, 0i32, false, false);
    go += keys.any_just_pressed([ArrowDown, KeyS]) as i32 - keys.any_just_pressed([ArrowUp, KeyW]) as i32;
    turn += keys.any_just_pressed([ArrowRight, KeyD]) as i32 - keys.any_just_pressed([ArrowLeft, KeyA]) as i32;
    enter |= keys.any_just_pressed([Enter, NumpadEnter, Space]);
    back |= keys.any_just_pressed([Escape, BrowserBack]);
    for g in &pads {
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
    let hold = keys.any_pressed([ArrowRight, KeyD]) as i32 - keys.any_pressed([ArrowLeft, KeyA]) as i32 + pads.iter().map(|g| g.pressed(GamepadButton::DPadRight) as i32 - g.pressed(GamepadButton::DPadLeft) as i32).sum::<i32>() + (stick.x > 0.6) as i32 - (stick.x < -0.6) as i32;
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
    let spot = window.iter().next().and_then(|w| w.physical_cursor_position()).map(|p| p - cam.iter().next().and_then(|c| c.viewport.as_ref()).map_or(Vec2::ZERO, |v| v.physical_position.as_vec2()));
    let over = spot.and_then(|p| rows.iter().find(|(_, n, at)| n.contains_point(**at, p)).map(|(r, ..)| r.0)).filter(|r| *r < n);
    if spot != desk.mouse {
        desk.mouse = spot;
        if let Some(r) = over {
            desk.pick = r;
        }
    }
    if *hand == Hand::Touch {
        // Up or down moves the list, sideways a bar, and a tap is a press.
        let from = cam.iter().next().and_then(|c| c.viewport.as_ref()).map_or(Vec2::ZERO, |v| v.physical_position.as_vec2());
        let dense = window.iter().next().map_or(1.0, |w| w.scale_factor());
        let place = |p: Vec2| p * dense - from;
        let slide = list.iter().next().map(|(_, n, at)| (*n, *at));
        // Rows that are dragged out of the list are not there.
        let row_at = |p: Vec2| rows.iter().filter(|(r, n, at)| r.0 < n_rows(&sheet) && n.contains_point(**at, p)).map(|(r, ..)| r.0).find(|&r| pinned(&sheet.rows[r]) || slide.is_none_or(|(n, at)| n.contains_point(at, p)));
        let bar_at = |p: Vec2| bars.iter().find(|(b, n, at)| n.contains_point(**at, p) && row_at(p) == Some(b.0)).map(|(b, n, at)| (b.0, share(n, at, p)));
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
                match bar_at(start).filter(|_| far.x.abs() > far.y.abs()) {
                    Some(b) => {
                        desk.finger = Finger::Holds;
                        desk.set = Some(b);
                    }
                    None => desk.finger = Finger::Slides,
                }
            }
            match (desk.finger, desk.set) {
                (Finger::Slides, _) => {
                    for (mut s, n, _) in &mut list {
                        let most = ((n.content_size().y - n.size().y) * n.inverse_scale_factor()).max(0.0);
                        let to = (s.0.y - f.delta().y / scale.0).clamp(0.0, most);
                        if to != s.0.y {
                            s.0.y = to;
                        }
                        desk.slid = to;
                    }
                }
                (Finger::Holds, Some((row, _))) => {
                    if let Some((_, n, at)) = bars.iter().find(|b| b.0.0 == row) {
                        desk.set = Some((row, share(n, at, now)));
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
    let bar = spot.and_then(|p| bars.iter().find(|(_, n, at)| n.contains_point(**at, p)).map(|(r, n, at)| (r.0, share(n, at, p))));
    if !mouse.pressed(MouseButton::Left) {
        desk.set = None;
    } else if let Some((row, _)) = desk.set {
        // It goes on following, also beside the bar.
        if let (Some(p), Some((_, n, at))) = (spot, bars.iter().find(|b| b.0.0 == row)) {
            desk.set = Some((row, share(n, at, p)));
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
fn step_back(desk: &mut Desk, sheet: &Sheet) {
    match sheet.page {
        Page::Pause => desk.todo.push((Act::GoOn, 0)),
        Page::Keys | Page::Settings | Page::Gear | Page::Planes | Page::Gold | Page::Weapon(_) => desk.todo.push((Act::Back, 0)),
        _ => {}
    }
}
fn n_rows(s: &Sheet) -> usize {
    s.rows.len()
}
/// On a touched page these stay below the list,
/// always in reach.
fn pinned(r: &Row) -> bool {
    matches!(r.act, Act::Back | Act::Leave(_))
}

/// How far along a bar a point is.
fn share(n: &ComputedNode, at: &UiGlobalTransform, p: Vec2) -> f32 {
    let x = at.inverse().transform_point2(p).x;
    (x / n.size().x.max(1.0) + 0.5).clamp(0.0, 1.0)
}

const SIZES: [f32; 8] = [0.3, 0.4, 0.5, 0.67, 0.8, 1.0, 1.25, 1.5];

/// Carry out what was pressed.
fn act(world: &mut World) {
    let todo = std::mem::take(&mut world.resource_mut::<Desk>().todo);
    for (a, dir) in todo {
        match a {
            Act::Start => {
                if world.resource::<Goals>().seconds > 0.0 {
                    new_run(world);
                }
                world.resource_mut::<NextState<Mode>>().set(Mode::Fly);
            }
            Act::GoOn => world.resource_mut::<NextState<Mode>>().set(Mode::Fly),
            Act::Open(p) => {
                let mut d = world.resource_mut::<Desk>();
                d.pages.push(p);
                d.pick = 0;
            }
            Act::Back => {
                let mut d = world.resource_mut::<Desk>();
                d.from = d.pages.pop();
                d.pick = usize::MAX;
            }
            Act::ToTitle => world.resource_mut::<NextState<Mode>>().set(Mode::Title),
            Act::Quit => {
                world.write_message(AppExit::Success);
            }
            Act::Order(o) => {
                world.write_message(o);
            }
            Act::Auto => {
                let mut a = world.resource_mut::<Auto>();
                a.0 = !a.0;
            }
            Act::Role(i) => {
                let list = here(world);
                let n = list.len();
                let (up, gold) = (*world.resource::<Upgrades>(), world.resource::<Wallet>().gold);
                let out = world.query::<&Plane>().iter(world).filter(|p| p.status != Status::Lost).count() > 1;
                let plan = &mut world.resource_mut::<Desk>().plan;
                let (first, second) = (plan.first, plan.second);
                let role = if plan.first == i { 0 } else if plan.second == Some(i) { 1 } else { 2 };
                // You fly it, it flies along, or it stays here.
                let next = (role + if dir < 0 { 2 } else { 1 }) % 3;
                let next = if next == 1 && out { if dir < 0 { 0 } else { 2 } } else { next };
                match next {
                    0 => {
                        if plan.second == Some(i) {
                            plan.second = Some(plan.first).filter(|_| !out);
                        }
                        plan.first = i;
                    }
                    1 => {
                        if plan.first == i {
                            // Somebody has to be the one you fly.
                            plan.first = plan.second.or((0..n).find(|&k| k != i)).unwrap_or(i);
                        }
                        plan.second = Some(i).filter(|&i| i != plan.first);
                    }
                    _ => {
                        if plan.first == i {
                            plan.first = plan.second.or((0..n).find(|&k| k != i)).unwrap_or(i);
                        }
                        if plan.second == Some(i) || plan.second == Some(plan.first) {
                            plan.second = None;
                        }
                    }
                }
                // What stays here is not bought anything. What flies now gets what the gold is good for.
                let flew = |k: usize| first == k || second == Some(k);
                let flies = |k: usize| plan.first == k || plan.second == Some(k);
                for (k, p) in list.iter().enumerate() {
                    if !flies(k) {
                        plan.loads[k] = p.load();
                    }
                }
                for k in (0..n).filter(|&k| flies(k) && !flew(k)).collect::<Vec<_>>() {
                    let rest = gold.saturating_sub(plan.cost(&list));
                    plan.loads[k] = fill(&list, &[k], &up, rest, 1.0)[k];
                }
            }
            Act::Part(who, i) => {
                let list = here(world);
                let (up, gold) = (*world.resource::<Upgrades>(), world.resource::<Wallet>().gold);
                let mut desk = world.resource_mut::<Desk>();
                let Some(p) = list.get(who) else { continue };
                let mut most = Load::most(p.kind, &up);
                let most = *part(&mut most, i);
                let now = *part(&mut desk.plan.loads[who], i);
                let step = if i == 2 { 1 } else { (most / 20).max(1) };
                let want = match (desk.set, dir) {
                    (Some((_, k)), 0) => (k * most as f32).round() as u32,
                    // A press of the main key fills it.
                    (_, 1) if !desk.held.is_normal() => most,
                    (_, d) if d < 0 => (now.max(1) - 1) / step * step,
                    _ => (now / step + 1) * step,
                };
                desk.plan.set(&list, &up, gold, who, i, want);
            }
            Act::Leave(other) => {
                let list = here(world);
                let plan = world.resource::<Desk>().plan.clone();
                let mut orders: Vec<Order> = list.iter().zip(&plan.loads).enumerate().filter(|(_, (p, l))| p.load() != **l).map(|(i, (_, l))| Order::Load { slot: i as u8, load: *l }).collect();
                let fuel = |i: usize| plan.loads.get(i).is_some_and(|l| l.fuel > 0);
                if !other && !fuel(plan.first) {
                    continue;
                }
                orders.push(if other { Order::FlyOther } else { Order::TakeOff { first: plan.first as u8, second: plan.second.filter(|&i| fuel(i)).map(|i| i as u8) } });
                for o in orders {
                    world.write_message(o);
                }
            }
            Act::Size => {
                let mut q = world.resource_mut::<Quality>();
                // Automatic comes before the fixed sizes.
                let now = if q.auto { 0 } else { 1 + SIZES.iter().enumerate().min_by(|a, b| (a.1 - q.scale).abs().total_cmp(&(b.1 - q.scale).abs())).unwrap().0 as i32 };
                let next = (now + dir).rem_euclid(SIZES.len() as i32 + 1) as usize;
                q.auto = next == 0;
                q.scale = if next == 0 { Quality::default().scale } else { SIZES[next - 1] };
            }
            Act::Reflections => {
                let mut q = world.resource_mut::<Quality>();
                q.reflections = q.reflections.turned(if dir < 0 { -1 } else { 1 });
            }
            Act::Smooth => {
                let mut q = world.resource_mut::<Quality>();
                q.smooth_edges = !q.smooth_edges;
            }
            Act::Steady => {
                let mut q = world.resource_mut::<Quality>();
                q.steady = !q.steady;
            }
            Act::Glow => {
                let mut q = world.resource_mut::<Quality>();
                q.glow = q.glow.turned(if dir < 0 { -1 } else { 1 });
            }
            Act::Full => {
                let mut f = world.resource_mut::<Full>();
                f.0 = !f.0;
            }
        }
    }
}

/// How many pads.
fn pads(n: usize) -> String {
    if n == 1 { "1 pad is".into() } else { format!("{n} pads are") }
}
fn clock(s: f32) -> String {
    format!("{}:{:02}", s as u32 / 60, s as u32 % 60)
}

#[allow(clippy::too_many_arguments)]
fn sheet_of(page: Page, hand: Hand, q: &Quality, full: &Full, auto: &Auto, wallet: &Wallet, up: &Upgrades, goals: &Goals, tally: &Tally, hangar: &Hangar, planes: &[(Entity, Plane, Vec3)], plan: &Plan, open: usize) -> Sheet {
    let mut s = Sheet { page, title: String::new(), line: String::new(), facts: vec![], rows: vec![], foot: String::new(), tight: false, touch: hand == Hand::Touch, side: Side::Middle };
    match page {
        Page::Title => {
            s.title = "Gold Inside Out".into();
            s.line = "Wreck the valley's towers, then land on its pads".into();
            s.side = Side::Left;
            s.rows = vec![Row::new(Act::Start, "Fly"), Row::new(Act::Open(Page::Keys), "Keys"), Row::new(Act::Open(Page::Settings), "Settings"), Row::new(Act::Quit, "Quit")];
        }
        Page::Pause => {
            s.title = "Paused".into();
            s.facts = vec![[format!("Wrecked {} of {}", goals.wrecked, goals.needed), clock(goals.seconds), String::new()]];
            s.rows = vec![Row::new(Act::GoOn, "Go on"), Row::new(Act::Open(Page::Keys), "Keys"), Row::new(Act::Open(Page::Settings), "Settings"), Row::new(Act::ToTitle, "End this flight").gap(), Row::new(Act::Quit, "Quit")];
        }
        Page::Keys if s.touch => {
            s.title = "Controls".into();
            let f = |a: &str, b: &str| [a.to_string(), b.to_string(), String::new()];
            s.facts = vec![
                f("Steer, climb, dive", "The stick, with your left thumb"),
                f("Speed", "The lever. The plane keeps the speed you leave it at"),
                f("Fire", "Touch what you want to hit. The guns fire while your finger is down"),
                f("Bombs", "The red button. They fall on the gold ring"),
                f("Your other plane", "Swap plane"),
                f("Computer flies", "Computer, once for on and once for off"),
            ];
            s.foot = "To land, slow down over a pad and sink onto it. Each pad takes one landing. Hanging still and flying backwards burn the most fuel. Diving gains speed, climbing costs it, and a heavy plane answers later.".into();
            s.rows = vec![Row::new(Act::Back, "Back")];
        }
        Page::Keys => {
            s.title = "Keys".into();
            let f = |a: &str, b: &str, c: &str| [a.to_string(), b.to_string(), c.to_string()];
            s.facts = vec![
                f("", "Keys and mouse", "Gamepad"),
                f("Steer", "A and D", "Left stick"),
                f("Faster, slower", "W and S", "Right, left trigger"),
                f("Climb, dive", "Space, Shift", "Left stick"),
                f("Aim", "Point with the mouse", "Right stick"),
                f("Guns", "Left button", "Right bumper or A"),
                f("Bombs", "Right button", "Left bumper or B"),
                f("Swap planes", "Tab", "Y"),
                f("Pause", "Esc", "Start"),
                f("Computer flies", "C", "Select"),
                f("Full screen", "F11", ""),
            ];
            s.foot = "To land, slow down over a pad and sink onto it. Each pad takes one landing. Hold slower at a standstill and you fly tail first. Hanging still and flying backwards burn the most fuel. Diving gains speed, climbing costs it, and a heavy plane answers later.".into();
            s.rows = vec![Row::new(Act::Back, "Back")];
        }
        Page::Settings => {
            s.title = "Settings".into();
            if let Some(n) = crate::cards::CHOSEN.get() {
                s.line = format!("Drawn by {n}");
            }
            let on = |b: bool| if b { "On" } else { "Off" };
            let want = |w: Want| match w {
                Want::Auto => "Auto",
                Want::On => "On",
                Want::Off => "Off",
            };
            let size = if q.auto { if q.scale < 0.995 { format!("Auto, now {:.0}%", q.scale * 100.0) } else { "Auto".into() } } else { format!("{:.0}%", q.scale * 100.0) };
            s.rows = vec![
                Row::new(Act::Auto, "Computer flies").note("It flies your first plane too, lands, and does the shopping.").right(on(auto.0)),
                Row::new(Act::Size, "Land detail").note("How finely the land is drawn. Planes and shots are always sharp. Auto starts small and grows while the frames come on time.").right(size),
                Row::new(Act::Reflections, "Water reflections").right(want(q.reflections)),
                Row::new(Act::Smooth, "Smooth edges").right(on(q.smooth_edges)),
                Row::new(Act::Steady, "Steady ground").note("Blends each frame with the last ones, so far land does not flicker.").right(on(q.steady)),
                Row::new(Act::Glow, "Glow").note("Auto adds what your card has time for.").right(want(q.glow)),
                Row::new(Act::Full, "Full screen").right(on(full.0)),
                Row::new(Act::Back, "Back").gap(),
            ];
            s.rows[1].gap = true;
        }
        Page::Won => {
            s.title = "The valley is yours".into();
            let f = |a: &str, b: String| [a.to_string(), b, String::new()];
            s.facts = vec![
                f("Time", clock(goals.seconds)),
                f("Buildings wrecked", format!("{} of {}", goals.wrecked, goals.total)),
                f("Machines wrecked", goals.foes.to_string()),
                f("Gold earned", wallet.earned.to_string()),
                f("Planes lost", goals.planes_lost.to_string()),
                f("Shots that hit", {
                    let (n, all) = (tally.lead.hits + tally.wing.hits, tally.lead.shots + tally.wing.shots);
                    if all == 0 { "None".into() } else { format!("{:.0}%", (n as f32 / all as f32 * 100.0).min(100.0)) }
                }),
            ];
            s.rows = vec![Row::new(Act::Start, "Fly again"), Row::new(Act::ToTitle, "Title"), Row::new(Act::Quit, "Quit")];
        }
        Page::Lost => {
            let broke = goals.last.is_some_and(|x| x.1 == Cause::Broke);
            let shut = goals.last.is_some_and(|x| x.1 == Cause::NoPad);
            s.title = if broke { "Out of fuel, out of gold" } else if shut { "No pad left" } else { "Every plane is lost" }.into();
            s.line = goals.last.map_or(String::new(), |(k, c)| {
                let k = k.name();
                match c {
                    Cause::Shots => format!("Your last plane, the {k}, was shot down."),
                    Cause::Fire => format!("Your last plane, the {k}, burnt up."),
                    Cause::Land => format!("Your last plane, the {k}, flew into the land."),
                    Cause::Tower => format!("Your last plane, the {k}, flew into a building."),
                    Cause::Water => format!("Your last plane, the {k}, fell into the water."),
                    Cause::Ram => format!("Your last plane, the {k}, flew into an enemy."),
                    Cause::Fuel => format!("Your last plane, the {k}, ran out of fuel."),
                    Cause::Skid => format!("Your last plane, the {k}, landed too fast."),
                    Cause::NoPad if goals.met() => format!("The {k} needs a pad to land on, and every one is used up."),
                    Cause::NoPad => format!("Every pad is used up, so the {k} could never land again."),
                    Cause::Broke => format!("The {k} stands on a pad with an empty tank, you have no gold for fuel, and no other plane can fly on."),
                }
            });
            let f = |a: &str, b: String| [a.to_string(), b, String::new()];
            s.facts = vec![
                f("Buildings wrecked", format!("{} of {}", goals.wrecked, goals.needed)),
                f("Machines wrecked", goals.foes.to_string()),
                f("Planes lost", goals.planes_lost.to_string()),
                f("Gold left", wallet.gold.to_string()),
                f("Time", clock(goals.seconds)),
            ];
            s.foot = if broke { "Land while you still have some fuel, or wreck a building on the way in: each one pays." } else if shut { "Each pad takes one landing. Keep one for every plane that you fly." } else { "Buy others while you can: each spare on the ground keeps you in the game." }.into();
            s.rows = vec![Row::new(Act::Start, "New game"), Row::new(Act::ToTitle, "Title"), Row::new(Act::Quit, "Quit")];
        }
        Page::Gear | Page::Planes | Page::Weapon(_) => {
            let (sell, title, line): (Vec<Offer>, String, String) = match page {
                Page::Weapon(k) => ((0..3).map(|i| Offer::Arm(k, i)).collect(), format!("{}: {}", k.name(), k.arm().name().to_lowercase()), format!("For your {}", k.name())),
                Page::Gear => (GEAR.to_vec(), "Better gear".into(), "For every plane you own, now and later".into()),
                _ => (planes_for_sale().collect(), "More planes".into(), "Only one of each. Fuel, shots and bombs are extra.".into()),
            };
            (s.title, s.line) = (title, line);
            if page == Page::Gear {
                // The weapons first: each kind of plane has upgrades of its own.
                let mine: Vec<Kind> = KINDS.into_iter().filter(|&k| up.has(k)).collect();
                // Many planes have to share the height of the screen.
                s.tight = mine.len() > 4 && !s.touch;
                for k in mine {
                    let mut r = Row::new(Act::Open(Page::Weapon(k)), format!("{} weapon", k.name()));
                    if !s.tight {
                        r = r.note(k.arm().note());
                    }
                    r.steps = Some((up.of(k).iter().sum(), t::PRICE_ARM.len() * 3));
                    r.pic = Some(plane_pic(k));
                    s.rows.push(r);
                }
            }
            s.side = side_of(planes);
            for o in sell {
                let cost = price_of(up, o);
                let (name, note, steps, pic) = match o {
                    Offer::Arm(k, i) => {
                        let (name, note) = k.arm().steps()[i as usize];
                        (name.to_string(), note.to_string(), Some((up.of(k)[i as usize], t::PRICE_ARM.len())), None)
                    }
                    Offer::Bombs => ("Bombs".into(), "Bigger blast, ready sooner".into(), Some((up.bombs, t::PRICE_BOMBS.len())), None),
                    Offer::Hull => ("Hull".into(), "Takes more hits".into(), Some((up.hull, t::PRICE_HULL.len())), None),
                    Offer::Wings => ("Wings".into(), "Turns and climbs quicker".into(), Some((up.wings, t::PRICE_WINGS.len())), None),
                    Offer::Stores => ("Bigger tanks".into(), "Room for more fuel, shots and bombs, and more to carry".into(), Some((up.stores, t::PRICE_STORES.len())), None),
                    Offer::Plane(k) => (k.name().to_string(), k.arm().note().to_string(), None, Some(plane_pic(k))),
                };
                let mut r = Row::new(Act::Order(Order::Buy(o)), name).note(note);
                r.steps = steps;
                r.pic = pic;
                r.coin = cost.is_some();
                r.right = cost.map_or_else(
                    || match o {
                        Offer::Plane(k) if up.has(k) => "Yours".into(),
                        Offer::Plane(_) => "Lost".into(),
                        _ => "Full".into(),
                    },
                    |c| c.to_string(),
                );
                r.open = cost.is_some_and(|c| c <= wallet.gold);
                s.rows.push(r);
            }
            s.rows.push(Row::new(Act::Back, if matches!(page, Page::Weapon(_)) { "Back to better gear" } else { "Back to loading" }).gap());
        }
        Page::Gold => {
            (s.title, s.line) = ("Gold paint".into(), "For one plane, inside and out. Enemies go for a golden plane first. It is lost with the plane.".into());
            s.side = side_of(planes);
            let mut list: Vec<&Plane> = planes.iter().map(|x| &x.1).filter(|p| p.lead && !p.flying()).collect();
            list.extend(&hangar.0);
            for (i, p) in list.into_iter().enumerate() {
                let mut r = Row::new(Act::Order(Order::Gild { slot: i as u8 }), p.kind.name()).note(if p.gold {
                    "Gold all through"
                } else if i == 0 {
                    "The one on the pad"
                } else {
                    "A spare"
                });
                r.pic = Some(plane_pic(p.kind));
                (r.coin, r.open) = (!p.gold, !p.gold && wallet.gold >= t::GOLD_PAINT);
                r.right = if p.gold { "Golden".into() } else { t::GOLD_PAINT.to_string() };
                s.rows.push(r);
            }
            s.rows.push(Row::new(Act::Back, "Back to loading").gap());
        }
        Page::Shop => {
            let mut list: Vec<Plane> = planes.iter().map(|x| x.1.clone()).filter(|p| p.lead && !p.flying()).collect();
            list.extend(hangar.0.iter().cloned());
            let other = planes.iter().find(|x| !x.1.lead).map(|x| &x.1);
            s.title = "On the pad".into();
            let cost = plan.cost(&list);
            s.line = if goals.met() && other.is_some_and(|p| p.flying()) {
                "The valley is broken. Land your other plane on another pad to win.".into()
            } else {
                "Choose who flies and what each carries. You pay when you leave.".into()
            };
            // The panel goes on the side where the pad is not.
            s.side = side_of(planes);
            // Many planes have to share the height of the screen.
            let tight = list.len() > 3 && !s.touch;
            s.tight = tight;
            for (i, p) in list.iter().enumerate() {
                let Some(mut l) = plan.loads.get(i).copied() else { continue };
                let (first, second) = (plan.first == i, plan.second == Some(i));
                let mut m = Load::most(p.kind, up);
                let c = p.kind.craft();
                let w = crate::game::flight::weight(c, l.fuel as f32, l.ammo, l.bombs);
                let slow = (1.0 - 1.0 / w) * 100.0;
                let role = if first { "You fly it" } else if second { "Flies along" } else { "Stays here" };
                let mut r = Row::new(Act::Role(i), if p.gold { format!("Golden {}", p.kind.name()) } else { p.kind.name().to_string() }).right(role);
                r.pic = Some(plane_pic(p.kind));
                r.gap = i > 0 && (first || second || !tight || s.rows.last().is_some_and(|r| r.bar.is_some()));
                r.note = if (first || second) && slow < 1.0 {
                    "Empty".into()
                } else if first || second {
                    format!("{}: gains speed {slow:.0}% slower than empty", if slow < 12.0 { "Light" } else if slow < 26.0 { "Loaded" } else { "Heavy" })
                } else if l.fuel + l.ammo + l.bombs == 0 {
                    if tight { String::new() } else { "Nothing on board".into() }
                } else {
                    let mut v = vec![format!("Fuel {}", l.fuel)];
                    if m.ammo > 0 {
                        v.push(format!("shots {}", l.ammo));
                    }
                    if m.bombs > 0 {
                        v.push(format!("bombs {}", l.bombs));
                    }
                    v.join(", ")
                };
                s.rows.push(r);
                if !(first || second) {
                    continue;
                }
                let mut now = p.load();
                for (k, name) in PARTS.iter().enumerate() {
                    let most = *part(&mut m, k);
                    if most == 0 {
                        continue;
                    }
                    let (have, want) = (*part(&mut now, k), *part(&mut l, k));
                    if k == 3 && have >= most {
                        // Nothing to mend.
                        continue;
                    }
                    let mut only = p.load();
                    *part(&mut only, k) = want;
                    let gold = p.cost(&only);
                    let mut r = Row::new(Act::Part(i, k), if k == 3 { "Repairs" } else { name }).right(if gold > 0 { gold.to_string() } else { String::new() });
                    r.coin = gold > 0;
                    r.note = want.to_string();
                    r.bar = Some((have as f32 / most as f32, want as f32 / most as f32));
                    s.rows.push(r);
                }
            }
            s.rows.push(Row::new(Act::Open(Page::Gear), "Better gear").gap());
            s.rows.push(Row::new(Act::Open(Page::Planes), "More planes"));
            s.rows.push(Row::new(Act::Open(Page::Gold), "Gold paint"));
            let dry = plan.loads.get(plan.first).is_none_or(|l| l.fuel == 0);
            let pay = |r: Row| if cost > 0 { Row { coin: true, ..r.right(cost.to_string()) } } else { r.right(hand.word("Space", "A", "")) };
            let fly = other.filter(|p| p.flying() || p.fuel > 0.0).map(|p| Row::new(Act::Leave(true), format!("Fly the {}", p.kind.name())).note(format!("The {} stays parked here, safe", list.first().map_or("plane", |p| p.kind.name()))));
            // This pad shuts behind whoever leaves it. How many are left for those in the air then?
            let air = 1 + plan.second.is_some() as usize + other.is_some_and(|p| p.flying()) as usize;
            let mut off = Row::new(Act::Leave(false), "Take off").note(if dry {
                "The plane you fly has no fuel".to_string()
            } else if open < air {
                format!("Only {} still open, for {}: one can never land", pads(open), if air == 2 { "two planes" } else { "your plane" })
            } else if open == air {
                format!("Only {} still open. Land there to finish, not before", pads(open))
            } else {
                format!("This pad shuts behind you. {} still open", pads(open))
            });
            off.open = !dry;
            // What is most likely wanted next stands last and is picked first.
            match fly {
                Some(f) if goals.met() || dry => s.rows.extend([off.gap(), pay(f)]),
                Some(f) => s.rows.extend([f.gap(), pay(off)]),
                None => s.rows.push(pay(off).gap()),
            }
        }
    }
    if s.touch {
        // A phone has no window, and its apps are left with its own buttons.
        s.rows.retain(|r| !matches!(r.act, Act::Quit | Act::Full));
        s.rows.iter_mut().filter(|r| r.act == Act::Open(Page::Keys)).for_each(|r| r.name = "Controls".into());
        s.tight = false;
    }
    s
}

/// Panels stand where the pad is not.
fn side_of(planes: &[(Entity, Plane, Vec3)]) -> Side {
    if planes.iter().any(|x| x.1.lead && x.2.x > 0.0) { Side::Left } else { Side::Right }
}

#[allow(clippy::too_many_arguments)]
fn build(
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
    let mut list: Vec<_> = planes.iter().map(|(e, p, b)| (e, p.clone(), b.pos)).collect();
    list.sort_by_key(|x| x.0);
    list.retain(|x| x.1.status != Status::Lost);
    let now = desk.pages.last().map(|&p| sheet_of(p, *hand, &q, &full, &by_itself, &wallet, &up, &goals, &tally, &hangar, &list, &desk.plan, sites.open_pads(&terrain)));
    if now == desk.sheet {
        return;
    }
    if now.as_ref().map(|s| s.page) != desk.sheet.as_ref().map(|s| s.page) {
        desk.slid = 0.0;
    }
    // Keep the same row picked when the list changes under it.
    if let Some(s) = &now {
        let was = desk.sheet.as_ref().filter(|o| o.page == s.page).and_then(|o| o.rows.get(desk.pick)).map(|r| r.act);
        let found = was.and_then(|a| s.rows.iter().position(|r| r.act == a));
        let back = desk.from.take().and_then(|p| s.rows.iter().position(|r| r.act == Act::Open(p)));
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
    let size = |v: f32| if big { v * 1.12 } else { v };
    let high = |mouse: f32, finger: f32| px(if big { finger } else { mouse });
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
        .with_children(|p| {
            if title {
                // A soft dark edge keeps the words readable over the bright land.
                p.spawn((
                    Node { position_type: PositionType::Absolute, left: px(0), top: px(0), width: px(760), height: percent(100), ..default() },
                    BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::percent(Color::srgba(0.045, 0.02, 0.10, 0.86), 0.0), ColorStop::percent(Color::srgba(0.045, 0.02, 0.10, 0.60), 45.0), ColorStop::percent(Color::srgba(0.045, 0.02, 0.10, 0.0), 100.0)])),
                ));
            }
            let mut n = Node { flex_direction: FlexDirection::Column, width: px(wide), max_height: if big { percent(96) } else { auto() }, ..default() };
            if !title {
                n.padding = UiRect::axes(px(18), px(16));
            }
            let mut b = if title { p.spawn(n) } else { p.spawn(plate(n, INK_DEEP)) };
            b.with_children(|p| {
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::left(px(if title { 0 } else { 12 })), ..default() }).with_children(|p| {
                    let mut t = p.spawn(words(&s.title, if title { 92.0 } else { 27.0 }, if title { CREAM } else { GOLD }));
                    if title {
                        t.insert((LetterSpacing::Px(6.0), TextLayout::new(Justify::Left, LineBreak::NoWrap)));
                    }
                    if shop {
                        p.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|p| {
                            p.spawn(icon(&icons, Pic::Coin, 24.0));
                            p.spawn(words(wallet.gold.to_string(), 22.0, GOLD));
                        });
                    }
                });
                if !s.line.is_empty() {
                    p.spawn((Node { margin: UiRect { left: px(if title { 4 } else { 12 }), top: px(if title { 0 } else { 3 }), bottom: px(if title { 34 } else { 10 }), ..default() }, ..default() }, words(&s.line, if title { 18.0 } else { 14.0 }, if title { TEAL } else { DIM })));
                } else {
                    p.spawn(Node { height: px(10), ..default() });
                }
                for (i, f) in s.facts.iter().enumerate() {
                    let head = s.page == Page::Keys && !big && i == 0;
                    let three = s.page == Page::Keys;
                    p.spawn(Node { padding: UiRect::axes(px(12), px(if head { 2 } else { 4 })), justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|p| {
                        for (k, w) in f.iter().enumerate() {
                            if w.is_empty() && !three {
                                continue;
                            }
                            let col = if head { DIM } else if k == 0 { CREAM } else { GOLD };
                            if three && big && k == 2 {
                                continue;
                            }
                            p.spawn(Node { width: if three && big { percent(if k == 0 { 27 } else { 73 }) } else if three { percent(33) } else { auto() }, ..default() }).with_children(|p| {
                                p.spawn(words(w, if head { 13.0 } else { 17.0 }, col));
                            });
                        }
                    });
                }
                if !s.foot.is_empty() {
                    p.spawn((Node { margin: UiRect::new(px(12), px(12), px(8), px(4)), ..default() }, words(&s.foot, 14.0, DIM)));
                }
                if !s.facts.is_empty() {
                    p.spawn(Node { height: px(10), ..default() });
                }
                if big {
                    p.spawn((Thumb, Visibility::Hidden, Node { position_type: PositionType::Absolute, right: px(5), width: px(5), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(GOLD.with_alpha(0.55))));
                }
                // On a small screen the list slides, and the way on stands still below it.
                for below in [false, true] {
                    let mut n = Node { flex_direction: FlexDirection::Column, flex_shrink: if below { 0.0 } else { 1.0 }, ..default() };
                    if big && !below {
                        n.min_height = px(0);
                        n.overflow = Overflow::scroll_y();
                    }
                    let mut part = p.spawn(n);
                    if big && !below {
                        part.insert((Slide, ScrollPosition(Vec2::new(0.0, desk.slid))));
                    }
                    part.with_children(|p| {
                        for (i, r) in s.rows.iter().enumerate().filter(|(_, r)| below == (big && pinned(r))) {
                            if let Some((have, want)) = r.bar {
                                // Name, bar, number and price in one line.
                                p.spawn((
                                    RowMark(i),
                                    Node { flex_shrink: if big { 0.0 } else { 1.0 }, align_items: AlignItems::Center, column_gap: px(10), height: if s.tight { px(21) } else { high(25.0, 48.0) }, padding: UiRect::axes(px(12), px(0)), border: UiRect::left(px(3)), border_radius: BorderRadius::all(px(3)), ..default() },
                                    BorderColor::all(Color::NONE),
                                    BackgroundColor(Color::NONE),
                                ))
                                .with_children(|p| {
                                    p.spawn(Node { width: px(size(60.0)), ..default() }).with_children(|p| {
                                        p.spawn(words(&r.name, size(15.0), CREAM));
                                    });
                                    p.spawn((BarMark(i), Node { flex_grow: 1.0, height: high(20.0, 46.0), align_items: AlignItems::Center, ..default() })).with_children(|p| {
                                        p.spawn(track(percent(100), if big { 15.0 } else { 9.0 })).with_children(|p| {
                                            let keep = have.min(want);
                                            p.spawn((Node { width: percent(keep * 100.0), height: percent(100), ..default() }, BackgroundColor(TEAL)));
                                            p.spawn((Node { width: percent((want - keep) * 100.0), height: percent(100), ..default() }, BackgroundColor(GOLD)));
                                            // Left behind.
                                            p.spawn((Node { width: percent((have - keep) * 100.0), height: percent(100), ..default() }, BackgroundColor(ROSE.with_alpha(0.45))));
                                        });
                                    });
                                    p.spawn(Node { width: px(34), justify_content: JustifyContent::End, ..default() }).with_children(|p| {
                                        p.spawn(words(&r.note, size(15.0), CREAM));
                                    });
                                    p.spawn(Node { width: px(54), justify_content: JustifyContent::End, align_items: AlignItems::Center, column_gap: px(4), ..default() }).with_children(|p| {
                                        if r.coin {
                                            p.spawn(icon(&icons, Pic::Coin, 15.0));
                                            p.spawn(words(&r.right, 14.0, GOLD));
                                        }
                                    });
                                });
                                continue;
                            }
                            p.spawn((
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
                            .with_children(|p| {
                                if let Some(pic) = r.pic {
                                    p.spawn(icon(&icons, pic, if s.tight && r.note.is_empty() { 26.0 } else if s.page == Page::Shop { 38.0 } else { 46.0 }));
                                }
                                p.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, row_gap: px(1), ..default() }).with_children(|p| {
                                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(10), ..default() }).with_children(|p| {
                                        p.spawn(words(&r.name, if title { 27.0 } else { size(18.0) }, if r.open || r.right == "Full" { CREAM } else { DIM }));
                                        if let Some((done, all)) = r.steps {
                                            for k in 0..all {
                                                p.spawn((
                                                    Node { width: px(8), height: px(8), border: UiRect::all(px(1)), ..default() },
                                                    UiTransform::from_rotation(Rot2::degrees(45.0)),
                                                    BorderColor::all(if k < done { GOLD } else { DIM.with_alpha(0.7) }),
                                                    BackgroundColor(if k < done { GOLD } else { Color::NONE }),
                                                ));
                                            }
                                        }
                                    });
                                    if !r.note.is_empty() {
                                        p.spawn(words(&r.note, size(13.0), DIM));
                                    }
                                });
                                if !r.right.is_empty() {
                                    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(5), flex_shrink: 0.0, ..default() }).with_children(|p| {
                                        if r.coin {
                                            p.spawn(icon(&icons, Pic::Coin, 20.0));
                                        }
                                        let col = if r.coin { if r.open { GOLD } else { ROSE } } else if matches!(r.act, Act::Order(_) | Act::Leave(_)) { DIM } else { TEAL };
                                        p.spawn(words(&r.right, size(if r.coin { 18.0 } else { 15.0 }), col));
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
fn thumb(list: Query<(&ScrollPosition, &ComputedNode, &UiGlobalTransform), With<Slide>>, mut thumbs: Query<(&mut Node, &mut Visibility, &ChildOf), With<Thumb>>, panels: Query<(&ComputedNode, &UiGlobalTransform)>) {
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
fn paint(desk: Res<Desk>, mut rows: Query<(&RowMark, &mut BackgroundColor, &mut BorderColor)>) {
    for (r, mut back, mut edge) in &mut rows {
        let on = r.0 == desk.pick;
        back.set_if_neq(BackgroundColor(if on { Color::srgba(0.965, 0.725, 0.325, 0.17) } else { Color::NONE }));
        edge.set_if_neq(BorderColor::all(if on { GOLD } else { Color::NONE }));
    }
}
