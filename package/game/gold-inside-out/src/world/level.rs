//! The one stage:
//! the river,
//! the ridges that cross the valley and everything built on it.
use crate::maths::Same;
use super::buildings::{Kind, Site};
use bevy::math::{Vec2, vec2};

/// A mountain ridge across the valley with one pass through it.
#[derive(Clone, Copy)]
pub struct Ridge {
    pub y: f32,
    pub tall: f32,
    pub pass_x: f32,
    pub pass_w: f32,
    pub thick: f32,
}

/// A wide stretch of water.
#[derive(Clone, Copy)]
pub struct Lake {
    pub pos: Vec2,
    pub size: Vec2,
}

/// A stretch of trodden road.
/// At the start of a game a tank stands on it.
#[derive(Clone, Copy, Debug)]
pub struct Road {
    pub a: Vec2,
    pub b: Vec2,
}
/// A stretch of the river where a gunboat lies at the start of a game.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub from: f32,
    pub to: f32,
}

pub struct Level {
    /// How far a plane can fly.
    pub start: f32,
    pub end: f32,
    pub sites: Vec<Site>,
    pub ridges: Vec<Ridge>,
    pub lakes: Vec<Lake>,
    pub roads: Vec<Road>,
    /// A golem stands on each of these at the start.
    pub walks: Vec<Road>,
    /// From here on,
    /// prisms sit on the obelisks.
    pub eyes_from: f32,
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
    pub seed: u32,
}

/// Middle of the river at a distance along the valley.
pub fn river_x(y: f32) -> f32 {
    26.0 * (y / 168.0 + 0.6).sine() + 13.0 * (y / 67.0 + 1.3).sine()
}

/// Half width of the river.
pub fn river_w(y: f32) -> f32 {
    8.5 + 2.6 * (y / 91.0).sine() + 1.6 * (y / 37.0 + 2.0).sine()
}

fn site(kind: Kind, x: f32, y: f32, r: f32, tall: f32, rot_deg: f32) -> Site {
    Site { kind, pos: vec2(x, y), r, tall, rot: rot_deg.to_radians(), base: 0.0 }
}

fn road(ax: f32, ay: f32, bx: f32, by: f32) -> Road {
    Road { a: vec2(ax, ay), b: vec2(bx, by) }
}

impl Road {
    pub fn distance(&self, p: Vec2) -> f32 {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        p.distance(self.a + d * t)
    }
}

impl Level {
    pub fn stage_one() -> Self {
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
        Level {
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
                use crate::game::foes::FoeKind::{Rival, Scarab, Wraith};
                use crate::game::planes::Kind::{Broadside, Cinder, Falcon, Longbow, Scythe, Tempest};
                vec![(-14.0, 700.0, Wraith), (18.0, 1120.0, Wraith), (-10.0, 1690.0, Wraith), (12.0, 1930.0, Scarab), (-8.0, 2240.0, Wraith), (16.0, 1770.0, Rival(Scythe)), (-16.0, 2010.0, Rival(Longbow)), (14.0, 2130.0, Rival(Tempest)), (18.0, 2310.0, Rival(Broadside)), (-14.0, 2390.0, Rival(Cinder)), (10.0, 2480.0, Rival(Falcon))]
            },
            mines: [(-20.0, 640.0, 22.0), (2.0, 648.0, 29.0), (22.0, 640.0, 20.0), (-30.0, 1000.0, 32.0), (-6.0, 1006.0, 25.0), (12.0, 996.0, 34.0), (-26.0, 1270.0, 25.0), (-6.0, 1282.0, 35.0), (16.0, 1274.0, 29.0), (34.0, 1440.0, 34.0), (2.0, 1436.0, 24.0), (-20.0, 1446.0, 37.0), (-14.0, 1626.0, 22.0), (0.0, 1634.0, 34.0), (16.0, 1624.0, 25.0), (-30.0, 1896.0, 39.0), (0.0, 1900.0, 29.0), (30.0, 1896.0, 39.0), (-16.0, 2128.0, 25.0), (4.0, 2136.0, 37.0), (20.0, 2126.0, 24.0)]
                .into_iter()
                .map(|(x, y, z)| bevy::math::vec3(x, y, z))
                .collect(),
            parts: vec![(200.0, "The lakes"), (985.0, "The violet pass"), (1800.0, "The citadel")],
            seed: 7,
        }
    }
}
