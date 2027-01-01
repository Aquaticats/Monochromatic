//! What:
//! The terminal set to read single keys without showing them,
//! and the width of the terminal.
//! Why:
//! The list of shells and a hidden value both need keys that arrive one by one,
//! and each system has its own calls for that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Hidden { static begin(): Hidden; [Symbol.dispose](): void; }
//! function terminalWidth(): number;
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Changing the terminal mode can fail,
/// and this file hands those failures back as `io::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin.setRawMode(true)`.
/// ```
use std::io;

/// What:
/// The terminal's modes on Unix:
/// its local modes,
/// the choice to apply a change now,
/// the whole settings record,
/// and the two calls that read and write it.
/// Why:
/// Unix hides typed keys with the calls of the terminal library this repository already uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tcgetattr, tcsetattr } from 'rustix/termios';
/// ```
#[cfg(unix)]
use rustix::termios::{
    LocalModes,
    OptionalActions,
    Termios,
    tcgetattr,
    tcsetattr,
};

/// What:
/// The terminal's width on Unix.
/// Why:
/// A line of the list that breaks in two would spoil the drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tcgetwinsize } from 'rustix/termios';
/// ```
#[cfg(unix)]
use rustix::termios::tcgetwinsize;

/// What:
/// The Windows console handle type.
/// Why:
/// Every console mode and width call takes the handle of one stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
#[cfg(windows)]
use windows::Win32::Foundation::HANDLE;

/// What:
/// The error Windows gives when a handle does not name a console,
/// and the type that carries a Windows error code.
/// Why:
/// A redirected stream is no error,
/// only a stream with no console mode,
/// and the error code tells that case from a real failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 error code.
/// ```
#[cfg(windows)]
use windows::Win32::Foundation::{
    ERROR_INVALID_HANDLE,
    WIN32_ERROR,
};

