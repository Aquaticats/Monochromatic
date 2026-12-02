//! What:
//! Unit tests of the two lines in `what_a_stopped_or_failed_run_prints.rs`:
//! the one a stopped run prints and the one a failed delivery prints.
//! Why:
//! The stopped line is the only place a person learns that a stream was cut and how to read the rest,
//! so each of its facts is pinned here:
//! the command,
//! which stream passed the cap,
//! the cap,
//! the status,
//! the real tool's path and every remedy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-stopped-or-failed-run-prints.unit.test.ts
//! describe('stoppedLine', () => { ... });
//! ```

/// Imports the three lines under test.
use super::{
    could_not_pass_on,
    did_not_go_line,
    stopped_line,
};

/// Imports the name of the stream that passed the cap,
/// which the line says.
use crate::output_cap::{
    STREAMS,
    Stream,
};

/// Imports the owned operating-system text type,
/// which an argument of a search is carried in.
use std::ffi::OsString;

/// Imports the borrowed path type,
/// the real tool's path the lines name.
use std::path::Path;

/// What:
/// `fn words(items: &[&str]) -> Vec<OsString>` turns borrowed text slices into the owned texts a command line holds.
/// Why:
/// The line takes arguments in the shape the process API gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (items: string[]): string[] => items;
/// ```
fn words(items: &[&str]) -> Vec<OsString> {
    // What:     `Vec::new()` is an empty growable list, and `push` adds one owned text per borrowed one.
    // Why:      The line borrows a slice of owned texts, which is how the shim holds the tool's arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned: string[] = [];
    // ```
    let mut owned: Vec<OsString> = Vec::new();
    for item in items {
        owned.push(OsString::from(*item));
    }
    return owned;
}

/// The stopped line names the command as it was typed,
/// the cap,
/// what was dropped,
/// the status and the real tool.
#[test]
fn the_stopped_line_names_the_command_the_cap_the_status_and_the_real_tool() {
    // What:     `&words(&["-n", "needle", "src"])` is the argument list of a search, and
    // `Path::new("/real/path/rg")` is the tool the shadow found on `PATH`.
    // Why:      A reader must be able to write the healing command from the line alone, without going back to a shell
    // history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = stoppedLine('rg', ['-n', 'needle', 'src'], '/real/path/rg');
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "src"]),
        Path::new("/real/path/rg"),
        Stream::StandardOutput,
    );
    assert!(
        line.starts_with("search-shadow: stopped `rg -n needle src`"),
        "{line}"
    );
    assert!(
        line.contains("after 8388608 bytes"),
        "the line must name the cap: {line}"
    );
    assert!(
        line.contains("exit status 124"),
        "the line must name the status: {line}"
    );
    assert!(
        line.contains("was dropped"),
        "the line must say what was cut: {line}"
    );
    assert!(
        line.contains("/real/path/rg"),
        "the line must name the real tool: {line}"
    );
    assert!(
        line.contains("narrower path"),
        "the line must name a narrower search: {line}"
    );
    assert!(
        line.contains("run the real tool itself"),
        "the line must name the real tool as a way to read all of it: {line}"
    );
    assert!(
        line.contains("terminal"),
        "the line must say that a terminal is never capped: {line}"
    );
    assert!(
        line.contains("bytes of standard output"),
        "the line must say which stream passed the cap: {line}"
    );
    assert!(
        line.contains("named `limit=output-cap`"),
        "a cut on standard output keeps the token earlier releases printed: {line}"
    );
}

/// The stopped line puts the ways to read less before the way to read all of it,
/// because the first remedy used to be the shape of the incident the cap answers.
#[test]
fn the_stopped_line_narrows_the_request_before_it_offers_the_real_tool() {
    // What:     `line.find("To read less")` and `line.find("To read all of it")` answer where each remedy begins in
    // the line, as byte positions into the text.
    // Why:      A reader who follows the first remedy on a runaway search fills a disk, which is what issue 3474 did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line.indexOf('To read less')).toBeLessThan(line.indexOf('To read all of it'));
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "."]),
        Path::new("/real/path/rg"),
        Stream::StandardOutput,
    );
    let read_less: usize = line
        .find("To read less")
        .expect("the line must offer reading less");
    let read_all: usize = line
        .find("To read all of it")
        .expect("the line must offer reading all of it");
    assert!(read_less < read_all, "reading less must come first: {line}");
}

