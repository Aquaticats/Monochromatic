//! Every number worth changing,
//! in one place.
//! Distances are in units (a plane is 15 wide),
//! times in seconds,
//! speeds in units per second.

use crate::maths::Same;

// --- Camera --------------------------------------------------------------------------------------
// The view is from one near point, so whatever is closer to it looks bigger: a plane grows as it
// climbs, and towers lean away from the middle of the screen.
/// Height above sea level.
pub const CAM_HEIGHT: f32 = 84.0;
/// Degrees below the horizon.
pub const CAM_PITCH: f32 = 35.5;
/// Horizontal view angle in degrees.
pub const CAM_FOV: f32 = 74.0;
/// How far the plane flies ahead of the viewpoint,
/// at the water and at the ceiling.
pub const CAM_BEHIND: [f32; 2] = [63.0, 46.0];
/// Distance along the ground from the viewpoint to a plane at some height.
pub fn behind(z: f32) -> f32 {
    CAM_BEHIND[0] + (CAM_BEHIND[1] - CAM_BEHIND[0]) * (z / CEILING).clamp(0.0, 1.0)
}
/// How far ahead of your plane a thing at height `z` comes into view,
/// on a 16:9 screen.
pub fn sight(z: f32, plane: f32) -> f32 {
    let half = ((CAM_FOV.to_radians() * 0.5).tangent() * 9.0 / 16.0).arctan();
    (CAM_HEIGHT - z).max(1.0) / (CAM_PITCH.to_radians() - half).tangent() - behind(plane)
}
/// From how far behind your plane to how far ahead of it a thing at height `z` can be seen.
/// Nothing fires from off the screen.
pub fn seen(z: f32, plane: f32) -> (f32, f32) {
    let half = ((CAM_FOV.to_radians() * 0.5).tangent() * 9.0 / 16.0).arctan();
    ((CAM_HEIGHT - z).max(1.0) / (CAM_PITCH.to_radians() + half).tangent() - behind(plane), sight(z, plane))
}
/// Widest and tallest picture shape,
/// as width / height.
/// Bars fill the rest of the window.
pub const WIDEST: f32 = 2.2;
pub const TALLEST: f32 = 1.6;

// --- Flying --------------------------------------------------------------------------------------
/// One pull for everything:
/// planes trading height for speed,
/// bombs,
/// shells and wrecks.
pub const GRAVITY: f32 = 45.0;
/// Fastest level flight.
/// A dive goes a little faster.
/// Negative means tail first.
pub const SPEED_MAX: f32 = 76.0;
pub const SPEED_DIVE: f32 = 90.0;
pub const SPEED_MIN: f32 = -30.0;
/// Speed right after take-off.
pub const SPEED_START: f32 = 34.0;
/// Speed gained and lost in a second by an empty plane while a key is held.
pub const ACCEL: f32 = 46.0;
pub const BRAKE: f32 = 60.0;
/// Share of the engine that brings back the set speed while no key is held,
/// and the seconds in
/// which speed won in a dive wears off.
pub const HOLD_PUSH: f32 = 0.35;
pub const SPARE_SPEED: f32 = 4.0;
/// How long the plane hangs still before "back" starts to fly backwards.
pub const STOP_PAUSE: f32 = 0.45;
/// Sideways speed,
/// climbing speed,
/// and the seconds an empty plane takes to answer the stick.
pub const STEER_SPEED: f32 = 52.0;
pub const CLIMB_SPEED: f32 = 30.0;
pub const ANSWER: f32 = 0.19;
/// How much weight slows a climb:
/// 0 not at all,
/// 1 in full.
pub const CLIMB_WEIGHT: f32 = 0.6;
/// Between these speeds the wings take over from the engine's lift,
/// and height starts to cost speed.
pub const WINGS_FROM: f32 = 10.0;
pub const WINGS_ALL: f32 = 42.0;
/// Share of a sudden sideways move that is lost as speed.
pub const TURN_COST: f32 = 0.05;
/// Without fuel:
/// units forward for each unit down at best,
/// the speed for that,
/// and the speed below
/// which the wings give out.
/// The last two are for an empty plane.
/// A heavy one needs more.
pub const GLIDE_RATIO: f32 = 7.0;
pub const GLIDE_BEST: f32 = 30.0;
pub const STALL: f32 = 13.0;
/// Farthest a plane goes from the middle of the screen.
pub const EDGE: f32 = 55.0;
/// Farthest from the middle at some height:
/// the whole plane stays on the screen.
pub fn edge(z: f32) -> f32 {
    let z = z.clamp(0.0, CEILING);
    let p = CAM_PITCH.to_radians();
    let depth = behind(z) * p.cosine() + (CAM_HEIGHT - z) * p.sine();
    let half = depth * (CAM_FOV.to_radians() * 0.5).tangent();
    (half * 0.95 - PLANE_SIZE * 0.94).min(EDGE)
}
/// Highest a plane goes.
pub const CEILING: f32 = 56.0;
/// Highest an enemy flyer goes.
/// As high as your planes:
/// whoever could stay above them would be safe
/// from them,
/// and they from most of his guns.
pub const FOE_CEILING: f32 = CEILING;
/// Radius of the ball around a plane's picture.
/// The wings span 1.88 times this.
/// Crash points,
/// guns,
/// engines and the reach of enemy shots all follow it.
pub const PLANE_SIZE: f32 = 8.0;
/// Room under the belly that still counts as flying.
pub const BELLY: f32 = 0.9;
/// Strongest lean in a turn and in a climb,
/// in degrees.
pub const BANK: f32 = 46.0;
pub const NOSE: f32 = 17.0;

