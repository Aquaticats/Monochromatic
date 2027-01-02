//! What gold buys on a pad:
//! better gear,
//! more planes,
//! and everything a plane carries.
//! Nothing is free,
//! and there is only one plane of every kind.
//! The planes that stand here are the one on the pad and all spares;
//! each is loaded by itself.
//!
//! What:
//!     The shop rules:
//!     the offers and their prices,
//!     the orders the player or the computer sends,
//!     and the code that applies each order to the planes on the pad.
//! Why:
//!     Gold is spent only on a pad,
//!     so buying,
//!     loading,
//!     painting,
//!     taking off and swapping planes all live here behind `Mode::Shop`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Offer = { kind: 'Arm'; plane: Kind; step: number } | { kind: 'Bombs' } | ...;
//! type Order = { kind: 'Buy'; offer: Offer } | { kind: 'Load'; slot: number; load: Load } | ...;
//! function priceOf(up: Upgrades, o: Offer): number | null;
//! ```
/// What:
///     Ten names from `src/game/planes.rs`:
///     `KINDS` is the array of all eight plane kinds in shop order,
///     `Kind` is the enum of plane kinds,
///     `Load` is a record of whole hull,
///     fuel,
///     shots and bombs,
///     `Plane` is the component holding one plane's state,
///     `Status` says flying,
///     parked or lost,
///     `bury` removes lost plane entities,
///     `fly_parked` makes a parked plane the one you fly,
///     `join` brings a second plane into the air,
///     `launch` takes the lead plane off the pad and closes the pad,
///     and `stranded` says no plane can fly and gold cannot buy fuel.
/// Why:
///     The shop changes the planes on the pad and checks whether a purchase would strand the player,
///     so it needs all of these operations and types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KINDS, Kind, Load, Plane, Status, bury, flyParked, join, launch, stranded } from '../planes';
/// ```
use super::planes::{KINDS, Kind, Load, Plane, Status, bury, fly_parked, join, launch, stranded};
/// What:
///     `use super::*;` brings the names of the parent module `game` (`src/game/mod.rs`) into this module:
///     the rule resources `Upgrades`,
///     `Stock`,
///     `Wallet`,
///     `Hangar`,
///     `Mode` and `Scroll`,
///     the helper `in_order`,
///     and the Bevy names the parent imported,
///     such as `App`,
///     `Plugin`,
///     `Update`,
///     `State`,
///     `NextState` and `Messages`.
/// Why:
///     This file is part of the rules and uses the same resources and Bevy system types without a long import list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from './index';
/// ```
use super::*;
/// What:
///     `t` is the game's tuning module `src/tuning.rs`,
///     renamed to a short alias.
///     It holds every number worth changing and the price tables for upgrades and gold paint.
/// Why:
///     `price_of` reads `PRICE_ARM`,
///     `PRICE_BOMBS`,
///     `PRICE_HULL`,
///     `PRICE_WINGS` and `PRICE_STORES`,
///     while `serve` and `gild` use `SAFE_START` and `GOLD_PAINT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../../tuning';
/// ```
use crate::tuning as t;

/// What:
///     `Offer` is one thing for sale on a pad:
///     one of a plane kind's three weapon upgrades,
///     a global upgrade of bombs,
///     hull,
///     wings or stores,
///     or another plane.
///     It is a Rust enum whose variants carry different fields,
///     like a TypeScript discriminated union.
/// Why:
///     Prices,
///     shop buttons and the computer's buying plan all name a thing the same way,
///     and `price_of` answers `None` when it is no longer for sale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Offer =
///   | { kind: 'Arm'; plane: Kind; step: number }
///   | { kind: 'Bombs' } | { kind: 'Hull' } | { kind: 'Wings' } | { kind: 'Stores' }
///   | { kind: 'Plane'; plane: Kind };
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Offer {
    /// One of the three upgrades of a kind of plane.
    Arm(/** The plane kind whose weapon this upgrade belongs to. */ Kind, /** Which of its three upgrades as a number from 0 to 2. */ u8),
    /// A bigger bomb rack for every plane.
    Bombs,
    /// Thicker hull plates for every plane.
    Hull,
    /// Better wings for every plane:
    /// quicker steering and climbing.
    Wings,
    /// Room for more fuel,
    /// shots and bombs.
    /// What goes in is bought by itself.
    Stores,
    /// Another plane,
    /// undamaged and with nothing on board.
    /// It waits with the spares.
    Plane(/** The kind of plane to buy. */ Kind),
}
/// Gear that every plane has.
pub const GEAR: [Offer; 4] = [Offer::Bombs, Offer::Hull, Offer::Wings, Offer::Stores];

