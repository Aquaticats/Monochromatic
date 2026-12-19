//! What:
//! Unit tests of the ripgrep walk reader (`walk_reader.rs`) and the ripgrep refusals (`rg_refusal.rs`).
//! Why:
//! The parser reads another tool's argument grammar,
//! so each flag family needs a case that proves the boundary:
//! what is a wide walk,
//! what names a path and what only prints information.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // policy.unit.test.ts
//! describe('describeWalk', () => { ... });
//! ```

/// What:
/// Imports the functions and the record type under test from this crate.
/// Why:
/// The tests call them directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeWalk, refusalFor } from './policy.ts';
/// ```
use crate::policy::{
    WalkDescription,
    describe_walk,
    rg_refusal,
    rg_refusal_with_ripgrep_config,
};

/// Imports the record of ripgrep's configuration file the cases below hand the refusal.
use crate::rg_config::RipgrepConfig;

/// Imports the kind of standard input an invocation carries.
use crate::stdin_kind::StdinKind;

/// What:
/// `fn texts(items: &[&str]) -> Vec<String>` declares a helper turning a borrowed list of text slices into an
/// owned list of `String`s (the shape the policy functions take).
/// Why:
/// Test cases read better as short literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]): string[] => [...items];
/// ```
fn texts(items: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::new();
    for item in items {
        // `(*item).to_string()` reads through the reference and makes an owned copy of the text.
        owned.push((*item).to_string());
    }
    return owned;
}

/// What:
/// `fn walk(...) -> WalkDescription` declares a helper that describes a list of arguments.
/// Why:
/// Shortens every case below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walk = (items: string[]) => describeWalk(items);
/// ```
fn walk(items: &[&str]) -> WalkDescription {
    return describe_walk(&texts(items));
}

/// What:
/// `fn unbounded_rg(items: &[&str]) -> Option<String>` asks the policy about one unpiped invocation at a
/// repository root,
/// which is where the wide-walk refusal lives.
/// Why:
/// The unknown-word rule has to be read on both refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unboundedRg = (items: string[]) => rgRefusal('rg', items, false, true, 'none', '/repo');
/// ```
fn unbounded_rg(items: &[&str]) -> Option<String> {
    return rg_refusal("rg", &texts(items), false, true, StdinKind::None, "/repo");
}

/// What:
/// `fn piped_rg(items: &[&str]) -> Option<String>` declares a helper that asks the policy about one piped invocation
/// (standard input is a pipe,
/// the working directory is not a repository root).
/// Why:
/// Every case below differs only in the arguments,
/// and the lost-input risk does not depend on the directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pipedRg = (items: string[]) => rgRefusal('rg', texts(items), false, false, 'pipe', '/anywhere');
/// ```
fn piped_rg(items: &[&str]) -> Option<String> {
    return rg_refusal(
        "rg",
        &texts(items),
        false,
        false,
        StdinKind::Pipe,
        "/anywhere",
    );
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a plain search is not wide', () => { ... });
/// ```
#[test]
fn a_plain_search_is_not_wide_and_names_no_path() {
    // `assert_eq!(a, b)` stops the test with a message when `a != b` (a macro, hence `!`).
    assert_eq!(
        walk(&["foo"]),
        WalkDescription {
            widened: false,
            widened_parts: Vec::new(),
            informational: false,
            path_count: 0,
            short_replace: false,
            files_mode: false,
            stdin_marker_named: false,
            unknown_flag_seen: false,
            paths_from_a_flag: false,
        }
    );
}

/// The short `-r` is ripgrep's `--replace`.
/// It must be detected alone,
/// with an attached value and inside clusters.
#[test]
fn the_short_r_flag_is_detected_alone_attached_and_in_clusters() {
    assert!(walk(&["-r", "X", "foo"]).short_replace);
    assert!(walk(&["-rl", "foo"]).short_replace);
    assert!(walk(&["-ir", "X", "foo"]).short_replace);
    assert!(walk(&["-nr", "X", "foo"]).short_replace);
}

/// Things that look like `-r` but are not the flag must not be banned.
#[test]
fn lookalikes_of_the_short_r_flag_are_not_flags() {
    // The long form is explicit replacement and stays available.
    assert!(!walk(&["--replace", "X", "foo"]).short_replace);
    assert!(!walk(&["--replace=X", "foo"]).short_replace);
    // `r` as the value of `-g` (a glob), after `-e` (a pattern), or after `--` is not a flag.
    assert!(!walk(&["-gr", "foo"]).short_replace);
    assert!(!walk(&["-e", "-r"]).short_replace);
    assert!(!walk(&["foo", "--", "-r"]).short_replace);
    assert!(!walk(&["-i", "foo"]).short_replace);
}

/// The ban applies to rg only and has no escape hatch,
/// repository root or path condition.
#[test]
fn refuses_the_short_r_flag_for_rg_everywhere() {
    let message = rg_refusal(
        "rg",
        &texts(&["-rl", "foo"]),
        false,
        false,
        StdinKind::None,
        "/anywhere",
    );

    assert!(message.is_some());
    let text = message.unwrap_or_default();
    assert!(text.contains("refused"));
    assert!(text.contains("--replace"));
    assert!(text.contains("-l"));
    // The wide-walk escape hatch must not lift this ban, and a piped stdin must not either.
    assert!(
        rg_refusal(
            "rg",
            &texts(&["-r", "X", "foo"]),
            true,
            true,
            StdinKind::Pipe,
            "/repo"
        )
        .is_some()
    );
    // Other tools keep their own meaning of `-r` (grep's is "recursive").
    assert_eq!(
        rg_refusal(
            "grep",
            &texts(&["-rl", "foo"]),
            false,
            true,
            StdinKind::None,
            "/repo"
        ),
        None
    );
    // The explicit long form is not refused.
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["--replace", "X", "foo"]),
            false,
            false,
            StdinKind::None,
            "/repo"
        ),
        None
    );
}

