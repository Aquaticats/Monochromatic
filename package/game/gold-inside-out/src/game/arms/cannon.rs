//! Longbow:
//! one big cannon.
//! It loads for a long time,
//! and its shell goes through everything in line.
/// Import everything the arms module shares.
/// What:
///     This brings the shared types of the arms module into scope,
///     such as `Arm`,
///     `Gunner`,
///     `Spent`,
///     `Feed`,
///     `Sort`,
///     `Fx`,
///     `Look`,
///     `Target`,
///     `Upgrades` and `t`.
/// Why:
///     The cannon is one `Arm` among the others,
/// and its shell is a `Sort` that does not stop at the first hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './mod';
/// ```
use super::*;

/// The weapon of the Longbow:
/// its one long gun.
/// What:
///     `struct Cannon` is a marker type with no fields,
///     one value of which stands for this weapon in the game's list of arms.
/// Why:
///     The game keeps one value of each kind of weapon,
///     and this one says the weapon is the Longbow's cannon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Cannon {}
/// ```
pub struct Cannon;
/// The parts of the Longbow's cannon that its firing and its planning share.
/// What:
///     The `impl Cannon` block holds the place where the shell leaves the plane,
///     and the search for what a shell on a given way would pass through.
/// Why:
///     The shot the gun fires and the computer's choice of where to point it must agree on both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Cannon {
///   export function muzzleOf(turn: Quat, at: Vec3): Vec3;
///   export function through(l: Look, gun: Gun, way: Vec3, damage: number, keep: number): number;
/// }
/// ```
impl Cannon {
    /// Where the shell leaves the plane:
    /// a little below its nose,
    /// as a share of the plane's size from its middle.
    /// What:
    ///     `fn muzzle_of` returns a point in the world,
    ///     the plane's position `at` plus its rotation `turn` applied to an offset in the plane's own axes.
    /// Why:
    ///     The shell starts where the gun stands,
    ///     not at the middle of the plane.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function muzzleOf(turn: Quat, at: Vec3): Vec3 {
    ///   return at + rotate(turn, new Vec3(0, 0.97, -0.065).scale(PLANE_SIZE));
    /// }
    /// ```
    fn muzzle_of(turn: Quat, at: Vec3) -> Vec3 {
        return at + turn * (Vec3::new(0.0, 0.97, -0.065) * t::PLANE_SIZE)
    }
    /// Everything that a shell fired this way would go through,
    /// and what that is worth:
    /// the harm that counts,
    /// times how much each thing matters.
    /// The shell loses force with each.
    /// What:
    ///     `fn through` walks the shell's way in steps of four units,
    ///     notes every building and every enemy the shell would meet,
    ///     and sums what hitting them is worth.
    /// Why:
    ///     The computer picks the way that does the most harm with one shell,
    ///     which for a gun that goes through things means counting what stands in line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function through(l: Look, gun: Gun, way: Vec3, damage: number, keep: number): number
    /// ```
    fn through(l: &Look, gun: &Gun, way: Vec3, damage: f32, keep: f32) -> f32 {
        let vel = way * gun.speed + gun.own;
        let speed = vel.length();
        // How far it gets, and the walls on its way.
        let (mut far, mut last) = (0.0, usize::MAX);
        let mut met: Vec<(f32, f32, f32)> = Vec::new();
        while far < gun.range {
            far += 4.0;
            let p = gun.at + vel / speed * far;
            if p.z > l.terrain.surface(p.truncate()) {
                continue;
            }
            match l.terrain.site_at(p.truncate()) {
                Some(i) if l.sites.standing(i) && l.terrain.sites[i].kind != Built::Pad && p.z > l.terrain.sites[i].base + 1.0 => {
                    if i != last {
                        last = i;
                        met.push((far, l.sites.list[i].hull - l.sites.list[i].burns.rest(), if l.site(i) { l.wants(i) * 0.8 } else { 0.0 }));
                    }
                }
                _ => break,
            }
        }
        for f in l.foes.iter().filter(|f| return !f.doomed) {
            let time = f.at.distance(gun.at) / gun.speed;
            if time * speed > far {
                continue;
            }
            // Where it will be then, and how far it can slip away until then. Only a sure hit counts.
            let st = f.kind.stats();
            let slip = 0.5 * st.speed / st.lag.max(0.1) * time * time * 0.2;
            let off = (f.at + f.vel * time - gun.at - vel * time).cross(way).length();
            if (f.at - gun.at).dot(way) > 4.0 && off + slip < f.size * 0.92 {
                met.push((time * speed, f.hull - l.coming(f.at, f.vel, f.size), value(f)));
            }
        }
        met.sort_by(|a, b| return a.0.total_cmp(&b.0));
        let (mut force, mut sum) = (damage, 0.0);
        for (_, hull, worth) in met {
            if hull > 0.0 {
                // To finish something counts more than to scratch it.
                sum += worth * if force >= hull { 1.0 } else { 0.62 * force / hull };
            }
            force *= keep;
        }
        return sum
    }
}
/// The Longbow as one of the game's weapons.
/// What:
///     `impl Arm for Cannon` is a trait implementation:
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
/// // Cannon implements the Arm interface.
/// ```
impl Arm for Cannon {
    /// What:
    ///     `fn name` returns the weapon's name as text fixed in the program,
    ///     which the shop shows beside the plane.
    /// Why:
    ///     The player reads the name in the shop and on the loading screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string { return 'Long gun'; }
    /// ```
    fn name(&self) -> &'static str {
        return "Long gun"
    }
    /// One line in the shop saying what the weapon does.
    fn note(&self) -> &'static str {
        return "One heavy shell at a time, and it goes through everything in line"
    }
    /// The names of the three upgrades and what each changes.
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        return [("Harder core", "The shell keeps more of its force behind each thing it pierces"), ("Bigger shell", "More harm, and a harder kick"), ("Faster loading", "Less time between two shells")]
    }
    /// The order in which the computer buys the upgrades:
    /// faster loading first,
    /// then the bigger shell,
    /// then the harder core.
    fn order(&self) -> [u8; 3] {
        return [2, 1, 0]
    }
    /// Fires the one big shell.
    /// What:
    ///     `fn fire` sends one shell from the muzzle along the way the gun points,
    ///     with the upgrades applied to its damage and its kick,
    ///     and returns the time until the next shell.
    /// Why:
    ///     The shell goes through what it meets,
    ///     so its damage and its force behind each hit are set here rather than per hit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fire(g: Gunner): Spent {
    ///   const [hard, big, fast] = g.level;
    ///   const from = Cannon.muzzleOf(g.turn, g.at);
    ///   const way = new Gun(...).point(g.aim, g.list);
    ///   g.shoot(from, scale(way, SLUG_SPEED), { kind: 'Slug', keep: SLUG_KEEP[hard], big, met: [0, 0] }, SLUG_DAMAGE[big], SLUG_RANGE / SLUG_SPEED, 0);
    ///   ...
    ///   return { cool: SLUG_GAP[fast], shots: 1, kick: scale(way, -SLUG_KICK * (1 + 0.12 * big) / g.weight), bombs: 0, fuel: 0 };
    /// }
    /// ```
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [hard, big, fast] = g.level;
        let from = Self::muzzle_of(g.turn, g.at);
        let way = Gun { at: from, own: g.vel, speed: t::SLUG_SPEED, drop: 0.0, drag: 0.0, range: t::SLUG_RANGE, mid: g.mid, half: g.cone }.point(g.aim, g.list);
        g.shoot(from, way * t::SLUG_SPEED, Sort::Slug { keep: t::SLUG_KEEP[hard], big: big as u8, met: [0; 2] }, t::SLUG_DAMAGE[big], t::SLUG_RANGE / t::SLUG_SPEED, 0.0);
        g.fx.push(Fx::Cannon { at: from, way, vel: g.vel, big: 1.0 + big as f32 * 0.22, foe: g.foe });
        // Seven hundred kilos of gun jump back, and the plane with them.
        return Spent { cool: t::SLUG_GAP[fast], shots: 1, kick: -way * t::SLUG_KICK * (1.0 + 0.12 * big as f32) / g.weight, ..default() }
    }
    /// Where the shell starts,
    /// for anything that judges what the cannon can hit.
    fn muzzle(&self, turn: Quat, at: Vec3) -> Vec3 {
        return Self::muzzle_of(turn, at)
    }
    /// Harm of one shot of a new weapon.
    fn harm(&self) -> f32 {
        return t::SLUG_DAMAGE[0]
    }
    /// How far from the nose the gun can turn,
    /// in degrees:
    /// only a little,
    /// so the plane has to point at the target.
    fn cone(&self, _: &Upgrades) -> f32 {
        return t::LONGBOW.aim.0
    }
    /// Speed,
    /// drop and range of the shell,
    /// to show where it arrives on the land.
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        return Some((t::SLUG_SPEED, 0.0, t::SLUG_RANGE))
    }
    /// Nearest and farthest that a target may be in front,
    /// in units.
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        return (10.0, 205.0)
    }
    /// Harm in a second to something in its sights,
    /// for the computer to compare weapons.
    fn power(&self, up: &Upgrades) -> f32 {
        let [_, big, fast] = up.of(Kind::Longbow);
        return t::SLUG_DAMAGE[big] / t::SLUG_GAP[fast]
    }
    /// Where the plane should be to have the target in its sights:
    /// in front of it,
    /// near its line.
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        return line_up(l.at, x, self.cone(l.up))
    }
    /// Where to point the gun now to hit something worth it,
    /// if there is anything.
    /// What:
    ///     `fn pick` waits until the cannon is loaded,
    ///     gathers a way to each enemy and building the shell could reach,
    ///     and tries each one through `through`,
    ///     keeping the way worth most.
    /// Why:
    ///     Loading takes a second or more,
    ///     so the computer decides where to point only when it can fire.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pick(l: Look): Vec3 | undefined {
    ///   if (!l.p.gun_ready()) return undefined;
    ///   const [hard, big] = l.up.of(Kind.Longbow);
    ///   const gun = ...;
    ///   const ways = [...];
    ///   let best = [l.thrifty ? 0.9 : 0.42, undefined];
    ///   for (const w of ways) {
    ///     const sum = Cannon.through(l, gun, w, SLUG_DAMAGE[big], SLUG_KEEP[hard]);
    ///     if (sum > best[0]) best = [sum, w];
    ///   }
    ///   return best[1];
    /// }
    /// ```
    fn pick(&self, l: &Look) -> Option<Vec3> {
        // Loading takes long: think about where to point it only when it is loaded.
        if !l.p.gun_ready() {
            return None;
        }
        let [hard, big, _] = l.up.of(Kind::Longbow);
        let gun = Gun { at: Self::muzzle_of(l.p.turn(), l.at), ..l.gun(t::SLUG_SPEED, 0.0, t::SLUG_RANGE, self.cone(l.up)) };
        let mut ways: Vec<Vec3> = l.foes.iter().filter(|f| return f.at.y > l.at.y + 4.0 && !f.doomed && !matches!(f.kind, FoeKind::Mine)).map(|f| return gun.lead(f.at, f.vel).0).filter(|w| return gun.reaches(*w)).collect();
        for i in (0..l.terrain.sites.len()).filter(|&i| return (0.0..t::SLUG_RANGE).contains(&(l.terrain.sites[i].pos.y - l.at.y)) && l.site(i)) {
            ways.extend(gun.at_site(l.terrain, l.sites, i).map(|x| return x.0));
        }
        // What: `best` is a pair of the best worth so far and its way,
        //       the way being `None` until something is worth the lower bound.
        // Why:  The lower bound keeps the computer from spending a slow shell on a poor shot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let best: [number, Vec3?] = [l.thrifty ? 0.9 : 0.42, undefined];
        // ```
        let mut best = (if l.thrifty { 0.9 } else { 0.42 }, None);
        for w in ways {
            let sum = Self::through(l, &gun, w, t::SLUG_DAMAGE[big], t::SLUG_KEEP[hard]);
            if sum > best.0 {
                best = (sum, Some(w));
            }
        }
        // What: The tail of the function is its return value,
        //       and `best.1` is the way half of the pair.
        // Why:  `None` tells the caller there is nothing worth shooting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return best[1];
        // ```
        return best.1
    }
    /// How much a spot lies in the cannon's reach,
    /// from 0 to 1,
    /// for the enemy to keep away from it.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        return cover(at - from, t::SLUG_RANGE, size, cone)
    }
}
