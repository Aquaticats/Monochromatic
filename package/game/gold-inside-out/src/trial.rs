//! Whole games without a window,
//! many at once:
//! for measuring how strong the planes are and how well they are flown.
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use crate::game::{bot::*, pilot::{Style, Styles}, planes::*, *};
use crate::tuning as t;
use crate::world::terrain::Terrain;
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

/// The plane that a game starts with,
/// and those that the computer buys,
/// in that order.
#[derive(Clone, Debug)]
pub struct Squad {
    pub name: String,
    pub first: Kind,
    pub fleet: Vec<Kind>,
    /// The computer picks what to buy.
    pub own: bool,
    /// Shuffle the fleet:
    /// every game buys in an order of its own.
    pub mixed: bool,
}
pub fn kind(n: &str) -> Option<Kind> {
    KINDS.into_iter().find(|k| k.name().eq_ignore_ascii_case(n))
}
impl Squad {
    /// `kestrel/tempest/cinder` starts in a Kestrel and buys those two.
    /// `kestrel` buys what goes best with it,
    /// `kestrel/-` nothing,
    /// and `kestrel/?` all others in another order each game.
    /// `kestrel/tempest/?` buys
    /// the Tempest first.
    pub fn read(s: &str) -> Option<Squad> {
        let mut p = s.split('/');
        let first = kind(p.next()?)?;
        let (mut fleet, mut mixed) = (Vec::new(), false);
        let rest: Vec<&str> = p.collect();
        for n in &rest {
            match *n {
                "-" => {}
                "?" => mixed = true,
                n => fleet.push(kind(n)?),
            }
        }
        Some(Squad { name: s.into(), first, fleet, own: rest.is_empty(), mixed })
    }
    /// Who flies game number `n`,
    /// and buys planes for it.
    pub fn bot(&self, n: u32) -> Bot {
        if self.own { Bot::new() } else { Bot::with(&self.buys(n)) }
    }
    /// What game number `n` buys.
    pub fn buys(&self, n: u32) -> Vec<Kind> {
        let mut v = self.fleet.clone();
        if self.mixed {
            let mut rest: Vec<Kind> = KINDS.into_iter().filter(|&k| k != self.first && !v.contains(&k)).collect();
            let mut dice = 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(n as u64 + 1);
            while !rest.is_empty() {
                dice = dice.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                v.push(rest.swap_remove((dice >> 33) as usize % rest.len()));
            }
        }
        v
    }
}
/// What planes of one kind did in a game.
#[derive(Clone, Copy, Default, Debug)]
pub struct Did {
    pub air: f32,
    pub lost: u32,
    pub buildings: u32,
    pub machines: u32,
    pub hurt: f32,
    pub bought: u32,
    /// Harm done to buildings and to machines.
    pub walls: f32,
    pub foes: f32,
    /// Seconds in the air too slow for its wings to carry anything,
    /// and those of them tail first.
    pub still: f32,
    pub back: f32,
    /// Fuel burnt,
    /// leaks and flames included,
    /// and seconds in the air with a dry tank.
    pub burnt: f32,
    pub dry: f32,
}
#[derive(Clone, Debug)]
pub struct Game {
    pub won: bool,
    pub time: f32,
    pub lost: u32,
    pub wrecked: u32,
    /// Gold spent on loads and repairs,
    /// on planes,
    /// and on gear.
    pub loads: u32,
    pub planes: u32,
    pub gear: u32,
    pub left: u32,
    pub last: String,
    pub did: [Did; 8],
    /// Harm that your planes took,
    /// by who did it (see `SOURCES`).
    pub harm: [f32; SOURCES.len()],
    /// Gold earned.
    pub earned: u32,
    pub log: String,
}
pub const SOURCES: [&str; 10] = ["crystal", "tank", "prism", "seeker", "8 (wraith, scarab, boat, Tempest)", "golem", "mine", "crash", "copies", "fire, skid"];
/// Whose shot it was,
/// by what it does to a hull.
fn source(a: f32, cause: Cause) -> usize {
    match a {
        a if a.is_infinite() => 7,
        _ if matches!(cause, Cause::Fire | Cause::Skid) => 9,
        a if a == t::CRYSTAL.shot_damage => 0,
        a if a == t::TANK.shot_damage => 1,
        a if a == t::PRISM.shot_damage => 2,
        a if a == t::SEEKER.shot_damage => 3,
        a if a == t::WRAITH.shot_damage => 4,
        a if [t::RIVAL_CINDER, t::RIVAL_SCYTHE, t::RIVAL_BROADSIDE, t::RIVAL_FALCON].iter().any(|r| (a - r.shot_damage).abs() < 0.3) => 8,
        a if a <= t::GOLEM.shot_damage => 5,
        _ => 6,
    }
}

