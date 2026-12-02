//! What:
//! One component of a workspace member pattern,
//! read the way the `glob` crate reads it,
//! and matched against one directory name in one loop.
//! Why:
//! cargo hands every member pattern to `glob::glob`
//! (`rust-lang/cargo`,
//! `src/workspace/workspace.rs`,
//! `members_paths` and `expand_member_path`),
//! so the pattern language is that crate's:
//! `?` is one character and not one byte,
//! `[...]` and `[!...]` are character classes with ranges,
//! a third `*` in a row and a `**` that is not a whole path component are refused,
//! and a `[` with no closing `]` is refused.
//! This reader does the same,
//! and matches in one loop instead of one call per byte of the pattern:
//! a manifest inside the 1 MiB bound with 250,000 stars in one pattern aborted the pass on a stack overflow
//! (Low 2 of the second-pass read of `0.1.5-alpha.25`),
//! and a manifest cargo refuses is one this pass names rather than one it drives into the matcher.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type CharSet = { kind: 'single'; one: string } | { kind: 'between'; from: string; to: string }
//! export type Token =
//!   | { kind: 'anyOne' } | { kind: 'anyRun' }
//!   | { kind: 'within'; sets: CharSet[] } | { kind: 'except'; sets: CharSet[] }
//!   | { kind: 'exactly'; one: string }
//! export class ComponentPattern { static parse(text: string): ComponentPattern; matches(name: string): boolean }
//! ```

/// What:
/// `pub(super) enum CharSet` is one entry of a character class:
/// a single character or a range of them.
/// Why:
/// `[ab]` lists characters and `[a-z]` lists a range,
/// and the two are read differently,
/// which is the same pair of entries the `glob` crate keeps (`SingleChar` and `CharRange`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CharSet = { kind: 'single'; one: string } | { kind: 'between'; from: string; to: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum CharSet {
    /// One character,
    /// as `a` in `[ab]`.
    Single(
        /// The character it matches.
        char,
    ),
    /// A range of characters,
    /// as `a-z` in `[a-z]`.
    Between(
        /// The first character of the range.
        char,
        /// The last character of the range.
        char,
    ),
}

/// What:
/// `pub(super) enum Token` is one thing a pattern component asks of one character of a name,
/// or,
/// for a run,
/// of several.
/// Why:
/// The matcher reads the pattern as these tokens,
/// so one loop over them replaces the one call per byte the pass made before,
/// and a class costs one comparison rather than one byte of pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Token = { kind: 'anyOne' } | { kind: 'anyRun' } | { kind: 'within'; sets: CharSet[] } | { kind: 'except'; sets: CharSet[] } | { kind: 'exactly'; one: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Token {
    /// `?`:
    /// exactly one character.
    AnyOne,
    /// `*`:
    /// any run of characters,
    /// empty included.
    AnyRun,
    /// `[...]`:
    /// one character of the class.
    Within(
        /// The class's entries.
        Vec<CharSet>,
    ),
    /// `[!...]`:
    /// one character outside the class.
    Except(
        /// The class's entries.
        Vec<CharSet>,
    ),
    /// Any other character:
    /// itself.
    Exactly(
        /// The character it matches.
        char,
    ),
}

/// What:
/// `pub(super) struct ComponentPattern` is one component of a member pattern,
/// already read,
/// with the tokens its characters name.
/// Why:
/// A component is read once and matched against every name beside the folder above it,
/// so a `crates/*` over a folder of 100,000 entries parses one pattern and not 100,000.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ComponentPattern = { text: string; tokens: Token[] }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ComponentPattern {
    /// The tokens the component's characters name,
    /// in order.
    tokens: Vec<Token>,
}

