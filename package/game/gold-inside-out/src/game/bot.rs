//! The computer flies your first plane too.
//! It presses the same keys a player has and sees what a
//! player sees:
//! it wrecks buildings,
//! lands each plane,
//! takes pads,
//! and spends the gold.
//! A setting turns it on,
//! and the tests use it to play from start to win.
use super::arms::{Feed, Look};
use super::foes::Foe;
use super::pilot::{Mind, Styles, Wish, fall_back, heavy_bomb, hunt, keeps, left, raid};
use super::planes::{KINDS, Kind, Load, MOST_KINDS, Plane, Status, closed_to, fuel_to_pad, full_hull, leak, touch_down};
use super::shop::{Offer, Order, fill, price_of};
use super::sights::angles_of;
use super::sites::Sites;
use super::ahead::Ahead;
use super::think::{Flight, bodies, glare, seen, steer as hold, stop_at};
use super::weapons::Shot;
use super::wing::{Coming, glide_home, good_bomb, on_the_way, spare_fuel};
use super::*;
use crate::tuning as t;
use crate::world::buildings::Kind as Built;
use std::collections::VecDeque;

/// What the autopilot spends its gold on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spend {
    /// Only what the planes need to fly on.
    Loads,
    Sensible,
}

/// How well two kinds do together,
/// by `Kind::number`:
/// about a hundred for a pair that wins every whole
/// game.
/// Alone all kinds are as strong as each other,
/// but one that is quick with buildings and falls to flyers
/// wants another beside it that shoots them down.
/// Found by playing twelve games or more with each pair.
#[rustfmt::skip]
const PAIRS: [[u8; MOST_KINDS]; MOST_KINDS] = [
    [0, 103, 106, 80, 100, 93, 104, 88],
    [103, 0, 106, 85, 110, 93, 111, 51],
    [106, 106, 0, 108, 106, 107, 110, 108],
    [80, 85, 108, 0, 100, 94, 86, 67],
    [100, 110, 106, 100, 0, 103, 95, 105],
    [93, 93, 107, 94, 103, 0, 98, 88],
    [104, 111, 110, 86, 95, 98, 0, 95],
    [88, 51, 108, 67, 105, 88, 95, 0],
];
/// How well a kind goes with those you have already.
fn goes_with(k: Kind, mates: &[Kind]) -> u32 {
    mates.iter().map(|m| PAIRS[k.number()][m.number()] as u32).sum()
}
/// How much each thing in the shop does for its price:
/// the less,
/// the sooner it is bought.
/// Two planes in the air
/// get far more done than one with better gear,
/// and each takes the fire off the other,
/// so the second plane
/// comes first of all.
/// After it come plates,
/// which help every plane there is or will be;
/// then a spare.
fn seems(o: Offer, price: u32, more: usize, flies: Kind, styles: &Styles) -> f32 {
    price as f32
        * match o {
            Offer::Plane(_) => [0.05, 0.6][more.min(1)],
            Offer::Hull => 0.4,
            Offer::Arm(k, _) => styles.0[k.number()].gear,
            Offer::Stores => styles.0[flies.number()].tanks,
            Offer::Bombs | Offer::Wings => 1.0,
        }
}
/// Fuel,
/// shots and bombs for a new plane,
/// about.
const FIRST_LOAD: u32 = 70;
/// Gold that makes it land though nothing is missing,
/// seconds in the air before that,
/// and buildings that it
/// wants to bring down between two landings:
/// each pad takes only one.
const WORTH_IT: u32 = 140;
const AT_WORK: f32 = 15.0;
const PER_PAD: u32 = 3;
/// The share of a full tank that it counts on for its work:
/// the rest takes it to the next pad.
const TANK_USE: f32 = 0.75;
/// How far it goes out of its way for a second plane.
const DETOUR: f32 = 400.0;
/// How full it loads before it buys a plane.
/// With a third of a load it had the second one sooner and won as often,
/// 239 of 288 games against 243,
/// but it lost more planes on the way.
const FULL: f32 = 0.92;

