//! What:
//!  The guard that an index file holds only its top doc,
//!  `mod` lines and public re-exports,
//!  the controls that make it catch the two shapes the two old indexes held
//!  (a private `use` line and an inline `mod ... { ... }` body),
//!  the controls that make it catch a `pub(in ...)` visibility on an item
//!  and an attribute and an item on the same line,
//!  and the check that the layout allow list tolerates no index item in either index.
//! Why:
//!  `package/linter/monochromatic-lint/README.md` (section "Index files hold only the index")
//!  decides what an index may hold,
//!  and the tool that splits a folder's index into one index per target folder refuses a line it cannot split
//!  (`bin/native-one-index-per-target-folder-carrying-the-lines.ts`).
//!  This control reads the two indexes the split must be able to split,
//!  so a private `use` or an inline body written back into either is red here.
//! Gotcha:
//!  The reading is of source text,
//!  one line at a time:
//!  it sees no item a macro expands to and no body a `#[cfg]` removes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // itemsAnIndexMayNotHold(text): string[]; expect(itemsAnIndexMayNotHold(indexOf('testing'))).toEqual([])
//! ```

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::source_text;

/// What:
/// The three words a public re-export opens with.
/// Why:
///  An index may hold `pub use`,
/// `pub(crate) use` and `pub(super) use`,
/// and no other `use`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUBLIC_RE_EXPORT_OPENINGS = ['pub use ', 'pub(crate) use ', 'pub(super) use '];
/// ```
const PUBLIC_RE_EXPORT_OPENINGS: &[&str] = &["pub use ", "pub(crate) use ", "pub(super) use "];

/// What:
/// The one word a `mod` declaration opens with,
/// once its visibility word is taken off.
/// Why:
///  An index's `mod` line declares a file or a folder,
///  and a line that holds a visibility word and another item,
///  as `pub(in crate) struct Hidden;` does,
///  declares no module and is an item an index may not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_MOD_DECLARATION = 'mod ';
/// ```
const A_MOD_DECLARATION: &str = "mod ";

/// What:
/// The visibility words a `mod` line may open with,
/// each one followed by the `mod` word.
/// Why:
///  A `mod` line's visibility is a word of its own,
///  so the word is taken off before the line is asked whether it declares a module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VISIBILITY_OPENINGS = ['pub ', 'pub(crate) ', 'pub(super) '];
/// ```
const VISIBILITY_OPENINGS: &[&str] = &["pub ", "pub(crate) ", "pub(super) "];

/// What:
/// The two texts a `pub(in <path>)` visibility opens with and closes at.
/// Why:
///  The path between them is the one visibility this reading cannot name in advance,
///  and the `mod` word stands after its closing mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_VISIBILITY_IN = 'pub(in ';
/// const A_VISIBILITY_IN_ENDS = ') ';
/// ```
const A_VISIBILITY_IN: &str = "pub(in ";
const A_VISIBILITY_IN_ENDS: &str = ") ";

/// What:
/// The two characters a comment line opens with,
/// which no item is read from.
/// Why:
///  A top doc and a comment are no items,
///  and a line that opens with them is read as a comment and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMENT_OPENS = '//';
/// ```
const A_COMMENT_OPENS: &str = "//";

/// What:
/// The two texts an attribute opens with,
/// the outer `#[` and the inner `#![`.
/// Why:
///  An attribute stands above the item it belongs to,
///  so only the attribute is taken off the line and the rest of that line is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATTRIBUTE_OPENINGS = ['#[', '#!['];
/// ```
const ATTRIBUTE_OPENINGS: &[&str] = &["#[", "#!["];

/// What:
/// The mark an attribute closes at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AN_ATTRIBUTE_CLOSES = ']';
/// ```
const AN_ATTRIBUTE_CLOSES: char = ']';

/// What:
/// The mark an item's line may end with and still open a brace group.
const A_BODY_OPENS_HERE: char = '{';

/// What:
/// The mark a `use` item ends with.
const AN_ITEM_ENDS_HERE: char = ';';

/// What:
/// The line a fixture's private `use` stands on,
/// which its control expects the finding to name.
const THE_FIXTURE_PRIVATE_USE: &str = "use std::path::Path;";

