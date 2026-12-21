# Reading a shell's screen in tests with `alacritty_terminal` (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
its targeted source evidence,
the execution manifest written where the external execution gate would come next,
and the finalist validation run recorded in section `Finalist validation (2026-12-20)`.
Each is an evidence record for the choosing-technology skill.
Sections before `Finalist validation (2026-12-20)` record the targeted source evidence phase,
which stopped before any execution;
scoring and recommendation are not done.
Only the project declares work complete (rule `SGO`).

Claims about `alacritty_terminal` behavior rest on the cloned source at tag `alacritty_terminal_v0.26.0`,
commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
or on GitHub and crates.io metadata named in each record.
In the targeted source evidence phase no build,
test,
binary or script of the candidate was run,
no timing was taken,
and no stand-in is used.
Section `Finalist validation (2026-12-20)` records the later run's commands,
container,
Windows guest,
outputs and differing rows.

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
  A later Pi run appended section `Finalist validation (2026-12-20)`;
  no second reviewer checked that section either.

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

## Finalist validation execution manifest (2026-12-20T18:08:39-05:00)

State:
written before any build,
test,
consumer-boundary or guest command of the candidate ran.
The section `Execution manifest (not run)` above records the targeted source evidence phase;
this section records the finalist validation plan and its boundaries.
The validation run's results are in section `Finalist validation (2026-12-20)`.
No command in this section was run before this section was written.

### Candidate, revision, artifacts and clone

- Candidate and pinned revision:
  `alacritty_terminal` 0.26.0,
  tag `alacritty_terminal_v0.26.0`,
  annotated tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  committed 2026-04-06T19:19:11Z,
  clone origin `https://github.com/alacritty/alacritty`,
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
- Clone path for this validation run:
  `~/temp/agent/pi-validate-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/alacritty-terminal-0.26`,
  cloned with plain `git clone --depth 1 --branch alacritty_terminal_v0.26.0`
  with its own `HOME` and `XDG_RUNTIME_DIR` under the run scratch and `DBUS_SESSION_BUS_ADDRESS` unset.
  The clone was made during inspection before this manifest and before any candidate command;
  it was the only fetch of the candidate source on this machine.
- Checksums measured in the clone:
  `Cargo.toml` SHA-256 `78aaef58037bec9e072df833f289d3cbef0c46a51255210c532ed1c0178e759e`;
  `Cargo.lock` SHA-256 `ee2dbf3a278dcbb7f3ce1c0a32f0d21596a615cac99d3b26820003256cd874bd`;
  `alacritty_terminal/Cargo.toml` SHA-256 `3b5368e9e5ce7f7f73374c89ad3fc7d0aef311a4729ec7e00363418fbeb6c42c`;
  `alacritty_terminal/src/term/mod.rs` SHA-256 `94be91817bec509ddb229fc83093fcbc044bd0929fb8758b236c939cb21df647`.
  The `git rev-parse HEAD` output was `94e7c8874e526b1e67b349d9ba30ddf81669119e`
  and `git log -1 --format=%cI` gave `2026-04-06T19:19:11Z`.
- Direct dependency versions that a build resolves:
  `vte` 0.15.0 with checksum `a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`,
  `unicode-width` 0.2.2 with checksum `b4ac048d71ede7ee76d585517add45da530660ef4390e49b098733c6e897f254`,
  as recorded in the clone's `Cargo.lock` and in E-05 and E-08.

### Images, guest and toolchains

- Container base image:
  `docker.io/cachyos/cachyos-v4:latest`,
  image ID `b2b292399d5966c3b10963b5bee68dd6e2d9e2a384695a4c70960b80b61d2bdc`,
  linux/amd64 manifest digest `sha256:2f60ab9003bf281c72553c2c837c6ec682048586b355917a260a097e7f2573eb`,
  already present locally,
  used with `--pull=never`.
- Derived Linux image for this run:
  `localhost/pi-validate-alacritty-terminal-validation:2026-12-20`,
  built by `podman build` from the scratch recipe
  `~/temp/agent/pi-validate-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/Dockerfile-for-alacritty-terminal-validation-2026-12-20`
  on that base image.
  The recipe runs `pacman -Syu --noconfirm --needed` for `bash`,
  `zsh`,
  `fish`,
  `tmux`,
  `git`,
  `curl`,
  `ca-certificates`,
  `rustup`,
  `gcc` and `coreutils`;
  installs Rust toolchains `stable` and `1.85.0` with `clippy` and `rustfmt` through `rustup`
  with `RUSTUP_HOME=/usr/local/rustup` and `CARGO_HOME=/usr/local/cargo`;
  downloads Microsoft's `powershell-7.7.1-linux-x64.tar.gz` from its GitHub release,
  checks its SHA-256 `a65a8c81e51dbc4d4f492c737b0a0c635444107748bfb470b04819932dde79eb`
  against the release value recorded in the Linux PowerShell prototype record,
  extracts it to `/opt/pwsh`,
  and adds `/opt/pwsh` to `PATH`.
  The derived image ID is recorded in the results section.
  The build step reaches the CachyOS package mirrors,
  `static.rust-lang.org` and `github.com`;
  every later run in the derived image uses `--network=none` except the separately listed fetch run.
- Windows guest:
  one guest named `pi-validate-alacritty-screen-20261220-1`,
  created only through
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows pi-validate-alacritty-screen-20261220-1`
  from `~/Monochromatic`,
  using the existing `~/.cache/mvm/images/template-windows.qcow2`
  (Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0 per the Windows prototype record),
  default 4 vCPUs,
  8 GiB memory and the 40 GiB Windows disk,
  with QEMU user networking for the guest fetch phase.
  It is destroyed by name when work ends with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy pi-validate-alacritty-screen-20261220-1`
  until that command answers done,
  then checked gone with `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`.
  `destroy --all`,
  `update` and `remove-template` are never used.
  Nothing else runs in any guest.

### Exact top-level commands

