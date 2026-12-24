//! What:
//! Compiles one segment's rewrite pattern and template and says whether it changes anything.
//! Why:
//! A wrong pattern,
//! unknown value or template that never changes its input is found before the configuration is used,
//! and the compiler lives beside the other preparation steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileRewriteForSegment(segmentName: string, rewrite: WrittenRewrite, source: string, notices: Notice[]): CompiledRewrite | undefined;
//! function rewriteLeavesTheTextReadable(rewrite: CompiledRewrite): boolean;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` borrows a file path;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Each notice names the file a wrong field came from,
/// as a borrowed path the caller keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the pattern matching.
/// What:
/// `Regex` is one compiled pattern of the usual Rust pattern library.
/// Why:
/// The rewrite's `replace` pattern is compiled here so a wrong one becomes a notice.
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
/// The rewrite to compile is the shape the files wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenRewrite } from './configuration_as_written.ts';
/// ```
use crate::reading_the_configuration::configuration_as_written::WrittenRewrite;

/// What:
/// Import the notice type and the segment label helper.
/// Why:
/// Every wrong field is reported with the file and the segment it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice, segmentRule } from './configuration_mistakes.ts';
/// ```
use crate::reading_the_configuration::configuration_mistakes::{
    Notice,
    segment_rule,
};

/// What:
/// Import the resolved template parts and their resolver.
/// Why:
/// A rewrite template is checked against its pattern here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResolvedTemplatePart, resolveTemplateParts } from './filling_matched_text_into_a_rewrite.ts';
/// ```
use crate::reading_the_configuration::filling_matched_text_into_a_rewrite::{
    ResolvedTemplatePart,
    resolve_template_parts,
};

/// What:
/// Import the ready rewrite type and the `gcloud` value names.
/// Why:
/// A compiled rewrite is what this file builds,
/// and the `gcloud` segment's two value names are the ones a rewrite may target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRewrite, GCLOUD_ACCOUNT_VALUE, GCLOUD_REGION_VALUE } from './configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::{
    CompiledRewrite,
    GCLOUD_ACCOUNT_VALUE,
    GCLOUD_REGION_VALUE,
    every_character_is_still_there,
};

/// What:
/// The names of the values the `gcloud` segment has.
/// Why:
/// A rewrite on a segment with more than one value has to name which one it applies to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_VALUES = [GCLOUD_ACCOUNT_VALUE, GCLOUD_REGION_VALUE];
/// ```
const GCLOUD_VALUES: &[&str] = &[GCLOUD_ACCOUNT_VALUE, GCLOUD_REGION_VALUE];

