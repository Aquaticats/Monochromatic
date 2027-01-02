//! What:
//!     Reading the Windows console's width,
//!     enabling colour only when it works,
//!     and reading and writing terminal text.
//! Why:
//!     The old console and Windows Terminal differ on colour,
//!     and screens wrap to the real window width.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function colorEnabled(): boolean
//! export function terminalWidth(): number
//! export function writeText(text: string): void
//! export function readAnswer(): string | undefined
//! ```

/// What:
///     `std::io::{ IsTerminal, Write }` test whether output is a terminal and write bytes.
/// Why:
///     Pipes get no colour and no questions,
///     while a terminal gets both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isatty } from 'node:tty';
/// ```
use std::io::{
    IsTerminal,
    Write,
};
/// What:
///     `std::sync::atomic::{ AtomicUsize, Ordering }` remembers the width of the progress line shown.
/// Why:
///     The next progress line and the next screen overwrite that one line instead of adding lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let progressLineWidth: number = 0;
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// What:
///     `windows::Win32::Foundation::{ HANDLE, INVALID_HANDLE_VALUE }` are the standard handle values.
/// Why:
///     Console size and mode calls take the standard output handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle types.
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    INVALID_HANDLE_VALUE,
};
/// What:
///     `windows::Win32::System::Console::{ CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
///     GetConsoleMode, GetConsoleProcessList, GetConsoleScreenBufferInfo, GetStdHandle, STD_OUTPUT_HANDLE,
///     SetConsoleMode, SetConsoleTitleW }` are the console mode value,
///     the screen buffer information and the calls that read the supported mode,
///     read the window width,
///     get the output handle,
///     set the mode,
///     list the console's processes and set its title.
/// Why:
///     Windows Terminal supports ANSI colour,
///     while the old console only does after enabling it,
///     and the width and progress-line rules come from the real console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 console calls.
/// ```
use windows::Win32::System::Console::{
    CONSOLE_MODE,
    CONSOLE_SCREEN_BUFFER_INFO,
    ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    GetConsoleMode,
    GetConsoleProcessList,
    GetConsoleScreenBufferInfo,
    GetStdHandle,
    STD_OUTPUT_HANDLE,
    SetConsoleMode,
    SetConsoleTitleW,
};

/// What:
///     `DEFAULT_WIDTH` is the width used when Windows reports no console window.
/// Why:
///     Pipes and redirected output still need a stable layout width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_WIDTH = 80;
/// ```
const DEFAULT_WIDTH: usize = 80;
/// What:
///     `PROGRESS_WIDTH` is the display width of the progress line currently on screen.
/// Why:
///     A later progress line or final screen clears exactly what was written there.
static PROGRESS_WIDTH: AtomicUsize = AtomicUsize::new(0);

/// What:
///     `is_terminal` reports whether both input and output are a terminal.
/// Why:
///     Questions are asked only when a person can answer them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTerminal(): boolean { return process.stdout.isTTY === true && process.stdin.isTTY === true; }
/// ```
pub fn is_terminal() -> bool {
    return std::io::stdout().is_terminal() && std::io::stdin().is_terminal();
}

/// What:
///     `owns_console` says whether this process is the only one attached to its console window.
/// Why:
///     When Windows settings starts `wfwc uninstall`,
///     Windows makes a new console for it and closes that window at exit unless wfwc waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownsConsole(): boolean
/// ```
pub fn owns_console() -> bool {
    // `[0u32; 2]` is the tiny buffer GetConsoleProcessList fills with attached process numbers.
    let mut processes: [u32; 2] = [0; 2];
    // SAFETY: the slice is valid for two entries and Windows writes at most that many.
    let count: u32 = unsafe { GetConsoleProcessList(&mut processes) };
    return count == 1;
}

/// What:
///     `set_title` names the console window with one plain title.
/// Why:
///     A window opened by Windows settings says what it is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setTitle(title: string): void
/// ```
pub fn set_title(title: &str) {
    let wide: windows::core::HSTRING = windows::core::HSTRING::from(title);
    // SAFETY: the wide string outlives the call and a failed title change is harmless.
    let _ = unsafe { SetConsoleTitleW(windows::core::PCWSTR(wide.as_ptr())) };
}

/// What:
///     `hold_window_open` prints the closing instruction and waits for Enter.
/// Why:
///     The person reads the last sentence before a window of its own closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdWindowOpen(): void { writeText('\n  Press Enter to close this window.\n'); readAnswer(); }
/// ```
pub fn hold_window_open() {
    write_text("\n  Press Enter to close this window.\n");
    let _answer: Option<String> = read_answer();
}

/// What:
///     `stdout_handle` returns the standard output handle when it is valid.
/// Why:
///     Console width and mode calls need that handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stdoutHandle(): HANDLE | undefined
/// ```
fn stdout_handle() -> Option<HANDLE> {
    // SAFETY: STD_OUTPUT_HANDLE is a fixed constant and the call returns a handle value.
    let handle: HANDLE = match unsafe { GetStdHandle(STD_OUTPUT_HANDLE) } {
        Ok(value) => value,
        Err(_) => return None,
    };
    if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
        return None;
    }
    // `Some(handle)` returns a usable console handle.
    return Some(handle);
}

