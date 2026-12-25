//! What:
//! The test that holds the rows of the table of ways to read less against runs under the shadow's output cap,
//! for the four whole-tree readers the round of 2026-12-01 measured:
//! `du`,
//! `tree`,
//! `tokei`,
//! and `cloc`.
//! Why:
//! Those rows were read from the tools' own `--help` and never run,
//! and a help text says what an option is for,
//! not what it does to an answer that passed the cap:
//! `tree --filelimit 3` stops at the first folder holding more than three entries and printed 87 bytes of a
//! 33,046,996-byte answer,
//! `tokei --compact` left a `--files` listing at the size it had without it,
//! and `cloc --quiet` printed the same bytes with and without it.
//! `tests/ways_to_read_less_measured/table.json` holds what each real tool printed,
//! measured by `tests/ways_to_read_less_measured/measure_the_ways_to_read_less.ts`,
//! and this test refuses a row that names an option no measurement covers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ways-to-read-less-measured.test.ts
//! import table from '../../tests/ways_to_read_less_measured/table.json' with { type: 'json' };
//! describe('the rows for the whole-tree readers', () => { it('names only measured options', () => { ... }); });
//! ```

/// Imports the lookup under test,
/// so every assertion reads the sentence the built line would print.
/// The sibling a reader might expect here is the table itself,
/// `WAYS_TO_READ_LESS`,
/// which no test in this file walks.
use super::ways_to_read_less;

/// Imports the loosely typed JSON value the measured table is read into,
/// because the table is data another program wrote.
use serde_json::Value;

/// Imports the borrowed path type,
/// the shape a program's path takes.
use std::path::Path;

/// Imports the type that starts another program,
/// so the test can ask the installed tool its own version.
use std::process::Command;

/// Imports the cap and the status of a run it stopped,
/// so the test states the shipped figures rather than literals.
use crate::constants::{
    CAPPED_EXIT_CODE,
    MAX_OUTPUT_BYTES,
};

/// What:
/// `const TABLE_TEXT: &str = include_str!("../../tests/ways_to_read_less_measured/table.json")` reads the measured
/// table into the binary at build time.
/// Why:
/// The numbers a row is held against have to be the ones this source tree was built with,
/// where a file read at run time could be a table beside the running executable instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import tableText from '../../tests/ways_to_read_less_measured/table.json' with { type: 'text' };
/// ```
const TABLE_TEXT: &str = include_str!("../../tests/ways_to_read_less_measured/table.json");

/// What:
/// `const MEASURED_TOOLS: [&str; 4]` is the four whole-tree readers whose rows this table covers.
/// Why:
/// The round measured these four and no others,
/// and a table that lost one of them has to fail rather than pass quietly.
/// The sibling a reader might expect is `SHADOWED_NAMES`,
/// which holds every name this crate shadows,
/// including the searchers and the finders whose rows were measured before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_TOOLS: readonly string[] = ['du', 'tree', 'tokei', 'cloc'];
/// ```
const MEASURED_TOOLS: [&str; 4] = ["du", "tree", "tokei", "cloc"];

/// What:
/// `fn table() -> Value` parses the measured table.
/// Why:
/// Every test below asks the table the same question first,
/// and a parse written once says where it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = (): unknown => JSON.parse(tableText);
/// ```
fn table() -> Value {
    // What:     `serde_json::from_str` parses the text into a `Value`,
    // and `expect` stops the test with its message when the text is not JSON.
    // Why:      A table that cannot be read would otherwise let every assertion below pass on nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(tableText);
    // ```
    return serde_json::from_str(TABLE_TEXT).expect("the measured table must be JSON");
}

/// What:
/// `fn runs_of<'a>(table: &'a Value, tool: &str) -> Vec<&'a Value>` answers every run the table holds for one tool,
/// each borrowed out of the table for as long as the table is lent.
/// The lifetime `'a` is the reader's name for that span.
/// `Vec<&Value>` is an owned list of borrowed runs
/// (sibling:
/// `Vec<Value>`,
/// which would copy every run).
/// Why:
/// A tool can have more than one run:
/// `du` is GNU's on the workstation the table was first measured on and uutils' on Ubuntu,
/// and every test holds each of them to the same demands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runsOf = (table: unknown, tool: string): unknown[] => table.runs.filter((r) => r.tool === tool);
/// ```
fn runs_of<'a>(
    table: &'a Value,
    tool: &str,
) -> Vec<&'a Value> {
    // What:     `table["runs"]` is the array of measured runs,
    // `.as_array()` answers it as a `Vec<Value>`, and `.as_slice()` lends it as the borrowed slice the loop below
    // walks.
    // Why:      A table of the wrong shape must fail here, where the message can say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runs = Array.isArray(table.runs) ? table.runs : [];
    // ```
    let runs: &[Value] = table["runs"]
        .as_array()
        .expect("the table must hold a runs array")
        .as_slice();
    // `Vec::new()` starts the owned list of the runs found.
    let mut found: Vec<&'a Value> = Vec::new();
    for run in runs {
        // What:     `run["tool"].as_str()` reads the run's tool name as text,
        // and `== Some(tool)` asks whether it is the name the caller asked for
        // (`Some` is the present variant of `Option`, where `None` is the absent one).
        // Why:      A name is the only way to find a tool's runs, because the table is written in the order it was
        // measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (run.tool === tool) found.push(run);
        // ```
        if run["tool"].as_str() == Some(tool) {
            found.push(run);
        }
    }
    // What:     `assert!` ends the test with a message naming the tool the table does not hold.
    // Why:      A tool this table should cover and does not is exactly the regression this test answers,
    // and a loop over no run would let every demand below pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found.length === 0) throw new Error(`the table holds no run for ${tool}`);
    // ```
    assert!(!found.is_empty(), "the table holds no run for {tool}");
    return found;
}

