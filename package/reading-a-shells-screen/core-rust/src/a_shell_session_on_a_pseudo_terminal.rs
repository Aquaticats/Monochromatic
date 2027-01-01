//! What:
//! One running shell whose pseudo-terminal bytes feed an emulated terminal screen.
//! Why:
//! Tests type into the real shell,
//! read the screen a person would see,
//! wait for a result and end the shell cleanly.

/// Import the file type of the pseudo-terminal master.
/// What:
/// `File` owns the master's operating system descriptor.
/// Why:
/// The shared writer holds it until the session finishes and closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the borrowed path type.
/// What:
/// `Path` is a borrowed file path (sibling:
/// `PathBuf`,
/// owned).
/// Why:
/// A wait for a marker file takes the marker's path without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the child process handle.
/// What:
/// `Child` is a started program,
/// which can be asked whether it still runs and can be ended.
/// Why:
/// The shell process is ended and waited for when the session finishes or drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// Import the message channel and its timeout error.
/// What:
/// `Receiver` is the reading end of the channel the reader thread sends bytes to;
/// `RecvTimeoutError` says whether waiting for bytes timed out or ended.
/// Why:
/// A reader thread waits on the pseudo-terminal while the test waits with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel serves this role.
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
};

/// Import the shared lock and reference counter.
/// What:
/// `Arc` counts references shared between threads and `Mutex` lets one thread hold the terminal writer at a time.
/// Why:
/// The test writes typed input and the terminal's event listener writes query answers through the same master.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's event loop serializes writes on the same stream on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Import the clock and span types.
/// What:
/// `Duration` is a span of time and `Instant` a monotonic moment.
/// Why:
/// Every wait has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout use milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the write trait.
/// What:
/// `Write` gives `write_all` and `flush` on the pseudo-terminal master.
/// Why:
/// Tests send text and keys into the shell through the master.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a stream carries write().
/// ```
use std::io::Write;

/// Import the terminal grid index types.
/// What:
/// `Line` is a row index,
/// `Column` a column index and `Point` pairs them.
/// Why:
/// Reading a row's text,
/// its wrap mark and the cursor's position uses those typed grid coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Point = { line: number; column: number };
/// ```
use alacritty_terminal::index::{
    Column,
    Line,
    Point,
};

/// Import the terminal type.
/// What:
/// `Term` is the terminal grid that parses bytes into rows.
/// Why:
/// Every byte the shell prints is fed to one `Term` whose screen the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS terminal emulator; xterm.js has this role in browsers.
/// ```
use alacritty_terminal::term::Term;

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

/// Import the cell flag set.
/// What:
/// `Flags` is the bit set on each terminal cell for attributes such as bold,
/// dim and underline.
/// Why:
/// The screen snapshot marks rows whose text runs on in the next row,
/// and a test can ask whether a row is dimmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS terminal emulator; cell attributes live on xterm.js cells.
/// ```
use alacritty_terminal::term::cell::Flags;

/// Import the byte parser that drives the terminal.
/// What:
/// `Processor` is `vte`'s ANSI parser that calls `Term`'s handler methods as bytes arrive.
/// Why:
/// The harness feeds each output chunk to this one parser so escape sequences reach the grid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS parser; xterm.js bundles one.
/// ```
use alacritty_terminal::vte::ansi::Processor;

/// Import the listener that answers shell queries.
/// What:
/// `AnsweringShellQueries` writes the answers to cursor position,
/// color and size queries back to the shell.
/// Why:
/// The terminal type holds this listener so a shell waiting for an answer is not stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnsweringShellQueries } from './answers_to_what_a_shell_asks_its_terminal.ts';
/// ```
use crate::answers_to_what_a_shell_asks_its_terminal::AnsweringShellQueries;

/// Import the snapshot type.
/// What:
/// `ScreenSnapshot` owns one moment's rows,
/// wrap marks and cursor position.
/// Why:
/// Snapshot methods return it without borrowing the live terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenSnapshot } from './the_screen_of_a_shell_session.ts';
/// ```
use crate::the_screen_of_a_shell_session::ScreenSnapshot;