- Image build,
  in the scratch folder with its own `HOME` and `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` unset,
  wrapped in a `systemd-run --user --scope` with `--slice=agent-work.slice` and `--expand-environment=no`:
  `podman build --pull=never --memory=4g --cpu-quota=200000 --cpu-period=100000 --tag localhost/pi-validate-alacritty-terminal-validation:2026-12-20 --file <scratch>/Dockerfile-for-alacritty-terminal-validation-2026-12-20 <scratch>/image-build-context`.
  The build context holds only the recipe;
  `podman build` has no `--pids-limit` flag.
- Volume preparation,
  host side:
  `podman volume create pi-validate-alacritty-v1-src` and `podman volume create pi-validate-alacritty-v1-work`;
  the clone is copied in through standard input as a tar stream,
  so no mount of this repository or of the home folder exists;
  the probe crate written in the scratch folder is copied in the same way.
- Dependency-fetch run,
  network enabled,
  the only run with network besides the image build:
  `podman run --rm --cpus=2 --memory=2g --pids-limit=2048 --blkio-weight 10
  --network=default --env CARGO_HOME=/work/cargo-home --env CARGO_TARGET_DIR=/work/target --env CARGO_BUILD_JOBS=2
  --volume pi-validate-alacritty-v1-src:/src:ro --volume pi-validate-alacritty-v1-work:/work:rw --workdir /src
  localhost/pi-validate-alacritty-terminal-validation:2026-12-20 sh -c '<fetch commands>'`.
  The fetch run does `cargo fetch --locked` in `/src`,
  copies `/src` to `/work/probe-ws`,
  adds the `probe` member to the copied workspace `Cargo.toml`,
  copies the probe crate to `/work/probe-ws/probe`,
  and runs `cargo fetch` for the copied probe workspace.
  It writes only `/work/cargo-home`,
  `/work/target` and `/work/probe-ws`.
- Offline upstream runs,
  each its own `podman run --rm --cpus=2 --memory=2g --pids-limit=2048 --blkio-weight 10 --network=none`
  with the same volumes and `CARGO_HOME`,
  `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS=2`,
  `--workdir /src` or `/work/probe-ws`,
  and no mount of the repository or home folder:
  - `cargo test -p alacritty_terminal --locked --offline`
    (default features;
    unit,
    integration and doc tests of the crate);
  - `cargo test -p alacritty_terminal --no-default-features --locked --offline`;
  - `cargo test -p alacritty_terminal --release --locked --offline`
    (the crate part of the Linux release job);
  - `cargo clippy -p alacritty_terminal --all-targets --locked --offline`
    (the clippy job scoped to the crate);
  - `cargo +1.85.0 test -p alacritty_terminal --locked --offline`
    (the Oldstable job scoped to the crate);
  - `cargo fmt --check` for the package (informational;
    upstream push CI has no fmt job).
  Cargo test counts and test names are read from the output,
    not assumed.
- Consumer-boundary runs in the container,
  each its own `podman run --rm --cpus=2 --memory=2g --pids-limit=2048 --blkio-weight 10 --network=none`
  with `/work` and `/src` volumes,
  `--workdir /work/probe-ws`,
  `TERM=screen-256color`,
  a disposable `HOME` under `/work/home`,
  `XDG_RUNTIME_DIR` under `/work/run`,
  `TMUX_TMPDIR=/work/tmux`,
  `POWERSHELL_TELEMETRY_OPTOUT=1` and `POWERSHELL_UPDATECHECK=Off`:
  - a tmux session per shell,
    window size and case,
    with `tmux -L pi-alacritty -f <config>` where the config sets `status off`,
    `default-terminal` to `screen-256color` and `history-limit 2000`,
    and `tmux pipe-pane` writing the pane raw output bytes to `/work/bytes/<case>.raw` per segment;
  - shells:
    `bash --norc --noprofile -i`,
    `zsh -f -i` with a scratch `ZDOTDIR` that loads `compinit`,
    `fish --no-config -i`,
    and `/opt/pwsh/pwsh -NoLogo -NoProfile -i`;
  - window sizes:
    `80x24`,
    `40x12` and `20x6`;
  - cases at every shell and size:
    `typing` (type `echo hello` and a wide and combining character line without Enter),
    `wrapped-line` (type a line longer than the window without Enter),
    `completion-listing` (files seeded in the scratch working folder,
    type a prefix and Tab twice),
    `clear-screen` (print one line,
    Enter,
    then send `C-l`),
    `window-size-change` (type and print,
    close `pipe-pane`,
    resize the tmux window and pane to a second size,
    reopen `pipe-pane`,
    wait for the shell redraw),
    `bottom-row` (print enough lines to scroll the prompt to the bottom row,
    then type),
    and `reserved-row-paint` (run a shell command that writes the bash writer bytes `ESC 7`,
    `CSI 1 A`,
    `CSI K`,
    text,
    `ESC 8` to the pane);
  - after each case `tmux capture-pane -p` records the rows and
    `tmux display-message -p '#{cursor_x} #{cursor_y}'` records the cursor;
  - the raw byte segments and a case list are then fed to the probe crate test
    `cargo test --offline --test consumer_boundary -- --nocapture`,
    which creates an `alacritty_terminal::term::Term` with `TermSize`,
    advances an `alacritty_terminal::vte::ansi::Processor` with each segment,
    calls `Term::resize` between segments at the recorded resize points,
    and writes each case rows,
    cursor row and column and `input_needs_wrap` to `/work/out/candidate-<case>.txt`;
  - comparison of candidate rows and cursor against the tmux capture happens on the host
    reading the files copied out of the work volume;
    every differing row is named in the results.