// --- Planes --------------------------------------------------------------------------------------
/// Everything that is particular about one kind of plane,
/// apart from how its weapon works,
/// which is
/// in `game/arms`.
/// All planes of a kind have the numbers written here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Craft {
    pub name: &'static str,
    pub price: u32,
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
    pub rounds: u32,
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
pub const KESTREL: Craft = Craft { name: "Kestrel", price: PLANE_PRICE, hull: 140.0, thrust: 1.0, lag: 1.0, tank: 100.0, rounds: 420, bombs: 16, heavy: (0.21, 0.08, 0.26), shot_price: 0.12, aim: (22.0, 22.0) };
pub const TEMPEST: Craft = Craft { name: "Tempest", price: PLANE_PRICE, hull: 140.0, thrust: 1.05, lag: 0.95, tank: 100.0, rounds: 240, bombs: 16, heavy: (0.21, 0.08, 0.26), shot_price: 0.25, aim: (13.5, 30.0) };
pub const CINDER: Craft = Craft { name: "Cinder", price: PLANE_PRICE, hull: 190.0, thrust: 1.08, lag: 1.0, tank: 170.0, rounds: 0, bombs: 16, heavy: (0.21, 0.0, 0.26), shot_price: 0.0, aim: (26.0, 26.0) };
/// A heavy bomber.
/// The most a Lancaster carried weighed about six tenths of the empty machine,
/// and
/// its fuel nearly half.
pub const ANVIL: Craft = Craft { name: "Anvil", price: PLANE_PRICE, hull: 425.0, thrust: 0.86, lag: 1.45, tank: 120.0, rounds: 0, bombs: 60, heavy: (0.36, 0.0, 0.62), shot_price: 2.5, aim: (9.0, 27.0) };
pub const LONGBOW: Craft = Craft { name: "Longbow", price: PLANE_PRICE, hull: 175.0, thrust: 0.95, lag: 1.10, tank: 100.0, rounds: 48, bombs: 12, heavy: (0.21, 0.12, 0.20), shot_price: 1.6, aim: (8.0, 8.0) };
pub const SCYTHE: Craft = Craft { name: "Scythe", price: PLANE_PRICE, hull: 210.0, thrust: 1.22, lag: 0.80, tank: 100.0, rounds: 0, bombs: 12, heavy: (0.21, 0.0, 0.20), shot_price: 0.0, aim: (20.0, 20.0) };
pub const BROADSIDE: Craft = Craft { name: "Broadside", price: PLANE_PRICE, hull: 235.0, thrust: 0.94, lag: 1.20, tank: 120.0, rounds: 900, bombs: 16, heavy: (0.24, 0.14, 0.26), shot_price: 0.08, aim: (32.0, 52.0) };
pub const FALCON: Craft = Craft { name: "Falcon", price: PLANE_PRICE, hull: 140.0, thrust: 1.10, lag: 0.92, tank: 100.0, rounds: 14, bombs: 12, heavy: (0.21, 0.24, 0.20), shot_price: 5.0, aim: (30.0, 30.0) };
/// Extra hull for each hull upgrade,
/// as a share of what the plane has:
/// a heavy one gets thicker plates.
pub const HULL_STEP: f32 = 0.25;
/// Seconds without harm after a restart,
/// a take-off or a swap.
pub const SAFE_START: f32 = 2.5;
pub const SAFE_SWAP: f32 = 1.2;
/// Where the following plane flies,
/// from the lead plane.
pub const WING_SIDE: f32 = 24.0;
pub const WING_BACK: f32 = 9.0;

