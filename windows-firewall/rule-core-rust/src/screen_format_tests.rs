//! Controls for screen speech,
//! widths,
//! non-ASCII names,
//! hostile names and colour.

/// What:
///     `super::fixture_support` holds the shared test builders:
///     `path`,
///     `program_match`,
///     `stopped_entry`,
///     `rendered` and `NOW`.
/// Why:
///     These controls check speech,
///     wrapping at three widths,
///     non-ASCII names,
///     hostile names and colour on built screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOW, path, programMatch, rendered, stoppedEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `Screen`,
///     `Line`,
///     `Span` and `RenderOptions`
///     plus the speech helpers (`formatCount`,
///     `displayWidth`) and screens under control.
/// Why:
///     The controls render real screens through the same module a command uses
///     and read the speech helpers from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Counts and times use grammatical singular and plural speech.
#[test]
fn numbers_and_times_read_like_speech() {
    assert_eq!(format_count(1), "once");
    assert_eq!(format_count(2), "2 times");
    assert_eq!(format_count(655), "655 times");
    assert_eq!(format_ago(20), "20 seconds ago");
    assert_eq!(format_ago(60), "1 minute ago");
    assert_eq!(format_ago(120), "2 minutes ago");
    assert_eq!(format_remaining(60), "for 1 more minute");
    assert_eq!(format_remaining(720), "for 12 more minutes");
    assert_eq!(format_plural(1, "program", "programs"), "1 program");
    assert_eq!(format_plural(266, "program", "programs"), "266 programs");
}

/// Widths wrap prose inside forty to ninety columns and never cut a long path.
#[test]
fn widths_wrap_prose_and_keep_long_paths_whole() {
    assert_eq!(RenderOptions::new(20, false).width, MIN_SCREEN_WIDTH);
    assert_eq!(RenderOptions::new(200, false).width, MAX_SCREEN_WIDTH);
    let spans: Vec<Span> = vec![Span::plain(
        "  This is a long sentence that has to wrap across several lines so every line fits inside forty columns.",
    )];
    let prose: Screen = Screen::new(vec![Line::new(spans)], None);
    let wrapped: String = prose.render(RenderOptions::plain(MIN_SCREEN_WIDTH));
    let mut line_count: usize = 0;
    for line in wrapped.split('\n') {
        if line.is_empty() {
            continue;
        }
        line_count += 1;
        assert!(
            display_width(line) <= MIN_SCREEN_WIDTH,
            "wrapped prose line fits: {line:?}"
        );
    }
    assert!(line_count > 1, "the long sentence wrapped");

    let long_path: &str = r"C:\Users\someone\a-very-long-folder-name\another-long-folder-name\even-longer-folder\program.exe";
    let program: ProgramMatch = program_match(long_path, None, None, 1, false);
    let entries: Vec<StoppedEntry> = vec![stopped_entry(program.clone(), None)];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let stopped: Screen = stopped_list_screen(&list, NOW);
    let narrow: String = stopped.render(RenderOptions::plain(MIN_SCREEN_WIDTH));
    let expected_folder_line: String = format!("       {long_path}");
    let mut folder_line_found: bool = false;
    for line in narrow.split('\n') {
        if line == expected_folder_line {
            folder_line_found = true;
            continue;
        }
        assert!(
            display_width(line) <= MIN_SCREEN_WIDTH,
            "line fits the narrow width: {line:?}"
        );
    }
    assert!(
        folder_line_found,
        "the long folder stayed whole on its own line"
    );

    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program,
        blocked_folder: None,
        blocking_rules: Vec::new(),
    };
    let question_screen: Screen = program_change_confirmation_screen(&change);
    let question_narrow: String = question_screen.render(RenderOptions::plain(MIN_SCREEN_WIDTH));
    let expected_path_line: String = format!("  {long_path}");
    let mut full_path_found: bool = false;
    for line in question_narrow.split('\n') {
        if line == expected_path_line {
            full_path_found = true;
            continue;
        }
        assert!(
            display_width(line) <= MIN_SCREEN_WIDTH,
            "line fits the narrow width: {line:?}"
        );
    }
    assert!(
        full_path_found,
        "the long path stayed whole on its own line"
    );
}

/// Non-ASCII names pad by display columns so value columns still line up.
#[test]
fn non_ascii_names_are_written_on_their_own_line() {
    let entries: Vec<StoppedEntry> = vec![
        stopped_entry(
            program_match(r"C:\Games\Café.exe", Some("Café"), None, 655, false),
            None,
        ),
        stopped_entry(
            program_match(r"C:\Games\Cafééé.exe", Some("Cafééé"), None, 48, false),
            None,
        ),
    ];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let screen: Screen = stopped_list_screen(&list, NOW);
    let text: String = rendered(&screen);
    assert!(text.contains("    1  Café.exe  655 times"));
    assert!(text.contains("    2  Cafééé.exe  48 times"));
    assert!(text.contains("       C:\\Games\\Café.exe"));
}

#[test]
fn hostile_names_cannot_change_the_screen() {
    let hostile_name: &str = "Evil\n  Fake line\u{1b}[31m";
    let hostile_path: &str = "C:\\Games\\bad\nname.exe";
    let program: ProgramMatch = program_match(
        hostile_path,
        Some(hostile_name),
        Some("Bad\rSigner"),
        1,
        false,
    );
    let entries: Vec<StoppedEntry> = vec![stopped_entry(program, None)];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let text: String = rendered(&stopped_list_screen(&list, NOW));
    assert!(!text.contains('\u{1b}'), "no raw escape reaches the screen");
    assert!(
        !text.contains('\r'),
        "no raw carriage return reaches the screen"
    );
    assert!(
        text.contains("Evil\\n  Fake line"),
        "newline is visible as text"
    );
    let mut faked_line: bool = false;
    for line in text.split('\n') {
        if line == "  Fake line" {
            faked_line = true;
        }
    }
    assert!(!faked_line, "the hostile name did not fake a line");
    let missing: Screen = missing_path_screen(&path("C:\\Games\\a\nb.exe"));
    let missing_text: String = rendered(&missing);
    let mut missing_lines: usize = 0;
    for _line in missing_text.split('\n') {
        missing_lines += 1;
    }
    assert_eq!(missing_lines, 3, "two lines plus the final newline");
    let failed: String = rendered(&change_failed_screen("first\nsecond"));
    let mut failed_lines: usize = 0;
    for _line in failed.split('\n') {
        failed_lines += 1;
    }
    assert_eq!(failed_lines, 3, "the Windows message stays on one line");
}

/// Colour adds only weight and colour;
/// the plain text carries every word.
#[test]
fn colour_render_matches_plain_words() {
    let program: ProgramMatch = program_match(
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
        None,
        None,
        655,
        false,
    );
    let screen: Screen = done_after_program_change_screen(Action::Allow, &program);
    let plain: String = screen.render(RenderOptions::plain(MAX_SCREEN_WIDTH));
    let colored: String = screen.render(RenderOptions::colored(MAX_SCREEN_WIDTH));
    assert_ne!(plain, colored, "colour adds escape sequences");
    let mut stripped: String = colored.clone();
    for code in [
        "\u{1b}[1m",
        "\u{1b}[1;36m",
        "\u{1b}[1;32m",
        "\u{1b}[1;33m",
        "\u{1b}[0m",
    ] {
        stripped = stripped.replace(code, "");
    }
    assert_eq!(stripped, plain);
}
