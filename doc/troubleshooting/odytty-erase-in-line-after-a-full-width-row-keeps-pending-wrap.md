# OdyTTY 0.17.5: erase-in-line after a full-width row keeps the wrap pending and wraps the next character

Diagnosed 2026-12-21T15:50:00-05:00 by a Pi session working for the owner.
No second reviewer checked this record.
Unapproved and non-final.
The record cites no owner acceptance,
rejection,
or requested edits.
What is open:
the readiness check in section `Readiness check before anyone files` ended ready to file on 2026-12-21;
whether to file is the poster's decision.

## Symptom

With DECAWM set,
printing a glyph into the last column leaves the cursor on that column and sets a pending wrap.
A following `CSI K` (erase in line,
default parameter zero) then blanks from the cursor column through the right edge,
which includes that last cell,
and OdyTTY 0.17.5 leaves the pending wrap set.

When async-prompt 0.1.0-alpha.7 repainted a clock row as wide as the pane in OdyTTY 0.17.5,
the clock's last digit disappeared and the row ended one column short.
If a printable character follows the erase with no cursor movement between them,
OdyTTY 0.17.5 moves that character to the first column of the next row.

The blank cell is what DEC STD 070 and xterm specify for `CSI K` after a full-width row,
so that loss is async-prompt 0.1.0-alpha.7's defect.
The pending wrap that survives `CSI K` is OdyTTY 0.17.5's separate defect against those references.
`alacritty_terminal` 0.26.0 departs from them on both points:
its `CSI K` at a pending wrap does nothing,
so the cell stays and the wrap stays pending.

## Root cause

### The async-prompt worker at 0.1.0-alpha.7

At commit `304e92a54bb`,
the worker that repaints the rows reserved above the prompt wrote a carriage return,
the row's text,
then erase to end of row:

```rust
// package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:349-383 at commit 304e92a54bb, comments elided
for index in 0..reserved_rows {
    bytes.push(b'\r');
    if let Some(row) = rows.get(index) {
        append_terminal_row(row, &mut bytes);
    }
    bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes());
    if index + 1 < reserved_rows {
        bytes.extend_from_slice(MOVE_DOWN_ONE_ROW.as_bytes());
    }
}
```

`ERASE_TO_END_OF_ROW` is `\x1b[K` at
`package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:195-197`:

```rust
// package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:197 at commit 304e92a54bb
const ERASE_TO_END_OF_ROW: &str = "\x1b[K";
```

On a full-width row,
the last glyph leaves the cursor on the right edge with the pending wrap set,
and the trailing `\x1b[K` runs at that column.

Current `main` has moved past the reported state.
Commit `295c9bffe52` (2026-12-21T15:40:15-05:00),
released in `0.1.0-alpha.8`,
writes carriage return,
`\x1b[K`,
then the row's text at `package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:401-438`:

```rust
// package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:401-438, comments elided
for index in 0..rows_to_paint {
    bytes.push(b'\r');
    bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes());
    if let Some(row) = rows_above_prompt.get(index) {
        append_terminal_row(row, &mut bytes);
    }
    if index + 1 < rows_to_paint {
        bytes.extend_from_slice(MOVE_DOWN_ONE_ROW.as_bytes());
    }
}
```

The session brief described that fix as still being built on branch `fix/async-prompt-cli-alpha-7-regressions`.
At this record,
that branch and `main` both contain commit `295c9bffe52`,
and `package/async-prompt/cli/Cargo.toml:3` is version `0.1.0-alpha.8`.
The measurement in section `Verification` uses the alpha.7 order at tag `v0.17.5`.

### OdyTTY's screen path

1.  When a printable glyph reaches the last column with auto-wrap enabled,
    OdyTTY keeps the cursor on that column and records the pending wrap,
    at [`src/core/screen/cluster.rs:186-188`][odytty-cluster-pending]:

    ```rust
    // OdyTTY src/core/screen/cluster.rs:186-188 at commit b637d26
    if self.auto_wrap && self.cursor.column + width >= self.dimensions.columns {
        self.cursor.column = self.dimensions.columns - 1;
        self.pending_wrap = true;
    }
    ```

2.  The parser sends plain `CSI K` to `erase_line` at [`src/core/screen/mod.rs:1409-1410`][odytty-mod-dispatch].
    Tag `v0.17.5` has the same branch at `src/core/screen/mod.rs:1408-1409`.

    ```rust
    // OdyTTY src/core/screen/mod.rs:1409-1410 at commit b637d26
    'K' if intermediates == b"?" => self.selective_erase_line(param_or(params, 0, 0)),
    'K' if plain => self.erase_line(param_or(params, 0, 0)),
    ```

3.  `erase_line` mode 0 calls `erase_line_from_cursor` and finishes without clearing `pending_wrap`,
    at [`src/core/screen/ops.rs:654-706`][odytty-ops-erase]:

    ```rust
    // OdyTTY src/core/screen/ops.rs:654-682 at commit b637d26
    pub(super) fn erase_line(&mut self, mode: usize) {
        match mode {
            // Modes 0/1 blank cells in place: the row (and its mark) survives.
            0 => self.erase_line_from_cursor(),
            1 => self.erase_line_to_cursor(),
            2 => {
                // Full-line erase replaces the row with a fresh blank one,
                // dropping its mark; flag the change if it held one.
                self.prompt_marks_changed |= self.rows[self.cursor.row].prompt_mark.is_some();
                // The replaced row's button spans surrender their table
                // references, matching every sibling erase path that replaces
                // rows wholesale - without the release, an EL2 over a button
                // row leaks its refcount and the id never frees.
                // The row stays in its paragraph's properties: a paragraph
                // an erase splits leaves both halves with the old value.
                let mut blank_row = self.current_blank_row();
                blank_row.paragraph_bidi = self.rows[self.cursor.row].paragraph_bidi;
                let removed = std::mem::replace(&mut self.rows[self.cursor.row], blank_row);
                self.release_line_buttons(&removed);
                // C16 seam: the row above must not claim the fresh blank as
                // its wrap continuation (the erased content it wrapped into is
                // gone). At row 0 the predecessor is the scrollback
                // tail.
                self.sever_above(self.cursor.row);
            }
            _ => {}
        }
        self.mark_dirty();
    }
    ```

    `erase_line_from_cursor` blanks `self.cursor.column..self.dimensions.columns` with the current blank cell,
    which at the last column is that one cell,
    and it never assigns `pending_wrap`:
    [`src/core/screen/ops.rs:684-706`][odytty-ops-erase].

    ```rust
    // OdyTTY src/core/screen/ops.rs:684-706 at commit b637d26, comments elided
    pub(super) fn erase_line_from_cursor(&mut self) {
        let blank = self.current_blank();
        let row = self.cursor.row;
        self.transform_row_button_spans(
            row,
            RowButtonMutation::Overwrite {
                start: self.cursor.column,
                end: self.dimensions.columns,
            },
        );
        for column in self.cursor.column..self.dimensions.columns {
            self.rows[row][column] = blank;
        }
        sanitize_wide_row(&mut self.rows[row], blank, self.ambiguous_wide);
        self.sever_soft_wrap(row);
        self.mark_dirty();
    }
    ```

