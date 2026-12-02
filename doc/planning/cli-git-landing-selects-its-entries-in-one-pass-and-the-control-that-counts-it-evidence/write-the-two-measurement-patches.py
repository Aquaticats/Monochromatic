#!/usr/bin/env python3
"""What: write the measurement patches this round's timings were taken with.

Why: the crate compiles only on a rented machine, and the two builds must differ in the selection and in nothing else.
Each of the two arm patches turns the committed tree into a measurement build that prints one `SCRATCH-MEASURE` line
per landing on the service's standard error, with the entries the scan read, the names it asked about them, the
questions it asked and its own milliseconds. `measurement-per-name-search.patch` keeps the branch's selection;
`measurement-every-entry.patch` puts back the rule of every entry against every name, which is the control arm. Both
carry the same instrumentation, so a difference between the two builds is a difference of the selection alone:
`diff -u` of the two instrumented files after both patches are applied shows exactly that.

`measurement-ten-times-list.patch` adds a third thing, the same in either arm: the measurement-only control that
times the selection over a change list ten times the plain shapes' one, because the walk refuses a landing of such a
list before the scan.

How: `python3 write-the-two-measurement-patches.py --old-rule-commit <commit> --ten-times-test <file>` from the
repository top level, where `<file>` holds the measurement-only control's source.
The old rule's file is read from that commit with `git show`, so nothing here is typed twice.
Every file this writes is unapproved and non-final.
"""

import argparse
import difflib
import pathlib
import subprocess

# The path of the selection, whose file the two patches differ in.
SELECTION_PATH = "package/git-policy/cli/src/native/index/index_reset_selection.rs"
# The path of the reset, whose one call the print is wrapped around.
RESET_PATH = "package/git-policy/cli/src/native/index/index_reset.rs"
# The path of the selection's controls, which the ten-times list's measurement-only control is appended to.
TESTS_PATH = "package/git-policy/cli/src/native/index/index_reset_selection_tests.rs"

# The counter the committed file carries for the controls, from its first line to the end of the release no-op.
COUNTER_START = "#[cfg(test)]\nthread_local! {"
COUNTER_END = "#[cfg(not(test))]\nfn note_selection_question() {}"

# The call the print is wrapped around, which both arms carry unchanged.
CALL = "    paths.extend(selected_paths(index.entries.as_slice(), names));\n"
CALL_MEASURED = """    // What:
    //  The selection's own work, timed and counted for this round's measurement builds only.
    // Why:
    //  The build this line is in is never committed: the round reads the scan's milliseconds and its questions from
    //  one printed line per landing, and the release tree carries neither.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now(); const taken = selectedPaths(index.entries, names);
    // console.error(`SCRATCH-MEASURE entries=${index.entries.length} names=${names.length} scan_ms=${performance.now() - began} questions=${selectionQuestions()}`);
    // ```
    let measured_began: std::time::Instant = std::time::Instant::now();
    // The entries the change list takes, which the timed call answers.
    let measured_taken: Vec<Vec<u8>> = selected_paths(index.entries.as_slice(), names);
    // The one line this round's measurement script reads off the service's standard error.
    eprintln!(
        "SCRATCH-MEASURE entries={} names={} scan_ms={:.3} questions={}",
        index.entries.len(),
        names.len(),
        measured_began.elapsed().as_secs_f64() * 1000.0,
        crate::index_reset_selection::selection_questions(),
    );
    paths.extend(measured_taken);
"""

# The counter, in release builds, which the committed file counts only in a test build.
COUNTER_MEASURED = """/// What:
///  The questions this process's selections have asked,
///  counted with an atomic because the measurement build is no test build and the release tree counts nothing.
/// Why:
///  One printed line per landing reports how much work the selection did,
///  and the two builds this round measured differ in the selection and in nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let questions = 0; // one atomic counter for the whole process
/// ```
static SELECTION_QUESTIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// What:
///  The number of questions this process's selections have asked so far.
/// Why:
///  The print beside the selection reads it after the scan it timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectionQuestions(): number
/// ```
pub(crate) fn selection_questions() -> u64 {
    return SELECTION_QUESTIONS.load(std::sync::atomic::Ordering::Relaxed);
}

/// What:
///  Counts one question a name was asked about an entry's path.
/// Why:
///  The count is the measurement's answer to "how does the work grow", and a question is counted where it is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSelectionQuestion(): void { questions += 1; }
/// ```
fn note_selection_question() {
    SELECTION_QUESTIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}"""


