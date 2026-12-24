//! What:
//! The configuration once every pattern is compiled and every entry checked.
//! Why:
//! Drawing a prompt must not fail halfway,
//! so everything that can be wrong in a file is settled before it becomes one of these.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type LoadedConfiguration = { configuration: Configuration; notices: Notice[] };
//! type Configuration = { lines: LineLayout[]; segments: BTreeMap<string, SegmentSettings>; accountMasking: AccountMasking };
//! ```

/// Import the sorted table.
/// What:
/// `BTreeMap` is the standard table of Rust that keeps its keys in sorted order.
/// Its sibling `HashMap` finds a key faster but forgets the order.
/// Why:
/// The segment settings are looked up by name while the prompt is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const segments = new Map<string, SegmentSettings>();
/// ```
use std::collections::BTreeMap;

/// Import the pattern matching.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// `Regex` is one compiled pattern.
/// Why:
/// A rewrite and an output pattern run on every prompt,
/// so each is compiled once when the configuration is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const pattern = new RegExp('^npm', 'u');
/// ```
use regex::Regex;

/// What:
/// Import the types of a configuration file.
/// Why:
/// The ready configuration keeps the configured line shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineLayout } from './configuration_as_written.ts';
/// ```
use crate::reading_the_configuration::configuration_as_written::LineLayout;

/// What:
/// Import the notice type.
/// Why:
/// A loaded configuration hands its notices to whoever shows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from './configuration_mistakes.ts';
/// ```
use crate::reading_the_configuration::configuration_mistakes::Notice;

/// What:
/// Import the resolved template pieces and their expansion.
/// Why:
/// A rewrite keeps its checked template so applying it cannot fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResolvedTemplatePart, expandResolvedTemplate } from './filling_matched_text_into_a_rewrite.ts';
/// ```
use crate::reading_the_configuration::filling_matched_text_into_a_rewrite::{
    ResolvedTemplatePart,
    expand_resolved_template,
};

/// The name `gcloud`'s account value has in a rewrite's `value`.
pub const GCLOUD_ACCOUNT_VALUE: &str = "account";

/// The name `gcloud`'s region value has in a rewrite's `value`.
pub const GCLOUD_REGION_VALUE: &str = "region";

/// What:
/// The configuration along with every notice raised while reading it.
/// Why:
/// The prompt reads the configuration,
/// and the person sees the notices in the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LoadedConfiguration = { configuration: Configuration; notices: Notice[] };
/// ```
#[derive(Clone, Debug)]
pub struct LoadedConfiguration {
    /// What the prompt uses.
    pub configuration: Configuration,
    /// Everything wrong in the files,
    /// in the order it was found.
    pub notices: Vec<Notice>,
}

/// What:
/// The whole configuration ready for the prompt.
/// Why:
/// Every pattern is compiled and every switch entry is split into its name and whether it turns the segment off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Configuration = {
///   lines: LineLayout[];
///   segments: BTreeMap<string, SegmentSettings>;
///   account_masking: AccountMasking;
/// };
/// ```
#[derive(Clone, Debug)]
pub struct Configuration {
    /// The lines of the prompt.
    pub lines: Vec<LineLayout>,
    /// Settings by segment name.
    pub segments: BTreeMap<String, SegmentSettings>,
    /// How the Google Cloud account becomes its shown text.
    pub account_masking: AccountMasking,
}

/// What:
/// A rewrite ready to run.
/// `with_template` is the resolved template,
/// so applying it cannot fail.
/// Why:
/// Replacing every match needs the compiled pattern and the text to put in each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompiledRewrite = { value?: string; replace: RegExp; replaceText: string; template: ResolvedTemplatePart[] };
/// ```
#[derive(Clone, Debug)]
pub struct CompiledRewrite {
    /// The value the rewrite applies to,
    /// when the segment has more than one.
    pub value: Option<String>,
    /// The compiled pattern.
    pub replace: Regex,
    /// The pattern as it was written,
    /// for messages and tests.
    pub replace_text: String,
    /// The template with every group name turned into its number.
    pub template: Vec<ResolvedTemplatePart>,
}

