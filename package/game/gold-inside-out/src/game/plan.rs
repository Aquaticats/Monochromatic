//! In which order to wreck the valley.
//! Every second that a factory stands costs hull,
//! so what matters
//! is not the nearest building but the way through all of them that leaves the fewest factories
//! building for the shortest time.
//! The way is found by trying many,
//! the most promising ones on and on.
/// What:
///     `use super::planes::thirst;` brings `thirst` from `src/game/planes.rs`,
///     the function that says how much fuel a plane uses in one second at a given speed.
/// Why:
///     The planner charges every trip and every attack what its fuel costs in that time,
///     so a way that runs dry is not chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thirst } from './planes';
/// ```
use super::planes::thirst;
/// What:
///     `use super::sites::Sites;` brings the `Sites` resource from `src/game/sites.rs`,
///     which holds the live hull,
///     fall and pad state of every building site.
/// Why:
///     The planner looks at standing buildings,
///     how much fire will still take from them,
///     and which pads are still open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::*;` brings the shared rules names from `src/game/mod.rs`.
///     That holds the `Terrain` height map from `src/world/terrain.rs`,
///     with the list of building sites and the water height,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The planner reads where every building stands and how high the land is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use crate::tuning as t;` gives `src/tuning.rs` the short name `t`.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     The planner reads what a building is worth and how long its fall takes from those shared numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `use crate::world::buildings::Kind as Built;` brings the `Kind` enum,
///     the building kinds from `src/world/buildings.rs`,
///     under the shorter name `Built`.
///     Its variants name every building kind.
/// Why:
///     The planner asks whether a site is a pad and how much each kind of building makes the valley harder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;

/// How much what stands there makes a pilot's life harder in every second,
/// next to 1 for the valley
/// itself.
fn menace(k: Built) -> f32 {
    match k {
        Built::Hangar => return 0.4,
        Built::TankWorks | Built::Shipyard | Built::Yard => return 0.14,
        Built::MineWorks => return 0.10,
        Built::Spire => return 0.05,
        _ => return 0.0,
    }
}
/// Seconds that a building costs on top of its hull,
/// for what surrounds it.
fn trouble(k: Built) -> f32 {
    match k {
        Built::MineWorks => return 3.0,
        Built::Shipyard => return 3.0,
        _ => return 0.0,
    }
}
/// What a pilot can do about buildings.
#[derive(Clone, Copy, Debug)]
pub struct Force {
    /// Harm in a second while it is at it.
    pub power: f32,
    /// How fast it flies from one to the next,
    /// forward and back.
    pub ahead: f32,
    /// How fast it flies back down the valley,
    /// in game units a second.
    pub back: f32,
    /// Bombs are enough for one of them from any side.
    pub over: bool,
    /// Fuel on board that is not kept for the way home,
    /// a full tank,
    /// and what its weapon burns in a second.
    pub fuel: f32,
    /// How much fuel a full tank holds.
    pub tank: f32,
    /// What its weapon burns in a second,
    /// as fuel is counted.
    pub flame: f32,
    /// Pads that it may use up on the way.
    pub pads: u32,
}
/// Seconds that a visit to a pad for more fuel takes,
/// and what every unit of fuel that is missing in the end
/// costs:
/// who runs dry out there gets nothing done any more.
const REFUEL: f32 = 9.0;
/// What:
///     `DRY` is what every unit of fuel missing at the end of a way costs the plan,
///     in weighted seconds.
/// Why:
///     A plane that runs dry out in the valley gets nothing done any more,
///     so the planner treats a shortfall as worse than the seconds it would save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DRY = 2.0;
/// ```
const DRY: f32 = 2.0;
/// How fast a plane is while it brings a building down,
/// about.
const AT_IT: f32 = 14.0;

/// What:
///     `Way` is one partial route through the valley in the planner's search,
///     from the plane's place at the start to the last building it wrecks.
/// Why:
///     The search keeps many such routes side by side and extends each with one more building,
///     so one route has to hold its cost,
///     what it has wrecked,
///     where it ends and what fuel it has left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Way = {
///   cost: number; done: bigint; menace: number; y: number;
///   deep: boolean; first: number; fuel: number; pads: number;
/// };
/// ```
#[derive(Clone, Copy)]
struct Way {
    /// The cost of this way so far,
    /// in weighted seconds.
    cost: f32,
    /// Bit mask of the candidates wrecked so far,
    /// by index in the candidate list.
    done: u64,
    /// Sum of the trouble of every candidate still standing,
    /// for every second from now on.
    menace: f32,
    /// Where along the valley the last building stands,
    /// in game units.
    y: f32,
    /// True once the way has gone past `GUARDS.0`,
    /// where the enemy's best flyers wait.
    deep: bool,
    /// The building this way goes for first,
    /// or `usize::MAX` while it wrecked none.
    first: usize,
    /// Fuel left after this way,
    /// negative when it ends short.
    fuel: f32,
    /// Pads it may still use up on the way.
    pads: u32,
}
/// From how far up the valley on the enemy's best flyers wait,
/// his copies of your planes,
/// and how much harder
/// they make every second from then on.
/// Whoever goes there early has all of them at once,
/// on top of everything
/// that he left standing on the way.
const GUARDS: (f32, f32) = (1800.0, 1.5);
/// Ways that are followed on at the same time.
const WAYS: usize = 20;
/// From how far in front an attack on a building starts.
const RUN: f32 = 55.0;

