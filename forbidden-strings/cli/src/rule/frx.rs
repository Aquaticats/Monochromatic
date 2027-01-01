//! Rule compiler targeting the in-house `forbidden-regex` engine.
//!
//! This module owns the two-form rule-file format,
//!  the flag policy,
//!  UTF-8 BOM stripping,
//!  redacted load-error reporting,
//!  and both construction paths (from rule text and from a serialized precompiled `RegexSet`).
//!  It is the live load path:
//!  `crate::frx_load` builds the scan's rule sets through these entry points,
//! and `crate::frx_scan` runs them.
//!  The resharp/`regex`-crate pipeline it once sat beside was deleted in the engine-swap teardown (#385).
//!
//! The engine is always in verbose,
//!  multiline mode,
//!  so this compiler never calls `forbidden_regex::compile` (its single-pattern path logs the pattern via `tracing`,
//!  a leak vector).
//!  It builds only through `RegexSet::new` and `RegexSet::from_bytes`,
//!  neither of which logs,
//!  so a failing rule's bytes never reach a subscriber.

/// Imports the engine's compiled-ruleset type and its compile-time error.
use forbidden_regex::{
    CompileError,
    RegexSet,
};

/// Registers the redacted load-error type.
mod error;
/// Registers the literal-to-verbose-dialect escaper.
mod escape;
/// Registers the format autodetector,
///  legacy line parser,
///  and flag policy.
mod format;
/// Registers the tail-format sectioned parser and header grammar.
mod sections;
/// Registers the finder of spaces that the always-verbose engine would skip in a one-line pattern.
mod space_the_engine_skips;

/// Re-exports the redacted load-error type as this module's public failure.
pub use error::LoadError;

/// Re-exports the format decision and BOM strip a caller needs to join several rule sources.
pub(crate) use format::{
    SourceFormat,
    source_format,
    strip_source_bom,
};

/// Re-exports the literal-to-verbose-dialect escaper for the scanner's fuzz targets.
///
/// The `fuzz_literal_roundtrip` target drives this escaper directly (not through the two-form format layer,
///  whose `.trim()`,
///  comment,
///  and regex classification would eat the adversarial cases it must exercise:
///  leading `#`,
///  embedded newlines,
///  a leading `/`).
///  Gated on `fuzzing` so the production surface stays unchanged.
#[cfg(feature = "fuzzing")]
pub use escape::escape_literal;

/// One compiled rule set paired with the per-rule names that drive finding identity.
///
/// `names` is parallel to the set's rule indices:
///  a tail-format source names every rule (its section name,
///  rendered in findings as `rule=<name>`),
///  a legacy source names none (findings fall back to the offset numeric index).
///  Splitting the two out of the parse keeps the engine set free of identity concerns.
pub struct CompiledRules {
    /// Compiled engine set the scan path runs.
    pub set: RegexSet,
    /// Per-rule section names parallel to the set's rule indices;
    ///  `None` for legacy line-based rules.
    pub names: Vec<Option<String>>,
}

/// Runtime rule kind retained across parser and hybrid matcher seam.
pub(crate) enum RuntimeRuleKind {
    /// Original exact literal bytes before dialect escaping.
    ExactLiteral(
        /// Exact source bytes consumed by direct literal matcher.
        Vec<u8>,
    ),
    /// Engine-ready restricted-regex dialect pattern.
    RestrictedRegex(
        /// Parsed dialect pattern consumed by in-house regex engine.
        String,
    ),
}

/// Parsed runtime rule with finding identity and pre-escape kind.
pub(crate) struct RuntimeRuleInput {
    /// Optional tail-format section identity.
    pub(crate) name: Option<String>,
    /// Exact-literal or restricted-regex matcher input.
    pub(crate) kind: RuntimeRuleKind,
}

/// The runtime rule one parsed rule becomes:
/// an exact literal when it has one,
/// a restricted regex otherwise.
fn runtime_input_of(rule: sections::ParsedRule) -> RuntimeRuleInput {
    let kind = if let Some(literal) = rule.literal {
        RuntimeRuleKind::ExactLiteral(literal)
    } else {
        RuntimeRuleKind::RestrictedRegex(rule.pattern)
    };
    return RuntimeRuleInput {
        name: rule.name,
        kind,
    };
}

