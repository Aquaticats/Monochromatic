//! The plane you are not flying flies itself.
//! It holds a stick with the same keys as yours,
//! so
//! it can do nothing you could not do.
//! It keeps near you,
//! looks for work beside your line of
//! fire,
//! dodges,
//! keeps off the land,
//! bombs what it passes over,
//! and only fires when the shot
//! will arrive and is worth its price.
//! Without fuel it glides for a free pad and waits there.
use super::arms::{Feed, Look, Target, worth_site};
use super::pilot::{Mind, Styles, Wish, hunt, keeps, left, raid};
use super::flight::Frame;
use super::foes::Foe;
use super::planes::{Load, Plane, Status, closed_to, fuel_to_pad, leak, touch_down};
use super::sights::angles_of;
use super::sites::Sites;
use super::ahead::Ahead;
use super::think::{Danger, Flight, Mark, Seen, bodies, glare, in_sights, seen, steer};
use super::weapons::{Shot, Sort, bomb_spot, bomb_start};
use super::*;
use crate::tuning as t;
use crate::world::buildings::Kind as Built;

/// The stick of the plane that flies itself,
/// and what it is after.
#[derive(Resource, Default, Clone, Debug)]
pub struct Wingman {
    pub stick: Pilot,
    pub mind: Mind,
}

pub fn plug(app: &mut App) {
    app.init_resource::<Wingman>().init_resource::<Styles>().add_systems(FixedUpdate, think.in_set(Step::Think).after(super::foes::touch));
}

/// Would a bomb dropped now do enough good?
pub fn good_bomb(l: &Look) -> bool {
    let falling = &l.falling;
    // An Anvil has a better way to drop them.
    if !l.p.bomb_ready() || l.p.kind.arm().feed() == Feed::Bombs {
        return false;
    }
    let spot = bomb_spot(l.terrain, l.at - Vec3::Z * t::RACK, bomb_start(l.vel()), Vec2::ZERO);
    let blast = t::BOMB_BLAST[l.up.bombs];
    for (i, s) in l.terrain.sites.iter().enumerate() {
        if worth_site(s.kind) > 0.5 && l.sites.standing(i) && s.pos.distance(spot.truncate()) < s.r + blast * 0.30 {
            // Bombs that already fall there count.
            let soon: f32 = falling.iter().filter(|(b, _)| b.truncate().distance(s.pos) < s.r + blast * 0.4).map(|b| b.1 * 0.9).sum();
            if soon < l.sites.list[i].hull {
                return true;
            }
        }
    }
    let few = l.p.bombs * 4 <= Load::most(l.p.kind, l.up).bombs;
    foes_near(l.foes, spot, blast * 0.55).any(|f| {
        !few && {
            let soon: f32 = falling.iter().filter(|(b, _)| b.distance(f.at) < blast * 0.7).map(|b| b.1 * 0.7).sum();
            soon < f.hull
        }
    })
}
fn foes_near(foes: &[Seen], spot: Vec3, r: f32) -> impl Iterator<Item = &Seen> {
    foes.iter().filter(move |f| f.kind.grounded() && f.at.distance(spot) < r)
}

/// What a machine looks like to a gun.
pub fn target_foe(f: &Seen) -> Target {
    Target { at: f.at, r: f.size, low: f.at.z - f.size * 0.5, top: f.at.z + f.size * 0.5, building: false }
}
/// What a building looks like to a gun.
pub fn target_site(s: &crate::world::buildings::Site) -> Target {
    Target { at: s.pos.extend(s.base + s.tall * 0.5), r: s.r, low: s.base, top: s.base + s.tall - 3.0, building: true }
}

