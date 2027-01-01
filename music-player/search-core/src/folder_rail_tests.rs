// What: Unit tests for `folder_rail.rs`'s shared collation key, pulled in by
//       `#[cfg(test)] #[path = "folder_rail_tests.rs"] mod tests;` at the bottom of `folder_rail.rs`.
// Why:  The key orders every name the crate orders, so the tests compare it against a root-order
//       collator built from the same baked data on the committed hard-case lists and the cases
//       the owner decision names.
use super::*;

/// Imports the baked provider that supplies the root collation data to the reference collator.
use crate::root_order_collator_data::RootOrderCollatorData;
/// Imports the baked root collator and its constructors for the reference order.
use icu_collator::{
    Collator as ReferenceCollator,
    CollatorPreferences as ReferenceCollatorPreferences,
    options::{
        CollatorOptions as ReferenceCollatorOptions,
        Strength as ReferenceStrength,
    },
};
/// Imports the comparison-result type the pairwise checks compare.
use std::cmp::Ordering;

// What: The committed hard-case TSV text with one labeled name per line.
// Why:  The tests check the crate's order against the collator on the same names the measurement used.
const HARD_CASES_101: &str = include_str!("root_order_hard_cases_101.tsv");
// What: The committed hard-case TXT text with one name per line.
// Why:  This longer list adds typographic punctuation, emoji, Hangul, Han and Cyrillic cases.
const HARD_CASES_331: &str = include_str!("root_order_hard_cases_331.txt");

// What: Names the proposal and the owner decision cite as moving under the new root order.
// Why:  Each pair is written in the order the collator and the proposal put it, so a regression
//       shows the exact case that moved back.
const PROPOSAL_ORDERED_PAIRS: &[(&str, &str)] = &[
    ("~Name", "Name"),
    ("{song", "song"),
    ("ø", "song\u{20}"),
    ("\u{2018}song", "a"),
    ("\u{1F600}\u{20}song", "a"),
    ("\u{FF21}", "\u{C9}"),
    ("\u{FF11}", "a"),
    ("\u{FF01}", "a"),
    ("\u{3000}Song", "a"),
    ("\u{FF71}", "\u{304B}"),
    ("\u{30FC}", "\u{C9}"),
    ("\u{E6}", "\u{C9}"),
    ("\u{141}\u{F3}d\u{17A}", "Song"),
    ("\u{E6}", "A\u{AC00}"),
    ("\u{E6}", "A\u{6D77}"),
    ("\u{E6}", "A\u{44F}"),
    (
        "131 \u{30A2}\u{30B5}\u{6D77} Zuquin Tekyrquin",
        "131 \u{305F}\u{30B5} Quinquin Quinvenmo",
    ),
    ("æ", "b"),
    ("ø", "p"),
    ("ł", "m"),
];

/// What:
///      `fn reference_root_collator() -> ReferenceCollator`.
///  Builds one root-order collator at primary strength from the crate's baked provider.
/// Why:
///       The tests compare the crate's key order with the collator's own comparison on the same data.
fn reference_root_collator() -> ReferenceCollator {
    // What: `let mut options = ReferenceCollatorOptions::default();`. Starts the collator options with defaults.
    // Why:  The strength below is the one option the shared order sets.
    let mut options: ReferenceCollatorOptions = ReferenceCollatorOptions::default();
    // What: `options.strength = Some(ReferenceStrength::Primary);`. Selects primary strength.
    // Why:  The shared order ignores case and accents, as the owner chose.
    options.strength = Some(ReferenceStrength::Primary);
    // What: `match ReferenceCollator::try_new_unstable(...) { ... }`. Builds the collator from the baked root data.
    // Why:  A failure here means the baked provider is incomplete, so the test must fail loudly.
    match ReferenceCollator::try_new_unstable(
        &RootOrderCollatorData,
        ReferenceCollatorPreferences::default(),
        options,
    ) {
        // What: `Ok(collator) => collator`. Returns the constructed collator.
        // Why:  The caller compares names with it.
        Ok(collator) => return collator,
        // What: `Err(error) => panic!(...)`. Stops the test with the data error.
        // Why:  Silently skipping the check would hide missing baked data.
        Err(error) => panic!("reference root collator data is missing: {error:?}"),
    }
}

/// What:
///      `fn names_of_101_tsv(text: &str) -> Vec<String>`.
///  Extracts the literal name column from the hard-case 101 TSV text.
/// Why:
///       The literal name sits between the first and second tab,
///       including any leading space.
fn names_of_101_tsv(text: &str) -> Vec<String> {
    // What: `let mut names: Vec<String> = Vec::new();`. Starts an owned list of extracted names.
    // Why:  The caller compares every pair of the list.
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        // What: Skip comment and blank lines.
        // Why:  The header and note lines carry no case name.
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // What: `let columns: Vec<&str> = line.split('\t').collect();`. Splits one case into its tab columns.
        // Why:  Column two is the literal name for every case line.
        let columns: Vec<&str> = line.split('\t').collect();
        assert!(columns.len() >= 2, "hard-case line lacks a tab: {line:?}");
        // What: Copy the second column into an owned `String`.
        // Why:  The borrowed line cannot outlive this loop.
        names.push(columns[1].to_string());
    }
    return names;
}

