//! What gold buys on a pad:
//! better gear,
//! more planes,
//! and everything a plane carries.
//! Nothing is
//! free,
//! and there is only one plane of every kind.
//! The planes that stand here are the one on the pad and all spares;
//! each is loaded by itself.
use super::planes::{KINDS, Kind, Load, Plane, Status, bury, fly_parked, join, launch, stranded};
use super::*;
use crate::tuning as t;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Offer {
    /// One of the three upgrades of a kind of plane.
    Arm(Kind, u8),
    Bombs,
    Hull,
    Wings,
    /// Room for more fuel,
    /// shots and bombs.
    /// What goes in is bought by itself.
    Stores,
    /// Another plane,
    /// undamaged and with nothing on board.
    /// It waits with the spares.
    Plane(Kind),
}
/// Gear that every plane has.
pub const GEAR: [Offer; 4] = [Offer::Bombs, Offer::Hull, Offer::Wings, Offer::Stores];

/// Choices made in the shop.
/// Planes that stand here have numbers:
/// 0 is the plane on the pad,
/// the
/// spares come after it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Buy(Offer),
    /// Give one of the planes this load.
    /// What is missing is bought,
    /// what is too much stays behind
    /// and pays nothing.
    Load { slot: u8, load: Load },
    /// Paint one of the planes gold.
    Gild { slot: u8 },
    /// Leave in the plane `first`.
    /// `second` flies along if no other plane is out.
    TakeOff { first: u8, second: Option<u8> },
    /// Leave this plane parked and fly the other one.
    FlyOther,
}

/// What an offer costs now,
/// or nothing if there is no more of it.
pub fn price_of(up: &Upgrades, o: Offer) -> Option<u32> {
    match o {
        // For a plane that is yours. One that is lost needs no better gun.
        Offer::Arm(k, i) => t::PRICE_ARM.get(*up.of(k).get(i as usize)?).copied().filter(|_| up.has(k)),
        Offer::Bombs => t::PRICE_BOMBS.get(up.bombs).copied(),
        Offer::Hull => t::PRICE_HULL.get(up.hull).copied(),
        Offer::Wings => t::PRICE_WINGS.get(up.wings).copied(),
        Offer::Stores => t::PRICE_STORES.get(up.stores).copied(),
        Offer::Plane(k) => Some(k.craft().price).filter(|_| up.planes[k.number()] == Stock::ForSale),
    }
}
/// Most planes that can wait on the ground:
/// one of every kind,
/// but for the one on the pad.
pub const MOST_SPARES: usize = KINDS.len() - 1;

pub fn plug(app: &mut App) {
    app.add_message::<Order>().add_systems(Update, serve.run_if(in_state(Mode::Shop)));
}

