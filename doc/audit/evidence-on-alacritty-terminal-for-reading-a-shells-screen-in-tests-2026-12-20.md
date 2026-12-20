# Reading a shell's screen in tests with `alacritty_terminal` (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
its targeted source evidence,
and the execution manifest written where the external execution gate would come next.
Each is an evidence record for the choosing-technology skill.
The file stops at targeted source evidence:
finalist validation,
scoring and recommendation are not done.
Only the project declares work complete (rule `SGO`).

Claims about `alacritty_terminal` behavior rest on the cloned source at tag `alacritty_terminal_v0.26.0`,
commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
or on GitHub and crates.io metadata named in each record.
No build,
test,
binary or script of the candidate was run,
no timing was taken,
and no stand-in is used.

## What was done, checked and left open

- Done:
  read [rules-every-pi-brief-carries.md][brief-rules],
  [choosing-technology][skill],
  [the planning record][planning],
  and [`package/before-enter/cli/Cargo.toml`][cargo-precedent];
  cloned [alacritty][upstream] at tag `alacritty_terminal_v0.26.0` into the scratch folder,
  plus its parser dependency `vte` at tag `v0.15.0`;
  read the crate manifest,
  licence,
  changelog,
  source,
  tests,
  CI workflows and contribution guide;
  read the crates.io metadata and checksums of the reachable dependencies;
  downloaded the direct dependency tarballs to inspect their manifests,
  build scripts and native sources;
  sampled GitHub issues,
  pull requests,
  commits and releases with `gh`;
  wrote the execution manifest in section `Execution manifest (not run)`.
- Checked:
  every cited path and line range was read in the clone at the recorded commit;
  each required sequence was traced from the `vte` parser through `Term` to the grid;
  the licence,
  dependency,
  provenance,
  tests,
  CI,
  maintenance,
  Windows and Linux readings were checked against source or GitHub records;
  no candidate code was compiled,
  linked,
  executed or timed.
- Left open:
  no candidate execution or measurement;
  the execution manifest is written and not run;
  finalist validation,
  scoring and recommendation are not done;
  the PGP signatures on the tags were read but not verified;
  no Linux or Windows build or test was run here;
  GitHub samples cover the named window and endpoints only;
  no second reviewer checked this file.
- Who checked:
  this Pi run wrote and checked this file.
  No second reviewer or independent check ran.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and exact version:
  `alacritty_terminal` 0.26.0,
  crate repository `https://github.com/alacritty/alacritty`,
  tag `alacritty_terminal_v0.26.0`,
  annotated tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  tagger date 2026-04-06T19:20:49Z,
  pointing at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  committed 2026-04-06T19:19:11Z,
  subject `Alacritty version 0.17.0`.
  The application tag `v0.17.0` points at the same commit
  through tag object `dc946285396bd3e251b6942af7e9961b74f76bee`.
  The crates.io artifact `alacritty_terminal` 0.26.0 was published 2026-04-06T19:22:47Z with SHA-256 checksum
  `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
  Both annotated tag objects carry PGP signature blocks that this run did not verify.
  The crate manifest declares `license = "Apache-2.0"`,
  workspace edition 2024 and `rust-version = "1.85.0"`.
  The candidate use is a development dependency of the Rust crate `package/async-prompt/cli`,
  used in tests to feed a shell session's output to the emulator and read the screen.
  The crate describes itself as `Library for writing terminal emulators`.
- Clone location used for inspection:
  `~/temp/agent/pi-vet-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/alacritty-terminal-0.26`,
  with its parser dependency `vte` 0.15.0 at
  `~/temp/agent/pi-vet-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/vte`.
  These are process records of where read-only inspection ran,
  not source references.
  Source references name the upstream repository path and commit;
  dependency tarballs are named by crates.io checksum and scratch path.
- Discovery source:
  [the planning record][planning],
  sections `How it is tested` and `How it is built`,
  plus the task's candidate list;
  repository precedent in [`package/before-enter/cli/Cargo.toml`][cargo-precedent],
  which already uses `portable-pty` from the `wezterm` repository,
  and the repository Rust catalog's `unicode-width` entry;
  general knowledge of terminal emulator libraries.
  No broad discovery or registry enumeration was run,
  so the skill's check-in before broad discovery does not apply.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native boundary
  (platform FFI crates and Linux syscall code in dependencies);
  multi-platform claim
  (Linux x86-64 and Windows x86-64);
  incumbent dependency replacement:
  not applicable,
  since no terminal emulator library is in use yet;
  managed service or SaaS,
  high-trust credential or agent boundary,
  and sensitive-data overlays:
  not applicable to a test-only parser of shell output.
- Environment:
  Linux x86-64 CachyOS host;
  source reads ran on the host without a container or VM;
  GitHub metadata was read with `gh`;
  crates.io metadata and dependency tarballs were read with `curl`;
  access date 2026-12-20.
- Container or VM image and digest for source checks:
  not applicable;
  no container or VM was started.
  The planned image and ceilings for a future execution are in section `Execution manifest (not run)`.
- Environment boundaries for source checks:
  read-only file reads and HTTP GET requests to GitHub and crates.io;
  no candidate build,
  test,
  binary or script was run;
  source clones used plain `git` through `gh repo clone`;
  no write went to GitHub or any other service;
  no credentials were read or printed.
- Exit status and elapsed time:
  source,
  metadata and archive read commands exited 0;
  no candidate command was run or timed;
  no timing measurement was taken.
- Score fields:
  not applicable.
  This file scores nothing:
  no criterion,
  weight,
  rating,
  confidence,
  score effect or sensitivity range applies.

## Candidate ledger row

### Reading a shell's screen in tests with `alacritty_terminal`

- Candidate:
  `alacritty_terminal` 0.26.0,
  tag `alacritty_terminal_v0.26.0`,
  annotated tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
  The repository's newest `alacritty_terminal` release tag at 2026-12-20 is `alacritty_terminal_v0.26.0`;
  crates.io `max_version` is 0.26.0.
- Discovery source:
  [the planning record][planning],
  sections `How it is tested` and `How it is built`;
  [the handover][handover],
  section `Runs still going`;
  repository precedent in [`package/before-enter/cli/Cargo.toml`][cargo-precedent];
  general knowledge.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native boundary;
  multi-platform claim.
- Screening result:
  no screening hard gate failed.
  Targeted source evidence is recorded in this file.
  No finalist validation or execution was run.
  No score is assigned and no recommendation is made.

## Screening hard-gate outcomes

Each item is a screening hard gate from the skill.
The evidence record named in each item carries the source citations.

- Category mismatch:
  **pass**.
  The crate is a terminal emulator library whose public `Term` and `Terminal`
  grid API accepts parsed output bytes and exposes rows,
  cursor and scrollback,
  which matches the test-only screen-reading use (E-01 to E-06).
- Hard-constraint failure:
  **pass with limits by source**.
  Required sequences have source paths:
  cursor save and restore through `ESC 7`,
  `ESC 8`,
  `CSI s` and `CSI u` (E-02);
  relative and absolute cursor moves (E-02);
  erase to end of line and end of screen (E-03);
  right-margin wrap and pending wrap (E-03);
  scrolling at the bottom row and scroll regions (E-03);
  window resize with reflow (E-04);
  wide and combining characters counted by `unicode-width` (E-05);
  bracketed paste mode and shell queries answered by events or ignored (E-06).
  Rows,
  cursor position and scrollback are readable through the public API (E-01).
  Limits recorded in E-13:
  `ED 1` is off by one on the second line in 0.26.0;
  columns fewer than 2 are not clamped;
  per-char width differs from `unicode-width` string width for emoji sequences;
  and the default `serde` feature has an open deserialization soundness issue.
  Linux x86-64 and Windows x86-64 are supported by source and CI,
  without a run here (E-12).
- Incompatible license or terms:
  **pass**.
  The crate manifest,
  README and crates.io metadata declare Apache-2.0.
  Apache-2.0 is compatible with the GPL version 3,
  and so with the repository's LGPL-3.0-or-later (E-07).
  Every reachable dependency's declared license is permissive and GPL-compatible (E-08).
- Required source unavailable:
  **pass**.
  The crate source,
  tests,
  recordings,
  CI workflows and licence are present at tag `alacritty_terminal_v0.26.0`;
  the manifest and checksum map crates.io 0.26.0 to that commit,
  and the `vte` parser dependency source is available at tag `v0.15.0` (E-01,
  E-09).
- High-trust code proprietary or uninspectable:
  **pass**.
  The candidate is inspectable Rust source with no proprietary component;
  its parser dependency is also inspectable Rust source (E-09,
  E-10).
- Native,
  Wasm or prebuilt provenance cannot be mapped to source:
  **pass with limits**.
  The crate itself is Rust source with no `build.rs`,
  no C or assembly files and no prebuilt artifact;
  tag,
  commit and crates.io checksum map the artifact to source.
  Platform binding dependencies contain native FFI and Linux syscall assembly,
  and all are pinned in `Cargo.lock` with crates.io checksums (E-09).
- Build provenance is unknown:
  **pass by source without a build**.
  No build was run and no artifact checksum of a built test binary exists.
  The tag,
  crates.io checksum,
  manifests,
  build scripts and lockfile pin the source inputs (E-08,
  E-09).
- Security boundary required by use cannot be established:
  **pass with limits**.
  The parsing path has no network,
  filesystem write,
  credential read or process execution;
  PTY spawning exists in a separate `tty` module and is not reached by `Term` parsing.
  The default `serde` feature has an open deserialization soundness issue,
  and recent panic crashes were fixed only on master after 0.26.0 (E-06,
  E-13).
- Reproducible validation has no inspectable path:
  **pass by source without a run**.
  Unit tests,
  recording tests and CI jobs are inspectable;
  the execution manifest is written in section `Execution manifest (not run)`.
  No candidate test or build was executed (E-10,
  section `Execution manifest (not run)`).
- Required platform or browser unsupported:
  **pass by source without a run**.
  The crate has Unix and Windows implementations behind `cfg`,
  Windows CI runs tests on `windows-latest`,
  and the release workflow tests Linux on `ubuntu-latest`;
  there is no browser surface (E-12).
  Push and pull-request CI has no Linux job,
  which is recorded as a limit.

## Targeted source evidence

### E-01 Public API for feeding bytes and reading rows, cursor and scrollback

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Claim and decision relevance:
  this settles how a Rust test feeds shell output bytes
  and reads each row's text,
  the cursor row and column,
  and scrollback from the public API.
  The crate exports `Term`,
  `Grid`,
  and its parser crate `vte`.
  A caller creates a `Term` from `Config` and any type implementing `Dimensions`,
  feeds bytes with `alacritty_terminal::vte::ansi::Processor::advance`,
  and reads the grid through `Term::grid`,
  `Term::renderable_content`,
  or `Term::bounds_to_string`.
- Gate and status:
  targeted source evidence for category fit and hard-constraint fit;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/lib.rs`,
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/grid/mod.rs`,
  `alacritty_terminal/src/grid/storage.rs`,
  `alacritty_terminal/src/term/cell.rs`,
  `alacritty_terminal/src/event.rs`,
  `alacritty_terminal/tests/ref.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  the crate's own integration test `tests/ref.rs` uses the same public path:
  it creates `Term::new` with a `TermSize` and `Config`,
  creates `ansi::Processor::new()`,
  calls `parser.advance(&mut terminal, &recording)`,
  then compares `terminal.grid()` cell by cell against a saved grid.
  `VoidListener` discards events;
  a test that needs query replies must implement `EventListener::send_event`.
  `TermSize` lives in `pub mod test` and is available in normal builds.
  Limits:
  `Term::new` and `Term::resize` call a `Dimensions` type directly without
  clamping to `MIN_COLUMNS` or `MIN_SCREEN_LINES`;
  callers must pass at least 2 columns and 1 line (E-13).
  `bounds_to_string` is public,
  while the single-line helper `line_to_string` is private;
  a row string is obtained with `bounds_to_string` or by reading cells.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `alacritty_terminal/src/lib.rs:7-20`:
    public modules and re-exports of `Grid`,
    `Term` and `vte`.
  - `alacritty_terminal/src/term/mod.rs:334-354` and `alacritty_terminal/src/term/mod.rs:356-366`:
    `Config` fields and `scrolling_history` default 10000.
  - `alacritty_terminal/src/term/mod.rs:410-445`:
    `Term::new` creates primary grid with history,
    alternate grid with zero history,
    default scroll region and default modes.
  - `alacritty_terminal/src/event.rs:103-110`:
    `EventListener` trait and `VoidListener`.
  - `alacritty_terminal/tests/ref.rs:110-137`:
    real test creates `Term`,
    advances an `ansi::Processor`,
    and compares the grid.
  - `alacritty_terminal/src/term/mod.rs:637-652`:
    `renderable_content` and `grid` accessors.
  - `alacritty_terminal/src/term/mod.rs:558-633`:
    `bounds_to_string` and `line_to_string` skip wide spacers,
    append zero-width characters from each cell,
    and append a newline for a line that does not end in `WRAPLINE`.
  - `alacritty_terminal/src/term/mod.rs:2363-2413`:
    `RenderableContent` exposes `display_iter`,
    `cursor`,
    `display_offset` and `mode`;
    `RenderableCursor::new` shifts a cursor on a wide spacer to the wide character.
  - `alacritty_terminal/src/grid/mod.rs:412-440`:
    `iter_from`,
    `display_iter` and `display_offset`.
  - `alacritty_terminal/src/grid/mod.rs:453-483` and `alacritty_terminal/src/grid/storage.rs:218-234`:
    indexing by `Line` and `Point`,
    with negative lines mapping into scrollback.
  - `alacritty_terminal/src/grid/mod.rs:485-536`:
    `Dimensions` trait and its `history_size`,
    `topmost_line`,
    `bottommost_line` helpers.
  - `alacritty_terminal/src/term/cell.rs:134-167`:
    `Cell` exposes `c`,
    `flags`,
    `extra` and `zerowidth()`.
  - `alacritty_terminal/src/term/mod.rs:2416-2448`:
    public `TermSize` implements `Dimensions`.
  Excerpts:
```text
# alacritty_terminal/src/lib.rs:7-20
pub mod event;
pub mod event_loop;
pub mod grid;
pub mod index;
pub mod selection;
pub mod sync;
pub mod term;
pub mod thread;
pub mod tty;
pub mod vi_mode;

pub use crate::grid::Grid;
pub use crate::term::Term;
pub use vte;
```
```text
# alacritty_terminal/tests/ref.rs:110-116
    let options =
        Config { scrolling_history: ref_config.history_size as usize, ..Default::default() };

    let mut terminal = Term::new(options, &size, Mock);
    let mut parser: ansi::Processor = ansi::Processor::new();

    parser.advance(&mut terminal, &recording);
```
```text
# alacritty_terminal/src/term/mod.rs:637-652
    pub fn renderable_content(&self) -> RenderableContent<'_>
    where
        T: EventListener,
    {
        RenderableContent::new(self)
    }

    /// Access to the raw grid data structure.
    pub fn grid(&self) -> &Grid<Cell> {
        &self.grid
    }

    /// Mutable access to the raw grid data structure.
    pub fn grid_mut(&mut self) -> &mut Grid<Cell> {
        &mut self.grid
    }
```
```text
# alacritty_terminal/src/grid/mod.rs:485-495
/// Grid dimensions.
pub trait Dimensions {
    /// Total number of lines in the buffer, this includes scrollback and visible lines.
    fn total_lines(&self) -> usize;

    /// Height of the viewport in lines.
    fn screen_lines(&self) -> usize;

    /// Width of the terminal in columns.
    fn columns(&self) -> usize;
```
- Command and environment:
  `nl -ba`,
  `sed` and `rg` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  A test creates `Term::new(config, &TermSize::new(columns, screen_lines), listener)`,
  creates one `alacritty_terminal::vte::ansi::Processor`,
  and calls `advance(&mut term, bytes)` for each output chunk.
  It reads each row through `term.grid()[Line(row)]` with `Column(col)` and `Cell::c` plus `Cell::zerowidth`,
  or through `term.bounds_to_string(start, end)`,
  which skips wide spacers and includes zero-width characters.
  It reads the cursor through `term.grid().cursor.point`,
  `term.grid().cursor.input_needs_wrap`,
  or `term.renderable_content().cursor`,
  with `Point` carrying a `Line` and a `Column`.
  It reads scrollback through `Grid::history_size`,
  negative `Line` indices such as `term.topmost_line()`,
  `term.scroll_display(Scroll::Top)`,
  and `term.renderable_content().display_iter`.
  A listener must be supplied to answer or record shell queries;
  `VoidListener` discards replies.
  Callers must keep at least 2 columns because the API does not clamp to `MIN_COLUMNS`.

### E-02 Cursor save and restore and cursor movement

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`;
  parser `vte` 0.15.0 at commit `3b3da71c34cc1256c7e20981cf03f8eb95e08ffc`.
- Claim and decision relevance:
  this settles whether cursor save and restore
  (`ESC 7`,
  `ESC 8`,
  `CSI s`,
  `CSI u`) and relative and absolute cursor moves are parsed and applied as the subject requires.
  The `vte` parser dispatches the sequences to `Handler` methods,
  and `Term` implements those methods against the grid cursor.
- Gate and status:
  targeted source evidence for hard-constraint fit;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/grid/mod.rs`;
  [vte source at v0.15.0][vte-tree],
  `src/ansi.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `vte` maps `ESC 7` and `CSI s` to `save_cursor_position`,
  and `ESC 8` and `CSI u` to `restore_cursor_position`;
  `CSI u` with an intermediate (`?`,
  `=`,
  `>`,
  `<`) goes to the kitty keyboard handler instead,
  so the bare sequence is the cursor restore.
  `Term` saves and restores the whole `Cursor` clone,
  which includes its point,
  character template,
  charsets and `input_needs_wrap`.
  Relative moves `CSI A`,
  `B`/`e`,
  `C`/`a`,
  `D` and `E`,
  `F`,
  absolute moves `CSI G`/`` ` ``,
  `CSI d`,
  and `CSI H`/`f` all reach `Term` handlers.
  `goto` clamps the line to the screen or origin scroll region,
  clamps the column to the last column,
  and clears pending wrap.
  `move_forward` clamps at the last column without wrapping;
  `move_backward` saturates at column 0;
  both clear pending wrap.
  Ref recordings `saved_cursor`,
  `saved_cursor_alt`,
  `vttest_cursor_movement_1`,
  `origin_goto` and `vttest_origin_mode_1` exercise these paths.
  Limit:
  saved cursor is per grid and `swap_alt` overwrites the primary saved cursor
  with the current primary cursor and resets the alternate grid,
  which matches its own recorded `saved_cursor_alt` fixture.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone paths and revisions in section `Shared evidence fields`.
  - `vte/src/ansi.rs:1813-1815`:
    `ESC 7` saves and `ESC 8` restores,
    with `ESC # 8` reserved for `decaln`.
  - `vte/src/ansi.rs:1737` and `vte/src/ansi.rs:1765`:
    bare `CSI s` saves and bare `CSI u` restores;
    lines 1746-1763 handle `CSI ? u` and `CSI =`,
    `>`,
    `<` keyboard sequences.
  - `alacritty_terminal/src/term/mod.rs:1619-1632`:
    `save_cursor_position` clones the cursor and `restore_cursor_position` restores the clone.
  - `vte/src/ansi.rs:1559-1596`:
    CSI move dispatch for `@`,
    `A`,
    `B`/`e`,
    `b`,
    `C`/`a`,
    `D`,
    `d`,
    `E`,
    `F`,
    `G`/`` ` ``,
    and `H`/`f`.
  - `alacritty_terminal/src/term/mod.rs:1156-1184`:
    `goto`,
    `goto_line` and `goto_col` clamp to the screen or origin region
    and clear `input_needs_wrap`.
  - `alacritty_terminal/src/term/mod.rs:1215-1254`:
    `move_up`,
    `move_down`,
    `move_forward` and `move_backward`.
  - `alacritty_terminal/src/term/mod.rs:1349-1362`:
    `move_down_and_cr` and `move_up_and_cr`.
  - `alacritty_terminal/src/term/mod.rs:714-735`:
    `swap_alt` copies the primary cursor into the inactive grid
    and resets the inactive region.
  Excerpts:
```text
# vte/src/ansi.rs:1813-1815
            (b'7', []) => self.handler.save_cursor_position(),
            (b'8', [b'#']) => self.handler.decaln(),
            (b'8', []) => self.handler.restore_cursor_position(),
```
```text
# vte/src/ansi.rs:1736-1738 and 1765
            ('S', []) => handler.scroll_up(next_param_or(1) as usize),
            ('s', []) => handler.save_cursor_position(),
            ('T', []) => handler.scroll_down(next_param_or(1) as usize),
            ('u', []) => handler.restore_cursor_position(),
```
```text
# alacritty_terminal/src/term/mod.rs:1618-1632
    #[inline]
    fn save_cursor_position(&mut self) {
        trace!("Saving cursor position");

        self.grid.saved_cursor = self.grid.cursor.clone();
    }

    #[inline]
    fn restore_cursor_position(&mut self) {
        trace!("Restoring cursor position");

        self.damage_cursor();
        self.grid.cursor = self.grid.saved_cursor.clone();
        self.damage_cursor();
    }
```
```text
# alacritty_terminal/src/term/mod.rs:1156-1172
    fn goto(&mut self, line: i32, col: usize) {
        let line = Line(line);
        let col = Column(col);

        trace!("Going to: line={line}, col={col}");
        let (y_offset, max_y) = if self.mode.contains(TermMode::ORIGIN) {
            (self.scroll_region.start, self.scroll_region.end - 1)
        } else {
            (Line(0), self.bottommost_line())
        };

        self.damage_cursor();
        self.grid.cursor.point.line = cmp::max(cmp::min(line + y_offset, max_y), Line(0));
        self.grid.cursor.point.column = cmp::min(col, self.last_column());
        self.damage_cursor();
        self.grid.cursor.input_needs_wrap = false;
    }
```
- Command and environment:
  `nl -ba`,
  `sed` and `rg` source reads in the clones;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  `ESC 7`,
  `ESC 8`,
  `CSI s` and `CSI u` save and restore the cursor state;
  relative moves `CSI A`,
  `B`/`e`,
  `C`/`a`,
  `D`,
  `E`,
  `F` and absolute moves `CSI G`/`` ` ``,
  `CSI d` and `CSI H`/`f` are handled by `Term`.
  Moves clamp to the grid or origin region,
  and column moves and `goto` clear pending wrap.
  Alternate-screen swapping replaces the primary saved cursor as shown by the `saved_cursor_alt` recording.

