//! Everything that flies through the air to hurt something,
//! and what it does when it arrives.
//! Whatever is fired keeps the movement of whoever fired it.
use super::arms::{Aimed, Gunner, Missiles, SITES, Swing, chase};
use super::blaze::{Light, Lit};
use super::foes::{Foe, turn_to};
use super::planes::Plane;
use super::scars::Scar;
use super::sites::Sites;
use super::sights::between;
use super::think::seen;
use super::wing::Wingman;
use super::*;
use super::wrecks::{What, Wreck};
use crate::tuning as t;
use crate::world::buildings::Kind as Built;
use crate::world::terrain::WATER;

/// Whose gun a straight enemy shot came from.
/// Only the picture depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gun {
    Crystal,
    Tank,
    Boat,
    Wraith,
    Scarab,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    /// A bullet of a Kestrel:
    /// how often it can still bounce and did already,
    /// the share of its force
    /// it keeps then,
    /// and the number of what it hit last.
    Bolt { left: u8, done: u8, keep: f32, last: u32 },
    /// A puff of burning fuel out of a flamethrower.
    /// Air slows it,
    /// and it grows as it goes.
    /// What it
    /// touches burns on:
    /// `burn` is the harm in a second and `stay` the most seconds.
    /// `hot` is how far
    /// "Hotter flame" is,
    /// and `jet` which of the two nozzles it left.
    Flame { age: f32, burn: f32, stay: f32, hot: u8, jet: u8 },
    /// `pull` is what its fins do to its movement in a second.
    /// `big` is 0 for the bombs that every
    /// plane has,
    /// and more for those of an Anvil.
    Bomb { blast: f32, pull: Vec2, big: u8 },
    /// A shell of a Broadside:
    /// bursts with this radius,
    /// or not at all.
    Ball { blast: f32, big: u8 },
    /// A missile that follows the thing with this number,
    /// for as long as the plane with the number
    /// `by` keeps it inside its cone.
    /// It turns by `fins` degrees in a second and gets as fast as `top`.
    Missile { mark: u32, by: u32, cone: f32, fins: f32, top: f32, blast: f32, big: u8 },
    /// A shell out of a Longbow's cannon.
    /// It goes through what it hits,
    /// keeps this share of its force
    /// each time,
    /// and remembers the last two things.
    /// `big` is how far "Bigger shell" is.
    Slug { keep: f32, big: u8, met: [u32; 2] },
    /// An enemy's,
    /// flying straight.
    Foe { by: Gun },
    /// Thrown by a golem:
    /// bursts after `fuse` seconds,
    /// or near a plane.
    Shell { fuse: f32, blast: f32 },
}
#[derive(Component, Clone, Copy, Debug)]
pub struct Shot {
    pub sort: Sort,
    pub vel: Vec3,
    pub damage: f32,
    pub life: f32,
    pub drop: f32,
    /// Fired by the plane you fly,
    /// not by the other one.
    pub lead: bool,
    /// Fired by the enemy.
    pub foe: bool,
}

pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, (fire, move_shots).chain().in_set(Step::Shoot)).add_systems(FixedUpdate, hurt_foes.in_set(Step::Hit));
}

