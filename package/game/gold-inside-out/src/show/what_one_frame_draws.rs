//! What:
//!     The whole picture of one frame,
//!     built in one pass:
//!     it starts every list fresh,
//!     computes the time of day and night,
//!     hands one borrowed frame record to the parts in order
//!     (the planes and their marks,
//!     the enemy machines and wrecks,
//!     the shots,
//!     jets and fires,
//!     the arcs,
//!     beams,
//!     bits,
//!     pad arrows and building night lights),
//!     then keeps the nearest lights and casters and sets the screen's fades.
//! Why:
//!     One system must create the frame's lists,
//!     call every part in the order their sprites and lights belong in,
//!     and know the night,
//!     the clock and the fade of this frame,
//!     so somebody reads in `draw` what a frame holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Make the frame's lists and clock values, call each painter part in order, then cut lights and set fades.
//! ```

/// What:
///     `use super::*;` brings everything the staying `show.rs` holds:
///     the effects and their colours from the parts,
///     the lamp and flame helpers,
///     the pictures `plane_pic` and `rival_pic`,
///     and the crate imports of the parent such as `Sprites`,
///     `FrameLook`,
///     `BuildingLook`,
///     `Pic`,
///     `View`,
///     `Terrain`,
///     `t` and `crate::game::*`.
/// Why:
///     The frame painter reads and writes nearly every one of those names,
///     so a glob import avoids a long list that would drift apart from the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;
/// What:
///     `use super::enemy_machines_and_their_wrecks;` brings the part that draws enemy machines and wrecks.
/// Why:
///     `draw` calls its `machines` and `wrecks` parts in the frame's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as enemyMachinesAndTheirWrecks from './enemy_machines_and_their_wrecks';
/// ```
use super::enemy_machines_and_their_wrecks;
/// What:
///     `use super::light_smoke_and_night_lights;` brings the part that draws arcs,
///     beams,
///     bits,
///     pad arrows and building night lights.
/// Why:
///     `draw` calls its four parts after the shots and fires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lightSmokeAndNightLights from './light_smoke_and_night_lights';
/// ```
use super::light_smoke_and_night_lights;
/// What:
///     `use super::planes_and_their_marks;` brings the part that draws planes and the lead plane's marks.
/// Why:
///     `draw` calls its `planes` and `plane_marks` parts first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planesAndTheirMarks from './planes_and_their_marks';
/// ```
use super::planes_and_their_marks;
/// What:
///     `use super::shots_jets_and_fires;` brings the part that draws shots,
///     flame jets and fires.
/// Why:
///     `draw` calls its three parts after the wrecks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shotsJetsAndFires from './shots_jets_and_fires';
/// ```
use super::shots_jets_and_fires;
/// What:
///     `use super::what_a_frame_is_drawn_with::FrameDraw;` brings the borrowed frame record shared by all parts.
/// Why:
///     `draw` fills it with this frame's lists and world and hands it to each part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FrameDraw } from './what_a_frame_is_drawn_with';
/// ```
use super::what_a_frame_is_drawn_with::FrameDraw;

