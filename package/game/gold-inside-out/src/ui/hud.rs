//! The flight instruments.
use super::*;
use crate::game::foes::Foe;
use crate::game::planes::{Load, Plane, Status, full_hull};
use crate::game::shop::Order;
use crate::game::sites::Sites;
use crate::game::*;
use crate::input::Hand;
use crate::settings::Auto;
use crate::show::plane_pic;
use crate::tuning as t;
use crate::world::buildings::Kind as Built;
use crate::world::terrain::{MAP_W, SUN, Terrain, WATER};
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub fn plug(app: &mut App) {
    app.init_resource::<News>()
        .add_systems(Startup, build.after(crate::render::setup))
        .add_systems(Update, (show_hide, make_room, hear, cards, no_shots, purse, side_view, valley, foe_marks, pops, tips).chain());
}

#[derive(Component)]
struct HudRoot;
/// Your planes and the side view:
/// hidden while the shop may stand in the same place.
#[derive(Component)]
struct AirOnly;
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Word {
    Gold,
    Wrecks,
    Pads,
    Name(usize),
    Weapon(usize),
    Ammo(usize),
    Bombs(usize),
    Spares,
    Key,
    Speed,
    Height,
    News,
    Tip,
}
#[derive(Component)]
struct Card(usize);
#[derive(Component)]
struct CardIcon(usize);
#[derive(Component, Clone, Copy, PartialEq)]
enum Bar {
    Hull(usize),
    Fuel(usize),
    Ammo(usize),
}
/// The gauge for the shots of a plane.
/// A plane that fires none has more room for its fuel.
#[derive(Component)]
struct ShotsOf(usize);
#[derive(Component)]
struct SparesPlate;
#[derive(Component)]
struct SpareIcon(usize);
#[derive(Component)]
struct WreckBar;
#[derive(Component)]
struct SpeedBar;
#[derive(Component)]
struct Column(usize);
#[derive(Component)]
struct LevelLine;
#[derive(Component)]
struct ValleyMap;
/// A dot on the map for one of the enemy's machines.
#[derive(Component)]
struct FoeMark(usize);
const FOE_MARKS: usize = 90;
/// Factories on the map.
const WORKS: Color = Color::srgb(1.0, 0.50, 0.08);
#[derive(Component)]
struct SiteMark(usize);
#[derive(Component)]
struct PlaneMark(usize);
#[derive(Component)]
struct NewsPlate;
#[derive(Component)]
struct TipPlate;
/// Where news and advice stand:
/// on a touched screen,
/// clear of the buttons and of the shop.
#[derive(Component, Clone, Copy, PartialEq)]
enum Lines {
    News,
    Tip,
}
fn make_room(hand: Res<Hand>, mode: Res<State<Mode>>, mut lines: Query<(&Lines, &mut Node)>) {
    let touch = *hand == Hand::Touch;
    for (l, mut n) in &mut lines {
        let mut to = n.clone();
        match l {
            Lines::News => to.top = px(if touch { 74 } else { 14 }),
            Lines::Tip => {
                let aside = touch && *mode.get() == Mode::Shop;
                to.justify_content = if aside { JustifyContent::FlexStart } else { JustifyContent::Center };
                to.padding = if aside { UiRect::left(px(40)) } else { UiRect::horizontal(px(if touch { 280 } else { 0 })) };
            }
        }
        n.set_if_neq(to);
    }
}

/// The side view shows this much of the way ahead.
const SIDE_FROM: f32 = -26.0;
const SIDE_TO: f32 = 190.0;
const SIDE_W: f32 = 250.0;
const SIDE_H: f32 = 78.0;
const SIDE_TOP: f32 = 62.0;
const COLUMNS: usize = 78;
const MAP_WIDE: f32 = 46.0;
const MAP_TALL: f32 = 310.0;

