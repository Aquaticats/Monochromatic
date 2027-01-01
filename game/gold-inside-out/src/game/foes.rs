//! The enemy's machines and how they think.
//! Each kind fights in its own way,
//! all as well as they
//! can:
//! they pick the plane that is easiest to hit,
//! wait for a clear shot,
//! load out of sight and
//! get out of the way of what is coming.
//! What holds them back is only their machine:
//! slow shots,
//! slow turning,
//! thin armour and time to load.
//! What can move comes for you from anywhere in the valley.
//! Nothing is left to chance.
use super::arms::{Aimed, Gunner, Stance};
use super::planes::{Kind, Plane};
use super::sights::{Gun as Barrel, between};
use super::sites::Sites;
use super::think::{self, Danger, Mark, Moves, clear, in_sights, meet, meet_turning, prefer, risk};
use super::weapons::{Gun, Shot, Sort, bomb_spot, hull_near};
use super::*;
use crate::maths::Same;
use crate::tuning::{self as t, FoeStats};
use crate::world::buildings::Kind as Built;
use crate::world::level::river_x;
use crate::world::terrain::WATER;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FoeKind {
    /// Floats on top of a spire.
    Crystal { site: usize },
    Tank,
    /// Keeps to the river.
    Boat,
    Wraith,
    Scarab,
    Mine,
    /// Sits on top of an obelisk.
    Prism { site: usize },
    Golem,
    Manta,
    /// Dropped by a manta.
    Seeker,
    /// Their copy of one of your planes,
    /// with the same weapon.
    Rival(Kind),
}
impl FoeKind {
    pub fn stats(&self) -> &'static FoeStats {
        match self {
            FoeKind::Crystal { .. } => &t::CRYSTAL,
            FoeKind::Tank => &t::TANK,
            FoeKind::Boat => &t::BOAT,
            FoeKind::Wraith => &t::WRAITH,
            FoeKind::Scarab => &t::SCARAB,
            FoeKind::Mine => &t::MINE,
            FoeKind::Prism { .. } => &t::PRISM,
            FoeKind::Golem => &t::GOLEM,
            FoeKind::Manta => &t::MANTA,
            FoeKind::Seeker => &t::SEEKER,
            FoeKind::Rival(k) => t::rival(*k),
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            FoeKind::Crystal { .. } => "crystal",
            FoeKind::Tank => "tank",
            FoeKind::Boat => "gunboat",
            FoeKind::Wraith => "wraith",
            FoeKind::Scarab => "scarab",
            FoeKind::Mine => "mine",
            FoeKind::Prism { .. } => "prism",
            FoeKind::Golem => "golem",
            FoeKind::Manta => "manta",
            FoeKind::Seeker => "seeker",
            FoeKind::Rival(k) => match k {
                Kind::Cinder => "rival Cinder",
                Kind::Longbow => "rival Longbow",
                Kind::Scythe => "rival Scythe",
                Kind::Broadside => "rival Broadside",
                Kind::Falcon => "rival Falcon",
                _ => "rival Tempest",
            },
        }
    }
    /// Stands or drives on the ground or the water.
    pub fn grounded(&self) -> bool {
        matches!(self, FoeKind::Tank | FoeKind::Boat | FoeKind::Golem)
    }
    /// Has a gun of its own and stays in its place.
    pub fn fires(&self) -> bool {
        !matches!(self, FoeKind::Mine | FoeKind::Seeker)
    }
    /// Comes for you,
    /// and does not stay where it was built.
    pub fn moves(&self) -> bool {
        !matches!(self, FoeKind::Crystal { .. } | FoeKind::Prism { .. } | FoeKind::Seeker)
    }
    pub fn flies(&self) -> bool {
        matches!(self, FoeKind::Wraith | FoeKind::Scarab | FoeKind::Manta | FoeKind::Rival(_))
    }
}

#[derive(Component, Clone, Debug)]
pub struct Foe {
    pub kind: FoeKind,
    pub hull: f32,
    pub flash: f32,
    /// Time until it is loaded,
    /// and shots left in this load.
    pub cool: f32,
    pub burst: u32,
    /// Loads fired so far.
    pub volleys: u32,
    pub age: f32,
    pub vel: Vec3,
    /// Which way it points,
    /// and where its gun points.
    pub yaw: f32,
    pub lean: Vec2,
    pub aim: Vec3,
    /// The plane it is after,
    /// by its number.
    /// 0 for none.
    pub mark: u32,
    /// Where it is going.
    pub goal: Vec2,
    /// The side it comes from.
    pub side: f32,
    /// How long a prism has been charging.
    pub charge: f32,
    /// The factory that built it,
    /// by its place in the list of buildings.
    pub maker: Option<usize>,
    /// The number a factory stamped on it.
    /// 0 for what stood in the valley from the start.
    pub number: u32,
    pub burns: super::blaze::Burns,
    /// For a Scythe:
    /// its blade.
    pub swing: super::arms::Swing,
    /// Seconds until the alarm reaches a flyer that stands in the valley,
    /// and it sets out.
    pub rest: f32,
    /// How long a loaded rival has been close to you without a shot.
    pub stale: f32,
}
impl Foe {
    pub fn new(kind: FoeKind) -> Self {
        let st = kind.stats();
        Foe { kind, hull: st.hull, flash: 0.0, cool: 0.0, burst: 0, volleys: 0, age: 0.0, vel: Vec3::ZERO, yaw: 0.0, lean: Vec2::ZERO, aim: -Vec3::Y, mark: 0, goal: Vec2::ZERO, side: 1.0, charge: 0.0, maker: None, number: 0, burns: default(), swing: default(), rest: 0.0, stale: 0.0 }
    }
    pub fn stats(&self) -> &'static FoeStats {
        self.kind.stats()
    }
    /// What it pays when it breaks:
    /// mass-produced machines pay nothing.
    pub fn gold(&self) -> u32 {
        if self.number == 0 { t::foe_gold(self.kind) } else { 0 }
    }
    /// Which way its body points.
    pub fn nose(&self) -> Vec3 {
        let flat = Vec3::new(-self.yaw.sine(), self.yaw.cosine(), 0.0);
        // A rival lifts its nose to point it at you.
        if matches!(self.kind, FoeKind::Rival(_)) { flat * self.lean.x.cosine() + Vec3::Z * self.lean.x.sine() } else { flat }
    }
    /// How a plane lies in the air.
    pub fn turn(&self) -> Quat {
        Quat::from_rotation_z(self.yaw) * Quat::from_rotation_x(self.lean.x) * Quat::from_rotation_y(self.lean.y)
    }
    /// Where a rival's weapon reaches while it is loaded or firing:
    /// whose weapon it is,
    /// which way the
    /// plane looks,
    /// how far the weapon turns in degrees,
    /// and how far it reaches.
    /// Your pilots keep out
    /// of there.
    pub fn front(&self) -> Option<(Kind, f32, f32, f32)> {
        let st = self.stats();
        let FoeKind::Rival(k) = self.kind else { return None };
        (self.burst > 0 || self.cool < 0.8).then_some((k, self.yaw, st.cone, st.range))
    }
    /// How far loading has come,
    /// 0 to 1.
    pub fn loaded(&self) -> f32 {
        let gap = self.stats().gap;
        if gap <= 0.0 { 0.0 } else { 1.0 - (self.cool / gap).clamp(0.0, 1.0) }
    }
}

pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, (act, touch).chain().after(super::nav::look).in_set(Step::Think));
}

