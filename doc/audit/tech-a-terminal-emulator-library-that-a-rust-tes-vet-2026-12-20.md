# vt100 as a terminal emulator library for reading a shell's screen in tests: technology vet (2026-12-20)

Not final and not approved by the project.
This report issues no single recommendation because a weight preference decides the winner.
All three finalists passed finalist validation and were scored.
The report records the baseline ranking,
conditional rankings and the controlling preference.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  report created 2026-12-20 with context,
  frozen criteria,
  candidate ledger,
  screening for `vt100`,
  targeted source evidence for `vt100`,
  the external execution manifest,
  and finalist validation evidence for `vt100`;
  updated 2026-12-21 with equal-depth resize diagnosis for `alacritty_terminal`,
  validation outcome and provisional scoring for `alacritty_terminal`,
  and `wezterm-term` with `termwiz` recorded as validation still running;
  updated again 2026-12-21 with `wezterm-term` with `termwiz` validation outcome,
  scoring of all three finalists,
  weight-source audit with weight 1 baseline,
  full one-at-a-time weight matrix and confidence moves,
  conditional rankings and the controlling preference;
  updated 2026-12-21 with the owner's choice of `alacritty_terminal`
  and the lifecycle phase Adopted,
  recorded at
  [`package/async-prompt/cli/doc/alacritty-terminal-reads-the-screen-in-the-tests.md`](../../package/async-prompt/cli/doc/alacritty-terminal-reads-the-screen-in-the-tests.md);
  not final and not approved.