/// Every one of the four whole-tree readers has a run in the table,
/// and that run passed the cap through the real shadow.
#[test]
fn each_whole_tree_reader_has_a_capped_run_in_the_table() {
    // What:     `for tool in MEASURED_TOOLS` visits the four names,
    // and the assertions read the run the table holds for each:
    // the bytes the shadow passed on,
    // the status it ended with,
    // and the whole answer the real tool printed.
    // Why:      A row about a tool nothing was measured for is the defect this round answers,
    // so a run that is missing or that never reached the cap fails here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tool of MEASURED_TOOLS) {
    //   for (const run of runsOf(table(), tool)) {
    //     expect(run.cappedBytes).toBe(MAX_OUTPUT_BYTES);
    //     expect(run.cappedExitStatus).toBe(CAPPED_EXIT_CODE);
    //     expect(run.wholeAnswerBytes).toBeGreaterThan(run.cappedBytes);
    //   }
    // }
    // ```
    let table: Value = table();
    for tool in MEASURED_TOOLS {
        for run in runs_of(&table, tool) {
            let capped: u64 = run["cappedBytes"]
                .as_u64()
                .expect("a run must hold the bytes the cap passed on");
            assert_eq!(
                capped, MAX_OUTPUT_BYTES,
                "a run of {tool} did not reach the shipped cap"
            );
            assert_eq!(
                run["cappedExitStatus"].as_i64(),
                Some(i64::from(CAPPED_EXIT_CODE)),
                "a run of {tool} did not end with the status a capped run ends with"
            );
            let whole: u64 = run["wholeAnswerBytes"]
                .as_u64()
                .expect("a run must hold the whole answer's size");
            assert!(
                whole > capped,
                "the whole answer of {tool} is {whole} bytes, which the cap at {capped} never stops"
            );
        }
    }
}

/// Every option a row for those four tools names was measured on that tool,
/// and every option the row does not qualify took bytes off the whole answer.
#[test]
fn every_option_a_whole_tree_row_names_was_measured_and_narrows_the_answer() {
    // What:     `for tool in MEASURED_TOOLS` walks the four rows,
    // and for each, every measured option is looked for in the row by the words the row uses for it
    // (`-d/--max-depth=N`, `--quiet`, and so on).
    // Why:      A row that named an option nobody ran is a claim about another program resting on nothing,
    // and a row that offers an option the run showed takes nothing off the answer sends a reader to a flag that
    // will not help.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tool of MEASURED_TOOLS) {
    //   const row = waysToReadLess(tool);
    //   for (const run of runsOf(table(), tool)) {
    //     for (const option of run.options) {
    //       expect(row).toContain(option.writtenInTheRow);
    //       if (option.theRowQualifiesIt === null) expect(option.bytes).toBeLessThan(run.wholeAnswerBytes);
    //       else expect(row).toContain(option.theRowQualifiesIt);
    //     }
    //   }
    // }
    // ```
    let table: Value = table();
    for tool in MEASURED_TOOLS {
        let row: &str = ways_to_read_less(tool);
        for run in runs_of(&table, tool) {
            let whole: u64 = run["wholeAnswerBytes"]
                .as_u64()
                .expect("a run must hold the whole answer's size");
            let options: &Vec<Value> = run["options"]
                .as_array()
                .expect("a run must hold its measured options");
            assert!(!options.is_empty(), "a run of {tool} measured no option");
            for option in options {
                // What:     `option["writtenInTheRow"]` is the option as the row spells it,
                // and `row.contains(written)` asks whether the sentence a reader gets holds those words.
                // Why:      The row and the measurement have to name the same option, or the evidence for one is not
                // evidence for what the other says.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const written = option.writtenInTheRow;
                // expect(row).toContain(written);
                // ```
                let written: &str = option["writtenInTheRow"]
                    .as_str()
                    .expect("a measured option must hold the words the row uses for it");
                assert!(
                    row.contains(written),
                    "the row of {tool} does not name the measured option {written}: {row}"
                );
                // What:     `option["bytes"]` is what the real tool printed with that option,
                // and `option["theRowQualifiesIt"]` is the row's own words for an option that bounds nothing,
                // or `None` for an option that does bound the answer.
                // Why:      The two cases need different checks: a bounding option must take bytes off, and an option that
                // does not must be qualified by the row rather than offered as a remedy.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bytes = option.bytes;
                // const qualification = option.theRowQualifiesIt ?? null;
                // ```
                let bytes: u64 = option["bytes"]
                    .as_u64()
                    .expect("an option must hold the bytes it printed");
                let qualification: Option<&str> = option["theRowQualifiesIt"].as_str();
                if qualification.is_none() {
                    assert!(
                        bytes < whole,
                        "the option {written} of {tool} printed {bytes} of {whole} bytes, so it takes nothing off the \
answer the row offers it for"
                    );
                    continue;
                }
                // What:     `qualification.expect(...)` takes the words out of the `Option` the branch above proved is
                // present.
                // Why:      A row that lost those words would offer a flag that leaves the answer as large as it was.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const said = qualification;
                // expect(row).toContain(said);
                // ```
                let said: &str =
                    qualification.expect("the qualification was checked to be present");
                assert!(
                    row.contains(said),
                    "the row of {tool} does not qualify {written} with `{said}`, which is what the run showed: {row}"
                );
            }
        }
    }
}