/// Place everything that belongs to the land.
pub fn muster(world: &mut World) {
    let stage = world.resource::<super::Stage>();
    let flyers = stage.0.flyers.clone();
    let (roads, walks, beats, mines, eyes) = (stage.0.roads.clone(), stage.0.walks.clone(), stage.0.beats.clone(), stage.0.mines.clone(), stage.0.eyes_from);
    let sites = world.resource::<Terrain>().sites.clone();
    world.insert_resource(super::works::open(&sites));
    world.insert_resource(super::nav::Nav::default());
    for (i, s) in sites.iter().enumerate() {
        let kind = match s.kind {
            Built::Spire => FoeKind::Crystal { site: i },
            Built::Obelisk if s.pos.y > eyes => FoeKind::Prism { site: i },
            _ => continue,
        };
        world.spawn((Foe::new(kind), Body::at(perch(s, kind))));
    }
    let place = |world: &mut World, p: Vec2, kind: FoeKind| {
        let z = world.resource::<Terrain>().surface(p) + foot(kind);
        let mut f = Foe::new(kind);
        f.goal = p;
        world.spawn((f, Body::at(p.extend(z))));
    };
    for r in roads {
        place(world, r.a, FoeKind::Tank);
    }
    for r in walks {
        place(world, r.a, FoeKind::Golem);
    }
    for b in beats {
        let y = (b.from + b.to) * 0.5;
        let mut f = Foe::new(FoeKind::Boat);
        f.goal = Vec2::new(river_x(y), y);
        world.spawn((f, Body::at(f_at(y))));
    }
    for (x, y, kind) in flyers {
        let mut f = Foe::new(kind);
        f.yaw = PI;
        f.goal = Vec2::new(x, y);
        f.rest = ((y - t::ALARM.0) / t::ALARM.1).max(0.0);
        let at = Vec3::new(x, y, around(world.resource::<Terrain>(), Vec2::new(x, y)) + 18.0);
        world.spawn((f, Body::at(at)));
    }
    for m in mines {
        let m = mine_spot(world.resource::<Terrain>(), m);
        world.spawn((Foe::new(FoeKind::Mine), Body::at(m)));
    }
}
fn f_at(y: f32) -> Vec3 {
    Vec3::new(river_x(y), y, WATER + 1.25)
}
/// Height of the middle of a ground machine above its feet.
pub fn foot(kind: FoeKind) -> f32 {
    if matches!(kind, FoeKind::Golem) { t::GOLEM.size * 0.80 } else { 1.5 }
}
/// Where a machine sits on top of its building.
pub fn perch(s: &crate::world::buildings::Site, kind: FoeKind) -> Vec3 {
    let up = if matches!(kind, FoeKind::Prism { .. }) { 5.4 } else { 3.6 };
    s.pos.extend(s.base + s.tall + up)
}

/// A mine floats where the level says,
/// but always clear of the land.
pub fn mine_spot(terrain: &Terrain, m: Vec3) -> Vec3 {
    m.with_z(m.z.max(around(terrain, m.truncate()) + 10.0))
}
fn around(terrain: &Terrain, p: Vec2) -> f32 {
    /// Two rings of places,
    /// worked out once.
    static RING: std::sync::LazyLock<[Vec2; 16]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|k| {
            let a = k as f32 * 0.7854;
            Vec2::new(a.cosine(), a.sine()) * if k < 8 { 3.0 } else { 6.0 }
        })
    });
    RING.iter().fold(0.0f32, |top, d| top.max(terrain.surface(p + *d)))
}

/// Remove what is flying at you,
/// when another plane of yours takes over.
pub fn clear_air(world: &mut World) {
    let shots: Vec<Entity> = world.query_filtered::<Entity, With<Shot>>().iter(world).collect();
    let seekers: Vec<Entity> = world.query::<(Entity, &Foe)>().iter(world).filter(|(_, f)| f.kind == FoeKind::Seeker).map(|(e, _)| e).collect();
    for e in shots.into_iter().chain(seekers) {
        world.despawn(e);
    }
}

fn ease(now: f32, want: f32, lag: f32, dt: f32) -> f32 {
    want + (now - want) * (-dt / lag).expo()
}
fn ease_angle(now: f32, want: f32, lag: f32, dt: f32) -> f32 {
    let d = (want - now + PI).rem_euclid(TAU) - PI;
    now + d * (1.0 - (-dt / lag).expo())
}
/// Turn one direction towards another,
/// by at most `most` radians.
/// Says how far it still is.
pub fn turn_to(now: Vec3, want: Vec3, most: f32) -> (Vec3, f32) {
    let angle = now.cross(want).length().arctan2(now.dot(want));
    if angle <= most {
        return (want, 0.0);
    }
    let side = (want - now * now.dot(want)).normalize_or(now.any_orthonormal_vector());
    ((now * most.cosine() + side * most.sine()).normalize(), angle - most)
}

/// What a machine knows about the others.
#[derive(Clone, Copy)]
struct Mate {
    id: u32,
    kind: FoeKind,
    at: Vec3,
    mark: u32,
}
/// Everything the machines look at during one step.
struct Field<'a> {
    dt: f32,
    clock: u32,
    nav: &'a super::nav::Nav,
    terrain: &'a Terrain,
    sites: &'a Sites,
    marks: Vec<Mark>,
    /// What each of them may do next.
    moves: Vec<Moves>,
    mates: Vec<Mate>,
    /// Shots of your planes on their way,
    /// without the size of whoever must dodge.
    shots: Vec<Danger>,
    /// Where bombs will land,
    /// how far they reach,
    /// and when they were seen.
    bombs: Vec<(Vec3, f32)>,
    /// Height and place of the viewpoint's plane:
    /// nothing off the screen fires.
    eye: Vec2,
}
impl Field<'_> {
    fn on_screen(&self, p: Vec3) -> bool {
        let (lo, hi) = t::seen(p.z, self.eye.y);
        (lo + 2.0..hi + 2.0).contains(&(p.y - self.eye.x))
    }
    /// The plane to shoot at,
    /// when the shot would meet it and which way to aim,
    /// so that it leaves
    /// the plane as little room as possible.
    fn aim(&self, f: &Foe, gun: Vec3, fan: u32) -> Option<(Mark, f32, Vec3)> {
        let st = f.stats();
        let nose = f.nose();
        let mut best: Option<(f32, Mark, f32, Vec3)> = None;
        for (m, moves) in self.marks.iter().zip(&self.moves) {
            if gun.distance(m.at) > st.range * 1.4 {
                continue;
            }
            // A shot keeps the movement of the gun it came from.
            let ways = moves.ways(gun, st.shot_speed, f.vel, m, fan);
            let Some((share, time, _, way)) = ways.into_iter().take(4).find(|(_, _, spot, way)| (st.cone >= 180.0 || between(*way, nose) <= st.cone) && gun.distance(*spot) <= st.range && clear(self.terrain, gun, *spot, 4.5)) else { continue };
            let score = prefer(m, time, st.shot_damage * st.burst as f32, f.mark == m.id) * (0.3 + share);
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, *m, time, way));
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }
    /// The plane that a rival's weapon can hit from here,
    /// and which way to point it.
    fn duel(&self, f: &Foe, kind: Kind, at: Vec3) -> Option<(Mark, Vec3)> {
        let (st, arm, nose) = (f.stats(), kind.arm(), f.nose());
        let at = arm.muzzle(f.turn(), at);
        let new = Upgrades::default();
        let arc = arm.arc(&new);
        let look = |m: &Mark| {
            let nose = arm.mid(&Stance { terrain: self.terrain, at, vel: f.vel, nose, to: Some(m.at - at) });
            if let Some((half, long)) = arc {
                // A blade: is it close enough, and as high?
                let d = m.at + m.vel * 0.12 - at - f.vel * 0.12;
                let up = d.z.arctan2(d.truncate().length()).to_degrees();
                let round = between(d.with_z(0.0), nose) <= half * 0.92;
                return (round && up.abs() <= st.cone && d.length() < long + t::PLANE_SIZE * 0.4).then(|| (prefer(m, 0.0, st.shot_damage, f.mark == m.id), *m, (m.at - at).normalize_or(nose)));
            }
            let (way, time) = match arm.sight(&new) {
                Some((speed, drop, range)) => {
                    let gun = Barrel { at, own: f.vel, speed, drop, drag: arm.drag(), range, mid: nose, half: st.cone };
                    let (way, time) = gun.lead(m.at, m.vel);
                    (way, if time * speed > range { f32::INFINITY } else { time })
                }
                None => ((m.at - at).normalize_or(nose), if m.at.distance(at) < st.range - t::PLANE_SIZE { 0.0 } else { f32::INFINITY }),
            };
            (time.is_finite() && between(way, nose) <= st.cone && clear(self.terrain, at, m.at, 4.5)).then(|| (prefer(m, time, st.shot_damage * st.burst as f32, f.mark == m.id), *m, way))
        };
        self.marks.iter().filter_map(look).max_by(|a, b| a.0.total_cmp(&b.0)).map(|b| (b.1, b.2))
    }
    /// Could a gun there reach a plane that keeps its course?
    fn reaches(&self, f: &Foe, gun: Vec3) -> bool {
        let st = f.stats();
        self.marks.iter().any(|m| meet_turning(gun, st.shot_speed, Vec3::ZERO, m, m.vel).is_some_and(|(_, spot, _)| gun.distance(spot) <= st.range && clear(self.terrain, gun, spot, 4.5)))
    }
    /// The nearest plane,
    /// clear or not.
    fn near(&self, at: Vec3) -> Option<&Mark> {
        self.marks.iter().min_by(|a, b| a.at.distance_squared(at).total_cmp(&b.at.distance_squared(at)))
    }
    fn hidden(&self, at: Vec3) -> f32 {
        if self.marks.is_empty() {
            return 0.0;
        }
        self.marks.iter().filter(|m| !clear(self.terrain, m.at, at, 0.0)).count() as f32 / self.marks.len() as f32
    }
    /// What a ground machine thinks of a spot,
    /// apart from its own weapon.
    fn safety(&self, q: Vec2, id: u32, size: f32) -> f32 {
        let mut w = 0.0;
        for (b, reach) in &self.bombs {
            let d = b.truncate().distance(q);
            w -= 2.5 * (1.0 - d / (reach + size * 0.6 + 3.0)).max(0.0);
        }
        for m in &self.marks {
            // Out of the path of a plane that could drop something.
            let ahead = q.y - m.at.y;
            if (-6.0..120.0).contains(&ahead) {
                w -= 0.55 * (1.0 - (q.x - m.at.x).abs() / 16.0).max(0.0);
            }
        }
        for o in &self.mates {
            if o.id != id && o.kind.grounded() {
                w -= 0.8 * (1.0 - o.at.truncate().distance(q) / (size + o.kind.stats().size + 3.0)).max(0.0);
            }
        }
        w
    }
    /// Can a machine drive from here to there?
    /// Not up walls,
    /// into water or through buildings.
    fn way(&self, a: Vec2, b: Vec2, steep: f32, wide: f32) -> bool {
        if b.x.abs() > 56.0 {
            return false;
        }
        let n = (a.distance(b) / 2.0).ceil().max(1.0);
        let mut last = self.terrain.surface(a);
        for k in 1..=n as i32 {
            let p = a.lerp(b, k as f32 / n);
            let h = self.terrain.surface(p);
            if (h - last).abs() > steep || h < super::nav::SHORE {
                return false;
            }
            last = h;
        }
        !self.terrain.sites.iter().enumerate().any(|(i, s)| (self.sites.standing(i) || s.kind == Built::Pad) && s.kind != Built::Wall && s.pos.distance(b) < s.r + wide)
    }
}

