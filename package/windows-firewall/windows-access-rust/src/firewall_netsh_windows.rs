//! What:
//!     Running netsh delete rule commands without any temporary file,
//!     one command as direct arguments and several through standard input.
//! Why:
//!     A script file in the shared temporary folder could be swapped by another user
//!     before the system-account netsh reads it,
//!     so commands travel only through arguments or a pipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runNetshDeleteScript(lines: string[]): number[]
//! ```

/// What:
///     `std::io::Write` writes command lines into the child's standard input pipe.
/// Why:
///     Several netsh commands travel through standard input instead of a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// What:
///     `std::os::windows::process::CommandExt` sets `CREATE_NO_WINDOW` on the child process.
/// Why:
///     Starting netsh must not open a console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `child_process.spawn` with `windowsHide: true`.
/// ```
use std::os::windows::process::CommandExt;
/// What:
///     `std::path::PathBuf` owns the full netsh path and the fixed system working directory.
/// Why:
///     Both paths come from Windows' system folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///     `std::process::{Command, Stdio}` starts netsh with arguments or a standard input pipe and captured output.
/// Why:
///     The exit code,
///     output and deleted counts are read from the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A netsh failure carries its exit code and output in the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::netsh_result::netsh_delete_result` decides a finished netsh run from its exit code,
///     never from the language of its sentence.
/// Why:
///     A localized netsh sentence must not turn a successful removal into an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { netshDeleteResult } from './netsh_result.ts';
/// ```
use crate::netsh_result::netsh_delete_result;
/// What:
///     `crate::version_value::string_from_wide_units` decodes the UTF-16 folder path Windows returns.
/// Why:
///     `GetSystemDirectoryW` fills a UTF-16 buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `windows::Win32::System::SystemInformation::GetSystemDirectoryW` finds the system folder.
/// Why:
///     netsh is started by its full path in the system folder and runs with that fixed working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to GetSystemDirectoryW.
/// ```
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
/// What:
///     `windows::Win32::System::Threading::CREATE_NO_WINDOW` hides the child's console window.
/// Why:
///     A firewall change must not flash a console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATE_NO_WINDOW = 0x08000000;
/// ```
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// What:
///     `run_netsh_delete_script` runs one delete command as direct arguments,
///     or several commands through one netsh standard input pipe.
///     netsh starts by its full system-folder path with the system folder as working directory
///     and an empty environment;
///     the exit code decides success and the rules read afterwards show what changed.
/// Why:
///     No temporary file exists for another user to swap,
///     and the printed sentence cannot be parsed because Windows translates it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runNetshDeleteScript(lines: string[]): void
/// ```
pub(crate) fn run_netsh_delete_script(lines: &[String]) -> Result<(), AccessError> {
    if lines.is_empty() {
        // `Ok(())` is the success result with no value, like `return;` in TypeScript.
        return Ok(());
    }
    let system_dir: PathBuf = system_directory()?;
    let netsh: PathBuf = system_dir.join("netsh.exe");
    let output = if lines.len() == 1 {
        let tokens: Vec<String> = command_tokens(lines[0].as_str())?;
        Command::new(netsh.as_path())
            .args(tokens.iter())
            .current_dir(system_dir.as_path())
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW.0)
            .output()
            .map_err(|error| return AccessError::io("running netsh", &error))?
    } else {
        run_piped_commands(netsh.as_path(), system_dir.as_path(), lines)?
    };
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    return netsh_delete_result(
        output.status.success(),
        output.status.code(),
        stdout.as_str(),
        stderr.as_str(),
    );
}

/// What:
///     `run_piped_commands` starts netsh with no arguments and writes every command line to its standard input.
/// Why:
///     One pipe carries many commands with no file and no second netsh process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPipedCommands(netsh: string, cwd: string, lines: string[]): Output
/// ```
fn run_piped_commands(
    netsh: &std::path::Path,
    system_dir: &std::path::Path,
    lines: &[String],
) -> Result<std::process::Output, AccessError> {
    // `String::new()` starts the whole CRLF-separated command text.
    let mut script: String = String::new();
    for line in lines {
        script.push_str(line);
        script.push_str("\r\n");
    }
    let mut child = Command::new(netsh)
        .current_dir(system_dir)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|error| return AccessError::io("running netsh", &error))?;
    let mut stdin = child.stdin.take().ok_or_else(|| {
        return AccessError::new(
            "running netsh",
            "netsh standard input is unavailable".to_string(),
        );
    })?;
    // The writer thread keeps netsh's output pipe drained while the commands are written.
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(script.as_bytes());
        drop(stdin);
    });
    let output = child
        .wait_with_output()
        .map_err(|error| return AccessError::io("waiting for netsh", &error))?;
    let _ = writer.join();
    return Ok(output);
}

/// What:
///     `command_tokens` splits one netsh command line into arguments,
///     removing double quotes around values with spaces.
/// Why:
///     One command is passed to netsh directly as an argument list without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandTokens(line: string): string[]
/// ```
fn command_tokens(line: &str) -> Result<Vec<String>, AccessError> {
    // `Vec::new()` starts an empty token list.
    let mut tokens: Vec<String> = Vec::new();
    // `String::new()` starts the token being built.
    let mut current: String = String::new();
    let mut in_quotes: bool = false;
    let mut has_token: bool = false;
    for character in line.chars() {
        if character == '"' {
            in_quotes = !in_quotes;
            has_token = true;
            continue;
        }
        if character == ' ' && !in_quotes {
            if has_token {
                tokens.push(std::mem::take(&mut current));
                has_token = false;
            }
            continue;
        }
        current.push(character);
        has_token = true;
    }
    if in_quotes {
        return Err(AccessError::new(
            "building the netsh arguments",
            format!("unclosed quote in command: {line}"),
        ));
    }
    if has_token {
        tokens.push(current);
    }
    return Ok(tokens);
}

/// What:
///     `system_directory` reads the Windows system folder with `GetSystemDirectoryW`.
/// Why:
///     The system folder holds netsh and is the fixed working directory,
///     and the folder around it is the folder of Windows,
///     which a folder search stays out of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDirectory(): string
/// ```
pub(crate) fn system_directory() -> Result<PathBuf, AccessError> {
    // SAFETY: a null buffer asks only for the required size.
    let needed: u32 = unsafe { GetSystemDirectoryW(None) };
    if needed == 0 {
        let error = windows::core::Error::from_thread();
        return Err(AccessError::with_code(
            "GetSystemDirectoryW",
            error.code().0,
            error.message(),
        ));
    }
    // `+ 2` leaves room for the terminating zero unit in both the probe and full forms.
    let mut buffer: Vec<u16> = vec![0u16; needed as usize + 2];
    // SAFETY: the buffer holds at least `needed` units.
    let written: u32 = unsafe { GetSystemDirectoryW(Some(buffer.as_mut_slice())) };
    if written == 0 || written as usize >= buffer.len() {
        let error = windows::core::Error::from_thread();
        return Err(AccessError::with_code(
            "GetSystemDirectoryW",
            error.code().0,
            error.message(),
        ));
    }
    let text: String = string_from_wide_units(&buffer[..written as usize]);
    return Ok(PathBuf::from(text));
}
