//! What the fingers hold on to:
//! a stick,
//! a lever,
//! and buttons.
//! Only there when a screen is touched.
/// What:
///     `use super::*;` brings every name of the parent `ui` module,
///     which is `src/ui/mod.rs`.
///     That holds the shared palette `CREAM`,
///     `GOLD`,
///     `TEAL`,
///     `ROSE` and `INK`,
///     the helpers `words` and `write`,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The touch controls use the same palette and text helpers as the menus and instruments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ui from './index';
/// ```
use super::*;
/// What:
///     Two names from the planes module:
///     `Plane` is the Bevy component with one plane's state,
///     and `Status` says whether that plane is flying,
///     parked on a pad or lost.
/// Why:
///     `show` reads the lead plane's speed hold and bombs,
///     finds the lead plane among all planes,
///     and checks whether another plane is not lost for the swap button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plane, Status } from '../game/planes';
/// ```
use crate::game::planes::{Plane, Status};
/// What:
///     `Mode` is the Bevy state of what the player is doing:
///     title screen,
///     flying,
///     shop,
///     paused,
///     won or lost.
/// Why:
///     The touch controls are visible only while the player is flying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Mode } from '../game';
/// ```
use crate::game::Mode;
/// What:
///     `Hand` is the resource that says which controls the player is using:
///     keys and mouse,
///     a gamepad or a touch screen.
/// Why:
///     `build` creates the pads only on a touch screen,
///     and `plug` rebuilds them when the hand changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Hand } from '../input';
/// ```
use crate::input::Hand;
/// What:
///     `Auto` is a Bevy resource holding one Boolean:
///     true when the computer flies your plane too.
/// Why:
///     `show` hides the flight controls and the swap button while the computer flies,
///     and lights the computer button while it is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Auto } from '../settings';
/// ```
use crate::settings::Auto;
/// What:
///     Three names from the touch module describe finger input:
///     `Fingers` holds the stick and lever requests of the fingers,
///     `Layout` places the stick,
///     lever and buttons for a screen size,
///     and `STOP` is the share of the lever below the place where the plane stops.
/// Why:
///     `build` places the controls at the same positions `touch` reads,
///     and `show` moves them to where the fingers and the plane ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Fingers, Layout, STOP } from '../touch';
/// ```
use crate::touch::{Fingers, Layout, STOP};

/// What:
///     `EDGE` is the bright teal outline color of the touch controls at 0.70 alpha.
/// Why:
///     The stick ring and top buttons keep a clear edge over any part of the valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EDGE = Color.srgba(0.435, 0.905, 0.815, 0.70);
/// ```
const EDGE: Color = Color::srgba(0.435, 0.905, 0.815, 0.70);
/// What:
///     `BACK` is the dark purple-black fill color of the touch controls at 0.34 alpha.
/// Why:
///     The controls stay dark but let the land show through so they cover little of the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACK = Color.srgba(0.050, 0.028, 0.095, 0.34);
/// ```
const BACK: Color = Color::srgba(0.050, 0.028, 0.095, 0.34);
/// What:
///     `KNOB` is the radius of the stick knob in interface pixels,
///     37 pixels.
/// Why:
///     It sets the knob's drawn size and leaves room for the knob to move inside the stick ring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KNOB = 37;
/// ```
const KNOB: f32 = 37.0;
/// What:
///     `GRIP` is the radius of the speed lever's grip in interface pixels,
///     30 pixels.
/// Why:
///     It sets the grip's drawn size,
///     the rounded ends of the lever track and the space below the Speed label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRIP = 30;
/// ```
const GRIP: f32 = 30.0;

/// What:
///     `plug` attaches the touch controls to a Bevy app.
///     Every update it runs `build` when the hand changed,
///     when no pads exist or when the room size changed,
///     and then runs `show` after it to move the controls.
/// Why:
///     The controls must be created only for a touch screen,
///     rebuilt when the window changes size and refreshed every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.addSystems(Update, [build.when(() => handChanged || !hasPads || resized), show]);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.add_systems(Update, (build.run_if(resource_changed::<Hand>.or_else(not(any_with_component::<Pads>)).or_else(resized)), show).chain());
}