/// What:
/// Applies a compiled rewrite to one text.
/// Why:
/// Every match of `replace` is replaced and nothing else changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyRewrite(rewrite: CompiledRewrite, text: string): string
/// ```
impl CompiledRewrite {
    /// What:
    /// Replaces every match of the pattern with its expanded template.
    /// Why:
    /// The account mask relies on every match being replaced to keep the text's length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let result = '';
    /// let copiedUntil = 0;
    /// for (const match of text.matchAll(rewrite.replace)) {
    ///   result += text.slice(copiedUntil, match.index);
    ///   result += expandResolvedTemplate(rewrite.template, match);
    ///   copiedUntil = match.index + match[0].length;
    /// }
    /// result += text.slice(copiedUntil);
    /// return result;
    /// ```
    pub fn apply(
        &self,
        text: &str,
    ) -> String {
        // What:
        // `String::new()` makes an empty growable text for the result.
        // Its sibling `&str` cannot grow as pieces are appended.
        // Why:
        // Every unchanged piece and every replacement is put into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result = '';
        // ```
        let mut result: String = String::new();
        let mut copied_until: usize = 0;
        // What:
        // `captures_iter` walks every match of the pattern in the text from left to right.
        // Why:
        // A rewrite replaces every match,
        // not just the first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const captures of text.matchAll(rewrite.replace)) { /* ... */ }
        // ```
        for captures in self.replace.captures_iter(text) {
            // What:
            // `captures.get(0)` is the whole matched text,
            // and `expect` takes it out with a message if the pattern library gives none.
            // Why:
            // The regex library always makes group 0 the whole match,
            // so a missing one cannot come from a person's file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const whole = captures[0];
            // ```
            let whole: regex::Match<'_> =
                captures.get(0).expect("group 0 is always the whole match");
            result.push_str(&text[copied_until..whole.start()]);
            result.push_str(&expand_resolved_template(&self.template, &captures));
            copied_until = whole.end();
        }
        result.push_str(&text[copied_until..]);
        return result;
    }
}

/// What:
/// A pattern that picks the kept text out of a command's output.
/// Why:
/// A declared segment stores its checked pattern beside its source text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutputPattern = { text: string; pattern: RegExp };
/// ```
#[derive(Clone, Debug)]
pub struct OutputPattern {
    /// The pattern as it was written,
    /// for messages and tests.
    pub text: String,
    /// The compiled pattern.
    pub pattern: Regex,
}

/// What:
/// Reads the value a command's output gives a segment.
/// Why:
/// A pattern with a capture keeps that group and one without keeps the whole match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputValue(outputPattern: OutputPattern, output: string): string | undefined
/// ```
impl OutputPattern {
    /// What:
    /// Finds the pattern in the output and returns its first group or its whole match.
    /// Why:
    /// A command's output usually holds a version beside a program name,
    /// and occasionally the whole output is the value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const captures = outputPattern.pattern.exec(output);
    /// if (captures === null) return undefined;
    /// return captures[1] ?? captures[0];
    /// ```
    pub fn value_in(
        &self,
        output: &str,
    ) -> Option<String> {
        // What:
        // `captures` returns `Some` when the pattern matches and `None` otherwise,
        // and the `?` ends the function with that `None`.
        // Why:
        // Output that does not match keeps no value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const captures = self.pattern.exec(output);
        // if (captures === null) return undefined;
        // ```
        let captures = self.pattern.captures(output)?;
        // What:
        // `expect` takes the whole match out,
        // and `unwrap_or` falls back to it when there is no first capture group.
        // Why:
        // The whole match is always group 0,
        // and a pattern without brackets keeps its whole match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const whole = captures[0];
        // const value = captures[1] ?? whole;
        // ```
        let whole: regex::Match<'_> = captures.get(0).expect("group 0 is always the whole match");
        let value: regex::Match<'_> = captures.get(1).unwrap_or(whole);
        // What:
        // `.to_string()` allocates an owned `String` copied from the matched slice.
        // Why:
        // The caller keeps the value after the output text is dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Some(value.as_str().to_string());
    }
}

/// What:
/// One name that switches a segment on or off.
/// Why:
/// A name starting with `!` turns the segment off when it is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SwitchEntry = { name: string; turns_off: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwitchEntry {
    /// The file name,
    /// extension,
    /// folder name or variable name.
    pub name: String,
    /// True when the name's presence turns the segment off.
    pub turns_off: bool,
}

/// What:
/// Every kind of name that can switch one segment on or off.
/// Why:
/// A declared segment keeps its detection lists ready for the worker to test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SegmentSwitches = {
///   files: SwitchEntry[];
///   extensions: SwitchEntry[];
///   folders: SwitchEntry[];
///   environment: SwitchEntry[];
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SegmentSwitches {
    /// File names in the folder.
    pub files: Vec<SwitchEntry>,
    /// File extensions in the folder.
    pub extensions: Vec<SwitchEntry>,
    /// Direct child folder names.
    pub folders: Vec<SwitchEntry>,
    /// Environment variable names.
    pub environment: Vec<SwitchEntry>,
}

