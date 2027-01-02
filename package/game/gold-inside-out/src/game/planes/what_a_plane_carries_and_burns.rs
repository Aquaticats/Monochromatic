//! What one of your planes carries,
//! how much its hull holds and how much fuel it burns.
//!
//! What:
//!     The component `Plane` holds the state of one plane,
//!     `Load` holds whole units of what it carries,
//!     `full_hull` gives the hull of a kind with its hull upgrades,
//!     `thirst` gives the fuel one second of flight costs at a speed,
//!     and `leak` gives the fuel lost through the holes in its hull.
//! Why:
//!     The rules of flight,
//!     the shop and the warning system all read and write those numbers,
//!     and each of them has one place that works out its value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Plane = { kind, status, hull, fuel, ammo, bombs, ... }; type Load = { hull, fuel, ammo, bombs };
//! ```
/// What:
///     `use super::*;` brings the shared names of `src/game/planes.rs` into this file:
///     the tuning table `t` and the plane numbers `Craft`,
///     the air state `Air`,
///     the `carry` and `weight` flight helpers,
///     the `Kind` and `Status` of a plane,
///     the arms `Feed` and `Swing`,
///     the fire state `Burns`,
///     and the shared resources `Upgrades`.
/// Why:
///     A plane's load,
///     hull and fuel use follow from its kind,
///     its upgrades and the flight model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from './index';
/// ```
use super::*;

/// What:
///     `struct Plane` is the component of one of your planes:
///     its kind,
///     status,
///     hull,
///     movement,
///     loading,
///     what is on board and whether it is painted gold.
/// Why:
///     A plane's state lives across the game's steps,
///     and the step of every plane and the shop change it in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plane = { kind, status, lead, hull, air, ahead, bank, nose, cool, bomb_cool, barrel, fuel, ammo, bombs, told, leaked, safe, flash, burns, swing, gold };
/// ```
#[derive(Component, Clone, Debug)]
pub struct Plane {
    /// What kind of plane it is.
    pub kind: Kind,
    /// Whether it flies,
    /// stands on a pad or is lost.
    pub status: Status,
    /// You fly this one.
    pub lead: bool,
    /// What is left of its hull before it breaks.
    pub hull: f32,
    /// How it moves through the air and how its engine runs.
    pub air: Air,
    /// Distance ahead of the middle of the screen,
    /// while the view catches up after a swap.
    pub ahead: f32,
    /// How far it banks into a turn,
    /// in radians.
    pub bank: f32,
    /// How far its nose points up,
    /// in radians.
    pub nose: f32,
    /// Time until its gun is loaded again.
    pub cool: f32,
    /// Time until its bombs are loaded again.
    pub bomb_cool: f32,
    /// Shots of the main weapon fired so far.
    pub barrel: u32,
    /// What is left on board.
    pub fuel: f32,
    /// Shots left in its gun.
    pub ammo: u32,
    /// Bombs left under its wings.
    pub bombs: u32,
    /// Warnings already given about fuel and about shots.
    pub told: (u8, u8),
    /// The player knows that it leaks.
    pub leaked: bool,
    /// Seconds left in which it cannot be hurt.
    pub safe: f32,
    /// How bright its last hit still flashes,
    /// from 1 down to 0.
    pub flash: f32,
    /// The fire on it,
    /// which burns its hull down over time.
    pub burns: super::blaze::Burns,
    /// For a Scythe:
    /// its blade.
    pub swing: Swing,
    /// Painted gold,
    /// all the way through.
    /// Enemies like that.
    pub gold: bool,
}

