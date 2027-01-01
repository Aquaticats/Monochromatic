//! What:
//!  Loading a configuration,
//!  listing packages that rules have already written into,
//!  and splitting a large document are timed at two sizes of input,
//!  and each test fails when the time grows much faster than the input.
//! Why:
//!  These run on every `file-enforcer` run and grow with the repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     This crate goes to crates.io and cannot list that unpublished package as a development dependency;
///     the package's `README.md` says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the decision about where a configuration comes from.
/// What:
///     `ConfigScope` says whether a configuration belongs to a repository or to a user.
/// Why:
///     `decode_config` refuses rules that belong to the other one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConfigScope } from '../src/config-decode.ts';
/// ```
use monochromatic_file_enforcer::config_decode::ConfigScope;
/// Import the reading of rules out of a parsed configuration.
/// What:
///     `decode_config` checks every rule of a parsed configuration and builds it.
/// Why:
///     It is the second half of loading a configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeConfig } from '../src/config-decode.ts';
/// ```
use monochromatic_file_enforcer::config_decode::decode_config;
/// Import the parsing of configuration text.
/// What:
///     `parse_config_text` parses text with comments and remembers where each value stood.
/// Why:
///     It is the first half of loading a configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseConfigText } from '../src/config-load.ts';
/// ```
use monochromatic_file_enforcer::config_load::parse_config_text;
/// Import one difference between a plan and the disk.
/// What:
///     `Drift` is one output that differs,
///     with its path and the reason.
/// Why:
///     The publishing test hands `publish` many of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Drift } from '../src/drift.ts';
/// ```
use monochromatic_file_enforcer::drift::Drift;
/// Import the reasons a file can differ.
/// What:
///     `DriftReason` says missing,
///     other content,
///     extra,
///     and so on.
/// Why:
///     The publishing test uses "extra",
///     a file to be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DriftReason } from '../src/drift.ts';
/// ```
use monochromatic_file_enforcer::drift::DriftReason;
/// Import the rule that splits a document into parts.
/// What:
///     `SplitLinesRule` is the rule of kind `split-lines`.
/// Why:
///     It reads one large document,
///     which this file builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SplitLinesRule } from '../src/kind-split-lines.ts';
/// ```
use monochromatic_file_enforcer::kind_split_lines::SplitLinesRule;
/// Import the planning of a run.
/// What:
///     `plan_run` plans every rule and answers a report.
/// Why:
///     `publish` takes a report,
///     and a run of no rules makes an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planRun } from '../src/plan.ts';
/// ```
use monochromatic_file_enforcer::plan::plan_run;
/// Import the writing of a plan to disk.
/// What:
///     `publish` writes and removes what differs,
///     after clearing away half-written files of an earlier run.
/// Why:
///     The clearing is what the publishing test times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { publish } from '../src/publish.ts';
/// ```
use monochromatic_file_enforcer::publish::publish;
/// Import the kinds a listed entry can have.
/// What:
///     `EntryKind` says file,
///     directory,
///     symbolic link or other.
/// Why:
///     A glob is expanded for files here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EntryKind } from '../src/real-fs.ts';
/// ```
use monochromatic_file_enforcer::real_fs::EntryKind;
/// Import one planned effect.
/// What:
///     `Change` is one thing a rule wants done:
///     write,
///     remove,
///     set a mode.
/// Why:
///     The listing test plans one written file for each package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Change } from '../src/rule.ts';
/// ```
use monochromatic_file_enforcer::rule::Change;
/// Import what every rule can do.
/// What:
///     `Rule` is a trait,
///     Rust's interface:
///     its `plan` method can only be called where the trait is imported.
/// Why:
///     The splitting test calls `plan`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rule } from '../src/rule.ts';
/// ```
use monochromatic_file_enforcer::rule::Rule;
/// Import the worktree as a run sees it.
/// What:
///     `View` is the files on disk with the run's planned effects laid over them.
/// Why:
///     Rules list and read through it,
///     and so do these tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { View } from '../src/view.ts';
/// ```
use monochromatic_file_enforcer::view::View;
/// Import glob expansion.
/// What:
///     `expand_glob` answers every path that fits a pattern such as `package/*/Cargo.toml`.
/// Why:
///     Most rules find their files with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expandGlob } from '../src/view-glob.ts';
/// ```
use monochromatic_file_enforcer::view_glob::expand_glob;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import an owned path.
/// What:
///     `PathBuf` is a file path that owns its text (its sibling `&Path` borrows one).
/// Why:
///     Each size of input gets a folder of its own,
///     kept for the runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string from node:path
/// ```
use std::path::PathBuf;