/// The first positional is the pattern,
/// so only later ones are paths.
#[test]
fn the_first_positional_is_the_pattern_and_the_rest_are_paths() {
    assert_eq!(walk(&["foo", "src", "doc"]).path_count, 2);
}

/// Every flag family that widens the walk must be recognized.
#[test]
fn hidden_and_no_ignore_flags_widen_the_walk() {
    assert!(walk(&["--hidden", "foo"]).widened);
    assert!(walk(&["--no-ignore", "foo"]).widened);
    assert!(walk(&["--no-ignore-vcs", "foo"]).widened);
    assert!(walk(&["--unrestricted", "foo"]).widened);
    assert!(walk(&["-u", "foo"]).widened);
    assert!(walk(&["-uu", "foo"]).widened);
    assert!(walk(&["-.", "foo"]).widened);
    assert!(walk(&["-iu", "foo"]).widened);
}

/// A pattern given by `-e` or `-f` means every positional is a path.
#[test]
fn a_pattern_from_a_flag_makes_every_positional_a_path() {
    assert_eq!(walk(&["-e", "foo", "--hidden"]).path_count, 0);
    assert_eq!(walk(&["-e", "foo", "src"]).path_count, 1);
    assert_eq!(walk(&["--regexp=foo", "src", "doc"]).path_count, 2);
}

/// With `--files` there is no pattern,
/// so every positional is a path,
/// and the mode is recorded because it also means no input is read.
#[test]
fn files_mode_has_no_pattern() {
    assert!(walk(&["--files", "--hidden"]).files_mode);
    assert_eq!(walk(&["--files", "--hidden"]).path_count, 0);
    assert_eq!(walk(&["--files", "src"]).path_count, 1);
    assert!(!walk(&["foo"]).files_mode);
}

/// `-` is ripgrep's "read standard input" only where a path may stand;
/// as the pattern it names nothing.
#[test]
fn the_standard_input_marker_counts_only_where_a_path_may_stand() {
    assert!(walk(&["X", "-"]).stdin_marker_named);
    assert!(walk(&["X", "-", "extra/path"]).stdin_marker_named);
    assert!(walk(&["-e", "X", "-"]).stdin_marker_named);
    assert!(walk(&["--files", "-"]).stdin_marker_named);
    assert!(walk(&["X", "--", "-"]).stdin_marker_named);
    // The pattern position is not a path.
    assert!(!walk(&["-"]).stdin_marker_named);
    assert!(!walk(&["X"]).stdin_marker_named);
    assert!(!walk(&["X", "some/dir"]).stdin_marker_named);
}

