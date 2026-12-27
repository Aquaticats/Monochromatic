//! What:
//! The hook text of each shell and the shell code that applies variables.
//! Why:
//! The hooks are files of their own so each shell's checker can read them,
//! and values become shell text only here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const hookText = (shell: Shell): string => shell === 'bash' ? BASH : shell === 'zsh' ? ZSH : shell === 'fish' ? FISH : PWSH;
//! ```

/// The bash hook,
/// loaded at build time.
const BASH_HOOK: &str = include_str!("../hooks/hook_for_bash.bash");
/// The zsh hook,
/// loaded at build time.
const ZSH_HOOK: &str = include_str!("../hooks/hook_for_zsh.zsh");
/// The fish hook,
/// loaded at build time.
const FISH_HOOK: &str = include_str!("../hooks/hook_for_fish.fish");
/// The PowerShell hook,
/// loaded at build time.
const PWSH_HOOK: &str = include_str!("../hooks/hook_for_pwsh.ps1");

/// What:
/// The four shells that load a hook.
/// Why:
/// Each has its own start file,
/// prompt hook and quoting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shell = 'bash' | 'zsh' | 'fish' | 'pwsh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shell {
    /// The Bourne Again shell.
    Bash,
    /// The Z shell.
    Zsh,
    /// The friendly interactive shell.
    Fish,
    /// PowerShell 7 and newer.
    Pwsh,
}

/// What:
/// The names of the four shells.
/// Why:
/// The command line,
/// the tests and the hook all call a shell by the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameOf = (shell: Shell): string => shell;
/// ```
impl Shell {
    /// What:
    /// The name of the shell and of the program that runs it.
    /// Why:
    /// The command line and tests print it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(shell: Shell): string
    /// ```
    pub fn name(self) -> &'static str {
        return match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
            Shell::Pwsh => "pwsh",
        };
    }
}

/// What:
/// Reads a shell by its name.
/// Why:
/// The command line and the hidden apply command name it as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shellFromName = (name: string): Shell | undefined => ({ bash: 'bash', zsh: 'zsh', fish: 'fish', pwsh: 'pwsh' } as const)[name];
/// ```
pub fn shell_from_name(name: &str) -> Option<Shell> {
    return match name {
        "bash" => Some(Shell::Bash),
        "zsh" => Some(Shell::Zsh),
        "fish" => Some(Shell::Fish),
        "pwsh" => Some(Shell::Pwsh),
        _ => None,
    };
}

/// What:
/// The hook text for a shell.
/// Why:
/// `folder-variables init bash` prints this,
/// and the person's start file loads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hook_text(shell: Shell): string
/// ```
pub fn hook_text(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => BASH_HOOK,
        Shell::Zsh => ZSH_HOOK,
        Shell::Fish => FISH_HOOK,
        Shell::Pwsh => PWSH_HOOK,
    };
}

/// What:
/// The signs that end a text between single quotes in PowerShell.
/// Why:
/// The typographic ones count there as much as the plain one.
/// A value with one of them would end early,
/// and what follows it would run as a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SINGLE_QUOTES_OF_POWERSHELL = ["'", '\u2018', '\u2019', '\u201a', '\u201b'];
/// ```
const SINGLE_QUOTES_OF_POWERSHELL: [char; 5] =
    ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];

/// What:
/// One text as a single-quoted shell word.
/// Why:
/// Values with spaces,
/// quotes,
/// `$()` ,
/// backticks and line breaks must stay plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quote(shell: Shell, text: string): string
/// ```
pub fn quote(
    shell: Shell,
    text: &str,
) -> String {
    return match shell {
        Shell::Bash | Shell::Zsh => {
            let escaped: String = text.replace('\'', "'\\''");
            format!("'{escaped}'")
        }
        Shell::Fish => {
            let mut escaped: String = String::new();
            for character in text.chars() {
                match character {
                    '\\' => escaped.push_str("\\\\"),
                    '\'' => escaped.push_str("\\'"),
                    other => escaped.push(other),
                }
            }
            format!("'{escaped}'")
        }
        Shell::Pwsh => {
            let mut escaped: String = String::with_capacity(text.len());
            for sign in text.chars() {
                escaped.push(sign);
                // What: a single quote of any kind is written twice.
                // Why: PowerShell reads two of them as one that belongs to the text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (SINGLE_QUOTES_OF_POWERSHELL.includes(sign)) escaped += sign;
                // ```
                if SINGLE_QUOTES_OF_POWERSHELL.contains(&sign) {
                    escaped.push(sign);
                }
            }
            format!("'{escaped}'")
        }
    };
}

/// What:
/// The shell line that sets a variable to a value.
/// Why:
/// Apply prints only plain assignments and unsets,
/// so a shell needs no helper functions to apply them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exportLine = (shell: Shell, name: string, value: string) =>
///   shell === 'fish' ? `set -gx ${name} ${quote(shell, value)}\n` :
///   shell === 'pwsh' ? `$env:${name} = ${quote(shell, value)}\n` :
///   `export ${name}=${quote(shell, value)}\n`;
/// ```
pub fn export_variable_line(
    shell: Shell,
    name: &str,
    value: &str,
) -> String {
    return match shell {
        Shell::Bash | Shell::Zsh => format!("export {name}={}\n", quote(shell, value)),
        Shell::Fish => format!("set -gx {name} {}\n", quote(shell, value)),
        Shell::Pwsh => format!("$env:{name} = {}\n", quote(shell, value)),
    };
}

/// What:
/// The shell line that unsets a variable.
/// Why:
/// A variable the project created is removed when leaving,
/// and the record is unset when nothing is managed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unsetLine = (shell: Shell, name: string) =>
///   shell === 'fish' ? `set -e ${name}\n` :
///   shell === 'pwsh' ? `$env:${name} = $null\n` :
///   `unset ${name}\n`;
/// ```
pub fn unset_variable_line(
    shell: Shell,
    name: &str,
) -> String {
    return match shell {
        Shell::Bash | Shell::Zsh => format!("unset {name}\n"),
        Shell::Fish => format!("set -e {name}\n"),
        // In PowerShell an empty value is a variable that is there; assigning $null removes it.
        Shell::Pwsh => format!("$env:{name} = $null\n"),
    };
}
