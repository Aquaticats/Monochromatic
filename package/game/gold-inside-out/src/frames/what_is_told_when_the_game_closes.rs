//! What:
//!     The lines printed when the game closes:
//!     how the frames came,
//!     how late they were and why,
//!     how the ways of drawing compared,
//!     where the time between two pictures went,
//!     and what the session was drawn with,
//!     together with the `Told` record and the `say` system that gathers it.
//! Why:
//!     Two computers can be compared by these few plain lines,
//!     and the automatic settings are judged from the same numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The end report: Told holds what was on, tell builds the text, say collects it on exit.
//! ```

/// What:
///     `use bevy::prelude::*;` brings in Bevy's prelude:
///     the resource and query handles `Res` and `Query`,
///     the local `Local` that keeps a system's value between calls,
///     the message `MessageReader`,
///     the window `Window` and `With`,
///     the size `UVec2`,
///     the clock `Time`,
///     the exit message `AppExit` and the `Resource` derive.
/// Why:
///     `say` is a Bevy system whose arguments are those handles,
///     and `Beat` is a Bevy resource.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Res, Query, Local, MessageReader, Window, With, UVec2, Time, AppExit } from '@bevy/prelude';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAdapterInfo` names and describes the graphics card that the game runs on.
/// Why:
///     The end report names the card and its driver so two computers can be told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderAdapterInfo } from '@bevy/render/renderer';
/// ```
use bevy::render::renderer::RenderAdapterInfo;
/// What:
///     `PrimaryWindow` marks the one main window of the game.
/// Why:
///     `say` asks that window for its size and whether it is full screen,
///     because it may be gone before the exit message is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrimaryWindow } from '@bevy/window';
/// ```
use bevy::window::PrimaryWindow;
/// What:
///     Four names about the picture come from `src/render/mod.rs`:
///     `Quality` is the picture size and the automatic choices,
///     `Extras` says which extra effects are on,
///     `SmallPictures` marks the small-picture mode,
///     and `between_bars` gives the picture size between screen bars.
/// Why:
///     The end report says what size the game was drawn at and what extras were on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { betweenBars } from '../render';
/// import type { Extras, Quality, SmallPictures } from '../render';
/// ```
use crate::render::{Extras, Quality, SmallPictures, between_bars};
/// What:
///     Seven names come from the timing vocabulary in `what_a_frame_is_timed_in`:
///     `Frame` is one frame's numbers,
///     `Leg` names the legs of the drawing thread,
///     `LEGS` is their count,
///     `PARTS` names the parts of the processor's work,
///     `STAGES` names the card's stages,
///     `Stage` picks one stage,
///     and `below` reads a share of a list of numbers.
/// Why:
///     The report sums and names the parts,
///     legs and stages of every frame it prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { below, Frame, Leg, LEGS, PARTS, Stage, STAGES } from './what_a_frame_is_timed_in';
/// ```
use super::what_a_frame_is_timed_in::{Frame, Leg, LEGS, PARTS, STAGES, Stage, below};
/// What:
///     Five names come from `what_the_game_records_while_it_runs`:
///     `log` gives the frame log,
///     `test_seconds` says whether the game runs under a test time,
///     `NOTES` holds what happened and in which frame,
///     `QUEUES` holds the rest of the computer's wait totals,
///     and `WAYS` names the ways of drawing.
/// Why:
///     The report reads the frames,
///     the notes,
///     the computer's queues and the names of the ways of drawing when the game closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log, NOTES, QUEUES, test_seconds, WAYS } from './what_the_game_records_while_it_runs';
/// ```
use super::what_the_game_records_while_it_runs::{NOTES, QUEUES, WAYS, log, test_seconds};
/// What:
///     Six names come from `why_a_frame_came_late`:
///     `WHYS` names every reason a frame came late,
///     `why` finds the reason of one late frame,
///     `waited` says how late the card began,
///     `usual_legs` finds how long each leg usually takes,
///     `is_late` says whether a frame is late,
///     and `repeats` finds the moments the screen showed a picture again.
/// Why:
///     The report counts late frames by reason and names what went wrong in the worst ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_late, repeats, usual_legs, waited, WHYS, why } from './why_a_frame_came_late';
/// ```
use super::why_a_frame_came_late::{WHYS, is_late, repeats, usual_legs, waited, why};
/// What:
///     `Beat` is the resource that holds how many milliseconds one beat of the screen lasts.
/// Why:
///     The report counts late frames and shown-again pictures against that beat,
///     and `say` reads it when the game closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Beat } from './the_screen_beat_and_the_even_clock';
/// ```
use super::the_screen_beat_and_the_even_clock::Beat;