fn build(mut commands: Commands, icons: Res<Icons>, terrain: Res<Terrain>, stage: Res<crate::game::Stage>, mut images: ResMut<Assets<Image>>) {
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    commands.spawn((HudRoot, Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|p| {
        // Your planes.
        p.spawn((AirOnly, Node { left: px(20), top: px(18), flex_direction: FlexDirection::Column, row_gap: px(8), ..abs.clone() })).with_children(|p| {
            for i in 0..2 {
                let big = i == 0;
                p.spawn((Card(i), plate(Node { width: px(if big { 268 } else { 226 }), padding: UiRect::axes(px(10), px(7)), column_gap: px(10), align_items: AlignItems::Center, ..default() }, INK))).with_children(|p| {
                    p.spawn((CardIcon(i), icon(&icons, Pic::Kestrel, if big { 58.0 } else { 42.0 })));
                    p.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: px(4), ..default() }).with_children(|p| {
                        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }).with_children(|p| {
                            p.spawn((Word::Name(i), words("Kestrel", if big { 19.0 } else { 15.0 }, CREAM)));
                            if big {
                                p.spawn((Word::Weapon(i), words("", 12.0, DIM)));
                            } else {
                                p.spawn((Word::Key, words("", 12.0, TEAL)));
                            }
                        });
                        p.spawn(track(percent(100), if big { 9.0 } else { 6.0 })).with_children(|p| {
                            p.spawn((Bar::Hull(i), Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(TEAL)));
                        });
                        // Fuel and shots, side by side, and the bombs left.
                        let small = if big { 12.0 } else { 11.0 };
                        p.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|p| {
                            for (k, name) in ["Fuel", "Shots"].iter().enumerate() {
                                let mut half = p.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(2), ..default() });
                                if k == 1 {
                                    half.insert(ShotsOf(i));
                                }
                                half.with_children(|p| {
                                    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|p| {
                                        p.spawn(words(*name, small, DIM));
                                        if k == 1 {
                                            p.spawn((Word::Ammo(i), words("", small, CREAM)));
                                        }
                                    });
                                    p.spawn(track(percent(100), if big { 5.0 } else { 4.0 })).with_children(|p| {
                                        p.spawn((if k == 0 { Bar::Fuel(i) } else { Bar::Ammo(i) }, Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(GOLD)));
                                    });
                                });
                            }
                            p.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(0), min_width: px(if big { 38 } else { 34 }), ..default() }).with_children(|p| {
                                p.spawn(words("Bombs", small, DIM));
                                p.spawn((Word::Bombs(i), words("", small + 1.0, CREAM)));
                            });
                        });
                    });
                });
            }
            // Planes that wait on the ground.
            p.spawn((SparesPlate, plate(Node { padding: UiRect::axes(px(10), px(3)), column_gap: px(6), align_items: AlignItems::Center, display: Display::None, ..default() }, INK))).with_children(|p| {
                p.spawn((Word::Spares, words("Spares", 13.0, DIM)));
                for k in 0..crate::game::shop::MOST_SPARES {
                    p.spawn((SpareIcon(k), icon(&icons, Pic::Kestrel, 24.0)));
                }
            });
            // The way ahead from the side, with speed and height.
            p.spawn(plate(Node { flex_direction: FlexDirection::Column, padding: UiRect::all(px(8)), row_gap: px(5), ..default() }, INK)).with_children(|p| {
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, width: px(SIDE_W), ..default() }).with_children(|p| {
                    p.spawn((Word::Height, words("", 14.0, CREAM)));
                    p.spawn((Word::Speed, words("", 14.0, CREAM)));
                });
                p.spawn((Node { width: px(SIDE_W), height: px(SIDE_H), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.30, 0.22, 0.52, 0.30)))).with_children(|p| {
                    for i in 0..COLUMNS {
                        let w = SIDE_W / COLUMNS as f32;
                        p.spawn((Column(i), Node { left: px(i as f32 * w), bottom: px(0), width: px(w + 0.3), height: px(4), ..abs.clone() }, BackgroundColor(DIM)));
                    }
                    let x = -SIDE_FROM / (SIDE_TO - SIDE_FROM) * SIDE_W;
                    p.spawn((LevelLine, Node { left: px(x - 5.0), bottom: px(20), width: px(SIDE_W - x + 5.0), height: px(1), ..abs.clone() }, BackgroundColor(Color::srgba(0.435, 0.905, 0.815, 0.65)))).with_children(|p| {
                        p.spawn((Node { left: px(0), top: px(-2.5), width: px(11), height: px(5), border_radius: BorderRadius { top_right: px(4).into(), bottom_right: px(2).into(), top_left: px(1).into(), bottom_left: px(1).into() }, ..abs.clone() }, BackgroundColor(CREAM)));
                    });
                });
                p.spawn((Node { width: px(SIDE_W), height: px(5), border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.13)))).with_children(|p| {
                    p.spawn((SpeedBar, Node { height: percent(100), ..abs.clone() }, BackgroundColor(GOLD)));
                });
            });
        });

        // Gold and buildings.
        p.spawn((AirOnly, Node { right: px(92), top: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(6), ..abs.clone() })).with_children(|p| {
            p.spawn(Node { align_items: AlignItems::Center, column_gap: px(7), ..default() }).with_children(|p| {
                p.spawn(icon(&icons, Pic::Coin, 28.0));
                p.spawn((Word::Gold, words("0", 27.0, GOLD)));
            });
            p.spawn((Word::Wrecks, words("", 14.0, CREAM)));
            p.spawn((Node { height: px(5), width: px(150), border_radius: BorderRadius::all(px(2)), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)))).with_children(|p| {
                p.spawn((WreckBar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(ROSE)));
            });
            p.spawn((Word::Pads, words("", 14.0, CREAM)));
        });

        // The valley from above.
        let map = images.add(valley_picture(&terrain, &stage.0));
        p.spawn(plate(Node { right: px(20), top: px(18), width: px(MAP_WIDE + 2.0), height: px(MAP_TALL + 2.0), ..abs.clone() }, INK)).with_children(|p| {
            p.spawn((ValleyMap, Node { width: percent(100), height: percent(100), ..abs.clone() }, ImageNode::new(map)));
            for (i, s) in terrain.sites.iter().enumerate() {
                let pad = s.kind == Built::Pad;
                if !pad && !t::site_stats(s.kind).goal {
                    continue;
                }
                let at = on_map(s.pos, &stage.0);
                let works = s.kind.factory();
                let r = if pad { 9.0 } else if works { 8.0 } else { 6.0 };
                p.spawn((
                    SiteMark(i),
                    Node { left: px(at.x - r * 0.5), top: px(at.y - r * 0.5), width: px(r), height: px(r), border: UiRect::all(px(if pad { 2 } else { 1 })), border_radius: if pad { BorderRadius::MAX } else { BorderRadius::ZERO }, ..abs.clone() },
                    UiTransform::from_rotation(Rot2::degrees(if pad || works { 0.0 } else { 45.0 })),
                    BackgroundColor(if pad { Color::NONE } else if works { WORKS } else { ROSE }),
                    BorderColor::all(if pad { GOLD } else { Color::srgba(0.1, 0.0, 0.1, 0.8) }),
                ));
            }
            // The machines that are after you.
            for i in 0..FOE_MARKS {
                p.spawn((FoeMark(i), Node { width: px(3), height: px(3), display: Display::None, ..abs.clone() }, BackgroundColor(Color::srgb(1.0, 0.86, 0.78))));
            }
            for i in (0..2).rev() {
                p.spawn((PlaneMark(i), icon(&icons, Pic::Kestrel, 24.0)));
            }
        });

        // News and advice.
        p.spawn((Lines::News, Node { width: percent(100), top: px(14), justify_content: JustifyContent::Center, ..abs.clone() })).with_children(|p| {
            p.spawn((NewsPlate, Visibility::Hidden, Node { padding: UiRect::axes(px(22), px(9)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((Word::News, words("", 23.0, CREAM)));
            });
        });
        p.spawn((Lines::Tip, Node { width: percent(100), bottom: px(8), justify_content: JustifyContent::Center, ..abs.clone() })).with_children(|p| {
            p.spawn((TipPlate, Visibility::Hidden, Node { padding: UiRect::axes(px(14), px(4)), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(INK))).with_children(|p| {
                p.spawn((Word::Tip, words("", 15.0, CREAM)));
            });
        });
    });
}

