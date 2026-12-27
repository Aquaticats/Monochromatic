//! What:
//! The one line that a start file holds,
//! and how a line is recognized as a tool's hook.
//! Why:
//! Every shell starts the hook in its own syntax,
//! and a line a person wrote by hand counts the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function lineFor(tool: Tool, shell: Shell): string;
//! function isALineOfTool(tool: Tool, shell: Shell, line: string): boolean;
//! ```

/// What:
/// The tool and the shells.
/// Why:
/// The line is made from what the tool hands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Tool } from './a_tool_with_a_hook.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;

/// What:
/// The shells and their names.
/// Why:
/// Each shell has a start syntax of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from './the_shells.ts';
/// ```
use crate::the_shells::Shell;

/// What:
/// The program that starts the hook.
/// It is the first word of how the hook is started.
/// Why:
/// The line does nothing when that program is not there any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const executableOf = (tool: Tool): string => tool.howItIsStarted.split(' ')[0];
/// ```
fn executable_of(tool: &Tool) -> &str {
    return match tool.how_it_is_started.split_whitespace().next() {
        Some(word) => word,
        None => tool.name.as_str(),
    };
}

/// What:
/// The command that prints the hook for a shell,
/// with the shell name at its end.
/// Why:
/// The line and the hand-written forms both name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startCommand = (tool: Tool, shell: Shell): string =>
///   `${tool.howItIsStarted} ${shell.name()}`;
/// ```
pub fn start_command(
    tool: &Tool,
    shell: Shell,
) -> String {
    return format!("{} {}", tool.how_it_is_started, shell.name());
}

/// What:
/// The line for a start file.
/// It does nothing when the program is not there any more,
/// and nothing in a shell without a prompt,
/// unless the tool says that its hook counts there too.
/// Why:
/// It is what the shell reads when it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineFor(tool: Tool, shell: Shell): string {
///   const asks = tool.alsoWithoutAPrompt ? '' : { fish: 'status is-interactive; and ', bash: '[[ $- == *i* ]] && ', zsh: '[[ -o interactive ]] && ', pwsh: '' }[shell];
///   // …
/// }
/// ```
pub fn line_for(
    tool: &Tool,
    shell: Shell,
) -> String {
    let start: String = start_command(tool, shell);
    let executable: &str = executable_of(tool);
    // What: the question of each shell whether somebody types in it,
    //  or nothing when the hook counts everywhere.
    //  PowerShell reads its profile in the same way for both, so its hook has to look itself.
    // Why: most hooks draw or ask something, which only a person needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const question = tool.alsoWithoutAPrompt ? '' : questions[shell];
    // ```
    let question: &str = match shell {
        _ if tool.also_without_a_prompt => "",
        Shell::Fish => "status is-interactive; and ",
        Shell::Bash => "[[ $- == *i* ]] && ",
        Shell::Zsh => "[[ -o interactive ]] && ",
        Shell::Pwsh => "",
    };
    return match shell {
        Shell::Fish => format!("{question}type -q {executable}; and {start} | source"),
        Shell::Bash | Shell::Zsh => format!(
            "if {question}command -v {executable} >/dev/null 2>&1; then eval \"$({start})\"; fi"
        ),
        Shell::Pwsh => format!(
            "if (Get-Command {executable} -ErrorAction SilentlyContinue) {{ Invoke-Expression ({start} | Out-String) }}"
        ),
    };
}

/// What:
/// The text of one line when it is not a comment.
/// `None` means the line is a comment.
/// Why:
/// A comment that names a tool's command loads nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutComment = (line: string): string | undefined =>
///   line.trimStart().startsWith('#') ? undefined : line.trimStart();
/// ```
fn without_comment(line: &str) -> Option<&str> {
    let trimmed: &str = line.trim_start();
    if trimmed.starts_with('#') {
        return None;
    }
    return Some(trimmed);
}

/// What:
/// Whether a line is this tool's hook for this shell,
/// also in a form that a person wrote by hand.
/// Why:
/// Such a line counts as there,
/// so it is not put in a second time and taking it out removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isALineOfTool(tool: Tool, shell: Shell, line: string): boolean
/// ```
pub fn is_a_line_of_tool(
    tool: &Tool,
    shell: Shell,
    line: &str,
) -> bool {
    let Some(content) = without_comment(line) else {
        return false;
    };
    let command: String = start_command(tool, shell);
    if content.contains(&command) {
        return true;
    }
    let mut words: std::str::SplitWhitespace<'_> = tool.how_it_is_started.split_whitespace();
    let _program: Option<&str> = words.next();
    let action: Vec<&str> = words.collect();
    let from_name: String = if action.is_empty() {
        format!("{} {}", tool.name, shell.name())
    } else {
        format!("{} {} {}", tool.name, action.join(" "), shell.name())
    };
    return content.contains(&from_name);
}

/// What:
/// Whether a line belongs to before-enter for this shell,
/// in the form that program prints or in a hand-written form.
/// Why:
/// Before-enter has to stay after every other hook,
/// so a new line goes in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isABeforeEnterLine(shell: Shell, line: string): boolean
/// ```
pub fn is_a_before_enter_line(
    shell: Shell,
    line: &str,
) -> bool {
    let Some(content) = without_comment(line) else {
        return false;
    };
    return content.contains(&format!("before-enter init {}", shell.name()));
}
