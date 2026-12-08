//! What:
//! The control that every entry of the two tables the chooser drops a name by has a kind,
//! so the sentence a person reads about the rule can name it,
//! and that the panic inside `kind_of_a_dropped_name` is unreachable by construction.
//! Why:
//! `kind_of_a_dropped_name` answers with `&'static str` and panics on an entry it does not know,
//! and the sentence that names the rule walks both tables through it.
//! The tables are this crate's own `const` arrays,
//! so no plan can put a value in them,
//! no lock can,
//! no release can,
//! and no host can.
//! The panic is reachable only by whoever edits this file,
//! and this control is the red they get at the next `cargo nextest`:
//! the walk names the entry it could not place before anything is printed,
//! so a fragment added by a later round cannot reach a person as a panic in the middle of a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const entry of [...EXCLUDED_ENDINGS, ...EXCLUDED_FRAGMENTS]) {
//!   expect(kindOfADroppedName(entry)).toBeTruthy();
//!   expect(theKindsOfNamesTheChooserDrops()).toContain(kindOfADroppedName(entry));
//! }
//! ```

use super::EXCLUDED_ENDINGS;
use super::EXCLUDED_FRAGMENTS;
use super::FOREIGN_FRAGMENTS;
use super::GPU_FRAGMENTS;
use super::kind_of_a_dropped_name;
use super::the_kinds_of_names_the_chooser_drops;

#[test]
fn every_entry_the_chooser_drops_has_a_kind_the_sentence_can_name() {
    let mut read: usize = 0;
    for entry in EXCLUDED_ENDINGS.iter().chain(EXCLUDED_FRAGMENTS.iter()) {
        // What: the kind of this entry, or the panic this control exists to meet first.
        // Why: the sentence walks the same two tables, so an entry without a kind is a refusal that cannot be built.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = kindOfADroppedName(entry);
        // ```
        let kind: &'static str = kind_of_a_dropped_name(entry);
        assert!(
            !kind.trim().is_empty(),
            "the entry {entry:?} has a kind with no words in it"
        );
        read += 1;
    }
    // What: the walk read both tables, which hold more than twenty entries between them.
    // Why: a walk that read no table would report a clean file it never looked at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(read).toBeGreaterThan(20);
    // ```
    assert!(
        read > 20,
        "the walk read {read} entries, which cannot be the chooser's two tables"
    );
    // What: the printed list names every kind the tables hold, once each.
    // Why: the sentence says "a name is also dropped when it is ...", and a kind the list leaves out is a rule a person
    //  reads half of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = theKindsOfNamesTheChooserDrops();
    // for (const kind of new Set([...]) ) expect(printed.split(kind).length - 1).toBe(1);
    // ```
    let printed: String = the_kinds_of_names_the_chooser_drops();
    let mut kinds: Vec<&'static str> = Vec::new();
    for entry in EXCLUDED_ENDINGS.iter().chain(EXCLUDED_FRAGMENTS.iter()) {
        let kind: &'static str = kind_of_a_dropped_name(entry);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    for kind in kinds {
        assert_eq!(
            printed.matches(kind).count(),
            1,
            "the printed list names {kind:?} once: {printed}"
        );
    }
}

#[test]
fn the_gpu_and_foreign_tables_are_still_what_the_sentence_calls_them() {
    // What: the two tables the sentence does not spell out, which it names as "a GPU build" and "another operating
    //  system or CPU".
    // Why: the sentence's words are only true while those tables are non-empty, and a later round that emptied one
    //  would leave the words describing a rule the chooser no longer applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(GPU_FRAGMENTS.length).toBeGreaterThan(0);
    // expect(FOREIGN_FRAGMENTS.length).toBeGreaterThan(0);
    // ```
    assert!(
        !GPU_FRAGMENTS.is_empty(),
        "the sentence names a GPU build as dropped, so the table cannot be empty"
    );
    assert!(
        !FOREIGN_FRAGMENTS.is_empty(),
        "the sentence names another operating system or CPU as dropped, so the table cannot be empty"
    );
}
