//! The enemy's factories.
//! From the first second on,
//! each builds what it is made for,
//! wherever you
//! are,
//! until it is wrecked.
//! The longer the game takes,
//! the more machines there are,
//! and the later
//! ones are of stronger kinds.
use super::foes::{Foe, FoeKind};
use super::planes::Kind;
use super::sites::Sites;
use super::*;
use crate::tuning as t;
use crate::world::buildings::{Kind as Built, Site};
use crate::world::level::river_x;

/// One factory.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub site: usize,
    /// Seconds until the next one is done.
    pub cool: f32,
    pub made: u32,
}
#[derive(Resource, Clone, Default, Debug)]
pub struct Works {
    pub list: Vec<Work>,
    /// Towers on their way up:
    /// the building,
    /// and whether a prism goes on top.
    pub rising: Vec<(usize, bool)>,
    /// Machines built so far by all of them.
    /// Each one gets the next number.
    pub count: u32,
}

pub fn plug(app: &mut App) {
    app.init_resource::<Works>().add_systems(FixedUpdate, build.in_set(Step::Think).before(super::nav::look));
}

/// Every factory of a new game,
/// with its first machine under way.
pub fn open(sites: &[Site]) -> Works {
    let list = sites.iter().enumerate().filter(|(_, s)| s.kind.factory()).map(|(site, s)| Work { site, cool: every(s.kind, 0) * t::FIRST_BUILT, made: 0 }).collect();
    Works { list, rising: Vec::new(), count: 0 }
}

/// Seconds a factory takes for a load,
/// after so many.
pub fn every(k: Built, made: u32) -> f32 {
    let quick = (0..made.min(20)).fold(1.0, |q, _| q * t::FASTER).max(t::FASTEST);
    quick * match k {
        Built::TankWorks => t::BUILD_TANK,
        Built::Hangar => t::BUILD_FLYER,
        Built::Shipyard => t::BUILD_BOAT,
        Built::MineWorks => t::BUILD_MINE,
        Built::Yard => t::BUILD_TOWER,
        _ => f32::INFINITY,
    }
}

/// What a hall builds next,
/// by how long the game has lasted and what it built before.
pub fn next(k: Built, seconds: f32, made: u32) -> &'static [FoeKind] {
    use FoeKind::*;
    let late = seconds >= t::STRONG_FROM;
    match k {
        Built::TankWorks if late && made % 2 == 1 => &[Golem],
        Built::TankWorks => &[Tank],
        Built::Shipyard => &[Boat],
        Built::MineWorks => &[Mine],
        Built::Hangar if seconds >= t::RIVALS_FROM && made % 2 == 1 => match made / 2 % 6 {
            0 => &[Rival(Kind::Tempest)],
            1 => &[Rival(Kind::Scythe)],
            2 => &[Rival(Kind::Longbow)],
            3 => &[Rival(Kind::Cinder)],
            4 => &[Rival(Kind::Falcon)],
            _ => &[Rival(Kind::Broadside)],
        },
        Built::Hangar => match (seconds >= t::STRONGEST_FROM, late, made % 3) {
            (true, _, 0) => &[Manta],
            (true, _, _) => &[Scarab, Wraith],
            (false, true, 1) => &[Scarab],
            (false, true, _) => &[Wraith, Wraith],
            _ => &[Wraith],
        },
        _ => &[],
    }
}

