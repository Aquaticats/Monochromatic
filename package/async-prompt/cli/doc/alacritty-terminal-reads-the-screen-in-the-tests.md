# alacritty_terminal reads the screen in async-prompt's tests

Adoption record for the terminal emulator library that the screen tests of
`package/async-prompt/cli` feed a shell session's output to and read the screen from.
Not final and not approved by the project.
This Pi run wrote and checked it on 2026-12-21;
no second-vendor or second-agent reviewer checked it.
Only the project declares work complete (rule `SGO`).

## Adopted candidate and version

- Candidate:
  `alacritty_terminal` `0.26.0`,
  the terminal core of the Alacritty terminal,
  from `https://github.com/alacritty/alacritty`.
- Version and revision:
  tag `alacritty_terminal_v0.26.0`,
  annotated tag object `062670ed8edc562c2f477afeafdd02471ceb3d0c`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  committed 2026-04-06T19:19:11Z,
  published to crates.io 2026-04-06T19:22:47Z.
- Artifact checksum:
  crates.io `alacritty_terminal` `0.26.0` SHA-256
  `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`.
- Crate metadata:
  `license = "Apache-2.0"`,
  workspace edition 2024,
  `rust-version = "1.85.0"`,
  and parser dependency `vte` `0.15.0` at tag `v0.15.0`,
  commit `3b3da71c34cc1256c7e20981cf03f8eb95e08ffc`.
- Provenance limit from the vet:
  the two annotated tag objects carry PGP signature blocks that the vet did not verify;
  tag,
  commit and crates.io checksum map the artifact to the audited source.

## Adoption date and authorizing answer

- Adoption date:
  2026-12-21.
- Authorizing request:
  the owner's answer on 2026-12-21 in
  [the owner answers][owner-answers],
  section `How the owner tries async-prompt, and the two libraries it builds on`,
  to the question "which library reads the shell's screen in the tests".
  The owner chose `alacritty_terminal (Recommended)` over `vt100` and `wezterm-term`.
  The option's text was:
  "The terminal core of the Alacritty terminal.
  Pros:
  handles every cursor-save form,
  reflows text on resize,
  and answers shell queries;
  matched tmux in all 72 non-resize Linux cases and on Windows;
  maintainers respond.
  Cons:
  a much larger dependency surface (it also compiles its tty and platform code);
  some fixes are on master but not yet released;
  its five resize cases differ from tmux,
  through documented reflow plus a gap in our harness."
- The question gave the equal-weight scores as
  `alacritty_terminal` 78.1,
  `vt100` 75.0 and `wezterm-term` 62.5,
  and said that weighting dependency surface at 2 or more puts `vt100` first.
  The owner's choice is the separate action request the skill's `Adoption boundary` waits for,
  and it settles the controlling C5 preference at baseline weight 1.
  A C5 weight of 2 through 5 would have ranked `vt100` first.

## Linked vet report and governing skill revision

- Linked vet report:
  [`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md`][vet-report],
  dated 2026-12-20,
  with compatibility fingerprint
  `c0529a184af9a729017442297655ae5b40bfdc02ae5d2aea15eead23c9c93976`.
  Its section `Status and lifecycle phase` records this adoption and points to this record.
- Candidate evidence file:
  [`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`][alacritty-evidence],
  holding the targeted source evidence,
  execution manifest,
  Linux and Windows finalist validation,
  and limits for `alacritty_terminal` `0.26.0`.
