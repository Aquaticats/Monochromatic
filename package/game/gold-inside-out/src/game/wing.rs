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
/// What:
///     `use super::arms::{Feed, Look, Target, worth_site};` brings four names from `src/game/arms.rs`.
///     `Feed` is what a weapon uses up,
///     `Look` is what a self flying plane knows about its weapon,
///     `Target` is something to shoot at,
///     and `worth_site` says how much a building matters.
/// Why:
///     `good_bomb` checks the bomb feed and building worth,
///     `think` builds a `Look`,
///     and `target_foe` and `target_site` build gun targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Feed, Look, Target, worthSite } from './arms';
/// ```
use super::arms::{Feed, Look, Target, worth_site};
/// What:
///     `use super::pilot::{Mind, Styles, Wish, hunt, keeps, left, raid};` brings three types and four functions from `src/game/pilot.rs`.
///     `Mind` remembers what a pilot is after,
///     `Styles` holds one style for each plane kind,
///     `Wish` is where the plane wants to be,
///     `hunt` picks a machine to shoot,
///     `keeps` scores keeping a target in sights,
///     `left` is a building's hull still to burn,
///     and `raid` plans a run at a building.
/// Why:
///     `think` drives the second plane with the same pilot code as the computer flying your plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mind, Styles, Wish, hunt, keeps, left, raid } from './pilot';
/// ```
use super::pilot::{Mind, Styles, Wish, hunt, keeps, left, raid};
/// What:
///     `use super::flight::Frame;` brings the `Frame` type from `src/game/flight.rs`,
///     which holds a plane's weight,
///     lag,
///     speeds and power for one step.
/// Why:
///     `think` checks `frame.engine` to know whether the wing plane still has fuel,
///     and `glide_reach` asks a frame how far a plane glides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Frame } from './flight';
/// ```
use super::flight::Frame;
/// What:
///     `use super::foes::Foe;` brings the `Foe` component from `src/game/foes.rs`,
///     the state of one enemy machine.
/// Why:
///     `think` reads the foes around the wing plane to see them and to predict their shots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe } from './foes';
/// ```
use super::foes::Foe;
/// What:
///     `use super::planes::{Load, Plane, Status, closed_to, fuel_to_pad, leak, touch_down};` brings names from `src/game/planes.rs`.
///     `Load` is what a plane carries,
///     `Plane` is the plane component,
///     `Status` says flying,
///     parked or lost,
///     `closed_to` lists pads that are no good,
///     `fuel_to_pad` is the fuel needed to reach an open pad,
///     `leak` is fuel lost through hull damage,
///     and `touch_down` is the stick for landing on a pad.
/// Why:
///     `think` keeps fuel for home,
///     glides to an open pad when the engine is dry,
///     and lands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Load, Plane, Status, closedTo, fuelToPad, leak, touchDown } from './planes';
/// ```
use super::planes::{Load, Plane, Status, closed_to, fuel_to_pad, leak, touch_down};
/// What:
///     `use super::sights::angles_of;` brings the function that turns a direction into stick angles from `src/game/sights.rs`.
/// Why:
///     `think` writes the aim direction of the chosen target into the wing plane's input as stick angles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anglesOf } from './sights';
/// ```
use super::sights::angles_of;
/// What:
///     `use super::sites::Sites;` brings the `Sites` resource from `src/game/sites.rs`,
///     which holds the live state of every building site.
/// Why:
///     `think` reads standing buildings and their burns and hands sites to raids and pad checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::ahead::Ahead;` brings the `Ahead` type from `src/game/ahead.rs`,
///     the list of enemy threats a pilot sees coming.
/// Why:
///     `think` builds an `Ahead` from shots and foes and passes it to the steer function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Ahead } from './ahead';
/// ```
use super::ahead::Ahead;
/// What:
///     `use super::think::{Danger, Flight, Mark, Seen, bodies, glare, in_sights, seen, steer};` brings names from `src/game/think.rs`.
///     `Danger` is a danger with its room and harm,
///     `Flight` is a plane's place,
///     air and frame,
///     `Mark` is one of your planes as the enemy sees it,
///     `Seen` is an enemy as your side sees it,
///     `bodies` turns enemies into dangers,
///     `glare` is the cost of a rival weapon's reach,
///     `in_sights` is how much a spot lies in a weapon's way,
///     `seen` builds the seen list,
///     and `steer` picks the stick that keeps the plane safest.
/// Why:
///     `think` gathers the scene and asks `steer` for the stick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Danger, Flight, Mark, Seen, bodies, glare, inSights, seen, steer } from './think';
/// ```
use super::think::{Danger, Flight, Mark, Seen, bodies, glare, in_sights, seen, steer};
/// What:
///     `use super::weapons::{Shot, Sort, bomb_spot, bomb_start};` brings four names from `src/game/weapons.rs`.
///     `Shot` is a projectile component,
///     `Sort` says how a projectile moves,
///     `bomb_spot` says where a falling bomb lands,
///     and `bomb_start` says how a bomb leaves a moving plane.
/// Why:
///     `good_bomb` predicts its blast,
///     and `on_the_way` sorts shots into flying,
///     falling bombs and missiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shot, Sort, bombSpot, bombStart } from './weapons';
/// ```
use super::weapons::{Shot, Sort, bomb_spot, bomb_start};
/// What:
///     `use super::*;` brings the shared rules names from `src/game/mod.rs`.
///     That holds the `Pilot` resource,
///     the `Scroll` and `Upgrades` resources,
///     the `Body` component,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     the `planes` module,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The wing system reads the game state and writes the wing plane's `Pilot` inside `Wingman`.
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
///     The wing plane's spacing,
///     fuel reserve and edge limits come from those shared numbers.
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
/// Why:
///     The wing plane looks for pads and mine works by building kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;

