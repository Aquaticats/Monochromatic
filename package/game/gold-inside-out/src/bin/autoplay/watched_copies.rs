//! How each enemy flyer fared while one of your planes was near.
//!
//! What:
//!     `watched_copies.rs` holds `Copy`,
//!     the record of one enemy flyer's time near your planes:
//!     how long it was near,
//!     seen,
//!     behind,
//!     in the sights,
//!     loaded and quiet,
//!     and how much harm it dealt and took;
//!     and `watch`,
//!     which fills those records from the world each frame.
//! Why:
//!     The `copies` run of autoplay needs per-flyer numbers the game itself does not track,
//!     so this part reads the world beside the rules and leaves the game unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Copy = { id: number; name: string; near: number; /* ... */ alive: boolean };
//! function watch(world: World, all: Copy[], harm: [Entity, number][]): void;
//! ```

/// What:
///     `use super::*;` brings the names of the crate root `src/bin/autoplay/main.rs` this part uses:
///     from Bevy `World`,
///     `Entity`,
///     `Vec3` and `ZERO`,
///     from the game module `Upgrades`,
///     `Plane`,
///     `Body`,
///     `Scroll`,
///     `think` and `foes`.
/// Why:
///     `watch` borrows the `World` mutably to query `Plane` and `Body` entities,
///     reads the `Upgrades` and `Scroll` resources once per frame,
///     and asks `think` and `foes` how your planes see the `Foe` entities it tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body, Entity, Plane, Scroll, Upgrades, World, foes, think } from './main';
/// import { Vec3, ZERO } from 'bevy';
/// ```
use super::*;

