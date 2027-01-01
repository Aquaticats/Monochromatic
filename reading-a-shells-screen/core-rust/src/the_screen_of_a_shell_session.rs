//! What:
//! One snapshot of the emulated screen:
//! every row's text,
//! the wrap marks and the cursor's row and column.
//! Why:
//! Tests assert what a person sees at one moment without keeping the live terminal borrowed.

/// What:
/// One snapshot of the emulated screen:
/// every row's text and the cursor's row and column.
/// Why:
/// Tests assert what a person sees at one moment without keeping the live terminal borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScreenSnapshot = { rows: string[]; rowsThatContinue: boolean[]; cursorRow: number; cursorColumn: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenSnapshot {
    /// The text of every screen row from top to bottom.
    pub rows: Vec<String>,
    /// What:
    /// One flag for each row of `rows`:
    /// `true` when the text of that row ran past the right edge and goes on in the next row.
    /// `Vec<bool>` is an owned growable list
    /// (sibling:
    /// `[bool; N]`,
    /// a fixed length known while compiling,
    /// which a screen size chosen by each test is not).
    /// Why:
    /// A line wider than the window stands on two rows,
    /// and a check for a text has to see it whole wherever the window happened to cut it.
    pub rows_that_continue: Vec<bool>,
    /// The cursor's zero-based screen row.
    pub cursor_row: usize,
    /// The cursor's zero-based column.
    pub cursor_column: usize,
}

/// What:
/// The `impl ScreenSnapshot` block holds the snapshot's text helpers.
/// Why:
/// Tests join the snapshot's rows into one text or into the rows a program wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ScreenSnapshot.prototype.text = function (): string { return this.rows.join('\n'); };
/// ```
impl ScreenSnapshot {
    /// What:
    /// Joins every row's text with line feeds for whole-screen checks.
    /// Why:
    /// Tests check whether a text or a notice appears anywhere on the screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function text(self: ScreenSnapshot): string { return self.rows.join('\n'); }
    /// ```
    pub fn text(&self) -> String {
        // `.join("\n")` makes one owned text with a line feed between rows.
        return self.rows.join("\n");
    }

    /// What:
    /// Joins the rows the way the program wrote them:
    /// a row that continues in the next one is joined to it with nothing between,
    /// and every other row ends with a line feed.
    /// `String` is owned text
    /// (sibling:
    /// `&str`,
    /// borrowed).
    /// Why:
    /// A notice or a prompt names a long text by its full path,
    /// and where the window cuts it depends on where the checkout is,
    /// so `text()` would find a name in it on one computer and not on another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function textWithWrappedRowsJoined(self: ScreenSnapshot): string {
    ///   return self.rows.map((row, index) => self.rowsThatContinue[index] ? row : row + '\n').join('');
    /// }
    /// ```
    pub fn text_with_wrapped_rows_joined(&self) -> String {
        // `String::new()` starts the owned text the rows are added to.
        let mut text: String = String::new();
        // `.iter().zip(...)` walks each row together with its flag, both lent.
        for (row, continues) in self.rows.iter().zip(&self.rows_that_continue) {
            // `push_str` adds the row's text to the end.
            text.push_str(row);
            // `!*continues` reads the lent flag; a row that ends here gets its line feed.
            if !*continues {
                text.push('\n');
            }
        }
        return text;
    }
}