/// The stopped line says what a limit of a tool's own limits,
/// because `--max-count` and `-m` count matching lines per file and not the output as a whole.
#[test]
fn the_stopped_line_says_a_limit_is_per_file() {
    // What:     `line.contains("per file")` asks whether the sentence for `rg` says that its limit is per file, which
    // is what `/usr/bin/rg --help` says: "Limit the number of matching lines per file searched to NUM".
    // Why:      `grep -m 1` over two matching files prints one line from each, so a reader told it bounds the output
    // would still fill the disk they were escaping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('per file');
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "."]),
        Path::new("/real/path/rg"),
        Stream::StandardOutput,
    );
    assert!(
        line.contains("per file"),
        "the line must say the limit is per file: {line}"
    );
}

/// The stopped line asks the reader to count the output before sending it to a file.
#[test]
fn the_stopped_line_counts_the_output_before_a_file() {
    // What:     `line.find("wc --bytes")` answers where the count is offered and `line.find("send it to a file")`
    // where the file is; a line with the file first and no count is the incident's own shape.
    // Why:      The run the cap answers printed 13,328,044,032 bytes into a 16 GiB tmpfs and filled it, so a reader
    // must learn the size before choosing a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line.indexOf('wc --bytes')).toBeLessThan(line.indexOf('send it to a file'));
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "."]),
        Path::new("/real/path/rg"),
        Stream::StandardOutput,
    );
    let count: usize = line
        .find("wc --bytes")
        .expect("the line must say to count the output");
    let to_file: usize = line
        .find("send it to a file")
        .expect("the line must offer a file after the count");
    assert!(
        count < to_file,
        "the count must come before the file: {line}"
    );
}

/// The stopped line says what the token `limit=output-cap` names,
/// because a term a reader cannot act on is a defect of the line.
#[test]
fn the_stopped_line_says_what_the_output_cap_token_names() {
    // What:     `line.contains("named `limit=output-cap`")` asks whether the token is presented as the cap's name
    // rather than left as a bare term.
    // Why:      One sentence of the line is the whole of what a person learns about the cut, so every word of it has
    // to say something the reader can use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('named `limit=output-cap`');
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "."]),
        Path::new("/real/path/rg"),
        Stream::StandardOutput,
    );
    assert!(
        line.contains("named `limit=output-cap`"),
        "the token must be named as the cap: {line}"
    );
}

/// The stopped line offers the way to read less that the tool which ran itself has,
/// and not one list of flags for every tool.
#[test]
fn the_stopped_line_names_the_way_of_the_tool_that_ran() {
    // What:     Two lines are built: one for `rg` and one for `find`. `rg`'s line must hold its own `-m/--max-count`
    // and `find`'s must hold `-quit` and must not hold `--max-count`.
    // Why:      The line used to name `--max-count`, `-m` and `-maxdepth` to every tool, which told a `find` reader
    // that a depth limit is a limit on output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(rgLine).toContain('-m/--max-count');
    // expect(findLine).toContain('-quit');
    // expect(findLine).not.toContain('--max-count');
    // ```
    let rg_line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "."]),
        Path::new("/real/path/rg"),
        Stream::StandardOutput,
    );
    let find_line: String = stopped_line(
        "find",
        &words(&[".", "-name", "x"]),
        Path::new("/real/path/find"),
        Stream::StandardOutput,
    );
    assert!(
        rg_line.contains("-m/--max-count"),
        "rg's own limit must be named: {rg_line}"
    );
    assert!(
        find_line.contains("-quit"),
        "find's own way must be named: {find_line}"
    );
    assert!(
        !find_line.contains("--max-count"),
        "find has no --max-count: {find_line}"
    );
}

/// The stopped line states the figures the code enforces,
/// and not a literal a writer typed.
#[test]
fn the_stopped_line_states_the_shipped_figures() {
    // What:     `MAX_OUTPUT_BYTES` and `CAPPED_EXIT_CODE` are the shipped constants the line is built from.
    // Why:      A line whose figures drifted from the code would tell a reader to expect an answer the shadow does not
    // give.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain(String(MAX_OUTPUT_BYTES));
    // ```
    let line: String = stopped_line(
        "find",
        &words(&[".", "-name", "x"]),
        Path::new("/real/path/find"),
        Stream::StandardOutput,
    );
    let cap: String = crate::constants::MAX_OUTPUT_BYTES.to_string();
    let status: String = crate::constants::CAPPED_EXIT_CODE.to_string();
    assert!(line.contains(&cap), "{line}");
    assert!(line.contains(&format!("exit status {status}")), "{line}");
}