/// Add this to let the computer fly your plane.
#[derive(Resource, Clone, Debug)]
pub struct Bot {
    /// The planes it buys,
    /// in this order.
    /// Without one it takes whatever goes best with those it has.
    pub fleet: Option<Vec<Kind>>,
    pub spend: Spend,
    /// Slip away from shots.
    /// Without it the autopilot flies like somebody who never looks up.
    pub dodge: bool,
    /// Frames between two choices in the shop,
    /// so that whoever watches can follow.
    pub pause: u32,
    /// Seconds to wait before the first take-off.
    /// Only for trying out many games.
    pub late: f32,
    /// What it is after,
    /// and the seconds until it thinks over which building comes next.
    pub mind: Mind,
    think: f32,
    wait: f32,
    /// Seconds since it took off.
    out: f32,
    /// On the way to a pad for fuel,
    /// shots or repairs.
    home: bool,
    /// The last thing it bought,
    /// and the gold it had before.
    asked: Option<(Offer, u32)>,
    /// What is left to press in the shop.
    todo: VecDeque<Order>,
}
impl Default for Bot {
    fn default() -> Self {
        Bot::new()
    }
}
impl Bot {
    pub fn new() -> Self {
        Bot { fleet: None, spend: Spend::Sensible, dodge: true, pause: 6, late: 0.0, mind: Mind::default(), think: 0.0, wait: 0.0, out: 0.0, home: false, asked: None, todo: VecDeque::new() }
    }
    /// One that buys these planes,
    /// in this order.
    /// With none it goes on alone for as long as that one lasts.
    pub fn with(fleet: &[Kind]) -> Self {
        Bot { fleet: Some(fleet.to_vec()), ..Bot::new() }
    }
}

impl Bot {
    /// The plane that it buys next,
    /// beside those it has.
    fn wants(&self, mine: &[Kind], up: &Upgrades) -> Option<Kind> {
        let for_sale = |k: &Kind| price_of(up, Offer::Plane(*k)).is_some();
        match &self.fleet {
            Some(l) => l.iter().copied().find(for_sale),
            None => KINDS.into_iter().filter(for_sale).rev().max_by_key(|&k| goes_with(k, mine)),
        }
    }
    /// What it is up to,
    /// in a few words.
    /// For looking over its shoulder.
    pub fn says(&self) -> String {
        format!("{}site={:?} after={} back={:.0}", if self.home { "HOME " } else { "" }, self.mind.site.unwrap_or(99), self.mind.after, self.mind.back_to.unwrap_or(0.0)).replace(' ', "_")
    }
}

pub struct BotPlugin;
impl Plugin for BotPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, (steer, tell).chain().before(Step::Think).before(super::tape::play).before(super::tape::record).run_if(going.and_then(resource_exists::<Bot>)))
            .add_systems(Update, shop.before(super::shop::serve).run_if(in_state(Mode::Shop).and_then(resource_exists::<Bot>)));
    }
}

/// What it is after goes with the keys,
/// for the other plane and for the tape.
fn tell(bot: Res<Bot>, mut pilot: ResMut<Pilot>) {
    pilot.prime = bot.mind.site.map(|i| i as u16);
}

/// Would a visit to a pad do a plane good?
fn worn(p: &Plane, up: &Upgrades) -> bool {
    let m = Load::most(p.kind, up);
    p.hull < full_hull(p.kind, up) * 0.75 || p.fuel < m.fuel as f32 * 0.6 || p.ammo * 5 < m.ammo * 3 || p.bombs * 2 < m.bombs
}

/// Does a plane need a pad,
/// when the nearest one is this far?
/// Without gold a pad is no help,
/// and a
/// battered plane does more good where it is than on a long way to one.
fn needs(p: &Plane, up: &Upgrades, gold: u32, fuel: f32, way: f32, last: bool, home: f32) -> bool {
    let m = Load::most(p.kind, up);
    let armed = match p.kind.arm().feed() {
        Feed::Bombs => p.bombs * 12 > m.bombs,
        _ => m.ammo == 0 || p.ammo * 12 > m.ammo || p.bombs * 5 > m.bombs,
    };
    // The last plane goes home sooner.
    let hurt = if way < 280.0 { t::HOME } else if way < 430.0 { t::HOME * 0.6 } else { 0.0 } * if last { 1.4 } else { 1.0 } * home;
    p.fuel < fuel * 1.2 + 6.0 && gold >= 8 || gold >= 25 && (p.hull < full_hull(p.kind, up) * hurt || !armed && way < 600.0)
}

/// Can a plane still bring a building down?
fn armed(p: &Plane) -> bool {
    p.flying() && p.fuel > 0.0 && (p.has_shots() || p.bombs > 0)
}