/// The name and the pattern of one parsed rule,
/// as the two columns `compile_rules` unzips.
fn name_and_pattern_of(rule: sections::ParsedRule) -> (Option<String>, String) {
    return (rule.name, rule.pattern);
}

/// The redacted error for a precompiled set that failed to decode or validate.
fn precompiled_failure(reason: CompileError) -> LoadError {
    return LoadError::Precompiled {
        reason,
    };
}

/// Parses runtime source while preserving bare-literal distinction.
pub(crate) fn parse_runtime_rules(text: &str) -> Result<Vec<RuntimeRuleInput>, LoadError> {
    let rules = format::parse_rules(text)?;
    return Ok(rules.into_iter().map(runtime_input_of).collect());
}

/// Compiles a rule source into a combined `RegexSet` plus its per-rule names.
///
/// Parses the autodetected format (escaping literals,
///  applying the flag policy,
/// stripping a BOM),
///  then compiles all rules together on every processor.
///  Only when that fails does each rule go through the engine alone,
///  to attribute a redacted,
///  index-bearing error to the first offender.
///  Both ways go through `RegexSet::new`,
///  so no pattern is ever logged.
///  Errors carry only an opaque rule index and the engine's static reason,
///  never rule text.
pub fn compile_rules(text: &str) -> Result<CompiledRules, LoadError> {
    let rules = format::parse_rules(text)?;
    let (names, patterns): (Vec<Option<String>>, Vec<String>) =
        rules.into_iter().map(name_and_pattern_of).unzip();
    // Compile everything together first: a set that compiles has no failing rule,
    // so the slow pass over single rules is left out. On the 259-rule baseline and
    // eight processors, compiling and comparing took 103.3 s with that pass in front
    // and 13.8 s without it (2026-12-30).
    let reason_of_the_set = match RegexSet::new(&patterns) {
        Ok(set) => {
            return Ok(CompiledRules {
                set,
                names,
            });
        }
        Err(reason) => reason,
    };
    // `RegexSet::new` over the whole slice reports only its first error without
    // the offending index, so a per-rule pass recovers the index for the redacted
    // diagnostic.
    for (index, pattern) in patterns.iter().enumerate() {
        if let Err(reason) = RegexSet::new(std::slice::from_ref(pattern)) {
            return Err(LoadError::Compile {
                index,
                reason,
            });
        }
    }
    // Every rule compiled alone, so the failure of the set is a genuine engine
    // invariant break, surfaced fail-closed with a sentinel index and the engine's
    // static reason (still no rule text).
    return Err(LoadError::Compile {
        index: patterns.len(),
        reason: reason_of_the_set,
    });
}

/// Compiles a rule source (autodetected format) into a combined `RegexSet`.
///
/// A projection over [`compile_rules`] for callers that only need the engine set
/// (the dialect-port bench binary,
///  the fuzz surface,
///  and the unit tests);
///  the runtime loader uses [`compile_rules`] so findings can carry rule names.
pub fn compile_from_text(text: &str) -> Result<RegexSet, LoadError> {
    let compiled = compile_rules(text)?;
    return Ok(compiled.set);
}

/// Loads a precompiled serialized `RegexSet` from bytes.
///
/// Wraps the engine's `from_bytes`,
///  which decodes and structurally validates the blob before it can match.
///  The planning doc resolved that the builtin baseline
/// is embedded precompiled at build time (runtime compilation is too slow);
///  stage two performs the embedding,
///  and this is the construction path it will use.
///  A decode or validation failure becomes a redacted `Precompiled` error.
pub fn load_precompiled(bytes: &[u8]) -> Result<RegexSet, LoadError> {
    return RegexSet::from_bytes(bytes).map_err(precompiled_failure);
}

/// Registers the compile,
///  redaction,
///  and precompiled round-trip tests
/// (sidecar,
///  lint-exempt).
#[cfg(test)]
mod compile_tests;
