//! What:
//!     Lines and readings that several test files use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const thread = (number: number): Line => ...;
//! ```

/// All graphs,
/// and one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrangement, FIRST_WIDTH, type Graph, WHOLE_PAGE } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    FIRST_WIDTH,
    Graph,
    WHOLE_PAGE,
};
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page } from './page.ts';
/// ```
use crate::page::Page;
/// The size of a page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PageSize } from './placing.ts';
/// ```
use crate::placing::PageSize;
/// What is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Settings } from './settings.ts';
/// ```
use crate::settings::Settings;
/// What a person changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Changes, type GraphChanges } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::{
    Changes,
    GraphChanges,
};
/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstGraph, FirstPlace, type Line, Part, type Reading, Shows, type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    FirstGraph,
    FirstPlace,
    Line,
    Part,
    Reading,
    Shows,
    Unit,
};

/// A line named `name` in the first graph `graph`.
pub fn line(
    graph: &str,
    name: &str,
    unit: Unit,
    place: u32,
) -> Line {
    return Line {
        key: format!("{graph}/{name}"),
        name: name.to_string(),
        about: format!("about {graph}"),
        unit,
        adds_up_to: None,
        shares_of_the_whole: 1,
        is_used_space: false,
        is_headline: false,
        first_graph: FirstGraph {
            key: graph.to_string(),
            title: format!("Title of {graph}"),
            stacked: false,
            starts_hidden: false,
            // Zeros in front make text sort like numbers.
            place: FirstPlace::of(Part::default(), format!("{place:06}"), Shows::default()),
        },
    };
}

/// One of the two lines of a thread of a processor with four.
pub fn thread(
    number: u32,
    name: &str,
) -> Line {
    let mut one: Line = line(
        &format!("thread {number}"),
        name,
        Unit::Percent,
        1_000 + number,
    );
    one.shares_of_the_whole = 4;
    one.adds_up_to = Some("processor use");
    one.first_graph.stacked = true;
    return one;
}

/// Both lines of such a thread.
pub fn whole_thread(number: u32) -> Vec<Line> {
    return vec![thread(number, "User"), thread(number, "System")];
}

/// A graph of these lines with nothing special about it.
pub fn graph(
    id: i32,
    lines: &[&str],
) -> Graph {
    // The key of a line begins with the name of its graph.
    let first: &str = lines.first().copied().unwrap_or_default();
    let (name, _line): (&str, &str) = first.rsplit_once('/').unwrap_or((first, ""));
    return Graph {
        id,
        name: name.to_string(),
        lines: lines.iter().map(|key| return key.to_string()).collect(),
        merged: Vec::new(),
        is_total: false,
        is_stacked: false,
        width: 2,
        height: 1,
        is_hidden: false,
        span: None,
    };
}

/// A graph made of others.
pub fn merged(
    id: i32,
    parts: Vec<Graph>,
) -> Graph {
    return Graph {
        name: format!("merged/{id}"),
        merged: parts,
        ..graph(id, &[])
    };
}

/// The used space of one pool.
pub fn space(name: &str) -> Line {
    let mut one: Line = line("space", name, Unit::Bytes, 50);
    one.is_used_space = true;
    one.adds_up_to = Some("used space");
    return one;
}

/// A reading without a natural end.
pub fn free(value: f64) -> Option<Reading> {
    return Some(Reading {
        value,
        top: None,
    });
}

/// A reading with one.
pub fn up_to(
    value: f64,
    top: f64,
) -> Option<Reading> {
    return Some(Reading {
        value,
        top: Some(top),
    });
}

/// These lines as the program knows them.
pub fn known(lines: Vec<Line>) -> KnownLines {
    let mut all: KnownLines = KnownLines::default();
    for one in lines {
        all.add(one);
    }
    return all;
}

