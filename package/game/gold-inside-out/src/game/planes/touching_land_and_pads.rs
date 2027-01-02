//! Touching the ground,
//! landing on a pad,
//! leaving it and finding fuel for the way back.
//!
//! What:
//!     `FEELERS` and `touches` test whether a plane's outline meets solid ground,
//!     `pad_below` finds the pad below a spot,
//!     `resting` and `closed_to` say where a dry plane waits and which pads are shut,
//!     `touch_down` gives the stick to set a plane on a pad,
//!     `leave` starts a plane from its pad,
//!     `use_up` closes a pad for good,
//!     `stranded` says when no plane and no gold can go on,
//!     and `fuel_to_pad` gives the fuel to reach the nearest open pad.
//! Why:
//!     Landing and taking off are where a plane meets the valley's ground,
//!     and they must agree with the drawn shape and the pads' state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function touches(terrain, pos, turn); function padBelow(terrain, p); ...
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/planes.rs` into this file:
///     the plane `Plane` and its load `Load`,
///     the air state `Air` and the helper `thirst`,
///     its `Kind`,
///     `Status`,
///     `Gone` and `GONE_TIME`,
///     the sites `Sites` and the terrain `Terrain`,
///     the flight `Flight`,
///     the pilot `Pilot`,
///     the hangar `Hangar` and the wallet `Wallet`,
///     the building kind `Built`,
///     the water `WATER`,
///     the messages `Fx` and `Hit`,
///     and the tuning table `t`.
/// Why:
///     Whether a plane touches,
///     lands,
///     leaves or runs out depends on the land,
///     its pads and its tank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from './index';
/// ```
use super::*;

/// Points on a plane that must stay clear of the land,
/// as shares of its size:
/// nose,
/// tail,
/// wing tips,
/// half way along the wings,
/// and belly.
/// They sit just inside the drawn outline.
const FEELERS: [Vec3; 8] = [
    Vec3::new(0.0, 0.88, -0.02),
    Vec3::new(0.0, 0.45, -0.10),
    Vec3::new(0.0, -0.84, 0.0),
    Vec3::new(0.84, -0.16, 0.08),
    Vec3::new(-0.84, -0.16, 0.08),
    Vec3::new(0.44, 0.06, 0.0),
    Vec3::new(-0.44, 0.06, 0.0),
    Vec3::new(0.0, 0.0, -0.12),
];

/// Does a plane here touch anything solid?
/// Pads do not count:
/// they are for landing.
pub fn touches(terrain: &Terrain, pos: Vec3, turn: Quat) -> bool {
    return FEELERS.iter().any(|&f| {
        let p = pos + turn * (f * t::PLANE_SIZE);
        if p.z >= terrain.surface(p.truncate()) {
            return false;
        }
        let deep = p.z < terrain.surface(p.truncate()) - t::BELLY * 0.35;
        return deep && terrain.site_at(p.truncate()).is_none_or(|s| return terrain.sites[s].kind != Built::Pad)
    })
}

/// The pad below a spot,
/// and the height of its top.
pub fn pad_below(terrain: &Terrain, p: Vec2) -> Option<(usize, f32)> {
    return terrain.sites.iter().enumerate().find(|(_, s)| return s.kind == Built::Pad && s.pos.distance(p) < s.r - 1.0).map(|(i, s)| return (i, s.base + s.tall))
}

/// What:
///     `ease(now, want, lag, dt)` moves a value towards `want` by the share of the gap
///     that one step of length `dt` closes in `lag` seconds.
/// Why:
///     A plane's bank,
///     nose and height catch up smoothly instead of jumping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ease(now: number, want: number, lag: number, dt: number): number;
/// ```
pub(super) fn ease(now: f32, want: f32, lag: f32, dt: f32) -> f32 {
    return want + (now - want) * (-dt / lag).expo()
}

