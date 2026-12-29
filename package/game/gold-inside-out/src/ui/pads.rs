//! What the fingers hold on to:
//! a stick,
//! a lever,
//! and buttons.
//! Only there when a screen is touched.
use super::*;
use crate::game::planes::{Plane, Status};
use crate::game::Mode;
use crate::input::Hand;
use crate::settings::Auto;
use crate::touch::{Fingers, Layout, STOP};

const EDGE: Color = Color::srgba(0.435, 0.905, 0.815, 0.70);
const BACK: Color = Color::srgba(0.050, 0.028, 0.095, 0.34);
const KNOB: f32 = 37.0;
const GRIP: f32 = 30.0;

pub fn plug(app: &mut App) {
    app.add_systems(Update, (build.run_if(resource_changed::<Hand>.or_else(not(any_with_component::<Pads>)).or_else(resized)), show).chain());
}

#[derive(Component)]
struct Pads(Vec2);
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Part {
    /// All that flies the plane;
    /// gone while the computer flies.
    Flying,
    Knob,
    Grip,
    /// From the place where the plane stops to the grip.
    Pull,
    Bombs,
    Left,
    Top(usize),
}

/// The size of the picture in the units of the interface.
fn room(cam: &Query<&Camera, With<ScreenCamera>>, scale: &UiScale, window: &Query<&Window>) -> Option<Vec2> {
    let v = cam.iter().next()?.viewport.as_ref()?.physical_size.as_vec2();
    Some(v / window.iter().next()?.scale_factor() / scale.0)
}
fn resized(pads: Query<&Pads>, cam: Query<&Camera, With<ScreenCamera>>, scale: Res<UiScale>, window: Query<&Window>) -> bool {
    room(&cam, &scale, &window).is_some_and(|r| pads.iter().any(|p| p.0.distance(r) > 0.5))
}

