# Evidence on termwiz and wezterm-term for reading a shell's screen in tests (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
The vet report links this file,
and this file does not create or edit the vet report or any other evidence file.
The source-evidence sections of this file were written without running candidate code.
The later section `Finalist validation` records the execution run,
its Linux results,
its consumer-boundary comparison,
and its Windows attempt.
Only the project declares work complete (rule `SGO`).

## What was done, checked and left open

- Done:
  read the Pi brief rules,
  the governing skill,
  the plan
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  the repository license decision record
  [`doc/decision/music-player-third-party-licenses.md`](../decision/music-player-third-party-licenses.md),
  and the readline and git2 evidence files for their record format;
  cloned `wezterm/wezterm` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  read the `term/` crate (`wezterm-term`) and the `termwiz/` crate at that commit;
  downloaded and read the published `termwiz` `0.23.3` crate tarball;
  downloaded `unicode-width` `0.2.3` and `terminfo` `0.9.0` for comparison with their manifests and source;
  read the candidate's escape parser,
  terminal state,
  screen model,
  width calculation,
  configuration,
  tests,
  CI workflows,
  license files,
  and build scripts;
  inspected repository metadata,
  releases,
  tags,
  issues,
  pull requests,
  and contributors through `gh`.
- Checked:
  every cited `wezterm` source line against the clone at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  every cited repository line against `main`;
  published `termwiz` version and checksum against the crates.io API;
  the tag and commit named by the published crate;
  the `wezterm-term` absence from crates.io;
  the existing `portable-pty` pin in this repository;
  the license texts and upstream `deny.toml` allow list;
  the source lines for every sequence in the task's list;
  the public API to feed bytes and read rows,
  cursor,
  and scrollback;
  the width rules against `unicode-width` `0.2.3`;
  and the screening gates and evidence-record fields the skill asks for.
- Left open:
  no build,
  test,
  binary,
  script,
  or shell session of the candidate was executed;
  no runtime behavior was observed;
  the execution manifest was written and not run;
  the candidate source was read at repository HEAD `e832d45d26b047f17f607a567294bc98e1cbcf2e`,
  not at this repository's existing `portable-pty` pin `f78f72f2f18bf459561e3681f016365273d3e281`;
  the published `termwiz` `0.23.3` crate does not match that HEAD;
  `wezterm-term` is not published on crates.io;
  transitive crates.io dependency build scripts and licenses beyond `terminfo` `0.9.0` and the inspected workspace crates were not all read;
  the maintenance sample is the skill's ten-item issue and pull-request sample at one date,
  and issue timeline label and assignment events were not fetched;
  Windows behavior is supported by source and CI configuration only,
  not run;
  and no score,
  ranking,
  or recommendation was produced.

The execution results in section `Finalist validation` supersede the no-execution limits of this source-read phase;
the Windows build,
tests and consumer boundary are recorded in section `Windows x64 validation run on 2026-12-21`.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and exact version:
  the `termwiz` crate in the `wezterm` repository,
  `https://github.com/wezterm/wezterm`,
  and the screen-keeping crate `wezterm-term` in the same repository at `term/`,
  version `0.1.0` from `term/Cargo.toml:1-4`.
  Repository clone commit:
  `e832d45d26b047f17f607a567294bc98e1cbcf2e`,
  committed 2026-12-18T13:19:45+01:00,
  subject `macos: restore native titlebars for opaque windows (#8240)`.
  The repository declares `termwiz` version `0.24.0` at `termwiz/Cargo.toml:1-3`.
  The newest `termwiz` crate published on crates.io is `0.23.3`,
  created 2025-03-20T14:21:29.064502Z,
  checksum `4676b37242ccbd1aabf56edb093a4827dc49086c0ffd764a5705899e0f35f8f7`,
  license `MIT`.
  The tag `termwiz-0.23.3` points at commit `4bf28e253c0167102f07bfc7e7199c13eed98012`,
  committed 2025-03-20T14:18:53Z.
  `wezterm-term` does not exist on crates.io.
  The existing `portable-pty` precedent in this repository pins the same `wezterm` repository
  at revision `f78f72f2f18bf459561e3681f016365273d3e281`,
  committed 2025-02-12T16:44:41Z,
  subject `deps: nix -> 0.29`,
  from `package/before-enter/cli/Cargo.toml:91`.
- Which part keeps the screen:
  `termwiz` is not the terminal emulator that keeps a shell's screen.
  `wezterm-term`,
  the package at `term/` in the same repository,
  is the crate that parses shell output into a screen with cells,
  cursor,
  and scrollback.
  This file therefore vets `wezterm-term` as the candidate a test would use,
  while recording `termwiz` as its path dependency and as the separately published crate named by the task.
- Clone origins and paths:
  the repository was cloned with `gh repo clone wezterm/wezterm wezterm-f78f72f2 -- --depth 1`
  from `~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch`,
  then the clone folder was renamed to `wezterm-e832d45d`.
  The clone path used for inspection is
  `~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch/wezterm-e832d45d`.
  That path is a process record of where the read-only inspection ran,
  not a lasting source reference.
  In this file,
  references beginning `wezterm-e832d45d:` are relative to that clone root;
  references beginning `crates-io-termwiz-0.23.3:` are relative to
  `~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch/crates-io-termwiz-0.23.3/termwiz-0.23.3`,
  the extracted crates.io download of `termwiz` `0.23.3`;
  references beginning `unicode-width-0.2.3:` are relative to
  `~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch/unicode-width-0.2.3`;
  references beginning `terminfo-0.9.0:` are relative to
  `~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch/terminfo-0.9.0/terminfo-0.9.0`;
  and repository references begin with `doc/`,
  `package/`,
  or `.agents/`.
- Downloads and checksums:
  `termwiz` `0.23.3` tarball downloaded from `https://crates.io/api/v1/crates/termwiz/0.23.3/download`
  and SHA-256 checked as `4676b37242ccbd1aabf56edb093a4827dc49086c0ffd764a5705899e0f35f8f7`;
  `unicode-width` `0.2.3` tarball downloaded from `https://crates.io/api/v1/crates/unicode-width/0.2.3/download`
  and SHA-256 checked as `ca718471876992059f251e33aafc334346ada08042b7661dd1fe313a9bced557`;
  `terminfo` `0.9.0` tarball downloaded from `https://crates.io/api/v1/crates/terminfo/0.9.0/download`
  and SHA-256 checked as `d4ea810f0692f9f51b382fff5893887bb4580f5fa246fde546e0b13e7fcee662`.
- Access date and host:
  2026-12-20,
  on CachyOS Linux,
  kernel `7.3.9-2-cachyos`,
  `x86_64`,
  in `~/Monochromatic`.
  No container or VM was used for this evidence task.
  Commands were read-only apart from the clone,
  the three tarball downloads,
  and `gh` metadata reads;
  no candidate code was built or run.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Claim and evidence labels:
  source-read claims are marked "source read";
  command-output claims name the command and exit status;
  runtime behavior not executed is marked "untested";
  no behavior claim rests on a stand-in string or fixture;
  this evidence task ran no candidate build,
  test,
  binary,
  or script,
  and measured no timing.

## Candidate ledger row

### termwiz, with wezterm-term as the screen keeper

- Candidate:
  the `termwiz` crate in the `wezterm` repository,
  `https://github.com/wezterm/wezterm`,
  together with the `wezterm-term` crate at `term/`,
  which is the part of that repository that keeps a terminal screen.
  `termwiz` itself is a library of terminal support functions,
  a `Surface` display model,
  a `Terminal` device abstraction,
  an escape parser re-export,
  widgets,
  and a line editor;
  it contains no terminal state machine that applies shell escape sequences to rows,
  cursor,
  and scrollback.
  `wezterm-term` contains `Terminal`,
  `TerminalState`,
  `Screen`,
  and the escape-sequence performer that updates them.
  A test that feeds a shell's output to a terminal emulator and reads rows,
  cursor,
  and scrollback would use `wezterm-term`.
  This file therefore records the ledger row for that screen-keeping part and names the task's candidate name,
  `termwiz`,
  as its published sibling and path dependency.
- Discovery source:
  agent general knowledge,
  this repository's precedent in `package/before-enter/cli/Cargo.toml:91` and `:100`
  for `portable-pty` from the same `wezterm` repository and for `unicode-width`,
  and the plan's section `How it is tested` at
  `doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:758-769`
  and section `How it is built` at lines 840 to 845;
  no registry or web enumeration was run,
  the case the skill exempts from its discovery check-in.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native,
  Wasm,
  and prebuilt boundary:
  active for inspection because the crates have build scripts,
  generated tables,
  and a compiled terminfo database to map to source.
  Multi-platform claim:
  active because the plan requires Linux x86-64 and Windows x86-64 for the shell tests.
  Human-auditability:
  not applicable to a test-only development dependency that never ships inside the prompt program;
  its parser does read untrusted shell output in tests,
  which is recorded in the security-boundary gate.
  Incumbent dependency replacement:
  not applicable;
  no terminal emulator dependency is being removed from this repository.
  Managed-service,
  proprietary,
  sensitive-data,
  privacy,
  compliance,
  residency,
  retention,
  and browser-baseline overlays:
  not applicable and recorded in section "Overlays and gates not applicable".
- Screening result:
  no screening hard gate is proven failed by source,
  metadata,
  and CI evidence;
  category fit passes for `wezterm-term` as the screen-keeping crate,
  while `termwiz` alone is not a category match for reading a terminal screen;
  hard-constraint fit passes on source for the listed terminal behaviors,
  with a recorded width-count divergence from `unicode-width`,
  no runtime validation,
  and the published-version and unpublished-crate limits recorded;
  license,
  source availability,
  inspectability,
  generated-artifact provenance,
  build provenance,
  security boundary,
  validation path,
  and required Linux and Windows platforms are recorded in their gate sections.
  Lifecycle:
  screened with targeted source evidence recorded,
  not validated,
  not scored,
  and not recommended.

## Screening hard gates

### Category fit

- Candidate and version:
  `wezterm-term` `0.1.0` in `term/` and `termwiz` `0.24.0` in `termwiz/`
  at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  published `termwiz` `0.23.3` tarball.
- Claim and decision relevance:
  the subject is a terminal emulator library that a Rust test feeds a shell session's output to
  and reads the screen from.
- Base gate and status:
  screening hard gate,
  category mismatch;
  pass for `wezterm-term`,
  not applicable as a screen keeper for `termwiz` alone.
- Primary source:
  `wezterm-e832d45d:term/README.md:3-19`,
  `wezterm-e832d45d:term/src/lib.rs:1-42`,
  `wezterm-e832d45d:termwiz/src/lib.rs:1-68`,
  `crates-io-termwiz-0.23.3:src/lib.rs:49-68`,
  and `crates-io-termwiz-0.23.3:src/surface/mod.rs:105-118`.
- Source excerpts:

```text
// wezterm-e832d45d:term/README.md:3-19
This crate provides the core of the virtual terminal emulator implementation
used by [wezterm](https://wezterm.org/).  The home for this
crate is in the wezterm repo and development is tracked at
<https://github.com/wezterm/wezterm/>.

It is full featured, providing terminal escape sequence parsing, keyboard
and mouse input encoding, a model for the screen cells including scrollback,
sixel and iTerm2 image support, OSC 8 Hyperlinks and a wide range of
terminal cell attributes.

This crate does not provide any kind of gui, nor does it directly
manage a PTY; you provide a `std::io::Write` implementation that
could connect to a PTY, and supply bytes to the model via the
`advance_bytes` method.

The entrypoint to the crate is the [Terminal](terminal/struct.Terminal.html)
struct.
```

```text
// wezterm-e832d45d:termwiz/src/lib.rs:1-5
//! # Terminal Wizardry
//!
//! This is a rust crate that provides a number of support functions
//! for applications interested in either displaying data to a terminal
//! or in building a terminal emulator.
```

```text
// crates-io-termwiz-0.23.3:src/surface/mod.rs:105-118
pub struct Surface {
    width: usize,
    height: usize,
    lines: Vec<Line>,
    attributes: CellAttributes,
    xpos: usize,
    ypos: usize,
    seqno: SequenceNo,
    changes: Vec<Change>,
    cursor_shape: Option<CursorShape>,
    cursor_visibility: CursorVisibility,
    cursor_color: ColorAttribute,
    title: String,
}
```

- Counterevidence and corroboration:
  `wezterm-term` depends on `termwiz` at `wezterm-e832d45d:term/Cargo.toml:44-46`,
  and `termwiz` exports `Surface` and the escape parser,
  so the two crates belong to one repository and one candidate surface.
  The published `termwiz` crate contains `Surface` as a display buffer and `Terminal` as a device abstraction,
  but it has no `TerminalState`,
  no `Screen` with scrollback,
  and no performer that applies parsed actions to a screen;
  its `crates-io-termwiz-0.23.3:src/lib.rs:49-68` lists modules and omits any terminal-emulator state module.
- Outcome:
  pass for `wezterm-term` as the terminal emulator library the tests would use;
  `termwiz` alone is not the screen keeper and is recorded as dependency and published sibling.

### Hard-constraint fit

- Candidate and version:
  `wezterm-term` `0.1.0` at clone commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`,
  using `termwiz` `0.24.0`,
  `wezterm-cell`,
  `wezterm-char-props`,
  `wezterm-surface`,
  and `wezterm-escape-parser` from the same repository.
- Claim and decision relevance:
  the subject is a development dependency of the Rust crate `package/async-prompt/cli`,
  run in its tests only,
  on Linux x86-64 and for PowerShell tests on Windows x86-64.
  The tests feed a real shell session's output to the emulator and assert rows,
  cursor,
  and paint behavior from the screen,
  per
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md)
  section `How it is tested` at lines 758 to 781
  and section `How it is built` at lines 840 to 845.
- Base gate and status:
  screening hard gate,
  hard-constraint failure;
  pass with recorded limits on source evidence,
  no runtime validation.
- Primary source:
  `wezterm-e832d45d:term/src/terminal.rs:128-174`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1228`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2233-2346`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2475-2776`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:117-231`,
  `wezterm-e832d45d:term/src/screen.rs:194-327`,
  `wezterm-e832d45d:term/src/screen.rs:646-761`,
  `wezterm-e832d45d:wezterm-cell/src/lib.rs:834-984`,
  and `wezterm-e832d45d:term/src/config.rs:248-261`.
- Source findings that bear on each constraint:
  - Feeding bytes:
    pass;
    `Terminal::advance_bytes` accepts any `AsRef<[u8]>`,
    feeds `wezterm_escape_parser` through `Performer`,
    and tolerates incomplete sequences because parser state is kept,
    at `wezterm-e832d45d:term/src/terminal.rs:159-174`.
  - Reading rows,
    cursor,
    and scrollback:
    pass on public API with the limits recorded,
    under the section `Public API for feeding bytes and reading rows, cursor and scrollback`.
  - Cursor save and restore:
    pass;
    `ESC 7` and `ESC 8` are parsed and dispatched,
    `CSI s` and `CSI u` are parsed as save and restore except when left/right margin mode makes `CSI s` a margin set,
    and saved cursor state includes position,
    pending wrap,
    pen,
    origin mode,
    and character sets;
    see section "Cursor save and restore".
  - Relative and absolute cursor moves:
    pass;
    absolute `CUP` and `HVP`,
    absolute column and row moves,
    and relative up,
    down,
    right,
    left,
    next-line,
    preceding-line,
    index,
    reverse index,
    and newline are handled with margins and origin mode;
    see section "Relative and absolute cursor moves".
  - Erase to end of line and of screen:
    pass;
    `EL` modes clear to end,
    to start,
    or whole line,
    and `ED` modes clear to end,
    to start,
    whole display,
    or scrollback,
    with pending wrap accounted for in erase-to-end-of-line;
    see section "Erase to end of line and of screen".
  - Line wrap and pending wrap:
    pass;
    a character that fills the right margin sets `wrap_next` while auto-wrap is enabled,
    the cursor stays at the last column until the next grapheme calls `new_line(true)`,
    and movement or erase observably account for the pending state;
    see section "Line wrap at the right margin and pending wrap".
  - Scrolling at the bottom row:
    pass;
    a newline at the bottom margin calls `scroll_up(1)`,
    and primary-screen lines enter scrollback up to the configured capacity;
    see section "Scrolling at the bottom row".
  - Change of window size:
    pass on source;
    `TerminalState::resize` updates both screens,
    margins,
    tabs,
    and cursor,
    and the primary screen rewraps lines marked as wrapped;
    see section "Change of window size".
  - Wide and combining characters counted as `unicode-width` counts them:
    limit recorded;
    the emulator groups graphemes and tracks wide and combining cells,
    but its width table and rules are its own and differ from `unicode-width` `0.2.3` for source-visible cases such as U+17D8 and text-presentation emoji sequences;
    see section "Wide and combining characters against unicode-width".
  - Bracketed paste and shell queries answered or ignored without breaking the screen:
    pass on source;
    bracketed paste mode toggles state and query responses,
    device and window queries are answered on the caller's writer,
    unknown sequences are logged or ignored without changing the screen,
    and bracketed paste text is handled by `send_paste`;
    see section "Bracketed paste and queries shells send".
- Corroboration and counterevidence:
  the candidate implements a full terminal model,
  not a thin screen buffer;
  its width rules do not call the `unicode-width` crate and are not guaranteed to agree with it;
  all claims are source read and no shell session was run.
- Outcome:
  hard gate,
  pass with recorded limits;
  the listed terminal behaviors are present in source,
  width-count parity with `unicode-width` is not established and has recorded divergences,
  and no runtime validation or scoring was done.

### License and terms

- Candidate and version:
  `wezterm-term` `0.1.0` at `term/` and `termwiz` `0.24.0` at `termwiz/`
  in `wezterm` commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  published `termwiz` `0.23.3`;
  direct dependency `terminfo` `0.9.0`.
- Claim and decision relevance:
  this repository's license is `LGPL-3.0-or-later`
  (`LICENSE:1-4`);
  the candidate would enter a Rust crate's development dependencies,
  and its license and its dependencies' terms must permit use and distribution inside this repository's program.
- Base gate and status:
  screening hard gate,
  incompatible license or terms;
  pass with recorded notice and transitive-license limits.
- Primary source:
  repository `LICENSE:1-4`,
  `wezterm-e832d45d:LICENSE.md:1-21`,
  `wezterm-e832d45d:term/LICENSE.md:1-21`,
  `wezterm-e832d45d:termwiz/LICENSE.md:1-21`,
  `wezterm-e832d45d:term/Cargo.toml:7`,
  `wezterm-e832d45d:termwiz/Cargo.toml:7`,
  `crates-io-termwiz-0.23.3:Cargo.toml:12-32`,
  `wezterm-e832d45d:deny.toml:87-105`,
  `terminfo-0.9.0:LICENSE:1-13`,
  and repository decision record
  [`doc/decision/music-player-third-party-licenses.md:207-243`](../decision/music-player-third-party-licenses.md).
- Source excerpts:

```text
# LICENSE:1-4
                   GNU LESSER GENERAL PUBLIC LICENSE
                       Version 3, 29 June 2007

 Copyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>
```

```text
# wezterm-e832d45d:term/LICENSE.md:1-5
MIT License

Copyright (c) 2018 Wez Furlong

Permission is hereby granted, free of charge, to any person obtaining a copy
```

```text
# wezterm-e832d45d:term/Cargo.toml:1-7
[package]
name = "wezterm-term"
version = "0.1.0"
edition = "2018"
repository = "https://github.com/wezterm/wezterm"
description = "The Virtual Terminal Emulator core from wezterm; helpful for implementing terminal emulators"
license = "MIT"
```

```text
# doc/decision/music-player-third-party-licenses.md:212-226
in the order cargo-about prefers for a crate offered under several licenses:
MIT,
Apache-2.0,
ISC,
BSD-2-Clause,
BSD-3-Clause,
Zlib,
Unicode-3.0,
BSL-1.0,
MPL-2.0,
CC0-1.0,
Unlicense,
GPL-3.0-only.
Each is compatible with the GPL version 3,
which the desktop programs are distributed under:
```

- Findings:
  - `wezterm-term` and `termwiz` both declare `license = "MIT"`
    (`wezterm-e832d45d:term/Cargo.toml:7`,
    `wezterm-e832d45d:termwiz/Cargo.toml:7`),
    and both license files carry the MIT text
    (`wezterm-e832d45d:term/LICENSE.md:1-21`,
    `wezterm-e832d45d:termwiz/LICENSE.md:1-21`).
    The published `termwiz` `0.23.3` manifest declares `MIT` at `crates-io-termwiz-0.23.3:Cargo.toml:32`,
    and its tarball includes `LICENSE.md`.
  - The repository's license decision record places MIT first in the desktop allow-list
    and calls MIT and the other permissive licenses listed compatible with GPL version 3
    (`doc/decision/music-player-third-party-licenses.md:212-243`),
    which is the license set this LGPL-3.0-or-later program is built beside.
    MIT permits combining with LGPL-3.0-or-later code;
    the MIT notice must travel with a binary that includes the crate.
  - Upstream's `deny.toml` allow-list includes `MIT` and `WTFPL`
    (`wezterm-e832d45d:deny.toml:87-105`),
    and the workspace dependency set is otherwise covered by that list.
    The direct `terminfo` `0.9.0` crate declares `WTFPL`
    (`terminfo-0.9.0:Cargo.toml:12-30`) and carries that license text at `terminfo-0.9.0:LICENSE:1-13`.
    The repository license decision record's desktop allow-list does not list WTFPL,
    so a later adoption would need a compatibility and notice check for that dependency.
  - The candidate's same-repository workspace crates declare `MIT` in their manifests,
    and the upstream repository's `deny.toml` is a corroborating policy,
    not a substitute for this repository's own notice generation.
- Counterevidence and corroboration:
  no GPL-only,
  SSPL,
  field-of-use,
  or non-commercial license was found in the candidate manifests,
  and the repository already takes `portable-pty` from the same MIT-licensed repository.
  The full transitive crates.io dependency license set was not reviewed crate by crate;
  this is a recorded limit,
  and the candidate is a development dependency only.
- Outcome:
  pass for MIT compatibility with LGPL-3.0-or-later,
  with recorded notice obligations and a WTFPL check for `terminfo` `0.9.0`;
  not legal advice and not a decision record.

### Required source availability

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at
  `https://github.com/wezterm/wezterm` commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  published `termwiz` `0.23.3` tarball from crates.io.
