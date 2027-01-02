//! What buildings and machines cost and pay.
//!
//! What:
//!     `what_things_cost_and_pay.rs` holds the gold cost and scrap reward of every building and machine,
//!     and `SiteStats` and `site_stats`.
//! Why:
//!     The game rules award gold and the HUD counts the goal with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/what_things_cost_and_pay.rs, re-exported by src/tuning.rs.
//! ```

// --- What everything costs -----------------------------------------------------------------------
// One price list for both sides, in the gold you pay with: what the enemy paid for his buildings and
// machines stands beside the price of your planes. Yours have the better gear, so they cost more than his
// copies of them, and more than any of his factories.
/// Any plane in the shop,
/// with nothing on board.
pub const PLANE_PRICE: u32 = 600;
/// A wreck is scrap:
/// one part in this many of what it cost to build.
/// The same for a wall,
/// a tank and a pad
/// that is taken:
/// nothing pays by a number of its own.
pub const SCRAP: u32 = 3;
/// What:
///     `pays` returns what a wreck pays when it falls,
///     which is its cost divided by `SCRAP`.
/// Why:
///     Every building and machine pays by the same fraction of its build cost,
///     so no kind needs a reward number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pays(cost: number): number { return Math.trunc(cost / SCRAP); }
/// ```
pub fn pays(cost: u32) -> u32 {
    return cost / SCRAP
}
/// Gold that it took to build one of these.
pub fn site_cost(k: crate::world::buildings::Kind) -> u32 {
    /// What:
    ///     `use crate::world::buildings::Kind::*;` brings the variant names of `Kind` into scope:
    ///     `Hangar`,
    ///     `TankWorks`,
    ///     `Shipyard`,
    ///     `Yard`,
    ///     `MineWorks`,
    ///     `Ziggurat`,
    ///     `Vault`,
    ///     `Dome`,
    ///     `Spire`,
    ///     `Stones`,
    ///     `Pad`,
    ///     `Wall`,
    ///     `Obelisk` and `Turret`.
    /// Why:
    ///     `site_cost` matches every building kind by name to give its price,
    ///     so the arms need no `Kind::` before each name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { Hangar, TankWorks, Shipyard, Yard, MineWorks, Ziggurat, Vault, Dome, Spire, Stones, Pad, Wall, Obelisk, Turret } = Kind;
    /// ```
    use crate::world::buildings::Kind::*;
    match k {
        Hangar => return 480,
        TankWorks => return 450,
        Shipyard | Yard => return 420,
        MineWorks => return 390,
        Ziggurat => return 420,
        // Small, but its doors are a yard thick.
        Vault => return 390,
        Dome => return 330,
        Spire => return 270,
        Stones => return 210,
        Pad | Wall => return 180,
        Obelisk => return 90,
        Turret => return 75,
    }
}
/// The same for a machine.
pub fn foe_cost(k: crate::game::foes::FoeKind) -> u32 {
    /// What:
    ///     `use crate::game::foes::FoeKind::*;` brings the variant names of `FoeKind` into scope:
    ///     `Rival`,
    ///     `Manta`,
    ///     `Golem`,
    ///     `Scarab`,
    ///     `Prism`,
    ///     `Boat`,
    ///     `Crystal`,
    ///     `Tank`,
    ///     `Wraith`,
    ///     `Mine` and `Seeker`.
    /// Why:
    ///     `foe_cost` matches every machine kind by name to give its price,
    ///     so the arms need no `FoeKind::` before each name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { Rival, Manta, Golem, Scarab, Prism, Boat, Crystal, Tank, Wraith, Mine, Seeker } = FoeKind;
    /// ```
    use crate::game::foes::FoeKind::*;
    match k {
        Rival(_) => return 360,
        Manta => return 210,
        Golem => return 180,
        Scarab | Prism { .. } => return 150,
        Boat => return 120,
        Crystal { .. } => return 90,
        Tank => return 75,
        Wraith => return 60,
        Mine => return 30,
        Seeker => return 0,
    }
}