4.  The next printable consumes `pending_wrap` at [`src/core/screen/cluster.rs:124-131`][odytty-cluster-next],
    marking the full row as wrapped,
    performing carriage return and line feed,
    and clearing the flag:

    ```rust
    // OdyTTY src/core/screen/cluster.rs:124-131 at commit b637d26
    if self.pending_wrap {
        // The row we are leaving filled to the right edge and the logical
        // line continues here: mark it as a soft wrap so resize can rejoin.
        self.rows[self.cursor.row].wrapped = true;
        self.carriage_return();
        self.line_feed();
        self.pending_wrap = false;
    }
    ```

In the worker's paint sequence,
the byte after `CSI K` is `CSI 1 B` or `ESC 8`,
so the retained flag is cleared before another printable arrives.
The harness in section `Verification` shows the full paint sequence ending with the cursor back at row 0,
column 0,
with the last cell of row 0 still blank.

### The reference behaviour

DEC STD 070 section D.6.1,
page D-14,
defines the Last Column Flag after printing in the last column
and lists the controls that reset it,
including ERASE IN LINE ([djvu text][dec-auto-wrap]):

```text
# DEC STD 070, D.6.1 Auto Wrap Mode, page D-14
When Auto Wrap Mode is set, however, writing a character into the last position in a line causes a special flag (referred to as the Last Column Flag) to be set. This flag is checked each time a character is entered into the display, and if Auto Wrap Mode is set, will cause the Active Position to advance to the first column of the next line PRIOR to entering that character. The flag is then reset.

The Last Column Flag should also be reset by executing any control which potentially changes the Active Position from the end-of-line position. These controls include the following:
...
ERASE, IN, LINE
...
```

DEC STD 070 ERASE IN LINE EL,
page 5-155,
says parameter zero erases from the Active Column through the end of the line,
inclusive ([djvu text][dec-el]):

```text
# DEC STD 070, ERASE IN LINE EL, page 5-155
An omitted parameter or a value of zero (0) cause the control to affect character positions from the Active Column to the end of the Active Line (inclusive).
```

The VT510 manual gives EL parameter zero as "From the cursor through the end of the line" ([EL][vt510-el]),
and DECAWM as characters reaching the right border appearing at the beginning of the next line
([DECAWM][vt510-decawm]):

```text
# VT510 EL, Parameters table
0 (default) From the cursor through the end of the line
```

```text
# VT510 DECAWM
If the DECAWM function is set, then graphic characters received when the cursor is at the right border of the page appear at the beginning of the next line.
```

xterm's `do_erase_line` calls `ClearRight(xw, -1)` for parameter zero
([`util.c:2411-2434`][xterm-do-erase-line]):

```c
// xterm util.c:2421-2425
switch (param) {
case -1:			/* DEFAULT */
case 0:
    ClearRight(xw, -1);
    break;
```

`ClearRight` clears from `screen->cur_col` through the end of the line
and resets the wrap flag
([`util.c:2276-2320`][xterm-clear-right]),
with `MaxCols` defined as `max_col + 1` at [`ptyx.h:301`][xterm-maxcols]:

```c
// xterm util.c:2280-2286, 2311-2319
unsigned len = (unsigned) (MaxCols(screen) - screen->cur_col);
...
if (n < 0)			/* the remainder of the line */
n = MaxCols(screen);
...
(void) ClearInLine(xw, screen->cur_row, screen->cur_col, len);
...
/* with the right part cleared, we can't be wrapping */
LineClrWrapped(ld);
ShowWrapMarks(xw, screen->cur_row, ld);
ResetWrap(screen);
```

`ResetWrap` sets `do_wrap` to false
([`ptyx.h:3277-3283`][xterm-reset-wrap]):

```c
// xterm ptyx.h:3277-3283
#define ResetWrap(screen) \
    (screen)->do_wrap = \
    (screen)->char_was_written = False
```

A print at the right margin sets `do_wrap` when `cur_col < next_col` after `WriteText`
([`charproc.c:7291-7310`][xterm-write-wrap]),
and a later print sees `do_wrap` and calls `WrapLine`:

```c
// xterm charproc.c:7291-7297, 7303-7310
if (screen->do_wrap) {
    screen->do_wrap = False;
    if ((xw->flags & WRAPAROUND)) {
        WrapLine(xw);
    }
    this_col = 1;
}
...
WriteText(xw, offset, (unsigned) this_col);

/*
 * The call to WriteText updates screen->cur_col.
 * If screen->cur_col is less than next_col, we must have
 * hit the right margin - so set the do_wrap flag.
 */
screen->do_wrap = (Boolean) (screen->cur_col < next_col);
```

At the last column,
`len` in `ClearRight` is one cell,
so xterm blanks that cell and clears `do_wrap`.
The next printable then goes to the last column instead of wrapping.

### `alacritty_terminal` 0.26.0

`alacritty_terminal` sets `input_needs_wrap` when input reaches the right column
([`src/term/mod.rs:1133-1136`][alacritty-needs-wrap])
and returns from `clear_line` with no change for a right-mode erase while that flag is set
([`src/term/mod.rs:1635-1646`][alacritty-clear-line]):

```rust
// alacritty_terminal src/term/mod.rs:1642-1646 at commit 94e7c887
let (left, right) = match mode {
    ansi::LineClearMode::Right if cursor.input_needs_wrap => return,
    ansi::LineClearMode::Right => (point.column, Column(self.columns())),
    ansi::LineClearMode::Left => (Column(0), point.column + 1),
    ansi::LineClearMode::All => (Column(0), Column(self.columns())),
};
```

At a pending wrap,
`CSI K` therefore leaves the last cell and keeps the flag.
The probe output in section `Verification` shows row 0 intact and `X` on row 1.

### Whose behaviour departs, and whose defect the symptom is

- The blank last digit is async-prompt 0.1.0-alpha.7's defect.
  OdyTTY 0.17.5's erase matches DEC STD 070 and xterm for the cell.
  An OdyTTY fix that clears `pending_wrap` alone does not stop `CSI K` from blanking the cell.
