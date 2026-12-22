//! What:
//!  The scored mutant names of a campaign grouped by outcome,
//!  with count and union helpers.
//! Why:
//!  Every reader and report composer treats the four outcome lists as one ranked record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type ScoredNames = { caught: string[]; missed: string[]; timeout: string[]; unviable: string[] };
//! ```

/// What:
///  `HashSet` is a hash table that remembers whether one key value was seen.
///  Its sibling `BTreeSet` keeps keys sorted,
///  which first-seen name order does not need.
/// Why:
///  Unions drop repeated mutant names while keeping the order they were scored in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// What:
///  `ScoredNames` holds the mutant names a campaign scored,
///  split into caught,
///  missed,
///  timeout and unviable lists.
///       Its sibling is one flat list with an outcome tag;
///  four lists match cargo-mutants' four append-only files and their capture order.
/// Why:
///  Each outcome keeps its own order while the report counts and seeds all four together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type ScoredNames = {
///   readonly caught: readonly string[];
///   readonly missed: readonly string[];
///   readonly timeout: readonly string[];
///   readonly unviable: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScoredNames {
    /// What:
    ///  `caught: Vec<String>` owns the names of mutants at least one test caught.
    ///       `Vec<String>` owns a growable list of owned strings (siblings `&[String]` and `[String; N]`).
    /// Why:
    ///  The caught list is written to `caught.txt` and seeded on resume.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// caught: string[];
    /// ```
    pub caught: Vec<String>,
    /// What:
    ///  `missed: Vec<String>` owns the names of mutants no test caught.
    /// Why:
    ///  Missed mutants make the campaign exit with the missed status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// missed: string[];
    /// ```
    pub missed: Vec<String>,
    /// What:
    ///  `timeout: Vec<String>` owns the names of mutants that timed out in build or test.
    /// Why:
    ///  A timeout wins over missed mutants in the campaign exit status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// timeout: string[];
    /// ```
    pub timeout: Vec<String>,
    /// What:
    ///  `unviable: Vec<String>` owns the names of mutants cargo-mutants could not compile or run.
    /// Why:
    ///  Unviable mutants are scored and must not be scored again on resume.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unviable: string[];
    /// ```
    pub unviable: Vec<String>,
}

/// What:
///  `scored_count(names: &ScoredNames) -> usize` counts every name across all four outcomes.
///       `&ScoredNames` borrows the record (sibling `ScoredNames` would move it),
///  and `usize` is the count type lists use (siblings `u32`,
///  `u64`).
/// Why:
///  Report counts,
///  seeds and resume messages all count scored mutants the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.caught.length + names.missed.length + names.timeout.length + names.unviable.length;
/// ```
pub fn scored_count(names: &ScoredNames) -> usize {
    // What: Add all four list lengths into one total.
    // Why:  A mutant scored under any outcome counts once per listed position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names.caught.length + names.missed.length + names.timeout.length + names.unviable.length;
    // ```
    return names.caught.len() + names.missed.len() + names.timeout.len() + names.unviable.len();
}

/// What:
///  `merge_scored_names(parts: &[ScoredNames]) -> ScoredNames` unions each outcome over all parts.
///       `&[ScoredNames]` borrows a slice of records (sibling `Vec<ScoredNames>` owns them),
///  and the returned `ScoredNames` owns the combined lists.
/// Why:
///  Resuming and seeding combine earlier attempts with inherited pass-one names without repeats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mergeScoredNames([first, second]);
/// ```
pub fn merge_scored_names(parts: &[ScoredNames]) -> ScoredNames {
    // What: Return one combined record built directly from the four union lists.
    // Why:  Every outcome uses the same first-seen union rule and stays owned by the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { caught: union('caught'), missed: union('missed'), timeout: union('timeout'), unviable: union('unviable') };
    // ```
    return ScoredNames {
        // What: Union the caught lists of all parts.
        // Why:  Caught mutants must not be scored again on resume.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // caught: Array.from(new Set(parts.flatMap((part) => part.caught)))
        // ```
        caught: merge_outcome_names(parts, OutcomeList::Caught),
        // What: Union the missed lists of all parts.
        // Why:  Seeding must skip missed mutants too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // missed: Array.from(new Set(parts.flatMap((part) => part.missed)))
        // ```
        missed: merge_outcome_names(parts, OutcomeList::Missed),
        // What: Union the timeout lists of all parts.
        // Why:  Seeding must skip timed-out mutants too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // timeout: Array.from(new Set(parts.flatMap((part) => part.timeout)))
        // ```
        timeout: merge_outcome_names(parts, OutcomeList::Timeout),
        // What: Union the unviable lists of all parts.
        // Why:  Seeding must skip unviable mutants too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unviable: Array.from(new Set(parts.flatMap((part) => part.unviable)))
        // ```
        unviable: merge_outcome_names(parts, OutcomeList::Unviable),
    };
}

