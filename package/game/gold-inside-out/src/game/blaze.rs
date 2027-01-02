//! Fire that goes on burning by itself:
//! on machines,
//! on buildings,
//! and on the ground,
//! where it eats
//! its way through grass and trees until it runs out of strength or of things to burn.
//! There is no
//! chance in it:
//! the same spark always makes the same fire.
/// What:
///     `use super::foes::Foe;` brings the `Foe` component from `src/game/foes.rs`,
///     the state of one enemy machine.
/// Why:
///     Ground fire feeds the burns of every grounded enemy that stands in it,
///     and `catch` and `scorch` update a foe's burns and report its harm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe } from './foes';
/// ```
use super::foes::Foe;
/// What:
///     `use super::planes::Plane;` brings the `Plane` component from `src/game/planes.rs`,
///     the state of one of your planes.
/// Why:
///     A plane that a flame touches catches fire,
///     and its burns are stepped and reported as harm each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plane } from './planes';
/// ```
use super::planes::Plane;
/// What:
///     `use super::scars::Scar;` brings the `Scar` message enum from `src/game/scars.rs`.
///     A scar is a mark that a fight leaves on the valley,
///     such as burnt ground or a crater.
/// Why:
///     The first moment of a burning square sends one `Scar::Burn` message,
///     so the ground is blackened once and not every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Scar } from './scars';
/// ```
use super::scars::Scar;
/// What:
///     `use super::sites::Sites;` brings the `Sites` resource from `src/game/sites.rs`,
///     which holds the live hull and burn state of every building.
/// Why:
///     Fire checks whether a wall beside a burning square still stands,
///     feeds that building's burns,
///     and steps its burn harm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::*;` brings the shared rules names from `src/game/mod.rs`.
///     That holds the `Body` component with a thing's place and number,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     the `Hit` message,
///     the `Step` system sets,
///     the `Upgrades` resource,
///     the `planes` module,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The fire reads terrain,
///     walks bodies in arrival order,
///     reports scorch harm with `Hit`,
///     and schedules its systems in the hit step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use crate::tuning as t;` gives `src/tuning.rs` the short name `t`.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     Fire durations,
///     spread speed and vigour come from those shared numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `use crate::world::buildings::Kind as Built;` brings the `Kind` enum,
///     the building kinds from `src/world/buildings.rs`,
///     under the shorter name `Built`.
/// Why:
///     Fire leaves pads out when it looks for a wall to lick,
///     and treats long walls differently in `wall_gap`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `use crate::world::noise::rand2;` brings `rand2` from `src/world/noise.rs`,
///     a repeatable random number between 0 and 1 for a grid cell and seed.
/// Why:
///     Each ground square gets a fixed dryness from its cell number,
///     so no fire is round and the same spark always makes the same fire.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rand2 } from '../world/noise';
/// ```
use crate::world::noise::rand2;

/// Something that burns on after the flame is gone.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Burns {
    /// Seconds left,
    /// and the harm in each.
    pub left: f32,
    /// Harm in each second for as long as it burns,
    /// as the rules count harm.
    pub rate: f32,
    /// Lit by the plane you fly.
    pub lead: bool,
}
/// What:
///     The `Burns` methods tell whether something is burning,
///     how much harm is still to come,
///     add another flame to it,
///     and advance it one step.
/// Why:
///     Machines,
///     buildings and ground fires all share one burn model,
///     so every fire in the valley burns and hurts the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Burns {
///   on(): boolean { ... }
///   rest(): number { ... }
///   feed(more: number, stay: number, rate: number, lead: boolean): void { ... }
///   step(dt: number): number { ... }
/// }
/// ```
impl Burns {
    /// What:
    ///     `on` says whether any seconds of burning are left.
    /// Why:
    ///     Callers skip a burn that is out before stepping it or reporting its harm.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// on(): boolean { return this.left > 0; }
    /// ```
    pub fn on(&self) -> bool {
        return self.left > 0.0
    }
    /// The harm still to come if nothing puts it out.
    pub fn rest(&self) -> f32 {
        return self.left * self.rate
    }
    /// More flame on it:
    /// it burns longer,
    /// up to `stay` seconds.
    fn feed(&mut self, more: f32, stay: f32, rate: f32, lead: bool) {
        if !self.on() || rate > self.rate {
            self.rate = rate;
        }
        self.left = (self.left + more).min(stay.max(self.left));
        self.lead = lead;
    }
    /// One step on.
    /// Gives back the harm it did.
    fn step(&mut self, dt: f32) -> f32 {
        let time = self.left.min(dt);
        self.left -= time;
        return time * self.rate
    }
}

