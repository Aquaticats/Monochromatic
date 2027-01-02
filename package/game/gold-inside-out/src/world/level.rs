//! The one stage:
//! the river,
//! the ridges that cross the valley and everything built on it.
/// What:
///     `Same` is the trait that gives `f32` the deterministic sine and cosine of this game.
///     It offers `sine`,
///     `cosine`,
///     `tangent`,
///     `arctan` and `expo` from one built-in math library.
/// Why:
///     The river shape must be the same on every computer,
///     and the system's math functions may differ in the last digit between machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Deterministic Math.sin and Math.cos wrappers from '../maths'.
/// ```
use crate::maths::Same;
/// What:
///     Two names from the buildings module:
///     `Kind` names every building kind from `Pad` and `Spire` to the factories,
///     and `Site` places one building in the valley with its position,
///     radius,
///     height and rotation.
/// Why:
///     `site` builds a `Site` for each building in the stage list,
///     and `stage_one` names its kinds through `Kind::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, type Site } from './buildings';
/// ```
use super::buildings::{Kind, Site};
/// What:
///     Two vector names from Bevy's math module:
///     `Vec2` is a point or direction on the valley floor with `x` across and `y` along,
///     and `vec2(x, y)` builds one.
/// Why:
///     Building sites,
///     lakes and roads are flat positions on the valley floor rather than heights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Vec2 = [number, number]; function vec2(x: number, y: number): Vec2 { return [x, y]; }
/// ```
use bevy::math::{Vec2, vec2};

/// A mountain ridge across the valley with one pass through it.
#[derive(Clone, Copy)]
pub struct Ridge {
    /// Distance along the valley in world units where the ridge crosses.
    pub y: f32,
    /// Height of the ridge crest in world units above the valley floor.
    pub tall: f32,
    /// Intended position across the valley in world units where the one pass through the ridge opens.
    pub pass_x: f32,
    /// Width of the pass in world units.
    pub pass_w: f32,
    /// Thickness of the ridge along the valley in world units.
    pub thick: f32,
}

/// A wide stretch of water.
#[derive(Clone, Copy)]
pub struct Lake {
    /// Middle of the lake on the valley floor in world units.
    pub pos: Vec2,
    /// Half-size of the lake across and along the valley in world units.
    pub size: Vec2,
}

/// A stretch of trodden road.
/// At the start of a game a tank stands on it.
#[derive(Clone, Copy, Debug)]
pub struct Road {
    /// One end of the road segment in world units.
    pub a: Vec2,
    /// The other end of the road segment in world units.
    pub b: Vec2,
}
/// A stretch of the river where a gunboat lies at the start of a game.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    /// Start of the river stretch along the valley in world units.
    pub from: f32,
    /// End of the river stretch along the valley in world units.
    pub to: f32,
}

