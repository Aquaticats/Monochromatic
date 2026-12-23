//! What:
//! Turns the merged configuration files into settings that are ready to use.
//! Why:
//! Every wrong pattern,
//! unknown value and empty switch is found here,
//! so applying the configuration cannot fail halfway.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function prepareConfiguration(merged: MergedConfiguration, parseFailures: string[], notices: Notice[]): LoadedConfiguration;
//! ```

/// Import the sorted table.
/// What:
/// `BTreeMap` is the standard table of Rust that keeps its keys in sorted order.
/// Its sibling `HashMap` finds a key faster but forgets the order.
/// Why:
/// The prepared segments are stored by name for the rest of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const segments = new Map<string, SegmentSettings>();
/// ```
use std::collections::BTreeMap;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Each notice names the file a wrong field came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the pattern matching.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// `Regex` is one compiled pattern.
/// Why:
/// Rewrites and output patterns are compiled here so a wrong one becomes a notice.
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
/// This file validates what the files wrote before making the ready settings.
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
/// Import the merged configuration and its segment shape.
/// Why:
/// This is what the default and all files together produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MergedConfiguration, MergedSegment, Sourced } from './merging_configuration_files.ts';
/// ```
use crate::reading_the_configuration::merging_configuration_files::{
    MergedConfiguration,
    MergedSegment,
    Sourced,
};

/// What:
/// Import the ready configuration types.
/// Why:
/// These are what preparation builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   AccountMasking,
///   CompiledRewrite,
///   Configuration,
///   LoadedConfiguration,
///   OutputPattern,
///   SegmentSettings,
///   SegmentSwitches,
///   SwitchEntry,
///   GCLOUD_ACCOUNT_VALUE,
///   GCLOUD_REGION_VALUE,
/// } from './configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::{
    AccountMasking,
    CompiledRewrite,
    Configuration,
    GCLOUD_ACCOUNT_VALUE,
    GCLOUD_REGION_VALUE,
    LoadedConfiguration,
    OutputPattern,
    SegmentSettings,
    SegmentSwitches,
    SwitchEntry,
};

