//! What:
//! Patterns that have to fit a text from start to end.
//! Why:
//! `github[.]com` that is only looked for somewhere in a name also fits `github.com.thief.example`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const wholeText = (pattern: string) => new RegExp(`^(?:${pattern})$`);
//! ```

/// What:
/// Import the standard library's part for turning values into text.
/// Why:
/// A refused pattern is explained to the person who wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// Import the regex library.
/// `regex` is the usual one for Rust.
/// It needs time that grows only with the length of the text,
/// whatever the pattern is.
/// `RegexBuilder` makes a pattern with settings and `Regex` is the finished one.
/// Why:
/// Programs decide which names get checked,
/// and none of them must be able to make a check take forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: RegExp, or npm: re2 for the same promise about time.
/// ```
use regex::{
    Regex,
    RegexBuilder,
};

/// What:
/// Import the parser behind the `regex` library.
/// `Ast` is a pattern as it was written,
/// `Parser` makes one from text,
/// and `Visitor` is what `visit` calls for every part of it.
/// Why:
/// A bare dot has to be found where it stands for any character,
/// and not where it is `[.]` or `\.`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RegExpParser, visitRegExpAST } from '@eslint-community/regexpp';
/// ```
use regex_syntax::ast::{
    self,
    Ast,
    Visitor,
    parse::Parser,
};

/// What:
/// Whether a pattern for sites would also fit a stranger's site.
/// Why:
/// Such a pattern is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { strangersCouldMatch } from './sites_that_anyone_could_own.ts';
/// ```
use crate::sites_that_anyone_could_own::strangers_could_match;

/// What:
/// The parsed meaning of a pattern.
/// `Hir` is that meaning after flags such as case insensitivity are applied.
/// Why:
/// Whether a pattern fits every text is a question about its meaning,
/// which the written pattern alone cannot answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Hir } from 'regex-syntax';
/// ```
use regex_syntax::hir::Hir;

/// What:
/// The questions about every text that a pattern can fit.
/// Why:
/// `folder-variables check` names a value pattern such as `.*` that allows any value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyNonEmptyText, everyText } from './texts_a_pattern_fits.ts';
/// ```
use crate::texts_a_pattern_fits::{
    every_non_empty_text,
    every_text,
};

/// What:
/// A pattern that was checked and is ready to be used.
/// Why:
/// There is no way to make one that fits only a part of a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Pattern { #regex: RegExp; written: string }
/// ```
#[derive(Clone, Debug)]
pub struct Pattern {
    /// The pattern with its start and end fixed.
    regex: Regex,
    /// What the person wrote,
    /// for messages.
    written: String,
    /// The same with the home folder in place of `~`.
    full: String,
    /// Whether a dot in the written pattern stands for any character.
    bare_dot: bool,
    /// Whether the pattern can fit every text or every text with content.
    any_text: bool,
}

/// What:
/// What a pattern is matched against.
/// Why:
/// Capital letters mean nothing in the name of a site or a header,
/// but they do in the name of a program,
/// a folder or a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = 'site' | 'header' | 'program' | 'folder' | 'field';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// The name of a site,
    /// such as `api.github.com`.
    Site,
    /// The name of a header,
    /// such as `authorization`.
    Header,
    /// The full path of a program.
    Program,
    /// The full path of a folder.
    Folder,
    /// The name of a field in an address or a text,
    /// or the name of a secret.
    Field,
}

/// What:
/// Why a pattern was refused.
/// Why:
/// Each message shows what to write instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PatternProblem = { kind: 'not a regex'; details: string } | { kind: 'bare dot' | 'strangers' | 'no full path' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternProblem {
    /// The regex library does not understand it.
    NotARegex(
        /// What the library says.
        String,
    ),
    /// A dot in it stands for any character.
    BareDot,
    /// It would also fit a site that belongs to someone else.
    StrangersCouldMatch,
    /// It is for a program or a folder and does not start at the top folder or at the home folder.
    NoFullPath,
}

/// What:
/// The words for a refused pattern.
/// Why:
/// The person can repair the line without looking anything up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for PatternProblem {
    /// Picks the sentence.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            PatternProblem::NotARegex(details) => write!(out, "this is not a regex: {details}"),
            PatternProblem::BareDot => out.write_str(
                "a dot by itself matches any character: write [.] for a dot, or [^.]+ or [^/]+ for a part of a name",
            ),
            PatternProblem::StrangersCouldMatch => out.write_str(
                "this also matches sites that someone else can register: put a whole registered name behind the wildcard, as in [^.]+[.]example[.]com, or list the sites",
            ),
            PatternProblem::NoFullPath => {
                out.write_str("this needs a full path, which starts with / or ~/")
            }
        };
    }
}

