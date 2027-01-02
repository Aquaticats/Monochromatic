//! What:
//!     Why a frame came late,
//!     how long each leg usually takes,
//!     which frames were late,
//!     and how often the screen had to show a picture again,
//!     together with the `Reading` that the automatic settings go by.
//! Why:
//!     A late frame has a cause among the game's work,
//!     the orders,
//!     the card,
//!     the desktop,
//!     the window or the whole computer,
//!     and the report and the automatic picture size both need to tell them apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The reason enum Why and the diagnosis of the frame log.
//! ```

/// What:
///     `use super::what_the_game_records_while_it_runs::log;` brings `log`,
///     the lock that gives access to the list of the last frames.
/// Why:
///     `since` and `newest` read the newest frames of the log to answer the automatic settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log } from './what_the_game_records_while_it_runs';
/// ```
use super::what_the_game_records_while_it_runs::log;
/// What:
///     Four names come from the timing vocabulary in `what_a_frame_is_timed_in`:
///     `Frame` is one frame's numbers,
///     `Leg` names the legs of the drawing thread,
///     `LEGS` is their count,
///     and `below` reads a share of a list of numbers.
/// Why:
///     The diagnosis compares each frame's legs with the usual leg times and reads the middle of several lists with `below`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { below, Frame, Leg, LEGS } from './what_a_frame_is_timed_in';
/// ```
use super::what_a_frame_is_timed_in::{Frame, Leg, LEGS, below};

/// Why a frame came late.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The game's own work on the processor.
    Game,
    /// The drawing thread spent too long writing and handing the card its orders.
    Orders,
    /// What the card has to do for the game.
    Card,
    /// The card began late:
    /// it was busy with other programs,
    /// or with moving memory.
    Busy,
    /// The desktop held on to its pictures,
    /// though card and processor had time.
    Screen,
    /// The window's own events.
    Window,
    /// The whole computer stood still.
    Still,
}
/// What:
///     `WHYS` gives each reason its name in the end report,
///     in the same order as the variants:
///     the game's own work,
///     orders for the card,
///     the card's work for the game,
///     the card busy with something else,
///     the screen or the desktop,
///     the window's events,
///     the whole computer standing still.
/// Why:
///     The report lists how many late frames had each reason and names the worst ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHYS = [
///   [Why.Game, "the game's own work"],
///   [Why.Orders, "orders for the card"],
///   [Why.Card, "the card's work for the game"],
///   [Why.Busy, "the card busy with something else"],
///   [Why.Screen, "the screen or the desktop"],
///   [Why.Window, "the window's events"],
///   [Why.Still, "the whole computer standing still"],
/// ];
/// ```
pub(super) const WHYS: [(Why, &str); 7] = [
    (Why::Game, "the game's own work"),
    (Why::Orders, "orders for the card"),
    (Why::Card, "the card's work for the game"),
    (Why::Busy, "the card busy with something else"),
    (Why::Screen, "the screen or the desktop"),
    (Why::Window, "the window's events"),
    (Why::Still, "the whole computer standing still"),
];
/// How much later than usual the card began with a frame,
/// if that can be told.
pub(super) fn waited(list: &[Frame], i: usize) -> f32 {
    let lag = |f: &Frame| return (f.known && f.asked > 0.0).then_some(f.began - f.asked);
    let Some(own) = lag(&list[i]) else { return 0.0 };
    // The two clocks drift apart slowly, so it goes by the frames around it.
    let near = &list[i.saturating_sub(150)..(i + 150).min(list.len())];
    return (own - near.iter().filter_map(lag).fold(f64::MAX, f64::min)) as f32
}
/// `list[i]` came late,
/// and this is how long everything usually takes.
pub(super) fn why(list: &[Frame], i: usize, beat: f32, usual: &[f32; LEGS.len()]) -> Why {
    let f = &list[i];
    let over = f.gap - beat;
    if f.still > over * 0.5 {
        return Why::Still;
    }
    let more = |l: Leg| return f.legs[l as usize] - usual[l as usize];
    let own = [Leg::Orders, Leg::Driver, Leg::Game, Leg::Hand];
    let l = own.into_iter().chain([Leg::Show, Leg::Free]).max_by(|a, b| return more(*a).total_cmp(&more(*b))).unwrap();
    match l {
        Leg::Game if f.window > f.game => return Why::Window,
        Leg::Game | Leg::Hand => return Why::Game,
        Leg::Orders => return Why::Orders,
        // It waits until pictures drawn before are shown, and those had to be finished first.
        Leg::Driver | Leg::Show | Leg::Free => {
            let near = i.saturating_sub(4)..i;
            let card = near.clone().map(|k| return list[k].card()).fold(0.0, f32::max);
            // It has to be long enough to make up for a good part of the wait.
            if card > beat * 0.8 && card > over * 0.4 {
                return Why::Card
            } else if near.map(|k| return waited(list, k)).fold(0.0, f32::max) > over * 0.4 {
                return Why::Busy
            } else if l == Leg::Driver {
                return Why::Orders
            } else {
                return Why::Screen
            }
        }
    }
}
/// How long each leg usually takes.
pub(super) fn usual_legs<'a>(list: impl Iterator<Item = &'a Frame> + Clone) -> [f32; LEGS.len()] {
    return std::array::from_fn(|k| return below(&mut list.clone().map(|f| return f.legs[k]).collect::<Vec<_>>(), 0.5))
}
/// What:
///     `is_late` says whether a frame's gap is more than half again as long as the screen's beat.
/// Why:
///     The report and the automatic settings count only frames that are late by this much.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLate(f: Frame, beat: number): boolean {
///   return f.gap > beat * 1.5;
/// }
/// ```
pub(super) fn is_late(f: &Frame, beat: f32) -> bool {
    return f.gap > beat * 1.5
}

