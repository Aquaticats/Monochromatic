//! What:
//! Merges the shipped default with every configuration file a person wrote.
//! Why:
//! A person's file changes only what it names,
//! and every field keeps the path of the file that set it so a notice names the right file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Sourced<T> = { value: T; source: string };
//! type MergedSegment = { cut?: Sourced<unknown>; rewrite?: Sourced<WrittenRewrite>; ... };
//! function mergeWrittenConfiguration(merged: MergedConfiguration, written: WrittenConfiguration, source: string): void;
//! ```

/// Import the sorted table.
/// What:
/// `BTreeMap` is the standard table of Rust that keeps its keys in sorted order.
/// Its sibling `HashMap` finds a key faster but forgets the order.
/// Why:
/// Sorted segment names make the notices come out in the same order on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const segments = new Map<string, MergedSegment>();
/// ```
use std::collections::BTreeMap;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Every field remembers the file that set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Import the types read from a configuration file.
/// Why:
/// This file takes what the files said and combines it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineLayout, WrittenConfiguration, WrittenRewrite, WrittenSegment } from './configuration_as_written.ts';
/// ```
use crate::reading_the_configuration::configuration_as_written::{
    LineLayout,
    WrittenConfiguration,
    WrittenRewrite,
    WrittenSegment,
};

/// What:
/// A value together with the file that set it.
/// `T` is one type parameter,
/// the kind of value being carried.
/// Why:
/// A wrong pattern must name the file that wrote it,
/// even after a later file changes another field of the same segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sourced<T> = { value: T; source: string };
/// ```
#[derive(Clone, Debug)]
pub struct Sourced<T> {
    /// What the file said.
    pub value: T,
    /// The file that said it.
    pub source: PathBuf,
}

/// What:
/// Every field of one segment after the default and all files are combined.
/// Why:
/// Preparation reads this one shape and compiles each field with its source beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergedSegment = {
///   cut?: Sourced<unknown>;
///   rewrite?: Sourced<WrittenRewrite>;
///   when_folder_has?: Sourced<string[]>;
///   when_folder_has_extension?: Sourced<string[]>;
///   when_folder_has_folder?: Sourced<string[]>;
///   when_env?: Sourced<string[]>;
///   run?: Sourced<string[]>;
///   output_pattern?: Sourced<string>;
///   unmask_account?: Sourced<boolean>;
/// };
/// ```
#[derive(Clone, Debug, Default)]
pub struct MergedSegment {
    /// A removed setting a file still named,
    /// kept so preparation can report it.
    pub cut: Option<Sourced<serde_json::Value>>,
    /// The rewrite a person asked for.
    pub rewrite: Option<Sourced<WrittenRewrite>>,
    /// File names that switch the segment on or off.
    pub when_folder_has: Option<Sourced<Vec<String>>>,
    /// File extensions that switch the segment on or off.
    pub when_folder_has_extension: Option<Sourced<Vec<String>>>,
    /// Folder names that switch the segment on or off.
    pub when_folder_has_folder: Option<Sourced<Vec<String>>>,
    /// Environment variable names that switch the segment on or off.
    pub when_env: Option<Sourced<Vec<String>>>,
    /// The program and arguments a declared segment runs.
    pub run: Option<Sourced<Vec<String>>>,
    /// The pattern kept from the command's output.
    pub output_pattern: Option<Sourced<String>>,
    /// The explicit setting that allows an unmasked account.
    pub unmask_account: Option<Sourced<bool>>,
}

/// What:
/// The whole configuration after the default and all files are combined.
/// Why:
/// Preparation compiles this once into the settings the rest of the program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergedConfiguration = { lines: LineLayout[]; segments: BTreeMap<string, MergedSegment> };
/// ```
#[derive(Clone, Debug, Default)]
pub struct MergedConfiguration {
    /// The lines of the prompt.
    pub lines: Vec<LineLayout>,
    /// Settings by segment name.
    pub segments: BTreeMap<String, MergedSegment>,
}

/// What:
/// Replaces a field with the file's value when the file named that field.
/// Why:
/// A file changes only what it names,
/// and the field keeps the path of the file that set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceField<T>(target: { value: T; source: string } | undefined, incoming: T | undefined, source: string): void
/// ```
fn replace_field<T>(
    target: &mut Option<Sourced<T>>,
    incoming: Option<T>,
    source: &Path,
) {
    // What:
    // `if let Some(value)` runs only when the file named this field.
    // Why:
    // An omitted field keeps whatever the default or an earlier file set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (incoming !== undefined) target = { value: incoming, source };
    // ```
    if let Some(value) = incoming {
        // What:
        // `Some(...)` wraps the value and its source as the present case of `Option`.
        // Why:
        // The field is now set by this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // target = { value, source };
        // ```
        *target = Some(Sourced {
            value,
            source: source.to_path_buf(),
        });
    }
}

/// What:
/// Writes one file's segment settings into the merged segment.
/// Why:
/// Each field a file names replaces that field and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeSegment(target: MergedSegment, written: WrittenSegment, source: string): void
/// ```
fn merge_segment(
    target: &mut MergedSegment,
    written: WrittenSegment,
    source: &Path,
) {
    // What:
    // `replace_field(&mut target.cut, written.cut, source)` keeps the legacy `cut` setting with its file.
    // Why:
    // Preparation reports it as a notice while the rest of the file still applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // replaceField(target.cut, written.cut, source);
    // ```
    replace_field(&mut target.cut, written.cut, source);
    replace_field(&mut target.rewrite, written.rewrite, source);
    replace_field(&mut target.when_folder_has, written.when_folder_has, source);
    replace_field(
        &mut target.when_folder_has_extension,
        written.when_folder_has_extension,
        source,
    );
    replace_field(
        &mut target.when_folder_has_folder,
        written.when_folder_has_folder,
        source,
    );
    replace_field(&mut target.when_env, written.when_env, source);
    replace_field(&mut target.run, written.run, source);
    replace_field(&mut target.output_pattern, written.output_pattern, source);
    replace_field(&mut target.unmask_account, written.unmask_account, source);
}

/// What:
/// Writes every line and segment of one file into the merged configuration.
/// Why:
/// Files apply in the order they are read,
/// so a later file wins where both name the same field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeWrittenConfiguration(merged: MergedConfiguration, written: WrittenConfiguration, source: string): void
/// ```
pub fn merge_written_configuration(
    merged: &mut MergedConfiguration,
    written: WrittenConfiguration,
    source: &Path,
) {
    // A file that names lines replaces the whole list,
    // because the lines are ordered as a group.
    if let Some(lines) = written.lines {
        merged.lines = lines;
    }
    if let Some(segments) = written.segments {
        for (name, written_segment) in segments.pairs {
            // What:
            // `entry` finds the segment by name or makes a place for a new one,
            // and `or_default` fills that place with default settings.
            // Why:
            // The default has many segments already,
            // and a person may also declare a segment the default never named.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const target = merged.segments.get(name) ?? defaultSegment();
            // merged.segments.set(name, target);
            // ```
            let target: &mut MergedSegment = merged.segments.entry(name).or_default();
            merge_segment(target, written_segment, source);
        }
    }
}