/// What a flame touches.
#[derive(Clone, Copy, Debug)]
pub enum Lit {
    /// An enemy machine.
    Foe(/** Entity of the enemy machine that burns */ Entity),
    /// One of your planes.
    Plane(/** Entity of your plane that burns */ Entity),
    /// A building site.
    Site(/** Index of the building in the terrain site list */ usize),
    /// A square of ground.
    Ground(/** Spot on the ground in game units */ Vec2),
}
/// A flame touches something.
/// `more` is how much longer it burns for that,
/// in seconds.
#[derive(Message, Clone, Copy, Debug)]
pub struct Light {
    /// What the flame touched.
    pub what: Lit,
    /// How many seconds more it burns for that,
    /// in seconds.
    pub more: f32,
    /// The longest it may burn in all,
    /// in seconds.
    pub stay: f32,
    /// Harm in each second for as long as it burns,
    /// as the rules count harm.
    pub rate: f32,
    /// Set by the plane you fly,
    /// so harm and score credit it.
    pub lead: bool,
}

/// Side of a square of ground that burns as one.
pub const CELL: f32 = 4.0;
/// Squares from the left side to the right.
const WIDE: usize = 40;
/// What:
///     `HALF` is half the width of the ground grid in game units,
///     from the valley's middle to either side.
/// Why:
///     `cell` adds it to an x position to find the column,
///     and `mid` subtracts it to turn a column back into an x position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF = WIDE * CELL * 0.5;
/// ```
const HALF: f32 = WIDE as f32 * CELL * 0.5;
/// No more squares burn at once.
const MOST: usize = 320;

/// A square of ground on fire.
#[derive(Clone, Copy, Debug)]
pub struct Burning {
    /// Where the square's middle meets the ground,
    /// in game units.
    pub at: Vec3,
    /// Index of the square in the ground grid.
    cell: u32,
    /// Seconds since this square caught fire.
    pub age: f32,
    /// How many seconds it burns in all.
    pub life: f32,
    /// Trees stand here.
    pub trees: bool,
    /// What is left of the strength to light the squares around it.
    vigour: f32,
    /// The building whose walls it licks at.
    site: Option<usize>,
    /// Set alight by the plane you fly.
    lead: bool,
    /// Whether its scar on the ground has been sent already.
    charred: bool,
}
/// What:
///     The `Burning` methods say how high the flames of one burning square stand.
/// Why:
///     The height rises quickly,
///     holds,
///     and falls away before the fire dies,
///     so the drawing shows a fire and a wall only takes harm while it is high.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Burning {
///   high(): number { ... }
/// }
/// ```
impl Burning {
    /// How high the flames stand,
    /// from 0 to 1.
    pub fn high(&self) -> f32 {
        return (self.age / 0.7).min((self.life - self.age) / (self.life * 0.45)).clamp(0.0, 1.0)
    }
}

/// What:
///     `Ground` says what can happen next to one square of the ground grid:
///     it is fresh,
///     burning,
///     or spent.
/// Why:
///     Fire only spreads into fresh ground,
///     and a square that burns out or cannot catch fire becomes spent so it never burns twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ground = 'Fresh' | 'Burning' | 'Spent';
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Ground {
    /// Untouched ground that can still catch fire.
    #[default]
    Fresh,
    /// On fire now.
    Burning,
    /// Nothing left that could burn.
    Spent,
}

