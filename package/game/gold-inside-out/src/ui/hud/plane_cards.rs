//! The plane cards and their gauges.
//!
//! What:
//!     `plane_cards.rs` holds `sorted`,
//!     which orders the planes with the one you fly first,
//!     `no_shots`,
//!     which hides the shots gauge on a plane that fires none,
//!     and `cards`,
//!     which refreshes every card picture,
//!     gauge bar,
//!     spare icon and card text each frame.
//! Why:
//!     One system writes every changing plane readout,
//!     so the cards show the same state the rules hold and cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function sorted(planes): [Entity, Plane, Body][];
//! function noShots(planes, up, boxes): void;
//! function cards(planes, up, hangar, ...): void;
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
///     `sorted` takes an iterator over planes and returns a vector of every plane that is not lost,
///     with the plane you fly first and the rest in body id order.
///     The lifetime `'a` says the returned references borrow the input planes for as long as the caller keeps them.
/// Why:
///     Cards,
///     map icons and gauge bars all read one order,
///     so slot zero is always the plane the player flies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sorted(planes: Iterable<[Entity, Plane, Body]>): [Entity, Plane, Body][] {
///   return [...planes].filter(([, p]) => p.status !== Status.Lost).sort((a, b) => ...);
/// }
/// ```
pub(super) fn sorted<'a>(planes: impl Iterator<Item = (Entity, &'a Plane, &'a Body)>) -> Vec<(Entity, &'a Plane, &'a Body)> {
    let mut v: Vec<_> = planes.filter(|x| x.1.status != Status::Lost).collect();
    v.sort_by_key(|x| (!x.1.lead, x.2.id));
    v
}

/// What:
///     `no_shots` hides or shows the shots gauge on each plane card.
///     A plane kind with no shots to load hides its shots half,
///     and a plane that fires shots shows it.
/// Why:
///     A plane that fires none has more room for its fuel,
///     because that gauge is the one it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShots(planes: Query<[Entity, Plane, Body]>, up: Upgrades, boxes: Query<[ShotsOf, Node]>): void {
///   const list = sorted(planes.iter());
///   for (const [b, node] of boxes) { node.display = list[b.slot]?.maxAmmo === 0 ? 'None' : 'Flex'; }
/// }
/// ```
pub(super) fn no_shots(planes: Query<(Entity, &Plane, &Body)>, up: Res<Upgrades>, mut boxes: Query<(&ShotsOf, &mut Node)>) {
    let list = sorted(planes.iter());
    for (b, mut n) in &mut boxes {
        let none = list.get(b.0).is_some_and(|(_, p, _)| Load::most(p.kind, &up).ammo == 0);
        let d = if none { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
}

/// What:
///     `cards` refreshes every plane card,
///     spare icon,
///     gauge bar and card text from the current planes and upgrades.
///     It shows only the cards that have a plane,
///     sets each picture to the plane kind,
///     shows the spare plate while the hangar has planes,
///     and sets bar widths and colours from the remaining shares.
///     A hull bar is teal when the share is greater than 0.55 of full hull,
///     gold when greater than 0.28,
///     and rose otherwise.
///     A fuel bar is gold until a fuel warning is given,
///     then alternates between rose and dim rose.
///     An ammo bar is gold when its share is greater than the tuning low share,
///     alternates between rose and dim rose while low,
///     and is solid rose at empty.
///     The blink runs five cycles per second and is on for 0.6 of each cycle.
///     Bombs turn rose when at most one fifth of the full rack is left.
///     The key hint shows `Parked` in dim colour when the second plane is parked and lies outside the band
///     from 70 units behind to 150 units ahead of the view,
///     and else it shows the swap key in teal.
/// Why:
///     One system writes every changing plane readout,
///     so the cards show the same state the rules hold and cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cards(planes, up, hangar, time, icons, hand, scroll, cards, pics, bars, spares, shelf, text): void {
///   // update display, images, widths, colours and words from sorted(planes).
/// }
/// ```
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn cards(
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
