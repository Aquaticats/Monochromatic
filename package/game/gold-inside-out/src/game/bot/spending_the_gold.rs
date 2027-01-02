//! What the autopilot buys in the shop with its gold.
//!
//! What:
//!     `spending_the_gold.rs` holds the system `shop`:
//!     it presses the orders the bot queued,
//!     then decides what to buy next,
//!     which planes to load and which one to fly on.
//! Why:
//!     The computer buys by the same shop the player uses,
//!     so one system turns its ranking into `Order` messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shop(bot, wallet, up, hangar, goals, styles, terrain, sites, planes, orders, wait) { /* ... */ }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/bot.rs` holds:
///     `Bot` and `Spend` for the bot that buys,
///     `Offer` and `Order` for what it may buy and presses,
///     `fill` and `price_of` for the shop's own sums,
///     and `seems` and `worn` from the parts beside this file.
/// Why:
///     `shop` ranks the offers with `seems`,
///     finds a load with `fill`,
///     and asks `worn` whether the other plane wants to land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bot from './index';
/// ```
use super::*;

/// Spend the gold,
/// then go on.
#[allow(clippy::too_many_arguments)]
pub(super) fn shop(mut bot: ResMut<Bot>, wallet: Res<Wallet>, up: Res<Upgrades>, hangar: Res<Hangar>, (goals, styles): (Res<Goals>, Res<Styles>), (terrain, sites): (Res<Terrain>, Res<Sites>), planes: Query<(Entity, &Plane, &Body)>, mut orders: MessageWriter<Order>, mut wait: Local<u32>) {
    *wait += 1;
    if *wait < bot.pause {
        return;
    }
    *wait = 0;
    bot.home = false;
    if let Some(o) = bot.todo.pop_front() {
        // The other one comes down next, on a pad of its own, if there is one to spare.
        bot.home = o == Order::FlyOther && !goals.met() && sites.open_pads(&terrain) > 1;
        orders.write(o);
        return;
    }
    let all: Vec<Plane> = in_order(planes.iter().map(|(e, _, b)| return (e, b))).into_iter().map(|e| return planes.get(e).expect("every plane in the order came from this query, so it is still there").1.clone()).filter(|p| return p.status != Status::Lost).collect();
    let other = all.iter().find(|p| return !p.lead);
    let mut here: Vec<Plane> = all.iter().filter(|p| return p.lead).cloned().collect();
    here.extend(hangar.0.iter().cloned());
    let gold = wallet.gold;
    // The plane on the pad flies on, unless it is nearly gone and a better one waits.
    let hurt = |p: &Plane| return p.hull / full_hull(p.kind, &up);
    let first = if here.len() > 1 && hurt(&here[0]) < 0.5 && gold < 60 { (0..here.len()).filter(|&i| return here[i].fuel > 0.0 || gold > 30).max_by(|&a, &b| return hurt(&here[a]).total_cmp(&hurt(&here[b]))).unwrap_or(0) } else { 0 };
    // Two only when there is a pad for each of them to end on.
    let second = if other.is_none() && sites.open_pads(&terrain) >= 2 { (0..here.len()).find(|&i| return i != first) } else { None };
    let fly: Vec<usize> = std::iter::once(first).chain(second).collect();
    let cost = |l: &[Load]| return here.iter().zip(l).map(|(p, load)| return p.cost(load)).sum::<u32>();
    // The next plane, if there are pads for two of them to end on.
    let mine: Vec<Kind> = here.iter().chain(other).map(|p| return p.kind).collect();
    let wanted = bot.wants(&mine, &up).filter(|_| return sites.open_pads(&terrain) >= 2);
    // What it wants, the most useful for its price first: also gear for the weapons of those that fly.
    let list: Vec<Offer> = {
        let mut kinds = vec![here[first].kind];
        kinds.extend(second.map(|i| return here[i].kind).or(other.map(|p| return p.kind)).filter(|&k| return k != here[first].kind));
        let mut v: Vec<Offer> = kinds.iter().flat_map(|&k| return k.arm().order().map(|i| return Offer::Arm(k, i))).collect();
        v.extend([Offer::Hull, Offer::Bombs, Offer::Stores, Offer::Wings]);
        v.extend(wanted.map(Offer::Plane));
        let worth = |o: Offer| return price_of(&up, o).map_or(f32::MAX, |c| return seems(o, c, mine.len() - 1, here[first].kind, &styles));
        v.sort_by(|&a, &b| return worth(a).total_cmp(&worth(b)));
        v
    };
    let saving = bot.spend == Spend::Sensible && matches!(list.first(), Some(Offer::Plane(_)));
    // A new plane is no use to one that goes down itself: first what this one needs.
    let most = |share: f32| return fill(&here, &fly, &up, gold, share);
    let base = most(if saving { FULL } else { 0.75 });
    // The other plane lands next if it needs that and a pad is near: it wants its share of the gold.
    let next = other.filter(|p| return p.flying() && !goals.met() && worn(p, &up)).filter(|_| {
        let y = planes.iter().find(|(_, p, _)| return !p.lead && p.flying()).map_or(0.0, |x| return x.2.pos.y);
        return sites.open_pads(&terrain) > 2 && (0..terrain.sites.len()).any(|i| return terrain.sites[i].kind == Built::Pad && !sites.list[i].mine && (-60.0..300.0).contains(&(terrain.sites[i].pos.y - y)))
    });
    let share = next.map_or(0, |p| return p.cost(&Load::most(p.kind, &up)));
    // A spare without fuel is no spare: they get a good part of a load as soon as there is gold for it.
    let waiting: Vec<usize> = (0..here.len()).filter(|i| return !fly.contains(i)).collect();
    let stock = |loads: Vec<Load>| -> Vec<Load> {
        let more = fill(&here, &waiting, &up, gold.saturating_sub(cost(&loads)), 0.6);
        return loads.iter().zip(more).enumerate().map(|(i, (a, b))| if waiting.contains(&i) { return b } else { return *a }).collect()
    };
    let stocked = stock(base);
    let spare = (gold - cost(&stocked)).saturating_sub(share);
    // Gold paint it leaves to you. Given away for nothing, on the lighter of two planes it won 240 of 264 games, on
    // the heavier one 233, and without any 234: that is chance. At its price, 133 of 144 against 134.
    if bot.spend == Spend::Sensible && !goals.met() {
        for o in list {
            let Some(c) = price_of(&up, o) else { continue };
            // A plane needs fuel and shots as well.
            let extra = if matches!(o, Offer::Plane(_)) { FIRST_LOAD } else { 0 };
            // What was refused once is not asked for again.
            if c + extra <= spare && bot.asked != Some((o, gold)) {
                bot.asked = Some((o, gold));
                orders.write(Order::Buy(o));
                return;
            }
            // It saves up for a plane.
            if extra > 0 {
                break;
            }
        }
    }
    let loads = stock(if saving { stocked } else { fill(&here, &fly, &up, gold.saturating_sub(share).max(cost(&stocked)), 1.0) });
    if !goals.met() || other.is_none() {
        for (i, l) in loads.iter().enumerate() {
            if *l != here[i].load() {
                bot.todo.push_back(Order::Load { slot: i as u8, load: *l });
            }
        }
    }
    let dry = here.first().is_none_or(|p| return p.fuel <= 0.0 && loads[0].fuel == 0);
    // Without a pad for each to end on, this one stays here, and the other one goes on.
    let stay = !goals.met() && sites.open_pads(&terrain) < 2;
    bot.todo.push_back(if other.is_some_and(|p| return p.flying() && (goals.met() || next.is_some() || stay) || dry && p.fuel > 0.0) { Order::FlyOther } else { Order::TakeOff { first: first as u8, second: second.filter(|&s| return here[s].fuel > 0.0 || loads[s].fuel > 0).map(|s| return s as u8) } });
}
