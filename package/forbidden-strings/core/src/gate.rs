//! The `RegexSet`-level combined literal prefilter over the seeded rules.
//!
//! What:
//!  [`SetGate`] is one multi-pattern matcher over the union of every seeded rule's required literals,
//!  mapping each literal back to its rule.
//!  Why:
//!  a line is checked only against the rules whose literal it actually contains (one combined
//! Teddy pass) instead of every rule;
//!  the literal-free rules are handled separately by the set's union automaton.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // module gate: see exported functions and types below.
//! ```

/// What:
///     Imports the multi-pattern matcher and its kind,
///  to map a hit back to its rules.
/// Why:
///      The code below uses `AhoCorasick`,
///  `AhoCorasickKind` directly;
///  importing from `aho_corasick` keeps each call site focused on the matcher logic instead of the full Rust path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AhoCorasick, AhoCorasickKind } from "aho_corasick";
/// ```
use aho_corasick::{
    AhoCorasick,
    AhoCorasickKind,
};

/// What:
///     Imports the leftmost match-kind for the SIMD prefilter.
/// Why:
///      The code below uses `MatchKind` directly;
///  importing from `regex_automata` keeps each call site focused on the matcher logic instead of the full Rust path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MatchKind } from "regex_automata";
/// ```
use regex_automata::MatchKind;

/// What:
///     Imports the SIMD literal prefilter and the span it searches.
/// Why:
///      The code below uses `Prefilter` directly;
///  importing from `regex_automata/util/prefilter` keeps each call site focused on the matcher logic
///          instead of the full Rust path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Prefilter } from "regex_automata/util/prefilter";
/// ```
use regex_automata::util::prefilter::Prefilter;

/// What:
///     Imports the span type the prefilter searches over.
/// Why:
///      The code below uses `Span` directly;
///  importing from `regex_automata` keeps each call site focused on the matcher logic instead of the full Rust path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Span } from "regex_automata";
/// ```
use regex_automata::Span;

/// A combined required-literal gate over the seeded rules of a ruleset.
///
/// What:
///  a SIMD prefilter over every seeded rule's literals for the negative-line fast reject,
///  plus an aho-corasick matcher mapping a hit back to its rules.
///  Why:
/// the prefilter rejects most lines at SIMD speed (hundreds of literals exceed aho-corasick's SIMD capacity,
///  so it alone would run scalar),
///  and the matcher is only consulted on the rare line that does contain a seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetGate = {
///   // fields documented in Rust above
/// };
/// ```
#[derive(Debug, Clone, Default)]
pub struct SetGate {
    /// What:
    ///     SIMD prefilter over the seeded literals,
    ///  or `None` when none are seeded.
    /// Why:
    ///      `prefilter` stores sIMD prefilter over the seeded literals,
    ///  or `None` when none are seeded,
    ///  so matcher code reads that precomputed state by name instead of recomputing or passing it separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prefilter: Prefilter | null;
    /// ```
    prefilter: Option<Prefilter>,
    /// What:
    ///     Matcher over every seeded rule's literals,
    ///  or `None` when none are seeded.
    /// Why:
    ///      `matcher` stores matcher over every seeded rule's literals,
    ///  or `None` when none are seeded,
    ///  so matcher code reads that precomputed state by name instead of recomputing or passing it separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matcher: AhoCorasick | null;
    /// ```
    matcher: Option<AhoCorasick>,
    /// What:
    ///     Rule id for each literal pattern in `matcher`,
    ///  by pattern index.
    /// Why:
    ///      `literal_rule` stores rule id for each literal pattern in `matcher`,
    ///  by pattern index,
    ///  so matcher code reads that precomputed state by name instead of recomputing or passing it separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// literal_rule: number[];
    /// ```
    literal_rule: Vec<usize>,
}

/// Where a span starts.
fn start_of(span: Span) -> usize {
    return span.start;
}

/// Decides,
/// for one candidate of the gate,
/// whether the line matches there,
/// so `any_candidate` can stop at the first rule that does.
///
/// A struct implements it when the decision needs state,
/// and any `FnMut(usize, usize) -> bool` implements it as well.
pub trait CandidateCheck {
    /// Whether the line matches the rule whose seed starts at `pos`.
    fn check(
        &mut self,
        rule: usize,
        pos: usize,
    ) -> bool;
}

/// Lets a plain function or closure stand in for a candidate check.
impl<Check: FnMut(usize, usize) -> bool> CandidateCheck for Check {
    /// Runs the function.
    fn check(
        &mut self,
        rule: usize,
        pos: usize,
    ) -> bool {
        return self(rule, pos);
    }
}