/// What:
/// Import the name of the shipped default.
/// Why:
/// A notice about the default has no real file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHIPPED_DEFAULT_NAME } from './shipped_default.ts';
/// ```
use crate::reading_the_configuration::shipped_default::SHIPPED_DEFAULT_NAME;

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
fn values_for_segment(segment_name: &str) -> Option<&'static [&'static str]> {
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
fn compile_rewrite_for_segment(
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
/// Says whether a compiled rewrite matches representative texts and leaves every one unchanged.
/// Why:
/// A rewrite that matches the account but changes nothing shows the whole address,
/// so preparation treats it like a rewrite that cannot run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteChangesNothing(rewrite: CompiledRewrite): boolean
/// ```
fn rewrite_changes_nothing(rewrite: &CompiledRewrite) -> bool {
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
    // A pattern that matched none of the samples gives no evidence that it changes nothing.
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
        // A single changed sample proves the rewrite can mask something.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rewritten = rewrite.apply(probe);
        // ```
        let rewritten: String = rewrite.apply(probe);
        if rewritten.as_str() != probe {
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
    if simplified_rewritten.as_str() != simplified_text {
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
    if pattern_rewritten.as_str() != pattern_text {
        return false;
    }
    return matched_one;
}

/// What:
/// Turns one written switch list into entries with the `!` taken off.
/// Why:
/// The worker needs the name and whether its presence turns the segment off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileSwitchList(
///   segmentName: string,
///   fieldName: string,
///   written: Sourced<string[]> | undefined,
///   notices: Notice[],
/// ): SwitchEntry[]
/// ```
fn compile_switch_list(
    segment_name: &str,
    field_name: &str,
    written: Option<Sourced<Vec<String>>>,
    notices: &mut Vec<Notice>,
) -> Vec<SwitchEntry> {
    // What:
    // `let ... else` returns an empty list when the file named no such list.
    // Why:
    // A segment without this kind of switch has no entries of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (written === undefined) return [];
    // ```
    let Some(sourced) = written else {
        // What:
        // `Vec::new()` makes an empty growable list.
        // Why:
        // The caller expects a list even when the field was left out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Vec::new();
    };
    let source: PathBuf = sourced.source;
    let mut entries: Vec<SwitchEntry> = Vec::new();
    for raw in sourced.value {
        // What:
        // `strip_prefix('!')` tells whether the entry turns off and gives the name after `!`.
        // Why:
        // Starship's detection lists write an excluded name with a leading `!`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turnsOff = raw.startsWith('!');
        // const name = turnsOff ? raw.slice(1) : raw;
        // ```
        let (turns_off, name): (bool, &str) = match raw.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, raw.as_str()),
        };
        if name.is_empty() {
            notices.push(Notice {
                path: source.clone(),
                rule: Some(segment_rule(segment_name)),
                message: format!("{field_name}: switch entry \"{raw}\" names nothing"),
            });
            continue;
        }
        // What:
        // `.to_string()` copies the borrowed name into an owned `String`.
        // Why:
        // The entry outlives the file text it was read from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push({ name, turnsOff });
        // ```
        entries.push(SwitchEntry {
            name: name.to_string(),
            turns_off,
        });
    }
    return entries;
}

/// What:
/// Compiles one segment's output pattern or records why it cannot.
/// Why:
/// A wrong pattern is reported with the file and the segment,
/// and the segment keeps no pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileOutputPattern(
///   segmentName: string,
///   written: Sourced<string> | undefined,
///   notices: Notice[],
/// ): OutputPattern | undefined
/// ```
fn compile_output_pattern(
    segment_name: &str,
    written: Option<Sourced<String>>,
    notices: &mut Vec<Notice>,
) -> Option<OutputPattern> {
    // What:
    // The `?` takes the written pattern out or returns `None` when the file named none.
    // Why:
    // Many segments take their value without running a command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (written === undefined) return undefined;
    // ```
    let sourced: Sourced<String> = written?;
    // What:
    // `Regex::new` compiles the pattern or explains why it cannot.
    // Why:
    // A wrong pattern is a mistake in the file and must not reach the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return { text: written.value, pattern: new RegExp(written.value, 'u') }; }
    // catch (error) { /* notice */ return undefined; }
    // ```
    match Regex::new(&sourced.value) {
        Ok(pattern) => {
            // What:
            // `Some(...)` wraps the compiled pattern as the present case of `Option`.
            // Why:
            // The caller keeps the pattern and its source text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { text: written.value, pattern };
            // ```
            return Some(OutputPattern {
                text: sourced.value,
                pattern,
            });
        }
        Err(error) => {
            notices.push(Notice {
                path: sourced.source,
                rule: Some(segment_rule(segment_name)),
                message: format!(
                    "output-pattern \"{}\" does not compile: {error}",
                    sourced.value
                ),
            });
            return None;
        }
    }
}

/// What:
/// Checks that a declared segment's command names a program and keeps it.
/// Why:
/// An empty command cannot run,
/// and a mistake names the file and the segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileRun(
///   segmentName: string,
///   written: Sourced<string[]> | undefined,
///   notices: Notice[],
/// ): string[] | undefined
/// ```
fn compile_run(
    segment_name: &str,
    written: Option<Sourced<Vec<String>>>,
    notices: &mut Vec<Notice>,
) -> Option<Vec<String>> {
    // What:
    // The `?` takes the written command out or returns `None` when the file named none.
    // Why:
    // A segment that runs no command has no `run` list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (written === undefined) return undefined;
    // ```
    let sourced: Sourced<Vec<String>> = written?;
    // What:
    // `.first()` borrows the program name or gives `None` for an empty list.
    // Why:
    // Both an empty list and an empty first word cannot start a command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = written.value[0];
    // const valid = first !== undefined && first !== '';
    // ```
    let first: Option<&String> = sourced.value.first();
    let valid: bool = matches!(first, Some(program) if !program.is_empty());
    if !valid {
        notices.push(Notice {
            path: sourced.source,
            rule: Some(segment_rule(segment_name)),
            message: String::from("run needs a program name"),
        });
        return None;
    }
    // What:
    // `Some(...)` wraps the checked command as the present case of `Option`.
    // Why:
    // The caller keeps the program and its arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written.value;
    // ```
    return Some(sourced.value);
}

/// What:
/// Compiles every merged segment and settles how the account is masked.
/// Why:
/// The result is the one configuration the prompt uses,
/// with every notice collected beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareConfiguration(
///   merged: MergedConfiguration,
///   parseFailures: string[],
///   notices: Notice[],
/// ): LoadedConfiguration
/// ```
pub fn prepare_configuration(
    merged: MergedConfiguration,
    parse_failures: &[PathBuf],
    mut notices: Vec<Notice>,
) -> LoadedConfiguration {
    // What:
    // Destructuring takes the lines and segments out of the merged configuration.
    // Why:
    // The loop consumes the segments while building the ready ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { lines, segments } = merged;
    // ```
    let MergedConfiguration {
        lines,
        segments,
    } = merged;
    // What:
    // `BTreeMap::new()` makes an empty sorted table of ready segments.
    // Its sibling `HashMap::new()` would not keep sorted order.
    // Why:
    // Every merged segment becomes one entry here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preparedSegments = new Map<string, SegmentSettings>();
    // ```
    let mut prepared_segments: BTreeMap<String, SegmentSettings> = BTreeMap::new();
    let mut gcloud_account_rewrite: Option<CompiledRewrite> = None;
    let mut gcloud_account_rewrite_changes_nothing: bool = false;
    let mut gcloud_unmasked: bool = false;
    let mut gcloud_rewrite_source: PathBuf = PathBuf::from(SHIPPED_DEFAULT_NAME);
    for (segment_name, segment_written) in segments {
        // What:
        // Destructuring takes every field of the merged segment into its own name.
        // Why:
        // Each field is checked and compiled by its own step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { cut, rewrite, when_folder_has, ... } = segment_written;
        // ```
        let MergedSegment {
            cut,
            rewrite,
            when_folder_has,
            when_folder_has_extension,
            when_folder_has_folder,
            when_env,
            run,
            output_pattern,
            unmask_account,
        } = segment_written;
        // What:
        // `if let Some(sourced) = &cut` runs when any file still named the removed `cut` setting.
        // Why:
        // The owner ruled out cutting because segments wrap instead, and the notice names the file while the rest is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cut !== undefined) notices.push({ path: cut.source, rule: `segment "${segmentName}"`, message: 'cut was removed ...' });
        // ```
        if let Some(sourced) = &cut {
            // `notices.push(Notice { ... })` records the notice with the file and segment rule.
            notices.push(Notice {
                path: sourced.source.clone(),
                rule: Some(segment_rule(&segment_name)),
                message: String::from(
                    "\"cut\" was removed: segments wrap across rows instead of being cut",
                ),
            });
        }
        // What:
        // `match` on `&rewrite` compiles it when present and keeps `None` when absent.
        // Why:
        // A segment without a rewrite needs none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const compiledRewrite = rewrite === undefined
        //   ? undefined
        //   : compileRewriteForSegment(segmentName, rewrite.value, rewrite.source, notices);
        // ```
        let compiled_rewrite: Option<CompiledRewrite> = match &rewrite {
            Some(sourced) => compile_rewrite_for_segment(
                &segment_name,
                &sourced.value,
                &sourced.source,
                &mut notices,
            ),
            None => None,
        };
        if segment_name == "gcloud" {
            if let Some(sourced) = &rewrite {
                gcloud_rewrite_source = sourced.source.clone();
            }
            // What:
            // `as_deref` lends the optional value text as `&str` for the comparison.
            // Why:
            // Only a rewrite that targets `account` can mask the account.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (compiledRewrite?.value === GCLOUD_ACCOUNT_VALUE) gcloudAccountRewrite = compiledRewrite;
            // ```
            if let Some(compiled) = &compiled_rewrite
                && compiled.value.as_deref() == Some(GCLOUD_ACCOUNT_VALUE)
            {
                // What:
                // `rewrite_changes_nothing(compiled)` tests whether the rewrite leaves every sample unchanged.
                // Why:
                // Such a rewrite cannot mask, so the account falls back to stars with a notice.
                if rewrite_changes_nothing(compiled) {
                    gcloud_account_rewrite_changes_nothing = true;
                } else {
                    gcloud_account_rewrite = Some(compiled.clone());
                }
            }
        }
        // What:
        // `if let Some(sourced)` checks the explicit unmask setting when present.
        // Why:
        // Only `gcloud` uses it,
        // and on any other segment it is a mistake.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unmask_account !== undefined) {
        //   if (segmentName === 'gcloud') gcloudUnmasked = unmask_account.value;
        //   else notices.push(/* ... */);
        // }
        // ```
        if let Some(sourced) = &unmask_account {
            if segment_name == "gcloud" {
                gcloud_unmasked = sourced.value;
            } else {
                notices.push(Notice {
                    path: sourced.source.clone(),
                    rule: Some(segment_rule(&segment_name)),
                    message: String::from("\"unmask-account\" only applies to segment \"gcloud\""),
                });
            }
        }
        // What:
        // `SegmentSwitches { ... }` puts the four compiled lists into one record.
        // Why:
        // The worker tests all four kinds of name together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const switches = {
        //   files: compileSwitchList(segmentName, 'when-folder-has', when_folder_has, notices),
        //   extensions: compileSwitchList(segmentName, 'when-folder-has-extension', when_folder_has_extension, notices),
        //   folders: compileSwitchList(segmentName, 'when-folder-has-folder', when_folder_has_folder, notices),
        //   environment: compileSwitchList(segmentName, 'when-env', when_env, notices),
        // };
        // ```
        let switches: SegmentSwitches = SegmentSwitches {
            files: compile_switch_list(
                &segment_name,
                "when-folder-has",
                when_folder_has,
                &mut notices,
            ),
            extensions: compile_switch_list(
                &segment_name,
                "when-folder-has-extension",
                when_folder_has_extension,
                &mut notices,
            ),
            folders: compile_switch_list(
                &segment_name,
                "when-folder-has-folder",
                when_folder_has_folder,
                &mut notices,
            ),
            environment: compile_switch_list(&segment_name, "when-env", when_env, &mut notices),
        };
        let compiled_run: Option<Vec<String>> = compile_run(&segment_name, run, &mut notices);
        let compiled_output_pattern: Option<OutputPattern> =
            compile_output_pattern(&segment_name, output_pattern, &mut notices);
        // What:
        // `.clone()` copies the segment name into the table's key.
        // Why:
        // The name is still needed for the key while the settings move into the value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // preparedSegments.set(segmentName, {
        //   rewrite: compiledRewrite,
        //   switches,
        //   run: compiledRun,
        //   output_pattern: compiledOutputPattern,
        // });
        // ```
        prepared_segments.insert(
            segment_name.clone(),
            SegmentSettings {
                rewrite: compiled_rewrite,
                switches,
                run: compiled_run,
                output_pattern: compiled_output_pattern,
            },
        );
    }
    // What:
    // `if` picks the account masking state from parse failures, the explicit setting, or the rewrite.
    // Why:
    // A broken file fails closed,
    // an explicit setting may unmask,
    // and otherwise only a compiled account rewrite masks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parseFailures.length > 0) { /* notices */ return failClosed; }
    // if (gcloudUnmasked) return unmasked;
    // if (gcloudAccountRewrite !== undefined) return rewrite;
    // /* notice */ return failClosed;
    // ```
    let account_masking: AccountMasking = if !parse_failures.is_empty() {
        for failed_path in parse_failures {
            notices.push(Notice {
                path: failed_path.clone(),
                rule: Some(segment_rule("gcloud")),
                message: String::from(
                    "account masking cannot run because the configuration file did not parse",
                ),
            });
        }
        // What:
        // `AccountMasking::FailClosed` is the variant that shows only stars.
        // Why:
        // A file that did not parse leaves the account masking untrusted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'fail-closed' };
        // ```
        AccountMasking::FailClosed
    } else if gcloud_unmasked {
        // What:
        // `AccountMasking::Unmasked` is the variant that shows the account as it is.
        // Why:
        // The person wrote `unmask-account: true`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unmasked' };
        // ```
        AccountMasking::Unmasked
    } else if gcloud_account_rewrite_changes_nothing {
        notices.push(Notice {
            path: gcloud_rewrite_source,
            rule: Some(segment_rule("gcloud")),
            message: String::from(
                "account masking cannot run: rewrite matches but changes nothing",
            ),
        });
        // What:
        // `AccountMasking::FailClosed` is the variant that shows only stars.
        // Why:
        // A rewrite that leaves the account unchanged would show the whole address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'fail-closed' };
        // ```
        AccountMasking::FailClosed
    } else {
        // What:
        // `match` on `gcloud_account_rewrite` picks the compiled rewrite when there is one.
        // Why:
        // Without a rewrite that targets the account,
        // the account falls back to stars.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (gcloudAccountRewrite !== undefined) return { kind: 'rewrite', rewrite: gcloudAccountRewrite };
        // ```
        match gcloud_account_rewrite {
            Some(rewrite) => AccountMasking::Rewrite(rewrite),
            None => {
                notices.push(Notice {
                    path: gcloud_rewrite_source,
                    rule: Some(segment_rule("gcloud")),
                    message: String::from(
                        "account masking cannot run: no rewrite targets \"account\"",
                    ),
                });
                AccountMasking::FailClosed
            }
        }
    };
    // What:
    // `LoadedConfiguration { ... }` packs the ready settings with all notices.
    // Why:
    // The caller gets the configuration and what to tell the person in one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   configuration: { lines, segments: preparedSegments, account_masking },
    //   notices,
    // };
    // ```
    return LoadedConfiguration {
        configuration: Configuration {
            lines,
            segments: prepared_segments,
            account_masking,
        },
        notices,
    };
}
