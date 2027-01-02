//! What the player put together on the loading screen.
//!
//! What:
//!     `loading_plan.rs` holds the `Plan` struct of chosen planes and loads,
//!     the `PARTS` names of the four load parts,
//!     `part`,
//!     which picks one load field by index,
//!     and the `Plan` methods `cost`,
//!     `set` and `trim_part` that price and change a load against the gold.
//! Why:
//!     Nothing is paid until the player leaves the pad,
//!     so the choice lives in one plan that the shop pages edit and the Leave order reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Plan = { first: number; second: number | undefined; loads: Load[] };
//! const PARTS = ['Fuel', 'Shots', 'Bombs', 'Hull'];
//! function part(load: Load, i: number): keyof Load;
//! // cost, set and trimPart on Plan
//! ```
/// What:
///     `use super::*;` brings every name that `src/ui/menu.rs` holds or imports:
///     the parent `ui` module's colours and its `words`,
///     `plate`,
///     `icon`,
///     `track` and `write` helpers,
///     the names taken from `crate::game`,
///     `crate::render`,
///     `crate::settings`,
///     `crate::show`,
///     `crate::tuning` and Bevy,
///     and the menu types and sibling parts that `menu.rs` passes on.
/// Why:
///     This file needs no import list of its own;
///     the parent already names every type and helper the menu pages share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // See the import block at the top of src/ui/menu.rs.
/// ```
use super::*;

/// What you have put together on the loading screen.
/// Nothing is paid until you leave.
#[derive(Clone, Default, PartialEq, Debug)]
pub(super) struct Plan {
    /// Slot of the plane the player flies in the sorted plane list.
    pub(super) first: usize,
    /// Slot of the plane that flies along,
    /// or none when it stays behind.
    pub(super) second: Option<usize>,
    /// The chosen load of each plane,
    /// in the same order as the planes on the pad.
    pub(super) loads: Vec<Load>,
}
/// What:
///     `const PARTS: [&str; 4]` holds the four names of the load parts in the order `part` numbers them:
///     `"Fuel"`,
///     `"Shots"`,
///     `"Bombs"` and `"Hull"`.
/// Why:
///     The shop page shows one bar row for each part under every plane that flies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARTS = ['Fuel', 'Shots', 'Bombs', 'Hull'] as const;
/// ```
pub(super) const PARTS: [&str; 4] = ["Fuel", "Shots", "Bombs", "Hull"];
/// What:
///     `fn part(l: &mut Load, i: usize) -> &mut u32` hands back the field of `l` at index `i`:
///     fuel,
///     ammo,
///     bombs,
///     or hull for any other index.
///     The `&mut` borrow lets the caller write the chosen field in place.
/// Why:
///     One function lets the shop rows,
///     the plan steps and `keep_plan` read and change the same four fields without repeating the match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function part(load: Load, i: number): MutableRef<number>;
/// ```
pub(super) fn part(l: &mut Load, i: usize) -> &mut u32 {
    match i {
        0 => &mut l.fuel,
        1 => &mut l.ammo,
        2 => &mut l.bombs,
        _ => &mut l.hull,
    }
}
/// What:
///     `impl Plan` holds the methods that price and change the loading plan.
/// Why:
///     The shop page,
///     the plan steps and `keep_plan` all need the cost of the plan
///     and the way one part of it is clamped against the gold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Plan { cost(planes: Plane[]): number; set(...): void; trimPart(...): void; }
/// ```
impl Plan {
    /// What:
    ///     `fn cost(&self, planes: &[Plane]) -> u32` adds up the gold price of every chosen load
    ///     for the planes of the pad.
    /// Why:
    ///     `keep_plan` and the shop's Leave row compare this total with the gold on hand,
    ///     so the plan can never cost more than the player has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function cost(plan: Plan, planes: Plane[]): number;
    /// ```
    pub(super) fn cost(&self, planes: &[Plane]) -> u32 {
        planes.iter().zip(&self.loads).map(|(p, l)| p.cost(l)).sum()
    }
    /// Change one part,
    /// as far as the gold goes.
    /// Repairs cannot be undone.
    pub(super) fn set(&mut self, planes: &[Plane], up: &Upgrades, gold: u32, who: usize, i: usize, want: u32) {
        let Some(p) = planes.get(who) else { return };
        let (mut m, mut now) = (Load::most(p.kind, up), p.load());
        let least = if i == 3 { *part(&mut now, 3) } else { 0 };
        *part(&mut self.loads[who], i) = want.clamp(least, (*part(&mut m, i)).max(least));
        self.trim_part(planes, gold, who, i, least);
    }
    /// Take back from one part until the rest can be paid.
    pub(super) fn trim_part(&mut self, planes: &[Plane], gold: u32, who: usize, i: usize, least: u32) {
        let (mut lo, mut hi) = (least, *part(&mut self.loads[who], i));
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            *part(&mut self.loads[who], i) = mid;
            if self.cost(planes) <= gold { lo = mid } else { hi = mid - 1 }
        }
        *part(&mut self.loads[who], i) = lo;
    }
}