/// The stick of the plane that flies itself,
/// and what it is after.
#[derive(Resource, Default, Clone, Debug)]
pub struct Wingman {
    /// The stick and trigger input that `think` makes for the second plane this step.
    pub stick: Pilot,
    /// What the second plane is after from one step to the next.
    pub mind: Mind,
}

/// What:
///     `plug` registers the second plane's pilot with a Bevy app:
///     it starts the `Wingman` and `Styles` resources,
///     and adds `think` to the think step after `foes::touch`.
/// Why:
///     The wing plane must think each step after the enemies have moved and before it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.initResource(Wingman);
///   app.initResource(Styles);
///   app.addSystems(FixedUpdate, think, { inSet: Step.Think, after: foes.touch });
/// }
/// ```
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
            let soon: f32 = falling.iter().filter(|(b, _)| return b.truncate().distance(s.pos) < s.r + blast * 0.4).map(|b| return b.1 * 0.9).sum();
            if soon < l.sites.list[i].hull {
                return true;
            }
        }
    }
    let few = l.p.bombs * 4 <= Load::most(l.p.kind, l.up).bombs;
    return foes_near(l.foes, spot, blast * 0.55).any(|f| {
        return !few && {
            let soon: f32 = falling.iter().filter(|(b, _)| return b.distance(f.at) < blast * 0.7).map(|b| return b.1 * 0.7).sum();
            soon < f.hull
        }
    })
}
/// What:
///     `foes_near` gives the seen enemies that move on the ground and stand within `r` of `spot`.
/// Why:
///     `good_bomb` uses it to ask whether a bomb landing spot catches enemies worth the blast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foesNear(foes: Seen[], spot: Vec3, r: number): Seen[] {
///   return foes.filter(f => f.kind.grounded() && f.at.distance(spot) < r);
/// }
/// ```
fn foes_near(foes: &[Seen], spot: Vec3, r: f32) -> impl Iterator<Item = &Seen> {
    return foes.iter().filter(move |f| return f.kind.grounded() && f.at.distance(spot) < r)
}

/// What a machine looks like to a gun.
pub fn target_foe(f: &Seen) -> Target {
    return Target { at: f.at, r: f.size, low: f.at.z - f.size * 0.5, top: f.at.z + f.size * 0.5, building: false }
}
/// What a building looks like to a gun.
pub fn target_site(s: &crate::world::buildings::Site) -> Target {
    return Target { at: s.pos.extend(s.base + s.tall * 0.5), r: s.r, low: s.base, top: s.base + s.tall - 3.0, building: true }
}

/// Harm that is in the air already.
pub struct Coming {
    /// Shots of one of your planes:
    /// place,
    /// movement and harm.
    pub flying: Vec<(Vec3, Vec3, f32)>,
    /// Where all bombs will land,
    /// and their harm.
    pub falling: Vec<(Vec3, f32)>,
    /// What all missiles are after,
    /// by its number,
    /// and their harm.
    pub chased: Vec<(u32, f32)>,
}
/// What:
///     `on_the_way` gathers what your side already has in the air:
///     the shots of the chosen plane,
///     where every bomb will land with its harm,
///     and what every missile is after with its harm.
/// Why:
///     The wing plane should not waste shots on what is already falling,
///     and its weapon code needs this list in `Look`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onTheWay(terrain: Terrain, shots: Shot[], lead: boolean): Coming {
///   const flying = [], falling = [], chased = [];
///   for (const shot of shots) { ... }
///   return { flying, falling, chased };
/// }
/// ```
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
    falling.sort_unstable_by_key(|x| return x.0);
    flying.sort_unstable_by_key(|x| return x.0);
    chased.sort_unstable_by_key(|x| return x.0);
    return Coming { flying: flying.into_iter().map(|x| return x.1).collect(), falling: falling.into_iter().map(|x| return (x.1, x.2)).collect(), chased: chased.into_iter().map(|x| return (x.1, x.2)).collect() }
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
        if far + s.r > d && across < d / f.air.vel.y.abs().max(20.0) + 0.6 && best.is_none_or(|b| return d < b.0) {
            best = Some((d, i));
        }
    }
    return best.map(|b| return b.1)
}

