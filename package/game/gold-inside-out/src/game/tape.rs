//! Recordings.
//! The game never leaves anything to chance,
//! so the same keys on the same steps
//! always give the same game.
//! A tape holds those keys,
//! and `digest` sums up part of the game state in one number to prove it.
/// What:
///     `use super::foes::{Foe, FoeKind};` brings the `Foe` component and the `FoeKind` enum from `src/game/foes.rs`.
/// Why:
///     `digest` reads the state of every enemy machine and whether its kind is a seeker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Foe, FoeKind } from './foes';
/// ```
use super::foes::{Foe, FoeKind};
/// What:
///     `use super::planes::{Gone, KINDS, Load, Plane, Status};` brings five names from `src/game/planes.rs`.
///     `Gone` is the countdown resource while no plane is in the air,
///     `KINDS` is the list of plane kinds in shop order,
///     `Load` is a plane's whole hull,
///     fuel,
///     ammo and bombs,
///     `Plane` is the plane component,
///     and `Status` says flying,
///     parked or lost.
/// Why:
///     `digest` hashes the lead and parked planes with their status,
///     and `offer_of` reads plane kind names from `KINDS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gone, KINDS, Load, Plane, Status } from './planes';
/// ```
use super::planes::{Gone, KINDS, Load, Plane, Status};
/// What:
///     `use super::shop::{GEAR, Offer, Order};` brings three names from `src/game/shop.rs`.
///     `GEAR` is the four offers every plane has,
///     `Offer` is one thing gold can buy,
///     and `Order` is one choice made in the shop.
/// Why:
///     A tape writes shop orders as words and reads them back into `Order` values,
///     and buy offers are named through `GEAR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GEAR, Offer, Order } from './shop';
/// ```
use super::shop::{GEAR, Offer, Order};
/// What:
///     `use super::sites::Sites;` brings the `Sites` resource from `src/game/sites.rs`,
///     which holds each building's hull,
///     fall and pad state.
/// Why:
///     `digest` reads the hull,
///     fall and build state of every site and whether its pad is mine or used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::weapons::{Shot, Sort};` brings the `Shot` component and the `Sort` enum from `src/game/weapons.rs`.
/// Why:
///     `digest` reads every shot's place,
///     movement and kind to check that shots run the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shot, Sort } from './weapons';
/// ```
use super::weapons::{Shot, Sort};
/// What:
///     `use super::wrecks::Wreck;` brings the `Wreck` component from `src/game/wrecks.rs`,
///     which holds a falling wreck's kind and movement.
/// Why:
///     `digest` reads every wreck's place and velocity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wreck } from './wrecks';
/// ```
use super::wrecks::Wreck;
/// What:
///     `use super::*;` brings the shared rules names from `src/game/mod.rs`.
///     That holds the resources `Clock`,
///     `Serial`,
///     `Scroll`,
///     `Wallet`,
///     `Upgrades`,
///     `Checkpoint`,
///     `Goals` and `Hangar`,
///     the `Pilot`,
///     `Body` and `Terrain` types,
///     the `in_order` helper,
///     and the Bevy prelude names.
/// Why:
///     Recording and replaying read the clock and the stick,
///     and `digest` reads the whole shared game state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use std::fmt::Write;` brings the `Write` trait into scope,
///     which gives `String` its `write_fmt` method.
/// Why:
///     `Tape::write` uses `write!` and `writeln!` to compose the tape text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Write } from 'std::fmt';
/// ```
use std::fmt::Write;

/// The stick on every step,
/// and what was chosen in the shop after how many steps.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Tape {
    /// One `Pilot` stick and trigger input for each fixed step of the run,
    /// from the start.
    pub steps: Vec<Pilot>,
    /// Shop orders to send after a number of steps,
    /// each with that step count and the order.
    pub orders: Vec<(u32, Order)>,
}
/// Add this to write down what is played.
#[derive(Resource, Default)]
pub struct Recorder(/** The tape written so far */ pub Tape);
/// Add this to play a tape instead of the keys.
#[derive(Resource)]
pub struct Player {
    /// The tape that is played back.
    pub tape: Tape,
    /// Index of the next shop order in the tape to send.
    next: usize,
}
/// What:
///     `Player` holds a tape and walks through its shop orders during replay.
/// Why:
///     The replay systems read the tape from this resource and remember how far they got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Player {
///   tape: Tape; next: number;
///   constructor(tape: Tape) { this.tape = tape; this.next = 0; }
/// }
/// ```
impl Player {
    /// What:
    ///     `new` makes a player for a tape,
    ///     with no shop order sent yet.
    /// Why:
    ///     A replay starts at the beginning of its tape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(tape: Tape) { this.tape = tape; this.next = 0; }
    /// ```
    pub fn new(tape: Tape) -> Self {
        return Player { tape, next: 0 }
    }
}