/// A golem's throw:
/// flight time and speed,
/// high enough to clear what is in between.
pub fn lob(terrain: &Terrain, gun: Vec3, m: &Mark, moves: &Moves) -> Option<(f32, Vec3)> {
    let ahead = |time: f32| moves.burst(m, time, t::SHELL_BLAST);
    let mut time = 1.6;
    for _ in 0..4 {
        let to = ahead(time);
        time = (to.truncate().distance(gun.truncate()) / t::GOLEM.shot_speed).clamp(t::SHELL_TIME.0, t::SHELL_TIME.1);
    }
    while time <= t::SHELL_TIME.1 {
        let mut to = ahead(time);
        to.x = to.x.clamp(-t::EDGE, t::EDGE);
        to.z = to.z.min(t::CEILING);
        if gun.truncate().distance(to.truncate()) > t::GOLEM.range {
            return None;
        }
        let vel = (to - gun) / time + Vec3::Z * 0.5 * t::GRAVITY * time;
        let free = (1..16).all(|k| {
            let s = time * k as f32 / 16.0;
            let p = gun + vel * s - Vec3::Z * 0.5 * t::GRAVITY * s * s;
            p.z > terrain.surface(p.truncate()) + 1.5
        });
        if free {
            return Some((time, vel));
        }
        time += 0.35;
    }
    None
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn act(
    mut commands: Commands,
    time: Res<Time>,
    (clock, nav): (Res<Clock>, Res<super::nav::Nav>),
    (scroll, up): (Res<Scroll>, Res<Upgrades>),
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    planes: Query<(Entity, &Plane, &Body), Without<Foe>>,
    shots: Query<(&Shot, &Body), (Without<Foe>, Without<Plane>)>,
    mut foes: Query<(Entity, &mut Foe, &mut Body), Without<Plane>>,
    mut tally: ResMut<Tally>,
    mut fx: MessageWriter<Fx>,
    mut hits: MessageWriter<Hit>,
    mut scars: MessageWriter<super::scars::Scar>,
) {
    let dt = time.delta_secs();
    let order = in_order(foes.iter().map(|(e, _, b)| (e, b)));
    let mut field = Field {
        dt,
        clock: clock.0,
        nav: &nav,
        terrain: &terrain,
        sites: &sites,
        marks: think::marks(planes.iter(), &up),
        moves: Vec::new(),
        mates: order.iter().filter_map(|&e| foes.get(e).ok()).map(|(_, f, b)| Mate { id: b.id, kind: f.kind, at: b.pos, mark: f.mark }).collect(),
        shots: think::dangers(shots.iter(), true, Vec3::ZERO),
        bombs: Vec::new(),
        eye: Vec2::new(scroll.y, planes.iter().find(|(_, p, _)| p.lead).map_or(20.0, |(_, _, b)| b.pos.z)),
    };
    let mut falling: Vec<(u32, Vec3, f32)> = shots.iter().filter_map(|(s, b)| if let Sort::Bomb { blast, pull, .. } = s.sort { Some((b.id, bomb_spot(&terrain, b.pos, s.vel, pull), blast)) } else { None }).collect();
    falling.sort_unstable_by_key(|x| x.0);
    field.bombs = falling.into_iter().map(|x| (x.1, x.2)).collect();
    let coming = think::dangers(shots.iter(), false, Vec3::ZERO);
    field.moves = field.marks.iter().map(|m| Moves::of(m, &coming, &terrain)).collect();
    for m in &mut field.marks {
        m.busy = field.mates.iter().filter(|o| o.mark == m.id).count() as u32;
    }

    for e in order {
        let Ok((_, mut f, mut b)) = foes.get_mut(e) else { continue };
        b.prev = b.pos;
        f.flash = (f.flash - dt * 6.0).max(0.0);
        let far = b.pos.y - scroll.y;
        if !f.kind.moves() && !(-170.0..t::WAKE).contains(&far) {
            continue;
        }
        if !f.kind.flies() || far < 170.0 {
            f.age += dt;
        }
        f.cool = (f.cool - dt).max(0.0);
        let st = f.stats();
        let gun;
        match f.kind {
            FoeKind::Crystal { site } | FoeKind::Prism { site } => {
                let s = &terrain.sites[site];
                if !sites.standing(site) {
                    // The tower is falling under it.
                    fx.write(Fx::Boom { at: b.pos, size: st.size, vel: -Vec3::Z * 6.0 });
                    commands.entity(e).despawn();
                    continue;
                }
                b.pos = perch(s, f.kind) + Vec3::Z * (f.age * 1.7).sine() * 0.4;
                gun = b.pos;
                if matches!(f.kind, FoeKind::Crystal { .. }) {
                    f.yaw += dt * (0.7 + 2.0 * f.loaded());
                } else {
                    shine(&mut f, gun, &field, &planes, &mut fx, &mut hits, &mut scars, &mut tally);
                    f.yaw = (-f.aim.x).arctan2(f.aim.y);
                    continue;
                }
            }
            FoeKind::Tank => {
                drive(&mut f, &mut b, &field);
                gun = b.pos + gun_height(&f);
            }
            FoeKind::Golem => {
                drive(&mut f, &mut b, &field);
                gun = b.pos + gun_height(&f);
                throw(&mut commands, &mut f, gun, &field, &mut fx, &mut tally);
                continue;
            }
            FoeKind::Boat => {
                sail(&mut f, &mut b, &field);
                gun = b.pos + gun_height(&f);
            }
            FoeKind::Wraith | FoeKind::Scarab | FoeKind::Manta => {
                let id = b.id;
                hunt(&mut f, &mut b, id, &field, scroll.speed);
                gun = b.pos;
                if f.kind == FoeKind::Manta {
                    if f.cool <= 0.0
                        && field.on_screen(b.pos)
                        && let Some(m) = field.marks.iter().find(|m| m.id == f.mark)
                        && (18.0..st.range).contains(&(b.pos.distance(m.at)))
                        && (b.pos.x - m.at.x).abs() < 46.0
                        && clear(&terrain, b.pos, m.at, 6.0)
                    {
                        f.cool = st.gap;
                        f.volleys += 1;
                        for k in 0..st.burst {
                            // One to each side, so they close in from two ways.
                            let side = if k == 0 { 1.0 } else { -1.0 };
                            let mut s = Foe::new(FoeKind::Seeker);
                            // It drops with the manta's own movement and then speeds up.
                            s.aim = Vec3::new(side * 0.8, -0.55, 0.2).normalize();
                            s.vel = f.vel + s.aim * t::SEEKER.speed * 0.35;
                            s.mark = f.mark;
                            s.yaw = (-s.aim.x).arctan2(s.aim.y);
                            commands.spawn((s, Body::at(b.pos + Vec3::new(side * st.size * 0.5, -2.0, -1.0))));
                            fx.write(Fx::Muzzle { at: b.pos + Vec3::X * side * 4.0, vel: f.vel, col: Vec3::new(0.5, 1.0, 0.35) });
                            tally.foe_shots += 1;
                        }
                    }
                    continue;
                }
            }
            FoeKind::Rival(kind) => {
                let id = b.id;
                hunt(&mut f, &mut b, id, &field, scroll.speed);
                let choice = field.duel(&f, kind, b.pos);
                match choice {
                    Some((m, way)) => (f.mark, f.aim) = (m.id, way),
                    None => f.aim = f.nose(),
                }
                if f.burst == 0 {
                    // With someone in front it glows for a moment before it lets go.
                    // A blade that has begun its swing goes through with it, whether you are still there or not.
                    let begun = kind.arm().arc(&Upgrades::default()).is_some() && f.charge > t::RIVAL_CHARGE * 0.4;
                    let go = (choice.is_some() || begun) && f.cool <= 0.0 && field.on_screen(b.pos);
                    f.charge = if go { f.charge + dt } else { (f.charge - dt * 2.0).max(0.0) };
                    if f.charge >= t::RIVAL_CHARGE {
                        (f.charge, f.burst) = (0.0, st.burst);
                    }
                }
                // Close to you, loaded, and no shot: it does not hang around, but breaks off for a new run.
                let close = field.marks.iter().any(|m| m.at.distance(b.pos) < st.range * 1.3 + 12.0);
                f.stale = if f.burst > 0 || f.cool > 0.0 || f.charge > 0.0 { 0.0 } else { f.stale + dt * close as u32 as f32 };
                if f.stale > t::RIVAL_PATIENCE {
                    (f.stale, f.cool, f.side) = (0.0, t::RIVAL_BREAK, -f.side);
                }
                let fires = f.burst > 0 && f.cool <= 0.0;
                if !fires && !f.swing.on() {
                    continue;
                }
                let list: Vec<Aimed> = field.marks.iter().map(|m| Aimed { who: m.who, at: m.at, vel: m.vel, size: t::PLANE_SIZE * 0.6, id: m.id, hull: m.hull }).collect();
                let arm = kind.arm();
                let mut g = Gunner {
                    terrain: &terrain,
                    sites: &sites,
                    list: &list,
                    at: b.pos,
                    vel: f.vel,
                    turn: f.turn(),
                    mid: f.nose(),
                    barrel: f.volleys,
                    id,
                    left: f.burst,
                    racks: 0,
                    weight: 1.0,
                    lead: false,
                    foe: true,
                    force: st.shot_damage / arm.harm(),
                    aim: Some(f.aim),
                    cone: st.cone,
                    level: [0; 3],
                    dt,
                    shots: Vec::new(),
                    hits: Vec::new(),
                    fx: Vec::new(),
                    scars: Vec::new(),
                    struck: false,
                    swing: None,
                };
                let spent = if fires {
                    tally.foe_shots += 1;
                    arm.fire(&mut g)
                } else {
                    default()
                };
                if let Some(s) = g.swing.take() {
                    f.swing = s;
                }
                if f.swing.on() {
                    f.swing.sweep(&mut g);
                }
                tally.foe_hits += g.struck as u32;
                for (s, at) in g.shots {
                    commands.spawn((s, Body::at(at)));
                }
                hits.write_batch(g.hits);
                fx.write_batch(g.fx);
                scars.write_batch(g.scars);
                if fires {
                    f.vel += spent.kick;
                    f.volleys += 1;
                    f.burst -= 1;
                    f.cool = if f.burst > 0 { spent.cool } else { st.gap };
                }
                continue;
            }
            FoeKind::Mine => {
                drift(&mut f, &mut b, &field);
                if field.marks.iter().any(|m| m.at.distance(b.pos) < t::MINE_NEAR) {
                    fx.write(Fx::Boom { at: b.pos, size: t::MINE_BLAST * 0.75, vel: Vec3::ZERO });
                    f.hull = -1.0;
                }
                continue;
            }
            FoeKind::Seeker => {
                if seek(&mut f, &mut b, &field) {
                    fx.write(Fx::Boom { at: b.pos, size: 2.6, vel: f.vel * 0.4 });
                    if f.age < t::SEEKER_TIME {
                        tally.foe_blocked += 1;
                        scars.write(super::scars::Scar::Burn { at: b.pos, r: t::FOE_BURN.0, heat: t::FOE_BURN.1 });
                    }
                    commands.entity(e).despawn();
                }
                continue;
            }
        }
        // Guns that fire straight shots.
        let mut choice = field.aim(&f, gun, if f.kind == FoeKind::Scarab { st.burst } else { 1 });
        // On its way to a golden plane, a gun that is fixed to its nose waits a moment for it.
        let lured = |id: u32| field.marks.iter().any(|m| m.id == id && m.gold);
        if f.kind == FoeKind::Wraith && f.cool <= 0.0 && f.stale < t::GOLD_WAIT && lured(f.mark) && choice.as_ref().is_some_and(|c| !c.0.gold) {
            f.stale += dt;
            choice = None;
        }
        let want = match &choice {
            Some((m, _, way)) => {
                f.mark = m.id;
                *way
            }
            None => match field.marks.iter().find(|m| m.id == f.mark && m.gold).or_else(|| field.near(gun)) {
                Some(m) => {
                    f.mark = m.id;
                    (m.at - gun).normalize_or(-Vec3::Y)
                }
                None => {
                    f.mark = 0;
                    continue;
                }
            },
        };
        let off;
        if f.kind == FoeKind::Wraith {
            // Its gun is fixed to its nose, which gives a little.
            (f.aim, off) = (want, if between(want, f.nose()) <= st.cone { 0.0 } else { 1.0 });
        } else {
            (f.aim, off) = turn_to(f.aim, want, (st.turn * dt).to_radians());
        }
        if f.cool > 0.0 || choice.is_none() || off > 0.03 || !field.on_screen(b.pos) {
            continue;
        }
        if f.burst == 0 {
            f.burst = st.burst;
        }
        let fan = f.kind == FoeKind::Scarab;
        let by = match f.kind {
            FoeKind::Tank => Gun::Tank,
            FoeKind::Boat => Gun::Boat,
            FoeKind::Wraith => Gun::Wraith,
            FoeKind::Scarab => Gun::Scarab,
            _ => Gun::Crystal,
        };
        let n = if fan { st.burst } else { 1 };
        for k in 0..n {
            let a = if fan { (k as f32 - (n - 1) as f32 * 0.5) * t::FAN.to_radians() } else { 0.0 };
            let dir = Quat::from_rotation_z(a) * f.aim;
            let from = gun + dir * st.size * if f.kind == (FoeKind::Wraith) || fan { 0.6 } else { 0.85 };
            commands.spawn((Shot { sort: Sort::Foe { by }, vel: dir * st.shot_speed + f.vel, damage: st.shot_damage, life: st.range * 1.25 / st.shot_speed, drop: 0.0, lead: false, foe: true }, Body::at(from)));
            fx.write(Fx::Muzzle { at: from, vel: f.vel, col: Vec3::new(1.4, 0.10, 0.06) });
            tally.foe_shots += 1;
        }
        f.burst = if fan { 0 } else { f.burst - 1 };
        f.stale = 0.0;
        f.cool = if f.burst > 0 { t::BURST_GAP } else { st.gap };
        if f.burst == 0 {
            f.volleys += 1;
        }
    }
}

/// Is one of your planes close enough for a machine here to think about how to fight it?
fn in_touch(at: f32, field: &Field) -> bool {
    field.marks.iter().any(|m| (-30.0..115.0).contains(&(at - m.at.y)))
}

/// Tanks and golems:
/// through the valley to where you are,
/// then into the open to fire,
/// behind
/// something to load,
/// and away from bombs.
fn drive(f: &mut Foe, b: &mut Body, field: &Field) {
    let (dt, terrain, st) = (field.dt, field.terrain, f.stats());
    let golem = f.kind == FoeKind::Golem;
    let here = b.pos.truncate();
    let close = in_touch(here.y, field);
    if (field.clock + b.id) % 6 == 0 && !close {
        // Beside each other on the road, not all on one line.
        let lane = ((b.id % 5) as f32 - 2.0) * 1.6;
        f.goal = field.nav.next(here).map_or(here, |p| {
            let side = p + Vec2::X * lane;
            if field.nav.open(side) { side } else { p }
        });
    } else if (field.clock + b.id) % 6 == 0 {
        let up = foot(f.kind) + gun_height(f).z;
        // Loading takes a while: hide until just before it is done.
        let hide = golem || f.cool > 0.9;
        let id = b.id;
        let me = f.clone();
        let on = field.nav.next(here);
        let worth = |q: Vec2| {
            let gun = q.extend(terrain.surface(q) + up);
            let mut w = field.safety(q, id, st.size);
            // Nothing to shoot at from here: on towards you.
            if let Some(p) = on {
                w += 0.35 * (1.0 - q.distance(p) / 12.0).max(-1.0);
            }
            if hide {
                w += 0.8 * field.hidden(gun);
            }
            if golem {
                w += field.marks.iter().zip(&field.moves).any(|(m, moves)| lob(terrain, gun, m, moves).is_some()) as u32 as f32;
            } else if !hide {
                w += field.reaches(&me, gun) as u32 as f32;
            }
            w
        };
        let (steep, wide) = if golem { (2.6, 9.0) } else { (2.0, 6.0) };
        f.goal = think::best_spot(here, if golem { 9.0 } else { 8.0 }, |a, q| field.way(a, q, steep, wide), worth);
    }
    let to = f.goal - here;
    let long = to.length();
    let front = Vec2::new(-f.yaw.sine(), f.yaw.cosine());
    let mut push = Vec2::ZERO;
    if long > 0.6 {
        // Turn first, then get going, and brake in time.
        let way = to / long;
        f.yaw = ease_angle(f.yaw, (-way.x).arctan2(way.y), 0.35, dt);
        let turned = ((front.dot(way) - 0.6) / 0.35).clamp(0.0, 1.0);
        // On the march it does not brake for every corner, but it does for whoever drives in front.
        let brake = if close { long / (st.lag * 1.2) } else { f32::MAX };
        let queue = field.mates.iter().any(|o| o.id < b.id && o.kind.grounded() && (o.at.truncate() - here).dot(way) > 0.0 && o.at.truncate().distance(here) < st.size + o.kind.stats().size + 1.0);
        push = way * (st.speed * if queue && !close { 0.25 } else { 1.0 }).min(brake) * turned;
    }
    let mut v = f.vel.truncate();
    v += (push - v) * (1.0 - (-dt / st.lag).expo());
    let at = here + v * dt;
    f.vel = v.extend(0.0);
    let d = Vec2::new(-f.yaw.sine(), f.yaw.cosine());
    let h = |q: Vec2| terrain.surface(q);
    let (len, wid) = if golem { (3.0, 3.0) } else { (3.4, 2.6) };
    let side = d.perp();
    let (fr, bk) = (h(at + d * len), h(at - d * len));
    let (lf, rt) = (h(at + side * wid), h(at - side * wid));
    let z = (fr + bk + lf + rt) * 0.25 + foot(f.kind);
    b.pos = at.extend(ease(b.pos.z, z, 0.08, dt));
    if !golem {
        let want = Vec2::new(((fr - bk) / (len * 2.0)).arctan(), ((lf - rt) / (wid * 2.0)).arctan());
        f.lean = f.lean.lerp(want, 1.0 - (-dt / 0.12).expo());
    }
}

/// A gunboat does the same along its river.
fn sail(f: &mut Foe, b: &mut Body, field: &Field) {
    let (dt, terrain, st) = (field.dt, field.terrain, f.stats());
    // Is the river free from here to there?
    let wet = |y: f32| {
        (1..=4).all(|i| {
            let q = f_at(b.pos.y + (y - b.pos.y) * i as f32 / 4.0).truncate();
            [-3.0, 0.0, 3.0].iter().all(|dx| terrain.surface(q + Vec2::X * *dx) <= WATER + 0.3) && !field.mates.iter().any(|o| o.id < b.id && o.kind == FoeKind::Boat && o.at.truncate().distance(q) < st.size * 2.0)
        })
    };
    if (field.clock + b.id) % 6 == 0 && !in_touch(b.pos.y, field) {
        // On the way to you.
        let gap = field.marks.first().map_or(0.0, |m| m.at.y + 65.0 - b.pos.y);
        let y = b.pos.y + gap.clamp(-14.0, 14.0);
        f.goal.y = if wet(y) { y } else { b.pos.y };
    } else if (field.clock + b.id) % 6 == 0 {
        let hide = f.cool > 0.9;
        let id = b.id;
        let me = f.clone();
        let worth = |y: f32| {
            let gun = f_at(y) + gun_height(&me);
            let mut w = field.safety(gun.truncate(), id, st.size);
            if hide {
                w += 0.8 * field.hidden(gun);
            } else {
                w += field.reaches(&me, gun) as u32 as f32;
            }
            w
        };
        let mut best = (worth(b.pos.y) + 0.05, b.pos.y);
        for k in [-2.0, -1.0, 1.0, 2.0] {
            let y = b.pos.y + k * 8.0;
            if !wet(y) {
                continue;
            }
            let w = worth(y) - 0.04 * k.abs();
            if w > best.0 {
                best = (w, y);
            }
        }
        f.goal.y = best.1;
    }
    let gap = f.goal.y - b.pos.y;
    if gap.abs() > 0.4 {
        let dir = gap.signum();
        let d = Vec2::new(river_x(b.pos.y + dir * 3.0) - river_x(b.pos.y), dir * 3.0).normalize();
        // Boats are slow to get going and slow to stop.
        f.charge = ease(f.charge, dir * st.speed.min(gap.abs() / (st.lag * 1.2)) * d.y.abs(), st.lag, dt);
        f.yaw = ease_angle(f.yaw, (-d.x).arctan2(d.y), 0.9, dt);
    } else {
        f.charge = ease(f.charge, 0.0, st.lag, dt);
    }
    let y = b.pos.y + f.charge * dt;
    f.vel = Vec3::new((river_x(y) - river_x(b.pos.y)) / dt, f.charge, 0.0);
    b.pos = f_at(y) + Vec3::Z * (f.age * 1.3).sine() * 0.22;
    f.lean = Vec2::new((f.age * 1.1).sine() * 0.05, (f.age * 0.8 + 1.0).sine() * 0.07);
}

/// Flyers.
/// Wraiths and scarabs hold a place ahead of you,
/// to one side of your guns,
/// and come in
/// from both sides at once.
/// Mantas sweep across.
/// All of them slip away from shots.
fn hunt(f: &mut Foe, b: &mut Body, id: u32, field: &Field, speed: f32) {
    let (dt, terrain, st) = (field.dt, field.terrain, f.stats());
    let at = b.pos;
    if f.rest > 0.0 {
        // On guard, in a slow circle, until the alarm comes or you do.
        let you = field.marks.iter().any(|m| m.at.y > at.y - t::WAKE);
        f.rest = if you || f.hull < st.hull { 0.0 } else { f.rest - dt };
        let turn = f.rest * 0.8;
        f.vel = Vec3::new(turn.sine(), turn.cosine(), 0.0) * 7.0;
        b.pos += f.vel * dt;
        f.yaw = (-f.vel.x).arctan2(f.vel.y);
        return;
    }
    let Some(m) = field.marks.iter().max_by(|x, y| {
        let score = |m: &Mark| prefer(m, at.distance(m.at) / 80.0, 10.0, f.mark == m.id);
        score(x).total_cmp(&score(y))
    }) else {
        // Nobody to hunt: wait where it is, high up.
        f.vel = f.vel.lerp(Vec3::new(0.0, speed, 6.0), 1.0 - (-dt / 0.6).expo());
        b.pos += f.vel * dt;
        b.pos.z = b.pos.z.min(t::FOE_CEILING).max(terrain.surface(b.pos.truncate()) + 7.0);
        return;
    };
    if f.mark == 0 || f.kind != FoeKind::Manta {
        f.mark = m.id;
    }
    let floor = |p: Vec2| around(terrain, p) + st.size * 0.55 + 3.0;
    let ready = f.cool < 0.7;
    // Those of the same kind that hunt the same plane share out its two sides.
    let mates: Vec<&Mate> = field.mates.iter().filter(|o| o.kind == f.kind && o.mark == m.id).collect();
    let rank = mates.iter().filter(|o| o.id < id).count();
    let goal = match f.kind {
        FoeKind::Manta => {
            // Sweep from edge to edge, above or below the line of your guns.
            if at.x * f.side > 47.0 {
                f.side = -f.side;
            }
            let y = m.at.y + 58.0 + rank as f32 * 16.0;
            let high = m.at.z + 14.0;
            let z = if high <= t::FOE_CEILING { high } else { m.at.z - 15.0 };
            Vec3::new(f.side * 56.0, y, z)
        }
        _ => {
            let open = if m.at.x > 0.0 { -1.0 } else { 1.0 };
            let side = if rank % 2 == 0 { open } else { -open } * if matches!(f.kind, FoeKind::Rival(_)) { f.side } else { 1.0 };
            // To load it goes where your guns do not point.
            let safe = (m.cone + 4.0).min(30.0);
            // In close to fire, where there is little time to get away, and out again to load: how far
            // in front of you, and how far to the side in degrees.
            let haunt = if let FoeKind::Rival(k) = f.kind { k.arm().haunt(ready, st) } else { None };
            let (ahead, angle) = match (f.kind, ready) {
                (FoeKind::Wraith, true) => (50.0, st.cone * 0.8),
                (FoeKind::Wraith, false) => (88.0, safe),
                // Past the edge of your guns, and its own nose turned to you.
                (FoeKind::Rival(_), true) => (st.range * 0.62, (m.cone + 5.0).min(t::RIVAL_NOSE.0 - 6.0)),
                (FoeKind::Rival(_), false) => (92.0, safe.max(16.0)),
                (_, true) => (70.0, 16.0),
                (_, false) => (98.0, safe.max(16.0)),
            };
            let angle = angle + (rank / 2) as f32 * 6.0;
            let wide = ahead * angle.to_radians().tangent();
            let mut x = m.at.x + side * wide;
            if x.abs() > 50.0 {
                // No room on that side: farther out on the other.
                x = m.at.x - side * (wide + 9.0);
            }
            if let Some(h) = haunt {
                // A place that suits its weapon, on the side where there is room for it.
                // Next to you it keeps to the side that it is on.
                let side = if (at.y - m.at.y).abs() < 40.0 { (at.x - m.at.x).signum() } else { side };
                // With less room there it comes closer, before it crosses over.
                let side = if (m.at.x + side * h.x * 0.7).abs() > 52.0 { -side } else { side };
                Vec3::new((m.at.x + side * h.x).clamp(-52.0, 52.0), m.at.y + h.y, m.at.z + h.z)
            } else {
                Vec3::new(x.clamp(-50.0, 50.0), m.at.y + ahead, m.at.z + if matches!(f.kind, FoeKind::Rival(_)) { 0.0 } else if rank % 2 == 0 { 5.0 } else { 1.0 })
            }
        }
    };
    let mut goal = goal.with_z(goal.z.min(t::FOE_CEILING).max(floor(goal.truncate()).min(t::CEILING)));
    if ready {
        // Nothing fires from off the screen, and you see less far high up.
        goal.y = goal.y.min(field.eye.x + t::seen(goal.z, field.eye.y).1 - 6.0);
        // With a rock in the way it comes closer, or crosses over to your other side.
        if matches!(f.kind, FoeKind::Rival(_)) {
            let d = goal - m.at;
            let spots = [(1.0, 1.0), (1.0, 0.72), (-1.0, 1.0), (-1.0, 0.72), (1.0, 0.5)].map(|(side, far)| m.at + Vec3::new(d.x * side, d.y * far, d.z));
            let open = |g: &&Vec3| g.x.abs() <= 52.0 && clear(terrain, **g, m.at, 5.5) && floor(g.truncate()) <= g.z + 0.5;
            goal = spots.iter().find(open).copied().unwrap_or(goal);
            // To your other side it goes over you, or under, never through.
            if (at.x - m.at.x) * (goal.x - m.at.x) < 0.0 && (at.y - m.at.y).abs() < 26.0 && (goal.y - m.at.y).abs() < 26.0 {
                goal.z = if m.at.z + 15.0 <= t::FOE_CEILING { m.at.z + 15.0 } else { m.at.z - 15.0 };
                if (at.z - m.at.z).abs() < 11.0 {
                    goal.x = m.at.x + (at.x - m.at.x).signum() * 24.0;
                }
            }
        }
    }

    let lag = st.lag;
    if (m.at.y - at.y).abs() > 190.0 {
        // Still far off: straight to you, over whatever is in between.
        let vy = ((goal.y - at.y) * 1.3).clamp(-(st.speed + 34.0), st.speed + 14.0);
        let over = floor(at.truncate() + Vec2::Y * vy * 0.6).max(floor(at.truncate()));
        let to = Vec3::new((goal.x - at.x).clamp(-st.speed, st.speed), vy, (goal.z.max(over) - at.z).clamp(-0.5, 0.8) * st.speed);
        f.vel = f.vel.lerp(to, 1.0 - (-dt / lag).expo());
        b.pos += f.vel * dt;
        b.pos.z = b.pos.z.max(terrain.surface(b.pos.truncate()) + 4.0);
        f.yaw = ease_angle(f.yaw, if vy < 0.0 { PI } else { 0.0 }, 0.3, dt);
        f.lean = f.lean.lerp(Vec2::ZERO, 1.0 - (-dt / 0.2).expo());
        return;
    }
    let room = Vec3::splat(st.size * st.hit + 2.2);
    let list: Vec<Danger> = field.shots.iter().map(|d| Danger { room: d.room + room, ..*d }).collect();
    // A blade has to come closer than a gun.
    let near = if f.kind == FoeKind::Rival(Kind::Scythe) { Vec3::splat(st.size * st.hit + 3.0) } else { room + Vec3::new(9.0, 9.0, 5.0) };
    let touch = st.size * st.hit * 0.62 + t::PLANE_SIZE * 0.42;
    // Where it is at a few moments from now: how long, and how much of its present movement is left.
    let soon = [0.1f32, 0.22, 0.36, 0.52, 0.72, 0.95].map(|s| (s, lag * (1.0 - (-s / lag).expo())));
    let vy = ((goal.y - at.y) * 1.3 + m.vel.y).clamp(-(st.speed + 34.0), st.speed + 14.0);
    let up = st.speed * 0.72;
    let mut best = (f32::MAX, Vec3::ZERO);
    // Straight to its place is one of the ways, so that it can close the last bit slowly.
    let ways = |most: f32, gap: f32| [-most, -most * 0.5, 0.0, most * 0.5, most, (gap * 1.6).clamp(-most, most)];
    let (across, climb) = (ways(st.speed, goal.x - at.x), ways(up, goal.z - at.z));
    for vx in across {
        for vz in climb {
            let v = Vec3::new(vx, vy, vz);
            let start = at + (f.vel - v) * lag;
            let p = start + v * 0.55;
            let mut cost = ((p.x - goal.x) / st.speed).abs() + ((p.z - goal.z) / up).abs();
            cost += risk(start, v, &list, 0.95) * 0.12;
            // It keeps its distance from your planes, whatever they do next: hold their speed, or brake.
            for k in &field.marks {
                let mut least = at.distance(k.at);
                for slower in [0.0, 22.0] {
                    let gap = soon.map(|(s, left)| at + v * s + (f.vel - v) * left - k.at - (k.vel - Vec3::Y * slower) * s);
                    let part = gap.map(|g| (g / near).length());
                    let bad = |n: f32| if n < 1.0 { 1.0 + 2.0 * (1.0 - n) } else { ((1.7 - n) / 0.7).max(0.0) * 0.5 };
                    cost += 7.2 * (0.45 * bad(part.into_iter().fold(f32::MAX, f32::min)) + 0.55 * bad(part[3]));
                    if slower == 0.0 {
                        least = gap.map(Vec3::length).into_iter().fold(least, f32::min);
                    }
                }
                // Whatever comes its way, it never dodges through one.
                if least < at.distance(k.at) - 0.5 {
                    cost += (touch + 4.0 - least).max(0.0) * 1.5;
                }
            }
            // Your guns only matter while it is not about to fire itself.
            let q = start + v * 0.4;
            let bare: f32 = field.marks.iter().map(|k| in_sights(&Mark { at: k.at + k.vel * 0.4, ..*k }, q, st.size * st.hit)).sum();
            cost += bare * if ready { 0.7 } else { 1.5 };
            for o in &field.mates {
                if o.id != id && (o.kind.flies() || matches!(o.kind, FoeKind::Crystal { .. } | FoeKind::Prism { .. } | FoeKind::Mine)) {
                    let near = p.distance(o.at) / (st.size + o.kind.stats().size + 4.0);
                    cost += (1.0 - near).max(0.0) * 2.5;
                }
            }
            for k in 1..=4 {
                let q = start + v * 0.3 * k as f32;
                cost += (floor(q.truncate()) - q.z).max(0.0) * 0.9;
            }
            cost += (p.x.abs() - 54.0).max(0.0) * 0.4 + (p.z - t::FOE_CEILING).max(0.0) * 0.4;
            if cost < best.0 {
                best = (cost, v);
            }
        }
    }
    f.vel = f.vel.lerp(best.1, 1.0 - (-dt / lag).expo());
    b.pos += f.vel * dt;
    b.pos.z = b.pos.z.max(terrain.surface(b.pos.truncate()) + 4.0);
    f.goal = goal.truncate();
    // It faces you, and leans into its turns.
    let k = 1.0 - (-dt / 0.15).expo();
    if f.kind == FoeKind::Manta {
        let face = (-f.vel.x).arctan2(f.vel.y - m.vel.y - 18.0);
        f.yaw = ease_angle(f.yaw, face, 0.25, dt);
        f.lean = f.lean.lerp(Vec2::new(0.0, (f.vel.x.abs() / st.speed * 0.35) * f.vel.x.signum() * -1.0), k);
    } else if let FoeKind::Rival(kind) = f.kind
        && (ready || f.burst > 0)
    {
        // Loaded, it points its nose at you, or its row of guns: where you will be once it has turned.
        let to = m.at - at + (m.vel - f.vel) * t::RIVAL_TURN;
        let flat = if kind.arm().both() { if to.x < 0.0 { to.truncate().perp() } else { -to.truncate().perp() } } else { to.truncate() };
        let most = t::RIVAL_NOSE.0.to_radians();
        let off = ((-flat.x).arctan2(flat.y) - PI + PI).rem_euclid(TAU) - PI;
        f.yaw = ease_angle(f.yaw, PI + off.clamp(-most, most), t::RIVAL_TURN, dt);
        let up = if kind.arm().both() { 0.06 } else { to.z.arctan2(flat.length()).clamp(-t::RIVAL_NOSE.1.to_radians(), t::RIVAL_NOSE.1.to_radians()) };
        f.lean = f.lean.lerp(Vec2::new(up, -f.vel.x / st.speed * 0.45), k);
    } else {
        f.yaw = ease_angle(f.yaw, PI + f.vel.x * 0.010, 0.2, dt);
        f.lean = f.lean.lerp(Vec2::new(0.06, -f.vel.x / st.speed * 0.62), k);
    }
}

/// A prism charges on the spot where you will be when it is done,
/// as fast as its eye can turn.
#[allow(clippy::too_many_arguments)]
fn shine(f: &mut Foe, gun: Vec3, field: &Field, planes: &Query<(Entity, &Plane, &Body), Without<Foe>>, fx: &mut MessageWriter<Fx>, hits: &mut MessageWriter<Hit>, scars: &mut MessageWriter<super::scars::Scar>, tally: &mut Tally) {
    let st = f.stats();
    let left = if f.charge > 0.0 { t::BEAM_CHARGE - f.charge } else { t::BEAM_CHARGE + f.cool.min(0.6) };
    // Where a mark will be, and whether the eye can get there in time.
    let look = |m: &Mark| {
        let spot = m.at + m.vel * left;
        let spot = spot.with_x(spot.x.clamp(-t::EDGE, t::EDGE)).with_z(spot.z.min(t::CEILING));
        let way = (spot - gun).normalize_or(-Vec3::Y);
        let angle = f.aim.angle_between(way).to_degrees();
        let fit = angle < st.turn * left + 1.5 && gun.distance(spot) < st.range && clear(field.terrain, gun, spot, 4.0) && spot.y < gun.y + 6.0;
        (way, angle, fit)
    };
    let held = field.marks.iter().find(|m| f.charge > 0.0 && m.id == f.mark);
    let pick = held.or_else(|| {
        field.marks.iter().min_by(|a, b| {
            let score = |m: &Mark| {
                let (_, angle, fit) = look(m);
                angle * 0.02 + m.at.distance(gun) * 0.01 + if fit { 0.0 } else { 100.0 } - t::PRISM.shot_damage / m.hull.max(1.0) - if fit && m.gold { t::GOLD_LURE * 0.5 } else { 0.0 }
            };
            score(a).total_cmp(&score(b))
        })
    });
    let Some(m) = pick else {
        f.charge = 0.0;
        f.mark = 0;
        return;
    };
    f.mark = m.id;
    let (way, _, fit) = look(m);
    f.aim = turn_to(f.aim, way, (st.turn * field.dt).to_radians()).0;
    if f.charge <= 0.0 {
        if f.cool <= 0.0 && fit && field.on_screen(gun) {
            f.charge = field.dt;
        }
        return;
    }
    f.charge += field.dt;
    if f.charge < t::BEAM_CHARGE {
        return;
    }
    // Everything along the line burns at once.
    f.charge = 0.0;
    f.cool = st.gap;
    f.volleys += 1;
    tally.foe_shots += 1;
    let from = gun + f.aim * st.size * 0.7;
    let mut to = from;
    let mut hit: Vec<Entity> = Vec::new();
    let mut wall = false;
    while gun.distance(to) < st.range * 1.15 {
        to += f.aim * 1.2;
        for m in &field.marks {
            if !hit.contains(&m.who)
                && let Ok((_, p, b)) = planes.get(m.who)
                && (hull_near(p, b.pos, to) || b.pos.distance(to) < t::BEAM_WIDE)
            {
                hit.push(m.who);
                hits.write(Hit::Plane { who: m.who, amount: st.shot_damage, cause: Cause::Shots });
            }
        }
        if to.z < field.terrain.surface(to.truncate()) {
            wall = true;
            scars.write(super::scars::Scar::Burn { at: to, r: 4.5, heat: 1.0 });
            break;
        }
    }
    if !hit.is_empty() {
        tally.foe_hits += 1;
    } else if wall && gun.distance(to) < gun.distance(m.at) * 0.95 {
        tally.foe_blocked += 1;
    }
    fx.write(Fx::Beam { from, to });
}

/// A golem throws in high arcs,
/// so cover does not stop it.
fn throw(commands: &mut Commands, f: &mut Foe, gun: Vec3, field: &Field, fx: &mut MessageWriter<Fx>, tally: &mut Tally) {
    let st = f.stats();
    let mut best: Option<(f32, u32, f32, Vec3)> = None;
    for (m, moves) in field.marks.iter().zip(&field.moves) {
        if let Some((time, vel)) = lob(field.terrain, gun, m, moves) {
            let score = prefer(m, time, st.shot_damage * st.burst as f32, f.mark == m.id);
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, m.id, time, vel));
            }
        }
    }
    let Some((_, id, time, vel)) = best else {
        if let Some(m) = field.near(gun) {
            f.mark = m.id;
            f.aim = turn_to(f.aim, (m.at - gun).normalize_or(-Vec3::Y), (st.turn * field.dt).to_radians()).0;
        }
        return;
    };
    f.mark = id;
    let off;
    (f.aim, off) = turn_to(f.aim, (vel - f.vel).normalize(), (st.turn * field.dt).to_radians());
    if f.cool > 0.0 || off > 0.04 || !field.on_screen(gun) {
        return;
    }
    if f.burst == 0 {
        f.burst = st.burst;
    }
    // The throw makes up for the golem's own steps.
    commands.spawn((Shot { sort: Sort::Shell { fuse: time, blast: t::SHELL_BLAST }, vel, damage: st.shot_damage, life: time + 0.2, drop: t::GRAVITY, lead: false, foe: true }, Body::at(gun)));
    fx.write(Fx::Muzzle { at: gun + f.aim * 3.0, vel: f.vel, col: Vec3::new(0.45, 1.0, 0.5) });
    tally.foe_shots += 1;
    f.burst -= 1;
    f.cool = if f.burst > 0 { t::BURST_GAP * 1.6 } else { st.gap };
    if f.burst == 0 {
        f.volleys += 1;
    }
}

