//! What:
//!     Compares what today's TypeScript parser and the Rust clap declarations know
//!     about every command:
//!     names,
//!     options,
//!     value names,
//!     allowed values,
//!     defaults and sentences.
//! Why:
//!     The Rust program answers help from clap's declarations,
//!     so a command,
//!     option or sentence either program gains or loses must turn this test red.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commands-match.test.ts: compare optique doc pages with clap's command descriptions.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only where Node and `/bin/sh` run as today.
// Why:      today's program and the test's trap script use Unix process calls.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') process.exit(0);
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import clap's argument type and its plain-text help container.
/// What:
///     `Arg` is one clap option or positional and `StyledStr` is clap's help text type.
///     Their sibling `ArgMatches` holds parsed values,
/// which this test never reads.
/// Why:
///     The test reads `get_help`,
/// `get_about` and similar methods' texts from both types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Arg, StyledStr } from 'clap';
/// ```
use clap::{
    Arg,
    builder::StyledStr,
};

/// Import the sorted set of records.
/// What:
///     `BTreeSet` keeps strings sorted and removes duplicates;
/// its sibling `HashSet` has no order.
///     `String` owns one record's text and its sibling `&str` would borrow until the comparison ends.
/// Why:
///     Comparing two sets reports what either side has and the other lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The test names the Node script beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder that starts Node.
/// What:
///     `Command` describes one program and its arguments.
///     The alias `ProcessCommand` keeps its name apart from clap's `Command`.
/// Why:
///     Node reads today's parser and prints its records on standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command as ProcessCommand;

/// Read one optional text field as itself,
/// or a dash when absent.
/// What:
///     `fn text_or_dash(value: Option<&StyledStr>) -> String` copies the borrowed text
///     into an owned `String`,
/// or answers `-`.
///     `Option` is either some value or nothing;
/// its sibling is a bare value with no absence case.
/// Why:
///     The printed record format writes `-` for an absent sentence and the text otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOrDash = (value: StyledStr | undefined) => value?.toString() ?? '-';
/// ```
fn text_or_dash(value: Option<&StyledStr>) -> String {
    // What: `match` picks the present or absent case of `Option`.
    // Why:  both cases answer one owned string for the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value === undefined ? '-' : value.toString();
    // ```
    return match value {
        Some(text) => text.to_string(),
        None => String::from("-"),
    };
}

/// Read one argument's possible value names in order,
/// joined by bars.
/// What:
///     `fn possible_names(arg: &Arg) -> String` answers `-` when the argument has no fixed values.
///     `&Arg` borrows the argument read-only from clap's description.
/// Why:
///     `--network`,
/// `--screen`,
/// `--needs-vm`,
/// `--by` and `--system` list their allowed words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const possibleNames = (arg: Arg) => arg.possibleValues.length === 0 ? '-' : arg.possibleValues.map((v) => v.name).join('|');
/// ```
fn possible_names(arg: &Arg) -> String {
    // What: `Vec::new()` starts an empty list of value names.
    // Why:  each possible value pushes its name before the list is joined.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    for value in arg.get_possible_values() {
        names.push(String::from(value.get_name()));
    }
    if names.is_empty() {
        return String::from("-");
    }
    // What: `.join("|")` puts one bar between adjacent names and answers an owned `String`.
    // Why:  the record keeps the values in the order clap declares them.
    return names.join("|");
}

/// Read one argument's default value names in order,
/// joined by bars.
/// What:
///     `fn default_names(arg: &Arg) -> String` answers `-` when the argument has no value or no default.
///     `&[&OsStr]` is the borrowed default list clap answers.
/// Why:
///     `--system`,
/// `--base` and `--head` carry defaults today's parser reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultNames = (arg: Arg) => arg.valueNames.length === 0 || arg.defaults.length === 0 ? '-' : arg.defaults.join('|');
/// ```
fn default_names(arg: &Arg) -> String {
    // What: a flag has no value name, and its implicit `false` default is not reported by today's parser.
    // Why:  comparing that default would make every flag look different from today.
    if arg.get_value_names().is_none() {
        return String::from("-");
    }
    let defaults = arg.get_default_values();
    if defaults.is_empty() {
        return String::from("-");
    }
    // What: `Vec::new()` starts an empty list of default words.
    // Why:  each default becomes one owned string for the joined record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values: string[] = [];
    // ```
    let mut values: Vec<String> = Vec::new();
    for value in defaults {
        values.push(String::from(value.to_string_lossy()));
    }
    // What: `.join("|")` joins the default words with bars.
    // Why:  the record format compares the default word exactly.
    return values.join("|");
}

