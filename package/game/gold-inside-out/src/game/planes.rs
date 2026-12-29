//! Your planes:
//! what each carries,
//! crashing,
//! landing,
//! loss and what comes after it.
use super::arms::{Arm, Feed, Swing};
use super::flight::{Air, Frame, carry, weight};
use super::wing::Wingman;
use super::wrecks::{What, Wreck};
use super::*;
use crate::maths::Same;
use crate::tuning::{self as t, Craft};
use crate::world::buildings::Kind as Built;
use crate::world::terrain::WATER;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Twin guns.
    Kestrel,
    /// Lightning that jumps from enemy to enemy.
    Tempest,
    /// A flamethrower that burns the engine's fuel.
    Cinder,
    /// No gun,
    /// but the most and the heaviest bombs.
    Anvil,
    /// One big cannon,
    /// whose shell goes through everything in line.
    Longbow,
    /// A long blade that swings around it.
    Scythe,
    /// Rows of guns on both sides.
    Broadside,
    /// A few heavy missiles that follow their target.
    Falcon,
}
pub const MOST_KINDS: usize = 8;
/// Every kind there is,
/// in the order of the shop.
pub const KINDS: [Kind; 8] = [Kind::Kestrel, Kind::Tempest, Kind::Cinder, Kind::Anvil, Kind::Longbow, Kind::Scythe, Kind::Broadside, Kind::Falcon];
impl Kind {
    /// Its numbers.
    pub fn craft(self) -> &'static Craft {
        match self {
            Kind::Kestrel => &t::KESTREL,
            Kind::Tempest => &t::TEMPEST,
            Kind::Cinder => &t::CINDER,
            Kind::Anvil => &t::ANVIL,
            Kind::Longbow => &t::LONGBOW,
            Kind::Scythe => &t::SCYTHE,
            Kind::Broadside => &t::BROADSIDE,
            Kind::Falcon => &t::FALCON,
        }
    }
    /// How its weapon works.
    pub fn arm(self) -> &'static dyn Arm {
        match self {
            Kind::Kestrel => &super::arms::Bolts,
            Kind::Tempest => &super::arms::Lightning,
            Kind::Cinder => &super::arms::Flames,
            Kind::Anvil => &super::arms::Bombs,
            Kind::Longbow => &super::arms::Cannon,
            Kind::Scythe => &super::arms::Blade,
            Kind::Broadside => &super::arms::SideGuns,
            Kind::Falcon => &super::arms::Missiles,
        }
    }
    pub fn name(self) -> &'static str {
        self.craft().name
    }
    /// The enemy flies its own copies of these.
    /// It has no Kestrel,
    /// and no Anvil:
    /// a bomber would have
    /// to fly right above you to hit you,
    /// and you could not see your own plane under it.
    pub fn copied(self) -> bool {
        !matches!(self, Kind::Kestrel | Kind::Anvil)
    }
    pub fn number(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Flying,
    /// On the pad with this number in the level's list.
    Parked(usize),
    Lost,
}

#[derive(Component, Clone, Debug)]
pub struct Plane {
    pub kind: Kind,
    pub status: Status,
    /// You fly this one.
    pub lead: bool,
    pub hull: f32,
    pub air: Air,
    /// Distance ahead of the middle of the screen,
    /// while the view catches up after a swap.
    pub ahead: f32,
    pub bank: f32,
    pub nose: f32,
    pub cool: f32,
    pub bomb_cool: f32,
    /// Shots of the main weapon fired so far.
    pub barrel: u32,
    /// What is left on board.
    pub fuel: f32,
    pub ammo: u32,
    pub bombs: u32,
    /// Warnings already given about fuel and about shots.
    pub told: (u8, u8),
    /// The player knows that it leaks.
    pub leaked: bool,
    pub safe: f32,
    pub flash: f32,
    pub burns: super::blaze::Burns,
    /// For a Scythe:
    /// its blade.
    pub swing: Swing,
    /// Painted gold,
    /// all the way through.
    /// Enemies like that.
    pub gold: bool,
}

