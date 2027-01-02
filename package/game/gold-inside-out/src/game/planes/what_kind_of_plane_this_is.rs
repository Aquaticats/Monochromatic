//! The kinds of your plane,
//! their numbers,
//! and whether one plane is flying,
//! parked or lost.
//!
//! What:
//!     The enum `Kind` names the eight planes you can buy,
//!     `MOST_KINDS` and `KINDS` count them and list them in shop order,
//!     and the enum `Status` says whether a plane flies,
//!     stands on a pad or is lost.
//! Why:
//!     Every plane's numbers,
//!     weapon and name come from its kind,
//!     and the shop and the rules must agree on the list and order of kinds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Kind = 'Kestrel' | 'Tempest' | ...; const MOST_KINDS = 8; const KINDS = [...]; type Status = ...;
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/planes.rs` into this file:
///     the tuning table `t` and the record `Craft`,
///     the arms `Arm`,
///     `Bolts`,
///     `Lightning`,
///     `Flames`,
///     `Bombs`,
///     `Cannon`,
///     `Blade`,
///     `SideGuns`,
///     `Missiles`,
///     and the Bevy `Component` and `Resource` names.
/// Why:
///     A kind's numbers and weapon are those shared records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from './index';
/// ```
use super::*;

/// What:
///     `enum Kind` names the eight planes you can buy and fly,
///     one variant for each weapon it carries.
/// Why:
///     A plane's numbers,
///     its weapon and its name all come from its kind,
///     and the shop lists the same kinds in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = 'Kestrel' | 'Tempest' | 'Cinder' | 'Anvil' | 'Longbow' | 'Scythe' | 'Broadside' | 'Falcon';
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Twin guns.
    Kestrel,
    /// Lightning that jumps from enemy to enemy.
    Tempest,
    /// A flamethrower that burns the engine's fuel.
    Cinder,
    /// No gun,
    /// but the most and the heaviest bombs.
    Anvil,
    /// One big cannon,
    /// whose shell goes through everything in line.
    Longbow,
    /// A long blade that swings around it.
    Scythe,
    /// Rows of guns on both sides.
    Broadside,
    /// A few heavy missiles that follow their target.
    Falcon,
}

/// How many kinds of plane there are,
/// the length the game's arrays count on.
/// It is the length of `KINDS`.
/// The siblings `u32` and `u64` were not taken
/// because it is used as an array length and an index.
pub const MOST_KINDS: usize = 8;

/// Every kind there is,
/// in the order of the shop.
pub const KINDS: [Kind; 8] = [Kind::Kestrel, Kind::Tempest, Kind::Cinder, Kind::Anvil, Kind::Longbow, Kind::Scythe, Kind::Broadside, Kind::Falcon];

/// What:
///     The `impl Kind` block gives a plane kind its tuning numbers,
///     its weapon,
///     its name,
///     whether the enemy copies it,
///     and its place in the shop list.
/// Why:
///     Every rule that treats one kind differently asks this one impl.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Kind.prototype.craft(), .arm(), .name(), .copied(), .number()
/// ```
impl Kind {
    /// Its numbers.
    pub fn craft(self) -> &'static Craft {
        match self {
            Kind::Kestrel => &t::KESTREL,
            Kind::Tempest => &t::TEMPEST,
            Kind::Cinder => &t::CINDER,
            Kind::Anvil => &t::ANVIL,
            Kind::Longbow => &t::LONGBOW,
            Kind::Scythe => &t::SCYTHE,
            Kind::Broadside => &t::BROADSIDE,
            Kind::Falcon => &t::FALCON,
        }
    }
    /// How its weapon works.
    pub fn arm(self) -> &'static dyn Arm {
        match self {
            Kind::Kestrel => &super::arms::Bolts,
            Kind::Tempest => &super::arms::Lightning,
            Kind::Cinder => &super::arms::Flames,
            Kind::Anvil => &super::arms::Bombs,
            Kind::Longbow => &super::arms::Cannon,
            Kind::Scythe => &super::arms::Blade,
            Kind::Broadside => &super::arms::SideGuns,
            Kind::Falcon => &super::arms::Missiles,
        }
    }
    /// What:
    ///     `name` returns the name of this plane kind from its tuning numbers.
    /// Why:
    ///     Messages and the shop show the plane's name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(self: Kind): string;
    /// ```
    pub fn name(self) -> &'static str {
        self.craft().name
    }
    /// The enemy flies its own copies of these.
    /// It has no Kestrel,
    /// and no Anvil:
    /// a bomber would have
    /// to fly right above you to hit you,
    /// and you could not see your own plane under it.
    pub fn copied(self) -> bool {
        !matches!(self, Kind::Kestrel | Kind::Anvil)
    }
    /// What:
    ///     `number` returns this kind's index in `KINDS`,
    ///     from 0 to `MOST_KINDS` minus one.
    /// Why:
    ///     Upgrades and stock count by that index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function number(self: Kind): number;
    /// ```
    pub fn number(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap()
    }
}

/// What:
///     `enum Status` says whether one plane is in the air,
///     standing on a pad or gone.
/// Why:
///     The rules move,
///     fuel and land a plane only while it flies,
///     and a lost plane is buried and its kind marked lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Status = { type: 'Flying' } | { type: 'Parked'; pad: number } | { type: 'Lost' };
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// In the air and flying on its stick.
    Flying,
    /// On the pad with this number in the level's list.
    Parked(/** The building site index of the pad it stands on. */usize),
    /// Gone for good and about to be buried.
    Lost,
}