/// Choices made in the shop.
/// Planes that stand here have numbers:
/// 0 is the plane on the pad,
/// the spares come after it.
///
/// What:
///     `Order` is one choice made in the shop,
///     sent as a Bevy message:
///     buy an offer,
///     load a plane,
///     paint a plane gold,
///     take off in one or two planes,
///     or swap to the other plane.
///     It is an enum whose variants carry the choice's numbers and load,
///     like a TypeScript discriminated union.
/// Why:
///     The shop menu,
///     the computer pilot and recorded tapes all send these messages,
///     and `serve` applies them only while the shop is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Order =
///   | { kind: 'Buy'; offer: Offer }
///   | { kind: 'Load'; slot: number; load: Load }
///   | { kind: 'Gild'; slot: number }
///   | { kind: 'TakeOff'; first: number; second: number | null }
///   | { kind: 'FlyOther' };
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Buy one offer.
    Buy(/** The offer to buy. */ Offer),
    /// Give one of the planes this load.
    /// What is missing is bought,
    /// what is too much stays behind
    /// and pays nothing.
    Load { /** The plane's number among those standing here. */ slot: u8, /** The load to give that plane. */ load: Load },
    /// Paint one of the planes gold.
    Gild { /** The plane's number among those standing here. */ slot: u8 },
    /// Leave in the plane `first`.
    /// `second` flies along if no other plane is out.
    TakeOff { /** The plane's number to leave in. */ first: u8, /** The plane's number that flies along or nothing for alone. */ second: Option<u8> },
    /// Leave this plane parked and fly the other one.
    FlyOther,
}

/// What an offer costs now,
/// or nothing if there is no more of it.
pub fn price_of(up: &Upgrades, o: Offer) -> Option<u32> {
    match o {
        // For a plane that is yours. One that is lost needs no better gun.
        Offer::Arm(k, i) => return t::PRICE_ARM.get(*up.of(k).get(i as usize)?).copied().filter(|_| return up.has(k)),
        Offer::Bombs => return t::PRICE_BOMBS.get(up.bombs).copied(),
        Offer::Hull => return t::PRICE_HULL.get(up.hull).copied(),
        Offer::Wings => return t::PRICE_WINGS.get(up.wings).copied(),
        Offer::Stores => return t::PRICE_STORES.get(up.stores).copied(),
        Offer::Plane(k) => return Some(k.craft().price).filter(|_| return up.planes[k.number()] == Stock::ForSale),
    }
}
/// Most planes that can wait on the ground:
/// one of every kind,
/// but for the one on the pad.
pub const MOST_SPARES: usize = KINDS.len() - 1;

/// What:
///     `plug` registers the shop with a Bevy app.
///     It adds the `Order` message type and the `serve` system in `Update`,
///     running only while in `Mode::Shop`.
/// Why:
///     Orders come from many places as messages,
///     and the shop rules must apply them only while the shop is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void {
///   app.addMessage(Order);
///   app.update(serve, { runIf: inState(Mode.Shop) });
/// }
/// ```
pub fn plug(app: &mut App) {
    app.add_message::<Order>().add_systems(Update, serve.run_if(in_state(Mode::Shop)));
}

/// What:
///     `all` returns every spawned plane entity in arrival order,
///     with a copy of its `Plane` state,
///     skipping planes whose status is `Lost`.
///     An entity is Bevy's numbered handle to one object in the world;
///     `Entity` pairs with the plane here so the shop can change it later.
/// Why:
///     `here`,
///     `serve`,
///     `buy`,
///     `gild` and `take_off` need the current plane entities to count them,
///     swap the lead flag or replace a plane's state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function all(world: World): Array<[Entity, Plane]> {
///   return inOrder(world.query([Entity, Body], With(Plane)))
///     .map((e) => [e, world.get(Plane, e).clone()])
///     .filter(([, p]) => p.status !== Status.Lost);
/// }
/// ```
fn all(world: &mut World) -> Vec<(Entity, Plane)> {
    let list = in_order(world.query_filtered::<(Entity, &Body), With<Plane>>().iter(world));
    return list.into_iter().map(|e| return (e, world.get::<Plane>(e).unwrap().clone())).filter(|x| return x.1.status != Status::Lost).collect()
}
/// The planes that stand here,
/// by number.
pub fn here(world: &mut World) -> Vec<Plane> {
    let mut v: Vec<Plane> = all(world).into_iter().map(|x| return x.1).filter(|p| return p.lead && matches!(p.status, Status::Parked(_))).collect();
    v.extend(world.resource::<Hangar>().0.iter().cloned());
    return v
}