// --- Fuel, shots, bombs and repairs --------------------------------------------------------------
/// The amount of fuel that weights and prices are given for.
pub const FUEL: f32 = 100.0;
/// Fuel per second to keep the engine turning,
/// how much more at top speed,
/// and how much more while it carries the
/// whole weight,
/// because the plane hangs still or flies tail first.
/// Wings that carry a plane cost nothing,
/// so a
/// hover takes nearly twice as much as a cruise.
/// At two and a half times the computer lost every fifth game.
pub const BURN: f32 = 0.62;
pub const BURN_SPEED: f32 = 0.42;
pub const BURN_LIFT: f32 = 1.0;
/// Fuel lost in one second through the holes of a plane with no hull left.
/// It grows with the square
/// of the hull that is missing:
/// a scratch costs next to nothing,
/// a wreck in the air bleeds dry.
pub const LEAK: f32 = 1.7;
/// A leak this fast is worth a word to the player.
pub const LEAK_SAID: f32 = 0.2;
/// A computer pilot flies home for repairs when this share of the hull is left.
pub const HOME: f32 = 0.4;
/// Each "Bigger tanks" upgrade adds this share to fuel,
/// shots and bombs.
pub const STORES_STEP: f32 = 0.25;
/// So long a computer pilot leaves a building alone that did not suffer from it.
pub const SHY: f32 = 15.0;
/// Share of a full load at which shots count as low.
pub const LOW: f32 = 0.28;
/// Fuel is low when it is less than this many times what the nearest pad takes,
/// and this much more.
pub const LOW_FUEL: f32 = 1.6;
pub const LOW_ROOM: f32 = 9.0;
/// Gold for one unit of fuel,
/// for mending a hull of which nothing is left (the same for every kind of plane:
/// a heavy one gets more plates for it),
/// and for one bomb of the usual kind.
pub const FUEL_PRICE: f32 = 0.45;
pub const MEND_PRICE: f32 = 84.0;
pub const BOMB_PRICE: f32 = 5.0;
/// Fuel is sold in steps of this much.
/// Without gold for one step and with a dry tank you are stuck.
pub const FUEL_STEP: u32 = 5;

// --- Pads ----------------------------------------------------------------------------------------
/// Fastest touch-down that is still a landing.
/// Faster skids along the pad.
pub const LAND_SPEED: f32 = 20.0;
/// How fast a skidding plane slows down,
/// and what it costs per second.
pub const SKID_BRAKE: f32 = 60.0;
pub const SKID_DAMAGE: f32 = 14.0;
/// Height of the wheels.
pub const GEAR: f32 = 2.6;
/// Buildings to wreck before parking wins the stage.
pub const WRECKS_TO_WIN: u32 = 18;