/// `-` as the value of `-f` / `--file` / `--in` / `--in0` is ripgrep's standard input as well:
/// the patterns are read from the pipe there,
/// or the list of search paths is.
/// A piped search of that shape runs and prints its match,
/// so the pipe refusal must not fire.
#[test]
fn a_flag_value_of_dash_names_ripgreps_standard_input() {
    for arguments in [
        &["-f", "-", "a.txt"][..],
        &["--file=-", "a.txt"],
        &["--file", "-", "a.txt"],
        &["-f-", "a.txt"],
        &["--in", "-", "needle"],
        &["--in0", "-", "needle"],
        &["--in=-", "needle"],
        &["--in0=-", "needle"],
    ] {
        assert!(walk(arguments).stdin_marker_named, "{arguments:?}");
        assert_eq!(piped_rg(arguments), None, "{arguments:?} reads the pipe");
    }
    // The pattern file is a name on disk instead, so only the named path is left and the refusal still fires.
    assert!(!walk(&["-f", "patterns.txt", "a.txt"]).stdin_marker_named);
    assert!(piped_rg(&["-f", "patterns.txt", "a.txt"]).is_some());
    // A named pattern file and no path leaves ripgrep the pipe as the input it searches.
    assert_eq!(piped_rg(&["-f", "patterns.txt"]), None);
}

/// The value flags ripgrep 16's manual names and the shadow did not (`--max-bytes`,
/// `--glob-not`,
/// `-G`,
/// `--hostname-bin`,
/// `--in`,
/// `--in0`) each take a value,
/// so that value is not a search path and a piped search of that shape runs.
#[test]
fn a_value_flag_from_ripgreps_manual_does_not_name_a_search_path() {
    for arguments in [
        &["--max-bytes", "10000", "needle"][..],
        &["--max-bytes=10000", "needle"],
        &["--glob-not", "*.txt", "needle"],
        &["-G", "*.txt", "needle"],
        &["-G*.txt", "needle"],
        &["--hostname-bin", "/usr/bin/hostname", "needle"],
        &["--hostname-bin=/usr/bin/hostname", "needle"],
    ] {
        assert_eq!(walk(arguments).path_count, 0, "{arguments:?}");
    }
    // No search path and no piped pattern file: the pipe is the input, so the search runs.
    for arguments in [
        &["--max-bytes", "10000", "needle"][..],
        &["--glob-not", "*.txt", "needle"],
        &["-G", "*.txt", "needle"],
        &["--hostname-bin", "/usr/bin/hostname", "needle"],
    ] {
        assert_eq!(
            piped_rg(arguments),
            None,
            "{arguments:?} runs for the real ripgrep"
        );
    }
}

/// `--in` and `--in0` name a file that lists the search paths,
/// so search paths are named without a word of the command line naming one.
/// A pipe beside them is dropped exactly as a pipe beside a path is,
/// and a wide run beside them is bounded.
#[test]
fn a_path_list_in_a_file_names_the_search_paths_without_a_word() {
    for arguments in [
        &["--in", "paths.txt", "needle"][..],
        &["--in=paths.txt", "needle"],
        &["--in0", "paths.txt", "needle"],
        &["--in0=paths.txt", "needle"],
    ] {
        assert!(walk(arguments).paths_from_a_flag, "{arguments:?}");
        assert_eq!(walk(arguments).path_count, 0, "{arguments:?}");
        assert!(
            piped_rg(arguments).is_some(),
            "{arguments:?} searches the listed paths and drops the pipe"
        );
    }
    // The listed paths are a search path, so a hidden walk beside them is not the whole repository.
    assert_eq!(
        unbounded_rg(&["--hidden", "--in", "paths.txt", "needle"]),
        None
    );
    // `-` is the pipe itself instead of a file, so no path is named and the pipe is read.
    assert!(!walk(&["--in", "-", "needle"]).paths_from_a_flag);
    assert_eq!(piped_rg(&["--in", "-", "needle"]), None);
}

