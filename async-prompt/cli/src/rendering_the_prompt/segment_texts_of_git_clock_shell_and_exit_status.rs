//! What:
//! Builds the styled text of the git,
//! clock,
//! duration,
//! shell and exit-status segments from Starship 1.28.0's default style.
//! Why:
//! These segments read no file and start no process,
//! so they sit apart from the segments that gather folder,
//! tool or host text,
//! and each format matches Starship's own config module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function gitBranchSegment(branch: BranchFromHead): string;
//! function gitOperationSegment(operation: OperationKind): string;
//! function clockSegment(nowMs: number): string;
//! function durationSegment(elapsedMs: number): string | undefined;
//! function shellSegment(shell: PromptShell): string;
//! function characterSegment(exitStatus: number): string;
//! ```

/// Import the style parser and painter.
/// What:
/// `style_from_starship` turns a Starship style string into colours and attributes,
/// and `paint` wraps text in those escape sequences.
/// Why:
/// These segments are painted with their Starship default styles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { paint, styleFromStarship, styleOfSomethingWrong, type TextStyle } from './styles_of_text_and_colours.ts';
/// ```
use crate::rendering_the_prompt::styles_of_text_and_colours::{
    TextStyle,
    paint,
    style_from_starship,
    style_of_something_wrong,
};

/// Import the safe display text helper.
/// What:
/// `visible` copies text with control and hidden characters shown as names.
/// Why:
/// A branch name or shell value is shown in the prompt without moving the cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// Import the shell enum.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// The shell segment's indicator depends on which shell draws the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the branch description.
/// What:
/// `BranchFromHead` is either a branch name or a detached short object id.
/// Why:
/// The git-branch segment shows the name or the short id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BranchFromHead } from '../reading_what_is_known_at_once/reading_the_branch_from_head.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_branch_from_head::BranchFromHead;

/// Import the unfinished Git operation enum.
/// What:
/// `OperationKind` names the unfinished Git operation a marker file reported.
/// Why:
/// The git-operation segment picks its symbol and colour from that kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OperationKind } from '../reading_what_is_known_at_once/what_operation_is_in_progress.ts';
/// ```
use crate::reading_what_is_known_at_once::what_operation_is_in_progress::OperationKind;

/// What:
/// Formats Starship's `cmd_duration` duration text from a millisecond count.
/// `raw_millis` is an unsigned count (siblings:
/// `u64` and `i64`,
/// which would need sign handling);
/// `String` is the owned duration text.
/// Why:
/// Starship 1.28.0 `src/utils/mod.rs:818-856` renders days,
/// hours,
/// minutes and seconds,
/// starting at the first nonzero component;
/// default `show_milliseconds` is false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderDuration(rawMillis: number): string {
///   const seconds = Math.floor(rawMillis / 1000);
///   const days = Math.floor(seconds / 86400);
///   const hours = Math.floor(seconds / 3600) % 24;
///   const minutes = Math.floor(seconds / 60) % 60;
///   const secs = seconds % 60;
///   const parts: [number, string][] = [[days, 'd'], [hours, 'h'], [minutes, 'm'], [secs, 's']];
///   let out = '';
///   for (const [value, suffix] of parts) {
///     if (out === '' && value === 0) continue;
///     out += String(value) + suffix;
///   }
///   return out;
/// }
/// ```
pub(super) fn render_duration(raw_millis: u128) -> String {
    // What:
    // `raw_millis / 1000` gives whole seconds; `% 1000` gives leftover milliseconds,
    // which default `show_milliseconds = false` omits.
    // Why:
    // Starship's default duration text stops at seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawSeconds = Math.floor(rawMillis / 1000);
    // ```
    let raw_seconds: u128 = raw_millis / 1000;
    // `(seconds, raw_minutes)` splits whole seconds and the minutes above them.
    let (seconds, raw_minutes): (u128, u128) = (raw_seconds % 60, raw_seconds / 60);
    // `(minutes, raw_hours)` splits minutes and hours.
    let (minutes, raw_hours): (u128, u128) = (raw_minutes % 60, raw_minutes / 60);
    // `(hours, days)` splits hours and whole days.
    let (hours, days): (u128, u128) = (raw_hours % 24, raw_hours / 24);
    // What:
    // `components` lists the four units in Starship's order with their suffixes.
    // `[(u128, &str); 4]` is a fixed array (siblings: `Vec<(u128, &str)>`, growable).
    // Why:
    // The loop prints from the first nonzero unit onward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const components: [number, string][] = [[days, 'd'], [hours, 'h'], [minutes, 'm'], [seconds, 's']];
    // ```
    let components: [(u128, &str); 4] = [(days, "d"), (hours, "h"), (minutes, "m"), (seconds, "s")];
    // `String::new()` starts the owned duration text.
    // Why:
    // Components append one after another until the final `s` part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = '';
    // ```
    let mut result: String = String::new();
    // What:
    // `for (value, suffix) in components` destructures each array pair.
    // `value` is the copied `u128` count and `suffix` borrows the unit word.
    // Why:
    // Each unit that is not a leading zero becomes part of the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [value, suffix] of components) { ... }
    // ```
    for (value, suffix) in components {
        // What:
        // `if result.is_empty() && value == 0` skips leading zero units.
        // Why:
        // Starship omits days and hours that are zero until the first nonzero unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result === '' && value === 0) continue;
        // ```
        if result.is_empty() && value == 0 {
            continue;
        }
        // What:
        // `result.push_str(&value.to_string())` appends the decimal count;
        // `result.push_str(suffix)` appends its unit letter.
        // Why:
        // Starship prints counts without separators, such as `2h48m30s`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result += String(value) + suffix;
        // ```
        result.push_str(&value.to_string());
        result.push_str(suffix);
    }
    // `return result;` hands the owned duration text back explicitly.
    return result;
}

