//! One step of the autopilot's flying:
//! what it presses and where it steers.
//!
//! What:
//!     `flying_your_plane.rs` holds the system `steer` that fills the pilot's stick for the plane you fly,
//!     the three questions it asks on the way:
//!     `worn` and `needs` for whether a plane wants a pad,
//!     and `armed` for whether it can still hurt a building,
//!     and `tell` that hands what it is after to the pilot.
//! Why:
//!     The computer presses the same keys a player has,
//!     so its whole flying is one system that fills a `Pilot`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function steer(time, bot, pilot, scroll, wallet, hangar, terrain, sites, goals, styles, up, planes, foes, shots) { /* ... */ }
//! function tell(bot, pilot) { pilot.prime = bot.mind.site; }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/bot.rs` holds:
///     `Bot` and `Spend` for the bot that flies,
///     `Look` for what its weapon planning reads,
///     `Flight` and `hold` for the stick it fills,
///     and the constants of the part that rank what the bot buys.
/// Why:
///     `steer` asks the weapon's `Look` what it can shoot,
///     turns the stick with `hold`,
///     and lands or swaps by the numbers the shop shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bot from './index';
/// ```
use super::*;

/// What it is after goes with the keys,
/// for the other plane and for the tape.
pub(super) fn tell(bot: Res<Bot>, mut pilot: ResMut<Pilot>) {
    pilot.prime = bot.mind.site.map(|i| return i as u16);
}

/// Would a visit to a pad do a plane good?
pub(super) fn worn(p: &Plane, up: &Upgrades) -> bool {
    let m = Load::most(p.kind, up);
    return p.hull < full_hull(p.kind, up) * 0.75 || p.fuel < m.fuel as f32 * 0.6 || p.ammo * 5 < m.ammo * 3 || p.bombs * 2 < m.bombs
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
    return p.fuel < fuel * 1.2 + 6.0 && gold >= 8 || gold >= 25 && (p.hull < full_hull(p.kind, up) * hurt || !armed && way < 600.0)
}

/// Can a plane still bring a building down?
fn armed(p: &Plane) -> bool {
    return p.flying() && p.fuel > 0.0 && (p.has_shots() || p.bombs > 0)
}

