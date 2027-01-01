//! What:
//! The terminal's event listener that writes answers back to the shell.
//! Why:
//! `alacritty_terminal` reports requests such as device attributes as `Event::PtyWrite`,
//! color queries as `Event::ColorRequest` and size queries as `Event::TextAreaSizeRequest`,
//! and a real terminal answers them so a shell waiting for an answer is not stuck.

/// Import the file type whose write end is the pseudo-terminal master.
/// What:
/// `File` owns an operating system file descriptor and buffers nothing,
/// which fits a terminal master whose bytes must arrive at once.
/// Why:
/// The listener writes each query answer as bytes to the same master the test types into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the method for writing bytes.
/// What:
/// `Write` is the trait that gives `write_all` and `flush`;
/// the reader trait `Read` is its sibling.
/// Why:
/// Each answer is written whole to the master and flushed before the shell waits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a stream has write() and flush().
/// ```
use std::io::Write;

/// Import the shared lock and reference counter.
/// What:
/// `Arc` counts references shared between threads and `Mutex` lets one thread hold the terminal writer at a time.
/// Why:
/// The test writes typed input and this listener writes query answers through the same pseudo-terminal master.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's event loop serializes writes on the same stream on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Import the terminal event type and its listener trait.
/// What:
/// `Event` is one message from the terminal emulator to its host,
/// and `EventListener` is the host callback that receives them.
/// Why:
/// The emulated terminal answers shell queries through the listener events,
/// which a real terminal writes back to the shell's input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No standard TS type; an event callback takes the emulator's event objects.
/// ```
use alacritty_terminal::event::{
    Event,
    EventListener,
    WindowSize,
};

/// Import the red,
/// green and blue color record.
/// What:
/// `Rgb` holds the three eight-bit channels of one terminal color.
/// Why:
/// A color query's formatter takes one `Rgb` and turns it into the escape sequence the shell reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Rgb = { r: number; g: number; b: number };
/// ```
use alacritty_terminal::vte::ansi::Rgb;

/// What:
/// The terminal's event listener that writes query answers back to the shell.
/// Why:
/// `alacritty_terminal` reports requests such as device attributes as events,
/// and a real terminal answers them so a shell waiting for an answer is not stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AnsweringShellQueries {
///   writer: File;
///   columns: number;
///   rows: number;
///   onEvent(event: Event) { write(this.answerTo(event)); }
/// }
/// ```
pub struct AnsweringShellQueries {
    /// The shared pseudo-terminal master writer.
    pub writer: Arc<Mutex<Option<File>>>,
    /// The terminal width in columns,
    /// which a size query reports.
    pub columns: u16,
    /// The terminal height in rows,
    /// which a size query reports.
    pub rows: u16,
}

/// What:
/// The `impl EventListener for AnsweringShellQueries` block teaches the terminal emulator to answer its questions.
/// Why:
/// The emulated terminal holds this listener and calls `send_event` for every request the shell makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// AnsweringShellQueries.prototype.onEvent = function (event: Event): void { /* ... */ };
/// ```
impl EventListener for AnsweringShellQueries {
    /// What:
    /// Handles one terminal event,
    /// writing query answers to the pseudo-terminal master.
    /// Why:
    /// Only a PtyWrite,
    /// ColorRequest or TextAreaSizeRequest asks the host to send bytes back to the shell;
    /// other events need no action in tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendEvent(event: Event): void {
    ///   const answer = this.answerTo(event);
    ///   if (answer !== undefined) this.writer.write(answer);
    /// }
    /// ```
    fn send_event(
        &self,
        event: Event,
    ) {
        // What:
        // `match event` picks the event kinds that need an answer and builds its text;
        // `Event::PtyWrite(text)` already holds the whole answer.
        // Why:
        // Device attributes,
        // cursor position and text-area size in characters arrive as PtyWrite,
        // while colors and size in pixels arrive as requests the host formats.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answer: string | undefined;
        // switch (event.kind) {
        //   case 'ptyWrite': answer = event.text; break;
        //   case 'colorRequest': answer = event.format(colorOf(event.index)); break;
        //   case 'textAreaSizeRequest': answer = event.format({ num_lines: this.rows, num_cols: this.columns, cell_width: 1, cell_height: 1 }); break;
        // }
        // ```
        let answer: Option<String> = match event {
            // `Event::PtyWrite(text)` is the answer text the terminal already formatted.
            Event::PtyWrite(text) => Some(text),
            // `Event::ColorRequest(index, format)` asks for one palette color formatted for the shell.
            Event::ColorRequest(index, format) => Some(format(color_of(index))),
            // `Event::TextAreaSizeRequest(format)` asks for the size in pixels;
            // one pixel per cell makes the answer name the row and column counts.
            Event::TextAreaSizeRequest(format) => Some(format(WindowSize {
                num_lines: self.rows,
                num_cols: self.columns,
                cell_width: 1,
                cell_height: 1,
            })),
            // Every other event is a bell,
            // a title or a wakeup that needs no answer.
            _ => None,
        };
        // `let Some(text) = answer` skips the write for an event with no answer.
        let Some(text) = answer else {
            return;
        };
        // `self.writer.lock()` borrows the shared writer for this one write.
        let Ok(mut guard) = self.writer.lock() else {
            return;
        };
        // `if let Some(file) = guard.as_mut()` borrows the open master file while the session is alive.
        if let Some(file) = guard.as_mut() {
            let _ = file.write_all(text.as_bytes());
            let _ = file.flush();
        }
    }
}