/// What:
/// Everything the prompt needs to know about one segment.
/// Why:
/// The configuration hands this to whichever part draws or runs the segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SegmentSettings = {
///   rewrite?: CompiledRewrite;
///   switches: SegmentSwitches;
///   run?: string[];
///   output_pattern?: OutputPattern;
/// };
/// ```
#[derive(Clone, Debug)]
pub struct SegmentSettings {
    /// The rewrite applied to the segment's value,
    /// when its pattern compiled.
    pub rewrite: Option<CompiledRewrite>,
    /// What switches a declared segment on or off.
    pub switches: SegmentSwitches,
    /// The program and arguments a declared segment runs.
    pub run: Option<Vec<String>>,
    /// The pattern kept from the command's output.
    pub output_pattern: Option<OutputPattern>,
}

/// What:
/// How the Google Cloud account becomes its shown text.
/// Why:
/// The account must never show unmasked unless the person explicitly said so,
/// and a failure shows stars instead of the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AccountMasking = { kind: 'rewrite'; rewrite: CompiledRewrite }
///   | { kind: 'fail-closed' }
///   | { kind: 'unmasked' };
/// ```
#[derive(Clone, Debug)]
pub enum AccountMasking {
    /// Apply the compiled rewrite to the account.
    Rewrite(
        /// The rewrite that masks the account.
        CompiledRewrite,
    ),
    /// Show one `*` for each character of the account.
    FailClosed,
    /// Show the account as it is,
    /// because the person set `unmask-account` to true.
    Unmasked,
}

/// What:
/// One `*` for every character of the account.
/// Why:
/// Stars of the same length hide the address while keeping its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const starsToLength = (text: string): string => '*'.repeat([...text].length);
/// ```
fn stars_to_length(text: &str) -> String {
    // What:
    // `.chars().count()` counts whole characters, not bytes.
    // Why:
    // An address with an accented letter is one character there and two bytes in UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = [...text].length;
    // ```
    let length: usize = text.chars().count();
    return "*".repeat(length);
}

/// What:
/// The account mask the earlier shipped default produced:
/// one star for one character,
/// the first character and a star for two,
/// and the first and last characters with a star for each character between them otherwise.
/// Why:
/// The shipped default's pattern matches three characters or more,
/// so shorter accounts and a rewrite that matches nothing keep a fail-closed mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function starsLikeTheEarlierDefault(text: string): string {
///   const characters = [...text];
///   if (characters.length <= 1) return '*'.repeat(characters.length);
///   if (characters.length === 2) return characters[0] + '*';
///   return characters[0] + '*'.repeat(characters.length - 2) + characters[characters.length - 1];
/// }
/// ```
fn stars_like_the_earlier_default(text: &str) -> String {
    // What:
    // `Vec<char>` is an owned growable list of characters,
    // its sibling `&[char]` is a borrowed slice and `[char; N]` has a fixed length.
    // Why:
    // The mask needs both ends and the count of characters between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...text];
    // ```
    let characters: Vec<char> = text.chars().collect();
    // What:
    // A single character or no character has no ends to keep.
    // Why:
    // One character becomes one star, as the earlier mask did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (characters.length <= 1) return '*'.repeat(characters.length);
    // ```
    if characters.len() <= 1 {
        return stars_to_length(text);
    }
    // What:
    // `characters[0]` borrows the first character.
    // Why:
    // Two characters keep the first and star the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (characters.length === 2) return characters[0] + '*';
    // ```
    if characters.len() == 2 {
        let first: char = characters[0];
        // What:
        // `format!` builds the owned text from the first character and a star.
        // Why:
        // The earlier mask kept the first character of a two-character account.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${first}*`;
        // ```
        return format!("{first}*");
    }
    let first: char = characters[0];
    let last: char = characters[characters.len() - 1];
    // What:
    // `"*".repeat(...)` makes the middle stars,
    // and `.len() - 2` counts every character between the kept ends.
    // Why:
    // The earlier mask kept the length of the hidden middle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const middle = '*'.repeat(characters.length - 2);
    // ```
    let middle: String = "*".repeat(characters.len() - 2);
    // What:
    // `format!` puts the kept ends around the middle stars.
    // Why:
    // The shorter shipped pattern needs a fallback with the old mask's shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${first}${middle}${last}`;
    // ```
    return format!("{first}{middle}{last}");
}

