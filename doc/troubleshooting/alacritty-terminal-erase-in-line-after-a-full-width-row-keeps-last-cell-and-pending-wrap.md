# alacritty_terminal 0.26.0: erase-in-line after a full-width row keeps the last cell and the pending wrap

Diagnosed 2026-12-21T16:45:00-05:00 by a Pi session working for the owner.
No second reviewer checked this record.
Unapproved and non-final.
The record cites no owner acceptance,
rejection,
or requested edits.
What is open:
the reproduction repository is public and its README says it is not filed upstream,
and filing is not recommended because Alacritty's default branch forbids contributions made with large language models.

## Symptom

With DECAWM set,
printing a glyph into the last column leaves the cursor on that column and sets a pending wrap.
A following `CSI K` (erase in line,
default parameter zero) then does nothing in `alacritty_terminal` 0.26.0:
the last cell stays and the pending wrap stays set.

When a printable character follows that erase with no cursor movement between them,
`alacritty_terminal` 0.26.0 moves the character to the first column of the next row
instead of writing it into the erased last cell.

The OdyTTY note's section [The reference behaviour][odytty-reference]
describes the DEC STD 070 and xterm reference behavior,
and its section [`alacritty_terminal` 0.26.0 probe][odytty-probe]
records the same probe against `alacritty_terminal` 0.26.0:
the alpha.7 worker paint sequence leaves row 0 intact,
and `CSI K` followed by `X` puts `X` on row 1 with the cursor at row 1,
column 1.
This record adds what is particular to `alacritty_terminal` and to this repository.

The Alacritty application builds the same terminal:
[`alacritty/src/window_context.rs:193`][alacritty-window-context] creates `Term::new`,
and [`alacritty_terminal/src/event_loop.rs:154`][alacritty-event-loop] feeds the pty's bytes to `state.parser.advance`.
```rust
// alacritty/src/window_context.rs:193 at commit 94e7c887
let terminal = Term::new(config.term_options(), &display.size_info, event_proxy.clone());
```

```rust
// alacritty_terminal/src/event_loop.rs:154 at commit 94e7c887
state.parser.advance(&mut **terminal, &buf[..unprocessed]);
```

The application therefore takes the same `clear_line` path and shows the same behavior.
No Alacritty window was launched for this check;
that answer rests on the cited source chain.

## Root cause

### `alacritty_terminal` 0.26.0 at a pending wrap

When input writes a character into the last column,
`input` sets `input_needs_wrap`
([`alacritty_terminal/src/term/mod.rs:1133-1137`][alacritty-input-tag]):

```rust
// alacritty_terminal/src/term/mod.rs:1133-1137 at commit 94e7c887
if self.grid.cursor.point.column + 1 < columns {
    self.grid.cursor.point.column += 1;
} else {
    self.grid.cursor.input_needs_wrap = true;
}
```

`Cursor` documents the flag as tracking whether the next input must handle wrapping first,
and says any function that implicitly sets the line or column must clear it to avoid wrapping twice
([`alacritty_terminal/src/grid/mod.rs:44-52`][alacritty-cursor-doc]):

```rust
// alacritty_terminal/src/grid/mod.rs:44-52 at commit 94e7c887
/// Tracks if the next call to input will need to first handle wrapping.
///
/// This is true after the last column is set with the input function. Any function that
/// implicitly sets the line or column needs to set this to false to avoid wrapping twice.
///
/// Tracking `input_needs_wrap` makes it possible to not store a cursor position that exceeds
/// the number of columns, which would lead to index out of bounds when interacting with arrays
/// without sanitization.
pub input_needs_wrap: bool,
```

`CSI K` reaches `Term::clear_line` with `ansi::LineClearMode::Right`.
At a pending wrap,
the right-erase arm returns before clearing cells and without clearing `input_needs_wrap`
([`alacritty_terminal/src/term/mod.rs:1635-1658`][alacritty-clear-tag]):

```rust
// alacritty_terminal/src/term/mod.rs:1635-1658 at commit 94e7c887
fn clear_line(&mut self, mode: ansi::LineClearMode) {
    trace!("Clearing line: {mode:?}");

    let cursor = &self.grid.cursor;
    let bg = cursor.template.bg;
    let point = cursor.point;

    let (left, right) = match mode {
        ansi::LineClearMode::Right if cursor.input_needs_wrap => return,
        ansi::LineClearMode::Right => (point.column, Column(self.columns())),
        ansi::LineClearMode::Left => (Column(0), point.column + 1),
        ansi::LineClearMode::All => (Column(0), Column(self.columns())),
    };

    self.damage.damage_line(point.line.0 as usize, left.0, right.0 - 1);

    let row = &mut self.grid[point.line];
    for cell in &mut row[left..right] {
        *cell = bg.into();
    }

    let range = self.grid.cursor.point.line..=self.grid.cursor.point.line;
    self.selection = self.selection.take().filter(|s| !s.intersects_range(range));
}
```

The next printable sees the flag and calls `wrapline()` before writing
([`alacritty_terminal/src/term/mod.rs:1088-1090`][alacritty-wrap-handling]):

```rust
// alacritty_terminal/src/term/mod.rs:1088-1090 at commit 94e7c887
if self.grid.cursor.input_needs_wrap {
    self.wrapline();
}
```

The probe output in the OdyTTY note's section [`alacritty_terminal` 0.26.0 probe][odytty-probe]
shows both results at once:
the full row keeps all cells because the erase returns early,
and `X` wraps to row 1 because the flag stays set.

### Why the early return exists