/// What:
/// The sleep between two looks in a bounded wait.
/// Why:
/// The pause avoids spinning while still noticing terminal output quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL = 20;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// What:
/// One running shell whose pseudo-terminal bytes feed an emulated terminal screen.
/// Why:
/// Tests type into the real shell,
/// read the screen a person would see,
/// and check rows and cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScreenSession {
///   send(text: string): void;
///   sendLine(line: string): void;
///   snapshot(): ScreenSnapshot;
///   waitForScreen(label: string, limitMs: number, ready: (screen: ScreenSnapshot) => boolean): ScreenSnapshot;
///   collectFor(durationMs: number): void;
///   finish(): Uint8Array;
/// }
/// ```
pub struct ScreenSession {
    /// The running shell process.
    child: Child,
    /// The shared pseudo-terminal master writer,
    /// or `None` after finishing.
    writer: Arc<Mutex<Option<File>>>,
    /// The receiving end of the reader thread's output chunks.
    receiver: Receiver<Vec<u8>>,
    /// The emulated terminal holding the screen grid.
    terminal: Term<AnsweringShellQueries>,
    /// The parser that feeds output bytes into `terminal`.
    parser: Processor,
    /// The terminal width in columns.
    columns: usize,
    /// The terminal height in screen rows.
    screen_lines: usize,
    /// Every byte collected from the pseudo-terminal,
    /// for failure messages.
    collected: Vec<u8>,
    /// Whether the shell was already waited for and cleaned up.
    waited: bool,
}

/// What:
/// The `impl ScreenSession` block holds every operation a test does on one shell session.
/// Why:
/// Tests send keys,
/// read the screen,
/// wait for a result and end the shell through these methods alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ScreenSession.prototype.snapshot = function (): ScreenSnapshot { /* ... */ };
/// ```
impl ScreenSession {
    /// What:
    /// Builds a session over already opened parts.
    /// `child` is the started shell,
    /// `writer` the shared master writer,
    /// `receiver` the byte channel,
    /// `terminal` and `parser` the emulated screen,
    /// `columns` and `screen_lines` its size.
    /// Why:
    /// Only the starting function knows how a shell is put on a pseudo-terminal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function makeScreenSession(parts: ScreenSessionParts): ScreenSession
    /// ```
    pub(crate) fn from_parts(
        child: Child,
        writer: Arc<Mutex<Option<File>>>,
        receiver: Receiver<Vec<u8>>,
        terminal: Term<AnsweringShellQueries>,
        parser: Processor,
        columns: usize,
        screen_lines: usize,
    ) -> ScreenSession {
        // The fields are copied from the parts the starting function built.
        return ScreenSession {
            child,
            writer,
            receiver,
            terminal,
            parser,
            columns,
            screen_lines,
            // `Vec::new()` starts an empty owned byte list.
            collected: Vec::new(),
            waited: false,
        };
    }

    /// What:
    /// Feeds one output chunk to the terminal parser and keeps its bytes for failure messages.
    /// `chunk` is owned;
    /// its bytes are parsed and then remembered.
    /// Why:
    /// Every byte the session prints must reach the terminal before its screen is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function feed(self: ScreenSession, chunk: Uint8Array): void {
    ///   this.parser.advance(this.terminal, chunk);
    ///   this.collected.push(...chunk);
    /// }
    /// ```
    fn feed(
        &mut self,
        chunk: Vec<u8>,
    ) {
        // `&chunk` lends the bytes to the parser while `&mut self.terminal` lends the terminal to fill.
        self.parser.advance(&mut self.terminal, &chunk);
        self.collected.extend_from_slice(&chunk);
    }

    /// What:
    /// Feeds every chunk already waiting on the channel to the terminal.
    /// Why:
    /// Before each screen check,
    /// bytes the reader thread already received must not wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function feedPending(self: ScreenSession): void {
    ///   while (true) { const chunk = self.receiver.tryRecv(); if (chunk === undefined) break; this.feed(chunk); }
    /// }
    /// ```
    fn feed_pending(&mut self) {
        // `loop { ... }` drains chunks until `try_recv` reports the queue empty.
        loop {
            match self.receiver.try_recv() {
                Ok(chunk) => self.feed(chunk),
                Err(_) => break,
            }
        }
    }

    /// What:
    /// Reads every screen row's text from the emulated terminal.
    /// `Vec<String>` is the owned list of row texts from top to bottom.
    /// Why:
    /// A screen test compares the rows a person sees before and after a result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rows(self: ScreenSession): string[] {
    ///   return Array.from({ length: self.screenLines }, (_, row) => this.rowText(row));
    /// }
    /// ```
    pub fn rows(&self) -> Vec<String> {
        // `Vec::new()` starts the owned list of row texts.
        let mut rows: Vec<String> = Vec::new();
        for row in 0..self.screen_lines {
            // `Line(row as i32)` and `Column(...)` name the row's first and last cells.
            let start: Point = Point::new(Line(row as i32), Column(0));
            let end: Point = Point::new(Line(row as i32), Column(self.columns - 1));
            // `bounds_to_string` returns the row text while skipping wide spacers and keeping combining marks.
            rows.push(self.terminal.bounds_to_string(start, end));
        }
        return rows;
    }