/// What:
///     `Blaze` is the Bevy resource that holds all fire on the ground:
///     the state of every square,
///     its heat so far,
///     the list of burning squares and the count of burnt ones.
/// Why:
///     Ground fire lives on its own after the flame is gone,
///     and any system that steps the rules can add heat or ask where the fire is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Blaze {
///   ground: Ground[]; heat: number[]; list: Burning[]; count: number;
/// }
/// ```
#[derive(Resource, Default)]
pub struct Blaze {
    /// The state of every square in the ground grid,
    /// row by row from the back of the valley.
    ground: Vec<Ground>,
    /// How close a square is to catching fire:
    /// at 1 it does.
    heat: Vec<f32>,
    /// The squares burning right now,
    /// in the order they caught fire.
    pub list: Vec<Burning>,
    /// Squares that have burnt so far.
    pub count: u32,
}
/// What:
///     The `Blaze` methods create the ground grid,
///     find a square and its middle,
///     answer where the ground burns,
///     spend ground that can never burn,
///     and warm a square until it catches fire.
/// Why:
///     Every part of the game that starts or spreads ground fire works through these methods,
///     so the grid and its list stay in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Blaze {
///   static new(terrain: Terrain): Blaze { ... }
///   cell(p: Vec2): number | undefined { ... }
///   static mid(i: number): Vec2 { ... }
///   burns(p: Vec2): boolean { ... }
///   near(p: Vec2, r: number): boolean { ... }
///   spend(p: Vec2, r: number): void { ... }
///   warm(terrain: Terrain, sites: Sites, i: number, by: number, vigour: number, lead: boolean): void { ... }
/// }
/// ```
impl Blaze {
    /// What:
    ///     `new` builds a cold ground grid for a terrain,
    ///     with every square fresh and no heat.
    /// Why:
    ///     A new run starts with no fire on the ground,
    ///     and the grid is sized to the valley's length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(terrain: Terrain): Blaze {
    ///   const n = WIDE * (Math.floor(terrain.length() / CELL) + 1);
    ///   return { ground: Array(n).fill('Fresh'), heat: Array(n).fill(0), list: [], count: 0 };
    /// }
    /// ```
    pub fn new(terrain: &Terrain) -> Self {
        let n = WIDE * ((terrain.length() / CELL) as usize + 1);
        return Blaze { ground: vec![Ground::Fresh; n], heat: vec![0.0; n], ..default() }
    }
    /// What:
    ///     `cell` gives the index of the ground square that holds a spot,
    ///     or nothing when the spot lies off the grid.
    /// Why:
    ///     Ground fire is stored by square index,
    ///     and every query or lighting of the ground first turns a spot into one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cell(p: Vec2): number | undefined {
    ///   const x = Math.floor((p.x + HALF) / CELL);
    ///   if (x < 0 || x >= WIDE || p.y < 0) return undefined;
    ///   const i = Math.floor(p.y / CELL) * WIDE + x;
    ///   return i < this.ground.length ? i : undefined;
    /// }
    /// ```
    fn cell(&self, p: Vec2) -> Option<usize> {
        let x = ((p.x + HALF) / CELL).floor();
        if !(0.0..WIDE as f32).contains(&x) || p.y < 0.0 {
            return None;
        }
        let i = (p.y / CELL) as usize * WIDE + x as usize;
        return (i < self.ground.len()).then_some(i)
    }
    /// What:
    ///     `mid` gives the middle point of a ground square in game units,
    ///     across the valley and along it.
    /// Why:
    ///     Fire takes the terrain's tinder and height at a square's middle,
    ///     and draws each fire there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static mid(i: number): Vec2 {
    ///   return Vec2((i % WIDE + 0.5) * CELL - HALF, (Math.floor(i / WIDE) + 0.5) * CELL);
    /// }
    /// ```
    fn mid(i: usize) -> Vec2 {
        return Vec2::new(((i % WIDE) as f32 + 0.5) * CELL - HALF, ((i / WIDE) as f32 + 0.5) * CELL)
    }
    /// Is the ground on fire here?
    pub fn burns(&self, p: Vec2) -> bool {
        return self.cell(p).is_some_and(|i| return self.ground[i] == Ground::Burning)
    }
    /// Is anything on fire within this distance?
    pub fn near(&self, p: Vec2, r: f32) -> bool {
        return !self.list.is_empty() && (self.burns(p) || [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].into_iter().any(|d| return self.burns(p + d * r)))
    }
    /// Ground that something else has burnt already feeds no fire.
    pub fn spend(&mut self, p: Vec2, r: f32) {
        let n = (r / CELL).ceil() as i32;
        for dy in -n..=n {
            for dx in -n..=n {
                let q = p + Vec2::new(dx as f32, dy as f32) * CELL;
                if let Some(i) = self.cell(q)
                    && self.ground[i] == Ground::Fresh
                    && Self::mid(i).distance(p) < r
                {
                    self.ground[i] = Ground::Spent;
                }
            }
        }
    }
    /// Warm a square up until it catches fire.
    fn warm(&mut self, terrain: &Terrain, sites: &Sites, i: usize, by: f32, vigour: f32, lead: bool) {
        if self.ground[i] != Ground::Fresh || self.list.len() >= MOST {
            return;
        }
        let p = Self::mid(i);
        let (tinder, trees) = terrain.tinder(p, CELL * 0.5);
        if tinder <= 0.0 {
            self.ground[i] = Ground::Spent;
            return;
        }
        // Some squares are drier than others, so no fire is round.
        let dry = 0.55 + 0.9 * rand2((i % WIDE) as i32, (i / WIDE) as i32, 909);
        self.heat[i] += by * tinder * dry;
        if self.heat[i] < 1.0 {
            return;
        }
        self.ground[i] = Ground::Burning;
        self.count += 1;
        let site = terrain.sites.iter().enumerate().position(|(k, s)| return s.kind != Built::Pad && sites.standing(k) && wall_gap(s, p) < CELL);
        self.list.push(Burning { at: p.extend(terrain.solid(p)), cell: i as u32, age: 0.0, life: if trees { t::TREE_BURNS } else { t::GRASS_BURNS } * (0.75 + 0.5 * dry), trees, vigour, site, lead, charred: false });
    }
}