#[allow(clippy::too_many_arguments)]
fn steer(
    time: Res<Time>,
    mut bot: ResMut<Bot>,
    mut pilot: ResMut<Pilot>,
    (scroll, wallet, hangar): (Res<Scroll>, Res<Wallet>, Res<Hangar>),
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    (goals, styles): (Res<Goals>, Res<Styles>),
    up: Res<Upgrades>,
    planes: Query<(&Plane, &Body)>,
    foes: Query<(Entity, &Foe, &Body), Without<Plane>>,
    shots: Query<(&Shot, &Body), Without<Plane>>,
) {
    let dt = time.delta_secs();
    *pilot = Pilot::default();
    let Some((p, b)) = planes.iter().find(|(p, _)| p.lead) else { return };
    let at = b.pos;
    let style = &styles.0[p.kind.number()];
    bot.out += dt;
    if let Status::Parked(_) = p.status {
        (bot.home, bot.out) = (false, 0.0);
        bot.wait += dt;
        if bot.wait > 0.4 + bot.late {
            bot.late = 0.0;
            pilot.climb = 1.0;
        }
        return;
    }
    bot.wait = 0.0;
    let flight = Flight::of(p, b, &up);
    let v = p.air.vel;
    let taken = closed_to(b.id, &sites, &terrain, planes.iter());
    // Every plane in the air needs one more pad to end on. Only the others are there for the shop.
    let air = planes.iter().filter(|(q, _)| q.flying()).count();
    let extra = sites.open_pads(&terrain).saturating_sub(air.max(planes.iter().filter(|(q, _)| q.status != Status::Lost).count()));
    let last = hangar.0.is_empty() && planes.iter().filter(|(q, _)| q.status != Status::Lost).count() < 2;
    // How far a pad is, counting that flying back is slower.
    let way = |d: f32| if d >= -6.0 { d } else { 25.0 - d * 2.0 };
    let must = |q: &Plane, y: f32| {
        let near = (0..terrain.sites.len()).filter(|&i| terrain.sites[i].kind == Built::Pad && !taken.contains(&i)).map(|i| way(terrain.sites[i].pos.y - y)).fold(f32::MAX, f32::min);
        needs(q, &up, wallet.gold, fuel_to_pad(&terrain, &taken, y, leak(q, &up)), near, last, styles.0[q.kind.number()].home)
    };
    // Pick up the plane that waits on a pad close by.
    let other = planes.iter().find(|(q, _)| !q.lead && q.status != Status::Lost);
    let fit = extra == 0 || !bot.home && !must(p, at.y);
    if let Some((q, qb)) = other
        && !goals.met()
        && fit
        && q.fuel > 0.0
        && at.z > 22.0
        && (matches!(q.status, Status::Parked(_)) && sites.open_pads(&terrain) >= 2 && (-60.0..140.0).contains(&(qb.pos.y - scroll.y)) || q.flying() && extra > 0 && must(q, qb.pos.y))
    {
        // Or take over the one that runs dry first, and bring it down.
        pilot.swap = true;
        return;
    }
    // Nothing left on board, and no pad to spare: down for good, and the other one finishes it. Where a pad is
    // free to load up, that comes first; until it gets there, the other one leads.
    let empty = !goals.met() && !armed(p) && other.is_some_and(|(q, _)| armed(q));
    let park = empty && extra == 0;
    if empty && !park && !bot.home && at.z > 22.0 {
        pilot.swap = true;
        return;
    }
    if let Some((q, qb)) = other
        && q.flying()
        && q.fuel <= 0.0
        && p.fuel > 0.0
        && qb.pos.z < terrain.surface(qb.pos.truncate()) + t::GEAR + 1.0
    {
        // It has rolled to a stop on a pad: setting it down is up to you.
        pilot.swap = true;
        return;
    }
    let list = seen(foes.iter(), scroll.y);
    let danger = bodies(&list);
    let coming = if bot.dodge { Ahead::see(at, &terrain, shots.iter(), foes.iter().map(|(_, f, b)| (f, b))) } else { default() };
    if !flight.frame.engine {
        *pilot = glide_home(&flight, &terrain, &taken, &danger, &coming, &list);
        return;
    }
    bot.home |= !fit;
    // Alone, it saves up for a second plane. As soon as there is enough for that, a pad close by comes before
    // anything else: gold in the pocket wins nothing.
    let most = Load::most(p.kind, &up);
    let saves = bot.spend == Spend::Sensible && !goals.met() && last && extra >= 2 && bot.wants(&[p.kind], &up).is_some();
    let enough = wallet.gold + t::pad_gold() >= t::PLANE_PRICE + FIRST_LOAD + (p.cost(&most) as f32 * FULL) as u32;
    bot.home |= saves && enough && (0..terrain.sites.len()).any(|i| terrain.sites[i].kind == Built::Pad && !taken.contains(&i) && (terrain.sites[i].pos.y - at.y).abs() < DETOUR);

    let arm = p.kind.arm();
    let ahead = |i: usize| terrain.sites[i].pos.y - at.y;
    let thrifty = (p.ammo as f32) < most.ammo as f32 * 0.10;

    // The next building. Thought over twice a second, and when the last one is down.
    let goal = |i: usize| t::site_stats(terrain.sites[i].kind).goal && sites.standing(i) && left(&sites, i) > 0.0;
    bot.think -= dt;
    bot.mind.patience(at, &terrain, &sites, v.y.abs() < 12.0, style.patience, dt);
    bot.mind.chase(&list, style.patience * 1.5, dt);
    if goals.met() {
        bot.mind.turn_to(None, &sites);
    } else if bot.think <= 0.0 || bot.mind.site.is_none_or(|i| !goal(i)) {
        let (blow, gap, _) = heavy_bomb(p, &up);
        let power = if p.has_shots() { arm.power(&up) * style.trust * 0.75 } else { 0.0 } + if p.bombs > 0 { blow / gap * 0.5 } else { 0.0 };
        let barred = |m: &super::pilot::Mind, i: usize| m.barred(i) && p.bombs as f32 * blow < left(&sites, i);
        let force = super::plan::Force {
            power: power.max(12.0),
            ahead: 58.0,
            back: 26.0,
            over: p.bombs as f32 * blow > 480.0,
            fuel: p.fuel - fuel_to_pad(&terrain, &taken, at.y, leak(p, &up)).min(p.fuel),
            tank: most.fuel as f32 * TANK_USE,
            flame: if arm.feed() == Feed::Fuel { t::FLAME_FUEL } else { 0.0 } + leak(p, &up),
            pads: extra as u32,
        };
        let next = super::plan::next(&terrain, &sites, at.y, goals.needed - goals.wrecked, force, bot.mind.site, |i| super::pilot::swarm(&list, terrain.sites[i].pos) as f32 * 0.5, |i| bot.mind.shuns(i) || barred(&bot.mind, i));
        // Nothing left that it can harm like this: bombs would do it.
        bot.home |= next.is_none() && extra > 0 && wallet.gold >= 25 && p.bombs < most.bombs && (0..terrain.sites.len()).any(|i| goal(i) && bot.mind.barred(i));
        bot.mind.turn_to(next, &sites);
        bot.mind.learn(p.kind, &terrain, &sites, &up, goal);
        bot.think = 0.5;
    }
    let mut site = bot.mind.site;

    // A pad: to end on, because something runs out, or because it lies on the way and there is
    // something to buy.
    // An enemy that hangs over a pad keeps you off it.
    let guarded = |i: usize| list.iter().any(|f| f.kind.flies() && f.at.truncate().distance(terrain.sites[i].pos) < 26.0);
    let far = |i: usize| way(ahead(i)) + if guarded(i) { 60.0 } else { 0.0 };
    let pads = || (0..terrain.sites.len()).filter(|&i| terrain.sites[i].kind == Built::Pad && !taken.contains(&i));
    let mut pad: Option<usize> = None;
    if goals.met() || bot.home && extra > 0 || park {
        pad = pads().min_by(|&a, &b| far(a).total_cmp(&far(b)));
    } else if extra > 0 {
        let tired = other.is_some_and(|(q, _)| q.flying() && worn(q, &up));
        // One is not used up for a little gold when nothing is missing.
        let plenty = extra as u32 * PER_PAD > goals.needed - goals.wrecked;
        if wallet.gold >= WORTH_IT && plenty && bot.out > AT_WORK || wallet.gold >= 50 && (worn(p, &up) || tired) {
            pad = pads().filter(|&i| (-10.0..260.0).contains(&ahead(i)) && site.is_none_or(|s| ahead(i) < ahead(s) || ahead(s) < -60.0)).min_by(|&a, &b| far(a).total_cmp(&far(b)));
            if tired && !worn(p, &up) && pad.is_some_and(|i| far(i) < 160.0) {
                // The other one needs it more.
                pilot.swap = true;
                bot.home = true;
                return;
            }
        }
    }
    if pad.is_some_and(|i| far(i) < 170.0) || pad.is_some() && (bot.home || park) {
        site = None;
    }

    let Coming { flying, falling, chased } = on_the_way(&terrain, shots.iter(), true);
    let spare = spare_fuel(p, fuel_to_pad(&terrain, &taken, at.y, leak(p, &up)));
    let mut look = Look { p, at, up: &up, terrain: &terrain, sites: &sites, foes: &list, flying, falling, chased, thrifty, spare, prime: site, grip: None, mate: None };
    look.grip = site.and_then(|i| bot.mind.grip(p.kind, &terrain, &sites, &up, i));

    // Nothing in particular: on along the valley, clear of the land.
    let mut wish = Wish { x: at.x * 0.8, z: 36.0f32.max(terrain.top(at.x, at.y + 50.0) + 9.0), speed: 70.0, pull: 0.0 };
    if let Some(i) = pad {
        let s = &terrain.sites[i];
        let d = s.pos.y - at.y;
        let top = s.base + s.tall + t::GEAR;
        bot.mind.back_to = None;
        if s.pos.distance(at.truncate()) < s.r * 0.9 {
            // Right above it.
            let aim = arm.pick(&look);
            *pilot = Pilot { guns: p.gun_ready() && aim.is_some(), aim: aim.map(angles_of), ..touch_down(&flight, s) };
            return;
        }
        if far(i) < 170.0 || site.is_none() {
            wish = Wish {
                x: s.pos.x,
                z: top + 9.0 + (d.abs() - s.r).clamp(0.0, 70.0) * 0.22,
                speed: stop_at(&flight, d - s.r * 0.3 * d.signum()).clamp(t::SPEED_MIN, 70.0),
                // Nothing it could hunt on the way there may hold it up.
                pull: if d.abs() < 110.0 { 9.0 } else if goals.met() || bot.home { 3.0 } else { 1.0 },
            };
        }
    }
    if let Some(i) = site {
        raid(&look, &flight, style, &mut bot.mind, i, &mut wish);
    }
    if !pad.is_some_and(|i| far(i) < 110.0) {
        hunt(&look, &flight, style, &mut bot.mind, &mut wish, |f| if f.mark == b.id { 1.2 } else { 1.0 });
    }
    fall_back(at, &mut bot.mind, &mut wish);
    wish.z = wish.z.min(t::CEILING - 1.0);
    let side = t::edge(wish.z) - 1.0;
    wish.x = wish.x.clamp(-side, side);
    let aims = style.keep > 0.0 && !pad.is_some_and(|i| far(i) < 110.0);
    let (stick, _) = hold(&flight, &terrain, Vec2::new(wish.x, wish.z), wish.speed, &danger, &coming, style.fear, |q| (if bot.dodge { glare(&list, q) } else { 0.0 }) - if aims { style.keep * keeps(&look, &bot.mind, q) } else { 0.0 });
    // The same judgement as the other plane's: fire and drop only when it will do some good.
    let aim = arm.pick(&look);
    *pilot = Pilot { guns: p.gun_ready() && aim.is_some(), aim: aim.map(angles_of), bombs: good_bomb(&look), ..stick };
}