#[allow(clippy::too_many_arguments)]
fn fire(
    mut commands: Commands,
    time: Res<Time>,
    pilot: Res<Pilot>,
    wingman: Res<Wingman>,
    scroll: Res<Scroll>,
    up: Res<Upgrades>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    mut tally: ResMut<Tally>,
    mut planes: Query<(Entity, &mut Plane, &Body)>,
    foes: Query<(Entity, &Foe, &Body)>,
    mut hits: MessageWriter<Hit>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
) {
    let dt = time.delta_secs();
    let list: Vec<Aimed> = seen(foes.iter(), scroll.y).iter().map(Aimed::from).collect();
    for e in in_order(planes.iter().map(|(e, _, b)| (e, b))) {
        let Ok((_, mut p, b)) = planes.get_mut(e) else { continue };
        // What a step has over goes to the next shot, so that guns fire as fast as their numbers say.
        p.cool = (p.cool - dt).max(-dt);
        p.bomb_cool = (p.bomb_cool - dt).max(0.0);
        if !p.flying() {
            p.swing = Swing::default();
            continue;
        }
        let lead = p.lead;
        let stick = if lead { *pilot } else { wingman.stick };
        let fires = stick.guns && p.gun_ready();
        if fires || p.swing.on() {
            p.barrel = p.barrel.wrapping_add(fires as u32);
            let arm = p.kind.arm();
            let mut g = Gunner {
                id: b.id,
                left: p.ammo,
                racks: up.bombs,
                aim: stick.aim.map(super::sights::way_of),
                cone: arm.cone(&up),
                terrain: &terrain,
                sites: &sites,
                list: &list,
                at: b.pos,
                vel: p.air.vel,
                turn: p.turn(),
                mid: Vec3::Y,
                barrel: p.barrel,
                lead,
                foe: false,
                force: 1.0,
                level: up.of(p.kind),
                dt,
                weight: p.weight(),
                shots: Vec::new(),
                hits: Vec::new(),
                fx: Vec::new(),
                scars: Vec::new(),
                struck: false,
                swing: None,
            };
            if fires {
                let spent = arm.fire(&mut g);
                p.cool = spent.cool + p.cool.min(0.0);
                p.ammo -= spent.shots.min(p.ammo);
                p.bombs -= spent.bombs.min(p.bombs);
                p.bomb_cool = p.bomb_cool.max(if spent.bombs > 0 { spent.cool } else { 0.0 });
                p.fuel = (p.fuel - spent.fuel).max(0.0);
                p.air.vel += spent.kick;
                // Twin guns count twice, a bolt of lightning once.
                if spent.bombs > 0 {
                    tally.side(lead).bombs += 1;
                } else {
                    tally.side(lead).shots += g.shots.len().max(1) as u32;
                }
            }
            if let Some(s) = g.swing.take() {
                p.swing = s;
            }
            if p.swing.on() {
                p.swing.sweep(&mut g);
            }
            for (s, at) in g.shots {
                commands.spawn((s, Body::at(at)));
            }
            hits.write_batch(g.hits);
            fx.write_batch(g.fx);
            scars.write_batch(g.scars);
            tally.side(lead).hits += g.struck as u32;
        }
        if stick.bombs && p.bomb_ready() {
            p.bombs -= 1;
            p.bomb_cool = t::BOMB_GAP[up.bombs];
            tally.side(lead).bombs += 1;
            commands.spawn((Shot { sort: Sort::Bomb { blast: t::BOMB_BLAST[up.bombs], pull: Vec2::ZERO, big: 0 }, vel: bomb_start(p.air.vel), damage: t::BOMB_DAMAGE[up.bombs], life: 6.0, drop: t::GRAVITY, lead, foe: false }, Body::at(b.pos - Vec3::Z * t::RACK)));
        }
    }
}

/// Radius of a puff of flame this long after it left the nozzle.
pub fn flame_size(age: f32) -> f32 {
    let f = (age / t::FLAME_LIFE).min(1.0);
    t::FLAME_SIZE.0 + (t::FLAME_SIZE.1 - t::FLAME_SIZE.0) * f
}

/// Turn a bullet away from what it hit,
/// if it has a bounce left.
/// `out` points away from the surface,
/// which moves at `own`.
/// What it hits straight on takes more of its speed than a glancing blow.
pub fn glance(s: &mut Shot, out: Vec3, own: Vec3, id: u32) -> bool {
    let Sort::Bolt { left, done, keep, last } = &mut s.sort else { return false };
    if *left == 0 {
        return false;
    }
    *left -= 1;
    *done += 1;
    *last = id;
    let v = s.vel - own;
    let into = v.dot(out).min(0.0);
    s.vel = (v - out * into) * 0.96 - out * into * *keep + own;
    s.damage *= *keep;
    s.life += t::BOLT_MORE;
    true
}

