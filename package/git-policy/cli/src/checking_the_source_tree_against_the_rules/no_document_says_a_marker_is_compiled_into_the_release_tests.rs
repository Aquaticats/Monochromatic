//! What:
//!  The ban on a document of this crate saying a test-only marker is compiled into the release
//!  executable and armed by a variable,
//!  beside the pin of the places that say what the build does:
//!  the call that makes the step wait or end stands in the release executable,
//!  and the read of the variable does not.
//! Why:
//!  A `CLI_GIT_TEST_ONLY_*` variable can kill or stall the commit service,
//!  and a unit's `Environment=` line can set one,
//!  so a build the release ships reads none of them
//!  (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`):
//!  the Cargo feature decides what is compiled,
//!  never a check after the read,
//!  and `waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing in a build without it.
//!  A reader meets a module doc before the code,
//!  so a sentence saying the executable holds the armed wait describes a program the release does not ship.
//!  The round on issue 6814 corrected one such module doc and held the README to the walk's own verdict
//!  (`extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_other_file_systems_tests.rs`);
//!  it found the same half-truth in seven other places and left them to issue 6853,
//!  which this control holds from now on.
//! What its reading covers,
//!  and what it does not:
//!  every Rust source the build reaches,
//!  test-only ones included
//!  (`crate::checking_the_source_tree_against_the_rules::source_scan_tests::classified_sources`),
//!  less this control's own file,
//!  which writes the wording as the needle it searches for
//!  and as the sentence it plants;
//!  the two release documents beside the crate,
//!  `README.md` and `SPEC.md`;
//!  and every file below `e2e/`.
//!  A sentence written in another document of this package is not read,
//!  and neither is the word-merge corpus:
//!  its files are stored source text whose merge results are held to this crate's own answer
//!  (`combining_two_versions_of_the_same_file/merging_text_by_line_and_by_word/word_merge.rs`),
//!  so correcting a sentence inside one changes what that control proves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const text of theTextsOfThisCrate()) expect(text).not.toContain(testsOnlyWording());
//! for (const [file, places] of thePlacesThatSayWhatTheBuildDoes) expect(countOf(file, theCallStands)).toBe(places);
//! ```

use std::path::{
    Path,
    PathBuf,
};

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    release_root,
    source_root,
    write_tree,
};

/// The wording that says a test-only wait is inside the release executable,
/// which no document of this crate writes but this control's own file:
/// what stands in the release executable is the call,
/// and the read of its variable does not.
const THE_OLD_WORDING: &str = "compiled into the release executable";

/// What a place that says what the build does says about the call:
/// it stands in the release executable.
const THE_CALL_STANDS: &str = "stands in the release executable";

/// What the same place says about the read:
/// the read of the variable does not stand there.
const THE_READ_IS_ABSENT: &str = "the read of the variable does not";

/// What:
///  The Rust sources that say what the build does with a test-only marker,
///  each with how many places of it say so,
///  as `/`-separated paths relative to `src`.
/// Why:
///  A place that goes back to the old wording fails here rather than in a reader's head,
///  and the count is what holds both entries of the phase-marker folder's own list,
///  where a control that only asked whether the file says it once would pass with one entry mended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePlacesThatSayWhatTheBuildDoes = [
///   ['names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_warm_request_control_window.rs', 1],
///   ['waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests.rs', 2],
///   ['waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/mod.rs', 2],
/// ];
/// ```
/// The runtime's build said the same thing until round 11 lifted its file out of this crate:
/// the sentence is the library's now,
/// and this list holds the places this crate builds.
const THE_SOURCES_THAT_SAY_IT: &[(&str, usize)] = &[
    (
        "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_warm_request_control_window.rs",
        1,
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests.rs",
        2,
    ),
    (
        "waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/mod.rs",
        2,
    ),
];

/// What:
///  The TypeScript fixture that says what a fault point of the service is,
///  named as a reader of the suite opens it,
///  and the one place in it that says what the build does.
/// Why:
///  The fixture hands a real service a test-only variable,
///  so its comment is where a reader of the suite learns what the executable holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theServiceLaunchFixture = 'e2e/service-launch-fixture.ts';
/// ```
const THE_TYPESCRIPT_FIXTURE: &str = "e2e/service-launch-fixture.ts";

/// The one file that writes the wording this control bans,
/// with why:
/// this control's own source holds the phrase as the needle it searches for
/// and as the sentence its fixture plants,
/// so a reading that covers every source would find itself.
const THE_FILE_THAT_WRITES_THE_NEEDLE: &str = "checking_the_source_tree_against_the_rules/no_document_says_a_marker_is_compiled_into_the_release_tests.rs";

