//! Input method tests in a hidden KWin.
//! Run through `pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin.input-method`
//! on a machine with `kwin_wayland`,
//! `fcitx5`,
//! `fcitx5-chinese-addons` and Qt 6 development files.

use monochromatic_empty_home as _;

/// The helper that builds the Qt 6 probe and the KWin window report script.
/// What:
///     `build_probe` compiles `ime_probe.cpp` in the test folder and `write_window_report_script` writes
///     `kwin_windows_report.js`.
/// Why:
///     The test runs a real `text-input-v3` program and reads KWin's window list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { build, writeWindowReportScript } from './ime-probe.ts';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::ime_probe::{
    build as build_probe,
    write_window_report_script,
};
/// The hidden KWin,
/// its fcitx options and the wait helper.
/// What:
///     `HiddenKwin` starts the compositor,
/// `FcitxOptions` names fcitx's start and input method,
///     and `ended_in_time` bounds each helper.
/// Why:
///     The test is what a listener meets:
/// keys,
/// preedit,
/// panel,
/// caret and committed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HiddenKwin, FcitxOptions, FcitxStart, endedInTime, missingPrograms, STEP_LIMIT } from './kwin-for-a-test.ts';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::{
    FcitxOptions,
    FcitxStart,
    HiddenKwin,
    STEP_LIMIT,
    ended_in_time,
    missing_programs,
};
/// Reading and writing files.
/// What:
///     `std::fs`.
/// Why:
///     The probe and the report write into files the test reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Paths.
/// What:
///     `Path` and `PathBuf` name files.
/// Why:
///     The helper outputs are named paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `string`.
/// ```
use std::path::Path;
/// Describing a program to run.
/// What:
///     `Command` and `Stdio` start and connect a session helper.
/// Why:
///     Every helper runs with KWin's session environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// A point and span of time.
/// What:
///     `Instant` and `Duration` measure a deadline.
/// Why:
///     No wait is without a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Whether `text` has a field line with unfinished text and no commit.
/// What:
///     `has_unfinished_text` checks lines of the probe's output where `ime` has a non-empty preedit and
///     an empty commit.
/// Why:
///     That is the unfinished text a listener sees in the field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasUnfinishedText(text: string): boolean
/// ```
fn has_unfinished_text(text: &str) -> bool {
    for line in text.lines() {
        let mut fields = line.split('\t');
        if fields.next() != Some("ime") {
            continue;
        }
        let preedit = fields.next().unwrap_or("");
        let commit = fields.next().unwrap_or("");
        if !preedit.is_empty() && commit.is_empty() {
            return true;
        }
    }
    return false;
}

/// Whether `text` has a commit of `expected`.
/// What:
///     `has_commit` looks for an `ime` line whose preedit is empty and commit equals `expected`.
/// Why:
///     That is the committed 你好 in the field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasCommit(text: string, expected: string): boolean
/// ```
fn has_commit(
    text: &str,
    expected: &str,
) -> bool {
    for line in text.lines() {
        let mut fields = line.split('\t');
        if fields.next() == Some("ime")
            && fields.next() == Some("")
            && fields.next() == Some(expected)
        {
            return true;
        }
    }
    return false;
}

/// The last unfinished line's preedit and caret rectangle.
/// What:
///     `last_preedit` reads `preedit`,
/// `x`,
/// `y`,
/// `width` and `height` from the probe's `ime` lines.
/// Why:
///     The test checks the unfinished text and the caret in numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastPreedit(text: string): { preedit: string; x: number; y: number; width: number; height: number }
/// ```
fn last_preedit(text: &str) -> (String, f64, f64, f64, f64) {
    let mut result = (String::new(), 0.0, 0.0, 0.0, 0.0);
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 7 || fields[0] != "ime" || fields[1].is_empty() || !fields[2].is_empty() {
            continue;
        }
        result = (
            fields[1].to_owned(),
            fields[3].parse().expect("a caret x number"),
            fields[4].parse().expect("a caret y number"),
            fields[5].parse().expect("a caret width number"),
            fields[6].parse().expect("a caret height number"),
        );
    }
    return result;
}

/// The candidate panel window from a window report.
/// What:
///     `panel_from` finds the window with `inputMethod=true` and parses its `x`,
/// `y`,
/// `width`,
/// `height`.
/// Why:
///     KWin's window list gives the candidate panel's place in numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function panelFrom(report: string): { x: number; y: number; width: number; height: number } | undefined
/// ```
fn panel_from(report: &str) -> Option<(f64, f64, f64, f64)> {
    for line in report.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() > 6 && fields[0] == "W" && fields[5] == "1" {
            return Some((
                fields[1].parse().expect("a panel x number"),
                fields[2].parse().expect("a panel y number"),
                fields[3].parse().expect("a panel width number"),
                fields[4].parse().expect("a panel height number"),
            ));
        }
    }
    return None;
}

