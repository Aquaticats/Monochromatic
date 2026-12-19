//! What:
//!     Controls for parsing the rust-cli-fy command line.
//! Why:
//!     The crate,
//!     function,
//!     words,
//!     expression and release flag must reach the run step unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as cli from './cli.ts';
//! ```

/// What:
///     Every item in `cli.rs`,
///     including `Cli` and its parser trait.
/// Why:
///     The controls parse listed argument lists through `Cli::try_parse_from`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cli from './cli.ts';
/// ```
use super::*;

/// What:
///     Checks that the positional crate,
///     function and words plus `--release` are read.
/// Why:
///     A caller's call must reach run_call with the same values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['rust-cli-fy', '--release', 'crate', 'module::f', 'a', 'b'])).toEqual({ ... });
/// ```
#[test]
fn the_positional_arguments_and_release_flag_are_read() {
    let parsed: Cli = Cli::try_parse_from([
        "rust-cli-fy",
        "--release",
        "crate/Cargo.toml",
        "module::function",
        "first",
        "second",
    ])
    .expect("the listed arguments are valid");
    assert_eq!(parsed.crate_argument, PathBuf::from("crate/Cargo.toml"));
    assert!(!parsed.list);
    assert_eq!(parsed.function.as_deref(), Some("module::function"));
    assert_eq!(
        parsed.words,
        vec![String::from("first"), String::from("second")]
    );
    assert_eq!(parsed.expression, None);
    assert!(parsed.release);
}

/// What:
///     Checks that words beginning with `-`,
///     including negative numbers,
///     are parsed as words.
/// Why:
///     A caller must not need a `--` separator for a negative number or a dash-led string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['rust-cli-fy', 'crate', 'f', '-5', '--odd']).words).toEqual(['-5', '--odd']);
/// ```
#[test]
fn hyphen_led_words_and_negative_numbers_are_words() {
    let parsed: Cli = Cli::try_parse_from(["rust-cli-fy", "crate", "function", "-5", "--odd"])
        .expect("hyphen-led words are accepted as words");
    assert_eq!(
        parsed.words,
        vec![String::from("-5"), String::from("--odd")]
    );
}

/// What:
///     Checks that missing required arguments are refused and `--release` defaults to false.
/// Why:
///     The command needs a crate and a function,
///     and debug is the default profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['rust-cli-fy', 'crate', 'f']).release).toBe(false);
/// expect(Cli.tryParseFrom(['rust-cli-fy', 'crate'])).toThrow();
/// ```
#[test]
fn a_crate_and_function_are_required_and_release_defaults_to_false() {
    let parsed: Cli = Cli::try_parse_from(["rust-cli-fy", "crate", "function"])
        .expect("a crate and function with no words are valid");
    assert!(!parsed.release);
    assert!(parsed.words.is_empty());
    assert!(Cli::try_parse_from(["rust-cli-fy", "crate"]).is_err());
    assert!(Cli::try_parse_from(["rust-cli-fy"]).is_err());
}

/// What:
///     Checks that `--expr` replaces the function and word positionals with one expression.
/// Why:
///     The expression form is `rust-cli-fy <crate> --expr '<expression>'`,
///     with no function name or argument words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = parseCli(['rust-cli-fy', 'crate/Cargo.toml', '--expr', 'resolve(1)']);
/// expect(parsed.function).toBeNull();
/// expect(parsed.expression).toBe('resolve(1)');
/// ```
#[test]
fn the_expression_form_parses_without_a_function_or_words() {
    let parsed: Cli =
        Cli::try_parse_from(["rust-cli-fy", "crate/Cargo.toml", "--expr", "resolve(1)"])
            .expect("an expression with a crate is a valid call");
    assert_eq!(parsed.crate_argument, PathBuf::from("crate/Cargo.toml"));
    assert!(!parsed.list);
    assert!(parsed.function.is_none());
    assert!(parsed.words.is_empty());
    assert_eq!(parsed.expression.as_deref(), Some("resolve(1)"));
    assert!(!parsed.release);
}

