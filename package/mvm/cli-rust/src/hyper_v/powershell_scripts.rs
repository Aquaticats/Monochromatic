//! What:
//!     The PowerShell scripts the Hyper-V exec command writes on the Windows computer:
//!     the guest wrapper,
//!     the Windows command body,
//!     the exec and stop scripts,
//!     and the PowerShell quoting helpers.
//! Why:
//!     The scripts must match today's TypeScript program exactly so the host's stand-in and a real Windows guest read them alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/windows-machine-scripts.ts and windows-machine-guest-scripts.ts
//! ```

/// Import the PowerShell single-quote helper shared with host files.
/// What:
///     `power_shell_quote` wraps text in single quotes and doubles embedded single quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     Credentials paths and command words stand inside PowerShell scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text: string) => `'${text.replaceAll("'", "''")}'`;
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::power_shell_quote;

/// Whether a character is whitespace Windows PowerShell wraps a native argument for.
/// What:
///     `fn is_power_shell_wrapped_whitespace` matches JavaScript's `\s`,
/// including its byte-order mark case.
///     Its sibling is `char::is_whitespace`,
/// which follows Unicode White_Space and differs at U+FEFF.
/// Why:
///     Today's native argument quoting wraps a value exactly when PowerShell joins it with spaces around whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapped = /\s/u.test(word);
/// ```
fn is_power_shell_wrapped_whitespace(character: char) -> bool {
    return character.is_whitespace() || character == '\u{feff}';
}

/// Quote one caller word for the command line Windows PowerShell 5.1 builds for a native program.
/// What:
///     `pub(crate) fn windows_native_argument_text` escapes quotes,
///     doubles trailing backslashes when the word is wrapped in double quotes,
///     and turns an empty word into two quote characters.
///     Its sibling is today's `windowsNativeArgumentText`.
/// Why:
///     PowerShell 5.1 hands native arguments to a program unchanged only for this spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsNativeArgumentText(word) { if (word === '') return '""'; let result = ''; let backslashes = 0; ... }
/// ```
pub(crate) fn windows_native_argument_text(word: &str) -> String {
    if word.is_empty() {
        return String::from("\"\"");
    }
    let wrapped: bool = word.chars().any(is_power_shell_wrapped_whitespace);
    let mut result: String = String::new();
    let mut backslashes: usize = 0;
    for character in word.chars() {
        if character == '\\' {
            backslashes += 1;
            continue;
        }
        if character == '"' {
            for _index in 0..(backslashes * 2 + 1) {
                result.push('\\');
            }
            result.push('"');
            backslashes = 0;
            continue;
        }
        for _index in 0..backslashes {
            result.push('\\');
        }
        result.push(character);
        backslashes = 0;
    }
    let doubled: usize = if wrapped {
        backslashes * 2
    } else {
        backslashes
    };
    for _index in 0..doubled {
        result.push('\\');
    }
    return result;
}

/// Build the PowerShell body the caller's words become.
/// What:
///     `pub(crate) fn windows_machine_command_body` answers one word as the whole line,
///     or several words as a command name with PowerShell and native argument arrays.
///     Its sibling is today's `windowsMachineCommandBody`.
/// Why:
///     A Windows guest runs one word as a PowerShell line and several words as a program with its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsMachineCommandBody({ words }) { ... }
/// ```
pub(crate) fn windows_machine_command_body(words: &[String]) -> String {
    let mut iterator = words.iter();
    let only: String = match iterator.next() {
        Some(word) => word.clone(),
        None => String::new(),
    };
    let rest: Vec<String> = iterator.cloned().collect();
    let body: String = if rest.is_empty() {
        only.clone()
    } else {
        let mut quoted_arguments: Vec<String> = Vec::with_capacity(rest.len());
        let mut native_arguments: Vec<String> = Vec::with_capacity(rest.len());
        for word in rest.iter() {
            quoted_arguments.push(power_shell_quote(word.as_str()));
            native_arguments.push(power_shell_quote(
                windows_native_argument_text(word.as_str()).as_str(),
            ));
        }
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!(
            "$mvmCommandName = {}",
            power_shell_quote(only.as_str())
        ));
        lines.push(format!(
            "$mvmArguments = @({})",
            quoted_arguments.join(", ")
        ));
        lines.push(format!(
            "$mvmNativeArguments = @({})",
            native_arguments.join(", ")
        ));
        lines.push(String::from(
            "$mvmCommand = Get-Command -Name $mvmCommandName -ErrorAction Stop",
        ));
        lines.push(String::from(
            "if ($mvmCommand.CommandType -eq 'Application') { & $mvmCommand.Path @mvmNativeArguments } else { & $mvmCommandName @mvmArguments }",
        ));
        lines.join("\n")
    };
    let lines: Vec<String> = vec![
        String::from("$ProgressPreference = 'SilentlyContinue'"),
        String::from("$OutputEncoding = New-Object System.Text.UTF8Encoding($false)"),
        String::from("[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)"),
        String::from("$ErrorActionPreference = 'Stop'"),
        String::from("try {"),
        body,
        String::from("if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }"),
        String::from("} catch {"),
        String::from("[Console]::Error.WriteLine($_.Exception.Message)"),
        String::from("exit 1"),
        String::from("}"),
        String::new(),
    ];
    return lines.join("\n");
}

/// Join one file name onto a Windows machine's attempt folder with the folder's separator.
/// What:
///     `pub(crate) fn windows_machine_child_path` uses `/` when the folder contains one and `\` otherwise.
///     Its sibling is today's `windowsMachineChildPath`.
/// Why:
///     A throwaway host root spelled with forward slashes and a Windows folder both name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const windowsMachineChildPath = ({ file, folder }) => `${folder}${folder.includes('/') ? '/' : '\\'}${file}`;
/// ```
pub(crate) fn windows_machine_child_path(
    folder: &str,
    file: &str,
) -> String {
    let separator: char = if folder.contains('/') { '/' } else { '\\' };
    return format!("{folder}{separator}{file}");
}

/// Join one file name onto a host folder after trimming trailing separators.
/// What:
///     `pub(crate) fn host_path_child` answers today's `hostPath`.
///     Its sibling is `windows_machine_child_path`,
/// which keeps every separator of the folder.
/// Why:
///     An uploaded script's path is built with today's `hostPath` rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostPath({ parts, root }) { const separator = root.includes('/') ? '/' : '\\'; ... }
/// ```
pub(crate) fn host_path_child(
    root: &str,
    file: &str,
) -> String {
    let separator: char = if root.contains('/') { '/' } else { '\\' };
    let trimmed: &str = root.trim_end_matches(|character| {
        return character == '/' || character == '\\';
    });
    return format!("{trimmed}{separator}{file}");
}
