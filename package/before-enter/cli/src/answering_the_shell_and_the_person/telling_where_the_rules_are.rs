//! What:
//! Writes what `info` prints:
//! where the rule folder is,
//! how many rules there are,
//! and which of them are in each file.
//! Why:
//! A person who wants to change a rule first has to find its file,
//! and one whose rule does nothing wants to see whether it was read at all.
//! The name,
//! size and time of a file are left to `ls`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function infoText(switchedOff: boolean): string;
//! ```

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The functions here only look at paths and keep none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The path of the rule folder is used more than once,
/// so it is kept in a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// A function that gives the path of the rule folder.
/// Why:
/// It is the same function that `check` uses,
/// so the folder shown is the folder read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configDirectory } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::config_directory;

/// What:
/// A function that reads every rule file in a folder.
/// Why:
/// It decides which files count and in which order,
/// and that is what a person wants to see here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadDirectory } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::load_directory;

/// What:
/// Everything that was read from the rule files,
/// with the file of each rule and each named string.
/// Why:
/// The rules that are ready to run no longer know their files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ParsedFiles } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::ParsedFiles;

/// What:
/// All rules,
/// ready to run,
/// with every mistake in them.
/// Why:
/// Only here is it settled which rules are off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A function that words a mistake with its file,
/// line and column.
/// Why:
/// A mistake reads the same here as after Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatMistake } from '../preparing_rules/listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::format_mistake;

/// What:
/// A function that makes everything the files say ready to run.
/// Why:
/// A wrong pattern or a name that does not exist is found only there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compile } from '../preparing_rules/preparing_every_rule.ts';
/// ```
use crate::preparing_rules::preparing_every_rule::compile;

/// What:
/// Writes the whole answer to `info`.
/// Why:
/// The files are read the same way as after Enter,
/// so a rule that is missing here is also missing there.
/// It answers while the program is switched off as well,
/// because that is one of the reasons why no rule acts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function infoText(switchedOff: boolean): string
/// ```
pub fn info_text(switched_off: bool) -> Result<String, String> {
    // What:
    // The `?` takes the value out of a success and ends this function with the failure otherwise.
    // `&folder` only lends the path.
    // Why:
    // Both failures name what could not be found or read,
    // and `run_cli` prints them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = loadDirectory(folder); // a throw would pass through
    // ```
    let folder: PathBuf = config_directory()?;
    let parsed: ParsedFiles = load_directory(&folder)?;
    // What:
    // `clone` makes a full copy.
    // Why:
    // `compile` takes its input apart,
    // and the file of each rule is still needed afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = compile(structuredClone(parsed));
    // ```
    let program: CompiledProgram = compile(parsed.clone());
    let mut text: String = format!("rule folder: {}\n", folder.display());
    if switched_off {
        text.push_str("switched off by BEFORE_ENTER=off, so no rule acts\n");
    }
    if parsed.metas.is_empty() {
        text.push_str(no_files_text(&folder));
    } else {
        text.push_str(&totals_text(&parsed, &program));
    }
    for file_index in 0..parsed.metas.len() {
        text.push_str(&file_text(&parsed, &program, file_index));
    }
    // What:
    // `Ok(...)` is the success half of `Result`.
    // Why:
    // The caller gets either this text or the reason why there is none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Ok(text);
}

/// What:
/// Says that there are no rules yet and how to add some.
/// Why:
/// A missing folder is no mistake,
/// and someone who has just installed the program sees this first.
/// `&'static str` is a text that is part of the program,
/// while its sibling `String` is made when the program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noFilesText(folder: string): string
/// ```
fn no_files_text(folder: &Path) -> &'static str {
    if folder.is_dir() {
        return "no rule files: files in this folder whose names end in .jsonc are read\n";
    }
    return "no rule files: make this folder and put files whose names end in .jsonc into it\n";
}