/// Receives every candidate of the gate in order,
/// so `for_each_candidate` can collect the rules that match.
///
/// A struct implements it when the visit needs state,
/// and any `FnMut(usize, usize)` implements it as well.
pub trait CandidateVisit {
    /// Handles the rule whose seed starts at `pos`.
    fn visit(
        &mut self,
        rule: usize,
        pos: usize,
    );
}

/// Lets a plain function or closure stand in for a candidate visit.
impl<Visit: FnMut(usize, usize)> CandidateVisit for Visit {
    /// Runs the function.
    fn visit(
        &mut self,
        rule: usize,
        pos: usize,
    ) {
        self(rule, pos);
    }
}

/// What:
///     Construction and candidate selection.
/// Why:
///      The program attaches these functions to the named Rust type so callers can use method syntax.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods are written inside a class or as functions that take the value.
/// ```
impl SetGate {
    /// Builds the gate from each rule's seeds (`None` for a literal-free rule).
    ///
    /// What:
    ///  collects every seeded rule's literals with its rule id into one matcher;
    /// literal-free rules are skipped (the set's union automaton covers them).
    ///  Why:
    /// the matcher fast-rejects against the rules that have a required literal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function build(rule_seeds: number[][] | null[]): SetGate {
    ///   // Rust body below is the implementation.
    /// }
    /// ```
    pub fn build(rule_seeds: &[Option<Vec<Vec<u8>>>]) -> SetGate {
        let mut literals: Vec<Vec<u8>> = Vec::new();
        let mut literal_rule: Vec<usize> = Vec::new();
        for (rule, seeds) in rule_seeds.iter().enumerate() {
            if let Some(list) = seeds {
                for seed in list {
                    literals.push(seed.clone());
                    literal_rule.push(rule);
                }
            }
        }
        let (prefilter, matcher) = if literals.is_empty() {
            (None, None)
        } else {
            (
                Prefilter::new(MatchKind::LeftmostFirst, &literals),
                // What: force the DFA back-end for the which-rule matcher, falling back to
                // the automatic builder when the DFA build fails (for example a literal set
                // too large for the DFA transition table). Why: the overlapping enumeration
                // is a per-byte automaton walk on every flagged line; the DFA does one table
                // lookup per byte instead of chasing the NFA's failure links, which is the
                // dominant scalar cost on arm64. A failed build must never become a matcher
                // that silently reports no seeded rule.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // AhoCorasick: :builder();
                // ```
                match AhoCorasick::builder()
                    .kind(Some(AhoCorasickKind::DFA))
                    .build(&literals)
                {
                    Ok(built) => Some(built),
                    Err(_) => match AhoCorasick::builder().build(&literals) {
                        Ok(built) => Some(built),
                        Err(_) => None,
                    },
                },
            )
        };
        return SetGate {
            prefilter,
            matcher,
            literal_rule,
        };
    }

    /// Reports whether any seeded rule whose literal occurs in `line` satisfies `check`.
    ///
    /// What:
    ///  runs `check` on each rule whose literal is present,
    ///  stopping at the first hit.
    ///  Why:
    ///  the boolean any-rule path over the seeded rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function any_candidate(line: Uint8Array, check: impl FnMut(usize, usize) -> bool): boolean {
    ///   // Rust body below is the implementation.
    /// }
    /// ```
    pub fn any_candidate(
        &self,
        line: &[u8],
        check: &mut impl CandidateCheck,
    ) -> bool {
        let Some(matcher) = &self.matcher else {
            return self.any_rule_without_matcher(line, check);
        };
        // What:    Fast reject: the SIMD prefilter rejects a line with no seed in one
        //          accelerated pass; only on a hit do we enumerate the (overlapping) matches
        //          to find which rules to check, passing each match's start so a rule whose
        //          seed is its leading literal can be checked anchored at that position.
        // Why:     The surrounding function uses this step to keep the matcher behavior
        //          correct at this point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Same step as the Rust statement below, written with ordinary TS objects/functions.
        // ```
        if let Some(prefilter) = &self.prefilter
            && prefilter.find(line, Span::from(0..line.len())).is_none()
        {
            return false;
        }
        for found in matcher.find_overlapping_iter(line) {
            if check.check(self.literal_rule[found.pattern().as_usize()], found.start()) {
                return true;
            }
        }
        return false;
    }

