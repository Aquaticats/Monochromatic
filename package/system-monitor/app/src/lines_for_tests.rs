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
    return Graph {
        id,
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
