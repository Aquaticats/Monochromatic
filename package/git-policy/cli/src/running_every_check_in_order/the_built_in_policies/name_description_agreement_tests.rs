//! What:
//!  The control that holds the wrapper's classifier and the lint rule's to one answer:
//!  both are fed the same 399 names,
//!  and this side must give every name the verdict the table records.
//! Why:
//!  The owner's answer of 2026-12-04 makes the lint rule `no-low-information-symbol-description` the one source of the
//!  judgement,
//!  and the wrapper's policy is written in Rust while the rule is TypeScript.
//!  So neither side may reach its verdict alone:
//!  `verdict-per-name.tsv` is written by the rule's own classifier with its repetition test left out
//!  (`classifySymbolDescriptionWithoutRepetitionTest`),
//!  a unit test of that package fails when the table and the rule disagree,
//!  and this control fails when the table and this crate disagree.
//!  A change to a threshold on either side therefore stops one of the two.
//! Gotcha:
//!  The table's names are the rule's own labeled data files (every passing,
//!  failing and borderline Symbol description) plus the names of the kind this policy judges:
//!  branch names,
//!  worktree folder names,
//!  the names programs of this repository give,
//!  and the two exempt names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const row of readTable()) expect(classify(row.name)).toBe(row.verdict);
//! ```

///  The verdict and its spelling in the table.
use super::{
    NameDescriptionVerdict,
    classify_name,
};

/// What:
///  `const TABLE_TEXT: &str = include_str!(...)` is the table,
///  read at compile time.
///  `include_str!` is a macro that pastes the file's bytes in as a `&'static str` at compile time;
///  the sibling `std::fs::read_to_string` would read it at run time and would need the file beside the binary.
/// Why:
///  The published crate carries the table (the `include` list in `Cargo.toml` names it),
///  so the control holds in a packaged crate as well as in this worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TABLE_TEXT = readFileSync(new URL('./verdict-per-name.tsv', import.meta.url), 'utf8');
/// ```
const TABLE_TEXT: &str = include_str!("name_description_agreement/verdict-per-name.tsv");

/// What:
///  `fn verdict_spelled(spelling: &str) -> Option<NameDescriptionVerdict>` turns one row's word into the verdict.
///  `Option<...>` is "a verdict or nothing",
///  so a spelling this build does not know is a refusal rather than a guess.
/// Why:
///  The table is data written by another language's package,
///  so a value that no longer names a verdict must fail loudly here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verdictSpelled(spelling: string): NameDescriptionVerdict | undefined;
/// ```
fn verdict_spelled(spelling: &str) -> Option<NameDescriptionVerdict> {
    return match spelling {
        "pass" => Some(NameDescriptionVerdict::Descriptive),
        "tooFewWords" => Some(NameDescriptionVerdict::TooFewWords),
        "allUppercase" => Some(NameDescriptionVerdict::AllUppercase),
        "bareCamelIdentifier" => Some(NameDescriptionVerdict::BareCamelIdentifier),
        "shortNamespacedTail" => Some(NameDescriptionVerdict::ShortNamespacedTail),
        "startsWithNoWithoutMarker" => Some(NameDescriptionVerdict::StartsWithNoWithoutMarker),
        "startsWithNotWithoutMarker" => Some(NameDescriptionVerdict::StartsWithNotWithoutMarker),
        "shortPhraseLacksSpecificityMarker" => {
            Some(NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker)
        }
        _ => None,
    };
}

///  Every name in the table gets the verdict the table records,
///  which is the lint rule's own answer.
#[test]
fn the_wrapper_and_the_lint_rule_agree_on_every_name() {
    // What: A count of the rows this control judged, and the rows it refused.
    // Why: A table that arrived empty would pass a loop that never ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let judged = 0;
    // ```
    let mut judged: usize = 0;
    let mut wrong: Vec<String> = Vec::<String>::new();
    // What: `.lines()` walks the table one row at a time; `filter` drops the empty last line.
    // Why: One row is one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of TABLE_TEXT.split('\n').filter(Boolean)) { /* ... */ }
    // ```
    for row in TABLE_TEXT.lines().filter(|line| return !line.is_empty()) {
        // What: `.split_once('\t')` cuts a row into its verdict word and its name at the first tab,
        // or answers nothing when the row holds no tab.
        // Why: A name may itself hold a tab, and the verdict word never does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [spelling, name] = row.split('\t');
        // ```
        let Some((spelling, name)) = row.split_once('\t') else {
            wrong.push(format!("a row with no tab: {row}"));
            continue;
        };
        let Some(expected) = verdict_spelled(spelling) else {
            wrong.push(format!("an unknown verdict word `{spelling}`"));
            continue;
        };
        judged += 1;
        let answered: NameDescriptionVerdict = classify_name(name);
        if answered != expected {
            wrong.push(format!(
                "{name}: the table says {expected:?}, this crate says {answered:?}"
            ));
        }
    }
    // What: An empty `wrong` list is the whole agreement; `assert_eq!` prints the rows that differ.
    // Why: One differing row means the policy no longer follows the rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(wrong).toEqual([]);
    // ```
    assert_eq!(wrong, Vec::<String>::new(), "{} rows judged", judged);
    // The table is the rule's three data files plus the names of the kind this policy judges, so it is long.
    assert!(judged > 390, "{judged} rows judged");
}
