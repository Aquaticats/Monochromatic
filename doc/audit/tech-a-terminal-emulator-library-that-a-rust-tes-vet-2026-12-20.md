# vt100 as a terminal emulator library for reading a shell's screen in tests: technology vet (2026-12-20)

Not final and not approved.
No candidate is recommended and no candidate is scored in this report.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  report created 2026-12-20 with context,
  frozen criteria,
  candidate ledger,
  screening for `vt100`,
  targeted source evidence for `vt100`,
  and the external execution manifest;
  not final and not approved.
- Lifecycle phase in this revision:
  serious alternative,
  with targeted source evidence recorded for `vt100`.
  This report stops at targeted source evidence.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored,
  and not recommended.
  At targeted source evidence,
  hard constraint H3 fails as written for released `vt100` `0.18.1`:
  `CSI s` and `CSI u` are not implemented and go to `unhandled_csi`,
  so a cursor saved with either sequence is not restored.
- Candidate ownership:
  this report owns `vt100` only.
  The candidate ledger names `termwiz` and `alacritty_terminal`;
  their evidence is in the two linked files and their gate outcomes belong to those runs.
- Recommendation and scoring:
  none.
  Score:
  not applicable.
  No rating,
  weighting calculation,
  sensitivity run or ranking is produced.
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
  wrote the external execution manifest and stopped before executing candidate code.
- What is open:
  all execution and consumer-boundary validation;
  a Windows guest run for PowerShell;
  whether the owner accepts the missing `CSI s` and `CSI u` support or waits for upstream,
  and whether the smaller sequence gaps matter;
  the resize reflow behaviour and the open upstream pull requests;
  and the other two candidates' linked evidence.

## Report metadata

- Subject:
  a terminal emulator library that a Rust test feeds a shell session's output to and reads the screen from.
- Scope:
  the terminal emulator library the tests of `package/async-prompt/cli` feed a shell session's output to
  and read the screen from,
  for the design in
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `How it is tested` and `How it is built`.
  This report vets `vt100` and keeps the candidate ledger for all three named candidates.
  It stops at targeted source evidence and stops before validation and scoring.
- Started:
  2026-12-20T17:30:10-05:00.
- Last updated:
  2026-12-20T17:44:39-05:00.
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
  the Pi run `pi-vet-vt100-for-reading-a-shells-screen-in-tests-1`,
  a `vt100`-only vet,
  in the main checkout `~/Monochromatic` on branch `main` with no worktree.
  No second agent wrote or reviewed this report.
- Prior compatible report:
  none.
  No other file under `doc/audit/` carries the subject slug
  `tech-a-terminal-emulator-library-that-a-rust-tes` before this report.
  Repository precedent is recorded in section `Query schedule and discovery records`.
- Report lock:
  `~/temp/agent/technology-vet-locks/f8345629ea9d05b6b3e2bb66abbd156946d07af64350ca0171fb6c0ccb98407b.lock`,
  a create-new lock directory keyed by the SHA-256 of the absolute report path,
  with one `owner.json` record created for the write and removed after the lock is released.
  The report path is created with create-new semantics.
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
No rating or score is assigned in this report because scoring comes after finalist validation,
which has not run.

- C1 Cursor save and restore,
  movement,
  erase and scroll,
  weight 5:
  whether `ESC 7`,
  `ESC 8`,
  `CSI s`,
  `CSI u`,
  relative and absolute moves,
  erase to end of line and screen,
  and bottom-row scrolling and scroll regions are read correctly.
- C2 Line wrap,
  pending wrap,
  width counting and resize,
  weight 5:
  whether right-margin wrap and the pending-wrap state are modelled,
  whether wide and combining characters match `unicode-width`,
  and what a window-size change does to the screen.
- C3 Bracketed paste and shell queries,
  weight 3:
  whether bracketed paste mode is tracked,
  whether shell queries are answered or ignored without breaking the screen,
  and whether unknown sequences leave the screen intact.
- C4 Test read API,
  weight 4:
  how a test feeds bytes and reads each row's text,
  the cursor's row and column,
  and scrollback when kept.