- OdyTTY 0.17.5 departs from DEC STD 070 and xterm on the pending-wrap flag:
  it keeps `pending_wrap` set across `CSI K`,
  so a printable directly after the erase wraps to the next row.
  `erase_line` has no assignment to `pending_wrap`.
- `alacritty_terminal` 0.26.0 departs on both points:
  its `CSI K` at a pending wrap leaves the cell and leaves the flag set,
  and its next printable wraps like OdyTTY's.

## Verification

Versions under test:

- OdyTTY 0.17.5,
  installed as Arch package `0.17.5-1` at `/usr/bin/odytty`
  and reporting `odytty 0.17.5` on `--version`.
  Source was read and run at tag `v0.17.5`,
  commit `a12b66dfdc97e2789677c973ce19e1289af6c696`,
  published 2026-10-30,
  and at `master`,
  commit `b637d26a511fe038ff21722d55f691b39113b488`,
  dated 2026-12-05.
  The `erase_line` and `erase_line_from_cursor` code is identical at both;
  the `mod.rs` dispatch is at lines 1408-1409 at the tag.
- `alacritty_terminal` 0.26.0,
  recorded at `package/async-prompt/cli/Cargo.lock:15-18` with
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`,
  VCS commit `94e7c8874e526b1e67b349d9ba30ddf81669119e` from its `.cargo_vcs_info.json`.

Both harnesses drive screen state directly and open no window.

### OdyTTY core harness

On a disposable clone of `ghreprimand/odytty` checked out at tag `v0.17.5`,
add this file as `src/core/tests/odytty_el_probe.rs`
and add `mod odytty_el_probe;` to `src/core/tests/mod.rs`:

```rust
// src/core/tests/odytty_el_probe.rs
// SPDX-License-Identifier: GPL-3.0-only
//! Probe: erase-in-line after a row exactly as wide as the window.

use super::*;

fn row_cells(terminal: &Terminal, row: usize, columns: usize) -> String {
    (0..columns)
        .map(|column| terminal.screen().cell(row, column).unwrap().ch)
        .collect()
}

#[test]
fn async_prompt_sequence_blanks_last_cell() {
    // Save cursor, move up one row, carriage return, a 24-column row, erase
    // to end of row, restore cursor.
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"\x1b7\x1b[1A\r123456789012345678901234\x1b[K\x1b8");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123 ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 0 });
}

#[test]
fn erase_line_clears_pending_wrap() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"123456789012345678901234\x1b[KX");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123X");
    assert_eq!(row_cells(&terminal, 1, 24), "                        ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 23 });
}

#[test]
fn erase_line_before_write_keeps_full_row() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"\x1b7\x1b[1A\r\x1b[K123456789012345678901234\x1b8");
    assert_eq!(row_cells(&terminal, 0, 24), "123456789012345678901234");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 0 });
}

#[test]
fn short_row_then_erase_line_then_print_stays_on_row() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"12345678901234567890123\x1b[KX");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123X");
    assert_eq!(row_cells(&terminal, 1, 24), "                        ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 23 });
}
```

Run in the clone root:

```sh
# src/core/tests/odytty_el_probe.rs, clone root
cargo test --locked --no-default-features --features bundled-symbols-font --lib odytty_el_probe -- --nocapture
```

Recorded output at tag `v0.17.5` on 2026-12-21:

```text
running 4 tests
test core::tests::odytty_el_probe::async_prompt_sequence_blanks_last_cell ... ok
test core::tests::odytty_el_probe::erase_line_before_write_keeps_full_row ... ok
test core::tests::odytty_el_probe::erase_line_clears_pending_wrap ... 
thread 'core::tests::odytty_el_probe::erase_line_clears_pending_wrap' (3574438) panicked at src/core/tests/odytty_el_probe.rs:26:5:
assertion `left == right` failed
  left: "12345678901234567890123 "
 right: "12345678901234567890123X"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAILED
test core::tests::odytty_el_probe::short_row_then_erase_line_then_print_stays_on_row ... ok

failures:

failures:
    core::tests::odytty_el_probe::erase_line_clears_pending_wrap

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 7679 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

At `master` commit `b637d26`,
the same test file produced the same failing assertion,
with `3 passed; 1 failed; 7916 filtered out`.

#### Clean catalog

- `short_row_then_erase_line_then_print_stays_on_row`:
  a row one column short,
  then `CSI K`,
  then `X`,
  leaves `"12345678901234567890123X"` on row 0,
  row 1 blank,
  and the cursor at row 0,
  column 23.
  The erase starts at column 23 and does not include `X`,
  which is written into the same column after the erase.
- `erase_line_before_write_keeps_full_row`:
  `\x1b[K` before the 24-column row leaves the full row `"123456789012345678901234"`
  and the cursor restored to row 0,
  column 0.
- `async_prompt_sequence_blanks_last_cell`:
  the alpha.7 paint sequence leaves row 0 `"12345678901234567890123 "`
  and the cursor at row 0,
  column 0.
  This is the measured clock symptom,
  and it matches the reference rule for `CSI K`.

#### Failing catalog

- `erase_line_clears_pending_wrap`:
  a 24-column row followed by `CSI K` and `X` leaves row 0 as `"12345678901234567890123 "`
  instead of `"12345678901234567890123X"`.
  Under DEC STD 070 and xterm,
  `CSI K` clears the pending wrap,
  so `X` replaces the erased last cell at row 0,
  column 23.

### `alacritty_terminal` 0.26.0 probe

```toml
# Cargo.toml
[package]
name = "alacritty-probe"
version = "0.0.0"
edition = "2024"

[dependencies]
alacritty_terminal = { version = "=0.26.0", default-features = false }
```

```rust
// src/main.rs
use alacritty_terminal::event::Event;
use alacritty_terminal::event::EventListener;
use alacritty_terminal::index::Column;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::Config;
use alacritty_terminal::term::Term;
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::vte::ansi::Processor;

struct Listener;

impl EventListener for Listener {
    fn send_event(&self, _event: Event) {}
}

fn row_text(term: &Term<Listener>, line: usize, columns: usize) -> String {
    let grid = term.grid();
    (0..columns)
        .map(|column| grid[Line(line as i32)][Column(column)].c)
        .collect()
}

fn main() {
    let size = TermSize::new(24, 3);

    // The async-prompt sequence: save cursor, move up one row, carriage
    // return, a 24-column row, erase to end of row, restore cursor.
    let mut term: Term<Listener> = Term::new(Config::default(), &size, Listener);
    let mut processor: Processor = Processor::new();
    processor.advance(
        &mut term,
        b"\x1b7\x1b[1A\r123456789012345678901234\x1b[K\x1b8",
    );
    println!("async-prompt sequence row0={:?}", row_text(&term, 0, 24));

    // Where does a character printed after EL land?
    let mut term: Term<Listener> = Term::new(Config::default(), &size, Listener);
    let mut processor: Processor = Processor::new();
    processor.advance(&mut term, b"123456789012345678901234\x1b[KX");
    println!(
        "after EL then X: row0={:?} row1={:?} cursor={:?}",
        row_text(&term, 0, 24),
        row_text(&term, 1, 24),
        term.grid().cursor.point
    );
}
```