impl Plane {
    /// As it comes from the factory:
    /// whole,
    /// with nothing on board.
    pub fn new(kind: Kind) -> Self {
        Plane {
            kind,
            status: Status::Parked(0),
            lead: false,
            hull: kind.craft().hull,
            air: Air::default(),
            ahead: 0.0,
            bank: 0.0,
            nose: 0.0,
            cool: 0.0,
            bomb_cool: 0.0,
            barrel: 0,
            fuel: 0.0,
            ammo: 0,
            bombs: 0,
            told: (0, 0),
            leaked: false,
            safe: 0.0,
            flash: 0.0,
            burns: default(),
            swing: default(),
            gold: false,
        }
    }
    /// With everything on board that fits.
    pub fn full(kind: Kind, up: &Upgrades) -> Self {
        let most = Load::most(kind, up);
        let mut p = Plane::new(kind);
        p.put(&most);
        p
    }
    pub fn flying(&self) -> bool {
        self.status == Status::Flying
    }
    pub fn turn(&self) -> Quat {
        Quat::from_rotation_z(-self.bank * 0.22) * Quat::from_rotation_x(self.nose) * Quat::from_rotation_y(self.bank)
    }
    /// Has the gun loaded,
    /// and is there something left to fire?
    pub fn gun_ready(&self) -> bool {
        self.cool <= 0.0 && self.has_shots()
    }
    /// Is there anything left to fire?
    pub fn has_shots(&self) -> bool {
        match self.kind.arm().feed() {
            Feed::Shots => self.ammo > 0,
            Feed::Fuel => self.fuel > 0.0,
            Feed::Bombs => self.bombs > 0,
            Feed::Nothing => true,
        }
    }
    pub fn bomb_ready(&self) -> bool {
        self.bomb_cool <= 0.0 && self.bombs > 0
    }
    /// Weight now,
    /// where 1 is an empty plane of this kind.
    pub fn weight(&self) -> f32 {
        weight(self.kind.craft(), self.fuel, self.ammo, self.bombs)
    }
    /// What is on board,
    /// rounded down.
    pub fn load(&self) -> Load {
        Load { hull: self.hull.max(0.0) as u32, fuel: self.fuel.max(0.0) as u32, ammo: self.ammo, bombs: self.bombs }
    }
    fn put(&mut self, l: &Load) {
        (self.hull, self.fuel, self.ammo, self.bombs) = (l.hull as f32, l.fuel as f32, l.ammo, l.bombs);
        self.told = (0, 0);
        self.leaked = false;
    }
    /// Bring the plane to a load:
    /// buy what is missing and leave behind what is too much.
    /// Takes back
    /// nothing,
    /// and mends but never breaks.
    pub fn change(&mut self, to: &Load) {
        if to.hull as f32 > self.hull {
            self.hull = to.hull as f32;
        }
        if to.fuel != self.load().fuel {
            self.fuel = to.fuel as f32;
        }
        (self.ammo, self.bombs) = (to.ammo, to.bombs);
        self.told = (0, 0);
        self.leaked = false;
    }
    /// Gold to bring the plane to a load.
    pub fn cost(&self, to: &Load) -> u32 {
        let c = self.kind.craft();
        let more = |to: f32, now: f32| (to - now).max(0.0);
        let fuel = if to.fuel == self.load().fuel { 0.0 } else { more(to.fuel as f32, self.fuel) };
        let hull = if to.hull == self.load().hull { 0.0 } else { more(to.hull as f32, self.hull) };
        let sum = fuel * t::FUEL_PRICE + hull / c.hull * t::MEND_PRICE + more(to.ammo as f32, self.ammo as f32) * c.shot_price + more(to.bombs as f32, self.bombs as f32) * if self.kind.arm().feed() == super::arms::Feed::Bombs { c.shot_price } else { t::BOMB_PRICE };
        (sum - 0.001).ceil().max(0.0) as u32
    }
}

/// What a plane carries,
/// and its hull,
/// in whole units.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Load {
    pub hull: u32,
    pub fuel: u32,
    pub ammo: u32,
    pub bombs: u32,
}
impl Load {
    /// The most a kind of plane can have.
    pub fn most(kind: Kind, up: &Upgrades) -> Self {
        let c = kind.craft();
        let more = 1.0 + t::STORES_STEP * up.stores as f32;
        Load { hull: full_hull(kind, up) as u32, fuel: (c.tank * more) as u32, ammo: (c.rounds as f32 * more) as u32, bombs: (c.bombs as f32 * more) as u32 }
    }
    /// Never more than fits.
    pub fn within(self, m: &Load) -> Self {
        Load { hull: self.hull.min(m.hull), fuel: self.fuel.min(m.fuel), ammo: self.ammo.min(m.ammo), bombs: self.bombs.min(m.bombs) }
    }
}

pub fn full_hull(kind: Kind, up: &Upgrades) -> f32 {
    kind.craft().hull * (1.0 + t::HULL_STEP * up.hull as f32)
}
/// Fuel used in one second at a speed,
/// tail first when it is less than nothing.
/// Wings carry a plane for free once
/// it is fast enough.
/// What they don't carry the engine has to lift,
/// and that is what costs most.
pub fn thirst(speed: f32) -> f32 {
    t::BURN + t::BURN_SPEED * (speed.abs() / t::SPEED_MAX).min(1.0) + t::BURN_LIFT * (1.0 - carry(speed))
}