/// What:
/// Marks the type as an error.
/// Why:
/// Code that passes on any kind of error can then pass on this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PatternProblem extends Error {}
/// ```
impl std::error::Error for PatternProblem {}

/// What:
/// Making a pattern and asking it.
/// Why:
/// These two are all that the rest of the program needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Pattern = { read, fits, written };
/// ```
impl Pattern {
    /// What:
    /// Checks a pattern and makes it ready.
    /// `home` is the person's home folder,
    /// which `~/` stands for.
    /// Why:
    /// The checks run on the pattern by itself,
    /// before anything is put around it.
    /// Otherwise a stray bracket in it could undo what fixes its start and end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(written: string, kind: Kind, home: string): Pattern // throws PatternProblem
    /// ```
    pub fn read(
        written: &str,
        kind: Kind,
        home: &str,
    ) -> Result<Pattern, PatternProblem> {
        return Pattern::build(written, kind, home, true, true, true, false);
    }

    /// What:
    /// Checks that a pattern is a regular expression and makes it ready.
    /// A bare dot,
    /// a site a stranger could own,
    /// and a path without its top are allowed here;
    /// the caller asks about them afterwards.
    /// Why:
    /// A program that only warns about a broad pattern still has to use it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readPermissive(written: string, kind: Kind, home: string): Pattern
    /// ```
    pub fn read_permissive(
        written: &str,
        kind: Kind,
        home: &str,
    ) -> Result<Pattern, PatternProblem> {
        return Pattern::build(written, kind, home, false, false, false, true);
    }

    /// What:
    /// The shared work behind both ways of reading a pattern.
    /// Why:
    /// Both build the same pattern;
    /// only the checks they refuse on differ.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function build(written: string, kind: Kind, home: string, dotChecked: boolean, strangersChecked: boolean, fullPathChecked: boolean): Pattern
    /// ```
    fn build(
        written: &str,
        kind: Kind,
        home: &str,
        refuse_bare_dot: bool,
        refuse_strangers: bool,
        require_full_path: bool,
        dot_matches_new_line: bool,
    ) -> Result<Pattern, PatternProblem> {
        let is_a_path: bool = matches!(kind, Kind::Program | Kind::Folder);
        if require_full_path && is_a_path && !written.starts_with('/') && !written.starts_with("~/")
        {
            return Err(PatternProblem::NoFullPath);
        }
        let as_written: Ast = match Parser::new().parse(written) {
            Ok(tree) => tree,
            Err(problem) => return Err(PatternProblem::NotARegex(problem.kind().to_string())),
        };
        let bare_dot: bool = has_a_bare_dot(&as_written);
        if refuse_bare_dot && bare_dot {
            return Err(PatternProblem::BareDot);
        }
        let meaning: Hir = match regex_syntax::parse(written) {
            Ok(meaning) => meaning,
            Err(problem) => return Err(PatternProblem::NotARegex(problem.to_string())),
        };
        if refuse_strangers && kind == Kind::Site && strangers_could_match(&meaning) {
            return Err(PatternProblem::StrangersCouldMatch);
        }
        let any_text: bool = every_text(&meaning) || every_non_empty_text(&meaning);
        // A folder is the same with and without a slash at its end.
        let written_path: &str = if kind == Kind::Folder && written.len() > 1 {
            written.trim_end_matches('/')
        } else {
            written
        };
        // What:
        // `strip_prefix` gives the rest behind `~`,
        // and `escape` makes every sign in the home folder stand for itself.
        // Why:
        // A home folder such as `/home/a.b` must not turn into a pattern.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const full = written.startsWith('~') ? RegExp.escape(home) + written.slice(1) : written;
        // ```
        let full: String = match written_path.strip_prefix('~') {
            Some(rest) if is_a_path => format!("{}{rest}", regex::escape(home)),
            _ => written_path.to_owned(),
        };
        let built: Result<Regex, regex::Error> = RegexBuilder::new(&format!("^(?:{full})$"))
            .case_insensitive(matches!(kind, Kind::Site | Kind::Header))
            .dot_matches_new_line(dot_matches_new_line)
            .build();
        return match built {
            Ok(regex) => Ok(Pattern {
                regex,
                written: written.to_owned(),
                full,
                bare_dot,
                any_text,
            }),
            Err(problem) => Err(PatternProblem::NotARegex(problem.to_string())),
        };
    }

    /// What:
    /// Whether the whole text fits.
    /// Why:
    /// Every decision about a secret comes down to this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fits(text: string): boolean
    /// ```
    pub fn fits(
        &self,
        text: &str,
    ) -> bool {
        return self.regex.is_match(text);
    }