// --- Weapons -------------------------------------------------------------------------------------
// Every kind of plane has three upgrades of its own, three steps each. The lists go by step, and the
// first number is for a new plane.
/// Kestrel:
/// guns that fire at once on each side.
pub const BOLT_GUNS: [u32; 4] = [1, 2, 3, 4];
pub const BOLT_DAMAGE: [f32; 4] = [6.0, 5.4, 5.2, 5.0];
/// How often a bullet bounces off land,
/// walls and armour before it is spent.
pub const BOLT_BOUNCES: [u8; 4] = [1, 2, 3, 4];
/// Heavier bullets:
/// harm,
/// and the share of it that is left after each bounce.
pub const BOLT_HEAVY: [f32; 4] = [1.0, 1.12, 1.25, 1.4];
pub const BOLT_KEEP: [f32; 4] = [0.55, 0.68, 0.80, 0.92];
pub const BOLT_GAP: f32 = 0.115;
pub const BOLT_SPEED: f32 = 210.0;
pub const BOLT_RANGE: f32 = 190.0;
/// Seconds that every bounce adds to the life of a bullet.
pub const BOLT_MORE: f32 = 0.25;
/// Water throws a bullet back only when it comes in flat:
/// this much of its speed downwards at most.
pub const SKIP: f32 = 0.45;

/// Tempest:
/// enemies hit by one strike.
pub const ARC_JUMPS: [u32; 4] = [2, 3, 4, 5];
/// Seconds between strikes.
pub const ARC_GAP: [f32; 4] = [0.20, 0.185, 0.165, 0.14];
/// Reach:
/// the first jump,
/// the next ones,
/// and how far to the side it can start (see `TEMPEST.aim`).
pub const ARC_RANGE: [f32; 4] = [56.0, 64.0, 75.0, 88.0];
pub const ARC_JUMP_RANGE: [f32; 4] = [24.0, 28.0, 33.0, 39.0];
pub const ARC_DAMAGE: f32 = 27.0;
/// Share of the harm that is left after each jump.
pub const ARC_LOSS: f32 = 0.8;

/// Cinder:
/// a flamethrower.
/// Two nozzles by turns,
/// a puff of burning fuel each time.
/// Puffs leave this fast,
/// on top of the plane's own movement,
/// and air takes this share of their
/// speed in a second:
/// the slower the plane flies,
/// the farther ahead of it the flame gets.
pub const FLAME_SPEED: [f32; 4] = [165.0, 185.0, 207.0, 232.0];
pub const FLAME_DRAG: f32 = 2.2;
pub const FLAME_LIFE: f32 = 0.75;
/// Not quite two steps,
/// so that rounding never makes it three.
pub const FLAME_GAP: f32 = 0.032;
/// Radius of a puff at first,
/// and when it goes out.
pub const FLAME_SIZE: (f32, f32) = (0.7, 4.4);
/// Fuel that a second of flame takes from the plane's tank.
pub const FLAME_FUEL: f32 = 2.6;
/// Harm of one puff at the nozzle;
/// it cools on its way,
/// down to a share.
pub const FLAME_DAMAGE: [f32; 4] = [4.0, 5.5, 6.7, 8.0];
pub const FLAME_COLD: f32 = 0.45;
/// Harm in a second of whatever it set on fire,
/// how much longer that burns for every puff,
/// and the
/// longest it can.
pub const FLAME_BURN: [f32; 4] = [16.0, 22.0, 26.8, 32.0];
pub const FLAME_STICK: f32 = 0.25;
pub const FLAME_STAY: [f32; 4] = [3.0, 4.5, 6.0, 8.0];
/// Fire on the ground:
/// the share of the heat it takes to light a square that one puff brings,
/// how
/// strong a fresh fire is,
/// and what every square on its way costs it,
/// on grass and among trees.
pub const FLAME_LIGHTS: f32 = 0.16;
pub const FLAME_VIGOUR: [f32; 4] = [0.50, 0.68, 0.86, 1.05];
pub const FIRE_TIRES: (f32, f32) = (0.20, 0.11);
/// How fast a burning square heats the next one:
/// 1 is all it takes.
pub const FIRE_SPREADS: f32 = 0.75;
/// Seconds that grass and trees burn.
pub const GRASS_BURNS: f32 = 4.0;
pub const TREE_BURNS: f32 = 8.0;
/// Harm in a second to machines that stand in burning ground and to walls beside it,
/// and how long
/// they burn on after it.
pub const GROUND_FIRE: (f32, f32) = (9.0, 0.6);

