//! A game without a window,
//! for the tests.
#![allow(dead_code)]
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use gold_inside_out::game::foes::{Foe, FoeKind};
use gold_inside_out::game::flight::Air;
use gold_inside_out::game::planes::{Kind, Plane, Status};
use gold_inside_out::game::*;
use gold_inside_out::world::buildings::Kind as Built;
use gold_inside_out::world::level::Level;
use gold_inside_out::world::terrain::Terrain;
use std::sync::OnceLock;

pub fn land() -> Terrain {
    static T: OnceLock<Terrain> = OnceLock::new();
    return T.get_or_init(|| return Terrain::grow(&Level::stage_one())).clone()
}

pub struct Game(pub App);
impl Game {
    /// A game in the air,
    /// with no enemies unless a test adds them.
    pub fn new() -> Self {
        return Self::start(false)
    }
    pub fn with_factories() -> Self {
        return Self::start(true)
    }
    /// The real game,
    /// with everything in it.
    pub fn whole() -> Self {
        let mut app = App::new();
        app.insert_resource(land()).add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin, gold_inside_out::game::bot::BotPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
        one_thread(&mut app);
        app.update();
        app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Fly);
        app.update();
        return Game(app)
    }
    fn start(factories: bool) -> Self {
        let mut app = App::new();
        app.insert_resource(land()).add_plugins((MinimalPlugins, StatesPlugin, RulesPlugin)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
        one_thread(&mut app);
        app.update();
        let w = app.world_mut();
        let foes: Vec<Entity> = w.query_filtered::<Entity, With<Foe>>().iter(w).collect();
        for e in foes {
            w.despawn(e);
        }
        // No factory builds anything either; `Game::with_factories` keeps them.
        if !factories {
            w.resource_mut::<gold_inside_out::game::works::Works>().list.clear();
        }
        w.resource_mut::<NextState<Mode>>().set(Mode::Fly);
        app.update();
        return Game(app)
    }
    pub fn w(&mut self) -> &mut World {
        return self.0.world_mut()
    }
    pub fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.0).round() as u32 {
            self.0.update();
        }
    }
    pub fn lead(&mut self) -> Entity {
        let w = self.w();
        return w.query::<(Entity, &Plane)>().iter(w).find(|(_, p)| return p.lead).expect("a lead plane").0
    }
    pub fn plane(&mut self, e: Entity) -> Plane {
        return self.w().get::<Plane>(e).unwrap().clone()
    }
    pub fn pos(&mut self, e: Entity) -> Vec3 {
        return self.w().get::<Body>(e).unwrap().pos
    }
    /// Put the flight somewhere,
    /// in the air,
    /// at a speed.
    pub fn put(&mut self, x: f32, y: f32, z: f32, speed: f32) -> Entity {
        let e = self.lead();
        let w = self.w();
        *w.resource_mut::<Scroll>() = Scroll { y, prev: y, speed };
        let mut p = w.get_mut::<Plane>(e).unwrap();
        (p.status, p.safe, p.ahead) = (Status::Flying, 0.0, 0.0);
        p.air = Air { vel: Vec3::Y * speed, hold: speed, still: 0.0 };
        w.get_mut::<Body>(e).unwrap().jump(vec3(x, y, z));
        return e
    }
    pub fn second(&mut self, kind: Kind) -> Entity {
        let w = self.w();
        planes::join(w, Plane::full(kind, &Upgrades::default()));
        return w.query::<(Entity, &Plane)>().iter(w).find(|(_, p)| return !p.lead).unwrap().0
    }
    /// Change something about a plane.
    pub fn with(&mut self, e: Entity, f: impl FnOnce(&mut Plane)) {
        f(&mut self.w().get_mut::<Plane>(e).unwrap());
    }
    pub fn gold(&mut self) -> u32 {
        return self.w().resource::<Wallet>().gold
    }
    /// Leave the pad in the plane that stands there.
    pub fn go(&mut self) {
        self.w().write_message(shop::Order::TakeOff { first: 0, second: None });
        self.run(0.1);
    }
    /// Destroy a plane on the spot.
    pub fn lose(&mut self, who: Entity) {
        self.w().get_mut::<Plane>(who).unwrap().safe = 0.0;
        self.w().write_message(Hit::Plane { who, amount: f32::INFINITY, cause: Cause::Shots });
        self.run(0.1);
    }
    /// An enemy,
    /// exactly here.
    pub fn foe(&mut self, kind: FoeKind, at: Vec3) -> Entity {
        return self.w().spawn((Foe::new(kind), Body::at(at))).id()
    }
    /// Open country in a straight line:
    /// high above everything.
    pub fn count<C: Component>(&mut self) -> usize {
        let w = self.w();
        return w.query::<&C>().iter(w).count()
    }
    pub fn mode(&mut self) -> Mode {
        return *self.w().resource::<State<Mode>>().get()
    }
    pub fn pads(&mut self) -> Vec<usize> {
        return self.w().resource::<Terrain>().sites.iter().enumerate().filter(|(_, s)| return s.kind == Built::Pad).map(|(i, _)| return i).collect()
    }
    /// Hover over a pad and settle down on it.
    pub fn land_on(&mut self, pad: usize) {
        let s = self.w().resource::<Terrain>().sites[pad];
        self.put(s.pos.x, s.pos.y, s.base + s.tall + 9.0, 0.0);
        for _ in 0..240 {
            self.w().resource_mut::<Pilot>().climb = -0.5;
            self.0.update();
            if self.mode() != Mode::Fly {
                break;
            }
        }
        self.w().resource_mut::<Pilot>().climb = 0.0;
    }
    pub fn site_top(&mut self, kind: Built) -> (usize, Vec3) {
        let (i, s) = self.w().resource::<Terrain>().sites.iter().copied().enumerate().find(|(_, s)| return s.kind == kind).unwrap();
        return (i, s.pos.extend(s.base + s.tall))
    }
}