- Governing skill revision:
  [`.agents/skills/choosing-technology/SKILL.md`][skill],
  commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.claude/skills/choosing-technology/SKILL.md` copy has the same SHA-256.
  Its `Adoption boundary` section lists the fields this record carries.

## Hard constraints and frozen weights

The vet froze these hard constraints from the async-prompt design:

- H1:
  runs on Linux x86-64 and on Windows x86-64 for the PowerShell tests in a Windows guest.
- H2:
  is a development dependency of the Rust crate `package/async-prompt/cli`,
  used in tests only,
  and accepts a shell session's output bytes as a terminal input stream.
- H3:
  reads cursor save and restore (`ESC 7`,
  `ESC 8`,
  `CSI s`,
  `CSI u`),
  relative and absolute cursor moves,
  erase to end of line and of screen,
  line wrap at the right margin and the pending-wrap state,
  scrolling at the bottom row,
  a change of window size,
  wide and combining characters counted as `unicode-width` counts them,
  and bracketed paste and the queries shells send,
  answering or ignoring them without breaking the screen.
- H4:
  a test can read each row's text,
  the cursor's row and column,
  and the scrollback when the parser keeps one.
- H5:
  the source is inspectable,
  the license is compatible with `LGPL-3.0-or-later`,
  and any native or prebuilt artifact maps to source.
- H6:
  the dependency surface is built from crates.io source with the repository's Rust toolchain
  and adds no native toolchain step,
  build script,
  daemon,
  or test-time network use.

The vet froze these criteria before any candidate rating:

- C1 Cursor save and restore,
  movement,
  erase and scroll:
  frozen weight 5,
  audited baseline weight 1.
- C2 Line wrap,
  pending wrap,
  width counting and resize:
  frozen weight 5,
  audited baseline weight 1.
- C3 Bracketed paste and shell queries:
  frozen weight 3,
  audited baseline weight 1.
- C4 Test read API:
  frozen weight 4,
  audited baseline weight 1.
- C5 License,
  dependency surface,
  native code and build provenance:
  frozen weight 4,
  audited baseline weight 1.
- C6 Upstream tests,
  CI and fuzzing:
  frozen weight 3,
  audited baseline weight 1.
- C7 Maintenance responsiveness and release cadence:
  frozen weight 3,
  audited baseline weight 1.
- C8 Windows x86-64 support:
  frozen weight 4,
  audited baseline weight 1.

The weight-source audit found no owner decision or stated requirement setting a
priority for any criterion,
so the scoring baseline gives every criterion weight 1,
and the one-at-a-time sensitivity matrix raises each criterion from 1 through 5.
The owner's choice of `alacritty_terminal` settles C5 at baseline weight 1.
No criterion is removed from any denominator.

## Complete ranking and rejected alternatives

Baseline ranking at weight 1 for every criterion:

1.  `alacritty_terminal`,
    earned 25 of 32,
    normalized 78.1.
2.  `vt100`,
    earned 24 of 32,
    normalized 75.0.
3.  `wezterm-term` with `termwiz`,
    earned 20 of 32,
    normalized 62.5.

Adjacent-order reasons:

- `alacritty_terminal` leads `vt100` by 1 point because its higher C3,
  C6 and C7 ratings add 3 points over `vt100`,
  while `vt100`'s higher C5 rating adds 2 points;
  C1,
  C2,
  C4 and C8 tie.
- `vt100` leads `wezterm-term` by 5 points because it leads C1,
  C3,
  C4,
  C5,
  C6 and C7,
  while C2 and C8 tie.
- `wezterm-term` stays third in every defined one-at-a-time weight raise and confidence move.

Conditional ranking when C5 has weight 2 through 5:

1.  `vt100`,
    77.8 at weight 2,
    80.0 at weight 3,
    81.8 at weight 4,
    83.3 at weight 5.
2.  `alacritty_terminal`,
    75.0 at weight 2,
    72.5 at weight 3,
    70.5 at weight 4,
    68.8 at weight 5.
3.  `wezterm-term` with `termwiz`,
    58.3 at weight 2,
    55.0 at weight 3,
    52.3 at weight 4,
    50.0 at weight 5.

The C5 weight 2 through 5 order differs because `vt100`'s C5 rating 4 against
`alacritty_terminal`'s 2 gains at least 4 weighted points while every other criterion keeps weight 1,
and `vt100` still carries a C3,
C6 and C7 deficit of 3 points.
The owner's answer chose `alacritty_terminal`,
so the adopted order is the baseline ranking;
the conditional order remains the record of what a higher dependency-surface weight would have chosen.
For reference,
the historical combined weights 5,
5,
3,
4,
4,
3,
3 and 4 give `alacritty_terminal` 95 of 124 = 76.6,
`vt100` 94 of 124 = 75.8,
and `wezterm-term` 78 of 124 = 62.9.

### Rejected alternative: vt100

`vt100` `0.18.1` at tag `v0.18.1`,
commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
ranked second at baseline and first only when C5 has weight 2 through 5.
It has a smaller pure-Rust dependency surface,
releases through October 2026,
`ESC 7` and `ESC 8`,
and passing Linux and Windows validation.
It was rejected because the owner chose `alacritty_terminal` at baseline weight 1,
and its lower C3,
C6 and C7 ratings cost more under equal weights than its C5 advantage gains.
Its limits include absent `CSI s`,
`CSI u`,
`CSI a` and `CSI e`;
shell queries ignored rather than answered;
width changes that truncate or extend without reflow;
a pending-wrap cursor that can report a column equal to the screen width;
self-generated fixture snapshots;
one committer with unanswered recent pull requests and issues;
and failing `cargo deny` advisories in its dev-dependency tree.

### Rejected alternative: wezterm-term with termwiz

`wezterm-term` `0.1.0` and `termwiz` `0.24.0` in the `wezterm` repository at
commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`,
with published `termwiz` `0.23.3` lacking the screen model,
ranked third at baseline and third in every defined one-at-a-time test.
It passed finalist validation with a mature emulator state machine,
reflow,
and Linux and Windows consumer-boundary matches,
but its width rules diverge from `unicode-width` for cases such as U+17D8,
text-presentation emoji and some zero-width sequences;
`wezterm-term` is unpublished on crates.io;
its dependency surface is large,
with workspace path crates,
a `terminfo` code-generation build script,
a `finl_unicode` git dependency and many transitive crates;
and release publishing lags the repository with a large open issue backlog.
It was rejected for those limits and its lower score.

