#![allow(dead_code)]
//! What:
//! Tracks the terminal cursor and answers the position queries of a test's pseudo-terminal.
//! Why:
//! .NET's console sends a cursor-position query and waits for its reply before PSReadLine draws.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/terminal-cursor-responder.ts
//! export class TerminalResponder { feed(bytes: Uint8Array): Uint8Array }
//! ```

/// Import the terminal's row count.
/// What:
/// `ROWS` is the fixed height that the pseudo-terminal was given.
/// Why:
/// The responder clamps the cursor to that height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ROWS } from './a_pwsh_terminal_for_a_test.ts';
/// ```
use super::ROWS;
/// What:
/// Where the responder is in an escape sequence.
/// Why:
/// Escape sequences can cross chunk boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResponderState = 'text' | 'escape' | 'csi' | 'osc' | 'oscEscape';
/// ```
enum ResponderState {
    /// A printable byte or the start of an escape sequence.
    Text,
    /// The byte after an escape character.
    Escape,
    /// Inside a control sequence.
    Csi,
    /// Inside an operating system command.
    Osc,
    /// One byte after an escape inside an operating system command.
    OscEscape,
}

/// What:
/// Tracks the terminal cursor and answers cursor-position queries.
/// Why:
/// .NET's console sends `ESC[6n` and waits for the reply before PSReadLine draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TerminalResponder { feed(bytes: Uint8Array): Uint8Array }
/// ```
pub(super) struct TerminalResponder {
    /// The current cursor row.
    row: u32,
    /// The current cursor column.
    col: u32,
    /// The row saved by the save-cursor escape.
    saved_row: u32,
    /// The column saved by the save-cursor escape.
    saved_col: u32,
    /// How many columns the terminal has.
    columns: u32,
    /// Where the responder is in an escape sequence.
    state: ResponderState,
    /// The parameter bytes collected for the current control sequence.
    parameters: Vec<u8>,
}

/// What:
/// The methods that feed bytes and answer queries.
/// Why:
/// The reader thread calls them for every chunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TerminalResponder { /* ... */ }
/// ```
impl TerminalResponder {
    /// What:
    /// Makes a responder at the top left of a terminal of this width.
    /// Why:
    /// A fresh pseudo-terminal starts there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newResponder(columns: number): TerminalResponder { ...
    /// }
    /// ```
    pub(super) fn new(columns: u16) -> TerminalResponder {
        return TerminalResponder {
            row: 1,
            col: 1,
            saved_row: 1,
            saved_col: 1,
            columns: u32::from(columns),
            state: ResponderState::Text,
            parameters: Vec::new(),
        };
    }

    /// What:
    /// Feeds one read's bytes through the terminal state and returns cursor replies.
    /// Why:
    /// The reader thread answers every console query as a terminal would.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function feed(bytes: Uint8Array): Uint8Array
    /// ```
    pub(super) fn feed(
        &mut self,
        bytes: &[u8],
    ) -> Vec<u8> {
        let mut replies: Vec<u8> = Vec::new();
        for byte in bytes {
            self.step(*byte, &mut replies);
        }
        return replies;
    }

    /// What:
    /// Handles one byte according to the responder's state.
    /// Why:
    /// Printable bytes move the cursor and escape sequences ask for or set its position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function step(byte: number,
    /// replies: number[]): void
    /// ```
    fn step(
        &mut self,
        byte: u8,
        replies: &mut Vec<u8>,
    ) {
        match self.state {
            ResponderState::Escape => match byte {
                b'[' => {
                    self.parameters.clear();
                    self.state = ResponderState::Csi;
                }
                b']' => {
                    self.state = ResponderState::Osc;
                }
                b'7' => {
                    self.saved_row = self.row;
                    self.saved_col = self.col;
                    self.state = ResponderState::Text;
                }
                b'8' => {
                    self.row = self.saved_row;
                    self.col = self.saved_col;
                    self.state = ResponderState::Text;
                }
                _ => {
                    self.state = ResponderState::Text;
                }
            },
            ResponderState::Csi => {
                if (0x40..=0x7e).contains(&byte) {
                    self.finish_csi(byte, replies);
                    self.state = ResponderState::Text;
                } else {
                    self.parameters.push(byte);
                }
            }
            ResponderState::Osc => {
                if byte == 0x07 {
                    self.state = ResponderState::Text;
                } else if byte == 0x1b {
                    self.state = ResponderState::OscEscape;
                }
            }
            ResponderState::OscEscape => {
                if byte == b'\\' {
                    self.state = ResponderState::Text;
                } else {
                    self.state = ResponderState::Osc;
                }
            }
            ResponderState::Text => match byte {
                0x1b => {
                    self.state = ResponderState::Escape;
                }
                b'\r' => {
                    self.col = 1;
                }
                b'\n' => {
                    self.row = (self.row + 1).min(u32::from(ROWS));
                }
                0x08 => {
                    self.col = self.col.saturating_sub(1).max(1);
                }
                0x20..=0x7e => {
                    self.advance_cell();
                }
                0x80..=0xbf => {}
                _ => {
                    self.advance_cell();
                }
            },
        }
    }

    /// What:
    /// Moves the cursor one cell right and wraps at the right edge.
    /// Why:
    /// The reported cursor position has to match where text ended on the screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function advanceCell(): void { ...
    /// }
    /// ```
    fn advance_cell(&mut self) {
        if self.col >= self.columns.max(1) {
            self.col = 1;
            self.row = (self.row + 1).min(u32::from(ROWS));
        } else {
            self.col += 1;
        }
    }

    /// What:
    /// Applies one complete CSI escape sequence and answers a cursor-position query.
    /// Why:
    /// PSReadLine sets the cursor with `H` and reads it with `6n`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function finishCsi(finalByte: string,
    /// replies: number[]): void
    /// ```
    fn finish_csi(
        &mut self,
        final_byte: u8,
        replies: &mut Vec<u8>,
    ) {
        let parameters: String = String::from_utf8_lossy(&self.parameters).into_owned();
        let numbers: Vec<Option<u32>> = parameters
            .split(';')
            .map(|part| return part.parse::<u32>().ok())
            .collect();
        let first: u32 = numbers
            .first()
            .and_then(|value| return *value)
            .unwrap_or(1)
            .max(1);
        match final_byte {
            b'A' => {
                self.row = self.row.saturating_sub(first).max(1);
            }
            b'B' => {
                self.row = (self.row + first).min(u32::from(ROWS));
            }
            b'C' => {
                self.col = (self.col + first).min(self.columns.max(1));
            }
            b'D' => {
                self.col = self.col.saturating_sub(first).max(1);
            }
            b'H' | b'f' => {
                let row: u32 = numbers
                    .first()
                    .and_then(|value| return *value)
                    .unwrap_or(1)
                    .max(1)
                    .min(u32::from(ROWS));
                let column: u32 = numbers
                    .get(1)
                    .and_then(|value| return *value)
                    .unwrap_or(1)
                    .max(1)
                    .min(self.columns.max(1));
                self.row = row;
                self.col = column;
            }
            b'G' => {
                self.col = first.min(self.columns.max(1));
            }
            b'd' => {
                self.row = first.min(u32::from(ROWS));
            }
            b'J' => {
                if parameters.is_empty() || parameters == "2" || parameters == "3" {
                    self.row = 1;
                    self.col = 1;
                }
            }
            b'n' if parameters == "6" => {
                replies.extend_from_slice(format!("\x1b[{};{}R", self.row, self.col).as_bytes());
            }
            _ => {}
        }
    }
}