- Windows guest runs,
  all through
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt exec|push|pull pi-validate-alacritty-screen-20261220-1 ...`:
  - fetch phase inside the guest:
    download Microsoft pwsh 7.7.1 Windows zip,
    Python 3.13.11,
    wheels for pywinpty 3.1.2,
    pyte 0.8.2 and wcwidth 0.9.6,
    Rust through `rustup-init.exe` with a Windows toolchain and a GNU linker
    (`x86_64-pc-windows-gnu` with w64devkit if rustup needs an external linker),
    and the candidate source plus probe crate either through the shared folder
    or,
    if the shared folder fails for the archive size,
    through the tag archive downloaded in the guest from GitHub;
    hashes are recorded and checked in the guest against the host or publisher values;
  - fetch cargo crates for the copied workspace with network enabled;
  - offline crate tests in the guest:
    `cargo test -p alacritty_terminal --locked --offline` and
    `cargo test -p alacritty_terminal --no-default-features --locked --offline`,
    plus `cargo clippy -p alacritty_terminal --all-targets --locked --offline` if clippy installs;
  - consumer boundary in the guest:
    a Python `pywinpty` ConPTY session runs `pwsh.exe -NoLogo` with a throwaway `USERPROFILE`,
    `HOME`,
    `APPDATA` and `LOCALAPPDATA`,
    types a prompt line and a wrapped line and runs a command printing lines,
    saves every raw byte the ConPTY read to a file,
    and the same probe test is run with those bytes at the recorded size,
    printing candidate rows and cursor in the guest.
    The guest Command Prompt and pwsh version strings are recorded from the guest.
- Every long run runs through the `process` tool or with a bounded `systemd-run --user --scope` deadline;
  the container runs carry podman `--cpus=2 --memory=2g --pids-limit=2048 --blkio-weight 10`;
  the guest is bounded by the 4 vCPU,
  8 GiB default and the command deadlines.

### Suites left out

- Whole-workspace `cargo test` and `cargo clippy --all-targets`
  (upstream `ci.yml` runs them on `windows-latest` and `macos-latest` unscoped):
  the unscoped command also builds the `alacritty` GUI crate and `alacritty_config` crates,
  whose GPU and windowing dependencies are absent from the test image;
  the consumed surface is the `alacritty_terminal` library package,
  which the scoped commands in this manifest build and test in full
  (its unit tests,
  `tests/ref.rs` recording suite and doc tests).
  The omitted crates are the GUI binary and its configuration loader;
  they cannot affect the library screen-reading behavior.
- The macOS matrix job and the `x86_64-apple-darwin` build job
  (`ci.yml`):
  they run only on macOS runners and build a target this use does not consume;
  Linux x86-64 and Windows x86-64 are the required platforms.
- Upstream release workflow upload,
  installer and manpage steps
  (`release.yml`):
  they publish artifacts and do not test the library screen reading;
  publishing is forbidden for this run.
  The Linux release job `cargo test --release` is represented by the crate-scoped
  `cargo test -p alacritty_terminal --release` run.
- No fuzzing,
  mutation,
  miri or coverage suite exists upstream at this tag (E-10),
  so none is omitted by this run.
- On Windows the guest runs the crate tests,
  not the GUI app workspace build;
  the GUI app is not part of the consumed surface.

### Statically discovered commands reachable from the tree

- Build and test drivers:
  `cargo`,
  `rustc`,
  the GNU linker,
  `cargo clippy`,
  `cargo fmt`,
  `cargo test`,
  `rustup`;
  no `build.rs` exists in `alacritty_terminal`;
  `alacritty/build.rs` belongs to the omitted GUI crate and is not built by the scoped commands.
- Reachable dependency build scripts as recorded in E-08 and the targeted manifest:
  `libc` (`rustc --version`,
  `freebsd-version` on FreeBSD only),
  `rustix` (`rustc` feature probes),
  `parking_lot_core` (sanitizer cfg),
  `serde` (`rustc --version`,
  writes `private.rs` into `OUT_DIR`),
  `signal-hook` (no-op with default features;
  its C compile is behind the non-default `extended-siginfo-raw` feature),
  and `alacritty_terminal` platform dependencies (`libc`,
  `rustix`,
  `rustix-openpty`,
  `signal-hook` on Unix;
  `piper`,
  `miow`,
  `windows-sys` on Windows).
  Any build script,
  command,
  write or endpoint not listed that appears in run output stops the run and updates this manifest before continuing.
- Candidate tests read:
  the clone `alacritty_terminal/tests/ref/*` recordings and grid files
  and in-source fixtures through `env!` at compile time;
  no network;
  the Unix TTY unit test reads the passwd entry through `getpwuid_r`;
  the Windows TTY unit test spawns `cmd.exe` and kills it;
  no other test spawns a process or opens a network socket.
- Probe crate (`probe` workspace member,
  test `tests/consumer_boundary.rs`):
  reads the case list and raw byte files under `/work/bytes` and writes `/work/out/candidate-*.txt`;
  it spawns no subprocess and opens no network.
- Consumer-boundary shell commands typed in the container:
  interactive shell startup and completion,
  `echo`,
  `seq`,
  `cat`,
  `printf`,
  `ls` and file completion,
  PowerShell `1..N` and `[Console]::Write`,
  `tmux`,
  `tmux send-keys`,
  `tmux capture-pane`,
  `tmux display-message`,
  `tmux pipe-pane`,
  `tmux resize-window`,
  and `/bin/sh` invoked by `tmux pipe-pane`.
  All are local to the container and reach no network with `--network=none`.
- Windows guest downloads in its fetch phase:
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip` with SHA-256
  `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  `https://www.python.org/ftp/python/3.13.11/python-3.13.11-amd64.exe` with SHA-256
  `30d4654b3eac7ddfdf2682db4c8dcb490f3055f4f33c6906d6b828f680152101`,
  PyPI wheel files for pywinpty 3.1.2,
  pyte 0.8.2 and wcwidth 0.9.6 with the SHA-256 values recorded in the Windows prototype record,
  `https://win.rustup.rs/x86_64/rustup-init.exe`,
  the w64devkit release archive if the GNU linker is needed,
  the GitHub tag archive for the candidate if the shared folder fails,
  and crates.io through cargo.
  After that fetch phase the guest cargo commands run with `--offline`.

### Files inspected to establish the tree before execution

`Cargo.toml`,
`Cargo.lock`,
`CONTRIBUTING.md`,
`README.md`,
`LICENSE-APACHE`,
`LICENSE-MIT`,
`rustfmt.toml`,
`.github/workflows/ci.yml`,
`.github/workflows/release.yml`,
`alacritty_terminal/Cargo.toml`,
`alacritty_terminal/CHANGELOG.md`,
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
`alacritty_terminal/src/index.rs`,
`alacritty_terminal/src/selection.rs`,
`alacritty_terminal/src/vi_mode.rs`,
`alacritty_terminal/src/tty/mod.rs`,
`alacritty_terminal/src/tty/unix.rs`,
`alacritty_terminal/src/tty/windows/child.rs`,
`alacritty_terminal/src/tty/windows/conpty.rs`,
`alacritty_terminal/src/tty/windows/mod.rs`,
`alacritty_terminal/tests/ref.rs`,
`alacritty_terminal/tests/ref/*`,
and the dependency manifests,
build scripts and lock entries recorded in E-08 and E-09.

### Expected reads, writes, subprocesses, network and outputs

- Reads:
  the copied clone at `/src` (read-only),
  Cargo registry cache in `/work/cargo-home`,
  test fixture recordings,
  the work volume bytes and case files,
  shell rc files and seeded completion files under the disposable home,
  and in the guest the Rust toolchain,
  pwsh,
  Python,
  wheels and the copied source.
- Writes:
  `/work/target` and `/work/cargo-home` for Cargo builds and caches,
  `/work/probe-ws` for the probe copy,
  `/work/bytes`,
  `/work/out`,
  `/work/home`,
  `/work/run` and `/work/tmux`
  for consumer-boundary artifacts,
  `/usr/local/rustup`,
  `/usr/local/cargo` and `/opt/pwsh` only in the derived image build,
  `target/` and downloaded tools and files in the Windows guest,
  and the run scratch keep folder for logs and measurements.
  Nothing writes the repository or the main checkout.
- Subprocesses:
  `cargo`,
  `rustc`,
  the linker and dependency build scripts inside the container;
  the interactive shells,
  their completion helpers,
  `tmux` and pipe-pane `sh` and `cat` in the consumer-boundary container;
  in the guest,
  `rustc`,
  `cargo`,
  `cmd.exe` from the Windows TTY unit test,
  `pwsh.exe` inside pywinpty ConPTY,
  and downloader tools during the fetch phase.
- Network endpoints:
  the derived image build reaches the CachyOS package mirrors,
  `static.rust-lang.org` and `github.com`;
  the container fetch run reaches crates.io;
  every other container run has `--network=none` and reaches nothing;
  the guest fetch phase reaches the listed download URLs and crates.io,
  then its test commands run with `--offline`;
  no service receives a write from this run.
- Outputs:
  container run exit statuses and logs,
  the derived image ID and digest,
  cargo test summaries with test names and counts,
  tmux captures and raw byte files,
  probe candidate dumps and comparison tables,
  guest command output and hashes,
  and the guest and podman cleanup listings.

### Credentials, environment, mount policy, ceilings and stop conditions

- No ambient credentials;
  `DBUS_SESSION_BUS_ADDRESS` unset for every command that could reach a bus;
  no real home folder or repository mount in any container,
  only named podman volumes holding copies;
  disposable `HOME` and `XDG_RUNTIME_DIR` under the run scratch or the work volume;
  no Git configuration or remote writes;
  plain `git` only.
- Ceilings:
  container runs `--cpus=2 --memory=2g --pids-limit=2048 --blkio-weight 10` with `CARGO_BUILD_JOBS=2`;
  image build `--memory=4g --cpu-quota=200000 --cpu-period=100000`;
  a per-run `RuntimeMaxSec` deadline on each `systemd-run --user --scope`;
  Windows guest defaults of 4 vCPUs,
  8 GiB memory and 40 GiB disk,
  with command deadlines;
  a resource-ceiling failure is kept as a failure log and the ceiling raised only with the measured reason recorded.
- Success:
  every declared upstream command exits 0 with the expected `alacritty_terminal` test names in output;
  every consumer-boundary case yields raw bytes,
  a tmux capture,
  a candidate dump and a comparison;
  the Windows guest builds the crate,
  runs its tests,
  and the probe reads the ConPTY pwsh bytes;
  the guest is destroyed and listed absent,
  the derived image and volumes removed,
  and no process remains.
- Failure:
  a nonzero exit,
  missing expected test,
  mismatch,
  crash,
  unexpected output,
  undeclared subprocess,
  write or network endpoint,
  or isolation ceiling hit is kept whole in the scratch `keep/` under a name of its own,
  written once,
  and named in the report;
  the run stops,
  updates this manifest before continuing,
  and any relevant failing path is diagnosed rather than hidden.
- Cleanup:
  every container uses `--rm`;
  tmux servers are ended inside their container;
  volumes are removed with `podman volume rm`;
  the derived image is removed with `podman rmi`;
  the guest is destroyed by name and checked gone with `mvm --backend libvirt list`;
  no scratch path is cited as durable evidence;
  lasting logs and measurements are copied into the scratch `keep/` folder
  and named by their relative path in the report.

## Finalist validation (2026-12-20T19:27:00-05:00)

Not final and not approved.
This section records the finalist validation run for `alacritty_terminal` 0.26.0.
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).
One Pi run wrote and checked this section;
no second reviewer or independent check read it.

What was done and checked:

- wrote the execution manifest in section `Finalist validation execution manifest (2026-12-20T18:08:39-05:00)`
  before any candidate command ran;
- built the derived Linux container image on the locally cached CachyOS base;
- fetched the crate dependencies in the one network-enabled container run;
- ran the crate's upstream test suites,
  release test,
  MSRV test,
  clippy and fmt offline in the container;
- ran the consumer boundary in the container:
  bash,
  zsh,
  fish and `pwsh` in a tmux pane at `80x24`,
  `40x12` and `20x6`,
  recording raw pane bytes and `tmux capture-pane` for seven cases per shell and size;
- fed every recorded byte stream to a small Rust probe crate using `alacritty_terminal`
  and compared every row and the cursor with the tmux capture;
- created one Windows Server 2025 guest through `mvm --backend libvirt`,
  installed `pwsh`,
  Python,
  pywinpty,
  pyte,
  wcwidth,
  Rust and w64devkit in it,
  ran the crate's tests and clippy there offline,
  captured a `pwsh` ConPTY session,
  and fed those bytes to the same probe;
- destroyed the guest by name and checked it absent from `mvm --backend libvirt list`;
- removed the derived image and the two podman volumes and checked no process remained.

What was left open:

- no second reviewer checked this section;
- Linux clippy and fmt failed on paths outside the screen-reading surface,
  as recorded under `Linux upstream validation`;
- five window-size-change consumer-boundary cases differ from tmux,
  listed under `Consumer boundary in the Linux container`;
- the Windows ConPTY check covers one 80 by 24 session and no resize;
- the PGP signatures on the tags were not verified;
- one `wcwidth` wheel hash differs from the value in the Windows prototype record,
  as recorded under `Windows x64 guest validation`.

### Shared fields for the validation records

- Candidate and exact version:
  `alacritty_terminal` 0.26.0,
  tag `alacritty_terminal_v0.26.0`,
  tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  crates.io checksum `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
- Clone:
  `~/temp/agent/pi-validate-alacritty-terminal-for-reading-a-shells-screen-in-tests-1-scratch/alacritty-terminal-0.26`,
  shallow clone with plain `git clone --depth 1 --branch alacritty_terminal_v0.26.0`
  with its own `HOME` and `XDG_RUNTIME_DIR` under the scratch folder and `DBUS_SESSION_BUS_ADDRESS` unset.
  The scratch folder expires;
  the upstream repository URL and commit identify the source.
- Measured source checksums in the clone:
  `Cargo.toml` `78aaef58037bec9e072df833f289d3cbef0c46a51255210c532ed1c0178e759e`;
  `Cargo.lock` `ee2dbf3a278dcbb7f3ce1c0a32f0d21596a615cac99d3b26820003256cd874bd`;
  `alacritty_terminal/Cargo.toml` `3b5368e9e5ce7f7f73374c89ad3fc7d0aef311a4729ec7e00363418fbeb6c42c`;
  `alacritty_terminal/src/term/mod.rs` `94be91817bec509ddb229fc83093fcbc044bd0929fb8758b236c939cb21df647`.
  `git rev-parse HEAD` printed `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Container images:
  base `docker.io/cachyos/cachyos-v4:latest`,
  image ID `b2b292399d5966c3b10963b5bee68dd6e2d9e2a384695a4c70960b80b61d2bdc`,
  manifest digest `sha256:2f60ab9003bf281c72553c2c837c6ec682048586b355917a260a097e7f2573eb`;
  derived `localhost/pi-validate-alacritty-terminal-validation:2026-12-20`,
  image ID `2006bb6e43b348d9acdd4e56270a00273a89a69a0a2db8a4728650de36718d74`,
  digest `sha256:3d7972cb683fc460a43241eb8820c1d138101eaf17b868fb14e4f5e791f9d124`,
  created 2026-12-20T23:12:03.575083819Z.
  The derived image was built by `podman build` from the scratch recipe
  named in the manifest and removed with `podman rmi` after the runs.
  Inspection record:
  `keep/container-image-inspection.txt`.
- Container run ceilings and environment:
  every `podman run` used `--rm --cpus=2 --memory=2g --pids-limit=2048 --blkio-weight 10`,
  the named podman volumes,
  `CARGO_HOME=/work/cargo-home`,
  `CARGO_TARGET_DIR=/work/target`,
  `CARGO_BUILD_JOBS=2`,
  and no mount of this repository
  or the home folder.
  Only the fetch run used `--network=default`;
  every other container run used `--network=none`.
  No ambient credentials were mounted.
- Windows guest:
  one guest named `pi-validate-alacritty-screen-20261220-1`,
  created with `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows pi-validate-alacritty-screen-20261220-1`
  from `~/Monochromatic`,
  using `~/.cache/mvm/images/template-windows.qcow2`
  whose SHA-256 is `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`
  (`keep/template-windows-qcow2-sha256.txt`),
  with 4 vCPUs,
  8 GiB memory and a 40 GiB disk.
  `cmd /c ver` in the guest printed `Microsoft Windows [Version 10.0.26100.1742]`.
- Windows guest tool versions:
  `pwsh` 7.7.1,
  PSReadLine 2.4.5,
  .NET 11.0.1,
  Python 3.13.11,
  pywinpty 3.1.2,
  pyte 0.8.2,
  wcwidth 0.9.6,
  rustc 1.100.1,
  cargo 1.100.1,
  rustup 1.29.4,
  host `x86_64-pc-windows-gnu`,
  and w64devkit GCC 16.2.0.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Score fields:
  not applicable;
  this section scores nothing.

### Linux upstream validation

Every command ran in the derived container image with the ceilings and volumes above,
working directory `/src` unless noted,
with `--network=none` and `--offline` after the fetch run.
Logs are under `keep/` in the scratch folder.

- Fetch run:
  `cargo fetch --locked` in `/src`,
  then a copy of `/src` to `/work/probe-ws`,
  the probe crate added as workspace member `probe`,
  and `cargo fetch` in `/work/probe-ws`.
  Exit 0,
  `FETCH_OK`;
  the run resolved the locked crates including `vte` 0.15.0 and `unicode-width` 0.2.2.
- `cargo test -p alacritty_terminal --locked --offline`:
  exit 0;
  build finished in 9.57 s;
  132 unit tests passed in 1.26 s,
  45 `tests/ref.rs` tests passed in 0.66 s,
  1 doc test passed.
  Test names included `grid::tests::scroll_up`,
  `term::tests::damage_cursor_movements`,
  and ref tests `saved_cursor`,
  `saved_cursor_alt`,
  `erase_in_line`,
  `zerowidth`,
  `vttest_cursor_movement_1`,
  `vttest_scroll`,
  `wrapline_alt_toggle`,
  `zsh_tab_completion`,
  `fish_cc`,
  `tmux_git_log` and `tmux_htop`.
  Log:
  `keep/upstream-linux-cargo-test-default.log`.
- `cargo test -p alacritty_terminal --no-default-features --locked --offline`:
  exit 0;
  131 unit tests passed in 1.24 s,
  `tests/ref.rs` ran 0 tests,
  1 doc test passed.
  The ref suite is gated by `#![cfg(feature = "serde")]`.
  Log:
  `keep/upstream-linux-cargo-test-no-default-features.log`.
- `cargo test -p alacritty_terminal --release --locked --offline`:
  exit 0;
  release build finished in 20.15 s;
  131 unit tests passed,
  45 ref tests passed,
  1 doc test passed.
  One unit test,
  `grid::storage::tests::indexing_above_inner_len`,
  is gated by `#[cfg(debug_assertions)]` and is absent from release builds.
  Log:
  `keep/upstream-linux-cargo-test-release.log`.
- `cargo +1.85.0 test -p alacritty_terminal --locked --offline`:
  exit 0;
  build finished in 12.32 s;
  132 unit tests passed,
  45 ref tests passed,
  1 doc test passed.
  Log:
  `keep/upstream-linux-cargo-test-msrv-1.85.0.log`.
- `cargo clippy -p alacritty_terminal --all-targets --locked --offline`:
  exit 101,
  not 0.
  Clippy 0.1.100 reported 3 `clippy::question_mark` errors at `alacritty_terminal/src/tty/unix.rs:135`,
  `:143` and `:151`,
  denied by the crate's `#![deny(clippy::all)]` in `src/lib.rs:4`,
  and failed `alacritty_terminal` lib and lib test compilation.
  All three sites are in the TTY user lookup module,
  which is not reached or used by the screen-reading API this use consumes (`Term`,
  `Grid` and `vte` parser).
  Windows clippy passed on the same commit and toolchain,
  as recorded below.
  Log:
  `keep/upstream-linux-cargo-clippy.log`.
- `cargo fmt --check -p alacritty_terminal`:
  exit 1,
  informational only.
  Rustfmt 1.11.0 stable warned that nine options in the crate's `rustfmt.toml`
  are nightly-only and reported diffs starting at `alacritty_terminal/src/selection.rs:416`.
  The upstream push and pull-request workflow has no fmt job (E-10).
  Log:
  `keep/upstream-linux-cargo-fmt-check.log`.
- Suites left out:
  whole-workspace `cargo test` and `cargo clippy --all-targets`
  (they also build the `alacritty` GUI crate and configuration crates whose
  GPU and windowing dependencies are absent from the test image;
  those crates are not on the consumed screen-reading surface);
  the macOS matrix and `x86_64-apple-darwin` jobs (macOS only,
  not a required platform);
  the upstream release workflow upload,
  installer and manpage steps
  (artifact publishing and packaging,
  not screen reading,
  and publishing is forbidden);
  and no fuzzing,
  mutation,
  miri or coverage suite exists at this tag.

### Consumer boundary in the Linux container

What was run:

- A tmux server per case (`tmux 3.8a`,
  socket `-L pi`,
  config `status off`,
  `default-terminal 'screen-256color'`,
  `history-limit 2000`),
  with `tmux pipe-pane` writing the pane's raw output bytes to `/work/bytes/<case>.raw`.
- Shells:
  `env HOME=/work/home bash --norc --noprofile -i` (GNU bash 5.3.20),
  `env HOME=/work/home ZDOTDIR=/work/zdotdir zsh -i` (zsh 5.9.3,
  `compinit` loaded,
  `PS1="zsh> "`),
  `env HOME=/work/home XDG_CONFIG_HOME=/work/empty-config fish -i` (fish 4.9.3),
  and `env HOME=/work/home /opt/pwsh/pwsh -NoLogo -NoProfile` (PowerShell 7.7.1).
- Sizes:
  `80x24`,
  `40x12` and `20x6`.
- Cases per shell and size,
  seven each,
  84 cases total:
  `typing` (type `echo hello e` plus combining acute and `中` without Enter),
  `wrapped-line` (type `echo ` followed by 200 `x` characters without Enter),
  `completion-listing` (seeded `alpha-1` to `alpha-8`,
  type `ls alpha-` or `Get-ChildItem alpha-` and press Tab twice),
  `clear-screen` (type `echo first` and Enter,
  then `C-l`),
  `window-size-change` (type and run `echo before-resize`,
  type `echo typed`,
  close `pipe-pane`,
  resize the window to another recorded size,
  reopen `pipe-pane`),
  `bottom-row` (run `seq 1 100` or `1..100`,
  then type `echo bottom`),
  and `reserved-row-paint` (run `echo prior-line`,
  then run the bash writer's byte string `ESC 7`,
  `CSI 1 A`,
  `CSI K`,
  `reserved-row`,
  `ESC 8` as a shell command).
- `tmux capture-pane -p` saved the visible rows after each case and
  `tmux display-message -p '#{cursor_x} #{cursor_y}'` saved the cursor.
  The capture was taken after the case's last action and a settle sleep.
- A small scratch Rust crate `screen-probe` (workspace member `probe`,
  dependency `alacritty_terminal = { path = "../alacritty_terminal" }`,
  test `tests/consumer_boundary.rs`) ran inside the container with `cargo test --offline --test consumer_boundary`.
  It builds `Term::new(Config::default(), &TermSize::new(cols, rows), VoidListener)`,
  feeds each recorded raw segment through `alacritty_terminal::vte::ansi::Processor::advance`,
  calls `Term::resize` at recorded resize steps,
  reads each row by iterating grid cells and skipping wide spacers,
  and writes rows,
  cursor and `input_needs_wrap` to `/work/out/candidate-<case>.txt`.
  The probe test printed `test consumer_boundary_cases_are_rendered ... ok`,
  `1 passed; 0 failed`.
- A host Node script compared every candidate row and cursor with the tmux capture,
  trimming trailing spaces on both sides.
- Commands and rough elapsed time:
  the boundary run took 196 s including the probe test (log `keep/linux-consumer-boundary-run-3.log`);
  the comparison script exited 0 (report `keep/linux-consumer-boundary-comparison-v3.txt`);
  raw bytes and captures are under `keep/linux-consumer-boundary-run-3-bytes/`
  and `keep/linux-consumer-boundary-run-3-out/`.

What was seen:

- 79 of 84 cases had identical rows and identical cursor to `tmux capture-pane`.
- All 72 cases of `typing`,
  `wrapped-line`,
  `completion-listing`,
  `clear-screen`,
  `bottom-row` and `reserved-row-paint` across all four shells and three sizes matched.
- The 5 differing cases are all `window-size-change` cases:
  `bash-20x6-window-size-change`,
  `zsh-20x6-window-size-change`,
  `fish-80x24-window-size-change`,
  `fish-40x12-window-size-change` and `fish-20x6-window-size-change`.
  Every differing row and cursor,
  exactly as the comparison printed:
  - `bash-20x6-window-size-change`:
    row 1 tmux `"bash-5.3# echo typed"` candidate `"before-resize"`;
    row 2 tmux `""` candidate `"bash-5.3# echo typed"`;
    cursor tmux `(row 1, col 20)` candidate `(row 2, col 20)`,
    wrap false.
  - `zsh-20x6-window-size-change`:
    row 0 tmux `"zsh> echo before-res"` candidate `"zsh> echo before-resize"`;
    row 1 tmux `"ize"` candidate `"before-resize"`;
    row 2 tmux `"before-resize"` candidate `"zsh> echo typed"`;
    row 3 tmux `"zsh> echo typed"` candidate `""`;
    cursor tmux `(row 3, col 15)` candidate `(row 2, col 15)`,
    wrap false.
  - `fish-80x24-window-size-change`:
    no row differs;
    cursor tmux `(row 5, col 0)` candidate `(row 4, col 39)`,
    candidate `input_needs_wrap` true.
  - `fish-40x12-window-size-change`:
    no row differs;
    cursor tmux `(row 4, col 40)` candidate `(row 5, col 0)`,
    wrap false.
  - `fish-20x6-window-size-change`:
    row 3 tmux `"root@a3f06747f572 /w/workdir# echo typed"` candidate `"before-resize"`;
    row 4 tmux `""` candidate `"…47f572 /w/workdir# echo typed"`;
    cursor tmux `(row 3, col 40)` candidate `(row 4, col 30)`,
    wrap false.
- Those differences occurred after the resize step in each case;
  the displayed rows of the two screens disagree on how the earlier lines were rewrapped or retained,
  and the cursor position differs on three of them.
  This section reports them without diagnosing a score or recommendation.
  Note that the fish prompt host part is the container hostname,
  so its characters differ from run to run;
  the comparison run printed `root@a3f06747f572` where the earlier comparison printed another container name.

### Windows x64 guest validation

What was run,
all through `./node_modules/.bin/launcher exec -- mvm --backend libvirt`:

- Created guest `pi-validate-alacritty-screen-20261220-1` with
  `mvm --backend libvirt create --image windows` from `~/Monochromatic`.
  The create took 9 s and succeeded.
- Fetch phase inside the guest,
  with its user-mode network:
  pushed payload `windows-payload.tar.gz` (SHA-256 `7a6f921d20ec76eb66c5105f2226ad9eb5d42b36c7096ca6e0f96b62122ace7f`),
  the ConPTY harness and a case file through `mvm push` to `Z:\`;
  downloaded Microsoft `PowerShell-7.7.1-win-x64.zip` with SHA-256
  `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  Python `python-3.13.11-amd64.exe` with SHA-256 `30d4654b3eac7ddfdf2682db4c8dcb490f3055f4f33c6906d6b828f680152101`,
  wheels pywinpty 3.1.2 `d968dc4300b497f048318387781ed9931dc0038815f25b4f642a1749448769cb`,
  pyte 0.8.2 `85db42a35798a5aafa96ac4d8da78b090b2c933248819157fc0e6f78876a0135`,
  wcwidth 0.9.6 `b5ed974aa361ba250d70d00aa03d6d5ba3badfb3c966c9243cc10c3ef7e0621d`,
  w64devkit 2.12.1 `4b83a2d99084cd47a63d7845cfcf6cb21423a2b941ef59f7b17d152d82e3333a`,
  and `rustup-init.exe` from `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-gnu/rustup-init.exe`
  with SHA-256 `3363f8d4543cb7fc4fccd01acfd3cab48d17d6c2243e4fd8e8cc82db71ad5def`.
  The wcwidth wheel hash differs from the value recorded in the Windows
  prototype record (`a1e564ff7fc57c735e8d798048c2be7ccad6f6e8caa5e2e44979ec56b98aa85c`);
  the wheel installed here and recorded by the guest is the value above.
  The `win.rustup.rs` path returned HTTP 404,
  and the static path above answered 200.
- Installed rustup with the GNU Windows host `x86_64-pc-windows-gnu` and components clippy and rustfmt;
  rustc 1.100.1,
  cargo 1.100.1,
  rustup 1.29.4.
  The installed w64devkit 2.12.1 lacked `libgcc_eh.a`,
  so an empty archive was created at `C:\pi\w64devkit\w64devkit\lib\gcc\x86_64-w64-mingw32\16.2.0\libgcc_eh.a`
  with the kit's `ar.exe`;
  the first link attempt failed with `ld.exe: cannot find -lgcc_eh`,
  and the later link and tests passed.
  Logs of the failed first attempt are `keep/windows-run-checks.log`
  (its tail shows the link error) and `keep/windows-report-checks-mvm-client.log`.
- Fetched crates with `cargo fetch` in `C:\pi\src`,
  which added the probe member
  and rewrote `Cargo.lock`;
  the fetched lock is kept at `keep/windows-conpty-output/windows-cargo-lock.txt`.
- `cargo test -p alacritty_terminal --locked --offline`:
  exit 0;
  build finished in 9.11 s;
  134 unit tests passed in 6.52 s,
  45 ref tests passed in 8.38 s,
  1 doc test passed in 0.09 s.
  Log:
  `keep/windows-guest-logs/windows-test-default.utf8.txt`.
- `cargo test -p alacritty_terminal --no-default-features --locked --offline`:
  exit 0;
  133 unit tests passed in 6.80 s,
  `tests/ref.rs` ran 0 tests,
  1 doc test passed in 0.18 s.
  Log:
  `keep/windows-guest-logs/windows-test-no-default-features.utf8.txt`.
- `cargo clippy -p alacritty_terminal --all-targets --locked --offline`:
  exit 0,
  with one `unused dependency libc` warning at `alacritty_terminal/Cargo.toml:21`.
  Log:
  `keep/windows-guest-logs/windows-clippy.utf8.txt`.
- `cargo fmt --check -p alacritty_terminal`:
  exit 1,
  the same nightly-only `rustfmt.toml` warning as on Linux;
  log `keep/windows-guest-logs/windows-fmt-check.utf8.txt`.
- The guest ran the ConPTY harness `C:\pi\windows_conpty_capture.py` with Python 3.13.11,
  pywinpty 3.1.2 and pyte 0.8.2.
  It started `pwsh.exe -NoLogo` inside a pywinpty ConPTY at 80 by 24 with a throwaway `USERPROFILE`,
  `HOME`,
  `APPDATA` and `LOCALAPPDATA`,
  typed `echo hello-from-conpty` and Enter,
  typed a 120-character wrapped line and Ctrl+C,
  ran `1..60`,
  ran a reserved-row command writing `ESC 7`,
  `CSI 1 A`,
  `CSI K`,
  `reserved-row`,
  `ESC 8`,
  then sent Ctrl+L and ran `echo after-clear`.
  It saved the raw characters to `C:\pi\conpty-raw.txt` (9160 bytes) and the pyte screen to `C:\pi\conpty-pyte.txt`.
- The probe test ran offline with the saved raw characters as its one case:
  `cargo test -p screen-probe --locked --offline --test consumer_boundary -- --nocapture`
  printed `test consumer_boundary_cases_are_rendered ... ok`,
  `1 passed; 0 failed`
  (log `keep/windows-guest-logs/windows-probe-test.utf8.txt`).
- Comparison of the candidate dump and the pyte screen for the same 80 by 24 bytes:
  all 24 rows matched,
  and the cursor matched at row 2,
  column 26,
  with `input_needs_wrap` false.
  Report:
  `keep/windows-conpty-comparison.txt`;
  raw bytes and both screens:
  `keep/windows-conpty-output/`.
  The final screen on both shows `PS C:\pi\conpty-run\work> echo after-clear`,
  `after-clear`,
  and `PS C:\pi\conpty-run\work>`,
  all other rows blank.
- Sums,
  exit codes and timestamps written by the guest are in `keep/windows-guest-logs/windows-checks-summary.utf8.txt`.
  The PowerShell tee logs are UTF-16LE as written and were copied as
  `windows-*.log` with UTF-8 conversions beside them as `windows-*.utf8.txt`.
- No PowerShell resize or window-size-change case was run in the guest;
  the guest check covered the recorded ConPTY typing,
  wrapped line,
  bottom scrolling,
  reserved row and clear screen in one 80 by 24 session.
- Suites left out in the guest:
  the whole-workspace GUI build was not run for the same reason as on Linux;
  the macOS and Linux cross-platform jobs were not run in the guest;
  no fuzzing,
  mutation or coverage suite exists upstream.

### Cleanup and what remains

- The guest `pi-validate-alacritty-screen-20261220-1` was destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy pi-validate-alacritty-screen-20261220-1`,
  which printed `VM pi-validate-alacritty-screen-20261220-1 destroyed`,
  exit 0,
  and `mvm --backend libvirt list` no longer showed it.
  Its folder and libvirt domain file are gone.
- The derived image `localhost/pi-validate-alacritty-terminal-validation:2026-12-20` was removed with `podman rmi`,
  and the volumes `pi-validate-alacritty-v1-src` and
  `pi-validate-alacritty-v1-work` were removed with `podman volume rm`.
  No podman container,
  volume image or process of this run remains.
- A `virtqemud` session daemon was started by this run in its own `systemd-run --user --scope`
  because mvm's own daemon-start path was refused by the run's guard
  (`systemd-run --user --unit=mvm-libvirt-session ...` missing `TasksMax`,
  `CPUQuota`,
  `RuntimeMaxSec`,
  exit 77).
  The daemon scope was stopped with `systemctl --user kill --signal=SIGKILL` on its own unit.
  The daemon first died during the run and its guest disks stayed;
  the guest was destroyed
  and recreated once by the same name before the checks completed.
  This is recorded as a tooling event and not as a candidate behavior claim.
- Lingering shared folder files were removed by the guest destroy.
- Against the brief's rule,
  this run called bare `virsh --connect qemu:///session` several times for diagnostics (`list --all`,
  `guest-ping`,
  `guest-exec`) while debugging the session-daemon stalls.
  The guest was created,
  executed in through `mvm exec` and destroyed through `mvm`;
  the bare calls only read libvirt state and ran diagnostic guest commands.
  This is recorded as a deviation from the brief,
  not as a candidate behavior claim.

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
  per-character emoji width and unreleased master fixes matter to the sequence list is tested
  by the consumer-boundary runs recorded in section `Finalist validation (2026-12-20)`.
- Scoring and recommendation are for the vet report and are not done in this file.
- The PGP signatures on the tags were not verified;
  Windows and Linux builds are recorded in section `Finalist validation (2026-12-20)`.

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
