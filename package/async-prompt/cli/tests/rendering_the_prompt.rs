#![cfg(unix)]

//! What:
//! Checks `async-prompt render`:
//! rows fit many window widths and stay whole segments,
//! a fresh result replaces its dimmed kept last value,
//! hostile text stays inert in every shell's encoding,
//! real bash counts the rendered prompt width like its visible text,
//! and the command line records the rows each prompt needed in the state file.
//! Why:
//! These are the render piece's promises in the accepted design,
//! and only real layout,
//! encoding,
//! bash and state files show them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/rendering-the-prompt.test.ts
//! ```

use monochromatic_empty_home as _;

mod render_fixtures;

/// Import the file functions.
/// What:
/// `fs` writes a configuration file and checks that a marker file was never created.
/// Why:
/// The command line test sets up a configuration folder,
/// and the hostile bash test checks command substitutions did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the owned path type.
/// What:
/// `PathBuf` is an owned file path whose bytes may be any the operating system allows.
/// Its sibling `Path` borrows a path.
/// Why:
/// Tests hold scratch paths and pass them to the render input and state reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the child process type.
/// What:
/// `Command` describes the built `async-prompt` program and its arguments.
/// Why:
/// The state-file update test runs the built binary rather than only the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the shell enum.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// Every test loops over shells for width and hostile-text encoding checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptShell } from '../src/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the pure render function.
/// What:
/// `render_the_prompt` builds encoded rows from one render request.
/// Why:
/// Layout,
/// style,
/// result-replacement and encoding tests call it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderThePrompt } from '../src/rendering_the_prompt/drawing_the_rows_from_the_parts.ts';
/// ```
use async_prompt::rendering_the_prompt::drawing_the_rows_from_the_parts::render_the_prompt;

/// Import the shell-name parser.
/// What:
/// `parse_prompt_shell` turns the command's `--shell` word into `PromptShell`.
/// Why:
/// One test checks the command line accepts each supported shell name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parsePromptShell } from '../src/rendering_the_prompt/what_render_is_given_and_gives.ts';
/// ```
use async_prompt::rendering_the_prompt::what_render_is_given_and_gives::parse_prompt_shell;

/// Import the branch value enum.
/// What:
/// `BranchFromHead` is a branch name or detached short object id.
/// Why:
/// The width test fills a known branch to make rows wrap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BranchFromHead } from '../src/reading_what_is_known_at_once/reading_the_branch_from_head.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::reading_the_branch_from_head::BranchFromHead;

/// Import the Git operation types.
/// What:
/// `OperationKind` and `OperationProgress` describe an unfinished operation and its step counts.
/// Why:
/// The width test fills a rebase with progress to draw its segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperationKind, OperationProgress } from '../src/reading_what_is_known_at_once/what_operation_is_in_progress.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::what_operation_is_in_progress::{
    OperationKind,
    OperationProgress,
};

/// Import the container marker enum.
/// What:
/// `ContainerOrNetworkNamespaceMarker` holds a detected container or namespace name.
/// Why:
/// The width test sets a container name to include its segment in the layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ContainerOrNetworkNamespaceMarker } from '../src/reading_what_is_known_at_once/reading_the_container_or_network_namespace_marker.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::reading_the_container_or_network_namespace_marker::ContainerOrNetworkNamespaceMarker;

/// Import the request type.
/// What:
/// `PromptRenderInput` holds all values a render reads.
/// Why:
/// Tests adjust its fields before calling `render_the_prompt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptRenderInput } from '../src/rendering_the_prompt/what_render_is_given_and_gives.ts';
/// ```
use async_prompt::rendering_the_prompt::what_render_is_given_and_gives::PromptRenderInput;

/// Import the state reader and writer.
/// What:
/// `read_kept_state` reads a folder's row counts and kept last values from its state file,
/// and `write_kept_state` replaces that file whole.
/// Why:
/// The command line tests check the recorded row count and seed an older remembered count before rendering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState, writeKeptState } from '../src/keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::{
    read_kept_state,
    write_kept_state,
};

/// Import the folder's kept state type.
/// What:
/// `KeptForFolder` holds the row counts by width and the last shown slow segment values.
/// Why:
/// A test seeds remembered rows and a kept slow value to check which row count a render reserves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptForFolder } from '../src/keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the fixture helpers.
/// What:
/// `RenderScratch`,
/// `configuration_from`,
/// `prompt_input`,
/// `visible_text_of_row`,
/// `visible_width_of_row`,
/// `strip_sgr`,
/// `bash_pty_output` and `screen_after` build folders and run checks,
/// and `ShownScreen` is what `screen_after` returns.
/// Why:
/// Every test uses the shared scratch folder and shell encoding helpers.
use crate::render_fixtures::{
    RenderScratch,
    ShownScreen,
    bash_pty_output,
    configuration_from,
    prompt_input,
    screen_after,
    strip_sgr,
    visible_text_of_row,
    visible_width_of_row,
};

/// What:
/// The shells every encoding test covers.
/// `[PromptShell; 4]` is a fixed array (siblings:
/// `Vec<PromptShell>`,
/// growable).
/// Why:
/// One loop checks all four shells' encoding rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_SHELLS: PromptShell[] = ['bash', 'zsh', 'fish', 'powershell'];
/// ```
const ALL_SHELLS: [PromptShell; 4] = [
    PromptShell::Bash,
    PromptShell::Zsh,
    PromptShell::Fish,
    PromptShell::PowerShell,
];

/// Every row fits many window widths and carries styled text.
#[test]
fn no_row_is_wider_than_the_window_over_many_widths() {
    // `scratch` owns the disposable folder for this test.
    let scratch: RenderScratch = RenderScratch::new("render-widths");
    // `config` is a configuration naming many known and slow segments.
    let config = configuration_from(
        &scratch,
        r#"{
            "lines": [
                {"start": ["folder", "git-branch", "git-operation", "bun", "git-status", "gcloud", "duration", "custom"], "end": ["clock", "character"]},
                {"start": ["shell", "character", "username", "hostname", "container", "jobs"]}
            ]
        }"#,
    );
    // `folder` is a long stand-in working folder with wide characters in its name.
    let folder: PathBuf = scratch.dir("a-very-long-folder-寬字-with-many-columns");
    // `home` is a home folder used to check `~` contraction is not needed here (folder is outside).
    let home: PathBuf = scratch.dir("home");
    // What:
    // `min_width` and `max_width` bound the loop; `2..=140` covers rows from the narrowest window
    // that can hold one wide character up to wide terminals.
    // Why:
    // Many widths catch wrapping and right-alignment boundary mistakes,
    // while a two-column character cannot fit a one-column window without being split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let width = 2; width <= 140; width++) { ... }
    // ```
    let min_width: usize = 2;
    let max_width: usize = 140;
    for width in min_width..=max_width {
        for shell in ALL_SHELLS {
            // `input` starts from the shared builder with this shell and width.
            let mut input: PromptRenderInput =
                prompt_input(config.clone(), folder.clone(), shell, width);
            input.home_folder = Some(home.clone());
            input.exit_status = 7;
            input.now_ms = 1_700_000_000_000;
            input.command_started_at_ms = Some(1_700_000_000_000 - 5_000);
            input.background_jobs = 2;
            input.known_at_once.git_branch = Some(BranchFromHead::OnBranch(String::from(
                "feature/a-hostile-branch-name-with-a-very-long-tail-$(id)-100%",
            )));
            input.known_at_once.git_operation = Some(
                async_prompt::reading_what_is_known_at_once::what_operation_is_in_progress::OperationInProgress {
                    kind: OperationKind::Rebase,
                    progress: Some(OperationProgress {
                        step: String::from("1"),
                        total: String::from("10"),
                    }),
                },
            );
            input.known_at_once.user_and_host.user = Some(String::from("alice"));
            input.known_at_once.user_and_host.host = Some(String::from("host"));
            input.known_at_once.container_or_network_namespace = Some(
                ContainerOrNetworkNamespaceMarker::Container(String::from("podman-box")),
            );
            input
                .results
                .insert(String::from("bun"), String::from("1.5.0"));
            input.results.insert(
                String::from("git-status"),
                String::from("main a very long status summary with staged 2 untracked 1"),
            );
            input
                .last_values
                .insert(String::from("gcloud"), String::from("a****z us-central1"));
            input
                .results
                .insert(String::from("custom"), String::from("custom text 100%"));
            // `answer` draws the prompt for this shell and width.
            let answer = render_the_prompt(&input);
            for row in &answer.rows {
                // `row_width` is the visible column count after dropping styles and shell markers.
                let row_width: usize = visible_width_of_row(shell, row);
                assert!(
                    row_width <= width,
                    "shell {shell:?} width {width}: row {row:?} takes {row_width} columns"
                );
            }
            if width >= 80 && shell == PromptShell::Fish {
                // At a wide width the styled rows must carry ANSI SGR style bytes.
                assert!(
                    answer.rows.iter().any(|row| return row.contains("\u{1b}[")),
                    "styled rows must contain ANSI SGR sequences: {:?}",
                    answer.rows
                );
            }
        }
    }
}