/// What:
///  The line numbers of `text` that write `wording`,
///  counted from one.
/// Why:
///  A message that names the line is what a reader mends;
///  a bare "found" makes them search the file for the phrase the message already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesHolding(text: string, wording: string): number[] {
///   return text.split('\n').flatMap((line, index) => (line.includes(wording) ? [index + 1] : []));
/// }
/// ```
fn lines_holding(
    text: &str,
    wording: &str,
) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        // What:     `contains` answers whether this line holds the wording anywhere inside it.
        // Why:      A sentence may wrap at any column, and the wording is what is asked about, not the line's layout.
        if line.contains(wording) {
            // What:     `index + 1` is the line's number in a file, where `enumerate` counts from zero.
            // Why:      Every message of this crate names a line as an editor does.
            found.push(index + 1);
        }
    }
    return found;
}

/// What:
///  How many times `text` writes `wording`,
///  counting the occurrences inside one line as separate.
/// Why:
///  The pin asks how many places of a file say what the build does,
///  and two entries of a module list are two places even when they sit in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timesWritten(text: string, wording: string): number { return text.split(wording).length - 1; }
/// ```
fn times_written(
    text: &str,
    wording: &str,
) -> usize {
    return text.matches(wording).count();
}

/// What:
///  The `path:line` of every Rust source of a tree that writes the old wording,
///  each file read one at a time.
/// Why:
///  A tree's sources are listed by the shared walk rather than by a `read_dir` recursion of this control's own,
///  so a module directory added later is covered the day it lands,
///  and one file's text is held at a time,
///  which keeps the reading small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsInASourceTree(root: string, roots: CrateRoot[]): string[]
/// ```
fn findings_in_a_source_tree(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<String>, String> {
    let sources: Vec<SourceFile> = classified_sources(root, roots)?;
    let mut found: Vec<String> = Vec::new();
    for file in &sources {
        if file.path == THE_FILE_THAT_WRITES_THE_NEEDLE {
            continue;
        }
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", file.path))?;
        for number in lines_holding(text.as_str(), THE_OLD_WORDING) {
            found.push(format!("{}:{number}", file.path));
        }
    }
    return Ok(found);
}

/// What:
///  The `name:line` of every line of `text` that writes the old wording,
///  where `name` is how a reader of this crate finds the file.
/// Why:
///  The two release documents and the TypeScript fixtures are read whole rather than through the walk of the
///  crate's sources,
///  so their findings are named the way a person opens them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsInAText(name: string, text: string): string[]
/// ```
fn findings_in_a_text(
    name: &str,
    text: &str,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for number in lines_holding(text, THE_OLD_WORDING) {
        found.push(format!("{name}:{number}"));
    }
    return found;
}

/// What:
///  Every file below `folder`,
///  each listed once,
///  with no symbolic link followed and no folder entered twice.
/// Why:
///  The ban covers the TypeScript scripts of `e2e/`,
///  and a script added there must be read the day it lands;
///  the folder holds no symbolic link (measured 2026-12-01:
///  `find e2e -type l` printed none),
///  so a plain descent reads each file once.
/// A loop walks the stack of folders rather than a recursive call,
///  because a deep tree would otherwise hold one frame per folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesBelow(folder: string): string[] {
///   const found: string[] = []; const pending = [folder];
///   while (pending.length > 0) {
///     for (const entry of readdirSync(pending.pop()!, { withFileTypes: true })) {
///       const path = join(folder, entry.name);
///       if (entry.isDirectory()) pending.push(path);
///       else if (entry.isFile()) found.push(path);
///     }
///   }
///   return found;
/// }
/// ```
fn files_below(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    // What:     `vec![folder.to_path_buf()]` is the stack of folders still to read, holding the one this call was given.
    // Why:      `to_path_buf` copies the borrowed path into an owned one, so the stack may outlive the argument.
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    // What:     `while let Some(current) = pending.pop()` takes the last folder off the stack and runs the body while one is there.
    // Why:      A folder read from a stack is read once, and no call of this function waits for another one to return.
    while let Some(current) = pending.pop() {
        // What:     `entries` is the folder's own list, read one entry at a time as the loop asks for the next.
        // Why:      A loop over it reads each entry once even when the folder is long.
        let entries: std::fs::ReadDir =
            std::fs::read_dir(current.as_path()).expect("a folder this crate ships");
        for entry in entries {
            // What:     `expect` takes the `DirEntry` out of the `Result` a failed read answers,
            //           and fails this control with the words it is given when the read failed.
            // Why:      An entry that cannot be read leaves this control's reading incomplete, which is a failure and not a skip.
            let read: std::fs::DirEntry = entry.expect("an entry of a folder this crate ships");
            // What:     `file_type()` asks the entry itself what it is, without following a link.
            // Why:      A link that names a folder above this one would otherwise be entered again, once per link.
            let kind: std::fs::FileType = read
                .file_type()
                .expect("the type of an entry this crate ships");
            let path: PathBuf = read.path();
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            if kind.is_file() {
                found.push(path);
            }
        }
    }
    return found;
}

/// What:
///  The folder this crate's own manifest sits in,
///  which is where `e2e/`,
///  `README.md` and `SPEC.md` are,
///  read from `CARGO_MANIFEST_DIR` when the control compiles.
/// Why:
///  A document beside the crate is named once,
///  from the folder the crate is built from,
///  so a finding reads a path a person can open rather than a place on the machine the control ran on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateRoot(): string { return manifestDir; }
/// ```
fn crate_root() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// What:
///  The `e2e/` folder beside this crate's sources.
/// Why:
///  The end-to-end suite's own scripts and its `README.md` say what an instrument of the service is,
///  and one of the seven places this control holds was a comment of a script there;
///  a rented machine's snapshot carries the folder for this reading
///  (`bin/native-wrapper-snapshot.ts`,
///  the entry list of this crate),
///  so a tree that lost it fails here rather than passing quietly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEndToEndFolder(): string { return join(crateRoot(), 'e2e'); }
/// ```
fn the_end_to_end_folder() -> PathBuf {
    return crate_root().join("e2e");
}

/// What:
///  The `e2e/<path>:line` of every file below `e2e/` that writes the old wording.
/// Why:
///  One of the seven places was a TypeScript fixture's comment,
///  so the suite's own scripts are where the sentence could come back next,
///  and its `README.md` describes the same instruments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsInTheFilesBelowTheEndToEndFolder(): string[]
/// ```
fn findings_in_the_files_below_the_end_to_end_folder() -> Vec<String> {
    let folder: PathBuf = the_end_to_end_folder();
    let mut found: Vec<String> = Vec::new();
    for path in files_below(folder.as_path()) {
        let text: String =
            std::fs::read_to_string(path.as_path()).expect("a file this crate ships");
        // What:     `strip_prefix` answers the path below `e2e/`, which is what a reader opens after the folder's name.
        // Why:      The finding must read `e2e/<path>:line`, never a place on the machine this control ran on.
        let below: &Path = path
            .strip_prefix(folder.as_path())
            .unwrap_or(path.as_path());
        let name: String = format!("e2e/{}", below.display());
        found.extend(findings_in_a_text(name.as_str(), text.as_str()));
    }
    return found;
}

/// What:
///  The findings of the ban over everything its reading covers:
///  the crate's sources,
///  the two release documents,
///  and the files below `e2e/`.
/// Why:
///  One question,
///  one list:
///  a control that reads part of the tree and another that reads the rest would pass a tree where the phrase came
///  back in the part neither read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findings(): string[] { return [...ofTheSources(), ...ofTheDocs(), ...ofTheFilesBelowE2e()]; }
/// ```
fn findings() -> Vec<String> {
    let mut found: Vec<String> =
        findings_in_a_source_tree(&source_root(), &real_roots()).expect("the crate's sources");
    let readme: &str = include_str!("../../README.md");
    found.extend(findings_in_a_text("README.md", readme));
    let spec: &str = include_str!("../../SPEC.md");
    found.extend(findings_in_a_text("SPEC.md", spec));
    found.extend(findings_in_the_files_below_the_end_to_end_folder());
    return found;
}

/// No document of this crate says a test-only marker is compiled into the release executable.
/// What stands in the release executable is the call that makes the step wait or end,
/// and the read of the variable does not.
#[test]
fn no_document_says_a_marker_is_compiled_into_the_release_executable() {
    let found: Vec<String> = findings();
    assert!(
        found.is_empty(),
        "these lines say a test-only marker is compiled into the release executable, and the build does no such \
         thing: the call stands in the release executable and the read of the variable does not \
         (`waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing without the `test-only-switches` feature):\n{}",
        found.join("\n")
    );
}

/// What:
///  Every place that says what the build does says both halves of it:
///  the call stands in the release executable,
///  and the read of the variable does not.
/// Why:
///  The old wording is half of the same mistake,
///  so a place mended to say only where the call stands would leave a reader thinking a variable still arms it;
///  a place that returns to the old wording fails the ban above as well,
///  and this control is what names the place that lost its sentence instead of the wording it regained.
#[test]
fn every_place_that_says_what_the_build_does_says_both_halves_of_it() {
    let root: PathBuf = source_root();
    let mut quiet: Vec<String> = Vec::new();
    for (file, places) in THE_SOURCES_THAT_SAY_IT {
        let text: String = match std::fs::read_to_string(root.join(*file)) {
            Ok(held) => held,
            Err(error) => panic!("cannot read {file}: {error}"),
        };
        let stands: usize = times_written(text.as_str(), THE_CALL_STANDS);
        let read_absent: usize = times_written(text.as_str(), THE_READ_IS_ABSENT);
        if stands == *places && read_absent == *places {
            continue;
        }
        quiet.push(format!(
            "{file}: {stands} of {THE_CALL_STANDS:?} and {read_absent} of {THE_READ_IS_ABSENT:?}, where its own \
             places that say what the build does are {places}"
        ));
    }
    // What:     the fixture's own text, read when the control runs rather than pasted into the test binary when it
    //           compiled, because `e2e/` is this crate's snapshot entry rather than a folder below the sources.
    // Why:      A control that read nothing would pass, so a tree without the fixture fails here and names the path
    //           it looked for.
    let fixture_path: PathBuf = crate_root().join(THE_TYPESCRIPT_FIXTURE);
    let fixture_text: String = match std::fs::read_to_string(fixture_path.as_path()) {
        Ok(held) => held,
        Err(error) => panic!("cannot read {}: {error}", fixture_path.display()),
    };
    let stands: usize = times_written(fixture_text.as_str(), THE_CALL_STANDS);
    let read_absent: usize = times_written(fixture_text.as_str(), THE_READ_IS_ABSENT);
    if stands != 1 || read_absent != 1 {
        quiet.push(format!(
            "{THE_TYPESCRIPT_FIXTURE}: {stands} of {THE_CALL_STANDS:?} and {read_absent} of \
             {THE_READ_IS_ABSENT:?}, where its own place that says what the build does is one"
        ));
    }
    assert!(
        quiet.is_empty(),
        "these places do not say both halves of what the build does:\n{}",
        quiet.join("\n")
    );
}

/// What:
///  The list of places and the one excuse still name files this crate builds,
///  and the excused file still writes the wording it is excused for.
/// Why:
///  A place that moves leaves this control's list naming nothing while both controls above pass,
///  and an excuse whose reason is gone hides the file it covers from every later tree.
#[test]
fn the_places_and_the_excuse_name_sources_this_crate_builds() {
    let sources: Vec<SourceFile> =
        classified_sources(&source_root(), &real_roots()).expect("the crate's sources");
    let mut quiet: Vec<String> = Vec::new();
    for (file, _places) in THE_SOURCES_THAT_SAY_IT {
        if !sources.iter().any(|source| return source.path == *file) {
            quiet.push(format!("{file} is no source of this crate"));
        }
    }
    let excused: bool = sources
        .iter()
        .any(|source| return source.path == THE_FILE_THAT_WRITES_THE_NEEDLE);
    if !excused {
        quiet.push(format!(
            "{THE_FILE_THAT_WRITES_THE_NEEDLE} is no source of this crate, so its excuse covers nothing"
        ));
    }
    // What:     the excused file's own text, or nothing where it could not be read at all.
    // Why:      Both a file that is gone and a file that stopped writing the wording are one stale entry here.
    let own: String =
        match std::fs::read_to_string(source_root().join(THE_FILE_THAT_WRITES_THE_NEEDLE)) {
            Ok(held) => held,
            Err(error) => format!("this control's own source could not be read: {error}"),
        };
    if !own.contains(THE_OLD_WORDING) {
        quiet.push(format!(
            "{THE_FILE_THAT_WRITES_THE_NEEDLE} writes no {THE_OLD_WORDING:?}, so its excuse is stale"
        ));
    }
    assert!(
        quiet.is_empty(),
        "these entries name no source of this crate, or excuse a file that writes nothing:\n{}",
        quiet.join("\n")
    );
}

/// What:
///  The ban fires on a sentence it exists for,
///  in a tree of two files.
/// Why:
///  A scan that stopped reading would pass every tree,
///  so the control plants the wording where it belongs and reads the line it lands on.
#[test]
fn the_scan_finds_a_planted_sentence() {
    let root: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-marker-compiled-in");
    write_tree(
        root.as_path(),
        &[
            ("lib.rs", "pub mod markers;\n"),
            (
                "markers.rs",
                "/// Test-only transaction phase markers,\n\
                 /// compiled into the release executable and armed by a variable.\n\
                 pub const MARKER: &str = \"CLI_GIT_TEST_ONLY_MARKER\";\n",
            ),
        ],
    );
    let found: Vec<String> = findings_in_a_source_tree(root.as_path(), &[release_root("lib.rs")])
        .expect("the fixture sources");
    assert_eq!(
        found,
        vec![String::from("markers.rs:2")],
        "the planted sentence was not found on its own line, or the file the scan excuses was read"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