/// The building to go for next,
/// so that `need` of them fall with the least harm on the way.
/// `now` is the
/// one it is after already,
/// and `late` the seconds that a building costs for what floats around it.
pub fn next(terrain: &Terrain, sites: &Sites, y: f32, need: u32, force: Force, now: Option<usize>, late: impl Fn(usize) -> f32, skip: impl Fn(usize) -> bool) -> Option<usize> {
    /// What:
    ///     `Goal` is one candidate building that the planner may wreck next,
    ///     with what it costs and brings.
    /// Why:
    ///     The search extends routes over these fixed candidates without recomputing each building's numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Goal = { i: number; y: number; kill: number; menace: number; gold: number };
    /// ```
    struct Goal {
        /// Index of this building in the terrain's site list.
        i: usize,
        /// Where along the valley it stands,
        /// in game units.
        y: f32,
        /// Seconds to bring it down with this force,
        /// including its delay and surrounding trouble.
        kill: f32,
        /// How much its standing makes every second harder.
        menace: f32,
        /// Gold it pays when wrecked.
        gold: f32,
    }
    let list: Vec<Goal> = (0..terrain.sites.len())
        .filter(|&i| return t::site_stats(terrain.sites[i].kind).goal && sites.standing(i) && sites.list[i].burns.rest() < sites.list[i].hull && !skip(i))
        .map(|i| {
            let s = &terrain.sites[i];
            let l = &sites.list[i];
            return Goal { i, y: s.pos.y, kill: (l.hull - l.burns.rest()) / force.power + 1.2 + trouble(s.kind) + late(i), menace: menace(s.kind), gold: t::site_stats(s.kind).gold as f32 }
        })
        .collect();
    let all: f32 = list.iter().map(|g| return g.menace).sum::<f32>();
    let mut ways = vec![Way { cost: 0.0, done: 0, menace: all, y, deep: y > GUARDS.0, first: usize::MAX, fuel: force.fuel, pads: force.pads }];
    let deep = (need.max(1) as usize).min(list.len());
    for k in 0..deep {
        let mut more: Vec<Way> = Vec::with_capacity(ways.len() * list.len());
        for w in &ways {
            for (n, g) in list.iter().enumerate().filter(|(n, _)| return w.done & (1 << n) == 0) {
                let from = g.y - RUN;
                let trip = if force.over && g.y < w.y { (w.y - g.y) / force.back + 0.3 } else if from >= w.y { (from - w.y) / force.ahead } else { (w.y - from).min(RUN * 2.0) / force.back * 0.5 + (w.y - from - RUN * 2.0).max(0.0) / force.back + 0.8 };
                let mut time = trip + g.kill;
                // Is there enough fuel for that? If not, a pad has to come first, as long as there is one to spare.
                let (mut fuel, mut pads) = (w.fuel - trip * thirst(if from >= w.y { force.ahead } else { -force.back }) - g.kill * (thirst(AT_IT) + force.flame), w.pads);
                if fuel < 0.0 && pads > 0 {
                    (fuel, pads) = (fuel + force.tank, pads - 1);
                    time += REFUEL;
                }
                let short = ((-fuel).max(0.0) - (-w.fuel).max(0.0)).max(0.0);
                let stay = if k == 0 && now == Some(g.i) { 1.5 } else { 0.0 };
                more.push(Way {
                    // Gold buys planes and hull, so it is worth a little time.
                    cost: w.cost + (time - stay) * (1.0 + w.menace) - g.gold * 0.012 + short * DRY,
                    fuel,
                    pads,
                    done: w.done | 1 << n,
                    menace: w.menace - g.menace + if g.y > GUARDS.0 && !w.deep { GUARDS.1 } else { 0.0 },
                    y: g.y,
                    deep: w.deep || g.y > GUARDS.0,
                    first: if k == 0 { g.i } else { w.first },
                });
            }
        }
        more.sort_by(|a, b| return a.cost.total_cmp(&b.cost).then(a.done.cmp(&b.done)));
        ways.clear();
        for w in more {
            // The same buildings wrecked and the same place: the cheaper way is enough.
            if ways.iter().all(|v| return v.done != w.done || (v.y - w.y).abs() > 1.0) {
                ways.push(w);
                if ways.len() == WAYS {
                    break;
                }
            }
        }
    }
    // It ends on a pad.
    let pad = |w: &Way| {
        let far = |i: usize| return terrain.sites[i].pos.y - w.y;
        let cost = |d: f32| {
            let (time, burn) = if d >= 0.0 { (d / force.ahead, thirst(force.ahead)) } else { (-d / force.back, thirst(-force.back)) };
            let short = (time * burn - w.fuel.max(0.0)).max(0.0);
            return time.min(60.0) * (1.0 + w.menace) + short * DRY
        };
        return (0..terrain.sites.len()).filter(|&i| return terrain.sites[i].kind == Built::Pad && !sites.list[i].mine).map(|i| return cost(far(i))).fold(f32::MAX, f32::min).min(600.0)
    };
    return ways.into_iter().filter(|w| return w.first != usize::MAX).map(|w| return (w.cost + pad(&w), w.first)).min_by(|a, b| return a.0.total_cmp(&b.0)).map(|w| return w.1)
}
