//! What a hit does to a plane,
//! how a loss is settled,
//! and how the next plane comes into play.
//!
//! What:
//!     `take_damage` applies hits to your planes,
//!     breaks a plane at zero hull and lets the other take over,
//!     `come_back` waits out the pause after a loss and brings on the next plane or ends the game,
//!     `warn` says aloud when fuel or shots run low,
//!     `Gone` holds the pause before the next plane,
//!     `bury`,
//!     `on_pad`,
//!     `join`,
//!     `launch`,
//!     `fly_parked` and `start_in` move planes on and off pads,
//!     and `plug` adds all of those systems to the game.
//! Why:
//!     Damage,
//!     loss and bringing on the next plane are one chain of moments,
//!     and the shop's moves onto and off a pad belong beside them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function takeDamage(...); function comeBack(world); function warn(...); ...
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/planes.rs` into this file:
///     the plane `Plane`,
///     its kind `Kind`,
///     status `Status`,
///     load `Load`,
///     the air state `Air`,
///     its `Frame`,
///     `thirst`,
///     `leak`,
///     `full_hull`,
///     `Load::most`,
///     the helpers `ease`,
///     `use_up`,
///     `resting`,
///     `closed_to`,
///     `fuel_to_pad`,
///     `leave`,
///     `stranded`,
///     `fly`,
///     the wrecks `What` and `Wreck`,
///     the resources `Goals`,
///     `Upgrades`,
///     `Tally`,
///     `Gone`,
///     `Wallet`,
///     `Hangar`,
///     `Checkpoint`,
///     `Scroll`,
///     `Stage`,
///     `Halt`,
///     `Terrain`,
///     `Sites`,
///     the messages `Fx`,
///     `Hit` and `Scar`,
///     and the tuning table `t`.
/// Why:
///     A loss,
///     a warning and a move onto a pad all read and change the same shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from './index';
/// ```
use super::*;

/// Set while no plane is in the air:
/// counts down to what comes next.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct Gone {
    /// Seconds left before the next plane or screen comes.
    pub wait: f32,
}

/// Pause between losing the plane you fly and what comes next.
pub const GONE_TIME: f32 = 2.4;

/// What:
///     `plug(app)` adds the planes' systems to the fixed update:
///     `fly` in the move step,
///     `take_damage` then `come_back` in the settle step,
///     and `warn` last before the scars are marked.
/// Why:
///     The planes move,
///     take harm,
///     come back and warn in the order the rules expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void;
/// ```
pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, fly.in_set(Step::Move)).add_systems(FixedUpdate, (take_damage, come_back).chain().in_set(Step::Settle)).add_systems(FixedUpdate, warn.in_set(Step::Last).before(super::scars::mark));
}

/// What:
///     `take_damage` applies every hit on a plane to its hull and breaks it at zero.
/// Why:
///     All damage to your planes goes through one place that also drops a wreck and hands over the lead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeDamage(commands, hits, planes, terrain, goals, up, tally, gone, fx, scars): void;
/// ```
#[allow(clippy::too_many_arguments)]
fn take_damage(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    mut planes: Query<(Entity, &mut Plane, &Body)>,
    terrain: Res<Terrain>,
    (mut goals, mut up): (ResMut<Goals>, ResMut<Upgrades>),
    mut tally: ResMut<Tally>,
    mut gone: ResMut<Gone>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<scars::Scar>,
) {
    for h in hits.read() {
        let (who, amount, cause) = match *h {
            Hit::Plane { who, amount, cause } => (who, amount, cause),
            Hit::Scorch { what: blaze::Lit::Plane(who), amount, .. } => (who, amount, Cause::Fire),
            _ => continue,
        };
        let Ok((_, mut p, b)) = planes.get_mut(who) else { continue };
        if !p.flying() || p.safe > 0.0 {
            continue;
        }
        tally.side(p.lead).hurt += amount.min(p.hull);
        p.hull -= amount;
        let hard = amount > 1.0 && cause != Cause::Fire;
        if hard {
            p.flash = 1.0;
        }
        if p.lead && hard {
            fx.write(Fx::Hurt { amount: amount.min(100.0) });
        }
        if p.hull > 0.0 {
            continue;
        }
        p.hull = 0.0;
        p.status = Status::Lost;
        let was_lead = std::mem::take(&mut p.lead);
        let name = p.kind.name();
        goals.planes_lost += 1;
        up.planes[p.kind.number()] = Stock::Lost;
        goals.last = Some((p.kind, cause));
        let high = b.pos.z - terrain.surface(b.pos.truncate());
        if high > 6.0 && !matches!(cause, Cause::Land | Cause::Tower | Cause::Water) {
            // Broken in the air: it keeps going, and falls.
            commands.spawn((Wreck::new(What::Plane(p.kind), p.air.vel, p.turn(), t::PLANE_SIZE), Body::at(b.pos)));
        } else {
            scars.write(scars::Scar::Crater { at: b.pos, r: 3.4, burn: 11.0 });
        }
        fx.write(Fx::Crash { at: b.pos, vel: p.air.vel });
        if was_lead {
            // The other plane takes over if it is in the air.
            let mut taken = false;
            for (_, mut q, _) in &mut planes {
                if q.flying() && !taken {
                    q.lead = true;
                    q.safe = t::SAFE_SWAP;
                    taken = true;
                    fx.write(Fx::Say(format!("{name} is lost. You have the {}.", q.kind.name())));
                }
            }
            if !taken {
                gone.wait = GONE_TIME;
            }
        } else {
            fx.write(Fx::Say(format!("Your {name} is lost.")));
        }
    }
}