/// What:
///     `Pads` is the marker component on the root node of the touch controls.
///     Its field stores the `Vec2` size of the room in interface units that the controls were built for,
///     so `resized` can tell when they no longer fit.
/// Why:
///     The root is found by this component to show,
///     hide or rebuild the whole control set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pads = { builtFor: [number, number] };
/// ```
#[derive(Component)]
struct Pads(/** Size of the room in interface units that these controls were built for. */ Vec2);
/// What:
///     `Part` is the component that names which piece of the touch controls an entity is.
///     Its variants cover the stick knob,
///     the speed lever's grip and pull,
///     the bombs button,
///     its count text and the three top buttons.
/// Why:
///     `show` finds each piece by this tag to move it to the finger position,
///     colour it or write its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Part = 'Flying' | 'Knob' | 'Grip' | 'Pull' | 'Bombs' | 'Left' | { top: number };
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Part {
    /// All that flies the plane;
    /// gone while the computer flies.
    Flying,
    /// The round knob that shows where the stick is pushed.
    Knob,
    /// The round grip of the speed lever.
    Grip,
    /// From the place where the plane stops to the grip.
    Pull,
    /// The round bombs button.
    Bombs,
    /// The text that counts the bombs left on the plane you fly.
    Left,
    /// One of the three buttons along the top of the screen.
    Top(/** Index of the top button where zero swaps plane and one is computer and two is pause. */ usize),
}

/// The size of the picture in the units of the interface.
fn room(cam: &Query<&Camera, With<ScreenCamera>>, scale: &UiScale, window: &Query<&Window>) -> Option<Vec2> {
    let v = cam.iter().next()?.viewport.as_ref()?.physical_size.as_vec2();
    return Some(v / window.iter().next()?.scale_factor() / scale.0)
}
/// What:
///     `resized` answers whether the pads were built for a room size other than the current one.
///     It compares the stored size with the room size in interface units and allows a difference of 0.5 units.
/// Why:
///     `plug` runs it every frame to rebuild the controls when the window or the interface scale changes,
///     without rebuilding them for tiny rounding changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resized(pads: Pads[], cam, scale, window): boolean {
///   const r = room(cam, scale, window);
///   return r !== undefined && pads.some((p) => distance(p.builtFor, r) > 0.5);
/// }
/// ```
fn resized(pads: Query<&Pads>, cam: Query<&Camera, With<ScreenCamera>>, scale: Res<UiScale>, window: Query<&Window>) -> bool {
    return room(&cam, &scale, &window).is_some_and(|r| return pads.iter().any(|p| return p.0.distance(r) > 0.5))
}

