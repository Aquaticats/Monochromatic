//! In which order to wreck the valley.
//! Every second that a factory stands costs hull,
//! so what matters
//! is not the nearest building but the way through all of them that leaves the fewest factories
//! building for the shortest time.
//! The way is found by trying many,
//! the most promising ones on and on.
use super::planes::thirst;
use super::sites::Sites;
use super::*;
use crate::tuning as t;
use crate::world::buildings::Kind as Built;

/// How much what stands there makes a pilot's life harder in every second,
/// next to 1 for the valley
/// itself.
fn menace(k: Built) -> f32 {
    match k {
        Built::Hangar => 0.4,
        Built::TankWorks | Built::Shipyard | Built::Yard => 0.14,
        Built::MineWorks => 0.10,
        Built::Spire => 0.05,
        _ => 0.0,
    }
}
/// Seconds that a building costs on top of its hull,
/// for what surrounds it.
fn trouble(k: Built) -> f32 {
    match k {
        Built::MineWorks => 3.0,
        Built::Shipyard => 3.0,
        _ => 0.0,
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
    pub back: f32,
    /// Bombs are enough for one of them from any side.
    pub over: bool,
    /// Fuel on board that is not kept for the way home,
    /// a full tank,
    /// and what its weapon burns in a second.
    pub fuel: f32,
    pub tank: f32,
    pub flame: f32,
    /// Pads that it may use up on the way.
    pub pads: u32,
}
/// Seconds that a visit to a pad for more fuel takes,
/// and what every unit of fuel that is missing in the end
/// costs:
/// who runs dry out there gets nothing done any more.
const REFUEL: f32 = 9.0;
const DRY: f32 = 2.0;
/// How fast a plane is while it brings a building down,
/// about.
const AT_IT: f32 = 14.0;

#[derive(Clone, Copy)]
struct Way {
    cost: f32,
    done: u64,
    menace: f32,
    y: f32,
    deep: bool,
    first: usize,
    fuel: f32,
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
    struct Goal {
        i: usize,
        y: f32,
        kill: f32,
        menace: f32,
        gold: f32,
    }
    let list: Vec<Goal> = (0..terrain.sites.len())
        .filter(|&i| t::site_stats(terrain.sites[i].kind).goal && sites.standing(i) && sites.list[i].burns.rest() < sites.list[i].hull && !skip(i))
        .map(|i| {
            let s = &terrain.sites[i];
            let l = &sites.list[i];
            Goal { i, y: s.pos.y, kill: (l.hull - l.burns.rest()) / force.power + 1.2 + trouble(s.kind) + late(i), menace: menace(s.kind), gold: t::site_stats(s.kind).gold as f32 }
        })
        .collect();
    let all: f32 = list.iter().map(|g| g.menace).sum::<f32>();
    let mut ways = vec![Way { cost: 0.0, done: 0, menace: all, y, deep: y > GUARDS.0, first: usize::MAX, fuel: force.fuel, pads: force.pads }];
    let deep = (need.max(1) as usize).min(list.len());
    for k in 0..deep {
        let mut more: Vec<Way> = Vec::with_capacity(ways.len() * list.len());
        for w in &ways {
            for (n, g) in list.iter().enumerate().filter(|(n, _)| w.done & (1 << n) == 0) {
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
        more.sort_by(|a, b| a.cost.total_cmp(&b.cost).then(a.done.cmp(&b.done)));
        ways.clear();
        for w in more {
            // The same buildings wrecked and the same place: the cheaper way is enough.
            if ways.iter().all(|v| v.done != w.done || (v.y - w.y).abs() > 1.0) {
                ways.push(w);
                if ways.len() == WAYS {
                    break;
                }
            }
        }
    }
    // It ends on a pad.
    let pad = |w: &Way| {
        let far = |i: usize| terrain.sites[i].pos.y - w.y;
        let cost = |d: f32| {
            let (time, burn) = if d >= 0.0 { (d / force.ahead, thirst(force.ahead)) } else { (-d / force.back, thirst(-force.back)) };
            let short = (time * burn - w.fuel.max(0.0)).max(0.0);
            time.min(60.0) * (1.0 + w.menace) + short * DRY
        };
        (0..terrain.sites.len()).filter(|&i| terrain.sites[i].kind == Built::Pad && !sites.list[i].mine).map(|i| cost(far(i))).fold(f32::MAX, f32::min).min(600.0)
    };
    ways.into_iter().filter(|w| w.first != usize::MAX).map(|w| (w.cost + pad(&w), w.first)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|w| w.1)
}