/// Fuel lost in one second through the holes in the hull,
/// at any speed.
/// Only repairs stop it.
pub fn leak(p: &Plane, up: &Upgrades) -> f32 {
    let gone = 1.0 - (p.hull / full_hull(p.kind, up)).clamp(0.0, 1.0);
    t::LEAK * gone * gone
}

/// Set while no plane is in the air:
/// counts down to what comes next.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct Gone {
    pub wait: f32,
}
/// Pause between losing the plane you fly and what comes next.
pub const GONE_TIME: f32 = 2.4;

pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, fly.in_set(Step::Move)).add_systems(FixedUpdate, (take_damage, come_back).chain().in_set(Step::Settle)).add_systems(FixedUpdate, warn.in_set(Step::Last).before(super::scars::mark));
}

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
    FEELERS.iter().any(|&f| {
        let p = pos + turn * (f * t::PLANE_SIZE);
        if p.z >= terrain.surface(p.truncate()) {
            return false;
        }
        let deep = p.z < terrain.surface(p.truncate()) - t::BELLY * 0.35;
        deep && terrain.site_at(p.truncate()).is_none_or(|s| terrain.sites[s].kind != Built::Pad)
    })
}

/// The pad below a spot,
/// and the height of its top.
pub fn pad_below(terrain: &Terrain, p: Vec2) -> Option<(usize, f32)> {
    terrain.sites.iter().enumerate().find(|(_, s)| s.kind == Built::Pad && s.pos.distance(p) < s.r - 1.0).map(|(i, s)| (i, s.base + s.tall))
}

fn ease(now: f32, want: f32, lag: f32, dt: f32) -> f32 {
    want + (now - want) * (-dt / lag).expo()
}

#[allow(clippy::too_many_arguments)]
fn fly(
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
            .find(|(_, p, b)| !p.lead && (p.flying() || matches!(p.status, Status::Parked(_)) && p.fuel > 0.0 && (-70.0..150.0).contains(&(b.pos.y - near))))
            .map(|(e, ..)| e);
        if let Some(other) = other {
            for (e, mut p, b) in &mut planes {
                p.lead = e == other;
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
    let held: Vec<(Entity, usize)> = planes.iter().filter_map(|(e, p, b)| resting(&terrain, p, b).map(|s| (e, s))).collect();
    let mut led = false;
    for who in in_order(planes.iter().map(|(e, _, b)| (e, b))) {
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
            && (closed.contains(&s) || held.iter().any(|h| h.1 == s && h.0 != who))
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
                } else if terrain.site_at(pos.truncate() + Vec2::Y * 6.0 * p.air.vel.y.signum()).or(terrain.site_at(pos.truncate())).is_some_and(|i| sites.standing(i) && terrain.sites[i].kind != Built::Pad) {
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
        let all_down = planes.iter().all(|(_, p, _)| !p.flying());
        next.set(if goals.met() && all_down {
            Mode::Won
        } else if sites.open_pads(&terrain) == 0 {
            // Whoever still flies, or takes off from here, could never land again.
            goals.last = planes.get(who).ok().map(|x| (x.1.kind, Cause::NoPad));
            Mode::Lost
        } else if stranded(planes.iter().map(|x| x.1), &hangar, &wallet) {
            goals.last = planes.get(who).ok().map(|x| (x.1.kind, Cause::Broke));
            Mode::Lost
        } else {
            Mode::Shop
        });
        halt.0 = true;
    } else if sites.open_pads(&terrain) == 0
        && let Some((_, p, _)) = planes.iter().find(|(_, p, _)| p.flying())
    {
        goals.last = Some((p.kind, Cause::NoPad));
        next.set(Mode::Lost);
        halt.0 = true;
    }
    if led {
        gone.wait = 0.0;
    }
}

/// The plane that stood here has left:
/// nobody lands on this pad again.
fn use_up(sites: &mut sites::Sites, terrain: &Terrain, s: usize, fx: &mut MessageWriter<Fx>) {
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
    pad_below(terrain, b.pos.truncate()).filter(|(_, top)| b.pos.z < top + t::GEAR + 1.0).map(|x| x.0)
}
/// Pads that are no good for a plane:
/// those that had their landing,
/// and those where another one
/// waits without fuel.
pub fn closed_to<'a>(who: u32, sites: &sites::Sites, terrain: &Terrain, planes: impl Iterator<Item = (&'a Plane, &'a Body)>) -> Vec<usize> {
    let mut v = sites.closed();
    v.extend(planes.filter(|(_, b)| b.id != who).filter_map(|(p, b)| resting(terrain, p, b)));
    v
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
    Pilot {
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
    wallet.gold < step && !planes.chain(&hangar.0).any(|p| p.flying() || p.status != Status::Lost && p.fuel > 0.0)
}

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
        let i = h.0.iter().position(|p| p.fuel > 0.0).unwrap_or(0);
        let p = h.0.remove(i);
        let name = p.kind.name();
        on_pad(world, p);
        foes::clear_air(world);
        world.write_message(Fx::Say(format!("Your spare {name} is on the pad.")));
        Mode::Shop
    } else {
        Mode::Lost
    };
    let next = if next == Mode::Shop && (check_pads(world) || check_stranded(world)) { Mode::Lost } else { next };
    world.resource_mut::<NextState<Mode>>().set(next);
}
/// Is there no pad left for whoever takes off now?
fn check_pads(world: &mut World) -> bool {
    let none = world.resource::<sites::Sites>().open_pads(world.resource::<Terrain>()) == 0;
    if none && let Some(p) = world.query::<&Plane>().iter(world).find(|p| p.lead).map(|p| p.kind) {
        world.resource_mut::<Goals>().last = Some((p, Cause::NoPad));
    }
    none
}
fn check_stranded(world: &mut World) -> bool {
    let list: Vec<Plane> = world.query::<&Plane>().iter(world).cloned().collect();
    let stuck = stranded(list.iter(), world.resource::<Hangar>(), world.resource::<Wallet>());
    if stuck && let Some(p) = list.iter().find(|p| p.lead) {
        world.resource_mut::<Goals>().last = Some((p.kind, Cause::Broke));
    }
    stuck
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
    let mut p = world.query::<&mut Plane>().iter_mut(world).find(|p| p.lead).expect("a new game has a plane");
    up.planes[p.kind.number()] = Stock::ForSale;
    up.planes[kind.number()] = Stock::Yours;
    *p = Plane { status: p.status, lead: true, ..Plane::full(kind, &up) };
    world.insert_resource(up);
}