def first_at_text(text):
    """The search's own function with its doc comment, as the committed selection file writes it.

    The control arm's file is the old rule's, which has no search of its own,
    and the reset of that arm imports `first_at` from this module all the same,
    so the search is put in the arm's file as it stands in the branch's.
    """
    signature = text.index("pub(crate) fn first_at(")
    doc_start = text.rindex("\n\n", 0, signature) + 2
    end = text.index("\n}\n", signature) + len("\n}\n")
    return text[doc_start:end]


def with_the_search(old_text, search):
    """The old rule's file with the search added before its controls' module declaration."""
    anchor = '\n#[cfg(test)]\n#[path = "index_reset_selection_tests.rs"]'
    at = old_text.index(anchor)
    return old_text[:at] + "\n" + search + old_text[at:]


def instrument_selection(text):
    """The selection file with a release counter, so the print can read how many questions the scan asked."""
    start = text.index(COUNTER_START)
    end = text.index(COUNTER_END) + len(COUNTER_END)
    return text[:start] + COUNTER_MEASURED + text[end:]


def instrument_reset(text):
    """The reset with the scan timed and one line printed for it."""
    if text.count(CALL) != 1:
        raise SystemExit("the call stands {} times, not once: {}".format(text.count(CALL), CALL))
    return text.replace(CALL, CALL_MEASURED)


def patch_of(path, before, after):
    """One unified diff a `git apply` takes, named by the repository's own paths."""
    return "".join(
        difflib.unified_diff(
            before.splitlines(keepends=True),
            after.splitlines(keepends=True),
            fromfile="a/" + path,
            tofile="b/" + path,
            n=3,
        )
    )


def supplied(path, commit):
    """A file's text as one commit holds it."""
    return subprocess.run(
        ["git", "show", "{}:{}".format(commit, path)],
        capture_output=True,
        check=True,
    ).stdout.decode("utf-8")


def main():
    """Write both patches, and say what each turns the committed tree into."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--old-rule-commit", required=True)
    parser.add_argument("--ten-times-test", required=True)
    parser.add_argument("--output", default=".")
    options = parser.parse_args()
    output = pathlib.Path(options.output)
    committed_selection = pathlib.Path(SELECTION_PATH).read_text()
    committed_reset = pathlib.Path(RESET_PATH).read_text()
    old_selection = supplied(SELECTION_PATH, options.old_rule_commit)
    one_pass = instrument_selection(committed_selection)
    # The old rule's file, with the search the reset of that arm imports and this file does not use.
    every_entry = instrument_selection(with_the_search(old_selection, first_at_text(committed_selection)))
    reset = instrument_reset(committed_reset)
    for name, selection in (
        ("measurement-per-name-search.patch", one_pass),
        ("measurement-every-entry.patch", every_entry),
    ):
        text = patch_of(RESET_PATH, committed_reset, reset) + patch_of(SELECTION_PATH, committed_selection, selection)
        (output / name).write_text(text)
        print("wrote {} ({} bytes)".format(output / name, len(text)))
    committed_tests = pathlib.Path(TESTS_PATH).read_text()
    with_ten_times = committed_tests + pathlib.Path(options.ten_times_test).read_text()
    text = patch_of(TESTS_PATH, committed_tests, with_ten_times)
    (output / "measurement-ten-times-list.patch").write_text(text)
    print("wrote {} ({} bytes)".format(output / "measurement-ten-times-list.patch", len(text)))


if __name__ == "__main__":
    main()