/// What:
/// `impl ComponentPattern` holds the two things one pattern component does:
/// it is read once from the manifest's text,
/// and it is matched against each name beside the folder above it.
/// Why:
/// Reading and matching are separate calls because one pattern meets many names,
/// and a class or a `?` costs the same whether it is matched once or a hundred thousand times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComponentPattern { static parse(text: string): ComponentPattern; matches(name: string): boolean }
/// ```
impl ComponentPattern {
    /// What:
    /// `pub(super) fn parse(text: &str) -> Result<ComponentPattern, String>` reads one pattern component,
    /// and answers the refusal cargo's own reader gives for a component it will not read.
    /// Why:
    /// A component cargo refuses is one no cargo build there ever used,
    /// so the pass says so and keeps every dated nightly rather than guessing what it might have named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(text: string): ComponentPattern | { refused: string }
    /// ```
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let characters: Vec<char> = text.chars().collect();
        let mut tokens: Vec<Token> = Vec::new();
        let mut at: usize = 0;
        while at < characters.len() {
            let character: char = characters[at];
            if character == '?' {
                tokens.push(Token::AnyOne);
                at += 1;
                continue;
            }
            if character == '*' {
                let start: usize = at;
                while at < characters.len() && characters[at] == '*' {
                    at += 1;
                }
                let count: usize = at - start;
                if count > 2 {
                    return Err(format!(
                        "its pattern \"{text}\" holds {count} `*` in a row, and cargo's glob reads two at most"
                    ));
                }
                if count == 2 {
                    return Err(format!(
                        "its pattern \"{text}\" holds a `**` that is not a whole path component, and cargo's glob reads `**` alone between the `/`s of a pattern"
                    ));
                }
                tokens.push(Token::AnyRun);
                continue;
            }
            if character == '[' {
                let Some((token, after)) = class_at(&characters, at) else {
                    return Err(format!(
                        "its pattern \"{text}\" holds a `[` that cargo's glob reads as no character class"
                    ));
                };
                tokens.push(token);
                at = after;
                continue;
            }
            // What: any other character is itself, `]` and `!` outside a class included.
            // Why: cargo's reader takes those as plain characters, so a name holding one is matched by a pattern holding one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // tokens.push({ kind: 'exactly', one: character }); at += 1;
            // ```
            tokens.push(Token::Exactly(character));
            at += 1;
        }
        return Ok(Self {
            tokens,
        });
    }

    /// What:
    /// `pub(super) fn matches(&self, name: &str) -> bool` says whether one directory name is matched by this component.
    /// Why:
    /// A name that is not matched is not a member directory,
    /// so its pin files are not the pins of this workspace.
    ///
    /// How its time is bounded,
    /// which is what keeps a pass from hanging on a manifest:
    /// the name is one entry of a folder,
    /// so the file system bounds it at `NAME_MAX`,
    /// 255 bytes on this machine (`getconf NAME_MAX` of the build folder),
    /// while the pattern is bounded only by the manifest's 1 MiB.
    /// Each step of the loop below either advances one character of the name or one token,
    /// or moves the mark a `*` has reached one character further,
    /// and the mark never goes back,
    /// so the loop runs at most (name characters + 1) × (tokens + 1) steps:
    /// linear in the pattern for a name of any fixed length,
    /// with no call of itself and so no growth of the stack,
    /// and no allocation beyond the name's characters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matches(name: string): boolean {
    ///   const chars = [...name]; let i = 0; let j = 0; let runAt: number | undefined; let mark = 0;
    ///   while (i < chars.length) {
    ///     if (j < this.tokens.length && consumed(this.tokens[j], chars[i])) { j += 1; i += 1; continue }
    ///     if (j < this.tokens.length && this.tokens[j].kind === 'anyRun') { runAt = j; mark = i; j += 1; continue }
    ///     if (runAt === undefined) return false
    ///     mark += 1; if (mark > chars.length) return false; i = mark; j = runAt + 1;
    ///   }
    ///   while (j < this.tokens.length && this.tokens[j].kind === 'anyRun') j += 1
    ///   return j === this.tokens.length
    /// }
    /// ```
    pub(super) fn matches(
        &self,
        name: &str,
    ) -> bool {
        let characters: Vec<char> = name.chars().collect();
        let mut name_at: usize = 0;
        let mut token_at: usize = 0;
        // What: `run_at` is the token a `*` stands at, the last place the match may start over from, and `mark` is the name
        // character that `*` is taken to have consumed.
        // Why: a run may consume any number of characters, so the only way back is to let it consume one more, which costs no
        // stack and never revisits a character it has passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let runAt: number | undefined = undefined; let mark = 0;
        // ```
        let mut run_at: Option<usize> = None;
        let mut mark: usize = 0;
        while name_at < characters.len() {
            if token_at < self.tokens.len() {
                let token: &Token = &self.tokens[token_at];
                if *token == Token::AnyRun {
                    run_at = Some(token_at);
                    mark = name_at;
                    token_at += 1;
                    continue;
                }
                if consumed(token, characters[name_at]) {
                    token_at += 1;
                    name_at += 1;
                    continue;
                }
            }
            let Some(star) = run_at else {
                return false;
            };
            mark += 1;
            if mark > characters.len() {
                return false;
            }
            name_at = mark;
            token_at = star + 1;
        }
        while token_at < self.tokens.len() && self.tokens[token_at] == Token::AnyRun {
            token_at += 1;
        }
        // What: the name ended, and every token left is a `*`, so the pattern is matched.
        // Why: a `*` matches the empty run, which is what a pattern of `crates/*` meeting no characters left means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return tokenAt === this.tokens.length;
        // ```
        return token_at == self.tokens.len();
    }
}