/// What:
///     Makes an empty folder with the given name under the folder Cargo gives integration tests for scratch files.
///     `env!("CARGO_TARGET_TMPDIR")` is that folder's path,
///     put into the program when it is built.
/// Why:
///     The tests need real folders,
///     and the build folder is where they belong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyFolder(name: string): string
/// ```
fn empty_folder(name: &str) -> PathBuf {
    // What:     `PathBuf::from(x)` makes an owned path of a text; `.join(y)` adds one part.
    // Why:      One folder for each test and size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = path.join(TARGET_TMPDIR, 'time-growth', name);
    // ```
    let folder: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("time-growth")
        .join(name);
    // What:     `if folder.exists()` then `std::fs::remove_dir_all(&folder)`, which lends the path and
    //           removes the folder with everything in it; `.expect("...")` stops the test if that fails.
    // Why:      An earlier run must leave nothing behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(folder, { recursive: true, force: true });
    // ```
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("an earlier run's folder can be removed");
    }
    // `create_dir_all` makes the folder and its parents.
    std::fs::create_dir_all(&folder).expect("a scratch folder can be made");
    // The path of the new folder.
    return folder;
}

/// What:
///     A configuration of `rules` rules,
///     each with a comment above it,
///     as JSON with comments.
///     `String` is an owned,
///     growable text (its sibling `&str` only borrows one).
/// Why:
///     Many small rules make every part that goes over rules,
///     ids,
///     comments and positions do so many times:
///     a position counted from the start of the text for each value,
///     or an id looked up in a list of the ids before it,
///     would grow with the square of the number of rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationOf(rules: number): string
/// ```
fn configuration_of(rules: usize) -> String {
    // What:     `String::from("...")` makes an owned text of a literal.
    // Why:      The rules are added to it one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '{\n  "rules": [\n';
    // ```
    let mut text: String = String::from("{\n  \"rules\": [\n");
    for index in 0..rules {
        // What:     `.push_str(&x)` appends to the text; `&` lends the freshly formatted piece.
        //           `{{` in a format text is a literal `{`.
        // Why:      One rule and its comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += `    // program ${index}\n    {"kind": "mode-only", ...},\n`;
        // ```
        text.push_str(&format!(
            "    // the mode of program {index}\n    {{\"kind\": \"mode-only\", \"id\": \"mode-{index}\", \"path\": \"bin/program-{index}\", \"mode\": \"755\"}},\n"
        ));
    }
    text.push_str("  ]\n}\n");
    // The whole configuration.
    return text;
}

/// What:
///     `#[test]` marks a test.
///     Loading a configuration is parsing it and then reading its rules.
/// Why:
///     Every run starts with this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('loads a configuration in time that grows with its length', () => { ... });
/// ```
#[test]
fn a_configuration_with_many_rules_loads_in_linear_time() {
    // What:     `time_growth::assert_time_grows_linearly` reaches the function inside the included module.
    //           `|text: &mut String| { ... }` is the work timed, on the input built by `configuration_of`.
    // Why:      Two sizes are compared and the test fails above the limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertTimeGrowsLinearly('...', 200, configurationOf, (text) => { ... });
    // ```
    time_growth::assert_time_grows_linearly(
        "a configuration of many commented rules",
        200,
        configuration_of,
        |text: &mut String| {
            // What:     `.expect("...")` takes the value out of a result and stops the test on an error.
            //           `&document` lends it.
            // Why:      A configuration refused early would be timed for almost no work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const document = parseConfigText(text, 'file-enforcer.config.jsonc');
            // decodeConfig(document, 'repository', 'file-enforcer.config.jsonc');
            // ```
            let document = parse_config_text(text, "file-enforcer.config.jsonc")
                .expect("the configuration parses");
            let config = decode_config(
                &document,
                ConfigScope::Repository,
                "file-enforcer.config.jsonc",
            )
            .expect("every rule is accepted");
            black_box(config);
        },
    );
}

/// What:
///     Plans one written file in each of `packages` package folders,
///     then lists them all by glob,
///     the way the next rule finds them.
/// Why:
///     A run lists every package folder once for each glob,
///     and a listing that looks at every planned write would grow with packages times writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('lists packages that were written into in time that grows with their number', () => { ... });
/// ```
#[test]
fn listing_packages_after_writing_into_each_is_linear() {
    time_growth::assert_time_grows_linearly(
        "a planned file in every package, then a glob over the packages",
        500,
        |packages: usize| {
            // What:     `View::new(&folder)` is a view of the empty folder.
            // Why:      Everything listed is then what was planned, and no disk listing is timed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const view = new View(emptyFolder(`listing-${packages}`));
            // ```
            let mut view: View = View::new(&empty_folder(&format!("listing-{packages}")));
            for index in 0..packages {
                // What:     `Change::Write { ... }` is the "write this file" variant;
                //           `Vec::new()` is its empty content and `None` its unspecified mode.
                //           `&` lends the change to `apply`.
                // Why:      One planned file for each package.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // view.apply({ kind: 'write', path: `package/${index}/Cargo.toml`, content: new Uint8Array() });
                // ```
                view.apply(&Change::Write {
                    path: format!("package/{index}/Cargo.toml"),
                    content: Vec::new(),
                    mode: None,
                })
                .expect("a planned write applies");
            }
            // The prepared view.
            return view;
        },
        |view: &mut View| {
            // The glob a later rule would use to find every package.
            let found = expand_glob(view, "package/*/Cargo.toml", EntryKind::File)
                .expect("the glob expands");
            // What:     `assert_eq!` fails unless both are equal; `view.overlay().len()` counts planned files.
            // Why:      The timed listing must have found every one of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(found.length).toBe(view.overlay.size);
            // ```
            assert_eq!(found.len(), view.overlay().len());
            black_box(found);
        },
    );
}