fn on_map(p: Vec2, level: &crate::world::level::Level) -> Vec2 {
    Vec2::new((p.x / 62.0 * 0.5 + 0.5) * MAP_WIDE, (1.0 - (p.y - level.start) / (level.end - level.start)) * MAP_TALL)
}

/// A small picture of the whole valley,
/// start at the bottom.
fn valley_picture(terrain: &Terrain, level: &crate::world::level::Level) -> Image {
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

fn show_hide(mode: Res<State<Mode>>, mut root: Query<&mut Visibility, With<HudRoot>>, mut left: Query<&mut Visibility, (With<AirOnly>, Without<HudRoot>)>) {
    for mut v in &mut left {
        v.set_if_neq(if *mode.get() == Mode::Shop { Visibility::Hidden } else { Visibility::Inherited });
    }
    let on = !matches!(mode.get(), Mode::Title | Mode::Won | Mode::Lost);
    for mut v in &mut root {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The line of news on screen,
/// and what the player has already done once.
#[derive(Resource, Default)]
struct News {
    line: String,
    age: f32,
    queue: Vec<String>,
    part: usize,
    flown: f32,
    fired: bool,
    bombed: bool,
    landed: bool,
    swapped: bool,
}

fn hear(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    mut fx: MessageReader<Fx>,
    mut news: ResMut<News>,
    hand: Res<Hand>,
    stage: Res<crate::game::Stage>,
    scroll: Res<Scroll>,
    goals: Res<Goals>,
    mut was_met: Local<bool>,
    mut plate: Query<&mut Visibility, With<NewsPlate>>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
    mut back: Query<&mut BackgroundColor, With<NewsPlate>>,
) {
    for f in fx.read() {
        match f {
            Fx::Say(s) => news.queue.push(s.clone()),
            Fx::Low { kind, lead, what } => {
                let name = kind.name();
                let swap = hand.word("Tab", "Y", "Swap plane");
                // Running dry cannot wait for older news.
                let line = match (what, lead) {
                    (Short::Fuel, true) => "Fuel is low. Head for a pad and buy some.".to_string(),
                    (Short::Fuel, false) => format!("The {name} is low on fuel. Take over with {swap} and land it."),
                    (Short::FuelNow, true) => "Just enough fuel for the nearest pad. Land now.".into(),
                    (Short::FuelNow, false) => format!("The {name} has just enough fuel for the nearest pad. {swap}, then land it."),
                    (Short::NoFuel, true) => "No fuel. Keep your speed and glide to a pad.".into(),
                    (Short::NoFuel, false) => format!("The {name} is out of fuel and gliding for a pad. {swap}!"),
                    (Short::Shots, true) => "Shots are running low.".into(),
                    (Short::Shots, false) => format!("The {name} is saving its last shots."),
                    (Short::Leak, true) => "You are leaking fuel. Only repairs on a pad stop it.".into(),
                    (Short::Leak, false) => format!("The {name} is leaking fuel. Only repairs on a pad stop it."),
                    (Short::NoShots, true) => "No shots left. Use bombs, or buy more on a pad.".into(),
                    (Short::NoShots, false) => format!("The {name} has no shots left."),
                };
                if matches!(what, Short::FuelNow | Short::NoFuel) {
                    news.queue.insert(0, line);
                    news.age = news.age.max(9.0);
                } else {
                    news.queue.push(line);
                }
            }
            Fx::Capture { .. } => news.landed = true,
            Fx::Shut { left, .. } => {
                let line = match left {
                    0 => String::new(),
                    1 => "That pad is used up. One is left: keep it for the end.".into(),
                    n if goals.seconds < 5.0 => format!("Each pad takes one landing. {n} are left."),
                    n => format!("That pad is used up. {n} are left."),
                };
                if !line.is_empty() {
                    news.queue.push(line);
                }
            }
            _ => {}
        }
    }
    if *mode.get() == Mode::Title {
        *news = News::default();
        *was_met = false;
        return;
    }
    let part = stage.0.parts.iter().rposition(|p| scroll.y >= p.0).map_or(0, |i| i + 1);
    if part > news.part {
        news.part = part;
        news.queue.push(stage.0.parts[part - 1].1.to_string());
    }
    if goals.met() && !*was_met {
        news.queue.push("The valley is broken".into());
    }
    *was_met = goals.met();
    news.age += time.delta_secs();
    let long = 1.6 + news.line.len() as f32 * 0.045;
    if (news.line.is_empty() || news.age > if news.queue.is_empty() { long } else { 1.6 }) && *mode.get() == Mode::Fly {
        news.line = if news.queue.is_empty() { String::new() } else { news.queue.remove(0) };
        news.age = 0.0;
    }
    let a = if news.line.is_empty() || *mode.get() != Mode::Fly { 0.0 } else { (news.age * 5.0).min((long - news.age) * 2.5).clamp(0.0, 1.0) };
    for mut v in &mut plate {
        v.set_if_neq(if a > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut b in &mut back {
        b.0 = INK.with_alpha(0.66 * a);
    }
    for (w, mut t, mut c) in &mut text {
        if *w == Word::News && !news.line.is_empty() {
            write(&mut t, &news.line);
            c.0 = CREAM.with_alpha(a);
        }
    }
}

fn sorted<'a>(planes: impl Iterator<Item = (Entity, &'a Plane, &'a Body)>) -> Vec<(Entity, &'a Plane, &'a Body)> {
    let mut v: Vec<_> = planes.filter(|x| x.1.status != Status::Lost).collect();
    v.sort_by_key(|x| (!x.1.lead, x.2.id));
    v
}

fn no_shots(planes: Query<(Entity, &Plane, &Body)>, up: Res<Upgrades>, mut boxes: Query<(&ShotsOf, &mut Node)>) {
    let list = sorted(planes.iter());
    for (b, mut n) in &mut boxes {
        let none = list.get(b.0).is_some_and(|(_, p, _)| Load::most(p.kind, &up).ammo == 0);
        let d = if none { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn cards(
    planes: Query<(Entity, &Plane, &Body)>,
    up: Res<Upgrades>,
    hangar: Res<Hangar>,
    time: Res<Time>,
    icons: Res<Icons>,
    hand: Res<Hand>,
    scroll: Res<Scroll>,
    mut cards: Query<(&Card, &mut Node), (Without<Bar>, Without<CardIcon>)>,
    mut pics: Query<(&CardIcon, &mut ImageNode), Without<SpareIcon>>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor), (Without<Card>, Without<CardIcon>)>,
    mut spares: Query<(&SpareIcon, &mut ImageNode, &mut Node), (Without<Bar>, Without<Card>, Without<CardIcon>)>,
    mut shelf: Query<&mut Node, (With<SparesPlate>, Without<Bar>, Without<Card>, Without<CardIcon>, Without<SpareIcon>)>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
) {
    let list = sorted(planes.iter());
    for (c, mut n) in &mut cards {
        let d = if c.0 < list.len() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    for (c, mut i) in &mut pics {
        if let Some((_, p, _)) = list.get(c.0) {
            let h = icons.get(plane_pic(p.kind));
            let col = Color::WHITE;
            if i.image != h {
                i.image = h;
            }
            if i.color != col {
                i.color = col;
            }
        }
    }
    for mut n in &mut shelf {
        let d = if hangar.0.is_empty() { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
    for (s, mut i, mut n) in &mut spares {
        let d = if s.0 < hangar.0.len() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
        if let Some(k) = hangar.0.get(s.0) {
            let h = icons.above(k.kind);
            if i.image != h {
                i.image = h;
            }
        }
    }
    // What is nearly gone blinks.
    let blink = (time.elapsed_secs() * 5.0).fract() < 0.6;
    for (b, mut n, mut c) in &mut bars {
        let (Bar::Hull(i) | Bar::Fuel(i) | Bar::Ammo(i)) = *b;
        let Some((_, p, _)) = list.get(i) else { continue };
        let (k, col) = match b {
            Bar::Hull(_) => {
                let k = p.hull / full_hull(p.kind, &up);
                (k, if k > 0.55 { TEAL } else if k > 0.28 { GOLD } else { ROSE })
            }
            Bar::Fuel(_) => {
                let k = p.fuel / Load::most(p.kind, &up).fuel as f32;
                (k, if p.told.0 == 0 { GOLD } else if blink { ROSE } else { ROSE.with_alpha(0.35) })
            }
            Bar::Ammo(_) => {
                let k = p.ammo as f32 / Load::most(p.kind, &up).ammo.max(1) as f32;
                (k, if k > t::LOW { GOLD } else if blink || p.ammo == 0 { ROSE } else { ROSE.with_alpha(0.35) })
            }
        };
        let w = percent(k.clamp(0.0, 1.0) * 100.0);
        if n.width != w {
            n.width = w;
        }
        if c.0 != col {
            c.0 = col;
        }
    }
    for (w, mut t, mut c) in &mut text {
        match *w {
            Word::Name(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, p.kind.name());
                    c.0 = CREAM;
                }
            }
            Word::Weapon(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, &format!("{} {}", p.kind.arm().name(), up.of(p.kind).iter().sum::<usize>() + 1));
                }
            }
            Word::Ammo(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, &p.ammo.to_string());
                    c.0 = if p.ammo == 0 { ROSE } else { CREAM };
                }
            }
            Word::Bombs(i) => {
                if let Some((_, p, _)) = list.get(i) {
                    write(&mut t, &p.bombs.to_string());
                    c.0 = if p.bombs * 5 <= Load::most(p.kind, &up).bombs { ROSE } else { CREAM };
                }
            }
            Word::Spares => write(&mut t, if hangar.0.len() == 1 { "Spare" } else { "Spares" }),
            Word::Key => {
                if let Some((_, p, b)) = list.get(1) {
                    let near = (-70.0..150.0).contains(&(b.pos.y - scroll.y));
                    let (s, col) = match p.status {
                        Status::Parked(_) if !near => ("Parked", DIM),
                        _ => (hand.word("Tab", "Y", ""), TEAL),
                    };
                    write(&mut t, s);
                    c.0 = col;
                }
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn purse(time: Res<Time>, wallet: Res<Wallet>, goals: Res<Goals>, sites: Res<Sites>, terrain: Res<Terrain>, planes: Query<&Plane>, mut shown: Local<f32>, mut bar: Query<(&mut Node, &mut BackgroundColor), With<WreckBar>>, mut text: Query<(&Word, &mut Text, &mut TextColor)>) {
    // The number runs up to what you have.
    let want = wallet.gold as f32;
    let d = want - *shown;
    *shown = if d.abs() < 1.0 { want } else { *shown + d * (1.0 - (-time.delta_secs() * 7.0).exp()) + d.signum() * 0.4 };
    let k = (goals.wrecked as f32 / goals.needed.max(1) as f32).min(1.0);
    for (mut n, mut c) in &mut bar {
        let w = percent(k * 100.0);
        if n.width != w {
            n.width = w;
            c.0 = if goals.met() { TEAL } else { ROSE };
        }
    }
    for (w, mut t, mut c) in &mut text {
        match w {
            Word::Gold => write(&mut t, &format!("{}", shown.round() as u32)),
            Word::Wrecks => {
                write(&mut t, &if goals.met() { "All wrecked, now land".to_string() } else { format!("Wrecked {} of {}", goals.wrecked, goals.needed) });
                c.0 = if goals.met() { TEAL } else { CREAM };
            }
            Word::Pads => {
                // One is needed for every plane in the air.
                let (open, air) = (sites.open_pads(&terrain), planes.iter().filter(|p| p.flying()).count());
                write(&mut t, &if open == 1 { "1 pad open".to_string() } else { format!("{open} pads open") });
                c.0 = if open < air { ROSE } else if open == air { GOLD } else { CREAM };
            }
            _ => {}
        }
    }
}

#[allow(clippy::type_complexity)]
fn side_view(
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

#[allow(clippy::type_complexity)]
fn valley(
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

/// Every machine that can move,
/// as a dot.
fn foe_marks(stage: Res<Stage>, foes: Query<(&Foe, &Body)>, mut marks: Query<(&FoeMark, &mut Node)>, frame: Res<bevy::diagnostic::FrameCount>) {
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

/// Gold that something paid,
/// rising from where it broke.
#[derive(Component)]
struct Pop {
    at: Vec3,
    age: f32,
}
const POP_TIME: f32 = 1.3;
fn pops(mut commands: Commands, time: Res<Time>, mode: Res<State<Mode>>, view: Res<crate::render::View>, mut fx: MessageReader<Fx>, mut list: Query<(Entity, &mut Pop, &mut Node, &mut TextColor, &mut TextShadow)>) {
    let live = *mode.get() == Mode::Fly;
    let place = |at: Vec3, age: f32| {
        let (p, z) = view.project(at + Vec3::Z * age * 9.0);
        (percent((p.x * 0.5 + 0.5) * 100.0), percent((0.5 - p.y * 0.5) * 100.0), z > 1.0)
    };
    for f in fx.read() {
        if let Fx::Coins { at, gold } = f {
            let (left, top, _) = place(*at, 0.0);
            let size = if *gold < 60 { 20.0 } else { 27.0 };
            commands.spawn((Pop { at: *at, age: 0.0 }, words(format!("+{gold}"), size, GOLD), Node { position_type: PositionType::Absolute, left, top, margin: UiRect::left(px(-size * 0.8)), ..default() }, GlobalZIndex(-1)));
        }
    }
    for (e, mut p, mut n, mut c, mut s) in &mut list {
        if !matches!(mode.get(), Mode::Fly | Mode::Paused) {
            commands.entity(e).despawn();
            continue;
        }
        if live {
            p.age += time.delta_secs();
        }
        if p.age > POP_TIME {
            commands.entity(e).despawn();
            continue;
        }
        let (left, top, seen) = place(p.at, p.age);
        (n.left, n.top) = (left, top);
        n.display = if seen { Display::Flex } else { Display::None };
        let a = ((POP_TIME - p.age) / 0.45).min(1.0);
        c.0 = GOLD.with_alpha(a);
        s.color = Color::srgba(0.02, 0.0, 0.06, 0.75 * a);
    }
}

/// One short piece of advice at a time,
/// until the player has done it.
fn tips(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    hand: Res<Hand>,
    pilot: Res<Pilot>,
    planes: Query<(Entity, &Plane, &Body)>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    goals: Res<Goals>,
    scroll: Res<Scroll>,
    (auto, tape): (Res<Auto>, Option<Res<crate::game::tape::Player>>),
    mut news: ResMut<News>,
    mut orders: MessageReader<Order>,
    mut plate: Query<&mut Visibility, With<TipPlate>>,
    mut text: Query<(&Word, &mut Text, &mut TextColor)>,
) {
    let list = sorted(planes.iter());
    news.swapped |= pilot.swap || orders.read().any(|o| *o == Order::FlyOther);
    let mut say = String::new();
    if auto.0 {
        if matches!(mode.get(), Mode::Fly | Mode::Shop) {
            say = format!("The computer is flying. {} gives you the stick.", hand.word("C", "Select", "Computer"));
        }
    } else if tape.is_none()
        && *mode.get() == Mode::Fly
        && let Some((_, p, b)) = list.first()
    {
        let up = p.flying();
        if up {
            news.flown += time.delta_secs();
        }
        news.fired |= pilot.guns && up;
        news.bombed |= pilot.bombs && up;
        // Pads and buildings a little way ahead.
        let near = |pad: bool, far: f32| {
            terrain.sites.iter().enumerate().any(|(i, s)| {
                (s.kind == Built::Pad) == pad && (-6.0..far).contains(&(s.pos.y - b.pos.y)) && if pad { !sites.list[i].mine } else { sites.standing(i) }
            })
        };
        let two = list.len() == 2;
        let one_down = list.iter().any(|x| matches!(x.1.status, Status::Parked(_)));
        let (slow, sink) = (hand.word("S", "the left trigger", "the lever"), hand.word("Shift", "the stick down", "the stick down"));
        if !up && matches!(p.status, Status::Parked(_)) {
            say = format!("{} to take off", hand.word("Press Space", "Push the stick up", "Push the stick up"));
        } else if news.flown < 7.0 && goals.seconds < 20.0 {
            say = hand.word("W faster, S slower. Space climbs, Shift dives.", "Triggers for speed. The stick steers, climbs and dives.", "The stick steers, climbs and dives. The lever sets the speed.").into();
        } else if goals.met() {
            say = match (two, one_down) {
                (true, true) => "Now land this plane on another pad".into(),
                (true, false) => "Land each plane on its own pad to win".into(),
                _ => "Land on a pad to win".into(),
            };
            if near(true, 260.0) {
                say = format!("Slow down with {slow}, then sink onto a pad with {sink}");
            }
        } else if !news.landed && near(true, 230.0) {
            say = format!("Slow down with {slow}, then sink onto the pad with {sink}");
        } else if !news.fired && near(false, 170.0) {
            say = hand.word("Point with the mouse and hold its left button to fire. The dashed line shows how far your guns can turn.", "The right stick points your guns, the right bumper fires. The dashed line shows how far they can turn.", "Touch an enemy or a building to fire at it, and hold your finger there to go on. The dashed line shows how far your guns can turn.").into();
        } else if !news.bombed && goals.seconds > 12.0 && near(false, 60.0) {
            say = format!("{} drops a bomb on the gold ring", hand.word("The right mouse button", "The left bumper", "The red button"));
        } else if near(true, 260.0) && (p.told.0 > 0 || p.told.1 > 1) && sites.open_pads(&terrain) > list.iter().filter(|x| x.1.flying()).count() {
            say = "Land on a pad to buy fuel, shots and repairs".into();
        } else if two && !news.swapped && !one_down {
            say = format!("{} changes to your other plane", hand.word("Tab", "Y", "Swap plane"));
        } else if scroll.speed < -2.0 && goals.seconds < 90.0 {
            say = format!("{} to fly forward again. Backwards burns the most fuel.", hand.word("Hold W", "Hold the right trigger", "Push the lever up"));
        }
    }
    for mut v in &mut plate {
        v.set_if_neq(if say.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
    }
    if !say.is_empty() {
        for (w, mut t, mut c) in &mut text {
            if *w == Word::Tip {
                write(&mut t, &say);
                c.0 = if auto.0 { TEAL } else { CREAM };
            }
        }
    }
}