`git blame -L 1635,1648 94e7c8874e526b1e67b349d9ba30ddf81669119e -- alacritty_terminal/src/term/mod.rs`
attributes the early-return line to commit `5a3280e8e0184c94e7a3f0a89676090d0694408d`
(Christian Duerr,
2023-01-15T22:53:41Z,
[`Preserve last column with erase in line right`][alacritty-commit-5a3280]),
which closes issue [#6159][alacritty-issue-6159].
`clear_line` was introduced in 2016;
the right/left/all match arms came with damage tracking in 2022,
and the early-return arm came with PR #6624 in 2023.
Its commit message states the intent:

```text
When the erase in line escape sequence with a parameter of 0 (right) is
passed while the wrapline flag is already set, it will no longer clear
the last column and instead ignore the operation.

The behavior of `\e[1K` and `\e[2K]` is unchanged and both will clear the
entire first line without clearing the wrapline flag.

Closes #6159.
```

The pull request is [#6624][alacritty-pr-6624],
merged 2023-01-15T22:53:41Z,
with one approving review by `kchibisov` and no pull request comments.
The commit also adds the reference recording `alacritty_terminal/tests/ref/erase_in_line/`,
whose recording contains `$'+\e[0Kb'` and whose committed grid expects the wrapped placement.

Issue #6159 (opened 2022-06-27 by `jonathanpoelen`,
closed 2023-01-15) reported that `\e[K` deleted the `+` before it after a full-width row.
In that thread:

- `chrisduerr` first judged Alacritty's behavior reasonable because xterm and urxvt behave the same way
  ([comment 1166729502][alacritty-issue-6159]).
- `j4james` stated the DEC STD 070 rule:
  "Per DEC STD 070,
  when a character is output on the last column of the page,
  it doesn't increment the column number - it just sets the \"last column flag\"",
  and that `EL` is meant to reset that flag
  ([comment 1168011167][alacritty-comment-standard]).
- On 2023-01-15T22:20:39Z,
  `chrisduerr` wrote that Kitty had the most sensible behavior:
  "`\e[0K` is ignored after the last column,
  `\e[1K` and `\e[2K]` just clear the first line completely
  and still put the `b` in the second line" ([comment 1383268488][alacritty-comment-kitty]).

Pull request #6624 implements that Kitty behavior on the same day:
the right erase is ignored at a pending wrap,
and the wrapline flag also stays set.
The retained flag is therefore a deliberate part of the chosen behavior,
not an oversight in an otherwise standard erase.
Issue [#5397][alacritty-issue-5397] (grep losing the last character) and
issue [#6513][alacritty-issue-6513] (ANSI reset in the last column) discussed the same area before this change
and closed without changing `clear_line`.

### Current `master`

On 2026-12-21,
default branch `master` is at commit `407c3980a89f5e938d0bc3facfa2222fe0af2a79`
(2026-12-20T23:00:22+01:00),
cloned with full history from `https://github.com/alacritty/alacritty.git`.
`clear_line` at lines 1635-1658 is identical to the 0.26.0 tag,
and the early return is still at line 1643
([`alacritty_terminal/src/term/mod.rs:1635-1658`][alacritty-clear-master]):

```rust
// alacritty_terminal/src/term/mod.rs:1642-1647 at commit 407c3980
let (left, right) = match mode {
    ansi::LineClearMode::Right if cursor.input_needs_wrap => return,
    ansi::LineClearMode::Right => (point.column, Column(self.columns())),
    ansi::LineClearMode::Left => (Column(0), point.column + 1),
    ansi::LineClearMode::All => (Column(0), Column(self.columns())),
};
```

Only two commits touched `alacritty_terminal/src/term/mod.rs` between `94e7c887` and `407c3980`:
`3eb15387` (`Fix CSI 1 J (erase above) off-by-one error`) and `54214706`
(`Fix Kitty keyboard mode stack size limit`).
Neither changed `clear_line`.

## What it costs this repository

The screen tests of `package/async-prompt/cli` read the screen through `alacritty_terminal`.
`package/async-prompt/cli/Cargo.toml:124-125` makes it a test-only dependency,
and `package/async-prompt/cli/Cargo.lock:15-18` pins version 0.26.0.
The fixture creates `Term::new` and a `Processor` at
`package/async-prompt/cli/tests/screen_reading_fixtures/mod.rs:1442-1443`,
and feeds every output chunk through the parser at
`package/async-prompt/cli/tests/screen_reading_fixtures/mod.rs:1608-1614`:

```rust
// package/async-prompt/cli/tests/screen_reading_fixtures/mod.rs:1442-1443
let terminal: Term<AnsweringShellQueries> = Term::new(config, &size, listener);
let parser: Processor = Processor::new();
```

```rust
// package/async-prompt/cli/tests/screen_reading_fixtures/mod.rs:1612-1613
// `&chunk` lends the bytes to the parser while `&mut self.terminal` lends the terminal to fill.
self.parser.advance(&mut self.terminal, &chunk);
```

The adoption record for this dependency already names the consequence in its revisit trigger
`Erase at a pending wrap` at
`package/async-prompt/cli/doc/alacritty-terminal-reads-the-screen-in-the-tests.md:395-405`:

```text
- Erase at a pending wrap:
  `alacritty_terminal` 0.26.0 leaves the last cell and keeps the wrap pending
  when `CSI K` comes after a row as wide as the window,
  where DEC STD 070 and xterm blank that cell
  ([the OdyTTY troubleshooting doc](../../../../doc/troubleshooting/odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md),
  section `alacritty_terminal 0.26.0`).
  So a screen test here cannot show a lost last column:
  async-prompt 0.1.0-alpha.7 lost the clock's last digit in OdyTTY while every screen test passed,
  and only a test on the bytes the worker writes caught it.
  Revisit if the tests must show what a terminal that follows the standard draws at the last column,
  or if a release changes `clear_line`.
```

Because `clear_line` returns early,
feeding the alpha.7 paint sequence to `alacritty_terminal` leaves row 0 as `"123456789012345678901234"`,
so a screen test using this crate could not show the lost last digit that OdyTTY showed.
The byte-order test `no_erase_is_written_after_a_rows_text` at
`package/async-prompt/cli/tests/painting_the_reserved_rows.rs:423-476` caught the worker order,
because it checks the bytes the worker writes rather than a rendered screen:

```rust
// package/async-prompt/cli/tests/painting_the_reserved_rows.rs:454-458
assert!(
    erase_position < text_position,
    "a row's erase must come before its text; bytes: {:?}",
    String::from_utf8_lossy(&bytes)
);
```

## Verification

Versions and sources under test:

- `alacritty_terminal` 0.26.0,
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`,
  recorded at `package/async-prompt/cli/Cargo.lock:15-18`,
  tag `alacritty_terminal_v0.26.0` (annotated tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`),
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Default branch `master` of `https://github.com/alacritty/alacritty.git`,
  commit `407c3980a89f5e938d0bc3facfa2222fe0af2a79`,
  cloned on 2026-12-21.
- Latest GitHub release is `v0.17.0` published 2026-04-06T19:24:18Z;
  crates.io lists 0.26.0 as the newest `alacritty_terminal` version.
  The older release branch `v0.16` has the same early return in `alacritty_terminal` 0.25.1 at line 1643
  ([`alacritty_terminal/src/term/mod.rs:1643`][alacritty-clear-0.25.1]);
  that older line was read in source and not run.
  No other maintained line is named by `CONTRIBUTING.md`.

The OdyTTY note's [`alacritty_terminal` 0.26.0 probe][odytty-probe] holds the standalone probe against 0.26.0
and its output:

```text
async-prompt sequence row0="123456789012345678901234"
after EL then X: row0="123456789012345678901234" row1="X                       " cursor=Point { line: Line(1), column: Column(1) }
```

### Prototype test, pre-patch and post-patch

A fresh disposable clone was made from `https://github.com/alacritty/alacritty.git`
at tag `alacritty_terminal_v0.26.0`,
commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
under a private throwaway directory created with `mktemp --directory` under `${HOME}/temp/agent`.
Its `origin` URL and checked-out commit matched the cited source before editing.
This test file was added as `alacritty_terminal/tests/erase_in_line_pending_wrap.rs`:

```rust
// alacritty_terminal/tests/erase_in_line_pending_wrap.rs
// Probe: erase-in-line right at a pending wrap after a full-width row.

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Term};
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

fn advance(bytes: &[u8]) -> Term<Listener> {
    let size = TermSize::new(24, 3);
    let mut term: Term<Listener> = Term::new(Config::default(), &size, Listener);
    let mut processor: Processor = Processor::new();
    processor.advance(&mut term, bytes);
    term
}

#[test]
fn right_erase_at_a_pending_wrap_keeps_last_cell_but_clears_the_wrap() {
    let term = advance(b"123456789012345678901234\x1b[KX");
    assert_eq!(row_text(&term, 0, 24), "12345678901234567890123X");
    assert_eq!(row_text(&term, 1, 24), "                        ");
    assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(23)));
}

#[test]
fn right_erase_at_a_pending_wrap_keeps_the_last_cell() {
    let term = advance(b"123456789012345678901234\x1b[K");
    assert_eq!(row_text(&term, 0, 24), "123456789012345678901234");
}

#[test]
fn short_row_then_right_erase_then_print_stays_on_row() {
    let term = advance(b"12345678901234567890123\x1b[KX");
    assert_eq!(row_text(&term, 0, 24), "12345678901234567890123X");
    assert_eq!(row_text(&term, 1, 24), "                        ");
}
```

Run in the clone root:

```sh
# alacritty_terminal/tests/erase_in_line_pending_wrap.rs
cargo test --locked --offline -p alacritty_terminal --test erase_in_line_pending_wrap -- --nocapture
```

Pre-patch output on 2026-12-21:

```text
running 3 tests
test right_erase_at_a_pending_wrap_keeps_the_last_cell ... ok
test short_row_then_right_erase_then_print_stays_on_row ... ok
thread 'right_erase_at_a_pending_wrap_keeps_last_cell_but_clears_the_wrap' panicked at alacritty_terminal/tests/erase_in_line_pending_wrap.rs:33:5:
assertion `left == right` failed
  left: "123456789012345678901234"
 right: "12345678901234567890123X"
test right_erase_at_a_pending_wrap_keeps_last_cell_but_clears_the_wrap ... FAILED

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
```

Post-patch output on 2026-12-21:

```text
running 3 tests
test right_erase_at_a_pending_wrap_keeps_last_cell_but_clears_the_wrap ... ok
test right_erase_at_a_pending_wrap_keeps_the_last_cell ... ok
test short_row_then_right_erase_then_print_stays_on_row ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### The crate's own tests that touch `clear_line`

In the same disposable clone,
the tests that exercise `clear_line` were run with no credentials,
using `env -i` and a disposable `HOME` and `CARGO_HOME`:

```sh
# clone root
cargo test --locked --offline -p alacritty_terminal --lib damage_cursor_movements -- --nocapture
cargo test --locked --offline -p alacritty_terminal --test ref erase_in_line -- --nocapture
```

Pre-patch output on 2026-12-21:

```text
test term::tests::damage_cursor_movements ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 131 filtered out; finished in 0.00s
test erase_in_line ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 44 filtered out; finished in 0.01s
```

After the prototype fix,
`damage_cursor_movements` still passed.
The reference test `erase_in_line` failed at first because its committed `grid.json`
records the current wrapped placement:

```text
thread 'erase_in_line' panicked at alacritty_terminal/tests/ref.rs:134:9:
Ref test failed; grid doesn't match
test erase_in_line ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 44 filtered out; finished in 0.01s
```

Regenerating `alacritty_terminal/tests/ref/erase_in_line/grid.json` from the patched crate made that test pass,
and the new test file passed all three tests.
The reference grid change is the expected consequence of changing the stored screen after `CSI K`;
it is not an unrelated break.
The full upstream test suite was not run.

### Clean catalog

- `short_row_then_right_erase_then_print_stays_on_row`:
  a row one column short,
  then `CSI K`,
  then `X`,
  leaves row 0 `"12345678901234567890123X"`,
  row 1 blank,
  and the cursor at row 0,
  column 23.
  It passes before and after the prototype patch.
- `right_erase_at_a_pending_wrap_keeps_the_last_cell`:
  `123456789012345678901234` then `CSI K` leaves row 0 unchanged.
  It passes before and after the patch and records the deliberate cell preservation from PR #6624.
- `damage_cursor_movements` and `erase_in_line` pass on unpatched 0.26.0.
- `erase_in_line` passes after the prototype patch when its reference grid records the new behavior.

### Failing catalog

- `right_erase_at_a_pending_wrap_keeps_last_cell_but_clears_the_wrap`:
  `123456789012345678901234`,
  then `CSI K`,
  then `X` should leave row 0 `"12345678901234567890123X"`,
  row 1 blank,
  and the cursor at row 0,
  column 23.
  Pre-patch it leaves row 0 `"123456789012345678901234"` and fails the first assertion.
  It passes after the prototype patch.

### Reproduction repository

A clean-runner reproduction repository is
[Aquaticat/alacritty-terminal-erase-in-line-at-a-pending-wrap-reproduction][repro-repo],
created private on 2026-12-21T21:35:56Z.
Its workflow pins Rust 1.100.1,
pins `alacritty_terminal` to `=0.26.0` in `Cargo.toml` and `Cargo.lock`,
verifies the crates.io crate checksum,
runs a passing control test,
and then runs the asserting test.
Two runs,
[50904982668][repro-run1] (push) and [50905155033][repro-run2] (workflow_dispatch),
both failed on the step `Assert erase-in-line at a pending wrap lets X replace the last cell`,
with `left: "123456789012345678901234"` and `right: "12345678901234567890123X"`;
the setup,
checkout,
checksum,
fetch,
and control steps succeeded in both runs.
The coordinating session read every file,
commit and run on 2026-12-21.
Its README section `Not filed upstream` (commit `eed8abe33db`) says nothing was filed with Alacritty
and none can be filed from this work,
quoting Alacritty's `CONTRIBUTING.md` section `LLM/"AI" Contributions`
and naming pull request #6624 as the upstream choice it shows the other half of.
The repository is public since 2026-12-21T16:52:16-05:00,
at the owner's word:
"Make the repo public anyway and state in the public README we can't file it upstream."

### Minimal fix prototype

A single-hunk change in `alacritty_terminal/src/term/mod.rs` clears the pending wrap
while keeping the early return and the last cell.
Because the diff is one hunk of under 20 lines including context,
it is embedded here and no separate `.patch` file is kept:

```diff
diff --git a/alacritty_terminal/src/term/mod.rs b/alacritty_terminal/src/term/mod.rs
index 8eb6797..38afc80 100644
--- a/alacritty_terminal/src/term/mod.rs
+++ b/alacritty_terminal/src/term/mod.rs
@@ -1640,7 +1640,10 @@ impl<T: EventListener> Handler for Term<T> {
         let point = cursor.point;

         let (left, right) = match mode {
-            ansi::LineClearMode::Right if cursor.input_needs_wrap => return,
+            ansi::LineClearMode::Right if cursor.input_needs_wrap => {
+                self.grid.cursor.input_needs_wrap = false;
+                return;
+            }
             ansi::LineClearMode::Right => (point.column, Column(self.columns())),
             ansi::LineClearMode::Left => (Column(0), point.column + 1),
             ansi::LineClearMode::All => (Column(0), Column(self.columns())),
```

## Verified workarounds

### Erase the row before writing its text

The repository's worker uses the existing workaround from commit `295c9bffe52`
(2026-12-21T15:40:15-05:00),
released in async-prompt `0.1.0-alpha.8`.
It writes carriage return,
`\x1b[K`,
then the row's text at `package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:401-438`,
so no erase runs while the cursor stands on a full-width row's last column:

```rust
// package/async-prompt/cli/src/running_a_prompt_worker/painting_the_reserved_rows.rs:406-424
bytes.push(b'\r');
// What:
// `bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes())` appends CSI K before the row's text.
// Why:
// Erasing while the cursor stands at column zero leaves no old tail behind,
// unlike erasing after a full-width row leaves the cursor on the last column with a wrap pending.
bytes.extend_from_slice(ERASE_TO_END_OF_ROW.as_bytes());
if let Some(row) = rows_above_prompt.get(index) {
    append_terminal_row(row, &mut bytes);
}
```

The OdyTTY note's section [Minimal fix prototype for OdyTTY][odytty-minimal-fix]
records the related proof that erasing before writing keeps a full-width row intact on tag `v0.17.5`.

The old trailing erase ran after the row's text,
and styled spans end with a reset at
`package/async-prompt/cli/src/rendering_the_prompt/styles_of_text_and_colours.rs:607-615`:

```rust
// package/async-prompt/cli/src/rendering_the_prompt/styles_of_text_and_colours.rs:607-615
Some(prefix) => {
    let mut painted: String = String::new();
    painted.push_str(&prefix);
    painted.push_str(text);
    painted.push_str("\x1b[0m");
    return painted;
}
```

Tradeoffs:

- The leading erase uses the pen active before the row,
  while the old trailing erase took the reset background after styled text;
  a short row's tail now takes the active background before the row.
- The workaround avoids erasing after a full-width row in this worker;
  it does not change `alacritty_terminal` or OdyTTY for any other program.
  A screen test that reads through `alacritty_terminal` still cannot show OdyTTY's lost last column.
- The worker relies on each painted row fitting one physical row;
  a row wider than the window would wrap before the leading erase of the next row.

### Carry the prototype fix in a patched dependency

For a consumer that needs `alacritty_terminal` 0.26.0 to clear the pending wrap,
a fork of `alacritty/alacritty` with the inline diff from section `Minimal fix prototype`
can be selected with Cargo's `[patch.crates-io]` mechanism.
The prototype test and upstream tests in section `Verification` were run against that diff.

Tradeoffs:

- The last cell is still kept at the bare erase,
  because the early return remains and only the flag is cleared.
  The next printable overwrites that cell,
  as DEC STD 070 resets the flag and lets the next character start there,
  but the cell is not blanked by `CSI K` itself.
- The existing `erase_in_line` reference test fails unless its grid is updated,
  because upstream's committed recording expects the wrapped placement.
- The crate version still reads 0.26.0 unless the fork bumps it,
  and a consumer takes on carrying a fork until upstream changes `clear_line`.

## What does not work

- **Expecting `alacritty_terminal` screen tests to show OdyTTY's lost last column.**
  The crate's early return leaves the full row intact for the alpha.7 sequence,
  so a screen test using it cannot see the lost digit OdyTTY showed.
- **Clearing the pending wrap in OdyTTY alone.**
  The OdyTTY note's section [What does not work][odytty-what-does-not-work]
  shows why clearing `pending_wrap` alone still blanks the last cell in OdyTTY.
- **Changing `CSI K` at a pending wrap to erase the last cell without clearing the flag.**
  OdyTTY's failing test in [odytty-doc][] still sees the next character wrap to the next row.
  Upstream also deliberately chose the opposite cell behavior in PR #6624.
- **Relying on `damage_cursor_movements` or the committed `erase_in_line` reference test to catch this defect.**
  Both pass on unpatched 0.26.0;
  the reference test encodes the current wrapped placement.
- **Waiting for a newer release alone.**
  The early return is present in the latest release 0.26.0 and still in `master` at `407c3980`;
  no open pull request changes `clear_line`,
  `LineClearMode`,
  or `input_needs_wrap`.

## Upstream filing decision

`.out-of-scope/` was checked on 2026-12-21 before the filing decision:
`rg --ignore-case 'alacritty|erase|wrap|pending' .out-of-scope/` exited 1 with no output.
No exemption matches,
so the duplicate search and the six-constraint check apply.

### Duplicate and work-in-progress search

Run on 2026-12-21 against `alacritty/alacritty` at default branch commit `407c3980a89f5e938d0bc3facfa2222fe0af2a79`.

- `gh search issues --repo alacritty/alacritty --state open --state closed`
  for `erase in line`,
  `input_needs_wrap`,
  `clear_line`,
  `pending wrap`,
  `wrapline flag`,
  `CSI K`,
  `last column`,
  `DECAWM`,
  `LineClearMode`,
  `erase`,
  `clear line`,
  `erase line`,
  `wrapline`,
  `last col`,
  `last character`,
  `erase last`,
  `erase in line last column`,
  and `pending wrap`.
  The hits that touched this area were issue #6159
  (`Erase in Line ANSI code (\e[K) deletes the character that precedes it`,
  closed 2023-01-15),
  issue #5397 (`Grep match ending in last column losing a character`,
  closed 2021-08-17),
  and issue #6513 (`ANSI reset in last column renders next glyph as space`,
  closed 2022-11-19).
  None reports the pending wrap staying set after a right erase as a separate open defect;
  #6159 is the issue that resulted in the current deliberate behavior.
- `gh search prs --repo alacritty/alacritty --state open --state closed`
  for the same terms returned pull request #6624 (merged 2023-01-15),
  pull request #3854 (`Clear selection on clear line/screen escapes`,
  merged 2020-06-26),
  and unrelated hits.
  No pull request proposes clearing `input_needs_wrap` in `clear_line`.
- `gh pr list --repo alacritty/alacritty --state open --limit 100` listed open pull requests.
  The open pull requests touching `alacritty_terminal/src/term/mod.rs` are #8961,
  #4763 and #9084;
  their file patches contain no change to `clear_line`,
  `LineClearMode` or `input_needs_wrap`.
  Draft pull requests in that list are #9086,
  #8961,
  #8617,
  #8155,
  #7244,
  #6954 and #5863;
  none names erase or wrap behavior.
- `gh api repos/alacritty/alacritty/branches --paginate --jq '.[].name'` filtered with
  `rg -i 'erase|wrap|clear|pending|last.col|6159|6624|line'` matched only `underline-strikethrough`,
  which is unrelated.
  The ten newest forks listed by the forks API were checked for branch names matching
  `erase|wrap|clear|pending|last.col|6159|6624`;
  none matched.
  Forks beyond the ten newest were not checked.
- Comments on #6159,
  #5397 and #6513 were read;
  none claims work on clearing the flag,
  and all three issues are closed with no assignees.
- `gh api 'repos/alacritty/alacritty/commits?path=alacritty_terminal/src/term/mod.rs&per_page=10'`
  shows the latest commit on the path is `3eb15387` on 2026-12-10
  (`Fix CSI 1 J (erase above) off-by-one error`);
  there is no recent maintainer churn on `clear_line`.

No existing duplicate thread asks for this fix,
so a new-issue draft is kept.
There is nothing to add as a comment to an existing thread.

### The six constraints

1.  **Is it really upstream's fault?**
    Yes for the pending wrap remaining set after a right erase.
    DEC STD 070 D.6.1 says ERASE IN LINE resets the Last Column Flag,
    and xterm's `ClearRight` calls `ResetWrap` ([the reference behaviour][odytty-reference]).
    `alacritty_terminal` 0.26.0 returns before touching the flag.
    The last cell staying present is a deliberate deviation from DEC STD 070 and xterm made in PR #6624 to match Kitty;
    this report does not ask upstream to change that part.
2.  **Can upstream fix it?**
    Yes.
    One assignment in the existing `clear_line` right-erase arm clears `input_needs_wrap`
    while keeping the early return and the last cell.
    The prototype builds,
    passes the new tests,
    and passes the targeted existing tests
    after updating the one committed reference grid.
    This is not an architectural limitation.
3.  **Are they supporting this use case?**
    Yes with a soft caveat.
    Alacritty is a terminal emulator with an ANSI parser and reference tests for sequences such as `erase_in_line`;
    `CONTRIBUTING.md` asks for bug reports and tests for changed terminal behavior.
    The caveat is that the committed `erase_in_line` reference test pins the current wrapped placement.
4.  **Would the repo welcome our contribution?**
    No.
    At default branch commit `407c3980`,
    `CONTRIBUTING.md:161-165` says:
    "Contributions **must not** include content generated by large language models
    or other probabilistic tools,
    including but not limited to Copilot or ChatGPT.
    This policy covers code,
    documentation,
    pull requests,
    issues,
    comments,
    and any other contributions to the Alacritty project" ([`CONTRIBUTING.md:161-165`][alacritty-contributing-llm]).
    The policy was added to `master` by commit [`99459c91`][alacritty-commit-99459c91] on 2026-03-21;
    the 0.26.0 tag's copy lacks it.
    The current pull request template requires the unchecked box
    `- [ ] No LLMs were used for the creation of this patch`
    ([`.github/pull_request_template.md:1`][alacritty-pr-template]).
    An agent-written issue or patch cannot truthfully satisfy this policy,
    and a human filing this agent-written draft would also carry language-model-generated content.
5.  **Will they likely fix it?**
    Unlikely or leaning no for the flag change unless argued as a narrow correction.
    The maintainers deliberately made the current early return in issue #6159 and PR #6624,
    choosing Kitty's behavior in which `\e[0K` is ignored at the last column and the wrapline flag stays set.
    That is a stated decision and a pinned reference test,
    not an oversight.
    No maintainer has declined a later request for this exact flag change,
    and no documented won't-fix entry was found;
    the finding is a deliberate merged choice rather than an open issue.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes.
    The diff in section `Minimal fix prototype` changes one existing arm in `clear_line`.
    The new test fails before the patch and passes after it;
    `damage_cursor_movements` passes;
    `erase_in_line` passes after its reference grid is updated to the new behavior.
    The full upstream suite was not run.

The six-constraint gate fails because constraint 4 fails.
The draft in section `Draft issue` is kept as the audit record and is marked do not file as-is.

### Risk to the poster

Filing would put the poster's GitHub account on a public tracker.
A search of the repository at commit `407c3980` on 2026-12-21 found no `VOUCHED` or blocklist file,
no trust-list workflow,
and no workflow triggered by issues or issue comments:
`git ls-files | rg -i 'vouch|blocklist|deny|trust'` exited 1 with no output.
`.github/workflows/ci.yml` triggers on `push` and `pull_request`,
and `.github/workflows/release.yml` triggers on version tags;
no triage bot,
labeler or stale closer was found.
Absence from this checkout does not prove absence from a live service,
so the filer should check the live repository on the day of posting.
More directly,
the default branch's `CONTRIBUTING.md:161-165` bans language-model-generated content in issues,
comments and code,
and the pull request template requires the box `No LLMs were used for the creation of this patch`.
A maintainer can judge an agent-written report to violate that policy and react badly;
the poster's account carries that risk,
and trust or denouncement effects can follow it to other projects.
This report makes no recommendation to file:
constraint 4 fails,
the draft is not fileable as-is,
and a filing that includes this draft would violate upstream's stated policy.
Filing is the poster's decision.

### Readiness check before anyone files

Checked on 2026-12-21 against latest release `v0.17.0`
(`alacritty_terminal` 0.26.0,
commit `94e7c887`) and default branch commit `407c3980a89f5e938d0bc3facfa2222fe0af2a79`:

1.  Latest release and other lines:
    `gh api repos/alacritty/alacritty/releases` shows `v0.17.0` published 2026-04-06T19:24:18Z,
    with `v0.16.1` and older releases behind it.
    crates.io shows `alacritty_terminal` 0.26.0 published 2026-04-06T19:22:47Z as the newest version.
    The probe and reproduction ran on 0.26.0;
    `master` has the same early return at line 1643.
    The older `v0.16` branch's `alacritty_terminal` 0.25.1 has the same early-return line at line 1643
    ([`alacritty_terminal/src/term/mod.rs:1643`][alacritty-clear-0.25.1]),
    read from source only and not run.
    Older release branches were not run;
    `CONTRIBUTING.md` names no other maintained line.
2.  Prior art:
    issues #6159,
    #5397 and #6513 and pull request #6624 were read in full.
    The maintainers' stated reason for the current behavior is PR #6624 and the #6159 comments:
    they chose to preserve the last column and ignore the right erase at a pending wrap,
    and they also left the wrapline flag set.
    This is a documented decision,
    so the draft frames the request as narrowing it to clearing only the pending wrap,
    not as fixing an oversight.
3.  Fit the target's intake:
    at commit `407c3980`,
    `.github` has `.github/pull_request_template.md` and workflows
    but no issue template or issue forms;
    `CONTRIBUTING.md` asks for bug reports in the issue tracker,
    exact regression commits when known,
    tests for terminal changes,
    changelog entries for notable `alacritty_terminal` changes,
    and pull requests for patches.
    The pull request template requires `- [ ] No LLMs were used for the creation of this patch`
    ([alacritty-pr-template][]);
    no issue field requires a value only the poster can answer
    for this source-level reproduction.
    The policy in `CONTRIBUTING.md:161-165` forbids the agent-written draft and patch;
    that blocker cannot be cleared by this run.
4.  Automation:
    `.github/workflows/ci.yml` triggers on `push` and `pull_request`,
    `.github/workflows/release.yml` triggers on version tags,
    and `upload_asset.sh` is a helper script;
    no workflow or bot acts on issues or issue comments,
    and no auto-labeler,
    auto-close or trust-list check was found.
5.  Duplicate,
    work-in-progress and trust-system searches:
    the queries and results are recorded in section `Duplicate and work-in-progress search`
    and section `Risk to the poster` on 2026-12-21;
    the cited code exists on the default branch at `407c3980`.
6.  Draft reproduction run:
    the test commands in section `Draft issue` were run as written in the reproduction-repository working tree
    on 2026-12-21 with Rust 1.100.1:
    the control passed and the asserting test failed with
    `left: "123456789012345678901234"` and `right: "12345678901234567890123X"`.
    The two clean-runner workflow runs recorded in section `Reproduction repository` gave the same result.
7.  Runnable reproduction repository:
    [Aquaticat/alacritty-terminal-erase-in-line-at-a-pending-wrap-reproduction][repro-repo]
    was created private in `Aquaticat`'s account on 2026-12-21T21:35:56Z,
    with commit `b0c06c74f86a67ee28008f24f41902b828fada99` and commit `7d1406cb43b87c38322eda5c78f9500744bbd06b`,
    both authored as `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`.
    It contains only the reproduction files,
    no local path,
    no token,
    no account name beyond the poster's,
    and the README names the report it supports.
    The first push run `50904822677` failed before a job because a workflow step name contained an unquoted colon;
    it is not counted.
    Runs [50904982668][repro-run1] and [50905155033][repro-run2] failed on the asserting step,
    with all setup and control steps green.
    The coordinating session read every file,
    commit and run on 2026-12-21,
    added the README section `Not filed upstream` (commit `eed8abe33db`),
    and made the repository public at 2026-12-21T16:52:16-05:00,
    at the owner's word.
8.  Verdict:
    not ready to recommend filing because constraint 4 fails:
    Alacritty's default branch explicitly bans language-model-generated issues,
    comments and code,
    and the pull request template requires a human-only checkbox this agent cannot truthfully tick.
    Everything else the agent can check was run and recorded:
    the reproduction works on a clean runner,
    the prototype is verified,
    the duplicate and work-in-progress searches were done,
    and the risk to the poster is stated.
    No issue,
    pull request or comment was posted anywhere.

### Draft issue

The draft is kept as the audit record.
It is marked **do not file as-is** because constraint 4 fails.

~~~markdown
Title: erase-in-line right at a pending wrap keeps the pending wrap in alacritty_terminal 0.26.0
Labels: B - bug

## Problem

With DECAWM set,
printing into the last column sets `alacritty_terminal`'s `input_needs_wrap` pending-wrap flag.
A following `CSI K` (erase in line, default parameter 0) should reset that flag.
DEC STD 070 D.6.1 lists ERASE IN LINE among the controls that reset the last column flag
([DEC STD 070](https://archive.org/stream/bitsavers_decstandar0VideoSystemsReferenceManualDec91_74264381/EL-SM070-00_DEC_STD_070_Video_Systems_Reference_Manual_Dec91_djvu.txt#:~:text=The%20Last%20Column%20Flag%20should%20also%20be%20reset)),
and its EL page says parameter 0 erases from the Active Column through the end of the line inclusive
([DEC EL](https://archive.org/stream/bitsavers_decstandar0VideoSystemsReferenceManualDec91_74264381/EL-SM070-00_DEC_STD_070_Video_Systems_Reference_Manual_Dec91_djvu.txt#:~:text=affect%20character%20positions%20from%20the%20Active%20Column%20to%20the%20end%20of)).
xterm's `ClearRight` clears from `cur_col` and calls `ResetWrap`
([xterm util.c](https://github.com/ThomasDickey/xterm-snapshots/blob/fe8ad111b0c8da7193a055341890a4703d49cd2f/util.c#L2276-L2320)),
and its VT510 EL entry says "From the cursor through the end of the line"
([VT510 EL](https://vt100.net/docs/vt510-rm/EL.html#:~:text=From%20the%20cursor%20through%20the%20end%20of%20the%20line)).

In `alacritty_terminal` 0.26.0,
`Term::clear_line` returns early for a right erase when `input_needs_wrap` is set
([`src/term/mod.rs:1635-1658`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1635-L1658)).
It keeps the last cell as intended by PR #6624
([PR #6624](https://github.com/alacritty/alacritty/pull/6624), closing issue #6159),
but it also keeps the pending wrap,
so the next printable character wraps to the next row instead of starting at the last column.

The print that sets the flag is at
[`src/term/mod.rs:1133-1137`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1133-L1137),
and `input` consumes the flag at
[`src/term/mod.rs:1088-1090`](https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1088-L1090).
The same early return is still on current `master` at
[`src/term/mod.rs:1635-1658`](https://github.com/alacritty/alacritty/blob/407c3980a89f5e938d0bc3facfa2222fe0af2a79/alacritty_terminal/src/term/mod.rs#L1635-L1658).
The maintainers stated the intent in
[`5a3280e8`](https://github.com/alacritty/alacritty/commit/5a3280e8e0184c94e7a3f0a89676090d0694408d)
and in the issue comments
[j4james on the DEC flag](https://github.com/alacritty/alacritty/issues/6159#issuecomment-1168011167)
and
[chrisduerr on Kitty's behavior](https://github.com/alacritty/alacritty/issues/6159#issuecomment-1383268488).
This report asks only to clear the pending wrap while keeping the existing last-cell preservation.

## Reproduction steps

Create a crate with `alacritty_terminal = "=0.26.0"` and save the following as
`tests/erase_in_line_at_a_pending_wrap.rs`:

```rust
// tests/erase_in_line_at_a_pending_wrap.rs
// Reproduction probe for erase-in-line right at a pending wrap after a full-width row.

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

struct Listener;

impl EventListener for Listener {
    fn send_event(&self, _event: Event) {}
}

fn advance(bytes: &[u8]) -> Term<Listener> {
    let size = TermSize::new(24, 3);
    let mut term: Term<Listener> = Term::new(Config::default(), &size, Listener);
    let mut processor: Processor = Processor::new();
    processor.advance(&mut term, bytes);
    term
}

fn row_text(term: &Term<Listener>, line: usize, columns: usize) -> String {
    let grid = term.grid();
    (0..columns)
        .map(|column| grid[Line(line as i32)][Column(column)].c)
        .collect()
}

#[test]
fn control_short_row_then_erase_then_print_stays_on_row() {
    let term = advance(b"12345678901234567890123\x1b[KX");
    assert_eq!(row_text(&term, 0, 24), "12345678901234567890123X");
    assert_eq!(row_text(&term, 1, 24), "                        ");
}

#[test]
fn erase_in_line_at_a_pending_wrap_lets_x_replace_the_last_cell() {
    let term = advance(b"123456789012345678901234\x1b[KX");
    assert_eq!(row_text(&term, 0, 24), "12345678901234567890123X");
    assert_eq!(row_text(&term, 1, 24), "                        ");
    assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(23)));
}
```

Run:

```sh
cargo test --locked --offline --test erase_in_line_at_a_pending_wrap control_short_row_then_erase_then_print_stays_on_row -- --nocapture
cargo test --locked --offline --test erase_in_line_at_a_pending_wrap erase_in_line_at_a_pending_wrap_lets_x_replace_the_last_cell -- --nocapture
```

The control passes.
The asserting test fails on 0.26.0:

```text
assertion `left == right` failed: after a full-width row and CSI K, X should replace the last cell on row 0
  left: "123456789012345678901234"
 right: "12345678901234567890123X"
```

The complete reproduction repository, pinned to `alacritty_terminal` 0.26.0 and Rust 1.100.1,
is at https://github.com/Aquaticat/alacritty-terminal-erase-in-line-at-a-pending-wrap-reproduction .

## Suggested fix

In [`alacritty_terminal/src/term/mod.rs:1642-1647`](https://github.com/alacritty/alacritty/blob/407c3980a89f5e938d0bc3facfa2222fe0af2a79/alacritty_terminal/src/term/mod.rs#L1642-L1647),
clear the pending wrap in the existing `LineClearMode::Right` early-return arm:

```diff
-            ansi::LineClearMode::Right if cursor.input_needs_wrap => return,
+            ansi::LineClearMode::Right if cursor.input_needs_wrap => {
+                self.grid.cursor.input_needs_wrap = false;
+                return;
+            }
```

This keeps the existing last-cell preservation and makes the next printable character start at the last column.
The prototype passes the new test and `damage_cursor_movements`;
the existing `erase_in_line` reference grid needs updating to the new placement.
~~~

[odytty-doc]: odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md
[odytty-reference]: odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md#the-reference-behaviour
[odytty-probe]: odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md#alacritty_terminal-0260-probe
[odytty-minimal-fix]: odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md#minimal-fix-prototype-for-odytty
[odytty-what-does-not-work]: odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md#what-does-not-work
[alacritty-input-tag]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1133-L1137
[alacritty-cursor-doc]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/grid/mod.rs#L44-L52
[alacritty-clear-tag]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1635-L1658
[alacritty-wrap-handling]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/term/mod.rs#L1088-L1090
[alacritty-clear-master]: https://github.com/alacritty/alacritty/blob/407c3980a89f5e938d0bc3facfa2222fe0af2a79/alacritty_terminal/src/term/mod.rs#L1635-L1658
[alacritty-clear-0.25.1]: https://github.com/alacritty/alacritty/blob/12082407d9cb3384a2bd83c578e556ec3faa2c4d/alacritty_terminal/src/term/mod.rs#L1643
[alacritty-window-context]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty/src/window_context.rs#L193
[alacritty-event-loop]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/event_loop.rs#L154
[alacritty-commit-5a3280]: https://github.com/alacritty/alacritty/commit/5a3280e8e0184c94e7a3f0a89676090d0694408d
[alacritty-pr-6624]: https://github.com/alacritty/alacritty/pull/6624
[alacritty-issue-6159]: https://github.com/alacritty/alacritty/issues/6159
[alacritty-comment-standard]: https://github.com/alacritty/alacritty/issues/6159#issuecomment-1168011167
[alacritty-comment-kitty]: https://github.com/alacritty/alacritty/issues/6159#issuecomment-1383268488
[alacritty-issue-5397]: https://github.com/alacritty/alacritty/issues/5397
[alacritty-issue-6513]: https://github.com/alacritty/alacritty/issues/6513
[alacritty-contributing-llm]: https://github.com/alacritty/alacritty/blob/407c3980a89f5e938d0bc3facfa2222fe0af2a79/CONTRIBUTING.md?plain=1#L161-L165
[alacritty-pr-template]: https://github.com/alacritty/alacritty/blob/407c3980a89f5e938d0bc3facfa2222fe0af2a79/.github/pull_request_template.md?plain=1#L1
[alacritty-commit-99459c91]: https://github.com/alacritty/alacritty/commit/99459c91
[repro-repo]: https://github.com/Aquaticat/alacritty-terminal-erase-in-line-at-a-pending-wrap-reproduction
[repro-run1]: https://github.com/Aquaticat/alacritty-terminal-erase-in-line-at-a-pending-wrap-reproduction/actions/runs/50904982668
[repro-run2]: https://github.com/Aquaticat/alacritty-terminal-erase-in-line-at-a-pending-wrap-reproduction/actions/runs/50905155033