- Claim and decision relevance:
  the candidate source and its dependencies must be available for inspection and later validation.
- Base gate and status:
  screening hard gate,
  required source unavailable;
  pass with the unpublished-crate and version-mismatch limits recorded.
- Primary source:
  `https://github.com/wezterm/wezterm`,
  `wezterm-e832d45d:term/Cargo.toml:1-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:1-56`,
  `wezterm-e832d45d:Cargo.toml:218`,
  `wezterm-e832d45d:Cargo.toml:260`,
  the crates.io API record for `termwiz`,
  and the crates.io API error for `wezterm-term`.
- Command and output records:

```text
# run from ~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch
gh repo clone wezterm/wezterm wezterm-f78f72f2 -- --depth 1
# exit 0; clone head e832d45d26b047f17f607a567294bc98e1cbcf2e
# folder renamed afterward to wezterm-e832d45d
```

```text
# gh api repos/wezterm/wezterm/commits/f78f72f2f18bf459561e3681f016365273d3e281
{"date":"2025-02-12T16:44:41Z","sha":"f78f72f2f18bf459561e3681f016365273d3e281","subject":"deps: nix -> 0.29"}
```

```text
# curl -sS https://crates.io/api/v1/crates/termwiz (selected fields)
newest_version 0.23.3
max_stable_version 0.23.3
updated_at 2025-03-20T14:21:29.064502Z
checksum 4676b37242ccbd1aabf56edb093a4827dc49086c0ffd764a5705899e0f35f8f7
license MIT
```

```text
# curl -sS https://crates.io/api/v1/crates/wezterm-term
{"errors":[{"detail":"crate `wezterm-term` does not exist"}]}
```

- Findings:
  - The repository clone is public and complete for the inspected crates;
    `term/` and `termwiz/` are present in the shallow clone at the recorded commit.
  - `wezterm-term` is a path package inside the `wezterm` workspace at `term/`
    and is not published on crates.io.
    A consumer outside `wezterm` would take it as a git dependency at a pinned commit,
    as this repository already does for `portable-pty` at `f78f72f2f18bf459561e3681f016365273d3e281`
    (`package/before-enter/cli/Cargo.toml:91`).
  - The published `termwiz` `0.23.3` crate is at tag commit `4bf28e253c0167102f07bfc7e7199c13eed98012`,
    and it does not match repository HEAD `e832d45d26b047f17f607a567294bc98e1cbcf2e`:
    the repository declares `termwiz` `0.24.0`,
    and its `termwiz/src/lib.rs` re-exports `wezterm_cell`,
    `wezterm_surface`,
    and `wezterm_char_props` instead of carrying the published crate's own `cell`,
    `cellcluster`,
    `widechar_width`,
    and `surface` modules.
    The published crate also does not contain `wezterm-term` at all.
  - The repository's existing `wezterm` pin is older than the newest published `termwiz`
    and older than repository HEAD;
    its source was not cloned or inspected by this task beyond that commit metadata.
- Counterevidence and corroboration:
  the candidate source is public and inspectable at the cloned commit and tag;
  the lack of a `wezterm-term` release and the published `termwiz` mismatch mean a later task must pin and inspect the exact git commit it uses,
  and must not assume crates.io `termwiz` provides the screen model.
- Outcome:
  pass on source availability;
  recorded limits:
  `wezterm-term` is unpublished,
  published `termwiz` `0.23.3` does not match HEAD,
  and the existing `f78f72f2` pin was not cloned for this evidence.

### High-trust inspectability

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the candidate parses shell output in tests and is inspectable open-source Rust,
  not a proprietary component.
- Base gate and status:
  screening hard gate,
  high-trust code proprietary or uninspectable;
  pass.
- Primary source:
  `wezterm-e832d45d:term/src/terminal.rs`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs`,
  `wezterm-e832d45d:term/src/screen.rs`,
  `wezterm-e832d45d:term/src/test/mod.rs`,
  and `wezterm-e832d45d:termwiz/src/lib.rs`.
- Findings:
  - All emulator state,
    parser integration,
    screen,
    cursor,
    scrollback,
    and test code on the path is readable Rust source.
  - The escape parser is `wezterm-escape-parser` and `vtparse`,
    both source-available in the same repository;
    no opaque binary is linked into the screen path.
  - The published `termwiz` crate is also inspectable source on crates.io,
    and its tarball checksum was verified.
- Counterevidence and corroboration:
  the candidate enables image and Kitty graphics code through its features
  (`wezterm-e832d45d:term/Cargo.toml:36-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:49-56`),
  adding more code surface than a text-only screen model;
  that code is source available but was not audited line by line.
- Outcome:
  pass;
  the relevant code is inspectable,
  with the image-code surface recorded as a limit.

### Native and prebuilt provenance

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  direct dependency `terminfo` `0.9.0`;
  generated files `termwiz/data/w/wezterm` and `wezterm-char-props/src/widechar_width.rs`.
- Claim and decision relevance:
  the candidate must map any native,
  generated,
  or prebuilt artifact to source.
- Base gate and status:
  screening hard gate,
  native,
  Wasm,
  or prebuilt provenance cannot be mapped to source;
  pass with recorded generated-artifact mapping and dependency-audit limits.
- Primary source:
  `wezterm-e832d45d:term/Cargo.toml:1-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:1-85`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:39-44`,
  `wezterm-e832d45d:termwiz/data/wezterm.terminfo:1-45`,
  `wezterm-e832d45d:ci/regen-binary-terminfo.sh:1-13`,
  `wezterm-e832d45d:.github/workflows/termwiz.yml:29-53`,
  `wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1-24`,
  `terminfo-0.9.0:Cargo.toml:12-44`,
  and `terminfo-0.9.0:build.rs:1-14`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:39-44