/// A heavy shell goes through what it hit,
/// if it has the force.
/// It loses some of it each time.
fn pierce(s: &mut Shot, id: u32) -> bool {
    let Sort::Slug { keep, met, .. } = &mut s.sort else { return false };
    *met = [id, met[0]];
    s.damage *= *keep;
    s.damage > t::SLUG_DAMAGE[0] * 0.08 || s.foe && s.damage > 2.0
}

/// How a bomb leaves a plane that moves like this.
pub fn bomb_start(own: Vec3) -> Vec3 {
    own - Vec3::Z * t::BOMB_PUSH
}

/// Where a bomb that is here now will land.
pub fn bomb_spot(terrain: &Terrain, from: Vec3, mut vel: Vec3, pull: Vec2) -> Vec3 {
    let mut p = from;
    let dt = 1.0 / 60.0;
    for _ in 0..300 {
        vel += pull.extend(-t::GRAVITY) * dt;
        let n = p + vel * dt;
        if n.z <= terrain.surface(n.truncate()) {
            return n.truncate().extend(terrain.surface(n.truncate()));
        }
        p = n;
    }
    p
}

#[allow(clippy::too_many_arguments)]
fn move_shots(
    mut commands: Commands,
    time: Res<Time>,
    terrain: Res<Terrain>,
    sites: Res<Sites>,
    mut shots: Query<(Entity, &mut Shot, &mut Body), (Without<Foe>, Without<Plane>)>,
    foes: Query<(Entity, &Foe, &Body), Without<Shot>>,
    planes: Query<(Entity, &Plane, &Body), Without<Shot>>,
    mut tally: ResMut<Tally>,
    mut hits: MessageWriter<Hit>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
    mut lights: MessageWriter<Light>,
) {
    let dt = time.delta_secs();
    let foe_list = in_order(foes.iter().map(|(e, _, b)| (e, b)));
    let plane_list = in_order(planes.iter().filter(|(_, p, _)| p.flying()).map(|(e, _, b)| (e, b)));
    'shots: for e in in_order(shots.iter().map(|(e, _, b)| (e, b))) {
        let Ok((_, mut s, mut b)) = shots.get_mut(e) else { continue };
        b.prev = b.pos;
        s.life -= dt;
        s.vel.z -= s.drop * dt;
        if let Sort::Flame { age, .. } = &mut s.sort {
            *age += dt;
            s.vel *= 1.0 - t::FLAME_DRAG * dt;
        }
        if let Sort::Bomb { pull, .. } = s.sort {
            s.vel += pull.extend(0.0) * dt;
        }
        if s.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let (enemy, own_vel) = (s.foe, s.vel);
        if let Sort::Missile { mark, by, cone, fins, top, .. } = &mut s.sort {
            // Its target, as long as whoever fired it keeps that in front.
            let from = if enemy { foe_list.iter().find_map(|&who| foes.get(who).ok().filter(|f| f.2.id == *by).map(|f| (f.2.pos, f.1.nose()))) } else { plane_list.iter().find_map(|&who| planes.get(who).ok().filter(|p| p.2.id == *by).map(|p| (p.2.pos, Vec3::Y))) };
            let goal = if *mark == 0 {
                None
            } else if *mark >= SITES {
                let i = (*mark - SITES) as usize;
                sites.standing(i).then(|| (Missiles::wall(&terrain.sites[i]), Vec3::ZERO))
            } else if enemy {
                plane_list.iter().find_map(|&who| planes.get(who).ok().filter(|p| p.2.id == *mark).map(|p| (p.2.pos, p.1.air.vel)))
            } else {
                foe_list.iter().find_map(|&who| foes.get(who).ok().filter(|f| f.2.id == *mark).map(|f| (f.2.pos, f.1.vel)))
            };
            let held = goal.zip(from).filter(|((to, _), (at, nose))| between(*to - *at, *nose) <= *cone + 1.0);
            let mut way = own_vel.normalize_or(Vec3::Y);
            match held {
                Some(((to, own), _)) => way = turn_to(way, chase(b.pos, own_vel, to, own), (*fins * dt).to_radians()).0,
                // Lost for good: from here on it flies straight.
                None => *mark = 0,
            }
            let speed = own_vel.length();
            s.vel = way * (speed + ((*top - speed) * 2.6).clamp(-60.0, t::MISSILE_PUSH) * dt);
        }
        let to = b.pos + s.vel * dt;
        let own = !s.foe;
        let lead = s.lead;
        if let Sort::Shell { fuse, blast } = &mut s.sort {
            // Bursts when its time is up or a plane is close enough.
            *fuse -= dt;
            let reach = *blast;
            let near = plane_list.iter().any(|&who| planes.get(who).unwrap().2.pos.distance(to) < reach * 0.5);
            let land = to.z <= terrain.surface(to.truncate());
            if *fuse <= 0.0 || near || land {
                let mut hit = false;
                for &who in &plane_list {
                    let d = planes.get(who).unwrap().2.pos.distance(to);
                    if d < reach {
                        hit = true;
                        hits.write(Hit::Plane { who, amount: s.damage * (1.0 - 0.6 * d / reach), cause: Cause::Shots });
                    }
                }
                if hit {
                    tally.foe_hits += 1;
                } else if land {
                    tally.foe_blocked += 1;
                }
                if land {
                    scars.write(Scar::Crater { at: to, r: 3.0, burn: 7.0 });
                }
                fx.write(Fx::Burst { at: to, size: reach });
                commands.entity(e).despawn();
                continue;
            }
            b.pos = to;
            continue;
        }
        if let Sort::Flame { age, burn, stay, hot, .. } = s.sort {
            let old = (age / t::FLAME_LIFE).min(1.0);
            let r = flame_size(age);
            let amount = s.damage * (1.0 - (1.0 - t::FLAME_COLD) * old);
            let light = |what: Lit| Light { what, more: t::FLAME_STICK, stay, rate: burn, lead };
            let n = ((to - b.pos).length() / 2.0).ceil().max(1.0) as i32;
            let mut ends: Option<(Vec3, Vec3)> = None;
            for k in 1..=n {
                let p = b.prev.lerp(to, k as f32 / n as f32);
                if own {
                    let hit = foe_list.iter().map(|&who| (who, foes.get(who).unwrap())).find(|(_, (_, f, fb))| fb.pos.distance(p) < f.stats().size * f.stats().hit + r * 0.6);
                    if let Some((who, (_, f, _))) = hit {
                        tally.side(lead).hits += 1;
                        hits.write(Hit::Scorch { what: Lit::Foe(who), amount, lead });
                        lights.write(light(Lit::Foe(who)));
                        ends = Some((p, f.vel + s.vel * 0.1));
                        break;
                    }
                } else if let Some(&who) = plane_list.iter().find(|&&who| planes.get(who).is_ok_and(|(_, pl, pb)| hull_near(pl, pb.pos, p) || pb.pos.distance(p) < t::PLANE_SIZE * 0.45 + r * 0.6)) {
                    tally.foe_hits += 1;
                    hits.write(Hit::Scorch { what: Lit::Plane(who), amount, lead: false });
                    lights.write(light(Lit::Plane(who)));
                    ends = Some((p, planes.get(who).unwrap().1.air.vel));
                    break;
                }
                let ground = terrain.surface(p.truncate());
                if p.z - r * 0.6 > ground {
                    continue;
                }
                if let Some(site) = terrain.site_at(p.truncate()).filter(|&i| sites.standing(i) && terrain.sites[i].kind != Built::Pad) {
                    if own {
                        tally.side(lead).hits += 1;
                        hits.write(Hit::Scorch { what: Lit::Site(site), amount, lead });
                        lights.write(light(Lit::Site(site)));
                    }
                    ends = Some((p, Vec3::new(s.vel.x * 0.1, 0.0, 9.0)));
                    break;
                }
                // It washes over the ground, and stays where it comes down. Water puts it out.
                let down = p.z <= ground;
                if ground > WATER {
                    let more = t::FLAME_LIGHTS * if down { 1.5 } else { (to - b.prev).length() / n as f32 / super::blaze::CELL };
                    lights.write(Light { more, ..light(Lit::Ground(p.truncate())) });
                }
                if down {
                    ends = Some((p.with_z(ground), if ground > WATER { s.vel.with_z(0.0) * 0.12 } else { Vec3::Z * 12.0 }));
                    break;
                }
            }
            if let Some((at, vel)) = ends {
                fx.write(Fx::Lick { at, vel, size: r, hot });
                commands.entity(e).despawn();
            } else {
                b.pos = to;
            }
            continue;
        }
        // Small steps, so fast shots cannot pass through anything.
        let n = ((to - b.pos).length() / 1.6).ceil().max(1.0) as i32;
        for k in 1..=n {
            let p = b.prev.lerp(to, k as f32 / n as f32);
            let blast = match s.sort {
                Sort::Bomb { blast, .. } | Sort::Missile { blast, .. } => Some(blast),
                Sort::Ball { blast, .. } if blast > 0.0 && own => Some(blast),
                _ => None,
            };
            if own {
                for &who in &foe_list {
                    let (_, f, fb) = foes.get(who).unwrap();
                    let st = f.stats();
                    let reach = st.size * st.hit + 1.2;
                    if fb.pos.distance_squared(p) < reach * reach && !matches!(s.sort, Sort::Bolt { last, .. } if last == fb.id) && !matches!(s.sort, Sort::Slug { met, .. } if met.contains(&fb.id)) {
                        if !matches!(s.sort, Sort::Bomb { .. }) {
                            tally.side(lead).hits += 1;
                        }
                        match blast {
                            Some(radius) => {
                                hits.write(Hit::Blast { at: p, radius, amount: s.damage, lead });
                                if matches!(s.sort, Sort::Ball { .. }) {
                                    fx.write(Fx::Pop { at: p, size: radius });
                                } else {
                                    fx.write(Fx::Boom { at: p, size: radius * 0.55, vel: f.vel * 0.5 });
                                    scars.write(Scar::Burn { at: p, r: radius * t::BLAST_BURN, heat: 0.9 });
                                }
                            }
                            None => {
                                hits.write(Hit::Foe { who, amount: s.damage, at: p, lead });
                                fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.7, 0.3) });
                            }
                        }
                        if pierce(&mut s, fb.id) {
                            fx.write(Fx::Pierce { at: p, way: s.vel, foe: false });
                            continue;
                        }
                        // Bullets glance off armour, and fly on from there.
                        let out = (p - fb.pos).normalize_or(-Vec3::Y);
                        if glance(&mut s, out, f.vel, fb.id) {
                            b.pos = p;
                            fx.write(Fx::Glance { at: p, way: s.vel });
                            continue 'shots;
                        }
                        commands.entity(e).despawn();
                        continue 'shots;
                    }
                }
            } else {
                for &who in &plane_list {
                    let (_, pl, pb) = planes.get(who).unwrap();
                    if hull_near(pl, pb.pos, p) && !matches!(s.sort, Sort::Slug { met, .. } if met.contains(&pb.id)) {
                        tally.foe_hits += 1;
                        hits.write(Hit::Plane { who, amount: s.damage, cause: Cause::Shots });
                        fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.35, 0.6) });
                        if let Some(size) = blast {
                            fx.write(Fx::Burst { at: p, size });
                        }
                        if pierce(&mut s, pb.id) {
                            fx.write(Fx::Pierce { at: p, way: s.vel, foe: true });
                            continue;
                        }
                        commands.entity(e).despawn();
                        continue 'shots;
                    }
                }
            }
            let ground = terrain.surface(p.truncate());
            if p.z <= ground {
                let wet = ground <= WATER;
                if let Sort::Slug { met, .. } = s.sort
                    && let Some(i) = terrain.site_at(p.truncate()).filter(|&i| sites.standing(i) && terrain.sites[i].kind != Built::Pad && p.z > terrain.sites[i].base + 1.0)
                {
                    // Into the wall, and out on the other side.
                    let id = SITES + i as u32;
                    if met.contains(&id) {
                        continue;
                    }
                    if own {
                        tally.side(lead).hits += 1;
                        hits.write(Hit::Site { site: i, amount: s.damage, at: p, way: s.vel.normalize_or(Vec3::Y), lead });
                    }
                    fx.write(Fx::Pierce { at: p, way: s.vel, foe: !own });
                    if pierce(&mut s, id) {
                        continue;
                    }
                    commands.entity(e).despawn();
                    continue 'shots;
                }
                match blast {
                    Some(radius) if !own => {
                        tally.foe_blocked += 1;
                        fx.write(Fx::Burst { at: p, size: radius });
                        if !wet {
                            scars.write(Scar::Burn { at: p, r: radius * t::BLAST_BURN, heat: 0.8 });
                        }
                    }
                    Some(radius) => {
                        let built = terrain.site_at(p.truncate()).is_some_and(|i| sites.standing(i) && terrain.sites[i].kind != Built::Pad);
                        if built && !matches!(s.sort, Sort::Bomb { .. }) {
                            tally.side(lead).hits += 1;
                        }
                        hits.write(Hit::Blast { at: p, radius, amount: s.damage, lead });
                        if matches!(s.sort, Sort::Ball { .. }) {
                            fx.write(Fx::Pop { at: p, size: radius });
                            scars.write(Scar::Burn { at: p, r: radius * 0.6, heat: 0.6 });
                        } else {
                            fx.write(Fx::Boom { at: p, size: radius * 0.62, vel: s.vel.with_z(0.0) * 0.15 });
                            scars.write(Scar::Crater { at: p, r: radius * t::BOMB_CRATER, burn: radius * t::BLAST_BURN });
                        }
                        if wet {
                            fx.write(Fx::Splash { at: p, size: radius * 0.5 });
                        }
                    }
                    None if own => {
                        if let Some(site) = terrain.site_at(p.truncate()).filter(|&i| sites.standing(i) && terrain.sites[i].kind != Built::Pad) {
                            tally.side(lead).hits += 1;
                            hits.write(Hit::Site { site, amount: s.damage, at: p, way: s.vel.normalize_or(Vec3::Y), lead });
                            fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.75, 0.4) });
                        } else if wet {
                            fx.write(Fx::Splash { at: p, size: 1.2 });
                        } else {
                            fx.write(Fx::Dust { at: p });
                            scars.write(if matches!(s.sort, Sort::Slug { .. }) { Scar::Crater { at: p, r: 3.4, burn: 7.0 } } else { Scar::Burn { at: p, r: t::BOLT_BURN.0, heat: t::BOLT_BURN.1 } });
                        }
                        let out = terrain.slope(p.truncate());
                        if (!wet || s.vel.z.abs() < s.vel.length() * t::SKIP) && glance(&mut s, out, Vec3::ZERO, 0) {
                            b.pos = b.prev.lerp(to, (k - 1) as f32 / n as f32);
                            b.pos.z = b.pos.z.max(terrain.surface(b.pos.truncate()) + 0.2);
                            fx.write(Fx::Glance { at: p, way: s.vel });
                            continue 'shots;
                        }
                    }
                    None => {
                        tally.foe_blocked += 1;
                        fx.write(Fx::Spark { at: p, col: Vec3::new(1.0, 0.3, 0.6) });
                        if !wet {
                            scars.write(Scar::Burn { at: p, r: t::FOE_BURN.0, heat: t::FOE_BURN.1 });
                        }
                    }
                }
                commands.entity(e).despawn();
                continue 'shots;
            }
        }
        b.pos = to;
    }
}