/// A fresh result replaces the dimmed kept last value of its segment.
#[test]
fn a_fresh_result_replaces_the_dimmed_last_value() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-fresh-result");
    // `folder` is the stand-in working folder.
    let folder: PathBuf = scratch.dir("work");
    // `config` draws only the bun slow segment.
    let config = configuration_from(&scratch, r#"{"lines": [{"start": ["bun"]}]}"#);
    // `input` is a fish prompt render with only a kept last value.
    let mut input: PromptRenderInput = prompt_input(config, folder, PromptShell::Fish, 80);
    input
        .last_values
        .insert(String::from("bun"), String::from("1.0.0"));
    // `old_answer` renders the dimmed kept last value.
    let old_answer = render_the_prompt(&input);
    assert_eq!(old_answer.rows.len(), 1, "one line yields one row");
    let old_row: &str = &old_answer.rows[0];
    assert!(
        old_row.contains("\u{1b}[1;2;35m"),
        "old value must keep its bold purple style and add dim: {old_row:?}"
    );
    assert!(
        visible_text_of_row(PromptShell::Fish, old_row).contains("v1.0.0"),
        "old value should be visible: {:?}",
        visible_text_of_row(PromptShell::Fish, old_row)
    );
    input
        .results
        .insert(String::from("bun"), String::from("2.0.0"));
    // `fresh_answer` renders the fresh result in place of the old value.
    let fresh_answer = render_the_prompt(&input);
    assert_eq!(fresh_answer.rows.len(), 1, "one line yields one row");
    let fresh_row: &str = &fresh_answer.rows[0];
    assert!(
        fresh_row.contains("\u{1b}[1;35m"),
        "fresh value must use the undimmed bold purple style: {fresh_row:?}"
    );
    assert!(
        !fresh_row.contains("\u{1b}[1;2;35m"),
        "fresh value must not stay dimmed: {fresh_row:?}"
    );
    let fresh_visible: String = visible_text_of_row(PromptShell::Fish, fresh_row);
    assert!(
        fresh_visible.contains("v2.0.0"),
        "fresh result should be visible: {fresh_visible:?}"
    );
    assert!(
        !fresh_visible.contains("v1.0.0"),
        "old value must be replaced: {fresh_visible:?}"
    );
}

/// A fresh empty result replaces the dimmed kept last value and clears its mark in every shell.
#[test]
fn an_empty_fresh_result_replaces_the_dimmed_last_value_in_every_shell() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-empty-fresh-result");
    // `folder` is the stand-in working folder.
    let folder: PathBuf = scratch.dir("work");
    // `config` draws only the bun slow segment.
    let config = configuration_from(&scratch, r#"{"lines": [{"start": ["bun"]}]}"#);
    // What:
    // `ALL_SHELLS` covers every shell the prompt draws for.
    // Why:
    // A fresh empty result must clear the mark in bash, zsh, fish and PowerShell alike.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const shell of ALL_SHELLS) { /* ... */ }
    // ```
    for shell in ALL_SHELLS {
        // What:
        // `baseline_input` has neither a fresh result nor a kept last value for bun.
        // Why:
        // Its rows are what a prompt with no bun value must show after the old mark clears.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const baselineInput = promptInput(config, folder, shell, 80);
        // ```
        let baseline_input: PromptRenderInput =
            prompt_input(config.clone(), folder.clone(), shell, 80);
        // `baseline_answer` is the render with no bun value at all.
        let baseline_answer = render_the_prompt(&baseline_input);
        // What:
        // `input` starts with only a kept last value for bun, as a previous prompt left it.
        // Why:
        // The next render with a fresh empty result must replace that kept value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = promptInput(config, folder, shell, 80);
        // input.lastValues.set('bun', '1.0.0');
        // ```
        let mut input: PromptRenderInput = prompt_input(config.clone(), folder.clone(), shell, 80);
        input
            .last_values
            .insert(String::from("bun"), String::from("1.0.0"));
        // `old_answer` renders the dimmed kept last value.
        let old_answer = render_the_prompt(&input);
        assert_ne!(
            old_answer.rows, baseline_answer.rows,
            "a kept last value must draw its dimmed segment for {shell:?}"
        );
        // What:
        // `old_visible` collects every old row's visible text.
        // `String` is owned growable text; its sibling `&str` would borrow one row only.
        // Why:
        // The test checks the old value is on the screen before the empty fresh result clears it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let oldVisible = '';
        // for (const row of oldAnswer.rows) oldVisible += visibleTextOfRow(shell, row);
        // ```
        let mut old_visible: String = String::new();
        for row in &old_answer.rows {
            // `.push_str(&...)` appends the borrowed visible row text to the owned buffer.
            old_visible.push_str(&visible_text_of_row(shell, row));
        }
        assert!(
            old_visible.contains("v1.0.0"),
            "the kept old value must be visible before the fresh result for {shell:?}: {old_visible:?}"
        );
        // What:
        // `.insert(String::from("bun"), String::new())` stores an empty fresh result for bun.
        // `String::new()` is an empty owned text; siblings are `&str` (borrowed) and `Vec<u8>` (bytes).
        // Why:
        // An empty fresh result means the check ran and had nothing to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // input.results.set('bun', '');
        // ```
        input.results.insert(String::from("bun"), String::new());
        // `cleared_answer` renders the prompt with the fresh empty result present.
        let cleared_answer = render_the_prompt(&input);
        assert_eq!(
            cleared_answer.rows, baseline_answer.rows,
            "an empty fresh result must clear the kept value and its mark for {shell:?}"
        );
    }
}