/// What:
/// A fixture index's text,
/// its lines given one to a line and joined.
/// Why:
///  the crate's shared scans read every line of every source file,
/// string fixtures included,
///  so a fixture's `mod` line and its attributes are written as quoted lines here
///  and never as a declaration the scan would look for a file for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anIndex = (lines: string[]): string => lines.join('\n') + '\n';
/// ```
fn an_index_of(lines: &[&str]) -> String {
    // What: `text` is the fixture's whole text, every line joined and one `\n` closing the last.
    // Why:  a control compares line numbers, so the fixture must be the text an index would be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = lines.join('\n') + '\n';
    // ```
    let text: String = format!("{}\n", lines.join("\n"));
    return text;
}

/// What:
/// The lines of a fixture index that holds only what an index may hold.
/// Why:
///  its own control shows the guard answers nothing for a legal index,
/// so a green run of the two real indexes says the reading reached them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_DOOR_ONLY_INDEX = ["//! A folder's index.", "", "pub mod a_file;"];
/// ```
const A_DOOR_ONLY_INDEX: &[&str] = &[
    "//! A folder's index.",
    "//!",
    "//! Files in this folder,",
    "//! each using only files listed before it:",
    "//!",
    "//! - `a_file.rs`:",
    "//!   one file.",
    "#[cfg(test)]",
    "#[cfg(unix)]",
    "pub(crate) mod a_file;",
    "/// The second file.",
    "pub mod b_file;",
    "// The names the folder's door publishes.",
    "pub use b_file::{",
    "    One,",
    "    Two,",
    "};",
    "pub(crate) use b_file::Three;",
];

/// What:
/// The lines of a fixture index that holds a private `use` line,
/// which an index may not hold.
/// Why:
///  the tool refuses such a line with its number,
/// and this control proves the guard names that number too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_DOOR_HOLDING_A_PRIVATE_USE = ["//! A folder's index.", "", "pub mod a_file;", "", "use std::path::Path;"];
/// ```
const A_DOOR_HOLDING_A_PRIVATE_USE: &[&str] = &[
    "//! A folder's index.",
    "//!",
    "//! Files in this folder,",
    "//! each using only files listed before it:",
    "//!",
    "//! - `a_file.rs`:",
    "//!   one file.",
    "pub mod a_file;",
    "",
    "use std::path::Path;",
];

/// What:
/// The line a fixture's item under a `pub(in ...)` visibility stands on,
/// which its control expects the finding to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIXTURE_PUB_IN_ITEM = 'pub(in crate) struct Hidden;';
/// ```
const THE_FIXTURE_PUB_IN_ITEM: &str = "pub(in crate) struct Hidden;";

/// What:
/// The lines of a fixture index that holds an item under a `pub(in ...)` visibility,
/// which an index may not hold.
/// Why:
///  the visibility word opens the line and the item ends it with a `;`,
///  which is the shape a reading that asks only those two things takes for a `mod` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_DOOR_HOLDING_A_PUB_IN_ITEM = ['//! A folder\'s index.', 'pub mod a_file;', '', 'pub(in crate) struct Hidden;'];
/// ```
const A_DOOR_HOLDING_A_PUB_IN_ITEM: &[&str] = &[
    "//! A folder's index.",
    "pub mod a_file;",
    "",
    "pub(in crate) struct Hidden;",
];

/// What:
/// The line a fixture's attributed item stands on,
/// which its control expects the finding to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIXTURE_ATTRIBUTED_ITEM = '#[cfg(test)] fn the_stand_in() {}';
/// ```
const THE_FIXTURE_ATTRIBUTED_ITEM: &str = "#[cfg(test)] fn the_stand_in() {}";

/// What:
/// The lines of a fixture index that holds an attribute and an item on the same line,
/// which an index may not hold.
/// Why:
///  an attribute stands above its item and a line that opens with one is read for what follows it,
///  so this shape is only caught by a reading that reads on after the attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_DOOR_HOLDING_AN_ATTRIBUTED_ITEM = ['//! A folder\'s index.', 'pub mod a_file;', '', '#[cfg(test)] fn the_stand_in() {}'];
/// ```
const A_DOOR_HOLDING_AN_ATTRIBUTED_ITEM: &[&str] = &[
    "//! A folder's index.",
    "pub mod a_file;",
    "",
    "#[cfg(test)] fn the_stand_in() {}",
];