/// What:
///     `color_enabled` turns on ANSI processing when the console supports it.
/// Why:
///     Colour is added only where the console shows it,
///     and never in a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function colorEnabled(): boolean {
///   if (!isTerminal()) return false;
///   try { enableVirtualTerminalProcessing(); return true; } catch { return false; }
/// }
/// ```
pub fn color_enabled() -> bool {
    if !is_terminal() {
        return false;
    }
    let Some(handle) = stdout_handle() else {
        return false;
    };
    let mut mode: CONSOLE_MODE = CONSOLE_MODE(0);
    // SAFETY: the handle is a valid standard output handle and the buffer is one mode value.
    let read = unsafe { GetConsoleMode(handle, &mut mode) };
    if read.is_err() {
        return false;
    }
    let wanted: CONSOLE_MODE = CONSOLE_MODE(mode.0 | ENABLE_VIRTUAL_TERMINAL_PROCESSING.0);
    // SAFETY: the handle is valid and the mode value is checked by Windows.
    let written = unsafe { SetConsoleMode(handle, wanted) };
    return written.is_ok();
}

/// What:
///     `terminal_width` reads the visible console window width.
/// Why:
///     Screens wrap to the window the person actually sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function terminalWidth(): number
/// ```
pub fn terminal_width() -> usize {
    if !is_terminal() {
        return DEFAULT_WIDTH;
    }
    let Some(handle) = stdout_handle() else {
        return DEFAULT_WIDTH;
    };
    let mut info: CONSOLE_SCREEN_BUFFER_INFO = CONSOLE_SCREEN_BUFFER_INFO::default();
    // SAFETY: the handle is valid and the info buffer is one struct.
    let read = unsafe { GetConsoleScreenBufferInfo(handle, &mut info) };
    if read.is_err() {
        return DEFAULT_WIDTH;
    }
    let columns: i32 = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left) + 1;
    if columns <= 0 {
        return DEFAULT_WIDTH;
    }
    return usize::try_from(columns).unwrap_or(DEFAULT_WIDTH);
}

/// What:
///     `write_text` writes exact text to standard output and flushes it.
/// Why:
///     Screens and help text reach the console in the order produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeText(text: string): void { process.stdout.write(text); }
/// ```
pub fn write_text(text: &str) {
    let previous: usize = PROGRESS_WIDTH.swap(0, Ordering::SeqCst);
    if previous > 0 {
        let mut stdout = std::io::stdout();
        let spaces: String = " ".repeat(previous);
        let _ = write!(stdout, "\r{spaces}\r");
        let _ = stdout.flush();
    }
    let mut output = std::io::stdout().lock();
    let _ = output.write_all(text.as_bytes());
    let _ = output.flush();
}

/// What:
///     `read_answer` reads one line from standard input.
/// Why:
///     Every question reads its answer through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAnswer(): string | undefined
/// ```
pub fn read_answer() -> Option<String> {
    let mut line: String = String::new();
    let read = std::io::stdin().read_line(&mut line);
    match read {
        Ok(0) => return None,
        Ok(_) => return Some(line),
        Err(_) => return None,
    }
}

/// What:
///     `write_progress` writes the still-searching progress screen to the console.
/// Why:
///     A slow folder search announces how many programs it found so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProgress(found: number): void
/// ```
pub fn write_progress(found: u32) {
    let screen = wfwc_rule_core::screen::still_searching_found_screen(found);
    let color: bool = color_enabled();
    let text: String = wfwc_rule_core::screen::render_screen(
        &screen,
        wfwc_rule_core::screen::RenderOptions::new(terminal_width(), color),
    );
    write_progress_line(text.trim_end_matches('\n'));
}

/// What:
///     `write_still_working` writes one still-working line in place on a terminal.
/// Why:
///     The command says once that the service is still working and then goes on waiting for its real answer.
pub fn write_still_working() {
    if !is_terminal() {
        return;
    }
    let screen = wfwc_rule_core::screen::still_working_screen();
    let color: bool = color_enabled();
    let text: String = wfwc_rule_core::screen::render_screen(
        &screen,
        wfwc_rule_core::screen::RenderOptions::new(terminal_width(), color),
    );
    write_progress_line(text.trim_end_matches('\n'));
}

/// What:
///     `write_progress_line` writes the still-searching line in place on one line.
/// Why:
///     Progress updates replace the line instead of adding a new line each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProgressLine(text: string): void
/// ```
pub fn write_progress_line(text: &str) {
    let width: usize = wfwc_rule_core::screen::display_width(text);
    let previous: usize = PROGRESS_WIDTH.swap(width, Ordering::SeqCst);
    let padding: usize = previous.saturating_sub(width);
    let spaces: String = " ".repeat(padding);
    let mut stdout = std::io::stdout();
    let _ = write!(stdout, "\r{text}{spaces}");
    let _ = stdout.flush();
}