/// Distance from a spot to the walls of a building.
fn wall_gap(s: &crate::world::buildings::Site, p: Vec2) -> f32 {
    let l = s.to_local(p);
    if s.kind == Built::Wall { return Vec2::new((l.x.abs() - s.r).max(0.0), (l.y.abs() - 3.0).max(0.0)).length() } else { return (l.length() - s.r * s.kind.reach().min(1.3)).max(0.0) }
}

/// What:
///     `plug` registers ground fire with a Bevy app:
///     it adds the `Light` message,
///     starts the empty `Blaze` resource,
///     and chains `spread`,
///     `catch` and `scorch` in the hit step before foe harm.
/// Why:
///     Fire must spread and catch in the same step before its harm is counted,
///     and before the foe damage system reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.addMessage(Light);
///   app.initResource(Blaze);
///   app.addSystems(FixedUpdate, chain(spread, catch, scorch), { inSet: Step.Hit, before: weapons.hurtFoes });
/// }
/// ```
pub fn plug(app: &mut App) {
    app.add_message::<Light>().init_resource::<Blaze>().add_systems(FixedUpdate, (spread, catch, scorch).chain().in_set(Step::Hit).before(super::weapons::hurt_foes));
}

/// What:
///     `forget` replaces the `Blaze` resource with a fresh grid for the current terrain,
///     and clears any `Light` messages still waiting.
/// Why:
///     A new run starts with no fire carrying over from the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forget(world: World): void {
///   world.insertResource(new Blaze(world.resource(Terrain)));
///   world.getResource(Messages<Light>)?.clear();
/// }
/// ```
pub fn forget(world: &mut World) {
    let new = Blaze::new(world.resource::<Terrain>());
    world.insert_resource(new);
    if let Some(mut m) = world.get_resource_mut::<Messages<Light>>() {
        m.clear();
    }
}

