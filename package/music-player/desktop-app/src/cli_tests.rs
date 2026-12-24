// What:     Unit tests for `cli.rs`, pulled in by
//           `#[cfg(test)] #[path = "cli_tests.rs"] mod tests;` at the bottom of
//           `cli.rs`. Compiles only under `cargo nextest run` / `cargo test`, and
//           reaches the module items via `use super::*` because this file is the
//           `tests` CHILD of `cli`.
// Why:      Cover every branch of the parser (no path, one folder, one file, the flag,
//           and the rejection of a second path) so the single-Source-Root and
//           "never auto-play unless `--start-playing`" rules have executable proof.

// What:     `use super::*;`. Bring every item of the parent `cli` module into this test
//           scope, chiefly the `Cli` struct.
// Why:      The tests parse arguments into `Cli` and compare against `Cli` literals.
use super::*;

// What:     `use clap::Parser;`. Re-import the `Parser` TRAIT here; `use super::*` does
//           not pull in the parent module's private import, and `try_parse_from` is a
//           method OF that trait.
// Why:      Without the trait in scope, `Cli::try_parse_from(...)` would not resolve.
use clap::Parser;

// What:     `fn parse(extra: &[&str]) -> Cli`. A test helper: clap expects the first
//           argument to be the program name, so this prepends a synthetic
//           `"music-player"` before parsing and unwraps the result.
// Why:      Keep each success-case test to a single readable call.
fn parse(extra: &[&str]) -> Cli {
    // What:     seed a mutable argv with the synthetic program name.
    // Why:      Reconstruct a realistic argv whose first slot is the binary name.
    let mut argv: Vec<&str> = vec!["music-player"];
    // What:     append the test's real arguments after the program name.
    // Why:      Place them where clap expects positionals/flags.
    argv.extend_from_slice(extra);
    // What:     Parse the explicit argv and require success.
    // Why:      Parsing from an explicit list makes the launch policy testable.
    return Cli::try_parse_from(argv).expect("test CLI arguments should parse");
}

// What:     `#[test] fn no_args_yields_no_path_and_paused()`. A bare launch.
// Why:      No CLI argument must produce no path and must NOT auto-play.
#[test]
fn no_args_yields_no_path_and_paused() {
    // What:     parse no extra args and compare the whole struct.
    // Why:      `path` is `None` and `start_playing` is `false`.
    assert_eq!(
        parse(&[]),
        Cli {
            start_playing: false,
            licenses: false,
            path: None,
        }
    );
}

// What:     `#[test] fn single_folder_loads_paused()`. One folder argument, no flag.
// Why:      A folder is accepted as the single path and must NOT auto-play on its own.
#[test]
fn single_folder_loads_paused() {
    // What:     parse one folder path.
    // Why:      It is captured in `path` and `start_playing` stays false.
    assert_eq!(
        parse(&["/music/folder"]),
        Cli {
            start_playing: false,
            licenses: false,
            path: Some(PathBuf::from("/music/folder")),
        }
    );
}

// What:     `#[test] fn single_file_is_accepted()`. One file argument.
// Why:      A single file is allowed (its parent becomes the root, the file is
//           preselected); only the multi-path form was removed.
#[test]
fn single_file_is_accepted() {
    // What:     parse one file path.
    // Why:      It is captured in `path`.
    assert_eq!(
        parse(&["/music/a.flac"]),
        Cli {
            start_playing: false,
            licenses: false,
            path: Some(PathBuf::from("/music/a.flac")),
        }
    );
}

// What:     `#[test] fn flag_with_path_enables_start_playing()`. The flag plus one path.
// Why:      `--start-playing` is the ONE way to ask the CLI launch to auto-play, and it
//           must not be captured as the path.
#[test]
fn flag_with_path_enables_start_playing() {
    // What:     parse the flag followed by one path.
    // Why:      `start_playing` is true and `path` holds only the real path.
    assert_eq!(
        parse(&["--start-playing", "/music/a.flac"]),
        Cli {
            start_playing: true,
            licenses: false,
            path: Some(PathBuf::from("/music/a.flac")),
        }
    );
}