/// What:
/// The lines of a fixture index that holds an inline module body,
/// which an index may not hold.
/// Why:
///  the tool refuses such a line by its number and its text,
/// and this control proves the guard names the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_DOOR_HOLDING_AN_INLINE_MODULE = ["//! A folder's index.", "pub mod a_file;", "", "pub(crate) mod the_destruction_plans_writer {", "    pub(crate) use crate::a::b::One;", "}"];
/// ```
const A_DOOR_HOLDING_AN_INLINE_MODULE: &[&str] = &[
    "//! A folder's index.",
    "pub mod a_file;",
    "",
    "pub(crate) mod the_destruction_plans_writer {",
    "    pub(crate) use crate::a::b::One;",
    "}",
];

/// What:
///  One finding for every line of an index that is not its top doc,
///  a `mod` line or a public re-export,
///  each naming the line's number and what it holds.
/// Why:
///  A reader of a red run opens the line the finding names,
///  and an inline module is named by its module rather than by its body's first word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemsAnIndexMayNotHold(text: string): string[]
/// ```
fn items_an_index_may_not_hold(text: &str) -> Vec<String> {
    // What: `findings` is the answer, one sentence per line an index may not hold.
    let mut findings: Vec<String> = Vec::new();
    // What: `in_a_use` is whether a `use` item opened on an earlier line and has not ended.
    // Why:  a brace group runs to the line that closes it with a `;`, and its names are no items.
    let mut in_a_use: bool = false;
    // What: `in_an_inline_module` is the name of the body a line opened, while that body runs.
    let mut in_an_inline_module: Option<String> = None;
    for (position, raw) in text.lines().enumerate() {
        // What: `number` is the line's own number, counting the file's first line as 1.
        let number: usize = position + 1;
        // What: `raw_line` is the line as the file writes it, which a finding quotes.
        let raw_line: &str = raw.trim();
        if raw_line.is_empty() {
            continue;
        }
        if raw_line.starts_with(A_COMMENT_OPENS) {
            continue;
        }
        // What: `line` is what the line holds after its attributes,
        //  so an attribute and an item on one line are read for the item.
        let line: &str = the_text_after_the_attributes(raw_line);
        if line.is_empty() {
            continue;
        }
        if in_a_use {
            if line.ends_with(AN_ITEM_ENDS_HERE) {
                in_a_use = false;
            }
            continue;
        }
        if let Some(name) = the_inline_module_a_line_opens(line) {
            findings.push(format!(
                "line {number} holds the inline module `{name}`, which an index may not hold: {raw_line}"
            ));
            in_an_inline_module = Some(String::from(name));
            continue;
        }
        if in_an_inline_module.is_some() {
            if line == "}" {
                in_an_inline_module = None;
            }
            continue;
        }
        if is_a_mod_line(line) {
            continue;
        }
        if PUBLIC_RE_EXPORT_OPENINGS
            .iter()
            .any(|opening| return line.starts_with(opening))
        {
            if !line.ends_with(AN_ITEM_ENDS_HERE) {
                in_a_use = true;
            }
            continue;
        }
        findings.push(format!(
            "line {number} holds an item that is neither a `mod` line nor a public re-export, and an index may hold only its top doc, `mod` lines and public re-exports: {raw_line}"
        ));
        if line.starts_with("use ") && !line.ends_with(AN_ITEM_ENDS_HERE) {
            in_a_use = true;
        }
    }
    return findings;
}

/// What:
///  The module name a line opens a body for,
///  or nothing when the line opens no body.
/// Why:
///  An inline `mod name { ... }` is one item,
///  and the finding names the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theInlineModuleALineOpens(line: string): string | undefined
/// ```
fn the_inline_module_a_line_opens(line: &str) -> Option<&str> {
    let before_the_body: &str = line.strip_suffix(A_BODY_OPENS_HERE)?;
    let at_the_word: usize = before_the_body.rfind("mod ")?;
    let name: &str = before_the_body[(at_the_word + "mod ".len())..].trim();
    if name.is_empty() || name.contains(' ') || name.contains('(') {
        return None;
    }
    return Some(name);
}

/// What:
///  Whether a line declares a file or a folder,
///  which an index may hold.
/// Why:
///  A `mod` line ends with a `;` and declares a module,
///  so the line is asked for the `mod` word itself and not only for a visibility word before it.
///  A `pub(in crate) struct Hidden;` line ends with a `;` and declares no module,
///  and the old reading took it for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAModLine = (line: string): boolean => line.endsWith(';') && theLineAfterItsVisibility(line).startsWith('mod ');
/// ```
fn is_a_mod_line(line: &str) -> bool {
    if !line.ends_with(AN_ITEM_ENDS_HERE) {
        return false;
    }
    return the_line_after_its_visibility(line).starts_with(A_MOD_DECLARATION);
}

