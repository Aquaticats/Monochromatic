//! What:
//!     Changes a page at random again and again,
//!     writes the settings file each time,
//!     and expects the same page from a program that starts with that file.
//! Why:
//!     The file only says what is different,
//!     so a mistake in finding or in following the differences would show another page at the next start.
//!     Merging,
//!     splitting and copying can meet in more ways than anyone would write down.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a changed page', () => { ... });
//! ```

/// The graphs of a page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement, type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    Graph,
};
/// Moving,
/// resizing and stacking graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { moveTo, resize, setSpan, showTotal, stack } from './arranging.ts';
/// ```
use crate::arranging::{
    hide,
    move_to,
    resize,
    set_span,
    show_total,
    stack,
};
/// Copies of graphs,
/// and what becomes of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { duplicate, putAway } from './duplicating.ts';
/// ```
use crate::duplicating::{
    duplicate,
    put_away,
};
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { known, line, wholeThread, withoutNumbers } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    known,
    line,
    whole_thread,
    without_numbers,
};
/// Merging and taking apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { merge, takeApart } from './merging.ts';
/// ```
use crate::merging::{
    merge,
    take_apart,
};
/// What is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettings, type Settings } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    read_settings,
};
/// The text of the settings file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settingsText } from './settings_text.ts';
/// ```
use crate::settings_text::settings_text;
/// The description of a line,
/// and what a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line, type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    Line,
    Unit,
};
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// How many pages are changed.
const PAGES: u64 = 40;

/// How many changes each of them gets.
const CHANGES_OF_A_PAGE: usize = 60;

/// What:
///     Numbers without an order that are the same in every run.
/// Why:
///     A failure can be repeated by its page and step.
struct Chance {
    /// The state,
    /// from which the next number is made.
    state: u64,
}

/// The methods of chance.
impl Chance {
    /// What:
    ///     A number below this one.
    ///     `wrapping_mul` and `wrapping_add` leave out what no longer fits,
    ///     as the usual recipe for such numbers wants it.
    fn below(
        &mut self,
        end: usize,
    ) -> usize {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // The upper half is the better one.
        return (self.state >> 32) as usize % end;
    }

    /// Yes or no.
    fn is_so(&mut self) -> bool {
        return self.below(2) == 1;
    }
}

/// Threads with stacked lines,
/// chips with one to three lines,
/// and one that starts hidden.
fn all_lines() -> Vec<Line> {
    let mut lines: Vec<Line> = (0..3).flat_map(whole_thread).collect();
    for chip in 0..4_u32 {
        for sensor in 0..=chip % 3 {
            let mut one: Line = line(
                &format!("chip {chip}"),
                &format!("{sensor}"),
                Unit::Percent,
                chip,
            );
            one.first_graph.starts_hidden = chip == 3;
            lines.push(one);
        }
    }
    return lines;
}

/// Some of the graphs on the page,
/// at least one unless all are hidden.
fn some_of(
    arrangement: &Arrangement,
    chance: &mut Chance,
) -> Vec<i32> {
    let mut ids: Vec<i32> = Vec::new();
    for graph in &arrangement.graphs {
        if !graph.is_hidden && chance.below(3) == 0 {
            ids.push(graph.id);
        }
    }
    return ids;
}

/// One change as a person makes it in the window.
fn change_something(
    arrangement: &mut Arrangement,
    chance: &mut Chance,
    all: &KnownLines,
) {
    let ids: Vec<i32> = some_of(arrangement, chance);
    match chance.below(11) {
        0 => merge(arrangement, &ids, all),
        1 => {
            take_apart(arrangement, &ids, all);
        }
        2 => {
            duplicate(arrangement, &ids, all);
        }
        3 => {
            put_away(arrangement, &ids, all);
        }
        4 => {
            // What is hidden comes back, like from the menu.
            let hidden: Vec<i32> = arrangement
                .graphs
                .iter()
                .filter(|graph| return graph.is_hidden)
                .map(|graph| return graph.id)
                .collect();
            hide(arrangement, &hidden, false);
        }
        5 => stack(arrangement, &ids, chance.is_so()),
        6 => show_total(arrangement, &ids, chance.is_so()),
        7 => resize(
            arrangement,
            &ids,
            Some(chance.below(12) as u8 + 1),
            Some(chance.below(3) as u8 + 1),
        ),
        8 => set_span(arrangement, &ids, chance.is_so().then_some(60)),
        _ => {
            let position: usize = chance.below(arrangement.graphs.len() + 1);
            // `get` is `None` behind the last graph, which is a place too.
            let before: Option<i32> = arrangement
                .graphs
                .get(position)
                .map(|graph| return graph.id);
            move_to(arrangement, &ids, before);
        }
    }
}