/// What:
///     `fn steer` decides one step of the plane you fly:
///     it finds the plane that leads,
///     swaps to the other one when that is better,
///     picks the next building and a pad to land on,
///     and fills the pilot's stick with a wish and an aim.
/// Why:
///     The computer flies by the pilot's own keys,
///     so one system writes the stick,
///     the bombs and the trigger for the plane the player would fly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function steer(time, bot, pilot, scroll, wallet, hangar, terrain, sites, goals, styles, up, planes, foes, shots) { /* ... */ }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn steer(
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
    let Some((p, b)) = planes.iter().find(|(p, _)| return p.lead) else { return };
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
    let air = planes.iter().filter(|(q, _)| return q.flying()).count();
    let extra = sites.open_pads(&terrain).saturating_sub(air.max(planes.iter().filter(|(q, _)| return q.status != Status::Lost).count()));
    let last = hangar.0.is_empty() && planes.iter().filter(|(q, _)| return q.status != Status::Lost).count() < 2;
    // How far a pad is, counting that flying back is slower.
    let way = |d: f32| if d >= -6.0 { return d } else { return 25.0 - d * 2.0 };
    let must = |q: &Plane, y: f32| {
        let near = (0..terrain.sites.len()).filter(|&i| return terrain.sites[i].kind == Built::Pad && !taken.contains(&i)).map(|i| return way(terrain.sites[i].pos.y - y)).fold(f32::MAX, f32::min);
        return needs(q, &up, wallet.gold, fuel_to_pad(&terrain, &taken, y, leak(q, &up)), near, last, styles.0[q.kind.number()].home)
    };
    // Pick up the plane that waits on a pad close by.
    let other = planes.iter().find(|(q, _)| return !q.lead && q.status != Status::Lost);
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
    let empty = !goals.met() && !armed(p) && other.is_some_and(|(q, _)| return armed(q));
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
    let coming = if bot.dodge { Ahead::see(at, &terrain, shots.iter(), foes.iter().map(|(_, f, body)| return (f, body))) } else { default() };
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
    bot.home |= saves && enough && (0..terrain.sites.len()).any(|i| return terrain.sites[i].kind == Built::Pad && !taken.contains(&i) && (terrain.sites[i].pos.y - at.y).abs() < DETOUR);

    let arm = p.kind.arm();
    let ahead = |i: usize| return terrain.sites[i].pos.y - at.y;
    let thrifty = (p.ammo as f32) < most.ammo as f32 * 0.10;

    // The next building. Thought over twice a second, and when the last one is down.
    let goal = |i: usize| return t::site_stats(terrain.sites[i].kind).goal && sites.standing(i) && left(&sites, i) > 0.0;
    bot.think -= dt;
    bot.mind.patience(at, &terrain, &sites, v.y.abs() < 12.0, style.patience, dt);
    bot.mind.chase(&list, style.patience * 1.5, dt);
    if goals.met() {
        bot.mind.turn_to(None, &sites);
    } else if bot.think <= 0.0 || bot.mind.site.is_none_or(|i| return !goal(i)) {
        let (blow, gap, _) = heavy_bomb(p, &up);
        let power = if p.has_shots() { arm.power(&up) * style.trust * 0.75 } else { 0.0 } + if p.bombs > 0 { blow / gap * 0.5 } else { 0.0 };
        let barred = |m: &super::pilot::Mind, i: usize| return m.barred(i) && p.bombs as f32 * blow < left(&sites, i);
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
        let next = super::plan::next(&terrain, &sites, at.y, goals.needed - goals.wrecked, force, bot.mind.site, |i| return super::pilot::swarm(&list, terrain.sites[i].pos) as f32 * 0.5, |i| return bot.mind.shuns(i) || barred(&bot.mind, i));
        // Nothing left that it can harm like this: bombs would do it.
        bot.home |= next.is_none() && extra > 0 && wallet.gold >= 25 && p.bombs < most.bombs && (0..terrain.sites.len()).any(|i| return goal(i) && bot.mind.barred(i));
        bot.mind.turn_to(next, &sites);
        bot.mind.learn(p.kind, &terrain, &sites, &up, goal);
        bot.think = 0.5;
    }
    let mut site = bot.mind.site;

    // A pad: to end on, because something runs out, or because it lies on the way and there is
    // something to buy.
    // An enemy that hangs over a pad keeps you off it.
    let guarded = |i: usize| return list.iter().any(|f| return f.kind.flies() && f.at.truncate().distance(terrain.sites[i].pos) < 26.0);
    let far = |i: usize| return way(ahead(i)) + if guarded(i) { 60.0 } else { 0.0 };
    let pads = || return (0..terrain.sites.len()).filter(|&i| return terrain.sites[i].kind == Built::Pad && !taken.contains(&i));
    let mut pad: Option<usize> = None;
    if goals.met() || bot.home && extra > 0 || park {
        pad = pads().min_by(|&pad_one, &pad_two| return far(pad_one).total_cmp(&far(pad_two)));
    } else if extra > 0 {
        let tired = other.is_some_and(|(q, _)| return q.flying() && worn(q, &up));
        // One is not used up for a little gold when nothing is missing.
        let plenty = extra as u32 * PER_PAD > goals.needed - goals.wrecked;
        if wallet.gold >= WORTH_IT && plenty && bot.out > AT_WORK || wallet.gold >= 50 && (worn(p, &up) || tired) {
            pad = pads().filter(|&i| return (-10.0..260.0).contains(&ahead(i)) && site.is_none_or(|s| return ahead(i) < ahead(s) || ahead(s) < -60.0)).min_by(|&pad_one, &pad_two| return far(pad_one).total_cmp(&far(pad_two)));
            if tired && !worn(p, &up) && pad.is_some_and(|i| return far(i) < 160.0) {
                // The other one needs it more.
                pilot.swap = true;
                bot.home = true;
                return;
            }
        }
    }
    if pad.is_some_and(|i| return far(i) < 170.0) || pad.is_some() && (bot.home || park) {
        site = None;
    }

    let Coming { flying, falling, chased } = on_the_way(&terrain, shots.iter(), true);
    let spare = spare_fuel(p, fuel_to_pad(&terrain, &taken, at.y, leak(p, &up)));
    let mut look = Look { p, at, up: &up, terrain: &terrain, sites: &sites, foes: &list, flying, falling, chased, thrifty, spare, prime: site, grip: None, mate: None };
    look.grip = site.and_then(|i| return bot.mind.grip(p.kind, &terrain, &sites, &up, i));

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
    if !pad.is_some_and(|i| return far(i) < 110.0) {
        hunt(&look, &flight, style, &mut bot.mind, &mut wish, |f| if f.mark == b.id { return 1.2 } else { return 1.0 });
    }
    fall_back(at, &mut bot.mind, &mut wish);
    wish.z = wish.z.min(t::CEILING - 1.0);
    let side = t::edge(wish.z) - 1.0;
    wish.x = wish.x.clamp(-side, side);
    let aims = style.keep > 0.0 && !pad.is_some_and(|i| return far(i) < 110.0);
    let (stick, _) = hold(&flight, &terrain, Vec2::new(wish.x, wish.z), wish.speed, &danger, &coming, style.fear, |q| return (if bot.dodge { glare(&list, q) } else { 0.0 }) - if aims { style.keep * keeps(&look, &bot.mind, q) } else { 0.0 });
    // The same judgement as the other plane's: fire and drop only when it will do some good.
    let aim = arm.pick(&look);
    *pilot = Pilot { guns: p.gun_ready() && aim.is_some(), aim: aim.map(angles_of), bombs: good_bomb(&look), ..stick };
}
