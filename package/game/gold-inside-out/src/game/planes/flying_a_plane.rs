//! One step of every plane in the air,
//! from its stick to its wheels.
//!
//! What:
//!     `fly` swaps planes when asked,
//!     starts a parked plane when the player climbs or opens the throttle,
//!     steps every flying plane through its flight frame,
//!     fuels it and steers its view,
//!     sets it down on a pad or crashes it into the valley,
//!     and decides what screen comes after a landing or a last pad.
//! Why:
//!     All planes advance in arrival order in one fixed step,
//!     so the game's rules stay the same with or without a window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function fly(time, pilot, wingman, halt, scroll, terrain, up, stage, sites, check, hangar, wallet, goals, gone, planes, fx, hits, next);
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/planes.rs` into this file:
///     the plane `Plane`,
///     its kind `Kind`,
///     status `Status`,
///     load `Load`,
///     its `Gone` wait,
///     the flight `Air`,
///     `Frame`,
///     `thirst`,
///     `leak`,
///     the helpers `ease`,
///     `use_up`,
///     `pad_below`,
///     `resting`,
///     `touches`,
///     `leave`,
///     `stranded`,
///     the wingman `Wingman`,
///     the resources `Pilot`,
///     `Halt`,
///     `Scroll`,
///     `Terrain`,
///     `Upgrades`,
///     `Stage`,
///     `Sites`,
///     `Checkpoint`,
///     `Hangar`,
///     `Wallet`,
///     `Goals`,
///     the messages `Fx` and `Hit`,
///     and the tuning table `t`.
/// Why:
///     The step of every plane is where all of those numbers and shared pieces meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from './index';
/// ```
use super::*;