// What:     `#[test] fn flag_only_with_no_path_is_noop()`. The flag alone.
// Why:      `--start-playing` with nothing to open invents no path; the launch falls
//           through to the (paused) session restore.
#[test]
fn flag_only_with_no_path_is_noop() {
    // What:     parse the flag with no positional.
    // Why:      `start_playing` is true but `path` is `None`.
    assert_eq!(
        parse(&["--start-playing"]),
        Cli {
            start_playing: true,
            licenses: false,
            path: None,
        }
    );
}

// What:     `#[test] fn second_path_is_rejected()`. Two positional paths.
// Why:      The multi-path form is deliberately removed, so a second positional must be a
//           parse ERROR (enforcing the single Source Root at the CLI boundary).
#[test]
fn second_path_is_rejected() {
    // What:     `Cli::try_parse_from([...]).is_err()`. Parse two paths and assert the
    //           result is the `Err` variant (an unexpected-extra-argument error).
    // Why:      Confirm clap rejects a second positional rather than silently dropping it.
    let result = Cli::try_parse_from(["music-player", "/music/a.flac", "/music/b.opus"]);
    assert!(result.is_err());
}

// What:     `#[test] fn licenses_flag_is_parsed()`. The `--licenses` flag alone.
// Why:      `--licenses` is how a user of the single Windows executable reaches the license notices; it must parse
//           as the flag, open no path and not auto-play.
#[test]
fn licenses_flag_is_parsed() {
    assert_eq!(
        parse(&["--licenses"]),
        Cli {
            start_playing: false,
            licenses: true,
            path: None,
        }
    );
}

// What:     the color-setting parser reads the same arguments as `Cli::parse`.
// Why:      The Windows build parses through `try_parse_from_with_color`; it must give the same `Cli`.
#[test]
fn the_color_setting_parser_reads_the_same_arguments() {
    let parsed = try_parse_from_with_color(
        ["music-player", "--start-playing", "/music"],
        clap::ColorChoice::Never,
    );
    assert!(matches!(parsed, Ok(cli) if cli == parse(&["--start-playing", "/music"])));
}

// What:     the command the color-setting parser builds carries the color setting it was given.
// Why:      clap applies that setting when it prints help and errors (`Error::print` through `anstream`); `render()`
//           always keeps the styles, so the setting is read from the command.
#[test]
fn the_command_carries_the_color_setting() {
    assert_eq!(
        command_with_color(clap::ColorChoice::Never).get_color(),
        clap::ColorChoice::Never
    );
    assert_eq!(
        command_with_color(clap::ColorChoice::Auto).get_color(),
        clap::ColorChoice::Auto
    );
}

// What:     a bad argument is still an error through the color-setting parser.
// Why:      `parse_with_color` exits on it the way `Cli::parse` does.
#[test]
fn the_color_setting_parser_rejects_a_bad_argument() {
    let result = try_parse_from_with_color(
        ["music-player", "--no-such-option"],
        clap::ColorChoice::Never,
    );
    assert!(
        matches!(result, Err(error) if error.kind() == clap::error::ErrorKind::UnknownArgument)
    );
}

// What:     `open_target` turns a parsed CLI path into the Source Root and optional Selected Track.
// Why:      a bare relative filename (`song.flac`) must open the working folder (`"."`) and preselect
//           the queue path that folder's scan produces (`./song.flac`), never the empty root `""`.
#[test]
fn a_bare_filename_opens_the_working_folder_and_preselects_its_queued_path() {
    let path = PathBuf::from("song.flac");
    let (root, select) = open_target(&path, false);
    assert_eq!(root, PathBuf::from("."));
    assert_eq!(select, Some(root.join("song.flac")));
}

// What:     a file with a folder already named keeps that folder as the Source Root.
// Why:      `./song.flac` and `music/song.flac` already worked and must stay unchanged.
#[test]
fn a_file_in_a_named_folder_keeps_that_folder_and_its_own_path() {
    let path = PathBuf::from("music/song.flac");
    let (root, select) = open_target(&path, false);
    assert_eq!(root, PathBuf::from("music"));
    assert_eq!(select, Some(path));
}

// What:     a folder argument becomes the Source Root with nothing selected.
// Why:      opening a folder shows its rows without cueing a row.
#[test]
fn a_folder_opens_as_the_root_with_nothing_selected() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (root, select) = open_target(&folder, true);
    assert_eq!(root, folder);
    assert_eq!(select, None);
}