/// What:
/// Writes how many rules and files there are,
/// and how many rules are off.
/// Why:
/// A rule that is off is easy to miss in a long list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function totalsText(parsed: ParsedFiles, program: CompiledProgram): string
/// ```
fn totals_text(
    parsed: &ParsedFiles,
    program: &CompiledProgram,
) -> String {
    let mut off: usize = 0;
    for rule in &program.rules {
        if !rule.enabled {
            off += 1;
        }
    }
    let about_off: String = if off == 0 {
        String::new()
    } else {
        format!(", {off} off because of a mistake")
    };
    return format!(
        "{} in {}{about_off}\n",
        counted(program.rules.len(), "rule"),
        counted(parsed.metas.len(), "file")
    );
}

/// What:
/// Writes a number with its word,
/// with an `s` unless the number is one.
/// `usize` is the whole number type for the length of a list;
/// its siblings such as `u32` and `u64` would have to be converted first.
/// Why:
/// Most files hold a single rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function counted(count: number, word: string): string
/// ```
fn counted(
    count: usize,
    word: &str,
) -> String {
    let ending: &str = if count == 1 { "" } else { "s" };
    return format!("{count} {word}{ending}");
}

/// What:
/// Writes a number with its word and then the names.
/// `&[String]` lends a list of texts;
/// its sibling `Vec<String>` owns one.
/// Why:
/// Rules and named strings are listed in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listed(names: readonly string[], word: string): string
/// ```
fn listed(
    names: &[String],
    word: &str,
) -> String {
    let count: String = counted(names.len(), word);
    if names.is_empty() {
        return format!("  {count}\n");
    }
    return format!("  {count}: {}\n", names.join(", "));
}

/// What:
/// Writes the path of one rule file,
/// its rules,
/// its named strings and its mistakes.
/// Why:
/// The files come in the order in which their rules apply.
/// The path stands on a line of its own,
/// so it can be copied or clicked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileText(parsed: ParsedFiles, program: CompiledProgram, fileIndex: number): string
/// ```
fn file_text(
    parsed: &ParsedFiles,
    program: &CompiledProgram,
    file_index: usize,
) -> String {
    let mut rules: Vec<String> = Vec::new();
    // What:
    // `iter` goes through a list without taking it apart,
    // and `zip` goes through a second one in step with it.
    // Why:
    // A rule has the same position in both lists:
    // one knows its file,
    // and the other whether it is off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, written] of parsed.rules.entries()) {
    //   const ready = program.rules[index];
    // ```
    for (written, ready) in parsed.rules.iter().zip(&program.rules) {
        if written.place.file != file_index {
            continue;
        }
        // What:
        // `match` looks into the `Option`:
        // `Some((name, _))` is a name with its place,
        // of which the place is not needed,
        // and `None` is a rule without a name.
        // Why:
        // A rule without a name is off,
        // and leaving it out would make the count wrong.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = written.name?.[0] ?? 'one without a name';
        // ```
        let name: &str = match &written.name {
            Some((name, _)) => name,
            None => "one without a name",
        };
        let off: &str = if ready.enabled {
            ""
        } else {
            " (off because of a mistake)"
        };
        rules.push(format!("{name}{off}"));
    }
    let mut strings: Vec<String> = Vec::new();
    for definition in &parsed.strings {
        if definition.place.file == file_index {
            // The list of everything that was read keeps its name,
            // so this one gets a copy.
            strings.push(definition.name.clone());
        }
    }
    let path: String = parsed.metas[file_index].path.display().to_string();
    let mut text: String = format!("\n{path}\n{}", listed(&rules, "rule"));
    if !strings.is_empty() {
        text.push_str(&listed(&strings, "named string"));
    }
    for mistake in &program.mistakes {
        if mistake.place.file == file_index {
            text.push_str(&format!(
                "  mistake: {}\n",
                format_mistake(program, mistake)
            ));
        }
    }
    return text;
}