/// What:
///     `serve` applies the shop orders of this frame.
///     It drains the `Order` messages and runs each in turn:
///     `Buy`,
///     `Load`,
///     `Gild`,
///     `TakeOff` and `FlyOther`.
///     A successful take-off asks for `Mode::Fly`.
///     It stops when the mode is no longer `Shop` or a state change is still pending,
///     dropping the orders not yet applied.
/// Why:
///     Every choice goes through one system that may fail for lack of gold or a full pad,
///     and recording each order to the tape happens here in the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serve(world: World): void {
///   for (const o of world.drainMessages(Order)) {
///     if (world.mode !== Mode.Shop || world.nextStatePending()) return;
///     noteOrder(world, o);
///     switch (o.kind) {
///       case 'Buy': buy(world, o.offer); break;
///       // ...and the other four orders
///     }
///   }
/// }
/// ```
pub fn serve(world: &mut World) {
    let orders: Vec<Order> = world.resource_mut::<Messages<Order>>().drain().collect();
    for o in orders {
        if *world.resource::<State<Mode>>().get() != Mode::Shop || matches!(world.resource::<NextState<Mode>>(), NextState::Pending(_)) {
            return;
        }
        super::tape::note_order(world, o);
        match o {
            Order::Buy(offer) => {
                buy(world, offer);
            }
            Order::Load { slot, load } => {
                self::load(world, slot as usize, load);
            }
            Order::Gild { slot } => {
                gild(world, slot as usize);
            }
            Order::TakeOff { first, second } => {
                if take_off(world, first as usize, second.map(|s| return s as usize)) {
                    world.resource_mut::<NextState<Mode>>().set(Mode::Fly);
                }
            }
            Order::FlyOther => {
                let planes = all(world);
                let Some((other, p)) = planes.iter().find(|(_, p)| return !p.lead && (p.flying() || p.fuel > 0.0)) else { continue };
                if p.flying() {
                    let y = world.resource::<Scroll>().y;
                    for (e, _) in &planes {
                        let at = world.get::<Body>(*e).unwrap().pos.y;
                        let mut plane = world.get_mut::<Plane>(*e).unwrap();
                        plane.lead = e == other;
                        plane.safe = plane.safe.max(t::SAFE_START);
                        plane.ahead = if plane.lead { at - y } else { 0.0 };
                    }
                } else {
                    fly_parked(world, *other);
                }
                world.resource_mut::<NextState<Mode>>().set(Mode::Fly);
            }
        }
    }
}

/// Would this leave you on the ground with a dry tank and no gold?
fn stuck(world: &mut World, gold: u32) -> bool {
    let planes = all(world);
    return stranded(planes.iter().map(|x| return &x.1), world.resource::<Hangar>(), &Wallet { gold, earned: 0 })
}

/// Buy one thing.
/// Says whether it worked.
pub fn buy(world: &mut World, offer: Offer) -> bool {
    bury(world);
    let Some(cost) = price_of(world.resource::<Upgrades>(), offer) else { return false };
    let gold = world.resource::<Wallet>().gold;
    if gold < cost || stuck(world, gold - cost) {
        return false;
    }
    world.resource_mut::<Wallet>().gold -= cost;
    let list = all(world);
    let mut up = world.resource_mut::<Upgrades>();
    match offer {
        Offer::Arm(k, i) => up.arms[k.number()][i as usize] += 1,
        Offer::Bombs => up.bombs += 1,
        Offer::Wings => up.wings += 1,
        Offer::Stores => up.stores += 1,
        Offer::Hull => {
            // The new plates go on whole.
            up.hull += 1;
            for (e, _) in list {
                let mut p = world.get_mut::<Plane>(e).unwrap();
                p.hull += p.kind.craft().hull * t::HULL_STEP;
            }
            for p in &mut world.resource_mut::<Hangar>().0 {
                p.hull += p.kind.craft().hull * t::HULL_STEP;
            }
        }
        Offer::Plane(k) => {
            up.planes[k.number()] = Stock::Yours;
            let mut p = Plane::new(k);
            p.hull = super::planes::full_hull(k, &up);
            world.resource_mut::<Hangar>().0.push(p);
        }
    }
    return true
}

