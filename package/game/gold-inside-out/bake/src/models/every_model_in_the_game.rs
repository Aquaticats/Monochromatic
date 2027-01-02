//! The list of every model the game draws.
//!
//! What:
//!     `all()` builds the catalogue of every plane,
//!     enemy,
//!     machine,
//!     pickup and projectile in the game,
//!     each with its name,
//!     its shape and paint functions and its view grid.
//! Why:
//!     The picture program and the game's close-up renderer both loop over this one list,
//!     so a model added to the game is drawn and named in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function all(): Model[] { return [/* every model */]; }
//! ```

/// What:
///     `Model` is the catalogue record from `super::model_types`:
///     name,
///     shape function,
///     paint function and `Views`.
/// Why:
///     `all()` builds one `Model` per entry in the returned list,
///     so it needs the record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Model } from './model_types';
/// ```
use super::model_types::Model;
/// What:
///     `Views::*` brings the enum variants `Chase`,
///     `Above` and `Half` from `super::model_types` into scope.
/// Why:
///     Each catalogue entry names its view grid directly as `Chase`,
///     `Above` or `Half`,
///     and the variants already carry their `cols`,
///     `rows` or `n` fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Views } from './model_types';
/// type Chase = { kind: 'Chase'; cols: number; rows: number };
/// ```
use super::model_types::Views::*;
/// What:
///     `super::giants_and_their_projectiles::*` brings the shape and paint functions of Golem,
///     Manta and Seeker into scope.
/// Why:
///     The catalogue names those three models beside every other machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { golem, golemPaint, manta, mantaPaint, seeker, seekerPaint } from './giants_and_their_projectiles';
/// ```
use super::giants_and_their_projectiles::*;
/// What:
///     `super::machines_and_props_in_the_valley::*` brings the shape and paint functions of Crawler,
///     Cannon,
///     Gunboat,
///     Mine,
///     Crystal,
///     Rock,
///     Coin and Prism into scope.
/// Why:
///     The catalogue names those ground machines and valley things beside every other model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crawler, crawlerPaint, cannon, cannonPaint, gunboat, gunboatPaint, mine, minePaint, crystal, crystalPaint, rock, rockPaint, coin, coinPaint, prism, prismPaint } from './machines_and_props_in_the_valley';
/// ```
use super::machines_and_props_in_the_valley::*;
/// What:
///     `super::your_planes_and_their_enemies::*` brings the shape and paint functions of Kestrel,
///     Tempest,
///     Cinder,
///     Wraith and Scarab into scope.
/// Why:
///     The catalogue names those planes and enemies beside every other model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kestrel, kestrelPaint, tempest, tempestPaint, cinder, cinderPaint, wraith, wraithPaint, scarab, scarabPaint } from './your_planes_and_their_enemies';
/// ```
use super::your_planes_and_their_enemies::*;
/// What:
///     `crate::squadron::*` brings the shape and paint functions of the other five planes,
///     the blade and the missile into scope.
/// Why:
///     The catalogue includes those models too,
///     and the squadron module re-exports them for this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anvil, anvilPaint, longbow, longbowPaint, scythe, scythePaint, blade, bladePaint, broadside, broadsidePaint, falcon, falconPaint, missile, missilePaint } from '../squadron';
/// ```
use crate::squadron::*;

/// What:
///     `all` builds the complete list of models the game draws:
///     your planes,
///     their rivals,
///     every enemy and machine,
///     the pickups,
///     the two projectiles and the blade,
///     each named and paired with its shape,
///     paint and view grid.
/// Why:
///     The picture program draws every picture from this list,
///     and the close-up renderer looks up a model by name in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function all(): Model[] { /* build every model entry */ }
/// ```
pub fn all() -> Vec<Model> {
    let m = |name, shape, paint, views| return Model { name, shape, paint, views };
    return vec![
        m("kestrel", kestrel, kestrel_paint, Chase { cols: 9, rows: 7 }),
        m("tempest", tempest, tempest_paint, Chase { cols: 9, rows: 7 }),
        m("cinder", cinder, cinder_paint, Chase { cols: 9, rows: 7 }),
        m("anvil", anvil, anvil_paint, Chase { cols: 9, rows: 7 }),
        m("longbow", longbow, longbow_paint, Chase { cols: 9, rows: 7 }),
        m("scythe", scythe, scythe_paint, Chase { cols: 9, rows: 7 }),
        m("broadside", broadside, broadside_paint, Chase { cols: 9, rows: 7 }),
        m("falcon", falcon, falcon_paint, Chase { cols: 9, rows: 7 }),
        m("wraith", wraith, wraith_paint, Half { cols: 7, rows: 13 }),
        m("scarab", scarab, scarab_paint, Half { cols: 7, rows: 13 }),
        m("crawler", crawler, crawler_paint, Half { cols: 7, rows: 13 }),
        m("cannon", cannon, cannon_paint, Half { cols: 7, rows: 13 }),
        m("gunboat", gunboat, gunboat_paint, Half { cols: 7, rows: 13 }),
        m("mine", mine, mine_paint, Above { n: 7 }),
        m("crystal", crystal, crystal_paint, Above { n: 7 }),
        m("rock", rock, rock_paint, Above { n: 6 }),
        m("coin", coin, coin_paint, Above { n: 8 }),
        m("prism", prism, prism_paint, Half { cols: 7, rows: 13 }),
        m("golem", golem, golem_paint, Half { cols: 7, rows: 13 }),
        m("manta", manta, manta_paint, Half { cols: 7, rows: 13 }),
        m("seeker", seeker, seeker_paint, Half { cols: 4, rows: 7 }),
        // Your planes again, for the enemy: these also come at you nose first.
        m("rival_tempest", tempest, tempest_paint, Half { cols: 7, rows: 13 }),
        m("rival_cinder", cinder, cinder_paint, Half { cols: 7, rows: 13 }),
        m("rival_longbow", longbow, longbow_paint, Half { cols: 7, rows: 13 }),
        m("rival_scythe", scythe, scythe_paint, Half { cols: 7, rows: 13 }),
        m("rival_broadside", broadside, broadside_paint, Half { cols: 7, rows: 13 }),
        m("rival_falcon", falcon, falcon_paint, Half { cols: 7, rows: 13 }),
        m("missile", missile, missile_paint, Half { cols: 4, rows: 7 }),
        m("blade", blade, blade_paint, Above { n: 9 }),
    ]
}