/// What:
///  The line with its visibility word taken off,
///  or the line itself when it carries none.
/// Why:
///  The `mod` word stands after the visibility,
///  and every other item's own word stands there instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAfterItsVisibility(line: string): string
/// ```
fn the_line_after_its_visibility(line: &str) -> &str {
    for opening in VISIBILITY_OPENINGS {
        // What: `strip_prefix` answers the rest of the line when it opens with the word, and nothing when it does not.
        let after_the_word: Option<&str> = line.strip_prefix(*opening);
        if let Some(rest) = after_the_word {
            return rest;
        }
    }
    // What: `after_the_in` is the text after a `pub(in `, or nothing when the line opens with no such visibility.
    let Some(after_the_in) = line.strip_prefix(A_VISIBILITY_IN) else {
        return line;
    };
    // What: `at_the_end` is where the path inside the parentheses closes, after which one space and the item's word stand.
    let Some(at_the_end) = after_the_in.find(A_VISIBILITY_IN_ENDS) else {
        return line;
    };
    return &after_the_in[(at_the_end + A_VISIBILITY_IN_ENDS.len())..];
}

/// What:
///  The text a line holds after its attributes,
///  or an empty text when the line holds attributes and nothing else.
/// Why:
///  An attribute stands above its item,
///  so the attribute is taken off the line and the rest of that line is read:
///  `#[cfg(test)] fn a_stand_in() {}` declares a function on the line its attribute opens.
///  A line with no whole attribute on it is read whole,
///  and no index of this crate writes one attribute across two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTextAfterTheAttributes(line: string): string
/// ```
fn the_text_after_the_attributes(line: &str) -> &str {
    // What: `rest` is the part of the line whose attributes have not been taken off yet.
    let mut rest: &str = line;
    // What: a line may carry more than one attribute before its item, so each one is taken off in turn.
    while ATTRIBUTE_OPENINGS
        .iter()
        .any(|opening| return rest.starts_with(*opening))
    {
        // What: `at_the_end` is where the attribute closes, or nothing when this line holds no whole attribute.
        let Some(at_the_end) = rest.find(AN_ATTRIBUTE_CLOSES) else {
            return "";
        };
        // What: `after_it` is the text after the attribute, which holds the item when the line carries one.
        rest = rest[(at_the_end + AN_ATTRIBUTE_CLOSES.len_utf8())..].trim_start();
    }
    return rest.trim();
}

/// What:
///  The number of the first line of `text` whose trimmed text is `wanted`.
/// Why:
///  A control derives the number it expects from the fixture it wrote,
///  never from a typed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineNumberOf(text: string, wanted: string): number
/// ```
fn line_number_of(
    text: &str,
    wanted: &str,
) -> usize {
    for (position, raw) in text.lines().enumerate() {
        if raw.trim() == wanted {
            return position + 1;
        }
    }
    panic!("the fixture holds no line `{wanted}`");
}

/// What:
///  A control's one finding,
///  which names the line and the item.
/// Why:
///  A fixture's answer is compared once,
///  so the control reads one line and not an empty list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOneFindingOf(text: string): string
/// ```
fn the_one_finding_of(text: &str) -> String {
    let findings: Vec<String> = items_an_index_may_not_hold(text);
    assert_eq!(
        findings.len(),
        1,
        "one item was expected, and the readings were: {findings:?}"
    );
    return findings.into_iter().next().expect("one finding");
}

/// An index that holds only its top doc,
/// `mod` lines and public re-exports is accepted.
#[test]
fn an_index_that_is_only_its_door_holds_no_item_the_guard_names() {
    assert!(
        items_an_index_may_not_hold(an_index_of(A_DOOR_ONLY_INDEX).as_str()).is_empty(),
        "a legal index must answer nothing"
    );
}