/// What:
///      `fn assert_every_pair_ordered_like_collator(names: &[String], collator: &ReferenceCollator, context: &str)`.
///  Checks that the crate's key comparison equals the collator's for every unordered pair of names.
/// Why:
///       A difference on any pair means one of the crate's ordered surfaces can put two names in a
///       different order from the root collator.
fn assert_every_pair_ordered_like_collator(
    names: &[String],
    collator: &ReferenceCollator,
    context: &str,
) {
    // What: Build the reference borrowed view over the owned collator.
    // Why:  `compare` is on the borrowed view.
    let reference = collator.as_borrowed();
    // What: Precompute each name's crate key once.
    // Why:  Every pair compares two of these keys, so building them once keeps the test fast.
    let keys: Vec<String> = names
        .iter()
        .map(|name| return collation_key(name))
        .collect();
    for left in 0..names.len() {
        for right in left + 1..names.len() {
            // What: Compare the crate's two keys in Rust string order.
            // Why:  That is how every caller of `collation_key` orders names.
            let crate_order: Ordering = keys[left].cmp(&keys[right]);
            // What: Compare the same names with the reference collator.
            // Why:  The crate's order must equal the collator's order on every pair.
            let collator_order: Ordering = reference.compare(&names[left], &names[right]);
            assert_eq!(
                crate_order, collator_order,
                "{context}: pair {left} vs {right} ({:?} vs {:?}) differs",
                names[left], names[right]
            );
        }
    }
}

/// What:
///      `#[test]` marks the next function as a test case.
///  Checks the crate's order against the collator on both committed hard-case name lists.
/// Why:
///       These two lists are the hard cases from the measurement record;
///       agreement on every pair is the crate's order equaling the collator's.
#[test]
fn crate_order_equals_root_collator_on_both_hard_case_lists() {
    let collator: ReferenceCollator = reference_root_collator();
    let names_101: Vec<String> = names_of_101_tsv(HARD_CASES_101);
    let names_331: Vec<String> = HARD_CASES_331
        .lines()
        .filter(|line| return !line.is_empty())
        .map(|line| return line.to_string())
        .collect();
    assert!(
        !names_101.is_empty(),
        "the labeled hard-case list extracts names"
    );
    assert!(
        !names_331.is_empty(),
        "the plain hard-case list extracts names"
    );
    assert_every_pair_ordered_like_collator(&names_101, &collator, "hard cases with labels");
    assert_every_pair_ordered_like_collator(&names_331, &collator, "hard cases plain");
}

/// What:
///      `#[test]` marks the next function as a test case.
///  Checks the proposal's named hard cases come out in the order the collator gives.
/// Why:
///       Leading punctuation,
///       wide and narrow forms,
///       kana and letters like æ,
///       ø and ł are the kinds the owner decision says move;
///       each pair fixes the expected direction.
#[test]
fn proposal_named_cases_order_as_the_root_collator() {
    let collator: ReferenceCollator = reference_root_collator();
    let reference = collator.as_borrowed();
    for (first, second) in PROPOSAL_ORDERED_PAIRS {
        let crate_order: Ordering = collation_key(first).cmp(&collation_key(second));
        let collator_order: Ordering = reference.compare(first, second);
        assert_eq!(
            crate_order,
            Ordering::Less,
            "the crate must put {first:?} before {second:?}"
        );
        assert_eq!(
            collator_order,
            Ordering::Less,
            "the collator must put {first:?} before {second:?}"
        );
    }
}

/// What:
///      `#[test]` marks the next function as a test case.
///  Checks that comparing two names with the search's collator orders them as their keys do,
///  also when the names start with the same long text.
/// Why:
///       Search orders a tie by comparing names,
///      which skips a shared start before it collates;
///       the folder rail orders by keys.
///       Both must give one order.
#[test]
fn comparing_names_orders_them_as_their_keys_do() {
    // `name_collator` is the collator Search compares with, and `as_borrowed` its comparing view.
    let owned = name_collator();
    let collator = owned.as_borrowed();
    let plain: Vec<String> = HARD_CASES_331
        .lines()
        .filter(|line| return !line.is_empty())
        .map(|line| return line.to_string())
        .collect();
    // Each start ends in a letter, a digit, a space or a letter that a following mark would change.
    for start in [
        "",
        "Track 0",
        "01 - A Track Titlé ",
        "Ångströ",
        "e",
        "か",
        "ㄱ",
    ] {
        let names: Vec<String> = plain
            .iter()
            .map(|name| return format!("{start}{name}"))
            .collect();
        let keys: Vec<String> = names
            .iter()
            .map(|name| return collation_key(name))
            .collect();
        for left in 0..names.len() {
            for right in 0..names.len() {
                assert_eq!(
                    collator.compare(&names[left], &names[right]),
                    keys[left].cmp(&keys[right]),
                    "{:?} against {:?}",
                    names[left],
                    names[right]
                );
            }
        }
    }
}
