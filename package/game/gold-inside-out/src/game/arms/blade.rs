//! Scythe:
//! a long blade on a jointed arm.
//! It swings in an arc in front of the plane and to both sides,
//! and cuts everything of about the same height.
//! It needs no shots.
/// Import everything the arms module shares.
/// What:
///     This brings the shared types of the arms module into scope,
///     such as `Arm`,
///     `Gunner`,
///     `Spent`,
///     `Feed`,
///     `Fx`,
///     `Hit`,
///     `Built`,
///     `Look`,
///     `Target`,
///     `Upgrades` and `t`.
/// Why:
///     The blade fills in the same `Arm` as every other weapon:
/// it reads the `Gunner` that holds it
///     and answers with what one swing has `Spent`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './mod';
/// ```
use super::*;

/// A swing under way.
/// What:
///     `struct Swing` is the state of one swing of the Scythe's blade:
///     how long ago it began,
///     which way it goes round,
///     how it is tilted and how wide and long it is,
///     and what it has cut already.
/// Why:
///     A swing lasts several game steps,
///     so its progress and the things it already hit must outlive one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Swing = {
///   age: number;
///   way: number;
///   tilt: number;
///   half: number;
///   long: number;
///   harm: number;
///   done: number[];
/// };
/// ```
#[derive(Clone, Default, Debug)]
pub struct Swing {
    /// Seconds since it began.
    /// It is over after `t::SWING_TIME`.
    pub age: f32,
    /// 1 goes from left to right.
    pub way: f32,
    /// How far up it is tilted,
    /// how far to each side it goes (both in degrees),
    /// and how long it is.
    pub tilt: f32,
    /// How far to each side of the nose the swing goes,
    /// in degrees.
    pub half: f32,
    /// How long the blade is,
    /// in units.
    pub long: f32,
    /// The harm the blade does to what it cuts.
    pub harm: f32,
    /// What it has cut already.
    pub done: Vec<u32>,
}
/// One swing of the blade.
/// What:
///     The `impl Swing` block tells where the blade points at any moment of its swing,
///     and walks one swing forward a step,
///     cutting what it crosses.
/// Why:
///     The swing's shape is the same for the plane you fly and for the enemy's copy,
///     so the curve and the arm are worked out in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Swing {
///   on(): boolean;
///   angle(age: number): number;
///   arm(nose: Vec3, angle: number): Vec3;
///   sweep(g: Gunner): void;
/// }
/// ```
impl Swing {
    /// Is a swing going on?
    /// What:
    ///     `fn on` returns true while the swing has a direction and has not reached the end of its time.
    /// Why:
    ///     A blade at rest is folded along the plane's back,
    ///     and only a swing in progress cuts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// on(): boolean {
    ///   return this.way !== 0 && this.age < SWING_TIME;
    /// }
    /// ```
    pub fn on(&self) -> bool {
        return self.way != 0.0 && self.age < t::SWING_TIME
    }
    /// Where the blade points after so long:
    /// degrees to the right of the nose.
    /// Slow at both ends.
    /// What:
    ///     `fn angle` returns the angle of the blade from the nose at `age` seconds into the swing,
    ///     following a smooth curve from one side to the other.
    /// Why:
    ///     The blade slows down at both ends of its swing,
    ///     so it does not snap into motion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// angle(age: number): number {
    ///   const f = clamp(age / SWING_TIME, 0, 1);
    ///   return this.way * this.half * (2 * f * f * (3 - 2 * f) - 1);
    /// }
    /// ```
    pub fn angle(&self, age: f32) -> f32 {
        let f = (age / t::SWING_TIME).clamp(0.0, 1.0);
        return self.way * self.half * (2.0 * f * f * (3.0 - 2.0 * f) - 1.0)
    }
    /// The direction of the blade at that angle.
    /// What:
    ///     `fn arm` returns a unit vector from the plane towards the blade's tip,
    ///     at an angle from the nose,
    ///     lifted by the swing's tilt.
    /// Why:
    ///     Both the cut and the mark it leaves need the blade's direction in the world.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm(nose: Vec3, angle: number): Vec3
    /// ```
    pub fn arm(&self, nose: Vec3, angle: f32) -> Vec3 {
        let (s, c) = (angle.to_radians().sine(), angle.to_radians().cosine());
        let right = nose.cross(Vec3::Z).normalize_or(Vec3::X);
        // The tilt lifts the blade in front and leaves it level at the sides.
        let up = self.tilt.to_radians().sine() * c.max(0.0);
        return (nose * c + right * s + Vec3::Z * up).normalize()
    }
    /// Swing on for one step,
    /// and cut what is in the way.
    /// What:
    ///     `fn sweep` moves the swing on by one step of time,
    ///     cuts every enemy the blade crossed in that step,
    ///     and then,
    ///     for your own plane only,
    ///     scrapes along any walls it passed.
    /// Why:
    ///     The blade sweeps through an arc each step,
    ///     so anything between its last angle and its new one is cut once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sweep(g: Gunner): void {
    ///   const [a, b] = [this.angle(this.age), this.angle(this.age + g.dt)];
    ///   this.age += g.dt;
    ///   const [lo, hi] = [Math.min(a, b), Math.max(a, b)];
    ///   for (const f of g.list) { ... }
    ///   ...
    /// }
    /// ```
    pub fn sweep(&mut self, g: &mut Gunner) {
        let (a, b) = (self.angle(self.age), self.angle(self.age + g.dt));
        self.age += g.dt;
        let (lo, hi) = (a.min(b), a.max(b));
        let list = g.list;
        for f in list.iter().filter(|f| return !self.done.contains(&f.id)).copied().collect::<Vec<_>>() {
            let d = f.at - g.at;
            if Self::meets(self, d, f.size, g.mid, lo, hi) {
                self.done.push(f.id);
                let at = g.at + d * (1.0 - (f.size * 0.7 / d.length().max(1.0)).min(0.8));
                g.strike(f.who, self.harm, at);
                g.fx.push(Fx::Cut { at, way: self.arm(g.mid, b).cross(Vec3::Z) * -self.way, foe: g.foe });
                g.struck = true;
            }
        }
        if g.foe {
            return;
        }
        // Walls: the blade scrapes along them.
        for k in 0..6 {
            let p = g.at + self.arm(g.mid, b) * (self.long * (0.45 + 0.11 * k as f32));
            let Some(i) = g.terrain.site_at(p.truncate()).filter(|&i| return g.sites.standing(i) && g.terrain.sites[i].kind != Built::Pad && p.z < g.terrain.surface(p.truncate())) else { continue };
            let id = super::missiles::SITES + i as u32;
            if !self.done.contains(&id) {
                self.done.push(id);
                g.struck = true;
                g.hits.push(Hit::Site { site: i, amount: self.harm * t::SWING_WALLS, at: p, way: self.arm(g.mid, b).cross(Vec3::Z) * -self.way, lead: g.lead });
                g.fx.push(Fx::Cut { at: p, way: self.arm(g.mid, b).cross(Vec3::Z) * -self.way, foe: false });
            }
        }
    }
    /// Does the blade cross something this big at `d` from the plane,
    /// between two angles?
    /// What:
    ///     `fn meets` tests whether a thing of size `size` at offset `d` from the plane lies in the slice of the swing between angles `lo` and `hi`,
    ///     and at the height the tilted blade sweeps.
    /// Why:
    ///     The blade sweeps a wedge in each step,
    ///     and a thing anywhere in that wedge is cut.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// meets(d: Vec3, size: number, nose: Vec3, lo: number, hi: number): boolean
    /// ```
    fn meets(&self, d: Vec3, size: f32, nose: Vec3, lo: f32, hi: f32) -> bool {
        let right = nose.cross(Vec3::Z).normalize_or(Vec3::X);
        let (x, y) = (d.dot(right), d.dot(nose));
        let far = (x * x + y * y).sqrt();
        if far - size > self.long || far < 1.0 {
            return false;
        }
        let angle = x.arctan2(y).to_degrees();
        let give = (size / far).min(1.0).arctan().to_degrees();
        let level = far * self.tilt.to_radians().tangent() * (y / far).max(0.0);
        // Behind the plane the angles meet again.
        let hit = |a: f32| return a + give >= lo && a - give <= hi;
        return (hit(angle) || hit(angle - 360.0) || hit(angle + 360.0)) && (d.z - level).abs() < size * 0.75 + t::SWING_THICK
    }
}

