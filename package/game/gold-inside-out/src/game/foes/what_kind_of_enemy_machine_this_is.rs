//! What kind of enemy machine this is and what one machine carries.
//!
//! What:
//!     The enum `FoeKind` names every kind of enemy machine,
//!     and the component `Foe` holds the state of one machine in the valley.
//! Why:
//!     Every machine's rules branch on its kind,
//!     and all of its moving state must outlive one step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type FoeKind = ...; type Foe = { kind, hull, cool, ... };
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/foes.rs` into this file:
///     the tuning table `t` and the record `FoeStats`,
///     the plane `Kind`,
///     the burns of a fire `Burns` and the swing of a blade `Swing`,
///     and the Bevy names `Component`,
///     `Entity`,
///     `Vec2`,
///     `Vec3` and `Quat`.
/// Why:
///     A machine is made of those pieces and its numbers come from the tuning table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as foes from './index';
/// ```
use super::*;

/// What:
///     `enum FoeKind` names every kind of enemy machine in the valley,
///     one variant for each shape that fights.
/// Why:
///     The one step of a machine and its stats table branch on its kind,
///     and a kind that sits on a building carries its building's index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoeKind =
///   | { type: 'Crystal'; site: number }
///   | { type: 'Tank' }
///   | ...;
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FoeKind {
    /// Floats on top of a spire.
    Crystal { /** Which building of the level it floats on. */site: usize },
    /// A gun on tracks that drives the roads and hides to load.
    Tank,
    /// Keeps to the river.
    Boat,
    /// A flyer with a gun fixed to its nose.
    Wraith,
    /// A flyer that fires a fan of shots and skims the valley.
    Scarab,
    /// A floating mine that drifts at the plane it notices.
    Mine,
    /// Sits on top of an obelisk.
    Prism { /** Which building of the level it sits on. */site: usize },
    /// A walking machine that lobs high shells over cover.
    Golem,
    /// A flyer that sweeps across and drops seekers.
    Manta,
    /// Dropped by a manta.
    Seeker,
    /// Their copy of one of your planes,
    /// with the same weapon.
    Rival(/** What kind of your plane it copies. */Kind),
}

/// What:
///     The `impl FoeKind` block reads a kind's numbers and name,
///     and says whether it stands on the ground,
///     fires,
///     moves or flies.
/// Why:
///     Every machine asks its kind those questions before it acts,
///     so the answers live beside the list of kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // FoeKind.prototype.stats(), .name(), .grounded(), .fires(), .moves(), .flies()
/// ```
impl FoeKind {
    /// What:
    ///     `stats` returns the tuning record of this kind's numbers from the table `t`.
    /// Why:
    ///     The rules read hull,
    ///     speed,
    ///     cone,
    ///     range and damage from one record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stats(self: FoeKind): FoeStats;
    /// ```
    pub fn stats(&self) -> &'static FoeStats {
        match self {
            FoeKind::Crystal { .. } => return &t::CRYSTAL,
            FoeKind::Tank => return &t::TANK,
            FoeKind::Boat => return &t::BOAT,
            FoeKind::Wraith => return &t::WRAITH,
            FoeKind::Scarab => return &t::SCARAB,
            FoeKind::Mine => return &t::MINE,
            FoeKind::Prism { .. } => return &t::PRISM,
            FoeKind::Golem => return &t::GOLEM,
            FoeKind::Manta => return &t::MANTA,
            FoeKind::Seeker => return &t::SEEKER,
            FoeKind::Rival(k) => return t::rival(*k),
        }
    }
    /// What:
    ///     `name` returns the word for this kind that the screen shows the player.
    /// Why:
    ///     A lost plane's message names the machine that got it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(self: FoeKind): string;
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            FoeKind::Crystal { .. } => return "crystal",
            FoeKind::Tank => return "tank",
            FoeKind::Boat => return "gunboat",
            FoeKind::Wraith => return "wraith",
            FoeKind::Scarab => return "scarab",
            FoeKind::Mine => return "mine",
            FoeKind::Prism { .. } => return "prism",
            FoeKind::Golem => return "golem",
            FoeKind::Manta => return "manta",
            FoeKind::Seeker => return "seeker",
            FoeKind::Rival(k) => match k {
                Kind::Cinder => return "rival Cinder",
                Kind::Longbow => return "rival Longbow",
                Kind::Scythe => return "rival Scythe",
                Kind::Broadside => return "rival Broadside",
                Kind::Falcon => return "rival Falcon",
                _ => return "rival Tempest",
            },
        }
    }
    /// Stands or drives on the ground or the water.
    pub fn grounded(&self) -> bool {
        return matches!(self, FoeKind::Tank | FoeKind::Boat | FoeKind::Golem)
    }
    /// Has a gun of its own and stays in its place.
    pub fn fires(&self) -> bool {
        return !matches!(self, FoeKind::Mine | FoeKind::Seeker)
    }
    /// Comes for you,
    /// and does not stay where it was built.
    pub fn moves(&self) -> bool {
        return !matches!(self, FoeKind::Crystal { .. } | FoeKind::Prism { .. } | FoeKind::Seeker)
    }
    /// What:
    ///     `flies` says whether this kind moves through the air rather than over the ground.
    /// Why:
    ///     A flyer hunts your planes while a ground machine only drives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function flies(self: FoeKind): boolean;
    /// ```
    pub fn flies(&self) -> bool {
        return matches!(self, FoeKind::Wraith | FoeKind::Scarab | FoeKind::Manta | FoeKind::Rival(_))
    }
}