/// A hidden walk with a value flag in front of it read that flag's value as a search path and ran over
/// the whole repository (issue 6771).
/// It is refused exactly as `rg --hidden needle` is.
#[test]
fn refuses_a_hidden_walk_behind_a_value_flag() {
    for arguments in [
        &["--hidden", "--max-bytes", "100000", "needle"][..],
        &["--hidden", "--max-bytes=100000", "needle"],
        &["--hidden", "--glob-not", "*.nope", "needle"],
        &["--hidden", "-G", "*.nope", "needle"],
        &[
            "--no-ignore",
            "--hostname-bin",
            "/usr/bin/hostname",
            "needle",
        ],
    ] {
        let message = rg_refusal(
            "rg",
            &texts(arguments),
            false,
            true,
            StdinKind::None,
            "/repo",
        );

        assert!(
            message.is_some(),
            "{arguments:?} walks the whole repository and must be refused"
        );
    }
    // A named path still bounds the walk beside the value flag.
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["--hidden", "--max-bytes", "100000", "needle", "."]),
            false,
            true,
            StdinKind::None,
            "/repo"
        ),
        None
    );
}

/// A word the shadow cannot place is not grounds for refusing.
/// A flag ripgrep gains later may take the next word as its value,
/// so the count of search paths is a guess,
/// and a guess would refuse a search that works.
/// The cost of the rule is that such a command line gets no refusal either,
/// and the real ripgrep decides.
#[test]
fn a_flag_the_shadow_does_not_know_refuses_nothing() {
    // The value of an unknown flag is not counted as a path.
    assert!(walk(&["--a-flag-ripgrep-does-not-have", "VALUE", "PATTERN"]).unknown_flag_seen);
    assert_eq!(
        piped_rg(&["--a-flag-ripgrep-does-not-have", "VALUE", "PATTERN"]),
        None
    );
    // The same for a one-letter flag the shadow does not know.
    assert!(walk(&["-Q", "PATTERN", "a/path"]).unknown_flag_seen);
    assert_eq!(piped_rg(&["-Q", "PATTERN", "a/path"]), None);
    // The wide walk gets no refusal either, because the same guess would be needed.
    assert_eq!(
        unbounded_rg(&["--hidden", "--a-flag-ripgrep-does-not-have", "PATTERN"]),
        None
    );
    // The `-r` ban is not a guess, so an unknown word does not lift it.
    assert!(
        rg_refusal(
            "rg",
            &texts(&["-r", "X", "--a-flag-ripgrep-does-not-have", "PATTERN"]),
            false,
            false,
            StdinKind::None,
            "/anywhere"
        )
        .is_some()
    );
    // A word after `--` is a pattern or a path, never a flag.
    assert!(!walk(&["--", "--a-flag-ripgrep-does-not-have"]).unknown_flag_seen);
    // Every flag ripgrep's own manual names is known, so an ordinary command line is still read exactly.
    assert!(!walk(&["--hidden", "--no-heading", "-n", "needle"]).unknown_flag_seen);
    assert!(unbounded_rg(&["--hidden", "--no-heading", "-n", "needle"]).is_some());
}

/// A flag's value must not be mistaken for a path or a pattern.
#[test]
fn a_flags_value_is_not_a_positional() {
    assert_eq!(walk(&["--glob", "*.ts", "--hidden", "foo"]).path_count, 0);
    assert_eq!(walk(&["-g", "*.ts", "foo", "src"]).path_count, 1);
    assert_eq!(walk(&["--glob=*.ts", "foo"]).path_count, 0);
    assert_eq!(walk(&["-A3", "foo"]).path_count, 0);
    assert_eq!(walk(&["-A", "3", "foo", "src"]).path_count, 1);
}

/// Everything after `--` is positional,
/// even when it looks like a flag.
#[test]
fn everything_after_a_double_dash_is_positional() {
    let description = walk(&["--hidden", "--", "--odd-pattern", "src"]);
    assert!(description.widened);
    assert_eq!(description.path_count, 1);
}

/// Help,
/// version and list flags only print,
/// so they have nothing to refuse.
#[test]
fn information_flags_are_informational() {
    assert!(walk(&["--help"]).informational);
    assert!(walk(&["--version"]).informational);
    assert!(walk(&["-h"]).informational);
    assert!(walk(&["-V"]).informational);
    assert!(walk(&["--type-list"]).informational);
}

