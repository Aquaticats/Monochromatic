//! The player's picture settings and how far each extra effect is turned on right now.
//!
//! What:
//!     `Want` (auto,
//!     on or off),
//!     `Quality` (the picture scale,
//!     water mirrors,
//!     smooth edges,
//!     steady blending and glow),
//!     `Extra` and `Extras` (which optional extras the game has granted and how strongly they show),
//!     `ease_extras` that fades them in and out,
//!     and `SmallPictures` marking a request for smaller pictures.
//! Why:
//!     The settings screen,
//!     the frame fitting,
//!     the glow switch and the extra-effect test all read and change these one resources,
//!     so they sit together away from the drawing systems that consume them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Resources describing picture quality and the current strength of optional effects.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Resource`,
///     `Res`,
///     `ResMut` and `Time`.
/// Why:
///     The types in this file are Bevy resources,
///     and `ease_extras` is a system whose parameters are resource guards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Resource, Res, ResMut, Time } from 'bevy';
/// ```
use bevy::prelude::*;

/// Whether something that only makes the picture nicer is there.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Want {
    /// While the card keeps up.
    #[default]
    Auto,
    /// Always on,
    /// even when the card is slow.
    On,
    /// Never on.
    Off,
}
/// What:
///     `impl Want` gives a display name and a step around the three choices.
/// Why:
///     The settings screen shows the current choice as text and cycles it when the player changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Want enum: name() and turned(dir).
/// ```
impl Want {
    /// What:
    ///     `name` returns the lowercase word shown on the settings screen for this choice.
    /// Why:
    ///     The menu prints the word directly and needs a stable spelling for each of the three states.
    pub fn name(self) -> &'static str {
        match self {
            Want::Auto => return "auto",
            Want::On => return "on",
            Want::Off => return "off",
        }
    }
    /// What:
    ///     `turned` returns the choice `dir` steps around the three-way cycle,
    ///     wrapping from off back to auto and from auto back to off.
    /// Why:
    ///     The player changes a setting with a left or right press,
    ///     and the wrap keeps the choice valid without bounds checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function turned(self: Want, dir: number): Want {
    ///   return ALL[(self + dir + 3) % 3];
    /// }
    /// ```
    pub fn turned(self, dir: i32) -> Self {
        /// The three choices in cycling order.
        const ALL: [Want; 3] = [Want::Auto, Want::On, Want::Off];
        return ALL[(self as i32 + dir).rem_euclid(3) as usize]
    }
}

/// Picture settings,
/// changeable while the game runs.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Quality {
    /// Size at which the land is drawn,
    /// compared with the window,
    /// 0.2 to 2.
    /// Planes,
    /// shots and smoke are never drawn smaller than the window.
    /// Above 1 everything is drawn bigger.
    pub scale: f32,
    /// The game picks the size:
    /// small at first,
    /// and bigger while the card keeps up.
    pub auto: bool,
    /// What water mirrors,
    /// besides the sky.
    pub reflections: Want,
    /// Whether edges are smoothed where a shape meets the land.
    pub smooth_edges: bool,
    /// Blend every frame of the ground with the ones before it.
    pub steady: bool,
    /// Whether glow and bloom are drawn around bright things.
    pub glow: Want,
}
/// Ray steps for reflections when they are on.
pub(super) const REFLECTIONS: f32 = 40.0;
/// What:
///     `impl Default for Quality` gives the settings a new game starts with.
/// Why:
///     Bevy inserts a default `Quality` resource at startup,
///     and a phone must start with a smaller picture and no mirrors while a computer starts at full quality.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultQuality: Quality = { scale: 1.0, auto: true, ... };
/// ```
impl Default for Quality {
    /// What:
    ///     `default` returns the starting picture settings,
    ///     lower on Android where a phone would only get warm.
    /// Why:
    ///     `init_resource::<Quality>()` calls this once when the game starts.
    fn default() -> Self {
        // A phone would only get warm from mirrors in the water.
        let phone = cfg!(target_os = "android");
        return Quality { scale: if phone { 0.6 } else { 1.0 }, auto: true, reflections: if phone { Want::Off } else { Want::Auto }, smooth_edges: true, steady: true, glow: Want::Auto }
    }
}

/// How much there is of each extra right now,
/// from 0 to 1.
/// They come and go softly.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Extras {
    /// How strongly glow is showing,
    /// from 0 to 1.
    pub glow: f32,
    /// How strongly water reflections are showing,
    /// from 0 to 1.
    pub water: f32,
    /// How many of those that are left to the game it wants.
    /// In the order of `Extras::ORDER`.
    pub granted: usize,
}
/// One of the optional extras that the game turns on while the card keeps up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    /// Glow and bloom around bright things.
    Glow,
    /// Mirrors in the water.
    Water,
}
/// What:
///     `impl Extras` lists the extras in order and tells which of them the game still chooses.
/// Why:
///     The upgrade test grants one extra at a time in this order,
///     and only extras set to automatic are left for it to grant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Static ORDER list and open(quality) function on Extras.
/// ```
impl Extras {
    /// What comes first shows more for what it costs.
    pub const ORDER: [Extra; 2] = [Extra::Glow, Extra::Water];
    /// Those that are left to the game.
    pub fn open(q: &Quality) -> Vec<Extra> {
        return Self::ORDER.into_iter().filter(|e| return (if *e == Extra::Glow { q.glow } else { q.reflections }) == Want::Auto).collect()
    }
}
/// What:
///     `impl Default for Extras` starts every extra fully on with all of them granted.
/// Why:
///     A new game begins with effects at full strength and none held back by the upgrade test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultExtras: Extras = { glow: 1.0, water: 1.0, granted: 2 };
/// ```
impl Default for Extras {
    /// What:
    ///     `default` returns glow and water at full strength with every extra granted.
    /// Why:
    ///     `init_resource::<Extras>()` calls this once when the game starts.
    fn default() -> Self {
        return Extras { glow: 1.0, water: 1.0, granted: Self::ORDER.len() }
    }
}
/// Slowly on,
/// a little quicker off.
pub(super) fn ease_extras(q: Res<Quality>, time: Res<Time<bevy::time::Real>>, mut x: ResMut<Extras>) {
    let granted = Extras::open(&q);
    let granted = &granted[..x.granted.min(granted.len())];
    let dt = time.delta_secs().min(0.1);
    let to = |want: Want, e: Extra, now: f32| {
        let on = want == Want::On || want == Want::Auto && granted.contains(&e);
        if on { return (now + dt / 1.6).min(1.0) } else { return (now - dt / 0.7).max(0.0) }
    };
    let new = Extras { glow: to(q.glow, Extra::Glow, x.glow), water: to(q.reflections, Extra::Water, x.water), ..*x };
    x.set_if_neq(new);
}

/// Present when the player asked for smaller pictures,
/// to save graphics memory.
#[derive(Resource)]
pub struct SmallPictures;