fn all(world: &mut World) -> Vec<(Entity, Plane)> {
    let list = in_order(world.query_filtered::<(Entity, &Body), With<Plane>>().iter(world));
    list.into_iter().map(|e| (e, world.get::<Plane>(e).unwrap().clone())).filter(|x| x.1.status != Status::Lost).collect()
}
/// The planes that stand here,
/// by number.
pub fn here(world: &mut World) -> Vec<Plane> {
    let mut v: Vec<Plane> = all(world).into_iter().map(|x| x.1).filter(|p| p.lead && matches!(p.status, Status::Parked(_))).collect();
    v.extend(world.resource::<Hangar>().0.iter().cloned());
    v
}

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
                if take_off(world, first as usize, second.map(|s| s as usize)) {
                    world.resource_mut::<NextState<Mode>>().set(Mode::Fly);
                }
            }
            Order::FlyOther => {
                let planes = all(world);
                let Some((other, p)) = planes.iter().find(|(_, p)| !p.lead && (p.flying() || p.fuel > 0.0)) else { continue };
                if p.flying() {
                    let y = world.resource::<Scroll>().y;
                    for (e, _) in &planes {
                        let at = world.get::<Body>(*e).unwrap().pos.y;
                        let mut p = world.get_mut::<Plane>(*e).unwrap();
                        p.lead = e == other;
                        p.safe = p.safe.max(t::SAFE_START);
                        p.ahead = if p.lead { at - y } else { 0.0 };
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
    stranded(planes.iter().map(|x| &x.1), world.resource::<Hangar>(), &Wallet { gold, earned: 0 })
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
    true
}

/// Load one plane,
/// repairs included.
/// Says whether there was gold for it.
pub fn load(world: &mut World, slot: usize, want: Load) -> bool {
    let list = here(world);
    let Some(p) = list.get(slot) else { return false };
    let want = want.within(&Load::most(p.kind, world.resource::<Upgrades>()));
    let cost = p.cost(&want);
    if world.resource::<Wallet>().gold < cost {
        return false;
    }
    world.resource_mut::<Wallet>().gold -= cost;
    if slot == 0 {
        let e = all(world).into_iter().find(|x| x.1.lead).unwrap().0;
        world.get_mut::<Plane>(e).unwrap().change(&want);
    } else {
        world.resource_mut::<Hangar>().0[slot - 1].change(&want);
    }
    true
}

/// Paint one plane gold.
/// Says whether there was gold for it.
pub fn gild(world: &mut World, slot: usize) -> bool {
    let gold = world.resource::<Wallet>().gold;
    if gold < t::GOLD_PAINT || here(world).get(slot).is_none_or(|p| p.gold) || stuck(world, gold - t::GOLD_PAINT) {
        return false;
    }
    world.resource_mut::<Wallet>().gold -= t::GOLD_PAINT;
    if slot == 0 {
        let e = all(world).into_iter().find(|x| x.1.lead).unwrap().0;
        world.get_mut::<Plane>(e).unwrap().gold = true;
    } else {
        world.resource_mut::<Hangar>().0[slot - 1].gold = true;
    }
    true
}

/// Leave the pad.
/// Nobody leaves with an empty tank.
pub fn take_off(world: &mut World, first: usize, second: Option<usize>) -> bool {
    bury(world);
    let list = here(world);
    let dry = |i: usize| list.get(i).is_none_or(|p| p.fuel <= 0.0);
    let out = all(world).len() > 1;
    if dry(first) || second.is_some_and(|s| s == first || dry(s) || out) {
        return false;
    }
    let e = all(world).into_iter().find(|x| x.1.lead).unwrap().0;
    let mut now = world.get_mut::<Plane>(e).unwrap();
    let (status, safe) = (now.status, now.safe);
    *now = Plane { status, safe, lead: true, ..list[first].clone() };
    let rest: Vec<Plane> = list.iter().enumerate().filter(|(i, _)| *i != first && Some(*i) != second).map(|(_, p)| Plane { status: Status::Parked(0), lead: false, bank: 0.0, nose: 0.0, ..p.clone() }).collect();
    world.resource_mut::<Hangar>().0 = rest;
    if let Some(s) = second {
        join(world, list[s].clone());
    }
    launch(world);
    true
}

/// Share out gold over the planes `fly`:
/// fuel first,
/// then what the weapon uses up,
/// repairs and bombs,
/// `share` of
/// a full load at most.
/// Gives a load for every plane that stands here.
/// The others stay as they are.
pub fn fill(planes: &[Plane], fly: &[usize], up: &Upgrades, gold: u32, share: f32) -> Vec<Load> {
    let mut out: Vec<Load> = planes.iter().map(|p| p.load()).collect();
    let spent = |out: &[Load]| planes.iter().zip(out).map(|(p, l)| p.cost(l)).sum::<u32>();
    for k in [0.6f32, 1.0] {
        let k = k * share;
        for part in 0..4 {
            for &i in fly {
                let Some(p) = planes.get(i) else { continue };
                let m = Load::most(p.kind, up);
                let most = |n: u32| (n as f32 * k).ceil() as u32;
                // As much as there is gold for: halve the step until it fits.
                // A bomber's bombs are its shots.
                let part = if p.kind.arm().feed() == super::arms::Feed::Bombs { [0, 3, 2, 1][part] } else { part };
                let (now, want) = match part {
                    0 => (out[i].fuel, most(m.fuel)),
                    1 => (out[i].ammo, most(m.ammo)),
                    2 => (out[i].hull, most(m.hull)),
                    _ => (out[i].bombs, most(m.bombs)),
                };
                let set = |out: &mut Vec<Load>, v: u32| match part {
                    0 => out[i].fuel = v,
                    1 => out[i].ammo = v,
                    2 => out[i].hull = v,
                    _ => out[i].bombs = v,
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
    out
}

/// Every plane kind as an offer.
pub fn planes_for_sale() -> impl Iterator<Item = Offer> {
    KINDS.into_iter().map(Offer::Plane)
}
