//! The records of the enemy kinds.
//!
//! What:
//!     `enemies.rs` holds `FoeStats` and `WAKE`,
//!     every enemy kind's record,
//!     `rival` and the rival copy records,
//!     and the rival turn,
//!     patience,
//!     beam,
//!     shell,
//!     seeker and mine numbers.
//! Why:
//!     `foes` and `think` read each enemy kind's `FoeStats` record and the enemy's behaviour numbers with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/enemies.rs, re-exported by src/tuning.rs.
//! ```

/// What:
///     `use super::*;` brings one name from the parent `src/tuning.rs`:
///     `PLANE_SIZE`,
///     the radius of the ball around a plane's picture.
/// Why:
///     The rival copy records below use it as their `size`,
///     so an enemy's copy is as large as the plane it copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PLANE_SIZE } from './index';
/// ```
use super::*;

// --- Enemies -------------------------------------------------------------------------------------
// Every enemy thinks as well as it can; only its machine holds it back. All enemies of a kind have
// the numbers written here, wherever they stand. Deeper in the valley there are other kinds.
/// What moves comes for you from anywhere in the valley.
/// What stands on a tower wakes when it is
/// this far ahead of the camera.
pub const WAKE: f32 = 330.0;
/// What:
///     `struct FoeStats` holds the numbers that make one kind of enemy machine fight the way it does:
///     its hull and size,
///     how fast it moves and turns,
///     and how its gun loads and fires.
///     The siblings a reader might expect are a different struct per machine kind or a `match` on the kind at every use.
/// Why:
///     Every machine of a kind shares one `FoeStats` table,
///     so the thinking and firing code asks the kind for one record and reads every number from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoeStats = {
///   hull: number; size: number; hit: number; speed: number; lag: number;
///   turn: number; cone: number; range: number; gap: number; burst: number;
///   shot_speed: number; shot_damage: number;
/// };
/// ```
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FoeStats {
    /// What:
    ///     `hull: f32` is how much harm one machine of this kind takes before it is destroyed.
    ///     The siblings a reader might expect are `u32` for whole hull points and `f64` for more precision.
    /// Why:
    ///     Harm is dealt in `f32`,
    ///     so the hull it is taken from is the same type and lines up with weapon damage numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hull: number;
    /// ```
    pub hull: f32,
    /// Radius of the ball around the picture,
    /// and the share of it that can be hit.
    pub size: f32,
    /// What:
    ///     `hit: f32` is the multiplier on `size` that says how large a target the machine is to a shot,
    ///     where 1 is the full ball around its picture.
    /// Why:
    ///     Machines like a mine are small but easy to hit,
    ///     and one share of the ball lets the aim code treat them as such without another shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hit: number;
    /// ```
    pub hit: f32,
    /// Top speed,
    /// and the seconds it takes to pick it up,
    /// stop or turn away.
    pub speed: f32,
    /// What:
    ///     `lag: f32` is how many seconds the machine takes to reach its top speed,
    ///     stop or turn away.
    /// Why:
    ///     A flyer with a longer lag is easier to dodge and a tank that lags is slow to reverse,
    ///     so this one number sets how sluggish the kind is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lag: number;
    /// ```
    pub lag: f32,
    /// How fast the gun turns,
    /// in degrees per second,
    /// how far from straight ahead it can point,
    /// and how far it reaches.
    /// A turret points anywhere.
    pub turn: f32,
    /// What:
    ///     `cone: f32` is how far in degrees from straight ahead the machine's gun may point,
    ///     where 180 means it can aim anywhere around a turret.
    /// Why:
    ///     A flyer's fixed gun has a narrow cone and a turret has the half circle,
    ///     so the pilot and the firing code know where a machine can shoot from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cone: number;
    /// ```
    pub cone: f32,
    /// What:
    ///     `range: f32` is how far in game units the machine's gun reaches.
    /// Why:
    ///     A machine only fires at a target inside this distance,
    ///     and the aiming code uses it to decide if a shot can arrive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// range: number;
    /// ```
    pub range: f32,
    /// Seconds to load again,
    /// shots in one load,
    /// their speed and what each does to a hull.
    pub gap: f32,
    /// What:
    ///     `burst: u32` is how many shots the machine fires in one load.
    ///     The siblings a reader might expect are `usize` for an index and `u16` for a narrower counter.
    /// Why:
    ///     The firing code counts the shots left in a load down from this value,
    ///     so a burst of one is a single shot and a larger burst is a volley.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// burst: number;
    /// ```
    pub burst: u32,
    /// What:
    ///     `shot_speed: f32` is the speed of the machine's shots in game units per second.
    ///     Its value `f32::INFINITY` marks a prism's beam that reaches the target at once.
    /// Why:
    ///     Shots that travel need time to arrive and can be dodged,
    ///     and the infinite value marks the one kind that cannot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shot_speed: number; // Infinity for a beam
    /// ```
    pub shot_speed: f32,
    /// What:
    ///     `shot_damage: f32` is the harm each shot of the machine does to a hull.
    /// Why:
    ///     One number per kind sets how dangerous its gun is,
    ///     and the aim code measures a target's worth against its own hull in these amounts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shot_damage: number;
    /// ```
    pub shot_damage: f32,
}
/// A tower's crystal:
/// turns quickly,
/// two shots.
pub const CRYSTAL: FoeStats = FoeStats { hull: 125.0, size: 6.0, hit: 0.85, speed: 0.0, lag: 1.0, turn: 160.0, cone: 180.0, range: 118.0, gap: 2.6, burst: 2, shot_speed: 74.0, shot_damage: 9.0 };
/// A tank:
/// slow gun,
/// one heavy shot,
/// drives into cover to load.
pub const TANK: FoeStats = FoeStats { hull: 105.0, size: 6.2, hit: 0.9, speed: 9.0, lag: 0.55, turn: 80.0, cone: 180.0, range: 110.0, gap: 2.8, burst: 1, shot_speed: 70.0, shot_damage: 11.0 };
/// A gunboat:
/// three shots in a row.
pub const BOAT: FoeStats = FoeStats { hull: 185.0, size: 10.0, hit: 0.7, speed: 8.0, lag: 1.2, turn: 75.0, cone: 180.0, range: 115.0, gap: 3.1, burst: 3, shot_speed: 68.0, shot_damage: 8.0 };
/// A light flyer:
/// its gun is fixed to its nose.
pub const WRAITH: FoeStats = FoeStats { hull: 46.0, size: 6.5, hit: 0.85, speed: 28.0, lag: 0.24, turn: 0.0, cone: 17.0, range: 100.0, gap: 2.2, burst: 1, shot_speed: 78.0, shot_damage: 8.0 };
/// A heavy flyer:
/// a fan of shots from a distance.
pub const SCARAB: FoeStats = FoeStats { hull: 250.0, size: 8.5, hit: 0.85, speed: 21.0, lag: 0.42, turn: 90.0, cone: 34.0, range: 118.0, gap: 2.9, burst: 5, shot_speed: 64.0, shot_damage: 8.0 };
/// A floating mine drifts into the way.
pub const MINE: FoeStats = FoeStats { hull: 28.0, size: 5.0, hit: 0.95, speed: 7.0, lag: 0.8, turn: 0.0, cone: 180.0, range: 0.0, gap: 0.0, burst: 0, shot_speed: 0.0, shot_damage: 40.0 };
// Deeper in the valley.
/// An eye on an obelisk:
/// charges in the open,
/// then burns everything along one line at once.
pub const PRISM: FoeStats = FoeStats { hull: 195.0, size: 6.4, hit: 0.85, speed: 0.0, lag: 1.0, turn: 21.0, cone: 180.0, range: 125.0, gap: 3.4, burst: 1, shot_speed: f32::INFINITY, shot_damage: 22.0 };
/// A walking giant:
/// lobs shells that burst in the air,
/// over any cover.
pub const GOLEM: FoeStats = FoeStats { hull: 390.0, size: 11.0, hit: 0.72, speed: 5.0, lag: 0.75, turn: 60.0, cone: 180.0, range: 130.0, gap: 3.3, burst: 2, shot_speed: 52.0, shot_damage: 16.0 };
/// A great ray:
/// crosses in front of you and drops seekers that follow.
pub const MANTA: FoeStats = FoeStats { hull: 300.0, size: 11.0, hit: 0.72, speed: 44.0, lag: 0.36, turn: 0.0, cone: 180.0, range: 105.0, gap: 3.4, burst: 2, shot_speed: 0.0, shot_damage: 0.0 };
/// What a manta drops.
/// Shoot it down or turn away from it.
pub const SEEKER: FoeStats = FoeStats { hull: 16.0, size: 2.6, hit: 1.25, speed: 60.0, lag: 0.22, turn: 62.0, cone: 180.0, range: 0.0, gap: 0.0, burst: 0, shot_speed: 0.0, shot_damage: 13.0 };
/// The enemy's copies of your planes:
/// the same weapons without upgrades,
/// on weaker machines that
/// fire in loads.
/// `shot_damage` is for each strike of lightning and each puff of flame.
pub fn rival(k: crate::game::planes::Kind) -> &'static FoeStats {
    /// What:
    ///     `use crate::game::planes::Kind::*;` brings the variant names of `Kind` into scope:
    ///     `Kestrel`,
    ///     `Tempest`,
    ///     `Cinder`,
    ///     `Anvil`,
    ///     `Longbow`,
    ///     `Scythe`,
    ///     `Broadside` and `Falcon`.
    /// Why:
    ///     `rival` matches every plane kind by name to the stats of its enemy copy,
    ///     so the arms need no `Kind::` before each name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { Kestrel, Tempest, Cinder, Anvil, Longbow, Scythe, Broadside, Falcon } = Kind;
    /// ```
    use crate::game::planes::Kind::*;
    match k {
        Cinder => return &RIVAL_CINDER,
        Longbow => return &RIVAL_LONGBOW,
        Scythe => return &RIVAL_SCYTHE,
        Broadside => return &RIVAL_BROADSIDE,
        Falcon => return &RIVAL_FALCON,
        // The enemy has no copies of the others.
        Tempest | Kestrel | Anvil => return &RIVAL_TEMPEST,
    }
}
/// What:
///     `RIVAL_TEMPEST` is the `FoeStats` of the enemy's copy of the Tempest:
///     the same lightning without upgrades on a weaker machine,
///     with 170 hull,
///     plane-sized,
///     and three shots in a load.
/// Why:
///     The enemy has no copies of Kestrel and Anvil either,
///     so `rival` borrows this record for those kinds as well,
///     and its 8 harm per strike matches the lightning damage the harm reader expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_TEMPEST = { hull: 170, size: PLANE_SIZE, hit: 0.85, speed: 32, lag: 0.30, turn: 0, cone: 13.5, range: 54, gap: 2.6, burst: 3, shot_speed: 0, shot_damage: 8 };
/// ```
pub const RIVAL_TEMPEST: FoeStats = FoeStats { hull: 170.0, size: PLANE_SIZE, hit: 0.85, speed: 32.0, lag: 0.30, turn: 0.0, cone: 13.5, range: 54.0, gap: 2.6, burst: 3, shot_speed: 0.0, shot_damage: 8.0 };
/// What:
///     `RIVAL_CINDER` is the `FoeStats` of the enemy's copy of the Cinder:
///     a flamethrower fed in short burst loads that does one harm per puff.
/// Why:
///     A rival Cinder keeps its flamethrower's short range,
///     with `shot_damage` being the harm of each puff and `burst` forty of them per load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_CINDER = { hull: 210, size: PLANE_SIZE, hit: 0.85, speed: 26, lag: 0.36, turn: 0, cone: 20, range: 50, gap: 3.0, burst: 40, shot_speed: 0, shot_damage: 1 };
/// ```
pub const RIVAL_CINDER: FoeStats = FoeStats { hull: 210.0, size: PLANE_SIZE, hit: 0.85, speed: 26.0, lag: 0.36, turn: 0.0, cone: 20.0, range: 50.0, gap: 3.0, burst: 40, shot_speed: 0.0, shot_damage: 1.0 };
/// What:
///     `RIVAL_LONGBOW` is the `FoeStats` of the enemy's copy of the Longbow:
///     one heavy shell loaded in 3.4 seconds that does 22 harm,
///     on a fixed narrow cone.
/// Why:
///     The rival cannon keeps the Longbow's long range but no upgrades,
///     so the harm reader can tell its 22-harm shot from your own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_LONGBOW = { hull: 160, size: PLANE_SIZE, hit: 0.85, speed: 26, lag: 0.36, turn: 0, cone: 4, range: 140, gap: 3.4, burst: 1, shot_speed: 0, shot_damage: 22 };
/// ```
pub const RIVAL_LONGBOW: FoeStats = FoeStats { hull: 160.0, size: PLANE_SIZE, hit: 0.85, speed: 26.0, lag: 0.36, turn: 0.0, cone: 4.0, range: 140.0, gap: 3.4, burst: 1, shot_speed: 0.0, shot_damage: 22.0 };
/// What:
///     `RIVAL_SCYTHE` is the `FoeStats` of the enemy's copy of the Scythe:
///     a short bladed copy that does 20 harm in one strike per 2.8 second load.
/// Why:
///     The rival Scythe has to come close to use its blade,
///     so its range is short and its harm per strike is written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_SCYTHE = { hull: 230, size: PLANE_SIZE, hit: 0.85, speed: 38, lag: 0.24, turn: 0, cone: 18, range: 23, gap: 2.8, burst: 1, shot_speed: 0, shot_damage: 20 };
/// ```
pub const RIVAL_SCYTHE: FoeStats = FoeStats { hull: 230.0, size: PLANE_SIZE, hit: 0.85, speed: 38.0, lag: 0.24, turn: 0.0, cone: 18.0, range: 23.0, gap: 2.8, burst: 1, shot_speed: 0.0, shot_damage: 20.0 };
/// What:
///     `RIVAL_BROADSIDE` is the `FoeStats` of the enemy's copy of the Broadside:
///     a row of guns firing eight shots per load that do 4 harm each,
///     from a wide cone.
/// Why:
///     The rival broadside keeps the side guns' spread without upgrades,
///     and its burst count and cone tell the thinking code where it can hit from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_BROADSIDE = { hull: 220, size: PLANE_SIZE, hit: 0.85, speed: 28, lag: 0.38, turn: 0, cone: 24, range: 80, gap: 3.2, burst: 8, shot_speed: 0, shot_damage: 4 };
/// ```
pub const RIVAL_BROADSIDE: FoeStats = FoeStats { hull: 220.0, size: PLANE_SIZE, hit: 0.85, speed: 28.0, lag: 0.38, turn: 0.0, cone: 24.0, range: 80.0, gap: 3.2, burst: 8, shot_speed: 0.0, shot_damage: 4.0 };
/// What:
///     `RIVAL_FALCON` is the `FoeStats` of the enemy's copy of the Falcon:
///     one missile per load that does 18 harm,
///     loaded in four seconds.
/// Why:
///     The rival Falcon has no upgrades,
///     so its 18-harm shot is what the harm reader looks for to credit a rival Falcon with a hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_FALCON = { hull: 160, size: PLANE_SIZE, hit: 0.85, speed: 32, lag: 0.28, turn: 0, cone: 28, range: 130, gap: 4.0, burst: 1, shot_speed: 0, shot_damage: 18 };
/// ```
pub const RIVAL_FALCON: FoeStats = FoeStats { hull: 160.0, size: PLANE_SIZE, hit: 0.85, speed: 32.0, lag: 0.28, turn: 0.0, cone: 28.0, range: 130.0, gap: 4.0, burst: 1, shot_speed: 0.0, shot_damage: 18.0 };
/// How far a rival turns and lifts its nose to point it at you,
/// in degrees,
/// and seconds to do it.
pub const RIVAL_NOSE: (f32, f32) = (38.0, 12.0);
/// What:
///     `RIVAL_TURN` is the number of seconds a rival takes to turn its nose toward you,
///     and the look-ahead time it uses to aim at where you will be.
/// Why:
///     The same number eases the rival's yaw and its aim point,
///     so a rival that is turning to face you leads your movement by the time it needs to turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_TURN = 0.22;
/// ```
pub const RIVAL_TURN: f32 = 0.22;
/// Seconds that a loaded rival waits close to you for a shot.
/// Then it breaks off,
/// and comes in again
/// from your other side.
pub const RIVAL_PATIENCE: f32 = 2.0;
/// What:
///     `RIVAL_BREAK` is how many seconds a rival spends turned away after it breaks off,
///     and how long it waits before it fires again.
/// Why:
///     After `RIVAL_PATIENCE` passes without a shot,
///     a rival breaks off for this long and comes back in from your other side,
///     so it does not hover at your wing forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVAL_BREAK = 1.5;
/// ```
pub const RIVAL_BREAK: f32 = 1.5;
/// Seconds that a rival's weapon glows before it lets go.
pub const RIVAL_CHARGE: f32 = 0.45;
/// Angle between the shots of a scarab's fan,
/// in degrees.
pub const FAN: f32 = 9.5;
/// Seconds between the shots of one load.
pub const BURST_GAP: f32 = 0.22;
/// How long a prism charges,
/// and how close to its beam a plane burns.
pub const BEAM_CHARGE: f32 = 1.25;
/// What:
///     `BEAM_WIDE` is the width in game units of a prism's beam,
///     how close a plane must be to the line for the beam to burn it.
/// Why:
///     The prism's beam is a straight line that hurts everything along it,
///     and this width turns that line into a band a plane can be measured against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_WIDE = 1.6;
/// ```
pub const BEAM_WIDE: f32 = 1.6;
/// How far a golem's shells burst,
/// and the shortest and longest they fly in seconds.
pub const SHELL_BLAST: f32 = 11.0;
/// What:
///     `SHELL_TIME` is the shortest and longest flight time in seconds of a golem's shell,
///     as a pair:
///     shortest first and longest second.
///     The siblings a reader might expect are a small struct with named fields or two separate constants.
/// Why:
///     A golem lobs shells over cover and picks a flight time from the distance,
///     clamped into this pair so a shell neither arrives at once nor hangs in the air too long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELL_TIME = [1.1, 3.0] as const;
/// // use .0 for the shortest time and .1 for the longest
/// ```
pub const SHELL_TIME: (f32, f32) = (1.1, 3.0);
/// How long a seeker burns.
pub const SEEKER_TIME: f32 = 4.2;
/// Mines notice you from this far.
pub const MINE_SEES: f32 = 260.0;
/// How much your pilots mind a mine that they pass with room to spare:
/// 0.5 is what they mind other machines.
pub const MINE_SHY: f32 = 0.12;
/// A mine goes off when a plane comes this close,
/// and hurts this far.
pub const MINE_NEAR: f32 = 9.0;
/// What:
///     `MINE_BLAST` is the radius in game units of a mine's explosion,
///     how far it hurts planes and how large the blast is drawn.
/// Why:
///     A plane within this distance of a mine that goes off takes harm,
///     so it sets how far a pilot has to keep from a floating mine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINE_BLAST = 15.0;
/// ```
pub const MINE_BLAST: f32 = 15.0;
/// Half width,
/// half length and half height of the part of a plane that shots can hit,
/// as shares of PLANE_SIZE,
/// with the shot itself counted in.
pub const SHOT_HIT: [f32; 3] = [0.78, 0.72, 0.33];