### E-03 Erase, line wrap, pending wrap and scrolling at the bottom row

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`;
  parser `vte` 0.15.0 at commit `3b3da71c34cc1256c7e20981cf03f8eb95e08ffc`.
- Claim and decision relevance:
  this settles erase to end of line and of screen,
  right-margin wrapping and the pending-wrap state,
  scrolling at the bottom row,
  and scroll regions,
  which the shell output in the planned tests uses.
- Gate and status:
  targeted source evidence for hard-constraint fit;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/grid/mod.rs`;
  [vte source at v0.15.0][vte-tree],
  `src/ansi.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `CSI K` modes 0,
  1 and 2 map to `clear_line` right,
  left and all;
  `CSI J` modes 0,
  1,
  2 and 3 map to `clear_screen` below,
  above,
  all and saved.
  `clear_line` fills cells with the current background,
  drops intersecting selections,
  and returns early for right-clear while `input_needs_wrap` is true.
  `clear_screen` mode Below clears the rest of the current line and the rows below,
  mode All clears the viewport in alternate screen or calls `clear_viewport` on primary,
  and mode Saved clears history.
  `clear_screen` mode Above has an off-by-one bug on the second line in 0.26.0
  (E-13).
  Pending wrap is the public `Cursor::input_needs_wrap` field:
  writing into the last column sets it instead of moving past the margin,
  and the next printable character calls `wrapline`.
  `wrapline` returns without wrapping when `LINE_WRAP` is unset,
  sets `WRAPLINE` on the last cell,
  moves to the next row or scrolls when at `scroll_region.end`,
  and clears pending wrap.
  `linefeed` scrolls up one when the next row reaches the scroll region end.
  The default scroll region is the full screen,
  and a bottom-row scroll with region starting at 0 pushes a line into history through `Grid::scroll_up`.
  Scroll regions set with `CSI r` are clamped to the screen and reset on resize.
  Ref recordings cover `erase_in_line`,
  `wrapline_alt_toggle`,
  `newline_with_cursor_beyond_scroll_region`,
  `scroll_in_region_up_preserves_history`,
  `vttest_scroll` and `vttest_tab_clear_set`.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone paths and revisions in section `Shared evidence fields`.
  - `vte/src/ansi.rs:1615-1641`:
    `CSI J` and `CSI K` mode mapping to `clear_screen` and `clear_line`.
  - `alacritty_terminal/src/term/mod.rs:1635-1657`:
    `clear_line` handles Right,
    Left and All,
    and returns early for Right while pending wrap.
  - `alacritty_terminal/src/term/mod.rs:1750-1818`:
    `clear_screen` handles Below,
    Above,
    All and Saved;
    line 1760 is the off-by-one condition for Above.
  - `alacritty_terminal/src/grid/mod.rs:44-52`:
    `input_needs_wrap` documents the pending-wrap state.
  - `alacritty_terminal/src/term/mod.rs:1062-1138`:
    printable input handles zero width,
    checks pending wrap,
    wraps wide characters,
    and sets pending wrap at the last column.
  - `alacritty_terminal/src/term/mod.rs:956-980`:
    `wrapline` sets `WRAPLINE`,
    linefeeds at the scroll region end,
    and clears pending wrap.
  - `alacritty_terminal/src/term/mod.rs:1421-1433`:
    `linefeed` scrolls at `scroll_region.end`.
  - `alacritty_terminal/src/term/mod.rs:1484-1494` and `alacritty_terminal/src/term/mod.rs:742-790`:
    `scroll_up`,
    `scroll_down` and relative scroll helpers.
  - `alacritty_terminal/src/grid/mod.rs:252-307`:
    `Grid::scroll_up` rotates the region and creates scrollback only when `region.start == 0`.
  - `alacritty_terminal/src/term/mod.rs:2155-2177`:
    `set_scrolling_region` validates and clamps the region and calls `goto(0, 0)`.
  Excerpts:
```text
# alacritty_terminal/src/term/mod.rs:1635-1647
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
```
```text
# alacritty_terminal/src/term/mod.rs:956-979
    fn wrapline(&mut self)
    where
        T: EventListener,
    {
        if !self.mode.contains(TermMode::LINE_WRAP) {
            return;
        }

        trace!("Wrapping input");

        self.grid.cursor_cell().flags.insert(Flags::WRAPLINE);

        if self.grid.cursor.point.line + 1 >= self.scroll_region.end {
            self.linefeed();
        } else {
            self.damage_cursor();
            self.grid.cursor.point.line += 1;
        }

        self.grid.cursor.point.column = Column(0);
        self.grid.cursor.input_needs_wrap = false;
        self.damage_cursor();
    }
```
```text
# alacritty_terminal/src/term/mod.rs:1421-1433
    #[inline]
    fn linefeed(&mut self) {
        trace!("Linefeed");
        let next = self.grid.cursor.point.line + 1;
        if next == self.scroll_region.end {
            self.scroll_up(1);
        } else if next < self.screen_lines() {
            self.damage_cursor();
            self.grid.cursor.point.line += 1;
            self.damage_cursor();
        }
    }
```
```text
# alacritty_terminal/src/grid/mod.rs:266-306
        // Update display offset when not pinned to active area.
        if self.display_offset != 0 {
            self.display_offset = min(self.display_offset + positions, self.max_scroll_limit);
        }

        // Only rotate the entire history if the active region starts at the top.
        if region.start == 0 {
            // Create scrollback for the new lines.
            self.increase_scroll_limit(positions);

            // Swap the lines fixed at the top to their target positions after rotation.
            // Since we've made sure that the rotation will never rotate away the entire region,
            // we know that the fixed lines before the rotation must already be
            // visible.
            for i in (0..region.start.0).rev().map(Line::from) {
                self.raw.swap(i, i + positions);
            }

            // Rotate the entire line buffer upward.
            self.raw.rotate(-(positions as isize));

            // Swap the fixed lines at the bottom back into position.
            let screen_lines = self.screen_lines() as i32;
            for i in (region.end.0..screen_lines).rev().map(Line::from) {
                self.raw.swap(i, i - positions);
            }
        } else {
            // Rotate lines without moving anything into history.
            for i in (region.start.0..region.end.0 - positions as i32).map(Line::from) {
                self.raw.swap(i, i + positions);
            }
        }

        // Ensure all new lines are fully cleared.
        for i in (region.end.0 - positions as i32..region.end.0).map(Line::from) {
            self.raw[i].reset(&self.cursor.template);
        }