/// A private `use` line is refused with its own number.
#[test]
fn a_fixture_index_holding_a_private_use_is_refused_with_its_number() {
    // What: `expected` is the number the fixture's own `use` line stands on.
    let expected: usize = line_number_of(
        an_index_of(A_DOOR_HOLDING_A_PRIVATE_USE).as_str(),
        THE_FIXTURE_PRIVATE_USE,
    );
    let finding: String = the_one_finding_of(an_index_of(A_DOOR_HOLDING_A_PRIVATE_USE).as_str());
    assert!(
        finding.contains(format!("line {expected} ").as_str()),
        "the finding must name line {expected}, and it reads: {finding}"
    );
    assert!(
        finding.contains(THE_FIXTURE_PRIVATE_USE),
        "the finding must quote the line, and it reads: {finding}"
    );
}

/// An inline module body is refused with the module's own name.
#[test]
fn a_fixture_index_holding_an_inline_module_is_refused_with_its_name() {
    let finding: String = the_one_finding_of(an_index_of(A_DOOR_HOLDING_AN_INLINE_MODULE).as_str());
    assert!(
        finding.contains("the_destruction_plans_writer"),
        "the finding must name the module, and it reads: {finding}"
    );
}

/// An item under a `pub(in ...)` visibility is refused with its own number.
#[test]
fn a_fixture_index_holding_a_pub_in_visibility_on_an_item_is_refused_with_its_number() {
    // What: `expected` is the number the fixture's own item line stands on.
    let expected: usize = line_number_of(
        an_index_of(A_DOOR_HOLDING_A_PUB_IN_ITEM).as_str(),
        THE_FIXTURE_PUB_IN_ITEM,
    );
    let finding: String = the_one_finding_of(an_index_of(A_DOOR_HOLDING_A_PUB_IN_ITEM).as_str());
    assert!(
        finding.contains(format!("line {expected} ").as_str()),
        "the finding must name line {expected}, and it reads: {finding}"
    );
    assert!(
        finding.contains(THE_FIXTURE_PUB_IN_ITEM),
        "the finding must quote the line, and it reads: {finding}"
    );
}

/// An attribute and an item on the same line are refused with that line's number.
#[test]
fn a_fixture_index_holding_an_attribute_and_an_item_on_one_line_is_refused_with_its_number() {
    // What: `expected` is the number the fixture's own attributed line stands on.
    let expected: usize = line_number_of(
        an_index_of(A_DOOR_HOLDING_AN_ATTRIBUTED_ITEM).as_str(),
        THE_FIXTURE_ATTRIBUTED_ITEM,
    );
    let finding: String =
        the_one_finding_of(an_index_of(A_DOOR_HOLDING_AN_ATTRIBUTED_ITEM).as_str());
    assert!(
        finding.contains(format!("line {expected} ").as_str()),
        "the finding must name line {expected}, and it reads: {finding}"
    );
    assert!(
        finding.contains(THE_FIXTURE_ATTRIBUTED_ITEM),
        "the finding must quote the whole line, and it reads: {finding}"
    );
}

/// The one old index that still stands holds an item other than a `mod` line and a public re-export nowhere.
/// The crate had two;
/// the split's round 7 took `testing/mod.rs`'s folder apart and the index with it,
/// so the reading holds the index that stands.
#[test]
fn the_crate_s_two_old_indexes_hold_only_their_doors() {
    for relative in [
        "relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/mod.rs",
    ] {
        let findings: Vec<String> = items_an_index_may_not_hold(source_text(relative).as_str());
        assert!(
            findings.is_empty(),
            "{relative} holds an item an index may not hold:
{}",
            findings.join("\n")
        );
    }
}

/// The layout allow list tolerates no index item in either of the two old indexes.
#[test]
fn the_allow_list_holds_no_index_item_line_for_either_old_index() {
    // What: `the_list` is the file the layout rule reads its tolerated findings from.
    // Why:  a tolerated line that matches nothing is itself a finding, so a mended index deletes its line.
    let the_list: &str = include_str!("../../../layout-allow-list/file-rule.txt");
    for prefix in [
        "index-item src/relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/mod.rs ",
        "index-item src/testing/mod.rs ",
    ] {
        // What: `tolerated` is every line of the list that still tolerates an index item of the one index.
        let tolerated: Vec<&str> = the_list
            .lines()
            .filter(|line| return line.starts_with(prefix))
            .collect();
        assert!(
            tolerated.is_empty(),
            "the allow list still tolerates these lines of {prefix}:
{}",
            tolerated.join("\n")
        );
    }
}