/// What:
/// `fn consumed(token: &Token, character: char) -> bool` says whether one token matches one character.
/// Why:
/// The matcher asks this once per step,
/// and the four kinds of token answer in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const consumed = (token: Token, character: string): boolean => token.kind === 'anyOne' || (token.kind === 'exactly' && token.one === character) || (token.kind === 'within' && holds(token.sets, character)) || (token.kind === 'except' && !holds(token.sets, character));
/// ```
fn consumed(
    token: &Token,
    character: char,
) -> bool {
    return match token {
        Token::AnyOne => true,
        Token::Exactly(one) => *one == character,
        Token::Within(sets) => holds(sets, character),
        Token::Except(sets) => !holds(sets, character),
        Token::AnyRun => false,
    };
}

/// What:
/// `fn holds(sets: &[CharSet], character: char) -> bool` says whether one character is in a class.
/// Why:
/// `[ab]` and `[a-z]` are lists of entries,
/// and this is the one place that reads what an entry is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holds = (sets: CharSet[], character: string): boolean => sets.some((set) => set.kind === 'single' ? set.one === character : character >= set.from && character <= set.to);
/// ```
fn holds(
    sets: &[CharSet],
    character: char,
) -> bool {
    for set in sets {
        match set {
            CharSet::Single(one) if *one == character => return true,
            CharSet::Between(first, last) if character >= *first && character <= *last => {
                return true;
            }
            _ => {}
        }
    }
    return false;
}

/// What:
/// `fn class_at(characters: &[char], at: usize) -> Option<(Token, usize)>` reads the character class that starts at the `[`
/// at `at`,
/// and answers the class and the position after its closing `]`.
/// Why:
/// cargo's reader takes `[!...]` as the negated class and `[...]` as the class,
/// and takes a `[` with no closing `]` as no pattern at all,
/// so this answers the same three ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const classAt = (characters: string[], at: number): [Token, number] | undefined => {
///   if (at + 4 <= characters.length && characters[at + 1] === '!') {
///     const close = characters.slice(at + 3).indexOf(']');
///     if (close >= 0) return [{ kind: 'except', sets: setsOf(characters.slice(at + 2, at + 3 + close)) }, at + close + 4]
///   } else if (at + 3 <= characters.length && characters[at + 1] !== '!') {
///     const close = characters.slice(at + 2).indexOf(']');
///     if (close >= 0) return [{ kind: 'within', sets: setsOf(characters.slice(at + 1, at + 2 + close)) }, at + close + 3]
///   }
///   return undefined
/// }
/// ```
fn class_at(
    characters: &[char],
    at: usize,
) -> Option<(Token, usize)> {
    if at + 4 <= characters.len() && characters[at + 1] == '!' {
        let close: Option<usize> = characters[at + 3..].iter().position(|found| {
            return *found == ']';
        });
        if let Some(offset) = close {
            let sets: Vec<CharSet> = sets_of(&characters[at + 2..at + 3 + offset]);
            return Some((Token::Except(sets), at + offset + 4));
        }
    } else if at + 3 <= characters.len() && characters[at + 1] != '!' {
        let close: Option<usize> = characters[at + 2..].iter().position(|found| {
            return *found == ']';
        });
        if let Some(offset) = close {
            let sets: Vec<CharSet> = sets_of(&characters[at + 1..at + 2 + offset]);
            return Some((Token::Within(sets), at + offset + 3));
        }
    }
    return None;
}

/// What:
/// `fn sets_of(content: &[char]) -> Vec<CharSet>` reads the entries of one character class.
/// Why:
/// cargo's `parse_char_specifiers` reads `a-b` as a range and anything else as a single character,
/// and a class is matched by those entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setsOf = (content: string[]): CharSet[] => { const out: CharSet[] = []; let i = 0; while (i < content.length) { if (i + 3 <= content.length && content[i + 1] === '-') { out.push({ kind: 'between', from: content[i], to: content[i + 2] }); i += 3 } else { out.push({ kind: 'single', one: content[i] }); i += 1 } } return out }
/// ```
fn sets_of(content: &[char]) -> Vec<CharSet> {
    let mut sets: Vec<CharSet> = Vec::new();
    let mut at: usize = 0;
    while at < content.len() {
        if at + 3 <= content.len() && content[at + 1] == '-' {
            sets.push(CharSet::Between(content[at], content[at + 2]));
            at += 3;
            continue;
        }
        sets.push(CharSet::Single(content[at]));
        at += 1;
    }
    return sets;
}

/// The tests of the pattern reader and its matcher.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "member_pattern_tests.rs"]
mod member_pattern_tests;
