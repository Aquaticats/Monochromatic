//! What:
//! Finds names that lead back to themselves and turns off everything that depends on one.
//! Why:
//! A string that is joined from itself has no text,
//! and a rule that asks about itself has no answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function markStringCycles(defs: StringDefAst[], defMap: Map<string, number>, mistakes: Mistake[]): void;
//! function markRuleCycles(rules: CompiledRule[], refs: Reference[][], mistakes: Mistake[]): void;
//! function disableDependents(rules: CompiledRule[], refs: Reference[][]): void;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// Strings name each other,
/// and the walk goes from position to position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// Import the set.
/// What:
/// `HashSet` holds each value once and answers whether a value is in it.
/// Unlike a TS `Set` it forgets in which order things were added;
/// its sibling `BTreeSet` keeps them sorted.
/// Why:
/// Remembers which circles were found,
/// because the same one can be closed in more than one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Each circle becomes one of these,
/// with its names spelled out in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A file,
/// a line and a column.
/// Why:
/// Every use of a name keeps where it was written,
/// and a circle is reported at the use that closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// A circle is reported at the use of a name that closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeAt } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::mistake_at;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// Which strings a string uses is read from how it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// One named string as it was written.
/// Why:
/// A string in a circle has no text,
/// so it is turned off here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringDefAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::StringDefAst;

/// What:
/// One rule that is ready to run.
/// Why:
/// A rule in a circle can never be decided,
/// so it is turned off here,
/// and so is every rule that asks about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// Adds a circle to the mistakes of all files without listing it twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// Names that lead from one to the next and back to the first.
/// Why:
/// Strings and rules are searched the same way,
/// and each words its own mistake from this.
struct Circle {
    /// The use of a name that closes the circle.
    place: Place,
    /// Who is in it,
    /// in the order in which they name each other.
    members: Vec<usize>,
}

/// What:
/// How far the search has come with one string or rule.
/// Why:
/// Meeting one again means a circle only while it is still open.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Visit {
    /// The search was not there yet.
    New,
    /// The search is somewhere behind it right now.
    Open,
    /// Everything it names was looked at.
    Done,
}

/// What:
/// What the search remembers from one step to the next.
/// Why:
/// The steps call each other,
/// and all of them add to the same lists.
struct Search {
    /// How far the search has come with each string or rule.
    visits: Vec<Visit>,
    /// The way from where the search began to where it is now.
    path: Vec<usize>,
    /// The circles found so far by their members,
    /// sorted,
    /// so it does not matter where one was entered.
    seen: HashSet<Vec<usize>>,
    /// The circles found so far.
    circles: Vec<Circle>,
}

/// What:
/// Turns off every string whose text would contain itself.
/// Why:
/// Joining such a string would never end.
pub(crate) fn mark_string_cycles(
    defs: &mut [StringDefAst],
    def_map: &HashMap<String, usize>,
    mistakes: &mut Vec<Mistake>,
) {
    let mut refs: Vec<Vec<(usize, Place)>> = Vec::with_capacity(defs.len());
    // What:
    // `iter()` lends the strings one after another,
    // which leaves the list free to be changed further down.
    // Why:
    // The search needs to know for every string which others it uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refs = defs.map((definition) => usedStrings(definition.form, defMap));
    // ```
    for definition in defs.iter() {
        let mut used: Vec<(usize, Place)> = Vec::new();
        collect_used_strings(&definition.form, def_map, &mut used);
        refs.push(used);
    }
    for circle in find_circles(&refs) {
        // What:
        // `map` turns each position into a name,
        // and `collect` makes a list of what comes out.
        // Why:
        // The person knows the strings by name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = circle.members.map((member) => defs[member].name);
        // ```
        let names: Vec<String> = circle
            .members
            .iter()
            .map(|member| return defs[*member].name.clone())
            .collect();
        push_unique(mistakes, circle_mistake("string", &circle.place, names));
        for member in circle.members {
            defs[member].disabled = true;
        }
    }
}

/// What:
/// Adds every named string that a string uses,
/// with the place of each use.
/// Why:
/// A name that no string has leads nowhere,
/// so it is left out here and reported when the strings are joined.
fn collect_used_strings(
    form: &FormAst,
    def_map: &HashMap<String, usize>,
    used: &mut Vec<(usize, Place)>,
) {
    // What:
    // `match` picks the case for the way the string is written,
    // and `..` stands for fields that are not needed.
    // Why:
    // Only a joined string can hold further ones,
    // at any depth,
    // so the function calls itself for its pieces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('string' in form) { /* ... */ } else if ('concat' in form) { form.concat.forEach(/* ... */); }
    // ```
    match form {
        FormAst::Literal {
            ..
        } => {}
        FormAst::Name {
            name,
            place,
        } => {
            if let Some(target) = def_map.get(name) {
                used.push((*target, place.clone()));
            }
        }
        FormAst::Concat {
            pieces,
            ..
        } => {
            for piece in pieces {
                collect_used_strings(piece, def_map, used);
            }
        }
    }
}

