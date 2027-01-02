//! The enemy's factories.
//! From the first second on,
//! each builds what it is made for,
//! wherever you are,
//! until it is wrecked.
//! The longer the game takes,
//! the more machines there are,
//! and the later ones are of stronger kinds.
/// Import the enemy's machines and flyers.
/// What:
///     `Foe` is one enemy machine or flyer standing in the world,
///     and `FoeKind` says which kind it is.
/// Why:
///     A factory makes a `Foe` of each kind it is building and counts the ones it already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Foe, FoeKind } from './foes';
/// ```
use super::foes::{Foe, FoeKind};
/// Import the kinds of your own planes.
/// What:
///     `Kind` names the eight kinds of plane,
///     of which the enemy's late copies are made.
/// Why:
///     A hangar late in the game builds rival copies of your planes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind } from './planes';
/// ```
use super::planes::Kind;
/// Import the state of the valley's buildings.
/// What:
///     `Sites` holds one `Live` value per building,
///     which says whether it still stands and how far it is built.
/// Why:
///     A factory stops when its building falls,
///     and a tower that a yard raises is made in `Sites`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sites } from './sites';
/// ```
use super::sites::Sites;
/// Import everything the game's rules share.
/// What:
///     This brings the shared types of the game module into scope,
///     such as `App`,
///     `FixedUpdate`,
///     `Step`,
///     `Resource`,
///     `Commands`,
///     `Time`,
///     `Res`,
///     `ResMut`,
///     `Query`,
///     `MessageWriter`,
///     `Fx`,
///     `Body`,
///     `Goals` and `Terrain`.
/// Why:
///     A factory decides in the thinking `Step`,
/// makes a machine with a `Body`,
/// and says what it does as an `Fx`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from './mod';
/// ```
use super::*;
/// Import every number of the game under its short name.
/// What:
///     `t` is the tuning module,
///     which holds the times a factory takes and the moments when stronger kinds come in one place.
/// Why:
///     How fast a factory builds and what it builds are both those numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// Import the kinds of building in the valley.
/// What:
///     `Kind` is the list of buildings the enemy can have,
///     imported under the short name `Built` so it does not clash with the kinds of planes,
///     and `Site` is one building as the level placed it.
/// Why:
///     Each factory knows from its kind what it builds,
///     and a new game reads the level's sites to find them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind as Built, Site } from '../world/buildings';
/// ```
use crate::world::buildings::{Kind as Built, Site};
/// Import where the river runs at a given distance along the valley.
/// What:
///     `river_x(y)` returns the left-to-right position of the river's middle at the distance `y`.
/// Why:
///     A shipyard puts a new gunboat into the nearest open water,
///     which is found by asking where the river is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { riverX } from '../world/level';
/// ```
use crate::world::level::river_x;

/// One factory.
/// What:
///     `struct Work` is the state of one factory:
///     which building it is,
///     how long until its next machine,
///     and how many it has made so far.
/// Why:
///     The game keeps one value of these per factory and steps them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Work = { site: number; cool: number; made: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Work {
    /// Number of the factory's building in the level's list of sites.
    pub site: usize,
    /// Seconds until the next one is done.
    pub cool: f32,
    /// How many machines this factory has made so far,
    /// which decides what kind comes next and how fast it builds.
    pub made: u32,
}
/// Every factory of the valley,
/// and the towers the yards are raising.
/// What:
///     `struct Works` is a Bevy resource that holds the list of factories,
///     the towers still rising,
///     and the running number each new machine gets.
/// Why:
///     The factories keep building for the whole game,
///     and the build system needs their whole state in one resource.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Works = { list: Work[]; rising: [number, boolean][]; count: number };
/// ```
#[derive(Resource, Clone, Default, Debug)]
pub struct Works {
    /// One value per factory in the level,
    /// in the order of the sites.
    pub list: Vec<Work>,
    /// Towers on their way up:
    /// the building,
    /// and whether a prism goes on top.
    pub rising: Vec<(usize, bool)>,
    /// Machines built so far by all of them.
    /// Each one gets the next number.
    pub count: u32,
}

/// Adds the building of machines and towers to the game.
/// What:
///     `fn plug` creates the `Works` resource and adds the `build` system to the think step,
///     before the enemies look around.
/// Why:
///     The game's plugin calls every module's `plug` once,
///     and a machine built this step must be seen by the others in the same step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void {
///   app.initResource(Works);
///   app.addSystems(FixedUpdate, build, Step.Think);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<Works>().add_systems(FixedUpdate, build.in_set(Step::Think).before(super::nav::look));
}

/// Every factory of a new game,
/// with its first machine under way.
/// What:
///     `fn open` looks through the level's sites for the buildings that are factories,
///     and starts each with a short first wait.
/// Why:
///     A new game begins with every factory already building,
///     and the first machine comes sooner than the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function open(sites: Site[]): Works {
///   const list = sites.filter(s => s.kind.factory()).map((s, site) => ({ site, cool: every(s.kind, 0) * FIRST_BUILT, made: 0 }));
///   return { list, rising: [], count: 0 };
/// }
/// ```
pub fn open(sites: &[Site]) -> Works {
    let list = sites.iter().enumerate().filter(|(_, s)| return s.kind.factory()).map(|(site, s)| return Work { site, cool: every(s.kind, 0) * t::FIRST_BUILT, made: 0 }).collect();
    return Works { list, rising: Vec::new(), count: 0 }
}