/// What:
///     `struct Foe` is the component of one enemy machine:
///     its kind,
///     hull,
///     loading,
///     movement,
///     aim,
///     its mark and the place it is going.
/// Why:
///     A machine's state must live across the game's steps,
///     and the one step of every machine changes it in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Foe = { kind, hull, flash, cool, burst, volleys, age, vel, yaw, lean, aim, mark, goal, side, charge, maker, number, burns, swing, rest, stale };
/// ```
#[derive(Component, Clone, Debug)]
pub struct Foe {
    /// What kind of machine it is.
    pub kind: FoeKind,
    /// What is left of its hull before it breaks.
    pub hull: f32,
    /// How bright its last hit still flashes,
    /// from 1 down to 0.
    pub flash: f32,
    /// Time until it is loaded,
    /// and shots left in this load.
    pub cool: f32,
    /// How many shots are left in the burst it is firing.
    pub burst: u32,
    /// Loads fired so far.
    pub volleys: u32,
    /// Seconds since it came into being.
    pub age: f32,
    /// How fast it moves through the valley.
    pub vel: Vec3,
    /// Which way it points,
    /// and where its gun points.
    pub yaw: f32,
    /// How far it leans round and up,
    /// in radians.
    pub lean: Vec2,
    /// Which way its gun aims.
    pub aim: Vec3,
    /// The plane it is after,
    /// by its number.
    /// 0 for none.
    pub mark: u32,
    /// Where it is going.
    pub goal: Vec2,
    /// The side it comes from.
    pub side: f32,
    /// How long a prism has been charging.
    pub charge: f32,
    /// The factory that built it,
    /// by its place in the list of buildings.
    pub maker: Option<usize>,
    /// The number a factory stamped on it.
    /// 0 for what stood in the valley from the start.
    pub number: u32,
    /// The fire on it,
    /// which burns its hull down over time.
    pub burns: super::blaze::Burns,
    /// For a Scythe:
    /// its blade.
    pub swing: super::arms::Swing,
    /// Seconds until the alarm reaches a flyer that stands in the valley,
    /// and it sets out.
    pub rest: f32,
    /// How long a loaded rival has been close to you without a shot.
    pub stale: f32,
}

/// What:
///     The `impl Foe` block makes a fresh machine of a kind,
///     reads its stats and its gold,
///     and gives its nose,
///     its turn and its loaded share.
/// Why:
///     The spawning code and the one step of every machine need one place to build and read a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Foe.prototype.new(kind), .stats(), .gold(), .nose(), .turn(), .front(), .loaded()
/// ```
impl Foe {
    /// What:
    ///     `new(kind)` builds a machine of `kind` at full hull,
    ///     empty of loading and motion,
    ///     with every other field at its start value.
    /// Why:
    ///     The valley and its factories create every machine through one constructor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFoe(kind: FoeKind): Foe;
    /// ```
    pub fn new(kind: FoeKind) -> Self {
        let st = kind.stats();
        return Foe { kind, hull: st.hull, flash: 0.0, cool: 0.0, burst: 0, volleys: 0, age: 0.0, vel: Vec3::ZERO, yaw: 0.0, lean: Vec2::ZERO, aim: -Vec3::Y, mark: 0, goal: Vec2::ZERO, side: 1.0, charge: 0.0, maker: None, number: 0, burns: default(), swing: default(), rest: 0.0, stale: 0.0 }
    }
    /// What:
    ///     `stats` returns the tuning record of this machine's kind.
    /// Why:
    ///     The step reads its speed,
    ///     range and damage from its kind's record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stats(self: Foe): FoeStats;
    /// ```
    pub fn stats(&self) -> &'static FoeStats {
        return self.kind.stats()
    }
    /// What it pays when it breaks:
    /// mass-produced machines pay nothing.
    pub fn gold(&self) -> u32 {
        if self.number == 0 { return t::foe_gold(self.kind) } else { return 0 }
    }
    /// Which way its body points.
    pub fn nose(&self) -> Vec3 {
        let flat = Vec3::new(-self.yaw.sine(), self.yaw.cosine(), 0.0);
        // A rival lifts its nose to point it at you.
        if matches!(self.kind, FoeKind::Rival(_)) { return flat * self.lean.x.cosine() + Vec3::Z * self.lean.x.sine() } else { return flat }
    }
    /// How a plane lies in the air.
    pub fn turn(&self) -> Quat {
        return Quat::from_rotation_z(self.yaw) * Quat::from_rotation_x(self.lean.x) * Quat::from_rotation_y(self.lean.y)
    }
    /// Where a rival's weapon reaches while it is loaded or firing:
    /// whose weapon it is,
    /// which way the
    /// plane looks,
    /// how far the weapon turns in degrees,
    /// and how far it reaches.
    /// Your pilots keep out
    /// of there.
    pub fn front(&self) -> Option<(Kind, f32, f32, f32)> {
        let st = self.stats();
        let FoeKind::Rival(k) = self.kind else { return None };
        return (self.burst > 0 || self.cool < 0.8).then_some((k, self.yaw, st.cone, st.range))
    }
    /// How far loading has come,
    /// 0 to 1.
    pub fn loaded(&self) -> f32 {
        let gap = self.stats().gap;
        if gap <= 0.0 { return 0.0 } else { return 1.0 - (self.cool / gap).clamp(0.0, 1.0) }
    }
}