/// The fire on the ground:
/// it burns down,
/// lights what is next to it,
/// and harms what stands in it.
fn spread(time: Res<Time>, terrain: Res<Terrain>, mut sites: ResMut<Sites>, mut blaze: ResMut<Blaze>, mut foes: Query<(Entity, &mut Foe, &Body)>, mut scars: MessageWriter<Scar>) {
    if blaze.list.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let mut list = std::mem::take(&mut blaze.list);
    let mut warm: Vec<(usize, f32, f32, bool)> = Vec::new();
    for b in &mut list {
        b.age += dt;
        if !b.charred && b.age > 0.6 {
            b.charred = true;
            scars.write(Scar::Burn { at: b.at, r: CELL * 0.95, heat: 0.95 });
        }
        if let Some(i) = b.site
            && sites.standing(i)
            && b.high() > 0.5
        {
            sites.list[i].burns.feed(t::GROUND_FIRE.1, t::GROUND_FIRE.1, t::GROUND_FIRE.0, b.lead);
        }
        let lost = if b.trees { t::FIRE_TIRES.1 } else { t::FIRE_TIRES.0 };
        if b.vigour <= lost || !(0.5..b.life * 0.8).contains(&b.age) {
            continue;
        }
        let i = b.cell as i32;
        let x = i % WIDE as i32;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let to = i + dy * WIDE as i32 + dx;
            if !(0..WIDE as i32).contains(&(x + dx)) || to < 0 || to as usize >= blaze.ground.len() || blaze.ground[to as usize] != Ground::Fresh {
                continue;
            }
            // Flames lean uphill, and lick across corners more slowly.
            let rise = (terrain.solid(Blaze::mid(to as usize)) - b.at.z) / CELL;
            let far = if dx * dy == 0 { 1.0 } else { 0.6 };
            warm.push((to as usize, dt * t::FIRE_SPREADS * far * (1.0 + rise).clamp(0.4, 2.0), b.vigour - lost, b.lead));
        }
    }
    for b in list.iter().filter(|b| return b.age >= b.life) {
        blaze.ground[b.cell as usize] = Ground::Spent;
    }
    list.retain(|b| return b.age < b.life);
    blaze.list = list;
    for (i, by, vigour, lead) in warm {
        blaze.warm(&terrain, &sites, i, by, vigour, lead);
    }
    for e in in_order(foes.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, mut f, b)) = foes.get_mut(e) else { continue };
        if f.kind.grounded() && blaze.near(b.pos.truncate(), f.stats().size * 0.5) {
            f.burns.feed(t::GROUND_FIRE.1, t::GROUND_FIRE.1, t::GROUND_FIRE.0, false);
        }
    }
}

/// Whatever a flame touched catches fire,
/// or burns longer.
fn catch(mut lights: MessageReader<Light>, terrain: Res<Terrain>, mut sites: ResMut<Sites>, mut blaze: ResMut<Blaze>, mut foes: Query<&mut Foe>, mut planes: Query<&mut Plane>, up: Res<Upgrades>) {
    for l in lights.read() {
        match l.what {
            Lit::Foe(who) => {
                if let Ok(mut f) = foes.get_mut(who) {
                    f.burns.feed(l.more, l.stay, l.rate, l.lead);
                }
            }
            Lit::Plane(who) => {
                if let Ok(mut p) = planes.get_mut(who)
                    && p.safe <= 0.0
                {
                    p.burns.feed(l.more, l.stay, l.rate, false);
                }
            }
            Lit::Site(i) => {
                if sites.standing(i) {
                    sites.list[i].burns.feed(l.more, l.stay, l.rate, l.lead);
                }
            }
            Lit::Ground(p) => {
                if let Some(i) = blaze.cell(p) {
                    let sticky = up.of(planes::Kind::Cinder)[2];
                    blaze.warm(&terrain, &sites, i, l.more, t::FLAME_VIGOUR[sticky], l.lead);
                }
            }
        }
    }
}

/// The harm that fire does on every step.
fn scorch(time: Res<Time>, mut sites: ResMut<Sites>, mut foes: Query<(Entity, &mut Foe, &Body)>, mut planes: Query<(Entity, &mut Plane, &Body)>, mut hits: MessageWriter<Hit>) {
    let dt = time.delta_secs();
    for e in in_order(foes.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, mut f, _)) = foes.get_mut(e) else { continue };
        if f.burns.on() {
            let amount = f.burns.step(dt);
            hits.write(Hit::Scorch { what: Lit::Foe(e), amount, lead: f.burns.lead });
        }
    }
    for e in in_order(planes.iter().map(|(e, _, b)| return (e, b))) {
        let Ok((_, mut p, _)) = planes.get_mut(e) else { continue };
        if p.burns.on() {
            let amount = p.burns.step(dt);
            hits.write(Hit::Scorch { what: Lit::Plane(e), amount, lead: false });
        }
    }
    for i in 0..sites.list.len() {
        if !sites.list[i].burns.on() {
            continue;
        }
        if !sites.standing(i) {
            sites.list[i].burns = Burns::default();
            continue;
        }
        let burns = &mut sites.list[i].burns;
        let amount = burns.step(dt);
        hits.write(Hit::Scorch { what: Lit::Site(i), amount, lead: burns.lead });
    }
}