/// Seconds a factory takes for a load,
/// after so many.
/// What:
///     `fn every` returns the time in seconds a factory of kind `k` takes to make its next machine after making `made` already.
///     `k` that is not a factory gives an endless time.
/// Why:
///     Factories speed up as the game goes on,
///     up to a floor,
///     which keeps the valley from growing too fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function every(k: Built, made: number): number {
///   let quick = 1;
///   for (let i = 0; i < Math.min(made, 20); i++) quick = Math.max(quick * FASTER, FASTEST);
///   switch (k) {
///     case TankWorks: return quick * BUILD_TANK;
///     ...
///     default: return Infinity;
///   }
/// }
/// ```
pub fn every(k: Built, made: u32) -> f32 {
    let quick = (0..made.min(20)).fold(1.0, |q, _| return q * t::FASTER).max(t::FASTEST);
    return quick * match k {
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
/// What:
///     `fn next` returns the list of enemy kinds a factory of kind `k` makes on this load,
///     given the seconds the game has lasted and how many it made before.
/// Why:
///     The enemy's strength grows with time:
///     first plain tanks and wraiths,
///     later golems,
///     mantas and rival copies of your planes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function next(k: Built, seconds: number, made: number): FoeKind[]
/// ```
pub fn next(k: Built, seconds: f32, made: u32) -> &'static [FoeKind] {
    /// Bring every kind of enemy into scope under its plain name,
    /// so the arms below can write `Tank` instead of `FoeKind::Tank`.
    /// What:
    ///     `use FoeKind::*;` is a glob import of the variants of one enum.
    /// Why:
    ///     The table of what each factory builds reads better without the enum name on every entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { Tank, Golem, Boat, ... } = FoeKind;
    /// ```
    use FoeKind::*;
    let late = seconds >= t::STRONG_FROM;
    match k {
        Built::TankWorks if late && made % 2 == 1 => return &[Golem],
        Built::TankWorks => return &[Tank],
        Built::Shipyard => return &[Boat],
        Built::MineWorks => return &[Mine],
        Built::Hangar if seconds >= t::RIVALS_FROM && made % 2 == 1 => match made / 2 % 6 {
            0 => return &[Rival(Kind::Tempest)],
            1 => return &[Rival(Kind::Scythe)],
            2 => return &[Rival(Kind::Longbow)],
            3 => return &[Rival(Kind::Cinder)],
            4 => return &[Rival(Kind::Falcon)],
            _ => return &[Rival(Kind::Broadside)],
        },
        Built::Hangar => match (seconds >= t::STRONGEST_FROM, late, made % 3) {
            (true, _, 0) => return &[Manta],
            (true, _, _) => return &[Scarab, Wraith],
            (false, true, 1) => return &[Scarab],
            (false, true, _) => return &[Wraith, Wraith],
            _ => return &[Wraith],
        },
        _ => return &[],
    }
}

/// Steps every factory of the valley,
/// and raises the towers that yards set going.
/// What:
///     `fn build` is a Bevy system that runs 60 times a second.
///     It starts the crystal of each tower that finished rising,
///     counts down each factory's wait,
///     and when a wait is done makes what that factory builds.
///     `goals.seconds` is how long the game has lasted.
/// Why:
///     The valley keeps making machines from the first second on until its factories are wrecked,
///     and this is the one place that does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(commands: Commands, time: Res<Time>, goals: Res<Goals>, works: ResMut<Works>, sites: ResMut<Sites>, terrain: ResMut<Terrain>, foes: Query<Foe>, fx: MessageWriter<Fx>): void
/// ```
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
            let free = (0..terrain.sites.len()).filter(|&k| return terrain.sites[k].kind == Built::Turret && sites.list[k].built == 0.0 && terrain.sites[k].pos.distance(s.pos) < 60.0).min_by(|&a, &b| return terrain.sites[a].pos.distance(s.pos).total_cmp(&terrain.sites[b].pos.distance(s.pos)));
            let Some(k) = free else { continue };
            sites.list[k].built = 0.001;
            terrain.start_rise(k);
            works.rising.push((k, goals.seconds >= t::STRONG_FROM));
            fx.write(Fx::Dust { at: terrain.sites[k].pos.extend(terrain.sites[k].base) });
        } else {
            if foes.iter().filter(|f| return f.maker == Some(w.site)).count() >= t::MOST_BUILT {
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
                    return s.pos + Vec2::new(x * cs - y * sn, x * sn + y * cs)
                };
                let at = match kind {
                    FoeKind::Boat => {
                        // Into the nearest open water.
                        let wet = |y: f32| return [-3.0, 0.0, 3.0].iter().all(|x| return [-6.0, 0.0, 6.0].iter().all(|d| return terrain.surface(Vec2::new(river_x(y + d) + x, y + d)) <= super::nav::SHORE));
                        let y = (0..60).map(|step| return s.pos.y + if step % 2 == 0 { -1.0 } else { 1.0 } * step as f32).find(|&y| return wet(y)).unwrap_or(s.pos.y);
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