/// Take the wrecks off the list.
pub fn bury(world: &mut World) {
    let lost: Vec<Entity> = world.query::<(Entity, &Plane)>().iter(world).filter(|(_, p)| p.status == Status::Lost).map(|(e, _)| e).collect();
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
    let lead = world.query::<(&Plane, &Body)>().iter(world).find(|(p, _)| p.lead).map_or(Vec3::new(0.0, y, 20.0), |(_, b)| b.pos);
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
    if let Some((fx, y, s)) = fx {
        world.write_message(fx);
        world.resource_scope(|world, mut sites: Mut<sites::Sites>| {
            let l = &mut sites.list[s];
            if !std::mem::replace(&mut l.used, true) {
                l.mine = true;
                let left = sites.open_pads(world.resource::<Terrain>());
                world.write_message(Fx::Shut { site: s, left });
            }
        });
        world.insert_resource(Scroll { y, prev: y, speed: 0.0 });
    }
}

/// Say it in good time when fuel or shots run low,
/// once for each step.
pub fn warn(up: Res<Upgrades>, mut tally: ResMut<Tally>, time: Res<Time>, terrain: Res<Terrain>, sites: Res<sites::Sites>, mut planes: Query<(Entity, &mut Plane, &Body)>, mut fx: MessageWriter<Fx>) {
    for e in in_order(planes.iter().map(|(e, _, b)| (e, b))) {
        let who = planes.get(e).map_or(0, |x| x.2.id);
        let closed = closed_to(who, &sites, &terrain, planes.iter().map(|(_, p, b)| (p, b)));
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
        let now = if p.fuel <= 0.0 { 3 } else if p.fuel < need * 1.15 { 2 } else if p.fuel < need * t::LOW_FUEL + t::LOW_ROOM { 1 } else { 0 };
        if now > p.told.0 {
            p.told.0 = now;
            fx.write(Fx::Low { kind: p.kind, lead: p.lead, what: [Short::Fuel, Short::FuelNow, Short::NoFuel][now as usize - 1] });
        }
        let now = if most.ammo == 0 { 0 } else if p.ammo == 0 { 2 } else if (p.ammo as f32) < most.ammo as f32 * t::LOW { 1 } else { 0 };
        if now > p.told.1 {
            p.told.1 = now;
            fx.write(Fx::Low { kind: p.kind, lead: p.lead, what: [Short::Shots, Short::NoShots][now as usize - 1] });
        }
    }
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
    best.min(1e4) + (thirst(0.0) + leak) * 6.0
}