## Integration boundary

- Boundary:
  a test-only development dependency of `package/async-prompt/cli`,
  used by the screen tests in place of a live terminal or `tmux` capture.
  It adds no code to the shipped `async-prompt` binary,
  holds no credentials,
  opens no network connection,
  and runs no production process.
  The tests keep `portable-pty` for the pseudo-terminal and feed the captured bytes to
  `alacritty_terminal`.
- Entry points the tests use:
  `Term::new`,
  `vte::ansi::Processor::advance`,
  and `Term::resize`,
  with a `TermSize` of at least 2 columns and 1 line.
  An `EventListener` receives terminal replies:
  `VoidListener` discards them,
  while a shell that waits for DA or DSR needs replies forwarded as `Event::PtyWrite`.
- Read surface:
  row text through `Term::grid` cells with `Cell::c` and `Cell::zerowidth`,
  or through `Term::bounds_to_string`;
  the cursor through `Term::grid().cursor.point` and `input_needs_wrap`,
  or `renderable_content().cursor`;
  and scrollback through `history_size`,
  negative `Line` indices,
  `scroll_display` and `display_iter`.
- Build boundary:
  the crate has no `build.rs`,
  no C or assembly sources,
  no prebuilt artifact and no lifecycle script.
  Its `tty` module and platform FFI dependencies,
  including `libc`,
  `rustix` with Linux x86-64 inline syscall assembly,
  `miow` and `windows-sys`,
  compile even when only `Term` is used,
  because the crate has no feature to exclude them.
  Default feature `serde` enables `serde`,
  `bitflags/serde` and `vte/serde`;
  turning off default features drops the `serde` crates if the tests do not need grid snapshots.
- Integration state:
  this record makes no product,
  dependency,
  configuration or test change.
  Adding the dependency to `package/async-prompt/cli` remains a later code change.

## Migration

- Add `alacritty_terminal` `0.26.0` as a development dependency of
  `package/async-prompt/cli` through the repository's Rust dependency catalog and manifest,
  then regenerate the crate lockfile with the repository's normal workflow.
  Do not add it to the shipped binary's dependencies.
- Put the screen-reading adapter behind test support code so the tests feed captured
  shell bytes to one `Term` and read rows,
  cursor and scrollback from the boundary named in section `Integration boundary`.
  Choose the default or no-default feature set according to whether the tests need
  `serde` grid snapshots;
  `default-features = false` avoids the open issue 9142 when snapshots are not needed.
- Replace the `tmux` screen oracle in the Linux screen tests with this test-only parser,
  and use the same library for the Windows PowerShell tests through the Windows pseudo console.
  Existing layout tests that need no terminal keep their current path.
- Supply at least 2 columns and a listener in every test;
  forward query replies when a shell waits for them,
  and keep the test away from one-column widths because `Term::new` and `Term::resize`
  do not clamp to `MIN_COLUMNS` or `MIN_SCREEN_LINES`.
- Keep assertions about live post-resize `tmux` equality out of scope unless the consumed
  surface changes,
  as recorded in section `Revisit triggers`.