/// Anvil:
/// bombs one after the other.
/// Seconds between two,
/// how much more harm and blast each has than
/// the bombs of the other planes,
/// and how far fins can steer them (see `ANVIL.aim`).
pub const RACK_GAP: [f32; 4] = [0.36, 0.31, 0.27, 0.23];
pub const HEAVY_HARM: [f32; 4] = [1.45, 1.65, 1.9, 2.15];
pub const HEAVY_BLAST: [f32; 4] = [1.1, 1.22, 1.35, 1.5];

/// Longbow:
/// one shell at a time.
/// Share of its force that is left behind each thing it goes through,
/// harm,
/// and seconds to load.
pub const SLUG_KEEP: [f32; 4] = [0.50, 0.70, 0.82, 0.92];
pub const SLUG_DAMAGE: [f32; 4] = [155.0, 220.0, 270.0, 320.0];
pub const SLUG_GAP: [f32; 4] = [1.50, 1.05, 0.78, 0.62];
pub const SLUG_SPEED: f32 = 340.0;
pub const SLUG_RANGE: f32 = 260.0;
/// Speed that the kick takes from an empty plane.
pub const SLUG_KICK: f32 = 15.0;

/// Scythe:
/// how long the blade reaches,
/// seconds between two swings,
/// and how far to each side it goes.
pub const SWING_LONG: [f32; 4] = [23.0, 27.0, 31.0, 36.0];
pub const SWING_GAP: [f32; 4] = [0.85, 0.68, 0.54, 0.42];
pub const SWING_HALF: [f32; 4] = [95.0, 120.0, 150.0, 185.0];
/// The tip of a longer arm is faster,
/// and hits harder.
pub const SWING_HARM: [f32; 4] = [125.0, 138.0, 152.0, 168.0];
/// Seconds that one swing takes.
pub const SWING_TIME: f32 = 0.30;
/// How far above and below its middle the blade still cuts,
/// on top of three quarters of the target.
pub const SWING_THICK: f32 = 3.0;
/// Share of its harm that it does to walls.
pub const SWING_WALLS: f32 = 1.1;
/// Speed that the swing gives the plane,
/// the other way.
pub const SWING_KICK: f32 = 7.0;

/// Broadside:
/// guns in a row,
/// blast of a shell,
/// and how far they turn (see `BROADSIDE.aim`).
pub const BROAD_GUNS: [u32; 4] = [3, 5, 6, 8];
pub const BROAD_BLAST: [f32; 4] = [0.0, 5.0, 6.5, 8.0];
pub const BROAD_DAMAGE: f32 = 10.0;
/// Seconds until the same gun fires again.
pub const BROAD_GAP: f32 = 0.26;
pub const BROAD_SPEED: f32 = 190.0;
pub const BROAD_RANGE: f32 = 105.0;
/// Degrees below the horizon that the guns point,
/// and how far beside its target it likes to be.
pub const BROAD_DOWN: f32 = 14.0;
pub const BROAD_AWAY: f32 = 27.0;
pub const BROAD_KICK: f32 = 0.35;