/// The refusal fires only for the exact combination:
/// rg,
/// wide,
/// no path,
/// repository root,
/// no piped input.
#[test]
fn refuses_a_wide_rg_walk_with_no_path_at_a_repository_root() {
    let message = rg_refusal(
        "rg",
        &texts(&["--hidden", "foo"]),
        false,
        true,
        StdinKind::None,
        "/repo",
    );

    // `message.is_some()` asks whether a refusal came back; `unwrap_or_default()` then takes the text out.
    assert!(message.is_some());
    let text = message.unwrap_or_default();
    assert!(text.contains("refused"));
    assert!(text.contains("/repo"));
    assert!(text.contains("SEARCH_SHADOW_ALLOW_WIDE"));
    assert!(text.contains("narrower path"));
}

/// What:
/// A flag of the `--ignore-file` source widens nothing when no rule file is named for that source to govern.
/// Why:
/// ripgrep adds only the files `--ignore-file` names (`hiargs.rs`:
/// `if !no_ignore_files { for path in ignore_file }`),
/// so `rg --no-ignore-files needle` walks exactly what `rg needle` walks and must not be refused,
/// while the same flag beside a named rule file does stop that file's rules and is refused.
/// The measurement behind both sentences is the table of `src/widening_flag_pair_tests.rs`:
/// its arm that names no rule file shows the flag changing no part of the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('widens nothing without a rule file', () => {
///   expect(rgRefusal('rg', ['--no-ignore-files', 'needle'], ...)).toBeUndefined();
///   expect(rgRefusal('rg', ['--no-ignore-files', '--ignore-file=r.txt', 'needle'], ...)).toBeDefined();
/// });
/// ```
#[test]
fn a_files_flag_widens_nothing_without_a_named_rule_file() {
    // What:     `texts(&[...])` builds the argument list; `false` is no escape hatch, `true` a repository root.
    // Why:      The refusal fires at a repository root only, so the case is asked there, where a wide walk is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = (words: string[]) => rgRefusal('rg', words, false, true, StdinKind::None, '/repo');
    // ```
    let refusal = |words: &[&str]| {
        return rg_refusal("rg", &texts(words), false, true, StdinKind::None, "/repo");
    };
    // No rule file named: ripgrep's walk is the plain bounded one, so there is nothing to refuse.
    assert_eq!(refusal(&["--no-ignore-files", "needle"]), None);
    assert_eq!(refusal(&["--ignore-files", "needle"]), None);
    // A rule file named: the flag now governs that file's rules, so the walk reads what they kept out.
    assert!(refusal(&["--no-ignore-files", "--ignore-file=rules.txt", "needle"]).is_some());
    // The last flag of the pair still decides: naming the file back narrows the walk again.
    assert_eq!(
        refusal(&[
            "--no-ignore-files",
            "--ignore-file=rules.txt",
            "--ignore-files",
            "needle"
        ]),
        None,
    );
}

/// A pipe on standard input with a named search path loses the piped lines:
/// ripgrep reads the paths and never the pipe.
/// It is refused wherever it runs,
/// repository root or not.
#[test]
fn refuses_a_piped_search_that_names_a_search_path() {
    for arguments in [
        &["--invert-match", "X", "."][..],
        &["X", "some/dir"],
        &["-l", "X", "a", "b"],
    ] {
        let message = piped_rg(arguments);

        assert!(
            message.is_some(),
            "{arguments:?} with a pipe must be refused"
        );
        let text = message.unwrap_or_default();
        // The message names the command, the input it would drop, and both ways forward (rule DGT).
        assert!(text.contains("refused"), "{text}");
        assert!(
            text.contains(&arguments.join(" ")),
            "the message must name the command: {text}"
        );
        assert!(
            text.contains("standard input is a pipe"),
            "the message must name the affected input: {text}"
        );
        assert!(
            text.contains("drop the search path"),
            "the message must offer dropping the path to filter the pipe: {text}"
        );
        assert!(
            text.contains("without a pipe"),
            "the message must offer dropping the pipe to search the path: {text}"
        );
        assert!(
            text.contains("name `-` beside the path"),
            "the message must offer reading both inputs: {text}"
        );
        assert!(
            text.contains("`-f -`") && text.contains("--file=-"),
            "the message must offer the patterns from the pipe: {text}"
        );
        assert!(
            text.contains("`--in -`") && text.contains("--in0 -"),
            "the message must offer the search paths from the pipe: {text}"
        );
    }
}