/// What:
///     `plug` registers recording and replay with a Bevy app:
///     it adds `play` and `record` to the fixed update before the think step,
///     and `play_orders` to the update during the shop before `shop::serve`.
/// Why:
///     The stick for a step must be set before the rules think,
///     and a shop order must arrive before the shop serves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.addSystems(FixedUpdate, chain(play, record), { before: Step.Think });
///   app.addSystems(Update, playOrders, { before: shop.serve, inState: Mode.Shop });
/// }
/// ```
pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, (play.run_if(resource_exists::<Player>), record.run_if(resource_exists::<Recorder>)).chain().before(Step::Think).run_if(going))
        .add_systems(Update, play_orders.before(super::shop::serve).run_if(in_state(Mode::Shop).and_then(resource_exists::<Player>)));
}
/// What:
///     `record` appends the current `Pilot` input to the `Recorder` tape on every fixed step.
/// Why:
///     Writing every step's input down is what lets a whole run be played back exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function record(pilot: Pilot, rec: Recorder): void {
///   rec.tape.steps.push(pilot);
/// }
/// ```
pub fn record(pilot: Res<Pilot>, mut rec: ResMut<Recorder>) {
    rec.0.steps.push(*pilot);
}
/// What:
///     `play` sets the `Pilot` input for the current step from the tape,
///     using a neutral input after the tape ends.
/// Why:
///     A replay drives the game with the recorded stick instead of the keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function play(clock: Clock, player: Player, pilot: Pilot): void {
///   pilot = player.tape.steps[clock.steps] ?? neutralPilot();
/// }
/// ```
pub fn play(clock: Res<Clock>, player: Res<Player>, mut pilot: ResMut<Pilot>) {
    *pilot = player.tape.steps.get(clock.0 as usize).copied().unwrap_or_default();
}
/// What:
///     `play_orders` sends the next shop order from the tape when its step has come,
///     and then moves to the one after.
/// Why:
///     Shop choices belong to specific steps and must be replayed in their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playOrders(clock: Clock, player: Player, orders: MessageWriter<Order>): void {
///   const next = player.tape.orders[player.next];
///   if (next && next.step === clock.steps) {
///     orders.write(next.order);
///     player.next += 1;
///   }
/// }
/// ```
fn play_orders(clock: Res<Clock>, mut player: ResMut<Player>, mut orders: MessageWriter<Order>) {
    if let Some(&(step, o)) = player.tape.orders.get(player.next)
        && step == clock.0
    {
        orders.write(o);
        player.next += 1;
    }
}
/// What:
///     `note_order` appends a shop order to the recording at the current step,
///     if a `Recorder` resource exists.
/// Why:
///     The shop calls it for each choice so recordings include the shop as well as the stick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function noteOrder(world: World, order: Order): void {
///   const step = world.resource(Clock).steps;
///   world.getResource(Recorder)?.tape.orders.push([step, order]);
/// }
/// ```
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
    /// What:
    ///     `use bevy::state::state::StateTransition;` brings Bevy's `StateTransition` schedule,
    ///     the schedule that applies pending state changes.
    /// Why:
    ///     `skip` runs that schedule by hand so the game enters `Mode::Fly` and `Mode::Shop` without a frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { StateTransition } from 'bevy/state';
    /// ```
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