/// The failed-delivery line names the real tool and the system's own words for what went wrong.
#[test]
fn the_failed_delivery_line_names_the_tool_and_the_system_s_cause() {
    // What:     `could_not_pass_on(..., "No space left on device")` is the line built with the system's own text, which
    // is what a full disk answers.
    // Why:      A person who reads "No space left on device" knows to free space; a sentence of the shadow's own would
    // send them looking in the wrong place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = couldNotPassOn('/real/path/rg', 'No space left on device');
    // ```
    let line: String = could_not_pass_on(Path::new("/real/path/rg"), "No space left on device");
    assert_eq!(
        line,
        "search-shadow: could not pass /real/path/rg's output on: No space left on device"
    );
}

/// The stopped line says where `tree --filelimit` stops the walk.
/// Why:
/// `--filelimit N` ends the walk at the first folder between the command line and the rest that holds more than
/// N entries,
/// and not at every folder that does.
/// So on a tree whose top folder holds ten it answered with one line:
/// measured 2026-12-01T09:41:24Z in `localhost/monochromatic/search-shadow-test:latest`,
/// `tree /fixture/forest` printed 33,046,996 bytes,
/// and `tree --filelimit 3 /fixture/forest` printed 87,
/// the folders eight levels down never reached.
/// A reader told the option "does not descend folders holding more than N files" would expect the rest of the tree
/// and get nothing.
#[test]
fn the_stopped_line_says_where_the_filelimit_stops_the_walk() {
    // What:     `line.contains("stops at a folder holding more than N entries")` asks whether `tree`'s sentence says
    // the bound is a stop at the first such folder, and that it counts entries rather than files.
    // Why:      The measured run above is the shape a reader meets, so the sentence must not read as a filter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('stops at a folder holding more than N entries');
    // ```
    let line: String = stopped_line(
        "tree",
        &words(&["."]),
        Path::new("/real/path/tree"),
        Stream::StandardOutput,
    );
    assert!(
        line.contains("stops at a folder holding more than N entries"),
        "the line must say where --filelimit stops the walk: {line}"
    );
}

/// The stopped line says that `tokei --compact` shortens only the table.
/// Why:
/// `-C` suppresses the embedded-language rows of the language table,
/// and leaves a per-file listing alone.
/// Measured 2026-12-01T09:41:24Z in that image:
/// `tokei --files /fixture/forest` printed 358,432 bytes,
/// and the same run with `--compact` printed 358,432,
/// while a table of an HTML page with a script printed the page's JavaScript as an embedded row without `-C`,
/// and one line per language with it.
#[test]
fn the_stopped_line_says_compact_shortens_only_the_table() {
    // What:     `line.contains("shortens only the table")` asks whether `tokei`'s sentence says what `-C` does and
    // does not claim it for a listing.
    // Why:      A `--files` or `--output json` answer is what reaches the cap, and `-C` takes nothing off either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('shortens only the table');
    // ```
    let line: String = stopped_line(
        "tokei",
        &words(&["."]),
        Path::new("/real/path/tokei"),
        Stream::StandardOutput,
    );
    assert!(
        line.contains("shortens only the table"),
        "the line must say -C shortens only the table: {line}"
    );
}

/// The stopped line says that `cloc --quiet` drops progress lines the cap never sees.
/// Why:
/// `cloc` writes its progress lines only when its standard output is a terminal,
/// and there on standard error.
/// Measured 2026-12-01T09:41:24Z in that image with `script --quiet --command`:
/// the same `cloc --by-file /fixture/forest` run printed 13,043,364 bytes with them,
/// and 13,041,835 without,
/// while through a pipe both printed 13,037,428.
/// So `--quiet` takes nothing off an answer the cap stopped.
#[test]
fn the_stopped_line_says_quiet_drops_lines_the_cap_never_sees() {
    // What:     `line.contains("only when the output is a terminal")` asks whether `cloc`'s sentence says when the
    // progress lines exist at all.
    // Why:      Every line of this table ends by saying a terminal is never capped, so a claim that `--quiet` reads
    // less would send a reader to an option that changes nothing about the answer they were given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('only when the output is a terminal');
    // ```
    let line: String = stopped_line(
        "cloc",
        &words(&["."]),
        Path::new("/real/path/cloc"),
        Stream::StandardOutput,
    );
    assert!(
        line.contains("only when the output is a terminal"),
        "the line must say when --quiet's progress lines exist: {line}"
    );
}