/// Hostile text stays inert in all four shell encodings and a declared custom segment is dimmed when old.
#[test]
fn hostile_text_stays_inert_in_every_shell_encoding() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-hostile");
    // `folder` is the stand-in working folder.
    let folder: PathBuf = scratch.dir("work");
    // `marker` is a path a command substitution in the hostile text would create if executed.
    let marker: PathBuf = scratch.path.join("must-not-exist");
    // What:
    // `hostile` holds command substitutions, backquotes, a percent escape, quotes, a newline, a carriage return and an escape sequence.
    // `format!` puts the marker path inside the command substitutions.
    // Why:
    // Every hostile boundary case in the design passes through visible names and shell encoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = join(scratch, 'must-not-exist');
    // const hostile = `$(touch ${marker}) ...`;
    // ```
    let marker_text: String = marker.display().to_string();
    let hostile: String = format!(
        "$(touch {marker_text}) `touch {marker_text}` 100% %F{{red}} it's \"quoted\" one\ntwo\rthree \u{1b}[2J"
    );
    // `config` draws the bun segment and the prompt character.
    let config = configuration_from(&scratch, r#"{"lines": [{"start": ["bun", "character"]}]}"#);
    // `home` is a disposable home folder for real bash.
    let home: PathBuf = scratch.dir("home");
    // What:
    // `wide_window` is twice the hostile text's character count,
    // and `.chars().count()` counts whole characters instead of bytes.
    // Why:
    // The marker path sits inside the text and grows with the checkout's folder depth,
    // so a fixed window width would wrap the line in a deeply nested worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wideWindow = hostile.length * 2;
    // ```
    let wide_window: usize = hostile.chars().count() * 2;
    for shell in ALL_SHELLS {
        // `input` uses the hostile text as bun's fresh result at a wide window.
        let mut input: PromptRenderInput =
            prompt_input(config.clone(), folder.clone(), shell, wide_window);
        input.results.insert(String::from("bun"), hostile.clone());
        // `answer` draws the encoded row for this shell.
        let answer = render_the_prompt(&input);
        assert_eq!(
            answer.rows.len(),
            1,
            "wide window keeps one row for {shell:?}"
        );
        let row: &str = &answer.rows[0];
        assert!(
            !row.contains('\n') && !row.contains('\r'),
            "no raw newline or carriage return may survive in {shell:?}: {row:?}"
        );
        assert!(
            !row.contains("\u{1b}[2J"),
            "the raw escape sequence must become visible in {shell:?}: {row:?}"
        );
        let visible: String = visible_text_of_row(shell, row);
        assert!(
            visible.contains("^J") && visible.contains("^M") && visible.contains("^[[2J"),
            "control characters must show as visible names in {shell:?}: {visible:?}"
        );
        match shell {
            // What:
            // `PromptShell::Bash` must place every ESC byte between Readline's `\x01` and `\x02` markers.
            // Why:
            // Readline counts only marked non-printing spans as zero width.
            PromptShell::Bash => {
                assert!(
                    row.contains('\u{1}') && row.contains('\u{2}'),
                    "bash row must carry readline markers: {row:?}"
                );
                // `inside_marker` is true while scanning between `\x01` and `\x02`.
                let mut inside_marker: bool = false;
                for character in row.chars() {
                    if character == '\u{1}' {
                        inside_marker = true;
                    } else if character == '\u{2}' {
                        inside_marker = false;
                    } else if character == '\u{1b}' {
                        assert!(
                            inside_marker,
                            "bash escape sequence outside readline markers: {row:?}"
                        );
                    }
                }
            }
            // What:
            // `PromptShell::Zsh` must place every ESC byte between `%{` and `%}` and double hostile percent signs.
            // Why:
            // Zsh's PROMPT counts `%{...%}` as zero width and reads `%%` as one literal percent.
            PromptShell::Zsh => {
                assert!(
                    row.contains("%{") && row.contains("%}"),
                    "zsh row must wrap styles in %{{%}} markers: {row:?}"
                );
                assert!(
                    row.contains("100%% %%F{red}"),
                    "zsh must double hostile percent signs: {row:?}"
                );
                let bytes: &[u8] = row.as_bytes();
                // `index` is the current byte index while scanning zsh markers.
                let mut index: usize = 0;
                // `inside_marker` is true between `%{` and `%}`.
                let mut inside_marker: bool = false;
                while index < bytes.len() {
                    if bytes[index] == b'%' && bytes.get(index + 1) == Some(&b'{') {
                        inside_marker = true;
                        index += 2;
                        continue;
                    }
                    if bytes[index] == b'%' && bytes.get(index + 1) == Some(&b'}') {
                        inside_marker = false;
                        index += 2;
                        continue;
                    }
                    if bytes[index] == 0x1b {
                        assert!(
                            inside_marker,
                            "zsh escape sequence outside %{{%}} markers: {row:?}"
                        );
                    }
                    index += 1;
                }
            }
            // What:
            // `PromptShell::Fish` and `PromptShell::PowerShell` keep ANSI SGR bytes without markers
            // and leave hostile visible text as it is.
            // Why:
            // Fish and PSReadLine skip SGR sequences as zero width themselves and evaluate no prompt text.
            PromptShell::Fish | PromptShell::PowerShell => {
                assert!(
                    row.contains("\u{1b}["),
                    "styled row must keep ANSI SGR bytes for {shell:?}: {row:?}"
                );
                assert!(
                    !row.contains('\u{1}') && !row.contains("%{"),
                    "neither shell adds non-printing markers: {row:?}"
                );
                assert!(
                    row.contains("100% %F{red}"),
                    "hostile percent text must stay as it is for {shell:?}: {row:?}"
                );
            }
        }
        if shell == PromptShell::Bash {
            // What:
            // Real bash receives this encoded row through the prompt variable and shows its prompt.
            // Why:
            // Proves bash neither runs the hostile substitutions nor changes the text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // bashPtyOutput(home, row, 'x', 200);
            // ```
            let _bash_output: Vec<u8> = bash_pty_output(&home, row, "x", 200);
            assert!(
                !marker.exists(),
                "bash executed a command substitution from the prompt: {marker:?}"
            );
        }
    }
    // A custom segment with no Starship default is plain when fresh and dim-only when old.
    let custom_config = configuration_from(&scratch, r#"{"lines": [{"start": ["custom"]}]}"#);
    let mut custom_input: PromptRenderInput =
        prompt_input(custom_config, folder, PromptShell::Fish, 80);
    custom_input
        .last_values
        .insert(String::from("custom"), String::from("OLD"));
    let custom_old = render_the_prompt(&custom_input);
    assert_eq!(custom_old.rows, vec![String::from("\u{1b}[2mOLD\u{1b}[0m")]);
    custom_input
        .results
        .insert(String::from("custom"), String::from("NEW"));
    let custom_fresh = render_the_prompt(&custom_input);
    assert_eq!(custom_fresh.rows, vec![String::from("NEW")]);
}

/// The terminal's parameter for dim text.
const DIM: &str = "2";

/// The terminal's parameter for red text.
const RED: &str = "31";

/// Every segment whose value can arrive late,
/// and one that a person configured.
const LATE_SEGMENTS: [&str; 16] = [
    "git-status",
    "gcloud",
    "bun",
    "nodejs",
    "rust",
    "zig",
    "python",
    "kotlin",
    "c",
    "java",
    "gradle",
    "deno",
    "terraform",
    "typst",
    "package",
    "custom",
];

/// Whether a row turns on one look of the terminal anywhere,
/// such as `DIM` or `RED`.
fn row_has_look(
    row: &str,
    look: &str,
) -> bool {
    // `split("\u{1b}[")` cuts the row at each opening of an escape sequence, and `skip(1)` leaves out the text before the first.
    return row.split("\u{1b}[").skip(1).any(|piece| {
        // `split_once('m')` takes the parameters of a colour sequence; another sequence has none to look at.
        let Some((parameters, _text)) = piece.split_once('m') else {
            return false;
        };
        return parameters
            .split(';')
            // A number behind `38` or `48` belongs to a colour, such as the `2` in `38;2;0;147;167`.
            .take_while(|parameter| return *parameter != "38" && *parameter != "48")
            .any(|parameter| return parameter == look);
    });
}

/// Dim says that a value is not fresh,
/// and nothing else.
///
/// The owner on 2026-12-31:
/// "Drop dimming from everything except 'value not fresh' in async-prompt",
/// "Can't have
/// collision like that."
/// Starship dims some segments for their look alone,
/// so a style copied from it would bring the
/// collision back.
#[test]
fn only_a_value_that_is_not_fresh_is_dim() {
    // `scratch` owns this test's disposable configuration folder.
    let scratch: RenderScratch = RenderScratch::new("dim-means-not-fresh");
    // `folder` is the stand-in working folder every render shows.
    let folder: PathBuf = scratch.dir("work");
    for name in LATE_SEGMENTS {
        // `config` draws only this slow segment.
        let config = configuration_from(
            &scratch,
            &format!(r#"{{"lines": [{{"start": ["{name}"]}}]}}"#),
        );
        // `input` starts with only the kept last value.
        let mut input: PromptRenderInput =
            prompt_input(config, folder.clone(), PromptShell::Fish, 80);
        input
            .last_values
            .insert(String::from(name), String::from("1.0.0"));
        let old_rows: Vec<String> = render_the_prompt(&input).rows;
        assert!(
            old_rows.iter().any(|row| return row_has_look(row, DIM)),
            "the kept last value of {name} must be dim: {old_rows:?}"
        );
        input
            .results
            .insert(String::from(name), String::from("1.0.0"));
        let fresh_rows: Vec<String> = render_the_prompt(&input).rows;
        assert!(
            !fresh_rows.iter().any(|row| return row_has_look(row, DIM)),
            "the fresh value of {name} must not be dim: {fresh_rows:?}"
        );
    }
    // `known_config` draws every segment whose value is known at once, which is therefore always fresh.
    let known_config = configuration_from(
        &scratch,
        r#"{"lines": [{"start": ["folder", "git-branch", "user", "host", "container", "netns", "jobs", "duration", "shell", "character"], "end": ["clock"]}]}"#,
    );
    for marker in [
        ContainerOrNetworkNamespaceMarker::Container(String::from("podman")),
        ContainerOrNetworkNamespaceMarker::NetworkNamespace(String::from("vpn")),
    ] {
        let mut input: PromptRenderInput =
            prompt_input(known_config.clone(), folder.clone(), PromptShell::Fish, 200);
        input.known_at_once.git_branch = Some(BranchFromHead::OnBranch(String::from("main")));
        input.known_at_once.user_and_host.user = Some(String::from("someone"));
        input.known_at_once.user_and_host.host = Some(String::from("elsewhere"));
        input.known_at_once.container_or_network_namespace = Some(marker.clone());
        input.background_jobs = 2;
        input.now_ms = 1_700_000_000_000;
        input.command_started_at_ms = Some(input.now_ms - 5_000);
        let rows: Vec<String> = render_the_prompt(&input).rows;
        // The rows hold what is being checked: a segment that was not drawn proves nothing.
        let visible: String = rows
            .iter()
            .map(|row| return visible_text_of_row(PromptShell::Fish, row))
            .collect();
        for shown in ["main", "someone", "elsewhere"] {
            assert!(
                visible.contains(shown),
                "{shown} must be drawn: {visible:?}"
            );
        }
        assert!(
            visible.contains("[podman]") || visible.contains("[vpn]"),
            "{marker:?} must be drawn: {visible:?}"
        );
        assert!(
            !rows.iter().any(|row| return row_has_look(row, DIM)),
            "a value known at once is fresh and must not be dim: {rows:?}"
        );
    }
}

/// Red says that something is wrong,
/// and nothing else.
///
/// The owner on 2026-12-31:
/// "drop plain red from everything except where indicating something is wrong in
/// async-prompt".
/// Starship paints many segments red for their look alone.
#[test]
fn only_something_wrong_is_red() {
    // `scratch` owns this test's disposable configuration folder.
    let scratch: RenderScratch = RenderScratch::new("red-means-wrong");
    // `is_red` draws one prompt and answers whether anything in it is red.
    let is_red = |input: &PromptRenderInput| -> bool {
        return render_the_prompt(input)
            .rows
            .iter()
            .any(|row| return row_has_look(row, RED));
    };
    // `folder` is the stand-in working folder most renders show.
    let folder: PathBuf = scratch.dir("work");
    for name in LATE_SEGMENTS {
        // `config` draws only this slow segment.
        let config = configuration_from(
            &scratch,
            &format!(r#"{{"lines": [{{"start": ["{name}"]}}]}}"#),
        );
        let mut input: PromptRenderInput =
            prompt_input(config, folder.clone(), PromptShell::Fish, 80);
        // Staged, changed and untracked files are ordinary work.
        let value: &str = if name == "git-status" { "!+?" } else { "1.0.0" };
        input
            .last_values
            .insert(String::from(name), String::from(value));
        assert!(!is_red(&input), "the kept value of {name} must not be red");
        input
            .results
            .insert(String::from(name), String::from(value));
        assert!(!is_red(&input), "the fresh value of {name} must not be red");
        if name == "git-status" {
            input.results.insert(String::from(name), String::from("=?"));
            assert!(is_red(&input), "files in conflict must be red");
        }
    }
    // `known_config` draws every segment whose value is known at once.
    let known_config = configuration_from(
        &scratch,
        r#"{"lines": [{"start": ["folder", "git-branch", "user", "host", "container", "netns", "jobs", "duration", "shell", "character"], "end": ["clock"]}]}"#,
    );
    for marker in [
        ContainerOrNetworkNamespaceMarker::Container(String::from("podman")),
        ContainerOrNetworkNamespaceMarker::NetworkNamespace(String::from("vpn")),
    ] {
        // `/` cannot be written by an ordinary user, so its folder segment carries the lock.
        for shown_folder in [folder.clone(), PathBuf::from("/")] {
            let mut input: PromptRenderInput =
                prompt_input(known_config.clone(), shown_folder, PromptShell::Fish, 200);
            input.known_at_once.git_branch = Some(BranchFromHead::OnBranch(String::from("main")));
            input.known_at_once.user_and_host.user = Some(String::from("root"));
            input.known_at_once.user_and_host.host = Some(String::from("elsewhere"));
            input.known_at_once.container_or_network_namespace = Some(marker.clone());
            input.user_is_root = true;
            input.background_jobs = 2;
            input.now_ms = 1_700_000_000_000;
            input.command_started_at_ms = Some(input.now_ms - 5_000);
            input.exit_status = 0;
            assert!(!is_red(&input), "nothing is wrong, so nothing may be red");
            input.exit_status = 1;
            assert!(is_red(&input), "a command that failed must be red");
        }
    }
}

/// The branch `git status` named is drawn like one read from `HEAD`,
/// wins over what `HEAD` gave,
/// and is not shown before it arrived.
#[test]
fn the_branch_git_status_named_wins_over_head() {
    // `scratch` owns this test's disposable folders.
    let scratch: RenderScratch = RenderScratch::new("branch-from-status");
    let folder: PathBuf = scratch.dir("repo");
    let config = configuration_from(
        &scratch,
        r#"{"lines": [{"start": ["git-branch"], "end": []}]}"#,
    );
    // `drawn` renders the one row for what `HEAD` gave and what `git status` named.
    let drawn = |from_head: Option<&str>, from_status: Option<&str>| -> String {
        let mut input: PromptRenderInput =
            prompt_input(config.clone(), folder.clone(), PromptShell::Fish, 100);
        input.known_at_once.git_branch =
            from_head.map(|name| return BranchFromHead::OnBranch(String::from(name)));
        if let Some(name) = from_status {
            input
                .results
                .insert(String::from("git-branch"), String::from(name));
        }
        return render_the_prompt(&input).rows.join("\n");
    };
    let read_from_head: String = drawn(Some("main"), None);
    assert!(read_from_head.contains("main"), "{read_from_head:?}");
    // The placeholder of a reftable repository gives no branch from `HEAD`.
    assert_eq!(drawn(None, Some("main")), read_from_head);
    assert_eq!(drawn(Some("old"), Some("main")), read_from_head);
    assert!(!drawn(None, None).contains("main"));
}

/// The owner's observed row draws its segments with single spaces and the clock at the right edge.
#[test]
fn the_owner_row_draws_single_spaces_between_segments_and_keeps_the_clock_at_the_right_edge() {
    // `scratch` owns this test's disposable folders.
    let scratch: RenderScratch = RenderScratch::new("owner-row-spacing");
    // `home` is the disposable home folder the folder segment contracts to `~`.
    let home: PathBuf = scratch.dir("home");
    // `folder` is the working folder `~/Monochromatic` the owner's row shows.
    let folder: PathBuf = scratch.dir("home/Monochromatic");
    // What:
    // `config` places the owner's segments on one line with the clock in its end group.
    // Why:
    // This reproduces the row the owner reported doubled spaces on.
    let config = configuration_from(
        &scratch,
        r#"{"lines": [{"start": ["folder", "git-branch", "git-status", "bun", "gcloud"], "end": ["clock"]}]}"#,
    );
    // `window_width` leaves room for right-alignment padding before the clock.
    let window_width: usize = 100;
    // `input` renders the row for fish with fixed status, version and cloud values.
    let mut input: PromptRenderInput =
        prompt_input(config, folder, PromptShell::Fish, window_width);
    input.home_folder = Some(home);
    input.exit_status = 0;
    input.known_at_once.git_branch = Some(BranchFromHead::OnBranch(String::from("main")));
    input
        .results
        .insert(String::from("git-status"), String::from("$?"));
    input
        .results
        .insert(String::from("bun"), String::from("1.5.0"));
    input
        .last_values
        .insert(String::from("gcloud"), String::from("b*(x25)m us-east1"));
    // `answer` draws the owner's row.
    let answer = render_the_prompt(&input);
    assert_eq!(answer.rows.len(), 1, "one configured line draws one row");
    // `visible_row` is the row's decoded visible text as the terminal shows it.
    let visible_row: String = visible_text_of_row(PromptShell::Fish, &answer.rows[0]);
    // What:
    // `expected_prefix` is the owner's row through the cloud segment with single spaces,
    // before the right-aligned clock and its padding.
    // Why:
    // The test checks the segment spacing and symbol run collapse without fixing the clock moment.
    let expected_prefix: &str =
        "~/Monochromatic on  main [$?] via 🥟 v1.5.0 on ☁️ b*(x25)m(us-east1)";
    let clock_width: usize = "HH:MM:SS".len();
    let clock_start: usize = visible_row.len() - clock_width;
    let before_clock: &str = visible_row[..clock_start].trim_end();
    assert_eq!(
        before_clock, expected_prefix,
        "the segment row must have one space between segments and one after the cloud: {visible_row:?}"
    );
    let clock_text: &str = &visible_row[clock_start..];
    let clock_bytes: &[u8] = clock_text.as_bytes();
    let clock_shape_matches: bool = clock_bytes.iter().enumerate().all(|(index, byte)| {
        if index == 2 || index == 5 {
            return *byte == b':';
        }
        return byte.is_ascii_digit();
    });
    assert!(
        clock_shape_matches,
        "the right edge must hold the clock with no trailing space: {visible_row:?}"
    );
    assert!(
        !visible_row.ends_with(' '),
        "the last segment must end with no trailing space: {visible_row:?}"
    );
    let visible_width: usize = visible_width_of_row(PromptShell::Fish, &answer.rows[0]);
    assert!(
        visible_width <= window_width,
        "the row must fit the window: {visible_row:?}"
    );
}

/// Every shell's character row leaves one space before typed text,
/// and no other row ends with a space.
#[test]
fn the_character_row_leaves_one_space_before_typed_text_in_every_shell() {
    // `scratch` owns this test's disposable folders.
    let scratch: RenderScratch = RenderScratch::new("render-character-space");
    // `folder` is the stand-in working folder.
    let folder: PathBuf = scratch.dir("work");
    // `home` is a disposable home folder for the real bash check.
    let home: PathBuf = scratch.dir("home");
    // `config` places the clock at the right edge of the first row and shell and character on the last row.
    let config = configuration_from(
        &scratch,
        r#"{"lines": [{"start": ["folder"], "end": ["clock"]}, {"start": ["shell", "character"]}]}"#,
    );
    // `window_width` is wide enough for both rows and the right-aligned clock.
    let window_width: usize = 80;
    // `typed` is the text a person types after the prompt character without Enter.
    let typed: &str = "ls";
    for shell in ALL_SHELLS {
        // `input` renders the two configured rows for this shell.
        let input: PromptRenderInput =
            prompt_input(config.clone(), folder.clone(), shell, window_width);
        // `answer` holds the encoded rows for this shell.
        let answer = render_the_prompt(&input);
        assert_eq!(
            answer.rows.len(),
            2,
            "two lines draw two rows for {shell:?}"
        );
        // `clock_row` is the first row decoded as the shell draws it.
        let clock_row: String = visible_text_of_row(shell, &answer.rows[0]);
        assert!(
            !clock_row.ends_with(' '),
            "the clock row must end with no trailing space for {shell:?}: {clock_row:?}"
        );
        assert_eq!(
            visible_width_of_row(shell, &answer.rows[0]),
            window_width,
            "the clock must touch the right edge for {shell:?}: {clock_row:?}"
        );
        // `character_row` is the last row decoded as the shell draws it.
        let character_row: String = visible_text_of_row(shell, &answer.rows[1]);
        // What:
        // `expected_character_row` is the shell name, one gap, the prompt character and its one trailing space.
        // `String` is owned text (sibling: `&str`, borrowed).
        // Why:
        // The test checks the exact spacing before typed text for this shell.
        let expected_character_row: String = format!("{} ❯ ", shell_name(shell));
        assert_eq!(
            character_row, expected_character_row,
            "the character row must leave one space after the prompt character for {shell:?}"
        );
        // What:
        // `typed_row` appends the typed text to the encoded prompt row as the shell prints it.
        // Why:
        // Decoding it shows the typed text stands one space after the prompt character.
        let typed_row: String = format!("{}{typed}", answer.rows[1]);
        let typed_visible: String = visible_text_of_row(shell, &typed_row);
        assert_eq!(
            typed_visible,
            format!("{expected_character_row}{typed}"),
            "typed text must start one space after the prompt character for {shell:?}"
        );
        if shell == PromptShell::Bash {
            // `bash_output` is the real interactive bash output after typing at this rendered row.
            let bash_output: Vec<u8> =
                bash_pty_output(&home, &answer.rows[1], typed, window_width as u16);
            // `bash_text` is bash's output decoded as visible text.
            let bash_text: String = String::from_utf8_lossy(&strip_sgr(&bash_output)).into_owned();
            assert!(
                bash_text.contains(&format!("❯ {typed}")),
                "real bash must echo typed text one space after the prompt character: {bash_text:?}"
            );
        }
    }
}

/// What:
/// Returns the short shell name the owner chose for a shell.
/// `PromptShell` is copied because it is a small Copy enum (sibling:
/// `&PromptShell`,
/// borrowed);
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// The spacing test compares each shell's rendered row with that shell's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellName(shell: PromptShell): string {
///   return { bash: 'ba', zsh: 'z', fish: 'fi', powershell: 'pw' }[shell];
/// }
/// ```
fn shell_name(shell: PromptShell) -> &'static str {
    // `match shell` selects the short name the owner chose for this shell.
    return match shell {
        PromptShell::Bash => "ba",
        PromptShell::Zsh => "z",
        PromptShell::Fish => "fi",
        PromptShell::PowerShell => "pw",
    };
}

/// Real bash counts render's marked style bytes as zero width,
/// matching its visible prompt text.
#[test]
fn real_bash_counts_the_prompt_width_as_the_visible_text() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-bash-width");
    // `folder` is the stand-in working folder.
    let folder: PathBuf = scratch.dir("work");
    // `home` is a disposable home folder for bash.
    let home: PathBuf = scratch.dir("home");
    // `config` draws just the prompt character.
    let config = configuration_from(&scratch, r#"{"lines": [{"start": ["character"]}]}"#);
    // `input` encodes the prompt character row for bash at a wide layout width.
    let input: PromptRenderInput = prompt_input(config, folder, PromptShell::Bash, 80);
    // `answer` holds the bash-encoded row with readline markers around its SGR style.
    let answer = render_the_prompt(&input);
    assert_eq!(answer.rows.len(), 1, "one character line yields one row");
    let rendered_row: &str = &answer.rows[0];
    // `visible_prompt` is the text bash should count as the prompt's width.
    let visible_prompt: String = visible_text_of_row(PromptShell::Bash, rendered_row);
    assert_eq!(visible_prompt, "❯ ", "rendered prompt character text");
    // What:
    // `typed` is 18 `a` characters; with the two-column prompt and its space the line exactly fills a 20-column window.
    // Why:
    // Readline's wrap handling at that boundary differs if it counts style bytes as columns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const typed = 'a'.repeat(18);
    // ```
    let typed: String = String::from("aaaaaaaaaaaaaaaaaa");
    // `styled_screen` is what a terminal shows after bash's real output with render's marked prompt value.
    // The screens are compared and not the bytes: bash before 5.3 patch 17 (Ubuntu 26.04 ships patch 9) prints the
    // styled prompt a second time from the first column while the text arrives, and the screen is the same.
    let styled_screen: ShownScreen =
        screen_after(&bash_pty_output(&home, rendered_row, &typed, 20), 20);
    // `plain_screen` is the same with the same visible prompt and no styles.
    let plain_screen: ShownScreen =
        screen_after(&bash_pty_output(&home, &visible_prompt, &typed, 20), 20);
    assert_eq!(
        styled_screen, plain_screen,
        "bash counted the marked style bytes differently from the visible text"
    );
    // What:
    // `unmarked` is the same render output with Readline's markers removed, a positive control.
    // Why:
    // A test that cannot see a wrong width would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unmarked = renderedRow.replace(/[\\x01\\x02]/g, '');
    // ```
    let unmarked: String = rendered_row
        .chars()
        .filter(|character| return *character != '\u{1}' && *character != '\u{2}')
        .collect();
    let wrong_screen: ShownScreen =
        screen_after(&bash_pty_output(&home, &unmarked, &typed, 20), 20);
    assert_ne!(
        plain_screen, wrong_screen,
        "the probe must notice a prompt whose style bytes are not marked"
    );
}

/// The command line shows both configured rows on the first prompt and records the row count.
#[test]
fn render_command_line_shows_known_rows_and_records_their_count() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-command-line");
    // `folder` is the stand-in working folder the command runs in.
    let folder: PathBuf = scratch.dir("work");
    // `home` is the disposable home folder.
    let home: PathBuf = scratch.dir("home");
    // `config_root` is the XDG config folder root.
    let config_root: PathBuf = scratch.dir("config-root");
    // `config_folder` is the configuration folder `async-prompt` reads under `config_root`.
    let config_folder: PathBuf = config_root.join("monochromatic-dev").join("async-prompt");
    // `fs::create_dir_all(&config_folder)` creates the nested configuration folder.
    fs::create_dir_all(&config_folder).expect("make configuration folder");
    // `fs::write(...)` writes two configured lines that always occupy two rows.
    fs::write(
        config_folder.join("prompt.jsonc"),
        r#"{"lines": [{"start": ["character"]}, {"start": ["shell"]}]}"#,
    )
    .expect("write configuration");
    // `state_root` is the XDG state folder root.
    let state_root: PathBuf = scratch.dir("state-root");
    // `state_folder` is the state folder `async-prompt` reads under `state_root`.
    let state_folder: PathBuf = state_root.join("monochromatic-dev").join("async-prompt");
    // `binary` is the built program's path Cargo chose for this test.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // What:
    // `run_render_once` starts the built binary with the test's own environment and a 40-column window.
    // `Output` holds its exit status and both output streams.
    // Why:
    // Each call is one prompt render against the same folder and state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runRenderOnce = (): Output => spawnSync(binary, ['render', '--shell', 'bash', '--window-width', '40', '--exit-status', '0'], { env, cwd });
    // ```
    let run_render_once = || -> Output {
        // `command` describes starting the built `async-prompt` program.
        let mut command: Command = Command::new(binary);
        // `.args([...])` passes the render subcommand and its options directly, with no shell between.
        command.args([
            "render",
            "--shell",
            "bash",
            "--window-width",
            "40",
            "--exit-status",
            "0",
        ]);
        // `.env_clear()` keeps the test process's environment out of the child.
        command.env_clear();
        // `.env(...)` gives the child its disposable HOME, configuration and state roots and a usable PATH.
        command.env("HOME", &home);
        command.env("XDG_CONFIG_HOME", &config_root);
        command.env("XDG_STATE_HOME", &state_root);
        command.env("PATH", "/usr/bin:/bin");
        // `.current_dir(&folder)` makes the child render the stand-in working folder.
        command.current_dir(&folder);
        // `.output()` waits for the program and returns its output.
        return command.output().expect("start async-prompt render");
    };
    // `first` is the first render in a folder with no state count at width 40.
    let first: Output = run_render_once();
    assert!(
        first.status.success(),
        "first render failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    // `first_stdout` is the first render's printed rows as text.
    let first_stdout: String = String::from_utf8_lossy(&first.stdout).into_owned();
    // What:
    // `first_lines` splits the output into its printed row lines, dropping one trailing empty piece.
    // Why:
    // The first prompt in a new folder reserves the rows known at once, so both configured rows print uncut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLines = firstStdout.trimEnd().split('\\n');
    // ```
    let first_lines: Vec<&str> = first_stdout.trim_end_matches('\n').split('\n').collect();
    assert_eq!(
        first_lines.len(),
        2,
        "first render in a new folder shows both known rows: {first_stdout:?}"
    );
    assert!(
        !visible_text_of_row(PromptShell::Bash, first_lines[0]).ends_with('…'),
        "the first known row must not be cut: {:?}",
        visible_text_of_row(PromptShell::Bash, first_lines[0])
    );
    assert!(
        !visible_text_of_row(PromptShell::Bash, first_lines[1]).ends_with('…'),
        "the character row must not be cut: {:?}",
        visible_text_of_row(PromptShell::Bash, first_lines[1])
    );
    // `kept` is the state file read after the first render recorded the rows it needed.
    let kept = read_kept_state(&folder, &state_folder);
    assert_eq!(
        kept.rows_by_width.get(&40).copied(),
        Some(2),
        "the state file must record the two rows the layout needed at width 40"
    );
    // `second` is the next render at the same width with the recorded reserved count.
    let second: Output = run_render_once();
    assert!(
        second.status.success(),
        "second render failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    let second_stdout: String = String::from_utf8_lossy(&second.stdout).into_owned();
    // `second_lines` splits the second output into its printed row lines.
    let second_lines: Vec<&str> = second_stdout.trim_end_matches('\n').split('\n').collect();
    assert_eq!(
        second_lines.len(),
        2,
        "the next prompt reserves two rows and prints both: {second_stdout:?}"
    );
    assert!(
        !visible_text_of_row(PromptShell::Bash, second_lines[1]).ends_with('…'),
        "the fitting layout must not be cut: {second_stdout:?}"
    );
}

/// A render raises a smaller remembered row count to the rows the current prompt draws.
#[test]
fn render_command_line_raises_a_smaller_remembered_row_count() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-command-line-smaller-remembered");
    // `folder` is the stand-in working folder the command runs in.
    let folder: PathBuf = scratch.dir("work");
    // `home` is the disposable home folder.
    let home: PathBuf = scratch.dir("home");
    // `config_root` is the XDG config folder root.
    let config_root: PathBuf = scratch.dir("config-root");
    // `config_folder` is the configuration folder `async-prompt` reads under `config_root`.
    let config_folder: PathBuf = config_root.join("monochromatic-dev").join("async-prompt");
    fs::create_dir_all(&config_folder).expect("make configuration folder");
    // Two configured lines always need two rows at once.
    fs::write(
        config_folder.join("prompt.jsonc"),
        r#"{"lines": [{"start": ["character"]}, {"start": ["shell"]}]}"#,
    )
    .expect("write configuration");
    // `state_root` is the XDG state folder root.
    let state_root: PathBuf = scratch.dir("state-root");
    // `state_folder` is the state folder `async-prompt` reads and writes under `state_root`.
    let state_folder: PathBuf = state_root.join("monochromatic-dev").join("async-prompt");
    // What:
    // `remembered` is the old folder state with only one row remembered at width 40.
    // Its sibling from disk is read by `read_kept_state`; this owned record is handed back to its writer.
    // Why:
    // A shell whose state remembers fewer rows than the prompt knows must reserve the rows known now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remembered = { rowsByWidth: new Map([[40, 1]]), lastValues: new Map() };
    // ```
    let mut remembered: KeptForFolder = KeptForFolder::default();
    remembered.rows_by_width.insert(40, 1);
    write_kept_state(&folder, &state_folder, &remembered).expect("write remembered state");
    // `binary` is the built program's path Cargo chose for this test.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // `command` describes starting the built `async-prompt` program for one render.
    let mut command: Command = Command::new(binary);
    command.args([
        "render",
        "--shell",
        "bash",
        "--window-width",
        "40",
        "--exit-status",
        "0",
    ]);
    command.env_clear();
    command.env("HOME", &home);
    command.env("XDG_CONFIG_HOME", &config_root);
    command.env("XDG_STATE_HOME", &state_root);
    command.env("PATH", "/usr/bin:/bin");
    command.current_dir(&folder);
    // `output` is the first render's finished streams.
    let output: Output = command.output().expect("start async-prompt render");
    assert!(
        output.status.success(),
        "render failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // `stdout` is the render's printed rows as text.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `lines` splits the output into its printed row lines.
    let lines: Vec<&str> = stdout.trim_end_matches('\n').split('\n').collect();
    assert_eq!(
        lines.len(),
        2,
        "a smaller remembered count still shows both rows known at once: {stdout:?}"
    );
    assert!(
        !visible_text_of_row(PromptShell::Bash, lines[0]).ends_with('…'),
        "the character row must not be cut when remembered rows are fewer: {stdout:?}"
    );
    // `kept` is the state file after the render raised the remembered count to the two rows drawn.
    let kept = read_kept_state(&folder, &state_folder);
    assert_eq!(
        kept.rows_by_width.get(&40).copied(),
        Some(2),
        "the state file must record the two rows drawn at width 40"
    );
}

/// A render keeps every wrapped row and records the count the prompt needed in the folder's state.
#[test]
fn render_command_line_keeps_a_larger_remembered_row_count() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-command-line-larger-remembered");
    // `folder` is the stand-in working folder the command runs in.
    let folder: PathBuf = scratch.dir("work");
    // `home` is the disposable home folder.
    let home: PathBuf = scratch.dir("home");
    // `config_root` is the XDG config folder root.
    let config_root: PathBuf = scratch.dir("config-root");
    // `config_folder` is the configuration folder `async-prompt` reads under `config_root`.
    let config_folder: PathBuf = config_root.join("monochromatic-dev").join("async-prompt");
    fs::create_dir_all(&config_folder).expect("make configuration folder");
    // The long folder and old slow status value wrap across rows above the shell and character row.
    fs::write(
        config_folder.join("prompt.jsonc"),
        r#"{"lines": [{"start": ["folder", "git-status"]}, {"start": ["shell", "character"]}]}"#,
    )
    .expect("write configuration");
    // `state_root` is the XDG state folder root.
    let state_root: PathBuf = scratch.dir("state-root");
    // `state_folder` is the state folder `async-prompt` reads and writes under `state_root`.
    let state_folder: PathBuf = state_root.join("monochromatic-dev").join("async-prompt");
    // `remembered` is the old folder state that remembered three rows and an old status value.
    let mut remembered: KeptForFolder = KeptForFolder::default();
    remembered.rows_by_width.insert(40, 3);
    remembered.last_values.insert(
        String::from("git-status"),
        String::from("main staged 2 changed 3 untracked 4"),
    );
    write_kept_state(&folder, &state_folder, &remembered).expect("write remembered state");
    // `binary` is the built program's path Cargo chose for this test.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // `command` describes starting the built `async-prompt` program for one render.
    let mut command: Command = Command::new(binary);
    command.args([
        "render",
        "--shell",
        "bash",
        "--window-width",
        "40",
        "--exit-status",
        "0",
    ]);
    command.env_clear();
    command.env("HOME", &home);
    command.env("XDG_CONFIG_HOME", &config_root);
    command.env("XDG_STATE_HOME", &state_root);
    command.env("PATH", "/usr/bin:/bin");
    command.current_dir(&folder);
    // `output` is the render's finished streams.
    let output: Output = command.output().expect("start async-prompt render");
    assert!(
        output.status.success(),
        "render failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // `stdout` is the render's printed rows as text.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `lines` splits the output into its printed row lines.
    let lines: Vec<&str> = stdout.trim_end_matches('\n').split('\n').collect();
    let visible_rows: Vec<String> = lines
        .iter()
        .map(|line| return visible_text_of_row(PromptShell::Bash, line))
        .collect();
    assert!(
        visible_rows.len() >= 3,
        "the wrapped folder, status and character rows all show: {stdout:?}"
    );
    assert!(
        !visible_rows.iter().any(|row| return row.contains('…')),
        "no row may be cut with a mark: {stdout:?}"
    );
    let joined_rows: String = visible_rows.concat();
    assert!(
        joined_rows.contains("main staged 2 changed 3 untracked 4"),
        "every character of the old status must show across the wrapped rows: {stdout:?}"
    );
    let last_row: &str = visible_rows.last().expect("the character row is printed");
    assert!(
        last_row.contains("ba") && last_row.contains('❯'),
        "the character row stays as the last row: {stdout:?}"
    );
    // `kept` is the state file after the render recorded the rows the wrapped layout needed.
    let kept = read_kept_state(&folder, &state_folder);
    assert_eq!(
        kept.rows_by_width.get(&40).copied(),
        Some(lines.len()),
        "the state file records the content row count for the next prompt"
    );
}

/// Bash and PowerShell reserve the remembered rows even when the prompt draws fewer rows,
/// and each draw records the smaller count it actually needed.
/// Zsh and fish grow their own prompt,
/// so they draw just the rows the content needs.
#[test]
fn render_command_line_reserves_remembered_rows_above_fewer_content_rows() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-command-line-remembered-rows");
    // `folder` is the stand-in working folder the command runs in.
    let folder: PathBuf = scratch.dir("work");
    // `home` is the disposable home folder.
    let home: PathBuf = scratch.dir("home");
    // `config_root` is the XDG config folder root.
    let config_root: PathBuf = scratch.dir("config-root");
    // `config_folder` is the configuration folder `async-prompt` reads under `config_root`.
    let config_folder: PathBuf = config_root.join("monochromatic-dev").join("async-prompt");
    fs::create_dir_all(&config_folder).expect("make configuration folder");
    // The clock line and the shell-and-character line always draw two content rows at once.
    fs::write(
        config_folder.join("prompt.jsonc"),
        r#"{"lines": [{"start": ["clock"]}, {"start": ["shell", "character"]}]}"#,
    )
    .expect("write configuration");
    // `state_root` is the XDG state folder root.
    let state_root: PathBuf = scratch.dir("state-root");
    // `state_folder` is the state folder `async-prompt` reads and writes under `state_root`.
    let state_folder: PathBuf = state_root.join("monochromatic-dev").join("async-prompt");
    // `remembered_count` is the row count the folder remembered from an earlier prompt.
    let remembered_count: usize = 6;
    // `content_count` is the two content rows this configuration draws at once.
    let content_count: usize = 2;
    // `binary` is the built program's path Cargo chose for this test.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // What:
    // `cases` pairs each shell's command word and enum with the rows it should print and its marker.
    // Why:
    // Bash and PowerShell reserve the remembered count while zsh and fish draw only their content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = [['bash', 'bash', 6, 'ba'], ['powershell', 'powershell', 6, 'pw'], ['zsh', 'zsh', 2, 'z'], ['fish', 'fish', 2, 'fi']];
    // ```
    let cases: [(&str, PromptShell, usize, &str); 4] = [
        ("bash", PromptShell::Bash, remembered_count, "ba"),
        (
            "powershell",
            PromptShell::PowerShell,
            remembered_count,
            "pw",
        ),
        ("zsh", PromptShell::Zsh, 2, "z"),
        ("fish", PromptShell::Fish, 2, "fi"),
    ];
    for (shell_word, shell, expected_rows, marker) in cases {
        // `remembered` seeds six remembered rows at width 40 before this shell's render.
        let mut remembered: KeptForFolder = KeptForFolder::default();
        remembered.rows_by_width.insert(40, remembered_count);
        write_kept_state(&folder, &state_folder, &remembered).expect("write remembered state");
        // `command` describes starting the built `async-prompt` program for one render.
        let mut command: Command = Command::new(binary);
        // `.args([...])` passes the render subcommand, the shell word and a 40-column width.
        command.args([
            "render",
            "--shell",
            shell_word,
            "--window-width",
            "40",
            "--exit-status",
            "0",
        ]);
        // `.env_clear()` keeps the test process's environment out of the child.
        command.env_clear();
        // `.env(...)` gives the child its disposable HOME, configuration and state roots and a usable PATH.
        command.env("HOME", &home);
        command.env("XDG_CONFIG_HOME", &config_root);
        command.env("XDG_STATE_HOME", &state_root);
        command.env("PATH", "/usr/bin:/bin");
        // `.current_dir(&folder)` makes the child render the stand-in working folder.
        command.current_dir(&folder);
        // `output` is the render's finished streams.
        let output: Output = command.output().expect("start async-prompt render");
        assert!(
            output.status.success(),
            "render failed for {shell_word}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        // `stdout` is the render's printed rows as text.
        let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
        // `lines` splits the output into its printed row lines.
        let lines: Vec<&str> = stdout.trim_end_matches('\n').split('\n').collect();
        assert_eq!(
            lines.len(),
            expected_rows,
            "{shell_word} must print its reserved rows: {stdout:?}"
        );
        // `content_start` is the index of the first non-blank content row.
        let content_start: usize = expected_rows - 2;
        for line in &lines[..content_start] {
            assert!(
                visible_text_of_row(shell, line).trim().is_empty(),
                "{shell_word} must leave reserved rows above the content blank: {stdout:?}"
            );
        }
        // `last_visible_row` is the visible text of the last printed row, where typing belongs.
        let last_visible_row: String = visible_text_of_row(shell, lines[expected_rows - 1]);
        assert!(
            last_visible_row.contains(marker) && last_visible_row.contains('❯'),
            "{shell_word} must keep the shell-and-character prompt row last: {stdout:?}"
        );
        // `kept` is the state file after this render and records the smaller content count.
        let kept = read_kept_state(&folder, &state_folder);
        assert_eq!(
            kept.rows_by_width.get(&40).copied(),
            Some(content_count),
            "{shell_word} must record the smaller content row count: {stdout:?}"
        );
    }
}

/// A prompt needing fewer rows lowers the remembered count,
/// and the next prompt reserves the smaller count without blank rows.
#[test]
fn render_command_line_lowers_a_larger_remembered_row_count() {
    // `scratch` owns this test's disposable folder.
    let scratch: RenderScratch = RenderScratch::new("render-command-line-shrinking-rows");
    // `folder` is the stand-in working folder the command runs in.
    let folder: PathBuf = scratch.dir("work");
    // `home` is the disposable home folder.
    let home: PathBuf = scratch.dir("home");
    // `config_root` is the XDG config folder root.
    let config_root: PathBuf = scratch.dir("config-root");
    // `config_folder` is the configuration folder `async-prompt` reads under `config_root`.
    let config_folder: PathBuf = config_root.join("monochromatic-dev").join("async-prompt");
    fs::create_dir_all(&config_folder).expect("make configuration folder");
    // The clock line and the shell-and-character line always draw two content rows at once.
    fs::write(
        config_folder.join("prompt.jsonc"),
        r#"{"lines": [{"start": ["clock"]}, {"start": ["shell", "character"]}]}"#,
    )
    .expect("write configuration");
    // `state_root` is the XDG state folder root.
    let state_root: PathBuf = scratch.dir("state-root");
    // `state_folder` is the state folder `async-prompt` reads and writes under `state_root`.
    let state_folder: PathBuf = state_root.join("monochromatic-dev").join("async-prompt");
    // `remembered_count` is the tall count an earlier prompt left at width 40.
    let remembered_count: usize = 6;
    // `remembered` seeds that taller remembered count before the first render.
    let mut remembered: KeptForFolder = KeptForFolder::default();
    remembered.rows_by_width.insert(40, remembered_count);
    write_kept_state(&folder, &state_folder, &remembered).expect("write remembered state");
    // `binary` is the built program's path Cargo chose for this test.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // `render_once` runs one bash render at width 40 and returns its finished streams.
    let render_once = || -> Output {
        // `command` describes starting the built `async-prompt` program for one render.
        let mut command: Command = Command::new(binary);
        command.args([
            "render",
            "--shell",
            "bash",
            "--window-width",
            "40",
            "--exit-status",
            "0",
        ]);
        command.env_clear();
        command.env("HOME", &home);
        command.env("XDG_CONFIG_HOME", &config_root);
        command.env("XDG_STATE_HOME", &state_root);
        command.env("PATH", "/usr/bin:/bin");
        command.current_dir(&folder);
        return command.output().expect("start async-prompt render");
    };
    // `first` is the render that still reserves the tall remembered count.
    let first: Output = render_once();
    assert!(first.status.success(), "first render failed");
    // `first_lines` splits the first output into its printed rows.
    let first_stdout: String = String::from_utf8_lossy(&first.stdout).into_owned();
    let first_lines: Vec<&str> = first_stdout.trim_end_matches('\n').split('\n').collect();
    assert_eq!(
        first_lines.len(),
        remembered_count,
        "the first prompt reserves the remembered six rows: {first_stdout:?}"
    );
    // `kept` is the state after that smaller prompt and must now hold two rows.
    let kept = read_kept_state(&folder, &state_folder);
    assert_eq!(
        kept.rows_by_width.get(&40).copied(),
        Some(2),
        "the remembered count must shrink to the two rows the prompt needed"
    );
    // `second` is the next prompt and must reserve only two rows with no blank rows.
    let second: Output = render_once();
    assert!(second.status.success(), "second render failed");
    // `second_lines` splits the second output into its printed rows.
    let second_stdout: String = String::from_utf8_lossy(&second.stdout).into_owned();
    let second_lines: Vec<&str> = second_stdout.trim_end_matches('\n').split('\n').collect();
    assert_eq!(
        second_lines.len(),
        2,
        "the next prompt must reserve the shrunk two rows: {second_stdout:?}"
    );
    assert!(
        !visible_text_of_row(PromptShell::Bash, second_lines[0])
            .trim()
            .is_empty(),
        "the shrunk prompt must have no blank row above its content: {second_stdout:?}"
    );
}

/// `render` draws the clock and duration at the prompt appearance time it is given.
#[test]
fn render_command_line_uses_the_prompt_appearance_time() {
    // `scratch` owns this test's disposable folders.
    let scratch: RenderScratch = RenderScratch::new("render-command-line-appeared-at");
    // `folder` is the stand-in working folder the command runs in.
    let folder: PathBuf = scratch.dir("work");
    // `home` is the disposable home folder.
    let home: PathBuf = scratch.dir("home");
    // `config_root` is the XDG config folder root.
    let config_root: PathBuf = scratch.dir("config-root");
    // `config_folder` is the configuration folder `async-prompt` reads under `config_root`.
    let config_folder: PathBuf = config_root.join("monochromatic-dev").join("async-prompt");
    // `fs::create_dir_all(&config_folder)` creates the configuration folder.
    fs::create_dir_all(&config_folder).expect("make configuration folder");
    // What:
    // `fs::write(...)` writes one line with the clock and duration segments.
    // Why:
    // The supplied prompt appearance time must choose both the clock text and the elapsed duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(join(configFolder, 'prompt.jsonc'), '{"lines": [{"start": ["clock", "duration"], "end": []}]}');
    // ```
    fs::write(
        config_folder.join("prompt.jsonc"),
        r#"{"lines": [{"start": ["clock", "duration"], "end": []}]}"#,
    )
    .expect("write configuration");
    // `state_root` is the XDG state folder root.
    let state_root: PathBuf = scratch.dir("state-root");
    // `binary` is the built program's path Cargo chose for this test.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // `command` describes starting the built `async-prompt` program for one render.
    let mut command: Command = Command::new(binary);
    // What:
    // The arguments fix both moments: the command started two seconds before the prompt appeared.
    // Why:
    // The clock must show `22:13:20` in UTC and the duration must show `2s` from those supplied times alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['render', '--shell', 'bash', '--window-width', '80', '--exit-status', '0', '--command-started-at', '1699999998.5', '--prompt-appeared-at', '1700000000.5']);
    // ```
    command.args([
        "render",
        "--shell",
        "bash",
        "--window-width",
        "80",
        "--exit-status",
        "0",
        "--command-started-at",
        "1699999998.5",
        "--prompt-appeared-at",
        "1700000000.5",
    ]);
    command.env_clear();
    command.env("HOME", &home);
    command.env("XDG_CONFIG_HOME", &config_root);
    command.env("XDG_STATE_HOME", &state_root);
    command.env("PATH", "/usr/bin:/bin");
    // An empty `TZ` is UTC, so the expected clock text does not depend on the machine's zone.
    command.env("TZ", "");
    command.current_dir(&folder);
    // `output` is the render's finished streams.
    let output: Output = command.output().expect("start async-prompt render");
    assert!(
        output.status.success(),
        "render failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // `stdout` is the render's printed rows as text.
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // `lines` splits the output into its printed row lines.
    let lines: Vec<&str> = stdout.trim_end_matches('\n').split('\n').collect();
    assert_eq!(
        lines.len(),
        1,
        "one configured line produces one row: {stdout:?}"
    );
    // `row_text` is the row's visible text without style sequences.
    let row_text: String = visible_text_of_row(PromptShell::Bash, lines[0]);
    assert!(
        row_text.contains("22:13:20"),
        "the clock must use the supplied appearance time: {row_text:?}"
    );
    assert!(
        row_text.contains("2s"),
        "the duration must count from the supplied appearance time: {row_text:?}"
    );
}

/// The shell names,
/// clock and duration texts read as the owner chose in every shell.
#[test]
fn shell_names_clock_and_duration_read_as_the_owner_chose() {
    // `scratch` owns this test's disposable configuration folder.
    let scratch: RenderScratch = RenderScratch::new("owner-shell-clock-duration");
    // `folder` is the stand-in working folder every render shows.
    let folder: PathBuf = scratch.dir("work");
    // What:
    // `config` gives the shell, clock and duration segments one line each.
    // Why:
    // A line with one segment shows that segment alone without an `at ` or `took ` prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = configurationFrom(scratch, '{"lines": [{"start": ["shell"]}, {"start": ["clock"]}, {"start": ["duration"]}]}');
    // ```
    let config = configuration_from(
        &scratch,
        r#"{"lines": [{"start": ["shell"]}, {"start": ["clock"]}, {"start": ["duration"]}]}"#,
    );
    // `now_millis` is a fixed epoch millisecond moment, so every run uses the same instant.
    let now_millis: i64 = 1_700_000_000_000;
    for shell in ALL_SHELLS {
        // `input` renders the three lines for this shell at a wide window.
        let mut input: PromptRenderInput = prompt_input(config.clone(), folder.clone(), shell, 80);
        input.now_ms = now_millis;
        // `Some(now_millis - 5_000)` sets the command's start five seconds before now for the duration.
        input.command_started_at_ms = Some(now_millis - 5_000);
        // `answer` holds the three rows, one for each configured line.
        let answer = render_the_prompt(&input);
        assert_eq!(
            answer.rows.len(),
            3,
            "one row per configured line for {shell:?}"
        );
        // What:
        // `match shell` picks the short shell name the owner chose for this shell.
        // Why:
        // Each shell's prompt row must show its own name, not the old Starship indicator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expectedName = { bash: 'ba', zsh: 'z', fish: 'fi', powershell: 'pw' }[shell];
        // ```
        let expected_name: &str = match shell {
            PromptShell::Bash => "ba",
            PromptShell::Zsh => "z",
            PromptShell::Fish => "fi",
            PromptShell::PowerShell => "pw",
        };
        // `shell_visible` is the first row's decoded visible text with its trailing gap space.
        let shell_visible: String = visible_text_of_row(shell, &answer.rows[0]);
        // What:
        // `shell_visible.trim_end()` lends the row text without its trailing spaces as `&str`
        // (sibling: owned `String`, which would allocate a copy).
        // Why:
        // Removing the segment's trailing space leaves the shell name alone for comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shellText = shellVisible.trimEnd();
        // ```
        let shell_text: &str = shell_visible.trim_end();
        assert_eq!(
            shell_text, expected_name,
            "the shell segment for {shell:?} must read {expected_name:?}"
        );
        // `clock_visible` is the second row's decoded visible text with its trailing gap space.
        let clock_visible: String = visible_text_of_row(shell, &answer.rows[1]);
        // `clock_text` is the clock row without its trailing space.
        let clock_text: &str = clock_visible.trim_end();
        // What:
        // `clock_text.as_bytes()` lends the clock's UTF-8 bytes as a borrowed slice;
        // `&[u8]` is borrowed bytes (sibling: owned `Vec<u8>`, which would allocate a copy).
        // Why:
        // The `%T` time is ASCII, so its seven characters and two colons can be checked by byte position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clockBytes = new TextEncoder().encode(clockText);
        // ```
        let clock_bytes: &[u8] = clock_text.as_bytes();
        assert_eq!(
            clock_bytes.len(),
            8,
            "the clock must show HH:MM:SS alone for {shell:?}: {clock_text:?}"
        );
        // What:
        // `clock_bytes.iter().enumerate().all(...)` checks every byte and its index, stopping at the first wrong one.
        // Why:
        // The clock is digits with colons in the third and sixth places and no `at ` prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clockShapeMatches = clockBytes.every((byte, index) => index === 2 || index === 5 ? byte === 58 : byte >= 48 && byte <= 57);
        // ```
        let clock_shape_matches: bool = clock_bytes.iter().enumerate().all(|(index, byte)| {
            if index == 2 || index == 5 {
                return *byte == b':';
            }
            return byte.is_ascii_digit();
        });
        assert!(
            clock_shape_matches && !clock_text.contains("at "),
            "the clock must show the time alone with no `at ` for {shell:?}: {clock_text:?}"
        );
        // `duration_visible` is the third row's decoded visible text with its trailing gap space.
        let duration_visible: String = visible_text_of_row(shell, &answer.rows[2]);
        // `duration_text` is the duration row without its trailing space.
        let duration_text: &str = duration_visible.trim_end();
        assert_eq!(
            duration_text, "5s",
            "a duration must show the number alone with no `took ` for {shell:?}: {duration_text:?}"
        );
    }
}

/// The shell-name parser accepts the four shell words and refuses an unknown word.
#[test]
fn shell_names_parse_to_the_four_shells() {
    assert_eq!(parse_prompt_shell("bash"), Ok(PromptShell::Bash));
    assert_eq!(parse_prompt_shell("zsh"), Ok(PromptShell::Zsh));
    assert_eq!(parse_prompt_shell("fish"), Ok(PromptShell::Fish));
    assert_eq!(
        parse_prompt_shell("powershell"),
        Ok(PromptShell::PowerShell)
    );
    assert_eq!(parse_prompt_shell("pwsh"), Ok(PromptShell::PowerShell));
    let error: String = parse_prompt_shell("tcsh").expect_err("tcsh is not supported");
    assert!(
        error.contains("unknown shell tcsh"),
        "error must name the refused shell: {error}"
    );
}