- Lifecycle phase in this revision:
  Adopted (skill phase 9):
  the owner chose `alacritty_terminal` on 2026-12-21
  in answer to the question in section `How the owner tries async-prompt, and the two libraries it builds on` of
  [the owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  choosing `alacritty_terminal (Recommended)` over `vt100` and `wezterm-term`.
  The choice settles the controlling C5 preference at baseline weight 1.
  The adoption record is
  [`package/async-prompt/cli/doc/alacritty-terminal-reads-the-screen-in-the-tests.md`](../../package/async-prompt/cli/doc/alacritty-terminal-reads-the-screen-in-the-tests.md).
  Product code,
  dependencies,
  configuration and tests change only in later work.
- Candidate ownership:
  this report owns the scoring and records the finalist validation outcomes for all three named finalists from the linked evidence files
  without editing those files.
- Recommendation and scoring:
  The vet report issued no recommendation while the controlling preference was unanswered;
  the owner's choice of `alacritty_terminal` on 2026-12-21 matches the baseline weight 1 ranking.
  The conditional ranking and its controlling preference remain recorded in section `Recommendation and terminal result`.
  Baseline scores with weight 1 for every criterion are
  `alacritty_terminal` 25 / 32 = 78.1,
  `vt100` 24 / 32 = 75.0,
  and `wezterm-term` with `termwiz` 20 / 32 = 62.5.
  With C5 at weight 2 through 5 the order reverses to
  `vt100`,
  `alacritty_terminal`,
  `wezterm-term`;
  the historical combined weights give `alacritty_terminal` 76.6,
  `vt100` 75.8 and `wezterm-term` 62.9.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  the accepted planning record
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  the repository licence and third-party licence decision,
  and repository precedent;
  froze context,
  hard constraints,
  criteria and weights;
  computed the compatibility fingerprint;
  checked for prior reports with the same subject slug;
  recorded discovery and the candidate ledger;
  screened `vt100` on crates.io,
  GitHub metadata and repository manifests;
  cloned `vt100` at tag `v0.18.1`
  (commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`);
  read its parser,
  grid,
  row,
  cell,
  screen,
  capture,
  callback and term source;
  unpacked the `vte` `0.15.0` crates.io tarball to read its manifest;
  read its tests and CI workflow;
  sampled its issues,
  pull requests and commits with `gh`;
  wrote the external execution manifest,
  then ran finalist validation for `vt100`:
  a fresh clone and checksum check,
  a derived resource-bounded Linux container,
  dependency and advisory fetch,
  default and non-default CI-equivalent suites,
  a four-shell consumer boundary with raw pseudo-terminal captures compared with `tmux` rows and cursor,
  and one Windows x86-64 guest build,
  test run and pseudo-console consumer boundary,
  all recorded in section `Finalist validation for vt100`;
  diagnosed `alacritty_terminal`'s five `window-size-change` differences at the same depth as `vt100`'s two,
  from its resize source and the printed rows and cursors,
  and decided from the async-prompt design whether live window resize is a consumed surface;
  applied the skill's one `Finalist validation` rule to both candidates;
  scored `alacritty_terminal` against the frozen criteria and weights;
  ran the one-at-a-time sensitivity analysis over the two provisionally scored finalists;
  recorded `wezterm-term` with `termwiz` as validation still running instead of rejected;
  wrote pros and cons for every named finalist;
  left final ranking and recommendation open until `wezterm-term` validation finishes;
  then recorded `wezterm-term` with `termwiz` as passing finalist validation
  from its committed evidence after its Windows run finished;
  scored all three against the frozen criteria;
  audited every frozen weight for a reported source and found none,
  so set the baseline weight to 1 for every criterion;
  ran the complete one-at-a-time weight matrix from 1 through 5 for every criterion
  over all three finalists;
  ran the confidence moves for every medium-confidence rating;
  named the controlling preference and left conditional rankings with recommendation none.
- What is open:
  the owner preferences in section `Unresolved preferences` other than the settled C5 weight;
  the test-design choices and revisit triggers in the adoption record;
  and the recorded evidence limits.
  The controlling preference on the C5 weight is settled by the owner's choice of `alacritty_terminal`,
  and adoption is recorded in the adoption record.

## Report metadata

- Subject:
  a terminal emulator library that a Rust test feeds a shell session's output to and reads the screen from.
- Scope:
  the terminal emulator library the tests of `package/async-prompt/cli` feed a shell session's output to
  and read the screen from,
  for the design in
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `How it is tested` and `How it is built`.
  This report keeps the candidate ledger for the three named candidates.
  It records targeted source evidence and finalist validation for `vt100`,
  records the finalist validation outcomes for `alacritty_terminal` and `wezterm-term` from their linked evidence files,
  scores all three validated finalists,
  names each weight's source,
  records the baseline,
  matrix,
  confidence moves and conditional rankings,
  and names the controlling preference with recommendation none.
- Started:
  2026-12-20T17:30:10-05:00.
- Last updated:
  2026-12-21T12:02:00-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.claude/skills/choosing-technology/SKILL.md` copy has the same SHA-256.
- Compatibility fingerprint:
  `c0529a184af9a729017442297655ae5b40bfdc02ae5d2aea15eead23c9c93976`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input printed in section `Fingerprint input`.
  All strings are ASCII;
  object keys are sorted recursively;
  set-valued arrays are sorted;
  no value repeats.
  The computation ran from the same printed input and produced that value.
- Active audit owner:
  the resumed Pi run `score-the-screen-reading-finalists-1`
  (session `01a297bb-9a91-7521-9eef-1bd7697d7cbd`)
  owns the equal-depth resize diagnosis and provisional scoring amendment,
  and this completion pass with termwiz scoring and the weight matrix;
  the first scoring pass was by the same run;
  the finalist validation phase for `vt100` was written by
  `pi-validate-vt100-for-reading-a-shells-screen-in-tests-1`;
  the targeted source evidence phase was written by
  `pi-vet-vt100-for-reading-a-shells-screen-in-tests-1`;
  the Windows validation run for `wezterm-term` is the separate Pi unit
  `pi-validate-wezterm-term-for-reading-a-shells-screen-in-tests-3`,
  which finished its validation and committed its evidence at `82e169ef915`;
  all worked in the main checkout `~/Monochromatic` on branch `main` with no worktree.
  No second agent wrote or reviewed this report.
- Prior compatible report:
  none.
  No other file under `doc/audit/` carries the subject slug
  `tech-a-terminal-emulator-library-that-a-rust-tes` before this report.
  Repository precedent is recorded in section `Query schedule and discovery records`.
- Report lock:
  `~/temp/agent/technology-vet-locks/f8345629ea9d05b6b3e2bb66abbd156946d07af64350ca0171fb6c0ccb98407b.lock`,
  a create-new lock directory keyed by the SHA-256 of the absolute report path,
  with one `owner.json` record created for each scoring write and removed after the lock is released.
  The equal-depth scoring write recorded session `01a297bb-9a91-7521-9eef-1bd7697d7cbd`,
  its process ID,
  start time `2026-12-21T03:51:10-05:00`,
  report path,
  and pre-edit SHA-256 `e051c3e0370e3542790395ef4a719528404d20741a0a7b276a30fca31d6f3d12`.
  This completion write recorded the same session and path,
  its process ID and start time in `owner.json`,
  and its own pre-edit SHA-256.
  Each write wrote a sibling temporary file,
  re-read the report hash,
  atomically renamed the temporary file into place,
  and released the lock after durable completion.
  Report selection was rerun after acquiring the lock and found only this compatible report.
- Other candidate files linked from the ledger:
  [`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md)
  and
  [`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md).
  This report creates or edits neither file.

## Fingerprint input

```jsonc
// doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md
{
  "baseCategories": ["inspectable open-source local technology"],
  "decisionScope": "Vet the vt100 crate as the terminal emulator library the tests of package/async-prompt/cli feed a shell session's output to and read the screen from, for the async-prompt design in doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md; this report owns vt100 only, keeps the candidate ledger for vt100, termwiz, and alacritty_terminal whose evidence lives in separate linked files, and stops at targeted source evidence with no recommendation and no score.",
  "deployment": {
    "architecture": "x86_64",
    "license": "LGPL-3.0-or-later",
    "os": "Linux (CachyOS) workstation and Windows x86-64 guest",
    "pty": "portable-pty pinned to wezterm revision f78f72f2f18bf459561e3681f016365273d3e281",
    "repository": "Monochromatic checkout",
    "shells": "bash, zsh, fish, and PowerShell on Linux and Windows",
    "usage": "development dependency of a Rust test suite"
  },
  "hardConstraints": [
    "H1 runs on Linux x86-64 and on Windows x86-64 for the PowerShell tests in a Windows guest",
    "H2 is a development dependency of the Rust crate package/async-prompt/cli, used in tests only, and accepts a shell session's output bytes as a terminal input stream",
    "H3 reads cursor save and restore (ESC 7, ESC 8, CSI s, CSI u), relative and absolute cursor moves, erase to end of line and of screen, line wrap at the right margin and the pending-wrap state, scrolling at the bottom row, a change of window size, wide and combining characters counted as unicode-width counts them, and bracketed paste and the queries shells send, answering or ignoring them without breaking the screen",
    "H4 a test can read each row's text, the cursor's row and column, and the scrollback when the parser keeps one",
    "H5 the source is inspectable, the license is compatible with LGPL-3.0-or-later, and any native or prebuilt artifact maps to source",
    "H6 the dependency surface is built from crates.io source with the repository's Rust toolchain and adds no native toolchain step, build script, daemon, or test-time network use"
  ],
  "incumbent": null,
  "overlays": ["multi-platform or browser-baseline claim"],
  "schemaVersion": 1,
  "subject": "a terminal emulator library that a Rust test feeds a shell session's output to and reads the screen from",
  "trustBoundary": "test-only dependency inside the Rust test process of package/async-prompt/cli; it parses terminal output bytes from local shell sessions and holds the rendered screen in memory, with no credentials, network, or production process boundary"
}
```

## Context and hard constraints

The binding requirements are in
[`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
accepted by the owner on 2026-12-20 as the plan to build from.

- `How it is tested` says:
  "The pseudo-terminal of `before-enter`'s tests keeps no screen,
  and every prototype judged its result from a screen:
  `tmux` on Linux and a terminal emulator library fed from a pseudo console on Windows."
  It continues:
  "Proposal:
  the tests feed the session's output to a terminal emulator library to read the screen;
  which library is a dependency to vet."
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:764-769`).
- `How it is built` lists under `Dependencies still to choose`:
  "the terminal emulator library the tests of piece 5 read the screen with"
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:840-841`).
- The pseudo-terminal crate `portable-pty` keeps no screen;
  `package/before-enter/cli/Cargo.toml:69,91` pins it to the `wezterm` repository at
  revision `f78f72f2f18bf459561e3681f016365273d3e281`.
- The repository's licence is `LGPL-3.0-or-later`
  (`package/before-enter/cli/Cargo.toml:22`).
  [`doc/decision/music-player-third-party-licenses.md`](../decision/music-player-third-party-licenses.md:581-592)
  records that MIT and Apache-2.0 are compatible with `LGPL-3.0-or-later`.
- The candidate is a development dependency of the Rust crate `package/async-prompt/cli`
  and runs in its tests only.
  It accepts the shell session's output bytes as a terminal input stream
  and lets the test read the rendered screen.

The binding sequence surface from the brief,
grounded in what the program and the shells emit,
is:

- cursor save and restore:
  `ESC 7`,
  `ESC 8`,
  `CSI s`,
  `CSI u`;
- relative and absolute cursor moves;
- erase to end of line and erase to end of screen;
- line wrap at the right margin and the pending-wrap state;
- scrolling at the bottom row;
- a change of window size;
- wide and combining characters counted as `unicode-width` counts them;
- bracketed paste and the queries shells send,
  answered or ignored without breaking the screen.

What a test reads from the library:

- each row's text;
- the cursor's row and column;
- the scrollback when the library keeps one.

Measured deployment context from the brief and repository:

- Linux x86-64 (CachyOS) for bash,
  zsh,
  fish and PowerShell on Linux;
- Windows x86-64 for the PowerShell tests in a Windows guest under `mvm`;
- one development dependency of `package/async-prompt/cli`;
- `portable-pty` is already a test dependency of the sibling package,
  pinned to the `wezterm` revision named in `Context and hard constraints`.

Base component and overlays:

- Base category:
  inspectable open-source local technology.
- Active overlay:
  multi-platform or browser-baseline claim,
  because the tests need Linux x86-64 and Windows x86-64.
- Overlays not active:
  incumbent dependency replacement,
  because no terminal emulator library is an incumbent here;
  high-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary,
  because this is a test-only parser with no credentials or production path;
  sensitive data,
  privacy,
  compliance,
  residency,
  retention,
  or geography,
  because the parsed output is local test traffic;
  native,
  Wasm,
  prebuilt binary,
  or generated-code boundary,
  because the candidate is pure Rust source with no build script or prebuilt artifact,
  though its native-code question is still inspected in
  section `Evidence record: license, dependency surface, native code and build provenance`.

Hard constraints:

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

## Frozen criteria and weights

The criteria were frozen before any candidate-specific rating.
They apply to every candidate in the ledger.
Hard gates are outside arithmetic and cannot be offset by points.
These criteria were frozen before candidate ratings and are used unchanged in section `Weighted scoring for validated finalists`.
The frozen numeric weights from the first freeze were
5,
5,
3,
4,
4,
3,
3 and 4.
Auditing each weight under the skill's rule,
no owner decision or stated requirement sets a priority for any criterion.
The requirements below set hard-gate applicability or a required surface,
not a 1 through 5 relative priority,
so every criterion takes the skill's default weight 1 in the scoring baseline.
The matrix in section `Sensitivity analysis` raises each criterion from 1 through 5,
in addition to the confidence moves.
The historical vector appears only as one combined reference point.

- C1 Cursor save and restore,
  movement,
  erase and scroll,
  frozen weight 5,
  baseline weight 1:
  whether `ESC 7`,
  `ESC 8`,
  `CSI s`,
  `CSI u`,
  relative and absolute moves,
  erase to end of line and screen,
  and bottom-row scrolling and scroll regions are read correctly.
  Weight source:
  none;
  H3 names the required sequences as a hard constraint,
  not a relative priority.
- C2 Line wrap,
  pending wrap,
  width counting and resize,
  frozen weight 5,
  baseline weight 1:
  whether right-margin wrap and the pending-wrap state are modelled,
  whether wide and combining characters match `unicode-width`,
  and what a window-size change does to the screen.
  Weight source:
  none;
  H3 states the requirement,
  not a relative priority.
- C3 Bracketed paste and shell queries,
  frozen weight 3,
  baseline weight 1:
  whether bracketed paste mode is tracked,
  whether shell queries are answered or ignored without breaking the screen,
  and whether unknown sequences leave the screen intact.
  Weight source:
  none;
  H3 states the requirement,
  not a relative priority.
- C4 Test read API,
  frozen weight 4,
  baseline weight 1:
  how a test feeds bytes and reads each row's text,
  the cursor's row and column,
  and scrollback when kept.
  Weight source:
  none;
  H4 states the requirement,
  not a relative priority.
- C5 License,
  dependency surface,
  native code and build provenance,
  frozen weight 4,
  baseline weight 1:
  licence compatibility with `LGPL-3.0-or-later`,
  direct and transitive dependencies,
  same-author packages,
  native code and build scripts,
  published source and artifact mapping.
  Weight source:
  none;
  H5 and H6 state hard constraints,
  not a relative priority.
- C6 Upstream tests,
  CI and fuzzing,
  frozen weight 3,
  baseline weight 1:
  unit,
  integration,
  property and fuzz coverage,
  platform matrix,
  lint and documentation jobs,
  and whether tests rest on an independent oracle.
  Weight source:
  none;
  the skill's open-source inspection gate does not set a priority.
- C7 Maintenance responsiveness and release cadence,
  frozen weight 3,
  baseline weight 1:
  sampled issue and pull-request support,
  merge latency,
  release recency,
  whether changes reach releases,
  and maintainer concentration.
  Weight source:
  none;
  no owner decision or stated requirement sets its priority.
- C8 Windows x86-64 support,
  frozen weight 4,
  baseline weight 1:
  source portability and declared Windows coverage for the PowerShell tests.
  Weight source:
  none;
  H1 and the multi-platform overlay state the requirement,
  not a relative priority.

The baseline weight is 1 for every criterion.
No criterion is removed from any denominator.

## Unresolved preferences

- Whether the owner accepts released `vt100` `0.18.1` without `CSI s` and `CSI u`,
  waits for open pull request `#59` or another fix,
  or treats `ESC 7` and `ESC 8` as the only cursor save and restore the tests need.
- Whether `HPR` (`CSI a`) and `VPR` (`CSI e`),
  which are also missing,
  are required shell output for these tests;
  the brief's sequence list names relative and absolute moves without listing them.
- Whether the tests call `Parser::set_size` themselves on a window-size change
  or expect a terminal library to track terminal size;
  `vt100` exposes explicit resize calls,
  and `CSI 8 ; rows ; cols t` only invokes a callback whose default is a no-op.
- Whether the tests need scrollback on the alternate screen;
  `vt100` disables scrollback for its alternate grid.
- Whether width-change reflow is needed when the tests resize a shell window;
  released `vt100` truncates or extends rows,
  and open pull request `#55` proposes reflow as a breaking change.
- Whether the C5 weight should be 2 or more;
  at weight 1 for every criterion `alacritty_terminal` ranks first,
  and at C5 weight 2 through 5 `vt100` ranks first.
  This is the controlling preference in section `Recommendation and terminal result`.
- Whether the tests constrain input text to characters where `wezterm-term`'s width table matches `unicode-width`;
  its rules diverge for U+17D8,
  text-presentation emoji and some zero-width sequences,
  as recorded in its evidence and scored under C2.

## Query schedule and discovery records

The brief fixed the three candidates from general knowledge and repository precedent,
and the skill exempts that case from its broad-discovery check-in.
No broad registry enumeration or web peer search was run by this evaluation.
The candidates are `vt100`,
`termwiz`,
and `alacritty_terminal`.

Literal commands and reads run for discovery and precedent on 2026-12-20,
with working directory `~/Monochromatic` unless noted:

- `rg -n --hidden --glob '!*.lock' '\bvt100\b' doc package .agents`
  found the handover naming the three vet runs
  (`doc/handover/bash-prompt-to-replace-starship.md:118-120`)
  and an unrelated `vt100` `agetty` term setting in `package/mvm/cli`.
  No prior `vt100` vet report exists.
- `rg -n --hidden --glob '!*.lock' '\btermwiz\b' doc package .agents`
  and `rg -n --hidden --glob '!*.lock' '\balacritty_terminal\b' doc package .agents`
  found `package/terminal/app/README.md:19-20`,
  which records that the GUI terminal prototype chose `libghostty-vt`
  and not `alacritty_terminal`,
  `termwiz`,
  or raw `vte`.
  That is repository precedent for the candidate names,
  not a test-screen evaluation.
- `rg -n --hidden --glob '!*.lock' 'terminal emulator library' doc package .agents`
  found the planning record's screen-testing sections and the handover.
- `ls doc/audit/ | rg -i 'screen|shells|termwiz|alacritty|emulator'` returned nothing,
  so no report with this subject slug existed.
- `curl -sS -L -A 'Monochromatic technology vet (scratch)' https://crates.io/api/v1/crates/vt100`
  returned crate `vt100`,
  repository `https://github.com/doy/vt100-rust`,
  newest version `0.18.1`,
  published 2026-10-19T07:38:53Z,
  licence `MIT`.
- `gh api repos/doy/vt100-rust`
  returned default branch `main`,
  licence `MIT`,
  archived `false`,
  pushed at 2026-10-19T07:39:15Z.
- `gh api repos/doy/vt100-rust/tags`
  returned `v0.18.1` at `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  newest of the tags,
  matching the crates.io release.
- `gh release list --repo doy/vt100-rust --limit 10`
  returned an empty list;
  the project uses tags and crates.io releases,
  not GitHub releases.
- `gh repo clone doy/vt100-rust vt100-rust-at-v0.18.1 -- --depth 1 --branch v0.18.1`
  created the clone used for every source citation.
- `curl -sS -L -A 'Monochromatic technology vet (scratch)' -o vte-0.15.0.crate https://crates.io/api/v1/crates/vte/0.15.0/download`
  fetched the `vte` dependency tarball whose SHA-256
  `a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`
  matches the `vte` entry in the clone's `Cargo.lock`.

Discovery result:
covered by the brief's three named candidates and repository precedent,
with no broad search by owner decision;
three candidates named,
no new candidate found.

## Candidate ledger

Each row is a subsection giving candidate,
discovery source,
base category,
overlays and screening result.

### vt100

- Candidate:
  `vt100` `0.18.1`,
  [crates.io crate page](https://crates.io/crates/vt100/0.18.1),
  source repository [`doy/vt100-rust`](https://github.com/doy/vt100-rust),
  tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  published 2026-10-19T07:38:53Z.
- Discovery source:
  the brief's named candidate,
  general knowledge of Rust terminal parsers,
  and repository precedent in
  `doc/handover/bash-prompt-to-replace-starship.md` and `package/terminal/app/README.md`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  multi-platform or browser-baseline claim (Linux x86-64 and Windows x86-64).
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence for vt100`,
  and finalist validation in section `Finalist validation for vt100`.
  The source-level H3 failure does not bear on the use,
  as recorded in section `Hard-gate outcomes for vt100`.
  It passed finalist validation,
  scores 24 of 32 or 75.0 at baseline weight 1,
  and ranks second at baseline or first when the C5 weight is 2 or more.

### termwiz

- Candidate:
  `termwiz`,
  as named in the brief.
- Discovery source:
  the brief's named candidate,
  general knowledge,
  and repository precedent in `package/terminal/app/README.md:20`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  multi-platform or browser-baseline claim.
- Screening result and evidence:
  owned by the separate `termwiz` run at
  [`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md).
  Its finalist validation finished in Pi unit
  `pi-validate-wezterm-term-for-reading-a-shells-screen-in-tests-3`,
  whose Windows results are committed at `82e169ef915`;
  it passed finalist validation with recorded limits,
  scores 20 of 32 or 62.5 at baseline weight 1,
  and ranks third in every defined one-at-a-time test.

### alacritty_terminal

- Candidate:
  `alacritty_terminal`,
  as named in the brief.
- Discovery source:
  the brief's named candidate,
  general knowledge,
  and repository precedent in `package/terminal/app/README.md:19`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  multi-platform or browser-baseline claim.
- Screening result and evidence:
  owned by the separate `alacritty_terminal` run at
  [`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md).
  Its validation outcome and resize diagnosis are recorded in section `Alacritty_terminal resize diagnosis`;
  its five `window-size-change` differences are documented reflow and pending-wrap behavior plus a harness capture gap,
  and live resize screen equality is not a surface the async-prompt tests consume;
  it passes finalist validation,
  scores 25 of 32 or 78.1 at baseline weight 1,
  and ranks first at baseline or second when the C5 weight is 2 or more.

## Screening gates for vt100

`vt100` is a serious alternative.
No screening hard gate failed,
so targeted evidence is warranted.
Screening facts come from crates.io metadata,
GitHub repository and tag metadata,
the repository manifest,
the licence file,
and file presence in the clone at tag `v0.18.1`;
no candidate code was executed.

- Category fit:
  pass.
  `vt100` describes itself as "Library for parsing terminal data"
  (`Cargo.toml:8`) and parses a terminal byte stream into an in-memory screen
  (`src/lib.rs:1-10`,
  `src/parser.rs:1-6,62-66`).
- H1 Linux x86-64 and Windows x86-64:
  pass at screening.
  The source has no operating-system-specific code in `src`,
  and the CI matrix declares `windows-latest`
  (`.github/workflows/tests.yaml:13-27`).
  No Windows run was made.
- H2 development dependency and byte stream:
  pass at screening.
  It is a Rust library crate with `Parser::process(&mut self, bytes: &[u8])`
  (`src/parser.rs:62-66`),
  with no binary,
  daemon or service required.
- H3 sequence coverage:
  pending targeted source evidence at screening;
  recorded in section `Targeted source evidence for vt100`,
  where `CSI s` and `CSI u` fail at source level and the other sequences are recorded.
  At finalist validation,
  that failure does not bear on the use:
  [`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`](which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md)
  records that no program the tests drive emits `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`,
  and the Linux consumer raw captures contain none of those sequences.
- H4 test read API:
  pending targeted source evidence at screening;
  source evidence is recorded in
  section `Evidence record: feeding bytes and reading rows, cursor and scrollback`.
- H5 licence,
  inspectability and provenance:
  pass at screening.
  - Licence:
    the manifest declares `license = "MIT"` (`Cargo.toml:14`),
    and `LICENSE:1-3` is the MIT licence text.
  - Inspectability:
    full Rust source is in the public clone at the tagged commit.
  - Provenance:
    the tag `v0.18.1` points at commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`
    and crates.io publishes `vt100` `0.18.1` on 2026-10-19T07:38:53Z;
    the source builds from the checked-in `Cargo.lock`;
    no prebuilt artifact is required for a Rust library dependency.
- H6 dependency surface and build:
  pass at screening.
  The manifest has three non-optional normal dependencies and one optional dependency
  (`Cargo.toml:17-21`);
  no `build.rs` is present;
  no native code appears in `src`.
  The full dependency evidence is in
  section `Evidence record: license, dependency surface, native code and build provenance`.
- High-trust code is inspectable:
  pass at screening.
  The code is test-only and public source;
  no credentials,
  network,
  file writes or process spawning appear in `src`.
- Native,
  Wasm,
  or prebuilt provenance cannot be mapped:
  not applicable at screening.
  The candidate is pure Rust source with no build script,
  no native archive and no prebuilt artifact.
- Reproducible validation has an inspectable path:
  pass at screening.
  The source has `Cargo.toml`,
  `Cargo.lock`,
  integration tests,
  a CI workflow and a fuzz harness;
  the execution gate and validation evidence are recorded in section `Finalist validation for vt100`.
- Security boundary inspectable:
  pass at screening.
  The crate parses bytes into memory;
  `src` has no filesystem,
  network or process boundary to inspect beyond memory allocation,
  and the parser's count-cost behaviour reported in issue `#42` is recorded in
  section `Evidence record: source quality`.

Screening evidence record for the gate that settles licence and provenance:

- Candidate and version:
  `vt100` `0.18.1`,
  tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  published 2026-10-19T07:38:53Z.
- Claim:
  `vt100` is inspectable,
  its licence is compatible with `LGPL-3.0-or-later`,
  and a build from source maps to the published tag.
- Gate and status:
  H5 licence and provenance,
  pass at screening.
- Primary URL and section:
  [crates.io vt100 0.18.1](https://crates.io/crates/vt100/0.18.1)
  and the [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  manifest and licence files;
  accessed 2026-12-20.
- Clone path and commit:
  `~/temp/agent/pi-vet-vt100-for-reading-a-shells-screen-in-tests-1-scratch/vt100-rust-at-v0.18.1`,
  `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Source range and excerpt:
  `Cargo.toml:2-3,14`:

  ```toml
  # Cargo.toml:2-3,14
  name = "vt100"
  version = "0.18.1"
  license = "MIT"
  ```

  `LICENSE:1-3`:

  ```text
  # LICENSE:1-3
  The MIT License (MIT)

  Copyright (c) 2016 Jesse Luehrs
  ```

- Corroboration and counterevidence:
  GitHub's licence detector reports `MIT`;
  [`doc/decision/music-player-third-party-licenses.md`](../decision/music-player-third-party-licenses.md:581-592)
  records MIT as compatible with `LGPL-3.0-or-later`;
  the repository's own `deny.toml:18-20` allows `MIT` and `Apache-2.0`.
  There is no GitHub release;
  the tag and crates.io publish carry the source.
- Outcome and reason:
  pass at screening;
  the crate's own licence is compatible with `LGPL-3.0-or-later`,
  and the published version maps to the tagged commit.

## Targeted source evidence for vt100

Clone path for every `vt100` source citation in this section:
`~/temp/agent/pi-vet-vt100-for-reading-a-shells-screen-in-tests-1-scratch/vt100-rust-at-v0.18.1`,
a shallow clone of `https://github.com/doy/vt100-rust` at tag `v0.18.1`,
commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
commit date 2026-10-19T03:38:38-04:00.
That clone path is in the run's scratch folder and expires;
the upstream repository URL and commit identify every citation.
The clone's `Cargo.toml` hashes to
`037cc249dd9f396154a944e39cce012dea193149bd0ed9e853525a6fa6e5e502`,
and its `Cargo.lock` hashes to
`f6590dd7818fbd145f150043cb5ec1f1266ffd5b6bac1bc96a1b9b2cde4c0e2b`.
The `vte` `0.15.0` dependency tarball was unpacked at
`~/temp/agent/pi-vet-vt100-for-reading-a-shells-screen-in-tests-1-scratch/vte-0.15.0-unpacked/vte-0.15.0`
from the crates.io tarball whose SHA-256 is
`a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`.

Commands run in this phase were reads only:
`gh api`,
`gh issue list`,
`gh release list`,
`gh repo clone`,
`curl`,
`tar`,
`rg`,
`rg --files`,
`nl`,
`wc`,
`sha256sum`,
`diff`,
`git log` and `python3`.
No `vt100` build,
test,
binary,
script,
`cargo` command or `source` was run during that source phase,
and nothing was timed then.
Finalist validation later built and ran the candidate;
its records are in section `Finalist validation for vt100`,
and each evidence record below carries its finalist validation outcome.
The source-phase clip path is a process record and expires;
the upstream URL and commit identify every citation.

### Evidence record: cursor save and restore, movement and erase

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  which cursor save,
  restore,
  movement and erase sequences are implemented,
  for H3 and criteria C1.
- Gate and status:
  H3 targeted source evidence;
  fail as written because `CSI s` and `CSI u` are not implemented;
  that failure does not bear on the use,
  because
  [`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`](which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md)
  records that no program the tests drive emits `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`,
  and the consumer raw captures contain none of them;
  `ESC 7`,
  `ESC 8`,
  the listed moves and the erase sequences are implemented.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src/perform.rs`,
  `src/screen.rs`,
  `src/grid.rs`,
  `tests/csi.rs`,
  `tests/escape.rs`;
  accessed 2026-12-20.
- `ESC 7` and `ESC 8`:
  `perform.rs:41-45` dispatches `b'7'` to `decsc()` and `b'8'` to `decrc()`.
  `screen.rs:1182-1190` calls `save_cursor()` and `restore_cursor()`,
  and `screen.rs:802-810` saves and restores both the grid cursor position and the drawing attributes.
  `grid.rs:187-195` saves `pos` and `origin_mode` and restores both.

  ```rust
  // src/perform.rs:41-45
  match b {
      b'7' => self.decsc(),
      b'8' => self.decrc(),
      b'=' => self.deckpam(),
  ```

  ```rust
  // src/screen.rs:1182-1190
  // ESC 7
  pub fn decsc(&mut self) {
      self.screen.save_cursor();
  }

  // ESC 8
  pub fn decrc(&mut self) {
      self.screen.restore_cursor();
  }
  ```

- `CSI s` and `CSI u`:
  not implemented.
  The CSI dispatch match at `src/perform.rs:78-139` has no `'s'` or `'u'` arm,
  so both fall to the `_ => self.callbacks.unhandled_csi(...)` arm at `src/perform.rs:131-139`.
  The default `unhandled_csi` in `src/callbacks.rs:58-66` is empty,
  and `Parser::process` returns `()`
  (`src/parser.rs:64-66`),
  so nothing saves or restores the cursor.
  A search for `'s'` and `'u'` in `src` finds only the `save_cursor` and `restore_cursor` helpers,
  called from `ESC 7` and `ESC 8`.
  Upstream confirms the gap:
  open pull request
  [`#59`, `feat: support CSI s and CSI u (save and restore the cursor)`](https://github.com/doy/vt100-rust/pull/59)
  opened 2026-12-13 says both "go to `unhandled_csi` today",
  and issue
  [`#43`](https://github.com/doy/vt100-rust/issues/43)
  lists `SCOSC/SCORC CSI s, CSI u` with a reproduction.
  No test in `tests/` uses `CSI s` or `CSI u`.

  ```rust
  // src/perform.rs:131-139
  _ => {
      self.callbacks.unhandled_csi(
          &mut self.screen,
          None,
          None,
          &params.iter().collect::<Vec<_>>(),
          c,
      );
  }
  ```

- Relative and absolute cursor moves:
  implemented for `CSI A` (`CUU`),
  `CSI B` (`CUD`),
  `CSI C` (`CUF`),
  `CSI D` (`CUB`),
  `CSI E` (`CNL`),
  `CSI F` (`CPL`),
  `CSI G` (`CHA`),
  `CSI H` and `CSI f` (`CUP` and `HVP`),
  `HPA` (the `CSI` backtick sequence),
  `CSI d` (`VPA`),
  `CSI b` (`REP`),
  and `CSI 8 ; rows ; cols t` is a resize callback rather than a move.
  The dispatch is at `src/perform.rs:79-100`;
  handlers are at `src/screen.rs:1240-1297,1277-1289,1367-1370`;
  clamping and origin mode are at `src/grid.rs:177-185,789-833,886-921`.
  `CSI a` (`HPR`) and `CSI e` (`VPR`) have no arm and go to `unhandled_csi`;
  open pull request `#58` adds them and issue `#43` requests them.
  Tests:
  `tests/csi.rs:4-6,9-18` exercises the absolute-movement fixture and `CSI f`;
  `tests/csi.rs:31-33` exercises the relative-movement fixture;
  `tests/csi.rs:103-125` exercises `HPA`;
  `tests/csi.rs:128-150` exercises `REP`.

  ```rust
  // src/screen.rs:1240-1258
  // CSI A
  pub fn cuu(&mut self, offset: u16) {
      self.screen.grid_mut().row_dec_clamp(offset);
  }

  // CSI B
  pub fn cud(&mut self, offset: u16) {
      self.screen.grid_mut().row_inc_clamp(offset);
  }

  // CSI C
  pub fn cuf(&mut self, offset: u16) {
      self.screen.grid_mut().col_inc_clamp(offset);
  }

  // CSI D
  pub fn cub(&mut self, offset: u16) {
      self.screen.grid_mut().col_dec(offset);
  }
  ```

- Erase to end of line and of screen:
  implemented.
  `CSI J` (`ED`) supports mode 0 (erase from cursor forward to end of screen),
  mode 1 (backward),
  mode 2 (all),
  and mode 3 (clear scrollback);
  `CSI ? J` (`DECSED`) delegates to it.
  `CSI K` (`EL`) supports mode 0 (erase to end of line),
  mode 1 (erase to start of line),
  and mode 2 (whole line);
  `CSI ? K` (`DECSEL`) delegates to it.
  See `src/perform.rs:90-91`,
  `src/screen.rs:1299-1333`,
  and the grid implementations at `src/grid.rs:566-623`.
  `CSI K` clears the row's pending-wrap flag when it erases the logical last column
  (`src/row.rs:102-113`).
  Tests:
  `tests/csi.rs:35-42` exercises the `ed` and `el` fixtures;
  `tests/data/fixtures/el.in` covers modes 0,
  1,
  2 and `CSI ? K` variants,
  and `tests/data/fixtures/ed.in` covers modes 0,
  1,
  2 and `CSI ? J` variants;
  `tests/scroll.rs:223-263` covers `CSI 3 J`.

- Outcome and reason:
  `ESC 7`,
  `ESC 8`,
  relative and absolute movement for the main forms,
  and erase to end of line and screen are implemented and exercised by tests.
  `CSI s` and `CSI u` are not implemented and are ignored through `unhandled_csi`,
  so the cursor save and restore requirement is not met as written;
  `CSI a` and `CSI e` are also absent.

- Finalist validation outcome:
  Linux and Windows upstream suites passed the `decsc` and `decsc_resize` tests;
  the four Linux shell consumer boundary matched `ESC 7`,
  `CSI 1 A` and `ESC 8` reserved-row paints on every shell,
  and its raw captures contained none of `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`.

### Evidence record: line wrap, pending wrap, scrolling and window resize

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  how the parser wraps at the right margin,
  holds the pending-wrap state,
  scrolls at the bottom row,
  and changes size,
  for H3 and criteria C1 and C2.
- Gate and status:
  targeted source evidence;
  wrap,
  pending wrap,
  scrolling and an explicit resize API are implemented;
  width change truncates or extends rather than reflows.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src/grid.rs`,
  `src/screen.rs`,
  `src/parser.rs`,
  `tests/scroll.rs`,
  `tests/window_contents.rs`,
  `tests/basic.rs`;
  accessed 2026-12-20.
- Right-margin wrap and pending wrap:
  printing a character advances the cursor with `col_inc(width)`
  without clamping (`src/screen.rs:1082-1097`),
  so after a character in the last column the cursor column may equal the width.
  On the next printable character,
  `new_character_should_wrap` checks whether the last cell has contents or is a wide continuation
  (`src/screen.rs:885-917`),
  then `col_wrap` moves to column 0 and the next row,
  scrolls if at the bottom,
  and sets the previous row's `wrapped` flag only when the wrap is genuine
  (`src/grid.rs:855-884`).
  A wide character at the right margin moves to the next row when it does not fit,
  and the row is marked wrapped only according to the same last-cell test.
  The cursor may therefore legitimately report `(row, cols)` while a wrap is pending;
  the test helper asserts `cursor_col <= cols` and says in a comment that
  "The cursor is allowed to sit one column past the end of the screen when a wrap is pending."
  (`tests/helpers/mod.rs:227-229`).
  `tests/window_contents.rs:128-150` checks this:
  after writing `a` at row 3 column 79 the cursor is `(3, 80)`,
  a newline leaves `(4, 80)`,
  and `b` lands at `(5, 1)`.
  `tests/text.rs:28-36` exercises the `wrap` and `wrap_weird` fixtures;
  `tests/small.rs:21-28` exercises wrapping on one-row and one-column screens.

  ```rust
  // src/grid.rs:855-866
  pub fn col_wrap<F>(&mut self, width: u16, wrap: bool, on_row: F)
  where
      F: FnMut(&crate::row::Row),
  {
      if self.pos.col <= self.size.cols() - width {
          // we haven't reached the end of the row yet
          return;
      }

      let mut prev_pos = self.pos;
      self.pos.col = 0;
      let scrolled = self.row_inc_scroll(1, on_row);
  ```

  ```rust
  // src/screen.rs:899-916
  if pos.col + width > size.cols() {
      let last_cell = self
          .grid()
          .drawing_cell(crate::grid::Pos {
              row: pos.row,
              col: size.cols() - 1,
          })
          // pos.row is valid, since it comes directly from
          // self.grid().pos() which we assume to always have a
          // valid row value. size.cols - 1 is also always a valid
          // column.
          .unwrap();
      if last_cell.has_contents() || last_cell.is_wide_continuation() {
          wrap = true;
      }
  }
  ```

- Scrolling at the bottom row:
  `lf`,
  `vt` and `ff` call `grid.row_inc_scroll(1, on_row)`
  (`src/screen.rs:1163-1174`).
  `row_inc_scroll` clamps the cursor at the scroll region bottom and calls `scroll_up`
  (`src/grid.rs:795-808`).
  When the scroll region starts at row 0 and scrollback is enabled,
  `scroll_up` moves removed rows into scrollback,
  trims trailing blank cells,
  and calls `on_scroll` for rows evicted by capacity;
  otherwise it resets them (`src/grid.rs:681-749`).
  Scroll regions are set with `CSI r` (`DECSTBM`)
  (`src/perform.rs:102-105`,
  `src/screen.rs:1579-1583`,
  `src/grid.rs:767-778`),
  and `CSI S`,
  `CSI T`,
  `CSI L`,
  `CSI M`,
  `ESC M` are also implemented
  (`src/perform.rs:92-96`,
  `src/screen.rs:1202-1205,1335-1359`).
  Tests:
  `tests/scroll.rs:15-159` covers scrollback and offsets;
  `tests/scroll.rs:265-285` covers scrollback in a top-aligned scroll region;
  `tests/csi.rs:55-58` covers the scroll fixture.

  ```rust
  // src/grid.rs:795-808
  pub fn row_inc_scroll<F>(&mut self, count: u16, on_row: F) -> u16
  where
      F: FnMut(&crate::row::Row),
  {
      let in_scroll_region = self.in_scroll_region();
      self.pos.row = self.pos.row.saturating_add(count);
      let lines = self.row_clamp_bottom(in_scroll_region);
      if in_scroll_region {
          self.scroll_up(lines, on_row);
          lines
      } else {
          0
      }
  }
  ```

- Window size change:
  `Parser::set_size(rows, cols)` and `Screen::set_size(rows, cols)` take `NonZeroU16`
  values (`src/parser.rs:108-114`,
  `src/screen.rs:135-143`).
  Height changes discard bottom rows until the cursor is at the bottom,
  push excess top rows into scrollback,
  pull scrollback rows back on growth,
  then add blank rows at the bottom
  (`src/parser.rs:68-105`,
  `src/grid.rs:81-171`).
  Width changes "naively truncated or extended with blank cells"
  and do not match most terminals,
  says the library's own documentation
  (`src/parser.rs:89-92`).
  `CSI 8 ; rows ; cols t` in `src/perform.rs:106-120` calls `Callbacks::resize`,
  whose default implementation is empty (`src/callbacks.rs:13-15`);
  the test `tests/csi.rs:60-100` supplies a callback that calls `set_size`.
  `tests/basic.rs:17-82` covers growing and shrinking the screen;
  `tests/basic.rs:86-331` covers scrollback interaction,
  small-scrollback cases and alternate-screen resizing;
  `tests/quickcheck.rs:185-230` generates random resizes among input operations.
  Open pull request
  [`#55`](https://github.com/doy/vt100-rust/pull/55)
  proposes reflow on width change and calls it a breaking change;
  it is not in tag `v0.18.1`.
  Pull request `#45`
  (closed 2026-10-19 by maintainer comment that the changes were reincorporated from `atuin-vt100`)
  drove the height behaviour released in `0.18.0`.

  ```rust
  // src/parser.rs:89-92
  /// When the screen width is changed, each row is naively truncated or
  /// extended with blank cells as necessary. This does not match the
  /// behavior of most terminals and may be changed in a future
  /// SemVer-incompatible version.
  ```

- Outcome and reason:
  right-margin wrap,
  the pending-wrap state,
  bottom-row scrolling,
  scroll regions and scrollback are implemented.
  Window size is changed through explicit `set_size` calls;
  height changes follow the documented scrollback model,
  while width changes truncate or extend and do not reflow.

- Finalist validation outcome:
  the wrap,
  pending-wrap,
  resize,
  scrollback and small-screen upstream tests passed on Linux and Windows;
  the Linux consumer boundary matched wrapped-line,
  clear-screen and bottom-row cases in every shell,
  and differed in one row of the width-change case for bash and one for pwsh,
  as recorded in section `Finalist validation for vt100`.

### Evidence record: wide and combining characters against unicode-width

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  how character display width is counted and stored,
  for H3 and criterion C2.
- Gate and status:
  targeted source evidence;
  width comes from `unicode-width`,
  with width 3 clamped to 2 and some cell storage limits.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src/cell.rs`,
  `src/screen.rs`,
  `Cargo.toml`,
  `tests/text.rs`,
  `tests/emoji_width.rs`;
  accessed 2026-12-20.
- Width calculation:
  `src/cell.rs:1` imports `UnicodeWidthChar` and `UnicodeWidthStr`.
  `Cell::set` marks a cell wide when `c.width().unwrap_or(1) > 1`
  (`src/cell.rs:47-54`).
  `Screen::calculate_width` uses `c.width()`,
  drops control characters whose width is `None` and whose code point is below 256,
  treats any other `None` as width 1,
  clamps width to 2 with a comment that U+17D8 has width 3,
  drops a character wider than the screen,
  and drops a zero-width character at column 0
  (`src/screen.rs:850-880`).
  Zero-width combining characters append to the previous cell's contents
  (`src/screen.rs:1098-1145`),
  and `Cell::append` stops adding bytes once the cell's content buffer is near full
  (`src/cell.rs:56-68,3-4`).
  U+FE0F variation selector 16 re-measures the accumulated cell with
  `UnicodeWidthStr::width` and promotes it to wide when the result exceeds one column
  (`src/cell.rs:83-92`),
  with wrap and neighbour cleanup at `src/screen.rs:919-1023,1132-1145`.

  ```rust
  // src/cell.rs:47-54
  pub(crate) fn set(&mut self, c: char, a: crate::attrs::Attrs) {
      self.len = 0;
      self.append_char(0, c);
      // if we're setting a single character, we can just look at that one
      // character to determine the cell width
      self.set_wide(c.width().unwrap_or(1) > 1);
      self.attrs = a;
  }
  ```

  ```rust
  // src/cell.rs:83-92
  fn append_char(&mut self, start: usize, c: char) {
      c.encode_utf8(&mut self.contents[start..]);
      self.len += u8::try_from(c.len_utf8()).unwrap();
      // if we're appending characters, we have to account for emoji
      // presentation being requested, which can turn a base character that
      // is otherwise considered to be narrow into a wide character
      if c == '\u{FE0F}' {
          self.set_wide(self.contents().width() > 1);
      }
  }
  ```

- Version against the repository:
  the manifest requires `unicode-width = "0.2.2"` (`Cargo.toml:19`),
  and the clone's `Cargo.lock` resolves `unicode-width` `0.2.2`.
  The repository's Rust catalog has `unicode-width = ">=0.2.3"` (`rust-catalog.toml:150`),
  and `package/before-enter/cli/Cargo.lock` resolves `unicode-width` `0.2.3`.
  The requirement `0.2.2` accepts `0.2.3` under Cargo's semver rules,
  so a package using the catalog value should resolve one shared copy for both crates.
  That resolution and its width table were not built or probed here;
  the local registry copies of `unicode-width` `0.2.2` and `0.2.3` differ in source layout.
- Tests:
  `tests/text.rs:19-26` exercises the `wide` and `combining` fixtures.
  `tests/text.rs:38-95` pins the width-3 clamp with U+17D8,
  including on two-column and one-column screens and round trips.
  `tests/emoji_width.rs:16-101` covers variation selector 16 width,
  wrap and neighbour cleanup.
  `tests/data/fixtures/combining.in` contains combining marks,
  and `tests/data/fixtures/wide.in` contains CJK characters.
- Outcome and reason:
  width uses `unicode-width`'s `UnicodeWidthChar::width` and `UnicodeWidthStr::width`,
  with a documented clamp of widths above 2 to 2 and a per-cell byte cap.
  The same `unicode-width` crate and a semver-compatible version range are present in this repository,
  but no build confirmed the resolved version.

- Finalist validation outcome:
  the upstream `wide`,
  `combining`,
  `wrap`,
  emoji-width and width-3 clamp tests passed on Linux and Windows;
  the consumer web fixtures were ASCII,
  so no new width table comparison was made;
  the source-level `unicode-width` version note stands.

### Evidence record: bracketed paste and shell queries

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  whether bracketed paste and shell queries are read or ignored without breaking the screen,
  and whether the library can answer,
  for H3 and criterion C3.
- Gate and status:
  targeted source evidence;
  bracketed paste mode is tracked and exposed;
  the library has no response channel,
  so shell queries are ignored through callbacks and leave the screen to the normal parser path.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src/screen.rs`,
  `src/perform.rs`,
  `src/callbacks.rs`,
  `tests/osc.rs`,
  `tests/scroll.rs`;
  accessed 2026-12-20.
- Bracketed paste:
  `CSI ? 2004 h` sets `MODE_BRACKETED_PASTE` (`src/screen.rs:1404`)
  and `CSI ? 2004 l` clears it (`src/screen.rs:1445`).
  `Screen::bracketed_paste()` reads the bit (`src/screen.rs:705-709`),
  and `input_mode_formatted` emits the mode
  (`src/screen.rs:513-539`,
  `src/term.rs:486-509`).
  The parser only parses output;
  it has no paste-input path and does not alter content because the mode is on.
  Tests:
  `tests/scroll.rs:240-263` checks the mode survives `CSI 3 J`.
  The recorded transcript `tests/data/weechat.typescript` contains `\x1b[?2004h` and `\x1b[?2004l`.
- Shell queries and unknown sequences:
  the parser has no response writer.
  `Parser::process` returns `()` (`src/parser.rs:64-66`),
  the `Callbacks` trait has notification methods only and no reply method
  (`src/callbacks.rs:1-107`),
  and `csi_dispatch` sends every unmatched sequence to `unhandled_csi`
  (`src/perform.rs:131-139,148-185`).
  Device attributes (`CSI c`,
  `CSI > c`),
  cursor position reports (`CSI 5 n`,
  `CSI 6 n`),
  mode queries and other queries therefore change no screen cells;
  they are ignored unless the caller installs a callback.
  Unknown OSC sequences go to `unhandled_osc`
  (`src/perform.rs:189-229`,
  `src/callbacks.rs:67-69`);
  OSC 0,
  1,
  2 and 52 have handlers,
  and the others do not alter the screen.
  `CSI ? 2026 h/l` (synchronized output) is not handled and goes to `unhandled_csi`
  (issue `#43`);
  the same is true for `CSI ? 2004 $ p` mode queries.
  Tests:
  `tests/osc.rs:81-84` exercises the `unknown_osc` fixture;
  `tests/weird.rs:8-15` parses malformed parameter lists without panic;
  `tests/processing.rs:3-15` covers split escape sequences and split OSC.

  ```rust
  // src/screen.rs:1399-1405
  [1049] => {
      self.decsc();
      self.screen.alternate_grid.clear();
      self.screen.enter_alternate_grid();
  }
  [2004] => screen.set_mode(MODE_BRACKETED_PASTE),
  _ => unhandled(self),
  ```

  ```rust
  // src/callbacks.rs:58-66
  fn unhandled_csi(
      &mut self,
      _: &mut crate::Screen,
      _i1: Option<u8>,
      _i2: Option<u8>,
      _params: &[&[u16]],
      _c: char,
  ) {
  }
  ```

- Outcome and reason:
  bracketed paste mode is tracked and readable.
  Shell queries are not answered,
  because the crate has no response output;
  they are ignored through callbacks and do not modify screen cells in the inspected dispatch.

- Finalist validation outcome:
  the Linux and Windows builds ran the bracketed paste and unknown-sequence tests;
  the consumer boundary fed real shell output and query bytes to `vt100` without screen breakage;
  `vt100` ignores shell queries and the four-shell captures matched except the two recorded width-change rows.

### Evidence record: feeding bytes and reading rows, cursor and scrollback

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  how a test feeds bytes and reads each row's text,
  the cursor's row and column,
  and scrollback,
  for H4 and criterion C4.
- Gate and status:
  targeted source evidence;
  pass at source level for all three reads.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src/parser.rs`,
  `src/lib.rs`,
  `src/screen.rs`,
  `src/capture.rs`,
  `src/callbacks.rs`;
  accessed 2026-12-20.
- Construction and feeding:
  `Parser::new(rows, cols, scrollback_capacity)` takes two `NonZeroU16` sizes and a scrollback length,
  and `Parser::default()` is 80 by 24 with no scrollback
  (`src/parser.rs:8-40,151-156`).
  `Parser::process(&mut self, bytes: &[u8])` feeds bytes
  (`src/parser.rs:62-66`);
  `Parser` also implements `std::io::Write` under the default `std` feature
  (`src/parser.rs:158-168`).
  `Parser::screen()` and `Parser::screen_mut()` expose the screen
  (`src/parser.rs:116-128`).
  The public re-exports are `Color`,
  `Callbacks`,
  `Cell`,
  `Parser`,
  `Screen`,
  `CursorStyle`,
  `MouseProtocolMode`,
  `MouseProtocolEncoding` and `capture`
  (`src/lib.rs:54-71`).
- Rows:
  `Screen::contents()` returns plain text for the visible screen,
  joining wrapped rows and trimming trailing newlines
  (`src/screen.rs:200-213`,
  `src/grid.rs:285-298`).
  `Screen::rows(start, width)` yields one `String` per visible row,
  restricted to columns,
  with no newlines
  (`src/screen.rs:215-232`).
  `Screen::cell(row, col)` returns the `Cell`
  with `contents()`,
  `is_wide()`,
  `is_wide_continuation()`,
  colours and attributes
  (`src/screen.rs:666-671`,
  `src/cell.rs:99-129,151-196`).
  `Screen::row_wrapped(row)` reports the wrap flag
  (`src/screen.rs:673-679`).
- Cursor:
  `Screen::cursor_position()` returns `(row, col)` as `u16` values
  (`src/screen.rs:620-627`).
  The pending-wrap column may equal the screen width,
  as recorded in section `Evidence record: line wrap, pending wrap, scrolling and window resize`.
- Scrollback:
  capacity is set at `Parser::new` and is zero by default;
  the alternate grid is created with scrollback disabled
  (`src/screen.rs:98-115`).
  `Screen::scrollback_len()`,
  `scrollback_capacity()`,
  `scrollback()`,
  `set_scrollback(rows)` and `clear_scrollback()` expose and move the scrollback
  (`src/screen.rs:154-198`).
  `set_scrollback` makes `contents()`,
  `rows()` and `cell()` read from the scrolled view
  (`src/screen.rs:166-178`,
  `src/grid.rs:197-205,277-283`).
  `Screen::write_contents_formatted_basic(..., BasicFormattedCaptureRange::Full(&mut state))`
  writes all scrollback rows plus the visible rows,
  ignoring the scrollback offset
  (`src/capture.rs:9-25`,
  `src/screen.rs:336-387`,
  `tests/window_contents.rs:787-829`).
  `Callbacks::on_scroll(RowContents, alternate_screen)` receives each row pushed off the top
  (`src/callbacks.rs:70-106`,
  `src/capture.rs:49-77`),
  and `RowContents::write_formatted_basic` appends it to a capture buffer
  (`tests/capture.rs:1-60`).
- Outcome and reason:
  the public API provides byte input,
  per-row text,
  cell contents,
  cursor row and column,
  and scrollback through scrollback accessors,
  scrolled-view reads,
  `BasicFormattedCaptureRange::Full`,
  and the `on_scroll` callback.

- Finalist validation outcome:
  a Rust consumer crate in the Linux container and the Windows guest used `Parser::new`,
  `Parser::process`,
  `Parser::set_size`,
  `Screen::rows` and `Screen::cursor_position` on every capture;
  a Windows build of the crate also compiled and ran the upstream tests.

### Evidence record: license, dependency surface, native code and build provenance

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  whether the licence is compatible with `LGPL-3.0-or-later`,
  what the crate adds to a build,
  whether native code or build scripts exist,
  and how the published source maps to the build,
  for H5,
  H6 and criterion C5.
- Gate and status:
  targeted source evidence;
  pass at manifest and source level for licence,
  dependency surface and native code,
  with the transitive closure limited to the registry metadata and Cargo lock inspected.
- Primary URL and section:
  [crates.io vt100 0.18.1](https://crates.io/crates/vt100/0.18.1),
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `Cargo.toml`,
  `Cargo.lock`,
  `LICENSE`,
  `deny.toml`,
  and the unpacked `vte` `0.15.0` crate;
  accessed 2026-12-20.
- Licence:
  `Cargo.toml:14` declares `license = "MIT"`;
  `LICENSE:1-3` is the MIT licence text.
  The repository's decision record says MIT is compatible with `LGPL-3.0-or-later`
  (`doc/decision/music-player-third-party-licenses.md:581-592`),
  and the repository licence is `LGPL-3.0-or-later`
  (`package/before-enter/cli/Cargo.toml:22`).
  The licence of every production dependency is permissive:
  `itoa` `1.0.18` is `MIT OR Apache-2.0`,
  `unicode-width` `0.2.2` is `MIT OR Apache-2.0`,
  `vte` `0.15.0` is `Apache-2.0 OR MIT` (`Cargo.toml:41` in the unpacked crate),
  `arrayvec` is `MIT OR Apache-2.0`,
  `memchr` is `Unlicense OR MIT`,
  and optional `embedded-io` is `MIT OR Apache-2.0`
  (crates.io crate metadata queried 2026-12-20).
  The candidate's own `deny.toml:18-20` allows only `MIT` and `Apache-2.0`;
  it is the publisher's policy,
  not this repository's proof of the full graph.
  The exact resolved transitive closure was not built in this report;
  the registry metadata and the manifest dependency lists were read,
  and `Cargo.lock` contains the resolved versions and checksums.
- Dependency surface:
  three non-optional normal dependencies:
  `itoa = "1.0.18"`,
  `unicode-width = "0.2.2"`,
  `vte = { version = "0.15.0", default-features = false }`;
  one optional dependency:
  `embedded-io = "0.7.1"`
  (`Cargo.toml:17-21`).
  The default feature is `std`,
  which enables `vte/std` (`Cargo.toml:31-33`).
  `vte` `0.15.0` has two non-optional dependencies,
  `arrayvec ^0.7.2` and `memchr ^2.7.4`,
  both with default features off,
  and optional `bitflags`,
  `cursor-icon`,
  `log` and `serde`
  (`vte-0.15.0-unpacked/vte-0.15.0/Cargo.toml:44-87`).
  `itoa`,
  `unicode-width`,
  `arrayvec` and `memchr` declare no build script in their unpacked registry manifests
  (`build = false`),
  and `vte` declares `build = false` (`Cargo.toml:21` in the unpacked crate).
  The production closure on default features is therefore
  `vt100`,
  `itoa`,
  `unicode-width`,
  `vte`,
  `arrayvec` and `memchr`;
  `embedded-io` is off unless enabled.
  Dev-dependencies `nix`,
  `quickcheck`,
  `rand`,
  `serde`,
  `serde_json` and `terminal_size`
  (`Cargo.toml:23-29`) are not built when `vt100` is a dependency,
  and the `include` field limits the published crate contents to `src`,
  `LICENSE`,
  `README.md` and `CHANGELOG.md`
  (`Cargo.toml:15`).
  No dependency is by the same author as `vt100`;
  the dependencies are `itoa` from dtolnay,
  `unicode-width` from unicode-rs,
  `vte` from the Alacritty `alacritty/vte` repository,
  `arrayvec` from bluss and `memchr` from BurntSushi.
  `vte` is also the parser crate under the sibling `alacritty_terminal` candidate's ecosystem,
  so one dependency is shared with that family;
  this report states no gate outcome for that candidate.
- Native code and unsafe:
  `vt100` has no `build.rs`,
  no `unsafe` block in `src` (search returned none),
  no C compiler step and no prebuilt artifact.
  `src/lib.rs:36-49` warns on missing docs and pedantic,
  nursery,
  cargo and conversion clippy groups,
  with several allows for cognitive complexity,
  missing const,
  similar names and long functions.
  `vte` `0.15.0` is pure Rust with no build script,
  and its parser contains `unsafe` in its byte parsing
  (`src/lib.rs:577,584,627,681,693` in the unpacked crate);
  that is Rust unsafe code,
  not a native C boundary.
  `memchr` may select CPU-specific implementations at compile time;
  no C compiler or external library is required by the manifests inspected.
- Build provenance:
  the crate is published on crates.io as `0.18.1` at 2026-10-19T07:38:53Z
  and tagged `v0.18.1` at commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`;
  the manifest `Cargo.toml` declares edition 2024 and `rust-version = "1.85"`
  (`Cargo.toml:5-6`).
  There is no GitHub release and no checked-in publish workflow;
  `.github/workflows/tests.yaml` runs tests,
  lint,
  docs and MSRV checks.
  The crate's lock file checksums were present in `Cargo.lock`,
  and the unpacked `vte` tarball's SHA-256 matches its `Cargo.lock` checksum.
- Outcome and reason:
  MIT is compatible with `LGPL-3.0-or-later`;
  the production dependency surface is three direct dependencies plus two transitive crates on default features,
  all pure Rust with no build scripts or prebuilt artifacts;
  `vte` adds Rust `unsafe` in its parser,
  and the exact transitive build was not run.

- Finalist validation outcome:
  the production dependency tree built from the locked crates is six crates;
  `cargo deny --offline check` reported bans,
  licenses and sources ok and failed advisories only on dev-dependency `serde_json` and yanked `serde` crates,
  as recorded in section `Finalist validation for vt100`.

### Evidence record: tests, CI, fuzzing and mutation

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  the strength of tests,
  CI and fuzzing behind the parser,
  for criterion C6.
- Gate and status:
  targeted source evidence;
  no test,
  fuzzer or CI job was run by this report because the brief forbids executing candidate code.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `tests`,
  `tests/data`,
  `fuzz`,
  `examples`,
  `.github/workflows/tests.yaml`,
  `bin`;
  accessed 2026-12-20.
- Unit and integration tests:
  integration test files cover text,
  wrap,
  editing,
  movement,
  erase,
  scroll,
  scrollback,
  resize,
  capture,
  OSC,
  attributes,
  modes,
  split escapes,
  malformed input,
  small screens,
  emoji width,
  writing and window contents.
  Named tests include `absolute_movement`,
  `relative_movement`,
  `ed`,
  `el`,
  `scroll`,
  `decstbm`,
  `decsc`,
  `decsc_resize`,
  `scrollback`,
  `edge_of_screen`,
  `wide`,
  `combining`,
  `wrap`,
  `vs16_emoji_occupies_two_columns`,
  `formatted_basic_scrollback`,
  `cursor_positioning` and `qc_*`
  (`tests/csi.rs`,
  `tests/escape.rs`,
  `tests/scroll.rs`,
  `tests/text.rs`,
  `tests/emoji_width.rs`,
  `tests/window_contents.rs`,
  `tests/quickcheck.rs`).
  `src/row.rs:603-627` has one unit test for an orphaned wide cell in a one-column row.
  Five tests are marked `#[ignore]`
  (`tests/split-escapes.rs:50`,
  `tests/window_contents.rs:554`,
  `tests/quickcheck.rs:222,243,264`);
  the longer quickcheck and full split-escape tests are opt-in.
  Property tests in `tests/quickcheck.rs:213-281` run 1,000 random resize sessions
  and 10,000 random input round trips by default,
  with longer ignored variants.
- Test oracle limit:
  the fixture `.json` expected screens under `tests/data/fixtures` are generated by
  `examples/generate_fixture.rs`,
  which runs the library on each `.in` line and serializes its own screen
  (`examples/generate_fixture.rs:29-37`);
  `bin/regen-fixtures` runs that generator for each `.in`.
  These fixture tests are therefore regression snapshots of `vt100` itself,
  not an independent terminal oracle.
  `examples/real_terminal_compare.rs` exists to compare against a live terminal
  (`examples/unix/real_terminal_compare.rs:1-138`)
  but no workflow runs it.
  The recorded input `tests/data/weechat.typescript` and `tests/data/crawl` frames
  exercise real captured streams,
  while their expected screens still come from the library's own formatted output.

  ```rust
  // examples/generate_fixture.rs:29-37
  let mut term = vt100::Parser::default();
  term.process(&prev_input);
  let screen = helpers::FixtureScreen::from_screen(term.screen());

  let output_file = std::fs::File::create(format!(
      "tests/data/fixtures/{name}/{i}.json"
  ))
  .unwrap();
  serde_json::to_writer_pretty(output_file, &screen).unwrap();
  ```

- CI:
  `.github/workflows/tests.yaml:9-56` runs a matrix over `linux`,
  `linux-musl`,
  `macos` and `windows`,
  each with `""` and `--no-default-features`,
  using `cargo nextest run --all-targets` and `cargo test --doc`.
  The `linux-musl` job installs `clang-18` and sets `TARGET_CC` and `TARGET_AR`.
  The `lint` job runs `cargo clippy --all-targets -- -Dwarnings`,
  `cargo fmt --check` and `cargo deny check`
  (`.github/workflows/tests.yaml:57-67`).
  The `doc` job runs `cargo doc --no-deps` with `RUSTDOCFLAGS=-D warnings`
  (`.github/workflows/tests.yaml:68-75`).
  The `msrv` job runs `cargo check --lib --all-features` on Rust 1.85.0
  (`.github/workflows/tests.yaml:76-83`).
  The `.travis.yml` file is an old configuration with stable,
  beta and nightly entries;
  no GitHub Actions workflow runs the fuzzer,
  checks coverage,
  or runs mutation tests.
- Fuzzing:
  `fuzz/Cargo.toml` uses `afl` and `vt100` by path;
  `fuzz/src/main.rs:82-104` is an `afl::fuzz!` entry point that feeds each byte
  and checks `state_formatted`,
  `state_diff`,
  empty-screen diff,
  and `rows_formatted` round trips with `helpers::compare_screens`.
  `fuzz/in/` contains seed files named by feature;
  `bin/fuzz` builds `cargo afl` and launches `tmux` windows of fuzzers,
  and `bin/regen-fuzz` regenerates seeds from fixture `.in` files.
  The fuzzer is not wired into CI.
- Mutation:
  no `cargo-mutants`,
  mutation harness or mutation configuration was found in the clone.
- Outcome and reason:
  tests cover the named sequences and include property tests,
  resize tests,
  small-screen tests and an AFL fuzz harness with round-trip checks;
  the CI matrix includes Linux,
  macOS and Windows,
  but the fixture expectations are generated by the library itself,
  the fuzzer is not in CI,
  and no mutation testing is present.

- Finalist validation outcome:
  the default,
  no-default,
  musl,
  doc,
  lint,
  format,
  documentation and MSRV checks passed on Linux,
  the default and no-default doctests and nextest suites passed on Windows,
  and the omitted suites are listed with reasons in section `Finalist validation for vt100`.

### Evidence record: source quality

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  module size,
  type and lint posture,
  generated-code boundaries,
  unreachable-state handling and open defects,
  for criterion C6 and the source audit.
- Gate and status:
  targeted source evidence;
  no execution.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src`,
  `Cargo.toml`,
  `issues` and `pull requests`;
  accessed 2026-12-20.
- Size and layout:
  `src` has eleven Rust files,
  from 71 lines in `src/lib.rs` to 1,593 lines in `src/screen.rs`;
  other large files are `src/grid.rs` at 944 lines and `src/term.rs` at 659 lines
  (command `wc -l src/*.rs`).
  There is no generated-code directory,
  no build script,
  and no `unsafe` in `src`.
  `src/lib.rs:36-49` enables `missing_docs` and the pedantic,
  nursery,
  cargo and `as_conversions` clippy warnings,
  while allowing cognitive complexity,
  const-opportunity,
  similar names,
  excessive bools,
  too many arguments,
  too many lines and type complexity.
- Defects and limits from source and tracker:
  open pull request `#56` reports a panic in released `0.18.1`
  when a VS16 emoji widens a cell at the right margin of the bottom row,
  naming `src/screen.rs:985` and `src/screen.rs:1000` `unwrap` calls;
  those `unwrap` calls are present in the tag's `src/screen.rs:985,1000`.
  Open issue `#42` reports that large counts in `CSI n @`,
  `CSI n L` and `CSI n T` did work proportional to the count on `0.16.2`,
  with a measured multi-second stall in the issue body;
  in released `0.18.1` the inspected paths clamp the count to the row or region length
  (`src/grid.rs:625-679,751-765`,
  `src/screen.rs:1335-1359`),
  and `CHANGELOG.md` records performance improvements for those sequences in `0.18.0`;
  no run confirms the issue is fully closed.
  Open pull request `#60` reports that `DECSTBM` (`CSI r`) does not move the cursor as DEC terminals do
  and resets an invalid region differently.
  `src/perform.rs:102-105`,
  `src/screen.rs:1579-1583` and `src/grid.rs:767-778` show the current behaviour.
  Open issue `#54` reports that `Callbacks` cannot call screen control methods such as line feed
  for unknown escapes.
- Outcome and reason:
  the crate is compact,
  documented and `unsafe`-free in its own source,
  with no generated code or build script;
  the tracker records a panic on a VS16 margin case,
  a count-cost issue reported on `0.16.2`,
  and a `DECSTBM` cursor difference in the released tag.

- Finalist validation outcome:
  the published tag `v0.18.1` built and passed its suites on Linux and Windows;
  the width-change row differences in the consumer boundary match the documented truncation and no-reflow behavior;
  no source-level defect was newly reproduced by this run beyond those recorded width-change rows.

### Evidence record: maintenance audit

- Candidate and version:
  `vt100` `0.18.1`,
  tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  maintenance responsiveness,
  release cadence and maintainer concentration,
  for criterion C7.
- Gate and status:
  metadata audit;
  no candidate code run;
  sample limited to the skill's rule.
- Primary URL and section:
  [doy/vt100-rust](https://github.com/doy/vt100-rust),
  issues,
  pull requests,
  commits,
  tags,
  and [crates.io versions](https://crates.io/crates/vt100/versions);
  accessed 2026-12-20.
- Release cadence:
  crates.io shows `0.15.2` on 2023-02-05,
  `0.16.0` on 2025-07-08,
  `0.16.1` on 2025-07-10,
  `0.16.2` on 2025-07-12,
  `0.17.0` on 2026-10-18,
  `0.18.0` on 2026-10-19 and `0.18.1` on 2026-10-19T07:38:53Z.
  Tags exist for those releases,
  including `v0.18.1`;
  `gh release list` is empty because the project does not publish GitHub releases.
  Repository `pushed_at` is 2026-10-19T07:39:15Z,
  and there are no commits after 2026-10-19 in the 12-month commit query.
  `CHANGELOG.md:1-120` lists the 0.16 to 0.18 changes,
  including `0.18.1` fixing the contents of `0.18.0`.
- Issue sample:
  `gh api 'search/issues?q=repo:doy/vt100-rust+type:issue+updated:>=2025-12-20&sort=updated&order=desc&per_page=10'`
  returned `total_count` 7,
  so all seven issues updated in the last 12 months were inspected:
  - `#54` open 2026-11-11,
    0 comments,
    `Callbacks` access to parser and grid methods;
  - `#17` closed 2026-10-19 by `doy`,
    0 comments,
    missing `MouseProtocolEncoding` modes;
  - `#37` closed 2026-10-18 by `doy` with comment "fixed in 0.17.0",
    5 comments,
    small-screen panic;
  - `#26` closed 2026-10-18 by `doy` with comment "fixed in 0.17.0",
    2 comments,
    missing HVP;
  - `#28` closed 2026-10-18 by `doy`,
    1 comment from the reporter,
    `Row::clear_wide` panic after truncating a wide character;
  - `#43` open 2026-10-06,
    0 comments,
    missing movement and mode sequences including `CSI s` and `CSI u`;
  - `#42` open 2026-10-06,
    0 comments,
    large-count performance on 0.16.2.
  None of the seven has a label,
  assignee or milestone.
  `gh issue list --state open` returns five open issues;
  the other two are `#12` from 2023 and `#6` from 2022,
  both with no comments.
  There is no maintainer reply on the three open recent issues.
  A search for `security` in issues returned none.
- Pull-request sample:
  `gh api 'search/issues?q=repo:doy/vt100-rust+type:pr+updated:>=2025-12-20&sort=updated&order=desc&per_page=10'`
  returned `total_count` 35,
  so the 10 most recently updated pull requests were inspected:
  `#61` (ANSI insert mode,
  open),
  `#60` (`DECSTBM` cursor and invalid regions,
  open),
  `#51` (OSC 8 hyperlinks,
  open,
  2 contributor comments),
  `#59` (`CSI s` and `CSI u`,
  open),
  `#58` (`HPR` and `VPR`,
  open),
  `#57` (`CBT`,
  open),
  `#56` (VS16 wrap panic,
  open),
  `#55` (resize reflow,
  open),
  `#45` (height resize,
  closed unmerged),
  and `#53` (`unhandled_dcs`,
  open).
  Nine are open and one is closed.
  None of the nine open pull requests has a maintainer review or maintainer comment in the sample;
  the only maintainer reply is on closed `#45`:
  "i've instead just gone ahead and reincorporated the changes from the atuin-vt100 fork directly."
  (`#45` was opened 2026-10-18 and closed 2026-10-19 without merge).
  `#51` has two comments from contributors.
  The merged-pull-request search returns two merged pull requests in the repository's history,
  `#10` in 2023 and `#20` in 2025-07;
  the October 2026 work landed as commits on `main`,
  and recent pull requests are unreviewed at the access date.
- Maintainer concentration:
  `gh api 'repos/doy/vt100-rust/commits?since=2025-12-20T00:00:00Z&per_page=100' --paginate`
  returned 45 commits.
  All 45 have committer `doy`;
  authors are `taylordotfish` on 17,
  `doy` on 16,
  `Junyi-99` on 3,
  `KacperLa` on 2,
  and one each for `ealmloff`,
  `erickt`,
  `rezigned`,
  `zzz`,
  `donbeave`,
  `reubeno` and `cpacejo`.
  Repository contributors are `doy` with 426 contributions,
  `taylordotfish` with 17,
  and single-digit contributions from the rest.
  The repository has one committer and owner,
  with one regular contributor.
- Merges reaching releases:
  the 2026-10-18 and 2026-10-19 commits were released as `0.17.0`,
  `0.18.0` and `0.18.1` on those dates;
  no commits landed after the last release at the access date.
  The project is not abandoned,
  but at 2026-12-20 it has been quiet for two months with six open pull requests
  from October to December and no maintainer reply on them or on the three recent open issues.
- Outcome and reason:
  a single-maintainer project with a bursty release history,
  recent releases in October 2026,
  one active contributor,
  and unanswered recent pull requests and issues including fixes for the missing cursor sequences and VS16 panic.

- Finalist validation outcome:
  the maintenance sample was not rerun;
  validation confirmed the tag and release identity already recorded,
  and no recommendation or score follows from it.

### Evidence record: Windows x86-64 support

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  whether the library supports the Windows x86-64 PowerShell tests in a Windows guest,
  for H1 and criterion C8.
- Gate and status:
  targeted source evidence;
  pass at source and CI configuration level;
  no Windows run made.
- Primary URL and section:
  [tag v0.18.1 tree](https://github.com/doy/vt100-rust/tree/v0.18.1),
  `src`,
  `Cargo.toml`,
  `.github/workflows/tests.yaml`,
  `deny.toml`,
  `examples`;
  accessed 2026-12-20.
- Source portability:
  `src` contains no `cfg(windows)`,
  no `cfg(unix)` and no OS-specific API;
  its only conditional compilation is the `std` feature for `std::io::Write`
  and the optional `embedded-io` feature
  (`src/parser.rs:158-195`).
  The normal dependencies are platform-independent.
- CI and target declaration:
  `.github/workflows/tests.yaml:14-27` includes target `windows` with `os: windows-latest`
  and runs the default and `--no-default-features` options
  (`tests.yaml:55-56`).
  `deny.toml:2-8` includes `x86_64-pc-windows-msvc`.
- Dev-dependency nuance:
  `nix` is a dev-dependency (`Cargo.toml:24`),
  but its only use is inside the Unix-gated example module
  (`examples/real_terminal_compare.rs:1-6`,
  `examples/unix/mod.rs:1`,
  `examples/unix/real_terminal_compare.rs:13-17`);
  `terminal_size` is also a dev-dependency and has a Windows implementation.
- Outcome and reason:
  the library source is platform-neutral and the upstream CI declares a Windows job;
  the Windows PowerShell guest test still needs a real consumer-boundary run.

- Finalist validation outcome:
  the Windows x86-64 guest built the crate at the pinned revision and passed 161 default and 157 no-default nextest tests plus both doctest counts;
  the pwsh pseudo-console six-case boundary had zero differing rows and zero differing cursors.
  Tools,
  failed attempts,
  guest crashes and omitted suites are recorded in section `Evidence record: Windows x86-64 guest build, tests and pwsh pseudo console`.

## Source-evidence advantages and limits of vt100

This list is factual source evidence and is not a score,
rating or recommendation.

Advantages shown by source:

- `vt100` is a pure-Rust MIT crate with a small production dependency surface:
  `itoa`,
  `unicode-width` and `vte` with `arrayvec` and `memchr`,
  and optional `embedded-io`.
- `ESC 7` and `ESC 8` save and restore cursor position,
  origin mode and attributes;
  the main relative and absolute moves and erase-to-end commands are implemented and tested.
- The pending-wrap state is represented explicitly through the cursor column and a row wrap flag,
  and `Screen::row_wrapped` exposes it.
- Width counts come from `unicode-width`,
  including a VS16 measurement for emoji presentation,
  with a documented width-3 clamp.
- The public API feeds bytes and reads per-row text,
  cells,
  cursor position,
  scrollback offset and length,
  `on_scroll` rows and full formatted captures.
- Bracketed paste mode is tracked and exposed.
- The crate has no `build.rs`,
  no `unsafe` in its source,
  and a CI matrix that includes Linux,
  macOS and Windows plus clippy,
  fmt,
  deny,
  docs and MSRV jobs.

Limits shown by source:

- `CSI s` and `CSI u` are not implemented;
  both go to `unhandled_csi` and the cursor is not saved or restored.
  This fails H3 as written.
  An open pull request `#59` adds them but is not in `0.18.1`.
- `CSI a` (`HPR`) and `CSI e` (`VPR`) are missing,
  and issue `#43` lists further missing sequences and modes.
- Shell queries are ignored rather than answered;
  the crate has no response output path.
  `CSI ? 2026 h/l` and mode queries are unhandled.
- Window width changes truncate or extend instead of reflowing,
  and the library does not track terminal size without an explicit `set_size` call.
- The pending-wrap cursor can report column equal to the screen width,
  which a test reading `cursor_position()` must account for.
- The fixture test expectations are generated by the library itself,
  so they are regression snapshots rather than an independent terminal oracle.
- The open tracker reports a VS16 margin panic,
  a count-cost issue reported on `0.16.2`,
  and a `DECSTBM` cursor difference in the released tag.
- The project has one committer,
  and recent pull requests and issues including fixes for missing cursor sequences
  and the VS16 panic have no maintainer reply at the access date.
- The targeted source evidence phase performed no execution,
  benchmark,
  Windows guest run or consumer-boundary test.
  Section `Finalist validation for vt100` later records the Linux and Windows suites and consumer boundaries;
  no benchmark,
  memory profile or fuzz campaign was run.

## Hard-gate outcomes for vt100

- Category fit:
  pass at screening and source evidence.
  `vt100` is an inspectable Rust terminal parser library.
- H1 Linux x86-64 and Windows x86-64:
  pass at source,
  CI configuration and finalist validation;
  no OS-specific source and a declared Windows CI job.
  Linux x86-64 suites and the four-shell consumer boundary ran in the validation container,
  and Windows x86-64 suites and a PowerShell pseudo-console boundary ran in the
  guest on the `x86_64-pc-windows-gnu` target.
- H2 development dependency and byte stream:
  pass at source level.
  The crate is a library with `Parser::process(&[u8])`,
  no binary or daemon,
  and fits a dev-dependency of `package/async-prompt/cli`.
- H3 sequence coverage:
  fail at targeted source evidence as written.
  `CSI s` and `CSI u` are not implemented;
  `ESC 7` and `ESC 8` work,
  the main movement and erase sequences work,
  wrap and pending wrap work,
  bottom-row scrolling and scroll regions work,
  explicit resize works,
  width uses `unicode-width`,
  and bracketed paste mode is tracked.
  Shell queries are ignored without screen changes,
  not answered.
  `CSI a` and `CSI e` are also missing.
  This failure does not bear on the use:
  [`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`](which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md)
  records that no program the tests drive emits `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`,
  and the raw captures of the four Linux shells and the Windows `pwsh` pseudo console contain none of those sequences.
- H4 test read API:
  pass at source level.
  Rows,
  cells,
  cursor position and scrollback are readable through the public API,
  including `on_scroll` and full formatted capture.
- H5 licence,
  inspectability and provenance:
  pass at source level and finalist validation.
  MIT is compatible with `LGPL-3.0-or-later`,
  the source is public and tagged,
  no prebuilt artifact is required,
  and the build has no native step.
  The built production consumer tree resolved six crates in the Linux and Windows builds;
  the full transitive licence closure was checked by `cargo deny check`,
  whose licences check passed.
- H6 dependency surface and build:
  pass at source,
  manifest and finalist validation level.
  Three direct normal dependencies,
  two transitive crates on default features,
  no build script in `vt100` or `vte`,
  no daemon or test-time network use from the library;
  the Linux container built from the locked crates and the Windows guest built with Rust and MinGW only.
- Overall:
  no screening hard gate failed,
  and H3 fails at targeted source evidence because released `0.18.1` ignores `CSI s` and `CSI u`.
  That failure does not bear on the use,
  because no program the tests drive emits those sequences,
  as recorded in section `Readings checked and disagreements` and in
  [`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`](which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md).
  Finalist validation is recorded for `vt100`;
  it passed finalist validation,
  scores 24 of 32 or 75.0 at baseline weight 1 in section `Weighted scoring for validated finalists`,
  and ranks second at baseline or first when the C5 weight is 2 or more.

## Finalist validation execution manifest for vt100

This manifest was written on 2026-12-20T18:05:41-05:00 before this run executed any candidate code.
It amends the not-run manifest of the targeted source evidence phase for the finalist validation run
`pi-validate-vt100-for-reading-a-shells-screen-in-tests-1`.
Every command below was inspected against the candidate tree read in the
targeted source evidence phase and the linked execution manifests.
An undeclared command,
write,
network endpoint or native boundary stops execution and amends this manifest before continuing.

- Candidate and pinned revision:
  `vt100` `0.18.1` at tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  clone origin `https://github.com/doy/vt100-rust`.
  A fresh shallow clone is made in the run scratch folder at
  `~/temp/agent/pi-validate-vt100-for-reading-a-shells-screen-in-tests-1-scratch/vt100-rust-at-v0.18.1`
  with plain `git`,
  a disposable `HOME` and `XDG_RUNTIME_DIR` under that scratch folder,
  and `DBUS_SESSION_BUS_ADDRESS` unset.
  The repository and the home folder are never mounted into a container.
  A tar stream of the clone is copied into a named Podman volume with `podman cp` or stdin,
  and no host path is bind-mounted.
- Artifact checksums:
  the source pin uses the checksums recorded in the targeted source evidence section:
  `Cargo.toml` SHA-256
  `037cc249dd9f396154a944e39cce012dea193149bd0ed9e853525a6fa6e5e502`,
  `Cargo.lock` SHA-256
  `f6590dd7818fbd145f150043cb5ec1f1266ffd5b6bac1bc96a1b9b2cde4c0e2b`,
  `LICENSE` SHA-256
  `53a04b0a11073f3d0183c31a4b7bdf9a3f68d453adeec136e59e5a9d9a554370`,
  `CHANGELOG.md` SHA-256
  `d125987ddb6ab7e88531dca09e2efc7f5d763344c43a92fa7d5a933e2891e546`,
  `src/screen.rs` SHA-256
  `d9dbe7ba7ae6952d0cd7cd12e65a8827c755faf4897252d9893329ea80fcc81d`,
  `src/grid.rs` SHA-256
  `96a3c27c1e11015ced41dba140033089305ed98d37cedb6acc5cb93a1455efb6`,
  `src/perform.rs` SHA-256
  `3874356974d7f049a7033b12c8b39c104e7704d6c3563eea67dddd69a7cbb2a6`,
  and the production dependency `vte` `0.15.0` crates.io tarball SHA-256
  `a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`.
  The clone command uses `--depth 1 --branch v0.18.1`.
- Linux container and image:
  the validation image is derived from
  `docker.io/cachyos/cachyos-v4@sha256:11c1cfc3b11f0b9594f4931d3bde8724411e07dc53648012273e9759d36579bb`
  (local image ID `b2b292399d5966c3b10963b5bee68dd6e2d9e2a384695a4c70960b80b61d2bdc`);
  the image ID actually produced by the build is recorded with the validation evidence.
  The derived validation image adds only build,
  test and shell tools:
  Rust stable and Rust 1.85.0 through rustup with clippy and rustfmt,
  `cargo-nextest`,
  `cargo-deny`,
  a C linker for Rust targets,
  `bash`,
  `zsh`,
  `fish`,
  `pwsh` 7.7.1 Linux,
  `tmux` and `python3`.
  No package is installed on the host.
  Package and tool versions are recorded with the validation evidence.
- Linux container policy:
  every candidate container runs with `podman run --rm`,
  `--cpus=2`,
  `--memory=2g`,
  `--pids-limit=256`,
  `--blkio-weight=10`,
  a disposable `HOME`,
  `XDG_RUNTIME_DIR` and `TMPDIR` under `/work`,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  no ambient credentials,
  no real home or repository mount,
  and `--network=none` after the separately inspected dependency-fetch phase.
  The dependency-fetch phase runs containers with network enabled for
  `cargo fetch --locked` from crates.io and `cargo deny fetch db` from the RustSec
  advisory database at `https://github.com/rustsec/advisory-db`,
  writes the Cargo registry cache and advisory database into the named validation volume,
  and runs no candidate code.
  Podman has no network named `user`;
  a first image-inspect probe was refused before any network call,
  and the fetch containers use Podman's default network instead.
  The source copy is made read-only in the volume before any test runs.
  Long host commands run in `systemd-run --user --scope --slice=agent-work.slice` with `--expand-environment=no`,
  `CPUQuota=200%`,
  `MemoryMax=4G`,
  `TasksMax=2048` and `IOWeight=1`;
  container ceilings are the 2 GiB memory,
  2 CPU and 256 process limits above.
  The wall-clock ceiling belongs to the command or process boundary and to the per-case deadlines in the harness.
  All logs and captures a reader needs are copied into the run scratch folder.
- Exact top-level Linux commands:
  - clone:
    `HOME=<scratch>/git-home XDG_RUNTIME_DIR=<scratch>/git-run env -u DBUS_SESSION_BUS_ADDRESS git clone --depth 1 --branch v0.18.1 https://github.com/doy/vt100-rust.git <scratch>/vt100-rust-at-v0.18.1`
  - copy the clone into the named Podman validation volume and verify the recorded checksums inside it;
  - dependency and advisory-database fetch with network:
    `podman run --rm --cpus=2 --memory=2g --pids-limit=256 --blkio-weight=10 -v vt100-validation-work:/work -w /work/src <validation-image> cargo fetch --locked`
    and `cargo deny fetch db`;
  - default CI-equivalent commands with `--network=none` in the same volume:
    `cargo nextest run --all-targets --locked`,
    `cargo nextest run --all-targets --no-default-features --locked`,
    `cargo test --doc --locked`,
    `cargo test --doc --no-default-features --locked`,
    `cargo clippy --all-targets --locked -- -Dwarnings`,
    `cargo fmt --check`,
    `cargo deny check`,
    `RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps --locked`,
    and the MSRV check `cargo +1.85.0 check --lib --all-features --locked`;
  - relevant non-default suites:
    the ignored upstream tests through `cargo nextest run --all-targets --locked --run-ignored all`;
    the example and fixture generators are inspected and run only where a command is named in the validation record;
  - consumer boundary:
    a small Rust test crate in the validation volume depends on `vt100` by path,
    reads the raw byte captures saved from the shell pseudo-terminals,
    creates `vt100::Parser` with the recorded rows and columns,
    feeds each capture with `Parser::process`,
    and prints every visible row and the cursor position;
    a harness inside the container starts bash,
    zsh,
    fish and `pwsh` 7.7.1 Linux in tmux panes under throwaway `HOME` and configuration folders at `80x24`,
    `60x12`,
    `40x12`,
    `80x8` and `30x24`,
    drives the cases named in the validation record,
    saves the raw bytes with `tmux pipe-pane`,
    saves the matching `tmux capture-pane` rows and cursor,
    and includes a reserved-row paint using `ESC 7`,
    `CSI A`,
    text and `ESC 8` written to the same pseudo-terminal;
    the Rust test output and the tmux captures are compared row by row and for the cursor.
- Windows guest:
  one local libvirt guest named `vt100-val-screen-2026-12-20-1`,
  created by
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 4 --memory 8 vt100-val-screen-2026-12-20-1`
  from `~/Monochromatic`,
  used only for this run,
  and destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy vt100-val-screen-2026-12-20-1`,
  then checked absent with `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`.
  The guest receives the `vt100` source at the pinned revision and downloads from their official release hosts:
  Rust through rustup for `x86_64-pc-windows-gnu`,
  a WinLibs MinGW-w64 zip for the GNU linker,
  PowerShell 7.7.1,
  Python 3.13.11,
  and the PyPI wheels `pywinpty`,
  `pyte` and `wcwidth` for the pseudo-console driver,
  plus `cargo-nextest` for the Windows CI command where its Windows zip downloads.
  runs the Windows upstream test commands
  (`cargo test --locked` and the Windows target checks inspected from CI),
  runs a consumer harness that drives `pwsh.exe` in a pseudo console,
  saves the raw bytes that `pwsh` wrote,
  and feeds them to the candidate test binary.
  No host credentials or home folder are mounted in the guest;
  files move through `mvm push` and `mvm pull`,
  and the guest uses its user-mode network only to download the named tools.
- Statically discovered lifecycle,
  generated,
  subprocess,
  plugin,
  native,
  Wasm and shell commands reachable from the candidate tree and validation harness:
  - `cargo`,
    `rustc`,
    the linker,
    `cargo nextest`,
    `cargo test`,
    `cargo clippy`,
    `cargo fmt`,
    `cargo deny`,
    `cargo doc` and `cargo check`;
  - the production dependency graph in `Cargo.toml` and `Cargo.lock`:
    `itoa`,
    `unicode-width`,
    `vte`,
    `arrayvec` and `memchr` on default features,
    plus optional `embedded-io`;
  - the dev-dependency graph built for tests:
    `nix`,
    `quickcheck`,
    `rand`,
    `serde`,
    `serde_json` and `terminal_size`,
    with their Cargo.lock transitive crates;
  - no `build.rs` in `vt100` or `vte`;
    build scripts of dev-dependency transitive crates are fetched by Cargo,
    inspected in the registry cache before compilation,
    and run only inside the resource-bounded container or guest;
  - tests read `tests/data/fixtures/**`,
    `tests/data/crawl` and `tests/data/weechat.typescript`;
    tests spawn no subprocess and use no network;
  - examples `process*.rs` read crawl frames and write stdout;
    `examples/generate_fixture.rs` removes and recreates `tests/data/fixtures/{name}`
    and writes `.typescript` and `.json` files;
    `examples/generate_fuzz.rs` removes and writes `fuzz/in/{name}`;
    `examples/unix/real_terminal_compare.rs` changes terminal termios on stdin,
    opens a file argument,
    writes `compare.log` and sends escape sequences to stdout,
    and is Unix-only;
  - `bin/regen-fixtures`,
    `bin/regen-fuzz`,
    `bin/fuzz` and `bin/perf` are repository shell scripts that are not run unless the validation record names them;
    `bin/fuzz` would use `tmux`,
    `cargo afl` and `perf`-style fuzzing,
    and `bin/perf` modifies `Cargo.toml`,
    writes `perf.*` and calls `perf`,
    `perl`,
    `~/coding/src/FlameGraph` and `firefox`;
  - the consumer harness runs `bash`,
    `zsh`,
    `fish`,
    `pwsh`,
    `tmux`,
    `python3`,
    `cargo` and the compiled Rust consumer test;
  - the Windows guest runs `mvm` push/exec/pull,
    `cargo`,
    `rustc`,
    `pwsh.exe` and the Python or PowerShell pseudo-console driver.
- Files inspected to establish the tree:
  `Cargo.toml`,
  `Cargo.lock`,
  `LICENSE`,
  `CHANGELOG.md`,
  `deny.toml`,
  `README.md`,
  `.github/workflows/tests.yaml`,
  `.travis.yml`,
  `src/*.rs`,
  `tests/*.rs`,
  `tests/helpers/*.rs`,
  `tests/data/fixtures/**`,
  `examples/*.rs`,
  `examples/unix/*.rs`,
  `fuzz/Cargo.toml`,
  `fuzz/Cargo.lock`,
  `fuzz/src/main.rs`,
  `bin/*`,
  the unpacked `vte` `0.15.0` manifest,
  source and licence files,
  and the linked manifests of the other two candidate evidence files.
- Expected reads,
  writes,
  subprocesses,
  network endpoints and outputs:
  - reads:
    the copied source tree,
    test fixtures and captured inputs,
    Cargo registry crates and the installed toolchains,
    the shell raw captures and tmux screen captures;
  - writes:
    the Podman validation volume for source,
    Cargo cache,
    Cargo target and harness files,
    the scratch folder for logs,
    raw bytes,
    captures and measurements,
    the disposable home and temp folders inside the container and guest,
    and the Windows guest disk through its tools;
  - subprocesses:
    compiler,
    linker,
    cargo and nextest,
    the validation image build and package installation tools,
    `podman`,
    `tmux`,
    the four shell programs,
    the Python harness and the compiled Rust consumer test,
    and the Windows guest agent and tools;
  - network endpoints:
    crates.io and its index and static download hosts during `cargo fetch --locked`
    and the guest builds,
    `https://github.com/rustsec/advisory-db` during `cargo deny fetch db`,
    package repositories during validation image build,
    Microsoft and Rust release hosts for the guest tools and Linux `pwsh` archive,
    `static.rust-lang.org`,
    `github.com` release assets,
    `python.org`,
    `pypi.org` and `files.pythonhosted.org` for the guest tools,
    and no network from any container running candidate code or tests;
  - outputs:
    build and test logs,
    exit statuses,
    raw byte captures,
    tmux captures,
    vt100 rows and cursor,
    row comparisons,
    guest logs,
    and destroyed guest verification.
- Success,
  failure,
  cleanup and stop conditions:
  success means every declared container and guest command exits as recorded,
  expected suite and test names appear,
  the consumer boundary runs every named case and reports each differing row,
  and the per-case comparison results are saved;
  failure means a nonzero exit,
  a missing expected test,
  a crash,
  an unexpected output or screen difference not reported,
  an undeclared command,
  write,
  network endpoint or native boundary,
  or a ceiling hit.
  On failure,
  stop,
  keep the complete output once under its own name,
  and amend this manifest before continuing.
  Cleanup removes the named Podman validation volume and every container by its own name,
  stops every process this run started,
  and destroys the Windows guest by the name above and confirms it gone with `list`.
  The Podman validation image is removed by its image ID after the run,
  and no deletion uses a variable.
- Deviations from default isolation:
  the dependency-fetch and image-build phases have network enabled,
  `cargo deny fetch db` fetched the advisory database,
  and the named Windows guest has user-mode network for tool downloads;
  candidate containers run with network disabled after fetch.
  The container ceiling is the skill default 2 GiB,
  2 CPUs and 256 processes;
  no higher ceiling was needed and none was measured.
  No external `timeout` wraps routine verification;
  per-case deadlines live inside the harness and the command boundary.
- Deviations recorded during execution:
  Podman has no network named `user`;
  the fetch phases used Podman's default network,
  and every candidate test container used `--network=none`.
  The Windows guest ran Rust `stable` 1.100.1 for `x86_64-pc-windows-gnu`
  with the WinLibs MinGW-w64 16.2.0 toolchain because MSVC Build Tools were absent;
  `cargo-nextest` for Windows needed the Microsoft Visual C++ 2015 to 2022
  x64 redistributable before its binary would start,
  and that was installed first.
  Python 3.13.11 was installed as the official embeddable zip plus `get-pip.py`,
  because the full installer's MSI package cache was inaccessible to the guest agent's SYSTEM account.
  The first Windows guest instance crashed during setup
  (`reason=crashed` in its libvirt log,
  after heavy concurrent downloads);
  it was destroyed by name and a fresh guest under the same name was created.
  That instance also crashed during the no-default nextest suite,
  so a disk clone named `vt100-val-screen-2026-12-20-2` was created from it,
  the crashed guest was destroyed by name,
  and the clone completed the remaining Windows checks.
  Both guests were destroyed by name and `mvm --backend libvirt list` showed no `vt100` guest before this run ended.
- Status:
  executed;
  all results,
  including the Linux and Windows consumer boundaries,
  are recorded in section `Finalist validation for vt100`.

## Finalist validation for vt100

This section is the finalist validation evidence for `vt100` `0.18.1`.
The skill's `Finalist validation` and `External execution gate` govern it.
It records what was run and seen,
and it recommends and scores nothing.
Only the project declares work complete (rule `SGO`).

### Evidence record: Linux x86-64 container environment and image

- Candidate and version:
  `vt100` `0.18.1`,
  tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  fresh shallow clone of `https://github.com/doy/vt100-rust` in the run scratch folder at `vt100-rust-at-v0.18.1`,
  made with plain `git` under a disposable `HOME` and `XDG_RUNTIME_DIR`
  and with `DBUS_SESSION_BUS_ADDRESS` unset.
  The clone's `Cargo.toml`,
  `Cargo.lock`,
  `LICENSE`,
  `CHANGELOG.md`,
  `src/screen.rs`,
  `src/grid.rs` and `src/perform.rs`
  hashed to the same SHA-256 values recorded in the targeted source evidence section,
  and the clone HEAD was exactly `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  the validation environment must be disposable,
  resource bounded,
  secret free and free of this repository and the home folder.
- Gate and status:
  external execution gate;
  pass,
  after the manifest amendment recorded in section `Finalist validation execution manifest for vt100`.
- Linux container image and digest:
  base image `docker.io/cachyos/cachyos-v4` at digest
  `sha256:11c1cfc3b11f0b9594f4931d3bde8724411e07dc53648012273e9759d36579bb`,
  local image ID `b2b292399d5966c3b10963b5bee68dd6e2d9e2a384695a4c70960b80b61d2bdc`.
  Derived validation image `localhost/vt100-validation:2026-12-20`,
  image ID `b51eb0ee93fe6b3db78526fade3e1877a72d24cb5f9c147adb4e25d7357adfe7`,
  built from a scratch `Containerfile` that adds `base-devel`,
  `git`,
  `curl`,
  `ca-certificates`,
  `rustup`,
  `cargo-nextest`,
  `cargo-deny`,
  `tmux`,
  `zsh`,
  `fish`,
  `clang`,
  `musl`,
  `lld`,
  `icu`,
  `openssl` and `python` with `pacman`,
  installs Rust `stable` (`rustc 1.100.1`,
  commit `20ddd0171`),
  the `clippy` and `rustfmt` components,
  the Rust `1.85.0` toolchain and the `x86_64-unknown-linux-musl` target through `rustup`,
  and installs PowerShell `7.7.1` from Microsoft's Linux release archive after
  checking its SHA-256 `a65a8c81e51dbc4d4f492c737b0a0c635444107748bfb470b04819932dde79eb`.
  Versions printed inside the running validation container:
  `cargo 1.100.1 (3acc79c0c 2026-11-05)`,
  `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  `cargo 1.85.0 (d73d2caf9 2024-12-31)`,
  `cargo-nextest 0.9.151`,
  `cargo-deny 0.22.3`,
  `tmux 3.8a`,
  `zsh 5.9.3`,
  `fish 4.9.3`,
  `GNU bash 5.3.20`,
  `PowerShell 7.7.1`,
  `Python 3.14.10`,
  `cc (GCC) 16.2.1`,
  `clang version 23.1.7`.
- Boundaries and mounts:
  every candidate container ran with `podman run --rm --cpus=2 --memory=2g --pids-limit=256 --blkio-weight=10`,
  a named Podman volume `vt100-validation-work` mounted at `/work`,
  a disposable `HOME=/work/home`,
  `TMPDIR=/work/tmp`,
  `XDG_RUNTIME_DIR=/work/run`,
  `CARGO_HOME=/work/cargo`,
  `CARGO_TARGET_DIR=/work/target`,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  and `--network=none` for every test,
  lint,
  doc and consumer run.
  No host directory was mounted:
  the clone was streamed into `/work/src` with `tar` through `podman run -i`,
  and `/work/src` was made read-only with `chmod -R a-w` before any test ran.
  The only networked containers were the separate dependency and advisory fetch phases,
  recorded in the next record.
  Every host command ran in `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
  with `CPUQuota=200%`,
  `MemoryMax=4G`,
  `TasksMax=2048`,
  `IOWeight=1` and `RuntimeMaxSec=900`,
  except the short scratch container copies.
- Command,
  working directory,
  exit status and elapsed time:
  the environment probe
  `podman run --rm --cpus=1 --memory=1g --pids-limit=64 --network=none localhost/vt100-validation:2026-12-20 bash -lc ...`
  printed the versions above and exited 0.
- Score fields:
  not applicable;
  this record scores nothing.
- Outcome:
  pass;
  a pinned,
  bounded,
  network-isolated Linux x86-64 validation environment was built
  and the candidate source matched the pinned revision.

### Evidence record: Linux dependency fetch and default CI-equivalent path

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  the complete default CI path from `.github/workflows/tests.yaml`
  must run on Linux x86-64 for the consumer's platform,
  and its `cargo deny check` result must be diagnosed.
- Gate and status:
  finalist validation;
  default CI-equivalent suites pass except `cargo deny check`,
  whose failure is diagnosed as being outside the production and consumer surface.
- Commands,
  boundaries,
  exit status and elapsed time:
  - dependency fetch,
    with network enabled:
    `podman run --rm --cpus=2 --memory=2g --pids-limit=256 --blkio-weight=10 -v vt100-validation-work:/work -w /work/src localhost/vt100-validation:2026-12-20 bash -c 'cargo fetch --locked'`,
    exit 0,
    log `linux-dependency-fetch.log`;
    it downloaded the crates in the checked-in `Cargo.lock`,
    including `vte 0.15.0`,
    `unicode-width 0.2.2`,
    the dev dependencies and their transitive crates.
  - default tests,
    `--network=none`,
    from `/work/src`:
    `cargo nextest run --all-targets --locked`,
    exit 0,
    container wall 30 s,
    test summary `Summary [ 17.207s] 161 tests run: 161 passed, 5 skipped`,
    log `linux-nextest-default.log`.
    The suite and names include `vt100::csi absolute_movement`,
    `relative_movement`,
    `ed`,
    `el`,
    `scroll`,
    `vt100::escape decsc`,
    `decsc_resize`,
    `vt100::text wide`,
    `combining`,
    `wrap`,
    `vt100::emoji_width vs16_emoji_occupies_two_columns`,
    `vt100::quickcheck qc_resizes_short`,
    `qc_structured_short`,
    `qc_random_short`,
    and `vt100::window_contents formatted_basic_scrollback`.
  - no-default-features tests:
    `cargo nextest run --all-targets --no-default-features --locked`,
    exit 0,
    container wall 27.71 s,
    `Summary [ 19.511s] 157 tests run: 157 passed, 5 skipped`,
    log `linux-nextest-no-default.log`.
  - doc tests:
    `cargo test --doc --locked`,
    exit 0,
    `2 passed`,
    and `cargo test --doc --no-default-features --locked`,
    exit 0,
    `2 passed`,
    logs `linux-doctest-default.log` and `linux-doctest-no-default.log`.
  - lint job,
    from `/work/src`:
    `cargo clippy --all-targets --locked -- -Dwarnings`,
    exit 0,
    7.31 s,
    log `linux-clippy.log`;
    `cargo fmt --check`,
    exit 0,
    1.21 s,
    log `linux-fmt.log`.
  - doc job:
    `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked`,
    exit 0,
    1.34 s,
    log `linux-doc.log`.
  - MSRV job:
    `cargo +1.85.0 check --lib --all-features --locked`,
    exit 0,
    2.03 s,
    log `linux-msrv.log`.
  - license and advisory job:
    the first `cargo deny check` failed to fetch the advisory database because the container had no network,
    log `linux-cargo-deny-check.log`;
    the database was fetched in a separate networked container with `cargo deny fetch db`,
    exit 0,
    log `linux-cargo-deny-fetch.log`;
    then `cargo deny --offline check` from `/work/src` exited 1,
    log `linux-cargo-deny-check-offline-run.log`.
    Its banners were `advisories FAILED, bans ok, licenses ok, sources ok`.
    The advisories were `RUSTSEC-2026-0649`,
    `RUSTSEC-2026-0650` and `RUSTSEC-2026-0659` on `serde_json 1.0.154`,
    plus yanked detections on `serde 1.0.229`,
    `serde_core 1.0.229` and `serde_derive 1.0.229`.
- Diagnosis of the `cargo deny` failure:
  every error is in the dev-dependency graph.
  `cargo tree --locked --edges normal`,
  log `linux-dependency-trees.log`,
  shows the production tree is only `vt100`,
  `itoa 1.0.18`,
  `unicode-width 0.2.2`,
  `vte 0.15.0`,
  `arrayvec 0.7.8` and `memchr 2.8.3`.
  A consumer crate depending on `vt100` by path resolved exactly those six entries,
  with no `serde` or `serde_json` in its lock file.
  `src` contains no `serde` or `serde_json` reference:
  `serde_json` is used only by `tests/helpers/fixtures.rs:93` and
  `examples/generate_fixture.rs:37` to read and write local fixture JSON.
  The advisories are therefore outside the production tree,
  the library parser and the consumer boundary.
  The lock file is the upstream tag's checked-in `Cargo.lock`;
  no lockfile was edited.
  The same `cargo deny check` on current advisories would fail in upstream CI at this tag;
  that failure is recorded rather than hidden.
- Score fields:
  not applicable.
- Outcome:
  all default test,
  doc,
  lint,
  format,
  documentation and MSRV suites pass;
  `cargo deny check` fails only on the dev-dependency test-fixture graph,
  which is proven outside the production and consumer surface.

### Evidence record: non-default Linux suites and omitted suites

- Claim and decision relevance:
  the skill asks for every non-default suite relevant to claimed behavior or repo risk,
  and for every omitted suite a command,
  purpose and why it cannot touch the use.
- Gate and status:
  finalist validation;
  relevant non-default suites run and pass;
  omitted suites recorded with reasons outside the consumed surface.
- Commands run,
  exit status and elapsed time:
  - Linux musl target,
    with `TARGET_CC=clang` and `TARGET_AR=llvm-ar` in the same bounded `--network=none` container:
    `cargo nextest run --all-targets --locked --target x86_64-unknown-linux-musl`,
    exit 0,
    `161 tests run: 161 passed, 5 skipped`,
    log `linux-nextest-musl-default.log`;
    `cargo nextest run --all-targets --no-default-features --locked --target x86_64-unknown-linux-musl`,
    exit 0,
    `157 tests run: 157 passed, 5 skipped`,
    log `linux-nextest-musl-no-default.log`;
    `cargo test --doc --locked --target x86_64-unknown-linux-musl`,
    exit 0,
    `2 passed`,
    log `linux-doctest-musl-default.log`;
    `cargo test --doc --no-default-features --locked --target x86_64-unknown-linux-musl`,
    exit 0,
    `2 passed`,
    log `linux-doctest-musl-no-default.log`.
    Upstream CI installs `clang-18` and `llvm-ar-18`;
    this run used `clang 23.1.7` and `llvm-ar` from LLVM 23.
  - ignored upstream fixture tests,
    run with
    `cargo nextest run --all-targets --locked --run-ignored only -E "test(split_escapes_weechat_full) or test(diff_crawl_full)"`,
    exit 0,
    `2 tests run: 2 passed, 164 skipped`,
    `diff_crawl_full` 18.689 s and `split_escapes_weechat_full` 26.589 s,
    log `linux-ignored-full-fixtures.log`.
- Suites omitted,
  with command,
  purpose and why they cannot touch the use:
  - long QuickCheck ignored tests:
    commands
    `cargo nextest run --all-targets --locked --run-ignored only -E "test(qc_resizes_long) or test(qc_structured_long) or test(qc_random_long)"`,
    or the same tests directly.
    Purpose:
    randomized round-trip checks at 1,000,000 resize sessions and structured inputs and 10,000,000 random byte inputs.
    Why they cannot touch the use:
    the short counterparts `qc_resizes_short`,
    `qc_structured_short` and `qc_random_short` already passed with their upstream defaults;
    the long variants execute the same `helpers::contents_formatted_*`
    self-consistency properties over the same generators with larger counts,
    reach no shell,
    no pseudo-terminal and no consumer row or cursor read path,
    and their expected values are generated by `vt100`'s own formatted state,
    not an independent terminal oracle.
  - AFL fuzz harness:
    command `bin/fuzz` (runs `cargo afl build --release` in `fuzz/` and `tmux` windows of `cargo afl fuzz`,
    or `cargo afl build --release` and `cargo afl fuzz -i in -o out -t 30000 ...` in `fuzz/`).
    Purpose:
    AFL fuzzing of the parser through `fuzz/src/main.rs`'s `check_full`,
    `check_diff_empty`,
    `check_diff` and `check_rows` round trips.
    Why it cannot touch the use:
    its oracle is the crate's own serialized-state round trip,
    not an independent terminal screen,
    and it generates no row or cursor expectation the tests consume;
    the crate's locked dependency fetch does not include the `fuzz/` manifest's
    `afl = "*"` and the image has no AFL instrumenter,
    so running it would need a separate uninspected toolchain fetch.
  - fixture and fuzz seed regeneration:
    commands `bin/regen-fixtures` and `bin/regen-fuzz`
    (loop `cargo run --example generate_fixture` and
    `cargo run --example generate_fuzz` over `tests/data/fixtures/*.in`).
    Purpose:
    regenerate checked-in fixture and fuzz seed files.
    Why they cannot touch the use:
    they rewrite test inputs and expected JSON using the crate's own generator;
    they exercise no production code path
    beyond the parser already run by the test suites and would change fixtures rather than validate them.
  - live-terminal comparison example:
    command `cargo run --example real_terminal_compare -- <file>` under a pseudo-terminal.
    Purpose:
    compare the parser against a live terminal through `nix` termios calls.
    Why it cannot touch the use:
    it is an interactive diagnostic example
    that was not part of the CI default path,
    needs a live tty and has no assertion output used by the consumer;
    the consumer boundary below exercises the same parser against tmux and `pwsh` captures.
  - profiling helper:
    command `bin/perf <example>`.
    Purpose:
    build a release example with debug symbols and run `perf record`,
    FlameGraph `perl` scripts and `firefox`.
    Why it cannot touch the use:
    it measures runtime profiles and writes `perf.*` and `perf.svg` plus modifies `Cargo.toml`;
    it tests no screen or cursor correctness and would need `perf`,
    FlameGraph and Firefox absent from the container.
    It was not run.
  - macOS and Windows CI matrix jobs:
    commands `cargo nextest run --all-targets --locked` and the no-default variant on
    `macos-latest` and `windows-latest`,
    plus `cargo test --doc` on each.
    Purpose:
    upstream platform matrix.
    Why macOS cannot touch the use:
    the required platforms are Linux x86-64 and Windows x86-64;
    `vt100` source has no OS-specific code and no macOS path is consumed by the tests of `package/async-prompt/cli`.
    The Windows job was run in the Windows guest and is recorded below.
- Score fields:
  not applicable.
- Outcome:
  Linux musl target and ignored full fixture tests pass;
  every omitted suite is recorded with a command,
  its purpose and a reason outside the consumed surface.

### Evidence record: Linux consumer boundary with bash, zsh, fish and pwsh

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
- Claim and decision relevance:
  the use is a Rust test feeding a real shell session's output bytes to the
  terminal emulator and reading rows and the cursor.
  This record exercises that boundary for bash,
  zsh,
  fish and PowerShell 7.7.1 on Linux inside the bounded container.
- Gate and status:
  finalist validation consumer boundary;
  pass for rows and cursor in every case except two width-change rows,
  both recorded below.
- Harness and commands:
  a Python harness in the container started each shell in its own
  `tmux 3.8a` pane with a throwaway `HOME` and configuration directory,
  attached `tmux pipe-pane` to save the raw bytes written to the pseudo-terminal,
  drove keys with `tmux send-keys`,
  and saved rows and cursor with `tmux capture-pane -p -N -t main` and
  `tmux display-message -p -t main '#{cursor_x},#{cursor_y}'`.
  Shell commands:
  `python3 /work/harness/run_shell_cases.py bash`,
  then `zsh`,
  `fish`,
  `pwsh`,
  inside `podman run --rm --cpus=1 --memory=1g --pids-limit=256 --blkio-weight=10 --network=none`
  with the same volume and no network;
  logs `linux-cases-bash.log`,
  `linux-cases-zsh.log`,
  `linux-cases-fish-retry.log` (the first fish attempt failed on a quoting
  defect in the harness's fish prompt and is kept as `linux-cases-fish.log`),
  and `linux-cases-pwsh.log`.
  The raw and capture files were kept under the `linux-cases/` naming by shell and case.
  A small Rust consumer crate at `/work/consumer` depended on `vt100` by path and its test
  `cargo test --offline -- --nocapture` in
  `podman run --rm --cpus=2 --memory=2g --pids-limit=256 --blkio-weight=10 --network=none`
  created `vt100::Parser::new(rows, cols, 0)`,
  fed each saved raw byte stream with `Parser::process`,
  called `Parser::set_size(24, 30)` at the saved split point for the resize case,
  and compared every visible row,
  trailing spaces trimmed,
  and `Screen::cursor_position()` with the tmux capture.
  Logs:
  `linux-consumer-boundary.log` and `linux-consumer-boundary-full.log` (the full log with every compared row
  and the debug record of pre-resize,
  post-`set_size` and final screens);
  the source is in the kept `consumer-for-linux` files and the run scratch consumers.
- Cases and window sizes:
  each shell ran seven cases:
  `typing` at 80 by 24 typing `echo hello world`;
  `wrapped-line` at 60 by 12 typing `echo ` plus 90 `x` characters;
  `completion-listing` at 80 by 24 with files `alpha-1` to `alpha-8`,
  typing `ls alpha-` and two `Tab` presses (with `Ctrl-Space` for pwsh);
  `clear-screen` at 80 by 24 typing `echo before`,
  Enter,
  `abc`,
  `Ctrl-L`;
  `window-resize` at 80 by 24 typing `echo ` plus 50 `y` characters,
  resizing to 30 by 24 and typing `!`;
  `bottom-row` at 80 by 8 running `seq 1 20`,
  Enter,
  then typing `ok`;
  `reserved-row` at 80 by 24 where a helper process wrote `ESC 7`,
  `CSI 1 A`,
  `\r`,
  `RESERVED-ROW`,
  `CSI K`,
  `ESC 8` to the same pseudo-terminal after `echo hi` was typed,
  which is the bash writer's save,
  move-up,
  paint,
  clear and restore shape.
- Observed rows and cursors:
  all 28 cases ran.
  The comparison printed `TOTAL differing_rows=2 differing_cursors=0`.
  The two differing rows,
  by shell,
  case,
  row counted from 1 and exact trimmed text:
  - `bash`,
    `window-resize`,
    row 1:
    tmux captured `"$ echo yyyyyyyyyyyyyyyyyyyyyyy"`,
    `vt100` had `""`.
  - `pwsh`,
    `window-resize`,
    row 1:
    tmux captured `"PS> echo yyyyyyyyyyyyyyyyyyyyy"`,
    `vt100` had `"    echo yyyyyyyyyyyyyyyyyyyyy"`.
  Every other row in all 28 cases matched,
    including `RESERVED-ROW` on row 1 for all four shells with the prompt on row 2,
  completion listings on bash,
    zsh,
    fish and Linux pwsh,
  bottom-row scrolling,
    and wrapped lines at 60 columns.
  The cursor matched in every case,
    including bash after resize at `(2, 28)` and pwsh after resize at `(2, 0)`
  (zero-based row and column).
  The command line output naming the two differences is in `linux-consumer-boundary-full.log`.
- Cause of the two differing rows:
  both are the pre-resize width change and its interaction with reflow.
  `vt100` `0.18.1` documents that a width change naively truncates or extends rows
  instead of reflowing (`src/parser.rs:89-92`,
  recorded in the targeted source evidence).
  With `Parser::set_size(24, 30)` after 80 columns of typing,
  `vt100` reported cursor `(1, 29)` and row 2 `"$ echo yyyyyyyyyyyyyyyyyyyyyyy"`
  and row 1 blank for bash;
  tmux 3.8a reflowed the 57-character line into two rows,
  placing its first reflowed part on row 1 and shifting the shell's redraw.
  For pwsh,
  tmux reflowed the prompt line up to row 1,
  and the shell's post-resize escape `CSI 1 ; 5 H` therefore repainted over tmux's row 1;
  in `vt100` the same escape addressed the still-blank row 1,
  producing four leading spaces on row 1.
  The final cursor matched tmux because the shell finished with an absolute cursor move (`CSI 3 ; 1 H` for pwsh).
  No other row or cursor differed.
- Raw sequence scan of the consumer captures:
  a read-only scan of all 28 `raw.bin` files for the byte sequences `ESC [ s`,
  `ESC [ u`,
  `ESC [ a` and `ESC [ e` found none,
  log `linux-raw-sequence-scan.txt`.
  `ESC 7` and `ESC 8` appeared only in the four `reserved-row` raw captures,
  where the helper writer wrote them.
  This corroborates
  [`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`](which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md)
  for the programs these cases drive.
- Score fields:
  not applicable.
- Outcome:
  the consumer boundary passes for rows and cursor except two rows on the width-change case,
  both of which match the documented lack of width reflow;
  every other row and every cursor matched.

### Evidence record: Windows x86-64 guest build, tests and pwsh pseudo console

- Candidate and version:
  `vt100` `0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  the same source tarball used for the Linux validation,
  unpacked to `C:\vt100\src` in the guest.
- Claim and decision relevance:
  H1 and the multi-platform overlay require Windows x86-64 for the PowerShell tests;
  the use calls for feeding a `pwsh` pseudo-console session's bytes to `vt100`
  and comparing its rows and cursor.
- Gate and status:
  finalist validation consumer boundary on Windows x86-64;
  suites and the pseudo-console boundary pass,
  with the toolchain and guest-instability limits recorded.
- Guest and tools:
  created by
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows vt100-val-screen-2026-12-20-1`
  from `~/Monochromatic`,
  with the default 4 vCPUs and 8 GiB of memory,
  Windows Server 2025 Standard Evaluation (`NT 10.0.26100.0`),
  as used by the planning record's Windows prototype.
  Inside the guest:
  Rust `1.100.1` (`20ddd0171`,
  2025-11-25) for the GNU host `x86_64-pc-windows-gnu`,
  installed with the official `rustup-init.exe`;
  WinLibs MinGW-w64 `16.2.0` (`gcc` by Brecht Sanders,
  r3) as linker and C toolchain;
  `cargo-nextest 0.9.151` (`x86_64-pc-windows-msvc` Windows binary);
  PowerShell `7.7.1` from the official Windows zip and `PSReadLine 2.4.5`;
  Python `3.13.11` from the official embeddable zip with `get-pip.py` and pip `26.3.1`;
  `pywinpty 3.1.2`,
  `pyte 0.8.2`,
  `wcwidth 0.9.6`.
  SHA-256 checks checked inside the guest:
  `rustup-init.exe` `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`;
  `PowerShell-7.7.1-win-x64.zip` `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`;
  `python-3.13.11-amd64.exe` `30d4654b3eac7ddfdf2682db4c8dcb490f3055f4f33c6906d6b828f680152101`;
  `winlibs.zip` matched the release's published `.sha256` file,
  both `1f04e482797dc5f71fe2875cf2b743bfb9f5fd1de0955fdd3118438c0432ba5f`;
  `python-3.13.11-embed-amd64.zip` `1ec066fb61ba5e8c73e29e048cd07c26850f74585e3a116005135b31b8004890`;
  `vc_redist.x64.exe` `cc0ff0eb1dc3f5188ae6300faef32bf5beeba4bdd6e8e445a9184072096b713b`.
  The guest only had the GNU target available;
  MSVC Build Tools were absent,
  so the Windows build uses `x86_64-pc-windows-gnu`
  with WinLibs rather than the MSVC toolchain of the upstream `windows-latest` CI job.
- Guest instability and recovery:
  the first guest named `vt100-val-screen-2026-12-20-1` was destroyed after its
  libvirt log recorded `shutting down, reason=crashed` at 23:32:51 during the initial heavy concurrent tool downloads.
  A fresh guest was created under the same name at 23:33:56 and installed the tools,
  fetched dependencies and ran the default suites.
  It crashed at 00:26:59 (`reason=crashed`) during the no-default nextest run.
  A clone of its disk was created by
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --from vt100-val-screen-2026-12-20-1 vt100-val-screen-2026-12-20-2`
  at 00:28:48,
  the original guest was destroyed at 00:30:50,
  and the clone finished the remaining Windows checks.
  Both guests were named for this run and were destroyed by name;
  `mvm --backend libvirt list` at 00:39 showed no `vt100` guest.
- Windows build and test commands:
  `cargo fetch --locked` in `C:\vt100\src`,
  exit 0,
  86.41 s.
  The first `cargo nextest run --all-targets --locked` and no-default attempts
  exited `-1073741515` before the Microsoft Visual C++ 2015 to 2022 x64
  redistributable was installed (the nextest Windows binary needs `vcruntime140.dll`);
  those failed attempts are kept in `windows-validation.log`,
  `windows-out/nextest-default.err.log` and its no-default counterpart.
  After installing the redistributable:
  - `cargo nextest run --all-targets --locked` in `C:\vt100\src`,
    exit 0,
    compile 9 m 27 s,
    test summary `Summary [ 311.193s] 161 tests run: 161 passed (2 slow), 5 skipped`,
    log `windows-out/nextest-default.err.log`.
    The run included `vt100::csi absolute_movement`,
    `relative_movement`,
    `ed`,
    `el`,
    `scroll`,
    `vt100::escape decsc`,
    `decsc_resize`,
    `vt100::text wide`,
    `combining`,
    `wrap`,
    `vt100::emoji_width vs16_emoji_occupies_two_columns`,
    `vt100::quickcheck qc_resizes_short`,
    `qc_structured_short`,
    `qc_random_short` and `vt100::window_contents formatted_basic_scrollback`.
  - `cargo test --doc --locked` and `cargo test --doc --no-default-features --locked` in `C:\vt100\src`,
    both exit 0,
    `2 passed; 0 failed`,
    187.93 s and 15.54 s,
    logs `windows-out/doctest-default.out.log` and `windows-out/doctest-no-default.out.log`.
  - `cargo nextest run --all-targets --no-default-features --locked --test-threads 1`
    on the cloned guest after the crash,
    exit 0,
    `Summary [ 61.655s] 157 tests run: 157 passed, 5 skipped`,
    logs `windows-out/nextest-no-default-serial.err.log` and `windows-out/windows-final.log`.
- Windows suites omitted,
  with command,
  purpose and why they cannot touch the use:
  - upstream Windows lint,
    format and deny jobs:
    `cargo clippy --all-targets -- -Dwarnings`,
    `cargo fmt --check`,
    `cargo deny check` on Windows.
    Purpose:
    upstream CI runs these on `ubuntu-latest` only,
    not on Windows;
    they are not Windows platform suites,
    and the Linux run recorded their results
    and the dev-dependency advisory failure.
    Why they cannot touch the use:
    lint,
    format and license policy do not change Windows parser behavior or rows and cursor.
  - long ignored QuickCheck tests,
    AFL fuzzing,
    fixture regeneration,
    `real_terminal_compare` and `bin/perf`:
    the same commands and reasons as in section `Evidence record: non-default Linux suites and omitted suites`;
    none of these is a Windows platform claim or touches the consumed `Parser::process` row and cursor path,
    and the guest crashed twice under heavy test load,
    so repeating long self-oracle stress runs there adds risk without covering a consumer surface.
  - Linux-only musl cross-target:
    `cargo nextest run --target x86_64-unknown-linux-musl` needs the musl target
    and cross linker absent from the Windows guest and cannot run on Windows.
  - macOS CI jobs:
    no required platform is macOS here.
- Windows pseudo-console consumer boundary:
  a Python harness using `pywinpty` created a ConPTY pseudo console and spawned
  `pwsh.exe -NoLogo` with a throwaway `USERPROFILE`,
  `HOME`,
  `APPDATA` and `LOCALAPPDATA`,
  a disposable working folder and a profile that sets
  `Set-PSReadLineOption -HistorySaveStyle SaveNothing` and `function prompt { "`nPS> " }`,
  read the raw ConPTY output while feeding a `pyte.Screen` and `pyte.Stream`,
  sent text and keys with `PtyProcess.write`, and resized with `PtyProcess.setwinsize` and `pyte.Screen.resize`.
  Six cases ran and saved raw bytes and pyte rows and cursor:
  - `typing` at 80 by 24:
    `Write-Output "hello world"`,
    screen row 2 `PS> Write-Output "hello world"`,
    cursor `(1, 30)`,
    1129 raw bytes;
  - `wrapped-line` at 60 by 12:
    `Write-Output ` plus 90 `x` characters,
    screen row 2 `PS> Write-Output x` and 59 characters,
    row 3 47 `x` characters,
    cursor `(2, 47)`,
    1939 raw bytes;
  - `completion-listing` at 80 by 24:
    `ls alpha-` and `Ctrl-Space`,
    listing `alpha-1` to `alpha-8` on row 3 and prompt on row 2,
    cursor `(1, 15)`,
    984 raw bytes;
  - `clear-screen` at 80 by 24:
    `Write-Output "before"`,
    Enter,
    `abc`,
    `Ctrl-L`,
    screen row 2 `PS> abc`,
    cursor `(1, 7)`,
    1003 raw bytes;
  - `window-resize` at 80 by 24:
    `Write-Output ` plus 50 `y` characters,
    resized to 30 by 24 with `setwinsize(24, 30)`,
    then `!`,
    screen row 2 `PS> Write-Output yyyyyyyyyyyyy`,
    row 3 30 `y` characters,
    row 4 `yyyyyyy!`,
    cursor `(3, 8)`,
    1633 raw bytes with split at 1499 bytes;
  - `bottom-row` at 80 by 8 after `1..20` and Enter then `ok`:
    rows 1 to 6 showed `15` to `20`,
    row 8 `PS> ok`,
    cursor `(7, 6)`,
    650 raw bytes.
  A small Rust consumer crate in `C:\vt100\consumer` depended on `vt100` by path,
  and `cargo test --offline --test feed -- --nocapture` fed each saved raw byte stream to `vt100::Parser::new`,
    called `set_size(24, 30)` at the recorded split
  for `window-resize`,
    and compared each visible row and `cursor_position()` with the pyte capture.
  Result:
    `TOTAL differing_rows=0 differing_cursors=0`,
  `test result: ok. 1 passed; 0 failed`,
  log `windows-out/windows-feed.log`.
  An earlier invocation of `cargo test --offline -- --nocapture` before the
  `window-resize` capture was redone also ran the Linux-only debug test file
  `reproduce_resize.rs` copied with the consumer crate and exited 101 on its missing Linux capture path;
  the Windows comparison test `feed.rs` itself passed there too,
    and the debug file is not part of the Windows suite.
  The first `window-resize` capture attempt produced only the initial prompt
  because the typed line had not yet reached the screen before the resize and PSReadLine redraws only on the next key;
  it was discarded and replaced by the capture above,
    which reported `after resize` no bytes and `after key` 125 bytes.
- Raw sequence scan of the Windows captures:
  a read-only scan of all six Windows `raw.bin` files for `ESC [ s`,
  `ESC [ u`,
  `ESC [ a`,
  `ESC [ e`,
  `ESC 7` and `ESC 8` found none of them,
  log `windows-raw-sequence-scan.txt`.
  This corroborates for Windows `pwsh` the companion record's source limit that
  the .NET Windows console implementation was not read and no Windows capture had been run.
- Score fields:
  not applicable.
- Outcome:
  Windows x86-64 suites pass in the guest on the GNU target,
  and the `pwsh` pseudo-console consumer boundary matches `vt100` rows and cursor
  in all six cases with no differing row or cursor.

## Readings checked and disagreements

- Planning record on what is missing:
  the record says the pseudo-terminal of `before-enter`'s tests keeps no screen
  and the prototypes judged screens with `tmux` on Linux and a terminal emulator library on Windows
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:764-766`).
  The repository manifest confirms `portable-pty` is pinned to the named `wezterm` revision
  (`package/before-enter/cli/Cargo.toml:69,91`).
- Brief on the sequence list:
  the planning record names the library choice but not the full sequence list;
  the brief's list is treated as the binding requirement for this vet.
  The source read shows one part fails at source level:
  `CSI s` and `CSI u` are absent in released `0.18.1`.
  This is also recorded in open issue `#43` and open pull request `#59`.
  `CSI a` and `CSI e` are absent too.
  The companion record
  [`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`](which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md)
  found that no program the tests drive emits `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`,
  and the Linux consumer raw captures contain none of them;
  the Windows `pwsh` raw captures are checked in section `Finalist validation for vt100`.
  The failure therefore does not bear on the use.
- Brief on licence:
  the repository licence `LGPL-3.0-or-later` and the third-party compatibility record
  confirm the licence bar.
  `vt100` `MIT` meets it;
  the production dependencies also declare permissive licences.
- Brief on the candidate source:
  the crates.io metadata points to `https://github.com/doy/vt100-rust`,
  tag `v0.18.1` is commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  and the tag's `Cargo.toml` says `0.18.1` and `MIT`.
- Brief on wide character counting:
  the source uses `unicode-width` directly,
  with an explicit clamp to two columns and the U+17D8 comment.
  This matches the brief's `unicode-width` requirement at source level,
  subject to the version resolution note in section
  `Evidence record: wide and combining characters against unicode-width`.
- Other candidates:
  `termwiz` and `alacritty_terminal` keep their evidence in the linked files,
  and this report records their outcomes from those files in section `Finalist validation outcomes for all finalists`.
  `alacritty_terminal` and `wezterm-term` with `termwiz` are diagnosed,
  validated and scored;
  this report creates or edits neither linked file.

## Evidence limits and what was not done

- Finalist validation for `vt100` ran;
  it built the candidate and ran its suites on Linux x86-64 and Windows x86-64,
  and ran the consumer boundary on four Linux shells and a Windows `pwsh` pseudo console.
  Records are in section `Finalist validation for vt100`.
- Finalist validation for `alacritty_terminal` ran in section `Finalist validation (2026-12-20)` of its linked evidence file;
  its five `window-size-change` differences are diagnosed in section `Alacritty_terminal resize diagnosis`.
- Finalist validation for `wezterm-term` with `termwiz` finished;
  Linux and Windows suites and consumer boundaries ran,
  and the Windows results were committed at `82e169ef915`.
- Scoring and the one-at-a-time weight and confidence sensitivity analysis ran for all three validated finalists;
  weight source audit found no numeric priority source,
  so baseline weight 1 is used and each weight is raised through 5.
- No benchmark,
  memory,
  profile or fuzz campaign was run;
  omitted suites and their reasons are recorded in the candidate validation sections.
- Source citations for `vt100` come from the shallow clone at tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`;
  source citations for `alacritty_terminal` come from the clone at tag `alacritty_terminal_v0.26.0`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`;
  source citations for `wezterm-term` and `termwiz` come from commit
  `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
  The clone paths expire;
  the upstream URLs and commits identify all citations.
- The `vt100` transitive dependency closure built from the locked crates was produced
  for the production consumer tree (six crates) and for the full test build;
  `cargo deny --offline check` failed advisories only in the dev-dependency graph,
  as recorded in section `Finalist validation for vt100`.
- The `alacritty_terminal` maintenance sample covers 10 issues,
  10 pull requests and 38 commits in the window,
  the `vt100` maintenance sample covers 7 issues,
  10 pull requests and 45 commits,
  and the `wezterm-term` maintenance sample covers 10 issues,
  10 pull requests and 10 merged commits;
  none inspects the full tracker history.
- The open defects are taken from issue and pull request text and source checks;
  the exercised consumer cases are recorded in each validation section.
- The `vt100` Windows build used Rust `x86_64-pc-windows-gnu` with WinLibs MinGW-w64,
  the `alacritty_terminal` Windows guest used the GNU target with w64devkit,
  and the `wezterm-term` Windows guest used Rust GNU 1.100.1 and python-pyte;
  upstream Windows CI uses MSVC.
- No second-vendor or second-agent reviewer checked this report.
  The report is unapproved and non-final.

## Finalist validation outcomes for all finalists

This section checks every named finalist's validation against the skill's rule in `Finalist validation`:
a failing relevant suite rejects a candidate unless the failing path is proven outside every claimed and consumed surface,
and a relevant suite that cannot be inspected or run fails the candidate.

### Window resize surface in the async-prompt design

The design's `How it is tested` section lists what the screen-reading tests assert:
no row painted after a command starts or a new prompt appears,
no worker process left after Enter,
empty Enter,
Ctrl+C,
a hung segment or shell exit,
the hostile text,
the masked account,
and `before-enter` outcomes beside the worker in each shell
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:762-785`).
It names `tmux` and a terminal emulator library as the screens those tests judge,
and it contains no assertion about screen rows or cursor after a live window resize.

The reserved-rows and layout sections also do not make live resize a consumed screen assertion.
The layout is code of our own tested over many window sizes without a terminal
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:383-417`).
In bash and PowerShell the reserved rows are fixed when the prompt appears at the current width,
and the state file records counts for each window width
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:404-412,470-474`).
The shell sections keep each shell's own resize handler and redraw prompt at a new width
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:507-522,558-559,631-643,668-680`),
while `What stays wrong` records post-resize faults as remaining in the design
(`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:732-760`).

Hard constraint H3 asks a library to read "a change of window size";
all three finalists implement resize and change their screen,
and neither hard constraint asks for reflow equality with `tmux`.
The consumer-boundary `window-size-change` row and cursor equality against `tmux`
is therefore a probe outside the surface the async-prompt tests consume.
The rule applies the same way to all three finalists:
differences against `tmux` after a resize are scored under C2 as a limit,
not a finalist validation rejection.

### vt100 validation outcome: stands

- Validation record:
  section `Finalist validation for vt100`
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2539-3240`).
- Outcome:
  **passes finalist validation** and stands for scoring.
- Evidence:
  - Linux default and no-default nextest suites,
    doctests,
    clippy,
    fmt,
    docs,
    MSRV,
    musl target and ignored full fixture tests passed,
    and the Windows x86-64 guest passed 161 default and 157 no-default nextest tests plus both doctest counts
    (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:3031-3240`).
  - The only failing suite is `cargo deny --offline check`,
    whose advisories are only on dev-dependency `serde_json` and yanked `serde` crates;
    `cargo tree --locked --edges normal`,
    a consumer lock with only the six production crates,
    and source search prove that path outside the production and consumer surface
    (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2652-2777`).
  - Omitted long QuickCheck,
    AFL fuzz,
    fixture regeneration,
    live-terminal comparison and profiling suites have recorded commands and reasons outside the consumed surface
    (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2778-2894`).
  - The four-shell Linux consumer boundary and the Windows `pwsh` pseudo-console boundary passed with zero differing cursor positions;
    the Linux boundary had two differing rows in `window-resize`,
    both matching the documented no-reflow width truncation and extension,
    and the Windows boundary had zero differing rows
    (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2895-3030`
    and
    `doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:3031-3240`).
    Under section `Window resize surface in the async-prompt design`,
    those two rows are a scored C2 limit and not a finalist validation failure.
  - H3 fails at source level as written because `CSI s` and `CSI u` are absent;
    the companion record and Linux and Windows raw captures show no program the tests drive emits `CSI s`,
    `CSI u`,
    `CSI a` or `CSI e`,
    so that gap is proven outside the consumed input stream
    (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2121-2192`).

### alacritty_terminal validation outcome: stands

- Validation record:
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3134-3585`.
- Outcome:
  **passes finalist validation** and stands for scoring.
- Evidence:
  - Linux upstream suites passed with 132 default unit tests,
    45 ref tests and 1 doc test;
    no-default passed 131 unit tests with ref tests gated by `serde`;
    release and MSRV runs passed;
    the Windows guest passed 134 default and 133 no-default unit tests plus ref and doc tests
    (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3260-3358`
    and `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3472-3584`).
  - Linux clippy failed with 3 `clippy::question_mark` errors at `alacritty_terminal/src/tty/unix.rs:135`,
    `:143` and `:151`,
    and Linux fmt failed on nightly-only options;
    the clippy sites are in the TTY user lookup module unused by the screen-reading API,
    and the upstream push and pull-request workflow has no fmt job,
    so those failures are proven outside the consumed surface
    (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3322-3343`).
  - The consumer boundary matched 79 of 84 cases;
    all 72 cases other than `window-size-change` matched rows and cursor,
    and the Windows ConPTY boundary matched all 24 rows and its cursor
    (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3426-3431`
    and
    `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3472-3584`).
  - The five `window-size-change` differences are diagnosed in section `Alacritty_terminal resize diagnosis`.
    They are documented primary-grid reflow and pending-wrap cursor convention,
    together with a harness capture gap in which shell output emitted on resize was not fed to the probe;
    under section `Window resize surface in the async-prompt design`,
    that path is outside the async-prompt tests' consumed surface and is a scored C2 limit,
    not a finalist validation rejection.

### Alacritty_terminal resize diagnosis

- Source at pin:
  `alacritty_terminal` 0.26.0 at tag `alacritty_terminal_v0.26.0`,
  commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`.
- Resize implementation and documentation:
  - `alacritty_terminal/src/term/mod.rs:654-705` defines `Term::resize`,
    passes `!is_alt` as the reflow flag to `self.grid.resize` at line 677,
    resets the scroll region and tabs,
    and resizes the inactive grid with the opposite reflow flag at line 678.
  - `alacritty_terminal/src/grid/resize.rs:1-36` is documented `Grid resize and reflow`;
    `resize.rs:43-98` grows and shrinks lines from scrollback and the viewport,
    `resize.rs:101-242` grows columns and merges rows that carry `WRAPLINE` (`resize.rs:103-105`),
    and `resize.rs:245-388` shrinks columns and reflows wrapped cells to new rows.
  - Pending wrap is the public `Cursor::input_needs_wrap` field documented at
    `alacritty_terminal/src/grid/mod.rs:44-52`;
    resize moves that cursor out of pending wrap at `resize.rs:113-117` and `248-252`,
    and sets `input_needs_wrap` at the last column when a line exactly fills the width at `resize.rs:374-384`.
  - `CHANGELOG.md:1152` records "Text will reflow instead of truncating when resizing Alacritty";
    the crate documents reflow as intended behavior,
    though it makes no documented claim that its reflow matches `tmux` on prompt lines.
    This differs from `vt100`,
    whose `src/parser.rs:89-92` explicitly documents naive width truncation and extension.
- Harness fact in the validation record:
  the validation harness closed `pipe-pane` before resizing,
  slept 0.8 s,
  and reopened it
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3386-3395`).
  Reading the saved raw segments of that run,
  the post-resize segment files for all five differing cases are `0` bytes:
  the shell output emitted on the resize signal was not captured or fed to the probe,
  while `tmux capture-pane -p` read the live pane after the shell redraw.
  This scoring revision read those saved bytes;
  the shell redraw and the missing bytes are part of the difference,
  not an alacritty parse failure.
- The five printed cases:
  - `bash-20x6-window-size-change`:
    at 20x6 the prompt and command wrapped,
    and output `before-resize` followed;
    after resize to 60x18,
    `tmux` has row 1 `bash-5.3# echo typed` and cursor `(1,20)`,
    while `alacritty_terminal` has row 1 `before-resize`,
    row 2 `bash-5.3# echo typed` and cursor `(2,20)`.
    `grow_columns` merged the wrapped prompt/command pair and kept the non-wrapped output row;
    the shell redraw on resize was in the missing 0-byte segment.
  - `zsh-20x6-window-size-change`:
    `tmux` rows 0 to 3 are `zsh> echo before-res`,
    `ize`,
    `before-resize`,
    `zsh> echo typed`,
    with cursor `(3,15)`;
    `alacritty_terminal` rows 0 to 2 are `zsh> echo before-resize`,
    `before-resize`,
    `zsh> echo typed`,
    with cursor `(2,15)`.
    Its `grow_columns` merged the two `WRAPLINE` rows and moved the cursor up one row;
    the missing shell redraw and tmux's prompt-line reflow account for the remaining difference.
  - `fish-80x24-window-size-change`:
    rows are identical;
    `tmux` cursor is `(5,0)`,
    and `alacritty_terminal` cursor is `(4,39)` with `input_needs_wrap` true.
    The 40-column prompt line fills the new width exactly;
    alacritty keeps the cursor on the last cell with pending wrap (`resize.rs:374-381`),
    while `tmux` reports the next row and column 0.
  - `fish-40x12-window-size-change`:
    rows are identical;
    `tmux` cursor is `(4,40)`,
    and `alacritty_terminal` cursor is `(5,0)` with wrap false.
    This is the same pending-wrap cursor representation across a grow from 40 to 80 columns.
  - `fish-20x6-window-size-change`:
    `tmux` row 2 is `…47f572 /w/workdir# echo before-resize`
    and row 3 is `root@a3f06747f572 /w/workdir# echo typed`,
    with cursor `(3,40)`;
    `alacritty_terminal` row 2 matches,
    row 3 is `before-resize`,
    row 4 is `…47f572 /w/workdir# echo typed`,
    with cursor `(4,30)`.
    Alacritty retains the non-wrapped output row and the pre-resize truncated fish prompt,
    because the 0-byte post-resize segment misses the shell's full prompt redraw at the new width.
- Outcome and same rule:
  the five differences are documented reflow and pending-wrap cursor behavior,
  plus a harness capture gap,
  and live post-resize `tmux` equality is outside the async-prompt consumed surface.
  Both `alacritty_terminal` and `vt100` stand under the same rule;
  both post-resize differences are scored limits under C2.

### wezterm-term with termwiz validation outcome: stands

- Validation record:
  the linked file
  [`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md),
  with Windows results committed at `82e169ef915`.
- Outcome:
  **passes finalist validation** and stands for scoring,
  with source-visible width limits scored under C2.
- Evidence:
  - Linux suites passed:
    `termwiz` 57 tests with all features,
    `wezterm-term` 63 tests and `wezterm-escape-parser` 15 tests;
    formatting and terminfo checks passed.
    The workspace-wide nextest command exited 101 on the GUI `freetype` build script
    because submodules were absent,
    a path outside the candidate crates and consumed surface
    (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3447-3545`).
  - The Linux consumer boundary over bash,
    zsh,
    fish and pwsh cases had 25 shell-case pairs,
    all matching cursor positions,
    zero `TEXT-DIFF` and only trailing-blank padding differences
    (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3546-3700`).
  - The Windows x86-64 guest `wtval-win-20261221-1` built the Rust consumer on the GNU target in 56.69 s,
    ran `wezterm-term` 63 tests,
    `termwiz` 42 tests with all features and `wezterm-escape-parser` 15 tests,
    plus 3 `termwiz` doctests;
    the workspace-wide nextest failed on `openssl-sys` because Perl was absent,
    which the upstream Windows workflow supplies through Strawberry Perl,
    outside the candidate crates
    (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3780-3920`).
  - The Windows ConPTY boundary ran six cases
    (`bottom-row`,
    `clear-screen`,
    `completion-listing`,
    `typing`,
    `window-resize`,
    `wrapped-line`):
    all six had `cursor_match=true`,
    zero `TEXT-DIFF`,
    and only `TRAILING-DIFF` blank padding;
    the raw scan found none of `CSI s`,
    `CSI u`,
    `CSI a`,
    `CSI e`,
    `ESC 7` or `ESC 8`
    (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3921-3984`).
  - Source inspection shows `wezterm-term`'s width rules diverge from `unicode-width`
    for U+17D8,
    some text-presentation emoji and zero-width sequences,
    using its own Unicode 16 table while the pinned `unicode-width` is 18;
    the screening recorded this as a hard-constraint limit under H3,
    it did not fail a validation suite or the ASCII consumer fixtures,
    and it is scored as a C2 limit and named in section `Unresolved preferences`
    (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2091-2270`
    and
    `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3546-3984`).
  - H6 limits for the dependency surface,
    the git `finl_unicode` dependency and the pure-Rust `terminfo` build script
    were recorded at screening with pass-with-limits;
    they are scored under C5.
    No failing relevant suite remains inside the candidate or consumed surface
    (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:710-875`
    and
    `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2585-2756`).

## Weighted scoring for validated finalists

All three finalists stand after finalist validation and receive scores.
The criteria are frozen in section `Frozen criteria and weights`;
the scoring baseline uses weight 1 for every criterion because no owner decision or stated requirement sets a numeric priority for any weight.
The historical weight vector
5,
5,
3,
4,
4,
3,
3 and 4 is reported as one combined reference point under section `Sensitivity analysis`.
Ratings use the skill's 0 through 4 scale and exact values,
with no low-signal ranges.

### Ratings for vt100

- C1 Cursor save and restore,
  movement,
  erase and scroll,
  baseline weight 1,
  frozen weight 5:
  rating 3 of 4,
  confidence high.
  Evidence:
  `ESC 7`,
  `ESC 8`,
  the main relative and absolute moves,
  erase to end of line and screen,
  bottom-row scrolling and scroll regions are implemented and tested,
  and the consumer `reserved-row` paint matched all four Linux shells;
  `CSI s` and `CSI u` are absent and go to `unhandled_csi`,
  and `CSI a` and `CSI e` are absent.
  Gaps in the brief's sequence list are proven outside the captured shell input,
  which contains none of those four sequences
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:844-1023`
  and
  `doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2895-3030`).
  The rating is good rather than strong because the named save and restore sequences are not all implemented.
- C2 Line wrap,
  pending wrap,
  width counting and resize,
  baseline weight 1,
  frozen weight 5:
  rating 2 of 4,
  confidence high.
  Evidence:
  right-margin wrap,
  the pending-wrap state,
  scrollback and scroll regions are implemented and tested;
  width uses `unicode-width` with a documented clamp of widths above two to two and a VS16 measurement;
  resize is an explicit `Parser::set_size` call,
  height changes follow the documented scrollback model,
  and width changes truncate or extend without reflow.
  The Linux consumer boundary had two differing rows in `window-resize`,
  one `bash` row and one `pwsh` row,
  both matching the documented no-reflow width behavior,
  with zero differing cursors
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1024-1210`
  and
  `doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1211-1308`).
  The rating is acceptable because a window-size change differs from `tmux` reflow on an exercised row
  and the width-3 clamp and pending-wrap column equal to the screen width remain caller concerns.
- C3 Bracketed paste and shell queries,
  baseline weight 1,
  frozen weight 3:
  rating 3 of 4,
  confidence high.
  Evidence:
  `CSI ? 2004 h` and `CSI ? 2004 l` set and clear the mode,
  `Screen::bracketed_paste` reads it,
  and the mode is tested;
  the crate has no response writer,
  so shell queries are ignored through callbacks and unknown sequences leave screen cells intact in the inspected dispatch;
  the Linux and Windows consumer boundaries fed real shell output and query bytes without screen breakage
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1309-1405`).
  The rating is good rather than strong because queries are ignored rather than answered.
- C4 Test read API,
  baseline weight 1,
  frozen weight 4:
  rating 4 of 4,
  confidence high.
  Evidence:
  `Parser::new`,
  `Parser::process` and `Parser::set_size` feed bytes and resize;
  `Screen::rows` yields per-row text,
  `Screen::cell` exposes cells and attributes,
  `Screen::cursor_position` returns row and column,
  and scrollback is readable through `scrollback_len`,
  `scrollback`,
  `set_scrollback`,
  `on_scroll` and full formatted capture.
  Both consumer boundaries used `Parser::new`,
  `Parser::process`,
  `Parser::set_size`,
  `Screen::rows` and `Screen::cursor_position` on every capture
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1406-1509`).
- C5 License,
  dependency surface,
  native code and build provenance,
  baseline weight 1,
  frozen weight 4:
  rating 4 of 4,
  confidence high.
  Evidence:
  `MIT` is compatible with `LGPL-3.0-or-later`;
  the production closure on default features is six crates,
  `vt100`,
  `itoa`,
  `unicode-width`,
  `vte`,
  `arrayvec` and `memchr`,
  all pure Rust with no build script and no prebuilt artifact;
  `vt100` source has no `unsafe`,
  while `vte` has Rust `unsafe` in its parser and no native C boundary;
  the tag,
  commit and crates.io publish map the source;
  `cargo deny --offline check` reported bans,
  licenses and sources ok,
  with advisories only in the dev-dependency test-fixture graph outside the production and consumer surface
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1510-1644`).
- C6 Upstream tests,
  CI and fuzzing,
  baseline weight 1,
  frozen weight 3:
  rating 2 of 4,
  confidence high.
  Evidence:
  integration tests cover text,
  wrap,
  editing,
  movement,
  erase,
  scroll,
  resize,
  capture,
  OSC,
  modes,
  malformed input,
  small screens and emoji width;
  property tests run short QuickCheck suites;
  CI runs a Linux,
  macOS and Windows matrix with no-default features,
  clippy,
  fmt,
  deny,
  docs and MSRV jobs;
  an AFL fuzz harness exists with round-trip checks;
  however fixture expectations are generated by the library itself rather than an independent terminal oracle,
  the fuzzer is not wired into CI,
  and no mutation harness exists
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1645-1798`).
- C7 Maintenance responsiveness and release cadence,
  baseline weight 1,
  frozen weight 3:
  rating 2 of 4,
  confidence medium.
  Evidence:
  crates.io releases include `0.17.0` and `0.18.0` and `0.18.1` in October 2026,
  after a gap since `0.16.2` in July 2025;
  the repository has one committer,
  the 45 commits in the window have `doy` as committer,
  the project has been quiet for two months at the access date,
  and the sampled recent open pull requests and issues,
  including `CSI s` and `CSI u`,
  `CSI a` and `CSI e`,
  reflow and the VS16 margin panic,
  have no maintainer reply.
  Confidence is medium because the sample covers 7 issues,
  10 pull requests and 45 commits,
  not the full tracker history
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:1868-2007`).
- C8 Windows x86-64 support,
  baseline weight 1,
  frozen weight 4:
  rating 4 of 4,
  confidence high.
  Evidence:
  source has no OS-specific code and upstream CI declares a `windows-latest` job;
  the Windows x86-64 guest built `v0.18.1` on `x86_64-pc-windows-gnu`,
  passed 161 default and 157 no-default nextest tests plus both doctest counts,
  and ran the `pwsh` pseudo-console boundary with zero differing rows and zero differing cursors in six cases
  (`doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:2008-2057`
  and
  `doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:3031-3240`).


### Ratings for alacritty_terminal

- C1 Cursor save and restore,
  movement,
  erase and scroll,
  baseline weight 1,
  frozen weight 5:
  rating 3 of 4,
  confidence high.
  Evidence:
  `ESC 7`,
  `ESC 8`,
  `CSI s` and `CSI u` save and restore the cursor,
  relative and absolute moves include `CSI a` and `CSI e`,
  erase to end of line and screen and scroll regions are implemented and tested,
  and all 72 non-resize Linux consumer cases and the Windows ConPTY boundary matched rows and cursor.
  `ED 1` (`clear_screen` Above) is off by one on the second line in 0.26.0,
  and `clear_line` ignores right-clear while pending wrap;
  the fix for `ED 1` is on master only
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:480-872`
  and
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:2350-2485`).
- C2 Line wrap,
  pending wrap,
  width counting and resize,
  baseline weight 1,
  frozen weight 5:
  rating 2 of 4,
  confidence high.
  Evidence:
  right-margin wrap and `input_needs_wrap` pending wrap are modelled and tested,
  resize reflows the primary grid,
  and height changes pull or push scrollback.
  Width uses per-character `UnicodeWidthChar::width`,
  differing from `UnicodeWidthStr::width` on emoji and variation-selector sequences;
  `Term::new` and `Term::resize` do not clamp to `MIN_COLUMNS` or `MIN_SCREEN_LINES`,
  with issue 9112 reporting panic or hang at one column with a wide character;
  and the five `window-size-change` cases differ from `tmux` rows or cursor through reflow,
  pending-wrap representation,
  and the missing post-resize shell bytes recorded in section `Alacritty_terminal resize diagnosis`
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:658-1191`
  and
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:2350-2485`).
- C3 Bracketed paste and shell queries,
  baseline weight 1,
  frozen weight 3:
  rating 4 of 4,
  confidence high.
  Evidence:
  DECSET and DECRST 2004 toggle a mode flag readable through `Term::mode`,
  DA1,
  DA2,
  DSR,
  DECRQM,
  XTWINOPS size and color queries send reply events without grid writes,
  unknown CSI,
  OSC,
  modes and DCS hooks are ignored without grid writes,
  and both `VoidListener` and an answering listener keep the screen intact.
  The limit is that an unterminated synchronized update block buffers bytes in `Processor::advance`
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:1192-1370`).
- C4 Test read API,
  baseline weight 1,
  frozen weight 4:
  rating 4 of 4,
  confidence high.
  Evidence:
  `Term::new`,
  `vte::ansi::Processor::advance` and `Term::resize` feed bytes and resize;
  rows read through `Term::grid` cells or `bounds_to_string`,
  cursor through `grid().cursor.point` and `input_needs_wrap` or `renderable_content().cursor`,
  and scrollback through `history_size`,
  negative `Line` indices,
  `scroll_display` and `display_iter`;
  both Linux and Windows consumer boundaries used that API on every capture
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:294-479`
  and
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3360-3584`).
  Callers must supply at least 2 columns and a listener to answer queries.
- C5 License,
  dependency surface,
  native code and build provenance,
  baseline weight 1,
  frozen weight 4:
  rating 2 of 4,
  confidence high.
  Evidence:
  Apache-2.0 is compatible with `LGPL-3.0-or-later`,
  all 65 declared dependency licenses are permissive,
  the crate has no build script or prebuilt artifact,
  and tag,
  commit and crates.io checksum map source.
  However the reachable normal dependency tree has 65 package entries before target filtering,
  including platform FFI crates `libc`,
  `rustix` with Linux x86-64 inline syscall assembly,
  `miow` and `windows-sys`,
  the crate has `unsafe` in grid internals and TTY code,
  `tty` always compiles for a screen-reading consumer,
  the default `serde` feature has open deserialization soundness issue 9142,
  and PGP tag signatures were not verified
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:1371-1827`
  and
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:2350-2485`).
- C6 Upstream tests,
  CI and fuzzing,
  baseline weight 1,
  frozen weight 3:
  rating 3 of 4,
  confidence high.
  Evidence:
  134 unit tests and 45 recording-driven ref tests exercise grid,
  cursor,
  saved cursor,
  erase,
  wrap,
  zero width,
  scroll,
  resize,
  search and real terminal recordings including `zsh_tab_completion`,
  `fish_cc`,
  `tmux_git_log` and `tmux_htop`,
  giving an independent recorded oracle;
  Windows and macOS push and pull-request CI run tests,
  no-default tests,
  MSRV and clippy,
  and release CI runs Linux.
  However `tests/ref.rs` is gated by `serde`,
  push and pull-request CI has no Linux job,
  there is no fmt job,
  and no fuzzing,
  property,
  mutation,
  miri or coverage suite exists
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:1828-2012`).
- C7 Maintenance responsiveness and release cadence,
  baseline weight 1,
  frozen weight 3:
  rating 3 of 4,
  confidence medium.
  Evidence:
  the repository is active on 2026-12-20,
  maintainers answered and closed sampled issues,
  approved and merged fixes with same-day to weeks-long latency,
  and merged 25 commits after the April 2026 tag.
  However the published tag is from April 2026 with `0.26.1-dev` on master,
  merged fixes for `ED 1` and crash issues are not in the released crate,
  346 issues are open,
  and the sample covers 10 issues,
  10 pull requests and 38 commits,
  not the full tracker history
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:2013-2226`).
- C8 Windows x86-64 support,
  baseline weight 1,
  frozen weight 4:
  rating 4 of 4,
  confidence high.
  Evidence:
  `Term`,
  `Grid` and `Processor` have no platform-specific code,
  `ci.yml` runs the crate on `windows-latest` including tests,
  no-default tests,
  MSRV and clippy,
  and the Windows x86-64 guest passed 134 default and 133 no-default unit tests,
  45 ref tests and doc tests and matched the `pwsh` ConPTY rows and cursor
  (`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:2227-2349`
  and
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md:3472-3584`).


### Ratings for wezterm-term with termwiz

- C1 Cursor save and restore,
  movement,
  erase and scroll,
  baseline weight 1,
  frozen weight 5:
  rating 3 of 4,
  confidence high.
  Evidence:
  `ESC 7`,
  `ESC 8`,
  `CSI s` and `CSI u` are implemented,
  with `CSI s` context-sensitive under `DECLRMM`;
  relative and absolute moves,
  erase to end of line and screen,
  scroll regions and bottom-row scrolling are implemented;
  the Linux 25-pair consumer boundary and Windows six-case ConPTY boundary matched all cursors and visible rows.
  No dedicated test covers cursor save and restore,
  so the rating is good rather than strong
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:1424-1989`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3546-3984`).
- C2 Line wrap,
  pending wrap,
  width counting and resize,
  baseline weight 1,
  frozen weight 5:
  rating 2 of 4,
  confidence high.
  Evidence:
  right-margin wrap,
  pending wrap and primary-grid reflow on resize are implemented;
  the Linux boundary's resize case matched cursor and visible rows after the same resize handling.
  However width counting uses its own table and rules that diverge from `unicode-width`
  for U+17D8,
  text-presentation emoji,
  ZWJ ligatures and standalone zero-width characters,
  and its Unicode 16 table differs from the pinned `unicode-width` 18;
  these are source-visible H3 limits,
  scored here as acceptable rather than good
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:1784-2270`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3546-3984`).
- C3 Bracketed paste and shell queries,
  baseline weight 1,
  frozen weight 3:
  rating 3 of 4,
  confidence high.
  Evidence:
  bracketed paste mode is tracked,
  paste sends wrapped text with embedded markers removed,
  and terminal queries including DA,
  DSR,
  DECRQM,
  XTGETTCAP and colour queries are answered through a writer or ignored without grid writes;
  unknown sequences are tolerated.
  Responses run through a background writer thread with no public flush,
  and no dedicated paste or query tests cover that path,
  so the rating is good rather than strong
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2271-2415`).
- C4 Test read API,
  baseline weight 1,
  frozen weight 4:
  rating 3 of 4,
  confidence high.
  Evidence:
  `Terminal::new` with a writer,
  `advance_bytes`,
  `screen()`,
  `cursor_pos`,
  `phys_row`,
  `lines_in_phys_range` and `Line::as_str` feed bytes and read each row's text and cursor;
  both consumer boundaries used that public API on every capture.
  `visible_lines` is test-only,
  `scrollback_rows` returns total lines rather than scrollback-only despite its name,
  and the background writer has no public flush,
  so the rating is good rather than strong
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:1237-1421`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3546-3984`).
- C5 License,
  dependency surface,
  native code and build provenance,
  baseline weight 1,
  frozen weight 4:
  rating 1 of 4,
  confidence high.
  Evidence:
  `MIT` is compatible with `LGPL-3.0-or-later`,
  the direct `terminfo` crate uses `WTFPL` with a recorded notice check,
  generated terminfo and Unicode artifacts map to source,
  and no native C compiler is required on the direct path.
  However the dependency surface is large and includes workspace path crates,
  image and tmux features by default,
  a git dependency on `finl_unicode` at a pinned commit,
  the `terminfo` `0.9.0` build script,
  the unpublished `wezterm-term` crate and a published `termwiz` mismatch;
  the transitive license and build-script audit was incomplete,
  giving a weak rating
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:473-588`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:710-875`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2585-2756`).
- C6 Upstream tests,
  CI and fuzzing,
  baseline weight 1,
  frozen weight 3:
  rating 2 of 4,
  confidence high.
  Evidence:
  `termwiz` and `wezterm-term` have unit tests and Linux and Windows suite runs passed,
  with some independent screen assertions and terminal fixtures;
  however dedicated tests for save and restore,
  pending wrap,
  paste and query answering are absent,
  there is no fuzz,
  property,
  mutation,
  miri or coverage suite,
  and CI has no clippy job;
  the workspace-wide suite failures were outside the candidate crates,
  but test coverage of the claimed surface is acceptable rather than strong
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2418-2519`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3447-3984`).
- C7 Maintenance responsiveness and release cadence,
  baseline weight 1,
  frozen weight 3:
  rating 2 of 4,
  confidence medium.
  Evidence:
  the repository is active in December 2026,
  maintainers review and merge pull requests,
  and sampled issues received maintainer replies and closures;
  however more than 2000 issues remain open,
  many recent issues have no reply,
  the latest release predates the pinned HEAD by more than a year,
  `termwiz` crates.io publishing lags the repository and `wezterm-term` is unpublished.
  Confidence is medium because the sample covers 10 issues,
  10 pull requests and 10 merged commits,
  not the full tracker history
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2759-2894`).
- C8 Windows x86-64 support,
  baseline weight 1,
  frozen weight 4:
  rating 4 of 4,
  confidence high.
  Evidence:
  `wezterm-term` has no platform-gated native build and upstream Windows CI targets `x86_64-pc-windows-msvc`;
  the Windows x86-64 guest passed `wezterm-term` 63 tests,
  `termwiz` 42 all-feature tests and `wezterm-escape-parser` 15 tests plus 3 doctests,
  and the six-case ConPTY boundary matched all cursors with zero text differences;
  the guest used the GNU target while upstream uses MSVC,
  and the workspace-wide Perl gap was outside the candidate crates
  (`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:2897-2954`
  and
  `doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md:3780-3984`).

### Score arithmetic for baseline weight 1

Low-signal rating ranges:
none.
All ratings are exact values in 0 through 4.
Maximum for all three is 32 at baseline weight 1.

```text
# doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md
# vt100, baseline weight 1 for every criterion
earned = 1*3 + 1*2 + 1*3 + 1*4 + 1*4 + 1*2 + 1*2 + 1*4
       = 3 + 2 + 3 + 4 + 4 + 2 + 2 + 4
       = 24
maximum = 1*4 * 8
        = 32
normalized = 24 / 32 * 100
           = 75.0
```

```text
# doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md
# alacritty_terminal, baseline weight 1 for every criterion
earned = 1*3 + 1*2 + 1*4 + 1*4 + 1*2 + 1*3 + 1*3 + 1*4
       = 3 + 2 + 4 + 4 + 2 + 3 + 3 + 4
       = 25
maximum = 1*4 * 8
        = 32
normalized = 25 / 32 * 100
           = 78.125
           = 78.1
```

```text
# doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md
# wezterm-term with termwiz, baseline weight 1 for every criterion
earned = 1*3 + 1*2 + 1*3 + 1*3 + 1*1 + 1*2 + 1*2 + 1*4
       = 3 + 2 + 3 + 3 + 1 + 2 + 2 + 4
       = 20
maximum = 1*4 * 8
        = 32
normalized = 20 / 32 * 100
           = 62.5
```

`vt100` raw numerator 24,
denominator 32,
normalized score 75.0.
`alacritty_terminal` raw numerator 25,
denominator 32,
normalized score 78.1.
`wezterm-term` raw numerator 20,
denominator 32,
normalized score 62.5.
No soft criterion is removed from the denominator.

For reference,
the historical weight vector
5,
5,
3,
4,
4,
3,
3 and 4 gives
`vt100` 94 / 124 = 75.8,
`alacritty_terminal` 95 / 124 = 76.6 and
`wezterm-term` 78 / 124 = 62.9.
The same finalist order appears there as at baseline weight 1.

## Sensitivity analysis

### Weight source audit and weight matrix

The frozen weights are
5,
5,
3,
4,
4,
3,
3 and 4.
Section `Frozen criteria and weights` names the source for each:
the brief and overlay set hard gates or required surfaces,
not a relative 1 through 5 priority,
and no owner decision sets one.
The skill therefore gives every criterion baseline weight 1,
and each weight is raised one at a time from 1 through 5 over all three finalists.
The full matrix below lists normalized scores at weights 1 through 5 for each criterion,
with the order at each weight.

- C1 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  77.8,
  77.5,
  77.3,
  77.1;
  `vt100`:
  75.0,
  75.0,
  75.0,
  75.0,
  75.0;
  `wezterm-term`:
  62.5,
  63.9,
  65.0,
  65.9,
  66.7.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
- C2 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  75.0,
  72.5,
  70.5,
  68.8;
  `vt100`:
  75.0,
  72.2,
  70.0,
  68.2,
  66.7;
  `wezterm-term`:
  62.5,
  61.1,
  60.0,
  59.1,
  58.3.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
- C3 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  80.6,
  82.5,
  84.1,
  85.4;
  `vt100`:
  75.0,
  75.0,
  75.0,
  75.0,
  75.0;
  `wezterm-term`:
  62.5,
  63.9,
  65.0,
  65.9,
  66.7.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
- C4 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  80.6,
  82.5,
  84.1,
  85.4;
  `vt100`:
  75.0,
  77.8,
  80.0,
  81.8,
  83.3;
  `wezterm-term`:
  62.5,
  63.9,
  65.0,
  65.9,
  66.7.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
- C5 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  75.0,
  72.5,
  70.5,
  68.8;
  `vt100`:
  75.0,
  77.8,
  80.0,
  81.8,
  83.3;
  `wezterm-term`:
  62.5,
  58.3,
  55.0,
  52.3,
  50.0.
  Order at weight 1:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
  Order at weights
  2,
  3,
  4 and 5:
  `vt100` > `alacritty_terminal` > `wezterm-term`.
- C6 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  77.8,
  77.5,
  77.3,
  77.1;
  `vt100`:
  75.0,
  72.2,
  70.0,
  68.2,
  66.7;
  `wezterm-term`:
  62.5,
  61.1,
  60.0,
  59.1,
  58.3.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
- C7 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  77.8,
  77.5,
  77.3,
  77.1;
  `vt100`:
  75.0,
  72.2,
  70.0,
  68.2,
  66.7;
  `wezterm-term`:
  62.5,
  61.1,
  60.0,
  59.1,
  58.3.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.
- C8 weights 1 through 5:
  `alacritty_terminal`:
  78.1,
  80.6,
  82.5,
  84.1,
  85.4;
  `vt100`:
  75.0,
  77.8,
  80.0,
  81.8,
  83.3;
  `wezterm-term`:
  62.5,
  66.7,
  70.0,
  72.7,
  75.0.
  Order at every weight:
  `alacritty_terminal` > `vt100` > `wezterm-term`.

Only C5 changes the winner or adjacent order.
At C5 weight 1 the order is baseline;
at C5 weight 2 through 5 it reverses the top two.
`wezterm-term` stays third at every weight.

### Confidence moves

The medium-confidence exact ratings are
`vt100` C7 at 2,
`alacritty_terminal` C7 at 3,
and `wezterm-term` C7 at 2.
No other exact rating is medium or low confidence,
and no rating is low-signal.
Moving each one step down and up within 0 through 4 gives:

- `vt100` C7 down to 1:
  `vt100` 23 / 32 = 71.9;
  order `alacritty_terminal` 78.1 > `vt100` 71.9 > `wezterm-term` 62.5.
- `vt100` C7 up to 3:
  `vt100` 25 / 32 = 78.1,
  an exact tie with `alacritty_terminal` 25 / 32 = 78.1;
  `wezterm-term` stays 62.5.
- `alacritty_terminal` C7 down to 2:
  `alacritty_terminal` 24 / 32 = 75.0,
  an exact tie with `vt100` 24 / 32 = 75.0;
  `wezterm-term` stays 62.5.
- `alacritty_terminal` C7 up to 4:
  `alacritty_terminal` 26 / 32 = 81.2;
  order `alacritty_terminal` 81.2 > `vt100` 75.0 > `wezterm-term` 62.5.
- `wezterm-term` C7 down to 1:
  `wezterm-term` 19 / 32 = 59.4;
  order unchanged.
- `wezterm-term` C7 up to 3:
  `wezterm-term` 21 / 32 = 65.6;
  order unchanged.

The confidence moves produce exact ties at the boundary when either top candidate's C7 equals 3 or 2,
but no move reverses the top two.
The exact ties remain unresolved preferences if those ratings move.

### Aggregate ranges and controlling preference

Across all defined one-at-a-time weight raises and confidence moves,
the aggregate normalized ranges are:
`vt100` 71.9 to 83.3,
`alacritty_terminal` 68.8 to 85.4,
`wezterm-term` 50.0 to 75.0.
Baseline weights rank
`alacritty_terminal` 78.1 >
`vt100` 75.0 >
`wezterm-term` 62.5.
The only weight that changes the winner or adjacent order is C5:
at weight 2 through 5,
`vt100` ranks first and `alacritty_terminal` second.
The confidence moves produce ties at the boundary but do not reverse the order.

The controlling preference is the weight of C5,
the licence,
dependency surface and build provenance criterion:
no owner decision or stated requirement sets it,
and evidence cannot decide a value preference between a smaller pure-Rust dependency surface
and `alacritty_terminal`'s query answering,
test history and maintenance.
At skill baseline weight 1 for all criteria `alacritty_terminal` ranks first;
at C5 weight 2 or more `vt100` ranks first.
The skill's `Sensitivity unresolved` outcome therefore applies:
conditional rankings are recorded in section `Conditional rankings and terminal outcome`,
and no recommendation is issued.

## Pros and cons for every finalist

### vt100

Pros:

- Pure-Rust MIT crate with a small production dependency surface of six crates on default features and no build script or prebuilt artifact.
- `ESC 7`,
  `ESC 8`,
  the main relative and absolute moves,
  erase to end of line and screen,
  bottom-row scrolling,
  scroll regions and scrollback are implemented and exercised by tests.
- Right-margin wrap and the pending-wrap state are modelled explicitly,
  width counts come from `unicode-width` with a documented width-3 clamp,
  and a VS16 emoji measurement is present.
- The public API feeds bytes and reads per-row text,
  cells,
  cursor position,
  scrollback and scroll rows,
  and both Linux and Windows consumer boundaries exercised it.
- Bracketed paste mode is tracked and exposed.
- Linux x86-64 and Windows x86-64 suites pass,
  and the Windows `pwsh` pseudo-console boundary matched rows and cursor in every case.
- Releases `0.17.0`,
  `0.18.0` and `0.18.1` landed in October 2026,
  so the project is not abandoned.

Cons:

- `CSI s` and `CSI u` are not implemented,
  so H3 fails as written;
  `CSI a` and `CSI e` are also absent.
- Shell queries are ignored rather than answered because there is no response writer.
- Width changes truncate or extend instead of reflowing,
  which caused two differing rows against `tmux` in the Linux `window-resize` case,
  and the library tracks size only through explicit `set_size`.
- The pending-wrap cursor can report column equal to the screen width.
- Fixture expectations are self-generated snapshots rather than an independent terminal oracle,
  the AFL fuzzer is not in CI,
  and no mutation testing exists.
- One committer,
  unanswered recent pull requests and issues including the VS16 margin panic and missing cursor sequences,
  and a quiet two-month tracker period at the access date.
- The upstream lock's `cargo deny check` fails advisories on dev-dependency `serde_json` and yanked `serde` crates,
  outside the production and consumer tree.

### alacritty_terminal

Pros:

- Apache-2.0 licence is compatible with `LGPL-3.0-or-later`,
  and source,
  tag,
  commit and crates.io checksum map to each other.
- `ESC 7`,
  `ESC 8`,
  `CSI s` and `CSI u` are implemented,
  relative and absolute moves include `HPR` and `VPR`,
  erase and wrap and pending wrap are handled,
  and resize reflows the primary grid.
- Shell queries are answered through listener events,
  bracketed paste is tracked,
  and unknown sequences and modes leave the grid intact.
- Rows,
  cursor and scrollback are readable through `Term`,
  `Grid`,
  `renderable_content` and `bounds_to_string`.
- Linux and Windows crate suites pass,
  including 132 default and 131 no-default Linux unit tests plus 45 ref tests,
  and 134 default and 133 no-default Windows unit tests;
  ref recordings cover real terminal streams.
- All 72 non-resize Linux consumer-boundary cases matched `tmux` rows and cursor,
  the Windows ConPTY boundary matched all rows and cursor,
  and the five resize differences are diagnosed documented reflow,
  pending-wrap convention and missing post-resize harness bytes.
- Maintainers respond to and merge sampled issues and pull requests,
  with 25 commits after the April 2026 tag.

Cons:

- The five consumer `window-size-change` cases differ from `tmux` in rows or cursor after resize,
  documented reflow and pending-wrap representation plus a harness capture gap;
  resize reflow equality is not a consumed surface but remains a scored C2 limit.
- `ED 1` is off by one on the second line in 0.26.0,
  and the fix is on master only.
- `Term::new` and `Term::resize` do not clamp to `MIN_COLUMNS` or `MIN_SCREEN_LINES`,
  and issue 9112 reports panic or hang at one column with a wide character.
- Width uses per-character `UnicodeWidthChar::width` and differs from `UnicodeWidthStr::width` on emoji and variation-selector sequences.
- Default `serde` feature has open deserialization soundness issue 9142,
  and recent crash fixes are only on master.
- Linux clippy fails on the TTY user lookup module and fmt fails on nightly-only options;
  push and pull-request CI has no Linux job.
- The `tty` module and platform FFI dependencies,
  including `libc` and `rustix` syscall code,
  compile even for a screen-reading consumer,
  and the dependency surface is much larger than `vt100`.
- No fuzzing,
  property,
  mutation or coverage suite exists at the tag.
- Release publishing lags master,
  so fixes merged after the April 2026 tag do not reach a release.

### wezterm-term with termwiz

Pros:

- MIT licence for both crates,
  with `terminfo` `0.9.0` declaring `WTFPL`;
  source is inspectable and cloned at a pinned commit.
- Mature emulator state machine with reflow,
  scroll regions,
  alternate screen and wide-character handling,
  and terminfo data mapped to a generator.
- Linux container build and crate suites pass:
  `termwiz` with all features ran 57 tests,
  `wezterm-term` ran 63 tests and `wezterm-escape-parser` ran 15 tests;
  fmt and the terminfo check pass.
- Linux and Windows x86-64 validation passed:
  the Windows guest built and ran `wezterm-term` 63 tests,
  `termwiz` 42 all-feature tests and `wezterm-escape-parser` 15 tests plus 3 doctests,
  and the Windows ConPTY six-case boundary matched all cursors with zero text differences.
- The Linux consumer boundary matched `tmux` cursor and row text on all 25 shell-case pairs,
  with trailing blanks the only difference;
  the Windows ConPTY boundary did the same on six cases.
- Repository is active in December 2026 with recent commits,
  merges and maintainer reviews by `bew`.

Cons:

- Width rules are its own and diverge from `unicode-width` for source-visible cases such as U+17D8,
  text-presentation emoji and some zero-width sequences,
  with its own Unicode 16 table against the pinned `unicode-width` 18.
- `wezterm-term` is unpublished on crates.io,
  and published `termwiz` `0.23.3` does not contain the screen model and does not match repository HEAD.
- Large dependency surface:
  workspace path crates,
  `termwiz` image and tmux features by default,
  `terminfo` codegen build script,
  a `finl_unicode` git fetch,
  and many transitive crates with platform bindings.
- Large terminal-state modules,
  discarded writer errors,
  no clippy workflow,
  a disabled selection test module,
  and no fuzzing or mutation harness.
- Release publishing lags `main`:
  latest GitHub release 2024-02-03 and newest crates.io `termwiz` 2025-03-20 against a December 2026 HEAD,
  with a large open issue backlog.

## Conditional rankings and terminal outcome

The scored finalists are ranked conditionally because the C5 weight changes the winner.
All ratings are exact,
and no low-signal rating range exists.

### Baseline ranking with weight 1 for every criterion

1. `alacritty_terminal`,
   earned 25 of 32,
   normalized 78.1.
2. `vt100`,
   earned 24 of 32,
   normalized 75.0.
3. `wezterm-term` with `termwiz`,
   earned 20 of 32,
   normalized 62.5.

Adjacent-order reasons at baseline weight 1:
`alacritty_terminal` leads `vt100` by 1 point because its higher C3,
C6 and C7 ratings add 3 points over `vt100`,
while `vt100`'s higher C5 rating adds 2 points;
C1,
C2,
C4 and C8 tie.
`vt100` leads `wezterm-term` by 5 points because it leads C1,
C3,
C4,
C5,
C6 and C7 while C2 and C8 tie.
The top pair depends on the C5 weight:
at C5 weight 2 the scores are `vt100` 77.8,
`alacritty_terminal` 75.0 and `wezterm-term` 58.3;
at C5 weight 5 they are `vt100` 83.3,
`alacritty_terminal` 68.8 and `wezterm-term` 50.0.
`wezterm-term` stays third in every defined one-at-a-time weight raise and confidence move.

### Ranking if C5 weight is 2 through 5

1. `vt100`,
   normalized 77.8 at C5 weight 2,
   80.0 at weight 3,
   81.8 at weight 4,
   83.3 at weight 5.
2. `alacritty_terminal`,
   normalized 75.0 at weight 2,
   72.5 at weight 3,
   70.5 at weight 4,
   68.8 at weight 5.
3. `wezterm-term` with `termwiz`,
   normalized 58.3 at weight 2,
   55.0 at weight 3,
   52.3 at weight 4,
   50.0 at weight 5.

Adjacent-order reason for the C5 weight 2 through 5 branch:
`vt100` moves ahead because its C5 rating 4 against `alacritty_terminal`'s 2
gains at least 4 weighted points while every other criterion keeps weight 1;
`vt100` also keeps a C3,
C6 and C7 deficit of 3 points and a tie on C1,
C2,
C4 and C8.
`wezterm-term` remains third because its lower C3,
C4,
C5,
C6 and C7 ratings overwhelm its ties on C1 and C2 and its C8 tie.

### Confidence-move ties

If `vt100` C7 moves from 2 to 3,
`vt100` and `alacritty_terminal` tie at 25 of 32 and 78.1,
with `wezterm-term` at 62.5.
If `alacritty_terminal` C7 moves from 3 to 2,
the same two tie at 24 of 32 and 75.0,
with `wezterm-term` at 62.5.
Those ties are exact and would need an owner tie-break preference if the medium-confidence rating is moved.
No confidence move reverses the top two.

### Other conditional reference

With the historical combined weight vector
5,
5,
3,
4,
4,
3,
3 and 4,
the order is
`alacritty_terminal` 95 of 124 = 76.6,
`vt100` 94 of 124 = 75.8,
`wezterm-term` 78 of 124 = 62.9.
That vector is not the baseline because no source sets those weights.

## Confidence and evidence limits for the scored evaluation

- The resize diagnosis for `alacritty_terminal` rests on its pinned source at commit `94e7c8874e526b1e67b349d9ba30ddf81669119e`,
  its validation record and the saved raw segments from that run;
  the clone paths expire and the upstream commit identifies the source.
- The five post-resize raw segment files are `0` bytes,
  so the probe did not receive shell redraw bytes emitted on resize;
  the `tmux` capture reflects the live shell redraw.
  This is a harness capture gap recorded here and not a candidate parse.
- The linked `alacritty_terminal` record's closing sentence says the cursor differs on three of the five differing cases,
  while its printed cursor pairs differ in every one of the five;
  the diagnosis uses the printed rows and cursor pairs.
- The linked `termwiz` evidence file has a stale `Limits, open items and no recommendation` section before its appended validation;
  this report uses the appended validation results and the committed Windows evidence at `82e169ef915`.
  Its Linux and Windows consumer boundaries used ASCII fixtures,
  so the source-visible width divergence for U+17D8,
  emoji and zero-width sequences was not executed in those fixtures and is scored as a C2 limit.
- The C7 ratings for all three finalists have medium confidence because their maintenance samples cover 7 to 10 issues,
  10 pull requests and 10 to 45 commits in the window,
  not the full tracker history.
  Moving those ratings produces exact ties at the boundary but no reversal.
- All three Windows guests used the GNU target with a MinGW linker,
  while upstream Windows CI uses MSVC.
- The `vt100` two-row,
  `alacritty_terminal` five-case and `wezterm-term` resize behavior are outside the async-prompt tests' consumed resize surface;
  whether the owner accepts any post-resize screen behavior remains open.
- The `vt100` fixture oracle is self-generated,
  the `wezterm-term` width table has source-visible `unicode-width` divergences,
  no fuzz campaign or benchmark ran during this evaluation,
  and no second-vendor or second-agent reviewer checked this report.
- The report is unapproved and non-final,
  and adoption has not been made.

## Recommendation and terminal result

- Recommendation:
  none.
- Terminal outcome:
  sensitivity unresolved under the skill's `Sensitivity unresolved` branch.
  All three finalists passed validation and are scored,
  baseline weight 1 gives `alacritty_terminal` 78.1 > `vt100` 75.0 > `wezterm-term` 62.5,
  and raising the C5 weight to 2 through 5 gives `vt100` > `alacritty_terminal` > `wezterm-term`.
  Conditional rankings are recorded in section `Conditional rankings and terminal outcome`;
  no single recommendation is issued while the controlling preference is unanswered.
- Controlling preference:
  the weight to give C5,
  licence,
  dependency surface,
  native code and build provenance,
  relative to the other criteria.
  With skill default weight 1 for all criteria `alacritty_terminal` ranks first;
  if dependency and provenance cleanliness is weighted 2 or more `vt100` ranks first.
  Evidence cannot set this relative priority;
  it needs the owner's preference.
  If the owner also moves a C7 rating to the boundary,
  the exact tie outcomes in section `Conditional rankings and terminal outcome` need a tie-break.
- Score and range:
  baseline weight 1 scores are
  `alacritty_terminal` 25 of 32 = 78.1,
  `vt100` 24 of 32 = 75.0,
  and `wezterm-term` 20 of 32 = 62.5;
  aggregate one-at-a-time ranges are
  `vt100` 71.9 to 83.3,
  `alacritty_terminal` 68.8 to 85.4,
  and `wezterm-term` 50.0 to 75.0.
- Adoption:
  not adopted;
  separate owner authorization is required for product changes and a decision record.
- Other candidate:
  `wezterm-term` with `termwiz` evidence is at
  [`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md),
  and `alacritty_terminal` evidence is at
  [`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md).
- Who checked:
  the resumed scoring run wrote and checked this revision;
  no second-vendor or second-agent reviewer checked it;
  the project has not declared the work complete (rule `SGO`).