/// What:
///     A page with these lines.
///     A twelfth of it is 100 dots,
///     and the gap 8 of them.
pub fn page_with(lines: Vec<Line>) -> Page {
    let mut page: Page = Page::default();
    page.set_size(PageSize {
        width: f32::from(WHOLE_PAGE) * 100.0 - 8.0,
        height: f32::from(WHOLE_PAGE) * 100.0 - 8.0,
        gap: 8.0,
    });
    page.learn(lines);
    return page;
}

/// What:
///     A page with so many graphs of one temperature each.
///     Six stand in a row,
///     and they are named from 0 on.
pub fn page_of(count: u32) -> Page {
    return page_with(
        (0..count)
            .map(|number| return line(&format!("chip {number}"), "one", Unit::Celsius, number))
            .collect(),
    );
}

/// How many graphs of the first size stand in a row.
pub const IN_A_ROW: u32 = (WHOLE_PAGE / FIRST_WIDTH) as u32;

/// The names of the graphs in their order.
pub fn order_of(page: &Page) -> Vec<i32> {
    return page
        .places()
        .iter()
        .map(|placed| return placed.id)
        .collect();
}

/// What:
///     Changes the graphs of a page as a command does,
///     so that it can be taken back.
pub fn change(
    page: &mut Page,
    how: impl FnOnce(&mut Arrangement),
) {
    let old: Arrangement = page.arrangement.clone();
    how(&mut page.arrangement);
    page.remember(old);
}

/// What was changed about single graphs,
/// with nothing else.
pub fn about_graphs(graphs: &[(&str, GraphChanges)]) -> Changes {
    let mut changes: Changes = Changes::default();
    for (name, about) in graphs {
        changes.graphs.push((name.to_string(), about.clone()));
    }
    return changes;
}

/// These texts as a list that owns them.
pub fn names(all: &[&str]) -> Vec<String> {
    return all.iter().map(|name| return name.to_string()).collect();
}

/// What:
///     The graphs without the numbers they have while the program runs,
///     also inside of merged ones.
/// Why:
///     Two programs give their graphs different numbers.
pub fn without_numbers(graphs: &[Graph]) -> Vec<Graph> {
    let mut all: Vec<Graph> = graphs.to_vec();
    let mut open: Vec<&mut Graph> = all.iter_mut().collect();
    while let Some(one) = open.pop() {
        one.id = 0;
        open.extend(&mut one.merged);
    }
    return all;
}

/// The settings file the owner agreed to on 2026-12-27.
pub const AGREED_FILE: &str = r##"{
  // Anything left out is as it was at the first start.
  "span_seconds": 600,
  "used_space": "amount",
  // These come first, all other graphs follow in their usual order.
  "order": ["space", "merged/1", "processor"],
  "hidden": ["pressure/cpu"],
  "graphs": {
    "processor": { "width_twelfths": 4, "height_twelfths": 2, "stacked": false },
    "processor#2": { "span_seconds": 3600 },
    "merged/1": { "made_of": ["thread/0", "thread/1"], "total": true },
    "load": { "split": true }
  }
}
"##;

/// What that file says.
pub fn agreed_settings() -> Settings {
    let mut changes: Changes = about_graphs(&[
        (
            "processor",
            GraphChanges {
                width: Some(4),
                height: Some(2),
                is_stacked: Some(false),
                ..GraphChanges::default()
            },
        ),
        (
            "processor#2",
            GraphChanges {
                span: Some(3_600),
                ..GraphChanges::default()
            },
        ),
        (
            "merged/1",
            GraphChanges {
                made_of: names(&["thread/0", "thread/1"]),
                is_total: Some(true),
                ..GraphChanges::default()
            },
        ),
        (
            "load",
            GraphChanges {
                is_split: true,
                ..GraphChanges::default()
            },
        ),
    ]);
    changes.order = names(&["space", "merged/1", "processor"]);
    changes.hidden = names(&["pressure/cpu"]);
    return Settings {
        span: 600,
        is_space_in_percent: false,
        changes,
    };
}