lazy_static::lazy_static! {
    static ref DB: Database = {
        let data = include_bytes!("../../../termwiz/data/w/wezterm");
        Database::from_buffer(&data[..]).unwrap()
    };
}
```

```text
// wezterm-e832d45d:ci/regen-binary-terminfo.sh:7-13
# tic lays entries out as <dir>/<first-letter-of-name>/<name>,
# so this writes termwiz/data/w/wezterm.
tic -x -o "$repo_root/termwiz/data" "$repo_root/termwiz/data/wezterm.terminfo"
```

```text
// wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1-4
/**
 * widechar_width.rs for Unicode 16.0.0
 * See https://github.com/ridiculousfish/widecharwidth/
 *
```

```text
// terminfo-0.9.0:Cargo.toml:26-44
license = "WTFPL"
repository = "https://github.com/meh/rust-terminfo"

[dependencies.fnv]
version = "1.0"

[dependencies.nom]
version = "7"
features = ["std"]
default-features = false

[dependencies.phf]
version = "0.11"

[build-dependencies.phf_codegen]
version = "0.11"
```

- Findings:
  - The candidate crates `term/` and `termwiz/` and their in-repository path crates have no `build.rs` in the clone;
    a repository search for `build.rs` files found only `wezterm-mux-server`,
    `deps/cairo`,
    `deps/fontconfig`,
    `deps/harfbuzz`,
    `wezterm-gui`,
    `deps/freetype`,
    `wezterm-toast-notification`,
    `wezterm`,
    `window`,
    and `wezterm-version` build scripts,
    none on the `wezterm-term` dependency path.
  - `terminfo` `0.9.0` has a build script that writes a `names.rs` file into `OUT_DIR`
    using `phf_codegen` from constant name tables
    (`terminfo-0.9.0:Cargo.toml:12-44`,
    `terminfo-0.9.0:build.rs:1-14`);
    the inspected build script performs file writes to `OUT_DIR` and no native compiler or network call.
  - `term/src/terminalstate/mod.rs` includes a compiled terminfo binary,
    `termwiz/data/w/wezterm`,
    generated by `tic` from `termwiz/data/wezterm.terminfo` through `ci/regen-binary-terminfo.sh`;
    the `termwiz` workflow checks that file is up to date
    (`wezterm-e832d45d:.github/workflows/termwiz.yml:29-53`).
  - `wezterm-char-props/src/widechar_width.rs` is generated from the widecharwidth project's Unicode data
    and records its generator and source data hashes in its header
    (`wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1-24`);
    it is committed source in the candidate tree,
    not a downloaded binary.
  - No prebuilt executable or Wasm artifact is downloaded by the candidate crates;
    the build is Rust source compilation plus the `terminfo` codegen build script.
- Counterevidence and corroboration:
  the full set of crates.io build scripts in the transitive dependency tree was not enumerated;
  `terminfo` `0.9.0` was inspected because it is a direct dependency with a manifest `build` field,
  and the remaining transitive crates are recorded as an execution-manifest limit.
- Outcome:
  pass on generated-artifact and workspace source mapping;
  recorded limits:
  transitive crates.io build scripts were not all inspected,
  and generated terminfo and Unicode tables are source-mapped but not regenerated by this task.

### Build provenance

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  direct dependency `terminfo` `0.9.0`;
  git dependency `finl_unicode` `1.3.0` at commit `a1892f26245529f2ef3877a9ebd610c96cec07a6`.
- Claim and decision relevance:
  build provenance must be known before a later execution and must map the code that would compile to its source.
- Base gate and status:
  screening hard gate,
  build provenance unknown;
  pass on the upstream commit and manifests,
  with the transitive build-script and unpublished-crate limits recorded.
- Primary source:
  `wezterm-e832d45d:term/Cargo.toml:15-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:12-56`,
  `wezterm-e832d45d:Cargo.toml:91-105`,
  `wezterm-e832d45d:Cargo.toml:214-260`,
  `wezterm-e832d45d:Cargo.lock:1796-1798`,
  `wezterm-e832d45d:Cargo.lock:5967-5968`,
  `wezterm-e832d45d:Cargo.lock:7334-7335`,
  and `crates-io-termwiz-0.23.3:Cargo.toml:12-34`.
- Findings:
  - The working tree is pinned at Git commit `e832d45d26b047f17f607a567294bc98e1cbcf2e` with committed `Cargo.lock`;
    the lock records `termwiz` version `0.24.0`,
    `wezterm-term` version `0.1.0`,
    and `finl_unicode` as a git source at
    `https://github.com/wez/finl_unicode.git?branch=no_std#a1892f26245529f2ef3877a9ebd610c96cec07a6`
    (`wezterm-e832d45d:Cargo.lock:1796-1798`).
  - Workspace path crates on the path are declared in the same repository
    (`wezterm-e832d45d:Cargo.toml:218`,
    `wezterm-e832d45d:Cargo.toml:260`,
    `wezterm-e832d45d:termwiz/Cargo.toml:39-47`,
    `wezterm-e832d45d:term/Cargo.toml:34-38`).
  - The published `termwiz` `0.23.3` crate is a separate build identity with its own normalized `Cargo.toml`,
    checksum `4676b37242ccbd1aabf56edb093a4827dc49086c0ffd764a5705899e0f35f8f7`,
    and tag commit `4bf28e253c0167102f07bfc7e7199c13eed98012`;
    it is not the repository HEAD build.
  - `wezterm-term` version `0.1.0` is not published on crates.io,
    so a consumer build must resolve it from a git revision and take the workspace path crates with it.
- Counterevidence and corroboration:
  the repository has `Cargo.lock`,
  tag records,
  and CI workflows that build the same commit;
  no release changelog entry names `wezterm-term`,
  and the `termwiz` changelog's newest entry is `termwiz-0.23.3` dated 2025-03-20
  (`wezterm-e832d45d:termwiz/CHANGELOG.md:1-11`).
- Outcome:
  pass on upstream commit and manifest provenance;
  recorded limits:
  the exact git pin for a later consumer is not chosen by this task,
  and the published `termwiz` differs from HEAD.

### Security boundary

- Candidate and version:
  `wezterm-term` `0.1.0` with `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the candidate runs in tests as a development dependency,
  parses untrusted shell and program output,
  and is not shipped inside the prompt program.
- Base gate and status:
  screening hard gate,
  security boundary required by the use cannot be established;
  pass for the test-process boundary with recorded parser and image limits.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:1-35`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:444-530`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:601-604`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:721-730`,
  `wezterm-e832d45d:term/src/config.rs:248-266`,
  `wezterm-e832d45d:termwiz/Cargo.toml:49-56`,
  and `wezterm-e832d45d:termwiz/src/lib.rs:43-68`.
- Findings:
  - The parser path in `term/src` contains no process spawn,
    no network client,
    and no filesystem access;
    a source search for `Command::new`,
    `std::process`,
    `std::fs`,
    `TcpStream`,
    and HTTP clients in `term/src` and `termwiz/src` found only
    `std::fs::OpenOptions` in `termwiz`'s terminal device modules
    (`termwiz/src/terminal/unix.rs:9`,
    `termwiz/src/terminal/windows.rs:8`) and `std::time::Instant` in `term/src/input.rs:7`,
    not on the `Terminal::advance_bytes` screen path.
  - The candidate writes answerback responses and clipboard requests only to caller-supplied `writer`,
    `Clipboard`,
    `AlertHandler`,
    `DeviceControlHandler`,
    and `DownloadHandler` handles;
    the caller chooses whether any of those has side effects.
    `TerminalState::new` wraps `writer` in a `BufWriter<ThreadedWriter>` that sends bytes to a background thread
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:444-530`).
  - The candidate compiles image,
    Kitty graphics,
    and tmux extension code through features
    (`wezterm-e832d45d:term/Cargo.toml:36-46`,
    `wezterm-e832d45d:termwiz/Cargo.toml:49-56`),
    including decoding and memory-mapping paths;
    those paths are Rust source but were not fully audited,
    and no fuzzing evidence was found in the candidate paths.
  - No credentials are read by the candidate,
    and its direct test dependency role keeps its privileges inside the test process.
- Counterevidence and corroboration:
  the test runner itself controls the shell output and the supplied writer;
  an untrusted escape stream can still exercise complex parser and image code,
  so the boundary is memory-safe Rust code and no process or network capability,
  not sandbox isolation.
- Outcome:
  pass for a test-only dependency in the test process,
  with recorded limits:
  image and graphics parsers not fully audited,
  no fuzzing harness found.

### Reproducible validation path

- Candidate and version:
  `wezterm-term` `0.1.0` with `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  there must be an inspectable path to reproduce test and build validation later.
- Base gate and status:
  screening hard gate,
  reproducible validation has no inspectable path;
  pass on the existence of inspectable tests,
  CI,
  and build configuration;
  no build or test was run by this task.
- Primary source:
  `wezterm-e832d45d:term/src/test/mod.rs:1-16`,
  `wezterm-e832d45d:.github/workflows/termwiz.yml:55-76`,
  `wezterm-e832d45d:.github/workflows/gen_windows.yml:19-99`,
  `wezterm-e832d45d:ci/generate-workflows.py:613-634`,
  and `wezterm-e832d45d:.github/workflows/fmt.yml:17-30`.
- Findings:
  - `wezterm-term` tests are Rust unit tests under `term/src/test/`,
    and `termwiz` has unit tests under `termwiz/src/`;
    `term/src/test/mod.rs:5-10` declares `c0`,
    `c1`,
    `csi`,
    and `image` test modules,
    with `selection` commented out as ported to the render layer.
  - The `termwiz` workflow builds and runs `cargo build -p termwiz --all-features` and
    `cargo nextest run --no-fail-fast --package termwiz --all-features` on `ubuntu-latest`
    (`wezterm-e832d45d:.github/workflows/termwiz.yml:55-76`).
  - The generated Linux,
    macOS,
    and Windows workflows run `cargo nextest run --all --no-fail-fast`,
    with the Windows job using `windows-2025`,
    `x86_64-pc-windows-msvc`,
    and `cargo nextest run --all --no-fail-fast`
    (`wezterm-e832d45d:ci/generate-workflows.py:613-634`,
    `wezterm-e832d45d:.github/workflows/gen_windows.yml:19-99`).
  - A formatting workflow runs `cargo +nightly fmt --all -- --check`
    (`wezterm-e832d45d:.github/workflows/fmt.yml:17-30`).
  - No `clippy`
    or `cargo deny` job was found in the workflows and `ci` scripts inspected.
- Counterevidence and corroboration:
  the validation path exists in source and CI configuration,
  but this task ran none of those commands;
  whether `cargo nextest run --all` includes `wezterm-term` and `termwiz` as automatic workspace members
  was inferred from path-dependency workspace rules and not verified with `cargo metadata`.
- Outcome:
  pass on an inspectable validation path;
  execution is a separate task and this file stops before it.

### Required platform

- Candidate and version:
  `wezterm-term` `0.1.0` with `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  host Linux `7.3.9-2-cachyos`,
  `x86_64`.
- Claim and decision relevance:
  the plan requires Linux x86-64 for the shell tests
  and Windows x86-64 for PowerShell tests in a Windows guest,
  from `doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:758-781`;
  the tests would be a development dependency of a Rust crate.
- Base gate and status:
  screening hard gate,
  required platform or browser unsupported;
  pass on Linux and Windows source and CI evidence,
  with no build or run performed.
- Primary source:
  `wezterm-e832d45d:term/Cargo.toml:15-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:63-76`,
  `wezterm-e832d45d:term/src/config.rs:110-125`,
  `wezterm-e832d45d:term/src/screen.rs:282-288`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:601-604`,
  `wezterm-e832d45d:.github/workflows/gen_windows.yml:35-99`,
  and `wezterm-e832d45d:.github/workflows/termwiz.yml:55-76`.
- Findings:
  - `wezterm-term` itself has no platform-gated native build;
    `termwiz` declares Unix-only `signal-hook`,
    `termios`,
    and `nix` dependencies and Windows-only `windows-sys` dependencies with console,
    threading,
    input,
    and messaging features
    (`wezterm-e832d45d:termwiz/Cargo.toml:63-76`).
  - `termwiz` has Windows implementations for terminal,
    input,
    and render modules
    (`wezterm-e832d45d:termwiz/src/lib.rs:51-60`),
    and `term/src/config.rs` has a `cfg!(windows)` branch for pasted newline canonicalization
    (`wezterm-e832d45d:term/src/config.rs:110-125`).
  - `wezterm`'s Windows workflow targets `x86_64-pc-windows-msvc`
    on `windows-2025` and runs `cargo nextest run --all --no-fail-fast`
    (`wezterm-e832d45d:.github/workflows/gen_windows.yml:35-99`).
  - The `termwiz` workflow runs only on `ubuntu-latest`
    (`wezterm-e832d45d:.github/workflows/termwiz.yml:55-76`);
    coverage of `wezterm-term` on Windows depends on the workspace-wide test command
    and was not verified by a run.
- Counterevidence and corroboration:
  the plan calls for PowerShell on Windows to be tested in a Windows guest under `mvm`
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:779-781`);
  this evidence task ran no Windows guest and no test on either platform.
- Outcome:
  pass on source and CI configuration for Linux x86-64 and Windows x86-64;
  Windows and Linux runtime behavior untested.

## Overlays and gates not applicable

- Managed service and SaaS gates:
  not applicable;
  the candidate is local open-source library source with no hosted service.
- Proprietary local technology:
  not applicable;
  the candidate and its path dependencies are inspectable source.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention,
  and geography:
  not applicable;
  the candidate is a test-only screen parser that reads shell output and no credentials.
- Multi-platform and browser baseline:
  the multi-platform overlay is active for Linux x86-64 and Windows x86-64,
  and is recorded in section "Required platform";
  browser baseline is not applicable.
- Incumbent dependency replacement:
  not applicable;
  this is a new capability choice for a test library and an existing `before-enter` dependency is not being removed.
- Human-auditability overlay:
  not applicable to a test-only development dependency that never runs inside the shipped prompt program;
  its parser boundary is recorded in section "Security boundary".
- Native,
  Wasm,
  and prebuilt overlay:
  active for generated tables,
  compiled terminfo data,
  and build scripts,
  and recorded in section "Native and prebuilt provenance".
- NDA-only evidence:
  not used;
  upstream source,
  licenses,
  package metadata,
  repository metadata,
  issues,
  and pull requests were read publicly.

## Upstream source and version provenance

- Candidate and version:
  `wezterm-term` at `term/`,
  version `0.1.0`;
  `termwiz` at `termwiz/`,
  version `0.24.0`;
  repository `wezterm/wezterm` clone commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Primary URLs:
  `https://github.com/wezterm/wezterm`,
  `https://crates.io/api/v1/crates/termwiz`,
  `https://crates.io/api/v1/crates/termwiz/0.23.3/download`,
  `https://crates.io/api/v1/crates/wezterm-term`,
  `https://crates.io/api/v1/crates/unicode-width`,
  and `https://crates.io/api/v1/crates/terminfo`.
- Revision records:

```text
# git log -1 in wezterm-e832d45d
e832d45d26b047f17f607a567294bc98e1cbcf2e  2026-12-18T13:19:45+01:00  macos: restore native titlebars for opaque windows (#8240)
```

```text
# tag termwiz-0.23.3, from gh api repos/wezterm/wezterm/tags
4bf28e253c0167102f07bfc7e7199c13eed98012  2025-03-20T14:18:53Z  deps: set workspace pest dep to 2.7
```

```text
# existing repository pin, from package/before-enter/cli/Cargo.toml:91
portable-pty = { git = "https://github.com/wezterm/wezterm", rev = "f78f72f2f18bf459561e3681f016365273d3e281" }
```

- Findings:
  - The clone is at repository HEAD `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
    it declares `termwiz` `0.24.0` and `wezterm-term` `0.1.0`.
  - The published `termwiz` crate's newest version is `0.23.3`,
    created 2025-03-20,
    with tag commit `4bf28e253c0167102f07bfc7e7199c13eed98012`.
    It does not match the repository HEAD in version or source layout.
  - `wezterm-term` has no crates.io release;
    the crates.io API returns "crate `wezterm-term` does not exist".
  - The repository's existing `wezterm` dependency pin `f78f72f2f18bf459561e3681f016365273d3e281` is dated 2025-02-12,
    before the newest published `termwiz` and before HEAD;
    its `term/` and `termwiz/` trees were not cloned by this task.
  - `unicode-width` used for comparison in section "Wide and combining characters against unicode-width" is version `0.2.3`,
    published 2026-10-28,
    with Unicode data version `(18, 0, 0)` at `unicode-width-0.2.3:src/gen/tables.rs:15`.
    This repository's `before-enter` catalog requires `unicode-width = ">=0.2.3"`
    at `package/before-enter/cli/Cargo.toml:100`.
- Counterevidence and corroboration:
  the published `termwiz` crate is a real published sibling of the cloned repository,
  and this repository already pins the same repository for `portable-pty`,
  so provenance is public and traceable;
  the version and publish lag are recorded rather than treated as a match.
- Outcome:
  upstream versions and clone identity recorded;
  published `termwiz` `0.23.3` does not match repository HEAD,
  and `wezterm-term` is source-only in `wezterm`.

## Which part keeps the screen

### termwiz is a support library, wezterm-term is the emulator

- Candidate and version:
  repository commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  published `termwiz` `0.23.3`.
- Claim and decision relevance:
  the task names the `termwiz` crate,
  and the correct subject is the part of `wezterm` that keeps a terminal screen.
- Base gate or overlay:
  targeted source evidence for category fit and hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:termwiz/src/lib.rs:1-68`,
  `wezterm-e832d45d:termwiz/src/terminal/mod.rs:57-74`,
  `crates-io-termwiz-0.23.3:src/lib.rs:49-68`,
  `crates-io-termwiz-0.23.3:src/surface/mod.rs:105-118`,
  `wezterm-e832d45d:term/README.md:3-19`,
  and `wezterm-e832d45d:term/src/terminal.rs:85-174`.
- Source excerpts:

```text
// wezterm-e832d45d:termwiz/src/terminal/mod.rs:57-74
/// `Terminal` abstracts over some basic terminal capabilities.
/// If the `set_raw_mode` or `set_cooked_mode` functions are used in
/// any combination, the implementation is required to restore the
/// terminal mode that was in effect when it was created.
pub trait Terminal {
    /// Raw mode disables input line buffering, allowing data to be
    /// read as the user presses keys, disables local echo, so keys
    /// pressed by the user do not implicitly render to the terminal
    /// output, and disables canonicalization of unix newlines to CRLF.
    fn set_raw_mode(&mut self) -> Result<()>;
    fn set_cooked_mode(&mut self) -> Result<()>;

    /// Enter the alternate screen.  The alternate screen will be left
    /// automatically when the `Terminal` is dropped.
    fn enter_alternate_screen(&mut self) -> Result<()>;
```

```text
// wezterm-e832d45d:term/src/terminal.rs:85-104
pub struct Terminal {
    /// The terminal model/state
    state: TerminalState,
    /// Baseline terminal escape sequence parser
    parser: Parser,
}

impl Deref for Terminal {
    type Target = TerminalState;

    fn deref(&self) -> &TerminalState {
        &self.state
    }
}
```

- Findings:
  - `termwiz` provides a `Surface` screen buffer for rendering,
    a `Terminal` trait for tty devices,
    an escape parser re-export,
    widgets,
    and a line editor,
    but it has no terminal state machine,
    no screen with scrollback,
    and no method that takes shell output bytes and applies them to rows.
  - The published `termwiz` `0.23.3` crate has the same split:
    its `Surface` struct stores width,
    height,
    lines,
    cursor fields,
    and a change log,
    and no `TerminalState` or performer applies escape sequences to it.
  - `wezterm-term` has `Terminal`,
    `TerminalState`,
    `Screen`,
    and `Performer`;
    its README says the crate provides the core of the terminal emulator implementation,
    escape sequence parsing,
    and a screen cell model including scrollback,
    and exposes `advance_bytes` as the input method.
- Counterevidence and corroboration:
  `termwiz` is a path dependency of `wezterm-term`
  (`wezterm-e832d45d:term/Cargo.toml:44-46`),
  and both are in the same repository and both are MIT.
- Outcome:
  source read;
  a test that feeds shell output and reads the screen would use `wezterm-term` at `term/`.
  `termwiz` alone does not keep the screen,
  so targeted source evidence in this file follows `wezterm-term` and names `termwiz` where it is its dependency or published sibling.

## Public API for feeding bytes and reading rows, cursor and scrollback

### Feeding bytes and reading the screen

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the tests must feed a shell session's output bytes and read each row's text,
  the cursor's row and column,
  and scrollback.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminal.rs:128-174`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:510-527`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:709-719`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1067-1081`,
  `wezterm-e832d45d:term/src/screen.rs:11-48`,
  `wezterm-e832d45d:term/src/screen.rs:331-367`,
  `wezterm-e832d45d:term/src/screen.rs:901-990`,
  `wezterm-e832d45d:wezterm-surface/src/line/line.rs:630-642`,
  `wezterm-e832d45d:wezterm-surface/src/line/line.rs:1020-1036`,
  and `wezterm-e832d45d:term/src/test/mod.rs:64-96`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminal.rs:141-174
    /// `writer` is anything that implements `std::io::Write`;
    /// it is used to send input to the connected program; both keyboard
    /// and mouse input is encoded and written to that stream, as
    /// are answerback responses to a number of escape sequences.
    pub fn new(
        size: TerminalSize,
        config: Arc<dyn TerminalConfiguration + Send + Sync>,
        term_program: &str,
        term_version: &str,
        // writing to the writer sends data to input of the pty
        writer: Box<dyn std::io::Write + Send>,
    ) -> Terminal {
        Terminal {
            state: TerminalState::new(size, config, term_program, term_version, writer),
            parser: Parser::new(),
        }
    }

    /// Feed the terminal parser a slice of bytes from the output
    /// of the associated program.
    /// The slice is not required to be a complete sequence of escape
    /// characters; it is valid to feed in chunks of data as they arrive.
    /// The output is parsed and applied to the terminal model.
    pub fn advance_bytes<B: AsRef<[u8]>>(&mut self, bytes: B) {
        self.state.increment_seqno();
        {
            let bytes = bytes.as_ref();

            let mut performer = Performer::new(&mut self.state);

            self.parser.parse(bytes, |action| performer.perform(action));
        }
        self.trigger_unseen_output_notif();
    }
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:709-718
    /// Returns a reference to the active screen (either the primary or
    /// the alternate screen).
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// Returns a mutable reference to the active screen (either the primary or
    /// the alternate screen).
    pub fn screen_mut(&mut self) -> &mut Screen {
        &mut self.screen
    }
```

```text
// wezterm-e832d45d:term/src/screen.rs:335-338
    /// Returns the number of occupied rows of scrollback
    pub fn scrollback_rows(&self) -> usize {
        self.lines.len()
    }
```

```text
// wezterm-e832d45d:wezterm-surface/src/line/line.rs:630-642
    /// Recompose line into the corresponding utf8 string.
    pub fn as_str(&self) -> Cow<'_, str> {
        match &self.cells {
            CellStorage::V(_) => {
                let mut s = String::new();
                for cell in self.visible_cells() {
                    s.push_str(cell.str());
                }
                Cow::Owned(s)
            }
            CellStorage::C(cl) => Cow::Borrowed(&cl.text),
        }
    }
```

- Findings:
  - A test constructs `Terminal::new(TerminalSize { rows, cols, pixel_width, pixel_height, dpi }, config, term_program, term_version, writer)`
    where `config` is `Arc<dyn TerminalConfiguration + Send + Sync>`
    and `writer` is `Box<dyn std::io::Write + Send>`.
    The existing `TestTerm` test helper does exactly this with `Box::new(Vec::new())` as a discard writer
    (`wezterm-e832d45d:term/src/test/mod.rs:64-96`).
    `TerminalConfiguration` requires `color_palette` and provides defaults for `scrollback_size` (`3500`),
    `unicode_version` (`9`),
    and other settings
    (`wezterm-e832d45d:term/src/config.rs:208-211`,
    `wezterm-e832d45d:term/src/config.rs:248-261`).
  - Feed bytes with `term.advance_bytes(bytes)`,
    which accepts any `AsRef<[u8]>`,
    keeps parser state across chunks,
    and has no return value;
    `term.perform_actions(actions)` is also public for pre-parsed actions
    (`wezterm-e832d45d:term/src/terminal.rs:159-185`).
  - `Terminal` implements `Deref<Target = TerminalState>`
    (`wezterm-e832d45d:term/src/terminal.rs:92-104`),
    so the screen is `term.screen()` and the cursor is `term.cursor_pos()`,
    which returns `CursorPosition { x, y, shape, visibility, seqno }`
    with zero-based row and column relative to the visible screen
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1067-1081`).
    `term.get_size()` returns `TerminalSize` for the active screen
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1040-1049`).
  - `Screen::visible_lines()` and `Screen::all_lines()` exist only under `#[cfg(test)]`
    (`wezterm-e832d45d:term/src/screen.rs:349-367`),
    so an external integration test cannot call them.
    The public read paths are:
    `screen.physical_rows` and `screen.physical_cols`,
    `screen.lines_in_phys_range(range)`,
    `screen.with_phys_lines(range, |lines| ...)`,
    `screen.for_each_phys_line(|idx, line| ...)`,
    `screen.lines_in_phys_range` clones `Line` values,
    `screen.phys_row(visible_row)` translates a visible,
    zero-based row to a physical line index,
    and `Line::as_str()` recomposes the row's visible cell text
    (`wezterm-e832d45d:term/src/screen.rs:331-367`,
    `wezterm-e832d45d:term/src/screen.rs:901-990`,
    `wezterm-e832d45d:wezterm-surface/src/line/line.rs:630-642`).
    `Line::visible_cells()` skips the placeholder cell after a wide character and yields
    each visible cell with its index
    (`wezterm-e832d45d:wezterm-surface/src/line/line.rs:1020-1036`).
  - Scrollback is part of the physical `Screen::lines` deque:
    primary screen includes lines above the visible screen,
    alternate screen allows no scrollback
    (`wezterm-e832d45d:term/src/screen.rs:11-48`).
    `Screen::scrollback_rows()` returns `self.lines.len()`,
    which is total occupied lines including the visible rows,
    despite its doc comment saying scrollback rows;
    a test separating scrollback from the visible screen must subtract `physical_rows`
    or use `phys_row(0)` as the index of the first visible row
    (`wezterm-e832d45d:term/src/screen.rs:335-338`,
    `wezterm-e832d45d:term/src/screen.rs:465-470`).
    `Screen::scrollback_or_visible_row` and
    `Screen::scrollback_or_visible_range` address negative offsets into scrollback,
    and `phys_to_stable_row_index` / `stable_row_to_phys` map between physical and stable rows
    (`wezterm-e832d45d:term/src/screen.rs:477-540`).
  - The test helper in the crate reads rows with `visible_lines` and `all_lines`
    and asserts `line.as_str()`
    (`wezterm-e832d45d:term/src/test/mod.rs:206-316`);
    an external test uses the public methods named in the findings for the same data.
  - `TerminalState::new` wraps `writer` in `BufWriter<ThreadedWriter>`
    and spawns a background thread for writes
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:444-527`).
    There is no public `flush` method on `TerminalState`;
    a test that wants to inspect query responses written to `writer` must pass a synchronized writer
    and wait for the background thread,
    while a test that only reads the screen can pass a discard writer as `TestTerm` does.
- Counterevidence and corroboration:
  the public API returns references and copies of lines,
  not a built-in string screen,
  and `visible_lines` is not available to external tests;
  the scrollback row count doc mismatch is a source-read finding that affects how a test counts scrollback.
- Outcome:
  source read;
  the candidate exposes a workable public path to feed bytes and read row text,
  cursor position,
  and scrollback,
  with the external-test API and writer-thread limits recorded.

## Required terminal behaviors

### Cursor save and restore

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the shells and program emit `ESC 7`,
  `ESC 8`,
  `CSI s`,
  and `CSI u`;
  the screen must restore cursor position and related state.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:wezterm-escape-parser/src/esc.rs:64-67`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:632-633`,
  `wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1075-1078`,
  `wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1327-1329`,
  `wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1988-1990`,
  `wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:2178-2185`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2695-2710`,
  and `wezterm-e832d45d:term/src/terminalstate/mod.rs:2726-2776`.
- Source excerpts:

```text
// wezterm-e832d45d:wezterm-escape-parser/src/esc.rs:64-67
    /// DECSC - Save cursor position
    DecSaveCursorPosition = esc!('7'),
    /// DECRC - Restore saved cursor position
    DecRestoreCursorPosition = esc!('8'),
```

```text
// wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1988-1990
                's' => self.decslrm(params),
                't' => self.window(params).map(|p| CSI::Window(Box::new(p))),
                'u' => noparams!(Cursor, RestoreCursor, params),
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:2695-2710
            Cursor::SaveCursor => {
                // The `CSI s` SaveCursor sequence is ambiguous with DECSLRM
                // with default parameters.  To resolve the ambiguity, DECSLRM
                // is recognized if DECLRMM mode is active which we do here
                // where we have the context!
                if self.left_and_right_margin_mode {
                    // https://vt100.net/docs/vt510-rm/DECSLRM.html
                    self.set_left_and_right_margins(
                        OneBased::new(1),
                        OneBased::new(self.screen().physical_cols as u32 + 1),
                    );
                } else {
                    self.dec_save_cursor();
                }
            }
            Cursor::RestoreCursor => self.dec_restore_cursor(),
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:2727-2742
    fn dec_save_cursor(&mut self) {
        let saved = SavedCursor {
            position: self.cursor,
            wrap_next: self.wrap_next,
            pen: self.pen.clone(),
            dec_origin_mode: self.dec_origin_mode,
            g0_charset: self.g0_charset,
            g1_charset: self.g1_charset,
        };
        debug!(
            "saving cursor {:?} is_alt={}",
            saved,
            self.screen.is_alt_screen_active()
        );
        *self.screen.saved_cursor() = Some(saved);
    }
```

- Findings:
  - `ESC 7` and `ESC 8` are parsed as `EscCode::DecSaveCursorPosition`
    and `EscCode::DecRestoreCursorPosition`
    and dispatched to `dec_save_cursor` and `dec_restore_cursor`
    (`wezterm-e832d45d:wezterm-escape-parser/src/esc.rs:64-67`,
    `wezterm-e832d45d:term/src/terminalstate/performer.rs:632-633`).
  - `CSI s` parses through `decslrm` with no parameters to `Cursor::SaveCursor`;
    `CSI u` parses directly to `Cursor::RestoreCursor`
    (`wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1988-1990`,
    `wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:2178-2185`).
  - At execution,
    `CSI s` saves the cursor only when left/right margin mode (`DECLRMM`) is not active;
    when that mode is active it behaves as `DECSLRM` margin setting,
    matching the documented ambiguity in the parser;
    `CSI u` always calls `dec_restore_cursor`
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2695-2710`).
  - `SavedCursor` stores position,
    `wrap_next`,
    pen attributes,
    origin mode,
    and G0/G1 character sets.
    Restore reads the saved value or defaults,
    clears origin mode temporarily to set the absolute position,
    restores position,
    shape,
    `wrap_next`,
    pen,
    origin mode,
    and character sets,
    and clears shift-out and newline mode
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2727-2776`).
  - Saved cursor is per active screen:
    `ScreenOrAlt::saved_cursor` returns primary or alternate saved cursor
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:240-247`).
- Counterevidence and corroboration:
  no explicit unit test in `term/src/test` was found for `ESC 7`,
  `ESC 8`,
  `CSI s`,
  or `CSI u`;
  the behavior is source read from parser and performer,
  and the `CSI s` margin-mode ambiguity is an intentional compatibility behavior.
- Outcome:
  source read;
  all four sequences are supported,
  with `CSI s` context-sensitive in `DECLRMM` mode.

### Relative and absolute cursor moves

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the shells and prompt program move the cursor by relative and absolute CSI sequences,
  and tests read the cursor row and column.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:491-509`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1110-1170`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2531-2666`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:375-445`,
  and `wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1240`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:2587-2619
            Cursor::CharacterAndLinePosition { line, col } | Cursor::Position { line, col } => self
                .set_cursor_pos(
                    &Position::Absolute(i64::from(col.as_zero_based())),
                    &Position::Absolute(i64::from(line.as_zero_based())),
                ),
            Cursor::CharacterAbsolute(col) => self.set_cursor_pos(
                &Position::Absolute(i64::from(col.as_zero_based())),
                &Position::Relative(0),
            ),

            Cursor::CharacterPositionAbsolute(col) => {
                let col = col.as_zero_based() as usize;
                let col = if self.dec_origin_mode {
                    col + self.left_and_right_margins.start
                } else {
                    col
                };
                self.cursor.x = col.min(self.screen().physical_cols - 1);
                self.cursor.seqno = seqno;
                self.wrap_next = false;
            }
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:2531-2585
            Cursor::Right(n) => {
                // https://vt100.net/docs/vt510-rm/CUF.html
                let cols = self.screen().physical_cols;
                let new_x = if self.cursor.x >= self.left_and_right_margins.end {
                    // outside the margin, so allow movement to screen edge
                    (self.cursor.x + n as usize).min(cols - 1)
                } else {
                    // Else constrain to margin
                    (self.cursor.x + n as usize).min(self.left_and_right_margins.end - 1)
                };

                self.cursor.x = new_x;
                self.cursor.seqno = seqno;
                self.wrap_next = false;
            }

            Cursor::Up(n) => {
                // https://vt100.net/docs/vt510-rm/CUU.html

                let candidate = self.cursor.y.saturating_sub(i64::from(n));
                let new_y = if self.cursor.y < self.top_and_bottom_margins.start {
                    // above the top margin, so allow movement to
                    // top of screen
                    candidate
                } else {
                    // Else constrain to top margin
                    if candidate < self.top_and_bottom_margins.start {
                        self.top_and_bottom_margins.start
                    } else {
                        candidate
                    }
                };

                let new_y = new_y.max(0);

                self.cursor.y = new_y;
                self.cursor.seqno = seqno;
                self.wrap_next = false;
            }
```

- Findings:
  - `Performer::csi_dispatch` routes `CSI::Cursor` to `perform_csi_cursor`,
    except `Cursor::Left` which it replays through `ControlCode::Backspace`,
    as xterm does
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:491-504`).
  - Absolute moves include `CUP`/`HVP` (`Cursor::Position` and `Cursor::CharacterAndLinePosition`),
    `CHA` (`CharacterAbsolute` and `CharacterPositionAbsolute`),
    and `VPA` (`LinePositionAbsolute`),
    all routed through `set_cursor_pos` or clamped column assignment
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2587-2619`).
    `set_cursor_pos` handles `Position::Relative` and `Position::Absolute`,
    clamps to screen or margins,
    applies origin mode offsets,
    and clears `wrap_next`
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1110-1170`).
  - Relative moves include `CUF` (`Right`),
    `CUU` (`Up`),
    `CUD` (`Down`),
    `CUB` (`Left` via `Backspace`),
    `CNL` (`NextLine`),
    `CPL` (`PrecedingLine`),
    and the line and column relative variants
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2531-2666`).
    Movement is constrained by top/bottom and left/right margins when inside them,
    and clears `wrap_next` on moves that set position.
  - Control characters also move the cursor:
    carriage return sets column to left margin,
    line feed moves down or scrolls,
    backspace moves left with reverse-wraparound handling,
    and index,
    next-line,
    and reverse-index call the corresponding cursor helpers
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:375-445`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1301`).
  - The test suite has direct cursor-position assertions and tests for `CUP`,
    `HVP`,
    `VPA`,
    `CHA`,
    and backspace/tab behavior
    (`wezterm-e832d45d:term/src/test/csi.rs:215-366`,
    `wezterm-e832d45d:term/src/test/c0.rs:5-50`).
- Counterevidence and corroboration:
  relative and absolute moves depend on margin and origin-mode state set by earlier sequences;
  the source implements those interactions,
  and no runtime test of the sequence list was run here.
- Outcome:
  source read;
  relative and absolute cursor moves are supported.

### Erase to end of line and of screen

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the prompt program and shells emit `CSI K` and `CSI J` erase sequences;
  tests read rows after erasing.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1957-1958`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2233-2264`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2326-2346`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2384-2386`,
  and `wezterm-e832d45d:term/src/screen.rs:438-455`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:2233-2253
    fn erase_in_display(&mut self, erase: EraseInDisplay) {
        let seqno = self.seqno;
        let cy = self.cursor.y;
        let pen = self.pen.clone_sgr_only();
        let rows = self.screen().physical_rows as VisibleRowIndex;
        let col_range = 0..self.screen().physical_cols;
        let row_range = match erase {
            EraseInDisplay::EraseToEndOfDisplay => {
                self.perform_csi_edit(Edit::EraseInLine(EraseInLine::EraseToEndOfLine));
                cy + 1..rows
            }
            EraseInDisplay::EraseToStartOfDisplay => {
                self.perform_csi_edit(Edit::EraseInLine(EraseInLine::EraseToStartOfLine));
                0..cy
            }
            EraseInDisplay::EraseDisplay => 0..rows,
            EraseInDisplay::EraseScrollback => {
                self.screen_mut().erase_scrollback();
                return;
            }
        };
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:2326-2346
            Edit::EraseInLine(erase) => {
                let cx = self.cursor.x;
                let cy = self.cursor.y;
                let pen = self.pen.clone_sgr_only();
                let cols = self.screen().physical_cols;
                let bidi_mode = self.get_bidi_mode();
                let range = match erase {
                    // If wrap_next is true, then cx is effectively 1 column to the right.
                    // It feels wrong to handle this here, but in trying to centralize
                    // the logic for updating the cursor position, it causes regressions
                    // in the test suite.
                    // So this is here for now until a better solution is found.
                    // <https://github.com/wezterm/wezterm/issues/3548>
                    EraseInLine::EraseToEndOfLine => cx + if self.wrap_next { 1 } else { 0 }..cols,
                    EraseInLine::EraseToStartOfLine => 0..cx + 1,
                    EraseInLine::EraseLine => 0..cols,
                };

                self.screen_mut()
                    .clear_line(cy, range, &pen, seqno, bidi_mode);
            }
```

- Findings:
  - The parser maps `CSI K` to `Edit::EraseInLine` and `CSI J` to `Edit::EraseInDisplay`
    (`wezterm-e832d45d:wezterm-escape-parser/src/csi.rs:1957-1958`),
    and `perform_csi_edit` dispatches `EraseInDisplay` to `erase_in_display`
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2384-2386`).
  - `EraseToEndOfDisplay` first erases the cursor line from the cursor to the end,
    then clears all rows below the cursor;
    `EraseToStartOfDisplay` clears the cursor line to its start and rows above;
    `EraseDisplay` clears all visible rows;
    `EraseScrollback` clears scrollback and returns
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2233-2253`).
  - `EraseToEndOfLine` starts at the cursor column plus one when `wrap_next` is true,
    `EraseToStartOfLine` clears from column zero through the cursor,
    and `EraseLine` clears the whole row
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2326-2346`).
    Clearing uses the current pen's SGR-only attributes,
    so background-color erase is reflected in cells
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2329-2345`).
  - Tests cover `CSI J` erase-display,
    background-color erase,
    erase scrollback,
    `CSI K` erase-to-end and erase-to-start
    (`wezterm-e832d45d:term/src/test/csi.rs:368-403`,
    `wezterm-e832d45d:term/src/test/mod.rs:502-540`).
- Counterevidence and corroboration:
  erase behavior is exercised by tests in the crate;
  no external runtime check was performed.
- Outcome:
  source read;
  erase to end of line and erase to end of screen are supported,
  with start and whole-display variants and scrollback erase.

### Line wrap at the right margin and pending wrap

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the prompt can paint at the right margin and then move or erase;
  pending-wrap state must match what a terminal does.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:266-305`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:117-231`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:414-445`,
  and `wezterm-e832d45d:term/src/terminalstate/mod.rs:2332-2340`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/performer.rs:197-231
            let x = self.cursor.x;
            let y = self.cursor.y;
            let width = self.left_and_right_margins.end;

            let pen = self.pen.clone();

            let wrappable = x + print_width >= width;

            if self.insert {
                let margin = self.left_and_right_margins.end;
                let screen = self.screen_mut();
                for _ in x..x + print_width as usize {
                    screen.insert_cell(x, y, margin, seqno);
                }
            }

            // Assign the cell
            log::trace!(
                "print x={} y={} print_width={} width={} cell={} {:?}",
                x,
                y,
                print_width,
                width,
                g,
                self.pen
            );
            self.screen_mut()
                .set_cell_grapheme(x, y, g, print_width, pen, seqno);

            if !wrappable {
                self.cursor.x += print_width;
                self.wrap_next = false;
            } else {
                self.wrap_next = self.dec_auto_wrap;
            }
```

```text
// wezterm-e832d45d:term/src/terminalstate/performer.rs:164-195
            if self.wrap_next {
                // Since we're implicitly moving the cursor to the next
                // line, we need to tag the current position as wrapped
                // so that we can correctly reflow it if the window is
                // resized.
                {
                    let y = self.cursor.y;
                    ...
                    if should_mark_wrapped {
                        screen.line_mut(y).set_last_cell_was_wrapped(true, seqno);
                    }
                }
                self.new_line(true);
            }
```

- Findings:
  - `TerminalState` holds `wrap_next` and `dec_auto_wrap`
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:266-305`).
  - When printing a grapheme,
    `flush_print` computes `wrappable = x + print_width >= width`,
    where `width` is the right margin end.
    If the grapheme does not fill or pass the margin,
    the cursor advances by `print_width` and pending wrap is cleared;
    if it reaches or passes the right margin,
    `wrap_next` is set to `dec_auto_wrap` and the cursor stays at its current column,
    producing the pending-wrap state
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:197-231`).
  - On the next printed grapheme,
    if `wrap_next` is true,
    the current line is marked `last_cell_was_wrapped` for resize reflow and
    `new_line(true)` moves to the first column of the next line,
    or scrolls when at the bottom margin
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:164-195`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1228`).
  - Erase-to-end-of-line accounts for pending wrap by starting at `cx + 1` when `wrap_next` is true
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2332-2340`),
    and cursor movement,
    carriage return,
    and other positioning clear `wrap_next`
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:402-412`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:2531-2666`).
  - Tests exercise normal auto-wrap and no-auto-wrap output
    (`wezterm-e832d45d:term/src/test/mod.rs:502-530`) and resize reflow of wrapped lines
    (`wezterm-e832d45d:term/src/test/mod.rs:935-1100`);
    no test was found asserting the pending-wrap state directly before the next character,
    erase,
    or cursor move.
- Counterevidence and corroboration:
  the pending-wrap behavior is implemented in source and used by erase handling and resize markers;
  direct test absence is recorded in the section:
  `Tests, CI and source quality`.
- Outcome:
  source read;
  line wrap at the right margin and pending-wrap state are supported.

### Scrolling at the bottom row

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  a prompt or command at the bottom row scrolls the screen;
  a test may read the scrolled lines from scrollback.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1240`,
  `wezterm-e832d45d:term/src/screen.rs:640-761`,
  `wezterm-e832d45d:term/src/config.rs:208-211`,
  and `wezterm-e832d45d:term/src/test/mod.rs:1102-1312`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1228
    fn new_line(&mut self, move_to_first_column: bool) {
        let x = if move_to_first_column {
            self.left_and_right_margins.start
        } else {
            self.cursor.x
        };
        let y = self.cursor.y;
        let y = if y == self.top_and_bottom_margins.end - 1 {
            self.scroll_up(1);
            y
        } else {
            y + 1
        };
        self.set_cursor_pos(&Position::Absolute(x as i64), &Position::Absolute(y as i64));
    }
```

```text
// wezterm-e832d45d:term/src/screen.rs:644-657
    /// If the top of the region is the top of the visible display, rather than
    /// removing the lines we let them go into the scrollback.
    pub fn scroll_up(
        &mut self,
        scroll_region: &Range<VisibleRowIndex>,
        num_rows: usize,
        seqno: SequenceNo,
        blank_attr: CellAttributes,
        bidi_mode: BidiMode,
    ) {
        let phys_scroll = self.phys_range(scroll_region);
        let num_rows = num_rows.min(phys_scroll.end - phys_scroll.start);
        let scrollback_ok = scroll_region.start == 0 && self.allow_scrollback;
        let insert_at_end = scroll_region.end as usize == self.physical_rows;
```

- Findings:
  - `new_line` checks whether the cursor is at the bottom margin end;
    if so it calls `scroll_up(1)` and keeps the row,
    otherwise it increments the row
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1214-1228`).
    `c1_index` does the same for index movement
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1232-1240`).
  - `Screen::scroll_up` computes `scrollback_ok` as `scroll_region.start == 0 && self.allow_scrollback`;
    the primary screen has `allow_scrollback = true` and the alternate screen has it false
    (`wezterm-e832d45d:term/src/screen.rs:11-56`,
    `wezterm-e832d45d:term/src/screen.rs:644-657`).
    Lines scrolled off the top of a primary screen remain in the deque;
    when the total lines reach `physical_rows + config.scrollback_size()`,
    the oldest are removed and `stable_row_index_offset` advances
    (`wezterm-e832d45d:term/src/screen.rs:675-735`).
    `TerminalConfiguration::scrollback_size` defaults to `3500`
    and a test config can return `0` or another size
    (`wezterm-e832d45d:term/src/config.rs:208-211`,
    `wezterm-e832d45d:term/src/test/mod.rs:44-83`).
  - Scroll regions set by `SetTopAndBottomMargins` and left/right margins bound scrolling;
    `scroll_up` only sends lines to scrollback when the region starts at row zero
    (`wezterm-e832d45d:term/src/screen.rs:644-693`).
  - Tests cover scrolling into scrollback,
    stable row indices,
    scroll margins,
    region scrolling,
    alternate-screen scrolling without scrollback,
    and scrollback capacity truncation
    (`wezterm-e832d45d:term/src/test/mod.rs:1102-1312`).
- Counterevidence and corroboration:
  `scrollback_rows()` returns total lines rather than scrollback-only rows,
  as recorded in the section `Public API for feeding bytes and reading rows, cursor and scrollback`;
  tests in the crate use `all_lines` and stable-row assertions.
- Outcome:
  source read;
  scrolling at the bottom row is supported,
  with scrollback on the primary screen and capacity from configuration.

### Change of window size

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  a change of window size alters rows and columns and must reflow or prune the screen and adjust the cursor.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:972-1040`,
  `wezterm-e832d45d:term/src/screen.rs:101-191`,
  `wezterm-e832d45d:term/src/screen.rs:193-327`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:164-192`,
  and `wezterm-e832d45d:term/src/test/mod.rs:766-1100`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:972-1006
    /// Informs the terminal that the viewport of the window has resized to the
    /// specified dimensions.
    /// We need to resize both the primary and alt screens, adjusting
    /// the cursor positions of both accordingly.
    pub fn resize(&mut self, size: TerminalSize) {
        self.increment_seqno();
        ...
        let (adjusted_cursor_main, adjusted_cursor_alt) = self.screen.resize(
            size,
            cursor_main,
            cursor_alt,
            self.seqno,
            self.enable_conpty_quirks,
        );
```

```text
// wezterm-e832d45d:term/src/screen.rs:226-247
        let (cursor_x, cursor_y) = if physical_cols != self.physical_cols {
            // Check to see if we need to rewrap lines that were
            // wrapped due to reaching the right hand side of the terminal.
            // For each one that we find, we need to join it with its
            // successor and then re-split it.
            // We only do this for the primary, and not for the alternate
            // screen (hence the check for allow_scrollback), to avoid
            // conflicting screen updates with full screen apps.
            if self.allow_scrollback {
                self.rewrap_lines(physical_cols, physical_rows, cursor.x, cursor_phys, seqno)
            } else {
                for line in &mut self.lines {
                    if physical_cols < self.physical_cols {
                        // Do a simple prune of the lines instead
                        line.resize(physical_cols, seqno);
                    } else {
                        // otherwise: invalidate them
                        line.update_last_change_seqno(seqno);
                    }
                }
                (cursor.x, cursor_phys)
            }
        } else {
            (cursor.x, cursor_phys)
        };
```

- Findings:
  - A test changes size by calling `TerminalState::resize(TerminalSize)` through `Terminal`'s deref;
    it increments the sequence number,
    resizes both primary and alternate screens with their cursors,
    resets top/bottom and left/right margins to the new size,
    updates pixel dimensions and dpi,
    resizes tab stops,
    and places adjusted cursors back
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:972-1040`).
  - `Screen::resize` clamps rows and columns to at least one,
    prunes trailing blank rows before reflow,
    rewraps the primary screen when columns change by joining lines marked wrapped and re-splitting them,
    and for the alternate screen prunes or invalidates lines instead
    (`wezterm-e832d45d:term/src/screen.rs:193-327`).
    `rewrap_lines` checks `last_cell_was_wrapped` to join logical lines and tracks the cursor's adjusted row and column
    (`wezterm-e832d45d:term/src/screen.rs:101-191`).
    `flush_print` sets that wrapped marker when implicit wrapping occurs
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:164-192`).
  - A Windows ConPTY quirk mode is available through `enable_conpty_quirks`,
    and `Screen::resize` preserves scrollback and pads rows differently when `is_conpty` is true
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:601-604`,
    `wezterm-e832d45d:term/src/screen.rs:268-316`).
  - Tests cover resize reflow,
    cursor adjustment,
    narrow and wide changes,
    and issue cases for wrapped lines
    (`wezterm-e832d45d:term/src/test/mod.rs:766-1100`).
- Counterevidence and corroboration:
  resize is a direct method on the terminal model,
  not an escape sequence handled by the parser;
  the test must call it when the window or PTY size changes,
  and the candidate does not read window size on its own.
- Outcome:
  source read;
  change of window size is supported through the public `resize` method,
  with primary-screen reflow and alternate-screen pruning.

### Wide and combining characters against unicode-width

- Candidate and version:
  `wezterm-term` `0.1.0` with `wezterm-cell`,
  `wezterm-char-props`,
  and default `TerminalConfiguration` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  comparison crate `unicode-width` `0.2.3`.
- Claim and decision relevance:
  the plan counts prompt layout width with `unicode-width`
  (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:398`)
  and the brief requires the emulator to read wide and combining characters counted as `unicode-width` counts them;
  a screen width disagreement can move cursor columns and rows in tests.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:117-162`,
  `wezterm-e832d45d:wezterm-cell/src/lib.rs:834-887`,
  `wezterm-e832d45d:wezterm-cell/src/lib.rs:945-984`,
  `wezterm-e832d45d:term/src/config.rs:248-261`,
  `wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1-44`,
  `wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:270`,
  `wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1453`,
  `wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1526-1582`,
  `unicode-width-0.2.3:src/lib.rs:51-124`,
  `unicode-width-0.2.3:src/gen/tables.rs:15`,
  `unicode-width-0.2.3:tests/tests.rs:204-217`,
  and `package/before-enter/cli/Cargo.toml:100`.
- Source excerpts:

```text
// wezterm-e832d45d:wezterm-cell/src/lib.rs:945-984
pub fn grapheme_column_width(s: &str, version: Option<&UnicodeVersion>) -> usize {
    let version = version.as_deref().unwrap_or(&LATEST_UNICODE_VERSION);
    ...
    if s.len() == 1 {
        return version.wcwidth(s.as_bytes()[0] as char);
    }

    // Slow path: `s.chars()` will dominate and pull up the minimum
    // runtime to ~20ns
    if version.version >= 14 {
        // Lookup the grapheme to see if the presentation of
        // the grapheme forces the width. We can bypass
        // the WcWidth classification if that is true.
        match Presentation::for_grapheme(s) {
            (_, Some(Presentation::Emoji)) => return 2,
            (_, Some(Presentation::Text)) => return 1,
            (Presentation::Emoji, None) => return 2,
            (Presentation::Text, None) => {}
        }
    }

    // Otherwise, classify and sum up
    let mut width = 0;
    for c in s.chars() {
        width += version.wcwidth(c);
    }

    width.min(2)
}
```

```text
// wezterm-e832d45d:term/src/config.rs:248-261
    /// The default unicode version to assume.
    /// This affects how the width of certain sequences is interpreted.
    /// At the time of writing, we default to 9 even though the current
    /// version of unicode is 14.  14 introduced emoji presentation selectors
    /// that also alter the width of certain sequences, and that is too
    /// new for most deployed applications.
    // Coupled with config/src/lib.rs:default_unicode_version
    fn unicode_version(&self) -> UnicodeVersion {
        UnicodeVersion {
            version: 9,
            ambiguous_are_wide: false,
            cell_widths: None,
        }
    }
```

```text
// unicode-width-0.2.3:src/lib.rs:98-99
//!    3. [`'\u{17D8}'` KHMER SIGN BEYYAL](https://util.unicode.org/UnicodeJsps/character.jsp?a=17D8) has width 3.
//!    4. The following have width 0:
```

```text
// unicode-width-0.2.3:tests/tests.rs:204-210
#[test]
fn test_text_presentation() {
    assert_width!('\u{FE0E}', Some(0), Some(0));
    assert_width!('\u{2648}', Some(2), Some(2));
    assert_width!("\u{2648}\u{FE0E}", 1, 2);
    assert_width!("\u{2648}\u{FE0E}\u{FE0F}", 1, 2);
    assert_width!("\u{2648}\u{FE0F}\u{FE0E}", 2, 2);
```

- Findings:
  - `wezterm-term` buffers printed characters and groups them into grapheme clusters with
    `finl_unicode::grapheme_clusters::Graphemes`,
    then calls `grapheme_column_width(g, Some(&self.unicode_version))`
    for each grapheme
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:117-137`).
    Zero-width graphemes are handled specially:
    white-space graphemes are given width `1`
    and other zero-width graphemes are skipped and not written to a cell
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:137-162`).
  - `grapheme_column_width` uses `UnicodeVersion`,
    which classifies each character through the widecharwidth table in `wezterm-char-props/src/widechar_width.rs`:
    `WcWidth::Unassigned` is forced to width `1`,
    `Ambiguous` is width `2` only when `ambiguous_are_wide` is true,
    version 9 or later uses `width_unicode_9_or_later`,
    and `WidenedIn9` is width `1` in Unicode 8 or earlier and `2` in Unicode 9 or later
    (`wezterm-e832d45d:wezterm-cell/src/lib.rs:834-887`,
    `wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1526-1582`).
    For a multi-character grapheme,
    widths of its characters are summed and capped at `2`,
    and presentation handling runs only when the configured Unicode version is 14 or later
    (`wezterm-e832d45d:wezterm-cell/src/lib.rs:945-984`).
    `TerminalConfiguration::unicode_version` defaults to version `9` with `ambiguous_are_wide: false`
    (`wezterm-e832d45d:term/src/config.rs:248-261`).
  - The widecharwidth table header declares Unicode `16.0.0`
    (`wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1-18`),
    while `unicode-width` `0.2.3` reports Unicode data version `(18, 0, 0)`
    (`unicode-width-0.2.3:src/gen/tables.rs:15`).
  - Concrete source-visible differences from `unicode-width` `0.2.3`:
    - `unicode-width` gives U+17D8 KHMER SIGN BEYYAL width `3`
      (`unicode-width-0.2.3:src/lib.rs:98`),
      while `wezterm-term` caps every grapheme at `2`,
      and the widecharwidth table classifies U+17D8 as `WcWidth::One`,
      so the candidate's width is at most `1` (and definitely not `3`)
      (`wezterm-e832d45d:wezterm-cell/src/lib.rs:977-983`).
    - `unicode-width` gives the text-presentation sequence `"\u{2648}\u{FE0E}"` width `1` in its non-CJK default
      (`unicode-width-0.2.3:tests/tests.rs:204-210`);
      in the candidate's table U+2648 is in `WIDENED_TABLE`
      (`wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:1453`) so it is width `2` for version 9,
      U+FE0E is in `COMBINING_TABLE`
      (`wezterm-e832d45d:wezterm-char-props/src/widechar_width.rs:270`) so it is width `0`,
      and the candidate's default version 9 skips the version-14 presentation branch,
      giving the sequence width `2`.
    - `unicode-width` has string-level rules for emoji ZWJ sequences,
      emoji modifier sequences,
      presentation sequences,
      Kirat Rai,
      and script-specific ligatures
      (`unicode-width-0.2.3:src/lib.rs:51-124`);
      the candidate sums character widths within a grapheme and does not implement those ligature rules.
    - Standalone zero-width non-whitespace graphemes are elided by the candidate rather than stored as width-zero text
      (`wezterm-e832d45d:term/src/terminalstate/performer.rs:137-162`),
      while `unicode-width` reports width `0` for combining and default-ignorable characters
      (`unicode-width-0.2.3:src/lib.rs:99-114`).
  - Cases checked from source that agree in the common shell cases:
    CJK U+4E2D is double-width `2` in the candidate table,
    combining U+0301 is width `0` when grouped with a base character,
    U+1F44B with U+1F3FF sums to the cap `2` for the emoji modifier sequence,
    and U+3000 is double-width `2`.
    The candidate's test `issue_1161` asserts U+3000 occupies a double-width cell,
    `test_emoji_with_modifier` asserts the waving-hand modifier stays one grapheme,
    and `test_1573` asserts combining Hangul jamo stays one grapheme
    (`wezterm-e832d45d:term/src/test/mod.rs:487-500`,
    `wezterm-e832d45d:term/src/test/mod.rs:1168-1203`).
  - This repository's layout uses `unicode-width` `>=0.2.3` at `package/before-enter/cli/Cargo.toml:100`,
    and the plan's layout section says width is counted with the `unicode-width` crate
    (`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md:398`).
    The candidate does not call `unicode-width` for screen cell widths.
- Counterevidence and corroboration:
  the candidate supports wide and combining graphemes in its cell model,
  and common CJK and base-plus-combining cases agree with `unicode-width`;
  the divergences for U+17D8,
  text-presentation sequences,
  table version,
  and string-level ligatures are proven from source and `unicode-width`'s own tests and docs,
  not from a run of either library.
- Outcome:
  source read;
  wide and combining characters are supported in the screen model,
  but the requirement for exact `unicode-width` parity is not met by default for every character;
  this divergence is recorded as a hard-constraint limit and not resolved by this file.

### Bracketed paste and queries shells send

- Candidate and version:
  `wezterm-term` `0.1.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  shells enable bracketed paste and send terminal queries such as device attributes,
  status reports,
  cursor position,
  mode queries,
  window size,
  and termcap queries;
  the emulator must answer or ignore them without corrupting the screen.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:942-970`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1787-1795`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1376-1462`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:1524-1554`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2149-2211`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:2672-2694`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:473-479`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:577-581`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:733-737`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs:776-792`,
  and `wezterm-e832d45d:term/src/terminalstate/mod.rs:1311-1373`.
- Source excerpts:

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:1787-1795
            Mode::SetDecPrivateMode(DecPrivateMode::Code(DecPrivateModeCode::BracketedPaste)) => {
                self.bracketed_paste = true;
            }
            Mode::ResetDecPrivateMode(DecPrivateMode::Code(DecPrivateModeCode::BracketedPaste)) => {
                self.bracketed_paste = false;
            }
            Mode::QueryDecPrivateMode(DecPrivateMode::Code(DecPrivateModeCode::BracketedPaste)) => {
                self.decqrm_response(mode, true, self.bracketed_paste);
            }
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:1411-1422
            Device::RequestPrimaryDeviceAttributes => {
                let mut ident = "\x1b[?65".to_string(); // Vt500
                ident.push_str(";4"); // Sixel graphics
                ident.push_str(";6"); // Selective erase
                ident.push_str(";18"); // windowing extensions
                ident.push_str(";22"); // ANSI color, vt525
                ident.push_str(";52"); // Clipboard access
                ident.push('c');

                self.writer.write(ident.as_bytes()).ok();
                self.writer.flush().ok();
            }
```

```text
// wezterm-e832d45d:term/src/terminalstate/mod.rs:1524-1554
    fn decqrm_response(&mut self, mode: Mode, mut recognized: bool, enabled: bool) {
        let (is_dec, number) = match &mode {
            ...
        };
        let prefix = if is_dec { "?" } else { "" };
        let status = if recognized {
            if enabled { 1 } else { 2 }
        } else {
            0
        };
        write!(self.writer, "\x1b[{}{};{}$y", prefix, number, status).ok();
        self.writer.flush().ok();
    }
```

- Findings:
  - Bracketed paste mode is set,
    reset,
    and queried through DEC private mode `2004` handling;
    the query produces a DECRQM response through `decqrm_response`
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1787-1795`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:1524-1554`).
    `TerminalState::send_paste` wraps pasted text in `\x1b[200~` and `\x1b[201~` when bracketed paste is enabled,
    removes embedded bracketed paste markers from the text,
    and writes to `writer`;
    it is the program-to-shell paste path,
    not the shell-output-to-screen path
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:942-970`).
  - Shell queries answered on `writer` include:
    primary device attributes `CSI c`
    (`\x1b[?65;4;6;18;22;52c`),
    secondary device attributes `CSI > c` (`\x1b[>1;277;0c`),
    tertiary device attributes,
    terminal name and version,
    terminal parameters,
    status report `DSR 5n` (`\x1b[0n`),
    active position report `DSR 6n`,
    DEC mode query `DECRQM`,
    window text-area size in cells and pixels,
    cell size in pixels,
    window title report,
    checksum rectangular area,
    and `XTGETTCAP` termcap queries
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1411-1462`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:2672-2694`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:2149-2211`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:1311-1373`).
  - Color queries and ENQ answerback also write configured responses to `writer`
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:473-479`,
    `wezterm-e832d45d:term/src/terminalstate/performer.rs:946-1013`);
    `OperatingSystemCommand::QuerySelection` is ignored with an empty arm
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:788-792`).
  - Unknown or unhandled sequences do not change the screen:
    unknown CSI,
    ESC,
    control codes,
    and OSC sequences are logged only when `log_unknown_escape_sequences()` is enabled
    and otherwise ignored
    (`wezterm-e832d45d:term/src/terminalstate/performer.rs:577-581`,
    `wezterm-e832d45d:term/src/terminalstate/performer.rs:733-737`,
    `wezterm-e832d45d:term/src/terminalstate/performer.rs:776-785`,
    `wezterm-e832d45d:term/src/terminalstate/performer.rs:483-487`).
    The query paths write to `writer` and do not assign cells or move the cursor.
  - Because `writer` is a caller-supplied `Box<dyn Write + Send>`
    wrapped in `BufWriter<ThreadedWriter>` with a background thread
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:444-527`),
    a test that ignores responses can pass `Box::new(Vec::new())`,
    as `TestTerm` does
    (`wezterm-e832d45d:term/src/test/mod.rs:71-83`),
    and a test that asserts responses must supply a synchronized writer and wait for the thread;
    there is no public `flush` on `TerminalState`.
- Counterevidence and corroboration:
  query responses are produced asynchronously relative to `advance_bytes`;
  the source shows state changes are confined to the bracketed paste flag and mode state,
  not screen cells;
  no unit test was found in `term/src/test` for bracketed paste mode,
  device attributes,
  status reports,
  or mode queries.
- Outcome:
  source read;
  bracketed paste mode and the inspected shell queries are handled,
  with unknown sequences ignored or logged and responses sent to the caller-provided writer
  without drawing on the screen.

## Tests, CI and source quality

### Tests and fuzzing evidence

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  tests and CI must show an inspectable path and reveal coverage gaps that affect screen reading.
- Base gate or overlay:
  screening hard gate for reproducible validation path;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/test/mod.rs:1-316`,
  `wezterm-e832d45d:term/src/test/c0.rs`,
  `wezterm-e832d45d:term/src/test/c1.rs`,
  `wezterm-e832d45d:term/src/test/csi.rs`,
  `wezterm-e832d45d:term/src/test/image.rs`,
  `wezterm-e832d45d:termwiz/src/input.rs:1481-1963`,
  `wezterm-e832d45d:.github/workflows/termwiz.yml:55-76`,
  and `wezterm-e832d45d:.github/workflows/gen_windows.yml:19-99`.
- Findings:
  - `term/src/test/` contains unit tests for C0,
    C1,
    CSI,
    and image behavior,
    using a `TestTerm` helper with `Terminal::new`,
    `advance_bytes`,
    `cursor_pos`,
    `visible_lines`,
    and `all_lines`.
    The test helper uses `Box::new(Vec::new())` as its writer
    (`wezterm-e832d45d:term/src/test/mod.rs:64-96`).
  - Tests cover basic output and auto-wrap,
    C0 cursor and tab controls,
    C1 index,
    next-line,
    tab stops,
    reverse index,
    CSI cursor position and viewport/vpa/cha/cup/hvp,
    erase display and line,
    insert/delete character and line,
    resize reflow,
    scroll up,
    scroll margins,
    region scroll,
    alternate-screen region scroll,
    scrollback limit,
    wide ideographic space,
    emoji modifier,
    and combining Hangul jamo
    (`wezterm-e832d45d:term/src/test/mod.rs:487-1312`,
    `wezterm-e832d45d:term/src/test/c0.rs:1-50`,
    `wezterm-e832d45d:term/src/test/c1.rs:1-78`,
    `wezterm-e832d45d:term/src/test/csi.rs:215-403`).
  - The test module comment at `term/src/test/mod.rs:10`
    disables `selection` tests with the note `FIXME: port to render layer`,
    so that test file is not compiled by `mod` declarations.
  - No test in `term/src/test` was found for `ESC 7`,
    `ESC 8`,
    `CSI s`,
    `CSI u`,
    bracketed paste mode,
    device attributes,
    status reports,
    mode queries,
    or a direct pending-wrap state assertion.
    The presence of those behaviors rests on source read,
    not test evidence.
  - `termwiz` has unit tests for input and bracketed paste parsing,
    capabilities,
    keymap,
    widgets,
    and terminfo rendering
    (`wezterm-e832d45d:termwiz/src/input.rs:1481-1963`,
    `wezterm-e832d45d:termwiz/src/caps/probed.rs:47-48`,
    `wezterm-e832d45d:termwiz/src/render/terminfo.rs:923-1309`),
    but these are termwiz tests,
    not `wezterm-term` screen tests.
  - A search for `fuzz`,
    `proptest`,
    and `mutat` across `term`,
    `termwiz`,
    `wezterm-cell`,
    `wezterm-char-props`,
    `wezterm-surface`,
    `wezterm-escape-parser`,
    `vtparse`,
    `.github`,
    and `ci` found no fuzzing,
    property-testing,
    or mutation harness for the candidate.
    A `cargo deny` configuration exists at `wezterm-e832d45d:deny.toml`,
    but no workflow or `ci` script running `cargo deny` was found in the inspected files.
  - No coverage configuration or coverage report was found in the inspected workflows.
- Counterevidence and corroboration:
  `wezterm` has a dedicated `termwiz` CI workflow and workspace-wide `cargo nextest run --all` jobs;
  the absence of fuzzing and several sequence tests is recorded inline as a coverage gap,
  not as proof that the untested code is wrong.
- Outcome:
  source read;
  the validation path exists and has useful unit tests,
  but the specific sequences and query paths recorded here lack targeted tests,
  and no fuzzing or mutation harness was found.

### Source quality

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the candidate is test-only,
  but its parser and state machine determine whether test screens are trustworthy.
- Base gate or overlay:
  targeted source evidence for source quality;
  source read.
- Primary source:
  `wezterm-e832d45d:term/src/terminalstate/mod.rs`,
  `wezterm-e832d45d:term/src/terminalstate/performer.rs`,
  `wezterm-e832d45d:term/src/screen.rs`,
  `wezterm-e832d45d:term/src/test/mod.rs:1-16`,
  `wezterm-e832d45d:.github/workflows/fmt.yml:17-30`,
  `wezterm-e832d45d:termwiz/src/lib.rs`,
  and `wezterm-e832d45d:termwiz/Cargo.toml:1-76`.
- Findings:
  - The candidate is substantial Rust code:
    `term/src/terminalstate/mod.rs` is 2973 lines,
    `term/src/terminalstate/performer.rs` is 1113 lines,
    and `term/src/screen.rs` is 1156 lines.
    Module boundaries are clear:
    terminal state,
    performer,
    screen,
    config,
    escape parser,
    and surface,
    but the terminal state file is large.
  - The workspace manifests have no `[lints]` or `[workspace.lints]` table;
    formatting is checked by `cargo +nightly fmt --all -- --check`
    (`wezterm-e832d45d:.github/workflows/fmt.yml:17-30`),
    and no clippy workflow was found.
  - `termwiz` and `wezterm-term` mostly return `Result` from public helpers,
    while many response writes in the terminal performer use `.ok()` and discard write errors
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:1420-1421`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:1552-1553`,
    `wezterm-e832d45d:term/src/terminalstate/performer.rs:476-477`).
    Screen-reading callers get no error from `advance_bytes`,
    which returns unit.
  - There are explicit unreachable branches and assertions in parser and cursor dispatch,
    such as `Cursor::Left` unreachable in `perform_csi_cursor`
    because `Performer::csi_dispatch` rewrites it,
    and `unreachable!` in mode-response helpers
    (`wezterm-e832d45d:term/src/terminalstate/mod.rs:2526-2529`,
    `wezterm-e832d45d:term/src/terminalstate/mod.rs:1536`).
  - Generated-code boundaries are marked:
    `wezterm-char-props/src/widechar_width.rs` has a generated header,
    `termwiz/src/render/terminfo.rs` and `termwiz/src/input.rs` include test modules,
    and `termwiz/data/w/wezterm` is compiled terminfo checked in CI.
  - `term/src/test/selection.rs` is present but disabled from module compilation by
    `wezterm-e832d45d:term/src/test/mod.rs:10`.
- Counterevidence and corroboration:
  the source is mature emulator code with tests and clear state separation;
  the large modules and discarded writer errors are quality observations,
  not hard failures for a test-only dependency.
- Outcome:
  source read;
  source quality is adequate for the inspected purpose with the module-size,
  error-propagation,
  disabled-test,
  and missing-clippy observations recorded.

## Dependency surface and build additions

- Candidate and version:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  existing dependency comparison with `portable-pty` from the same repository.
- Claim and decision relevance:
  adding the candidate to `package/async-prompt/cli` as a development dependency must be judged by what it adds to the build and audit surface.
- Base gate or overlay:
  screening hard gate for license and dependency surface;
  source read.
- Primary source:
  `wezterm-e832d45d:term/Cargo.toml:1-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:1-76`,
  `wezterm-e832d45d:Cargo.toml:1-25`,
  `wezterm-e832d45d:Cargo.toml:91-105`,
  `wezterm-e832d45d:Cargo.toml:216-260`,
  `wezterm-e832d45d:Cargo.lock:5967-6035`,
  `wezterm-e832d45d:Cargo.lock:7334-7380`,
  `crates-io-termwiz-0.23.3:Cargo.toml:114-250`,
  and `package/before-enter/cli/Cargo.toml:60-100`.
- Source excerpts:

```text
// wezterm-e832d45d:term/Cargo.toml:15-46
[dependencies]
anyhow.workspace = true
bitflags.workspace = true
csscolorparser.workspace = true
downcast-rs.workspace = true
finl_unicode.workspace = true
hex.workspace = true
humansize.workspace = true
image.workspace = true
lazy_static.workspace = true
log.workspace = true
lru.workspace = true
miniz_oxide.workspace = true
num-traits.workspace = true
ordered-float.workspace = true
serde = {workspace=true, features = ["rc"]}
terminfo.workspace = true
unicode-normalization.workspace = true
url.workspace = true
wezterm-bidi.workspace = true
wezterm-dynamic = {workspace = true, features=["std"]}
wezterm-cell = {workspace = true, features=["std", "use_image"]}
wezterm-escape-parser = {workspace = true, features=["std", "use_image"]}
wezterm-surface = {workspace = true, features=["std", "appdata", "use_image"]}

[dev-dependencies]
env_logger.workspace = true
k9.workspace = true

[dependencies.termwiz]
workspace = true
features = ["use_image"]
```

```text
// wezterm-e832d45d:termwiz/Cargo.toml:49-56
[features]
default = ["image", "tmux_cc"]
widgets = ["cassowary", "fnv"]
use_serde = ["serde", "wezterm-color-types/use_serde", "wezterm-blob-leases/serde", "bitflags/serde", "wezterm-input-types/serde", "wezterm-escape-parser/use_serde", "wezterm-cell/use_serde", "wezterm-surface/use_serde"]
use_image = ["image", "dep:image", "wezterm-escape-parser/use_image", "wezterm-escape-parser/kitty-shm", "wezterm-cell/use_image", "wezterm-surface/use_image"]
image = ["sha2", "wezterm-blob-leases", "wezterm-escape-parser/image"]
tmux_cc = ["pest", "pest_derive", "wezterm-escape-parser/tmux_cc"]
docs = ["widgets", "use_serde", "image", "tmux_cc"]
```

- Findings:
  - Direct dependencies of `wezterm-term` are the workspace path crates `wezterm-bidi`,
    `wezterm-dynamic`,
    `wezterm-cell`,
    `wezterm-escape-parser`,
    `wezterm-surface`,
    and `termwiz`,
    plus crates.io crates `anyhow`,
    `bitflags`,
    `csscolorparser`,
    `downcast-rs`,
    `finl_unicode` (git branch `no_std`),
    `hex`,
    `humansize`,
    `image`,
    `lazy_static`,
    `log`,
    `lru`,
    `miniz_oxide`,
    `num-traits`,
    `ordered-float`,
    `serde`,
    `terminfo`,
    `unicode-normalization`,
    and `url`
    (`wezterm-e832d45d:term/Cargo.toml:15-38`,
    `wezterm-e832d45d:Cargo.lock:7334-7380`).
    Dev dependencies are `env_logger` and `k9`
    (`wezterm-e832d45d:term/Cargo.toml:40-42`).
  - `termwiz` adds its own dependency set,
    including `fancy-regex`,
    `filedescriptor`,
    `fixedbitset`,
    `libc`,
    `memmem`,
    `num-derive`,
    `phf`,
    `siphasher`,
    `thiserror`,
    `ucd-trie`,
    `unicode-segmentation`,
    `vtparse`,
    `wezterm-char-props`,
    `wezterm-color-types`,
    `wezterm-input-types`,
    and target-specific `signal-hook`,
    `termios`,
    `nix` on Unix,
    and `windows-sys` on Windows.
    Its default features enable `image` and `tmux_cc`,
    adding `sha2`,
    `wezterm-blob-leases`,
    `pest`,
    and `pest_derive`
    (`wezterm-e832d45d:termwiz/Cargo.toml:12-56`,
    `wezterm-e832d45d:Cargo.lock:5967-6035`).
    `wezterm-term` enables `use_image` on `termwiz` and the cell/surface/escape crates,
    so image and Kitty graphics paths are compiled in
    (`wezterm-e832d45d:term/Cargo.toml:36-46`).
  - `finl_unicode` is fetched from `https://github.com/wez/finl_unicode.git`
    at branch `no_std` and lock commit `a1892f26245529f2ef3877a9ebd610c96cec07a6`
    (`wezterm-e832d45d:Cargo.toml:96`,
    `wezterm-e832d45d:Cargo.lock:1796-1798`),
    so the build needs an extra git fetch source besides crates.io.
    The workspace also contains a same-author family of `wezterm-*` crates,
    and `termwiz` is the published sibling;
    these extend the audit surface.
  - The repository already takes `portable-pty` from the same `wezterm` repository at
    `f78f72f2f18bf459561e3681f016365273d3e281`
    (`package/before-enter/cli/Cargo.toml:91`),
    which is from the same author and repository but does not remove the need to audit the
    `wezterm-term` path crates and dependencies.
  - The published `termwiz` `0.23.3` tarball has a different dependency set from repository HEAD:
    it includes `base64`,
    `hex`,
    `lazy_static`,
    `vtparse` `0.6.2`,
    and `winapi` `0.3.9` in its normalized manifest,
    and it bundles its own cell and surface modules
    (`crates-io-termwiz-0.23.3:Cargo.toml:114-250`,
    `crates-io-termwiz-0.23.3:src/lib.rs:43-68`).
    A consumer using published `termwiz` would not get `wezterm-term` at all.
  - What it adds to the build:
    Rust compilation of the candidate plus several workspace crates,
    crates.io dependencies,
    the `terminfo` codegen build script,
    image-related features,
    and a git dependency fetch;
    no native C compiler invocation was found on the direct candidate path.
- Counterevidence and corroboration:
  `wezterm-term` is a development dependency in the planned crate,
  so its build cost affects tests and CI rather than the shipped prompt binary;
  the full transitive version and license list was not enumerated beyond the workspace lock and inspected direct dependencies.
- Outcome:
  source read;
  the candidate adds a substantial Rust dependency surface,
  workspace path crates,
  image and tmux features,
  a `terminfo` build script,
  and a git `finl_unicode` fetch;
  recorded as the dependency-surface finding for the vet report.

## Maintenance audit

### Repository activity, issues and pull requests

- Candidate and version:
  `wezterm/wezterm` repository as of 2026-12-20,
  including `term/` and `termwiz/`.
- Claim and decision relevance:
  the candidate must be maintained enough for a new test dependency,
  and public maintenance activity must be measured rather than inferred from issue count.
- Base gate or overlay:
  open-source maintenance audit;
  source and GitHub metadata read.
- Primary source:
  `https://api.github.com/repos/wezterm/wezterm`,
  `https://api.github.com/repos/wezterm/wezterm/issues`,
  `https://api.github.com/repos/wezterm/wezterm/pulls`,
  `https://api.github.com/repos/wezterm/wezterm/commits`,
  `https://api.github.com/repos/wezterm/wezterm/releases`,
  `https://api.github.com/repos/wezterm/wezterm/tags`,
  and the repository `wezterm-e832d45d:termwiz/CHANGELOG.md`.
- Method and sample:
  on 2026-12-20,
  GitHub issue search for `repo:wezterm/wezterm is:issue updated:>=2025-12-20` returned more than twenty results,
  so the sample is the ten most recently updated issues,
  as the skill requires;
  the ten most recently updated pull requests were taken the same way;
  the ten most recently merged pull requests were also inspected for merge latency;
  issue and pull request comments,
  states,
  closers,
  labels,
  reviewers,
  and merge dates were read through `gh api`.
- Findings:
  - Repository activity:
    `pushed_at` is 2026-12-18T12:19:46Z,
    `updated_at` is 2026-12-20T22:13:10Z,
    default branch `main`,
    archived false,
    open issues count 2050 from the repository endpoint.
    The last commits include `e832d45d26b047f17f607a567294bc98e1cbcf2e` on 2026-12-18,
    and the most recent commit authors in the last hundred commits include Benoit de Chezelles (24),
    xtqqczze (15),
    Josh Triplett (4),
    Mateusz Mikuła (4),
    and Wez Furlong (4).
  - Maintainer concentration:
    the contributors endpoint shows `wez` with 7371 contributions and `bew` with 137,
    followed by far smaller counts for other contributors;
    recent commits and reviews show `bew` active in day-to-day maintenance while `wez` remains the historical owner.
  - Ten most recently updated issues:
    #8500 open with zero comments,
    #4975 closed 2026-11-20 by `bew` after 16 comments including `wez`,
    #5792 closed 2026-11-20 by `bew` with one bot lock comment,
    #8502 open with zero comments,
    #8344 closed 2026-11-18 by its author with one bot lock comment,
    #8496 open with zero comments,
    #8153 closed 2026-12-18 by `bew` with five comments including a `bew` reply,
    #7328 open since 2025-10-26 with two user comments,
    #8489 open with zero comments,
    and #8484 closed 2026-12-16 by its author after four comments including three `bew` replies.
    Observed maintainer comments:
    one from `wez` on #4975 and five from `bew` across #8153 and #8484;
    observed maintainer closure actions:
    `bew` closed #4975,
    #5792,
    and #8153.
    No assignee appeared in the sample;
    label and assignment timeline events were not fetched,
    so this is not a complete count of maintainer label actions.
    The bot comments are lock notices from `github-actions[bot]`,
    not maintainer comments.
  - Ten most recently updated pull requests:
    all ten were open,
    created between 2025-05-19 and 2026-12-20,
    with titles covering GUI,
    mux,
    pty,
    docs,
    and contrast work;
    maintainer reviews in the sample were `bew` requesting changes on #8501 on 2026-12-20
    and `bew` requesting changes on #6973 on 2026-12-04;
    one `copilot-pull-request-reviewer[bot]` comment appeared on #8503;
    other comments came from contributors or authors;
    no PR in this ten-item sample was merged.
  - Merge latency:
    the ten most recently merged pull requests ranged from same-day merges to about six months:
    #8481 created 2026-12-14 and merged 2026-12-15,
    #8463 created 2026-12-11 and merged 2026-12-13,
    #8473 created and merged 2026-12-12,
    #8444 created and merged 2026-12-06,
    #8027 created 2026-08-06 and merged 2026-12-10,
    #8039 created 2026-08-10 and merged 2026-12-09,
    #8021 created 2026-08-05 and merged 2026-12-04,
    #7821 created 2026-06-01 and merged 2026-12-04,
    #8339 created 2026-11-14 and merged 2026-12-03,
    and #8240 created 2026-10-05 and merged 2026-12-18.
  - Releases and publishes:
    the GitHub releases endpoint's latest release is `20240203-110809-5046fc22`,
    published 2024-02-03T18:32:26Z;
    repository tags include `termwiz-0.23.3` at commit `4bf28e253c0167102f07bfc7e7199c13eed98012`
    with changelog entry dated 2025-03-20
    (`wezterm-e832d45d:termwiz/CHANGELOG.md:1-11`),
    and crates.io `termwiz` newest publish is `0.23.3` from 2025-03-20.
    Repository HEAD `e832d45d` is from 2026-12-18 and declares `termwiz` `0.24.0`,
    with substantial activity after 2025-03-20,
    so recent maintenance merges reach `main` but do not reach a published `termwiz` release or the latest GitHub release object.
    `wezterm-term` has no crates.io release or changelog entry of its own in the inspected files.
  - Stale and unanswered findings:
    #7328 has been open since 2025-10-26 with two user comments and a `needs:triage` label;
    #8500,
    #8502,
    #8496,
    and #8489 are recent open issues with zero comments in the sample;
    #4975 remained open from 2024-02-06 until 2026-11-20 and had a contributor fix reference before closure.
    The sample shows a large open issue backlog (2050 open issues from the repository endpoint),
    responsive maintainer replies in several items,
    and many recent issues with no maintainer comment yet.
  - Security reports and abandonment:
    no security policy file was found at the repository root by a file-name search,
    no abandonment comment appeared in the sampled items,
    and the active commit and merge history shows no abandonment.
    A dedicated security-report search was not performed;
    this is a recorded limit.
- Counterevidence and corroboration:
  the repository is clearly active in commits and merges,
  and maintainer `bew` closes and reviews items;
  public issue support is weak on several sampled items,
  release publishing lags repository HEAD,
  and the sample is ten items at one date rather than a full tracker read.
- Outcome:
  active repository with recent commits and merges,
  moderate public issue responsiveness with a large backlog,
  release publishing lagging `main`,
  and no `wezterm-term` release;
  recorded as maintenance evidence with sample limits.

## Windows support

### Source and CI evidence for Windows x86-64

- Candidate and version:
  `wezterm-term` `0.1.0` with `termwiz` `0.24.0` at commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`.
- Claim and decision relevance:
  the plan requires PowerShell tests on Windows x86-64 in a Windows guest,
  so the screen-reading library must support Windows.
- Base gate or overlay:
  multi-platform overlay and screening hard gate for required platform;
  source and CI read,
  not run.
- Primary source:
  `wezterm-e832d45d:term/Cargo.toml:15-46`,
  `wezterm-e832d45d:termwiz/Cargo.toml:63-76`,
  `wezterm-e832d45d:termwiz/src/lib.rs:51-60`,
  `wezterm-e832d45d:termwiz/src/input.rs:41-42`,
  `wezterm-e832d45d:term/src/config.rs:110-125`,
  `wezterm-e832d45d:term/src/screen.rs:282-288`,
  `wezterm-e832d45d:term/src/terminalstate/mod.rs:601-604`,
  `wezterm-e832d45d:.github/workflows/gen_windows.yml:19-99`,
  and `wezterm-e832d45d:ci/generate-workflows.py:613-634`.
- Findings:
  - `termwiz` has target-specific Windows dependencies `windows-sys` with Foundation,
    Globalization,
    Console,
    Threading,
    keyboard,
    and messaging features
    (`wezterm-e832d45d:termwiz/Cargo.toml:68-76`),
    and its crate root exports `terminal`,
    `input`,
    `render`,
    and other modules with `#[cfg(windows)]` implementations
    (`wezterm-e832d45d:termwiz/src/lib.rs:51-60`).
  - `wezterm-term` has no `cfg(windows)`-specific dependency in its own manifest,
    and uses `cfg!(windows)` only for default pasted-newline canonicalization in `term/src/config.rs:118-120`
    and a ConPTY scrollback resize quirk documented in `term/src/screen.rs:282-288`
    with the public `enable_conpty_quirks` switch at `wezterm-e832d45d:term/src/terminalstate/mod.rs:601-604`.
  - The generated Windows workflow runs on `windows-2025`,
    installs Rust target `x86_64-pc-windows-msvc`,
    vendors dependencies,
    builds the workspace binaries,
    and runs `cargo nextest run --all --no-fail-fast`
    (`wezterm-e832d45d:.github/workflows/gen_windows.yml:19-99`).
    The workflow generator selects `cargo nextest run --all --no-fail-fast` for Windows
    (`wezterm-e832d45d:ci/generate-workflows.py:613-634`).
  - The `termwiz` workflow is Ubuntu-only and does not itself run Windows tests
    (`wezterm-e832d45d:.github/workflows/termwiz.yml:55-76`);
    Windows coverage of `wezterm-term` rests on the workspace-wide test command.
- Counterevidence and corroboration:
  the candidate compiles cross-platform Rust and uses `windows-sys` in `termwiz`,
  but neither the Linux tests nor the Windows guest tests were run by this evidence task;
  the plan's Windows guest under `mvm` is a later validation step.
- Outcome:
  source read;
  Windows is supported by source and CI configuration evidence,
  with Windows runtime untested and workspace test membership inferred rather than run.

## Execution manifest written and not run

This manifest records what the external execution gate asks for before any later task runs a command tree.
It is written and was not run by this task.

- Candidate and pinned revision:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` at `wezterm` commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`,
  cloned from `https://github.com/wezterm/wezterm`.
- Clone origin and artifact checksums:
  clone command in section "Shared evidence fields";
  clone commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`;
  published `termwiz` `0.23.3` checksum `4676b37242ccbd1aabf56edb093a4827dc49086c0ffd764a5705899e0f35f8f7`;
  `unicode-width` `0.2.3` checksum `ca718471876992059f251e33aafc334346ada08042b7661dd1fe313a9bced557`;
  `terminfo` `0.9.0` checksum `d4ea810f0692f9f51b382fff5893887bb4580f5fa246fde546e0b13e7fcee662`.
- Exact top-level commands a later task would run,
  none run here:

```text
# working directory: ~/temp/agent/pi-vet-termwiz-for-reading-a-shells-screen-in-tests-1-scratch/wezterm-e832d45d
cargo nextest run --package wezterm-term --locked --offline
cargo nextest run --package termwiz --all-features --locked --offline
```

```text
# a later consumer-boundary check would create a disposable crate in the run scratch
# depending on term/ by path or git revision and run its own test command;
# no such crate was created or run by this task
```

- Statically discovered lifecycle,
  generated,
  subprocess,
  plugin,
  native,
  Wasm,
  and shell commands:
  Cargo is the build driver;
  no npm or shell lifecycle script exists for these crates;
  candidate crates `term/` and `termwiz/` have no `build.rs`;
  in-repository path crates on the path have no `build.rs`;
  direct dependency `terminfo` `0.9.0` has a `build.rs` that writes
  `$OUT_DIR/names.rs` from constant tables with `phf_codegen`
  (`terminfo-0.9.0:build.rs:1-14`);
  `cargo` will invoke `rustc` and the linker as build subprocesses;
  `finl_unicode` is a git dependency requiring fetch from
  `https://github.com/wez/finl_unicode.git` in a separate dependency-fetch phase;
  remaining transitive crates.io build scripts were not all enumerated,
  so the later task must complete that inventory before executing.
- Files inspected to establish the tree:
  `wezterm-e832d45d:Cargo.toml`,
  `wezterm-e832d45d:term/Cargo.toml`,
  `wezterm-e832d45d:termwiz/Cargo.toml`,
  `wezterm-e832d45d:Cargo.lock`,
  `wezterm-e832d45d:term/src/**`,
  `wezterm-e832d45d:termwiz/src/**`,
  `wezterm-e832d45d:wezterm-escape-parser/src/parser/mod.rs`,
  `wezterm-e832d45d:vtparse/Cargo.toml`,
  `terminfo-0.9.0:Cargo.toml`,
  `terminfo-0.9.0:build.rs`,
  `wezterm-e832d45d:deny.toml`,
  `wezterm-e832d45d:.github/workflows/termwiz.yml`,
  `wezterm-e832d45d:.github/workflows/gen_windows.yml`,
  and `wezterm-e832d45d:ci/generate-workflows.py`.
- Expected reads,
  writes,
  subprocesses,
  network endpoints,
  and outputs:
  read the cloned repository and dependency sources;
  write Cargo target output and dependency caches in a private scratch volume;
  run rustc,
  linker,
  and the `terminfo` build script writing only `OUT_DIR/names.rs`;
  tests read test fixtures and write only test output;
  the dependency-fetch phase reaches crates.io and `https://github.com/wez/finl_unicode.git`;
  tests run offline after that phase;
  outputs are nextest test results and build logs on standard output and standard error;
  no network endpoint,
  clipboard,
  alert handler,
  or device control handler is expected from the test process unless a test installs one.
- Container or VM image and digest:
  not pinned by this task;
  a later Linux execution must select and record an image digest before running,
  and a Windows guest run must be created and destroyed through `mvm` per the plan and brief.
  No container or VM was started by this task.
- Resource ceilings:
  follow the skill defaults for the Linux container:
  2 GiB memory,
  2 CPUs,
  no ambient credentials,
  no real home-directory mount,
  read-only repository mount,
  private scratch write volume,
  network disabled after the separately inspected dependency-fetch phase;
  if the Rust link or test run needs a higher ceiling,
  record the measured reason before raising it.
  Wall-clock limits belong to the process or container boundary,
  not an external `timeout` wrapper around routine verification.
- Credential,
  environment,
  home-directory,
  network,
  and repository-mount policy:
  no ambient credentials,
  disposable `HOME` and `XDG_RUNTIME_DIR`,
  unset `DBUS_SESSION_BUS_ADDRESS`,
  no real home mount,
  no credential files,
  no desktop session,
  repository mounted read-only,
  private scratch volume for Cargo output,
  and no network after the fetch phase.
- Success,
  failure,
  cleanup,
  and stop conditions:
  success means the candidate test commands exit zero and their output names the expected
  `wezterm-term` and `termwiz` suites and tests;
  failure means a nonzero exit,
  a missing expected suite,
  a crash,
  or a mismatched test expectation;
  stop immediately and update this manifest if any undeclared command,
  write,
  network endpoint,
  or native boundary appears;
  if a path cannot be inspected or bounded,
  fail the candidate for execution;
  cleanup removes the disposable container or guest and the private scratch volume,
  and a later task must record the actual image,
  digest,
  commands,
  working directory,
  exit status,
  elapsed time,
  and output excerpt or log path in its validation record.
- Status:
  written and not run;
  this task executed no candidate code.

## Finalist validation

This section records the finalist validation run made under the choosing-technology skill's
`Finalist validation` section and its `External execution gate`.
It is evidence only and adds no score,
ranking or recommendation.
The sections before this one record the earlier source read and the manifest that was written then and not run;
this section records the execution and what it showed.

### Execution manifest

Written before the candidate's build,
tests or consumer-boundary run.

- Candidate and pinned revision:
  `wezterm-term` `0.1.0` and `termwiz` `0.24.0` in the workspace at `https://github.com/wezterm/wezterm`,
  commit `e832d45d26b047f17f607a567294bc98e1cbcf2e`,
  cloned into the run's scratch folder with plain `git clone --depth 1 --no-checkout`
  and a depth-one fetch of that commit.
- Pinned file checksums in the clone:
  `Cargo.toml` SHA-256 `1702daad3512ee49b221310867bcff858da0d20064767a5df4cb99bac365fabd`,
  `Cargo.lock` SHA-256 `58520d6356c9802dbe1e55f59dee8ac334f4ae1251deff11e39cdf21e3e707db`,
  `term/Cargo.toml` SHA-256 `6fa111c36a3829403774c50c68062beedf2f2818935b5c72851b702321b2b737`,
  `termwiz/Cargo.toml` SHA-256 `08aadaeffa15e99da5ec01b2f86bffa2116f5d7675288ce2efd0db14519d50db`,
  `term/src/terminalstate/mod.rs` SHA-256 `47439e5e1ec77cbd94595a39c49dcef41479231c2a14e67ff20b38f9d41dbf6d`,
  `term/src/terminalstate/performer.rs` SHA-256 `ed835157c98df179fe0dc1ac5fa86dd007f49bc4dcb56cdcd87f33b76b915ce3`,
  and `term/src/screen.rs` SHA-256 `4576d65310fab3bd8626cc1a5c26e1086c9376d1bf6d6c0a3608a95212324ecb`.
- Clone origin and path:
  `https://github.com/wezterm/wezterm`,
  cloned into the run's scratch folder and mounted read-only inside the container at `/src`.
  A writable private scratch volume is mounted at `/work`;
  no mount of the repository
  or the host home directory is made.
- Container image and digest:
  `localhost/pi-validate-wezterm-term-tools:2026-12-20`,
  image ID `86920dd0582b387a7b457d9da0e0d39c679604a037200630fb98c7cda749cfaa`,
  digest `sha256:6a1462feb1245915ef65d175369b3d5df91e8532c4835bd4c23864f3083831f5`.
  It is derived from
  `docker.io/cachyos/cachyos-v4:latest@sha256:11c1cfc3b11f0b9594f4931d3bde8724411e07dc53648012273e9759d36579bb`
  and installs `rust`,
  `cargo-nextest`,
  `tmux`,
  `zsh`,
  `fish`,
  `python`,
  `git`,
  `curl` and `ca-certificates` with `pacman`,
  and PowerShell `7.7.1` from Microsoft's release archive
  `powershell-7.7.1-linux-x64.tar.gz` after checking its SHA-256
  `a65a8c81e51dbc4d4f492c737b0a0c635444107748bfb470b04819932dde79eb`.
  No package is installed on the host.
- Tool versions inside the image:
  `rustc 1.100.1`,
  `cargo 1.100.1`,
  `cargo-nextest 0.9.151`,
  `tmux 3.8a`,
  `bash 5.3.20`,
  `zsh 5.9.3`,
  `fish 4.9.3` and `PowerShell 7.7.1`.
- Exact top-level commands for the container phases,
  all run from the run's scratch folder with the image above and the source mount read-only:
  the dependency-fetch phase with network enabled runs
  `cargo fetch --locked` in `/src` with `CARGO_HOME=/work/cargo-home`;
  the build and test phase with network disabled runs `cargo build -p termwiz --all-features --locked --offline`,
  `cargo nextest run --no-fail-fast --package termwiz --all-features --locked --offline`,
  `cargo nextest run --package wezterm-term --locked --offline`,
  `cargo nextest run -p wezterm-escape-parser --locked --offline`,
  `cargo fmt --all -- --check`,
  `cargo nextest run --all --no-fail-fast --locked --offline`,
  and the `check-terminfo` equivalent `tic -x -o /work/terminfo-out /src/termwiz/data/wezterm.terminfo`
  followed by `cmp /work/terminfo-out/w/wezterm /src/termwiz/data/w/wezterm`.
  The container's root filesystem is read-only with a disposable tmpfs at `/tmp`;
  `HOME`,
  `CARGO_HOME`,
  `CARGO_TARGET_DIR`,
  `TMPDIR` and the consumer fixture live in `/work`.
  `DBUS_SESSION_BUS_ADDRESS` is unset and the system service manager is not used.
- Statically discovered commands reachable from the tree:
  the workspace has no npm or shell lifecycle scripts;
  `cargo` invokes `rustc`,
  the linker,
  and `build.rs` scripts of dependencies;
  the candidate workspace crates on the path `term/`,
  `termwiz/`,
  `wezterm-cell/`,
  `wezterm-char-props/`,
  `wezterm-surface/`,
  `wezterm-escape-parser/`,
  `vtparse/`,
  `wezterm-bidi/`,
  `wezterm-dynamic/` and `wezterm-color-types/` have no `build.rs`;
  the repository's other `build.rs` files are under GUI,
  packaging,
  font,
  notification,
  window and version crates not reached by `wezterm-term` or `termwiz` tests;
  `finl_unicode` is a git dependency at
  `https://github.com/wez/finl_unicode.git?branch=no_std#a1892f26245529f2ef3877a9ebd610c96cec07a6`;
  `terminfo` `0.9.0` has a `build.rs` writing `OUT_DIR/names.rs` with `phf_codegen`;
  the locked crates.io dependency tree and its build scripts were enumerated and
  inspected after the fetch phase before the build phase,
  with any undeclared command,
  write,
  network endpoint or native boundary recorded in this file before continuing.
- Expected reads,
  writes,
  subprocesses and network endpoints:
  the fetch phase reads the clone and writes the Cargo cache and git checkout under `/work/cargo-home`,
  and reaches crates.io and the `finl_unicode` git URL;
  the build and test phase reads `/src` and the Cargo cache,
  writes `/work/target` and `/work/tmp`,
  spawns `rustc`,
  the linker,
  dependency build scripts,
  `cargo` and nextest,
  and reaches no network endpoint;
  the consumer-boundary harness runs `tmux`,
  `bash`,
  `zsh`,
  `fish`,
  `pwsh` and Python inside the same image with `--network=none`,
  writes its captures under `/work/boundary`,
  and runs a small Rust test crate whose only dependency is `wezterm-term` by path,
  which reads the captured bytes and writes its rows and cursor under `/work/boundary`.
- Windows guest plan:
  one local libvirt guest created through
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows` from `~/Monochromatic`,
  with the default four vCPUs and eight GiB,
  named for this run,
  and destroyed by name with `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy <name>`
  after the guest work;
  a listing with `./node_modules/.bin/launcher exec -- mvm --backend libvirt list` is checked to show it gone.
  The guest work builds the pinned source for `x86_64-pc-windows-msvc`,
  runs the candidate crates' tests,
  captures the raw bytes a `pwsh 7.7.1` session writes through a ConPTY,
  and feeds those bytes to the same Rust screen-reading test.
  The guest receives the pinned source archive,
  Rust toolchain,
  Cargo dependencies,
  `pwsh 7.7.1` and the small Python ConPTY harness over its user-mode network or through `mvm push`;
  all hashes and commands actually used are recorded with the run.
  The guest holds no credentials beyond its own throwaway user profile and test data.
- Resource ceilings:
  Linux container `--cpus=3`,
  `--memory=4g`,
  `--pids-limit=1024`,
  `--blkio-weight=10`,
  `--rm`,
  root filesystem read-only,
  `/tmp` tmpfs of 512 MiB,
  and the run's private scratch volume for `/work`;
  the wrapper `systemd-run --user --scope --slice=agent-work.slice` carries `CPUQuota=300%`,
  `MemoryMax=5G`,
  `TasksMax=1024`,
  `RuntimeMaxSec=2400` and `IOWeight=1`.
  The skill default is two GiB and two CPUs;
  the extra memory and CPU are for the Rust build of `termwiz --all-features`,
  which compiles the image and tmux feature code,
  and for nextest,
  and are recorded as a deviation.
  The Windows guest uses the default local libvirt size and its commands have their own run deadline;
  no external `timeout` wraps routine verification.
- Credential,
  environment,
  home,
  network and mount policy:
  no ambient credentials,
  no real home-directory mount,
  disposable `HOME` under `/work`,
  `XDG_RUNTIME_DIR` under `/work`,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  source mounted read-only,
  private scratch volume writable,
  network disabled after the separately inspected fetch phase.
- Success,
  failure,
  cleanup and stop conditions:
  success means the build and every listed candidate test and CI check exit zero with
  the expected suites named in output,
  the consumer-boundary comparison names every differing row and cursor,
  and the Windows guest build and test succeed;
  failure stops the run,
  keeps the whole output once in the keep folder under its own name,
  and updates this manifest before another attempt;
  any undeclared command,
  write,
  network endpoint or native boundary stops execution
  and is inspected before continuing;
  cleanup removes the derived container image and the guest,
  and leaves no process,
  container or tmux server running.

### Windows execution amendment

Written 2026-12-21T03:50Z before the successful Windows attempt.
It replaces the Windows plan above,
which was blocked by the shared session daemon.

- Host libvirt:
  a private daemon started by this run under the transient unit name `mvm-libvirt-session.service`,
  in `agent-work.slice`,
  with `CPUQuota=200%`,
  `MemoryMax=16G`,
  `TasksMax=1024`,
  `RuntimeMaxSec=14400`,
  `IOWeight=1`,
  and `--collect`.
  It runs `/usr/bin/virtqemud --timeout=60` with `XDG_RUNTIME_DIR=/run/user/1000/wtv1` and
  `XDG_CONFIG_HOME=/run/user/1000/wtv1/config`,
  where `libvirt/qemu.conf` holds `stdio_handler = "file"` so no `virtlogd` is
  needed (the `virtlogd` AppArmor profile does not allow a private pid path).
  Every `mvm` command runs with those two variables and
  `DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus` so its placement check
  can ask `systemctl --user` about the unit.
  The unit is not stopped;
  `virtqemud --timeout=60` exits after the guest is destroyed and the unit is collected.
- Guest:
  `wtval-win-20261221-1`,
  created with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 4 --memory 8 wtval-win-20261221-1`,
  destroyed by name with `mvm --backend libvirt destroy wtval-win-20261221-1`
  and checked absent with `mvm --backend libvirt list`.
- Guest files are copied into the guest shared folder on the host and read as `Z:\<name>`:
  `rustup-init.exe` SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  `winlibs-x86_64-posix-seh-gcc-16.2.0-llvm-23.1.3-mingw-w64ucrt-14.0.0-r3.zip` SHA-256
  `1f04e482797dc5f71fe2875cf2b743bfb9f5fd1de0955fdd3118438c0432ba5f`,
  `PowerShell-7.7.1-win-x64.zip` SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  `python-3.13.11-embed-amd64.zip` SHA-256 `1ec066fb61ba5e8c73e29e048cd07c26850f74585e3a116005135b31b8004890`,
  `get-pip.py`,
  `vc_redist.x64.exe` SHA-256 `cc0ff0eb1dc3f5188ae6300faef32bf5beeba4bdd6e8e445a9184072096b713b`,
  `cargo-nextest` Windows zip,
  and `wezterm.zip` SHA-256 `108cdbd5e15f99de595fa2aafe91c6bcca03e210f0125f63dddccc3442b7ae37`.
  Guest network is used to fetch Rust stable `x86_64-pc-windows-gnu`,
  PyPI wheels `pywinpty`,
  `pyte` and `wcwidth`,
  and Cargo dependencies after the source is extracted to `C:\wtval\src`.
- Guest commands:
  extract the archives,
  install Rust stable GNU,
  run `cargo fetch --locked` in the workspace,
  then `cargo test -p wezterm-term --locked`,
  `cargo test -p termwiz --all-features --locked`,
  `cargo test -p wezterm-escape-parser --locked`,
  and `cargo nextest run --all --no-fail-fast --locked` where nextest runs;
  then build a consumer crate in `C:\wtval\consumer` depending on `wezterm-term` by path,
  feed it the raw bytes captured from a `pwsh 7.7.1` ConPTY session by the Python harness using `pywinpty`,
  and print its rows
  and cursor.
- Ceilings and policy unchanged from the manifest above;
  logs are kept under `keep/windows/` in the run scratch folder.
- Corrections while executing:
  `virtqemud` used `--timeout=120`;
  `CPUQuota` was raised from 200% to 400% after start;
  `DBUS_SESSION_BUS_ADDRESS` stayed unset and `/run/user/1000/wtv1/systemd` was linked to `/run/user/1000/systemd`
  so `systemctl --user` could answer the placement check.
  Candidate commands used `cargo nextest run -p ... --locked --no-fail-fast`
  plus doctests,
  recorded in section `Windows x64 validation run on 2026-12-21`.

### Build-script inspection after the fetch phase

Before the build phase,
the fetched crate sources for the `wezterm-term` and `termwiz`
dependency closures were listed and each `build.rs` in that closure was read.
The inspected build scripts fall into four groups:

- rustc version and feature probes,
  which run `rustc --version` or compile a small probe:
  `anyhow`,
  `crc32fast`,
  `getrandom` `0.3.4` and `0.4.3`,
  `io-lifetimes`,
  `libc`,
  `paste`,
  `proc-macro2`,
  `quote`,
  `rustix` `0.37.28`,
  `serde`,
  `serde_core`,
  `syn` `1.0.109`,
  `thiserror` `2.0.20`,
  `zerocopy` and `zmij`;
- configuration and `OUT_DIR` writers with no subprocess:
  `crossbeam-deque`,
  `crossbeam-epoch`,
  `crossbeam-utils`,
  `generic-array`,
  `icu_normalizer_data`,
  `icu_properties_data`,
  `libm`,
  `nix`,
  `num-traits`,
  `pulp`,
  `rayon-core`,
  `serde_json`,
  `terminfo` and `signal-hook` `0.3.18`;
- `av-scenechange` and `rav1e`,
  whose NASM and `cc` paths are behind the non-default
  `asm` feature and whose default path writes `OUT_DIR` files only;
- `rustix` `0.37.28`,
  whose `cc` compile step is behind its non-default `cc` feature.

The image provides `gcc` and the Rust linker.
No inspected build script in the closure reaches the network,
spawns a shell,
or reads credentials.

### Upstream tasks and CI jobs inventoried

- `termwiz` workflow `build-termwiz-all-features`:
  `cargo build -p termwiz --all-features`,
  then `cargo nextest run --no-fail-fast --package termwiz --all-features` on `ubuntu-latest`.
  Run in the container.
- `termwiz` workflow `check-terminfo`:
  runs `ci/regen-binary-terminfo.sh` and compares `termwiz/data/w/wezterm` with Git.
  Run as the `tic` plus `cmp` equivalent because the source mount is read-only.
- `fmt` workflow `check-code-formatting`:
  `cargo +nightly fmt --all -- --check`.
  Run as `cargo fmt --all -- --check` with the pinned image's stable rustfmt and the nightly difference recorded.
- Ubuntu 24.04 workflow `build`:
  release builds of `wezterm`,
  `wezterm-gui`,
  `wezterm-mux-server` and `strip-ansi-escapes`,
  then `cargo nextest run --all --no-fail-fast` and `cargo nextest run -p wezterm-escape-parser`,
  then packaging.
  The two test commands run in the container;
  the release builds and packaging are GUI,
  binary and installer paths that cannot touch the `wezterm-term` screen API.
- Windows workflow `build`:
  the same four release builds,
  `cargo nextest run --all --no-fail-fast` and packaging on `windows-2025`.
  The candidate crate build and its tests are run in the Windows guest;
  the four GUI and binary release builds cannot touch the screen-reading surface and are omitted with that reason.
- Other distro workflows (`centos9`,
  `debian12`,
  `fedora41`,
  `ubuntu22.04`,
  `ubuntu26.04`,
  including continuous and tag variants),
  macOS workflows,
  Nix,
  pages,
  SSH,
  lock,
  cooldown,
  python lint and no-response workflows:
  they repeat the same Rust test commands on other operating systems or run unrelated packaging,
  documentation and repository automation;
  they cannot touch the screen-reading code path beyond the candidate crate tests already run on Linux and Windows.
- No fuzzing or mutation job appears in the upstream workflows.

### Linux execution in the container

All commands below ran from the run's scratch folder with
`podman run --rm --cpus=3 --memory=4g --pids-limit=1024 --blkio-weight=10`,
the container image named in the manifest,
the clone mounted read-only at `/src` and `/work` writable,
inside `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota=300%`,
`MemoryMax=5G`,
`TasksMax=1024`,
`RuntimeMaxSec=2400`,
`IOWeight=1` and `--expand-environment=no`.

The dependency-fetch phase ran with `--network=host`,
`HOME=/work/container-home`,
`CARGO_HOME=/work/cargo-home` and `CARGO_TARGET_DIR=/work/target`:

- `cargo fetch --locked` exited 0;
  the log is `keep/logs/02-cargo-fetch.log`.
  The first fetch attempt named `/src` at the wrong mount point and exited 101
  before fetching;
  that output is kept at `keep/logs/01-cargo-fetch.log`.
  The fetch downloaded crates for the whole workspace lock file,
  including `finl_unicode` from the git URL at commit `a1892f26245529f2ef3877a9ebd610c96cec07a6`.

After the fetch,
the build-script inventory above was produced and read.
The build and test phase ran with `--network=none`,
`--read-only` and a 512 MiB tmpfs at `/tmp`.
Elapsed times in parentheses are the durations cargo printed;
no separate wall-clock timer was used.

- `cargo build -p termwiz --all-features --locked --offline` exited 0
  (`Finished dev profile ... in 38.04s`),
  log `keep/logs/03-build-termwiz.log`.
- `cargo nextest run --no-fail-fast --package termwiz --all-features --locked --offline` exited 0:
  `57 tests run: 57 passed, 0 skipped` (0.086s),
  log `keep/logs/04-nextest-termwiz.log`.
- `cargo nextest run --package wezterm-term --locked --offline` exited 0:
  `63 tests run: 63 passed, 0 skipped` (0.111s),
  log `keep/logs/05-nextest-wezterm-term.log`.
- `cargo nextest run -p wezterm-escape-parser --locked --offline` exited 0:
  `15 tests run: 15 passed, 0 skipped` (0.066s),
  log `keep/logs/06-nextest-escape-parser.log`.
- `cargo fmt --all -- --check` exited 0,
  log `keep/logs/07-fmt.log`.
  The pinned image's stable rustfmt printed repeated warnings that
  `imports_granularity = Module` is only available in nightly;
  the upstream workflow uses `cargo +nightly fmt --all -- --check`,
  so the nightly form was not reproduced and remains a recorded deviation.
- `tic -x -o /work/terminfo-out /src/termwiz/data/wezterm.terminfo` and
  `cmp /work/terminfo-out/w/wezterm /src/termwiz/data/w/wezterm` exited 0,
  logs `keep/logs/08-terminfo-tic.log` and `keep/logs/08-terminfo-cmp.log`.
- `cargo nextest run --all --no-fail-fast --locked --offline` exited 101.
  It reached a failure building `deps/freetype`,
  whose `zlib/`,
  `libpng/`,
  `freetype2/` and `harfbuzz` submodule folders are empty because the clone did not fetch submodules;
  the first failing command was the `freetype` build script compiling `zlib/adler32.c` (`No such file or directory`).
  The full log is `keep/logs/09-nextest-all.log`.
  This failure is in the GUI font stack that `wezterm-term` and `termwiz` do not depend on;
  the relevant crate suites passed.

Suites and checks left out:

- `cargo nextest run --all --no-fail-fast`:
  the upstream Ubuntu and Windows default test job.
  It includes the `wezterm-term`,
  `termwiz` and `wezterm-escape-parser` suites that passed and then GUI and binary crates
  (`wezterm-gui`,
  `wezterm`,
  `wezterm-mux-server`,
  `wezterm-ssh`,
  and their font,
  window,
  Cairo and Wayland dependencies).
  Those crates depend on `wezterm-term` rather than the reverse,
  use submodules this clone lacks,
  and do not exercise the screen-reading API used by this candidate.
- `cargo build -p wezterm --release`,
  `cargo build -p wezterm-gui --release`,
  `cargo build -p wezterm-mux-server --release`,
  `cargo build -p strip-ansi-escapes --release`,
  and the packaging steps of the Ubuntu 24.04 workflow:
  production GUI and binary builds and installers that do not touch the test-only screen-reading surface.
- `cargo +nightly fmt --all -- --check`:
  upstream fmt uses nightly;
  stable `cargo fmt --all -- --check` passed with the warnings above.
- The other distro,
  macOS,
  Nix,
  pages,
  SSH,
  lock,
  cooldown,
  Python-lint and no-response workflows:
  they repeat the crate tests on other systems or run
  packaging and repository automation outside the screen-reading surface.
- No fuzzing or mutation job exists in the upstream workflows.

### Consumer boundary on Linux

The consumer-boundary harness ran in the same image with `--network=none`,
`--read-only`,
`--cpus=2 --memory=4g --pids-limit=1024 --blkio-weight=10`,
`HOME=/work/container-home`,
`TERM=screen-256color` and the scratch volume at `/work`.
Its final run is `keep/consumer-boundary-linux/` with its harness log
`keep/logs/19-boundary-harness-run3.log` and comparison log `keep/logs/20-boundary-consumer-run3.log`.
The harness script is kept at `keep/scripts/boundary.py` and the Rust reader at `keep/scripts/consumer-main.rs`.

For each shell (`bash`,
`zsh`,
`fish`,
`pwsh`) and case
(`typing`,
`wrapped`,
`completion`,
`clear`,
`resize`,
`bottom`,
and `reserved` for bash) the harness started a fresh `tmux 3.8a` session with
`new-session -d -s main -x <cols> -y <rows>`,
a fresh disposable `HOME`,
a plain prompt with one leading blank line (`PS1='\n$ '`,
zsh `PROMPT=$'\n$ '`,
fish `fish_prompt`,
PowerShell `prompt` outputting `` `nPS> ``),
and `pipe-pane` writing every byte the pane's pseudo-terminal received to `raw.bin`.
It then typed the cases the prototype records cover:
typing `echo hello`;
a long typed line wrapping at 30 columns;
`Tab` twice on `echo alpha` (or `echo alpha` with eight `alpha-N` files in the working directory);
a command then `Ctrl+L`;
typing a line and resizing the pane to 30 by 24 before typing `!`;
`seq 1 20` (Windows PowerShell:
`1..20`) then typing at the bottom of an 80 by 8 pane;
and for bash,
writing `ESC 7`,
`CSI A`,
`RESERVED-ROW`,
`CSI K`,
`ESC 8` directly to the pane's pseudo-terminal the way the bash writer does.
It saved `raw.bin`,
`size.txt`,
`resizes.txt` (byte offset and new size),
`tmux_rows.txt` from `tmux capture-pane -p -N -t main` and `tmux_cursor.txt`
from `tmux display-message -p -t main '#{cursor_x} #{cursor_y}'`.

A small Rust consumer crate at `/work/boundary/consumer` depends on `wezterm-term` by path at the pinned clone,
constructs `Terminal::new(TerminalSize { rows, cols, .. }, Arc<Config>, "WezTerm",
"boundary-reader", Box::new(Vec::new()))`,
feeds each `raw.bin` in byte-order slices split at the recorded resize offsets,
calls `term.resize` at each resize,
reads each visible row through `screen().phys_row(row)` and `lines_in_phys_range` with `Line::as_str()`,
and reads the cursor through `term.cursor_pos()`.
It compared each candidate row against the tmux row and the cursor against tmux's `(cursor_x, cursor_y)`,
marking a row as `TEXT-DIFF` when the text differs after trimming trailing blanks and as
`TRAILING-DIFF` when only trailing blanks differ.

Results of the final run over 25 shell-case pairs:

- Every candidate cursor matched tmux's cursor,
  including the wrapped line at column 9 row 3 (bash,
  zsh,
  pwsh),
  the 30-column resize at column 25 row 1
  (bash,
  zsh,
  pwsh),
  the bottom-row cases at row 7,
  and the bash `RESERVED-ROW` case at cursor `(2, 1)`.
- No row had a `TEXT-DIFF`;
  every row's text matched tmux's row after trailing blanks were ignored.
- Rows listed as `TRAILING-DIFF` differed only in trailing blanks:
  tmux `capture-pane -p -N` printed a shorter run of trailing blanks than the candidate's full-width row.
  The rows that differed in that way are:
  - `bash`:
    `bottom` rows 1 to 6 and 8;
    `clear` rows 2,
    3 and 5;
    `completion` row 2;
    `reserved` rows 1 and 2;
    `typing` row 2;
    `wrapped` row 4;
    `resize` no row;
  - `zsh`:
    `bottom` rows 1 to 8;
    `clear` rows 2,
    3,
    4 and 5;
    `completion` rows 2,
    3 and 4;
    `resize` row 2;
    `typing` row 2;
    `wrapped` row 4;
  - `fish`:
    `bottom` rows 1 to 6 and 8;
    `clear` rows 2,
    3,
    4 and 5;
    `completion` rows 2 and 3;
    `resize` row 1;
    `typing` rows 1 and 2;
    `wrapped` rows 1 and 4;
  - `pwsh`:
    `bottom` rows 1 to 6 and 8;
    `clear` rows 2,
    3 and 5;
    `completion` rows 2,
    3 and 5;
    `resize` row 2;
    `typing` row 2;
    `wrapped` row 4.
  The full exact comparison,
    with both sides quoted,
    is `keep/consumer-boundary-linux/comparison.txt`.
- The `wrapped` cases showed the expected right-margin wrap:
  the first row held the 30 columns and the continuation row `RSTUVWXYZ` (bash),
  `RSTUVWXYZ` (zsh),
  `RSTUVWXYZ` (fish) or `PQRSTUVWXYZ` (pwsh) at column 9 with the cursor on row 3.
- The `resize` case recorded the raw byte offset before the resize;
  in bash the resize happened at byte 95 with cursor `(24, 1)` before it and the candidate matched tmux after it.
  An earlier harness run wrote the initial size as the post-resize size;
  its output is `keep/logs/16-boundary-consumer-run2.log`
  and the corrected run is the one above.
- The `clear` cases showed blanked rows and the redrawn prompt row;
  the candidate matched tmux's text on every visible row.
- The `completion` cases showed the tab listing rows for zsh,
  fish and pwsh and bash;
  the candidate matched tmux's rows after trailing blanks.
- The `reserved` case showed `RESERVED-ROW` on row 1 and the unmodified prompt row `$ ` on row 2 with cursor `(2, 1)`,
  for the `ESC 7`,
  `CSI A`,
  `CSI K`,
  `ESC 8` sequence the bash writer writes.

Limits of the consumer boundary on Linux:

- The harness used `tmux 3.8a` inside the pinned container,
  not the prototype's `tmux 3.8a` on CachyOS;
  the same tmux version string,
  different build.
- The harness drove the shells with `tmux send-keys`;
  timings were fixed sleeps,
  not the prototype's result-arrival timelines.
- The `pwsh` completion case passed `echo alpha` and two tabs in a directory of `alpha-1` through `alpha-8`,
  which PowerShell completed as `./alpha-` names;
  that is a real completion listing but not the prototype's exact command.
- The harness compared rows and cursor only;
  it did not compare cell attributes,
  colors or scrollback.
- The candidate's `Line::as_str()` preserves trailing blank cells to the screen width;
  the comparison trims trailing blanks to match tmux's capture text.

### Windows x64 validation attempted

The Windows path was attempted under `mvm --backend libvirt` from `~/Monochromatic`
with the shared libvirt session daemon and the cached `windows` image
(Windows Server 2025 Standard Evaluation,
NT 10.0.26100.1742).
What happened:

- `wtval-20261220-1`,
  created at 2026-12-20T23:23Z,
failed in `waitForGuestAgent` after 300 s with `mvm: guest agent on wtval-20261220-1 did not respond within 300s`
(`keep/logs/22-mvm-create.log`),
and was destroyed with `mvm --backend libvirt destroy wtval-20261220-1`.
- A private `virtqemud` was then attempted in a capped user unit with
`XDG_RUNTIME_DIR=/home/user/temp/agent/pi-validate-wezterm-term-for-reading-a-shells-screen-in-tests-1-scratch/libvirt-runtime`;
it failed with `Path .../libvirt/virtqemud-sock too long for unix socket: File name too long`
(`keep/logs/25-virtqemud-unit-start.log`).
A shorter private runtime at `/run/user/1000/wtvterm-vq` started `virtqemud`,
but `virtlogd` failed with
`Failed to open pid file '/run/user/1000/wtvterm-vq/libvirt/virtlogd.pid': Permission denied`;
the host AppArmor profile `/etc/apparmor.d/virtlogd` allows only `@{run}/user/@{uid}/libvirt/virtlogd*`,
so that private path is denied.
`mvm --backend libvirt create --image windows wtval-20261220-2` then failed at
`virsh ... start mvm-wtval-20261220-2` with
`Failed to connect socket to '/run/user/1000/wtvterm-vq/libvirt/virtlogd-sock': No such file or directory`
(`keep/logs/27-mvm-create-private.log`),
and that guest was destroyed.
- `wtval-20261220-3` was created with the shared session daemon at
2026-12-20T23:35Z (`keep/logs/29-mvm-create-shared.log`).
Commands through `mvm exec` showed `Microsoft Windows Server 2025 Standard Evaluation`,
`curl.exe` present,
and `rustc.exe`,
  `cargo.exe`,
  `pwsh.exe`,
  `git.exe`,
  `cl.exe`,
  `link.exe` and `gcc.exe` missing,
Visual Studio absent at `C:\Program Files (x86)\Microsoft Visual Studio`,
and about 35 GB free on `C:`.
The guest downloaded the archives in `keep/logs/30-windows-downloads.log`:
`rustup-init.exe` SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
`w64devkit-x64-2.12.1.7z.exe` SHA-256 `4b83a2d99084cd47a63d7845cfcf6cb21423a2b941ef59f7b17d152d82e3333a`,
`PowerShell-7.7.1-win-x64.zip` SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`
(matching the release's `hashes.sha256`),
`python-3.13.11-amd64.exe` SHA-256 `30d4654b3eac7ddfdf2682db4c8dcb490f3055f4f33c6906d6b828f680152101`,
and `wezterm.zip` SHA-256 `108cdbd5e15f99de595fa2aafe91c6bcca03e210f0125f63dddccc3442b7ae37`.
The w64devkit self-extractor stalled in guest and was terminated,
and the guest was then shut off when the shared session daemon was restarted.
It was destroyed with `mvm --backend libvirt destroy wtval-20261220-3`.
- A fresh guest `wtval-20261220-4` was created at 2026-12-21T00:27Z
(`keep/logs/36-mvm-create-4.log`);
its guest agent answered at create time.
The archives were copied directly into the guest's shared folder on the host
rather than through `mvm push` (a deviation from the manifest's Windows plan).
Repeated `mvm --backend libvirt exec wtval-20261220-4 'cmd /c echo hello'` calls
returned no output and did not finish within 120 s;
`keep/logs/37-exec-verbose.log` shows `guest-exec started with pid 4280` followed by repeated
`guest-exec-status` calls every about 0.28 s with no result.
The guest was destroyed with `mvm --backend libvirt destroy wtval-20261220-4` at 2026-12-21T06:31Z,
reported `VM wtval-20261220-4 destroyed`,
and `mvm --backend libvirt list` then named no `wtval` guest.

The resulting limits:

- No Rust compiler or Cargo was installed in the Windows guest.
- No candidate build,
  `cargo test` or `cargo nextest` ran on Windows.
- No `pwsh` session was started through a ConPTY in the guest,
no console bytes were captured there,
and the Windows consumer-boundary feed of those bytes was not made.
- The Windows build and test commands are not omitted by evidence that they cannot touch the use;
  they were blocked by guest command execution not returning and were not run.
- During diagnosis the shared session daemon was probed directly with `virsh --connect qemu:///session list --all`,
  and once with `qemu-agent-command ... guest-ping` on `mvm-wtval-20261220-4`.
That was outside the guest operations through `mvm` and is recorded as a
deviation from the brief's rule against bare `virsh`.
- The private `virtqemud` and `virtlogd` units started for the failed private daemon attempt were stopped or failed;
the private runtime directory `/run/user/1000/wtvterm-vq` was removed.

### Windows x64 validation run on 2026-12-21

Log paths here are relative to the run scratch folder
`~/temp/agent/pi-validate-wezterm-term-for-reading-a-shells-screen-in-tests-1-scratch/`.

Host daemon and guest:

- The run started its own private libvirt daemon under transient user unit
  `mvm-libvirt-session.service` in `agent-work.slice`.
  The unit took that name because the current `mvm` placement check requires the listener to belong to that unit name;
  the shared unit was inactive before the start and this run owned the daemon.
  It ran `/usr/bin/virtqemud --timeout=120` with `XDG_RUNTIME_DIR=/run/user/1000/wtv1` and
  `XDG_CONFIG_HOME=/run/user/1000/wtv1/config`,
  `stdio_handler = "file"` in `libvirt/qemu.conf`,
  `CPUQuota=200%` raised to `400%` (`CPUQuotaPerSecUSec=4s`),
  `MemoryMax=16G`,
  `TasksMax=1024`,
  `RuntimeMaxSec=4h`,
  `IOWeight=1`,
  and `--collect`;
  `DBUS_SESSION_BUS_ADDRESS` was unset.
- `systemctl --user` from that private runtime reached the user manager through
  `/run/user/1000/wtv1/systemd` linked to `/run/user/1000/systemd`.
  The first create attempt used `DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus` and no link;
  it failed with `Failed to connect to user scope bus via local transport: No such file or directory`
  (`keep/windows/01-create.log`).
- Guest `wtval-win-20261221-1` was created from `~/Monochromatic` with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 4 --memory 8 wtval-win-20261221-1`.
  `keep/windows/02-create.log` shows disk creation at `2026-12-21T08:50:54Z`,
  guest agent ready at `08:51:01Z`,
  and guest ready at `08:51:04Z`;
  `mvm` skipped the seed ISO for the Windows guest.
- Guest identity from `keep/windows/out-run3/logs/stage1.log`:
  `Microsoft Windows Server 2025 Standard Evaluation`,
  `Microsoft Windows NT 10.0.26100.0`,
  8589377536 bytes of physical memory,
  four logical processors,
  `AMD64`,
  and user `nt authority\system` (Windows PowerShell startup reported `Username: WORKGROUP\SYSTEM`).
  The hostname stayed `TEMPLATE-SETUP` although `mvm` logged naming the guest.
- The guest shared folder was mounted as `Z:`;
  files were copied into it on the host rather than through `mvm push`,
  as recorded in section `Windows x64 validation attempted`,
  and results were written to `Z:\out\` for the host to read.

Tool setup:

- Files verified in the guest by SHA-256 in `stage1.log`:
  `wezterm.zip` `108cdbd5e15f99de595fa2aafe91c6bcca03e210f0125f63dddccc3442b7ae37`,
  `winlibs-x86_64-posix-seh-gcc-16.2.0-llvm-23.1.3-mingw-w64ucrt-14.0.0-r3.zip`
  `1f04e482797dc5f71fe2875cf2b743bfb9f5fd1de0955fdd3118438c0432ba5f`
  (matching its published `.sha256`),
  `PowerShell-7.7.1-win-x64.zip` `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  `python-3.13.11-embed-amd64.zip` `1ec066fb61ba5e8c73e29e048cd07c26850f74585e3a116005135b31b8004890`,
  `get-pip.py` `5e94c07a6edd97b0253953e677990add4f01a9ae5a56ee3ff00fbfa17156985f`,
  `vc_redist.x64.exe` `cc0ff0eb1dc3f5188ae6300faef32bf5beeba4bdd6e8e445a9184072096b713b`,
  `cargo-nextest-0.9.151-x86_64-pc-windows-msvc.zip`
  `ba35ee0ce14ace65cd8c7aaa9613adb7d2644b0fe3866e85131eb4c269786efb`,
  `rustup-init.exe` `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  and `7zr.exe` `256feca8e274e5da655e2a284fabafd9f554365eb164862089dacd4e8276d282`.
  The extracted source at `C:\wtval\wezterm` had `Cargo.lock` SHA-256
  `58520d6356c9802dbe1e55f59dee8ac334f4ae1251deff11e39cdf21e3e707db`,
  `term/Cargo.toml` `6fa111c36a3829403774c50c68062beedf2f2818935b5c72851b702321b2b737`,
  and `termwiz/Cargo.toml` `08aadaeffa15e99da5ec01b2f86bffa2116f5d7675288ce2efd0db14519d50db`.
- `tar.exe` extracted PowerShell and the Python zip.
  On `wezterm.zip` it reported
  `wezterm-e832d45d26b047f17f607a567294bc98e1cbcf2e/docs/screenshots/wezterm-macos-background-blur.png: Truncated ZIP file`
  although the zip SHA-256 matched the host;
  the rerun used `Expand-Archive` for the source and WinLibs archives and exited 0.
  That first stage1 failure was superseded by the successful `stage1.log`.
- Rust stable 1.100.1 for `x86_64-pc-windows-gnu` was installed with the minimal profile by `rustup-init.exe`;
  `rustc 1.100.1 (20ddd0171 2026-11-25)` and `cargo 1.100.1 (3acc79c0c 2026-11-05)`
  used sysroot `C:\wtval\rustup\toolchains\1.100.1-x86_64-pc-windows-gnu`.
- WinLibs MinGW-w64 16.2.0 r3 (LLVM 23.1.3,
  UCRT,
  posix-seh) provided `C:\wtval\winlibs\mingw64\bin\gcc.exe`.
- PowerShell 7.7.1 ran from `C:\wtval\pwsh\pwsh.exe`.
  Python 3.13.11 came from the embeddable zip with `python313._pth` changed
  to list `Lib\site-packages` and enable `import site`;
  pip 26.3.1 installed `pywinpty` 3.1.2,
  `pyte` 0.8.2 and `wcwidth` 0.9.6;
  `vc_redist.x64.exe` exited 0.
  `cargo-nextest` 0.9.151 (6b3f99457 2026-11-02) reported host `x86_64-pc-windows-msvc`.
- `cargo fetch --locked` in `C:\wtval\wezterm` exited 0
  (`stage3-fetch.log`,
  guest transcript start 08:59:05 and end 09:00:28).
  The first fetch attempt failed because Windows PowerShell 5.1 with
  `$ErrorActionPreference='Stop'` treated cargo's stderr line `Updating crates.io index` as terminating;
  the rerun used `Continue` and completed the fetch.

Build and test results:

- Windows test commands in `C:\wtval\wezterm`
  (`keep/windows/out-run3/logs/`):
  - `cargo nextest run -p wezterm-term --locked --no-fail-fast` exited 0,
    `63 tests run: 63 passed, 0 skipped`,
    summary `0.353s` (`nextest-wezterm-term.log`).
  - `cargo nextest run -p termwiz --all-features --locked --no-fail-fast` exited 0,
    `42 tests run: 42 passed, 0 skipped`,
    summary `0.174s` (`nextest-termwiz.log`);
    the Linux container run reported 57 tests for the same selector.
  - `cargo nextest run -p wezterm-escape-parser --locked --no-fail-fast` exited 0,
    `15 tests run: 15 passed, 0 skipped`,
    summary `0.076s` (`nextest-escape-parser.log`).
  - `cargo test -p wezterm-term --doc --locked` exited 0 with 0 tests
    (`doctest-wezterm-term.log`).
  - `cargo test -p termwiz --all-features --doc --locked` exited 0 with 3 passed (`doctest-termwiz.log`).
  - `cargo nextest run --all --no-fail-fast --locked` exited 101
    (`nextest-all.log`).
    It failed in the `openssl-sys` 0.9.117 build script with
    `Command 'perl' not found. Is perl installed?` from `openssl-src` Configure.
    The upstream Windows workflow adds `C:\Strawberry\perl\bin` to PATH;
    this guest had no Perl,
    so the workspace-wide suite did not finish.
    The candidate crates above compiled and passed before that attempt.
- The stage4 driver ran from 09:00:42 to 09:03:51 guest time,
  including compilation and those command results.

Windows `pwsh` pseudo-console boundary:

- `keep/windows/scripts/conpty_capture.py` spawned `C:\wtval\pwsh\pwsh.exe` with
  `-NoLogo -NoProfile -NoExit -Command` running a startup command that imported `PSReadLine`.
  It defined a prompt printing a newline and `PS> ` and set `Set-PSReadLineOption -HistorySaveStyle SaveNothing`.
  Per case it used throwaway user profile and app-data folders and a working folder,
  `pywinpty` 3.1.2 for ConPTY,
  `PtyProcess.write` for text and keys,
  `PtyProcess.setwinsize` with 24 rows and 30 columns to resize,
  and `pyte.Screen` and `pyte.Stream` for the comparison rows.
- The first capture run,
  `keep/windows/out-run1/`,
  did not import PSReadLine:
  its `completion-listing` case had raw 665 bytes and cursor `(13, 1)` with no listing row.
- The second capture run,
  `keep/windows/out-run2/`,
  had the import fixed but the harness removed the case folder after creating the eight `alpha-N` files,
  so that case repeated raw 665 bytes and cursor `(13, 1)` with no listing row.
- The final run,
  `keep/windows/out-run3/`,
  created the files after the case folder and listed them:
  the six cases in `keep/windows/out-run3/conpty/cases/` were:
  - `typing` at 80 by 24:
    1123 raw bytes,
    cursor `(30, 1)`,
    row 2 `PS> Write-Output "hello world"`.
  - `wrapped-line` at 60 by 12:
    1933 raw bytes,
    cursor `(47, 2)`,
    row 2 `PS> Write-Output` plus 43 `x` characters,
    row 3 47 `x` characters.
  - `completion-listing` at 80 by 24:
    972 raw bytes,
    cursor `(15, 1)`,
    row 2 `PS> ls .\alpha-1`,
    row 3 `alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8`,
    row 5 `C:\wtval\conpty\cases\completion-listing\work\alpha-1`.
  - `clear-screen` at 80 by 24:
    1258 raw bytes,
    cursor `(7, 1)`,
    row 2 `PS> abc`.
  - `window-resize` at 80 by 24:
    1627 raw bytes,
    cursor `(8, 3)`,
    resize split at byte 1493 to 30 by 24,
    row 2 `PS> Write-Output yyyyyyyyyyyyy`,
    row 3 30 `y` characters,
    row 4 `yyyyyyy!`.
  - `bottom-row` at 80 by 8:
    575 raw bytes,
    cursor `(6, 7)`,
    rows 1 to 6 `15` to `20`,
    row 8 `PS> ok`.
- A Rust consumer crate in `C:\wtval\consumer`
  (`keep/windows/consumer/src/main.rs`) depended on `wezterm-term = { path = "../wezterm/term" }`;
  `cargo build` exited 0 in 56.69 s (`consumer-build.log`).
  Running it on `C:\wtval\conpty\cases` wrote `keep/windows/out-run3/conpty/comparison.txt`:
  all six cases reported `cursor_match=true`
  (`bottom-row` `(6,7)`,
  `clear-screen` `(7,1)`,
  `completion-listing` `(15,1)`,
  `typing` `(30,1)`,
  `window-resize` `(8,3)`,
  `wrapped-line` `(47,2)`),
  and zero rows were `TEXT-DIFF`.
  Every reported difference was `TRAILING-DIFF`:
  the candidate row omitted trailing blank padding that `pyte` pads to the screen width;
  visible text matched in every row (`consumer-run.log`).
- Scanning all six `raw.bin` files for `ESC [ s`,
  `ESC [ u`,
  `ESC [ a`,
  `ESC [ e`,
  `ESC 7` and `ESC 8` found zero occurrences of each;
  log `keep/windows/windows-raw-sequence-scan.txt`.

Cleanup:

- `mvm --backend libvirt destroy wtval-win-20261221-1` at
  `2026-12-21T09:13:12Z` reported `VM wtval-win-20261221-1 destroyed`,
  and `mvm --backend libvirt list` printed `no VMs found`.
- The private daemon process PID 2472867 exited after its idle timeout;
  `systemctl --user show` then reported `LoadState=not-found`,
  `ActiveState=inactive` and `MainPID=0`.
  The private runtime `/run/user/1000/wtv1` was removed,
  and no `wtval`,
  `wtv1`,
  `virtqemud` or `qemu-system` process remained.

### Deviations found during execution

- The container consumer crate needed a second network-enabled fetch phase
for its own dependency resolution:
`cargo fetch --manifest-path /work/boundary/consumer/Cargo.toml`
with `--network=host` exited 0 (`keep/logs/14-consumer-fetch.log`).
- Three harness runs preceded the final Linux comparison:
`run1` stopped at an unimplemented `reserved` case
(`keep/logs/10-boundary-harness.log`),
`run2` recorded the post-resize size as the initial size
(`keep/logs/16-boundary-consumer-run2.log`),
and `run3` is the final run recorded in section `Consumer boundary on Linux`.
All failed or superseded logs are kept under their own names in `keep/logs/`.
- `mvm`'s own attempt to start the session daemon was refused by the run's
command guard because its `systemd-run --user --unit=mvm-libvirt-session` lacked `TasksMax`,
  `CPUQuota` and `RuntimeMaxSec`
(`keep/logs/23-mvm-exec-verbose.log`,
`keep/logs/32-windows-setup3.log`).
The shared daemon was instead already running under another session's unit;
that unit was restarted by its owner during this run,
shutting off `wtval-20261220-3` before the Windows work could finish.

## Limits, open items and no recommendation

- No score,
  ranking,
  or recommendation is made in this file.
- The candidate is the screen-keeping part of the `wezterm` repository,
  `wezterm-term` at `term/`,
  not the published `termwiz` crate alone,
  because `termwiz` contains no terminal emulator screen model;
  the published `termwiz` `0.23.3` does not match repository HEAD and cannot be substituted for `wezterm-term`.
- Linux and Windows finalist validation ran;
  results are in sections `Linux execution in the container`,
  `Consumer boundary on Linux`,
  `Windows x64 validation run on 2026-12-21` and `Deviations found during execution`.
  The external execution manifest was executed with those deviations;
  runtime behavior claims rest on those logs and outputs.
- The Windows guest used the GNU target with WinLibs MinGW-w64 16.2.0
  because MSVC Build Tools were absent;
  upstream CI uses `x86_64-pc-windows-msvc` and release GUI builds.
  Candidate crates and the consumer boundary ran on Windows;
  MSVC linking and GUI release builds were not run.
- `cargo nextest run --all` exited 101 on both platforms without reaching candidate crate tests.
  Linux failed compiling `deps/freetype` `zlib/adler32.c` because the source archive has empty submodule folders;
  Windows failed in the `openssl-sys` 0.9.117 build script because the guest had no `perl`,
  which upstream CI supplies as Strawberry Perl.
  Targeted `wezterm-term`,
  `termwiz` and `wezterm-escape-parser` suites passed.
- The `unicode-width` parity requirement is not established and has source-visible divergences
  for U+17D8 and text-presentation sequences under the default Unicode version 9;
  a later decision must weigh those divergences or constrain the test inputs.
- The maintenance sample is limited to the skill's ten most recently updated issues and pull requests
  and ten merged pull requests at 2026-12-20;
  timeline label and assignment events,
  a dedicated security-report search,
  and full tracker history were not fetched.
- This file does not create or edit the vet report or any other evidence file,
  and it makes no adoption decision.