/// Falcon:
/// missiles that leave together,
/// harm,
/// blast,
/// how fast they turn in degrees per second and
/// how fast they get.
pub const MISSILES: [u32; 4] = [1, 2, 3, 4];
pub const MISSILE_DAMAGE: [f32; 4] = [155.0, 180.0, 220.0, 275.0];
pub const MISSILE_BLAST: [f32; 4] = [9.0, 11.0, 13.5, 16.0];
pub const MISSILE_TURN: [f32; 4] = [75.0, 105.0, 140.0, 180.0];
pub const MISSILE_SPEED: [f32; 4] = [125.0, 140.0, 156.0, 172.0];
/// Speed as it leaves the rail,
/// and the most that its engine adds in a second.
pub const MISSILE_START: f32 = 34.0;
pub const MISSILE_PUSH: f32 = 150.0;
pub const MISSILE_RANGE: f32 = 165.0;
pub const MISSILE_LIFE: f32 = 3.2;
pub const MISSILE_GAP: f32 = 1.3;

pub const BOMB_DAMAGE: [f32; 3] = [85.0, 120.0, 165.0];
pub const BOMB_BLAST: [f32; 3] = [16.0, 19.0, 23.0];
pub const BOMB_GAP: [f32; 3] = [0.85, 0.70, 0.55];
/// How hard a bomb is pushed down as it leaves the rack.
pub const BOMB_PUSH: f32 = 6.0;
/// How far below the middle of the plane the bombs hang.
pub const RACK: f32 = 1.6;
/// How far shots bend from where you point towards an enemy,
/// in degrees.
pub const AIM_HELP: f32 = 2.5;
/// The same when nothing points the guns:
/// sideways,
/// and up or down.
pub const AIM_SIDE: f32 = 3.5;
pub const AIM_UP: f32 = 9.0;

// --- Enemies -------------------------------------------------------------------------------------
// Every enemy thinks as well as it can; only its machine holds it back. All enemies of a kind have
// the numbers written here, wherever they stand. Deeper in the valley there are other kinds.
/// What moves comes for you from anywhere in the valley.
/// What stands on a tower wakes when it is
/// this far ahead of the camera.
pub const WAKE: f32 = 330.0;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FoeStats {
    pub hull: f32,
    /// Radius of the ball around the picture,
    /// and the share of it that can be hit.
    pub size: f32,
    pub hit: f32,
    /// Top speed,
    /// and the seconds it takes to pick it up,
    /// stop or turn away.
    pub speed: f32,
    pub lag: f32,
    /// How fast the gun turns,
    /// in degrees per second,
    /// how far from straight ahead it can point,
    /// and how far it reaches.
    /// A turret points anywhere.
    pub turn: f32,
    pub cone: f32,
    pub range: f32,
    /// Seconds to load again,
    /// shots in one load,
    /// their speed and what each does to a hull.
    pub gap: f32,
    pub burst: u32,
    pub shot_speed: f32,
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
    use crate::game::planes::Kind::*;
    match k {
        Cinder => &RIVAL_CINDER,
        Longbow => &RIVAL_LONGBOW,
        Scythe => &RIVAL_SCYTHE,
        Broadside => &RIVAL_BROADSIDE,
        Falcon => &RIVAL_FALCON,
        // The enemy has no copies of the others.
        Tempest | Kestrel | Anvil => &RIVAL_TEMPEST,
    }
}
pub const RIVAL_TEMPEST: FoeStats = FoeStats { hull: 170.0, size: PLANE_SIZE, hit: 0.85, speed: 32.0, lag: 0.30, turn: 0.0, cone: 13.5, range: 54.0, gap: 2.6, burst: 3, shot_speed: 0.0, shot_damage: 8.0 };
pub const RIVAL_CINDER: FoeStats = FoeStats { hull: 210.0, size: PLANE_SIZE, hit: 0.85, speed: 26.0, lag: 0.36, turn: 0.0, cone: 20.0, range: 50.0, gap: 3.0, burst: 40, shot_speed: 0.0, shot_damage: 1.0 };
pub const RIVAL_LONGBOW: FoeStats = FoeStats { hull: 160.0, size: PLANE_SIZE, hit: 0.85, speed: 26.0, lag: 0.36, turn: 0.0, cone: 4.0, range: 140.0, gap: 3.4, burst: 1, shot_speed: 0.0, shot_damage: 22.0 };
pub const RIVAL_SCYTHE: FoeStats = FoeStats { hull: 230.0, size: PLANE_SIZE, hit: 0.85, speed: 38.0, lag: 0.24, turn: 0.0, cone: 18.0, range: 23.0, gap: 2.8, burst: 1, shot_speed: 0.0, shot_damage: 20.0 };
pub const RIVAL_BROADSIDE: FoeStats = FoeStats { hull: 220.0, size: PLANE_SIZE, hit: 0.85, speed: 28.0, lag: 0.38, turn: 0.0, cone: 24.0, range: 80.0, gap: 3.2, burst: 8, shot_speed: 0.0, shot_damage: 4.0 };
pub const RIVAL_FALCON: FoeStats = FoeStats { hull: 160.0, size: PLANE_SIZE, hit: 0.85, speed: 32.0, lag: 0.28, turn: 0.0, cone: 28.0, range: 130.0, gap: 4.0, burst: 1, shot_speed: 0.0, shot_damage: 18.0 };
/// How far a rival turns and lifts its nose to point it at you,
/// in degrees,
/// and seconds to do it.
pub const RIVAL_NOSE: (f32, f32) = (38.0, 12.0);
pub const RIVAL_TURN: f32 = 0.22;
/// Seconds that a loaded rival waits close to you for a shot.
/// Then it breaks off,
/// and comes in again
/// from your other side.
pub const RIVAL_PATIENCE: f32 = 2.0;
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
pub const BEAM_WIDE: f32 = 1.6;
/// How far a golem's shells burst,
/// and the shortest and longest they fly in seconds.
pub const SHELL_BLAST: f32 = 11.0;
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
pub const MINE_BLAST: f32 = 15.0;
/// Half width,
/// half length and half height of the part of a plane that shots can hit,
/// as shares of PLANE_SIZE,
/// with the shot itself counted in.
pub const SHOT_HIT: [f32; 3] = [0.78, 0.72, 0.33];