/// Without an engine:
/// stretch the glide towards a free pad,
/// around what is in the way,
/// and set down.
pub fn glide_home(f: &Flight, terrain: &Terrain, taken: &[usize], danger: &[Danger], ahead: &Ahead, list: &[Seen]) -> Pilot {
    match pad_in_reach(terrain, taken, f) {
        Some(i) if terrain.sites[i].pos.distance(f.at.truncate()) < terrain.sites[i].r + 9.0 => return touch_down(f, &terrain.sites[i]),
        pad => return steer(f, terrain, Vec2::new(pad.map_or(f.at.x, |i| return terrain.sites[i].pos.x), f.at.z), 0.0, danger, ahead, 1.0, |q| return glare(list, q)).0,
    }
}

/// Does a pilot who has to get home have fuel left to burn in a weapon?
pub fn spare_fuel(p: &Plane, home: f32) -> bool {
    return p.fuel > home * 1.2 + 6.0
}

/// What:
///     `think` is the system that decides one step for the plane you are not flying:
///     it finds that plane,
///     sees the scene,
///     glides it to a pad when fuel is gone,
///     or picks a building or machine to attack,
///     then asks `steer` for the stick and sets guns,
///     aim and bombs.
/// Why:
///     The second plane flies itself with the same rules as yours,
///     and this system gives it its input once per think step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function think(time: Time, wing: Wingman, styles: Styles, scroll: Scroll, up: Upgrades, terrain: Terrain, sites: Sites, planes: Query<[Plane, Body]>, foes: Query<[Foe, Body]>, shots: Query<[Shot, Body]>, pilot: Pilot): void {
///   const p = planes.find(p => !p.lead && p.flying());
///   if (!p) { wing = new Wingman(); return; }
///   // build scene, choose goal, set wing.stick
/// }
/// ```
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
    let Some((p, b)) = planes.iter().find(|(p, _)| return !p.lead && p.flying()) else {
        *wing = Wingman::default();
        return;
    };
    let lead = planes.iter().find(|(q, _)| return q.lead && q.status != Status::Lost);
    let flight = Flight::of(p, b, &up);
    let at = b.pos;
    let list = seen(foes.iter(), scroll.y);
    let danger = bodies(&list);
    let ahead = Ahead::see(at, &terrain, shots.iter(), foes.iter().map(|(_, f, body)| return (f, body)));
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
    let mut look = Look { p, at, up: &up, terrain: &terrain, sites: &sites, foes: &list, flying, falling, chased, thrifty, spare, prime: None, grip: None, mate: lead.filter(|(l, _)| return l.flying()).map(|(_, lead_body)| return lead_body.pos) };
    let arm = p.kind.arm();
    let style = &styles.0[p.kind.number()];

    // Hardly enough fuel for the nearest pad, leaks counted: no more fighting. It lines up with that
    // pad, so that you can take over and land it, or it can roll to a stop there without an engine.
    let short = p.fuel < fuel_to_pad(&terrain, &taken, at.y, leak(p, &up)) * 1.15;
    let haven = terrain.sites.iter().enumerate().filter(|(i, s)| return s.kind == Built::Pad && !taken.contains(i) && s.pos.y > at.y - 8.0).min_by(|first, second| return first.1.pos.y.total_cmp(&second.1.pos.y)).map(|x| return x.1.pos.x).filter(|_| return short);

    // Beside you when there is nothing to do, and never far away.
    let (home, pace) = lead.map_or((at, 0.0), |(l, lb)| {
        let s = if lb.pos.x > 20.0 || (lb.pos.x > -20.0 && at.x < lb.pos.x) { -1.0 } else { 1.0 };
        return (Vec3::new(lb.pos.x + s * t::WING_SIDE, lb.pos.y - t::WING_BACK, lb.pos.z + 3.0), l.air.vel.y)
    });
    let mut wish = Wish { x: home.x, z: home.z, speed: (pace + ((home.y - at.y) * 1.1).clamp(-28.0, 30.0)).clamp(t::SPEED_MIN, t::SPEED_MAX), pull: 0.0 };
    let with_you = lead.is_some_and(|(l, _)| return l.flying());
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
        let goal = |i: usize| return t::site_stats(terrain.sites[i].kind).goal && sites.standing(i) && left(&sites, i) > 0.0;
        let (lo, hi) = (home.y - 24.0, home.y + 150.0);
        let own = |i: usize| return (lo..hi).contains(&terrain.sites[i].pos.y);
        let yours = pilot.prime.map(usize::from).filter(|&i| return goal(i) && own(i));
        let near = || {
            let far = |i: usize| return (terrain.sites[i].pos.y - home.y).abs() * if wing.mind.site == Some(i) { 0.7 } else { 1.0 };
            return (0..terrain.sites.len()).filter(|&i| return goal(i) && own(i)).min_by(|&first, &second| return far(first).total_cmp(&far(second)))
        };
        let site = yours.or_else(near).filter(|_| return with_you || lead.is_none());
        wing.mind.turn_to(site, &sites);
        look.prime = site;
        look.grip = site.and_then(|i| return wing.mind.grip(p.kind, &terrain, &sites, &up, i));
        if let Some(i) = site {
            let stay = wish;
            raid(&look, &flight, style, &mut wing.mind, i, &mut wish);
            // It never goes back on its own, and never far from you.
            wing.mind.back_to = None;
            let (back, front) = (home.y - LEASH.0, home.y + LEASH.1);
            let hold = |far: f32| return pace + (far * 1.1).clamp(-28.0, 30.0);
            wish.speed = wish.speed.clamp(hold(back - at.y).min(t::SPEED_MAX), hold(front - at.y).max(t::SPEED_MIN));
            if wish.pull == 0.0 {
                wish = Wish { x: wish.x, z: stay.z, ..stay };
            }
        }
        // What the plane you fly can reach is yours, and whatever is after either plane comes first.
        let covered = |f: &Seen| return lead.is_some_and(|(l, lb)| return l.flying() && in_sights(&Mark { who: Entity::PLACEHOLDER, id: 0, at: lb.pos, vel: Vec3::ZERO, hull: 1.0, kind: l.kind, cone: l.kind.arm().cone(&up), level: up.of(l.kind), lag: 0.2, busy: 0, gold: false }, f.at, f.size) > 0.3);
        wing.mind.chase(&list, style.patience * 1.5, time.delta_secs());
        if spare || arm.feed() != Feed::Fuel {
            hunt(&look, &flight, style, &mut wing.mind, &mut wish, |f| return if covered(f) { 0.45 } else { 1.0 } * if f.mark != 0 { 1.25 } else { 1.0 });
        }
    }
    wish.z = wish.z.min(t::CEILING - 1.0);
    let edge = t::edge(wish.z) - 1.0;
    wish.x = wish.x.clamp(-edge, edge);

    let lead_at = lead.map(|(l, lb)| return (lb.pos, l.air.vel));
    let (stick, _) = steer(&flight, &terrain, Vec2::new(wish.x, wish.z), wish.speed, &danger, &ahead, style.fear, |q| {
        let mut c = glare(&list, q) - if style.keep > 0.0 && haven.is_none() { style.keep * keeps(&look, &wing.mind, q) } else { 0.0 };
        if let Some((l, v)) = lead_at {
            // Room for you.
            let lead_soon = l + v * 0.5;
            if (q.y - lead_soon.y).abs() < 22.0 {
                let (dx, dz) = ((q.x - lead_soon.x).abs() / 18.0, (q.z - lead_soon.z).abs() / 9.0);
                c += (1.0 - dx.max(dz)).max(0.0) * 5.0;
            }
        }
        // Not up against the sides of the valley.
        return c + (q.x.abs() - 48.0).max(0.0) * 0.05
    });
    let armed = p.has_shots() && (spare || arm.feed() != Feed::Fuel);
    let aim = arm.pick(&look).filter(|_| return armed);
    wing.stick = Pilot { guns: p.gun_ready() && aim.is_some(), aim: aim.map(angles_of), bombs: good_bomb(&look), ..stick };
}
/// How far the second plane may fall behind its place beside you,
/// and how far it may go ahead of it.
const LEASH: (f32, f32) = (26.0, 62.0);

/// How far each plane still gets without its engine:
/// for warnings and for the tests.
pub fn glide_reach(p: &Plane, b: &Body, up: &Upgrades, floor: f32) -> f32 {
    return Frame::of(p, up).reach(b.pos.z, p.air, floor)
}