/// The weapon of the Scythe:
/// its blade on a jointed arm.
/// What:
///     `struct Blade` is a marker type with no fields,
///     one value of which stands for this weapon in the game's list of arms.
/// Why:
///     The game keeps one value of each kind of weapon,
///     and this one says the weapon is the Scythe's blade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Blade {}
/// ```
pub struct Blade;
/// The parts of the Scythe's blade that its cutting and its planning share.
/// What:
///     The `impl Blade` block looks for the place where a blade can reach a building
///     and checks whether a level swing there would meet its walls.
/// Why:
///     A building is cut only when the plane flies close to its side at the right height,
///     so both the computer's planning and the cut need to know where that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Blade {
///   export function known(l: Look, x: Target): [number, [number, number, number][] | undefined][];
///   export function scrapes(terrain: Terrain, sites: Sites, up: Upgrades, at: Vec3, long: number, want: number | undefined): boolean;
/// }
/// ```
impl Blade {
    /// What is known about getting at this building.
    /// What:
    ///     `fn known` returns the building's number and the two sides the planner already worked out,
    ///     when the target is a building whose grip is known.
    /// Why:
    ///     Working out where a plane can cut a building is slow,
    ///     so the planner keeps the answer ready for the two sides.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// known(l: Look, x: Target): [number, [number, number, number][] | undefined] | undefined {
    ///   const g = l.grip;
    ///   return g !== undefined && x.building && l.terrain.sites[g.site].pos === x.at.truncate() ? [g.site, g.sides] : undefined;
    /// }
    /// ```
    fn known(l: &Look, x: &Target) -> Option<(usize, [Option<(f32, f32, f32)>; 2])> {
        return l.grip.filter(|g| return x.building && l.terrain.sites[g.site].pos == x.at.truncate()).map(|g| return (g.site, g.sides))
    }
    /// Would a level swing from there meet the walls of a building,
    /// or of this one?
    /// What:
    ///     `fn scrapes` tests a few angles across the swing and a few distances along the blade,
    ///     and returns true when any of them is under the ground's surface inside a standing building.
    /// Why:
    ///     Buildings' walls are lower than their middle,
    ///     so the blade meets them where a sample point falls inside the site below the ground's skin.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scrapes(terrain: Terrain, sites: Sites, up: Upgrades, at: Vec3, long: number, want: number | undefined): boolean
    /// ```
    fn scrapes(terrain: &Terrain, sites: &Sites, up: &Upgrades, at: Vec3, long: f32, want: Option<usize>) -> bool {
        let half = t::SWING_HALF[up.of(Kind::Scythe)[2]].min(170.0);
        return (-7..8).any(|a| {
            let angle = (a as f32 / 7.0 * half).to_radians();
            let way = Vec2::new(angle.sine(), angle.cosine());
            return (0..6).any(|k| {
                let q = at.truncate() + way * (long * (0.45 + 0.11 * k as f32));
                return at.z < terrain.surface(q) && terrain.site_at(q).is_some_and(|i| return sites.standing(i) && want.is_none_or(|w| return w == i))
            })
        })
    }
}
/// The Scythe's blade as one of the game's weapons.
/// What:
///     `impl Arm for Blade` is a trait implementation:
///     it fills in what the `Arm` trait asks of every weapon,
///     its name,
///     its upgrades,
///     its firing and its aiming.
/// Why:
///     The game holds every weapon behind the same `Arm` trait,
///     so a plane fires its own kind without knowing which weapon that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Blade implements the Arm interface.
/// ```
impl Arm for Blade {
    /// What:
    ///     `fn name` returns the weapon's name as text fixed in the program,
    ///     which the shop shows beside the plane.
    /// Why:
    ///     The player reads the name in the shop and on the loading screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string { return 'Long blade'; }
    /// ```
    fn name(&self) -> &'static str {
        return "Long blade"
    }
    /// One line in the shop saying what the weapon does.
    fn note(&self) -> &'static str {
        return "A blade that swings around you, for what is close and as high as you"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("Longer arm", "It reaches farther and hits harder"), ("Faster swing", "Less time between two swings"), ("Wider swing", "It goes farther around, at last in a full circle")]
    }
    /// The blade uses nothing up:
    /// no shots,
    /// no fuel and no bombs.
    fn feed(&self) -> Feed {
        return Feed::Nothing
    }
    /// Starts one swing of the blade,
    /// and returns the time until it can swing again and the kick it gives the plane.
    /// What:
    ///     `fn fire` reads the aim to tilt the swing,
    ///     alternates the swing's side with the number of swings so far,
    ///     and stores the new `Swing` in the gunner's state.
    /// Why:
    ///     The blade needs no shots,
    ///     so pulling the trigger only starts a swing and pushes the plane a little the other way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [long, fast, wide] = g.level;
    ///   const aim = ...;
    ///   const way = g.barrel % 2 === 0 ? 1 : -1;
    ///   g.swing = { age: 0, way, tilt: clamp(aim.y, -g.cone, g.cone), half: SWING_HALF[wide], long: SWING_LONG[long], harm: SWING_HARM[long], done: [] };
    ///   const right = ...;
    ///   return { cool: SWING_GAP[fast], shots: 0, bombs: 0, fuel: 0, kick: scale(right, -way * SWING_KICK / g.weight) };
    /// }
    /// ```
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [long, fast, wide] = g.level;
        let aim = g.aim.map_or(Vec2::ZERO, |a| {
            let right = g.mid.cross(Vec3::Z).normalize_or(Vec3::X);
            return Vec2::new(a.dot(right), a.z.arctan2(a.truncate().length()).to_degrees())
        });
        // It swings back from where it is.
        let way = if g.barrel % 2 == 0 { 1.0 } else { -1.0 };
        g.swing = Some(Swing { age: 0.0, way, tilt: aim.y.clamp(-g.cone, g.cone), half: t::SWING_HALF[wide], long: t::SWING_LONG[long], harm: t::SWING_HARM[long], done: Vec::new() });
        // The blade goes one way, and the plane a little the other.
        let right = g.mid.cross(Vec3::Z).normalize_or(Vec3::X);
        // What: The `Spent` struct says what one swing took:
        //       the time until the next swing,
        //       no shots of the load,
        //       and a kick pushing the plane to the side the blade does not go.
        //       `..default()` keeps the other fields at zero.
        // Why:  The blade pushes the plane aside as it swings,
        //       and costs nothing but time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { cool: SWING_GAP[fast], shots: 0, bombs: 0, fuel: 0, kick: scale(right, -way * SWING_KICK / g.weight) };
        // ```
        return Spent { cool: t::SWING_GAP[fast], kick: -right * way * t::SWING_KICK / g.weight, ..default() }
    }
    /// Harm of one cut of a new blade.
    fn harm(&self) -> f32 {
        return t::SWING_HARM[0]
    }
    /// The reach of the blade for the sight line on the land:
    /// how far to each side it swings in degrees,
    /// and how long it is in units.
    fn arc(&self, up: &Upgrades) -> Option<(f32, f32)> {
        let [long, _, wide] = up.of(Kind::Scythe);
        return Some((t::SWING_HALF[wide], t::SWING_LONG[long]))
    }
    /// How far the blade can tilt up and down,
    /// in degrees:
    /// the plane turns it,
    /// but only a little.
    fn cone(&self, _: &Upgrades) -> f32 {
        return t::SCYTHE.aim.0
    }
    /// Nearest and farthest that a target may be in front,
    /// in units.
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        return (-14.0, 100.0)
    }
    /// How far in front of a still target it is best used,
    /// in units.
    fn stand(&self, _: f32) -> f32 {
        return 4.0
    }
    /// Harm in a second to something in its sights,
    /// for the computer to compare weapons.
    fn power(&self, up: &Upgrades) -> f32 {
        let [long, fast, _] = up.of(Kind::Scythe);
        return t::SWING_HARM[long] / t::SWING_GAP[fast]
    }
    /// Where to be to bring building `i` down.
    /// What:
    ///     `fn siege` returns the place beside the building where a swing can cut its walls,
    ///     or `None` while the building has no side the blade can reach.
    /// Why:
    ///     The Scythe must fly close along a building's side at the right height to cut it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// siege(l: Look, i: number): Vec2 | undefined {
    ///   const g = l.grip;
    ///   if (g === undefined || g.site !== i) return undefined;
    ///   return g.sides.some(s => s !== undefined) ? this.post(l, targetSite(l.terrain.sites[i])) : undefined;
    /// }
    /// ```
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        let g = l.grip.filter(|g| return g.site == i)?;
        return g.sides.iter().any(Option::is_some).then(|| return self.post(l, &super::super::wing::target_site(&l.terrain.sites[i])))
    }
    /// Where the plane can stand on each side of building `i` to cut its walls,
    /// and how much room there is around that height.
    /// What:
    ///     `fn grip` searches each side of the building for the place with the most room between the ground and the height where a level swing reaches the walls,
    ///     trying heights and distances from the building's middle.
    ///     Each side is `None` when no place works.
    /// Why:
    ///     The blade has to be close enough to touch the walls and high enough to clear the ground,
    ///     and the plane must have room to fly there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// grip(terrain: Terrain, sites: Sites, up: Upgrades, i: number): [number, number, number] | undefined[]
    /// ```
    fn grip(&self, terrain: &Terrain, sites: &Sites, up: &Upgrades, i: usize) -> Option<[Option<(f32, f32, f32)>; 2]> {
        let s = &terrain.sites[i];
        let long = t::SWING_LONG[up.of(Kind::Scythe)[0]];
        return Some([-1.0, 1.0].map(|side| {
            // The higher it is, the less is left of the walls; the lower and closer, the less room for the
            // wings. So: from where there is most room between the two.
            let x = |away: f32| return s.pos.x + side * away;
            let cuts = |a: f32, z: f32| return [-4.0, 0.0, 4.0].iter().all(|dy| return Self::scrapes(terrain, sites, up, Vec3::new(x(a), s.pos.y + dy, z), long, Some(i)));
            let mut best: Option<(f32, f32, f32)> = None;
            for a in (0..24).map(|k| return s.r * 0.5 + 5.0 + k as f32).filter(|&a| return x(a).abs() < t::EDGE - 2.0) {
                let low = terrain.top(x(a), s.pos.y) + super::super::think::ROOM + 1.5;
                let mut z = s.base + s.tall;
                while z > low && z - low > best.map_or(0.0, |b| return b.2) && !cuts(a, z) {
                    z -= 1.0;
                }
                if z - low > best.map_or(1.0, |b| return b.2) {
                    best = Some((a, (z + low) * 0.5, z - low));
                }
            }
            return best
        }))
    }
    /// How well a target is in the blade's reach from some place,
    /// from 0 to 1.
    /// What:
    ///     `fn bears` scores a place `q` for cutting the target `x`,
    ///     using the known grip when there is one and a plain distance estimate otherwise.
    /// Why:
    ///     The computer's planner needs a quick score without checking what is in the way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bears(l: Look, q: Vec3, x: Target): number
    /// ```
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        let [long, _, wide] = l.up.of(Kind::Scythe);
        let d = x.at - q;
        if let Some((_, g)) = Self::known(l, x) {
            let Some((away, mid, room)) = g[(d.x < 0.0) as usize] else { return 0.0 };
            let off = (d.x.abs() - away - 0.5).max(0.0) + (d.y.abs() - 4.0).max(0.0) + ((q.z - mid).abs() - room * 0.4).max(0.0);
            return (1.0 - off / 5.0).max(0.0);
        }
        let far = (d.truncate().length() - x.r * 0.7 - t::SWING_LONG[long] * 0.85).max(0.0);
        let back = if d.x.arctan2(d.y).to_degrees().abs() > t::SWING_HALF[wide] { 5.0 } else { 0.0 };
        let up = if x.building { (q.z + 1.0 - x.top - 3.0).max(0.0) + (x.low - q.z).max(0.0) } else { (d.z.abs() - x.r * 0.7 - t::SWING_THICK).max(0.0) };
        return (1.0 - (far + up + back) / 9.0).max(0.0)
    }
    /// Where the plane should be to have the target in the blade's reach.
    /// What:
    ///     `fn post` returns the place beside the target,
    ///     on the side the plane has room for,
    ///     at the height where a swing cuts it.
    /// Why:
    ///     The computer's planner asks this for every target it considers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// post(l: Look, x: Target): Vec2
    /// ```
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        if let Some((_, g)) = Self::known(l, x) {
            let side = l.side_of(x, x.r + 12.0);
            let chosen_side = if g[(side > 0.0) as usize].is_some() { side } else { -side };
            if let Some((away, mid, _)) = g[(chosen_side > 0.0) as usize] {
                return Vec2::new(x.at.x + chosen_side * away, mid);
            }
        }
        // In from the side, as high as it is. While the arm comes back: away again.
        let long = t::SWING_LONG[l.up.of(Kind::Scythe)[0]];
        let close = x.r + if l.p.cool > 0.35 && !x.building { long + 6.0 } else { (long * 0.55).max(t::PLANE_SIZE + 5.0) };
        let s = l.side_of(x, close);
        let side = x.at.x + s * close;
        let z = if x.building {
            // As high as its walls stand where the blade meets them.
            let mut z = x.top;
            while z > x.low + 6.0 && !Self::scrapes(l.terrain, l.sites, l.up, Vec3::new(side, x.at.y, z + 1.0), long, None) {
                z -= 1.5;
            }
            z
        } else {
            x.at.z
        };
        return Vec2::new(side, z)
    }
    /// Where to point the plane now to cut something worth it,
    /// if there is anything.
    /// What:
    ///     `fn pick` looks at every enemy and every building in reach,
    ///     works out where they will be half a swing from now,
    ///     and returns the direction to fly or tilt in so the swing meets one.
    /// Why:
    ///     The blade needs the target close and at about the plane's height,
    ///     so the computer checks whether a swing would meet it before flying at it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(l: Look): Vec3 | undefined
    /// ```
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let [long, _, wide] = l.up.of(Kind::Scythe);
        let s = Swing { way: 1.0, tilt: 0.0, half: t::SWING_HALF[wide], long: t::SWING_LONG[long], ..default() };
        // Half way through the swing, where will they be?
        let soon = t::SWING_TIME * 0.5;
        for f in l.foes {
            let d = f.at + f.vel * soon - l.at - l.vel() * soon;
            let up = d.z.arctan2(d.truncate().length()).to_degrees().clamp(-self.cone(l.up), self.cone(l.up));
            // A little inside its reach, to be sure.
            let swing = Swing { tilt: up, long: s.long - 2.0, ..s.clone() };
            if swing.meets(d, f.size * 0.6, Vec3::Y, -swing.half, swing.half) {
                return Some(Vec3::new(0.0, up.to_radians().cosine(), up.to_radians().sine()));
            }
        }
        for (i, site) in l.terrain.sites.iter().enumerate().filter(|(i, _)| return l.site(*i)) {
            let d = site.pos - l.at.truncate();
            let far = d.length() - site.r * 0.8;
            if far < s.long * 1.1 && d.x.arctan2(d.y).to_degrees().abs() < s.half && Self::scrapes(l.terrain, l.sites, l.up, l.at + l.vel() * soon, s.long, Some(i)) {
                return Some(Vec3::Y);
            }
        }
        return None
    }
    /// How much a spot lies in the blade's reach,
    /// from 0 to 1,
    /// for the enemy to keep away from it.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, _: f32, level: [usize; 3]) -> f32 {
        let d = at - from;
        let far = d.truncate().length();
        let long = t::SWING_LONG[level[0]] + size;
        if d.x.arctan2(d.y).to_degrees().abs() > t::SWING_HALF[level[2]] + 10.0 { return 0.0 } else { return (1.0 - (far - long) / 8.0).clamp(0.0, 1.0) * (1.0 - (d.z.abs() - size - 4.0) / 6.0).clamp(0.0, 1.0) }
    }
    /// Where an enemy armed with a blade wants to be:
    /// close on your side while it is ready to swing,
    /// and away and above while it waits for the swing to come back.
    /// What:
    ///     `fn haunt` returns a spot relative to your plane,
    ///     where the first number is to the right,
    ///     the second ahead and the third above,
    ///     in units.
    /// Why:
    ///     A blade reaches only close and at about the same height,
    ///     so the enemy comes in and then backs off.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// haunt(ready: boolean, stats: FoeStats): Vec3 | undefined {
    ///   return ready ? new Vec3(19, 5, 0) : new Vec3(42, 66, 3);
    /// }
    /// ```
    fn haunt(&self, ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        return Some(if ready { Vec3::new(19.0, 5.0, 0.0) } else { Vec3::new(42.0, 66.0, 3.0) })
    }
}