    /// Offers every seeded rule at every byte position when the matcher could not be built.
    ///
    /// What:
    ///  treats a missing matcher with a non-empty `literal_rule` as an unfiltered gate,
    ///  so a build failure checks candidates instead of reporting none.
    ///  Why:
    ///  a failed Aho-Corasick build must stay fail-closed:
    ///  the gate cannot know which seed occurs where without its matcher,
    ///  so it tests every seeded rule at every possible start position,
    ///  and lets the per-rule check decide.
    ///  A rule with no seeds has an empty `literal_rule` and remains outside the gate.
    fn any_rule_without_matcher(
        &self,
        line: &[u8],
        check: &mut impl CandidateCheck,
    ) -> bool {
        if self.literal_rule.is_empty() {
            return false;
        }
        if let Some(prefilter) = &self.prefilter
            && prefilter.find(line, Span::from(0..line.len())).is_none()
        {
            return false;
        }
        let mut highest: usize = 0;
        for &rule in &self.literal_rule {
            if rule > highest {
                highest = rule;
            }
        }
        let mut seen: Vec<bool> = vec![false; highest + 1];
        for &rule in &self.literal_rule {
            if seen[rule] {
                continue;
            }
            seen[rule] = true;
            for pos in 0..line.len() {
                if check.check(rule, pos) {
                    return true;
                }
            }
        }
        return false;
    }

    /// Profiling hook:
    ///  reports whether the SIMD prefilter alone flags a seed.
    ///
    /// What:
    ///  just the prefilter find,
    ///  with no aho-corasick or per-rule fallback.
    ///  Why:
    /// isolates the prefilter's own cost from the cost of the per-rule check it gates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function prefilter_present(line: Uint8Array): boolean {
    ///   // Rust body below is the implementation.
    /// }
    /// ```
    pub fn prefilter_present(
        &self,
        line: &[u8],
    ) -> bool {
        match &self.prefilter {
            Some(prefilter) => return prefilter.find(line, Span::from(0..line.len())).is_some(),
            None => return false,
        }
    }

    /// Reports the start of the next seeded literal at or after `at` in `buf`.
    ///
    /// What:
    ///  a positional SIMD prefilter search over `buf[at..]`,
    ///  `None` when no seed occurs there (or no rule is seeded).
    ///  Why:
    ///  the batch path sweeps the whole concatenated corpus in one pass to mark which lines hold a seed,
    ///  so Teddy runs at full SIMD width over a long buffer instead of paying per-line setup on each short line,
    ///  which is where the negative-line cost dominates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function prefilter_find_from(buf: Uint8Array, at: number): number | null {
    ///   // Rust body below is the implementation.
    /// }
    /// ```
    pub fn prefilter_find_from(
        &self,
        buf: &[u8],
        at: usize,
    ) -> Option<usize> {
        let prefilter = self.prefilter.as_ref()?;
        return prefilter.find(buf, Span::from(at..buf.len())).map(start_of);
    }

    /// Calls `visit` for each seeded rule whose literal occurs in `line`.
    ///
    /// What:
    ///  visits every rule with a literal hit and the hit's start,
    ///  possibly with repeats.
    ///  Why:
    ///  the attribution path collects all seeded hits and the position lets an anchorable rule be checked anchored.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function for_each_candidate(line: Uint8Array, visit: impl FnMut(usize, usize)): void {
    ///   // Rust body below is the implementation.
    /// }
    /// ```
    pub fn for_each_candidate(
        &self,
        line: &[u8],
        visit: &mut impl CandidateVisit,
    ) {
        if let Some(matcher) = &self.matcher {
            for found in matcher.find_overlapping_iter(line) {
                visit.visit(self.literal_rule[found.pattern().as_usize()], found.start());
            }
            return;
        }
        if self.literal_rule.is_empty() {
            return;
        }
        if let Some(prefilter) = &self.prefilter
            && prefilter.find(line, Span::from(0..line.len())).is_none()
        {
            return;
        }
        let mut highest: usize = 0;
        for &rule in &self.literal_rule {
            if rule > highest {
                highest = rule;
            }
        }
        let mut seen: Vec<bool> = vec![false; highest + 1];
        for &rule in &self.literal_rule {
            if seen[rule] {
                continue;
            }
            seen[rule] = true;
            for pos in 0..line.len() {
                visit.visit(rule, pos);
            }
        }
    }
}

/// What:
///     Unit tests for the set-level gate,
///  in a sidecar (max-lines exempt).
/// Why:
///      The package keeps that concept in a separate Rust file so this module can refer to it by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./tests";
/// ```
#[cfg(test)]
#[path = "gate_tests.rs"]
mod tests;