/// What:
/// Lists the value names a segment's rewrite may target.
/// `None` means the segment has one value and a rewrite names no value.
/// Why:
/// Only `gcloud` is known to have more than one value in this piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valuesForSegment(name: string): string[] | undefined
/// ```
pub(super) fn values_for_segment(segment_name: &str) -> Option<&'static [&'static str]> {
    // What:
    // `if` compares the segment name with the one segment that has two values.
    // Why:
    // A rewrite with `value` on any other segment names a value that does not exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (name === 'gcloud') return GCLOUD_VALUES;
    // return undefined;
    // ```
    if segment_name == "gcloud" {
        // What:
        // `Some` wraps the borrowed slice as the present case of `Option`.
        // Why:
        // The caller needs to tell a segment with values from one without.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return GCLOUD_VALUES;
        // ```
        return Some(GCLOUD_VALUES);
    }
    // What:
    // `None` is the absent case of `Option`.
    // Why:
    // This segment has one value and names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Compiles one segment's rewrite or records why it cannot run.
/// Why:
/// A wrong pattern,
/// an unknown value or a template naming a missing group becomes a notice and no rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileRewriteForSegment(
///   segmentName: string,
///   rewrite: WrittenRewrite,
///   source: string,
///   notices: Notice[],
/// ): CompiledRewrite | undefined
/// ```
pub(super) fn compile_rewrite_for_segment(
    segment_name: &str,
    rewrite: &WrittenRewrite,
    source: &Path,
    notices: &mut Vec<Notice>,
) -> Option<CompiledRewrite> {
    // What:
    // `match` on the segment's value list and the rewrite's `value` checks both cases together.
    // Why:
    // `gcloud` must name one of its two values,
    // and every other segment must name none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = valuesForSegment(segmentName);
    // if (values !== undefined) {
    //   if (rewrite.value === undefined || !values.includes(rewrite.value)) { /* notice */ return undefined; }
    // } else if (rewrite.value !== undefined) { /* notice */ return undefined; }
    // ```
    match values_for_segment(segment_name) {
        Some(values) => match &rewrite.value {
            Some(value) => {
                if !values.contains(&value.as_str()) {
                    notices.push(Notice {
                        path: source.to_path_buf(),
                        rule: Some(segment_rule(segment_name)),
                        message: format!(
                            "rewrite.value \"{value}\" is unknown: expected one of {values:?}"
                        ),
                    });
                    return None;
                }
            }
            None => {
                notices.push(Notice {
                    path: source.to_path_buf(),
                    rule: Some(segment_rule(segment_name)),
                    message: format!("rewrite needs \"value\", one of {values:?}"),
                });
                return None;
            }
        },
        None => {
            if let Some(value) = &rewrite.value {
                notices.push(Notice {
                    path: source.to_path_buf(),
                    rule: Some(segment_rule(segment_name)),
                    message: format!(
                        "rewrite.value \"{value}\" is unknown because segment \"{segment_name}\" has one value"
                    ),
                });
                return None;
            }
        }
    }
    // What:
    // `Regex::new` gives a success or a failure,
    // and `match` deals with both.
    // Why:
    // The library words the failure with a mark under the wrong character,
    // so its text is passed on as it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const replace = new RegExp(rewrite.replace, 'u'); } catch (error) { /* notice */ return undefined; }
    // ```
    let replace: Regex = match Regex::new(&rewrite.replace) {
        Ok(compiled) => compiled,
        Err(error) => {
            notices.push(Notice {
                path: source.to_path_buf(),
                rule: Some(segment_rule(segment_name)),
                message: format!(
                    "rewrite.replace \"{}\" does not compile: {error}",
                    rewrite.replace
                ),
            });
            return None;
        }
    };
    // What:
    // `resolve_template_parts` parses the `with` text and looks up every group name in the pattern.
    // Why:
    // A missing group is a mistake now rather than a failure for every prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let template;
    // try { template = resolveTemplateParts(rewrite.with, replace); } catch (error) { /* notice */ return undefined; }
    // ```
    let template: Vec<ResolvedTemplatePart> = match resolve_template_parts(&rewrite.with, &replace)
    {
        Ok(parts) => parts,
        Err(message) => {
            notices.push(Notice {
                path: source.to_path_buf(),
                rule: Some(segment_rule(segment_name)),
                message: format!("rewrite.with: {message}"),
            });
            return None;
        }
    };
    // What:
    // `.clone()` copies the borrowed `value` and pattern text into owned strings.
    // Why:
    // The compiled rewrite outlives the file text it was read from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { value: rewrite.value, replace, replaceText: rewrite.replace, template };
    // ```
    return Some(CompiledRewrite {
        value: rewrite.value.clone(),
        replace,
        replace_text: rewrite.replace.clone(),
        template,
    });
}

/// What:
/// Says whether a compiled rewrite matches representative texts and leaves every one readable in its result,
/// unchanged or with text added to it.
/// Why:
/// A rewrite that matches the account but only adds to it shows the whole address,
/// so preparation treats it like a rewrite that cannot run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteLeavesTheTextReadable(rewrite: CompiledRewrite): boolean
/// ```
pub(super) fn rewrite_leaves_the_text_readable(rewrite: &CompiledRewrite) -> bool {
    // What:
    // `[&str; 16]` is a fixed-length array of borrowed texts;
    // its siblings `Vec<&str>` and `&[&str; 16]` are growable and borrowed.
    // Why:
    // These samples cover empty text, short and long texts, digits, punctuation and Unicode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probes = ['', 'a', ...];
    // ```
    let probes: [&str; 16] = [
        "",
        "a",
        "z",
        "ab",
        "abc",
        "xyz",
        "ABC",
        "0",
        "123",
        "12345",
        "foo",
        "person@example.com",
        "user.name+tag@example.org",
        "éàü",
        "😀",
        "line\nline",
    ];
    // What:
    // `matched_one` remembers whether the pattern matched any probe.
    // Why:
    // A pattern that matched none of the samples gives no evidence that it hides nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let matchedOne = false;
    // ```
    let mut matched_one: bool = false;
    for probe in probes {
        if rewrite.replace.is_match(probe) {
            matched_one = true;
        }
        // What:
        // `rewrite.apply(probe)` returns the owned rewritten text for this probe.
        // Why:
        // A single sample that cannot be read in its result proves the rewrite can mask something.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rewritten = rewrite.apply(probe);
        // ```
        let rewritten: String = rewrite.apply(probe);
        if !every_character_is_still_there(probe, &rewritten) {
            return false;
        }
    }
    // What:
    // `simplified` collects letters and punctuation from the pattern without regex syntax.
    // Why:
    // A literal pattern such as `^person@example\.com$` needs a probe built from its own text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let simplified = '';
    // ```
    let mut simplified: String = String::new();
    for character in rewrite.replace_text.chars() {
        if matches!(
            character,
            '^' | '$' | '\\' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '?' | '*' | '+' | '.'
        ) {
            continue;
        }
        simplified.push(character);
    }
    // What:
    // `simplified.as_str()` lends the built probe to the pattern and rewrite.
    // Why:
    // The probe is owned here and the rewrite borrows it for one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const simplifiedText = simplified;
    // ```
    let simplified_text: &str = simplified.as_str();
    if rewrite.replace.is_match(simplified_text) {
        matched_one = true;
    }
    let simplified_rewritten: String = rewrite.apply(simplified_text);
    if !every_character_is_still_there(simplified_text, &simplified_rewritten) {
        return false;
    }
    // What:
    // `pattern_text` lends the written pattern as a probe of its own.
    // Why:
    // Some patterns match their own spelling when the regex syntax is literal text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const patternText = rewrite.replaceText;
    // ```
    let pattern_text: &str = rewrite.replace_text.as_str();
    if rewrite.replace.is_match(pattern_text) {
        matched_one = true;
    }
    let pattern_rewritten: String = rewrite.apply(pattern_text);
    if !every_character_is_still_there(pattern_text, &pattern_rewritten) {
        return false;
    }
    return matched_one;
}
