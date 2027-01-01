//! What:
//! Writes the lines that switch the check on and off in a start file and the setting.
//! Why:
//! The comment above each line finds it again,
//! and the line must mean the same to the shells and to systemd.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function settingText(hook: string): string;
//! function startFileBlock(shell: Shell, words: Words, hook: string): string;
//! function withOurBlock(shell: Shell, text: string, block: string): string;
//! function withoutOurBlock(text: string): string;
//! ```

/// What:
/// Paths,
/// lent.
/// Why:
/// The lines carry the path of the hook.
use std::path::Path;

/// What:
/// A start file and the shells that have one.
/// Why:
/// Each shell has a line of its own in its language.
use monochromatic_putting_a_hook_into_every_shell::the_shells::Shell as ShellWithAHook;

/// What:
/// What differs between the shells,
/// and the variable the setting sets.
/// Why:
/// The lines name the shell's call and the variable bash reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Words, VARIABLE } from './where_the_hook_and_the_setting_live.ts';
/// ```
use crate::answering_the_shell_and_the_person::where_the_hook_and_the_setting_live::{
    VARIABLE,
    Words,
};

/// What:
/// The start of the comment above our line in a start file.
/// Why:
/// The line is found again by it,
/// also when another version writes another one.
const START_FILE_COMMENT: &str = "# before-enter checks commands that programs run with ";

/// What:
/// The text of the setting.
/// Why:
/// systemd reads it,
/// and Plasma can be made to read the same file as shell code,
/// so it has to mean the same to both.
pub(crate) fn setting_text(hook: &Path) -> Result<String, String> {
    let path: &str = plain_path(hook)?;
    return Ok(format!(
        "# bash reads this file before a command that a program runs with bash -c, and before-enter checks it there.\n\
         # To take it out, type: before-enter init --no-shell\n\
         {VARIABLE}=\"{path}\"\n"
    ));
}

/// What:
/// Lends the path as text that means itself between double quotes.
/// Why:
/// systemd and the shells read other signs in there in different ways.
fn plain_path(hook: &Path) -> Result<&str, String> {
    return hook
        .to_str()
        .filter(|path| return !path.contains(['"', '\\', '$', '`', '\n']))
        .ok_or_else(|| {
            return format!(
                "{} has a character that a start file cannot hold in quotes",
                hook.display()
            );
        });
}

/// What:
/// The comment and the line for a start file.
/// Why:
/// The line does nothing when the hook is gone,
/// and in a terminal and a script the hook itself does nothing.
pub(crate) fn start_file_block(
    shell: ShellWithAHook,
    words: &Words,
    hook: &Path,
) -> Result<String, String> {
    let path: &str = plain_path(hook)?;
    let line: String = match shell {
        ShellWithAHook::Bash => {
            format!(
                "if [[ -n ${{BASH_EXECUTION_STRING+x}} && -r \"{path}\" ]]; then . \"{path}\"; fi"
            )
        }
        ShellWithAHook::Zsh => {
            format!(
                "if [[ -n ${{ZSH_EXECUTION_STRING+x}} && -r \"{path}\" ]]; then . \"{path}\"; fi"
            )
        }
        ShellWithAHook::Fish => format!("test -r \"{path}\"; and source \"{path}\""),
        ShellWithAHook::Pwsh => {
            format!("if (Test-Path -LiteralPath \"{path}\") {{ . \"{path}\" }}")
        }
    };
    return Ok(format!(
        "{START_FILE_COMMENT}{}. To take it out, type: before-enter init --no-shell\n{line}\n",
        words.call
    ));
}

/// What:
/// The text with our block in front of the line that loads the hook for Enter,
/// or at the end when there is none.
/// Why:
/// The hook for Enter keeps what Enter did before,
/// so its line has to stay the last one.
pub(crate) fn with_our_block(
    shell: ShellWithAHook,
    text: &str,
    block: &str,
) -> String {
    let start_of_the_other: String = format!("before-enter init {}", shell.name());
    let mut place: usize = text.len();
    let mut line_start: usize = 0;
    let mut comment_start: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        if !line.starts_with('#') && line.contains(&start_of_the_other) {
            // The comment above belongs to the line.
            place = comment_start.unwrap_or(line_start);
            break;
        }
        comment_start = line.starts_with('#').then_some(line_start);
        line_start += line.len();
    }
    let (before, after) = text.split_at(place);
    let gap: &str = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    return format!("{before}{gap}{block}{after}");
}

/// What:
/// The text without our comment and the line under it.
/// Why:
/// Everything a person wrote stays as it was.
pub(crate) fn without_our_block(text: &str) -> String {
    let mut kept: String = String::new();
    let mut is_under_comment: bool = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with(START_FILE_COMMENT) {
            is_under_comment = true;
            continue;
        }
        if !is_under_comment {
            kept.push_str(line);
        }
        is_under_comment = false;
    }
    return kept;
}