    /// What:
    /// The pattern as the person wrote it.
    /// Why:
    /// Messages show this one,
    /// so it can be found in the file again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get written(): string
    /// ```
    pub fn written(&self) -> &str {
        return &self.written;
    }

    /// What:
    /// Whether a dot in the written pattern stands for any character.
    /// Why:
    /// `api.github.com` also fits `apixgithub.com`,
    /// which anyone can register,
    /// so a check warns about it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasABareDot(): boolean
    /// ```
    pub fn has_a_bare_dot(&self) -> bool {
        return self.bare_dot;
    }

    /// What:
    /// Whether the pattern fits every text or every text that is not empty.
    /// Why:
    /// `.*` allows any value,
    /// and a person should be told that the line allows more than it seems.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allowsAnyText(): boolean
    /// ```
    pub fn allows_any_text(&self) -> bool {
        return self.any_text;
    }

    /// What:
    /// The one text that this pattern fits when it fits no other,
    /// or `None` when it can fit more than one.
    /// Why:
    /// A name that runs code must be written letter by letter,
    /// not as a pattern that also fits other names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// literalText(): string | undefined
    /// ```
    pub fn literal_text(&self) -> Option<String> {
        return self.plain_path();
    }

    /// What:
    /// The path that this pattern stands for,
    /// or `None` when it can fit more than one.
    /// Why:
    /// Most rules name one program.
    /// That one can be looked for,
    /// and a terminal can start it in the right way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plainPath(): string | undefined
    /// ```
    pub fn plain_path(&self) -> Option<String> {
        let mut plain: String = String::new();
        let with_plain_dots: String = self.full.replace("[.]", "\\.");
        let mut signs = with_plain_dots.chars();
        while let Some(sign) = signs.next() {
            if sign == '\\' {
                // Behind a backslash a letter has a meaning of its own, and any other sign is itself.
                let itself: char = signs.next()?;
                if itself.is_ascii_alphanumeric() {
                    return None;
                }
                plain.push(itself);
            } else if sign.is_alphanumeric() || "/_-@".contains(sign) {
                plain.push(sign);
            } else {
                return None;
            }
        }
        return Some(plain);
    }
}

/// What:
/// Whether any of several patterns fits.
/// Why:
/// Every list of patterns in the rules means "one of these".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anyFits = (patterns: Pattern[], text: string) => patterns.some(p => p.fits(text));
/// ```
pub fn any_fits(
    patterns: &[Pattern],
    text: &str,
) -> bool {
    for pattern in patterns {
        if pattern.fits(text) {
            return true;
        }
    }
    return false;
}

/// What:
/// Remembers whether a dot that stands for any character was seen.
/// Why:
/// The parser calls it for every part of a pattern,
/// also deep inside of brackets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let found = false;
/// ```
struct DotFinder {
    /// Whether there was one so far.
    found: bool,
}

/// What:
/// What to do with each part of a pattern.
/// `Output` is the answer in the end,
/// and `Err` is a failure that cannot happen here.
/// Why:
/// The library walks through the pattern without calling itself again and again,
/// so a deeply nested one does no harm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// visitRegExpAST(tree, { onAnyCharacterSetEnter: () => { found = true; } });
/// ```
impl Visitor for DotFinder {
    /// The answer is yes or no.
    type Output = bool;
    /// Nothing can go wrong while looking.
    type Err = std::convert::Infallible;

    /// Hands out the answer at the end.
    fn finish(self) -> Result<bool, std::convert::Infallible> {
        return Ok(self.found);
    }

    /// Looks at one part before the parts inside of it.
    fn visit_pre(
        &mut self,
        part: &Ast,
    ) -> Result<(), std::convert::Infallible> {
        if matches!(part, Ast::Dot(_)) {
            self.found = true;
        }
        return Ok(());
    }
}

/// What:
/// Whether a dot in the pattern stands for any character.
/// Why:
/// `api.github.com` also fits `apixgithub.com`,
/// which anyone can register.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasABareDot(tree: Ast): boolean
/// ```
fn has_a_bare_dot(tree: &Ast) -> bool {
    // What:
    // The `let Ok(...)` has no `else`,
    // because the failure type has no values.
    // Why:
    // The compiler knows that this always gives an answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found;
    // ```
    let Ok(found) = ast::visit(
        tree,
        DotFinder {
            found: false,
        },
    );
    return found;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // patterns_for_the_whole_text.unit.test.ts
/// ```
#[cfg(test)]
#[path = "patterns_for_the_whole_text_tests.rs"]
mod tests;
