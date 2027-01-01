//! What:
//!     The controls of `taking_over_names.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('takeOverNames', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './taking_over_names.ts';
/// ```
use super::*;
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
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { known, line } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    known,
    line,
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
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// A graph with two lines and one behind it.
fn arranged() -> (KnownLines, Arrangement) {
    let all: KnownLines = known(vec![
        line("load", "one", Unit::Percent, 1),
        line("load", "two", Unit::Percent, 1),
        line("other", "one", Unit::Percent, 2),
    ]);
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.learn(&all);
    return (all, arrangement);
}

/// The names of the graphs on the page,
/// after it was built anew from what is kept of it.
/// A graph that comes back that way would be in the list.
fn names_after_a_restart(
    arrangement: &Arrangement,
    all: &KnownLines,
) -> Vec<String> {
    let mut next: Arrangement = Arrangement::default();
    next.follow(arrangement.changes(all), all);
    return next
        .graphs
        .iter()
        .map(|one| return one.name.clone())
        .collect();
}

#[test]
fn a_copy_takes_the_name_of_an_original_that_is_gone() {
    let (all, mut arrangement): (KnownLines, Arrangement) = arranged();
    let load: i32 = arrangement.graphs[0].id;
    let copy: i32 = duplicate(&mut arrangement, &[load], &all)[0];
    assert_eq!(
        names_after_a_restart(&arrangement, &all),
        ["load", "load#2", "other"]
    );
    put_away(&mut arrangement, &[load], &all);
    assert_eq!(arrangement.graphs[0].id, copy);
    assert_eq!(names_after_a_restart(&arrangement, &all), ["load", "other"]);
}

#[test]
fn a_copy_that_goes_takes_nothing_with_it() {
    let (all, mut arrangement): (KnownLines, Arrangement) = arranged();
    let load: i32 = arrangement.graphs[0].id;
    let copy: i32 = duplicate(&mut arrangement, &[load], &all)[0];
    put_away(&mut arrangement, &[copy], &all);
    assert_eq!(arrangement.graphs[0].id, load);
    assert_eq!(names_after_a_restart(&arrangement, &all), ["load", "other"]);
}

/// The lines of a copy can stand in for the whole original.
#[test]
fn split_copies_take_the_names_of_the_lines() {
    let (all, mut arrangement): (KnownLines, Arrangement) = arranged();
    let load: i32 = arrangement.graphs[0].id;
    let copy: i32 = duplicate(&mut arrangement, &[load], &all)[0];
    let pieces: Vec<i32> = take_apart(&mut arrangement, &[copy], &all);
    let mut names: Vec<&str> = Vec::new();
    for one in &arrangement.graphs {
        names.push(&one.name);
    }
    assert_eq!(names, ["load", "load/one#2", "load/two#2", "other"]);
    // Together they have the same lines as the original, so it can go.
    merge(&mut arrangement, &pieces, &all);
    put_away(&mut arrangement, &[load], &all);
    assert_eq!(
        names_after_a_restart(&arrangement, &all),
        ["merged/1", "other"]
    );
    let merged: &Graph = &arrangement.graphs[0];
    assert_eq!(
        (&*merged.merged[0].name, &*merged.merged[1].name),
        ("load/one", "load/two")
    );
}

/// The other way around:
/// a whole copy stands in for lines that had graphs of their own.
#[test]
fn a_whole_copy_takes_the_name_of_a_split_graph() {
    let (all, mut arrangement): (KnownLines, Arrangement) = arranged();
    let load: i32 = arrangement.graphs[0].id;
    duplicate(&mut arrangement, &[load], &all);
    let pieces: Vec<i32> = take_apart(&mut arrangement, &[load], &all);
    merge(&mut arrangement, &pieces, &all);
    let merged: i32 = arrangement.graphs[0].id;
    put_away(&mut arrangement, &[merged], &all);
    assert_eq!(names_after_a_restart(&arrangement, &all), ["load", "other"]);
}

/// Everything was in the settings file before,
/// as after a start.
#[test]
fn a_name_of_the_file_is_free_once_its_graph_is_gone() {
    let (all, mut arrangement): (KnownLines, Arrangement) = arranged();
    let load: i32 = arrangement.graphs[0].id;
    let copy: i32 = duplicate(&mut arrangement, &[load], &all)[0];
    arrangement.graphs[0].width = 7;
    arrangement.graphs[1].span = Some(60);
    arrangement.learn(&all);
    put_away(&mut arrangement, &[load], &all);
    arrangement.learn(&all);
    let left: Vec<(i32, &str, Option<u32>)> = arrangement
        .graphs
        .iter()
        .map(|one| return (one.id, one.name.as_str(), one.span))
        .collect();
    assert_eq!(left[0], (copy, "load", Some(60)));
    assert_eq!(left.len(), 2);
}

/// Here only a whole copy has the second line,
/// and the first line has a graph of its own.
/// The copy cannot take the name of the second line,
/// so the graph with that one stays and is hidden.
#[test]
fn a_graph_whose_name_nothing_can_take_is_only_hidden() {
    let (all, mut arrangement): (KnownLines, Arrangement) = arranged();
    let load: i32 = arrangement.graphs[0].id;
    duplicate(&mut arrangement, &[load], &all);
    let pieces: Vec<i32> = take_apart(&mut arrangement, &[load], &all);
    let copy_of_the_first: i32 = duplicate(&mut arrangement, &pieces[..1], &all)[0];
    merge(&mut arrangement, &[copy_of_the_first, pieces[1]], &all);
    let merged: i32 = arrangement.graphs[1].id;
    assert_eq!(arrangement.graphs[1].name, "merged/1");
    let count: usize = arrangement.graphs.len();
    put_away(&mut arrangement, &[merged], &all);
    assert_eq!(arrangement.graphs.len(), count);
    assert!(arrangement.graphs[1].is_hidden);
}