/// The subcommand names only the Rust program has.
/// What:
///     `COMMANDS_ONLY_IN_RUST` names `shutdown`,
///     which today's parser does not have.
/// Why:
///     Only the Rust program starts the account's server,
///     so only it ends one;
///     `shutdown` stays out of today's parser and its records stay out of this comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMANDS_ONLY_IN_RUST = ['shutdown'];
/// ```
const COMMANDS_ONLY_IN_RUST: &[&str] = &["shutdown"];

/// Build the records clap's own description answers.
/// What:
///     `fn clap_records() -> BTreeSet<String>` calls `build` on the root command and reads every
///     subcommand,
/// argument and sentence into TSV lines.
///     `build` fills in clap's derived argument shapes and default values.
/// Why:
///     The test compares these lines with the lines today's parser answers,
/// both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clapRecords = () => new Set([...rootLines, ...subcommandLines]);
/// ```
fn clap_records() -> BTreeSet<String> {
    // What: `command()` builds the root description from the library declarations.
    // Why:  both this test and the binary read the same declarations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = buildCommand();
    // ```
    let mut root: clap::Command = monochromatic_mvm::command_line::command();
    // What: `root.build()` makes clap fill in the derived argument shapes, help flags and defaults.
    // Why:  introspection of an unbuilt command would miss those defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // root.build();
    // ```
    root.build();
    // What: `BTreeSet::new()` starts an empty sorted set of record lines.
    // Why:  either side's extra or missing record becomes the difference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records: Set<string> = new Set();
    // ```
    let mut records: BTreeSet<String> = BTreeSet::new();
    records.insert(format!("root-about\t{}", text_or_dash(root.get_about(),),));
    records.insert(format!(
        "root-after-help\t{}",
        text_or_dash(root.get_after_help(),),
    ));
    for subcommand in root.get_subcommands() {
        if COMMANDS_ONLY_IN_RUST.contains(&subcommand.get_name()) {
            continue;
        }
        if !subcommand.is_hide_set() {
            records.insert(format!(
                "root-visible\t{}\t{}",
                subcommand.get_name(),
                text_or_dash(subcommand.get_about(),),
            ));
        }
    }
    for argument in root.get_arguments() {
        if argument.is_hide_set() {
            continue;
        }
        if let Some(long) = argument.get_long() {
            records.insert(format!(
                "root-option\t--{long}\t{}",
                text_or_dash(argument.get_help(),),
            ));
        }
    }
    for subcommand in root.get_subcommands() {
        let command_name: &str = subcommand.get_name();
        if COMMANDS_ONLY_IN_RUST.contains(&command_name) {
            continue;
        }
        records.insert(format!(
            "about\t{command_name}\t{}",
            text_or_dash(subcommand.get_about(),),
        ));
        records.insert(format!(
            "long-about\t{command_name}\t{}",
            text_or_dash(subcommand.get_long_about(),),
        ));
        records.insert(format!(
            "after-help\t{command_name}\t{}",
            text_or_dash(subcommand.get_after_help(),),
        ));
        records.insert(format!(
            "visible\t{command_name}\t{}",
            if subcommand.is_hide_set() {
                "false"
            } else {
                "true"
            },
        ));
        for argument in subcommand.get_arguments() {
            if argument.get_id().as_str() == "help" && argument.is_hide_set() {
                continue;
            }
            // What: read the one value name clap shows for this argument, or `-`.
            // Why:  today's doc page shows `-` when a flag takes no value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const valueName = arg.valueNames[0] ?? '-';
            // ```
            let value_name: String = match argument.get_value_names() {
                Some(names) if names.len() == 1 => String::from(names[0].as_str()),
                _ => String::from("-"),
            };
            if let Some(long) = argument.get_long() {
                records.insert(format!(
                    "option\t{command_name}\t--{long}\t{value_name}\t{}\t{}\t{}",
                    text_or_dash(argument.get_help(),),
                    possible_names(argument,),
                    default_names(argument,),
                ));
            } else {
                records.insert(format!(
                    "argument\t{command_name}\t{value_name}\t{}",
                    text_or_dash(argument.get_help(),),
                ));
            }
        }
    }
    return records;
}