/// Every shape where ripgrep does read the pipe,
/// or reads no input at all,
/// must still run.
#[test]
fn lets_a_piped_search_through_when_the_pipe_is_read_or_no_search_runs() {
    // No search path: the pipe is the input.
    assert_eq!(piped_rg(&["X"]), None);
    // `-` is ripgrep's explicit "read standard input", alone or beside other paths.
    assert_eq!(piped_rg(&["X", "-"]), None);
    assert_eq!(piped_rg(&["X", "-", "extra/path"]), None);
    // `--files` lists files and reads no input.
    assert_eq!(piped_rg(&["--files", "."]), None);
    // Informational flags only print, even with the positionals that would otherwise be a pattern and a path.
    assert_eq!(piped_rg(&["--version"]), None);
    assert_eq!(piped_rg(&["--help"]), None);
    assert_eq!(piped_rg(&["--version", "X", "."]), None);
    assert_eq!(piped_rg(&["--help", "X", "."]), None);
    assert_eq!(piped_rg(&["--type-list", "X", "."]), None);
    // A redirected file and a socket are deliberate, and an unpiped run reads nothing.
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["X", "."]),
            false,
            false,
            StdinKind::File,
            "/anywhere"
        ),
        None
    );
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["X", "."]),
            false,
            false,
            StdinKind::Socket,
            "/anywhere"
        ),
        None
    );
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["X", "."]),
            false,
            false,
            StdinKind::None,
            "/anywhere"
        ),
        None
    );
    // Other tools keep their own argument grammar.
    assert_eq!(
        rg_refusal(
            "grep",
            &texts(&["X", "."]),
            false,
            false,
            StdinKind::Pipe,
            "/anywhere"
        ),
        None
    );
}

/// The lost-input rule depends on neither the directory nor the wide-walk escape hatch:
/// a pipe beside a path is refused at a repository root too,
/// and `SEARCH_SHADOW_ALLOW_WIDE=1` does not lift it.
#[test]
fn refuses_the_lost_pipe_at_a_repository_root_and_with_the_wide_walk_hatch() {
    let piped = texts(&["X", "."]);

    assert!(rg_refusal("rg", &piped, false, true, StdinKind::Pipe, "/repo").is_some());
    assert!(rg_refusal("rg", &piped, true, true, StdinKind::Pipe, "/repo").is_some());
    assert!(rg_refusal("rg", &piped, true, false, StdinKind::Pipe, "/repo").is_some());
}

/// Each condition that makes the walk bounded or deliberate must let it through.
#[test]
fn lets_through_everything_that_is_not_a_wide_unbounded_rg_walk() {
    let wide = texts(&["--hidden", "foo"]);
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["--hidden", "foo", ".github"]),
            false,
            true,
            StdinKind::None,
            "/repo"
        ),
        None
    );
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["foo"]),
            false,
            true,
            StdinKind::None,
            "/repo"
        ),
        None
    );
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["--help", "--hidden"]),
            false,
            true,
            StdinKind::None,
            "/repo"
        ),
        None
    );
    assert_eq!(
        rg_refusal("grep", &wide, false, true, StdinKind::None, "/repo"),
        None
    );
    assert_eq!(
        rg_refusal("rg", &wide, true, true, StdinKind::None, "/repo"),
        None
    );
    assert_eq!(
        rg_refusal("rg", &wide, false, false, StdinKind::None, "/repo"),
        None
    );
    assert_eq!(
        rg_refusal("rg", &wide, false, true, StdinKind::Pipe, "/repo"),
        None
    );
}