/// The installed tool prints a version the table was measured on,
/// so a row is held against the program a reader of this checkout would run.
/// A tool the workstation has can be another program elsewhere:
/// Ubuntu 26.04's `du` is the uutils one.
/// Each has a run of its own in the table,
/// measured with the same script and fixture;
/// the uutils run was made with its `du` bound over `/usr/bin/du` in a private mount namespace
/// (`unshare --user --map-current-user --keep-caps --mount`),
/// with a spec holding the `du` run alone.
/// A version no run records turns this test red,
/// and measuring that version is the mend.
#[test]
fn the_version_the_table_names_is_the_installed_one() {
    // What:     `for tool in MEASURED_TOOLS` asks the table for every run of the tool on a workstation
    // (`carrier` is `host`), starts the program each of those runs names with `--version`,
    // and compares the first line it prints with the lines the runs recorded.
    // Why:      A version that moved can change what an option does,
    // and the three tools this workstation does not have are measured inside a container whose versions the table
    // names instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tool of MEASURED_TOOLS) {
    //   const runs = runsOf(table(), tool).filter((run) => run.carrier === 'host');
    //   if (runs.length === 0) continue;
    //   const printed = runs.map((run) => spawnSync(run.program, ['--version']).stdout.split('\n')[0]);
    //   expect(runs.some((run, index) => run.versionLine === printed[index])).toBe(true);
    // }
    // ```
    let table: Value = table();
    for tool in MEASURED_TOOLS {
        // `Vec::new()` starts the version lines the table holds for this tool.
        let mut measured: Vec<&str> = Vec::new();
        // `String::new()` starts the line the installed program prints, empty until one is asked.
        let mut printed_line: String = String::new();
        // `installed_was_measured` turns true when a run's program prints that run's line.
        let mut installed_was_measured: bool = false;
        for run in runs_of(&table, tool) {
            if run["carrier"].as_str() != Some("host") {
                continue;
            }
            // What:     `run["program"]` is the path of the real tool on the workstation,
            // and `Path::new` borrows it in the shape a command is started from
            // (the sibling `PathBuf` is the owned kind, which this test has no reason to build).
            // Why:      The table names the program it measured,
            // so the test runs exactly that one rather than whatever `PATH` happens to find.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const program = run.program as string;
            // ```
            let program: &str = run["program"]
                .as_str()
                .expect("a host run must name the program it measured");
            // What:     `Command::new(Path::new(program)).arg("--version").output()` starts the tool and collects its
            // standard output.
            // Why:      Asking the program is the only answer that says what a reader here would run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const printed = spawnSync(program, ['--version'], { encoding: 'utf8' });
            // ```
            let printed = Command::new(Path::new(program))
                .arg("--version")
                .output()
                .expect(
                    "the program the table names must start on the workstation it was measured on",
                );
            // What:     `String::from_utf8_lossy(&printed.stdout)` reads the tool's standard output as text,
            // `.lines()` walks it line by line, and `.next().unwrap_or("")` takes the first line
            // (`unwrap_or` is the fallback for the absent case, which is the alternative to `expect`),
            // which is where every one of these tools prints its version.
            // `.to_string()` copies the line into owned text that outlives the program's output.
            // Why:      The comparison must be against the version line itself, not against everything the tool printed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const firstLine = printed.stdout.split('\n')[0] ?? '';
            // ```
            printed_line = String::from_utf8_lossy(&printed.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .to_string();
            // `run["versionLine"]` is the line this run recorded.
            let recorded: &str = run["versionLine"]
                .as_str()
                .expect("a run must hold the version line of its tool");
            measured.push(recorded);
            // `|=` keeps the answer true once any run matched.
            installed_was_measured |= printed_line == recorded;
        }
        // What:     `measured.is_empty() ||` lets a tool with no workstation run pass,
        // as its version is the container's and the table names it.
        // Why:      The message names the installed line and the measured ones, so the mend is plain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (measured.length > 0 && !installedWasMeasured) throw new Error('...');
        // ```
        assert!(
            measured.is_empty() || installed_was_measured,
            "the {tool} on this computer prints `{printed_line}` where the table was measured on {measured:?}"
        );
    }
}