/// What:
/// The Windows console calls and mode flags:
/// the mode value and its flags for hiding typed keys,
/// the screen size record,
/// and the calls that read a mode,
/// read the window,
/// get a standard handle,
/// and set a mode.
/// Why:
/// The repository already uses Microsoft's Win32 bindings for its console work,
/// and PowerShell's console needs the same calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GetConsoleMode, SetConsoleMode, GetConsoleScreenBufferInfo } from 'windows/Win32/System/Console';
/// ```
#[cfg(windows)]
use windows::Win32::System::Console::{
    CONSOLE_MODE,
    CONSOLE_SCREEN_BUFFER_INFO,
    ENABLE_ECHO_INPUT,
    ENABLE_LINE_INPUT,
    ENABLE_PROCESSED_INPUT,
    ENABLE_VIRTUAL_TERMINAL_INPUT,
    ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    GetConsoleMode,
    GetConsoleScreenBufferInfo,
    GetStdHandle,
    STD_ERROR_HANDLE,
    STD_INPUT_HANDLE,
    SetConsoleMode,
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A terminal whose mode cannot be put back must tell the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from './lines_for_a_person.ts';
/// ```
use crate::lines_for_a_person::remark;

/// What:
/// The width used when the terminal names none.
/// Why:
/// A pipe or a stream without a window still gets a stable layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_WIDTH = 80;
/// ```
const DEFAULT_WIDTH: usize = 80;

/// What:
/// A terminal that gives each key at once and does not show it.
/// It goes back to how it was when this value goes away.
/// Why:
/// That happens also when reading fails in the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Hidden { [Symbol.dispose]() { process.stdin.setRawMode(false); } }
/// ```
#[cfg(unix)]
pub struct Hidden {
    /// What:
    /// The terminal settings before this value changed them.
    /// Why:
    /// Putting the terminal back needs the record it had.
    before: Termios,
}

/// What:
/// A Windows console that gives each key at once and does not show it,
/// with the output mode that draws the list's marks and colours.
/// Why:
/// Both modes go back to what they were when this value goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Hidden { [Symbol.dispose]() { SetConsoleMode(input, beforeInput); } }
/// ```
#[cfg(windows)]
pub struct Hidden {
    /// What:
    /// The console input handle whose mode this value changed.
    /// Why:
    /// Putting the mode back needs the same handle.
    input: HANDLE,
    /// What:
    /// The input mode the handle had before.
    /// Why:
    /// The value puts back exactly what it found.
    before_input: CONSOLE_MODE,
    /// What:
    /// The error stream handle and its mode,
    /// when that stream is a console.
    /// Why:
    /// The list writes its marks to the error stream,
    /// and a pipe has no mode to change.
    error: Option<(HANDLE, CONSOLE_MODE)>,
}

/// What:
/// Switching the hiding on.
/// `io::Error` is the failure when the stream is no terminal or the system refuses the change.
/// Why:
/// Switching it off happens by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.setRawMode(true);
/// ```
impl Hidden {
    /// What:
    /// Stops the terminal from showing keys,
    /// from collecting a whole line and from ending programs.
    /// Why:
    /// A terminal that collects lines cuts them off after 4096 bytes,
    /// and some keys are longer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor()
    /// ```
    #[cfg(unix)]
    pub fn begin() -> io::Result<Hidden> {
        // What:
        // `tcgetattr` reads the settings of the terminal on standard input.
        // Why:
        // The old settings are the ones that are put back later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = tcgetattr(process.stdin.fd);
        // ```
        let before: Termios = tcgetattr(io::stdin())?;
        let mut hidden: Termios = before.clone();
        hidden.local_modes &= !(LocalModes::ECHO | LocalModes::ICANON | LocalModes::ISIG);
        tcsetattr(io::stdin(), OptionalActions::Flush, &hidden)?;
        return Ok(Hidden {
            before,
        });
    }

    /// What:
    /// Puts the Windows console into mode for single keys,
    /// turns on the processing of the list's marks and colours,
    /// and remembers what both streams had.
    /// Why:
    /// Arrow keys arrive as escape sequences only with virtual terminal input,
    /// and the list draws with the marks of a virtual terminal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const input = GetStdHandle(STD_INPUT_HANDLE);
    /// const beforeInput = GetConsoleMode(input);
    /// SetConsoleMode(input, (beforeInput & ~(ECHO | LINE | PROCESSED)) | VT_INPUT);
    /// ```
    #[cfg(windows)]
    pub fn begin() -> io::Result<Hidden> {
        // What:
        // `GetStdHandle` hands over the console's standard input handle.
        // Why:
        // Reading and changing the mode of the console needs that handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = GetStdHandle(STD_INPUT_HANDLE);
        // ```
        let input: HANDLE = unsafe { GetStdHandle(STD_INPUT_HANDLE) }.map_err(|error| {
            return io::Error::other(format!("cannot get the console input: {error}"));
        })?;
        // What:
        // `GetConsoleMode` fills `before_input` with the flags the console has now.
        // Why:
        // The console is put back to exactly these flags when the value goes away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const beforeInput = GetConsoleMode(input);
        // ```
        let mut before_input: CONSOLE_MODE = CONSOLE_MODE::default();
        unsafe { GetConsoleMode(input, &mut before_input) }.map_err(|error| {
            return io::Error::other(format!("cannot read the console input mode: {error}"));
        })?;
        // What:
        // The echo,
        // line collection and processed keys are cleared,
        // and virtual terminal input is set.
        // Why:
        // A key has to arrive at once as its bytes,
        // and an arrow key has to arrive as the escape sequence the list reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wanted = CONSOLE_MODE((beforeInput.0 & ~(ECHO | LINE | PROCESSED)) | VT_INPUT);
        // ```
        let cleared: u32 = before_input.0
            & !(ENABLE_ECHO_INPUT.0 | ENABLE_LINE_INPUT.0 | ENABLE_PROCESSED_INPUT.0);
        let wanted: CONSOLE_MODE = CONSOLE_MODE(cleared | ENABLE_VIRTUAL_TERMINAL_INPUT.0);
        unsafe { SetConsoleMode(input, wanted) }.map_err(|error| {
            return io::Error::other(format!("cannot set the console input mode: {error}"));
        })?;
        // What:
        // The error stream gets virtual terminal processing when it is a console.
        // Why:
        // The list writes bold and cursor moves as escape sequences;
        // a redirected stream has no console mode and needs none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = enableVirtualTerminalOnStderr();
        // ```
        let error: Option<(HANDLE, CONSOLE_MODE)> = enable_virtual_terminal_on_errors()?;
        return Ok(Hidden {
            input,
            before_input,
            error,
        });
    }
}

/// What:
/// Turns on the processing of virtual terminal sequences on the error stream of a Windows console.
/// `None` means the stream is no console and has no mode.
/// Why:
/// The list of shells draws with cursor moves and bold marks on the error stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enableVirtualTerminalOnErrors(): [Handle, number] | undefined
/// ```
#[cfg(windows)]
fn enable_virtual_terminal_on_errors() -> io::Result<Option<(HANDLE, CONSOLE_MODE)>> {
    // What:
    // A standard handle that is absent or not a console is no failure here.
    // Why:
    // A program may write the list to a pipe,
    // and only a console has a mode to change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = GetStdHandle(STD_ERROR_HANDLE);
    // ```
    let handle: HANDLE = match unsafe { GetStdHandle(STD_ERROR_HANDLE) } {
        Ok(found) => found,
        Err(_) => return Ok(None),
    };
    let mut before: CONSOLE_MODE = CONSOLE_MODE::default();
    // What:
    // `GetConsoleMode` fails on a redirected stream with the error for an invalid handle.
    // Why:
    // A pipe has no mode,
    // and any other failure is a real problem that is told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { before = GetConsoleMode(handle); } catch (e) { if (e.code === ERROR_INVALID_HANDLE) return undefined; throw e; }
    // ```
    match unsafe { GetConsoleMode(handle, &mut before) } {
        Ok(()) => {}
        Err(error) if WIN32_ERROR::from_error(&error) == Some(ERROR_INVALID_HANDLE) => {
            return Ok(None);
        }
        Err(error) => {
            return Err(io::Error::other(format!(
                "cannot read the console output mode: {error}"
            )));
        }
    }
    let wanted: CONSOLE_MODE = CONSOLE_MODE(before.0 | ENABLE_VIRTUAL_TERMINAL_PROCESSING.0);
    if wanted == before {
        return Ok(None);
    }
    unsafe { SetConsoleMode(handle, wanted) }.map_err(|error| {
        return io::Error::other(format!("cannot set the console output mode: {error}"));
    })?;
    return Ok(Some((handle, before)));
}

/// What:
/// Puts the terminal onto the Unix settings it had before.
/// Why:
/// Rust calls this by itself when the value goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { process.stdin.setRawMode(false); }
/// ```
#[cfg(unix)]
impl Drop for Hidden {
    /// Sets everything as it was.
    fn drop(&mut self) {
        if let Err(problem) = tcsetattr(io::stdin(), OptionalActions::Flush, &self.before) {
            remark(&format!(
                "secret: the terminal still hides what you type; type: reset ({problem})"
            ));
        }
    }
}

/// What:
/// Puts the Windows console input and output modes back to what they had.
/// Why:
/// Rust calls this by itself when the value goes away,
/// also when reading fails in the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { SetConsoleMode(input, beforeInput); if (error) SetConsoleMode(error[0], error[1]); }
/// ```
#[cfg(windows)]
impl Drop for Hidden {
    /// Sets both modes as they were.
    fn drop(&mut self) {
        if let Err(error) = unsafe { SetConsoleMode(self.input, self.before_input) } {
            remark(&format!(
                "secret: the terminal still hides what you type; type: reset ({error})"
            ));
        }
        if let Some((handle, before)) = self.error
            && let Err(error) = unsafe { SetConsoleMode(handle, before) }
        {
            remark(&format!(
                "secret: the terminal keeps its drawing mode; close this terminal ({error})"
            ));
        }
    }
}

/// What:
/// How wide the terminal of the error stream is.
/// `DEFAULT_WIDTH` is the answer when the terminal names no width.
/// Why:
/// The list cuts each line to fit the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function terminalWidth(): number {
///   const size = tcgetwinsize(process.stderr.fd);
///   return size?.ws_col > 0 ? size.ws_col : 80;
/// }
/// ```
#[cfg(unix)]
pub fn terminal_width() -> usize {
    return match tcgetwinsize(io::stderr()) {
        Ok(size) if size.ws_col > 0 => usize::from(size.ws_col),
        _ => DEFAULT_WIDTH,
    };
}

/// What:
/// How wide the Windows console of the error stream is.
/// `DEFAULT_WIDTH` is the answer when the stream names no window.
/// Why:
/// The list cuts each line to fit the console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function terminalWidth(): number {
///   const info = GetConsoleScreenBufferInfo(GetStdHandle(STD_ERROR_HANDLE));
///   return info ? info.srWindow.Right - info.srWindow.Left + 1 : 80;
/// }
/// ```
#[cfg(windows)]
pub fn terminal_width() -> usize {
    // What:
    // A handle that cannot be read leaves the default width.
    // Why:
    // The list must still be drawn when the error stream is a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = GetStdHandle(STD_ERROR_HANDLE);
    // ```
    let Ok(handle) = (unsafe { GetStdHandle(STD_ERROR_HANDLE) }) else {
        return DEFAULT_WIDTH;
    };
    let mut info: CONSOLE_SCREEN_BUFFER_INFO = CONSOLE_SCREEN_BUFFER_INFO::default();
    if unsafe { GetConsoleScreenBufferInfo(handle, &mut info) }.is_err() {
        return DEFAULT_WIDTH;
    }
    let columns: i32 = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left) + 1;
    if columns <= 0 {
        return DEFAULT_WIDTH;
    }
    return usize::try_from(columns).unwrap_or(DEFAULT_WIDTH);
}