fn build(
    mut commands: Commands,
    time: Res<Time>,
    goals: Res<Goals>,
    mut works: ResMut<Works>,
    mut sites: ResMut<Sites>,
    mut terrain: ResMut<Terrain>,
    foes: Query<&Foe>,
    mut fx: MessageWriter<Fx>,
) {
    let dt = time.delta_secs();
    if (goals.seconds - dt..goals.seconds).contains(&5.0) {
        fx.write(Fx::Say("Their factories never stop building. Wreck them early.".into()));
    }
    // A tower that is done gets its crystal.
    let mut n = 0;
    while n < works.rising.len() {
        let (site, prism) = works.rising[n];
        if sites.list[site].built >= 1.0 {
            works.rising.remove(n);
            let kind = if prism { FoeKind::Prism { site } } else { FoeKind::Crystal { site } };
            works.count += 1;
            commands.spawn((Foe { number: works.count, ..Foe::new(kind) }, Body::at(super::foes::perch(&terrain.sites[site], kind))));
        } else {
            n += 1;
        }
    }
    for i in 0..works.list.len() {
        let w = works.list[i];
        if !sites.standing(w.site) {
            continue;
        }
        let cool = w.cool - dt;
        works.list[i].cool = cool.max(0.0);
        if cool > 0.0 {
            continue;
        }
        let s = terrain.sites[w.site];
        if s.kind == Built::Yard {
            // The next free place around it, the nearest first.
            let free = (0..terrain.sites.len()).filter(|&k| terrain.sites[k].kind == Built::Turret && sites.list[k].built == 0.0 && terrain.sites[k].pos.distance(s.pos) < 60.0).min_by(|&a, &b| terrain.sites[a].pos.distance(s.pos).total_cmp(&terrain.sites[b].pos.distance(s.pos)));
            let Some(k) = free else { continue };
            sites.list[k].built = 0.001;
            terrain.start_rise(k);
            works.rising.push((k, goals.seconds >= t::STRONG_FROM));
            fx.write(Fx::Dust { at: terrain.sites[k].pos.extend(terrain.sites[k].base) });
        } else {
            if foes.iter().filter(|f| f.maker == Some(w.site)).count() >= t::MOST_BUILT {
                // The yard is full: it waits until one of its machines is gone.
                continue;
            }
            for (k, &kind) in next(s.kind, goals.seconds, w.made).iter().enumerate() {
                let mut f = Foe::new(kind);
                f.maker = Some(w.site);
                works.count += 1;
                f.number = works.count;
                let side = if (w.made as usize + k) % 2 == 0 { 1.0 } else { -1.0 };
                f.side = side;
                f.yaw = std::f32::consts::PI;
                // Out of the front of the building, towards you.
                let front = |x: f32, y: f32| {
                    let (sn, cs) = (crate::maths::Same::sine(s.rot), crate::maths::Same::cosine(s.rot));
                    s.pos + Vec2::new(x * cs - y * sn, x * sn + y * cs)
                };
                let at = match kind {
                    FoeKind::Boat => {
                        // Into the nearest open water.
                        let wet = |y: f32| [-3.0, 0.0, 3.0].iter().all(|x| [-6.0, 0.0, 6.0].iter().all(|d| terrain.surface(Vec2::new(river_x(y + d) + x, y + d)) <= super::nav::SHORE));
                        let y = (0..60).map(|k| s.pos.y + if k % 2 == 0 { -1.0 } else { 1.0 } * k as f32).find(|&y| wet(y)).unwrap_or(s.pos.y);
                        Vec2::new(river_x(y), y).extend(crate::world::terrain::WATER + 1.25)
                    }
                    FoeKind::Mine => s.pos.extend(s.base + s.tall + 5.0),
                    FoeKind::Tank | FoeKind::Golem => {
                        let p = front(0.0, -s.r - 7.0);
                        p.extend(terrain.surface(p) + super::foes::foot(kind))
                    }
                    _ => {
                        f.vel = Vec3::new(side * 3.0, -14.0, 9.0);
                        front(side * 5.0, -s.r * 0.9).extend(s.base + s.tall * 0.5 + 4.0)
                    }
                };
                f.goal = at.truncate();
                commands.spawn((f, Body::at(at)));
            }
            fx.write(Fx::Built { site: w.site });
        }
        works.list[i].cool = every(s.kind, w.made);
        works.list[i].made += 1;
    }
}
