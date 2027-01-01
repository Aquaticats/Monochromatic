//! What:
//! Switches the check on and off for commands that run without a prompt,
//! as `bash -c`,
//! `zsh -c`,
//! `fish -c` and `pwsh -Command` do.
//! Why:
//! No key is pressed for such a command,
//! so the hook for Enter never sees it.
//! Each shell reads some file before it,
//! and a line there reads a hook that stands in a file of its own:
//!
//! - zsh reads `.zshenv`,
//!   and not `.zshrc`.
//! - fish and PowerShell read the same start file as with a prompt.
//! - bash reads the file that `BASH_ENV` names,
//!   so a setting of the login names the hook to every program.
//!   It passes over that and reads `~/.bashrc` when its input is a socket and no shell is around it,
//!   as for a program on Node that was started from the desktop,
//!   so a line stands there as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function checkCommandsWithoutAPrompt(installed: readonly SettingsFile[], home: string): void;
//! function stopCheckingCommandsWithoutAPrompt(home: string): void;
//! ```

/// What:
/// Paths,
/// kept.
/// Why:
/// The setting and the hooks are removed by their paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A start file and the shells that have one.
/// Why:
/// The package knows where each shell keeps its start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile, Shell } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    settings_files_of_shells::SettingsFile,
    the_shells::Shell as ShellWithAHook,
};

/// What:
/// The hook as text.
/// Why:
/// It is written into its file as `init` prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookTextWithoutAPrompt } from './hook_text_for_each_shell.ts';
/// ```
use crate::answering_the_shell_and_the_person::hook_text_for_each_shell::hook_text_without_a_prompt;

/// What:
/// Where the hook and the setting stand for each shell.
/// Why:
/// The lines written there carry the hook's path and the shell's call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Words, filesReadWithoutAPrompt, folderOfSettings, hookFile, shown, wordsFor } from './where_the_hook_and_the_setting_live.ts';
/// ```
use crate::answering_the_shell_and_the_person::where_the_hook_and_the_setting_live::{
    SETTING_NAME,
    VARIABLE,
    Words,
    files_read_without_a_prompt,
    folder_of_settings,
    hook_file,
    shown,
    words_for,
};

/// What:
/// The text of the setting and of the line in a start file.
/// Why:
/// Both carry the hook's path and what to type to take them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settingText, startFileBlock, withOurBlock, withoutOurBlock } from './the_lines_put_into_start_files.ts';
/// ```
use crate::answering_the_shell_and_the_person::the_lines_put_into_start_files::{
    setting_text,
    start_file_block,
    with_our_block,
    without_our_block,
};

/// What:
/// Reading,
/// writing and removing the files that hold those lines.
/// Why:
/// No file is left half written,
/// and a start file that is a link keeps its link and rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherFileWithTheVariable, removeWhenThere, replaceStartFile, textOrNothing, writeWhenDifferent } from './reading_and_writing_files_on_disk.ts';
/// ```
use crate::answering_the_shell_and_the_person::reading_and_writing_files_on_disk::{
    other_file_with_the_variable,
    remove_when_there,
    replace_start_file,
    text_or_nothing,
    write_when_different,
};

/// What:
/// Writes the hook of every installed shell and the line that reads it,
/// and says what it changed.
/// Why:
/// The hook is written first,
/// so nothing ever names a file that is not there.
pub fn check_commands_without_a_prompt(
    installed: &[SettingsFile],
    home: &Path,
) -> Result<(), String> {
    // The hooks look into `/proc`, and only systemd reads the folder of settings.
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    let mut has_changed: bool = false;
    let mut problem: Option<String> = None;
    for start in installed {
        let words: Words = words_for(start.shell);
        if start.shell == ShellWithAHook::Bash
            && let Some(other) = other_file_with_the_variable(&folder_of_settings(home))?
        {
            // The other shells are still worth checking.
            problem = Some(format!(
                "{} already sets {VARIABLE}, and bash reads only one such file; \
                 take it out there, or leave commands without a prompt unchecked in bash",
                other.display()
            ));
            continue;
        }
        let hook: PathBuf = hook_file(home, &words);
        write_when_different(&hook, hook_text_without_a_prompt(words.shell))?;
        if start.shell == ShellWithAHook::Bash {
            let setting: PathBuf = folder_of_settings(home).join(SETTING_NAME);
            if write_when_different(&setting, &setting_text(&hook)?)? {
                has_changed = true;
                println!(
                    "{}: from your next login on, commands that programs run with {} are checked too.",
                    shown(&setting, home),
                    words.call
                );
            }
        }
        let block: String = start_file_block(start.shell, &words, &hook)?;
        for path in files_read_without_a_prompt(start.shell, home)? {
            let text: String = text_or_nothing(&path)?;
            if text.contains(&block) {
                continue;
            }
            // A line of another version goes first, so there is never more than one.
            replace_start_file(
                &path,
                &with_our_block(start.shell, &without_our_block(&text), &block),
            )?;
            has_changed = true;
            println!(
                "{}: commands that programs run with {} are checked too.",
                shown(&path, home),
                words.call
            );
        }
    }
    if has_changed {
        println!("Nobody can be asked there, so a command that a rule holds does not run.");
    }
    return problem.map_or(Ok(()), Err);
}

/// What:
/// Takes the lines and the setting away and then the hooks.
/// Why:
/// In this order nothing names a file that is gone.
/// Programs that run already keep the variable,
/// and bash passes over a file that is not there.
/// A shell that was removed from the computer can have left its start file,
/// so this looks at all of them.
pub fn stop_checking_commands_without_a_prompt(home: &Path) -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    for shell in ShellWithAHook::ALL {
        for path in files_read_without_a_prompt(shell, home)? {
            let text: String = text_or_nothing(&path)?;
            let without: String = without_our_block(&text);
            if without == text {
                continue;
            }
            // A file that holds nothing else was made for this line.
            if without.is_empty() && !path.is_symlink() {
                remove_when_there(&path)?;
            } else {
                replace_start_file(&path, &without)?;
            }
            println!("The line in {} is gone.", shown(&path, home));
        }
    }
    let setting: PathBuf = folder_of_settings(home).join(SETTING_NAME);
    let hooks = ShellWithAHook::ALL
        .into_iter()
        .map(|shell| return hook_file(home, &words_for(shell)));
    for path in std::iter::once(setting).chain(hooks) {
        if remove_when_there(&path)? {
            println!("{} is gone.", shown(&path, home));
        }
    }
    return Ok(());
}