/// A mine drifts to where you will be,
/// once it has noticed you.
fn drift(f: &mut Foe, b: &mut Body, field: &Field) {
    let phase = b.id as f32;
    let sway = Vec3::new((f.age * 0.7 + phase).sine() * 1.2, 0.0, (f.age * 1.1 + phase * 1.7).sine() * 1.2);
    // The sway is kept apart, so the path itself stays exact.
    let still = b.pos - Vec3::new(f.lean.x, 0.0, f.lean.y);
    let st = f.stats();
    let mut push = Vec3::ZERO;
    if let Some(m) = field.marks.iter().filter(|m| (m.at.y - still.y).abs() < t::MINE_SEES).min_by(|x, y| x.at.distance_squared(still).total_cmp(&y.at.distance_squared(still))) {
        // Where it can get in your way.
        let time = ((still.y - m.at.y) / m.vel.y.abs().max(12.0)).abs().min(2.0);
        let to = m.at + m.vel * time * 0.5;
        push = (to - still).clamp_length_max(st.speed);
    }
    f.vel += (push - f.vel) * (1.0 - (-field.dt / st.lag).expo());
    let mut at = still + f.vel * field.dt;
    if (field.clock + b.id) % 4 == 0 {
        f.goal.y = around(field.terrain, at.truncate()) + 9.0;
    }
    at.z += (f.goal.y - at.z).clamp(0.0, 9.0 * field.dt);
    at.z = at.z.min(t::CEILING);
    b.pos = at + sway;
    f.lean = Vec2::new(sway.x, sway.z);
    f.yaw += field.dt * 0.8;
}