/// What:
///     Checks that `--list` reads the crate alone and leaves function and words absent.
/// Why:
///     Listing the public functions takes no function name or call arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['rust-cli-fy', 'crate', '--list'])).toMatchObject({ list: true, function: undefined, words: [] });
/// ```
#[test]
fn list_reads_only_the_crate() {
    let parsed: Cli = Cli::try_parse_from(["rust-cli-fy", "crate", "--list"])
        .expect("--list with a crate is valid");
    assert!(parsed.list);
    assert_eq!(parsed.crate_argument, PathBuf::from("crate"));
    assert!(parsed.function.is_none());
    assert!(parsed.words.is_empty());
    assert!(!parsed.release);
}

/// What:
///     Checks that a hyphen-led expression is taken as the option value.
/// Why:
///     A Rust expression can start with a minus sign without needing a `--` separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseCli(['rust-cli-fy', 'crate', '--expr', '-1']).expression).toBe('-1');
/// ```
#[test]
fn a_hyphen_led_expression_is_read_as_the_option_value() {
    let parsed: Cli = Cli::try_parse_from(["rust-cli-fy", "crate", "--expr", "-1"])
        .expect("a negative expression value is accepted");
    assert_eq!(parsed.expression.as_deref(), Some("-1"));
}

/// What:
///     Checks that the word form and the expression form cannot be combined.
/// Why:
///     A call has one input form;
///     keeping them exclusive avoids silently ignoring a function or words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseCli(['rust-cli-fy', 'crate', 'function', '--expr', 'value()'])).toThrow();
/// expect(() => parseCli(['rust-cli-fy', 'crate', '--expr', 'value()', 'word'])).toThrow();
/// ```
#[test]
fn function_words_and_expression_cannot_be_mixed() {
    assert!(
        Cli::try_parse_from(["rust-cli-fy", "crate", "function", "--expr", "value()"]).is_err()
    );
    assert!(Cli::try_parse_from(["rust-cli-fy", "crate", "--expr", "value()", "word"]).is_err());
    assert!(Cli::try_parse_from(["rust-cli-fy", "crate", "--list", "--expr", "value()"]).is_err());
}

/// What:
///     Checks that the usage line and the missing-function error name the expression form.
/// Why:
///     A caller who forgets the function positional must see that `--expr` is the alternative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missing = parseCliError(['rust-cli-fy', 'crate']);
/// expect(missing).toContain('--expr');
/// expect(helpText).toContain('--expr');
/// ```
#[test]
fn help_and_missing_function_errors_mention_the_expression_form() {
    let missing = Cli::try_parse_from(["rust-cli-fy", "crate"])
        .expect_err("a crate without a function or expression is refused");
    let missing_text: String = missing.to_string();
    assert!(
        missing_text.contains("--expr"),
        "the missing-function error names --expr: {missing_text}"
    );
    let help = Cli::try_parse_from(["rust-cli-fy", "--help"])
        .expect_err("clap returns the help text as a display error");
    let help_text: String = help.to_string();
    assert!(
        help_text.contains("--expr"),
        "the usage and help name --expr: {help_text}"
    );
}

/// What:
///     Checks that `--list` refuses a function name,
///     argument words and `--release`.
/// Why:
///     A listing has no function to call,
///     no words to pass and no build profile to choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Cli.tryParseFrom(['rust-cli-fy', 'crate', '--list', 'function'])).toThrow();
/// expect(Cli.tryParseFrom(['rust-cli-fy', 'crate', '--list', '--release'])).toThrow();
/// ```
#[test]
fn list_refuses_function_words_and_release() {
    assert!(Cli::try_parse_from(["rust-cli-fy", "crate", "--list", "function"]).is_err());
    assert!(Cli::try_parse_from(["rust-cli-fy", "crate", "--list", "--release"]).is_err());
    assert!(Cli::try_parse_from(["rust-cli-fy", "--list"]).is_err());
}

/// What:
///     Checks that help explains that `--list` replaces the function name.
/// Why:
///     Clap prints `[FUNCTION]` as optional without saying `--list` omits it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(renderHelp()).toContain('omit only with --list');
/// ```
#[test]
fn help_explains_that_list_replaces_the_function() {
    let error = Cli::try_parse_from(["rust-cli-fy", "--help"]).expect_err("help exits as an error");
    let help: String = error.to_string();
    assert!(
        help.contains("omit only with --list"),
        "the function help names --list: {help}"
    );
    assert!(
        help.contains("lists its public functions"),
        "the command help names listing: {help}"
    );
}