    /// What:
    /// Reads for every screen row whether its text goes on in the next row.
    /// The terminal marks the last cell of such a row with `Flags::WRAPLINE`
    /// when a character past the right edge moves to the next row.
    /// Why:
    /// The snapshot keeps the flags beside the row texts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rowsThatContinue(self: ScreenSession): boolean[] {
    ///   return Array.from({ length: self.screenLines }, (_, row) => self.terminal.grid()[row].at(-1).wraps);
    /// }
    /// ```
    fn rows_that_continue(&self) -> Vec<bool> {
        // `self.terminal.grid()` borrows the terminal's cell grid.
        let grid = self.terminal.grid();
        // `Vec::new()` starts the owned list of flags.
        let mut continues: Vec<bool> = Vec::new();
        for row in 0..self.screen_lines {
            // `Point::new` names the row's last cell.
            let last: Point = Point::new(Line(row as i32), Column(self.columns - 1));
            // `grid[last]` borrows that cell, and `contains` asks for the wrap mark.
            continues.push(grid[last].flags.contains(Flags::WRAPLINE));
        }
        return continues;
    }

    /// What:
    /// Reads the cursor's zero-based screen row and column.
    /// `(usize, usize)` is the pair (siblings:
    /// a `Point`,
    /// borrowed or owned).
    /// Why:
    /// Tests check that painting a result leaves the cursor where typing left it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function cursor(self: ScreenSession): [number, number] {
    ///   const point = self.terminal.renderableContent().cursor.point;
    ///   return [point.line, point.column];
    /// }
    /// ```
    pub fn cursor(&self) -> (usize, usize) {
        // `renderable_content().cursor` shifts a cursor on a wide spacer onto the wide character.
        let point: Point = self.terminal.renderable_content().cursor.point;
        // `usize::try_from` turns the signed row into a screen row; `expect` reports a negative row.
        let row: usize = usize::try_from(point.line.0).expect("cursor row is inside the screen");
        return (row, point.column.0);
    }

    /// What:
    /// Feeds every waiting output chunk,
    /// then takes one owned snapshot of every row and the cursor position.
    /// Why:
    /// Tests compare two moments of the screen without holding a borrow of the session,
    /// and no received byte may stay outside the terminal when the screen is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function snapshot(self: ScreenSession): ScreenSnapshot {
    ///   self.feedPending();
    ///   const [cursorRow, cursorColumn] = self.cursor();
    ///   return { rows: self.rows(), rowsThatContinue: self.rowsThatContinue(), cursorRow, cursorColumn };
    /// }
    /// ```
    pub fn snapshot(&mut self) -> ScreenSnapshot {
        self.feed_pending();
        // `self.cursor()` reads the cursor row and column before building the record.
        let (cursor_row, cursor_column): (usize, usize) = self.cursor();
        return ScreenSnapshot {
            rows: self.rows(),
            rows_that_continue: self.rows_that_continue(),
            cursor_row,
            cursor_column,
        };
    }

    /// What:
    /// Says whether any cell in one screen row carries the terminal's dim attribute.
    /// `row` is the zero-based screen row;
    /// `bool` is true when at least one cell is dim.
    /// Why:
    /// A slow segment's old value is drawn dimmed while a fresh result is not,
    /// so tests can tell a fresh result from a fallback to the state file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rowIsDimmed(self: ScreenSession, row: number): boolean {
    ///   const line = self.terminal.grid()[row];
    ///   return line.some((cell) => cell.dim);
    /// }
    /// ```
    pub fn row_is_dimmed(
        &self,
        row: usize,
    ) -> bool {
        // `self.terminal.grid()` borrows the terminal's cell grid.
        let grid = self.terminal.grid();
        for column in 0..self.columns {
            // `Point::new` names one cell on the given row and column.
            let point: Point = Point::new(Line(row as i32), Column(column));
            // `grid[point]` borrows that cell; `flags.contains(Flags::DIM)` asks for its dim attribute.
            if grid[point].flags.contains(Flags::DIM) {
                return true;
            }
        }
        return false;
    }