/// What:
///     `draw` builds the whole picture of one frame:
///     it starts every list fresh,
///     computes the time of day and night,
///     calls the painters of planes,
///     marks,
///     machines,
///     wrecks,
///     shots,
///     flame jets,
///     fires,
///     arcs and beams,
///     bits,
///     pad arrows and buildings in order,
///     then keeps the nearest lights and casters and sets the screen's fades.
/// Why:
///     One system must see every thing at once to sort lights and casters by distance and to know the night,
///     the clock and the fade of this frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function draw(out, look, blook, bits, view, fixed, time, mode, terrain, sites, goals, blaze,
///               scroll, up, pilot, pointer, gone, planes, foes, shots, wrecks): void {
///   // one pass over every thing, filling out.list, look.lights and look.casters
/// }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut out: ResMut<Sprites>,
    mut look: ResMut<FrameLook>,
    mut blook: ResMut<BuildingLook>,
    mut bits: ResMut<Bits>,
    view: Res<View>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    mode: Res<State<Mode>>,
    (terrain, sites, goals, blaze): (Res<Terrain>, Res<Sites>, Res<Goals>, Res<Blaze>),
    scroll: Res<Scroll>,
    (up, pilot, pointer): (Res<Upgrades>, Res<Pilot>, Res<Pointer>),
    gone: Res<Gone>,
    planes: Query<(Entity, &Plane, &Body)>,
    foes: Query<(&Foe, &Body)>,
    shots: Query<(&Shot, &Body)>,
    wrecks: Query<(&Wreck, &Body)>,
) {
    let _span = crate::frames::span(crate::frames::Part::Picture);
    let k = if matches!(mode.get(), Mode::Fly) { fixed.overstep_fraction() } else { 1.0 };
    let now = bits.clock;
    let dt = time.delta_secs();
    let title = *mode.get() == Mode::Title;
    let live = *mode.get() == Mode::Fly;
    let mut casters: Vec<(f32, CasterU)> = Vec::new();
    // The day of a game runs with its own time, so it stands still whenever the game does.
    let seconds = if title { now } else { goals.seconds + (k - 1.0) / 60.0 };
    look.hours = crate::render::daylight::hours(seconds) as f64 + look.shift;
    let night = crate::render::daylight::light(look.hours.rem_euclid(24.0) as f32).night;
    let mut lamps = Lamps { night, list: Vec::new(), beams: Vec::new() };
    {
        let mut frame = FrameDraw {
            out: &mut *out,
            lamps: &mut lamps,
            bits: &mut *bits,
            casters: &mut casters,
            view: &*view,
            terrain: &*terrain,
            sites: &*sites,
            up: &*up,
            scroll: &*scroll,
            title,
            k,
            live,
            dt,
            now,
            night,
        };
        planes_and_their_marks::planes(&mut frame, &planes);
        planes_and_their_marks::plane_marks(&mut frame, &planes, &*pilot, &*pointer);
        enemy_machines_and_their_wrecks::machines(&mut frame, &foes);
        enemy_machines_and_their_wrecks::wrecks(&mut frame, &wrecks);
        shots_jets_and_fires::shots(&mut frame, &shots);
        shots_jets_and_fires::flame_jets(&mut frame, &shots);
        shots_jets_and_fires::fires(&mut frame, &blaze);
        light_smoke_and_night_lights::arcs_and_beams(&mut frame);
        light_smoke_and_night_lights::smoke_and_sparks(&mut frame);
        light_smoke_and_night_lights::pad_arrows(&mut frame);
        light_smoke_and_night_lights::ruins_and_night_lights(&mut frame, &mut *blook);
    }

    // Only so many lamps fit. The ones next in line to be left out are dimmed, so that none of them
    // goes on and off when their order changes.
    let mut lights = lamps.list;
    lights.retain_mut(|(w, l)| {
        let z = view.project(l.pos.truncate()).1;
        *w -= z * 0.004;
        return z > 1.0
    });
    lights.sort_by(|a, b| return b.0.total_cmp(&a.0));
    let cut = lights.get(MAX_LIGHTS).map_or(f32::MIN, |l| return l.0);
    look.lights.clear();
    look.lights.extend(lights.iter().take(MAX_LIGHTS).map(|(w, l)| return LightU { col: l.col * ((w - cut) * 4.0).min(1.0), ..*l }));
    look.beams = lamps.beams;
    casters.sort_by(|a, b| return a.0.total_cmp(&b.0));
    look.casters.clear();
    look.casters.extend(casters.iter().take(MAX_CASTERS).map(|x| return x.1));
    look.time = now;

    // Fade out after the last plane is lost, and in again at the pad.
    let want = if gone.wait > 0.0 && gone.wait < GONE_TIME * 0.32 { 1.0 } else { 0.0 };
    let rate = if want > bits.dark { 1.9 } else { 1.5 };
    bits.dark += (want - bits.dark).clamp(-rate * dt, rate * dt);
    look.finish.a = Vec4::new(bits.hurt, bits.dark, 0.0, bits.white * 0.8);
}