pub fn play(land: &Terrain, s: &Squad, styles: &Styles, late: f32, up: usize, gold: u32) -> Game {
    let mut app = App::new();
    let mut land = land.clone();
    land.unseen = true;
    app.insert_resource(land).add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin, BotPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    let mut bot = s.bot(late as u32);
    (bot.late, bot.pause) = (late / 60.0, 1);
    app.insert_resource(bot).insert_resource(styles.clone());
    one_thread(&mut app);
    app.update();
    app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
    app.update();
    let w = app.world_mut();
    if up > 0 {
        let mut u = w.resource_mut::<Upgrades>();
        *u = Upgrades { planes: u.planes, arms: [[up.min(3); 3]; MOST_KINDS], bombs: up.min(2), hull: up.min(3), wings: up.min(2), stores: up.min(2) };
    }
    w.resource_mut::<Wallet>().gold = gold;
    start_in(w, s.first);
    let ups = *w.resource::<Upgrades>();
    let mut did = [Did::default(); 8];
    let mut was = Tally::default();
    let (mut planes, mut gear, mut lost) = (0, 0, 0);
    let mut log = String::new();
    let mut ups = ups;
    let mut hangar = 0usize;
    let mut said = ups;
    let mut ear = app.world().resource::<Messages<Hit>>().get_cursor();
    let mut kinds = [None::<Kind>; 2];
    let mut tanks = [None::<f32>; 2];
    let mut harm = [0.0; SOURCES.len()];
    loop {
        app.update();
        let w = app.world_mut();
        w.resource_mut::<Messages<Fx>>().clear();
        let mode = *w.resource::<State<Mode>>().get();
        let now = *w.resource::<Tally>();
        let g = *w.resource::<Goals>();
        // Who did it: the kinds of both planes before this step.
        for (k, a, b) in [(kinds[0], now.lead, was.lead), (kinds[1], now.wing, was.wing)] {
            let Some(k) = k else { continue };
            let d = &mut did[k.number()];
            d.buildings += a.buildings - b.buildings;
            d.machines += a.machines - b.machines;
            d.hurt += a.hurt - b.hurt;
        }
        for h in ear.read(w.resource::<Messages<Hit>>()) {
            if let Hit::Plane { amount, cause, .. } = *h {
                let k = source(amount, cause);
                harm[k] += if amount.is_infinite() { 1.0 } else { amount };
            }
            let (lead, walls, foes) = match *h {
                Hit::Foe { amount, lead, .. } => (lead, 0.0, amount),
                Hit::Site { amount, lead, .. } => (lead, amount, 0.0),
                Hit::Scorch { what: blaze::Lit::Site(_), amount, lead } => (lead, amount, 0.0),
                Hit::Scorch { what: blaze::Lit::Foe(_), amount, lead } => (lead, 0.0, amount),
                Hit::Blast { amount, lead, .. } => (lead, amount, 0.0),
                _ => continue,
            };
            if let Some(k) = kinds[if lead { 0 } else { 1 }] {
                did[k.number()].walls += walls;
                did[k.number()].foes += foes;
            }
        }
        was = now;
        if g.planes_lost > lost {
            lost = g.planes_lost;
            let (k, why) = g.last.unwrap();
            did[k.number()].lost += 1;
            use std::fmt::Write;
            let at = w.resource::<Scroll>().y;
            let _ = write!(log, " {}:{why:?}@{:.0}s/y{at:.0}/w{}", k.name(), g.seconds, g.wrecked);
        }
        if mode == Mode::Fly {
            kinds = [None; 2];
            let mut now_in = [None; 2];
            for p in w.query::<&Plane>().iter(w).filter(|p| p.flying()) {
                kinds[if p.lead { 0 } else { 1 }] = Some(p.kind);
                let d = &mut did[p.kind.number()];
                let v = p.air.vel.y;
                for (sum, yes) in [(&mut d.air, true), (&mut d.still, v < t::WINGS_FROM), (&mut d.back, v < -1.0), (&mut d.dry, p.fuel <= 0.0)] {
                    *sum += yes as u32 as f32 / 60.0;
                }
                // Only what is less than a moment ago: after a swap or a visit to a pad it is another tank.
                let k = if p.lead { 0 } else { 1 };
                d.burnt += tanks[k].map_or(0.0, |was| was - p.fuel).clamp(0.0, 0.5);
                now_in[k] = Some(p.fuel);
            }
            tanks = now_in;
            hangar = w.resource::<Hangar>().0.len();
        } else if mode == Mode::Shop {
            // What was bought since the last step.
            let new = *w.resource::<Upgrades>();
            let o = shop::Offer::Hull;
            if new.hull > ups.hull {
                gear += shop::price_of(&ups, o).unwrap();
            }
            for (o, n, b) in [(shop::Offer::Bombs, new.bombs, ups.bombs), (shop::Offer::Wings, new.wings, ups.wings), (shop::Offer::Stores, new.stores, ups.stores)] {
                if n > b {
                    gear += shop::price_of(&ups, o).unwrap();
                }
            }
            for k in KINDS {
                for i in 0..3 {
                    if new.of(k)[i] > ups.of(k)[i] {
                        gear += shop::price_of(&ups, shop::Offer::Arm(k, i as u8)).unwrap();
                    }
                }
            }
            ups = new;
            let list = &w.resource::<Hangar>().0;
            if list.len() > hangar {
                for p in &list[hangar..] {
                    planes += p.kind.craft().price;
                    did[p.kind.number()].bought += 1;
                }
            }
            hangar = list.len();
            if ups != said {
                use std::fmt::Write;
                let g = w.resource::<Goals>();
                let _ = write!(log, " [{:.0}s w{} H{}B{}W{}S{} {} left {}]", g.seconds, g.wrecked, ups.hull, ups.bombs, ups.wings, ups.stores, KINDS.iter().filter(|k| ups.has(**k)).map(|&k| format!("{}{:?}", &k.name()[..2], ups.of(k))).collect::<Vec<_>>().join(" "), w.resource::<Wallet>().gold);
                said = ups;
            }
        }
        if matches!(mode, Mode::Won | Mode::Lost) || g.seconds > 900.0 {
            let wallet = *w.resource::<Wallet>();
            return Game { won: mode == Mode::Won, time: g.seconds, lost: g.planes_lost, wrecked: g.wrecked, loads: (gold + wallet.earned).saturating_sub(wallet.gold + planes + gear), planes, gear, left: wallet.gold, last: g.last.map_or(String::new(), |l| format!("{:?}", l.1)), did, harm, earned: wallet.earned, log };
        }
    }
}

