//! What:
//! Unit tests of the table of ways to read less and of the lookup that reads it.
//! Why:
//! The stopped line says one sentence per tool,
//! and a shadowed name whose sentence went missing would print a line that names no way forward,
//! which is the defect this table answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ways-to-read-less.unit.test.ts
//! describe('waysToReadLess', () => { ... });
//! ```

/// Imports the table and the lookup under test.
use super::{
    WAYS_TO_READ_LESS,
    ways_to_read_less,
};

/// Imports the list of names a shadow link is made for,
/// so the tests ask about exactly the names the crate shadows.
use crate::constants::SHADOWED_NAMES;

/// Every name this crate shadows has a sentence of its own,
/// and the sentence names an option or says that the tool has none.
#[test]
fn every_shadowed_name_says_how_to_read_less() {
    // What:     `for name in SHADOWED_NAMES` visits each shadowed name in the shipped order.
    // Why:      A shadowed name with no row would fall to the generic sentence, which names no option of that tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of SHADOWED_NAMES) { ... }
    // ```
    // What:     `ways_to_read_less("definitely-not-a-shadow")` is the sentence a name with no row gets, and
    // `assert_ne!` refuses a shadowed name that got exactly that.
    // Why:      The generic sentence names no option of any tool, so it is what a missing row looks like from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = waysToReadLess('definitely-not-a-shadow');
    // ```
    let fallback: &str = ways_to_read_less("definitely-not-a-shadow");
    for name in SHADOWED_NAMES {
        // What:     `ways_to_read_less(name)` answers the sentence for that name; `contains('`')` asks whether the
        // sentence names an option in backticks, and `starts_with("nothing")` is how a row says the tool has none.
        // Why:      The line's whole purpose is to leave the reader with something to type, or to say plainly that
        // there is nothing to type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ways = waysToReadLess(name);
        // expect(ways.includes('`') || ways.startsWith('nothing')).toBe(true);
        // ```
        let ways: &str = ways_to_read_less(name);
        assert_ne!(
            ways, fallback,
            "the sentence for {name} is the generic one, which names no option of that tool"
        );
        assert!(
            ways.contains('`') || ways.starts_with("nothing"),
            "the sentence for {name} names no option and does not say there is none: {ways}"
        );
    }
}

/// A sentence never offers a file as the way to read less:
/// the file is the shape of the incident the cap exists for.
#[test]
fn no_sentence_offers_a_file_as_the_way_to_read_less() {
    // What:     `for (name, ways) in WAYS_TO_READ_LESS` walks each row so the failure message can name the tool, and
    // `ways.contains("to a file")` asks whether that sentence sends the reader to a file.
    // Why:      A reader who follows "send it to a file" for a runaway search fills the disk, which is what issue 3474
    // did; naming fewer files to search is a different thing and stays allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, ways] of WAYS_TO_READ_LESS) { expect(ways).not.toContain('to a file'); }
    // ```
    for (name, ways) in WAYS_TO_READ_LESS {
        assert!(
            !ways.contains("to a file"),
            "the sentence for {name} sends the reader to a file, which is how the incident was caused: {ways}"
        );
    }
}

/// A sentence the line puts in the middle of its own ends in no period,
/// so the line writes one and not two.
#[test]
fn no_sentence_ends_in_a_period_of_its_own() {
    // What:     `for (name, ways) in WAYS_TO_READ_LESS` walks each row, and `ways.ends_with('.')` asks whether the
    // sentence carries the period the line adds.
    // Why:      The first built line printed `... one path per matching file.. To read all of it ...`, which is a
    // defect of a sentence composed into another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, ways] of WAYS_TO_READ_LESS) expect(ways.endsWith('.')).toBe(false);
    // ```
    for (name, ways) in WAYS_TO_READ_LESS {
        assert!(
            !ways.ends_with('.'),
            "the sentence for {name} ends in the period the line adds: {ways}"
        );
    }
}

/// Every shadowed name has exactly one row,
/// so no tool's sentence shadows another's.
#[test]
fn each_shadowed_name_has_exactly_one_row() {
    // What:     `for name in SHADOWED_NAMES` visits each shipped name and counts the rows that hold it.
    // `filter(|(tool, _)| *tool == *name)` keeps the rows for that name, and `.count()` answers how many there were.
    // `(tool, _)` takes the pair apart and ignores the sentence.
    // Why:      Two rows for one name would leave the second silently unread, so a mended sentence could sit dead in
    // the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = WAYS_TO_READ_LESS.filter(([tool]) => tool === name);
    // expect(rows).toHaveLength(1);
    // ```
    for name in SHADOWED_NAMES {
        let rows: usize = WAYS_TO_READ_LESS.iter().filter(|(tool, _)| return *tool == *name).count();
        assert_eq!(rows, 1, "the table holds {rows} sentences for {name}");
    }
}

/// The `ncdu` row says that what this cap cuts is its export to standard output,
/// because the row used to say the tool prints nothing for the cap to catch.
/// Why:
/// ncdu 2.9's manual says `-o` and `-O` write the export to standard output when the file is `-`,
/// and measured 2026-12-01T08:33:30-05:00 in the crate's test image `ncdu -o -` over a fixture of 310,501 entries wrote
/// 9,633,087 bytes directly and 8,388,608 through the shadow, which ended 124 on a document no reader can parse.
#[test]
fn the_ncdu_row_says_an_export_to_standard_output_is_what_the_cap_cuts() {
    // What:     `ways_to_read_less("ncdu")` is the sentence the stopped line carries for that tool, and the four
    // assertions are the four facts a reader needs: both export flags, that the export can go to standard output, that
    // a cut export is not valid, and that the row no longer says the tool prints nothing.
    // Why:      A reader of a capped export was told "nothing, because `ncdu` is a full-screen browser", which names no
    // way to get the export and hides that the tool was ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ways = waysToReadLess('ncdu');
    // expect(ways).toContain('`-o FILE`'); expect(ways).not.toContain('full-screen browser');
    // ```
    let ways: &str = ways_to_read_less("ncdu");
    assert!(ways.contains("`-o FILE`"), "the row must name the JSON export flag: {ways}");
    assert!(ways.contains("`-O FILE`"), "the row must name the binary export flag: {ways}");
    assert!(
        ways.contains("not a valid export"),
        "the row must say a cut export is not valid: {ways}"
    );
    assert!(
        !ways.contains("full-screen browser"),
        "the row must not say ncdu prints nothing for the cap to catch: {ways}"
    );
}

/// A name this crate does not shadow still gets a true sentence.
#[test]
fn a_name_no_row_holds_gets_a_sentence_that_names_no_option() {
    // What:     `ways_to_read_less("definitely-not-a-shadow")` is a name no row holds.
    // `WAYS_TO_READ_LESS.iter().all(|(_, ways)| return *ways != answer)` asks whether the answer differs from every
    // row's
    // sentence, so the generic answer cannot be one tool's answer by accident.
    // Why:      A link made by hand for another tool must not be told to use an option that tool may not have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = waysToReadLess('definitely-not-a-shadow');
    // expect(answer).toContain('--help');
    // expect(WAYS_TO_READ_LESS.every(([, ways]) => ways !== answer)).toBe(true);
    // ```
    let answer: &str = ways_to_read_less("definitely-not-a-shadow");
    assert!(answer.contains("--help"), "{answer}");
    let names_no_tool_s_option: bool = WAYS_TO_READ_LESS.iter().all(|(_, ways)| return *ways != answer);
    assert!(names_no_tool_s_option, "the generic answer is one tool's sentence: {answer}");
}
