//! The records of the plane kinds.
//!
//! What:
//!     `planes.rs` holds the `Craft` records `KESTREL`,
//!     `TEMPEST`,
//!     `CINDER`,
//!     `ANVIL`,
//!     `LONGBOW`,
//!     `SCYTHE`,
//!     `BROADSIDE` and `FALCON`,
//!     and the hull,
//!     safe-start and wing numbers.
//! Why:
//!     `planes` reads each kind's `Craft` record and the rules place the following plane with the wing numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/planes.rs, re-exported by src/tuning.rs.
//! ```

/// What:
///     `use super::*;` brings one name from the parent `src/tuning.rs`:
///     `PLANE_PRICE`,
///     the gold every plane kind costs with nothing on board.
/// Why:
///     Each of the eight `Craft` records below sets its `price` to `PLANE_PRICE`,
///     so the shared price is written once in `what_things_cost_and_pay.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PLANE_PRICE } from './index';
/// ```
use super::*;

// --- Planes --------------------------------------------------------------------------------------
/// Everything that is particular about one kind of plane,
/// apart from how its weapon works,
/// which is
/// in `game/arms`.
/// All planes of a kind have the numbers written here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Craft {
    /// What:
    ///     `name: &'static str` is the plane kind's name as the shop and the HUD show it,
    ///     such as `"Kestrel"`.
    ///     The siblings a reader might expect are an owned `String` and the `Kind` enum itself.
    /// Why:
    ///     The names are fixed texts baked into the binary,
    ///     so a borrowed `'static` slice costs no allocation and copies with the `Craft` record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: &'static str,
    /// What:
    ///     `price: u32` is the gold the shop charges for one plane of this kind with nothing on board.
    ///     The siblings a reader might expect are `usize` for indexing and `u64` for larger numbers.
    /// Why:
    ///     The wallet holds whole gold and the plane's cost is a whole number,
    ///     and `PLANE_PRICE` is the shared number every kind is set to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// price: number;
    /// ```
    pub price: u32,
    /// What:
    ///     `hull: f32` is how much harm a new plane of this kind takes before it falls,
    ///     before hull upgrades.
    ///     The siblings a reader might expect are `u32` for whole points and `f64` for more precision.
    /// Why:
    ///     Weapon harm is an `f32`,
    ///     so the hull it is taken from is the same type and the shop's repair share is exact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hull: number;
    /// ```
    pub hull: f32,
    /// Engine and brakes,
    /// where 1 is a Kestrel's.
    pub thrust: f32,
    /// Seconds to answer the stick,
    /// where 1 is a Kestrel's.
    pub lag: f32,
    /// Fuel,
    /// shots and bombs in a full load.
    pub tank: f32,
    /// What:
    ///     `rounds: u32` is how many shots a new plane of this kind carries in a full load,
    ///     before stores upgrades.
    ///     The siblings a reader might expect are `usize` for indexing and `u16` for a narrower counter.
    /// Why:
    ///     Ammo counts are whole numbers the HUD and the shop add to and subtract from,
    ///     and a plane with none has zero here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rounds: number;
    /// ```
    pub rounds: u32,
    /// What:
    ///     `bombs: u32` is how many bombs a new plane of this kind carries on its rack in a full load,
    ///     before stores upgrades.
    ///     The siblings a reader might expect are `usize` for indexing and `u16` for a narrower counter.
    /// Why:
    ///     Bomb counts are whole numbers the rules and the HUD count down,
    ///     and a plane that drops bombs starts with this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bombs: number;
    /// ```
    pub bombs: u32,
    /// What 100 units of fuel,
    /// a full load of shots and a full rack of bombs weigh,
    /// as shares of the
    /// empty plane.
    /// A Kestrel has the shares of a real P-51D Mustang.
    pub heavy: (f32, f32, f32),
    /// Gold for one shot,
    /// or for one bomb of a plane that has nothing else.
    pub shot_price: f32,
    /// How far from straight ahead its weapon can point,
    /// in degrees:
    /// at first,
    /// and at its best.
    pub aim: (f32, f32),
}
/// What:
///     `KESTREL` is the `Craft` record of the Kestrel:
///     the first plane,
///     with 140 hull,
///     thrust 1,
///     420 rounds,
///     16 bombs and twin guns that bounce.
/// Why:
///     `planes` maps `Kind::Kestrel` to this record,
///     so every number about the Kestrel lives in one constant the shop and flight read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KESTREL = { name: 'Kestrel', price: PLANE_PRICE, hull: 140, thrust: 1, lag: 1, tank: 100, rounds: 420, bombs: 16, heavy: [0.21, 0.08, 0.26], shot_price: 0.12, aim: [22, 22] };
/// ```
pub const KESTREL: Craft = Craft { name: "Kestrel", price: PLANE_PRICE, hull: 140.0, thrust: 1.0, lag: 1.0, tank: 100.0, rounds: 420, bombs: 16, heavy: (0.21, 0.08, 0.26), shot_price: 0.12, aim: (22.0, 22.0) };
/// What:
///     `TEMPEST` is the `Craft` record of the Tempest:
///     lightning that jumps from enemy to enemy,
///     slightly quicker than the Kestrel,
///     with 240 rounds and a wider aim at its best.
/// Why:
///     `planes` maps `Kind::Tempest` to this record,
///     and the tunable aim and load numbers of the lightning plane all sit here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPEST = { name: 'Tempest', price: PLANE_PRICE, hull: 140, thrust: 1.05, lag: 0.95, tank: 100, rounds: 240, bombs: 16, heavy: [0.21, 0.08, 0.26], shot_price: 0.25, aim: [13.5, 30] };
/// ```
pub const TEMPEST: Craft = Craft { name: "Tempest", price: PLANE_PRICE, hull: 140.0, thrust: 1.05, lag: 0.95, tank: 100.0, rounds: 240, bombs: 16, heavy: (0.21, 0.08, 0.26), shot_price: 0.25, aim: (13.5, 30.0) };
/// What:
///     `CINDER` is the `Craft` record of the Cinder:
///     a flamethrower that burns the plane's own fuel,
///     with 190 hull and 170 fuel,
///     no rounds,
///     and a fixed aim.
/// Why:
///     `planes` maps `Kind::Cinder` to this record,
///     so the flame plane's bigger tank and heavier hull come from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CINDER = { name: 'Cinder', price: PLANE_PRICE, hull: 190, thrust: 1.08, lag: 1, tank: 170, rounds: 0, bombs: 16, heavy: [0.21, 0.0, 0.26], shot_price: 0, aim: [26, 26] };
/// ```
pub const CINDER: Craft = Craft { name: "Cinder", price: PLANE_PRICE, hull: 190.0, thrust: 1.08, lag: 1.0, tank: 170.0, rounds: 0, bombs: 16, heavy: (0.21, 0.0, 0.26), shot_price: 0.0, aim: (26.0, 26.0) };
/// A heavy bomber.
/// The most a Lancaster carried weighed about six tenths of the empty machine,
/// and
/// its fuel nearly half.
pub const ANVIL: Craft = Craft { name: "Anvil", price: PLANE_PRICE, hull: 425.0, thrust: 0.86, lag: 1.45, tank: 120.0, rounds: 0, bombs: 60, heavy: (0.36, 0.0, 0.62), shot_price: 2.5, aim: (9.0, 27.0) };
/// What:
///     `LONGBOW` is the `Craft` record of the Longbow:
///     one cannon shell at a time,
///     with 175 hull,
///     48 rounds and a fixed narrow aim.
/// Why:
///     `planes` maps `Kind::Longbow` to this record,
///     so the cannon plane's short magazine and heavy shell price come from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGBOW = { name: 'Longbow', price: PLANE_PRICE, hull: 175, thrust: 0.95, lag: 1.10, tank: 100, rounds: 48, bombs: 12, heavy: [0.21, 0.12, 0.20], shot_price: 1.6, aim: [8, 8] };
/// ```
pub const LONGBOW: Craft = Craft { name: "Longbow", price: PLANE_PRICE, hull: 175.0, thrust: 0.95, lag: 1.10, tank: 100.0, rounds: 48, bombs: 12, heavy: (0.21, 0.12, 0.20), shot_price: 1.6, aim: (8.0, 8.0) };
/// What:
///     `SCYTHE` is the `Craft` record of the Scythe:
///     a long blade on a jointed arm that needs no shots,
///     with 210 hull,
///     no rounds,
///     and quick thrust at 1.22.
/// Why:
///     `planes` maps `Kind::Scythe` to this record,
///     so the blade plane's agility and load come from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCYTHE = { name: 'Scythe', price: PLANE_PRICE, hull: 210, thrust: 1.22, lag: 0.80, tank: 100, rounds: 0, bombs: 12, heavy: [0.21, 0.0, 0.20], shot_price: 0, aim: [20, 20] };
/// ```
pub const SCYTHE: Craft = Craft { name: "Scythe", price: PLANE_PRICE, hull: 210.0, thrust: 1.22, lag: 0.80, tank: 100.0, rounds: 0, bombs: 12, heavy: (0.21, 0.0, 0.20), shot_price: 0.0, aim: (20.0, 20.0) };
/// What:
///     `BROADSIDE` is the `Craft` record of the Broadside:
///     a row of guns with a wide aim that grows to 52 degrees,
///     with 235 hull,
///     900 rounds and a heavy load.
/// Why:
///     `planes` maps `Kind::Broadside` to this record,
///     so the gun platform's big magazine and wide turning arc come from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROADSIDE = { name: 'Broadside', price: PLANE_PRICE, hull: 235, thrust: 0.94, lag: 1.20, tank: 120, rounds: 900, bombs: 16, heavy: [0.24, 0.14, 0.26], shot_price: 0.08, aim: [32, 52] };
/// ```
pub const BROADSIDE: Craft = Craft { name: "Broadside", price: PLANE_PRICE, hull: 235.0, thrust: 0.94, lag: 1.20, tank: 120.0, rounds: 900, bombs: 16, heavy: (0.24, 0.14, 0.26), shot_price: 0.08, aim: (32.0, 52.0) };
/// What:
///     `FALCON` is the `Craft` record of the Falcon:
///     missiles that leave together,
///     with 140 hull,
///     14 missiles and a heavy missile price of 5 gold.
/// Why:
///     `planes` maps `Kind::Falcon` to this record,
///     so the missile plane's small magazine and high shot price come from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FALCON = { name: 'Falcon', price: PLANE_PRICE, hull: 140, thrust: 1.10, lag: 0.92, tank: 100, rounds: 14, bombs: 12, heavy: [0.21, 0.24, 0.20], shot_price: 5.0, aim: [30, 30] };
/// ```
pub const FALCON: Craft = Craft { name: "Falcon", price: PLANE_PRICE, hull: 140.0, thrust: 1.10, lag: 0.92, tank: 100.0, rounds: 14, bombs: 12, heavy: (0.21, 0.24, 0.20), shot_price: 5.0, aim: (30.0, 30.0) };
/// Extra hull for each hull upgrade,
/// as a share of what the plane has:
/// a heavy one gets thicker plates.
pub const HULL_STEP: f32 = 0.25;
/// Seconds without harm after a restart,
/// a take-off or a swap.
pub const SAFE_START: f32 = 2.5;
/// What:
///     `SAFE_SWAP` is how many seconds a plane is without harm after you swap to it.
/// Why:
///     Swapping planes in mid-air is risky enough,
///     so a swapped plane gets a shorter shield than a fresh take-off's `SAFE_START`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAFE_SWAP = 1.2;
/// ```
pub const SAFE_SWAP: f32 = 1.2;
/// Where the following plane flies,
/// from the lead plane.
pub const WING_SIDE: f32 = 24.0;
/// What:
///     `WING_BACK` is how far in game units behind the lead plane the following plane flies.
/// Why:
///     Along with `WING_SIDE` it places your second plane beside and behind the one you fly,
///     so both planes form a pair on the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WING_BACK = 9.0;
/// ```
pub const WING_BACK: f32 = 9.0;