/// What:
/// Returns the styled `git-branch` segment text for the branch `HEAD` gave.
/// `branch` is borrowed;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/git_branch.rs:27-29` defaults:
/// `format: "on [$symbol$branch(:$remote_branch)]($style) "`,
/// `symbol: " "`,
/// `style: "bold purple"`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitBranchSegment(branch: BranchFromHead): string {
///   const name = branch.kind === 'on-branch' ? branch.name : branch.shortObjectId;
///   return `on ${paint(` ${visible(name)}`, styleFromStarship('bold purple'), false)} `;
/// }
/// ```
pub(super) fn git_branch_segment(branch: &BranchFromHead) -> String {
    // What:
    // `match branch` reads the two variants of `BranchFromHead`.
    // `OnBranch(name)` and `DetachedAtShortObjectId(id)` borrow their owned text.
    // Why:
    // The design says an attached branch shows its name and a detached head shows its short id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = branch.kind === 'on-branch' ? branch.name : branch.shortObjectId;
    // ```
    let branch_name: &str = match branch {
        // What: `BranchFromHead::OnBranch(name)` borrows the branch name.
        // Why: The branch's name is what the prompt shows on a branch.
        BranchFromHead::OnBranch(name) => name.as_str(),
        // What: `BranchFromHead::DetachedAtShortObjectId(id)` borrows the short object id.
        // Why: The design says a detached head shows the short object id.
        BranchFromHead::DetachedAtShortObjectId(id) => id.as_str(),
    };
    // `visible(branch_name)` returns an owned safe copy of the branch text.
    let shown: String = visible(branch_name);
    // What:
    // `format!(" {shown}")` puts Starship's default ` ` symbol before the branch name.
    // Why:
    // `git_branch.symbol` default is ` ` and the format puts `$symbol$branch` inside the styled group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const content = ` ${shown}`;
    // ```
    let content: String = format!(" {shown}");
    // `paint(&content, style_from_starship("bold purple"), false)` styles the symbol and branch.
    let painted: String = paint(&content, style_from_starship("bold purple"), false);
    // What:
    // `format!("on {painted} ")` adds Starship's unstyled `"on "` prefix and trailing space.
    // Why:
    // `git_branch.format` is `on [$symbol$branch(:$remote_branch)]($style) `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `on ${painted} `;
    // ```
    return format!("on {painted} ");
}