// --- Marks on the land ---------------------------------------------------------------------------
/// Depth of a crater as a share of its radius.
pub const CRATER_DEEP: f32 = 0.46;
/// Crater and burnt ground of bombs,
/// as shares of the blast.
pub const BOMB_CRATER: f32 = 0.30;
pub const BLAST_BURN: f32 = 0.72;
/// Burnt ground where a bolt or an enemy shot meets the land,
/// and how hot it is.
pub const BOLT_BURN: (f32, f32) = (1.5, 0.55);
pub const FOE_BURN: (f32, f32) = (3.4, 0.9);

// --- Factories -----------------------------------------------------------------------------------
/// Seconds that each kind of factory takes for its second load.
/// The first is half done when the
/// game starts,
/// and every one after it takes less time,
/// down to a limit.
pub const BUILD_TANK: f32 = 14.0;
pub const BUILD_FLYER: f32 = 10.5;
pub const BUILD_BOAT: f32 = 18.0;
pub const BUILD_MINE: f32 = 6.0;
pub const BUILD_TOWER: f32 = 13.0;
pub const FIRST_BUILT: f32 = 0.5;
pub const FASTER: f32 = 0.88;
pub const FASTEST: f32 = 0.4;
/// The alarm runs up the valley:
/// from where on a flyer still waits,
/// and how fast the alarm comes,
/// in
/// units a second.
pub const ALARM: (f32, f32) = (700.0, 12.0);
/// From these seconds on,
/// factories build stronger kinds too,
/// the strongest,
/// and copies of your planes.
pub const STRONG_FROM: f32 = 110.0;
pub const STRONGEST_FROM: f32 = 200.0;
pub const RIVALS_FROM: f32 = 260.0;
/// A factory waits while this many of its machines are still there.
pub const MOST_BUILT: usize = 10;
/// Seconds a new tower takes to rise.
pub const RISE_TIME: f32 = 6.0;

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
pub fn pays(cost: u32) -> u32 {
    cost / SCRAP
}
/// Gold that it took to build one of these.
pub fn site_cost(k: crate::world::buildings::Kind) -> u32 {
    use crate::world::buildings::Kind::*;
    match k {
        Hangar => 480,
        TankWorks => 450,
        Shipyard | Yard => 420,
        MineWorks => 390,
        Ziggurat => 420,
        // Small, but its doors are a yard thick.
        Vault => 390,
        Dome => 330,
        Spire => 270,
        Stones => 210,
        Pad | Wall => 180,
        Obelisk => 90,
        Turret => 75,
    }
}
/// The same for a machine.
pub fn foe_cost(k: crate::game::foes::FoeKind) -> u32 {
    use crate::game::foes::FoeKind::*;
    match k {
        Rival(_) => 360,
        Manta => 210,
        Golem => 180,
        Scarab | Prism { .. } => 150,
        Boat => 120,
        Crystal { .. } => 90,
        Tank => 75,
        Wraith => 60,
        Mine => 30,
        Seeker => 0,
    }
}