/// With nobody left in the air:
/// go on with a parked plane,
/// or with a spare from the last pad,
/// and
/// open the shop there.
/// When no plane can go on,
/// the game is lost.
pub fn come_back(world: &mut World) {
    let wait = world.resource::<Gone>().wait;
    if wait <= 0.0 {
        return;
    }
    let dt = world.resource::<Time>().delta_secs();
    let left = (wait - dt).max(0.0);
    world.resource_mut::<Gone>().wait = left;
    if left > 0.0 {
        return;
    }
    bury(world);
    world.resource_mut::<Halt>().0 = true;
    let parked = in_order(world.query_filtered::<(Entity, &Body), With<Plane>>().iter(world)).into_iter().next();
    let next = if parked.is_some() && world.resource::<Goals>().met() {
        // Everything is wrecked, and the only plane left stands on its pad.
        Mode::Won
    } else if let Some(e) = parked {
        fly_parked(world, e);
        world.write_message(Fx::Say(format!("Your {} is waiting on its pad.", world.get::<Plane>(e).unwrap().kind.name())));
        Mode::Shop
    } else if !world.resource::<Hangar>().0.is_empty() {
        // One with fuel first, if there is one.
        let mut h = world.resource_mut::<Hangar>();
        let i = h.0.iter().position(|p| return p.fuel > 0.0).unwrap_or(0);
        let p = h.0.remove(i);
        let name = p.kind.name();
        on_pad(world, p);
        foes::clear_air(world);
        world.write_message(Fx::Say(format!("Your spare {name} is on the pad.")));
        Mode::Shop
    } else {
        Mode::Lost
    };
    let settled = if next == Mode::Shop && (check_pads(world) || check_stranded(world)) { Mode::Lost } else { next };
    world.resource_mut::<NextState<Mode>>().set(settled);
}

/// Is there no pad left for whoever takes off now?
fn check_pads(world: &mut World) -> bool {
    let none = world.resource::<sites::Sites>().open_pads(world.resource::<Terrain>()) == 0;
    if none && let Some(p) = world.query::<&Plane>().iter(world).find(|p| return p.lead).map(|p| return p.kind) {
        world.resource_mut::<Goals>().last = Some((p, Cause::NoPad));
    }
    return none
}

/// What:
///     `check_stranded` says whether a plane stands dry with no gold to fuel it,
///     and then records that as why the game is lost.
/// Why:
///     A game with no plane that can fly and no fuel to buy is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkStranded(world: World): boolean;
/// ```
fn check_stranded(world: &mut World) -> bool {
    let list: Vec<Plane> = world.query::<&Plane>().iter(world).cloned().collect();
    let stuck = stranded(list.iter(), world.resource::<Hangar>(), world.resource::<Wallet>());
    if stuck && let Some(p) = list.iter().find(|p| return p.lead) {
        world.resource_mut::<Goals>().last = Some((p.kind, Cause::Broke));
    }
    return stuck
}

/// Go to a plane that stands on a pad,
/// and fly that one.
pub fn fly_parked(world: &mut World, e: Entity) {
    let y = world.get::<Body>(e).unwrap().pos.y;
    for (o, mut p) in world.query::<(Entity, &mut Plane)>().iter_mut(world) {
        p.lead = o == e;
        p.ahead = 0.0;
    }
    if let Status::Parked(s) = world.get::<Plane>(e).unwrap().status {
        world.resource_mut::<Checkpoint>().0 = s;
    }
    world.insert_resource(Scroll { y, prev: y, speed: 0.0 });
    foes::clear_air(world);
}

/// Trade the first plane of a new game for one of another kind,
/// with everything on board.
pub fn start_in(world: &mut World, kind: Kind) {
    let mut up = *world.resource::<Upgrades>();
    let mut p = world.query::<&mut Plane>().iter_mut(world).find(|p| return p.lead).expect("a new game has a plane");
    up.planes[p.kind.number()] = Stock::ForSale;
    up.planes[kind.number()] = Stock::Yours;
    *p = Plane { status: p.status, lead: true, ..Plane::full(kind, &up) };
    world.insert_resource(up);
}