/// What:
///     `HEAD` is the first line of every tape text,
///     naming the game and the tape format version 1.
/// Why:
///     `Tape::write` writes it first,
///     and `Tape::read` rejects text whose first line is not `HEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAD = 'gold inside out tape 1';
/// ```
const HEAD: &str = "gold inside out tape 1";
/// What:
///     `WORDS` holds the text names of the four gear offers in the order of `GEAR`:
///     bombs,
///     hull,
///     wings and stores.
/// Why:
///     `offer_word` writes a gear offer by its index in `GEAR`,
///     and `offer_of` turns the word back into the same offer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS = ['bombs', 'hull', 'wings', 'stores'];
/// ```
const WORDS: [&str; 4] = ["bombs", "hull", "wings", "stores"];
/// What:
///     `offer_word` turns one shop offer into the word or words its tape text uses:
///     a plane's lowercase name,
///     an arm upgrade as kind name and level number,
///     or the gear word from `WORDS`.
/// Why:
///     `Tape::write` records shop buys as words so the text stays readable and stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWord(o: Offer): string {
///   if (o.kind === 'Plane') return o.plane.name.toLowerCase();
///   if (o.kind === 'Arm') return `${o.plane.name.toLowerCase()}-${o.level}`;
///   return WORDS[GEAR.indexOf(o)];
/// }
/// ```
fn offer_word(o: Offer) -> String {
    match o {
        Offer::Plane(k) => return k.name().to_lowercase(),
        Offer::Arm(k, i) => return format!("{}-{i}", k.name().to_lowercase()),
        _ => return WORDS[GEAR.iter().position(|x| return *x == o).unwrap()].into(),
    }
}
/// What:
///     `offer_of` reads one word of tape text back into a shop offer,
///     or gives nothing when the word names no offer.
/// Why:
///     `Tape::read` uses it to restore `Buy` orders from text,
///     and accepts only upgrade levels below 3.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerOf(w: string): Offer | undefined {
///   const gi = WORDS.indexOf(w);
///   if (gi >= 0) return GEAR[gi];
///   const [name, level] = w.split('-');
///   if (level !== undefined) {
///     const k = KINDS.find(k => k.name.toLowerCase() === name);
///     const i = Number(level);
///     return k && i >= 0 && i < 3 && Number.isInteger(i) ? { kind: 'Arm', plane: k, level: i } : undefined;
///   }
///   const k = KINDS.find(k => k.name.toLowerCase() === w);
///   return k ? { kind: 'Plane', plane: k } : undefined;
/// }
/// ```
fn offer_of(w: &str) -> Option<Offer> {
    let kind = |name: &str| return KINDS.into_iter().find(|k| return k.name().to_lowercase() == name);
    if let Some(i) = WORDS.iter().position(|x| return *x == w) {
        return Some(GEAR[i]);
    }
    match w.split_once('-') {
        Some((k, i)) => return Some(Offer::Arm(kind(k)?, i.parse().ok().filter(|level| return *level < 3)?)),
        None => return kind(w).map(Offer::Plane),
    }
}

/// What:
///     The `Tape` methods turn a recording into text and text back into a recording.
/// Why:
///     A whole run can be stored,
///     inspected and replayed from one plain text format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Tape {
///   write(): string { ... }
///   static read(text: string): Tape | undefined { ... }
/// }
/// ```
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
            let n = self.steps[i..].iter().take_while(|q| return **q == p).count();
            let _ = write!(s, "keys {n} {} {} {} {}{}{}", p.steer, p.climb, p.throttle, p.guns as u8, p.bombs as u8, p.swap as u8);
            let _ = match p.prime {
                Some(prime) => write!(s, " {prime}"),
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
                Order::TakeOff { first, second: Some(second_slot) } => format!("take-off {first} {second_slot}"),
                Order::Gild { slot } => format!("gild {slot}"),
                Order::FlyOther => "fly-other".into(),
            };
            let _ = writeln!(s, "shop {step} {word}");
        }
        return s
    }
    /// What:
    ///     `read` parses tape text back into a `Tape`,
    ///     returning nothing for a wrong header,
    ///     a bad line or more than two hours of steps.
    /// Why:
    ///     A saved tape must replay exactly as written,
    ///     and the step limit stops a bad file from asking for endless steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(text: string): Tape | undefined {
    ///   const lines = text.split('\n');
    ///   if (lines.shift() !== HEAD) return undefined;
    ///   const tape = new Tape();
    ///   for (const line of lines) { ... }
    ///   return tape;
    /// }
    /// ```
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
                    let b = |i: usize| return w[5].as_bytes().get(i) == Some(&b'1');
                    let p = Pilot { steer: w[2].parse().ok()?, climb: w[3].parse().ok()?, throttle: w[4].parse().ok()?, guns: b(0), bombs: b(1), swap: b(2), aim, prime };
                    let n: usize = w[1].parse().ok()?;
                    // Two hours is more than anyone plays in one go.
                    if t.steps.len() + n > 60 * 60 * 120 {
                        return None;
                    }
                    t.steps.extend(std::iter::repeat_n(p, n));
                }
                Some(&"shop") if w.len() >= 3 => {
                    let n = |i: usize| return w.get(i)?.parse::<u32>().ok();
                    let o = match w[2] {
                        "load" => Order::Load { slot: n(3)? as u8, load: Load { hull: n(4)?, fuel: n(5)?, ammo: n(6)?, bombs: n(7)? } },
                        "take-off" => Order::TakeOff { first: n(3)? as u8, second: n(4).map(|x| return x as u8) },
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
        return Some(t)
    }
}