- C5 License,
  dependency surface,
  native code and build provenance,
  weight 4:
  licence compatibility with `LGPL-3.0-or-later`,
  direct and transitive dependencies,
  same-author packages,
  native code and build scripts,
  published source and artifact mapping.
- C6 Upstream tests,
  CI and fuzzing,
  weight 3:
  unit,
  integration,
  property and fuzz coverage,
  platform matrix,
  lint and documentation jobs,
  and whether tests rest on an independent oracle.
- C7 Maintenance responsiveness and release cadence,
  weight 3:
  sampled issue and pull-request support,
  merge latency,
  release recency,
  whether changes reach releases,
  and maintainer concentration.
- C8 Windows x86-64 support,
  weight 4:
  source portability and declared Windows coverage for the PowerShell tests.

Weights are 1 through 5 from the brief's requirements and the active overlays.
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
  section `Targeted source evidence for vt100`.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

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
  [`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md);
  this report does not state that candidate's gate outcomes.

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
  [`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md);
  this report does not state that candidate's gate outcomes.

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
  no validation ran yet and the execution gate is recorded in
  section `External execution manifest for vt100`.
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
`cargo` command or `source` was run,
and nothing was timed.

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
- No execution,
  benchmark,
  Windows guest run or consumer-boundary test was performed by this report.

## Hard-gate outcomes for vt100

- Category fit:
  pass at screening and source evidence.
  `vt100` is an inspectable Rust terminal parser library.
- H1 Linux x86-64 and Windows x86-64:
  pass at source and CI configuration level;
  no OS-specific source and a declared Windows CI job.
  No Windows run was made.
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
- H4 test read API:
  pass at source level.
  Rows,
  cells,
  cursor position and scrollback are readable through the public API,
  including `on_scroll` and full formatted capture.
- H5 licence,
  inspectability and provenance:
  pass at source level.
  MIT is compatible with `LGPL-3.0-or-later`,
  the source is public and tagged,
  no prebuilt artifact is required,
  and the build has no native step.
  The full transitive licence closure was not built in this report.
- H6 dependency surface and build:
  pass at source and manifest level.
  Three direct normal dependencies,
  two transitive crates on default features,
  no build script,
  no native toolchain step,
  no daemon or test-time network use from the library.
- Overall:
  no screening hard gate failed,
  and H3 fails at targeted source evidence because released `0.18.1` ignores `CSI s` and `CSI u`.
  This report stops at targeted source evidence;
  `vt100` is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored and not recommended.
  No recommendation is made and no score is assigned.

## External execution manifest for vt100

No execution was run.
The execution gate is not passed.
This manifest records what would run if an execution request came next,
so that running it is a separate approved step.

- Candidate and pinned revision:
  `vt100` `0.18.1` at tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`,
  clone origin `https://github.com/doy/vt100-rust`;
  production dependency `vte` `0.15.0` from crates.io,
  with tarball checksum
  `a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`.
- Artifact checksums:
  no release artifact was downloaded.
  Source files used for pinning:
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
  `vte-0.15.0.crate` SHA-256
  `a5924018406ce0063cd67f8e008104968b74b563ee1b85dde3ed1f7cb87d3dbd`.
- Top-level commands that would be proposed:
  a resource-bounded container from a pinned base image,
  mounting the clone read-only and a private write scratch volume,
  running the CI-equivalent test commands after an inspected dependency-fetch phase:
  `cargo fetch --locked` with network enabled in a separate phase,
  then with network disabled:
  `cargo nextest run --all-targets --locked --release`,
  `cargo test --doc --locked --release`,
  `cargo clippy --all-targets --locked --release -- -Dwarnings`,
  `cargo fmt --check`,
  `cargo deny check`,
  `cargo doc --no-deps --locked`,
  and `cargo check --lib --all-features --locked` on Rust 1.85.0.
  Exact proposed container form for the test step:
  `podman run --rm --memory=2g --cpus=2 --pids-limit=256 --blkio-weight 10
  --network=none --read-only --tmpfs /tmp:rw,noexec,nosuid,size=256m
  -v <clone>:/src:ro -v <scratch-target>:/target:rw -w /src
  <pinned-rust-image-and-digest>
  cargo nextest run --all-targets --locked --release`.
  The image digest and the Windows guest image under `mvm` were not resolved because no execution ran.
  A consumer-boundary test in `package/async-prompt/cli`
  fed from a `portable-pty` session would be a separate manifest,
  because that package is not present on `main`.