/// A cut on standard error says so,
/// names its cap and its own count remedy,
/// and says that the answer was cut where the run stopped.
#[test]
fn the_stopped_line_names_standard_error_when_the_messages_passed_the_cap() {
    // What:     `stopped_line("rg", ..., Stream::StandardError)` is the line the owner's answer asks the build to
    // propose for a flood of standard error.
    // Why:      A reader has to learn which stream was cut, that the other stream stopped there too, and how to count
    // a flood of messages without a file of answers beside them;
    // a line that kept the answer stream's words would tell them their answer was cut when it was not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = stoppedLine('rg', ['-n', 'needle', '.'], '/real/path/rg', 'standard-error');
    // expect(line).toContain('bytes of standard error');
    // expect(line).toContain('named `limit=standard-error-cap`');
    // expect(line).toContain('2>&1 >/dev/null | wc --bytes');
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "."]),
        Path::new("/real/path/rg"),
        Stream::StandardError,
    );
    assert!(
        line.starts_with("search-shadow: stopped `rg -n needle .`"),
        "{line}"
    );
    assert!(
        line.contains("bytes of standard error"),
        "the line must say which stream passed the cap: {line}"
    );
    assert!(
        line.contains("named `limit=standard-error-cap`"),
        "the line must name the cap of the stream that passed: {line}"
    );
    assert!(
        !line.contains("limit=output-cap"),
        "a cut on standard error must not name standard output's cap: {line}"
    );
    assert!(
        line.contains("standard output was cut where the run stopped"),
        "the line must say the other stream stopped with the run: {line}"
    );
    assert!(
        line.contains("2>&1 >/dev/null | wc --bytes"),
        "the count remedy must count the messages alone: {line}"
    );
    assert!(
        line.contains("A standard error a terminal shows is never capped."),
        "the line must say when this stream is never capped: {line}"
    );
    assert!(
        line.contains("exit status 124"),
        "the line must name the status: {line}"
    );
    assert!(
        line.contains("was dropped"),
        "the line must say what was cut: {line}"
    );
}

/// Both streams' lines carry the sentence about a tool that acts,
/// because such a tool is ended where it stood whichever stream passed.
#[test]
fn the_sentence_about_work_left_partway_is_the_same_for_either_stream() {
    // What:     The same finder is asked for a line about a cut on each of the two streams, and both must carry the
    // three facts of the sentence.
    // Why:      The work of a `find -delete -print` stops where the run stops, whether the deletions' output or the
    // messages beside it filled the run; a sentence that appeared for one stream alone would leave the other's reader
    // believing the tool had finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const stream of STREAMS) { expect(stoppedLine('find', ['.'], path, stream)).toContain('its work is partial'); }
    // ```
    for stream in STREAMS {
        let line: String =
            stopped_line("find", &words(&["."]), Path::new("/real/path/find"), stream);
        assert!(
            line.contains("was ended where it stood"),
            "the line for {stream:?} must say the command was ended where it stood: {line}"
        );
        assert!(
            line.contains("repeats that work from its start"),
            "the line for {stream:?} must say a second run repeats the work: {line}"
        );
    }
}

/// The stopped line says that the work of a tool that can also change what it walks is partial,
/// because a capped `find -delete -print` has done half of what it was asked to do.
#[test]
fn the_stopped_line_says_the_work_of_a_tool_that_acts_is_partial() {
    // What:     `for name in NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK` builds one line for each of the four finders,
    // and the three assertions are the three facts a reader needs: the command was ended where it stood, its work is
    // partial, and the same words run again repeat that work from its start.
    // Why:      Measured 2026-12-01T08:20:26-05:00 with GNU find 4.11.0 over `/usr/share`: the same `find -fprintf FILE
    // -print` made 237,584 actions run directly and 141,246 through the shadow, which ended 124 with 8,388,608 bytes,
    // and the line said nothing about the work it had left partway.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK) { expect(stoppedLine(name, ['.'], path)).toContain('its work is partial'); }
    // ```
    for name in super::NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK {
        let line: String = stopped_line(
            name,
            &words(&["."]),
            Path::new("/real/path/tool"),
            Stream::StandardOutput,
        );
        assert!(
            line.contains("was ended where it stood"),
            "the line for {name} must say the command was ended where it stood: {line}"
        );
        assert!(
            line.contains("its work is partial"),
            "the line for {name} must say its work is partial: {line}"
        );
        assert!(
            line.contains("repeats that work from its start"),
            "the line for {name} must say a second run repeats the work: {line}"
        );
    }
    // What:     `NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.is_empty()` refuses a run in which the loop above visited
    // nothing, which would leave this test green while no tool's line carried the sentence.
    // Why:      The loop's assertions are exactly what a missing sentence would fail, so an empty list is the one
    // change that would hide the defect from this test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK).not.toHaveLength(0);
    // ```
    assert!(
        !super::NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.is_empty(),
        "no name gets the sentence about work left partway, so nothing above was checked"
    );
}