/// A `--files` listing reads no standard input,
/// so a pipe or a redirected file does not bounded the walk it would make.
/// ripgrep 16.0.0 run at a repository root:
/// `printf 'x\n' | rg --hidden --files` and `rg --hidden --files < a.txt` both listed every hidden file,
/// while `rg --hidden --files < /dev/null` (a character device,
/// so no input at all) is refused either way.
#[test]
fn refuses_a_wide_files_listing_beside_readable_standard_input() {
    let root = crate::test_scratch::scratch();
    let configuration_path: std::path::PathBuf = root.path().join("home/.ripgreprc");
    for kind in [StdinKind::Pipe, StdinKind::File, StdinKind::Socket] {
        let message = rg_refusal(
            "rg",
            &texts(&["--hidden", "--files"]),
            false,
            true,
            kind,
            "/repo",
        );
        assert!(
            message.is_some(),
            "{kind:?} beside --files must not bound the listing"
        );
        // Without any readable input the same listing was already refused before this change.
        assert!(
            rg_refusal(
                "rg",
                &texts(&["--hidden", "--files"]),
                false,
                true,
                StdinKind::None,
                "/repo"
            )
            .is_some()
        );
    }
    // A named path bounds the listing, and no widening flag means no wide walk.
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["--hidden", "--files", "."]),
            false,
            true,
            StdinKind::Pipe,
            "/repo"
        ),
        None
    );
    assert_eq!(
        rg_refusal(
            "rg",
            &texts(&["--files"]),
            false,
            true,
            StdinKind::Pipe,
            "/repo"
        ),
        None
    );
    // The same reading holds when `--files` comes from a configuration file's words: with no command-line word the
    // listing names no path, so the pipe bounds nothing.
    let configuration = RipgrepConfig::Words {
        path: configuration_path,
        words: texts(&["--files", "--hidden"]),
    };
    assert!(
        rg_refusal_with_ripgrep_config(
            "rg",
            &texts(&[]),
            &configuration,
            false,
            true,
            StdinKind::Pipe,
            "/repo"
        )
        .is_some(),
        "a configuration file's --files reads no input either"
    );
}

/// ripgrep reads a one-letter flag's value from the rest of the same word and strips one `=` after the letter.
/// Measured with ripgrep 16.0.0:
/// `printf 'alpha\n' | rg -f=- a.txt`,
/// `-f-`,
/// `-f -`,
/// `--file=-` and `--file -` all printed `alpha needle`.
#[test]
fn reads_the_patterns_from_a_pipe_named_with_an_equals_sign() {
    for arguments in [&["-f=-", "a.txt"][..], &["-uf=-", "a.txt"]] {
        assert!(
            walk(arguments).stdin_marker_named,
            "{arguments:?} names the pipe"
        );
        assert_eq!(
            piped_rg(arguments),
            None,
            "{arguments:?} reads the patterns from the pipe"
        );
    }
    // A named file after the `=` is a file, not the pipe, so the pipe is still dropped.
    assert!(piped_rg(&["-f=patterns.txt", "a.txt"]).is_some());
    // The plain spellings keep working.
    for arguments in [
        &["-f-", "a.txt"][..],
        &["-f", "-", "a.txt"],
        &["--file=-", "a.txt"],
    ] {
        assert_eq!(
            piped_rg(arguments),
            None,
            "{arguments:?} reads the patterns from the pipe"
        );
    }
}

/// ripgrep reads the last flag for a part of the walk,
/// so a later narrowing flag takes back an earlier widening one.
/// Measured with ripgrep 16.0.0 in a repository root holding `a.txt`,
/// `.dotfile` and an ignored `ignored.txt`:
/// `rg --hidden --no-hidden needle` and `rg -u --ignore needle` printed `a.txt` only,
/// while `rg -uu --ignore needle` still printed `.dotfile`,
/// `rg --hidden --no-ignore --no-hidden needle` still printed `ignored.txt`,
/// and `rg -u --ignore -u needle` printed `.dotfile` without `ignored.txt`.
#[test]
fn a_later_flag_that_turns_a_widening_off_narrows_the_walk() {
    assert!(!walk(&["--hidden", "--no-hidden", "needle"]).widened);
    assert!(!walk(&["--no-ignore", "--ignore", "needle"]).widened);
    assert!(!walk(&["--no-ignore-vcs", "--ignore-vcs", "needle"]).widened);
    assert!(!walk(&["--no-ignore-files", "--ignore-files", "needle"]).widened);
    assert!(!walk(&["-u", "--ignore", "needle"]).widened);
    // One part is still widened: hidden from `-uu`, ignore from `--no-ignore`.
    assert!(walk(&["-uu", "--ignore", "needle"]).widened);
    assert!(walk(&["--hidden", "--no-ignore", "--no-hidden", "needle"]).widened);
    // The switches are kept per ignore source: `--ignore-vcs` does not turn the dot source back on.
    assert!(walk(&["--no-ignore-dot", "--ignore-vcs", "needle"]).widened);
    // The second `-u` adds hidden files and does not turn ignoring back off.
    assert!(walk(&["-u", "--ignore", "-u", "needle"]).widened);
    // A command line that narrows its own widening is not refused.
    assert_eq!(unbounded_rg(&["--hidden", "--no-hidden", "needle"]), None);
    assert_eq!(unbounded_rg(&["-u", "--ignore", "needle"]), None);
    assert_eq!(
        unbounded_rg(&["--no-ignore-vcs", "--ignore-vcs", "needle"]),
        None
    );
}