- Statically discovered commands reachable from the candidate tree:
  - normal Rust build commands `cargo`,
    `rustc` and the linker;
  - `cargo nextest`,
    `cargo test`,
    `cargo clippy`,
    `cargo fmt`,
    `cargo deny`,
    `cargo doc` and `cargo check` from the CI workflow;
  - `.github/workflows/tests.yaml:38-56` uses GitHub Actions
    `actions/checkout`,
    `dtolnay/rust-toolchain`,
    `taiki-e/install-action` and `actions/cache`
    with cache paths `~/.cargo/registry`,
    `~/.cargo/git` and `target`;
    the `linux-musl` matrix installs `clang-18` and sets `TARGET_CC` and `TARGET_AR`;
  - no `build.rs` exists in `vt100` or `vte`,
    and the unpacked `itoa`,
    `unicode-width`,
    `arrayvec` and `memchr` manifests declare `build = false`;
  - tests read `tests/data/fixtures/{name}/{i}.typescript` and `.json`
    (`tests/helpers/fixtures.rs:277-292`),
    `tests/data/crawl` frames (`tests/window_contents.rs:564,838`),
    and `tests/data/weechat.typescript` (`tests/split-escapes.rs:5-10`);
    tests spawn no subprocess and use no network;
  - examples `process*.rs` read crawl frames and write stdout;
    `examples/generate_fixture.rs` removes and recreates `tests/data/fixtures/{name}`
    and writes `.typescript` and `.json` files;
    `examples/generate_fuzz.rs` removes and writes `fuzz/in/{name}`;
    `examples/unix/real_terminal_compare.rs` changes terminal termios on stdin,
    opens a file argument,
    writes `compare.log` and sends escape sequences to stdout,
    and is Unix-only;
  - `bin/regen-fixtures` runs `cargo run --example generate_fixture` for each `.in`;
    `bin/regen-fuzz` runs `cargo run --example generate_fuzz` for each `.in`;
  - `bin/fuzz` reads `/proc/cpuinfo`,
    runs `cargo afl build --release`,
    creates `fuzz/out`,
    and opens `tmux` windows running `cargo afl fuzz`;
  - `bin/perf` deletes `target/release/examples/*` and `perf.*`,
    appends `[profile.release] debug = true` to `Cargo.toml` if absent,
    runs `cargo build --release --example`,
    and runs `perf record`,
    `perf script`,
    `perl` with paths under `~/coding/src/FlameGraph`,
    and `firefox`;
  - `fuzz/Cargo.toml` uses the `afl` crate and a path dependency on `vt100`;
  - no library or test source calls `std::process` or a network client
    (search over `src` and `tests`).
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
  and the unpacked `vte` `0.15.0` `Cargo.toml`,
  `src/lib.rs`,
  licence files and file list.
- Expected reads,
  writes,
  subprocesses,
  network and outputs:
  - reads:
    the clone source and manifests;
    test fixture inputs and expected JSON;
    crawl frames and the weechat typescript;
    registry crates during dependency fetch;
  - writes:
    a test container writes only the build target volume and private temporary directories;
    tests do not write the clone;
    the generator and fuzz examples write under the clone if run;
    `bin/perf` modifies `Cargo.toml` and writes `perf.*` and `perf.svg` if run;
    `examples/unix/real_terminal_compare.rs` writes `compare.log` in the working directory if run;
  - subprocesses:
    compiler and linker;
    cargo and nextest processes;
    no shell or subprocess from `vt100` or its tests;
    `bin/fuzz` uses `tmux` and `cargo afl`,
    and `bin/perf` uses `perf`,
    `perl` and `firefox` only if those scripts are run;
  - network endpoints:
    crates.io during dependency fetch;
    no network in tests or library;
  - outputs:
    test process exit status and logs,
    compiled artifacts,
    test temporary files.