/// Where the screen had to show a picture again because the next one was not there,
/// and for how many of its beats.
/// A frame that comes late and is made up for by the next ones is none of these:
/// the pictures wait in a short row.
pub fn repeats(list: &[Frame], beat: f32) -> Vec<(usize, u32)> {
    let mut out = Vec::new();
    // How far behind the frames are, in beats, since the first one.
    let mut behind = Vec::with_capacity(list.len());
    let mut sum = 0.0;
    for f in list {
        sum += if f.flies { f.gap / beat - 1.0 } else { 0.0 };
        behind.push(sum);
    }
    let mut base = 0.0;
    for i in 0..list.len() {
        let low = behind[i..(i + 5).min(behind.len())].iter().copied().fold(f32::MAX, f32::min);
        if low > base + 0.6 {
            let n = (low - base).round().max(1.0);
            out.push((i, n as u32));
            base += n;
        }
        // The screen's beat is never quite the number it says.
        base += (behind[i] - base).clamp(-0.5, 0.5) * 0.02;
    }
    return out
}

/// How the last frames went,
/// for the automatic settings.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Reading {
    /// How many frames there were.
    pub frames: u32,
    /// Share of them that came late,
    /// without those that a smaller picture would not have helped.
    pub late: f32,
    /// How long the card takes for a frame,
    /// counted in beats of the screen,
    /// if it tells.
    /// Three in four take less.
    pub card: Option<f32>,
}
/// `list` is in order.
/// All of it counts.
pub fn reading(list: &[Frame], beat: f32) -> Reading {
    let usual = usual_legs(list.iter());
    let late = (0..list.len()).filter(|&i| return is_late(&list[i], beat) && matches!(why(list, i, beat, &usual), Why::Card | Why::Busy | Why::Screen)).count();
    let mut card: Vec<f32> = list.iter().filter(|f| return f.known).map(|f| return f.card()).collect();
    let n = list.len().max(1);
    return Reading { frames: list.len() as u32, late: late as f32 / n as f32, card: (card.len() * 3 > n).then(|| return below(&mut card, 0.75) / beat) }
}
/// The frames since number `from`,
/// as long as the valley was on the screen all the time.
pub fn since(from: u32, beat: f32) -> Option<Reading> {
    let mut v: Vec<Frame> = log().back().take(600).take_while(|f| return f.n.wrapping_sub(from) < u32::MAX / 2).copied().collect();
    v.reverse();
    return v.iter().all(|f| return f.moves).then(|| return reading(&v, beat))
}
/// The number of the newest frame.
pub fn newest() -> u32 {
    return log().back().next().map_or(0, |f| return f.n)
}