/// How one enemy flyer fared while one of your planes was near.
#[derive(Default)]
pub(super) struct Copy {
    /// What:
    ///     `id: u32` is the enemy flyer's number:
    ///     the `id` of its `Body`,
    ///     the same number the marks and the tape use to name it.
    ///     The siblings a reader might expect are `usize` for indexing a list and `u64` for a wider counter.
    /// Why:
    ///     One copy record must follow the same flyer across frames,
    ///     and the body number is the only stable name the flyer has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: number;
    /// ```
    id: u32,
    /// What:
    ///     `name: &'static str` is the flyer kind's text name from `f.kind.name()`,
    ///     such as `"Wraith"` or `"rival Tempest"`.
    ///     The siblings a reader might expect are an owned `String` and the `FoeKind` enum itself.
    /// Why:
    ///     The copy record is printed once at the end,
    ///     and the kind names are fixed texts baked into the binary,
    ///     so a borrowed `'static` slice costs no allocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    name: &'static str,
    /// Seconds near one of yours,
    /// of those on the screen,
    /// behind the one nearest to it,
    /// and in the sights
    /// of any of yours.
    near: f32,
    /// What:
    ///     `seen: f32` adds up the seconds this flyer was on the screen,
    ///     that is with its place between two units outside the camera's visible near and far heights.
    ///     The siblings a reader might expect are a count of frames as `u32` or a `Duration`.
    /// Why:
    ///     It separates time an enemy spent where the player could see it from time it spent off screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seen: number;
    /// ```
    seen: f32,
    /// What:
    ///     `behind: f32` adds up the seconds this flyer was behind your lead plane,
    ///     measured as its place along the valley being smaller than the plane's.
    ///     The siblings a reader might expect are a count of frames or a distance in game units.
    /// Why:
    ///     An enemy behind you has an easier shot and shows how the copies sneak up from the back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// behind: number;
    /// ```
    behind: f32,
    /// What:
    ///     `bare: f32` adds up the seconds this flyer stood in the sights of any of your planes,
    ///     as `think::in_sights` measures it.
    ///     The siblings a reader might expect are a count of frames or a share from zero to one.
    /// Why:
    ///     It tells how much time an enemy spent exposed to your guns while near your planes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bare: number;
    /// ```
    bare: f32,
    /// Loads fired,
    /// harm it did,
    /// and harm done to it.
    strikes: u32,
    /// What:
    ///     `hits: u32` counts the hits this flyer landed on your planes.
    ///     A hit is matched to this flyer by the harm amount the game reported,
    ///     since the messages carry no shooter.
    ///     The siblings a reader might expect are `usize` for a count used as an index and `f32` for a weighted share.
    /// Why:
    ///     The copy report compares how many strikes each kind of enemy copy lands against how much harm it did.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hits: number;
    /// ```
    hits: u32,
    /// What:
    ///     `dealt: f32` is the total harm this flyer did to your planes,
    ///     summed from the `Hit::Plane` messages whose amount matched its kind.
    ///     The siblings a reader might expect are `u32` for a whole count and `f64` for more precision.
    /// Why:
    ///     Hull values are `f32` in the game,
    ///     so harm is summed in the same type and lines up with the hull a plane lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dealt: number;
    /// ```
    dealt: f32,
    /// What:
    ///     `hurt: f32` is the total hull this flyer lost,
    ///     added up from the drops between frames.
    ///     The siblings a reader might expect are `u32` for whole hull points and `f64` for more precision.
    /// Why:
    ///     Comparing the harm a flyer dealt with the hull it took shows whether the copies trade well.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hurt: number;
    /// ```
    hurt: f32,
    /// What:
    ///     `hull: f32` is the hull this flyer had when it was last seen,
    ///     and zero or less once it was killed.
    ///     The siblings a reader might expect are `u32` for whole points and `f64` for more precision.
    /// Why:
    ///     The difference between frames gives `hurt`,
    ///     and the last value tells whether the flyer was killed or left the area.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hull: number;
    /// ```
    hull: f32,
    /// What:
    ///     `burst: u32` is the flyer's burst counter in the last frame,
    ///     the number of shots still to come in its current load.
    ///     The siblings a reader might expect are `usize` for indexing and `u8` for a small counter.
    /// Why:
    ///     Comparing it with this frame's value tells whether the flyer started a new load,
    ///     which counts as one strike.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// burst: number;
    /// ```
    burst: u32,
    /// What:
    ///     `volleys: u32` is the flyer's volley counter in the last frame,
    ///     for kinds that fire one shot per load instead of a burst.
    ///     The siblings a reader might expect are `usize` for indexing and `u8` for a small counter.
    /// Why:
    ///     An increase in `volleys` marks a shot fired,
    ///     which counts as one strike for those kinds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// volleys: number;
    /// ```
    volleys: u32,
    /// Seconds in which it neither fired nor lost hull:
    /// now,
    /// and the longest stretch with its middle place.
    quiet: f32,
    /// What:
    ///     `sum: Vec3` is the running sum of this flyer's places relative to your nearest plane
    ///     during the current quiet stretch.
    ///     The siblings a reader might expect are `Vec2` for two flat coordinates and separate x,
    ///     y and z fields.
    /// Why:
    ///     Divided by the quiet seconds it gives the middle place the flyer held,
    ///     which is what the report prints for its longest silent stretch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sum = { x: 0, y: 0, z: 0 };
    /// ```
    sum: Vec3,
    /// What:
    ///     `worst: (f32, Vec3)` holds the longest quiet stretch in seconds
    ///     and the middle place the flyer held during it.
    ///     The siblings a reader might expect are a small struct with named fields or two separate fields.
    /// Why:
    ///     The report wants both numbers together for the one stretch that matters most,
    ///     and a tuple keeps them paired without a new type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worst: [number, Vec3];
    /// ```
    worst: (f32, Vec3),
    /// Seconds loaded without firing.
    ready: f32,
    /// What:
    ///     `alive: bool` says whether this flyer was seen in the current frame.
    ///     The siblings a reader might expect are a count of frames as `u32` or the flyer's hull alone.
    /// Why:
    ///     `watch` clears it at the start of each frame,
    ///     so a flyer that disappears between frames is told apart from one still in the world.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// alive: boolean;
    /// ```
    alive: bool,
}
/// What:
///     `impl Copy` holds the one method `line`,
///     which turns a copy record into the single text line the report prints.
/// Why:
///     `main` prints one line per enemy flyer at the end,
///     and keeping the format here lets the record own its own report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Copy {
///   export function line(self: Copy): string;
/// }
/// ```
impl Copy {
    /// What:
    ///     `line` formats one `COPY ...` line:
    ///     the kind name with spaces replaced by underscores,
    ///     the near,
    ///     seen,
    ///     behind,
    ///     bare and ready seconds,
    ///     the strikes,
    ///     hits and harm dealt,
    ///     the hull hurt,
    ///     whether it is `left`,
    ///     `killed` or `gone`,
    ///     and the longest quiet stretch with its middle place.
    /// Why:
    ///     The `copies` run compares enemy kinds with one fixed text format,
    ///     so the same reading is easy to find in every run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line(): string {
    ///   return `COPY ${this.name.replace(/ /g, '_')} | near ... | quiet ${this.worst[0]} at ${this.worst[1]}`;
    /// }
    /// ```
    pub(super) fn line(&self) -> String {
        return format!(
            "COPY {} | near {:.1} seen {:.1} behind {:.1} bare {:.1} ready {:.1} | strikes {} hits {} dealt {:.0} | hurt {:.0} {} | quiet {:.1} at {:.0?}",
            self.name.replace(' ', "_"), self.near, self.seen, self.behind, self.bare, self.ready, self.strikes, self.hits, self.dealt, self.hurt, if self.alive { "left" } else if self.hull <= 0.0 { "killed" } else { "gone" }, self.worst.0, self.worst.1
        )
    }
}
/// What:
///     `watch` updates every `Copy` in `all` from the live world for one frame.
///     It finds the marks of your planes with `think::marks`,
///     sorts the enemy flyers by body number,
///     keeps one `Copy` per flyer and adds a new one when a flyer comes within 120 units,
///     adds the frame's time to the near,
///     seen,
///     behind,
///     bare and ready counters,
///     notices a new load or shot from the burst and volley counters,
///     resets the quiet stretch when the flyer fires,
///     loses hull or takes harm,
///     and keeps the longest quiet stretch with its middle place.
///     At the end it marks copies of flyers that vanished as killed,
///     and adds each `Hit::Plane` amount to the matching rival kind when the amount fits that kind's damage.
/// Why:
///     The `copies` run needs per-flyer numbers that the game does not track,
///     and one place that reads the world each frame keeps those numbers consistent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watch(world: World, all: Copy[], harm: [Entity, number][]): void {
///   // update every flyer copy from the world for this frame
/// }
/// ```
pub(super) fn watch(w: &mut World, all: &mut Vec<Copy>, harm: &[(Entity, f32)]) {
    let dt = 1.0 / 60.0;
    let up = w.resource::<Upgrades>().clone();
    let marks = think::marks(w.query::<(Entity, &Plane, &Body)>().iter(w), &up);
    let (y, z) = (w.resource::<Scroll>().y, w.query::<(&Plane, &Body)>().iter(w).find(|(p, _)| return p.lead).map_or(20.0, |(_, b)| return b.pos.z));
    for c in all.iter_mut() {
        c.alive = false;
    }
    let mut foes: Vec<(foes::Foe, Body)> = w.query::<(&foes::Foe, &Body)>().iter(w).filter(|(f, _)| return f.kind.flies()).map(|(f, b)| return (f.clone(), *b)).collect();
    foes.sort_by_key(|x| return x.1.id);
    for (f, b) in &foes {
        let Some(m) = marks.iter().min_by(|p, q| return p.at.distance(b.pos).total_cmp(&q.at.distance(b.pos))) else { continue };
        let d = b.pos - m.at;
        let i = match all.iter().position(|c| return c.id == b.id) {
            Some(i) => i,
            None if d.length() < 120.0 => {
                all.push(Copy { id: b.id, name: f.kind.name(), hull: f.hull, volleys: f.volleys, ..default() });
                all.len() - 1
            }
            None => continue,
        };
        let c = &mut all[i];
        c.alive = true;
        let (lost, fired) = (c.hull - f.hull, if f.stats().burst > 1 { f.burst > c.burst } else { f.volleys > c.volleys });
        c.volleys = f.volleys;
        c.hull = f.hull;
        c.hurt += lost.max(0.0);
        c.strikes += fired as u32;
        c.burst = f.burst;
        if d.length() > 120.0 {
            (c.quiet, c.sum) = (0.0, Vec3::ZERO);
            continue;
        }
        let (lo, hi) = gold_inside_out::tuning::seen(b.pos.z, z);
        c.near += dt;
        c.seen += dt * ((lo + 2.0..hi + 2.0).contains(&(b.pos.y - y))) as u32 as f32;
        c.behind += dt * (d.y < 0.0) as u32 as f32;
        c.bare += dt * marks.iter().any(|mark| return think::in_sights(mark, b.pos, f.stats().size * f.stats().hit) > 0.5) as u32 as f32;
        c.ready += dt * (f.cool <= 0.0 && f.burst == 0) as u32 as f32;
        if fired || lost > 0.0 || f.burst > 0 {
            (c.quiet, c.sum) = (0.0, Vec3::ZERO);
        } else {
            c.quiet += dt;
            c.sum += d * dt;
            if c.quiet > c.worst.0 {
                c.worst = (c.quiet, c.sum / c.quiet);
            }
        }
    }
    for c in all.iter_mut().filter(|c| return !c.alive && c.hull > 0.0 && c.near > 0.0) {
        // It was there a moment ago: whatever took it took the rest of its hull.
        c.hull = c.hull.min(0.0);
    }
    // Whose hit it was, by the harm it does.
    for (_, amount) in harm {
        let name = match amount {
            a if (a - 22.0).abs() < 0.01 => "rival Longbow",
            a if (a - 20.0).abs() < 0.01 => "rival Scythe",
            a if (a - 18.0).abs() < 0.3 => "rival Falcon",
            a if [8.0, 6.4, 5.12, 4.096].iter().any(|k| return (a - k).abs() < 0.01) => "rival Tempest",
            a if (a - 4.0).abs() < 0.01 => "rival Broadside",
            a if (a - 1.0).abs() < 0.01 => "rival Cinder",
            _ => continue,
        };
        if let Some(c) = all.iter_mut().filter(|c| return c.name == name && c.alive).min_by(|a, b| return a.quiet.total_cmp(&b.quiet)) {
            c.hits += 1;
            c.dealt += amount;
        }
    }
}