- Container or VM image and digest:
  none used in this evaluation.
  A future Linux validation needs a digest-pinned Rust image with nextest,
  clippy and rustfmt;
  a Windows validation needs a digest-pinned Windows guest image under `mvm`.
  Neither digest was resolved in this report.
- Resource ceilings:
  2 GiB memory,
  2 CPUs,
  256 processes,
  private scratch write volume,
  read-only source mount,
  no network after dependency fetch,
  and a wall-clock deadline owned by the process or container boundary.
  These are the skill defaults and were not measured from a run;
  the Windows VM ceiling is not sized here.
- Credential,
  environment,
  home and mount policy:
  no ambient credentials,
  no real home-directory mount,
  disposable `HOME`,
  `XDG_RUNTIME_DIR` and `TMPDIR` under the scratch folder,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  read-only source mount,
  private scratch write volume,
  network disabled after dependency fetch.
- Success,
  failure,
  cleanup and stop conditions:
  success requires the build to complete and the default CI-equivalent tests,
  doc tests,
  lint,
  fmt,
  deny,
  docs and MSRV checks to pass with the expected test names;
  a consumer-boundary validation would additionally feed a shell session's output through `portable-pty`
  and assert rows,
  cursor and scrollback,
  including the sequences in H3;
  failure stops the run and keeps the complete output once under its own log path outside the repository;
  any undeclared command,
  write,
  network endpoint or native boundary stops execution,
  updates this manifest and re-inspects before continuing;
  cleanup removes the container and disposable home and scratch;
  a deadline stops the run and records the partial output.
- Deviations from default isolation:
  none yet because no command ran;
  a dependency-fetch phase with network enabled is the planned deviation from the
  skill's network-disabled default and needs its own inspected step;
  container base images are not digest-pinned in this report and must be pinned by the execution step.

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
  this report treats `termwiz` and `alacritty_terminal` as linked candidates only.
  It states no gate outcome for either and creates or edits neither linked file.
  The files are linked as required for the other runs.

## Evidence limits and what was not done

- No candidate code was executed by this report:
  no build,
  test,
  benchmark,
  binary,
  script,
  cargo command or fuzzer run of `vt100`,
  `vte` or any other dependency;
  no timing,
  memory,
  Windows or consumer-boundary measurement was made.
- The external execution manifest is written but not approved or run.
  Finalist validation,
  scoring,
  sensitivity,
  ranking and recommendation are not reached.
- Source citations come from the shallow clone at tag `v0.18.1`,
  commit `fb0f54ec7222f4805f33cd3ca530229e0a0fe6ad`.
  The clone path expires;
  the upstream URL and commit identify all citations.
- The exact resolved transitive dependency closure and licence list of a build were not produced;
  the manifest lists and crates.io metadata were read instead.
  The `unicode-width` `0.2.2` against `0.2.3` resolution was reasoned from manifest ranges and
  was not built.
- The maintenance audit samples all seven issues updated since 2025-12-20,
  the ten most recently updated pull requests in that window,
  and the 45 commits in that window;
  it does not inspect the older closed issues or all 46 pull requests.
- The open defects are taken from issue and pull request text and spot source checks;
  none was reproduced by running code.
- No second-vendor or second-agent reviewer checked this report.
  The report is unapproved and non-final.

## Terminal result for this report

- Terminal outcome:
  stopped at targeted source evidence for `vt100`.
  The candidate passed screening as a serious alternative.
  At targeted source evidence,
  H3 fails as written for released `vt100` `0.18.1` because `CSI s` and `CSI u` are not implemented;
  the other hard constraints pass at source or manifest level.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored,
  and not recommended.
  This task does not produce a recommendation or a score.
- Recommendation:
  none.
- Score:
  not applicable;
  no finalist validation and no scoring.
- Other candidates:
  `termwiz` evidence is linked at
  [`doc/audit/evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-termwiz-for-reading-a-shells-screen-in-tests-2026-12-20.md)
  and `alacritty_terminal` evidence is linked at
  [`doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`](evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md);
  this report states no gate outcome for either.

The project decides completion (rule `SGO`).