/// Runs a session command and writes its output to `output`.
/// What:
///     `run_to` redirects both streams to `output` and waits with the step limit.
/// Why:
///     The test reads D-Bus answers from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTo(command: ChildProcess, output: string): boolean
/// ```
fn run_to(
    mut command: Command,
    output: &Path,
) -> bool {
    let file = fs::File::create(output).expect("make the command's output file");
    let second = file
        .try_clone()
        .expect("a second handle on the command's output file");
    let child = command
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(second))
        .spawn()
        .expect("start a session command");
    return ended_in_time(child, "a session command").success();
}

/// Waits until a repeated command's output holds `wanted`.
/// What:
///     `wait_for_output` reruns `command` each poll until `wanted` appears.
/// Why:
///     Fcitx and KWin answer asynchronously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForOutput(command: () => ChildProcess, output: string, wanted: string): string
/// ```
fn wait_for_output(
    kwin: &HiddenKwin,
    mut command: impl FnMut() -> Command,
    output: &Path,
    wanted: &str,
) -> String {
    let began = Instant::now();
    loop {
        run_to(command(), output);
        let text = fs::read_to_string(output).unwrap_or_default();
        if text.contains(wanted) {
            return text;
        }
        assert!(
            began.elapsed() < STEP_LIMIT,
            "waited for {wanted:?} in {} within {STEP_LIMIT:?}; KWin wrote:\n{}",
            output.display(),
            kwin.log()
        );
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// One input method session at one scale.
/// What:
///     `one_ime_session` starts KWin with fcitx,
/// opens the Qt 6 field,
/// types `typed`,
/// checks the preedit,
///     candidate panel,
/// caret and picture,
/// then presses space and checks `expected`.
/// Why:
///     That is the listener's proof for Pinyin or Shuangpin through KWin's text-input-v3.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneImeSession(probe: string, name: string, options: FcitxOptions, typed: string, expected: string): void
/// ```
fn one_ime_session(
    probe: &Path,
    name: &str,
    options: FcitxOptions<'_>,
    typed: &str,
    expected: &str,
) {
    let kwin = HiddenKwin::start_with_fcitx(env!("CARGO_TARGET_TMPDIR"), name, options);
    let folder = kwin.test_folder().to_path_buf();
    let field_output = folder.join("field-output.txt");
    let report_path = folder.join("windows-report.txt");
    let script_path = write_window_report_script(&folder);
    let picture_path = folder.join("ime-candidate.png");
    let properties_output = folder.join("properties.txt");
    let current_output = folder.join("current-input-method.txt");
    let mut field = kwin
        .command(probe)
        .args([
            "field",
            field_output.to_str().expect("field output path text"),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the Qt 6 text field");
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wait_for_output(
            &kwin,
            || {
                let mut command = kwin.command(probe);
                command.arg("fcitx-current");
                return command;
            },
            &current_output,
            options.input_method,
        );
        let properties_started = Instant::now();
        loop {
            run_to(
                {
                    let mut command = kwin.command(probe);
                    command.arg("properties");
                    command
                },
                &properties_output,
            );
            let properties = fs::read_to_string(&properties_output).unwrap_or_default();
            if properties.contains("active=true")
                && properties.contains("activeClientSupportsTextInput=true")
            {
                break;
            }
            assert!(
                properties_started.elapsed() < STEP_LIMIT,
                "KWin's VirtualKeyboard was not active within {STEP_LIMIT:?}; its answer:\n{properties}\nKWin wrote:\n{}",
                kwin.log()
            );
            std::thread::sleep(Duration::from_millis(200));
        }
        kwin.type_text(typed);
        let preedit_started = Instant::now();
        let mut preedit_text;
        loop {
            preedit_text = fs::read_to_string(&field_output).unwrap_or_default();
            if has_unfinished_text(&preedit_text) {
                break;
            }
            assert!(
                preedit_started.elapsed() < STEP_LIMIT,
                "no unfinished text appeared within {STEP_LIMIT:?}; the field wrote:\n{preedit_text}\nKWin wrote:\n{}",
                kwin.log()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        let (preedit, caret_x, caret_y, caret_w, caret_h) = last_preedit(&preedit_text);
        assert!(!preedit.is_empty(), "the unfinished text is empty");
        let report_started = Instant::now();
        let mut report;
        loop {
            run_to(
                {
                    let mut command = kwin.command(probe);
                    command.args([
                        "windows",
                        script_path.to_str().expect("script path text"),
                        report_path.to_str().expect("report path text"),
                    ]);
                    command
                },
                &folder.join("windows-run.txt"),
            );
            report = fs::read_to_string(&report_path).unwrap_or_default();
            if panel_from(&report).is_some() {
                break;
            }
            assert!(
                report_started.elapsed() < STEP_LIMIT,
                "no candidate panel window appeared within {STEP_LIMIT:?}; report:\n{report}\nKWin wrote:\n{}",
                kwin.log()
            );
            std::thread::sleep(Duration::from_millis(200));
        }
        let (panel_x, panel_y, panel_w, panel_h) =
            panel_from(&report).expect("a window with inputMethod");
        assert!(
            panel_w > 0.0 && panel_h > 0.0,
            "the candidate panel has no size: ({panel_x},{panel_y},{panel_w},{panel_h})"
        );
        assert!(
            panel_x >= 0.0 && panel_x + panel_w <= 1280.0 * options.scale + 1.0,
            "the candidate panel is outside the screen: ({panel_x},{panel_y},{panel_w},{panel_h})"
        );
        assert!(
            panel_y >= caret_y,
            "the candidate panel is above the caret: panel=({panel_x},{panel_y}) caret=({caret_x},{caret_y},{caret_w},{caret_h})"
        );
        let capture = kwin
            .command(probe)
            .args([
                "screenshot",
                picture_path.to_str().expect("picture path text"),
            ])
            .spawn()
            .expect("start the screenshot helper");
        let capture_status = ended_in_time(capture, "the screenshot helper");
        assert!(
            capture_status.success(),
            "the screenshot helper failed: {capture_status}"
        );
        assert!(picture_path.is_file(), "the screenshot was not written");
        kwin.press_keysym(0x20);
        let commit_started = Instant::now();
        let mut final_text;
        loop {
            final_text = fs::read_to_string(&field_output).unwrap_or_default();
            if has_commit(&final_text, expected) {
                break;
            }
            assert!(
                commit_started.elapsed() < STEP_LIMIT,
                "space did not commit {expected:?} within {STEP_LIMIT:?}; the field wrote:\n{final_text}\nKWin wrote:\n{}",
                kwin.log()
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        let summary = format!(
            "session={name}\nscale={}\nlauncher={:?}\ninput_method={}\npreedit={preedit:?}\ncaret=({caret_x},{caret_y},{caret_w},{caret_h})\npanel=({panel_x},{panel_y},{panel_w},{panel_h})\ncommitted={expected}\npicture={}\n",
            options.scale,
            options.start,
            options.input_method,
            picture_path.display()
        );
        fs::write(folder.join("summary.txt"), summary).expect("write the session summary");
    }));
    let _ = field.kill();
    let _ = field.wait();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

/// What:
///     Both ways to start fcitx,
///     Pinyin at scales 1,
///     1.5 and 2,
///     and Shuangpin.
/// Why:
///     The listener's proof must hold for the newest launcher and the recommended desktop entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('fcitx types Pinyin and Shuangpin through hidden KWin', () => { });
/// ```
#[test]
#[ignore = "needs kwin_wayland, fcitx5 and Qt 6; run via the test.kwin.input-method Pants target"]
fn fcitx_types_pinyin_and_shuangpin_through_a_hidden_kwin() {
    let missing = missing_programs(&["g++", "pkg-config", "gdbus"]);
    assert!(
        missing.is_empty(),
        "an input method hidden-KWin test cannot run here: not found in PATH: {}; install g++, pkg-config and glib2",
        missing.join(", ")
    );
    let probe = build_probe(&std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")));
    let launcher = FcitxOptions {
        start: FcitxStart::WaylandLauncher,
        input_method: "pinyin",
        scale: 1.0,
        ..FcitxOptions::default()
    };
    one_ime_session(&probe, "ime-launcher-scale-1", launcher, "nihao", "你好");
    one_ime_session(
        &probe,
        "ime-launcher-scale-1.5",
        FcitxOptions {
            scale: 1.5,
            ..launcher
        },
        "nihao",
        "你好",
    );
    one_ime_session(
        &probe,
        "ime-launcher-scale-2",
        FcitxOptions {
            scale: 2.0,
            ..launcher
        },
        "nihao",
        "你好",
    );
    one_ime_session(
        &probe,
        "ime-fcitx5-desktop",
        FcitxOptions {
            start: FcitxStart::Fcitx5,
            ..launcher
        },
        "nihao",
        "你好",
    );
    one_ime_session(
        &probe,
        "ime-shuangpin",
        FcitxOptions {
            input_method: "shuangpin",
            ..launcher
        },
        "nihk",
        "你好",
    );
}