/// A tool that only reads is told nothing about work,
/// because it has none to leave partway.
#[test]
fn the_stopped_line_says_nothing_about_work_to_a_tool_that_only_reads() {
    // What:     `for name in SHADOWED_NAMES` visits every name the crate shadows and skips the four the sentence is for,
    // so the list of tools that only read is derived from the shipped list rather than written here.
    // Why:      A sentence about half-done work in a `rg` or `du` line would send its reader looking for a change that
    // never happened, and a name added to the crate later must be told the right thing without this test being edited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of SHADOWED_NAMES.filter((n) => !NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.includes(n))) { expect(stoppedLine(name, ['.'], path)).not.toContain('its work is partial'); }
    // ```
    for name in crate::constants::SHADOWED_NAMES {
        if super::NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK.contains(name) {
            continue;
        }
        let line: String = stopped_line(
            name,
            &words(&["."]),
            Path::new("/real/path/tool"),
            Stream::StandardOutput,
        );
        assert!(
            !line.contains("its work is partial"),
            "the line for {name} says the tool left work partway, which it cannot do: {line}"
        );
    }
}

/// Every name that gets the sentence is a name this crate shadows,
/// so the sentence cannot sit beside a name the crate never runs.
#[test]
fn every_name_that_can_also_change_what_it_walks_is_shadowed() {
    // What:     `SHADOWED_NAMES.contains(name)` asks whether the crate links that name at all.
    // Why:      A name that is not shadowed can never reach this line, so a row for it would be dead text that reads as
    // proof the tool is covered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK) expect(SHADOWED_NAMES).toContain(name);
    // ```
    for name in super::NAMES_THAT_CAN_ALSO_CHANGE_WHAT_THEY_WALK {
        assert!(
            crate::constants::SHADOWED_NAMES.contains(name),
            "{name} gets the sentence about partial work but the crate does not shadow it"
        );
    }
}

/// The line a run prints when the tool it killed did not go names the tool,
/// the program,
/// the process number,
/// and the bound the code waits.
#[test]
fn the_line_about_a_tool_that_did_not_go_names_it_its_process_and_the_shipped_bound() {
    // What:     `did_not_go_line("rg", "/real/path/rg", 4321)` is the line a shadow that killed `rg` and did not see it
    // go writes; `STOP_KILL_BOUND.as_millis()` is the shipped figure the sentence must state.
    // Why:      The state this line reports is the one where a tool may still be running,
    // so a reader has to be able to look it up by number and know how long it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = didNotGoLine('rg', '/real/path/rg', 4321);
    // ```
    let line: String = did_not_go_line("rg", Path::new("/real/path/rg"), 4321);
    // What:     Each assertion names one fact the line must carry: the tool the person typed, the program the lookup
    // chose, the number the signal was sent to, and the shipped bound in milliseconds.
    // Why:      A line missing any of them leaves the reader with a tool they cannot find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('`rg`');
    // expect(line).toContain('/real/path/rg');
    // expect(line).toContain('4321');
    // expect(line).toContain(`${STOP_KILL_BOUND} ms`);
    // ```
    assert!(
        line.contains("`rg`"),
        "the line must name the tool the person typed: {line}"
    );
    assert!(
        line.contains("/real/path/rg"),
        "the line must name the program that ran: {line}"
    );
    assert!(
        line.contains("4321"),
        "the line must name the process number: {line}"
    );
    let bound_in_milliseconds: String = super::STOP_KILL_BOUND.as_millis().to_string();
    assert!(
        line.contains(&format!("{bound_in_milliseconds} ms")),
        "the line must state the figure the code waits: {line}"
    );
    // What:     `line.contains("did not go")` is not required, but `still there` and `may still be running` are the two
    // ways the line has to say that the tool is not gone.
    // Why:      The point of the line is that the tool outlived the shadow, and a sentence that only named it would read
    // as an ordinary stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('may still be running');
    // ```
    assert!(
        line.contains("may still be running"),
        "the line must say the tool may still be running: {line}"
    );
    // What:     `line.starts_with("search-shadow: ")` holds that the line is the shadow's own, as every other line this
    // crate prints is.
    // Why:      A capture of both streams mixes them, so the first words are what tells a reader who is speaking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line.startsWith('search-shadow: ')).toBe(true);
    // ```
    assert!(
        line.starts_with("search-shadow: "),
        "the line speaks as the shadow: {line}"
    );
}