Run in the probe project:

```sh
# src/main.rs, probe project root
cargo run --offline
```

Recorded output on 2026-12-21:

```text
async-prompt sequence row0="123456789012345678901234"
after EL then X: row0="123456789012345678901234" row1="X                       " cursor=Point { line: Line(1), column: Column(1) }
```

The clean case for alacritty is the alpha.7 sequence:
the row keeps its last cell because its `CSI K` is a no-op at a pending wrap.
The failing case against the reference is the second line:
`X` moves to row 1 instead of replacing the last cell on row 0,
and the cell stays.

### Minimal fix prototype for OdyTTY

A fresh disposable clone was made from `https://github.com/ghreprimand/odytty.git`
at commit `b637d26a511fe038ff21722d55f691b39113b488`,
with the test file in section `OdyTTY core harness`.
The minimal change in `src/core/screen/ops.rs` resets `pending_wrap` at the end of `erase_line`:

```diff
diff --git a/src/core/screen/ops.rs b/src/core/screen/ops.rs
index 57594a2..6f1ebf6 100644
--- a/src/core/screen/ops.rs
+++ b/src/core/screen/ops.rs
@@ -678,6 +678,8 @@ impl Screen {
             }
             _ => {}
         }
+        // EL resets the Last Column Flag: the next printable starts at this column.
+        self.pending_wrap = false;
         self.mark_dirty();
     }
```

Pre-patch output on 2026-12-21:

```text
running 4 tests
test core::tests::odytty_el_probe::async_prompt_sequence_blanks_last_cell ... ok
test core::tests::odytty_el_probe::erase_line_before_write_keeps_full_row ... ok
test core::tests::odytty_el_probe::erase_line_clears_pending_wrap ... 
thread 'core::tests::odytty_el_probe::erase_line_clears_pending_wrap' (3444090) panicked at src/core/tests/odytty_el_probe.rs:26:5:
assertion `left == right` failed
  left: "12345678901234567890123 "
 right: "12345678901234567890123X"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAILED
test core::tests::odytty_el_probe::short_row_then_erase_line_then_print_stays_on_row ... ok

failures:

failures:
    core::tests::odytty_el_probe::erase_line_clears_pending_wrap

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 7916 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

Post-patch output on 2026-12-21:

```text
running 4 tests
test core::tests::odytty_el_probe::async_prompt_sequence_blanks_last_cell ... ok
test core::tests::odytty_el_probe::erase_line_before_write_keeps_full_row ... ok
test core::tests::odytty_el_probe::erase_line_clears_pending_wrap ... ok
test core::tests::odytty_el_probe::short_row_then_erase_line_then_print_stays_on_row ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 7916 filtered out; finished in 0.00s
```

The targeted existing tests whose names match `erase_line` also passed after the patch:

```sh
# clone root after the patch
cargo test --locked --offline --no-default-features --features bundled-symbols-font --lib erase_line -- --nocapture
```

```text
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 7911 filtered out; finished in 0.01s
```

The full OdyTTY test suite was not run.

## Verified workarounds

### Erase the row before writing its text

The worker now writes carriage return,
erase to end of row,
then the row's text.
That is the order on current `main` at
`package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:401-438`,
from commit `295c9bffe52`,
released in `0.1.0-alpha.8`.
The harness test `erase_line_before_write_keeps_full_row` runs on tag `v0.17.5` and passes:
row 0 holds `"123456789012345678901234"` and the cursor is restored to row 0,
column 0.

Tradeoffs:

- `CSI K` uses the pen active when it runs.
  OdyTTY's blank cell is `Cell::blank_with_bg(self.current_attrs.background)`
  at [`ops.rs:728-730`][odytty-current-blank],
  so the leading erase paints a short row's tail with the background active before the row.
  The old trailing erase ran after the row's text,
  whose styled spans call `painted.push_str("\x1b[0m");`
  at `package/async-prompt/cli/src/rendering_the_prompt/styles_of_text_and_colours.rs:607-612`,
  so a tail after styled text took the reset background instead.
  A non-default background active before the row now fills that tail.
- The change avoids erasing after a full-width row in this worker,
  but it does not change OdyTTY.
  A different program that sends `CSI K` after a full-width row still blanks the last cell,
  as DEC STD 070 and xterm do,
  and a printable directly after that erase still wraps under OdyTTY's pending-wrap defect.
  In this worker the next byte is `CSI 1 B` or `ESC 8`,
  so that second effect does not appear in this sequence.
- The change relies on each painted row fitting one physical row.
  The layout tests assert `row.width() <= window_width` at
  `package/async-prompt/cli/tests/laying_out_the_lines.rs:412-422`,
  and a row wider than the window would wrap before the next iteration's leading erase.

## What does not work

- **Waiting for OdyTTY to clear `pending_wrap` alone to keep the clock digit.**
  The prototype in section `Minimal fix prototype for OdyTTY` passes `erase_line_clears_pending_wrap`,
  and `async_prompt_sequence_blanks_last_cell` still sees row 0 end `"12345678901234567890123 "`.
  The erase still blanks the last cell because DEC STD 070 and xterm erase it.
- **Changing OdyTTY's `CSI K` at a pending wrap into a no-op like `alacritty_terminal`.**
  That would keep the cell,
  but it departs from DEC STD 070 and xterm on both the cell and the flag,
  and the next printable would still wrap.
- **Using `ESC 8` to bring the erased cell back.**
  The harness runs the full `ESC 7`,
  `CSI K`,
  `ESC 8` sequence and row 0 still ends in a space.
  Restoring the cursor restores position and state,
  not erased cells.
- **Treating the blank cell as an OdyTTY bug alone.**
  DEC STD 070,
  the VT510 manual,
  and xterm's source all erase from the cursor column through the end of the line,
  and `alacritty_terminal` differs from them by refusing the erase instead.
  The reportable OdyTTY defect is the pending-wrap flag,
  not the erased cell.

## Upstream filing decision

`.out-of-scope/` has no entry for OdyTTY or erase and wrap behavior:
`rg --ignore-case 'odytty|alacritty|erase|wrap' .out-of-scope/` on 2026-12-21 exited 1 with no output.
The search and the 6-constraint check therefore apply.

### Duplicate and work-in-progress search

Run on 2026-12-21 against `ghreprimand/odytty` at default branch commit `b637d26`:

- `gh issue list --state all --limit 100` returned issues #1,
  #2,
  #3,
  #4,
  #6,
  #7,
  and #10,
  all closed,
  none about erase-in-line or pending wrap.
  Issue [#7][issue-7] is the near miss:
  pacman rows overlap because `CSI E` and `CSI F` were ignored,
  fixed on 2026-08-30.
  Its "Required coverage" asks for "pending-wrap cancellation" on `CSI E` and `CSI F`,
  not on `CSI K`.
- `gh pr list --state all --limit 100` returned #5,
  #8,
  and #9;
  #5 emits zsh prompt marks as escape bytes,
  #8 changes release preparation,
  and #9 adds v0.15 ownership foundations.
  None touches erase-in-line or pending wrap.
- Full tracker scan:
  `gh api repos/ghreprimand/odytty/issues?state=all&per_page=100` returned all 10 issues and pull requests,
  and `gh api repos/ghreprimand/odytty/issues/comments?per_page=100` returned all 22 comments.
  A case-insensitive scan of titles,
  bodies,
  and comments for `erase`,
  `pending.?wrap`,
  `CSI ?K`,
  `last column`,
  `DECAWM`,
  `autowrap`,
  and `erase.line` matched only the body of issue #7,
  at "pending-wrap cancellation".
  No comment claimed the work.
- Earlier on the same day,
  `gh search issues --include-prs --state open --state closed` queries for `pending wrap` and `wrap` returned issue #7;
  `prompt` returned #3,
  #4,
  and pull request #5;
  `erase`,
  `erase line`,
  `erase in line`,
  `CSI K`,
  `pending_wrap`,
  `autowrap`,
  `DECAWM`,
  `last column`,
  `clock`,
  and `blank` returned no results.
  A later re-run hit the GitHub search API rate limit (HTTP 403),
  so the full list-API scan recorded in this section supersedes it.
- Work in progress:
  `gh api repos/ghreprimand/odytty/branches` returned only `master`.
  Forks `kroy-the-rabbit/odytty` has branches `gpu-selection` and `master` (pushed 2026-08-23),
  and `vcheckk-archive/odytty` has `master` (pushed 2026-06-26);
  neither name matches erase or wrap.
  `gh pr list --state all --search` for `erase_line`,
  `pending_wrap`,
  `erase in line`,
  and `wrap` returned nothing.
  `gh api 'repos/ghreprimand/odytty/commits?path=src/core/screen/ops.rs'` latest is `9e9254c98139` on 2026-10-31;
  no recent maintainer churn in the path.

### The six constraints

1.  **Is it really upstream's fault?**
    Yes for the pending-wrap flag.
    DEC STD 070 D.6.1 lists ERASE IN LINE among the controls that reset the Last Column Flag,
    and xterm's `ClearRight` calls `ResetWrap`.
    OdyTTY's `erase_line` has no assignment to `pending_wrap`.
    For the reported blank cell,
    no:
    DEC STD 070 and xterm erase the last cell too,
    and the draft reports only the flag.
2.  **Can upstream fix it?**
    Yes.
    One assignment after the mode match in `Screen::erase_line` clears `pending_wrap` for every EL mode.
    The prototype builds,
    passes the new tests,
    and passes the existing targeted `erase_line` tests.
3.  **Are they supporting this use case?**
    Yes.
    `CONTRIBUTING.md` calls "terminal-compatibility findings" with a reproduction lowest-friction bug reports
    ([`CONTRIBUTING.md:60-79`][odytty-contributing]),
    and `SPEC.md` says "Mature terminal emulators are compatibility references,
    not implementation sources" ([`SPEC.md:156-159`][odytty-spec-refs]) and that the parser is built
    "from primary specifications (vt100.net DEC ANSI state diagram,
    ECMA-48,
    xterm `ctlseqs`)" ([`SPEC.md:234-238`][odytty-spec-parser]).
4.  **Would the repo welcome our contribution?**
    Yes.
    `CONTRIBUTING.md:60` says "OdyTTY does not require a contributor vouch."
    The bug form asks whether the reporter wants to implement the fix,
    with `yes - confirm approach` meaning the reporter wants to contribute after agreeing the approach
    ([`bug_report.yml:56-76`][odytty-bug-form-intent]).
    [`CONTRIBUTING.md`][odytty-contributing],
    [`SECURITY.md`][odytty-security],
    [`SPEC.md`][odytty-spec-refs],
    the issue templates,
    the pull request template,
    and [`.github/workflows`][odytty-workflows] were checked on 2026-12-21;
    no AI or LLM filing ban was found.
    The issue template,
    configuration,
    and pull request template were read in full.
5.  **Will they likely fix it?**
    Plausible.
    No documented won't-fix or non-goal was found,
    and no maintainer declined a comparable request.
    Issue #7 fixed ignored `CSI E` and `CSI F` controls in v0.12.2,
    and commit `f3b152f98ca2` on 2026-10-08 ended wrapped lines at the right edge for rectangle and selective erases.
    No recent commits touch `erase_line`,
    and the default branch's last path commit is `9e9254c98139` on 2026-10-31.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes.
    The diff in section `Minimal fix prototype for OdyTTY` is one assignment in `src/core/screen/ops.rs`.
    It fails the new assertion before the patch and passes after it.
    The full suite was not run;
    the targeted `erase_line` tests passed.

### Risk to the poster

OdyTTY's repository requires no vouch
([`CONTRIBUTING.md:60-64`][odytty-contributing]),
and a search of the repository at commit `b637d26` on 2026-12-21 found no `VOUCHED` or blocklist file,
no trust-system workflow,
and no workflow triggered by issues or issue comments
(`git ls-files | rg -i 'vouch|blocklist|deny|trust'` matched nothing;
the workflow triggers are push,
pull request,
schedule,
manual dispatch,
and reusable calls only,
from [`workflows`][odytty-workflows]).
The issue form auto-applies the `bug` label;
no triage bot or auto-close workflow was found.
No denouncement system was found,
but absence from this checkout does not prove absence from a live service,
so the filer should check the live repository again on the day of posting.
Filing puts the poster's account on a public tracker,
and a maintainer who judges an agent-written report low-effort can still react badly.
The reproduction,
source trace,
and prototype lower that risk but do not remove it.
No filing is recommended now because the reproduction repository is private until the coordinating session reads it;
filing is the poster's decision.

### Readiness check before anyone files

Checked on 2026-12-21 against release `v0.17.5`,
tag commit `a12b66dfdc97e2789677c973ce19e1289af6c696`,
and default branch commit `b637d26a511fe038ff21722d55f691b39113b488`:

1.  Latest release and other maintained lines:
    releases read from `gh api repos/ghreprimand/odytty/releases` show `v0.17.5` as latest,
    published 2026-10-30,
    with `v0.17.0` and older releases behind it.
    `SECURITY.md:11-13` says "Only the latest tagged release (and `master`) receive security fixes;
    there are no long-term support branches."
    ([`SECURITY.md:11-13`][odytty-security]).
    The harness ran on tag `v0.17.5` and on `master` and failed on both.
    Older releases were not tested because they are not maintained lines.
2.  Prior art:
    all issues,
    pull requests,
    and comments were read through the list APIs recorded in section `Duplicate and work-in-progress search`,
    and the nearest items are recorded there.
    No maintainer stated a reason for keeping `pending_wrap` across `erase_line`.
3.  Fit the target's intake:
    the bug form requires Problem,
    Reproduction steps,
    Environment,
    the implementation-intent dropdown,
    and both report checks;
    Additional evidence is optional;
    blank issues are disabled by `blank_issues_enabled: false`;
    the form applies the `bug` label
    ([`bug_report.yml:15-48`][odytty-bug-form-fields],
    [`bug_report.yml:56-76`][odytty-bug-form-intent],
    [`config.yml:1-2`][odytty-bug-config],
    [`PULL_REQUEST_TEMPLATE.md:1-16`][odytty-pr-template]).
    The Environment field asks for "the OdyTTY version or commit,
    operating system,
    display server or compositor,
    GPU,
    and shell when relevant".
    For this headless core reproduction,
    no required field needs a value only the poster can supply.
    The draft selects `yes - confirm approach` because the prototype passes,
    and the filer should tick both report checks.
4.  Automation:
    [`workflows`][odytty-workflows] holds eight workflows;
    their triggers are push,
    pull request,
    schedule,
    manual dispatch,
    and workflow calls;
    none listens to issues or issue comments,
    and no labeler,
    stale closer,
    or trust-list check was found.
5.  Duplicate,
    work-in-progress,
    and trust-system searches were run on 2026-12-21 with the queries in section
    `Duplicate and work-in-progress search`,
    and the cited code still exists on `master` at `b637d26`,
    which was the default branch head when cloned.
6.  The draft reproduction was run as written against tag `v0.17.5` on 2026-12-21
    and failed the assertion in `erase_line_clears_pending_wrap`,
    with the output recorded in section `Verification`.
7.  A standalone reproduction repository with a CI workflow,
    pinned tool version and checksum,
    two failing runs,
    and a public handover:
    run on 2026-12-21.
    The repository is [odytty-erase-in-line-keeps-pending-wrap-reproduction][repro-repo],
    created private in the poster's account on 2026-12-21,
    and made public by the coordinating session at 2026-12-21T16:35:36-05:00,
    after it read every file,
    commit,
    author and committer and each run's step conclusions itself.
    Its workflow `.github/workflows/reproduce.yml` runs on push and on `workflow_dispatch`,
    checks out `ghreprimand/odytty` at tag `v0.17.5`
    and fails unless the checked-out commit is `a12b66dfdc97e2789677c973ce19e1289af6c696`,
    installs the Linux build packages (`pkg-config`,
    `libfontconfig1-dev`,
    `libfreetype6-dev`)
    and OdyTTY's pinned Rust toolchain from `rust-toolchain.toml`,
    builds the test binary in its own step,
    and runs `odytty_el_probe` in the last step.
    Two runs each failed on the `Run asserting test` step while all earlier steps succeeded:
    the [push run][repro-push-run] and the [workflow_dispatch run][repro-dispatch-run].
    Both logs show `erase_line_clears_pending_wrap` panicking at `src/core/tests/odytty_el_probe.rs:27:5`,
    the failed assertion `left == right`,
    `left: "12345678901234567890123 "`,
    `right: "12345678901234567890123X"`,
    and `test result: FAILED. 3 passed; 1 failed`.
    Every file,
    commit message,
    author and committer was read on 2026-12-21:
    the repository holds only `README.md`,
    `odytty_el_probe.rs` (the harness in "OdyTTY core harness"),
    and `.github/workflows/reproduce.yml`;
    its three commits are authored and committed by `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`;
    nothing names code from this repository,
    a local path,
    a host name or an account other than `Aquaticat`.
8.  Verdict on 2026-12-21:
    ready to file.
    All 6 constraints hold;
    the reproduction failed as written on tag `v0.17.5` and on `master` here,
    and on two clean runners in the public reproduction repository;
    the prototype passes where the unpatched source fails;
    the duplicate,
    work-in-progress and trust-system searches are recorded with their date.
    Filing is the poster's decision,
    with the risk written in section `Risk to the poster`:
    the report and the pull request go out under the poster's account,
    and a maintainer who reads them as low-effort agent output can hold that against it;
    the reproduction,
    source trace and prototype lower that risk and do not remove it.
    By item 3,
    the pull request carrying the prototype is opened together with the issue.
    On the day of posting,
    run the duplicate,
    work-in-progress and trust-system searches again.

### Filed

Asked whether to file under the owner's account,
the owner chose "File issue and PR (Recommended)" on 2026-12-21
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `The OdyTTY erase-in-line report is filed with its fix`).
A Pi run re-ran the duplicate,
work-in-progress and trust-system searches that day and found nothing new,
wrote the issue body to the bug form's fields,
and built the fix branch with regression tests for EL 0,
EL 1 and EL 2 in `src/core/tests/erase_scroll.rs`,
which failed before the fix and passed after it,
with `cargo fmt --check` and clippy passing.
xterm resets the wrap for EL 1 and EL 2 too:
`ClearInLine2`,
which `ClearLeft` and `ClearLine` reach,
calls `ResetWrap`
(`util.c` at `fe8ad111`,
about line 2224).
The coordinating session read both bodies and the commit,
put each paragraph on one line,
and posted:

- issue [ghreprimand/odytty#11](https://github.com/ghreprimand/odytty/issues/11),
  opened 2026-12-21T21:56:15Z;
- pull request [ghreprimand/odytty#12](https://github.com/ghreprimand/odytty/pull/12),
  opened 2026-12-21T21:56:18Z
  from `Aquaticat/odytty` branch `fix/erase-line-clears-pending-wrap`,
  commit `1d32bc0272d`,
  with `Refs #11`.