/// Is a point close enough to a plane to hit it?
/// The plane is wide and flat.
pub fn hull_near(p: &Plane, at: Vec3, q: Vec3) -> bool {
    let l = p.turn().inverse() * (q - at);
    (l / (Vec3::from(t::SHOT_HIT) * t::PLANE_SIZE)).length_squared() < 1.0
}

/// Hand out damage to the enemy's machines.
pub fn hurt_foes(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    mut foes: Query<(Entity, &mut Foe, &Body)>,
    mut goals: ResMut<Goals>,
    mut wallet: ResMut<Wallet>,
    mut tally: ResMut<Tally>,
    mut fx: MessageWriter<Fx>,
    mut scars: MessageWriter<Scar>,
) {
    #[derive(PartialEq)]
    enum How {
        Shot,
        Blast,
        Fire,
    }
    let mut deal: Vec<(Entity, f32, bool, How)> = Vec::new();
    for h in hits.read() {
        match *h {
            Hit::Foe { who, amount, lead, .. } => deal.push((who, amount, lead, How::Shot)),
            Hit::Scorch { what: Lit::Foe(who), amount, lead } => deal.push((who, amount, lead, How::Fire)),
            Hit::Blast { at, radius, amount, lead } => {
                for e in in_order(foes.iter().map(|(e, _, b)| (e, b))) {
                    let (_, f, b) = foes.get(e).unwrap();
                    let d = (b.pos.distance(at) - f.stats().size * 0.6).max(0.0);
                    if d < radius {
                        deal.push((e, amount * (1.0 - 0.55 * d / radius), lead, How::Blast));
                    }
                }
            }
            _ => {}
        }
    }
    for (who, amount, lead, how) in deal {
        let Ok((_, mut f, b)) = foes.get_mut(who) else { continue };
        if f.hull <= 0.0 {
            continue;
        }
        f.hull -= amount;
        if how != How::Fire {
            f.flash = 1.0;
        }
        if how == How::Blast {
            tally.side(lead).bomb_hits += 1;
        }
        if f.hull > 0.0 {
            continue;
        }
        let st = f.stats();
        commands.entity(who).despawn();
        if f.kind == super::foes::FoeKind::Seeker {
            fx.write(Fx::Boom { at: b.pos, size: 2.6, vel: f.vel * 0.4 });
            continue;
        }
        if f.kind.flies() {
            tally.flyers += 1;
            tally.flyer_seconds += f.age;
        }
        tally.side(lead).machines += 1;
        goals.foes += 1;
        let gold = f.gold();
        if gold > 0 {
            wallet.gold += gold;
            wallet.earned += gold;
            fx.write(Fx::Coins { at: b.pos, gold });
        }
        fx.write(Fx::Boom { at: b.pos, size: st.size * 0.95, vel: f.vel });
        if f.kind.flies() {
            // It keeps going, and falls.
            commands.spawn((Wreck { number: f.number, ..Wreck::new(What::Foe(f.kind), f.vel, Quat::from_rotation_z(f.yaw) * Quat::from_rotation_x(f.lean.x) * Quat::from_rotation_y(f.lean.y), st.size) }, Body::at(b.pos)));
        } else {
            // A wreck near the ground burns it.
            scars.write(Scar::Burn { at: b.pos, r: st.size * 1.25, heat: 1.0 });
        }
    }
}
