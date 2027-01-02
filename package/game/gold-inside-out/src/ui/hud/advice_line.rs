//! One short piece of advice at the bottom of the screen.
//!
//! What:
//!     `advice_line.rs` holds `tips`,
//!     which picks the first hint the player still needs among taking off,
//!     the controls,
//!     landing,
//!     firing,
//!     bombing,
//!     buying,
//!     swapping and flying forward,
//!     and shows or hides the tip plate.
//! Why:
//!     A new player learns each control at the moment it matters,
//!     without a list of keys covering the picture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function tips(time, mode, hand, pilot, planes, terrain, sites, goals, scroll,
//!   auto, tape, news, orders, plate, text): void;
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
///     One short piece of advice at a time,
///     until the player has done it.
///     `tips` picks the first hint the player still needs:
///     taking off,
///     the flight controls during the first 7 seconds flown before 20 seconds of game time,
///     landing instructions once the valley is broken or while near an open pad,
///     firing while a standing building is within 170 units ahead,
///     bombing after 12 seconds of game time with a building within 60 units,
///     buying on a pad when fuel or shots have been warned and a pad is open,
///     swapping planes while two are in the air,
///     and flying forward when speed is under -2 units per second before 90 seconds of game time.
///     A site counts as near when it lies between 6 units behind and the given distance ahead of the lead plane.
/// Why:
///     A new player learns each control at the moment it matters,
///     without a list of keys covering the picture.
///     The control advice stays quiet during a replay so the recorded flight shows the same advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tips(
///   time, mode, hand, pilot, planes, terrain, sites, goals, scroll,
///   auto, tape, news, orders, plate, text,
/// ): void {
///   // choose the first unmet hint, then show or hide the tip plate and write the text.
/// }
/// ```
pub(super) fn tips(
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