/// What:
/// Returns the styled `git-operation` segment text for an unfinished Git operation.
/// `operation` is borrowed;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/git_state.rs:26-34` defaults:
/// labels `REBASING`,
/// `MERGING`,
/// `REVERTING`,
/// `CHERRY-PICKING`,
/// `BISECTING`,
/// `AM`,
/// `AM/REBASE`,
/// `style: "bold yellow"`,
/// `format: "\\([$state( $progress_current/$progress_total)]($style)\\) "`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitOperationSegment(operation: OperationInProgress): string {
///   const label = labelOf(operation.kind);
///   const state = operation.progress ? `${label} ${operation.progress.step}/${operation.progress.total}` : label;
///   return `(${paint(state, styleFromStarship('bold yellow'), false)}) `;
/// }
/// ```
pub(super) fn git_operation_segment(
    operation: &crate::reading_what_is_known_at_once::what_operation_is_in_progress::OperationInProgress
) -> String {
    // What:
    // `match operation.kind` maps each `OperationKind` variant to Starship's default label.
    // The labels come from `src/configs/git_state.rs:26-32`.
    // Why:
    // The prompt shows `REBASING`, `MERGING` and the other Starship default state words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const label = switch (operation.kind) { case 'rebase': 'REBASING'; ... };
    // ```
    let label: &str = match operation.kind {
        OperationKind::Rebase => "REBASING",
        OperationKind::ApplyMailbox => "AM",
        OperationKind::ApplyMailboxOrRebase => "AM/REBASE",
        OperationKind::Merge => "MERGING",
        OperationKind::CherryPick => "CHERRY-PICKING",
        OperationKind::Revert => "REVERTING",
        OperationKind::Bisect => "BISECTING",
    };
    // What:
    // `if let Some(progress) = &operation.progress` borrows the optional progress numbers.
    // Why:
    // Starship appends ` step/total` only when the progress files gave both numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = label;
    // if (operation.progress) state += ` ${operation.progress.step}/${operation.progress.total}`;
    // ```
    let state_text: String = match &operation.progress {
        // What: `Some(progress)` borrows the step and total texts.
        // Why: They are formatted after the operation label.
        Some(progress) => {
            // `visible` makes each untrusted progress text safe before styling.
            let step: String = visible(&progress.step);
            let total: String = visible(&progress.total);
            // What: `format!("{label} {step}/{total}")` builds `LABEL step/total`.
            // Why: Starship's format puts ` $progress_current/$progress_total` inside the optional group.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `${label} ${step}/${total}`;
            // ```
            format!("{label} {step}/{total}")
        }
        // What: `None` means Git wrote no progress numbers.
        // Why: The state text is the label alone.
        None => label.to_string(),
    };
    // `paint(&state_text, style_from_starship("bold yellow"), false)` styles the state word.
    let painted: String = paint(&state_text, style_from_starship("bold yellow"), false);
    // What:
    // `format!("({painted}) ")` adds Starship's literal parentheses and trailing space.
    // Why:
    // `git_state.format` is `\\([$state( $progress_current/$progress_total)]($style)\\) `,
    // so the parentheses and trailing space are outside the styled group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `(${painted}) `;
    // ```
    return format!("({painted}) ");
}