```
- Command and environment:
  `nl -ba`,
  `sed` and `rg` source reads in the clones;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  Erase to end of line (`CSI K`,
  default 0) and erase to end of screen
  (`CSI J`,
  default 0) are handled and fill with the current background.
  Pending wrap is exposed as `input_needs_wrap`,
  wrapping writes `WRAPLINE`,
  and the next character wraps or scrolls at the bottom of the scroll region.
  A full-screen bottom-row scroll adds a line to scrollback through `Grid::scroll_up`.
  `clear_line` ignores right-clear while pending wrap,
  and `clear_screen` mode Above is off by one on the second line in 0.26.0;
  the fix is on master only (E-13).

### E-04 Window resize and grid reflow

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Claim and decision relevance:
  this settles how a test changes the terminal's window size
  and what happens to content,
  cursor and scrollback.
- Gate and status:
  targeted source evidence for hard-constraint fit;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/grid/resize.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `Term::resize` accepts any `Dimensions`,
  returns early on unchanged dimensions,
  adjusts the primary and inactive grids,
  invalidates selection and resizes tab stops on column change,
  clamps the vi cursor,
  resets the scroll region to the full screen,
  and resizes damage state.
  Reflow is passed only for the primary grid when the alternate screen is not active:
  `self.grid.resize(!is_alt, num_lines, num_cols)`.
  The alternate grid is resized with `reflow = false`.
  `Grid::resize` grows or shrinks lines,
  then columns;
  row reflow moves cells between wrapped rows,
  removes and inserts `WRAPLINE` flags,
  handles `LEADING_WIDE_CHAR_SPACER` around wide characters,
  and preserves or converts `input_needs_wrap`.
  Growing lines pulls lines back from scrollback and shrinks scroll limit;
  shrinking lines pushes content out of the window.
  Limit:
  dimensions fewer than 2 columns are not clamped by `Term::resize`;
  issue #9112 reports a hang when shrinking to one column with a wide character,
  and the tag has no clamp (E-13).
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `alacritty_terminal/src/term/mod.rs:655-705`:
    `Term::resize`.
  - `alacritty_terminal/src/grid/resize.rs:14-36`:
    `Grid::resize` dispatches line then column changes.
  - `alacritty_terminal/src/grid/resize.rs:43-98`:
    `grow_lines` pulls from history and `shrink_lines` scrolls content out.
  - `alacritty_terminal/src/grid/resize.rs:101-117` and `alacritty_terminal/src/grid/resize.rs:245-252`:
    column grow and shrink move the cursor outside the grid when pending wrap,
    then reflow rows.
  - `alacritty_terminal/src/grid/resize.rs:136-170` and `alacritty_terminal/src/grid/resize.rs:289-312`:
    wide-character spacers and reflow are handled on column resize.
  Excerpts:
```text
# alacritty_terminal/src/term/mod.rs:655-678
    pub fn resize<S: Dimensions>(&mut self, size: S) {
        let old_cols = self.columns();
        let old_lines = self.screen_lines();

        let num_cols = size.columns();
        let num_lines = size.screen_lines();

        if old_cols == num_cols && old_lines == num_lines {
            debug!("Term::resize dimensions unchanged");
            return;
        }

        debug!("New num_cols is {num_cols} and num_lines is {num_lines}");

        // Move vi mode cursor with the content.
        let history_size = self.history_size();
        let mut delta = num_lines as i32 - old_lines as i32;
        let min_delta = cmp::min(0, num_lines as i32 - self.grid.cursor.point.line.0 - 1);
        delta = cmp::min(cmp::max(delta, min_delta), history_size as i32);
        self.vi_mode_cursor.point.line += delta;

        let is_alt = self.mode.contains(TermMode::ALT_SCREEN);
        self.grid.resize(!is_alt, num_lines, num_cols);
        self.inactive_grid.resize(is_alt, num_lines, num_cols);
```
```text
# alacritty_terminal/src/grid/resize.rs:113-117
        // Remove the linewrap special case, by moving the cursor outside of the grid.
        if self.cursor.input_needs_wrap && reflow {
            self.cursor.input_needs_wrap = false;
            self.cursor.point.column += 1;
        }
```
```text
# alacritty_terminal/src/term/mod.rs:700-704
        // Reset scrolling region.
        self.scroll_region = Line(0)..Line(self.screen_lines() as i32);

        // Resize damage information.
        self.damage.resize(num_cols, num_lines);
```
- Command and environment:
  `nl -ba` and `sed` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  `Term::resize` changes the window size,
  reflows the primary grid and resets the scroll region,
  selection and tabs,
  while the alternate grid resizes without reflow.
  The API requires the caller to pass at least 2 columns;
  issue #9112 reports a panic or hang with one column,
  and the tag does not clamp the dimensions.

### E-05 Character width and wide or combining characters

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`;
  `unicode-width` 0.2.2 with crates.io checksum `b4ac048d71ede7ee76d585517add45da530660ef4390e49b098733c6e897f254`.
- Claim and decision relevance:
  this settles how the crate counts the width of a character
  and stores wide and combining characters,
  against the `unicode-width` crate's counts.
- Gate and status:
  targeted source evidence for hard-constraint fit;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/term/cell.rs`,
  `alacritty_terminal/Cargo.toml`;
  [unicode-width source 0.2.2][unicode-width-tree],
  `src/lib.rs` and `src/tables.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `Term` imports `unicode_width::UnicodeWidthChar` and computes `c.width()` for every printed character.
  A `None` result returns without writing,
  which skips control characters.
  A width of 0 attaches the character to the previous cell through `Cell::push_zerowidth`;
  if that cell is a `WIDE_CHAR_SPACER`,
  the column steps back to the wide character cell.
  A width of 1 writes one cell;
  a width of 2 writes a `WIDE_CHAR` cell and a following `WIDE_CHAR_SPACER` cell,
  or inserts a `LEADING_WIDE_CHAR_SPACER` and wraps when the glyph does not fit
  in the last column with `LINE_WRAP` set.
  A row read includes each cell's `zerowidth()` characters and skips wide spacers.
  Cargo resolves `unicode-width` 0.2.2.
  Limit:
  the crate calls `UnicodeWidthChar::width` per character,
  not `UnicodeWidthStr::width` on a string.
  In `unicode-width` 0.2.2 `single_char_width` consults the width table for one code point,
  while `str_width` folds `width_in_str` with `WidthInfo` for emoji and variation-selector sequences.
  Single wide characters and combining characters therefore match `unicode-width`'s per-character counts,
  while a context-sensitive sequence such as a ZWJ emoji is laid out by the
  sum of its per-character widths rather than by `UnicodeWidthStr::width`.
  Ref recordings `zerowidth` and `vttest_insert` cover zero-width and insertion cases.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone paths and revisions in section `Shared evidence fields`;
  dependency tarball path and checksum in section `Shared evidence fields`.
  - `alacritty_terminal/Cargo.toml:26`:
    `unicode-width = "0.2.0"`.
  - `Cargo.lock` package `unicode-width` 0.2.2:
    checksum `b4ac048d71ede7ee76d585517add45da530660ef4390e49b098733c6e897f254`.
  - `alacritty_terminal/src/term/mod.rs:14`:
    imports `UnicodeWidthChar`.
  - `alacritty_terminal/src/term/mod.rs:1062-1138`:
    input width handling for zero,
    one and two columns,
    wide spacers,
    wrapping and pending wrap.
  - `alacritty_terminal/src/term/cell.rs:155-167`:
    `zerowidth` accessor and `push_zerowidth`.
  - `alacritty_terminal/src/term/cell.rs:264-289`:
    `LineLength` ignores trailing spaces unless `WRAPLINE` is set,
    and counts zero-width content as occupied.
  - `alacritty_terminal/src/term/mod.rs:572-633`:
    `line_to_string` skips wide spacers and appends zero-width characters.
  - `unicode-width-0.2.2/src/tables.rs:224-240`:
    `single_char_width` consults `lookup_width(c)` for one code point.
  - `unicode-width-0.2.2/src/tables.rs:464-474`:
    `str_width` folds `width_in_str` with `WidthInfo` over the string.
  Excerpts:
```text
# alacritty_terminal/src/term/mod.rs:1062-1084
    fn input(&mut self, c: char) {
        // Number of cells the char will occupy.
        let width = match c.width() {
            Some(width) => width,
            None => return,
        };

        // Handle zero-width characters.
        if width == 0 {
            // Get previous column.
            let mut column = self.grid.cursor.point.column;
            if !self.grid.cursor.input_needs_wrap {
                column.0 = column.0.saturating_sub(1);
            }

            // Put zerowidth characters over first fullwidth character cell.
            let line = self.grid.cursor.point.line;
            if self.grid[line][column].flags.contains(Flags::WIDE_CHAR_SPACER) {
                column.0 = column.0.saturating_sub(1);
            }

            self.grid[line][column].push_zerowidth(c);
            return;
        }
```
```text
# alacritty_terminal/src/term/mod.rs:1104-1137
        if width == 1 {
            self.write_at_cursor(c);
        } else {
            if self.grid.cursor.point.column + 1 >= columns {
                if self.mode.contains(TermMode::LINE_WRAP) {
                    // Insert placeholder before wide char if glyph does not fit in this row.
                    self.grid.cursor.template.flags.insert(Flags::LEADING_WIDE_CHAR_SPACER);
                    self.write_at_cursor(' ');
                    self.grid.cursor.template.flags.remove(Flags::LEADING_WIDE_CHAR_SPACER);
                    self.wrapline();
                } else {
                    // Prevent out of bounds crash when linewrapping is disabled.
                    self.grid.cursor.input_needs_wrap = true;
                    return;
                }
            }

            // Write full width glyph to current cursor cell.
            self.grid.cursor.template.flags.insert(Flags::WIDE_CHAR);
            self.write_at_cursor(c);
            self.grid.cursor.template.flags.remove(Flags::WIDE_CHAR);

            // Write spacer to cell following the wide glyph.
            self.grid.cursor.point.column += 1;
            self.grid.cursor.template.flags.insert(Flags::WIDE_CHAR_SPACER);
            self.write_at_cursor(' ');
            self.grid.cursor.template.flags.remove(Flags::WIDE_CHAR_SPACER);
        }

        if self.grid.cursor.point.column + 1 < columns {
            self.grid.cursor.point.column += 1;
        } else {
            self.grid.cursor.input_needs_wrap = true;
        }
    }
```
```text
# alacritty_terminal/src/term/cell.rs:155-167
    /// Zerowidth characters stored in this cell.
    #[inline]
    pub fn zerowidth(&self) -> Option<&[char]> {
        self.extra.as_ref().map(|extra| extra.zerowidth.as_slice())
    }

    /// Write a new zerowidth character to this cell.
    #[inline]
    pub fn push_zerowidth(&mut self, character: char) {
        let extra = self.extra.get_or_insert(Default::default());
        Arc::make_mut(extra).zerowidth.push(character);
    }
```
```text
# unicode-width-0.2.2/src/tables.rs:224-240
pub fn single_char_width(c: char) -> Option<usize> {
    if c < '\u{7F}' {
        if c >= '\u{20}' {
            // U+0020 to U+007F (exclusive) are single-width ASCII codepoints
            Some(1)
        } else {
            // U+0000 to U+0020 (exclusive) are control codes
            None
        }
    } else if c >= '\u{A0}' {
        // No characters >= U+00A0 are control codes, so we can consult the lookup tables
        Some(lookup_width(c).0.into())
    } else {
        // U+007F to U+00A0 (exclusive) are control codes
        None
    }
}
```
- Command and environment:
  `nl -ba`,
  `sed`,
  `rg` and `tar -xOf` source reads in the clone and crate tarball;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  The crate counts each printed character with `unicode-width`'s `UnicodeWidthChar::width`,
  stores combining and zero-width characters in the preceding cell's `zerowidth` list,
  and stores a two-column character as a wide cell plus a spacer.
  Rows expose both through `Cell::c`,
  `Cell::zerowidth`,
  `Cell::flags`,
  and `bounds_to_string`.
  Because the width call is per character rather than on a string,
  emoji and variation-selector sequences can differ from `UnicodeWidthStr::width`,
  which the `unicode-width` crate computes with sequence context.

### E-06 Bracketed paste mode and shell queries

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`;
  parser `vte` 0.15.0 at commit `3b3da71c34cc1256c7e20981cf03f8eb95e08ffc`.
- Claim and decision relevance:
  this settles how bracketed paste mode and queries that shells send are
  answered or ignored without writing to the screen.
- Gate and status:
  targeted source evidence for hard-constraint fit and security boundary;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/event.rs`;
  [vte source at v0.15.0][vte-tree],
  `src/ansi.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  DECSET and DECRST 2004 map to `NamedPrivateMode::BracketedPaste`,
  and `Term` toggles `TermMode::BRACKETED_PASTE` without touching the grid.
  The mode is readable with `term.mode()`.
  Bracketed paste markers `CSI 200 ~` and `CSI 201 ~` have no arm in `vte::ansi::Performer::csi_dispatch`;
  they hit the unhandled branch and only log at debug level.
  Queries are answered by events sent to the `EventListener`:
  DA1 `CSI c` sends `Event::PtyWrite("\x1b[?6c")`;
  DA2 `CSI > c` sends `Event::PtyWrite` with a version number derived from `CARGO_PKG_VERSION`;
  DSR 5 sends `Event::PtyWrite("\x1b[0n")`;
  DSR 6 sends `Event::PtyWrite` with cursor row and column plus one;
  `CSI 18 t` sends `Event::PtyWrite` with screen lines and columns;
  `CSI 14 t` sends `Event::TextAreaSizeRequest`;
  DECRQM mode queries send `Event::PtyWrite` with set,
  reset or not-supported state.
  OSC 4,
  10,
  11 and 12 color queries send `Event::ColorRequest`;
  OSC 52 clipboard loads are denied under default `Osc52::OnlyCopy`,
  and stores send `Event::ClipboardStore`.
  Unknown private modes,
  unknown public modes,
  unknown OSC commands,
  unknown CSI actions and unsupported DCS hooks log at debug level and return without grid writes.
  A `VoidListener` or a listener that drops events therefore ignores queries
  and leaves the screen intact;
  a listener that wants to answer forwards `Event::PtyWrite` text to the PTY.
  Limit:
  `CSI ? 2026 h` synchronized updates are buffered by `Processor::advance`
  until the matching ending sequence or the processor timeout,
  so a test that feeds an unterminated synchronized update block buffers bytes.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone paths and revisions in section `Shared evidence fields`.
  - `vte/src/ansi.rs:900-918`:
    private mode mapping,
    including 2004 `BracketedPaste` and 2026 `SyncUpdate`.
  - `vte/src/ansi.rs:1536-1548` and `vte/src/ansi.rs:1768`:
    unhandled CSI path logs at debug and returns.
  - `vte/src/ansi.rs:1329-1346` and `vte/src/ansi.rs:1523`:
    OSC dispatch and unhandled OSC path.
  - `alacritty_terminal/src/term/mod.rs:1970` and `alacritty_terminal/src/term/mod.rs:2029`:
    bracketed paste mode set and unset.
  - `alacritty_terminal/src/term/mod.rs:1934-1994`:
    `set_private_mode` ignores unknown private modes and handles the named modes.
  - `alacritty_terminal/src/term/mod.rs:1257-1271`:
    DA1 and DA2 queries send `Event::PtyWrite`.
  - `alacritty_terminal/src/term/mod.rs:1332-1346`:
    DSR 5 and 6 queries send `Event::PtyWrite`.
  - `alacritty_terminal/src/term/mod.rs:2046-2094`:
    DECRQM private mode report sends `Event::PtyWrite`.
  - `alacritty_terminal/src/term/mod.rs:2135-2151`:
    public mode report sends `Event::PtyWrite`.
  - `alacritty_terminal/src/term/mod.rs:2268-2270`:
    `CSI 18 t` sends `Event::PtyWrite`.
  - `alacritty_terminal/src/term/mod.rs:1673-1687`:
    color query sends `Event::ColorRequest`.
  - `alacritty_terminal/src/term/mod.rs:1726-1746`:
    clipboard load is denied under default `OnlyCopy`.
  - `vte/src/ansi.rs:296-311`:
    `Processor::advance` loops over bytes and respects synchronized update state.
  - `alacritty_terminal/src/event.rs:39-43`:
    `Event::PtyWrite` and `Event::TextAreaSizeRequest`.
  Excerpts:
```text
# vte/src/ansi.rs:913-917
            1042 => Self::Named(NamedPrivateMode::UrgencyHints),
            1049 => Self::Named(NamedPrivateMode::SwapScreenAndSetRestoreCursor),
            2004 => Self::Named(NamedPrivateMode::BracketedPaste),
            2026 => Self::Named(NamedPrivateMode::SyncUpdate),
            _ => Self::Unknown(mode),
```
```text
# alacritty_terminal/src/term/mod.rs:1969-1971
            NamedPrivateMode::ReportFocusInOut => self.mode.insert(TermMode::FOCUS_IN_OUT),
            NamedPrivateMode::BracketedPaste => self.mode.insert(TermMode::BRACKETED_PASTE),
            // Mouse encodings are mutually exclusive.
```
```text
# alacritty_terminal/src/term/mod.rs:1257-1271
    fn identify_terminal(&mut self, intermediate: Option<char>) {
        match intermediate {
            None => {
                trace!("Reporting primary device attributes");
                let text = String::from("\x1b[?6c");
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            Some('>') => {
                trace!("Reporting secondary device attributes");
                let version = version_number(env!("CARGO_PKG_VERSION"));
                let text = format!("\x1b[>0;{version};1c");
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            _ => debug!("Unsupported device attributes intermediate"),
        }
    }
```
```text
# alacritty_terminal/src/term/mod.rs:1332-1345
    fn device_status(&mut self, arg: usize) {
        trace!("Reporting device status: {arg}");
        match arg {
            5 => {
                let text = String::from("\x1b[0n");
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            6 => {
                let pos = self.grid.cursor.point;
                let text = format!("\x1b[{};{}R", pos.line + 1, pos.column + 1);
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            _ => debug!("unknown device status query: {arg}"),
        };
    }
```
```text
# vte/src/ansi.rs:1536-1548
        macro_rules! unhandled {
            () => {{
                debug!(
                    "[Unhandled CSI] action={:?}, params={:?}, intermediates={:?}",
                    action, params, intermediates
                );
            }};
        }

        if has_ignored_intermediates || intermediates.len() > 2 {
            unhandled!();
            return;
        }
```
- Command and environment:
  `nl -ba`,
  `sed` and `rg` source reads in the clones;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  Bracketed paste mode toggling is a mode flag only and does not alter the screen.
  DA1,
  DA2,
  DSR,
  DECRQM,
  XTWINOPS size and color queries emit events that carry reply text;
  no query writes to the grid.
  Unhandled sequences and modes are ignored with debug logging.
  A test listener decides whether to answer by forwarding `Event::PtyWrite` to the shell;
  `VoidListener` discards replies but leaves the screen unchanged.
  Synchronized update blocks are buffered by `Processor::advance` until their end
  or timeout.

### E-07 License and terms

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Claim and decision relevance:
  whether the candidate license fits use beside the repository's LGPL-3.0-or-later license,
  as a development dependency of a Rust crate.
- Gate and status:
  open-source gate,
  license and terms;
  outcome **pass**.
- Primary URL,
  document section and access date:
  [alacritty_terminal manifest at commit][src-manifest],
  [README at commit][src-readme],
  [root LICENSE-MIT at commit][src-license-mit],
  [crates.io 0.26.0][crate-page],
  and [the repository license record][license-record],
  section on licenses compatible with LGPL version 3;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `alacritty_terminal/Cargo.toml` declares `license = "Apache-2.0"`;
  README says Alacritty is released under Apache License,
  Version 2.0;
  crates.io metadata reports Apache-2.0;
  the crate directory contains `LICENSE-APACHE`.
  The repository root also contains `LICENSE-MIT`,
  but the crate manifest,
  README and crates.io metadata all select Apache-2.0 only.
  The repository license record states that Apache-2.0 is compatible with GPL version 3 and so with LGPL version 3.
  The planned use is a test-only development dependency;
  the program binary does not link it,
  but the compatibility holds either way.
  All reachable dependencies' declared licenses are permissive and GPL-compatible (E-08).
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`;
  repository record path is in the main checkout.
  - `alacritty_terminal/Cargo.toml:1-6`:
    package name,
    version 0.26.0,
    authors and `license = "Apache-2.0"`.
  - `README.md:110-114`:
    Apache License,
    Version 2.0.
  - `LICENSE-MIT:1-8`:
    MIT text exists at the repository root.
  - `doc/decision/music-player-third-party-licenses.md:588-592`:
    licence compatibility rule in the repository record.
  Excerpts:
```text
# alacritty_terminal/Cargo.toml:1-6
[package]
name = "alacritty_terminal"
version = "0.26.0"
authors = ["Christian Duerr <contact@christianduerr.com>", "Joe Wilm <joe@jwilm.com>"]
license = "Apache-2.0"
description = "Library for writing terminal emulators"
```
```text
# README.md:110-114
## License

Alacritty is released under the [Apache License, Version 2.0].

[Apache License, Version 2.0]: https://github.com/alacritty/alacritty/blob/master/LICENSE-APACHE
```
```text
# doc/decision/music-player-third-party-licenses.md:588-592
  CC0-1.0 and Unlicense are permissive licenses that the Free Software Foundation lists as GPL-compatible,
  and a license that can be combined with the GPL version 3 can be combined with the LGPL version 3,
  which is that license with added permissions.
- Apache-2.0 is compatible with the GPL version 3,
  and so with the LGPL version 3.
```
- Command and environment:
  `nl -ba`,
  `sed` and `head` reads in the clone and repository;
  `gh api` crates.io metadata;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass**.
  The crate is Apache-2.0 by manifest,
  README and crates.io metadata.
  Apache-2.0 combines with LGPL-3.0-or-later according to the repository's own compatibility record,
  and the test-only development dependency does not enter the shipped binary.
  The root `LICENSE-MIT` file is not the declared crate license;
  if a future audit finds MIT-only files in the crate,
  the MIT notice still needs reproduction under its license terms.

### E-08 Dependency surface and what it adds to a build

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  with `Cargo.lock` at that commit.
- Claim and decision relevance:
  what adding the crate as a development dependency adds to the build,
  its runtime and optional dependencies,
  its transitive tree,
  build scripts,
  same-author packages and artifacts.
- Gate and status:
  open-source gate,
  dependency surface and build inputs;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal manifest at commit][src-manifest],
  [Cargo.lock at commit][src-lock],
  [vte manifest at v0.15.0][vte-manifest],
  [crates.io alacritty_terminal 0.26.0][crate-page],
  direct dependency crates.io metadata and tarballs under
  `~/temp/agent/pi-vet-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/crates/`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  the manifest has default feature `serde`,
  which enables optional `serde`,
  `bitflags/serde` and `vte/serde`.
  Direct unconditional dependencies are `base64`,
  `bitflags`,
  `home`,
  `libc`,
  `log`,
  `parking_lot`,
  `polling`,
  `regex-automata`,
  `unicode-width`,
  `vte` and optional-by-default `serde`.
  Unix target dependencies are `rustix-openpty`,
  `rustix` with only `std`,
  and `signal-hook`.
  Windows target dependencies are `piper`,
  `miow` and `windows-sys` with console,
  foundation,
  security,
  library-loader,
  threading and windows-programming features.
  `serde_json` is a dev-dependency of the candidate for its own tests and is
  not built when the candidate is consumed as a dependency.
  Walking the candidate's normal dependencies in `Cargo.lock` reaches 65 package entries before target filtering,
  including duplicate `windows-sys` and `windows-targets` versions;
  the lockfile's entry includes `serde_json` from the dev-dependency list.
  All 65 declared dependency licenses are permissive:
  MIT,
  Apache-2.0,
  MIT OR Apache-2.0,
  Apache-2.0 OR BSL-1.0,
  Unlicense OR MIT,
  Apache-2.0 WITH LLVM-exception,
  Zlib,
  and Unicode-3.0 in one transitive package;
  none is copyleft.
  The same-author parser package `vte` is from `https://github.com/alacritty/vte`,
  has the same two authors,
  is version 0.15.0 and declares Apache-2.0 OR MIT;
  its source is cloned and audited for sequence dispatch (E-02,
  E-03,
  E-06).
  `cursor-icon` is a dependency of `vte` under its `ansi` feature and declares MIT OR Apache-2.0 OR Zlib.
  Build scripts reachable from the candidate:
  `libc` runs `rustc --version` and,
  on FreeBSD,
  `freebsd-version`;
  `rustix` runs `rustc` probes for feature support;
  `parking_lot_core` emits a cfg from sanitizer environment;
  `serde` runs `rustc --version` and writes `private.rs` into `OUT_DIR`;
  and `signal-hook` has a build script whose C compilation of
  `src/low_level/extract.c` is gated on the non-default feature
  `extended-siginfo-raw` and whose default-features run is a no-op.
  `signal-hook`'s lock entry lists only `libc` and `signal-hook-registry`,
  so `cc` is not in the default build tree.
  `alacritty_terminal` itself has no `build.rs`,
  no C or assembly sources and no `links` key.
  No lifecycle scripts,
  downloaded prebuilt binaries or Wasm artifacts were found.
  Limits:
  the API provides no feature to exclude the `tty` module and its platform dependencies when only `Term` is used;
  turning off default features drops `serde`,
  `serde_core`,
  `serde_derive`,
  `syn`,
  `quote`,
  `proc-macro2` and `unicode-ident`,
  while `vte`,
  `unicode-width` and the other parser and grid dependencies remain.
  Adding it as a development dependency adds no code to the shipped `async-prompt` binary.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`;
  dependency tarballs in
  `~/temp/agent/pi-vet-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/crates/`.
  - `alacritty_terminal/Cargo.toml:13-48`:
    feature table,
    dependencies,
    Unix target dependencies,
    Windows target dependencies and dev-dependencies.
  - `Cargo.lock` entry `alacritty_terminal` 0.26.0:
    dependency list including `serde_json` from dev-dependencies.
  - `Cargo.lock` entry `signal-hook` 0.4.3:
    dependencies `libc` and `signal-hook-registry`.
  - `signal-hook-0.4.3/Cargo.toml:59-70` and `signal-hook-0.4.3/build.rs:1-15`:
    C compile is gated on `extended-siginfo-raw`.
  - `libc-0.2.176/build.rs:174-205` and `serde-1.0.228/build.rs:24-58`:
    build scripts invoke `rustc --version` for cfg detection;
    serde writes `private.rs` into `OUT_DIR`.
  - `rustix-1.1.2/build.rs:1-70` and `rustix-1.1.2/src/backend/linux_raw/arch/x86_64.rs:12-20`:
    rustix probes features and uses inline `asm!("syscall")` on x86-64 Linux.
  - `vte/Cargo.toml:8-24`:
    vte version 0.15.0 and Apache-2.0 OR MIT.
  Excerpts:
```text
# alacritty_terminal/Cargo.toml:13-48
[features]
default = ["serde"]
serde = ["dep:serde", "bitflags/serde", "vte/serde"]

[dependencies]
base64 = "0.22.0"
bitflags = "2.4.1"
home = "0.5.5"
libc = "0.2"
log = "0.4"
parking_lot = "0.12.0"
polling = "3.8.0"
regex-automata = "0.4.3"
unicode-width = "0.2.0"
vte = { version = "0.15.0", default-features = false, features = ["std", "ansi"] }
serde = { version = "1", features = ["derive", "rc"], optional = true }

[target.'cfg(unix)'.dependencies]
rustix-openpty = "0.2.0"
rustix = { version = "1.0.0", default-features = false, features = ["std"] }
signal-hook = "0.4.3"

[target.'cfg(windows)'.dependencies]
piper = "0.2.1"
miow = "0.6.0"
windows-sys = { version = "0.59.0", features = [
    "Win32_System_Console",
    "Win32_Foundation",
    "Win32_Security",
    "Win32_System_LibraryLoader",
    "Win32_System_Threading",
    "Win32_System_WindowsProgramming",
]}

[dev-dependencies]
serde_json = "1.0.0"
```
```text
# signal-hook-0.4.3/build.rs:1-15
#[cfg(feature = "extended-siginfo-raw")]
fn main() {
    // Only supported for non-Windows targets
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() {
        cc::Build::new()
            .file("src/low_level/extract.c")
            .compile("extract");
    }
}

#[cfg(not(feature = "extended-siginfo-raw"))]
fn main() {}
```
```text
# rustix-1.1.2/src/backend/linux_raw/arch/x86_64.rs:12-20
pub(in crate::backend) unsafe fn syscall0_readonly(nr: SyscallNumber<'_>) -> RetReg<R0> {
    asm!(
        "syscall",
        in("rax") nr,
```
- Command and environment:
  `nl -ba`,
  `sed`,
  `rg`,
  `awk` and `tar` source and archive reads;
  crates.io API GETs for the reachable dependency versions;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  As a development dependency,
  the crate adds no code to the shipped binary.
  On Unix it adds the parser and grid crates,
  the Unix PTY and signal crates,
  and default `serde` unless default features are turned off;
  on Windows it adds `piper`,
  `miow` and `windows-sys`.
  The transitive tree is permissive,
  with `vte` as a tightly coupled same-author dependency.
  Build scripts are standard cfg probes and an `OUT_DIR` generated Rust file;
  the only reachable C source is behind a non-default `signal-hook` feature.
  No feature removes the unused `tty` dependency surface.

### E-09 Native code and provenance

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at tag `alacritty_terminal_v0.26.0`,
  tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
- Claim and decision relevance:
  whether native code,
  Wasm or a prebuilt artifact has provenance mapped to source,
  and what a reproducible build would need.
- Gate and status:
  native,
  Wasm and prebuilt provenance gate;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal tag and source at commit][src-tree],
  [vte tag v0.15.0][vte-tree],
  [crates.io 0.26.0][crate-page],
  `Cargo.lock`,
  direct dependency tarballs;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  the annotated tag object names the commit,
  the commit tree contains `alacritty_terminal/Cargo.toml` version 0.26.0,
  and crates.io 0.26.0 has the named checksum and publisher `chrisduerr`.
  The PGP signature block on the tag was read but not verified.
  No prebuilt binary,
  Wasm artifact or downloaded executable exists in the crate source.
  The crate itself has no `build.rs`,
  no C,
  header or assembly files.
  It uses `unsafe` in its grid internals:
  `Row::new` writes initialized cells through a raw pointer,
  `Storage::swap` swaps four words through raw pointers,
  `TabStops::clear_all` uses `ptr::write_bytes`,
  and Unix TTY setup uses libc and file-descriptor calls.
  Its platform dependency boundary is:
  `libc` and `rustix`/`rustix-openpty` on Unix,
  including inline syscall `asm!` in `rustix` on x86-64 Linux,
  and `miow`/`windows-sys` ConPTY and console bindings on Windows.
  Those dependencies are pinned with crates.io checksums in `Cargo.lock`.
  No C compiler is invoked in the default dependency tree;
  `cc` appears only behind `signal-hook`'s non-default feature.
  Limits:
  the check is source mapping only;
  no built test binary checksum,
  compiler version,
  linker flags or reproducible build was produced here.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone paths and revisions in section `Shared evidence fields`.
  - `alacritty_terminal/Cargo.toml:1-12`:
    package name,
    version and license;
    no `build` or `links` key.
  - `Cargo.toml:10-12`:
    workspace edition 2024 and `rust-version = "1.85.0"`.
  - `alacritty_terminal/src/grid/row.rs:33-56`:
    `Row::new` unsafe pointer initialization.
  - `alacritty_terminal/src/grid/storage.rs:153-175`:
    `Storage::swap` unsafe word swap.
  - `alacritty_terminal/src/term/mod.rs:2330-2335`:
    `TabStops::clear_all` uses `ptr::write_bytes`.
  - `alacritty_terminal/src/tty/unix.rs:46-98` and `alacritty_terminal/src/tty/unix.rs:414-441`:
    libc calls for user entry,
    window size and nonblocking mode.
  - `alacritty_terminal/src/tty/windows/conpty.rs:41-43`:
    ConPTY function pointer types.
  - `rustix-1.1.2/src/backend/linux_raw/arch/x86_64.rs:12-20`:
    inline `asm!` syscall implementation.
  - `Cargo.lock` package entries for the reachable crates:
    registry source and SHA-256 checksums for each dependency.
  Excerpts:
```text
# alacritty_terminal/Cargo.toml:1-12
[package]
name = "alacritty_terminal"
version = "0.26.0"
authors = ["Christian Duerr <contact@christianduerr.com>", "Joe Wilm <joe@jwilm.com>"]
license = "Apache-2.0"
description = "Library for writing terminal emulators"
readme = "../README.md"
homepage = "https://alacritty.org"
repository = "https://github.com/alacritty/alacritty"
edition.workspace = true
rust-version.workspace = true
```
```text
# alacritty_terminal/src/grid/storage.rs:153-175
    pub fn swap(&mut self, a: Line, b: Line) {
        debug_assert_eq!(mem::size_of::<Row<T>>(), mem::size_of::<usize>() * 4);

        let a = self.compute_index(a);
        let b = self.compute_index(b);

        unsafe {
            // Cast to a qword array to opt out of copy restrictions and avoid
            // drop hazards. Byte array is no good here since for whatever
            // reason LLVM won't optimized it.
            let a_ptr = self.inner.as_mut_ptr().add(a) as *mut MaybeUninit<usize>;
            let b_ptr = self.inner.as_mut_ptr().add(b) as *mut MaybeUninit<usize>;

            // Copy 1 qword at a time.
            //
            // The optimizer unrolls this loop and vectorizes it.
            let mut tmp: MaybeUninit<usize>;
            for i in 0..4 {
                tmp = *a_ptr.offset(i);
                *a_ptr.offset(i) = *b_ptr.offset(i);
                *b_ptr.offset(i) = tmp;
            }
        }
```
- Command and environment:
  `nl -ba`,
  `sed`,
  `rg`,
  `tar` and `git cat-file` source reads;
  crates.io API GET;
  `gh api` tag and repository metadata;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate build or binary executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  The rust source,
  tag,
  commit and crates.io checksum map the crate to source,
  with no prebuilt artifact and no native build of its own.
  Native boundary code exists in `unsafe` grid internals and in pinned platform crates using libc,
  Linux syscall assembly,
  ConPTY and Windows APIs.
  The PGP tag signatures were not verified and no build was run to check reproducibility.

### E-10 Tests, CI, fuzzing, coverage and source quality

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Claim and decision relevance:
  what tests and CI cover the parsing,
  grid and screen paths,
  whether fuzzing or mutation testing exists,
  and what source-quality evidence exists.
- Gate and status:
  open-source gate,
  tests and CI,
  source quality;
  outcome **pass by source without a run**.
- Primary URL,
  document section and access date:
  [alacritty_terminal tests][src-tests],
  [alacritty_terminal source][src-tree],
  [CI workflow][ci-workflow],
  [release workflow][release-workflow],
  [CONTRIBUTING][contributing],
  `alacritty_terminal/CHANGELOG.md`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  unit tests live in source modules and cover index arithmetic,
  grid storage and rows,
  selection,
  cell length,
  search,
  `Term` behavior,
  vi mode and TTY helpers.
  There are 134 explicit test functions outside the ref test harness and
  45 recording-driven ref tests declared in `ref_tests!`,
  for 179 test cases in the crate source.
  The ref harness loads `alacritty.recording`,
  `size.json`,
  `config.json` and `grid.json` for each recorded case and compares the whole serialized grid.
  Fixtures include `saved_cursor`,
  `saved_cursor_alt`,
  `erase_in_line`,
  `zerowidth`,
  `wrapline_alt_toggle`,
  `vttest_cursor_movement_1`,
  `vttest_scroll`,
  `scroll_in_region_up_preserves_history`,
  `zsh_tab_completion`,
  `fish_cc`,
  `tmux_git_log` and `tmux_htop`.
  `tests/ref.rs` starts with `#![cfg(feature = "serde")]`,
  so `--no-default-features` does not run the recording tests.
  `ci.yml` runs on push and pull request with a matrix of `windows-latest`
  and `macos-latest`:
  `cargo test`,
  `cargo test -p alacritty_terminal --no-default-features`,
  `cargo test` on the manifest's old stable Rust version,
  and `cargo clippy --all-targets`;
  a separate job builds `x86_64-apple-darwin`.
  `release.yml` triggers on `v*` app tags and runs `cargo test --release` on `ubuntu-latest`,
  `windows-latest` and `macos-latest`.
  Push and pull-request CI has no Linux job.
  Searches for fuzzing,
  proptest,
  mutation testing,
  miri,
  sanitizers and coverage configuration found none in `.github`,
  `alacritty_terminal`,
  `Cargo.toml` and `CONTRIBUTING.md`.
  No coverage report or coverage CI job exists.
  Source quality:
  `lib.rs` warns on `rust_2018_idioms` and `future_incompatible`,
  denies `clippy::all`,
  `clippy::if_not_else` and `clippy::enum_glob_use`,
  and denies warnings under clippy.
  `ci.yml` does not run a rustfmt check,
  although `CONTRIBUTING.md` says formatting is checked by CI.
  `term/mod.rs` is 3,302 lines,
  `term/search.rs` 1,251,
  `grid/storage.rs` 769,
  `grid/mod.rs` 656,
  `selection.rs` 668 and `vi_mode.rs` 893;
  the source directory has 23 files and 11,739 lines including inline tests.
  Unsafe code sits in grid row and storage internals,
  tab clearing and platform TTY code.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `alacritty_terminal/tests/ref.rs:1-7`,
    `30-76` and `110-137`:
    serde gate,
    recording list and harness.
  - `alacritty_terminal/src/term/mod.rs:2507-2510`:
    inline tests module.
  - `.github/workflows/ci.yml:8-37`:
    the matrix,
    test steps,
    clippy and macOS cross-build.
  - `.github/workflows/release.yml:1-5`,
    `62-73`:
    tag trigger and Linux release test.
  - `CONTRIBUTING.md:53-75` and `CONTRIBUTING.md:102-103`:
    testing,
    ref test instructions and the rustfmt CI claim.
  - `alacritty_terminal/src/lib.rs:1-5`:
    crate lint attributes.
  - `.github/workflows/ci.yml:16-29`:
    no rustfmt step.
  Excerpts:
```text
# .github/workflows/ci.yml:8-29
jobs:
  build:
    strategy:
      matrix:
        os: [windows-latest, macos-latest]

    runs-on: ${{ matrix.os }}

    steps:
      - uses: actions/checkout@v4
      - name: Stable
        run: cargo test
      - name: Stable (no default features)
        run: cargo test -p alacritty_terminal --no-default-features
      - name: Oldstable
        run: |
          rustup default $(cat Cargo.toml | grep "rust-version" | sed 's/.*"\(.*\)".*/\1/')
          cargo test
      - name: Clippy
        run: |
          rustup component add clippy
          cargo clippy --all-targets
```
```text
# alacritty_terminal/tests/ref.rs:1-7
#![cfg(feature = "serde")]
use serde::Deserialize;
use serde_json as json;

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
```
```text
# alacritty_terminal/src/lib.rs:1-5
//! Alacritty - The GPU Enhanced Terminal.

#![warn(rust_2018_idioms, future_incompatible)]
#![deny(clippy::all, clippy::if_not_else, clippy::enum_glob_use)]
#![cfg_attr(clippy, deny(warnings))]
```
- Command and environment:
  `rg`,
  `nl -ba`,
  `sed` and `wc -l` source reads in the clone;
  `gh api` metadata reads;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no test,
  build or candidate run executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass by source without a run**.
  The crate has broad inline unit tests and 45 recorded screen-grid tests covering cursor save and restore,
  erase,
  zero-width characters,
  wrapping,
  scroll regions,
  real shells and multiplexers.
  CI runs tests on Windows and macOS,
  tests `alacritty_terminal` without default features,
  builds the MSRV and runs clippy;
  Linux is tested only in the release workflow on tag pushes.
  No fuzzing,
  mutation testing,
  miri,
  sanitizer or coverage setup was found,
  and no rustfmt check appears in the push and pull-request workflow.

### E-11 Maintenance sample

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at tag `alacritty_terminal_v0.26.0`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`;
  repository master at 2026-12-20.
- Claim and decision relevance:
  whether the project is maintained,
  how issues and pull requests are answered,
  who concentrates the work,
  and whether merged work reaches a release.
- Gate and status:
  maintenance audit;
  outcome **active repository with recent fixes and a slow release boundary**.
- Primary URL,
  document section and access date:
  GitHub repository metadata,
  issues,
  pull requests,
  reviews,
  comments,
  commits,
  tags and release endpoints for `alacritty/alacritty`;
  [release v0.17.0][release-page],
  [crates.io 0.26.0][crate-page],
  `CONTRIBUTING.md` section `Release Process`,
  `alacritty_terminal/CHANGELOG.md`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  Repository metadata reports not archived,
  Apache-2.0,
  default branch `master`,
  issues enabled,
  346 open issues,
  and last push 2026-12-20T22:00:23Z.
  GitHub search counted 331 issues and 161 pull requests updated in the window 2025-12-20 to 2026-12-20.
  The ten most recently updated issues inspected are 9134,
  9135,
  9132,
  9142,
  9140,
  9141,
  6036,
  9133,
  9131 and 9130.
  Seven are closed,
  all closed by `chrisduerr`,
  and three are open:
  9132,
  9142 and 6036.
  The sample has 28 comments,
  13 by maintainers:
  `chrisduerr` 12 and `kchibisov` one.
  Seven of the ten have labels,
  including crash,
  bug,
  parser,
  windows,
  help-wanted and easy labels.
  Closed issues 9134,
  9135,
  9140,
  9141 and 9133 include crash,
  panic or wide-character bugs;
  issue 9142 opened 2026-12-20 reports soundness in `Grid` deserialization and remains open;
  issue 9132 asks for an optional `window_id` parameter;
  issue 6036 is a Windows default-terminal feature open since 2022 with ten comments.
  The ten most recently updated pull requests inspected are 9143,
  9139,
  9138,
  9127,
  9136,
  9128,
  9129,
  9098,
  8750 and 9126.
  Three are merged:
  9143 and 9139 by maintainer `chrisduerr` after approval by `kchibisov`,
  and 9098 from external author `ikicha` after changes requested then approved by `chrisduerr`;
  9098 took 37 days from open to merge.
  Five are closed unmerged:
  9138,
  9127,
  9136,
  9129 and 9126;
  9138 and 9126 have no comments or reviews;
  9127 has five comments and no review;
  9136 was closed as out of scope with two comments;
  9129 was closed as a duplicate of open pull request 9121 with one maintainer comment.
  Two remain open:
  9128 with changes requested twice by `chrisduerr`,
  and 8750 from maintainer `kchibisov` open since 2025-11-16 with 39 comments
  and 67 review comments.
  All merged pull requests in the sample merged through `chrisduerr`;
  approvals came from `kchibisov` and `chrisduerr`.
  Commit history in the window has 38 commits from 26 authors;
  `chrisduerr` authored 11,
  `Kirill Chibisov` and `Daniel Fox Franke` authored 2 each,
  and the rest authored 1 each;
  GitHub is the committer for every commit.
  Twenty-five of the 38 commits are after the 2026-04-06 tag.
  The latest `alacritty_terminal` tag is `alacritty_terminal_v0.26.0`,
  tagged 2026-04-06,
  with crates.io 0.26.0 published the same day;
  the app release `v0.17.0` was published 2026-04-06T19:24:18Z.
  The master manifest at 2026-12-20 says version `0.26.1-dev`.
  `CHANGELOG.md` has a 0.26.0 section and nothing newer,
  and `CONTRIBUTING.md` says fixes are cherry-picked to a release branch and released later.
  The tag source still has the `ED 1` bug fixed by merged pull request 9098
  and the crash paths fixed by merged pull requests 9139 and 9143,
  so those master fixes have not reached a published crate.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`;
  GitHub records were read through `gh api` and are named by issue,
  pull request and commit numbers.
  - `CONTRIBUTING.md:105-148`:
    release process with release branches and cherry-picked fixes.
  - `alacritty_terminal/CHANGELOG.md:10-24`:
    latest section is 0.26.0.
  - GitHub issue 9134:
    closed 2026-12-20,
    four comments,
    two by `chrisduerr`.
  - GitHub issue 9135:
    closed 2026-12-20,
    three comments,
    two by `chrisduerr`.
  - GitHub issue 9142:
    open,
    one comment by `chrisduerr`,
    labels help-wanted and easy.
  - GitHub pull request 9098:
    merged 2026-12-10,
    opened 2026-11-03,
    approved by `chrisduerr`.
  - GitHub pull request 9138 and 9126:
    closed unmerged with zero comments and reviews.
  - GitHub release tag `v0.17.0`:
    published 2026-04-06T19:24:18Z.
  - crates.io version list:
    0.26.0 published 2026-04-06T19:22:47Z,
    0.25.1 published 2025-10-18.
  Excerpts:
```text
# GitHub search result counts at 2026-12-20
issues updated in window: 331
pull requests updated in window: 161
commits in window: 38 from 26 authors
commits after tag 2026-04-06: 25
```
```text
# alacritty_terminal/CHANGELOG.md:10-24
## 0.26.0

### Added

- New `escape_args` field on `tty::Options` for Windows shell argument escaping control

### Changed

- Pass `-q` to `login` on macOS if `~/.hushlogin` is present
- **`ChildEvent::Exited` and `Event::ChildExit` now contain `ExitStatus` instead of `i32`**

## 0.25.0

### Changed

- Replaced `Options::hold` with `Options::drain_on_exit`
```
```text
# crates.io alacritty_terminal versions
0.26.0    2026-04-06T19:22:47Z    Apache-2.0
0.26.0-rc1  2026-03-21T01:52:54Z    Apache-2.0
0.25.1    2025-10-18T02:36:59Z    Apache-2.0
```
- Command and environment:
  `gh api` repository,
  search,
  issue,
  pull request,
  review,
  comment,
  commit,
  tag and release endpoints;
  `curl` crates.io API;
  `nl -ba`,
  `sed` and `rg` reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no writes to GitHub or any service;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **active repository with recent fixes and a slow release boundary**.
  Issues and pull requests receive prompt maintainer replies and closures,
  mostly from `chrisduerr`,
  with `kchibisov` reviewing and maintaining as well.
  Work is concentrated in one maintainer and much of the recent work is from one-off contributors.
  Several external fixes in the sample closed without formal review or comment,
  and the sample includes five closed-unmerged pull requests out of ten.
  Commits continue through 2026-12-20,
  but the newest crate release is from 2026-04-06,
  and 25 commits after that tag,
  including parser crash and screen fixes,
  have not reached a published crate.

### E-12 Platform support for Linux x86-64 and Windows x86-64

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Claim and decision relevance:
  whether the crate supports the required Linux x86-64 host and Windows x86-64 guest for the PowerShell tests.
- Gate and status:
  targeted source evidence for required platform support;
  outcome **pass by source without a run**.
- Primary URL,
  document section and access date:
  [alacritty_terminal manifest at commit][src-manifest],
  [platform source at commit][src-tty],
  [CI workflow][ci-workflow],
  [release workflow][release-workflow];
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `tty/mod.rs` selects `unix` for non-Windows and `windows` for Windows with `cfg` attributes and re-exports its API.
  The Unix implementation uses `rustix-openpty`,
  `rustix`,
  `signal-hook` and `libc` file-descriptor and terminal-size calls.
  The Windows implementation uses ConPTY function pointers from `Windows` system libraries,
  `miow` anonymous pipes,
  `polling` and `windows-sys` console,
  foundation,
  security,
  library-loader,
  threading and windows-programming features.
  `Term`,
  `Grid` and `Processor` have no platform-specific code;
  only the `tty` module changes by target.
  Linux x86-64 is a supported Unix target in the workspace,
  and `rustix` has an x86-64 Linux syscall backend.
  Windows x86-64 is built and tested by `ci.yml` on `windows-latest`,
  which runs `cargo test`,
  the no-default-features crate test,
  the MSRV test and clippy.
  Linux is tested by `release.yml` on `ubuntu-latest` only for `v*` app tags,
  and `ci.yml` has no Linux job.
  Limits:
  no build or test was run on either platform here;
  the crate requires Rust 1.85.0 and edition 2024,
  matching the repository's Rust packages.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `Cargo.toml:10-12`:
    workspace edition 2024 and rust-version 1.85.0.
  - `alacritty_terminal/src/tty/mod.rs:11-19`:
    Unix and Windows module selection.
  - `alacritty_terminal/src/tty/unix.rs:46-98` and `alacritty_terminal/src/tty/unix.rs:414-441`:
    Unix user lookup,
    terminal size and file descriptor calls.
  - `alacritty_terminal/src/tty/windows/mod.rs:16-38`:
    `miow` pipes and ConPTY backend.
  - `alacritty_terminal/src/tty/windows/conpty.rs:41-43` and `alacritty_terminal/src/tty/windows/conpty.rs:122-151`:
    ConPTY function pointers and process startup.
  - `alacritty_terminal/Cargo.toml:30-45`:
    Unix and Windows dependency tables.
  - `.github/workflows/ci.yml:10-29`:
    Windows and macOS test matrix.
  - `.github/workflows/release.yml:62-73`:
    Linux release test job.
  Excerpts:
```text
# alacritty_terminal/src/tty/mod.rs:11-19
#[cfg(not(windows))]
mod unix;
#[cfg(not(windows))]
pub use self::unix::*;

#[cfg(windows)]
pub mod windows;
#[cfg(windows)]
pub use self::windows::*;
```
```text
# alacritty_terminal/src/tty/windows/conpty.rs:41-43
    unsafe extern "system" fn(COORD, HANDLE, HANDLE, u32, *mut HPCON) -> HRESULT;
type ResizePseudoConsoleFn = unsafe extern "system" fn(HPCON, COORD) -> HRESULT;
type ClosePseudoConsoleFn = unsafe extern "system" fn(HPCON);
```
```text
# .github/workflows/release.yml:62-73
  linux:
    runs-on: ubuntu-latest

    steps:
      - uses: actions/checkout@v4
      - name: Install dependencies
        run: |
          sudo apt update
          sudo apt install cmake pkg-config libfreetype6-dev libfontconfig1-dev \
            libxcb-xfixes0-dev libxkbcommon-dev python3 scdoc
      - name: Test
        run: cargo test --release
```
- Command and environment:
  `nl -ba`,
  `sed`,
  `rg` source reads in the clone;
  `gh api` workflow reads;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate build or test executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass by source without a run**.
  The crate has Unix and Windows implementations selected by target,
  and its platform-independent `Term`,
  `Grid` and `Processor` API is what the screen tests use.
  Windows x86-64 runs the full test suite in push and pull-request CI.
  Linux x86-64 is tested only in the app release workflow on `v*` tags,
  not in push and pull-request CI,
  and neither platform was built or run here.

### E-13 Limits, defects and counterevidence at the tag

- Candidate and exact version:
  `alacritty_terminal` 0.26.0 at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Claim and decision relevance:
  these are the limits and counterevidence a later validation round and the vet
  report need when ranking or rejecting this candidate;
  they are recorded here without score or recommendation.
- Gate and status:
  targeted source evidence and counterevidence;
  outcome **recorded limits**.
- Primary URL,
  document section and access date:
  [alacritty_terminal source at commit][src-tree],
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/grid/mod.rs`,
  GitHub issues 9096,
  9104,
  9112,
  9142 and pull request 9098;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `clear_screen` mode Above tests `if cursor.line > 1`,
  so a cursor on the second line,
  indexed 1,
  skips clearing line 0.
  Merged pull request 9098 changes that condition to `> 0` and adds a test;
  the tag still has `> 1`,
  and the fix is on master only.
  `Term::new` and `Term::resize` do not clamp to `MIN_COLUMNS = 2` or `MIN_SCREEN_LINES = 1`;
  GitHub issue 9112 reported a panic for a wide character in a one-column
  terminal and a hang after shrinking to one column with a wide character;
  it was closed on 2026-11-20 with no comments and the tag still lacks a clamp.
  The width path uses `UnicodeWidthChar::width` per `char`,
  while `unicode-width` 0.2.2 `UnicodeWidthStr::width` carries sequence context;
  emoji and variation-selector sequences can therefore occupy more cells than a string-width calculation reports.
  The default `serde` feature derives `Deserialize` for `Grid`;
  open issue 9142 reports that an unchecked `raw.len` can cause out-of-bounds unsafety in `Storage::swap`.
  Issues 9134 and 9135 were fixed by pull requests 9143 and 9139,
  merged on master on 2026-12-20 and absent from 0.26.0;
  issues 9140 and 9141 were closed on 2026-12-19 with no comment or linked pull request in the visible timeline,
  and their reproduction cases name master at `3eb15387` and 0.26.0.
  `tests/ref.rs` requires the `serde` feature,
  so the recording suite does not run with `--no-default-features`.
  Push and pull-request CI has no Linux job.
  The `tty` module and its platform dependencies compile even when a consumer uses only `Term`;
  there is no feature to exclude them.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `alacritty_terminal/src/term/mod.rs:1756-1764`:
    `clear_screen` Above condition and `reset_region(..cursor.line)`.
  - `alacritty_terminal/src/term/mod.rs:36-40`:
    `MIN_COLUMNS` and `MIN_SCREEN_LINES`.
  - `alacritty_terminal/src/term/mod.rs:410-445` and `alacritty_terminal/src/term/mod.rs:655-705`:
    constructors and resize use dimensions without clamping.
  - `alacritty_terminal/src/term/mod.rs:1062-1067`:
    per-character `c.width()`.
  - `unicode-width-0.2.2/src/tables.rs:464-474`:
    `UnicodeWidthStr::width` folds contextual `width_in_str`.
  - GitHub issue 9112:
    closed `completed` on 2026-11-20 with no comments.
  - GitHub issue 9142:
    open on 2026-12-20,
    `Grid` deserialization soundness.
  - GitHub pull request 9098:
    diff changes `if cursor.line > 1` to `if cursor.line > 0`
    and adds `clear_screen_above_from_second_line`.
  - GitHub issues 9134 and 9135:
    closed on 2026-12-20 with linked fixes in pull requests 9143 and 9139.
  - GitHub issues 9140 and 9141:
    closed on 2026-12-19 with no comment or linked pull request visible in the timeline.
  Excerpts:
```text
# alacritty_terminal/src/term/mod.rs:1756-1764
        match mode {
            ansi::ClearMode::Above => {
                let cursor = self.grid.cursor.point;

                // If clearing more than one line.
                if cursor.line > 1 {
                    // Fully clear all lines before the current line.
                    self.grid.reset_region(..cursor.line);
                }
```
```text
# GitHub pull request 9098 file patch, alacritty_terminal/src/term/mod.rs
-                if cursor.line > 1 {
+                if cursor.line > 0 {
                     // Fully clear all lines before the current line.
                     self.grid.reset_region(..cursor.line);
```
```text
# GitHub issue 9112 body extract at 2026-12-20
alacritty_terminal: Term::new / Term::resize accept fewer than MIN_COLUMNS columns, then panic or never return on a wide character
```
```text
# GitHub issue 9142 title at 2026-12-20
Soundness: `alacritty_terminal::grid::Grid` `Deserialize` does not validate `raw.len <= raw.inner.len()`, causing OOB UB in `Storage::swap`
```
```text
# alacritty_terminal/src/term/mod.rs:36-40
/// Minimum number of columns.
///
/// A minimum of 2 is necessary to hold fullwidth unicode characters.
pub const MIN_COLUMNS: usize = 2;

/// Minimum number of visible lines.
pub const MIN_SCREEN_LINES: usize = 1;
```
- Command and environment:
  `nl -ba`,
  `sed` and `rg` source reads in the clone;
  `gh api` issue and pull request file reads;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **recorded limits**.
  The 0.26.0 tag has an off-by-one `ED 1` on the second line,
  no minimum-dimension clamp,
  per-character width for emoji sequences,
  an open serde deserialization soundness issue,
  and recent crash fixes only on master.
  The recording tests need the default serde feature,
  push and pull-request CI has no Linux job,
  and the crate always compiles its unused `tty` surface for a screen-reading test.

## Execution manifest (not run)

This manifest is written where the skill's external execution gate would come next.
No command in this section was run.

- Candidate,
  pinned revision,
  artifact checksums and clone origin:
  `alacritty_terminal` 0.26.0,
  tag `alacritty_terminal_v0.26.0`,
  tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  clone origin `https://github.com/alacritty/alacritty`,
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
  `vte` 0.15.0,
  tag `v0.15.0`,
  tag object `08b75acc8e3e852e44cd8514e795732f73aab924`,
  commit `3b3da71c34cc1256c7e20981cf03f8eb95e08ffc`,
  clone origin `https://github.com/alacritty/vte`,
  checksum `a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`.
  No artifact checksum exists for a source tree;
  a future execution records the built test binary SHA-256 and compiler version in the run's keep folder.
- Exact top-level command:
  none in this task.
  A future execution,
  only if separately authorized,
  would create a disposable consumer fixture crate depending on `alacritty_terminal` 0.26.0,
  feed the required sequences to `Term` through `Processor`,
  and run there:
  `cargo test --locked --offline`.
  Upstream-equivalent checks would run in a disposable clone at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`:
  `cargo test -p alacritty_terminal --locked`,
  `cargo test -p alacritty_terminal --no-default-features --locked`,
  and `cargo clippy -p alacritty_terminal --all-targets --locked`,
  with the Windows guest variant of the crate test if a guest is authorized.
  In this task none of those runs.
- Statically discovered lifecycle,
  generated,
  subprocess,
  plugin,
  native,
  Wasm and shell commands reachable:
  `alacritty_terminal` has no build script,
  no lifecycle script,
  no generated source and no Wasm target.
  Reachable dependency build scripts are `libc/build.rs` running `rustc --version` and,
  on FreeBSD only,
  `freebsd-version`;
  `rustix/build.rs` running `rustc` feature probes;
  `parking_lot_core/build.rs` emitting a sanitizer cfg;
  `serde/build.rs` running `rustc --version` and writing `private.rs` into `OUT_DIR`;
  and `signal-hook/build.rs`,
  which is a no-op with default features and would invoke `cc` on
  `src/low_level/extract.c` only with the non-default `extended-siginfo-raw` feature.
  `rustix` compiles inline x86-64 Linux `asm!` syscalls;
  `libc`,
  `miow` and `windows-sys` bind platform libc and Windows APIs.
  The candidate's own `tty` module can spawn shells through
  `Command::new` in `tty/unix.rs` and ConPTY in `tty/windows/conpty.rs`,
  but the screen-reading path through `Term` and `Processor` does not call it.
  The Windows TTY unit test spawns `cmd.exe` and kills it.
  The Unix TTY unit test calls `getpwuid_r`;
  other tests are in memory.
  The recording tests read `alacritty.recording`,
  `size.json`,
  `config.json` and `grid.json` from the clone under `tests/ref`;
  they reach no network.
  The consumer fixture test needs no shell spawn and no network.
- Files inspected to establish the tree:
  `Cargo.toml`,
  `Cargo.lock`,
  `README.md`,
  `LICENSE-MIT`,
  `LICENSE-APACHE`,
  `CONTRIBUTING.md`,
  `.github/workflows/ci.yml`,
  `.github/workflows/release.yml`,
  `alacritty_terminal/Cargo.toml`,
  `alacritty_terminal/CHANGELOG.md`,
  `alacritty_terminal/LICENSE-APACHE`,
  `alacritty_terminal/src/lib.rs`,
  `alacritty_terminal/src/event.rs`,
  `alacritty_terminal/src/event_loop.rs`,
  `alacritty_terminal/src/term/mod.rs`,
  `alacritty_terminal/src/term/cell.rs`,
  `alacritty_terminal/src/term/search.rs`,
  `alacritty_terminal/src/grid/mod.rs`,
  `alacritty_terminal/src/grid/resize.rs`,
  `alacritty_terminal/src/grid/row.rs`,
  `alacritty_terminal/src/grid/storage.rs`,
  `alacritty_terminal/src/grid/tests.rs`,
  `alacritty_terminal/src/index.rs`,
  `alacritty_terminal/src/selection.rs`,
  `alacritty_terminal/src/vi_mode.rs`,
  `alacritty_terminal/src/tty/mod.rs`,
  `alacritty_terminal/src/tty/unix.rs`,
  `alacritty_terminal/src/tty/windows/mod.rs`,
  `alacritty_terminal/src/tty/windows/child.rs`,
  `alacritty_terminal/src/tty/windows/conpty.rs`,
  `alacritty_terminal/tests/ref.rs`,
  `vte/src/ansi.rs`,
  `vte/src/lib.rs`,
  `vte/Cargo.toml`,
  and the manifests and build scripts of the direct dependency tarballs.
- Expected reads,
  writes,
  subprocesses,
  network endpoints and outputs:
  a future upstream build reads the clone,
  Cargo's locked crate sources and the toolchain;
  writes `target/` and dependency `OUT_DIR` generated files;
  runs Cargo,
  rustc,
  build scripts and the recording and unit tests.
  The Windows TTY test starts `cmd.exe` and kills it;
  the Unix TTY test reads the passwd entry.
  The consumer fixture reads its own test bytes and writes `target/`;
  it prints test results and produces no network traffic.
  Dependency fetching needs crates.io unless sources are vendored;
  after the separately inspected fetch phase the network is disabled.
  No network endpoint is reached by the library's screen-reading path.
- Container or VM image and digest:
  not pulled or run in this task.
  A future execution should use the newest CachyOS `latest` image this host
  runs for Linux x86-64 per the container base distro decision,
  with the image digest recorded before the run;
  use Alpine only on non-x86-64.
  A Windows x86-64 check would run in a guest under `mvm` only when authorized,
  with the guest image recorded.
  Record the actual image and digest in that run's evidence.
- Resource ceilings:
  default isolation planned:
  2 GiB memory,
  2 CPUs,
  256 processes,
  256 file descriptors,
  1 GiB scratch volume,
  and a per-test wall-clock ceiling held by the process or container boundary.
  The project brief requires at least 1,024 `TasksMax` for a Rust build scope,
  and the package tests may need a larger compile-time ceiling.
  These are planned ceilings only;
  no candidate run reached them.
- Credential,
  environment,
  home-directory,
  network and repository-mount policy:
  no ambient credentials;
  disposable `HOME` and `XDG_RUNTIME_DIR` inside the run scratch;
  `DBUS_SESSION_BUS_ADDRESS` unset;
  no real home directory mounted;
  repository mounted read-only for source inspection,
  with a private scratch fixture and target directory writable;
  network disabled after any separately inspected dependency-fetch phase;
  plain `git` only,
  never an absolute Git binary;
  no write to the main checkout's Git configuration.
- Success,
  failure,
  cleanup and stop conditions:
  success means the declared consumer test exits 0 and asserts the screen rows,
  cursor and scrollback for every required sequence,
  and the upstream crate test exits 0 with the expected test names in output;
  failure means a nonzero exit,
  missing expected test,
  unexpected output or screen,
  an undeclared subprocess,
  write or network endpoint,
  or any isolation ceiling hit;
  on failure stop,
  keep the full output in the scratch keep folder under a new name,
  update this manifest before another run;
  cleanup removes the disposable fixture and target directory and stops every process,
  unit or container the run started,
  and stops at the first undeclared behavior.

## Open questions

- Whether the tests need to answer terminal queries at all,
  or only forward the recorded output to the emulator and leave replies unanswered,
  is a design choice not settled here.
  A `VoidListener` discards replies;
  a shell that waits for DA or DSR needs the test listener to forward `Event::PtyWrite`.
- Whether the tests need `serde` snapshots of the grid,
  or can read text through `bounds_to_string`,
  decides whether the default `serde` feature and its open issue 9142 can be avoided with `default-features = false`.
- Whether the tests need cell attributes or only row text and cursor position
  affects whether cell iteration or `bounds_to_string` is the public read path.
- Whether the tests need a one-column terminal at any point is unsettled;
  the crate's `MIN_COLUMNS` is 2 and issue 9112 reports failure at that width.
- Whether the 0.26.0 off-by-one `ED 1`,
  per-character emoji width and unreleased master fixes matter to the sequence list is for finalist validation to test;
  no candidate execution was run.
- Finalist validation,
  scoring and recommendation are for other runs and the vet report.
- The PGP signatures on the tags were not verified,
  and Windows and Linux builds were not run in this task.

[planning]: ../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[handover]: ../handover/bash-prompt-to-replace-starship.md
[license-record]: ../decision/music-player-third-party-licenses.md
[brief-rules]: ../../package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md
[skill]: ../../.agents/skills/choosing-technology/SKILL.md
[cargo-precedent]: ../../package/before-enter/cli/Cargo.toml
[upstream]: https://github.com/alacritty/alacritty
[src-tree]: https://github.com/alacritty/alacritty/tree/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal
[src-manifest]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/Cargo.toml
[src-readme]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/README.md
[src-license-mit]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/LICENSE-MIT
[src-lock]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/Cargo.lock
[src-tests]: https://github.com/alacritty/alacritty/tree/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/tests
[src-tty]: https://github.com/alacritty/alacritty/tree/94e7c8874e526b1e67b349d9ba30ddf81669119e/alacritty_terminal/src/tty
[ci-workflow]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/.github/workflows/ci.yml
[release-workflow]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/.github/workflows/release.yml
[contributing]: https://github.com/alacritty/alacritty/blob/94e7c8874e526b1e67b349d9ba30ddf81669119e/CONTRIBUTING.md
[vte-tree]: https://github.com/alacritty/vte/tree/3b3da71c34cc1256c7e20981cf03f8eb95e08ffc
[vte-manifest]: https://github.com/alacritty/vte/blob/3b3da71c34cc1256c7e20981cf03f8eb95e08ffc/Cargo.toml
[unicode-width-tree]: https://crates.io/crates/unicode-width/0.2.2
[crate-page]: https://crates.io/crates/alacritty_terminal/0.26.0
[release-page]: https://github.com/alacritty/alacritty/releases/tag/v0.17.0
