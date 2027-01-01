//! Recordings.
//! The game never leaves anything to chance,
//! so the same keys on the same steps
//! always give the same game.
//! A tape holds those keys,
//! and `digest` sums up the whole state of
//! the game in one number to prove it.
use super::foes::{Foe, FoeKind};
use super::planes::{Gone, KINDS, Load, Plane, Status};
use super::shop::{GEAR, Offer, Order};
use super::sites::Sites;
use super::weapons::{Shot, Sort};
use super::wrecks::Wreck;
use super::*;
use std::fmt::Write;

/// The stick on every step,
/// and what was chosen in the shop after how many steps.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Tape {
    pub steps: Vec<Pilot>,
    pub orders: Vec<(u32, Order)>,
}
/// Add this to write down what is played.
#[derive(Resource, Default)]
pub struct Recorder(pub Tape);
/// Add this to play a tape instead of the keys.
#[derive(Resource)]
pub struct Player {
    pub tape: Tape,
    next: usize,
}
impl Player {
    pub fn new(tape: Tape) -> Self {
        Player { tape, next: 0 }
    }
}

pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, (play.run_if(resource_exists::<Player>), record.run_if(resource_exists::<Recorder>)).chain().before(Step::Think).run_if(going))
        .add_systems(Update, play_orders.before(super::shop::serve).run_if(in_state(Mode::Shop).and_then(resource_exists::<Player>)));
}
pub fn record(pilot: Res<Pilot>, mut rec: ResMut<Recorder>) {
    rec.0.steps.push(*pilot);
}
pub fn play(clock: Res<Clock>, player: Res<Player>, mut pilot: ResMut<Pilot>) {
    *pilot = player.tape.steps.get(clock.0 as usize).copied().unwrap_or_default();
}
fn play_orders(clock: Res<Clock>, mut player: ResMut<Player>, mut orders: MessageWriter<Order>) {
    if let Some(&(step, o)) = player.tape.orders.get(player.next)
        && step == clock.0
    {
        orders.write(o);
        player.next += 1;
    }
}
pub fn note_order(world: &mut World, o: Order) {
    let step = world.resource::<Clock>().0;
    if let Some(mut r) = world.get_resource_mut::<Recorder>() {
        r.0.orders.push((step, o));
    }
}

/// Play the start of a tape at once,
/// without showing it:
/// `steps` steps,
/// or until the game ends.
pub fn skip(world: &mut World, steps: u32) {
    use bevy::state::state::StateTransition;
    world.resource_mut::<NextState<Mode>>().set(Mode::Fly);
    let step = world.resource::<Time<Fixed>>().timestep();
    for _ in 0..steps * 2 {
        world.run_schedule(StateTransition);
        if world.resource::<Clock>().0 >= steps {
            break;
        }
        match *world.resource::<State<Mode>>().get() {
            Mode::Fly => {
                world.resource_mut::<Time<Fixed>>().advance_by(step);
                let now = world.resource::<Time<Fixed>>().as_generic();
                *world.resource_mut::<Time>() = now;
                world.run_schedule(FixedUpdate);
            }
            Mode::Shop => {
                let clock = world.resource::<Clock>().0;
                let mut p = world.resource_mut::<Player>();
                match p.tape.orders.get(p.next).copied() {
                    Some((at, o)) if at == clock => {
                        p.next += 1;
                        world.write_message(o);
                        super::shop::serve(world);
                    }
                    _ => break,
                }
            }
            _ => break,
        }
        world.resource_mut::<Messages<Fx>>().clear();
    }
    let rows = world.resource::<Terrain>().rows;
    world.resource_mut::<Terrain>().changed = vec![[0, crate::world::terrain::MAP_W, 0, rows]];
}

const HEAD: &str = "gold inside out tape 1";
const WORDS: [&str; 4] = ["bombs", "hull", "wings", "stores"];
fn offer_word(o: Offer) -> String {
    match o {
        Offer::Plane(k) => k.name().to_lowercase(),
        Offer::Arm(k, i) => format!("{}-{i}", k.name().to_lowercase()),
        _ => WORDS[GEAR.iter().position(|x| *x == o).unwrap()].into(),
    }
}
fn offer_of(w: &str) -> Option<Offer> {
    let kind = |w: &str| KINDS.into_iter().find(|k| k.name().to_lowercase() == w);
    if let Some(i) = WORDS.iter().position(|x| *x == w) {
        return Some(GEAR[i]);
    }
    match w.split_once('-') {
        Some((k, i)) => Some(Offer::Arm(kind(k)?, i.parse().ok().filter(|i| *i < 3)?)),
        None => kind(w).map(Offer::Plane),
    }
}