## Exit and rollback

- Reversibility:
  the dependency is confined to tests,
  so exit or rollback has no shipped-binary,
  user-data or release consequence.
  Remove the development dependency,
  its catalog entry and lockfile entry,
  and the test support adapter;
  restore the previous screen oracle (`tmux` capture on Linux and the chosen Windows probe)
  or another adopted library.
- If integration has not yet happened,
  exit is simply not adding the dependency.
- If tests depend on `alacritty_terminal`'s documented reflow,
  pending-wrap cursor representation or per-character width rules,
  revisit those assertions before switching,
  because they are the behaviors the vet recorded as differences from `tmux` and `unicode-width`.
- No data migration or runtime rollback step exists.

## Revisit triggers

- Resize behavior:
  revisit if async-prompt's tests begin asserting rows or cursor after a live window resize,
  or if the validation harness feeds shell bytes emitted on resize instead of missing them.
  The five `window-size-change` differences against `tmux` come from documented primary-grid reflow,
  the `input_needs_wrap` cursor convention and a harness capture gap;
  live post-resize screen equality is outside the consumed surface today.
- Serde soundness issue:
  the default `serde` feature derives `Deserialize` for `Grid`,
  and open issue 9142 reports an unchecked `raw.len` leading to out-of-bounds unsafety in `Storage::swap`.
  Revisit whether the tests need serde snapshots,
  keep default features off when they do not,
  and review again when the issue is fixed in a release.
- Unreleased master fixes:
  `ED 1` (`clear_screen` Above) is off by one on the second line in 0.26.0,
  with the fix on master only;
  issue 9112 reports panic or hang at one column with a wide character because dimensions are not clamped;
  and recent crash fixes merged after the 0.26.0 tag are also only on master.
  Revisit on the next release that carries these fixes,
  or if the tests need `ED 1` clearing lines before the second line,
  or need a one-column terminal.
- Width counting:
  the crate uses per-character `UnicodeWidthChar::width`,
  which differs from `UnicodeWidthStr::width` on emoji and variation-selector sequences.
  Revisit if the tests assert widths for those sequences against `unicode-width`.
- Dependency surface:
  the `tty` module and platform FFI crates always compile for a screen-reading consumer,
  and no feature excludes them.
  Revisit if build cost or audit surface becomes controlling,
  if a feature or release can exclude them,
  or if the relative weight of C5 changes from baseline weight 1.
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
- Test design choices:
  revisit when the tests settle whether terminal queries are answered or ignored,
  whether grid snapshots are needed,
  whether assertions use cell iteration or `bounds_to_string`,
  or whether a one-column terminal is needed.
- Maintenance:
  revisit if maintainer responses,
  merge latency or release cadence change,
  or if merged fixes continue to wait unreleased.

## What was done, checked and left open

- Done:
  read the Pi brief rules,
  the governing skill's `Adoption boundary`,
  [the owner answers][owner-answers] section quoted in section `Adoption date and authorizing answer`,
  the linked [vet report][vet-report],
  its [candidate evidence file][alacritty-evidence],
  and the [planning record][planning];
  wrote this adoption record and updated the vet report's section `Status and lifecycle phase`.
- Checked:
  every version,
  tag,
  tag object,
  commit,
  checksum,
  constraint,
  criterion,
  weight,
  rating,
  score,
  ranking reason and limit cited here against the vet report or its evidence file;
  the quoted owner answer against the decision record;
  the governing skill SHA-256 against both skill copies.
  No candidate code was built,
  no dependency was added,
  no test was run,
  and no measurement or timing was taken in this write.
- Left open:
  integration into `package/async-prompt/cli` is not done;
  the test-design choices named in section `Revisit triggers` remain open;
  the PGP tag signatures were not verified;
  the owner preferences left in the vet report's section `Unresolved preferences`
  other than the settled C5 weight remain;
  and no second-vendor or second-agent reviewer checked this record.
- Who did and who checked:
  this Pi run wrote and checked this record;
  no other hand checked it;
  the project has not declared the work complete (rule `SGO`).

[owner-answers]: ../../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md
[vet-report]: ../../../../doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md
[alacritty-evidence]: ../../../../doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md
[planning]: ../../../../doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[skill]: ../../../../.agents/skills/choosing-technology/SKILL.md