/// What:
/// Gives the default color a terminal reports for one palette index.
/// `usize` is the palette index the terminal sends (siblings:
/// `u8`,
/// which cannot hold the foreground and background indexes above 255).
/// Why:
/// The foreground and background are what shells ask for,
/// and empty table entries need some fixed color to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function colorOf(index: number): Rgb {
///   if (index === 256) return { r: 255, g: 255, b: 255 };
///   if (index === 257) return { r: 0, g: 0, b: 0 };
///   return ANSI[index] ?? { r: 0, g: 0, b: 0 };
/// }
/// ```
fn color_of(index: usize) -> Rgb {
    // What:
    // `match index` returns the standard color for an index the terminal knows;
    // the last arm catches the rest.
    // Why:
    // Index 256 is the foreground and 257 the background,
    // which fish and other shells ask about before they draw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (index) { case 256: return WHITE; case 257: return BLACK; ... }
    // ```
    return match index {
        // The foreground is light on the black background the fixtures give every shell.
        256 => Rgb {
            r: 255,
            g: 255,
            b: 255,
        },
        // The background is black.
        257 => Rgb {
            r: 0,
            g: 0,
            b: 0,
        },
        // The cursor takes the foreground color.
        258 => Rgb {
            r: 255,
            g: 255,
            b: 255,
        },
        // The sixteen named ANSI colors follow the xterm defaults a shell expects.
        0 => Rgb {
            r: 0,
            g: 0,
            b: 0,
        },
        1 => Rgb {
            r: 205,
            g: 0,
            b: 0,
        },
        2 => Rgb {
            r: 0,
            g: 205,
            b: 0,
        },
        3 => Rgb {
            r: 205,
            g: 205,
            b: 0,
        },
        4 => Rgb {
            r: 0,
            g: 0,
            b: 238,
        },
        5 => Rgb {
            r: 205,
            g: 0,
            b: 205,
        },
        6 => Rgb {
            r: 0,
            g: 205,
            b: 205,
        },
        7 => Rgb {
            r: 229,
            g: 229,
            b: 229,
        },
        8 => Rgb {
            r: 127,
            g: 127,
            b: 127,
        },
        9 => Rgb {
            r: 255,
            g: 0,
            b: 0,
        },
        10 => Rgb {
            r: 0,
            g: 255,
            b: 0,
        },
        11 => Rgb {
            r: 255,
            g: 255,
            b: 0,
        },
        12 => Rgb {
            r: 92,
            g: 92,
            b: 255,
        },
        13 => Rgb {
            r: 255,
            g: 0,
            b: 255,
        },
        14 => Rgb {
            r: 0,
            g: 255,
            b: 255,
        },
        15 => Rgb {
            r: 255,
            g: 255,
            b: 255,
        },
        // Any other index answers black,
        // which no shell in these tests asks for.
        _ => Rgb {
            r: 0,
            g: 0,
            b: 0,
        },
    };
}