/// Harm that is in the air already.
pub struct Coming {
    /// Shots of one of your planes:
    /// place,
    /// movement and harm.
    pub flying: Vec<(Vec3, Vec3, f32)>,
    /// Where all bombs will land,
    /// and what all missiles are after.
    pub falling: Vec<(Vec3, f32)>,
    pub chased: Vec<(u32, f32)>,
}
pub fn on_the_way<'a>(terrain: &Terrain, shots: impl Iterator<Item = (&'a Shot, &'a Body)>, lead: bool) -> Coming {
    let mut flying: Vec<(u32, (Vec3, Vec3, f32))> = Vec::new();
    let mut falling: Vec<(u32, Vec3, f32)> = Vec::new();
    let mut chased: Vec<(u32, u32, f32)> = Vec::new();
    for (s, b) in shots {
        match s.sort {
            Sort::Bomb { pull, .. } => falling.push((b.id, bomb_spot(terrain, b.pos, s.vel, pull), s.damage)),
            Sort::Missile { mark, .. } if !s.foe && mark != 0 => chased.push((b.id, mark, s.damage)),
            _ if !s.foe && s.lead == lead => flying.push((b.id, (b.pos, s.vel, s.damage))),
            _ => {}
        }
    }
    falling.sort_unstable_by_key(|x| x.0);
    flying.sort_unstable_by_key(|x| x.0);
    chased.sort_unstable_by_key(|x| x.0);
    Coming { flying: flying.into_iter().map(|x| x.1).collect(), falling: falling.into_iter().map(|x| (x.1, x.2)).collect(), chased: chased.into_iter().map(|x| (x.1, x.2)).collect() }
}

/// An open pad that a plane without fuel can still reach.
pub fn pad_in_reach(terrain: &Terrain, taken: &[usize], f: &Flight) -> Option<usize> {
    let dir = if f.air.vel.y < 0.0 { -1.0 } else { 1.0 };
    let mut best: Option<(f32, usize)> = None;
    for (i, s) in terrain.sites.iter().enumerate() {
        if s.kind != Built::Pad || taken.contains(&i) {
            continue;
        }
        let d = (s.pos.y - f.at.y) * dir;
        if d < -s.r * 0.5 {
            continue;
        }
        let far = f.frame.reach(f.at.z, f.air, s.base + s.tall + t::GEAR).abs();
        // Room to get across in time.
        let across = (s.pos.x - f.at.x).abs() / f.frame.side();
        if far + s.r > d && across < d / f.air.vel.y.abs().max(20.0) + 0.6 && best.is_none_or(|b| d < b.0) {
            best = Some((d, i));
        }
    }
    best.map(|b| b.1)
}

/// Without an engine:
/// stretch the glide towards a free pad,
/// around what is in the way,
/// and set down.
pub fn glide_home(f: &Flight, terrain: &Terrain, taken: &[usize], danger: &[Danger], ahead: &Ahead, list: &[Seen]) -> Pilot {
    match pad_in_reach(terrain, taken, f) {
        Some(i) if terrain.sites[i].pos.distance(f.at.truncate()) < terrain.sites[i].r + 9.0 => touch_down(f, &terrain.sites[i]),
        pad => steer(f, terrain, Vec2::new(pad.map_or(f.at.x, |i| terrain.sites[i].pos.x), f.at.z), 0.0, danger, ahead, 1.0, |q| glare(list, q)).0,
    }
}

/// Does a pilot who has to get home have fuel left to burn in a weapon?
pub fn spare_fuel(p: &Plane, home: f32) -> bool {
    p.fuel > home * 1.2 + 6.0
}