/// Build the records today's TypeScript parser answers by running its Node reader.
/// What:
///     `fn today_records() -> BTreeSet<String>` starts Node on `describing-todays-commands.ts`
///     and splits its output into the same TSV lines.
/// Why:
///     The comparison must ask today's parser itself,
/// never a copied list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const todayRecords = () => new Set(spawnSync('node', [script]).stdout.trim().split('\n'));
/// ```
fn today_records() -> BTreeSet<String> {
    // What: `Path::new(env!("CARGO_MANIFEST_DIR")).join(...)` names the script beside this test.
    // Why:  Node reads today's parser from this checkout and prints its records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = join(import.meta.dirname, 'describing-todays-commands.ts');
    // ```
    let script: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR",)).join("tests/describing-todays-commands.ts");
    // What: start Node with the script as its only argument and wait for its output.
    // Why:  a failed start or a script error must fail this test with the cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('node', [script], { encoding: 'utf8' });
    // ```
    let output = ProcessCommand::new("node")
        .arg(script.as_os_str())
        .output()
        .expect("Node must start to read today's parser");
    if !output.status.success() {
        panic!(
            "describing-todays-commands.ts failed with status {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(output.stderr.as_slice(),),
        );
    }
    // What: decode standard output as UTF-8 text.
    // Why:  every record is one line of ASCII text with a tab between fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = output.stdout.toString('utf8');
    // ```
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    // What: `BTreeSet::new()` starts an empty sorted set for the lines.
    // Why:  comparing sets ignores output order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Set(text.trim().split('\n'));
    // ```
    let mut records: BTreeSet<String> = BTreeSet::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        records.insert(String::from(line));
    }
    return records;
}

/// Hold clap's description and today's parser to the same names,
/// options,
/// values and sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('knows every command in both directions', () => { ... });
/// ```
#[test]
fn every_command_is_known_to_both_programs() {
    let clap: BTreeSet<String> = clap_records();
    let today: BTreeSet<String> = today_records();
    if clap == today {
        return;
    }
    // What: collect the records today has and clap lacks.
    // Why:  a missing command, option, value name or sentence is named in the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = [...today].filter((line) => !clap.has(line));
    // ```
    let mut missing_from_clap: Vec<&String> = Vec::new();
    for line in today.difference(&clap) {
        missing_from_clap.push(line);
    }
    // What: collect the records clap has and today lacks.
    // Why:  an extra command, option, value name or sentence is named too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = [...clap].filter((line) => !today.has(line));
    // ```
    let mut only_in_clap: Vec<&String> = Vec::new();
    for line in clap.difference(&today) {
        only_in_clap.push(line);
    }
    // What: join both lists with headings and stop the test.
    // Why:  both directions are visible in one failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`missing from clap:\n${missing.join('\n')}\nonly in clap:\n${extra.join('\n')}`);
    // ```
    let mut report: String = String::from("today's parser has these that clap lacks:");
    for missing_line in missing_from_clap {
        report.push_str("\n  ");
        report.push_str(missing_line.as_str());
    }
    report.push_str("\n\nclap has these that today's parser lacks:");
    for extra_line in only_in_clap {
        report.push_str("\n  ");
        report.push_str(extra_line.as_str());
    }
    panic!("{report}");
}