/// What:
///     A document of `paragraphs` paragraphs of twelve short lines each,
///     written to a file,
///     is split into parts of at most 512 bytes.
/// Why:
///     A part has room for sixteen such lines and is cut at the blank line after twelve,
///     so there are as many parts as paragraphs,
///     and the rule reads past every cut.
///     Any work done once for each part over the whole document,
///     such as counting its lines from the start,
///     then grows with the square of the length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('splits a document in time that grows with its length', () => { ... });
/// ```
#[test]
fn splitting_a_long_document_is_linear() {
    time_growth::assert_time_grows_linearly(
        "a long document of paragraphs, cut into many small parts",
        200,
        |paragraphs: usize| {
            // The folder of this size and the document's text.
            let folder: PathBuf = empty_folder(&format!("splitting-{paragraphs}"));
            let mut text: String = String::new();
            for _paragraph in 0..paragraphs {
                for _line in 0..12 {
                    text.push_str("a line of thirty-two bytes long\n");
                }
                text.push('\n');
            }
            // `std::fs::write` writes the whole file; `&` and `folder.join` name it.
            std::fs::write(folder.join("source.md"), text).expect("the document is written");
            // The folder the rule runs in.
            return folder;
        },
        |folder: &mut PathBuf| {
            // What:     `SplitLinesRule { ... }` builds the rule with its fields;
            //           `.to_string()` makes an owned text of a literal.
            // Why:      The same rule a configuration of kind `split-lines` builds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rule = new SplitLinesRule({ source: 'source.md', directory: 'parts', maxBytes: 512 });
            // ```
            let rule: SplitLinesRule = SplitLinesRule {
                id: "split".to_string(),
                source: "source.md".to_string(),
                directory: "parts".to_string(),
                prefix: "part-".to_string(),
                suffix: ".md".to_string(),
                skip_bytes: None,
                max_bytes: 512,
                header: None,
            };
            // A fresh view, so that the document is read again, then the plan.
            let mut view: View = View::new(folder);
            let plan = rule.plan(&mut view).expect("the document is split");
            // The document must have been cut into many parts, or nothing was measured.
            assert!(plan.changes.len() > 1);
            black_box(plan);
        },
    );
}

/// What:
///     `publish` is given one file to remove in each of `folders` folders,
///     all of them already gone.
///     It first looks in every folder for half-written files an earlier run left,
///     and then stops at the first removal,
///     so what is timed is that look.
/// Why:
///     A first run over a repository writes into every package folder,
///     and looking through all outputs again for each folder would grow with the square of their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('clears half-written files in time that grows with the number of outputs', () => { ... });
/// ```
#[test]
fn clearing_half_written_files_over_many_folders_is_linear() {
    time_growth::assert_time_grows_linearly(
        "one output in each of many folders",
        200,
        |folders: usize| {
            // The root of this size, with one empty folder for each output.
            let root: PathBuf = empty_folder(&format!("publishing-{folders}"));
            // What:     `Vec<Drift>` is a growable list of differences.
            // Why:      `publish` takes a view of it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const drifts: Drift[] = [];
            // ```
            let mut drifts: Vec<Drift> = Vec::new();
            for index in 0..folders {
                std::fs::create_dir(root.join(format!("package-{index}")))
                    .expect("a folder can be made");
                // What:     `Drift { ... }` builds one difference; `String::new()` is an empty text
                //           and `None` says there is no content.
                // Why:      A file that should not exist, in its own folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // drifts.push({ path: `package-${index}/LICENSE`, rule: '', reason: 'extra' });
                // ```
                drifts.push(Drift {
                    path: format!("package-{index}/LICENSE"),
                    rule: String::new(),
                    reason: DriftReason::Extra,
                    actual: None,
                    expected: None,
                });
            }
            // What:     `(a, b)` is a pair, like a TS tuple.
            // Why:      The timed work needs both.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [root, drifts];
            // ```
            return (root, drifts);
        },
        |input: &mut (PathBuf, Vec<Drift>)| {
            // What:     `&[]` lends an empty list of rules; `input.0` and `input.1` are the pair's halves.
            // Why:      A report to hand to `publish`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const report = planRun(input[0], []);
            // ```
            let report = plan_run(&input.0, &[]);
            // What:     `.is_err()` is true when the result is a failure.
            // Why:      The first file is already gone, so `publish` must stop there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(() => publish(input[0], report, input[1])).toThrow();
            // ```
            assert!(publish(&input.0, &report, &input.1).is_err());
        },
    );
}