// --- Buildings -----------------------------------------------------------------------------------
/// What:
///     `struct SiteStats` holds the numbers one kind of building brings:
///     its hull,
///     the gold it pays when it falls,
///     and whether it counts toward the goal of the stage.
///     The siblings a reader might expect are a plain tuple of the three values or a match at every use.
/// Why:
///     The rules,
///     the HUD and the autoplay all ask `site_stats` for one record,
///     so a building kind's strength and reward stay together in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SiteStats = { hull: number; gold: number; goal: boolean };
/// ```
pub struct SiteStats {
/// What:
///     `hull: f32` is how much harm the building takes before it falls.
///     The siblings a reader might expect are `u32` for whole hull points and `f64` for more precision.
/// Why:
///     Weapons deal harm in `f32`,
///     so the hull a hit is taken from is the same type as the damage numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hull: number;
/// ```
    pub hull: f32,
    /// What it pays when it falls.
    pub gold: u32,
    /// Counts towards the goal of the stage.
    pub goal: bool,
}
/// What:
///     `site_stats` returns the `SiteStats` of one building kind:
///     its hull from a match on the kind,
///     the gold it pays from `pays(site_cost(k))`,
///     and whether it counts toward the goal of the stage.
///     Pads pay whoever takes them but never count toward the goal,
///     and turrets pay nothing.
/// Why:
///     The rules,
///     the HUD and the autoplay read every building kind's strength and reward through this one function,
///     so the table lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function siteStats(k: Kind): SiteStats {
///   const hull = /* match k */;
///   const gold = k === Kind.Turret || k === Kind.Pad ? 0 : pays(siteCost(k));
///   return { hull, gold, goal };
/// }
/// ```
pub fn site_stats(k: crate::world::buildings::Kind) -> SiteStats {
    /// What:
    ///     `use crate::world::buildings::Kind::*;` brings the variant names of `Kind` into scope:
    ///     `Spire`,
    ///     `Ziggurat`,
    ///     `Dome`,
    ///     `Vault`,
    ///     `Stones`,
    ///     `TankWorks`,
    ///     `Hangar`,
    ///     `Shipyard`,
    ///     `MineWorks`,
    ///     `Yard`,
    ///     `Turret`,
    ///     `Obelisk`,
    ///     `Wall` and `Pad`.
    /// Why:
    ///     `site_stats` matches every building kind by name to give its hull and goal,
    ///     so the arms need no `Kind::` before each name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { Spire, Ziggurat, Dome, Vault, Stones, TankWorks, Hangar, Shipyard, MineWorks, Yard, Turret, Obelisk, Wall, Pad } = Kind;
    /// ```
    use crate::world::buildings::Kind::*;
    let (hull, goal) = match k {
        Spire => (305.0, true),
        Ziggurat => (530.0, true),
        Dome => (430.0, true),
        Vault => (175.0, true),
        Stones => (270.0, true),
        TankWorks => (480.0, true),
        Hangar => (450.0, true),
        Shipyard => (415.0, true),
        MineWorks => (350.0, true),
        Yard => (385.0, true),
        Turret | Obelisk => (145.0, false),
        Wall => (415.0, false),
        Pad => (f32::INFINITY, false),
    };
    // A yard raises turrets as long as it stands, so there is no gold in them. Pads pay whoever takes them.
    let gold = if matches!(k, Turret | Pad) { 0 } else { pays(site_cost(k)) };
    return SiteStats { hull, gold, goal }
}
/// Gold for taking a pad.
pub fn pad_gold() -> u32 {
    return pays(site_cost(crate::world::buildings::Kind::Pad))
}
/// Gold for a machine that stood in the valley when the game began.
/// What a factory builds pays nothing.
pub fn foe_gold(k: crate::game::foes::FoeKind) -> u32 {
    return pays(foe_cost(k))
}
/// Seconds a building takes to come down.
pub const FALL_TIME: f32 = 1.5;
