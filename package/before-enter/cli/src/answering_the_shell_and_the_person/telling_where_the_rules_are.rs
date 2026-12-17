//! What:
//! Writes what `info` prints:
//! facts about the program,
//! where the rule folder is,
//! and what is in each rule file.
//! Why:
//! A person who wants to change a rule first has to find its file,
//! and one whose rule does nothing wants to see whether the file was read at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function infoText(switchedOff: boolean): string;
//! ```

/// Import the facts about how the program was started.
/// What:
/// `env` is the part of the standard library that knows the variables,
/// the arguments and the file of the running program.
/// Why:
/// With more than one copy installed,
/// the path says which of them a shell really starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const program: string = process.execPath;
/// ```
use std::env;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions hand back a failure as a value instead of throwing it.
/// Why:
/// The size of a file and the time of its last change come from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs;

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

/// Import the time of day at a place.
/// What:
/// `jiff` is a library for dates and times,
/// modeled on the `Temporal` standard of JavaScript.
/// Its aim is that the easy way to write something is also the right one,
/// above all with time zones.
/// `ZonedDateTime` is a moment together with the time zone of the person.
/// Why:
/// The standard library gives the time of a change only as a distance from 1970,
/// and knows neither calendar nor time zones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const changed: Temporal.ZonedDateTime = instant.toZonedDateTimeISO(Temporal.Now.timeZoneId());
/// ```
use jiff::ZonedDateTime;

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
/// with the line of each rule and each named string.
/// Why:
/// The rules that are ready to run no longer know their lines.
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
    // and the lines of the rules are still needed afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = compile(structuredClone(parsed));
    // ```
    let program: CompiledProgram = compile(parsed.clone());
    let mut text: String = program_text(switched_off);
    text.push_str(&format!("rule folder: {}\n", folder.display()));
    if parsed.metas.is_empty() {
        text.push_str(no_files_text(&folder));
    } else {
        text.push_str("rule files, in the order they apply:\n");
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
/// Writes the facts about the program itself.
/// Why:
/// They come from `Cargo.toml` while the program is built,
/// so they cannot drift apart from the release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programText(switchedOff: boolean): string
/// ```
fn program_text(switched_off: bool) -> String {
    // What:
    // `current_exe` gives the path of the running program or a failure.
    // `match` has one arm for each of the two.
    // Why:
    // Everything else is still worth printing when the system does not tell the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = process.execPath;
    // ```
    let program: String = match env::current_exe() {
        Ok(path) => path.display().to_string(),
        Err(error) => format!("unknown, {error}"),
    };
    let off: &str = if switched_off {
        "yes, by BEFORE_ENTER=off"
    } else {
        "no"
    };
    // What:
    // `env!` puts a text in while the program is built,
    // and `concat!` joins such texts.
    // `cargo` offers the entries of `Cargo.toml` under these names.
    // Why:
    // Nothing has to be read or joined when the program runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import { version, homepage, license } from './package.json' with { type: 'json' };
    // ```
    let facts: &str = concat!(
        "before-enter ",
        env!("CARGO_PKG_VERSION"),
        "\nhome page: ",
        env!("CARGO_PKG_HOMEPAGE"),
        "\nlicense: ",
        env!("CARGO_PKG_LICENSE"),
    );
    return format!("{facts}\nprogram: {program}\nswitched off: {off}\n");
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
/// Writes the facts about one rule file and lists what is in it.
/// Why:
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
    // `usize` is the whole number type for positions in a list;
    // its siblings such as `u32` and `u64` would have to be converted first.
    file_index: usize,
) -> String {
    let path: &Path = &parsed.metas[file_index].path;
    let mut text: String = format!("\n{}\n{}", path.display(), size_and_time_text(path));
    for definition in &parsed.strings {
        if definition.place.file == file_index {
            text.push_str(&format!(
                "  string {} on line {}\n",
                definition.name, definition.name_place.line
            ));
        }
    }
    // What:
    // `iter` goes through a list without taking it apart,
    // and `zip` goes through a second one in step with it.
    // Why:
    // A rule has the same position in both lists:
    // one knows its line,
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
        // and a person can still find it by its line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = written.name?.[0] ?? 'without a name';
        // ```
        let name: &str = match &written.name {
            Some((name, _)) => name,
            None => "without a name",
        };
        let off: &str = if ready.enabled {
            ""
        } else {
            ", off because of a mistake"
        };
        text.push_str(&format!(
            "  rule {name} on line {}{off}\n",
            written.place.line
        ));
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

/// What:
/// Writes when a file was last changed and how big it is.
/// Why:
/// The time shows whether an edit has really been saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sizeAndTimeText(path: string): string
/// ```
fn size_and_time_text(path: &Path) -> String {
    let metadata: fs::Metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(error) => return format!("  changed and size: unknown, {error}\n"),
    };
    // What:
    // `modified` gives the time of the last change,
    // and `try_from` turns it into a time at the place of the person.
    // Both can fail,
    // for different reasons,
    // so `map_err` turns each failure into text,
    // and `and_then` does the second step only after a success.
    // `strftime` writes the time,
    // and `%:z` in it is the distance from UTC.
    // Why:
    // The size is still worth printing when the time is not known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed = statSync(path, { bigint: true }).mtime.toTemporalInstant().toZonedDateTimeISO(zone);
    // ```
    let changed: Result<ZonedDateTime, String> = metadata
        .modified()
        .map_err(|error| return error.to_string())
        .and_then(|time| {
            return ZonedDateTime::try_from(time).map_err(|error| return error.to_string());
        });
    let changed_text: String = match changed {
        Ok(time) => time.strftime("%Y-%m-%d %H:%M:%S %:z").to_string(),
        Err(error) => format!("unknown, {error}"),
    };
    return format!(
        "  changed: {changed_text}\n  size: {} bytes\n",
        metadata.len()
    );
}
