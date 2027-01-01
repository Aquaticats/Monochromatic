//! What:
//!  The known-failure pattern reader of the branch settings file.
//! Why:
//!  TypeScript compiles each `known` entry as a Unicode RegExp and tests it against failed test names.
//!  This package has no declared regex crate,
//!  so the Rust port supports the anchored literal forms the corpus records
//!  and refuses other constructs explicitly instead of silently accepting them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! new RegExp(source, 'u').test(name);
//! ```

/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;

/// What:
///  `PatternKind` is the compiled shape of one supported known-failure pattern.
///  Its siblings would be a full regex automaton or a closure per pattern.
/// Why:
///  the captured settings use substring,
///  prefix,
///  suffix and exact literal forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PatternKind = { kind: 'contains' | 'starts' | 'ends' | 'equals'; text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
enum PatternKind {
    /// Matches any text containing the literal.
    Contains(
        /// The literal text the line has to contain somewhere.
        String,
    ),
    /// Matches text beginning with the literal.
    StartsWith(
        /// The literal text the line has to start with.
        String,
    ),
    /// Matches text ending with the literal.
    EndsWith(
        /// The literal text the line has to end with.
        String,
    ),
    /// Matches text equal to the literal.
    Equals(
        /// The literal text the whole line has to equal.
        String,
    ),
}

/// One compiled known-failure pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KnownPattern {
    /// What:
    ///  `source` is the pattern text the settings file wrote.
    ///  Its sibling the compiled kind alone would lose the original spelling.
    /// Why:
    ///  fixtures serialize each pattern's source and flags.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pattern.source
    /// ```
    source: String,
    /// What:
    ///  `kind` is the literal matching shape.
    ///  Its sibling a full regex engine has no dependency here.
    /// Why:
    ///  matching a failed test name uses the compiled literal shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const regex = new RegExp(source, 'u');
    /// ```
    kind: PatternKind,
}

/// Construction and matching of one known-failure pattern.
impl KnownPattern {
    /// What:
    ///  `compile` validates and compiles one settings pattern.
    /// Why:
    ///  the settings reader rejects a malformed pattern before any step runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { new RegExp(source, 'u'); } catch (error) { throw ... }
    /// ```
    pub fn compile(source: &str) -> Result<Self, RemoteBranchError> {
        // What: `check_invalid` rejects balanced-delimiter mistakes and unsupported syntax.
        // Why:  the port must not silently treat a regex construct as a literal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // new RegExp(source, 'u');
        // ```
        check_invalid(source)?;
        // What: `starts` records whether a leading caret anchors the start.
        // Why:  JS anchors are the first and last characters for literal patterns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const starts = source.startsWith('^');
        // ```
        let starts: bool = source.starts_with('^');
        // What: `ends` records whether a trailing dollar anchors the end.
        // Why:  the captured patterns use both anchors and each alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ends = source.endsWith('$');
        // ```
        let ends: bool = source.ends_with('$');
        // What: `start` is the text offset after a leading caret.
        // Why:  the anchor is not part of the matched literal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = starts ? 1 : 0;
        // ```
        let start: usize = if starts { 1 } else { 0 };
        // What: `end` is the text offset before a trailing dollar.
        // Why:  the end anchor is not part of the matched literal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = ends ? source.length - 1 : source.length;
        // ```
        let end: usize = if ends { source.len() - 1 } else { source.len() };
        // What: `literal` is the text between any anchors.
        // Why:  the supported forms compare against this literal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const literal = source.slice(start, end);
        // ```
        let literal: &str = &source[start..end];
        // What: `kind` selects the matching shape from the two anchors.
        // Why:  each branch matches the JavaScript regex semantics for that form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = starts && ends ? equals : starts ? startsWith : ends ? endsWith : contains;
        // ```
        let kind: PatternKind = match (starts, ends) {
            (true, true) => PatternKind::Equals(literal.to_owned()),
            (true, false) => PatternKind::StartsWith(literal.to_owned()),
            (false, true) => PatternKind::EndsWith(literal.to_owned()),
            (false, false) => PatternKind::Contains(literal.to_owned()),
        };
        return Ok(Self {
            source: source.to_owned(),
            kind,
        });
    }

    /// What:
    ///  `source` borrows the pattern text the settings file wrote.
    /// Why:
    ///  the captured settings record each pattern's source and flags.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pattern.source;
    /// ```
    pub fn source(&self) -> &str {
        // What: `as_str` borrows the stored source text.
        // Why:  callers read it without copying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.source;
        // ```
        return self.source.as_str();
    }

    /// What:
    ///  `test` answers whether one failed test name matches the pattern.
    /// Why:
    ///  the mask excuses failed names matching any known pattern.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pattern.test(name);
    /// ```
    pub fn test(
        &self,
        name: &str,
    ) -> bool {
        // What: `match` checks the compiled literal shape.
        // Why:  each shape maps to one Rust string predicate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return regex.test(name);
        // ```
        return match &self.kind {
            PatternKind::Contains(text) => name.contains(text.as_str()),
            PatternKind::StartsWith(text) => name.starts_with(text.as_str()),
            PatternKind::EndsWith(text) => name.ends_with(text.as_str()),
            PatternKind::Equals(text) => name == text.as_str(),
        };
    }
}

/// Reject malformed or unsupported regular-expression syntax.
fn check_invalid(source: &str) -> Result<(), RemoteBranchError> {
    // What: `in_class` tracks an unclosed character class.
    // Why:  an unmatched `[` is the captured invalid pattern case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new RegExp(source, 'u') // throws on unbalanced delimiters
    // ```
    let mut in_class: bool = false;
    // What: `escaped` tracks one backslash escape.
    // Why:  escaped brackets must not change class depth.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let escaped = false;
    // ```
    let mut escaped: bool = false;
    for character in source.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if character == '\\' {
            escaped = true;
            continue;
        }
        if character == '[' && !in_class {
            in_class = true;
            continue;
        }
        if character == ']' && in_class {
            in_class = false;
            continue;
        }
    }
    if escaped {
        return Err(invalid_pattern(source, "\\ at end of pattern"));
    }
    if in_class {
        return Err(invalid_pattern(source, "Unterminated character class"));
    }
    // What: `meta` holds regex grammar characters the literal subset cannot evaluate.
    // Why:  accepting them as literals would silently change the settings meaning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/[.*+?()[\]{}|\\]/.test(source)) throw new Error('unsupported');
    // ```
    for character in source.chars() {
        if matches!(
            character,
            '.' | '*' | '+' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '\\'
        ) {
            return Err(invalid_pattern(
                source,
                "Unsupported regular expression construct in the Rust port without the regex crate",
            ));
        }
    }
    return Ok(());
}

/// Build the refusal sentence for one invalid or unsupported pattern.
fn invalid_pattern(
    source: &str,
    detail: &str,
) -> RemoteBranchError {
    // What: `format!` quotes the source and carries the parser detail.
    // Why:  the settings reader wraps this sentence with its path context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Error(`Invalid regular expression: /${source}/u: ${detail}`);
    // ```
    return RemoteBranchError::rented_machine(format!(
        "Invalid regular expression: /{source}/u: {detail}"
    ));
}