### What the maintainer asked for

On 2026-12-23 the maintainer confirmed the defect on issue #11,
found that plain `CSI J` (erase in display) has it too,
and asked on pull request #12 for two changes:

- `erase_line` returns early on an unsupported mode.
  The first commit cleared the pending wrap after the mode match for every mode,
  so `CSI 9 K` erased nothing and still cancelled the wrap,
  and the next character overwrote the last cell.
- `erase_display` gets the same reset,
  with a test for each supported mode.

The second commit does both.
It resets the wrap for ED 0 to ED 3,
because ED 3 also replaces every visible row in OdyTTY,
and `selective_erase_display` in `src/core/screen/rect.rs` already treated it so.
xterm's `do_erase_display` clears only the saved lines for ED 3 and leaves the wrap alone.
DEC STD 070 D.6.1 lists ERASE IN DISPLAY among the controls that reset the Last Column Flag.

The new tests for ED 0 to ED 3 and for `CSI 9 K` failed on the first commit and passed on the second.
The full suite passed at `RUST_TEST_THREADS=4`.
At `RUST_TEST_THREADS=1`,
`attached_cr_pastes_wait_for_confirmation_and_cancel_sends_no_input` failed once;
run alone on a build without the second commit's source changes,
it failed 19 times in 400 with the same assertion.

