//! What:
//! What one tool tells this package about its hook.
//! Why:
//! Every tool has its own name,
//! comment,
//! command that starts its hook and shells that have one.
//! Nothing about start files belongs to a tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Tool = { name: string; comment: string; howItIsStarted: string; shells: Shell[] };
//! ```

/// What:
/// The shells that have a hook.
/// Why:
/// A tool says which of them it can give a hook to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from './the_shells.ts';
/// ```
use crate::the_shells::Shell;

/// What:
/// One tool that puts a hook into a shell start file.
/// Why:
/// This package writes and removes lines for it without knowing the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tool = { name: string; comment: string; howItIsStarted: string; shells: Shell[]; alsoWithoutAPrompt: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tool {
    /// The program name a person types,
    /// such as `secret`.
    pub name: String,
    /// The comment above the line,
    /// which says what it does and which command changes it.
    pub comment: String,
    /// How the hook is started,
    /// without the shell name,
    /// such as `secret init` or `chromapm init`.
    pub how_it_is_started: String,
    /// The shells for which this tool has a hook.
    pub shells: Vec<Shell>,
    /// Whether the hook also counts in a shell in which nobody types,
    /// such as the one an agent starts.
    pub also_without_a_prompt: bool,
    /// Commands that started the hook before and no longer work.
    /// Their lines are replaced by the current line.
    pub earlier_start_commands: Vec<String>,
    /// A folder expression the line puts on `PATH` before it checks the program,
    /// or `None` when the line adds no folder.
    /// It is written with the shell's own variable syntax,
    /// such as `$HOME/.local/bin`.
    pub folder_to_put_on_path: Option<String>,
}

/// What:
/// Making a tool from what another package hands in.
/// Why:
/// Each tool keeps exactly these four facts in one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newTool(name: string, comment: string, howItIsStarted: string, shells: Shell[]): Tool
/// ```
impl Tool {
    /// What:
    /// Builds the description of one tool.
    /// Why:
    /// Other packages pass plain words and the shells they support.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newTool(name, comment, howItIsStarted, shells): Tool
    /// ```
    pub fn new(
        name: &str,
        comment: &str,
        how_it_is_started: &str,
        shells: &[Shell],
    ) -> Tool {
        return Tool {
            name: name.to_owned(),
            comment: comment.to_owned(),
            how_it_is_started: how_it_is_started.to_owned(),
            shells: shells.to_vec(),
            also_without_a_prompt: false,
            earlier_start_commands: Vec::new(),
            folder_to_put_on_path: None,
        };
    }

    /// What:
    /// The same tool,
    /// whose hook also counts in a shell in which nobody types.
    /// `mut self` takes the tool over and hands it on changed.
    /// Why:
    /// A prompt or a check of typed lines is for a person,
    /// and most hooks are.
    /// Folders on `PATH` and variables of a project are for programs as well:
    /// an agent reads the start file of a shell once without a prompt,
    /// and has to find the tools of the project afterwards.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const inShellsWithoutAPromptToo = (tool: Tool): Tool => ({ ...tool, alsoWithoutAPrompt: true });
    /// ```
    pub fn in_shells_without_a_prompt_too(mut self) -> Tool {
        self.also_without_a_prompt = true;
        return self;
    }

    /// What:
    /// The same tool,
    /// with commands that started its hook before.
    /// Why:
    /// An old line would fail once its command is gone,
    /// so adding the current line replaces it,
    /// and taking the line out removes it too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const replacingEarlierStartCommands = (tool: Tool, commands: string[]): Tool => ({ ...tool, earlierStartCommands: commands });
    /// ```
    pub fn replacing_earlier_start_commands(
        mut self,
        commands: &[&str],
    ) -> Tool {
        // What:
        // Each earlier command as an owned string.
        // Why:
        // The tool keeps the command after the slice it came from goes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.earlierStartCommands = commands.map((command) => command.toString());
        // ```
        self.earlier_start_commands = Vec::new();
        for command in commands {
            self.earlier_start_commands.push(command.to_string());
        }
        return self;
    }

    /// What:
    /// The same tool,
    /// whose line puts `folder` on `PATH` before it checks the program.
    /// `mut self` takes the tool over and hands it on changed.
    /// Why:
    /// A tool whose program stands in `~/.local/bin` must let a new terminal find it there
    /// before the line checks whether the program exists.
    /// The guard makes the line run again without adding the folder twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const puttingAFolderOnPath = (tool: Tool, folder: string): Tool => ({ ...tool, folderToPutOnPath: folder });
    /// ```
    pub fn putting_a_folder_on_path(
        mut self,
        folder: &str,
    ) -> Tool {
        // What:
        // The folder expression as an owned string.
        // Why:
        // The tool keeps it after the slice it came from goes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.folderToPutOnPath = folder.toString();
        // ```
        self.folder_to_put_on_path = Some(folder.to_string());
        return self;
    }

    /// What:
    /// Whether this tool has a hook for a shell.
    /// Why:
    /// A tool without a PowerShell hook offers only the shells it has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hasAHookFor(tool: Tool, shell: Shell): boolean
    /// ```
    pub fn has_a_hook_for(
        &self,
        shell: Shell,
    ) -> bool {
        return self.shells.contains(&shell);
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a_tool_with_a_hook.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_tool_with_a_hook_tests.rs"]
mod tests;
