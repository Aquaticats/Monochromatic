//! What:
//! The one part of the stopped line that differs by tool:
//! what each of the seventeen shadowed tools itself offers to print less of a search.
//! Why:
//! The line used to name `--max-count`,
//! `-m` and `-maxdepth` for every tool,
//! which told a `du`,
//! `tree` or `ncdu` reader nothing,
//! and presented two limits that are per file as the tool's own limit on how much it prints:
//! `grep -m 1` over two files that both match prints one line from each (`f1.txt:m`,
//! `f2.txt:m`).
//! So each sentence here is what that tool's own `--help` says about printing less,
//! and its comment names the help text it was read from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ways-to-read-less.ts
//! export const WAYS_TO_READ_LESS: ReadonlyMap<string, string> = new Map([...]);
//! export function waysToReadLess(name: string): string { ... }
//! ```

/// What:
/// `pub const WAYS_TO_READ_LESS: &[(&str, &str)]` lists each shadowed tool's name beside one sentence on how to make
/// it print less,
/// as a borrowed read-only slice of pairs
/// (its siblings a reader might expect are `Vec<(&str, &str)>`,
/// which can grow at run time and is not what a table of fixed rows needs,
/// and a `HashMap`,
/// which hashes each lookup and cannot be iterated in a written order).
/// Why:
/// The stopped line is the only place a reader learns the answer was cut,
/// so it must say what the tool that ran can do,
/// and a table keeps the seventeen answers in one place instead of a branch in the line builder.
/// Each row's comment names the help text the row was copied from,
/// and no row ends in a period,
/// because the line writes the one that closes the sentence it puts the row in.
/// A row that carried its own would print two,
/// which is what the first built line did
/// (`... prints one path per matching file.. To read all of it ...`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WAYS_TO_READ_LESS: ReadonlyArray<readonly [string, string]> = [
///   ['rg', '...'],
/// ];
/// ```
pub const WAYS_TO_READ_LESS: &[(&str, &str)] = &[
    // `/usr/bin/rg --help`, "Limit the number of matching lines per file searched to NUM" and "Print only the paths
    // with at least one match and suppress match contents".
    (
        "rg",
        "`-g/--glob GLOB` searches fewer files, `-m/--max-count NUM` limits the matching lines per file searched, \
`-M/--max-columns NUM` shortens long lines, and `-l/--files-with-matches` prints one path per matching file",
    ),
    // `/usr/bin/grep --help`, "search only files that match GLOB", "stop after NUM selected lines" and "print only
    // names of FILEs with selected lines".
    (
        "grep",
        "`--include=GLOB` searches fewer files, `-m/--max-count=NUM` stops after NUM selected lines in each file, and \
`-l/--files-with-matches` prints one path per matching file",
    ),
    // `egrep` and `fgrep` on this machine are the script `/usr/bin/egrep`, which runs `grep -E` (and `-F`), and their
    // own `--help` is that same text:
    // `/bin/sh: exec: grep -E ...`, so they take every option `grep` does.
    (
        "egrep",
        "as `grep`, which `egrep` runs with `-E`: `--include=GLOB` searches fewer files, `-m/--max-count=NUM` stops \
after NUM selected lines in each file, and `-l/--files-with-matches` prints one path per matching file",
    ),
    (
        "fgrep",
        "as `grep`, which `fgrep` runs with `-F`: `--include=GLOB` searches fewer files, `-m/--max-count=NUM` stops \
after NUM selected lines in each file, and `-l/--files-with-matches` prints one path per matching file",
    ),
    // `ugrep --help` in `localhost/monochromatic/search-shadow-test:latest`, "stop reading input upon MAX matches" and
    // "Restrict the number of files matched to NUM".
    (
        "ugrep",
        "`-m1` stops reading the input at the first match, `--max-files=NUM` limits the files searched, and \
`-l/--files-with-matches` prints one path per matching file",
    ),
    // `ug --help` in that image is the same text as `ugrep --help`, byte for byte.
    (
        "ug",
        "`-m1` stops reading the input at the first match, `--max-files=NUM` limits the files searched, and \
`-l/--files-with-matches` prints one path per matching file",
    ),
    // `ag --help` in that image, "Skip the rest of a file after NUM matches" and "Only print filenames that contain
    // matches".
    (
        "ag",
        "`-m1` skips the rest of each file after one match, and `-l` prints one path per matching file",
    ),
    // `ack --help` in that image, "Stop searching in each file after NUM matches", "Stop searching after one match of
    // any kind" and "Print filenames with at least one match".
    (
        "ack",
        "`-m1` stops searching each file after one match, `-1` stops after one match of any kind, and `-l` prints one \
path per matching file",
    ),
    // `/usr/bin/find --help` lists `-maxdepth LEVELS`, `-name PATTERN` and `-quit` among its options, tests and actions.
    (
        "find",
        "`-maxdepth LEVELS` descends fewer levels, `-name PATTERN` selects fewer files, and `-quit` ends the search at \
the first match",
    ),
    // `/usr/bin/fd --help`, "Limit the directory traversal to a given depth" and "Limit the number of search results to
    // 'count' and quit immediately".
    (
        "fd",
        "`-d/--max-depth DEPTH` descends fewer levels, and `--max-results COUNT` stops the search at COUNT paths",
    ),
    // `fdfind` is the Debian name of the same program, so its help is `fd`'s (the `Containerfile` says fdfind is
    // "expected to stay unlinked", and no host here has it).
    (
        "fdfind",
        "`-d/--max-depth DEPTH` descends fewer levels, and `--max-results COUNT` stops the search at COUNT paths",
    ),
    // `bfs --help` in that image, "Ignore files deeper/shallower than N" and "Quit after this action is evaluated N
    // times".
    (
        "bfs",
        "`-maxdepth N` ignores files deeper than N, and `-limit N` quits after N paths are printed",
    ),
    // `tree --help` in that image, "Descend only level directories deep" and "Do not descend dirs with more than #
    // files in them". Measured 2026-12-01T09:41:24Z on a fixture of ten chains of 900 folders: `--filelimit N` stops
    // at the first folder that holds more than N entries, so on a tree whose top folder holds ten it printed 87 bytes
    // of the 33,046,996-byte answer, and only a depth that keeps that folder out of the walk lets the rest through.
    (
        "tree",
        "`-L LEVEL` descends fewer levels, and `--filelimit N` stops at a folder holding more than N entries, which \
only a depth that leaves that folder out of the walk keeps from being the first one",
    ),
    // `/usr/bin/du --help`, "print the total for a directory (or file, with --all) only if it is N or fewer levels
    // below the command line argument" and "display only a total for each argument".
    (
        "du",
        "`-d/--max-depth=N` prints fewer totals, and `-s/--summarize` prints one total per argument",
    ),
    // `ncdu` 2.9.2's help in that image offers `-x`, `--exclude`, `-o FILE` and `-O FILE`, and nothing that limits
    // what it prints; its manual (`https://dev.yorhel.nl/ncdu/man`, fetched 2026-12-01) says of `-o`: "Export the
    // directory tree in JSON format to *file* instead of opening the browser interface. If *file* is '-', the data is
    // written to standard output", and says the same of `-O` for the binary format. Measured 2026-12-01T08:33:30-05:00
    // in that image, `ncdu -o -` over a fixture of 310,501 entries wrote 9,633,087 bytes directly and 8,388,608 through
    // the shadow, whose run ended 124 on a document its reader cannot parse. An export to a file keeps the bytes of
    // standard output at nothing, which is the only narrowing this row offers; a cut export is not an answer at all.
    (
        "ncdu",
        "`-o FILE` and `-O FILE` write the export to a file rather than to standard output, which is the only thing \
that narrows what is printed; an export this cap cut is not a valid export, and the whole of it is the real tool's, by \
the path this line names, with `-x` or `--exclude PATTERN` leaving entries out of the scan",
    ),
    // `tokei --help` in that image, "Ignore all files & directories matching the pattern", "Filters output by language
    // type" and "Do not print statistics about embedded languages". Measured 2026-12-01T09:41:24Z: `--exclude vendor`
    // printed 6,536,401 of a 26,158,303-byte JSON answer, and `--compact` printed one line per language where the same
    // table printed an embedded language under HTML, and left a `--files` listing at 358,432 bytes both times.
    (
        "tokei",
        "`-e/--exclude PATTERN` and `-t/--types LANG` count fewer files or languages in any output, and `-C/--compact` \
shortens only the table, by one line per language",
    ),
    // `cloc --help` in that image, "Exclude the given comma separated directories", "Do not count files having the
    // given file name extensions" and "Suppress all information messages, including errors, except for the final
    // report". Measured 2026-12-01T09:41:24Z: `--exclude-dir=vendor` printed 3,270,516 of a 13,037,428-byte answer,
    // and `--quiet` left both answers byte for byte the same, because the progress lines it drops are written only to
    // a terminal, and then on standard error.
    (
        "cloc",
        "`--exclude-dir=D1,D2` and `--exclude-ext=EXT` count fewer files, and `--quiet` drops the progress lines only \
when the output is a terminal, which the cap never sees",
    ),
];

