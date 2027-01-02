//! The enemy as a brain on your side sees it,
//! and what a plane of yours should keep away from.
//!
//! What:
//!     `Seen` holds what your brain knows of one enemy machine,
//!     `seen` builds the list from the enemy machines near the screen,
//!     `bodies` turns those machines into dangers to keep away from,
//!     and `glare` scores the cost of standing where a rival's weapon reaches.
//! Why:
//!     The second plane and the bot must avoid the enemy's bodies and their guns,
//!     and they know them only by what `Seen` records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Seen = { who, id, kind, at, vel, size, hull, doomed, gold, mark, front };
//! // function seen(foes, scroll): Seen[]; function bodies(foes: Seen[]): Danger[]; function glare(...);
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/think.rs` into this file:
///     the danger `Danger` and the harm of ramming `RAM`,
///     the enemy component `Foe`,
///     its kind `FoeKind`,
///     its burns and gold,
///     the plane kind `Kind`,
///     its arm and upgrades,
///     the body `Body` and the tuning table `t`.
/// Why:
///     What your side knows of the enemy comes from the machine,
///     its body and its kind's weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as think from './index';
/// ```
use super::*;

/// Everything a brain on your side wants to know about the enemy's machines.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// The entity of the machine this record is made from.
    pub who: Entity,
    /// The arrival number of the machine's body.
    pub id: u32,
    /// What kind of enemy machine it is.
    pub kind: super::foes::FoeKind,
    /// Where the machine is now.
    pub at: Vec3,
    /// How fast the machine moves.
    pub vel: Vec3,
    /// How wide the machine is,
    /// used to keep clear of it.
    pub size: f32,
    /// What is left of its hull.
    pub hull: f32,
    /// It is on fire,
    /// and will burn up without another shot.
    pub doomed: bool,
    /// What it pays when it breaks.
    pub gold: u32,
    /// The plane it is after.
    pub mark: u32,
    /// Where a rival's weapon reaches right now,
    /// as `Foe::front` says.
    pub front: Option<(Kind, f32, f32, f32)>,
}

/// What:
///     `seen(foes, scroll)` builds the list of enemy machines near the screen,
///     in arrival order and with their kind,
///     size,
///     hull,
///     gold and front.
/// Why:
///     A brain of yours knows the enemy only through this list,
///     and it must see the same order of machines as the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seen(foes: Iterable<[Entity, Foe, Body]>, scroll: number): Seen[];
/// ```
pub fn seen<'a>(foes: impl Iterator<Item = (Entity, &'a Foe, &'a Body)>, scroll: f32) -> Vec<Seen> {
    let mut v: Vec<Seen> = foes
        .filter(|(_, f, b)| return f.hull > 0.0 && (-60.0..230.0).contains(&(b.pos.y - scroll)))
        .map(|(who, f, b)| return Seen { who, id: b.id, kind: f.kind, at: b.pos, vel: f.vel, size: f.stats().size, hull: f.hull, doomed: f.burns.rest() >= f.hull, gold: f.gold(), mark: f.mark, front: f.front() })
        .collect();
    v.sort_unstable_by_key(|x| return x.id);
    return v
}

/// Machines that a plane of yours should keep away from.
/// What flies at it is in `Ahead`.
pub fn bodies(foes: &[Seen]) -> Vec<Danger> {
    /// What:
    ///     `use super::foes::FoeKind;` brings the enum of enemy kinds into this function's scope.
    /// Why:
    ///     The match on a machine's kind and the skip of a mine and a seeker name its variants.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { FoeKind } from '../foes';
    /// ```
    use super::foes::FoeKind;
    let mut v = Vec::new();
    for f in foes {
        let (room, harm) = match f.kind {
            FoeKind::Mine => (Vec3::splat(t::MINE_NEAR + 3.0), t::MINE.shot_damage),
            FoeKind::Seeker => continue,
            k => (Vec3::splat(k.stats().size * k.stats().hit * 0.62 + t::PLANE_SIZE * 0.42 + 4.0), RAM),
        };
        // Past a mine there is always room, as long as it is not too close: nobody waits for them to go away.
        v.push(Danger { at: f.at, vel: f.vel, room, harm, body: true, shy: if f.kind == FoeKind::Mine { t::MINE_SHY } else { 0.5 } });
        if let FoeKind::Rival(k) = f.kind {
            if let Some((_, long)) = k.arm().arc(&super::Upgrades::default()) {
                // A blade: stay out of its reach, or above or below it.
                v.push(Danger { at: f.at, vel: f.vel, room: Vec3::new(long + 4.0, long + 4.0, 11.0), harm: f.kind.stats().shot_damage, body: true, shy: 0.5 });
            }
        }
    }
    return v
}

/// Cost of being where a rival's weapon reaches.
pub fn glare(foes: &[Seen], p: Vec3) -> f32 {
    let mut sum = 0.0;
    for f in foes {
        if let Some((kind, yaw, cone, reach)) = f.front {
            // As seen from its seat.
            let d = Quat::from_rotation_z(-yaw) * (p - f.at);
            let near = (1.0 - (d.length() - reach) / 9.0).clamp(0.0, 1.0);
            if near > 0.0 {
                sum += kind.arm().covers(Vec3::ZERO, d, t::PLANE_SIZE * 0.7, cone, [0; 3]) * near * 1.6;
            }
        }
    }
    return sum
}