/// What:
///  `OutcomeList` names one of the four scored lists to merge.
///       Its siblings are a string list name and a direct list reference;
///  the enum lets one helper choose a field without cloning every part.
/// Why:
///  The merge helper is shared by all four outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutcomeList = 'caught' | 'missed' | 'timeout' | 'unviable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OutcomeList {
    /// The caught outcome list.
    Caught,
    /// The missed outcome list.
    Missed,
    /// The timeout outcome list.
    Timeout,
    /// The unviable outcome list.
    Unviable,
}

/// What:
///  `merge_outcome_names(parts: &[ScoredNames], outcome: OutcomeList) -> Vec<String>` unions one outcome list.
/// Why:
///  The four outcomes share one first-seen union loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeOutcome(parts, outcome): string[] { ... }
/// ```
fn merge_outcome_names(
    parts: &[ScoredNames],
    outcome: OutcomeList,
) -> Vec<String> {
    // What: Create the output list for this outcome.
    // Why:  Names are collected in first-seen order across the parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const merged = [];
    // ```
    let mut merged: Vec<String> = Vec::new();
    // What: Remember names already added to the output list.
    // Why:  A repeated name must not be pushed twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set();
    // ```
    let mut seen: HashSet<String> = HashSet::new();
    // What: Walk every part in order.
    // Why:  First-seen order depends on the part order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) { ... }
    // ```
    for part in parts {
        // What: Borrow the list of this outcome from the part.
        // Why:  Each outcome merges only its own list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = part[outcome];
        // ```
        let names: &[String] = outcome_names_of(part, outcome);
        // What: Walk each name of this part in scored order.
        // Why:  First-seen order inside a part must stay as recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const name of names) { ... }
        // ```
        for name in names {
            // What: `name.clone()` allocates an owned copy of the borrowed name.
            // Why:  The set and the list both own separate copies of the text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const copy = String(name);
            // ```
            let copy = name.clone();
            // What: `seen.insert(copy)` adds the name and reports whether it was new.
            // Why:  Only a first-seen name enters the output list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!seen.has(copy)) { seen.add(copy); merged.push(copy); }
            // ```
            if seen.insert(copy) {
                merged.push(name.clone());
            }
        }
    }
    // What: Return the union of one outcome across every part.
    // Why:  The caller stores the combined list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return merged;
    // ```
    return merged;
}

/// What:
///  `outcome_names_of(part: &ScoredNames, outcome: OutcomeList) -> &[String]` borrows one outcome list.
///       `&ScoredNames` and `&[String]` borrow the record and its list (siblings `ScoredNames` and `Vec<String>` own).
/// Why:
///  One shared union loop reads whichever of the four lists the outcome names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return part[outcome];
/// ```
fn outcome_names_of(
    part: &ScoredNames,
    outcome: OutcomeList,
) -> &[String] {
    // What: Match the outcome to the field that holds its names.
    // Why:  The caller reads only the selected list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return part[outcome];
    // ```
    match outcome {
        OutcomeList::Caught => {
            return part.caught.as_slice();
        }
        OutcomeList::Missed => {
            return part.missed.as_slice();
        }
        OutcomeList::Timeout => {
            return part.timeout.as_slice();
        }
        OutcomeList::Unviable => {
            return part.unviable.as_slice();
        }
    }
}
