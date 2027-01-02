//! The sheet a page shows.
//!
//! What:
//!     `what_a_page_shows.rs` holds `sheet_of`,
//!     which builds the `Sheet` of one page from the current state:
//!     its title,
//!     line,
//!     facts,
//!     rows,
//!     foot,
//!     side and tightness.
//! Why:
//!     `build` compares the new sheet with the last one
//!     and spawns nodes only when it changed,
//!     so the text of every page is written in one function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function sheetOf(page, hand, q, full, auto, wallet, up, goals, tally, hangar, planes, plan, open): Sheet;
//! ```
/// What:
///     `use super::*;` brings three names from the parent `src/ui/menu.rs`:
///     `Page`,
///     `Row` and `Sheet`.
/// Why:
///     `sheet_of` builds a `Sheet` of `Row`s for a `Page` from the current state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Row, Sheet } from './index';
/// ```
use super::*;

/// What:
///     `fn sheet_of(...) -> Sheet` builds everything one page shows from the current state:
///     the title,
///     the line under it,
///     the facts above the rows,
///     the rows themselves,
///     the foot note,
///     which side the panel stands on,
///     and whether the rows are tight or touch-sized.
/// Why:
///     `build` compares the new sheet with the last one it drew and spawns nodes only when it changed,
///     so every page's words and rows are decided in one place from the game state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sheetOf(page, hand, q, full, auto, wallet, up, goals, tally, hangar, planes, plan, open): Sheet;
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn sheet_of(page: Page, hand: Hand, q: &Quality, full: &Full, auto: &Auto, wallet: &Wallet, up: &Upgrades, goals: &Goals, tally: &Tally, hangar: &Hangar, planes: &[(Entity, Plane, Vec3)], plan: &Plan, open: usize) -> Sheet {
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
            let f = |a: &str, b: &str| return [a.to_string(), b.to_string(), String::new()];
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
            let f = |a: &str, b: &str, c: &str| return [a.to_string(), b.to_string(), c.to_string()];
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
            let on = |b: bool| if b { return "On" } else { return "Off" };
            let want = |w: Want| match w {
                Want::Auto => return "Auto",
                Want::On => return "On",
                Want::Off => return "Off",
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
            let f = |a: &str, b: String| return [a.to_string(), b, String::new()];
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
            let broke = goals.last.is_some_and(|x| return x.1 == Cause::Broke);
            let shut = goals.last.is_some_and(|x| return x.1 == Cause::NoPad);
            s.title = if broke { "Out of fuel, out of gold" } else if shut { "No pad left" } else { "Every plane is lost" }.into();
            s.line = goals.last.map_or(String::new(), |(k, c)| {
                let kind = k.name();
                match c {
                    Cause::Shots => return format!("Your last plane, the {kind}, was shot down."),
                    Cause::Fire => return format!("Your last plane, the {kind}, burnt up."),
                    Cause::Land => return format!("Your last plane, the {kind}, flew into the land."),
                    Cause::Tower => return format!("Your last plane, the {kind}, flew into a building."),
                    Cause::Water => return format!("Your last plane, the {kind}, fell into the water."),
                    Cause::Ram => return format!("Your last plane, the {kind}, flew into an enemy."),
                    Cause::Fuel => return format!("Your last plane, the {kind}, ran out of fuel."),
                    Cause::Skid => return format!("Your last plane, the {kind}, landed too fast."),
                    Cause::NoPad if goals.met() => return format!("The {kind} needs a pad to land on, and every one is used up."),
                    Cause::NoPad => return format!("Every pad is used up, so the {kind} could never land again."),
                    Cause::Broke => return format!("The {kind} stands on a pad with an empty tank, you have no gold for fuel, and no other plane can fly on."),
                }
            });
            let f = |a: &str, b: String| return [a.to_string(), b, String::new()];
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
                Page::Weapon(k) => ((0..3).map(|i| return Offer::Arm(k, i)).collect(), format!("{}: {}", k.name(), k.arm().name().to_lowercase()), format!("For your {}", k.name())),
                Page::Gear => (GEAR.to_vec(), "Better gear".into(), "For every plane you own, now and later".into()),
                _ => (planes_for_sale().collect(), "More planes".into(), "Only one of each. Fuel, shots and bombs are extra.".into()),
            };
            (s.title, s.line) = (title, line);
            if page == Page::Gear {
                // The weapons first: each kind of plane has upgrades of its own.
                let mine: Vec<Kind> = KINDS.into_iter().filter(|&k| return up.has(k)).collect();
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
                        Offer::Plane(k) if up.has(k) => return "Yours".into(),
                        Offer::Plane(_) => return "Lost".into(),
                        _ => return "Full".into(),
                    },
                    |c| return c.to_string(),
                );
                r.open = cost.is_some_and(|c| return c <= wallet.gold);
                s.rows.push(r);
            }
            s.rows.push(Row::new(Act::Back, if matches!(page, Page::Weapon(_)) { "Back to better gear" } else { "Back to loading" }).gap());
        }
        Page::Gold => {
            (s.title, s.line) = ("Gold paint".into(), "For one plane, inside and out. Enemies go for a golden plane first. It is lost with the plane.".into());
            s.side = side_of(planes);
            let mut list: Vec<&Plane> = planes.iter().map(|x| return &x.1).filter(|p| return p.lead && !p.flying()).collect();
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
            let mut list: Vec<Plane> = planes.iter().map(|x| return x.1.clone()).filter(|p| return p.lead && !p.flying()).collect();
            list.extend(hangar.0.iter().cloned());
            let other = planes.iter().find(|x| return !x.1.lead).map(|x| return &x.1);
            s.title = "On the pad".into();
            let cost = plan.cost(&list);
            s.line = if goals.met() && other.is_some_and(|p| return p.flying()) {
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
                r.gap = i > 0 && (first || second || !tight || s.rows.last().is_some_and(|last_row| return last_row.bar.is_some()));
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
                    let mut part_row = Row::new(Act::Part(i, k), if k == 3 { "Repairs" } else { name }).right(if gold > 0 { gold.to_string() } else { String::new() });
                    part_row.coin = gold > 0;
                    part_row.note = want.to_string();
                    part_row.bar = Some((have as f32 / most as f32, want as f32 / most as f32));
                    s.rows.push(part_row);
                }
            }
            s.rows.push(Row::new(Act::Open(Page::Gear), "Better gear").gap());
            s.rows.push(Row::new(Act::Open(Page::Planes), "More planes"));
            s.rows.push(Row::new(Act::Open(Page::Gold), "Gold paint"));
            let dry = plan.loads.get(plan.first).is_none_or(|l| return l.fuel == 0);
            let pay = |r: Row| if cost > 0 { return Row { coin: true, ..r.right(cost.to_string()) } } else { return r.right(hand.word("Space", "A", "")) };
            let fly = other.filter(|other_plane| return other_plane.flying() || other_plane.fuel > 0.0).map(|other_plane| return Row::new(Act::Leave(true), format!("Fly the {}", other_plane.kind.name())).note(format!("The {} stays parked here, safe", list.first().map_or("plane", |first_plane| return first_plane.kind.name()))));
            // This pad shuts behind whoever leaves it. How many are left for those in the air then?
            let air = 1 + plan.second.is_some() as usize + other.is_some_and(|p| return p.flying()) as usize;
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
        s.rows.retain(|r| return !matches!(r.act, Act::Quit | Act::Full));
        s.rows.iter_mut().filter(|r| return r.act == Act::Open(Page::Keys)).for_each(|r| r.name = "Controls".into());
        s.tight = false;
    }
    return s
}