fn build(mut commands: Commands, hand: Res<Hand>, old: Query<Entity, With<Pads>>, cam: Query<&Camera, With<ScreenCamera>>, scale: Res<UiScale>, window: Query<&Window>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(size) = room(&cam, &scale, &window).filter(|_| *hand == Hand::Touch) else { return };
    let lay = Layout::of(size);
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    let disc = |at: Vec2, r: f32| Node { left: px(at.x - r), top: px(at.y - r), width: px(2.0 * r), height: px(2.0 * r), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_direction: FlexDirection::Column, ..abs.clone() };
    let name = |x: f32, y: f32, w: f32| Node { left: px(x - w * 0.5), top: px(y), width: px(w), justify_content: JustifyContent::Center, ..abs.clone() };
    commands.spawn((Pads(size), Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|p| {
        p.spawn((Part::Flying, Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|p| {
            p.spawn((disc(lay.stick, lay.stick_r), BackgroundColor(BACK), BorderColor::all(EDGE)));
            p.spawn((Part::Knob, disc(lay.stick, KNOB), BackgroundColor(TEAL.with_alpha(0.45)), BorderColor::all(CREAM)));
            p.spawn(name(lay.stick.x, lay.stick.y - lay.stick_r + 6.0, 80.0)).with_children(|p| {
                p.spawn(words("Climb", 14.0, CREAM));
            });
            p.spawn(name(lay.stick.x, lay.stick.y + lay.stick_r - 24.0, 80.0)).with_children(|p| {
                p.spawn(words("Dive", 14.0, CREAM));
            });

            let l = lay.lever;
            p.spawn((
                Node { left: px(l.min.x), top: px(l.min.y - GRIP), width: px(l.width()), height: px(l.height() + 2.0 * GRIP), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(l.width() * 0.5)), ..abs.clone() },
                BackgroundColor(BACK),
                BorderColor::all(GOLD.with_alpha(0.75)),
            ));
            p.spawn((Part::Pull, Node { left: px(l.min.x + 12.0), width: px(l.width() - 24.0), border_radius: BorderRadius::all(px(6)), ..abs.clone() }, BackgroundColor(GOLD.with_alpha(0.30))));
            let stop = l.max.y - STOP * l.height();
            p.spawn((Node { left: px(l.min.x - 8.0), top: px(stop - 1.0), width: px(l.width() + 16.0), height: px(2), ..abs.clone() }, BackgroundColor(CREAM)));
            p.spawn((Part::Grip, disc(Vec2::new(l.center().x, stop), GRIP), BackgroundColor(GOLD.with_alpha(0.60)), BorderColor::all(CREAM)));
            p.spawn(name(l.center().x, l.min.y - GRIP - 24.0, 90.0)).with_children(|p| {
                p.spawn(words("Speed", 14.0, CREAM));
            });
            p.spawn((Node { right: px(size.x - l.min.x + 12.0), top: px(stop - 10.0), ..abs.clone() }, words("Stop", 13.0, CREAM)));

            p.spawn((Part::Bombs, disc(lay.bombs, lay.bombs_r), BackgroundColor(BACK), BorderColor::all(ROSE))).with_children(|p| {
                p.spawn(words("Bombs", 17.0, CREAM));
                p.spawn((Part::Left, words("", 17.0, GOLD)));
            });
        });
        for (i, b) in lay.top.iter().enumerate() {
            p.spawn((
                Part::Top(i),
                Node { left: px(b.min.x), top: px(b.min.y), width: px(b.width()), height: px(b.height()), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(10)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..abs.clone() },
                BackgroundColor(INK),
                BorderColor::all(EDGE),
            ))
            .with_children(|p| {
                p.spawn(words(["Swap plane", "Computer", "Pause"][i], 15.0, CREAM));
            });
        }
    });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn show(
    mode: Res<State<Mode>>,
    auto: Res<Auto>,
    fingers: Res<Fingers>,
    all: Query<&Plane>,
    mut root: Query<(&Pads, &mut Visibility), Without<Part>>,
    mut parts: Query<(&Part, &mut Node, &mut Visibility, Option<&mut BackgroundColor>), Without<Text>>,
    mut left: Query<&mut Text, With<Part>>,
) {
    let Ok((pads, mut seen)) = root.single_mut() else { return };
    let fly = *mode.get() == Mode::Fly;
    seen.set_if_neq(if fly { Visibility::Inherited } else { Visibility::Hidden });
    if !fly {
        return;
    }
    let lay = Layout::of(pads.0);
    let lead = all.iter().find(|p| p.lead);
    let l = lay.lever;
    let speed = fingers.want.unwrap_or_else(|| lead.filter(|p| p.flying()).map_or(0.0, |p| p.air.hold));
    let y = l.max.y - Layout::share_of(speed) * l.height();
    let stop = l.max.y - STOP * l.height();
    for (part, mut n, mut v, mut back) in &mut parts {
        let on = match part {
            Part::Flying => !auto.0,
            Part::Top(0) => !auto.0 && all.iter().filter(|p| p.status != Status::Lost).count() > 1,
            _ => true,
        };
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        let mut want = n.clone();
        match part {
            Part::Knob => {
                let at = lay.stick + fingers.stick * Vec2::new(1.0, -1.0) * (lay.stick_r - KNOB * 0.6);
                want.left = px(at.x - KNOB);
                want.top = px(at.y - KNOB);
            }
            Part::Grip => want.top = px(y - GRIP),
            Part::Pull => {
                want.top = px(y.min(stop));
                want.height = px((y - stop).abs());
            }
            Part::Bombs => {
                if let Some(b) = &mut back {
                    b.set_if_neq(BackgroundColor(if fingers.bombs { ROSE.with_alpha(0.45) } else { BACK }));
                }
            }
            Part::Top(1) => {
                if let Some(b) = &mut back {
                    b.set_if_neq(BackgroundColor(if auto.0 { TEAL.with_alpha(0.35) } else { INK }));
                }
            }
            _ => {}
        }
        n.set_if_neq(want);
    }
    for mut t in &mut left {
        let n = lead.map_or(0, |p| p.bombs);
        write(&mut t, &n.to_string());
    }
}