/// What:
///     `Level` is the full description of the one stage:
///     where planes may fly,
///     the building sites,
///     ridges,
///     lakes,
///     roads,
///     golem walks,
///     prism eyes,
///     boat stretches,
///     starting flyers,
///     mines,
///     part names and the noise seed.
/// Why:
///     The terrain grows the whole valley from one `Level` value,
///     and the enemy setup reads the same lists to place machines and towers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Level = { start: number; end: number; sites: Site[]; ridges: Ridge[]; lakes: Lake[]; roads: Road[]; walks: Road[]; eyes_from: number; beats: Beat[]; flyers: [number, number, FoeKind][]; mines: Vec3[]; parts: [number, string][]; seed: number };
/// ```
pub struct Level {
    /// How far a plane can fly.
    pub start: f32,
    /// Distance along the valley in world units where the stage ends.
    pub end: f32,
    /// Every building and landing pad in the valley;
    /// the index in this list is the site number the game and the scars use.
    pub sites: Vec<Site>,
    /// The mountain ridges that cross the valley.
    pub ridges: Vec<Ridge>,
    /// The wide stretches of water beside the river.
    pub lakes: Vec<Lake>,
    /// Roads where a tank stands at the start of a game.
    pub roads: Vec<Road>,
    /// A golem stands on each of these at the start.
    pub walks: Vec<Road>,
    /// From here on,
    /// prisms sit on the obelisks.
    pub eyes_from: f32,
    /// Stretches of the river where a gunboat lies at the start of a game.
    pub beats: Vec<Beat>,
    /// Flyers on guard when the game begins:
    /// across,
    /// along,
    /// kind.
    pub flyers: Vec<(f32, f32, crate::game::foes::FoeKind)>,
    /// Floating mines:
    /// place and height above the water.
    pub mines: Vec<bevy::math::Vec3>,
    /// Where each part of the valley starts,
    /// and its name.
    pub parts: Vec<(f32, &'static str)>,
    /// The seed for the land noise and the tree placement;
    /// every shape in the valley starts from it.
    pub seed: u32,
}

/// Middle of the river at a distance along the valley.
pub fn river_x(y: f32) -> f32 {
    return 26.0 * (y / 168.0 + 0.6).sine() + 13.0 * (y / 67.0 + 1.3).sine()
}

/// Half width of the river.
pub fn river_w(y: f32) -> f32 {
    return 8.5 + 2.6 * (y / 91.0).sine() + 1.6 * (y / 37.0 + 2.0).sine()
}

/// What:
///     `site(kind, x, y, r, tall, rot_deg)` builds one `Site` at `(x, y)` on the valley floor.
///     `r` is its radius in world units,
///     `tall` its height,
///     and `rot_deg` its rotation in degrees converted to radians.
///     Its base height starts at zero until the terrain works it out.
/// Why:
///     The stage list is much shorter with this shorthand than with a full `Site` record for each building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function site(kind: Kind, x: number, y: number, r: number, tall: number, rotDeg: number): Site {
///   return { kind, pos: vec2(x, y), r, tall, rot: rotDeg * Math.PI / 180, base: 0 };
/// }
/// ```
fn site(kind: Kind, x: f32, y: f32, r: f32, tall: f32, rot_deg: f32) -> Site {
    return Site { kind, pos: vec2(x, y), r, tall, rot: rot_deg.to_radians(), base: 0.0 }
}

/// What:
///     `road(ax, ay, bx, by)` builds a `Road` segment between the two points `(ax, ay)` and `(bx, by)`.
/// Why:
///     The lists of tank roads and golem walks are written as four coordinates per segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function road(ax: number, ay: number, bx: number, by: number): Road { return { a: vec2(ax, ay), b: vec2(bx, by) }; }
/// ```
fn road(ax: f32, ay: f32, bx: f32, by: f32) -> Road {
    return Road { a: vec2(ax, ay), b: vec2(bx, by) }
}

/// What:
///     The methods of a `Road` segment.
/// Why:
///     The terrain and the enemy setup ask how far a point is from a road segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Road.distance(p: Vec2): number
/// ```
impl Road {
    /// What:
    ///     `distance(p)` returns the shortest distance in world units from `p` to the road segment from `a` to `b`.
    ///     It projects `p` onto the line and clamps the projection to the segment's ends.
    /// Why:
    ///     Trees keep a set distance from roads and the tank placement uses the segment's start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// distance(p: Vec2): number {
    ///   const d = sub(this.b, this.a);
    ///   const t = clamp(dot(sub(p, this.a), d) / dot(d, d), 0, 1);
    ///   return dist(p, add(this.a, mul(d, t)));
    /// }
    /// ```
    pub fn distance(&self, p: Vec2) -> f32 {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        return p.distance(self.a + d * t)
    }
}

/// What:
///     The methods of a `Level` stage.
/// Why:
///     The game builds its one valley through this implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Level.stageOne(): Level
/// ```
impl Level {
    /// What:
    ///     `stage_one()` builds the game's one valley:
    ///     the home pad and the buildings from the lakes to the citadel,
    ///     landing pads and their factories,
    ///     ridges,
    ///     lakes,
    ///     tank roads,
    ///     golem walks,
    ///     prism eyes from `1000`,
    ///     boat stretches,
    ///     starting flyers,
    ///     floating mines,
    ///     the three part names and seed `7`.
    /// Why:
    ///     The game and every test start from this single level description.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static stageOne(): Level { return { start: 120, end: 2580, sites: [...], /* ... */ seed: 7 }; }
    /// ```
    pub fn stage_one() -> Self {
        /// What:
        ///     `use Kind::*` brings the variant names of `Kind` into scope,
        ///     so the site list writes `Pad`,
        ///     `Spire` and the other kind names without `Kind::` before each.
        /// Why:
        ///     The site list names a building kind on almost every line.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const { Pad, Obelisk, Vault, Spire, TankWorks, Shipyard, Hangar, Wall, MineWorks, Yard, Turret, Stones, Dome, Ziggurat } = Kind;
        /// ```
        use Kind::*;
        let sites = vec![
            // Home.
            site(Pad, 0.0, 150.0, 13.0, 2.2, 0.0),
            // 1. The lakes: a gentle start.
            site(Obelisk, -30.0, 300.0, 2.6, 27.0, 12.0),
            site(Obelisk, 34.0, 330.0, 2.6, 30.0, -20.0),
            site(Vault, 6.0, 392.0, 8.0, 13.0, 8.0),
            site(Spire, -38.0, 452.0, 10.0, 36.0, 0.0),
            site(TankWorks, 30.0, 500.0, 11.0, 17.0, 0.0),
            site(Spire, 40.0, 580.0, 9.0, 33.0, 0.0),
            site(Shipyard, -18.0, 598.0, 10.0, 20.0, -20.0),
            site(Hangar, 4.0, 730.0, 14.0, 19.0, 0.0),
            site(Obelisk, -44.0, 742.0, 2.8, 33.0, 0.0),
            site(Obelisk, 46.0, 770.0, 2.8, 33.0, 0.0),
            site(Pad, -26.0, 872.0, 13.0, 2.2, 0.0),
            site(Pad, 27.0, 936.0, 13.0, 2.2, 0.0),
            // 2. The violet pass: walls to climb over, a temple in the water.
            site(Wall, -34.0, 1052.0, 30.0, 23.0, 4.0),
            site(Wall, 40.0, 1066.0, 24.0, 23.0, -6.0),
            site(Hangar, 38.0, 1150.0, 14.0, 19.0, 0.0),
            site(Spire, -40.0, 1176.0, 10.0, 40.0, 0.0),
            site(MineWorks, -6.0, 1226.0, 10.0, 15.0, 0.0),
            site(Spire, 14.0, 1330.0, 10.0, 36.0, 0.0),
            site(TankWorks, -40.0, 1366.0, 11.0, 17.0, 0.0),
            site(Obelisk, 44.0, 1392.0, 2.8, 34.0, 10.0),
            site(Yard, -32.0, 1490.0, 12.0, 27.0, 8.0),
            site(Turret, -36.0, 1520.0, 4.4, 21.0, 0.0),
            site(Turret, -51.0, 1512.0, 4.4, 21.0, 0.0),
            site(Turret, -52.0, 1471.0, 4.4, 21.0, 0.0),
            site(Turret, -33.0, 1461.0, 4.4, 21.0, 0.0),
            site(Shipyard, 4.0, 1508.0, 10.0, 20.0, 20.0),
            site(Obelisk, 0.0, 1580.0, 2.8, 36.0, 0.0),
            site(Pad, 28.0, 1690.0, 13.0, 2.2, 0.0),
            site(Pad, -27.0, 1752.0, 13.0, 2.2, 0.0),
            // 3. The citadel.
            site(Wall, 0.0, 1862.0, 42.0, 25.0, 0.0),
            site(Spire, -34.0, 1930.0, 10.0, 41.0, 0.0),
            site(Hangar, 34.0, 1946.0, 14.0, 19.0, 0.0),
            site(MineWorks, 0.0, 1972.0, 10.0, 15.0, 0.0),
            site(Stones, 40.0, 2046.0, 12.0, 13.0, 0.0),
            site(Dome, -28.0, 2070.0, 15.0, 29.0, 0.0),
            site(Obelisk, 10.0, 2110.0, 2.8, 37.0, 0.0),
            site(Wall, -36.0, 2176.0, 28.0, 25.0, -4.0),
            site(Wall, 38.0, 2190.0, 26.0, 25.0, 5.0),
            site(Ziggurat, 0.0, 2290.0, 19.0, 34.0, 0.0),
            site(TankWorks, -42.0, 2300.0, 11.0, 17.0, 0.0),
            site(Yard, 42.0, 2310.0, 12.0, 27.0, 0.0),
            site(Turret, 47.0, 2338.0, 4.4, 21.0, 0.0),
            site(Turret, 32.0, 2283.0, 4.4, 21.0, 0.0),
            site(Turret, 31.0, 2339.0, 4.4, 21.0, 0.0),
            site(Turret, 49.0, 2281.0, 4.4, 21.0, 0.0),
            site(Turret, 40.0, 2264.0, 4.4, 21.0, 0.0),
            site(Vault, -40.0, 2362.0, 8.0, 13.0, 0.0),
            site(Vault, 40.0, 2370.0, 8.0, 13.0, 0.0),
            site(Pad, -28.0, 2470.0, 13.0, 2.2, 0.0),
            site(Pad, 28.0, 2530.0, 13.0, 2.2, 0.0),
        ];
        return Level {
            start: 120.0,
            end: 2580.0,
            sites,
            ridges: vec![
                Ridge { y: 660.0, tall: 34.0, pass_x: -8.0, pass_w: 30.0, thick: 20.0 },
                Ridge { y: 1000.0, tall: 25.0, pass_x: 30.0, pass_w: 32.0, thick: 16.0 },
                Ridge { y: 1278.0, tall: 39.0, pass_x: -20.0, pass_w: 30.0, thick: 20.0 },
                Ridge { y: 1440.0, tall: 30.0, pass_x: 18.0, pass_w: 32.0, thick: 18.0 },
                Ridge { y: 1630.0, tall: 40.0, pass_x: 0.0, pass_w: 32.0, thick: 20.0 },
                Ridge { y: 2130.0, tall: 34.0, pass_x: 0.0, pass_w: 40.0, thick: 14.0 },
            ],
            lakes: vec![
                Lake { pos: vec2(20.0, 230.0), size: vec2(95.0, 74.0) },
                Lake { pos: vec2(-6.0, 536.0), size: vec2(46.0, 60.0) },
                Lake { pos: vec2(10.0, 1140.0), size: vec2(56.0, 56.0) },
                Lake { pos: vec2(-4.0, 1550.0), size: vec2(50.0, 46.0) },
                Lake { pos: vec2(6.0, 2030.0), size: vec2(48.0, 50.0) },
                Lake { pos: vec2(0.0, 2430.0), size: vec2(100.0, 60.0) },
            ],
            roads: vec![
                road(-34.0, 385.0, -40.0, 420.0),
                road(20.0, 622.0, 44.0, 626.0),
                road(-26.0, 706.0, -28.0, 760.0),
                road(30.0, 700.0, 28.0, 752.0),
                road(12.0, 1040.0, 34.0, 1036.0),
                road(20.0, 1218.0, 46.0, 1222.0),
                road(-36.0, 1318.0, -18.0, 1344.0),
                road(36.0, 1340.0, 38.0, 1376.0),
                road(-8.0, 1500.0, -4.0, 1470.0),
                road(-40.0, 1832.0, -12.0, 1834.0),
                road(14.0, 1832.0, 42.0, 1834.0),
                road(24.0, 2096.0, 44.0, 2090.0),
                road(-24.0, 2246.0, -22.0, 2290.0),
                road(26.0, 2246.0, 24.0, 2290.0),
            ],
            walks: vec![road(-2.0, 1396.0, 8.0, 1400.0), road(20.0, 1904.0, 8.0, 1908.0), road(-12.0, 2086.0, -4.0, 2096.0), road(-20.0, 2216.0, -10.0, 2220.0), road(22.0, 2340.0, 12.0, 2344.0)],
            eyes_from: 1000.0,
            beats: vec![
                Beat { from: 520.0, to: 566.0 },
                Beat { from: 1536.0, to: 1566.0 },
                Beat { from: 2400.0, to: 2450.0 },
            ],
            flyers: {
                /// What:
                ///     `use FoeKind::{Rival, Scarab, Wraith}` brings three enemy kinds into scope:
                ///     `Scarab` and `Wraith` are enemy flyers,
                ///     and `Rival` wraps one of your plane kinds as an enemy copy.
                /// Why:
                ///     The flyer list names these enemy kinds without the `FoeKind::` prefix.
                ///
                /// In TS you'd write (pseudocode):
                /// ```ts
                /// const { Rival, Scarab, Wraith } = FoeKind;
                /// ```
                use crate::game::foes::FoeKind::{Rival, Scarab, Wraith};
                /// What:
                ///     `use Kind::{Broadside, Cinder, Falcon, Longbow, Scythe, Tempest}` brings six plane kinds into scope.
                /// Why:
                ///     The `Rival` entries in the flyer list name the plane that the enemy copy looks like.
                ///
                /// In TS you'd write (pseudocode):
                /// ```ts
                /// const { Broadside, Cinder, Falcon, Longbow, Scythe, Tempest } = PlaneKind;
                /// ```
                use crate::game::planes::Kind::{Broadside, Cinder, Falcon, Longbow, Scythe, Tempest};
                vec![(-14.0, 700.0, Wraith), (18.0, 1120.0, Wraith), (-10.0, 1690.0, Wraith), (12.0, 1930.0, Scarab), (-8.0, 2240.0, Wraith), (16.0, 1770.0, Rival(Scythe)), (-16.0, 2010.0, Rival(Longbow)), (14.0, 2130.0, Rival(Tempest)), (18.0, 2310.0, Rival(Broadside)), (-14.0, 2390.0, Rival(Cinder)), (10.0, 2480.0, Rival(Falcon))]
            },
            mines: [(-20.0, 640.0, 22.0), (2.0, 648.0, 29.0), (22.0, 640.0, 20.0), (-30.0, 1000.0, 32.0), (-6.0, 1006.0, 25.0), (12.0, 996.0, 34.0), (-26.0, 1270.0, 25.0), (-6.0, 1282.0, 35.0), (16.0, 1274.0, 29.0), (34.0, 1440.0, 34.0), (2.0, 1436.0, 24.0), (-20.0, 1446.0, 37.0), (-14.0, 1626.0, 22.0), (0.0, 1634.0, 34.0), (16.0, 1624.0, 25.0), (-30.0, 1896.0, 39.0), (0.0, 1900.0, 29.0), (30.0, 1896.0, 39.0), (-16.0, 2128.0, 25.0), (4.0, 2136.0, 37.0), (20.0, 2126.0, 24.0)]
                .into_iter()
                .map(|(x, y, z)| return bevy::math::vec3(x, y, z))
                .collect(),
            parts: vec![(200.0, "The lakes"), (985.0, "The violet pass"), (1800.0, "The citadel")],
            seed: 7,
        }
    }
}