/// Mixes numbers into one.
struct Mix(/** Running hash value */ u64);
/// What:
///     The `Mix` methods fold one integer,
///     float or vector at a time into a running hash value.
/// Why:
///     `digest` needs one repeatable number from many state fields of mixed types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Mix {
///   value: bigint;
///   n(v: bigint): void { ... }
///   f(v: number): void { ... }
///   v(v: Vec3): void { ... }
/// }
/// ```
impl Mix {
    /// What:
    ///     `n` folds one 64 bit integer into the running value by xor,
    ///     multiply and rotate.
    /// Why:
    ///     `digest` uses it for every integer field,
    ///     and `f` and `v` call it for floats.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// n(v: bigint): void {
    ///   this.value = (((this.value ^ v) * 0x9e3779b97f4a7c15n) & MASK64) rotated left 29;
    /// }
    /// ```
    fn n(&mut self, v: u64) {
        self.0 = (self.0 ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29);
    }
    /// What:
    ///     `f` folds one `f32` into the running value by its raw bits.
    /// Why:
    ///     Hashing the bits keeps two equal floats equal in the digest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// f(v: number): void { this.n(floatBits(v)); }
    /// ```
    fn f(&mut self, v: f32) {
        self.n(v.to_bits() as u64);
    }
    /// What:
    ///     `v` folds a `Vec3` into the running value by its x,
    ///     y and z floats.
    /// Why:
    ///     `digest` reads positions and velocities as vectors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// v(v: Vec3): void { this.f(v.x); this.f(v.y); this.f(v.z); }
    /// ```
    fn v(&mut self, v: Vec3) {
        self.f(v.x);
        self.f(v.y);
        self.f(v.z);
    }
}

/// What:
///     `digest` mixes part of the rules state into one 64 bit number.
/// Why:
///     Runs from the same tape compare digests each step to catch a divergence early.
///     It does not read every field that affects play,
///     so agreement alone does not prove the whole games match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function digest(world: World): bigint {
///   const m = new Mix(0xcbf29ce484222325n);
///   // mix selected resources and components
///   return m.value;
/// }
/// ```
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
    for v in u.arms.into_iter().flatten().chain(u.planes.map(|stock| return stock as usize)) {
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
    for work in &world.resource::<super::works::Works>().list {
        m.f(work.cool);
        m.n(work.made as u64);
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
    m.f(blaze.list.iter().map(|b| return b.age).sum());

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
        let (shot, b) = (*world.get::<Shot>(e).unwrap(), *world.get::<Body>(e).unwrap());
        m.n(b.id as u64);
        m.v(b.pos);
        m.v(shot.vel);
        m.f(shot.life);
        m.f(shot.damage);
        m.n(match shot.sort {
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
        let (wreck, b) = (*world.get::<Wreck>(e).unwrap(), *world.get::<Body>(e).unwrap());
        m.n(b.id as u64);
        m.v(b.pos);
        m.v(wreck.vel);
    }
    return m.0
}