// --- Buildings -----------------------------------------------------------------------------------
pub struct SiteStats {
    pub hull: f32,
    /// What it pays when it falls.
    pub gold: u32,
    /// Counts towards the goal of the stage.
    pub goal: bool,
}
pub fn site_stats(k: crate::world::buildings::Kind) -> SiteStats {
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
    SiteStats { hull, gold, goal }
}
/// Gold for taking a pad.
pub fn pad_gold() -> u32 {
    pays(site_cost(crate::world::buildings::Kind::Pad))
}
/// Gold for a machine that stood in the valley when the game began.
/// What a factory builds pays nothing.
pub fn foe_gold(k: crate::game::foes::FoeKind) -> u32 {
    pays(foe_cost(k))
}
/// Seconds a building takes to come down.
pub const FALL_TIME: f32 = 1.5;

// --- Shop ----------------------------------------------------------------------------------------
/// Price of each step up from the first level.
/// The same for every upgrade of every weapon.
pub const PRICE_ARM: [u32; 3] = [130, 240, 400];
pub const PRICE_BOMBS: [u32; 2] = [160, 340];
pub const PRICE_HULL: [u32; 3] = [140, 280, 460];
pub const PRICE_WINGS: [u32; 2] = [140, 280];
pub const PRICE_STORES: [u32; 2] = [140, 280];
/// Gold paint for one plane.
/// It is lost with the plane.
pub const GOLD_PAINT: u32 = 60;
/// How much an enemy that could shoot at two planes prefers the golden one,
/// and within how many seconds
/// a shot has to be there for that:
/// a target it barely reaches is not worth it for the gold.
pub const GOLD_LURE: f32 = 2.6;
pub const GOLD_SOON: f32 = 2.0;
/// Seconds that a loaded wraith on its way to a golden plane lets others be.
pub const GOLD_WAIT: f32 = 1.5;
/// Extra steering and climbing speed for each wing upgrade.
pub const WINGS_STEP: f32 = 0.14;

// --- Day and night: looks only ---------------------------------------------------------------------
/// Seconds of a game for all 24 hours.
pub const DAY_LONG: f32 = 360.0;
/// The hour at which every new game starts.
pub const DAY_START: f32 = 8.0;
pub const SUNRISE: f32 = 5.5;
pub const SUNSET: f32 = 19.5;
/// How high the sun stands at noon,
/// in degrees.
/// The moon goes the same way at night.
pub const NOON: f32 = 58.0;

// --- Title screen --------------------------------------------------------------------------------
/// The camera glides over this stretch of the valley,
/// and starts over after it.
pub const TITLE_FROM: f32 = 60.0;
pub const TITLE_LONG: f32 = 2200.0;