    /// What:
    /// Sends text exactly as given to the terminal input.
    /// `text` is borrowed;
    /// the bytes are written to the pseudo-terminal master.
    /// Why:
    /// Typed commands,
    /// empty Enters and control keys reach the shell as the test's bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function send(self: ScreenSession, text: string): void {
    ///   this.writer.write(Buffer.from(text));
    /// }
    /// ```
    pub fn send(
        &mut self,
        text: &str,
    ) {
        // `self.writer.lock()` borrows the shared writer for this one write.
        let mut guard = self.writer.lock().expect("lock pty writer");
        // `let Some(writer) = guard.as_mut()` borrows the open master file or panics after finish.
        let Some(writer) = guard.as_mut() else {
            panic!("write to a finished shell session");
        };
        writer
            .write_all(text.as_bytes())
            .expect("write to pseudo-terminal");
        writer.flush().expect("flush pseudo-terminal input");
    }

    /// What:
    /// Sends a signal to the shell process.
    /// `signal` is copied.
    /// Why:
    /// A signal makes a shell draw its prompt again at a moment the test chooses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendSignal(self: ScreenSession, signal: NodeJS.Signals): void { process.kill(this.child.pid, signal); }
    /// ```
    pub fn send_signal(
        &self,
        signal: rustix::process::Signal,
    ) {
        // `Pid::from_child(&self.child)` names the shell by its live child handle.
        rustix::process::kill_process(rustix::process::Pid::from_child(&self.child), signal)
            .expect("send a signal to the shell");
    }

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

    /// What:
    /// Sends one line followed by a carriage return,
    /// as Enter does.
    /// Why:
    /// The shell's line editor accepts a command or an empty line on carriage return.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendLine(self: ScreenSession, line: string): void { this.send(line + '\r'); }
    /// ```
    pub fn send_line(
        &mut self,
        line: &str,
    ) {
        // `format!("{line}\r")` builds the line text and the Enter key.
        let text: String = format!("{line}\r");
        self.send(&text);
    }

    /// What:
    /// Waits until the screen satisfies `ready`,
    /// feeding every arriving byte to the terminal.
    /// `label` and `ready` are borrowed;
    /// `limit` is copied;
    /// the returned snapshot is the matching screen.
    /// Why:
    /// Screen tests wait with a deadline for a prompt,
    /// a result or a command's output without guessing sleeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForScreen(self: ScreenSession, label: string, limitMs: number, ready: (s: ScreenSnapshot) => boolean): ScreenSnapshot
    /// ```
    pub fn wait_for_screen(
        &mut self,
        label: &str,
        limit: Duration,
        mut ready: impl FnMut(&ScreenSnapshot) -> bool,
    ) -> ScreenSnapshot {
        // `Instant::now() + limit` sets the deadline for this whole wait.
        let deadline: Instant = Instant::now() + limit;
        loop {
            self.feed_pending();
            // `self.snapshot()` builds the owned screen view the predicate reads.
            let snapshot: ScreenSnapshot = self.snapshot();
            if ready(&snapshot) {
                return snapshot;
            }
            let now: Instant = Instant::now();
            if now >= deadline {
                panic!(
                    "timed out waiting for {label}; screen:\n{}\ncollected: {}",
                    snapshot.text(),
                    String::from_utf8_lossy(&self.collected)
                );
            }
            let wait: Duration = std::cmp::min(deadline - now, POLL_INTERVAL);
            match self.receiver.recv_timeout(wait) {
                Ok(chunk) => self.feed(chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    self.feed_pending();
                    let last_snapshot: ScreenSnapshot = self.snapshot();
                    if ready(&last_snapshot) {
                        return last_snapshot;
                    }
                    panic!(
                        "terminal closed while waiting for {label}; screen:\n{}\ncollected: {}",
                        last_snapshot.text(),
                        String::from_utf8_lossy(&self.collected)
                    );
                }
            }
        }
    }

