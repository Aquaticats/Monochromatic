//! What:
//! Gives a running shell session a window of another size.
//! Why:
//! A prompt is drawn for the width the window had,
//! and only a real change of size shows what a person then sees.

/// Import the file type of the pseudo-terminal master.
/// What:
/// `File` owns the master's operating system descriptor.
/// Why:
/// The kernel is told the new size through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the terminal's size record.
/// What:
/// `TermSize` holds a column and a row count in the shape `Term` takes.
/// Why:
/// A resized window gives the emulated screen its new size with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TermSize = { columns: number; screenLines: number };
/// ```
use alacritty_terminal::term::test::TermSize;

/// Import the session type.
/// What:
/// `ScreenSession` is one running shell and its emulated screen.
/// Why:
/// Changing the size is one more thing a test does to a session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenSession } from './a_shell_session_on_a_pseudo_terminal.ts';
/// ```
use crate::a_shell_session_on_a_pseudo_terminal::ScreenSession;

/// What:
/// The operation that changes the window size of a session.
/// Why:
/// It stands beside the session's other operations in a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ScreenSession.prototype.resize = function (columns: number, rows: number): void { /* ... */ };
/// ```
impl ScreenSession {
    /// What:
    /// Gives the window a new size,
    /// as dragging its edge does:
    /// the emulated screen moves its rows to fit,
    /// and the kernel sends the program in front `SIGWINCH`.
    /// `columns` and `rows` are the new size.
    /// Why:
    /// A prompt drawn for one width must still be right after the window changed.
    /// The answer to a shell that asks its terminal for the size in text stays the first size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function resize(self: ScreenSession, columns: number, rows: number): void {
    ///   self.terminal.resize(columns, rows); self.pty.resize(columns, rows);
    /// }
    /// ```
    pub fn resize(
        &mut self,
        columns: u16,
        rows: u16,
    ) {
        // Bytes drawn for the old size belong on the old screen.
        self.feed_pending();
        self.columns = usize::from(columns);
        self.screen_lines = usize::from(rows);
        self.terminal
            .resize(TermSize::new(self.columns, self.screen_lines));
        // `lock` takes the shared master, and `as_ref` lends the file while the session still holds it.
        let writer = self.writer.lock().expect("lock pty master");
        let master: &File = writer.as_ref().expect("the session still holds its master");
        // The pixel sizes stay zero, as at the start.
        rustix::termios::tcsetwinsize(
            master,
            rustix::termios::Winsize {
                ws_row: rows,
                ws_col: columns,
                ws_xpixel: 0,
                ws_ypixel: 0,
            },
        )
        .expect("set pseudo-terminal size");
    }
}