impl Tape {
    /// As text:
    /// `keys <how many steps> <steer> <climb> <throttle> <guns, bombs, swap>`,
    /// the building the
    /// computer is after or `-`,
    /// and where the guns point when something points them.
    pub fn write(&self) -> String {
        let mut s = format!("{HEAD}\n");
        let mut i = 0;
        while i < self.steps.len() {
            let p = self.steps[i];
            let n = self.steps[i..].iter().take_while(|q| **q == p).count();
            let _ = write!(s, "keys {n} {} {} {} {}{}{}", p.steer, p.climb, p.throttle, p.guns as u8, p.bombs as u8, p.swap as u8);
            let _ = match p.prime {
                Some(i) => write!(s, " {i}"),
                None => write!(s, " -"),
            };
            if let Some(a) = p.aim {
                let _ = write!(s, " {} {}", a.x, a.y);
            }
            s.push('\n');
            i += n;
        }
        for (step, o) in &self.orders {
            let word = match o {
                Order::Buy(x) => offer_word(*x),
                Order::Load { slot, load } => format!("load {slot} {} {} {} {}", load.hull, load.fuel, load.ammo, load.bombs),
                Order::TakeOff { first, second: None } => format!("take-off {first}"),
                Order::TakeOff { first, second: Some(s) } => format!("take-off {first} {s}"),
                Order::Gild { slot } => format!("gild {slot}"),
                Order::FlyOther => "fly-other".into(),
            };
            let _ = writeln!(s, "shop {step} {word}");
        }
        s
    }
    pub fn read(text: &str) -> Option<Tape> {
        let mut lines = text.lines();
        if lines.next()? != HEAD {
            return None;
        }
        let mut t = Tape::default();
        for l in lines {
            let w: Vec<&str> = l.split_whitespace().collect();
            match w.first() {
                Some(&"keys") if w.len() == 7 || w.len() == 9 => {
                    let aim = if w.len() == 9 { Some(Vec2::new(w[7].parse().ok()?, w[8].parse().ok()?)) } else { None };
                    let prime = if w[6] == "-" { None } else { Some(w[6].parse().ok()?) };
                    let b = |i: usize| w[5].as_bytes().get(i) == Some(&b'1');
                    let p = Pilot { steer: w[2].parse().ok()?, climb: w[3].parse().ok()?, throttle: w[4].parse().ok()?, guns: b(0), bombs: b(1), swap: b(2), aim, prime };
                    let n: usize = w[1].parse().ok()?;
                    // Two hours is more than anyone plays in one go.
                    if t.steps.len() + n > 60 * 60 * 120 {
                        return None;
                    }
                    t.steps.extend(std::iter::repeat_n(p, n));
                }
                Some(&"shop") if w.len() >= 3 => {
                    let n = |i: usize| w.get(i)?.parse::<u32>().ok();
                    let o = match w[2] {
                        "load" => Order::Load { slot: n(3)? as u8, load: Load { hull: n(4)?, fuel: n(5)?, ammo: n(6)?, bombs: n(7)? } },
                        "take-off" => Order::TakeOff { first: n(3)? as u8, second: n(4).map(|x| x as u8) },
                        "gild" => Order::Gild { slot: n(3)? as u8 },
                        "fly-other" => Order::FlyOther,
                        x => Order::Buy(offer_of(x)?),
                    };
                    t.orders.push((w[1].parse().ok()?, o));
                }
                None => {}
                _ => return None,
            }
        }
        Some(t)
    }
}

/// Mixes numbers into one.
struct Mix(u64);
impl Mix {
    fn n(&mut self, v: u64) {
        self.0 = (self.0 ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29);
    }
    fn f(&mut self, v: f32) {
        self.n(v.to_bits() as u64);
    }
    fn v(&mut self, v: Vec3) {
        self.f(v.x);
        self.f(v.y);
        self.f(v.z);
    }
}