/// What:
/// `pub fn ways_to_read_less(name: &str) -> &'static str` answers the sentence for the tool a stopped run named,
/// and one sentence that names no option for a name no row holds.
/// Why:
/// The line is built for whatever name the shadow was started under,
/// and a name this crate does not shadow still has to get a true sentence rather than an empty space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waysToReadLess(name: string): string {
///   return WAYS_TO_READ_LESS.find(([tool]) => tool === name)?.[1] ?? 'a narrower path, or its own options that limit the output (see its --help).';
/// }
/// ```
pub fn ways_to_read_less(name: &str) -> &'static str {
    // What:     `for (tool, ways) in WAYS_TO_READ_LESS` walks the table's rows in the order they were written,
    // putting each name in `tool` and its sentence in `ways`.
    // `(tool, ways)` is a pattern that takes the pair apart, and the trailing `&` on everything is how the table is
    // reached: `WAYS_TO_READ_LESS` is already a slice of pairs, so no `&` is written here.
    // Why:      Seventeen rows are cheaper to read than seventeen branches, and the first row that matches is the
    // answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [tool, ways] of WAYS_TO_READ_LESS) {
    // ```
    for (tool, ways) in WAYS_TO_READ_LESS {
        if *tool == name {
            // What:     `return ways;` hands back the borrowed sentence for this tool.
            // Why:      The caller needs the answer before it builds the line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ways;
            // ```
            return ways;
        }
    }

    // What:     `return` hands back the bare text: a borrowed `&'static str`, which is the same shape a row carries,
    // so the two answers are one type.
    // Why:      A shadow link made by hand for another tool still prints a line that says how to narrow a search
    // without inventing an option that tool may not have, and this crate asks for an explicit `return`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'a narrower path, or its own options that limit the output (see what its --help lists).';
    // ```
    return "a narrower path, or its own options that limit the output (see what its `--help` lists).";
}

/// The unit tests of the table and the lookup.
#[cfg(test)]
#[path = "ways_to_read_less_tests.rs"]
mod tests;

/// The tests that hold the four whole-tree readers' rows against runs of the real tools under the cap.
#[cfg(test)]
#[path = "ways_to_read_less_measured_tests.rs"]
mod measured_tests;