    /// What:
    /// Waits until a file exists while feeding terminal bytes to the emulated terminal,
    /// or fails with the waited-for label and path after `limit`.
    /// `label` and `path` are borrowed;
    /// `limit` is copied.
    /// Why:
    /// A real terminal answers shell queries such as cursor-position requests while a person waits,
    /// so waiting on a marker file must keep the emulated terminal fed and its replies sent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitForFile(self: ScreenSession, label: string, path: string, limitMs: number): void {
    ///   self.waitForScreen(`${label}: ${path}`, limitMs, () => existsSync(path));
    /// }
    /// ```
    pub fn wait_for_file(
        &mut self,
        label: &str,
        path: &Path,
        limit: Duration,
    ) {
        // `format!` builds the wait label with the marker path for a failure message that names it.
        let described_label: String = format!("{label}: {}", path.display());
        // `Instant::now() + limit` sets the deadline for this whole wait.
        let deadline: Instant = Instant::now() + limit;
        loop {
            self.feed_pending();
            if path.exists() {
                return;
            }
            let now: Instant = Instant::now();
            if now >= deadline {
                let snapshot: ScreenSnapshot = self.snapshot();
                panic!(
                    "timed out waiting for {described_label}; screen:\n{}\ncollected: {}",
                    snapshot.text(),
                    String::from_utf8_lossy(&self.collected)
                );
            }
            let wait: Duration = std::cmp::min(deadline - now, POLL_INTERVAL);
            match self.receiver.recv_timeout(wait) {
                Ok(chunk) => self.feed(chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    self.feed_pending();
                    if path.exists() {
                        return;
                    }
                    let snapshot: ScreenSnapshot = self.snapshot();
                    panic!(
                        "terminal closed while waiting for {described_label}; screen:\n{}\ncollected: {}",
                        snapshot.text(),
                        String::from_utf8_lossy(&self.collected)
                    );
                }
            }
        }
    }

    /// What:
    /// Collects terminal bytes for a fixed span and feeds them all to the terminal.
    /// Why:
    /// Tests check that nothing arrives in a quiet span or while a command runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collectFor(self: ScreenSession, durationMs: number): void
    /// ```
    pub fn collect_for(
        &mut self,
        duration: Duration,
    ) {
        // `Instant::now() + duration` sets the end of the collection span.
        let deadline: Instant = Instant::now() + duration;
        while Instant::now() < deadline {
            let wait: Duration = std::cmp::min(deadline - Instant::now(), POLL_INTERVAL);
            match self.receiver.recv_timeout(wait) {
                Ok(chunk) => self.feed(chunk),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        self.feed_pending();
    }

    /// What:
    /// Borrows every terminal byte collected so far.
    /// `&[u8]` is the borrowed byte slice (sibling:
    /// `Vec<u8>`,
    /// owned).
    /// Why:
    /// Failure messages and byte-level checks can show what the shell actually printed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function collected(self: ScreenSession): Uint8Array { return this.buffer; }
    /// ```
    pub fn collected(&self) -> &[u8] {
        return &self.collected;
    }

    /// What:
    /// Ends the shell session cleanly and returns every collected terminal byte.
    /// `Vec<u8>` is the owned byte list (sibling:
    /// `&[u8]`,
    /// borrowed).
    /// Why:
    /// Exiting closes the shell's liveness pipe and leaves no worker after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finish(self: ScreenSession): Uint8Array
    /// ```
    pub fn finish(mut self) -> Vec<u8> {
        // Asking the shell to exit closes it and its liveness pipes.
        self.send_line("exit");
        // `Instant::now() + 3s` bounds the wait for the shell's exit.
        let deadline: Instant = Instant::now() + Duration::from_secs(3);
        let mut exited: bool = false;
        while Instant::now() < deadline {
            self.feed_pending();
            match self.child.try_wait() {
                Ok(Some(_status)) => {
                    exited = true;
                    break;
                }
                Ok(None) => match self.receiver.recv_timeout(POLL_INTERVAL) {
                    Ok(chunk) => self.feed(chunk),
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                Err(_) => break,
            }
        }
        if !exited {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        // Closing the shared writer ends the terminal pair when no listener holds another copy.
        {
            let mut guard = self.writer.lock().expect("lock pty writer");
            let _closed: Option<File> = guard.take();
        }
        self.collect_for(Duration::from_millis(50));
        self.waited = true;
        return self.collected.clone();
    }
}

/// What:
/// The `impl Drop for ScreenSession` block ends a shell a test left running.
/// Why:
/// A failed assertion still drops the session,
/// and no shell process may outlive its test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // finalizer: close writer, kill child, wait
/// ```
impl Drop for ScreenSession {
    /// What:
    /// Ends and reaps the shell session if a test failed before it finished.
    /// Why:
    /// A failed assertion must not leave a shell and worker process running after the test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // finalizer: close writer, kill child, wait
    /// ```
    fn drop(&mut self) {
        if self.waited {
            return;
        }
        {
            let mut guard = self.writer.lock().expect("lock pty writer during drop");
            let _closed: Option<File> = guard.take();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