/// The plane that stood here has left:
/// nobody lands on this pad again.
pub(super) fn use_up(sites: &mut sites::Sites, terrain: &Terrain, s: usize, fx: &mut MessageWriter<Fx>) {
    let l = &mut sites.list[s];
    if !l.used {
        (l.mine, l.used) = (true, true);
        fx.write(Fx::Shut { site: s, left: sites.open_pads(terrain) });
    }
}

/// The pad on which a plane without fuel has rolled to a stop,
/// or is about to.
pub fn resting(terrain: &Terrain, p: &Plane, b: &Body) -> Option<usize> {
    if !p.flying() || p.fuel > 0.0 {
        return None;
    }
    return pad_below(terrain, b.pos.truncate()).filter(|(_, top)| return b.pos.z < top + t::GEAR + 1.0).map(|x| return x.0)
}

/// Pads that are no good for a plane:
/// those that had their landing,
/// and those where another one
/// waits without fuel.
pub fn closed_to<'a>(who: u32, sites: &sites::Sites, terrain: &Terrain, planes: impl Iterator<Item = (&'a Plane, &'a Body)>) -> Vec<usize> {
    let mut v = sites.closed();
    v.extend(planes.filter(|(_, b)| return b.id != who).filter_map(|(p, b)| return resting(terrain, p, b)));
    return v
}

/// The stick for setting down on a pad that is right below or close ahead.
pub fn touch_down(f: &super::think::Flight, pad: &crate::world::buildings::Site) -> Pilot {
    let v = f.air.vel;
    let d = pad.pos.extend(pad.base + pad.tall + t::GEAR) - f.at;
    let over = d.truncate().length() < pad.r * 0.8;
    // Down as it comes closer, and onto it once it is slow enough.
    let slow = v.y.abs() < t::LAND_SPEED * 0.8;
    let want = if over && slow { d.z - 4.0 } else { d.z + 5.0 + (d.y.abs() - pad.r).max(0.0) * 0.30 };
    let speed = if over && v.y.abs() < 5.0 { 0.0 } else { super::think::stop_at(f, d.y).clamp(-16.0, 60.0) };
    return Pilot {
        steer: (d.x * 0.10 - v.x * 0.012).clamp(-1.0, 1.0),
        climb: if f.frame.engine { (want * 0.16 - v.z * 0.020).clamp(-1.0, 1.0) } else { ((want - 4.0) * 0.06).clamp(-1.0, 0.6) },
        throttle: super::think::throttle(f, speed),
        ..default()
    }
}

/// Take off:
/// up and away until the usual speed is reached.
pub fn leave(p: &mut Plane) {
    p.status = Status::Flying;
    p.safe = p.safe.max(t::SAFE_START);
    p.air = Air { vel: Vec3::new(0.0, 12.0, t::CLIMB_SPEED * 0.6), hold: t::SPEED_START, still: 0.0 };
}

/// On the ground with a dry tank and no gold for fuel,
/// and no other plane that could go on.
pub fn stranded<'a>(planes: impl Iterator<Item = &'a Plane>, hangar: &'a Hangar, wallet: &Wallet) -> bool {
    let step = (t::FUEL_STEP as f32 * t::FUEL_PRICE).ceil() as u32;
    return wallet.gold < step && !planes.chain(&hangar.0).any(|p| return p.flying() || p.status != Status::Lost && p.fuel > 0.0)
}

/// Fuel for the way to the nearest pad that is not closed,
/// and for setting down there.
pub fn fuel_to_pad(terrain: &Terrain, closed: &[usize], y: f32, leak: f32) -> f32 {
    let mut best = f32::MAX;
    for (i, s) in terrain.sites.iter().enumerate() {
        if s.kind != Built::Pad || closed.contains(&i) {
            continue;
        }
        let d = s.pos.y - y;
        // Ahead as soon as the wings carry it, back tail first.
        let (far, speed) = if d >= -8.0 { (d.max(0.0), t::WINGS_ALL) } else { (d, t::SPEED_MIN) };
        best = best.min(far / speed * (thirst(speed) + leak));
    }
    return best.min(1e4) + (thirst(0.0) + leak) * 6.0
}