/// What:
/// Turns off every rule whose condition asks about itself.
/// Why:
/// Such a condition has no answer.
/// `refs` holds for each rule which others it asks about.
pub(crate) fn mark_rule_cycles(
    rules: &mut [CompiledRule],
    refs: &[Vec<(usize, Place)>],
    mistakes: &mut Vec<Mistake>,
) {
    for circle in find_circles(refs) {
        let names: Vec<String> = circle
            .members
            .iter()
            .map(|member| return rules[*member].name.clone())
            .collect();
        push_unique(mistakes, circle_mistake("rule", &circle.place, names));
        for member in circle.members {
            rules[member].enabled = false;
        }
    }
}

/// What:
/// Words a circle with the name it starts from repeated at the end.
/// Why:
/// Read from left to right it shows how the names lead back.
fn circle_mistake(
    kind: &str,
    place: &Place,
    mut names: Vec<String>,
) -> Mistake {
    // What:
    // `first()` lends the first name or gives `None`,
    // and `cloned()` makes a copy of it.
    // Why:
    // The list cannot grow while one of its names is lent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // names.push(names[0]);
    // ```
    if let Some(first) = names.first().cloned() {
        names.push(first);
    }
    return mistake_at(
        place,
        format!("{kind} names form a circle: {}", names.join(" -> ")),
    );
}

/// What:
/// Finds every circle among things that refer to each other by position.
/// Why:
/// It starts from each of them,
/// because a circle need not be reachable from the first.
fn find_circles(refs: &[Vec<(usize, Place)>]) -> Vec<Circle> {
    // What:
    // `vec![value; count]` makes a list that holds the same value that many times.
    // Why:
    // At the start the search was nowhere yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visits = refs.map(() => 'new');
    // ```
    let mut search: Search = Search {
        visits: vec![Visit::New; refs.len()],
        path: Vec::new(),
        seen: HashSet::new(),
        circles: Vec::new(),
    };
    for index in 0..refs.len() {
        if search.visits[index] == Visit::New {
            walk_from(index, refs, &mut search);
        }
    }
    return search.circles;
}

/// What:
/// Follows every reference from one position as far as it leads.
/// Why:
/// Whatever is still open lies on the way to here,
/// so a reference to it closes a circle.
fn walk_from(
    index: usize,
    refs: &[Vec<(usize, Place)>],
    search: &mut Search,
) {
    search.visits[index] = Visit::Open;
    search.path.push(index);
    for (target, place) in &refs[index] {
        match search.visits[*target] {
            Visit::New => walk_from(*target, refs, search),
            Visit::Open => note_circle(*target, place, search),
            // Where it leads is known,
            // and it did not lead back to here.
            Visit::Done => {}
        }
    }
    search.path.pop();
    search.visits[index] = Visit::Done;
}

/// What:
/// Writes down the circle that a reference to `first` closes.
/// Why:
/// The way to `first` is not part of the circle,
/// so only what comes from there on is kept.
fn note_circle(
    first: usize,
    place: &Place,
    search: &mut Search,
) {
    // What:
    // `skip_while` leaves out entries as long as the small function says yes,
    // and `copied` takes the numbers instead of loans of them.
    // Why:
    // The way leads past other names before it reaches the circle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const members = search.path.slice(search.path.indexOf(first));
    // ```
    let members: Vec<usize> = search
        .path
        .iter()
        .copied()
        .skip_while(|member| return *member != first)
        .collect();
    let mut sorted: Vec<usize> = members.clone();
    sorted.sort_unstable();
    // `insert` says no when the set holds these members already.
    if search.seen.insert(sorted) {
        search.circles.push(Circle {
            place: place.clone(),
            members,
        });
    }
}

/// What:
/// Turns off every rule that asks about a rule that is off.
/// Why:
/// The answer would be missing,
/// and guessing one could make the rule act where it should not.
pub(crate) fn disable_dependents(
    rules: &mut [CompiledRule],
    refs: &[Vec<(usize, Place)>],
) {
    // What:
    // `loop` repeats until `break` or `return`.
    // Why:
    // Turning one rule off can leave another without an answer,
    // also one that was looked at before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    // ```
    loop {
        let mut changed: bool = false;
        for index in 0..rules.len() {
            let asks_one_that_is_off: bool = refs[index]
                .iter()
                .any(|(target, _)| return !rules[*target].enabled);
            if rules[index].enabled && asks_one_that_is_off {
                rules[index].enabled = false;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}