/// What:
///     `build` creates the touch control nodes for the current room.
///     It despawns any old pads,
///     leaves nothing when the hand is not `Hand::Touch`,
///     and otherwise spawns a full-screen root with the stick and its Knob,
///     the Climb and Dive labels,
///     the speed lever with its track,
///     Pull,
///     Grip and Stop mark,
///     the Bombs button with its count,
///     and the three top buttons.
/// Why:
///     The screen needs visible controls only on a touch screen,
///     placed where `touch::feel` reads the fingers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(commands, hand, old, cam, scale, window): void {
///   for (const e of old) commands.entity(e).despawn();
///   const size = room(cam, scale, window);
///   if (hand !== Hand.Touch || !size) return;
///   const lay = Layout.of(size);
///   commands.spawn([Pads(size), fullScreenNode]).withChildren((p) => { /* stick, lever, bombs, top buttons */ });
/// }
/// ```
fn build(mut commands: Commands, hand: Res<Hand>, old: Query<Entity, With<Pads>>, cam: Query<&Camera, With<ScreenCamera>>, scale: Res<UiScale>, window: Query<&Window>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(size) = room(&cam, &scale, &window).filter(|_| return *hand == Hand::Touch) else { return };
    let lay = Layout::of(size);
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    let disc = |at: Vec2, r: f32| return Node { left: px(at.x - r), top: px(at.y - r), width: px(2.0 * r), height: px(2.0 * r), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_direction: FlexDirection::Column, ..abs.clone() };
    let name = |x: f32, y: f32, w: f32| return Node { left: px(x - w * 0.5), top: px(y), width: px(w), justify_content: JustifyContent::Center, ..abs.clone() };
    commands.spawn((Pads(size), Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|controls| {
        controls.spawn((Part::Flying, Node { width: percent(100), height: percent(100), ..abs.clone() })).with_children(|flying| {
            flying.spawn((disc(lay.stick, lay.stick_r), BackgroundColor(BACK), BorderColor::all(EDGE)));
            flying.spawn((Part::Knob, disc(lay.stick, KNOB), BackgroundColor(TEAL.with_alpha(0.45)), BorderColor::all(CREAM)));
            flying.spawn(name(lay.stick.x, lay.stick.y - lay.stick_r + 6.0, 80.0)).with_children(|climb| {
                climb.spawn(words("Climb", 14.0, CREAM));
            });
            flying.spawn(name(lay.stick.x, lay.stick.y + lay.stick_r - 24.0, 80.0)).with_children(|dive| {
                dive.spawn(words("Dive", 14.0, CREAM));
            });

            let l = lay.lever;
            flying.spawn((
                Node { left: px(l.min.x), top: px(l.min.y - GRIP), width: px(l.width()), height: px(l.height() + 2.0 * GRIP), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(l.width() * 0.5)), ..abs.clone() },
                BackgroundColor(BACK),
                BorderColor::all(GOLD.with_alpha(0.75)),
            ));
            flying.spawn((Part::Pull, Node { left: px(l.min.x + 12.0), width: px(l.width() - 24.0), border_radius: BorderRadius::all(px(6)), ..abs.clone() }, BackgroundColor(GOLD.with_alpha(0.30))));
            let stop = l.max.y - STOP * l.height();
            flying.spawn((Node { left: px(l.min.x - 8.0), top: px(stop - 1.0), width: px(l.width() + 16.0), height: px(2), ..abs.clone() }, BackgroundColor(CREAM)));
            flying.spawn((Part::Grip, disc(Vec2::new(l.center().x, stop), GRIP), BackgroundColor(GOLD.with_alpha(0.60)), BorderColor::all(CREAM)));
            flying.spawn(name(l.center().x, l.min.y - GRIP - 24.0, 90.0)).with_children(|speed| {
                speed.spawn(words("Speed", 14.0, CREAM));
            });
            flying.spawn((Node { right: px(size.x - l.min.x + 12.0), top: px(stop - 10.0), ..abs.clone() }, words("Stop", 13.0, CREAM)));

            flying.spawn((Part::Bombs, disc(lay.bombs, lay.bombs_r), BackgroundColor(BACK), BorderColor::all(ROSE))).with_children(|bombs| {
                bombs.spawn(words("Bombs", 17.0, CREAM));
                bombs.spawn((Part::Left, words("", 17.0, GOLD)));
            });
        });
        for (i, b) in lay.top.iter().enumerate() {
            controls.spawn((
                Part::Top(i),
                Node { left: px(b.min.x), top: px(b.min.y), width: px(b.width()), height: px(b.height()), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(10)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..abs.clone() },
                BackgroundColor(INK),
                BorderColor::all(EDGE),
            ))
            .with_children(|top_buttons| {
                top_buttons.spawn(words(["Swap plane", "Computer", "Pause"][i], 15.0, CREAM));
            });
        }
    });
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
/// What:
///     `show` updates the touch controls every frame.
///     It hides the whole set outside `Mode::Fly`,
///     finds the lead plane and the speed the lever asks for,
///     hides the flight controls while the computer flies,
///     moves the stick knob and the lever grip and pull,
///     lights the bombs button while a finger holds it,
///     lights the computer button while it is on,
///     and writes the lead plane's bomb count.
/// Why:
///     The controls mirror what the fingers ask for and what the plane has,
///     so a player sees the state before the plane answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(mode, auto, fingers, all, root, parts, left): void {
///   hide root unless Mode.Fly; return if not flying;
///   const speed = fingers.want ?? leadPlane?.air.hold ?? 0; const y = leverTop - Layout.shareOf(speed) * leverHeight;
///   for (const part of parts) { update visibility and position/color from fingers, auto and plane state; }
///   for (const text of left) write(text, String(leadPlane?.bombs ?? 0));
/// }
/// ```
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
    let lead = all.iter().find(|p| return p.lead);
    let l = lay.lever;
    let speed = fingers.want.unwrap_or_else(|| return lead.filter(|p| return p.flying()).map_or(0.0, |p| return p.air.hold));
    let y = l.max.y - Layout::share_of(speed) * l.height();
    let stop = l.max.y - STOP * l.height();
    for (part, mut n, mut v, mut back) in &mut parts {
        let on = match part {
            Part::Flying => !auto.0,
            Part::Top(0) => !auto.0 && all.iter().filter(|p| return p.status != Status::Lost).count() > 1,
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
        let n = lead.map_or(0, |p| return p.bombs);
        write(&mut t, &n.to_string());
    }
}
