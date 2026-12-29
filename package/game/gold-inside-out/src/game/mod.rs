//! The rules of the game.
//! Nothing here draws;
//! it runs the same with or without a window.
pub mod ahead;
pub mod arms;
pub mod blaze;
pub mod bot;
pub mod flight;
pub mod foes;
pub mod nav;
pub mod pilot;
pub mod plan;
pub mod planes;
pub mod scars;
pub mod shop;
pub mod sights;
pub mod sites;
pub mod tape;
pub mod think;
pub mod weapons;
pub mod wing;
pub mod works;
pub mod wrecks;

use crate::world::{level::Level, terrain::Terrain};
use bevy::ecs::{lifecycle::HookContext, schedule::SingleThreadedExecutor, world::DeferredWorld};
use bevy::prelude::*;

/// What the player is doing.
#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Mode {
    #[default]
    Title,
    Fly,
    /// Standing on a pad with the shop open.
    Shop,
    Paused,
    Won,
    /// Every plane is gone,
    /// spares and all.
    Lost,
}

/// Order of work inside one step of the game.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Step {
    Think,
    Move,
    Shoot,
    Hit,
    Settle,
    Last,
}

/// What the player asks for.
/// Keys,
/// a gamepad,
/// the autopilot and the tests all write here.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq)]
pub struct Pilot {
    /// -1 left, 1 right.
    pub steer: f32,
    /// -1 dive, 1 climb.
    pub climb: f32,
    /// -1 slower, 1 faster.
    pub throttle: f32,
    pub guns: bool,
    pub bombs: bool,
    /// Where the guns should point,
    /// in degrees to the right and up.
    /// `None` is straight ahead.
    pub aim: Option<Vec2>,
    /// Set once per press;
    /// the game clears it.
    pub swap: bool,
    /// The building the computer is after while it flies your plane:
    /// its other plane helps there.
    pub prime: Option<u16>,
}

/// How far along the valley the view is.
/// It follows the plane you fly.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Scroll {
    pub y: f32,
    pub prev: f32,
    /// Speed of the plane you fly.
    pub speed: f32,
}

/// Where a thing is now and one step ago,
/// so drawing can glide between the two.
#[derive(Component, Clone, Copy, Debug, Default)]
#[component(on_insert = number)]
pub struct Body {
    pub pos: Vec3,
    pub prev: Vec3,
    /// A number for life,
    /// given in order of arrival.
    /// The rules do their work in this order,
    /// so nothing depends on how things happen to lie in the computer's memory.
    pub id: u32,
}
impl Body {
    pub fn at(pos: Vec3) -> Self {
        Body { pos, prev: pos, id: 0 }
    }
    /// Put it somewhere else at once.
    pub fn jump(&mut self, pos: Vec3) {
        (self.pos, self.prev) = (pos, pos);
    }
}
/// The last number given out.
#[derive(Resource, Default, Debug)]
pub struct Serial(pub u32);
fn number(mut world: DeferredWorld, c: HookContext) {
    let next = {
        let mut s = world.resource_mut::<Serial>();
        s.0 += 1;
        s.0
    };
    if let Some(mut b) = world.get_mut::<Body>(c.entity)
        && b.id == 0
    {
        b.id = next;
    }
}
/// Everything a query finds,
/// in order of arrival.
pub fn in_order<'a>(list: impl Iterator<Item = (Entity, &'a Body)>) -> Vec<Entity> {
    let mut v: Vec<(u32, Entity)> = list.map(|(e, b)| (b.id, e)).collect();
    v.sort_unstable_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// Steps of play since the run began.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Clock(pub u32);
/// Set when a step ends the flight,
/// for a landing or a loss.
/// No further step runs until the next
/// screen is up,
/// however many steps the computer wanted to do for this picture.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Halt(pub bool);

/// Planes you own that wait on the ground,
/// first bought first.
#[derive(Resource, Clone, Default, Debug)]
pub struct Hangar(pub Vec<planes::Plane>);
/// What brought the last plane down.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cause {
    #[default]
    Shots,
    Fire,
    Land,
    Tower,
    Water,
    Ram,
    Fuel,
    Skid,
    /// On the ground with an empty tank and no gold for fuel.
    Broke,
    /// In need of a pad,
    /// and all of them are used up.
    NoPad,
}

#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Wallet {
    pub gold: u32,
    /// Everything earned this run.
    pub earned: u32,
}

/// Where the one plane of a kind is.
/// Every kind can be bought once in a game,
/// and never comes back.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Stock {
    #[default]
    ForSale,
    Yours,
    Lost,
}