The maintainer [accepted both changes](https://github.com/ghreprimand/odytty/pull/12#issuecomment-8007983538) for v0.17.6 at 2026-12-23T15:37:48-05:00,
and agreed with resetting the wrap for ED 3.
They called the paste test failure a real,
unrelated bug,
in which closing an attached session could drop input that was still queued,
and said its fix goes into v0.17.6 too.
That cause is the maintainer's finding and was not checked here.

A trap in the check itself:
a source file copied into an image keeps its host modification time,
and Cargo took a build made after that time as current,
so a first run tested the old code.
`touch` the copied file,
and look for `Compiling odytty` in the output.

### Draft issue

The draft in this section is kept as the audit record of what was drafted;
the posted text is issue #11.
On the form,
select `yes - confirm approach` for the implementation-intent dropdown and tick both report checks.

~~~markdown
Title: [Bug]: erase-in-line (CSI K) after a full-width row leaves the wrap pending
Labels: bug

## Problem

With DECAWM set,
printing into the last column sets OdyTTY's `pending_wrap`.
A following `CSI K` (EL,
default parameter 0) erases the last cell,
as DEC and xterm specify,
but OdyTTY leaves `pending_wrap` set,
so the next printable character wraps to the next row instead of starting at the erased last column.

DEC STD 070 D.6.1 ([page D-14](https://archive.org/stream/bitsavers_decstandar0VideoSystemsReferenceManualDec91_74264381/EL-SM070-00_DEC_STD_070_Video_Systems_Reference_Manual_Dec91_djvu.txt#:~:text=The%20Last%20Column%20Flag%20should%20also%20be%20reset)) says the Last Column Flag is reset by ERASE IN LINE,
and its EL description ([page 5-155](https://archive.org/stream/bitsavers_decstandar0VideoSystemsReferenceManualDec91_74264381/EL-SM070-00_DEC_STD_070_Video_Systems_Reference_Manual_Dec91_djvu.txt#:~:text=affect%20character%20positions%20from%20the%20Active%20Column%20to%20the%20end%20of)) says parameter 0 erases from the Active Column through the end of the line inclusive.
xterm's `do_erase_line` ([util.c](https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/util.c#L2411-L2434)) calls `ClearRight` ([util.c](https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/util.c#L2276-L2320)) for parameter 0,
which clears from `cur_col` and calls `ResetWrap` ([ptyx.h](https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/ptyx.h#L3277-L3283)),
and a print at the right margin sets `do_wrap` ([charproc.c](https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/charproc.c#L7291-L7310)).
The VT510 manual gives EL 0 ([EL](https://vt100.net/docs/vt510-rm/EL.html#:~:text=From%20the%20cursor%20through%20the%20end%20of%20the%20line)) as "From the cursor through the end of the line"
and DECAWM ([DECAWM](https://vt100.net/docs/vt510-rm/DECAWM.html#:~:text=graphic%20characters%20received%20when%20the%20cursor%20is%20at%20the%20right%20border)) as wrapping at the right border.

OdyTTY source at commit `b637d26a511fe038ff21722d55f691b39113b488`:

- [`src/core/screen/cluster.rs:186-188`](https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/cluster.rs#L186-L188) sets `pending_wrap = true` when a glyph reaches the right edge.
- [`src/core/screen/mod.rs:1409-1410`](https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/mod.rs#L1409-L1410) routes plain `CSI K` to `erase_line`.
- [`src/core/screen/ops.rs:654-682`](https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/ops.rs#L654-L682) `erase_line` calls `erase_line_from_cursor` for mode 0 and finishes without clearing `pending_wrap`.
- [`src/core/screen/ops.rs:684-706`](https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/ops.rs#L684-L706) `erase_line_from_cursor` blanks from `cursor.column` to `dimensions.columns` and never touches `pending_wrap`.
- [`src/core/screen/cluster.rs:124-131`](https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/cluster.rs#L124-L131) consumes `pending_wrap` on the next printable and moves to the next row.

## Reproduction steps

The same test runs in a clean GitHub Actions runner at [Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction](https://github.com/Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction);
the [push run](https://github.com/Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction/actions/runs/50902907261)
and the [workflow_dispatch run](https://github.com/Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction/actions/runs/50902946424)
fail on the asserting step with the assertion below.
Or run locally:

1. Clone `ghreprimand/odytty` at tag `v0.17.5` (`a12b66dfdc97e2789677c973ce19e1289af6c696`),
   or use `master` at `b637d26a511fe038ff21722d55f691b39113b488`.
2. Save the Rust test file given here as `src/core/tests/odytty_el_probe.rs`
   and add `mod odytty_el_probe;` to `src/core/tests/mod.rs`.
3. Run from the clone root:
   `cargo test --locked --no-default-features --features bundled-symbols-font --lib odytty_el_probe -- --nocapture`.
4. Observe `erase_line_clears_pending_wrap` fail:
   after a 24-column row,
   `CSI K`,
   and `X`,
   row 0 ends `"12345678901234567890123 "` instead of `"12345678901234567890123X"`.

```rust
// src/core/tests/odytty_el_probe.rs
// SPDX-License-Identifier: GPL-3.0-only
//! Probe: erase-in-line after a row exactly as wide as the window.

use super::*;

fn row_cells(terminal: &Terminal, row: usize, columns: usize) -> String {
    (0..columns)
        .map(|column| terminal.screen().cell(row, column).unwrap().ch)
        .collect()
}

#[test]
fn async_prompt_sequence_blanks_last_cell() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"\x1b7\x1b[1A\r123456789012345678901234\x1b[K\x1b8");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123 ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 0 });
}

#[test]
fn erase_line_clears_pending_wrap() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"123456789012345678901234\x1b[KX");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123X");
    assert_eq!(row_cells(&terminal, 1, 24), "                        ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 23 });
}

#[test]
fn erase_line_before_write_keeps_full_row() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"\x1b7\x1b[1A\r\x1b[K123456789012345678901234\x1b8");
    assert_eq!(row_cells(&terminal, 0, 24), "123456789012345678901234");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 0 });
}

#[test]
fn short_row_then_erase_line_then_print_stays_on_row() {
    let mut terminal = Terminal::new(24, 3);
    terminal.advance(b"12345678901234567890123\x1b[KX");
    assert_eq!(row_cells(&terminal, 0, 24), "12345678901234567890123X");
    assert_eq!(row_cells(&terminal, 1, 24), "                        ");
    assert_eq!(terminal.screen().cursor(), Position { row: 0, column: 23 });
}
```

Observed output against tag `v0.17.5`:

```text
running 4 tests
test core::tests::odytty_el_probe::async_prompt_sequence_blanks_last_cell ... ok
test core::tests::odytty_el_probe::erase_line_before_write_keeps_full_row ... ok
test core::tests::odytty_el_probe::erase_line_clears_pending_wrap ... 
thread 'core::tests::odytty_el_probe::erase_line_clears_pending_wrap' (3574438) panicked at src/core/tests/odytty_el_probe.rs:26:5:
assertion `left == right` failed
  left: "12345678901234567890123 "
 right: "12345678901234567890123X"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAILED
test core::tests::odytty_el_probe::short_row_then_erase_line_then_print_stays_on_row ... ok

failures:

failures:
    core::tests::odytty_el_probe::erase_line_clears_pending_wrap

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 7679 filtered out; finished in 0.00s

error: test failed, to rerun pass `--lib`
```

## Environment

OdyTTY version or commit:
`v0.17.5` tag `a12b66dfdc97e2789677c973ce19e1289af6c696` and `master` `b637d26a511fe038ff21722d55f691b39113b488`

Operating system:
Linux 7.3.9-2-cachyos x86_64 (CachyOS)

Display server or compositor:
none (headless core test)

Graphics processor (GPU):
none needed

Shell:
none needed

## Additional evidence

- The same sequence and `CSI K` then `X` in `alacritty_terminal` 0.26.0
  (crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`)
  leaves row 0 intact and wraps `X` to row 1,
  because [`src/term/mod.rs:1635-1646`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1635-L1646) returns early from `clear_line` at `input_needs_wrap`.
  That is a departure from DEC and xterm;
  OdyTTY's erased cell matches the reference and only the retained flag differs.
- Reported with agent assistance;
  every claim was checked against the cited source and the harness was run locally.
- Source links in this report were opened in `agent-browser` on 2026-12-21.

### Suggested fix

In [`src/core/screen/ops.rs:654-682`](https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/ops.rs#L654-L682),
set `self.pending_wrap = false;` after the mode match in `Screen::erase_line`,
before `self.mark_dirty()`.
The prototype diff against `b637d26`:

```diff
diff --git a/src/core/screen/ops.rs b/src/core/screen/ops.rs
index 57594a2..6f1ebf6 100644
--- a/src/core/screen/ops.rs
+++ b/src/core/screen/ops.rs
@@ -678,6 +678,8 @@ impl Screen {
             }
             _ => {}
         }
+        // EL resets the Last Column Flag: the next printable starts at this column.
+        self.pending_wrap = false;
         self.mark_dirty();
     }
```

The new tests pass after the patch (4 passed,
0 failed) and the existing targeted tests matching `erase_line` pass (9 passed,
0 failed).
The full OdyTTY suite was not run.

~~~

[issue-7]: https://github.com/ghreprimand/odytty/issues/7
[repro-repo]: https://github.com/Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction
[repro-push-run]: https://github.com/Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction/actions/runs/50902907261
[repro-dispatch-run]: https://github.com/Aquaticat/odytty-erase-in-line-keeps-pending-wrap-reproduction/actions/runs/50902946424
[dec-auto-wrap]: https://archive.org/stream/bitsavers_decstandar0VideoSystemsReferenceManualDec91_74264381/EL-SM070-00_DEC_STD_070_Video_Systems_Reference_Manual_Dec91_djvu.txt#:~:text=The%20Last%20Column%20Flag%20should%20also%20be%20reset
[dec-el]: https://archive.org/stream/bitsavers_decstandar0VideoSystemsReferenceManualDec91_74264381/EL-SM070-00_DEC_STD_070_Video_Systems_Reference_Manual_Dec91_djvu.txt#:~:text=affect%20character%20positions%20from%20the%20Active%20Column%20to%20the%20end%20of
[vt510-el]: https://vt100.net/docs/vt510-rm/EL.html#:~:text=From%20the%20cursor%20through%20the%20end%20of%20the%20line
[vt510-decawm]: https://vt100.net/docs/vt510-rm/DECAWM.html#:~:text=graphic%20characters%20received%20when%20the%20cursor%20is%20at%20the%20right%20border
[odytty-cluster-pending]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/cluster.rs#L186-L188
[odytty-cluster-next]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/cluster.rs#L124-L131
[odytty-mod-dispatch]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/mod.rs#L1409-L1410
[odytty-ops-erase]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/ops.rs#L654-L706
[odytty-current-blank]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/src/core/screen/ops.rs#L728-L730
[odytty-contributing]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/CONTRIBUTING.md?plain=1#L60-L79
[odytty-spec-refs]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/SPEC.md?plain=1#L156-L159
[odytty-spec-parser]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/SPEC.md?plain=1#L234-L238
[odytty-security]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/SECURITY.md?plain=1#L11-L13
[odytty-bug-form-fields]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/.github/ISSUE_TEMPLATE/bug_report.yml?plain=1#L15-L48
[odytty-bug-form-intent]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/.github/ISSUE_TEMPLATE/bug_report.yml?plain=1#L56-L76
[odytty-bug-config]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/.github/ISSUE_TEMPLATE/config.yml#L1-L2
[odytty-pr-template]: https://github.com/ghreprimand/odytty/blob/b637d26a511fe038ff21722d55f691b39113b488/.github/PULL_REQUEST_TEMPLATE.md?plain=1#L1-L16
[odytty-workflows]: https://github.com/ghreprimand/odytty/tree/b637d26a511fe038ff21722d55f691b39113b488/.github/workflows
[xterm-clear-right]: https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/util.c#L2276-L2320
[xterm-reset-wrap]: https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/ptyx.h#L3277-L3283
[xterm-do-erase-line]: https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/util.c#L2411-L2434
[xterm-write-wrap]: https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/charproc.c#L7291-L7310
[xterm-maxcols]: https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/ptyx.h#L301
[alacritty-clear-line]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1635-L1646
[alacritty-needs-wrap]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1133-L1137