#[allow(clippy::too_many_arguments)]
fn think(
    time: Res<Time>,
    mut wing: ResMut<Wingman>,
    styles: Res<Styles>,
    scroll: Res<Scroll>,
    up: Res<Upgrades>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    planes: Query<(&Plane, &Body)>,
    foes: Query<(Entity, &Foe, &Body), Without<Plane>>,
    shots: Query<(&Shot, &Body), Without<Plane>>,
    pilot: Res<Pilot>,
) {
    let Some((p, b)) = planes.iter().find(|(p, _)| !p.lead && p.flying()) else {
        *wing = Wingman::default();
        return;
    };
    let lead = planes.iter().find(|(q, _)| q.lead && q.status != Status::Lost);
    let flight = Flight::of(p, b, &up);
    let at = b.pos;
    let list = seen(foes.iter(), scroll.y);
    let danger = bodies(&list);
    let ahead = Ahead::see(at, &terrain, shots.iter(), foes.iter().map(|(_, f, b)| (f, b)));
    let taken = closed_to(b.id, &sites, &terrain, planes.iter());

    // Out of fuel: glide for a pad, and roll to a stop there.
    if !flight.frame.engine {
        *wing = Wingman { stick: glide_home(&flight, &terrain, &taken, &danger, &ahead, &list), ..default() };
        return;
    }

    let most = Load::most(p.kind, &up);
    let thrifty = (p.ammo as f32) < most.ammo as f32 * t::LOW;
    let Coming { flying, falling, chased } = on_the_way(&terrain, shots.iter(), false);
    let spare = spare_fuel(p, fuel_to_pad(&terrain, &taken, at.y, leak(p, &up)));
    let mut look = Look { p, at, up: &up, terrain: &terrain, sites: &sites, foes: &list, flying, falling, chased, thrifty, spare, prime: None, grip: None, mate: lead.filter(|(l, _)| l.flying()).map(|(_, b)| b.pos) };
    let arm = p.kind.arm();
    let style = &styles.0[p.kind.number()];

    // Hardly enough fuel for the nearest pad, leaks counted: no more fighting. It lines up with that
    // pad, so that you can take over and land it, or it can roll to a stop there without an engine.
    let short = p.fuel < fuel_to_pad(&terrain, &taken, at.y, leak(p, &up)) * 1.15;
    let haven = terrain.sites.iter().enumerate().filter(|(i, s)| s.kind == Built::Pad && !taken.contains(i) && s.pos.y > at.y - 8.0).min_by(|a, b| a.1.pos.y.total_cmp(&b.1.pos.y)).map(|x| x.1.pos.x).filter(|_| short);

    // Beside you when there is nothing to do, and never far away.
    let (home, pace) = lead.map_or((at, 0.0), |(l, lb)| {
        let s = if lb.pos.x > 20.0 || (lb.pos.x > -20.0 && at.x < lb.pos.x) { -1.0 } else { 1.0 };
        (Vec3::new(lb.pos.x + s * t::WING_SIDE, lb.pos.y - t::WING_BACK, lb.pos.z + 3.0), l.air.vel.y)
    });
    let mut wish = Wish { x: home.x, z: home.z, speed: (pace + ((home.y - at.y) * 1.1).clamp(-28.0, 30.0)).clamp(t::SPEED_MIN, t::SPEED_MAX), pull: 0.0 };
    let with_you = lead.is_some_and(|(l, _)| l.flying());
    if let Some(x) = haven {
        wing.mind = Mind::default();
        if let Some((_, lb)) = lead {
            // To the other side it passes under you, or over you: height first, then across.
            (wish.x, wish.z) = if (at.x - lb.pos.x) * (x - lb.pos.x) > 0.0 {
                (x, at.z.max(38.0))
            } else {
                let z = if lb.pos.z > 36.0 { lb.pos.z - 15.0 } else { lb.pos.z + 15.0 };
                (if (at.z - lb.pos.z).abs() > 10.0 { x } else { at.x }, z)
            };
        }
    } else {
        // The building you are at, or the next one on your way: two make it fall twice as fast.
        let goal = |i: usize| t::site_stats(terrain.sites[i].kind).goal && sites.standing(i) && left(&sites, i) > 0.0;
        let (lo, hi) = (home.y - 24.0, home.y + 150.0);
        let own = |i: usize| (lo..hi).contains(&terrain.sites[i].pos.y);
        let yours = pilot.prime.map(usize::from).filter(|&i| goal(i) && own(i));
        let near = || {
            let far = |i: usize| (terrain.sites[i].pos.y - home.y).abs() * if wing.mind.site == Some(i) { 0.7 } else { 1.0 };
            (0..terrain.sites.len()).filter(|&i| goal(i) && own(i)).min_by(|&a, &b| far(a).total_cmp(&far(b)))
        };
        let site = yours.or_else(near).filter(|_| with_you || lead.is_none());
        wing.mind.turn_to(site, &sites);
        look.prime = site;
        look.grip = site.and_then(|i| wing.mind.grip(p.kind, &terrain, &sites, &up, i));
        if let Some(i) = site {
            let stay = wish;
            raid(&look, &flight, style, &mut wing.mind, i, &mut wish);
            // It never goes back on its own, and never far from you.
            wing.mind.back_to = None;
            let (back, front) = (home.y - LEASH.0, home.y + LEASH.1);
            let hold = |far: f32| pace + (far * 1.1).clamp(-28.0, 30.0);
            wish.speed = wish.speed.clamp(hold(back - at.y).min(t::SPEED_MAX), hold(front - at.y).max(t::SPEED_MIN));
            if wish.pull == 0.0 {
                wish = Wish { x: wish.x, z: stay.z, ..stay };
            }
        }
        // What the plane you fly can reach is yours, and whatever is after either plane comes first.
        let covered = |f: &Seen| lead.is_some_and(|(l, lb)| l.flying() && in_sights(&Mark { who: Entity::PLACEHOLDER, id: 0, at: lb.pos, vel: Vec3::ZERO, hull: 1.0, kind: l.kind, cone: l.kind.arm().cone(&up), level: up.of(l.kind), lag: 0.2, busy: 0, gold: false }, f.at, f.size) > 0.3);
        wing.mind.chase(&list, style.patience * 1.5, time.delta_secs());
        if spare || arm.feed() != Feed::Fuel {
            hunt(&look, &flight, style, &mut wing.mind, &mut wish, |f| if covered(f) { 0.45 } else { 1.0 } * if f.mark != 0 { 1.25 } else { 1.0 });
        }
    }
    wish.z = wish.z.min(t::CEILING - 1.0);
    let edge = t::edge(wish.z) - 1.0;
    wish.x = wish.x.clamp(-edge, edge);

    let lead_at = lead.map(|(l, lb)| (lb.pos, l.air.vel));
    let (stick, _) = steer(&flight, &terrain, Vec2::new(wish.x, wish.z), wish.speed, &danger, &ahead, style.fear, |q| {
        let mut c = glare(&list, q) - if style.keep > 0.0 && haven.is_none() { style.keep * keeps(&look, &wing.mind, q) } else { 0.0 };
        if let Some((l, v)) = lead_at {
            // Room for you.
            let l = l + v * 0.5;
            if (q.y - l.y).abs() < 22.0 {
                let (dx, dz) = ((q.x - l.x).abs() / 18.0, (q.z - l.z).abs() / 9.0);
                c += (1.0 - dx.max(dz)).max(0.0) * 5.0;
            }
        }
        // Not up against the sides of the valley.
        c + (q.x.abs() - 48.0).max(0.0) * 0.05
    });
    let armed = p.has_shots() && (spare || arm.feed() != Feed::Fuel);
    let aim = arm.pick(&look).filter(|_| armed);
    wing.stick = Pilot { guns: p.gun_ready() && aim.is_some(), aim: aim.map(angles_of), bombs: good_bomb(&look), ..stick };
}
/// How far the second plane may fall behind its place beside you,
/// and how far it may go ahead of it.
const LEASH: (f32, f32) = (26.0, 62.0);

/// How far each plane still gets without its engine:
/// for warnings and for the tests.
pub fn glide_reach(p: &Plane, b: &Body, up: &Upgrades, floor: f32) -> f32 {
    Frame::of(p, up).reach(b.pos.z, p.air, floor)
}