/// A seeker flies at you and turns as fast as it can.
/// True when it is spent.
fn seek(f: &mut Foe, b: &mut Body, field: &Field) -> bool {
    let st = f.stats();
    // The nearest one, but gold looks closer than it is.
    let like = |m: &Mark| m.at.distance(b.pos) / if m.gold { 1.8 } else { 1.0 };
    if let Some(m) = field.marks.iter().find(|m| m.id == f.mark).or(field.marks.iter().min_by(|a, b| like(a).total_cmp(&like(b)))) {
        f.mark = m.id;
        let spot = meet(b.pos, st.speed, m.at, m.vel).map_or(m.at, |x| x.1);
        let mut want = (spot - b.pos).normalize_or(-Vec3::Y);
        let now = f.aim;
        if !clear(field.terrain, b.pos, b.pos + now * 22.0, 0.0) {
            want = (now + Vec3::Z * 1.5).normalize();
        }
        f.aim = turn_to(now, want, (st.turn * field.dt).to_radians()).0;
    }
    // Its nose turns first; the movement follows.
    let go = f.aim * st.speed;
    f.vel += (go - f.vel) * (1.0 - (-field.dt / st.lag).expo());
    b.pos += f.vel * field.dt;
    f.yaw = (-f.aim.x).arctan2(f.aim.y);
    f.lean.x = f.aim.z.clamp(-1.0, 1.0);
    f.age > t::SEEKER_TIME || b.pos.z < field.terrain.surface(b.pos.truncate())
}