/// What:
///     The page of a program that starts with this file.
///     It finds some lines at once and the others later,
///     and saves in between.
fn page_after_a_restart(
    text: &str,
    first: Vec<Line>,
    later: Vec<Line>,
) -> Vec<Graph> {
    let settings: Settings = read_settings(text).expect("the program wrote no mistake");
    let mut arrangement: Arrangement = Arrangement::default();
    let mut all: KnownLines = KnownLines::default();
    arrangement.follow(settings.changes.clone(), &all);
    for one in first {
        all.add(one);
    }
    arrangement.learn(&all);
    let in_between: Settings = Settings {
        changes: arrangement.changes(&all),
        ..settings
    };
    let saved: String = settings_text(&in_between, text);
    let mut next: Arrangement = Arrangement::default();
    let same: Settings = read_settings(&saved).expect("the program wrote no mistake");
    next.follow(same.changes, &all);
    for one in later {
        all.add(one);
    }
    next.learn(&all);
    return without_numbers(&next.graphs);
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every page comes back as it was', () => ...);
/// ```
#[test]
fn every_page_comes_back_as_it_was() {
    let lines: Vec<Line> = all_lines();
    let all: KnownLines = known(lines.clone());
    let mut merged: usize = 0;
    let mut copies: usize = 0;
    let mut split: usize = 0;
    let mut removed: usize = 0;
    for page in 0..PAGES {
        let mut chance: Chance = Chance {
            state: page,
        };
        let mut arrangement: Arrangement = Arrangement::default();
        arrangement.learn(&all);
        let mut text: String = String::new();
        for step in 0..CHANGES_OF_A_PAGE {
            let count: usize = arrangement.graphs.len();
            change_something(&mut arrangement, &mut chance, &all);
            removed += count.saturating_sub(arrangement.graphs.len());
            let before: Vec<Graph> = arrangement.graphs.clone();
            text = settings_text(
                &Settings {
                    changes: arrangement.changes(&all),
                    ..Settings::default()
                },
                &text,
            );
            // Building the page anew changes nothing a person can see. A removed graph stays away too.
            arrangement.learn(&all);
            assert_eq!(
                arrangement.graphs, before,
                "page {page}, step {step}\n{text}"
            );
            // A device brings all of its lines at once, and some devices come later.
            let mut late: HashSet<&str> = HashSet::new();
            for one in &lines {
                if chance.is_so() {
                    late.insert(&one.first_graph.key);
                }
            }
            let (later, first): (Vec<Line>, Vec<Line>) = lines
                .iter()
                .cloned()
                .partition(|one| return late.contains(one.first_graph.key.as_str()));
            assert_eq!(
                page_after_a_restart(&text, lines.clone(), Vec::new()),
                without_numbers(&before),
                "page {page}, step {step}\n{text}"
            );
            assert_eq!(
                page_after_a_restart(&text, first, later),
                without_numbers(&before),
                "page {page}, step {step}, late: {late:?}\n{text}"
            );
        }
        merged += text.matches("made_of").count();
        copies += text.matches("#").count();
        split += text.matches("split").count();
    }
    // Chance has to reach what this test is for.
    for (what, times) in [
        ("merged", merged),
        ("copied", copies),
        ("split", split),
        ("merged or removed", removed),
    ] {
        assert!(times > PAGES as usize, "{what}: {times}");
    }
}