/// Spend the gold,
/// then go on.
#[allow(clippy::too_many_arguments)]
fn shop(mut bot: ResMut<Bot>, wallet: Res<Wallet>, up: Res<Upgrades>, hangar: Res<Hangar>, (goals, styles): (Res<Goals>, Res<Styles>), (terrain, sites): (Res<Terrain>, Res<Sites>), planes: Query<(Entity, &Plane, &Body)>, mut orders: MessageWriter<Order>, mut wait: Local<u32>) {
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
    let all: Vec<Plane> = in_order(planes.iter().map(|(e, _, b)| (e, b))).into_iter().map(|e| planes.get(e).unwrap().1.clone()).filter(|p| p.status != Status::Lost).collect();
    let other = all.iter().find(|p| !p.lead);
    let mut here: Vec<Plane> = all.iter().filter(|p| p.lead).cloned().collect();
    here.extend(hangar.0.iter().cloned());
    let gold = wallet.gold;
    // The plane on the pad flies on, unless it is nearly gone and a better one waits.
    let hurt = |p: &Plane| p.hull / full_hull(p.kind, &up);
    let first = if here.len() > 1 && hurt(&here[0]) < 0.5 && gold < 60 { (0..here.len()).filter(|&i| here[i].fuel > 0.0 || gold > 30).max_by(|&a, &b| hurt(&here[a]).total_cmp(&hurt(&here[b]))).unwrap_or(0) } else { 0 };
    // Two only when there is a pad for each of them to end on.
    let second = if other.is_none() && sites.open_pads(&terrain) >= 2 { (0..here.len()).find(|&i| i != first) } else { None };
    let fly: Vec<usize> = std::iter::once(first).chain(second).collect();
    let cost = |l: &[Load]| here.iter().zip(l).map(|(p, l)| p.cost(l)).sum::<u32>();
    // The next plane, if there are pads for two of them to end on.
    let mine: Vec<Kind> = here.iter().chain(other).map(|p| p.kind).collect();
    let wanted = bot.wants(&mine, &up).filter(|_| sites.open_pads(&terrain) >= 2);
    // What it wants, the most useful for its price first: also gear for the weapons of those that fly.
    let list: Vec<Offer> = {
        let mut kinds = vec![here[first].kind];
        kinds.extend(second.map(|i| here[i].kind).or(other.map(|p| p.kind)).filter(|&k| k != here[first].kind));
        let mut v: Vec<Offer> = kinds.iter().flat_map(|&k| k.arm().order().map(|i| Offer::Arm(k, i))).collect();
        v.extend([Offer::Hull, Offer::Bombs, Offer::Stores, Offer::Wings]);
        v.extend(wanted.map(Offer::Plane));
        let worth = |o: Offer| price_of(&up, o).map_or(f32::MAX, |c| seems(o, c, mine.len() - 1, here[first].kind, &styles));
        v.sort_by(|&a, &b| worth(a).total_cmp(&worth(b)));
        v
    };
    let saving = bot.spend == Spend::Sensible && matches!(list.first(), Some(Offer::Plane(_)));
    // A new plane is no use to one that goes down itself: first what this one needs.
    let most = |share: f32| fill(&here, &fly, &up, gold, share);
    let base = most(if saving { FULL } else { 0.75 });
    // The other plane lands next if it needs that and a pad is near: it wants its share of the gold.
    let next = other.filter(|p| p.flying() && !goals.met() && worn(p, &up)).filter(|_| {
        let y = planes.iter().find(|(_, p, _)| !p.lead && p.flying()).map_or(0.0, |x| x.2.pos.y);
        sites.open_pads(&terrain) > 2 && (0..terrain.sites.len()).any(|i| terrain.sites[i].kind == Built::Pad && !sites.list[i].mine && (-60.0..300.0).contains(&(terrain.sites[i].pos.y - y)))
    });
    let share = next.map_or(0, |p| p.cost(&Load::most(p.kind, &up)));
    // A spare without fuel is no spare: they get a good part of a load as soon as there is gold for it.
    let wait: Vec<usize> = (0..here.len()).filter(|i| !fly.contains(i)).collect();
    let stock = |loads: Vec<Load>| -> Vec<Load> {
        let more = fill(&here, &wait, &up, gold.saturating_sub(cost(&loads)), 0.6);
        loads.iter().zip(more).enumerate().map(|(i, (a, b))| if wait.contains(&i) { b } else { *a }).collect()
    };
    let base = stock(base);
    let spare = (gold - cost(&base)).saturating_sub(share);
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
    let loads = stock(if saving { base } else { fill(&here, &fly, &up, gold.saturating_sub(share).max(cost(&base)), 1.0) });
    if !goals.met() || other.is_none() {
        for (i, l) in loads.iter().enumerate() {
            if *l != here[i].load() {
                bot.todo.push_back(Order::Load { slot: i as u8, load: *l });
            }
        }
    }
    let dry = here.first().is_none_or(|p| p.fuel <= 0.0 && loads[0].fuel == 0);
    // Without a pad for each to end on, this one stays here, and the other one goes on.
    let stay = !goals.met() && sites.open_pads(&terrain) < 2;
    bot.todo.push_back(if other.is_some_and(|p| p.flying() && (goals.met() || next.is_some() || stay) || dry && p.fuel > 0.0) { Order::FlyOther } else { Order::TakeOff { first: first as u8, second: second.filter(|&s| here[s].fuel > 0.0 || loads[s].fuel > 0).map(|s| s as u8) } });
}