impl Game {
    /// How much a squadron did before its last plane fell:
    /// buildings wrecked,
    /// as a share of what a win takes,
    /// and
    /// something on top for a win.
    /// Finer than `score` for planes that fly alone and seldom win.
    pub fn done(&self) -> f32 {
        self.wrecked as f32 / 18.0 + if self.won { 0.35 + 0.15 * (1.0 - self.time / 300.0).clamp(-1.0, 1.0) } else { 0.0 }
    }
    /// One number for how it went:
    /// 1 for a win and a little more for a quick one that lost few planes,
    /// and
    /// less than half for a loss,
    /// by how much was in ruins.
    pub fn score(&self) -> f32 {
        if self.won { 1.0 + 0.25 * (1.0 - self.time / 300.0).clamp(-1.0, 1.0) - 0.02 * self.lost as f32 } else { 0.45 * self.wrecked as f32 / 18.0 }
    }
}
pub fn average(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len().max(1) as f32
}
/// Play these games on all cores:
/// a number to know it by,
/// the squadron,
/// how each kind is flown,
/// and how much
/// later than usual it starts,
/// in steps.
/// With `up` they begin with every upgrade that many steps up.
pub fn many<T: Sync>(land: &Terrain, jobs: &[(T, Squad, [Style; MOST_KINDS], f32)], up: usize) -> Vec<Game> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Game)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |x| x.get()) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((_, squad, styles, late)) = jobs.get(i) else { break };
                    let g = play(land, squad, &Styles(*styles), *late, up, 0);
                    done.lock().unwrap().push((i, g));
                }
            });
        }
    });
    let mut v = done.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}