/// What gold bought for the whole game:
/// upgrades,
/// counted from 0,
/// and planes.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Upgrades {
    /// By `Kind::number`.
    pub planes: [Stock; planes::MOST_KINDS],
    /// Every kind of plane has three of its own for its weapon,
    /// by `Kind::number`.
    pub arms: [[usize; 3]; planes::MOST_KINDS],
    pub bombs: usize,
    pub hull: usize,
    pub wings: usize,
    /// Fuel,
    /// shots and bombs on board.
    pub stores: usize,
}
impl Upgrades {
    /// How far the weapon of this kind of plane is.
    pub fn of(&self, k: planes::Kind) -> [usize; 3] {
        self.arms[k.number()]
    }
    pub fn has(&self, k: planes::Kind) -> bool {
        self.planes[k.number()] == Stock::Yours
    }
}

#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Goals {
    pub wrecked: u32,
    pub total: u32,
    pub needed: u32,
    pub foes: u32,
    pub planes_lost: u32,
    pub seconds: f32,
    /// The plane lost last,
    /// and why.
    pub last: Option<(planes::Kind, Cause)>,
}

/// Counts for the end screen,
/// and for checking how well both sides think.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq)]
pub struct Tally {
    /// Enemy shots:
    /// fired,
    /// stopped by land or walls,
    /// and those that hit a plane.
    pub foe_shots: u32,
    pub foe_blocked: u32,
    pub foe_hits: u32,
    /// Enemy flyers that are gone,
    /// and how long they lasted in all.
    pub flyers: u32,
    pub flyer_seconds: f32,
    /// What the plane you fly did,
    /// and what the other one did by itself.
    pub lead: Side,
    pub wing: Side,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Side {
    pub shots: u32,
    pub hits: u32,
    pub bombs: u32,
    pub bomb_hits: u32,
    pub machines: u32,
    pub buildings: u32,
    /// Seconds in the air and damage taken.
    pub air: f32,
    pub hurt: f32,
}
impl Tally {
    pub fn side(&mut self, lead: bool) -> &mut Side {
        if lead { &mut self.lead } else { &mut self.wing }
    }
}
impl Goals {
    pub fn met(&self) -> bool {
        self.wrecked >= self.needed
    }
}

/// The last pad taken:
/// where a lost flight starts again.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Checkpoint(pub usize);

/// The level's lists,
/// kept for spawning again after a loss.
#[derive(Resource)]
pub struct Stage(pub Level);

/// Things worth showing.
/// The rules send them;
/// the effects draw them.
#[derive(Message, Clone, Debug)]
pub enum Fx {
    /// A fireball of a given size.
    /// What flies out of it goes on with the movement `vel`.
    Boom { at: Vec3, size: f32, vel: Vec3 },
    /// A plane is gone.
    Crash { at: Vec3, vel: Vec3 },
    Spark { at: Vec3, col: Vec3 },
    Dust { at: Vec3 },
    Splash { at: Vec3, size: f32 },
    Muzzle { at: Vec3, vel: Vec3, col: Vec3 },
    Arc { points: Vec<Vec3>, level: [usize; 3], foe: bool },
    /// A prism's beam,
    /// from its eye to where it ends.
    Beam { from: Vec3, to: Vec3 },
    /// A Longbow's cannon goes off.
    /// `big` is the size of its shell.
    Cannon { at: Vec3, way: Vec3, vel: Vec3, big: f32, foe: bool },
    /// Its shell goes through something,
    /// on this way.
    Pierce { at: Vec3, way: Vec3, foe: bool },
    /// A missile leaves its rail.
    Launch { at: Vec3, way: Vec3, vel: Vec3, foe: bool },
    /// A blade cuts something,
    /// on this way.
    Cut { at: Vec3, way: Vec3, foe: bool },
    /// A small shell bursts.
    Pop { at: Vec3, size: f32 },
    /// A golem's shell bursts in the air.
    Burst { at: Vec3, size: f32 },
    /// A building comes down,
    /// and its stones fly on the way it was hit.
    Collapse { site: usize, way: Vec3 },
    /// A bullet bounced,
    /// and flies on like this.
    Glance { at: Vec3, way: Vec3 },
    /// Something broke,
    /// or a pad was taken,
    /// and paid this much.
    Coins { at: Vec3, gold: u32 },
    Capture { site: usize },
    /// The plane has left its pad,
    /// and the pad shuts for good.
    Shut { site: usize, left: usize },
    /// A factory has finished something.
    Built { site: usize },
    Skid { at: Vec3 },
    Hurt { amount: f32 },
    TakeOff { at: Vec3 },
    /// A puff of flame meets something and washes along it.
    Lick { at: Vec3, vel: Vec3, size: f32, hot: u8 },
    /// A tree catches fire.
    Burn { at: Vec3, tall: f32 },
    /// Fuel or shots are running out on one of your planes.
    Low { kind: planes::Kind, lead: bool, what: Short },
    /// A short line for the player.
    Say(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Short {
    Fuel,
    FuelNow,
    NoFuel,
    Shots,
    NoShots,
    Leak,
}

/// Damage on its way to something.
#[derive(Message, Clone, Copy, Debug)]
pub enum Hit {
    /// `lead` says which of your planes did it.
    Foe { who: Entity, amount: f32, at: Vec3, lead: bool },
    /// `way` is where the shot was going.
    Site { site: usize, amount: f32, at: Vec3, way: Vec3, lead: bool },
    /// Everything of the enemy's inside the radius.
    Blast { at: Vec3, radius: f32, amount: f32, lead: bool },
    Plane { who: Entity, amount: f32, cause: Cause },
    /// Flames:
    /// many small harms,
    /// which do not make anything flash.
    Scorch { what: blaze::Lit, amount: f32, lead: bool },
}

/// The valley as it was before anybody fought over it,
/// so that the next game starts at once.
#[derive(Resource)]
struct Untouched(Terrain);

/// Runs the rules.
/// Add it to an app with or without a window.
pub struct RulesPlugin;
impl Plugin for RulesPlugin {
    fn build(&self, app: &mut App) {
        let level = Level::stage_one();
        if !app.world().contains_resource::<Terrain>() {
            let land = Terrain::grow(&level);
            app.insert_resource(Untouched(land.clone())).insert_resource(land);
        }
        app.init_state::<Mode>()
            .insert_resource(Stage(level))
            .insert_resource(Checkpoint(0))
            .init_resource::<Pilot>()
            .init_resource::<Scroll>()
            .init_resource::<Wallet>()
            .init_resource::<Upgrades>()
            .init_resource::<Goals>()
            .init_resource::<planes::Gone>()
            .init_resource::<Serial>()
            .init_resource::<Clock>()
            .init_resource::<Halt>()
            .init_resource::<Hangar>()
            .init_resource::<Tally>()
            .add_message::<Fx>()
            .add_message::<Hit>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            // The rules follow each other and are quick: handing them to other threads only costs time.
            .edit_schedule(FixedUpdate, |s| {
                s.set_executor(SingleThreadedExecutor::new());
            })
            .configure_sets(FixedUpdate, (Step::Think, Step::Move, Step::Shoot, Step::Hit, Step::Settle, Step::Last).chain().run_if(going))
            .add_systems(Startup, new_run)
            .add_systems(OnEnter(Mode::Fly), |mut halt: ResMut<Halt>| halt.0 = false)
            .add_systems(FixedUpdate, count_time.in_set(Step::Last));
        planes::plug(app);
        weapons::plug(app);
        nav::plug(app);
        works::plug(app);
        foes::plug(app);
        sites::plug(app);
        shop::plug(app);
        scars::plug(app);
        blaze::plug(app);
        wing::plug(app);
        wrecks::plug(app);
        tape::plug(app);
    }
}

/// Run everything on one thread.
/// Without a window that is several times as fast.
pub fn one_thread(app: &mut App) {
    for (_, s) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        s.set_executor(SingleThreadedExecutor::new());
    }
}

/// The rules run while you fly,
/// and stop on the very step that ends the flight.
pub fn going(mode: Res<State<Mode>>, halt: Res<Halt>) -> bool {
    *mode.get() == Mode::Fly && !halt.0
}

fn count_time(mut g: ResMut<Goals>, time: Res<Time>, mut clock: ResMut<Clock>) {
    g.seconds += time.delta_secs();
    clock.0 += 1;
}

/// Set up a fresh run:
/// one plane on the home pad.
pub fn new_run(world: &mut World) {
    use crate::tuning as t;
    let old: Vec<Entity> = world.query_filtered::<Entity, With<Body>>().iter(world).collect();
    for e in old {
        world.despawn(e);
    }
    if !world.resource::<Terrain>().fresh() {
        // Put the fallen buildings back up and let the valley grow over.
        let grown = match world.get_resource::<Untouched>() {
            Some(land) => land.0.clone(),
            None => Terrain::grow(&world.resource::<Stage>().0),
        };
        let rows = grown.rows;
        let mut terrain = world.resource_mut::<Terrain>();
        *terrain = grown;
        terrain.changed.push([0, crate::world::terrain::MAP_W, 0, rows]);
    }
    let level = &world.resource::<Stage>().0;
    let sites = sites::Sites::new(&level.sites);
    let total = level.sites.iter().filter(|s| t::site_stats(s.kind).goal).count() as u32;
    world.insert_resource(sites);
    world.insert_resource(Goals { total, needed: t::WRECKS_TO_WIN.min(total), ..default() });
    world.insert_resource(Wallet::default());
    world.insert_resource(Upgrades::default());
    world.insert_resource(Checkpoint(0));
    world.insert_resource(planes::Gone::default());
    world.insert_resource(Pilot::default());
    world.insert_resource(Serial::default());
    world.insert_resource(Clock::default());
    world.insert_resource(Halt::default());
    world.insert_resource(Hangar::default());
    world.insert_resource(Tally::default());
    scars::forget(world);
    blaze::forget(world);
    foes::muster(world);
    // The first plane is yours, with everything on board. After that nothing is free.
    let first = planes::Plane::full(planes::Kind::Kestrel, &Upgrades::default());
    world.resource_mut::<Upgrades>().planes[first.kind.number()] = Stock::Yours;
    planes::on_pad(world, first);
}