/// What:
/// Turns the Google Cloud account into the text the prompt shows.
/// Why:
/// Every path through the configuration ends here,
/// so no mistake can show the address unmasked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskAccount(configuration: Configuration, account: string): string
/// ```
impl Configuration {
    /// What:
    /// Says whether any configured line names `segment_name` in its `start` or `end` list.
    /// `bool` is either `true` or `false`;
    /// its sibling `Option<bool>` could not say "no line names it" apart from "no answer".
    /// Why:
    /// A segment that no line names must start no process,
    /// so the worker asks this before it runs a segment's command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isNamedByAnyLine(configuration: Configuration, segmentName: string): boolean {
    ///   return configuration.lines.some((line) => line.start.includes(segmentName) || line.end.includes(segmentName));
    /// }
    /// ```
    pub fn is_named_by_any_line(
        &self,
        segment_name: &str,
    ) -> bool {
        // What:
        // `for line in &self.lines` visits each configured line in order,
        // borrowing the list rather than taking ownership of it.
        // Why:
        // One matched line is enough to prove the configuration names this segment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const line of self.lines) { ... }
        // ```
        for line in &self.lines {
            // What:
            // `for name in &line.start` borrows each name in the line's left-hand list.
            // Why:
            // A segment named there is placed on the line and must run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const name of line.start) { ... }
            // ```
            for name in &line.start {
                // `name.as_str()` lends the name as `&str`; `segment_name` is already `&str`,
                // so the comparison needs no ownership of either text.
                if name.as_str() == segment_name {
                    return true;
                }
            }
            // What:
            // `for name in &line.end` borrows each name in the line's right-hand list.
            // Why:
            // A segment named there is placed at the right edge and must run too.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const name of line.end) { ... }
            // ```
            for name in &line.end {
                // `name.as_str()` lends this right-hand name as `&str` for the same comparison.
                if name.as_str() == segment_name {
                    return true;
                }
            }
        }
        // What:
        // `false` is the bool value meaning no configured line named this segment.
        // Why:
        // It is the function's last expression, so Rust returns it to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }

    /// What:
    /// Applies the account masking this configuration settled on.
    /// Why:
    /// A failed rewrite shows stars of the account's length,
    /// and only an explicit setting shows the account as it is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// switch (configuration.account_masking.kind) {
    ///   case 'rewrite': return rewrite.apply(account);
    ///   case 'fail-closed': return starsToLength(account);
    ///   case 'unmasked': return account;
    /// }
    /// ```
    pub fn mask_account(
        &self,
        account: &str,
    ) -> String {
        // What:
        // `match` picks one of the three masking states.
        // Why:
        // The state was settled while the configuration was read,
        // so this method has no failure path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (self.account_masking.kind) { /* ... */ }
        // ```
        match &self.account_masking {
            AccountMasking::Rewrite(rewrite) => {
                // What:
                // `is_match` tells whether the rewrite pattern matches anything in the account.
                // Why:
                // The shipped pattern matches three characters or more,
                // and a rewrite that matches nothing would leave the address shown as it is.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!rewrite.replace.test(account)) return starsLikeTheEarlierDefault(account);
                // ```
                if !rewrite.replace.is_match(account) {
                    return stars_like_the_earlier_default(account);
                }
                // What:
                // `rewrite.apply(account)` returns the owned text after every match was replaced.
                // Why:
                // The result is checked before it is shown, so a rewrite that hides nothing cannot expose the address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const masked = rewrite.apply(account);
                // ```
                let masked: String = rewrite.apply(account);
                // What:
                // `every_character_is_still_there(account, &masked)` asks whether the account can be read in the result.
                // Why:
                // The rewrite then changed nothing or only added text to the address, which must fail closed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (everyCharacterIsStillThere(account, masked)) return starsToLength(account);
                // ```
                if every_character_is_still_there(account, &masked) {
                    return stars_to_length(account);
                }
                return masked;
            }
            AccountMasking::FailClosed => return stars_to_length(account),
            // What:
            // `.to_string()` copies the borrowed account into an owned `String`.
            // Why:
            // The caller gets an owned text from the prompt's own buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return account;
            // ```
            AccountMasking::Unmasked => return account.to_string(),
        }
    }
}

/// What:
/// Says whether `rewritten` still holds every character of `original` in its order,
/// with or without others around and between them.
/// Both are borrowed;
/// `bool` is true for an unchanged text too.
/// Why:
/// `person @ example.com` hides nothing of an address,
/// although the address does not stand in it as one piece.
/// The texts are walked once,
/// side by side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyCharacterIsStillThere(original: string, rewritten: string): boolean {
///   const left = [...rewritten][Symbol.iterator]();
///   return [...original].every((wanted) => left.some((found) => found === wanted));
/// }
/// ```
pub(super) fn every_character_is_still_there(
    original: &str,
    rewritten: &str,
) -> bool {
    // What:
    // `rewritten.chars()` gives the characters one by one and remembers where it stands;
    // `mut` lets each search move it on.
    // Why:
    // A character found for one place must not be used again for the next.
    let mut left = rewritten.chars();
    // What:
    // `.all(...)` asks the question for each character of the original and stops at the first no;
    // `left.any(...)` moves on until it meets that character or the end.
    // Why:
    // One character that is missing from there on means something is hidden.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...original].every((wanted) => left.some((found) => found === wanted));
    // ```
    return original
        .chars()
        .all(|wanted| return left.any(|found| return found == wanted));
}