/// The whole state of the rules in one number.
/// Two games that agree on it on every step are
/// the same game to the last digit.
pub fn digest(world: &mut World) -> u64 {
    let mut m = Mix(0xcbf2_9ce4_8422_2325);
    m.n(world.resource::<Clock>().0 as u64);
    m.n(world.resource::<Serial>().0 as u64);
    let s = *world.resource::<Scroll>();
    for v in [s.y, s.speed, world.resource::<Gone>().wait] {
        m.f(v);
    }
    let w = *world.resource::<Wallet>();
    m.n(w.gold as u64);
    m.n(w.earned as u64);
    let u = *world.resource::<Upgrades>();
    for v in u.arms.into_iter().flatten().chain(u.planes.map(|s| s as usize)) {
        m.n(v as u64);
    }
    for v in [u.bombs, u.hull, u.wings, u.stores, world.resource::<Checkpoint>().0] {
        m.n(v as u64);
    }
    let g = *world.resource::<Goals>();
    for v in [g.wrecked, g.foes, g.planes_lost] {
        m.n(v as u64);
    }
    m.f(g.seconds);
    for p in &world.resource::<Hangar>().0 {
        m.n(p.kind as u64 + 1);
        for v in [p.hull, p.fuel] {
            m.f(v);
        }
        m.n(p.ammo as u64);
        m.n(p.bombs as u64);
        m.n(p.gold as u64);
    }
    for w in &world.resource::<super::works::Works>().list {
        m.f(w.cool);
        m.n(w.made as u64);
    }
    for l in &world.resource::<Sites>().list {
        m.f(l.hull);
        m.f(l.fall.unwrap_or(-1.0));
        m.f(l.built);
        m.f(l.burns.left);
        m.n(l.mine as u64 + 2 * l.used as u64);
    }
    let terrain = world.resource::<Terrain>();
    m.n(terrain.scars.craters.len() as u64);
    m.n(terrain.scars.burnt as u64);
    let blaze = world.resource::<super::blaze::Blaze>();
    m.n(blaze.count as u64);
    m.f(blaze.list.iter().map(|b| b.age).sum());

    for e in in_order(world.query_filtered::<(Entity, &Body), With<Plane>>().iter(world)) {
        let (p, b) = (world.get::<Plane>(e).unwrap().clone(), *world.get::<Body>(e).unwrap());
        m.n(b.id as u64);
        m.v(b.pos);
        m.f(world.resource::<Terrain>().surface(b.pos.truncate()));
        m.v(p.air.vel);
        for v in [p.burns.left, p.hull, p.air.hold, p.air.still, p.ahead, p.bank, p.nose, p.cool, p.bomb_cool, p.safe, p.fuel] {
            m.f(v);
        }
        let status = match p.status {
            Status::Flying => 1,
            Status::Parked(i) => 100 + i as u64,
            Status::Lost => 2,
        };
        for v in [p.kind as u64, status, p.lead as u64, p.barrel as u64, p.ammo as u64, p.bombs as u64, p.gold as u64] {
            m.n(v);
        }
    }
    for e in in_order(world.query_filtered::<(Entity, &Body), With<Foe>>().iter(world)) {
        let (f, b) = (world.get::<Foe>(e).unwrap().clone(), *world.get::<Body>(e).unwrap());
        m.n(b.id as u64);
        m.v(b.pos);
        m.v(f.vel);
        m.v(f.aim);
        for v in [f.burns.left, f.hull, f.cool, f.age, f.yaw, f.charge, f.side, f.goal.x, f.goal.y] {
            m.f(v);
        }
        m.n(f.burst as u64);
        m.n(f.mark as u64);
        m.n(matches!(f.kind, FoeKind::Seeker) as u64);
    }
    for e in in_order(world.query_filtered::<(Entity, &Body), With<Shot>>().iter(world)) {
        let (s, b) = (*world.get::<Shot>(e).unwrap(), *world.get::<Body>(e).unwrap());
        m.n(b.id as u64);
        m.v(b.pos);
        m.v(s.vel);
        m.f(s.life);
        m.f(s.damage);
        m.n(match s.sort {
            Sort::Bolt { left, .. } => 1 + left as u64 * 100,
            Sort::Flame { .. } => 2,
            Sort::Bomb { .. } => 3,
            Sort::Foe { .. } => 4,
            Sort::Shell { .. } => 5,
            Sort::Slug { .. } => 6,
            Sort::Ball { .. } => 7,
            Sort::Missile { mark, .. } => 8 + mark as u64 * 100,
        });
    }
    for e in in_order(world.query_filtered::<(Entity, &Body), With<Wreck>>().iter(world)) {
        let (w, b) = (*world.get::<Wreck>(e).unwrap(), *world.get::<Body>(e).unwrap());
        m.n(b.id as u64);
        m.v(b.pos);
        m.v(w.vel);
    }
    m.0
}