/// What:
///     `fly` runs one fixed step of every plane:
///     swaps the plane you fly,
///     starts parked planes,
///     steps every flying plane through its frame,
///     burns its fuel,
///     lands it or breaks it on the land,
///     and chooses the screen after a landing or a last pad.
/// Why:
///     Every plane's movement and the end of a flight happen in one place each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fly(time, pilot, wingman, halt, scroll, terrain, up, stage, sites, check, hangar, wallet, goals, gone, planes, fx, hits, next): void;
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn fly(
    time: Res<Time>,
    (mut pilot, wingman, mut halt): (ResMut<Pilot>, Res<Wingman>, ResMut<Halt>),
    mut scroll: ResMut<Scroll>,
    terrain: Res<Terrain>,
    up: Res<Upgrades>,
    stage: Res<super::Stage>,
    (mut sites, mut check, hangar): (ResMut<sites::Sites>, ResMut<Checkpoint>, Res<Hangar>),
    mut wallet: ResMut<Wallet>,
    mut goals: ResMut<Goals>,
    mut gone: ResMut<Gone>,
    mut planes: Query<(Entity, &mut Plane, &mut Body)>,
    mut fx: MessageWriter<Fx>,
    mut hits: MessageWriter<Hit>,
    mut next: ResMut<NextState<Mode>>,
) {
    let dt = time.delta_secs();
    scroll.prev = scroll.y;

    // Swap planes.
    if std::mem::take(&mut pilot.swap) {
        let near = scroll.y;
        let other = planes
            .iter()
            .find(|(_, p, b)| return !p.lead && (p.flying() || matches!(p.status, Status::Parked(_)) && p.fuel > 0.0 && (-70.0..150.0).contains(&(b.pos.y - near))))
            .map(|(e, ..)| return e);
        if let Some(other_plane) = other {
            for (e, mut p, b) in &mut planes {
                p.lead = e == other_plane;
                if p.lead {
                    p.safe = p.safe.max(t::SAFE_SWAP);
                    p.ahead = b.pos.y - scroll.y;
                }
            }
        }
    }

    // Take-off.
    if gone.wait <= 0.0 && (pilot.climb > 0.3 || pilot.throttle > 0.3) {
        for (_, mut p, b) in &mut planes {
            if p.lead
                && let Status::Parked(s) = p.status
                && p.fuel > 0.0
            {
                leave(&mut p);
                p.ahead = b.pos.y - scroll.y;
                fx.write(Fx::TakeOff { at: b.pos });
                use_up(&mut sites, &terrain, s, &mut fx);
            }
        }
    }

    let (lo, hi) = (stage.0.start, stage.0.end);
    let mut landed = None;
    let closed = sites.closed();
    // Pads where a plane without fuel waits to be set down.
    let held: Vec<(Entity, usize)> = planes.iter().filter_map(|(e, p, b)| return resting(&terrain, p, b).map(|s| return (e, s))).collect();
    let mut led = false;
    for who in in_order(planes.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, mut p, mut b)) = planes.get_mut(who) else { continue };
        b.prev = b.pos;
        p.safe = (p.safe - dt).max(0.0);
        p.flash = (p.flash - dt * 5.0).max(0.0);
        if !p.flying() {
            if let Status::Parked(s) = p.status {
                // Roll to the middle of the pad.
                let q = &terrain.sites[s];
                let to = q.pos.extend(q.base + q.tall + t::GEAR);
                b.pos = to + (b.pos - to) * (-dt * 3.0f32).expo();
                p.bank = ease(p.bank, 0.0, 0.1, dt);
                p.nose = ease(p.nose, 0.0, 0.1, dt);
                p.air = Air::default();
                if p.lead && gone.wait <= 0.0 {
                    let want = b.pos.y.clamp(lo, hi);
                    scroll.speed = ease(scroll.speed, 0.0, 0.5, dt);
                    scroll.y = ease(scroll.y + scroll.speed * dt, want, 0.6, dt);
                    led = true;
                }
            }
            continue;
        }
        // The other plane has a stick of its own and answers it just like yours.
        let stick = if p.lead { *pilot } else { wingman.stick };
        p.fuel = (p.fuel - (thirst(p.air.vel.y) + leak(&p, &up)) * dt).max(0.0);
        let frame = Frame::of(&p, &up);
        frame.step(&mut p.air, &stick, &frame.pace(dt));
        let mut pos = b.pos + p.air.vel * dt;
        if pos.z > t::CEILING {
            pos.z = t::CEILING;
            p.air.vel.z = p.air.vel.z.min(0.0);
        }
        let edge = t::edge(pos.z);
        if pos.x.abs() > edge {
            pos.x = pos.x.clamp(-edge, edge);
            p.air.vel.x = 0.0;
        }
        // The ends of the valley.
        if pos.y < lo && p.air.vel.y < 0.0 || pos.y > hi && p.air.vel.y > 0.0 {
            pos.y = pos.y.clamp(lo, hi);
            (p.air.vel.y, p.air.hold) = (0.0, 0.0);
        }
        p.bank = ease(p.bank, (p.air.vel.x / t::STEER_SPEED).clamp(-1.0, 1.0) * t::BANK.to_radians(), 0.09, dt);
        let nose = if frame.engine { (p.air.vel.z / t::CLIMB_SPEED).clamp(-1.2, 1.2) * t::NOSE.to_radians() } else { p.air.vel.z.arctan2(p.air.vel.y.abs().max(4.0)).clamp(-1.1, 0.5) };
        p.nose = ease(p.nose, nose, 0.10, dt);
        if p.lead {
            // The view follows the plane you fly.
            p.ahead = ease(p.ahead, 0.0, 0.5, dt);
            scroll.speed = p.air.vel.y;
            scroll.y = pos.y - p.ahead;
            led = true;
        }

        // Over a pad: touch down instead of crashing.
        let pad = pad_below(&terrain, pos.truncate());
        if let Some((s, top)) = pad
            && (closed.contains(&s) || held.iter().any(|h| return h.1 == s && h.0 != who))
        {
            // One landing to a pad: a cushion of air keeps every other plane off, as long as its engine
            // runs. One that has just started may still roll.
            let low = top + t::GEAR + if p.safe > 0.0 { 0.0 } else { 7.0 };
            if p.fuel <= 0.0 && pos.z - t::GEAR <= top {
                hits.write(Hit::Plane { who, amount: f32::INFINITY, cause: Cause::Fuel });
            } else if p.fuel > 0.0 && pos.z < low {
                pos.z = ease(pos.z, low, 0.12, dt);
                p.air.vel.z = p.air.vel.z.max(0.0);
            }
            b.pos = pos;
            continue;
        }
        if let Some((s, top)) = pad
            && pos.z - t::GEAR <= top
        {
            pos.z = top + t::GEAR;
            p.air.vel.z = p.air.vel.z.max(0.0);
            // Only the plane you fly can land. The other one rolls over the pad and lifts off again.
            if p.lead {
                let speed = p.air.vel.y;
                if speed.abs() <= t::LAND_SPEED {
                    p.status = Status::Parked(s);
                    p.air = Air::default();
                    scroll.speed = 0.0;
                    landed = Some((s, who));
                } else {
                    p.air.vel.y -= speed.signum() * t::SKID_BRAKE * dt;
                    p.air.hold = p.air.vel.y;
                    hits.write(Hit::Plane { who, amount: t::SKID_DAMAGE * dt, cause: Cause::Skid });
                    fx.write(Fx::Skid { at: pos - Vec3::Z * t::GEAR });
                }
            } else if p.fuel <= 0.0 {
                // Without fuel it stays: it rolls to a stop and waits until you take over.
                let v = p.air.vel;
                let slow = (v.y.abs() - t::SKID_BRAKE * 0.8 * dt).max(0.0);
                p.air = Air { vel: Vec3::new(ease(v.x, 0.0, 0.1, dt), slow * v.y.signum(), 0.0), hold: 0.0, still: 0.0 };
            }
            b.pos = pos;
            continue;
        }
        if touches(&terrain, pos, p.turn()) {
            if p.safe > 0.0 {
                // Freshly started: bounce off instead.
                pos.z = pos.z.max(terrain.surface(pos.truncate()) + 3.0);
                p.air.vel.z = p.air.vel.z.max(t::CLIMB_SPEED * 0.6);
            } else {
                let cause = if p.fuel <= 0.0 {
                    Cause::Fuel
                } else if terrain.site_at(pos.truncate() + Vec2::Y * 6.0 * p.air.vel.y.signum()).or(terrain.site_at(pos.truncate())).is_some_and(|i| return sites.standing(i) && terrain.sites[i].kind != Built::Pad) {
                    Cause::Tower
                } else if terrain.surface(pos.truncate()) <= WATER {
                    Cause::Water
                } else {
                    Cause::Land
                };
                hits.write(Hit::Plane { who, amount: f32::INFINITY, cause });
            }
        }
        b.pos = pos;
    }
    if !led {
        // Nobody to follow: the view rolls to a stop.
        scroll.speed = ease(scroll.speed, 0.0, 0.5, dt);
        scroll.y = (scroll.y + scroll.speed * dt).clamp(lo, hi);
    }

    if let Some((s, who)) = landed {
        let at = terrain.sites[s].pos.extend(terrain.sites[s].base + terrain.sites[s].tall);
        if !sites.list[s].mine {
            sites.list[s].mine = true;
            wallet.gold += t::pad_gold();
            wallet.earned += t::pad_gold();
            fx.write(Fx::Capture { site: s });
            fx.write(Fx::Coins { at, gold: t::pad_gold() });
        }
        check.0 = s;
        let all_down = planes.iter().all(|(_, p, _)| return !p.flying());
        next.set(if goals.met() && all_down {
            Mode::Won
        } else if sites.open_pads(&terrain) == 0 {
            // Whoever still flies, or takes off from here, could never land again.
            goals.last = planes.get(who).ok().map(|x| return (x.1.kind, Cause::NoPad));
            Mode::Lost
        } else if stranded(planes.iter().map(|x| return x.1), &hangar, &wallet) {
            goals.last = planes.get(who).ok().map(|x| return (x.1.kind, Cause::Broke));
            Mode::Lost
        } else {
            Mode::Shop
        });
        halt.0 = true;
    } else if sites.open_pads(&terrain) == 0
        && let Some((_, p, _)) = planes.iter().find(|(_, p, _)| return p.flying())
    {
        goals.last = Some((p.kind, Cause::NoPad));
        next.set(Mode::Lost);
        halt.0 = true;
    }
    if led {
        gone.wait = 0.0;
    }
}