/// Load one plane,
/// repairs included.
/// Says whether there was gold for it.
pub fn load(world: &mut World, slot: usize, want: Load) -> bool {
    let list = here(world);
    let Some(p) = list.get(slot) else { return false };
    let fitted = want.within(&Load::most(p.kind, world.resource::<Upgrades>()));
    let cost = p.cost(&fitted);
    if world.resource::<Wallet>().gold < cost {
        return false;
    }
    world.resource_mut::<Wallet>().gold -= cost;
    if slot == 0 {
        let e = all(world).into_iter().find(|x| return x.1.lead).unwrap().0;
        world.get_mut::<Plane>(e).unwrap().change(&fitted);
    } else {
        world.resource_mut::<Hangar>().0[slot - 1].change(&fitted);
    }
    return true
}

/// Paint one plane gold.
/// Says whether there was gold for it.
pub fn gild(world: &mut World, slot: usize) -> bool {
    let gold = world.resource::<Wallet>().gold;
    if gold < t::GOLD_PAINT || here(world).get(slot).is_none_or(|p| return p.gold) || stuck(world, gold - t::GOLD_PAINT) {
        return false;
    }
    world.resource_mut::<Wallet>().gold -= t::GOLD_PAINT;
    if slot == 0 {
        let e = all(world).into_iter().find(|x| return x.1.lead).unwrap().0;
        world.get_mut::<Plane>(e).unwrap().gold = true;
    } else {
        world.resource_mut::<Hangar>().0[slot - 1].gold = true;
    }
    return true
}

/// Leave the pad.
/// Nobody leaves with an empty tank.
pub fn take_off(world: &mut World, first: usize, second: Option<usize>) -> bool {
    bury(world);
    let list = here(world);
    let dry = |i: usize| return list.get(i).is_none_or(|p| return p.fuel <= 0.0);
    let out = all(world).len() > 1;
    if dry(first) || second.is_some_and(|s| return s == first || dry(s) || out) {
        return false;
    }
    let e = all(world).into_iter().find(|x| return x.1.lead).unwrap().0;
    let mut now = world.get_mut::<Plane>(e).unwrap();
    let (status, safe) = (now.status, now.safe);
    *now = Plane { status, safe, lead: true, ..list[first].clone() };
    let rest: Vec<Plane> = list.iter().enumerate().filter(|(i, _)| return *i != first && Some(*i) != second).map(|(_, p)| return Plane { status: Status::Parked(0), lead: false, bank: 0.0, nose: 0.0, ..p.clone() }).collect();
    world.resource_mut::<Hangar>().0 = rest;
    if let Some(s) = second {
        join(world, list[s].clone());
    }
    launch(world);
    return true
}

/// Share out gold over the planes `fly`:
/// fuel first,
/// then what the weapon uses up,
/// repairs and bombs,
/// `share` of a full load at most.
/// Gives a load for every plane that stands here.
/// The others stay as they are.
pub fn fill(planes: &[Plane], fly: &[usize], up: &Upgrades, gold: u32, share: f32) -> Vec<Load> {
    let mut out: Vec<Load> = planes.iter().map(|p| return p.load()).collect();
    let spent = |loads: &[Load]| return planes.iter().zip(loads).map(|(p, load)| return p.cost(load)).sum::<u32>();
    for scale in [0.6f32, 1.0] {
        let share_used = scale * share;
        for part_index in 0..4 {
            for &i in fly {
                let Some(p) = planes.get(i) else { continue };
                let m = Load::most(p.kind, up);
                let most = |n: u32| return (n as f32 * share_used).ceil() as u32;
                // As much as there is gold for: halve the step until it fits.
                // A bomber's bombs are its shots.
                let part = if p.kind.arm().feed() == super::arms::Feed::Bombs { [0, 3, 2, 1][part_index] } else { part_index };
                let (now, want) = match part {
                    0 => (out[i].fuel, most(m.fuel)),
                    1 => (out[i].ammo, most(m.ammo)),
                    2 => (out[i].hull, most(m.hull)),
                    _ => (out[i].bombs, most(m.bombs)),
                };
                let set = |loads: &mut Vec<Load>, v: u32| match part {
                    0 => loads[i].fuel = v,
                    1 => loads[i].ammo = v,
                    2 => loads[i].hull = v,
                    _ => loads[i].bombs = v,
                };
                let (mut lo, mut hi) = (now, want.max(now));
                while lo < hi {
                    let mid = (lo + hi).div_ceil(2);
                    set(&mut out, mid);
                    if spent(&out) <= gold { lo = mid } else { hi = mid - 1 }
                }
                set(&mut out, lo);
            }
        }
    }
    return out
}

/// Every plane kind as an offer.
pub fn planes_for_sale() -> impl Iterator<Item = Offer> {
    return KINDS.into_iter().map(Offer::Plane)
}
