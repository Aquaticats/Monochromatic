//! The names of every picture baked into the sheets and of every shape enemy fire takes.
//!
//! What:
//!     `Pic` lists each baked picture in sheet order,
//!     `ALL` lists all of them again in the same order for table lookups by number,
//!     and `Fired` lists the shapes the shader knows for enemy shots.
//! Why:
//!     The sprite quad list,
//!     the shader tables and the icon cutter all index pictures by these numbers,
//!     so the order and the names must live in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Enums naming each baked picture and each enemy-fire shape, in shader order.
//! ```

/// What:
///     `pictures` is the generated table of every baked picture's size,
///     sheet size and position.
/// Why:
///     `ALL` is typed with `pictures::PICTURES.len()` so it always has one entry per picture in the table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pictures from '../pictures.ts';
/// ```
use crate::render::pictures;

/// The pictures in the baked sheets,
/// in sheet order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Pic {
    /// The Kestrel plane in your paint,
    /// drawn from behind.
    Kestrel,
    /// The Tempest plane in your paint,
    /// drawn from behind.
    Tempest,
    /// The Cinder plane in your paint,
    /// drawn from behind.
    Cinder,
    /// The Anvil plane in your paint,
    /// drawn from behind.
    Anvil,
    /// The Longbow plane in your paint,
    /// drawn from behind.
    Longbow,
    /// The Scythe plane in your paint,
    /// drawn from behind.
    Scythe,
    /// The Broadside plane in your paint,
    /// drawn from behind.
    Broadside,
    /// The Falcon plane in your paint,
    /// drawn from behind.
    Falcon,
    /// The Wraith enemy machine.
    Wraith,
    /// The Scarab enemy machine.
    Scarab,
    /// The Crawler enemy machine.
    Crawler,
    /// The Cannon enemy machine.
    Cannon,
    /// The Gunboat enemy machine.
    Gunboat,
    /// A floating mine.
    Mine,
    /// A crystal growth.
    Crystal,
    /// A rock on the ground.
    Rock,
    /// A coin from the shop.
    Coin,
    /// The Prism enemy machine.
    Prism,
    /// The Golem enemy machine.
    Golem,
    /// The Manta enemy machine.
    Manta,
    /// The Seeker enemy machine.
    Seeker,
    // The enemy's copies of your planes, drawn from every side it can be seen from.
    /// The enemy's copy of your Tempest,
    /// drawn from every side it can be seen from.
    RivalTempest,
    /// The enemy's copy of your Cinder,
    /// drawn from every side it can be seen from.
    RivalCinder,
    /// The enemy's copy of your Longbow,
    /// drawn from every side it can be seen from.
    RivalLongbow,
    /// The enemy's copy of your Scythe,
    /// drawn from every side it can be seen from.
    RivalScythe,
    /// The enemy's copy of your Broadside,
    /// drawn from every side it can be seen from.
    RivalBroadside,
    /// The enemy's copy of your Falcon,
    /// drawn from every side it can be seen from.
    RivalFalcon,
    /// In the air:
    /// a missile,
    /// or in other colours a heavy bomb.
    /// And the blade of a Scythe.
    Missile,
    /// The blade of a Scythe,
    /// drawn as a sweeping arc of light.
    Blade,
}

/// All of them,
/// in the same order.
pub const ALL: [Pic; pictures::PICTURES.len()] = [
    Pic::Kestrel, Pic::Tempest, Pic::Cinder, Pic::Anvil, Pic::Longbow, Pic::Scythe, Pic::Broadside, Pic::Falcon, Pic::Wraith, Pic::Scarab, Pic::Crawler, Pic::Cannon, Pic::Gunboat, Pic::Mine, Pic::Crystal, Pic::Rock, Pic::Coin, Pic::Prism, Pic::Golem, Pic::Manta, Pic::Seeker,
    Pic::RivalTempest, Pic::RivalCinder, Pic::RivalLongbow, Pic::RivalScythe, Pic::RivalBroadside, Pic::RivalFalcon, Pic::Missile, Pic::Blade,
];

/// The shapes of enemy fire,
/// in the order the shader knows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Fired {
    /// A spreading fan of fragments.
    Splinter,
    /// A solid round slug.
    Slug,
    /// A thin ring widening as it flies.
    Hoop,
    /// A pointed dart.
    Dart,
    /// A string of small beads.
    Bead,
    /// A fuzzy burr with spikes.
    Burr,
    /// A straight beam.
    Beam,
}