/// The words a ripgrep configuration file holds stand in front of the command line,
/// exactly as ripgrep reads them,
/// so a widening flag or a path list on one of its lines decides both refusals.
#[test]
fn reads_a_ripgrep_configuration_files_words_before_the_command_line() {
    let root = crate::test_scratch::scratch();
    let configuration_path: std::path::PathBuf = root.path().join("home/.ripgreprc");
    let widening = RipgrepConfig::Words {
        path: configuration_path.clone(),
        words: texts(&["--hidden", "--no-ignore"]),
    };
    let message = rg_refusal_with_ripgrep_config(
        "rg",
        &texts(&["needle"]),
        &widening,
        false,
        true,
        StdinKind::None,
        "/repo",
    );
    assert!(
        message.is_some(),
        "a file that widens the walk must not pass the refusal"
    );
    let text = message.unwrap_or_default();
    assert!(
        text.contains("refused `rg needle`"),
        "the message names the command line: {text}"
    );
    assert!(
        text.contains("RIPGREP_CONFIG_PATH"),
        "the message names the variable: {text}"
    );
    assert!(
        text.contains(configuration_path.to_str().expect("the path is UTF-8")),
        "the message names the file: {text}"
    );
    // A path list named on a line of the file is a named search path, so a pipe beside it is dropped.
    let path_list = RipgrepConfig::Words {
        path: configuration_path.clone(),
        words: texts(&["--in", "paths.txt"]),
    };
    assert!(
        rg_refusal_with_ripgrep_config(
            "rg",
            &texts(&["needle"]),
            &path_list,
            false,
            false,
            StdinKind::Pipe,
            "/anywhere"
        )
        .is_some(),
        "a path list from the file is a search path"
    );
    // A file that cannot be read adds no word, because ripgrep warns about it and searches without it, so the
    // `--hidden` a person typed beside the pattern is still the wide walk both refusals stop.
    let unreadable = RipgrepConfig::Unreadable {
        path: configuration_path.clone(),
    };
    let refused_without_the_file = rg_refusal_with_ripgrep_config(
        "rg",
        &texts(&["--hidden", "needle"]),
        &unreadable,
        false,
        true,
        StdinKind::None,
        "/repo",
    );
    let unreadable_text = refused_without_the_file.unwrap_or_default();
    assert!(
        unreadable_text.contains("refused `rg --hidden needle`"),
        "a file the shadow cannot read must not lift the wide-walk refusal: {unreadable_text}"
    );
    assert!(
        unreadable_text.contains("could not be read"),
        "the message says what became of the file: {unreadable_text}"
    );
    // A pipe, a socket or a device holds words the shadow never saw, so the two decisions a word of it could turn
    // decline: ripgrep decides, and the message a wide walk would print is one of the decisions that declines.
    let unknowable = RipgrepConfig::WordsCannotBeKnown {
        path: configuration_path,
    };
    assert_eq!(
        rg_refusal_with_ripgrep_config(
            "rg",
            &texts(&["--hidden", "needle"]),
            &unknowable,
            false,
            true,
            StdinKind::None,
            "/repo",
        ),
        None,
        "a file whose words cannot be known is not grounds for refusing a walk"
    );
    // A `-r` a person typed is refused whatever that file holds, because no word of a configuration file turns
    // replacement off (`rg --no-replace` answers `unrecognized flag`, measured on ripgrep 16.0.0).
    let refused_replace = rg_refusal_with_ripgrep_config(
        "rg",
        &texts(&["-rl", "needle"]),
        &unknowable,
        false,
        true,
        StdinKind::None,
        "/repo",
    );
    let replace_text = refused_replace.unwrap_or_default();
    assert!(
        replace_text.contains("refused `rg -rl needle`"),
        "a file whose words cannot be known must not lift the `-r` refusal: {replace_text}"
    );
    assert!(
        replace_text.contains("is not a regular file"),
        "the message says why the file's words are unknown: {replace_text}"
    );
}