/// What:
/// Returns the styled `clock` segment text for the moment `now_ms`.
/// `now_ms` is Unix epoch milliseconds;
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/time.rs:33-39` defaults:
/// `format: "at [$time]($style) "`,
/// `style: "bold yellow"`,
/// `use_12hr: false`,
/// `time_format: None`,
/// and `src/modules/time.rs:29-30` uses `%T` (24-hour `HH:MM:SS`) when `time_format` is `None`.
/// The owner's answer removes `at ` from the format,
/// leaving `[$time]($style) `.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clockSegment(nowMs: number): string {
///   const time = formatLocalTime(nowMs, '%T');
///   return `${paint(time, styleFromStarship('bold yellow'), false)} `;
/// }
/// ```
pub(super) fn clock_segment(now_ms: i64) -> String {
    // What:
    // `jiff::Timestamp::from_millisecond(now_ms)` turns epoch milliseconds into an instant;
    // `.unwrap_or(jiff::Timestamp::UNIX_EPOCH)` falls back to the epoch for an out-of-range value.
    // Why:
    // The instant is then rendered in the system's local time zone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instant = new Date(nowMs);
    // ```
    let instant: jiff::Timestamp =
        jiff::Timestamp::from_millisecond(now_ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    // What:
    // `.to_zoned_datetime(jiff::tz::TimeZone::system())` shows the instant in local time.
    // Why:
    // Starship's default `utc_time_offset` is `local`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const local = new Date(nowMs);
    // ```
    let local: jiff::ZonedDateTime = instant.to_zoned_datetime(jiff::tz::TimeZone::system());
    // What:
    // `.strftime("%T")` lays out hours, minutes and seconds, and `.to_string()` makes owned text.
    // Why:
    // Starship's default time format is `%T` when `use_12hr` is false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const time = local.toLocaleTimeString('en-GB', { hour12: false });
    // ```
    let time_text: String = local.strftime("%T").to_string();
    // `paint(&time_text, style_from_starship("bold yellow"), false)` styles the time.
    let painted: String = paint(&time_text, style_from_starship("bold yellow"), false);
    // What:
    // `format!("{painted} ")` keeps Starship's trailing space with no `at ` prefix.
    // Why:
    // The owner's answer removes `at ` from Starship's `time.format`, leaving `[$time]($style) `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return format!("{painted} ");
}

/// What:
/// Returns the styled `duration` segment text for the elapsed milliseconds,
/// or `None` when it is under the threshold.
/// `elapsed_ms` is the command's runtime in milliseconds;
/// `Option<String>` is the styled text or nothing when the segment is hidden.
/// Why:
/// Starship 1.28.0 `src/configs/cmd_duration.rs:26-29` defaults:
/// `min_time: 2_000`,
/// `format: "took [$duration]($style) "`,
/// `show_milliseconds: false`,
/// `style: "yellow bold"`.
/// The owner's answer removes `took ` from the format,
/// leaving `[$duration]($style) `.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function durationSegment(elapsedMs: number): string | undefined {
///   if (elapsedMs < 2000) return undefined;
///   return `${paint(renderDuration(elapsedMs), styleFromStarship('yellow bold'), false)} `;
/// }
/// ```
pub(super) fn duration_segment(elapsed_ms: u128) -> Option<String> {
    // What:
    // `2000` is Starship's default `cmd_duration.min_time` in milliseconds.
    // `if elapsed_ms < 2000` hides durations shorter than that.
    // Why:
    // Starship shows the duration segment only at or above its minimum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (elapsedMs < 2000) return undefined;
    // ```
    if elapsed_ms < 2_000 {
        // `None` means the prompt leaves this segment out.
        return None;
    }
    // `render_duration(elapsed_ms)` builds Starship's duration word such as `5s`.
    let duration_text: String = render_duration(elapsed_ms);
    // `paint(&duration_text, style_from_starship("yellow bold"), false)` styles it.
    let painted: String = paint(&duration_text, style_from_starship("yellow bold"), false);
    // What:
    // `Some(format!("{painted} "))` keeps Starship's trailing space and wraps the text as present.
    // Why:
    // The owner's answer removes `took ` from `cmd_duration.format`, leaving `[$duration]($style) `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return Some(format!("{painted} "));
}

/// What:
/// Returns the styled `shell` segment text for the shell running the prompt.
/// `shell` is copied (`PromptShell` is Copy);
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/shell.rs:32-46` defaults:
/// `format: "[$indicator]($style) "`,
/// indicators `bsh`,
/// `fsh`,
/// `zsh`,
/// `psh`,
/// `style: "white bold"`.
/// The owner's answer chooses `ba`,
/// `z`,
/// `fi` and `pw` for those indicators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellSegment(shell: PromptShell): string {
///   const indicator = { bash: 'ba', zsh: 'z', fish: 'fi', powershell: 'pw' }[shell];
///   return paint(indicator, styleFromStarship('white bold'), false) + ' ';
/// }
/// ```
pub(super) fn shell_segment(shell: PromptShell) -> String {
    // What:
    // `match shell` selects the owner's indicator word for each shell.
    // Why:
    // The owner's answer chooses `ba` for bash, `z` for zsh, `fi` for fish and `pw` for PowerShell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indicator = shell === 'bash' ? 'ba' : ...;
    // ```
    let indicator: &str = match shell {
        PromptShell::Bash => "ba",
        PromptShell::Zsh => "z",
        PromptShell::Fish => "fi",
        PromptShell::PowerShell => "pw",
    };
    // `paint(indicator, style_from_starship("white bold"), false)` styles the indicator.
    let painted: String = paint(indicator, style_from_starship("white bold"), false);
    // What:
    // `format!("{painted} ")` appends the trailing space outside the styled group.
    // Why:
    // `shell.format` is `[$indicator]($style) `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return format!("{painted} ");
}

/// What:
/// Returns the styled `character` segment text for the last exit status.
/// `exit_status` is the copied `i32` status (siblings:
/// `u8`,
/// `i64`,
/// which would not match `waitpid`'s signed status);
/// `String` is the owned styled text.
/// Why:
/// Starship 1.28.0 `src/configs/character.rs:25-27` defaults:
/// `format: "$symbol "`,
/// `success_symbol: "[❯](bold green)"`,
/// `error_symbol: "[❯](bold red)"`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function characterSegment(exitStatus: number): string {
///   const style = exitStatus === 0 ? styleFromStarship('bold green') : styleOfSomethingWrong();
///   return paint('❯', style, false) + ' ';
/// }
/// ```
pub(super) fn character_segment(exit_status: i32) -> String {
    // What:
    // `if exit_status == 0` picks Starship's success symbol style; any other status says that something is wrong.
    // Why:
    // `character.success_symbol` is `[❯](bold green)` and `error_symbol` is `[❯](bold red)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const style = exitStatus === 0 ? styleFromStarship('bold green') : styleOfSomethingWrong();
    // ```
    let style: TextStyle = if exit_status == 0 {
        style_from_starship("bold green")
    } else {
        style_of_something_wrong()
    };
    // `paint("❯", style, false)` paints Starship's default prompt character.
    let painted: String = paint("❯", style, false);
    // What:
    // `format!("{painted} ")` adds the plain trailing space from `character.format: "$symbol "`.
    // Why:
    // The symbol's brackets style `❯` only; the space outside has no style.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${painted} `;
    // ```
    return format!("{painted} ");
}