/// Take the wrecks off the list.
pub fn bury(world: &mut World) {
    let lost: Vec<Entity> = world.query::<(Entity, &Plane)>().iter(world).filter(|(_, p)| return p.status == Status::Lost).map(|(e, _)| return e).collect();
    for e in lost {
        world.despawn(e);
    }
}

/// Put a plane on the last pad you took,
/// with what it has on board.
/// It is the one you fly.
pub fn on_pad(world: &mut World, mut p: Plane) {
    bury(world);
    let pad = world.resource::<Checkpoint>().0;
    let s = world.resource::<Terrain>().sites[pad];
    let y = s.pos.y;
    world.insert_resource(Scroll { y, prev: y, speed: 0.0 });
    p.status = Status::Parked(pad);
    p.lead = true;
    p.safe = t::SAFE_START;
    world.spawn((p, Body::at(s.pos.extend(s.base + s.tall + t::GEAR))));
}

/// Bring a plane into the air beside the pad,
/// to fly along.
pub fn join(world: &mut World, mut p: Plane) {
    bury(world);
    let y = world.resource::<Scroll>().y;
    let lead = world.query::<(&Plane, &Body)>().iter(world).find(|(plane, _)| return plane.lead).map_or(Vec3::new(0.0, y, 20.0), |(_, b)| return b.pos);
    leave(&mut p);
    p.lead = false;
    let side = if lead.x > 0.0 { -1.0 } else { 1.0 };
    let at = Vec2::new(lead.x + side * t::WING_SIDE, lead.y - t::WING_BACK);
    let z = (lead.z + 16.0).max(world.resource::<Terrain>().surface(at) + 9.0).max(WATER + 9.0);
    world.spawn((p, Body::at(at.extend(z))));
}

/// Leave the pad with the plane that stands on it.
pub fn launch(world: &mut World) {
    let mut fx = None;
    for (mut p, b) in world.query::<(&mut Plane, &Body)>().iter_mut(world) {
        if p.lead && let Status::Parked(s) = p.status {
            leave(&mut p);
            p.ahead = 0.0;
            fx = Some((Fx::TakeOff { at: b.pos }, b.pos.y, s));
        }
    }
    if let Some((launch_event, y, s)) = fx {
        world.write_message(launch_event);
        world.resource_scope(|world_without_sites, mut sites: Mut<sites::Sites>| {
            let l = &mut sites.list[s];
            if !std::mem::replace(&mut l.used, true) {
                l.mine = true;
                let left = sites.open_pads(world_without_sites.resource::<Terrain>());
                world_without_sites.write_message(Fx::Shut { site: s, left });
            }
        });
        world.insert_resource(Scroll { y, prev: y, speed: 0.0 });
    }
}

/// Say it in good time when fuel or shots run low,
/// once for each step.
pub fn warn(up: Res<Upgrades>, mut tally: ResMut<Tally>, time: Res<Time>, terrain: Res<Terrain>, sites: Res<sites::Sites>, mut planes: Query<(Entity, &mut Plane, &Body)>, mut fx: MessageWriter<Fx>) {
    for e in in_order(planes.iter().map(|(e, _, b)| return (e, b))) {
        let who = planes.get(e).map_or(0, |x| return x.2.id);
        let closed = closed_to(who, &sites, &terrain, planes.iter().map(|(_, p, b)| return (p, b)));
        let Ok((_, mut p, b)) = planes.get_mut(e) else { continue };
        if !p.flying() {
            continue;
        }
        tally.side(p.lead).air += time.delta_secs();
        let most = Load::most(p.kind, &up);
        let out = leak(&p, &up);
        let need = fuel_to_pad(&terrain, &closed, b.pos.y, out);
        if out > t::LEAK_SAID && !p.leaked {
            p.leaked = true;
            fx.write(Fx::Low { kind: p.kind, lead: p.lead, what: Short::Leak });
        }
        // The warning comes earlier the farther the next pad is.
        let fuel_warning = if p.fuel <= 0.0 { 3 } else if p.fuel < need * 1.15 { 2 } else if p.fuel < need * t::LOW_FUEL + t::LOW_ROOM { 1 } else { 0 };
        if fuel_warning > p.told.0 {
            p.told.0 = fuel_warning;
            fx.write(Fx::Low { kind: p.kind, lead: p.lead, what: [Short::Fuel, Short::FuelNow, Short::NoFuel][fuel_warning as usize - 1] });
        }
        let shots_warning = if most.ammo == 0 { 0 } else if p.ammo == 0 { 2 } else if (p.ammo as f32) < most.ammo as f32 * t::LOW { 1 } else { 0 };
        if shots_warning > p.told.1 {
            p.told.1 = shots_warning;
            fx.write(Fx::Low { kind: p.kind, lead: p.lead, what: [Short::Shots, Short::NoShots][shots_warning as usize - 1] });
        }
    }
}