/// What is told about a session.
pub struct Told {
    /// Milliseconds in one beat of the screen,
    /// none when the screen does not say.
    pub beat: Option<f32>,
    /// The name of the graphics card and its driver.
    pub card: String,
    /// The size of the window at the end.
    pub window: UVec2,
    /// Whether the window was full screen.
    pub full: bool,
    /// The drawing size now,
    /// the least and the most of it,
    /// and how often it changed.
    pub size: [f32; 3],
    /// How often the drawing size changed in the session.
    pub changes: u32,
    /// The drawing size was chosen automatically.
    pub auto: bool,
    /// Everything else that was on or off.
    pub with: String,
    /// What happened,
    /// with the frame.
    pub notes: Vec<(u32, &'static str)>,
    /// See [`QUEUES`].
    pub computer: Vec<[u64; 3]>,
}
/// What:
///     `impl Told` answers how busy the rest of the computer was around one frame,
///     from the queue totals it holds.
/// Why:
///     The report adds those shares to the line about a late frame,
///     which tells a slow game from a slow computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Told {
///   export function queues(t: Told, f: Frame): [number, number] | undefined;
/// }
/// ```
impl Told {
    /// How much of the time around a frame some program had to wait for the processor and for the disk.
    fn queues(&self, f: &Frame) -> Option<[f32; 2]> {
        // The system adds it up every two seconds.
        let (from, to) = ((f.asked as u64 * 1000).saturating_sub(f.gap as u64 * 1000 + 2_000_000), f.asked as u64 * 1000 + 2_000_000);
        let a = self.computer.iter().rev().find(|q| return q[0] <= from).or(self.computer.first())?;
        let b = self.computer.iter().find(|q| return q[0] >= to).or(self.computer.last())?;
        return (b[0] > a[0]).then(|| return [1, 2].map(|k| return (b[k] - a[k]) as f32 / (b[0] - a[0]) as f32))
    }
}
/// The lines for the end.
pub fn tell(list: &[Frame], told: &Told) -> String {
    let count: Vec<usize> = (0..list.len()).filter(|&i| return list[i].flies && list[i].gap > 0.0).collect();
    if count.len() < if test_seconds().is_some() { 5 } else { 60 } {
        return String::new();
    }
    let flying: Vec<&Frame> = count.iter().map(|&i| return &list[i]).collect();
    let mut gaps: Vec<f32> = flying.iter().map(|frame| return frame.gap).collect();
    let all: f32 = gaps.iter().sum();
    let usual = below(&mut gaps, 0.5);
    let beat = told.beat.unwrap_or(usual);
    let mut ways = String::new();
    let late: Vec<usize> = count.iter().copied().filter(|&i| return is_late(&list[i], beat)).collect();
    let known = flying.iter().filter(|frame| return frame.known).count() * 2 > flying.len();
    let share = |n: usize| format!("{:.1}%", n as f32 * 100.0 / flying.len() as f32);
    let mut s = format!("How the frames came, for comparing computers:\nFrames: {} in {}:{:02} of flying, {:.1} a second", flying.len(), all as u32 / 60000, all as u32 / 1000 % 60, flying.len() as f32 / all * 1000.0);
    s += &told.beat.map_or(". The screen does not say how fast it is.".into(), |b| format!(" on a {:.0} Hz screen.", 1000.0 / b));
    s += &format!("\nLate: {} ({})", late.len(), share(late.len()));
    let legs = usual_legs(flying.iter().copied());
    let again = repeats(list, beat);
    let beats = |only: &dyn Fn(&Frame) -> bool| return again.iter().filter(|(i, _)| return only(&list[*i])).map(|a| return a.1).sum::<u32>();
    if told.beat.is_some() {
        let n = beats(&|_| return true);
        s = s.replacen("\nLate:", &format!("\nShown again because the next picture was not there: {n} times ({:.1}% of the screen's beats).\nLate:", n as f32 * 100.0 / (all / beat)), 1);
    }
    for (w, name) in WAYS.iter().enumerate().skip(1) {
        let own: Vec<&Frame> = flying.iter().copied().filter(|frame| return frame.way as usize == w).collect();
        let time: f32 = own.iter().map(|frame| return frame.gap).sum::<f32>() / 60_000.0;
        if time > 0.02 {
            let mut card: Vec<f32> = own.iter().filter(|frame| return frame.known).map(|frame| return frame.card()).collect();
            let mut cpu: Vec<f32> = own.iter().map(|frame| return frame.processor()).collect();
            let c = below(&mut card, 0.5);
            ways += &format!("\n- {name}: shown again {:.0} times a minute, late {:.0}, card {c:.1} ms, processor {:.1} and one in a hundred {:.1}.", beats(&|frame| return frame.way as usize == w) as f32 / time, own.iter().filter(|frame| return is_late(frame, beat)).count() as f32 / time, below(&mut cpu, 0.5), below(&mut cpu, 0.99));
        }
    }
    if !late.is_empty() {
        let mut of: Vec<(usize, &str)> = WHYS.iter().map(|(w, name)| return (late.iter().filter(|&&i| return why(list, i, beat, &legs) == *w).count(), *name)).filter(|w| return w.0 > 0).collect();
        of.sort_by_key(|w| return std::cmp::Reverse(w.0));
        s += &format!(": {}.", of.iter().map(|(n, name)| format!("{name} {n}")).collect::<Vec<_>>().join(", "));
        // When they came, in pieces of half a minute of flying.
        let mut when = vec![0; (all / 30_000.0) as usize + 1];
        let (mut t, mut at) = (0.0, vec![0.0; list.len()]);
        for &i in &count {
            t += list[i].gap;
            at[i] = t;
            when[((t / 30_000.0) as usize).min((all / 30_000.0) as usize)] += is_late(&list[i], beat) as u32;
        }
        s += &format!("\nLate in each half minute: {}.", when.iter().map(|n| return n.to_string()).collect::<Vec<_>>().join(", "));
        let mut worst = late.clone();
        worst.sort_by(|a, b| return list[*b].gap.total_cmp(&list[*a].gap));
        s += "\nThe longest:";
        for &i in worst.iter().take(5) {
            let late_frame = &list[i];
            let name = WHYS.iter().find(|w| return w.0 == why(list, i, beat, &legs)).unwrap().1;
            let mut l: Vec<(f32, &str)> = late_frame.legs.iter().copied().zip(LEGS).filter(|l| return l.0 > beat * 0.2).collect();
            l.sort_by(|a, b| return b.0.total_cmp(&a.0));
            s += &format!("\n- {:.0} ms at {}:{:04.1}: {name} ({}", late_frame.gap, at[i] as u32 / 60000, at[i] / 1000.0 % 60.0, l.iter().map(|(ms, leg)| format!("{leg} {ms:.0}")).collect::<Vec<_>>().join(", "));
            if late_frame.legs[Leg::Game as usize] > beat * 0.5 {
                let rest = late_frame.game - late_frame.parts.iter().sum::<f32>();
                let most = late_frame.parts.iter().copied().zip(PARTS).chain([(rest, "the rest of the game"), (late_frame.window, "the window's events")]).max_by(|a, b| return a.0.total_cmp(&b.0)).unwrap();
                s += &format!(", there most of it {} {:.0}", most.1, most.0);
            }
            if known {
                let near = i.saturating_sub(4)..i;
                s += &format!("; the card worked {:.0}, began {:.0} late and waited {:.0} for the desktop", near.clone().map(|k| return list[k].card()).fold(0.0, f32::max), near.clone().map(|k| return waited(list, k)).fold(0.0, f32::max), near.map(|k| return list[k].stage(Stage::Held)).fold(0.0, f32::max));
            }
            s += &format!("; a sleeping thread woke {:.0} late", late_frame.still);
            if let Some(q) = told.queues(late_frame) {
                s += &format!("; around then programs waited for the processor {:.0}% and for the disk {:.0}% of the time", q[0] * 100.0, q[1] * 100.0);
            }
            s += ")";
            // What happened in the last second and a half before it.
            let before: Vec<&str> = told.notes.iter().filter(|n| return late_frame.n.wrapping_sub(n.0) < 90).map(|n| return n.1).collect();
            if !before.is_empty() {
                let mut seen = Vec::new();
                before.iter().rev().for_each(|b| if !seen.contains(b) { seen.push(*b) });
                s += &format!(", just after: {}", seen.join(", "));
            }
            s += ".";
        }
    } else {
        s += ".";
    }
    if !ways.is_empty() {
        s += &format!("\nCompared, ten seconds of each over and over:{ways}");
    }
    s += &format!("\nWhere the time between two pictures usually goes: {}.", legs.iter().zip(LEGS).map(|(ms, l)| format!("{l} {ms:.1}")).collect::<Vec<_>>().join(", "));
    if let (Some(a), Some(b)) = (told.computer.first(), told.computer.last())
        && b[0] > a[0]
    {
        let part = |k: usize| return (b[k] - a[k]) as f32 / (b[0] - a[0]) as f32 * 100.0;
        s += &format!("\nThe rest of the computer: some program waited for the processor {:.0}% of the time, and for the disk {:.0}%.", part(1), part(2));
    }
    let two = |x: &dyn Fn(&Frame) -> f32, only: &dyn Fn(&Frame) -> bool| {
        let mut v: Vec<f32> = flying.iter().filter(|frame| return only(frame)).map(|frame| return x(frame)).collect();
        return format!("{:.1} ms a frame, and the slowest in a hundred {:.1}", below(&mut v, 0.5), below(&mut v, 0.99))
    };
    let part = |x: &dyn Fn(&Frame) -> f32, only: &dyn Fn(&Frame) -> bool| {
        let mut v: Vec<f32> = flying.iter().filter(|frame| return only(frame)).map(|frame| return x(frame)).collect();
        return below(&mut v, 0.5)
    };
    s += &format!("\nProcessor: {}: ", two(&|frame| return frame.processor(), &|_| return true));
    s += &(0..PARTS.len()).map(|k| format!("{} {:.1}", PARTS[k], part(&|frame| return frame.parts[k], &|_| return true))).chain([format!("orders for the card {:.1}", part(&|frame| return frame.orders, &|_| return true))]).collect::<Vec<_>>().join(", ");
    s += ".";
    if known {
        s += &format!("\nGraphics card: {}: ", two(&|frame| return frame.card(), &|frame| return frame.known));
        s += &(0..STAGES.len()).map(|k| format!("{} {:.1}", STAGES[k], part(&|frame| return frame.stages[k], &|frame| return frame.known))).collect::<Vec<_>>().join(", ");
        s += ".";
    } else {
        s += "\nGraphics card: it does not tell how long it takes.";
    }
    let whole_percent = |x: f32| return (x * 100.0).round();
    let drawn = between_bars(told.window).1;
    let bars = if drawn == told.window { String::new() } else { format!(", between bars, so the picture is {}x{}", drawn.x, drawn.y) };
    s += &format!("\nDrawn by {} in {} of {}x{}{bars}, the land at {}% of that size", told.card, if told.full { "a full screen" } else { "a window" }, told.window.x, told.window.y, whole_percent(told.size[0]));
    s += &match (told.auto, told.changes) {
        (true, 0) => " (automatic, it never changed)".into(),
        (true, n) => format!(" (automatic, from {}% to {}%, changed {n} times)", whole_percent(told.size[1]), whole_percent(told.size[2])),
        (false, _) => " (set by hand)".into(),
    };
    s += &format!(", {}.", told.with);
    return s
}
/// What:
///     `Sizes` remembers the smallest and largest drawing size of the session and how long each extra effect was on.
/// Why:
///     The end report says how far the automatic size moved and how much of the time glow and water reflections ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sizes = { last?: number; least: number; most: number; changes: number; seconds: number; extras: [number, number] };
/// ```
#[derive(Default)]
pub(super) struct Sizes {
    /// The drawing size seen last,
    /// none before the first frame.
    last: Option<f32>,
    /// The smallest drawing size of the session.
    least: f32,
    /// The largest drawing size of the session.
    most: f32,
    /// How often the drawing size changed.
    changes: u32,
    /// Seconds,
    /// and how many of them each extra was there.
    seconds: f32,
    /// The seconds that glow and water reflections were on.
    extras: [f32; 2],
}
/// What:
///     `say` collects the session's picture settings and runs on exit:
///     it prints the report and,
///     when `PLANE_FRAMES` is set,
///     a line of frame counts and optionally writes the frames to the file named by `PLANE_DUMP`.
/// Why:
///     The game closes itself in test runs,
///     and the end report must still reach the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function say(exit: MessageReader<AppExit>, sizes: Local<Sizes>, q: Res<Quality>, x: Res<Extras>, time: Res<Time>, small: Option<Res<SmallPictures>>, card: Option<Res<RenderAdapterInfo>>, beat: Res<Beat>, windows: Query<Window>, window: Local<[UVec2, boolean]>): void {
///   // track sizes and extras each frame, then on exit print tell(log().all(), told) and the test lines
/// }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn say(exit: MessageReader<AppExit>, mut sizes: Local<Sizes>, q: Res<Quality>, (x, time): (Res<Extras>, Res<Time<bevy::time::Real>>), small: Option<Res<SmallPictures>>, card: Option<Res<RenderAdapterInfo>>, beat: Res<Beat>, windows: Query<&Window, With<PrimaryWindow>>, mut window: Local<(UVec2, bool)>) {
    if sizes.last != Some(q.scale) {
        (sizes.least, sizes.most) = if sizes.last.is_none() { (q.scale, q.scale) } else { (sizes.least.min(q.scale), sizes.most.max(q.scale)) };
        sizes.changes += sizes.last.is_some() as u32;
        sizes.last = Some(q.scale);
    }
    sizes.seconds += time.delta_secs();
    sizes.extras[0] += x.glow * time.delta_secs();
    sizes.extras[1] += x.water * time.delta_secs();
    // The window may be gone by the time the game closes.
    if let Some(w) = windows.iter().next() {
        *window = (w.physical_size(), w.mode != bevy::window::WindowMode::Windowed);
    }
    if exit.is_empty() {
        return;
    }
    let card_text = card.map_or("an unknown card".into(), |c| if c.driver_info.is_empty() { return format!("{} ({})", c.name, c.backend) } else { return format!("{} ({}, {} {})", c.name, c.backend, c.driver, c.driver_info) });
    let had = |what: &str, i: usize| format!("{what} {:.0}% of the time", sizes.extras[i] / sizes.seconds.max(0.01) * 100.0);
    let on = |b: bool, what: &str| format!("{} {what}", if b { "with" } else { "without" });
    #[cfg(not(target_os = "android"))]
    let larger = crate::render::closeups::say();
    #[cfg(target_os = "android")]
    let larger = String::new();
    let with = [on(q.steady, "steady ground"), on(q.smooth_edges, "smooth edges"), had("glow", 0), had("water reflections", 1), if small.is_some() { "small pictures".into() } else { "full pictures".to_string() }, larger, crate::realtime::say()].into_iter().filter(|s| return !s.is_empty()).collect::<Vec<_>>().join(", ");
    let told = Told { beat: beat.0, card: card_text, window: window.0, full: window.1, size: [q.scale, sizes.least, sizes.most], changes: sizes.changes, auto: q.auto, with, notes: std::mem::take(&mut *NOTES.lock().unwrap_or_else(|e| return e.into_inner())), computer: QUEUES.lock().unwrap_or_else(|e| return e.into_inner()).clone() };
    let text = tell(&log().all(), &told);
    if test_seconds().is_some() {
        let all = log().all();
        println!("{} frames, {} in flight, {} with the card known, last {:?}", all.len(), all.iter().filter(|f| return f.flies).count(), all.iter().filter(|f| return f.known).count(), all.last());
        if let Ok(to) = std::env::var("PLANE_DUMP") {
            let lines: Vec<String> = all.iter().map(|f| return format!("{} {} {} {} {} {} {:?}", f.n, f.flies as u8, f.gap, f.game, f.window, f.card(), f.legs).replace(['[', ']', ','], "")).collect();
            let _ = std::fs::write(to, lines.join("\n"));
        }
    }
    if !text.is_empty() {
        println!("\n{text}");
    }
}