/// Where the gun sits above the middle of the machine.
pub fn gun_height(f: &Foe) -> Vec3 {
    match f.kind {
        FoeKind::Tank => Vec3::Z * 2.6,
        FoeKind::Boat => Vec3::Z * 2.4,
        FoeKind::Golem => Vec3::Z * t::GOLEM.size * 0.62,
        _ => Vec3::ZERO,
    }
}

/// Mines that went off,
/// seekers that arrive,
/// and planes that fly into machines.
pub fn touch(mut commands: Commands, foes: Query<(Entity, &Foe, &Body)>, planes: Query<(Entity, &Plane, &Body)>, mut hits: MessageWriter<Hit>, mut fx: MessageWriter<Fx>, mut tally: ResMut<Tally>) {
    let mine = in_order(planes.iter().filter(|(_, p, _)| p.flying()).map(|(e, _, b)| (e, b)));
    for e in in_order(foes.iter().map(|(e, _, b)| (e, b))) {
        let Ok((_, f, b)) = foes.get(e) else { continue };
        if f.hull < 0.0 {
            // A mine that felt a plane.
            for &who in &mine {
                let d = planes.get(who).unwrap().2.pos.distance(b.pos);
                if d < t::MINE_BLAST {
                    hits.write(Hit::Plane { who, amount: t::MINE.shot_damage * (1.0 - 0.5 * d / t::MINE_BLAST), cause: Cause::Shots });
                }
            }
            commands.entity(e).despawn();
            continue;
        }
        let st = f.stats();
        for &who in &mine {
            let (_, p, pb) = planes.get(who).unwrap();
            if p.safe > 0.0 {
                continue;
            }
            if f.kind == FoeKind::Seeker {
                if hull_near(p, pb.pos, b.pos) || hull_near(p, pb.pos, (b.pos + b.prev) * 0.5) {
                    hits.write(Hit::Plane { who, amount: st.shot_damage, cause: Cause::Shots });
                    fx.write(Fx::Boom { at: b.pos, size: 3.6, vel: p.air.vel });
                    tally.foe_hits += 1;
                    commands.entity(e).despawn();
                    break;
                }
            } else if pb.pos.distance(b.pos) < st.size * st.hit * 0.62 + t::PLANE_SIZE * 0.42 {
                hits.write(Hit::Plane { who, amount: f32::INFINITY, cause: Cause::Ram });
                hits.write(Hit::Foe { who: e, amount: 1000.0, at: b.pos, lead: p.lead });
                fx.write(Fx::Boom { at: b.pos, size: st.size, vel: (p.air.vel + f.vel) * 0.5 });
            }
        }
    }
}
