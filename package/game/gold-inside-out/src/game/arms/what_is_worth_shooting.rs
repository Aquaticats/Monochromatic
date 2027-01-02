//! Which target is worth a shot,
//! and how much.
//!
//! What:
//!     `what_is_worth_shooting.rs` holds the record `Target` of one thing to shoot at,
//!     the constant `PRIME` that makes the building to fall next matter most,
//!     and the four sums that score a target:
//!     `worth` for an enemy's kind,
//!     `looms` for a mine in the way,
//!     `value` for an enemy with its gold,
//!     and `worth_site` for a building.
//! Why:
//!     The computer weighs one target against another with these numbers,
//!     in the weapon code and in the planning of `src/game/wing.rs`,
//!     which is why they stand in a file of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Target = { at: Vec3; r: number; low: number; top: number; building: boolean };
//! const PRIME = 6;
//! function worth(k: FoeKind): number;
//! function value(f: Seen): number;
//! function worthSite(k: Built): number;
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Seen` for one enemy in sight,
///     `FoeKind` for what kind of machine it is,
///     and `Built` for what kind of building a site holds.
/// Why:
///     `worth`,
///     `looms` and `value` read those two kinds,
///     and `worth_site` asks the tuning numbers under `t` what a building pays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// How much more the building matters that is to fall next.
pub const PRIME: f32 = 6.0;

/// Something to shoot at.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// Where the target is.
    pub at: Vec3,
    /// Half its width.
    pub r: f32,
    /// Lowest and highest place to hit it.
    pub low: f32,
    /// Highest place to hit it.
    pub top: f32,
    /// True for a building site,
    /// false for an enemy machine.
    pub building: bool,
}

/// How much it matters to get rid of something.
pub fn worth(k: FoeKind) -> f32 {
    match k {
        FoeKind::Crystal { .. } => return 1.2,
        FoeKind::Tank => return 1.0,
        FoeKind::Boat => return 1.1,
        FoeKind::Wraith => return 1.0,
        FoeKind::Scarab => return 1.3,
        FoeKind::Mine => return 1.2,
        FoeKind::Prism { .. } => return 1.7,
        FoeKind::Golem => return 1.5,
        FoeKind::Manta => return 1.5,
        FoeKind::Seeker => return 1.6,
        FoeKind::Rival(_) => return 5.0,
    }
}
/// Is a mine close enough,
/// or so much in the way,
/// that it is time to shoot it?
pub fn looms(f: &Seen, at: Vec3, vel: Vec3) -> bool {
    let (d, v) = (f.at - at, f.vel - vel);
    let time = (-d.dot(v) / v.length_squared().max(1.0)).clamp(0.0, 2.5);
    return (d + v * time).length() < t::MINE_NEAR * 2.6 || d.length() < 42.0
}
/// How much a pilot wants one gone:
/// for the harm it does,
/// and for the gold it pays,
/// if any.
pub fn value(f: &Seen) -> f32 {
    return worth(f.kind) + f.gold as f32 / 120.0
}
/// What:
///     `fn worth_site(k: Built) -> f32` says how much a building of this kind matters:
///     a goal building from its gold,
///     an obelisk 0.45,
///     and every other kind not at all.
/// Why:
///     A pilot that weighs a building against an enemy machine needs one number for it,
///     and a pad or a tower is never worth a shot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worthSite(k: Built): number {
///   const s = t.site_stats(k);
///   if (s.goal) return 0.9 + s.gold / 400;
///   return k === Built.Obelisk ? 0.45 : 0;
/// }
/// ```
pub fn worth_site(k: Built) -> f32 {
    let s = t::site_stats(k);
    if s.goal { return 0.9 + s.gold as f32 / 400.0 } else if k == Built::Obelisk { return 0.45 } else { return 0.0 }
}