/// What:
///     The `impl Plane` block builds a plane and reads its state:
///     when its gun or bombs are ready,
///     its weight and its load,
///     and what changing to a load costs.
/// Why:
///     The shop and the rules ask one place what a plane carries and what it takes to change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plane.prototype.new(), .full(), .flying(), .turn(), .gun_ready(), .has_shots(), .bomb_ready(), .weight(), .load(), .put(), .change(), .cost()
/// ```
impl Plane {
    /// As it comes from the factory:
    /// whole,
    /// with nothing on board.
    pub fn new(kind: Kind) -> Self {
        return Plane {
            kind,
            status: Status::Parked(0),
            lead: false,
            hull: kind.craft().hull,
            air: Air::default(),
            ahead: 0.0,
            bank: 0.0,
            nose: 0.0,
            cool: 0.0,
            bomb_cool: 0.0,
            barrel: 0,
            fuel: 0.0,
            ammo: 0,
            bombs: 0,
            told: (0, 0),
            leaked: false,
            safe: 0.0,
            flash: 0.0,
            burns: default(),
            swing: default(),
            gold: false,
        }
    }
    /// With everything on board that fits.
    pub fn full(kind: Kind, up: &Upgrades) -> Self {
        let most = Load::most(kind, up);
        let mut p = Plane::new(kind);
        p.put(&most);
        return p
    }
    /// What:
    ///     `flying` says whether the plane is in the air.
    /// Why:
    ///     Only a flying plane moves on its stick and can be hit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function flying(self: Plane): boolean;
    /// ```
    pub fn flying(&self) -> bool {
        return self.status == Status::Flying
    }
    /// What:
    ///     `turn` returns the rotation of the plane from its bank and nose.
    /// Why:
    ///     Shots leave the plane turned the way its model is drawn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function turn(self: Plane): Quat;
    /// ```
    pub fn turn(&self) -> Quat {
        return Quat::from_rotation_z(-self.bank * 0.22) * Quat::from_rotation_x(self.nose) * Quat::from_rotation_y(self.bank)
    }
    /// Has the gun loaded,
    /// and is there something left to fire?
    pub fn gun_ready(&self) -> bool {
        return self.cool <= 0.0 && self.has_shots()
    }
    /// Is there anything left to fire?
    pub fn has_shots(&self) -> bool {
        match self.kind.arm().feed() {
            Feed::Shots => return self.ammo > 0,
            Feed::Fuel => return self.fuel > 0.0,
            Feed::Bombs => return self.bombs > 0,
            Feed::Nothing => return true,
        }
    }
    /// What:
    ///     `bomb_ready` says whether its bomb rack is loaded and a bomb is left.
    /// Why:
    ///     A bomb can only drop when both are true.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function bombReady(self: Plane): boolean;
    /// ```
    pub fn bomb_ready(&self) -> bool {
        return self.bomb_cool <= 0.0 && self.bombs > 0
    }
    /// Weight now,
    /// where 1 is an empty plane of this kind.
    pub fn weight(&self) -> f32 {
        return weight(self.kind.craft(), self.fuel, self.ammo, self.bombs)
    }
    /// What is on board,
    /// rounded down.
    pub fn load(&self) -> Load {
        return Load { hull: self.hull.max(0.0) as u32, fuel: self.fuel.max(0.0) as u32, ammo: self.ammo, bombs: self.bombs }
    }
    /// What:
    ///     `put` fills the plane to the load `l` in whole units and resets its warnings.
    /// Why:
    ///     A fresh plane and a plane changed to a load take the same path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function put(self: Plane, l: Load): void;
    /// ```
    fn put(&mut self, l: &Load) {
        (self.hull, self.fuel, self.ammo, self.bombs) = (l.hull as f32, l.fuel as f32, l.ammo, l.bombs);
        self.told = (0, 0);
        self.leaked = false;
    }
    /// Bring the plane to a load:
    /// buy what is missing and leave behind what is too much.
    /// Takes back
    /// nothing,
    /// and mends but never breaks.
    pub fn change(&mut self, to: &Load) {
        if to.hull as f32 > self.hull {
            self.hull = to.hull as f32;
        }
        if to.fuel != self.load().fuel {
            self.fuel = to.fuel as f32;
        }
        (self.ammo, self.bombs) = (to.ammo, to.bombs);
        self.told = (0, 0);
        self.leaked = false;
    }
    /// Gold to bring the plane to a load.
    pub fn cost(&self, to: &Load) -> u32 {
        let c = self.kind.craft();
        let more = |wanted: f32, have: f32| return (wanted - have).max(0.0);
        let fuel = if to.fuel == self.load().fuel { 0.0 } else { more(to.fuel as f32, self.fuel) };
        let hull = if to.hull == self.load().hull { 0.0 } else { more(to.hull as f32, self.hull) };
        let sum = fuel * t::FUEL_PRICE + hull / c.hull * t::MEND_PRICE + more(to.ammo as f32, self.ammo as f32) * c.shot_price + more(to.bombs as f32, self.bombs as f32) * if self.kind.arm().feed() == super::arms::Feed::Bombs { c.shot_price } else { t::BOMB_PRICE };
        return (sum - 0.001).ceil().max(0.0) as u32
    }
}

/// What a plane carries,
/// and its hull,
/// in whole units.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Load {
    /// Hull in whole units.
    pub hull: u32,
    /// Fuel in whole units.
    pub fuel: u32,
    /// Shots in whole units.
    pub ammo: u32,
    /// Bombs in whole units.
    pub bombs: u32,
}

/// What:
///     The `impl Load` block gives the most a kind of plane can carry,
///     and cuts a load down to what fits.
/// Why:
///     The shop and the spawn code must hold no more than a plane can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Load.most(kind, up); load.within(most)
/// ```
impl Load {
    /// The most a kind of plane can have.
    pub fn most(kind: Kind, up: &Upgrades) -> Self {
        let c = kind.craft();
        let more = 1.0 + t::STORES_STEP * up.stores as f32;
        return Load { hull: full_hull(kind, up) as u32, fuel: (c.tank * more) as u32, ammo: (c.rounds as f32 * more) as u32, bombs: (c.bombs as f32 * more) as u32 }
    }
    /// Never more than fits.
    pub fn within(self, m: &Load) -> Self {
        return Load { hull: self.hull.min(m.hull), fuel: self.fuel.min(m.fuel), ammo: self.ammo.min(m.ammo), bombs: self.bombs.min(m.bombs) }
    }
}

/// What:
///     `full_hull(kind, up)` returns the hull of a plane kind with its hull upgrades applied.
/// Why:
///     The hull's most and the leak through its holes both count from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullHull(kind: Kind, up: Upgrades): number;
/// ```
pub fn full_hull(kind: Kind, up: &Upgrades) -> f32 {
    return kind.craft().hull * (1.0 + t::HULL_STEP * up.hull as f32)
}

/// Fuel used in one second at a speed,
/// tail first when it is less than nothing.
/// Wings carry a plane for free once
/// it is fast enough.
/// What they don't carry the engine has to lift,
/// and that is what costs most.
pub fn thirst(speed: f32) -> f32 {
    return t::BURN + t::BURN_SPEED * (speed.abs() / t::SPEED_MAX).min(1.0) + t::BURN_LIFT * (1.0 - carry(speed))
}

/// Fuel lost in one second through the holes in the hull,
/// at any speed.
/// Only repairs stop it.
pub fn leak(p: &Plane, up: &Upgrades) -> f32 {
    let gone = 1.0 - (p.hull / full_hull(p.kind, up)).clamp(0.0, 1.0);
    return t::LEAK * gone * gone
}
