# Evidence on git2 for reading Git status in a prompt (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
The vet report links this file,
and this file does not create or edit the vet report or any other evidence file.
Targeted source evidence is the stopping point:
no candidate build,
test,
binary,
script,
or status read was run by this task,
no timing was taken,
and the execution manifest in section "Execution manifest written and not run"
was not run.
Only the project declares work complete (rule `SGO`).

## What was done, checked and left open

- Done:
  read the Pi brief rules,
  the governing skill,
  the owner requirement record
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
  the Starship timeout troubleshooting record
  [`doc/troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md`](../troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md),
  the repository license decision record
  [`doc/decision/music-player-third-party-licenses.md`](../decision/music-player-third-party-licenses.md),
  and the readline evidence file for its record format;
  cloned `git2-rs` at tag `git2-0.21.0`,
  libgit2 at tag `v2.0.0` (its newest release),
  and libgit2 at tag `v1.9.8` (the installed system library and a 1.9.x release);
  read the git2 status,
  repository,
  branch,
  reference,
  stash,
  state,
  and build-script source;
  read the libgit2 status,
  diff,
  iterator,
  index,
  config,
  ignore,
  repository,
  refdb,
  stash,
  graph,
  submodule,
  and build-script source;
  read the installed `libgit2` package metadata;
  inspected `git2-rs` and `libgit2` tests,
  CI workflows,
  fuzzers,
  and changelogs;
  inspected repository metadata,
  issues,
  pull requests,
  and releases through `gh`;
  checked the Starship issue `#301` quotation named in the brief;
  and probed named settings in this checkout with plain `git`.
- Checked:
  every cited git2 and libgit2 source line against the cloned tree at its tag;
  every cited repository line against `main`;
  the tag commits and tag names;
  the license texts and installed package license;
  the native submodule commit and the version range in the build script;
  the measured settings of this checkout;
  and the screening gates and evidence-record fields the skill asks for.
- Left open:
  no build,
  test,
  benchmark,
  binary,
  script,
  or status read of the candidate was executed;
  no timing was measured,
  including any timing of `git2` or libgit2;
  the execution manifest was written and not run;
  the installed distro `libgit2` build recipe and its patches were not read;
  libgit2 `v1.9.3` (the vendored submodule commit) was not separately cloned,
  so its source lines are covered by the `v1.9.8` and `v2.0.0` trees only where the claim says so;
  linked worktree status behavior was not run;
  the open libgit2 `#7104` xdiff and linking-exception question is unresolved upstream;
  and no score,
  ranking,
  or recommendation was produced.
- Who did and checked:
  this Pi run wrote and checked this file;
  no second reviewer or independent check ran.
  No candidate code was executed by this task.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and version:
  the Rust crate `git2` at tag `git2-0.21.0`,
  version `0.21.0`,
  commit `dffaf272eb0e62ac15b74283c4e488252db9afc3`,
  with its `libgit2-sys` workspace member at version `0.18.4+1.9.3`,
  and its libgit2 source submodule pinned at commit
  `1affb8b19346c4f90e163a9a0364959ff1410f64`
  (tag `v1.9.3`).
  The newest libgit2 release cloned for this task is `v2.0.0`,
  commit `b12839275d3de04acc82014fd689c507afd8d416`.
  The installed system libgit2 is package `libgit2 1:1.9.8-1.1`,
  `x86_64_v4`,
  licensed `LicenseRef-GPL-2.0-only-with-linking-exception`,
  built 2026-12-15.
- Clone origins and paths:
  `https://github.com/rust-lang/git2-rs`,
  cloned with `--depth 1 --branch git2-0.21.0`
  into `~/temp/agent/pi-vet-git2-for-reading-git-status-in-a-prompt-1-scratch/git2-rs-git2-0.21.0`;
  `https://github.com/libgit2/libgit2`,
  cloned with `--depth 1 --branch v2.0.0`
  into `~/temp/agent/pi-vet-git2-for-reading-git-status-in-a-prompt-1-scratch/libgit2-v2.0.0`;
  and the same repository cloned with `--depth 1 --branch v1.9.8`
  into `~/temp/agent/pi-vet-git2-for-reading-git-status-in-a-prompt-1-scratch/libgit2-v1.9.8`.
  Clone paths are process records of where the read-only inspection ran,
  not lasting source references.
  In this file,
  references beginning `git2-0.21.0:`
  are relative to that git2-rs clone root,
  references beginning `v1.9.8:` or `v2.0.0:`
  are relative to the matching libgit2 clone root,
  and repository references begin with `doc/`,
  `package/`,
  or `.agents/`.
- Access date and host:
  2026-12-20,
  on CachyOS Linux,
  kernel `7.3.9-2-cachyos`,
  `x86_64`,
  in `~/Monochromatic`.
  No container or VM was used for this evidence task.
  Commands were read-only apart from the clones and `gh` metadata reads;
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
  this evidence task ran no candidate status read and measured no timing.

## Candidate ledger row

### git2, bindings to libgit2

- Candidate:
  the Rust crate `git2` version `0.21.0`
  and the libgit2 C library it binds.
- Discovery source:
  agent general knowledge and this repository's precedent,
  the planning record's section `What is still to choose`
  at [`doc/planning/bash-prompt-to-replace-starship.md:207-211`](../planning/bash-prompt-to-replace-starship.md)
  and section `Next step` at lines 236 to 239;
  no registry or web enumeration was run,
  the case the skill exempts from its discovery check-in.
- Base category:
  inspectable open-source local technology.
- Overlays:
  native and prebuilt binary boundary;
  human-auditability overlay for code that would run inside the prompt.
  The incumbent dependency replacement overlay is not applicable to a repository
  dependency removal;
  the high-trust credential/CI overlay is not applicable to a local read of
  repository state,
  while the optional network and credential features are recorded in section
  "License,
  dependency surface and build additions".
  Managed-service,
  proprietary,
  sensitive-data,
  and multi-platform browser-baseline overlays are not applicable and are
  recorded in section "Overlays and gates not applicable".
- Screening result:
  no screening hard gate is proven failed by the source,
  metadata,
  and installed package evidence;
  category fit,
  license for the combined LGPL-3.0-or-later program under the written
  linking exception,
  source availability,
  inspectability,
  native and build provenance on the upstream mapping,
  security boundary,
  reproducible validation path,
  and required Linux x86-64 platform pass,
  each with the limits recorded in its gate record;
  hard-constraint fit passes as a capability with recorded limits and no
  runtime validation;
  targeted source evidence is recorded in this file.
  Lifecycle:
  screened with targeted evidence recorded,
  not validated,
  not scored,
  and not recommended.

## Screening hard gates

### Category fit

- Candidate and version:
  `git2` `0.21.0` at tag `git2-0.21.0`,
  commit `dffaf272eb0e62ac15b74283c4e488252db9afc3`,
  binding `libgit2-sys` `0.18.4+1.9.3` and libgit2.
- Claim and decision relevance:
  the subject is a way for a Rust program to read the status of a Git working
  tree for a shell prompt;
  the candidate is a Rust library binding the libgit2 C library.
- Base gate and status:
  screening hard gate,
  category mismatch;
  pass.
- Primary source:
  `https://github.com/rust-lang/git2-rs/tree/git2-0.21.0`,
  `git2-0.21.0:README.md:1-12`,
  `git2-0.21.0:Cargo.toml:1-16`,
  and `git2-0.21.0:src/status.rs:12-35`.
- Source excerpts:

```text
// git2-0.21.0:README.md:1-6
# git2-rs

[Documentation](https://docs.rs/git2)

libgit2 bindings for Rust.
```

```rust
// git2-0.21.0:src/status.rs:12-18
/// Options that can be provided to `repo.statuses()` to control how the status
/// information is gathered.
pub struct StatusOptions {
    raw: raw::git_status_options,
    pathspec: Vec<CString>,
    ptrs: Vec<*const c_char>,
}
```

- Counterevidence and corroboration:
  the crate's `status` module and `Repository::statuses` expose the status
  operation directly;
  `git2-0.21.0:src/repo.rs:985-1001` calls `git_status_list_new`.
  No other responsibility is required for the status-reading category.
- Outcome:
  pass;
  the candidate is an inspectable local library for reading Git status in Rust,
  not a category mismatch.

### Hard-constraint fit

- Candidate and version:
  `git2` `0.21.0` with `libgit2-sys` `0.18.4+1.9.3` and libgit2 1.9.x;
  installed system libgit2 `1:1.9.8-1.1` is within its build script's
  accepted range.
- Claim and decision relevance:
  the owner requires asynchronous prompt segments,
  the first version shows Git status among its segments,
  the program is written in Rust,
  nothing stays running between prompts,
  and the Starship timeout incident requires that an unfinished status read
  not look like a finished clean read.
  The owner's Git status segment is named in the brief as
  "The stash,
  deleted,
  modified and untracked markers",
  beside "Folder and git branch".
- Base gate and status:
  screening hard gate,
  hard-constraint failure;
  pass as a source capability with recorded limits;
  no candidate status read or build was run.
- Primary source:
  owner requirement record
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
  section `What the owner requires`,
  lines 13 to 18 and 54 to 61,
  section `What is adopted from precedent`,
  lines 179 to 200,
  and the Starship timeout record,
  section `Root cause` and section `Symptom`.
- Source excerpts:

```text
# doc/planning/bash-prompt-to-replace-starship.md:13-18
- Asynchronous rendering:
  "A prompt should be (almost) completely async,
  even if displayed weirdly."
  And:
  "It's fine if the display is very broken - I know there has to be some sacrifices
  and I'm willing to sacrifice that for async."
```

```text
# doc/planning/bash-prompt-to-replace-starship.md:54-61
- The first version shows the folder and Git branch,
  Git status,
  the masked Google Cloud account with its region,
  a clock,
  the prompt character,
  the last command's duration,
  a tool's version and a shell marker:
  the owner chose every segment offered.
```

```text
# doc/planning/bash-prompt-to-replace-starship.md:187-192
- The program is written in Rust,
  with the release profile `before-enter` uses for a short start.
- Its configuration is `.jsonc` under `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/`,
  parsed with this repository's `monochromatic-jsonc-edit` and `serde`.
- Nothing stays running between prompts:
  what a prompt starts ends with that prompt.
```

- Source findings that bear on each constraint:
  - Rust:
    pass;
    `git2-0.21.0:Cargo.toml:1-5` declares the Rust crate `git2` version
    `0.21.0`,
    and `git2-0.21.0:src/status.rs` exposes `StatusOptions`,
    `Statuses`,
    and `StatusEntry`.
  - Deleted,
    modified and untracked markers:
    pass with the option limits in section "Status states reported and from
    what work".
    Per-file `Status` flags cover index and working-tree new,
    modified,
    deleted,
    renamed,
    typechange,
    unreadable,
    ignored and conflicted states.
    Untracked files are reported only when the caller sets
    `include_untracked(true)` or passes a null options pointer
    (`v1.9.8:src/libgit2/status.c:271-274`,
    `git2-0.21.0:src/status.rs:117-123`).
    `StatusOptions::new()` leaves the C flags at zero,
    so `Some(&mut StatusOptions::new())` without `include_untracked(true)`
    excludes untracked files.
  - Stash marker:
    pass as separate work;
    stash is not a `Status` flag.
    `git2-0.21.0:src/repo.rs:3110-3129` exposes `stash_foreach`,
    and `v1.9.8:src/libgit2/stash.c:1176-1217` reads `refs/stash` and its
    reflog and calls the callback per entry.
    The caller counts the callback calls.
  - Ahead and behind:
    separate work;
    `git2-0.21.0:src/repo.rs:2697-2716` exposes `graph_ahead_behind`,
    and `v1.9.8:src/libgit2/graph.c:146-175` walks commits from both
    tips with a revwalk.
    It is not part of the status list.
  - Branch or detached HEAD:
    separate work;
    `git2-0.21.0:src/repo.rs:823-830` exposes `head()`,
    `:868-878` exposes `head_detached()`,
    and `git2-0.21.0:src/reference.rs:229-248` exposes `shorthand()` and
    `target()`.
  - Operation in progress:
    separate work;
    `git2-0.21.0:src/repo.rs:481-507` exposes `state()` with merge,
    revert,
    cherry-pick,
    bisect,
    rebase and apply-mailbox variants,
    backed by marker-file checks at
    `v1.9.8:src/libgit2/repository.c:3699-3736`.
  - Asynchronous display:
    the status operation is a synchronous blocking call from Rust to
    `git_status_list_new`;
    `git2-0.21.0:src/repo.rs:991-1001` returns only after the C function
    returns,
    and `v1.9.8:src/libgit2/status.c:261-393` computes both diffs and the
    paired vector before returning.
    The candidate supplies no async executor and no cancellation callback;
    a prompt program must run it off the display path itself
    (a thread,
    a child process,
    or another isolation boundary),
    and any result from an abandoned read is not returned.
    This is a recorded limit,
    not a claim that the candidate prevents asynchronous prompt behavior.
  - Nothing stays running:
    the candidate is a library with no daemon or background service;
    the caller chooses whether a process or thread per prompt exists.
  - Unfinished versus finished read:
    the API returns `Ok(Statuses)` or `Err(Error)` only;
    `v1.9.8:src/libgit2/status.c:380-392` frees the whole status list on
    error;
    there is no partial list and no finished/unfinished flag.
    A caller that wants a deadline must impose it outside this API and
    discard an abandoned result.
    The Starship incident shows why a caller must not present an abandoned
    scan as clean;
    this candidate's API gives the caller no in-band completion marker.
- Corroboration and counterevidence:
  the candidate does not itself make a prompt async,
  and it does not return stash,
  ahead/behind,
  branch name,
  or in-progress operation state from one status call;
  those are separate source calls the prompt program would make.
  No hard-constraint failure is proven for a Rust program that calls the
  library on its own thread or process,
  and no runtime timing or display test was performed here.
- Outcome:
  hard gate,
  pass with recorded limits;
  it reads the working-tree states required for the Git status segment,
  with separate calls for stash,
  upstream,
  branch,
  and operation state,
  and with no cancellation or partial-result API;
  not validated and not scored.

### License and terms

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.3` submodule source and `v1.9.8` installed library,
  and libgit2 `v2.0.0` newest release.
- Claim and decision relevance:
  the repository's license is `LGPL-3.0-or-later`
  (`LICENSE:1-4`,
  `package/before-enter/cli/Cargo.toml:22`),
  so the candidate's license and the terms of its bundled native components
  must permit distribution inside that program.
- Base gate and status:
  screening hard gate,
  incompatible license or terms;
  pass for linking under the written libgit2 linking exception,
  with recorded limits for vendoring and notice obligations.
- Primary source:
  repository `LICENSE:1-4`,
  `package/before-enter/cli/Cargo.toml:22`,
  `git2-0.21.0:Cargo.toml:5`,
  `git2-0.21.0:libgit2-sys/Cargo.toml:8`,
  `git2-0.21.0:README.md:65-74`,
  `v1.9.8:COPYING:1-23`,
  `v1.9.8:README.md:565-573`,
  `v1.9.8:deps/xdiff/xdiff.h:1-20`,
  `v1.9.8:deps/xdiff/xhistogram.c:1-10`,
  `v1.9.8:deps/pcre2/LICENCE.md:1-20`,
  `v2.0.0:COPYING:1-23`,
  `v2.0.0:README.md:565-573`,
  `v2.0.0:deps/xdiff/xdiff.h:1-20`,
  `v2.0.0:deps/llhttp/LICENSE-MIT:1-8`,
  `v2.0.0:deps/zlib/LICENSE:1-25`,
  and repository decision record
  [`doc/decision/music-player-third-party-licenses.md:241-243`](../decision/music-player-third-party-licenses.md).
- Source excerpts:

```text
# LICENSE:1-4
                   GNU LESSER GENERAL PUBLIC LICENSE
                       Version 3, 29 June 2007

 Copyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>
```

```text
# v1.9.8:COPYING:4-19
 Note that the only valid version of the GPL as far as this project
 is concerned is _this_ particular version of the license (ie v2, not
 v2.2 or v3.x or whatever), unless explicitly otherwise stated.

----------------------------------------------------------------------

			LINKING EXCEPTION

 In addition to the permissions in the GNU General Public License,
 the authors give you unlimited permission to link the compiled
 version of this library into combinations with other programs,
 and to distribute those combinations without any restriction
 coming from the use of this file.  (The General Public License
 restrictions do apply in other respects; for example, they cover
 modification of the file, and distribution when not linked into
 a combined executable.)
```

```text
# v1.9.8:README.md:568-571
`libgit2` is under GPL2 **with linking exception**. This means you can
link to and use the library from any program, proprietary or open source;
paid or gratis. However, if you modify libgit2 itself, you must distribute
the source to your modified version of libgit2.
```

```text
# v1.9.8:deps/xdiff/xdiff.h:5-10
 *  This library is free software; you can redistribute it and/or
 *  modify it under the terms of the GNU Lesser General Public
 *  License as published by the Free Software Foundation; either
 *  version 2.1 of the License, or (at your option) any later version.
 *
 *  This library is distributed in the hope that it will be useful,
```

```text
# doc/decision/music-player-third-party-licenses.md:241-243
GPL-2.0-only,
the SSPL,
and licenses with field-of-use or non-commercial limits can never be added.
```

- Findings:
  - The Rust crates `git2` and `libgit2-sys` each declare
    `MIT OR Apache-2.0`
    (`git2-0.21.0:Cargo.toml:5`,
    `git2-0.21.0:libgit2-sys/Cargo.toml:8`),
    which the repository decision record accepts as compatible with
    GPL version 3 and therefore LGPL version 3
    (`doc/decision/music-player-third-party-licenses.md:225-236`).
  - The libgit2 C library itself is `GPL-2.0-only` with the linking
    exception quoted in `COPYING:10-19` and `README.md:568-571`.
    The installed package reports the same as
    `LicenseRef-GPL-2.0-only-with-linking-exception`.
    The exception grants unlimited permission to link the compiled library
    into combinations with other programs and to distribute those combinations
    without restriction coming from libgit2's GPL terms;
    modifications to libgit2 and distribution not linked into a combined
    executable remain under GPL version 2 terms.
  - Bundled dependencies carry their own terms:
    xdiff source headers declare `LGPL-2.1-or-later`
    except `xhistogram.c` under the Eclipse Distribution License 1.0
    (`v1.9.8:deps/xdiff/xhistogram.c:1-10`);
    bundled llhttp is MIT,
    the tag's bundled PCRE release 8 is under its BSD licence;
    its text is `deps/pcre/LICENCE` at `v1.9.3`,
    read through GitHub,
    bundled pcre2 in `v1.9.8` is `BSD-3-Clause WITH PCRE2-exception`,
    bundled zlib has the zlib license,
    and the Windows-only winhttp dependency has GPL and LGPL texts.
    libgit2 `v2.0.0` adds bundled reftable under a BSD license.
  - Open libgit2 issue `#7104`,
    "The COPYING file does not mention xdiff which is LGPL.
    And questioning the linking exception..",
    read on 2026-12-20,
    reports that `COPYING` does not list xdiff and that a static build would
    carry xdiff's LGPL obligations;
    an issue comment dated 2026-12-17 says the same for `v1.9.7`.
    The issue is open,
    and this file records the source headers and the unresolved question
    rather than deciding it.
  - The repository decision record's desktop allow-list says `GPL-2.0-only`
    can never be added
    (`doc/decision/music-player-third-party-licenses.md:239-243`).
    That record is in the music-player desktop crate context;
    libgit2's installed expression is a linking-exception license,
    not plain `GPL-2.0-only`,
    and the repository's own program is LGPL-3.0-or-later.
- Counterevidence and corroboration:
  the linking exception and the installed package metadata agree that linking
  a program to libgit2 is permitted;
  the xdiff headers and open issue `#7104` show that a vendored static build
  also carries LGPL-2.1-or-later obligations and notice work;
  `COPYING` does not list xdiff,
  so any notices generated for a release must take the license from the source
  headers or wait for the upstream answer.
- Outcome:
  pass for linking under libgit2's written linking exception,
  with recorded limits:
  libgit2 C source is `GPL-2.0-only` with that exception,
  bundled xdiff is `LGPL-2.1-or-later` with an open documentation question,
  and a vendored copy needs its own notice and license review;
  not legal advice and not a decision record.

### Required source availability

- Candidate and version:
  `git2` `0.21.0` tag `git2-0.21.0` at
  commit `dffaf272eb0e62ac15b74283c4e488252db9afc3`;
  `libgit2-sys` submodule gitlink
  `1affb8b19346c4f90e163a9a0364959ff1410f64` (tag `v1.9.3`);
  libgit2 `v2.0.0` commit `b12839275d3de04acc82014fd689c507afd8d416`
  and `v1.9.8` commit `22ebbe6b04048de51b74d4735de48503f9f3a7b6`.
- Claim and decision relevance:
  the crate and its native library source must be available for inspection
  and for later validation.
- Base gate and status:
  screening hard gate,
  required source unavailable;
  pass with the submodule checkout limit recorded.
- Primary source:
  `https://github.com/rust-lang/git2-rs`,
  `https://github.com/libgit2/libgit2`,
  `git2-0.21.0:.gitmodules:1-3`,
  and the clone command records in section "Upstream source and version
  provenance".
- Clone command records:

```text
# run from ~/temp/agent/pi-vet-git2-for-reading-git-status-in-a-prompt-1-scratch
gh repo clone rust-lang/git2-rs git2-rs-git2-0.21.0 -- --depth 1 --branch git2-0.21.0
gh repo clone libgit2/libgit2 libgit2-v2.0.0 -- --depth 1 --branch v2.0.0
gh repo clone libgit2/libgit2 libgit2-v1.9.8 -- --depth 1 --branch v1.9.8
```

- Findings:
  - `git2-rs` tag `git2-0.21.0` is commit
    `dffaf272eb0e62ac15b74283c4e488252db9afc3`,
    dated 2026-05-18;
    `git describe --tags --exact-match` printed `git2-0.21.0`.
  - libgit2 tag `v2.0.0` is commit
    `b12839275d3de04acc82014fd689c507afd8d416`,
    dated 2026-12-19;
    `git describe --tags --exact-match` printed `v2.0.0`.
  - libgit2 tag `v1.9.8` is commit
    `22ebbe6b04048de51b74d4735de48503f9f3a7b6`,
    dated 2026-12-14;
    `git describe --tags --exact-match` printed `v1.9.8`.
  - The git2-rs tag tree records
    `160000 commit 1affb8b19346c4f90e163a9a0364959ff1410f64 libgit2-sys/libgit2`
    in `git2-0.21.0:.gitmodules:1-3`.
    The shallow clone did not check out the submodule,
    so `git2-rs-git2-0.21.0/libgit2-sys/libgit2` is empty in this clone.
    The libgit2 source was read from the separate `v1.9.8` and `v2.0.0`
    clones.
  - GitHub metadata read on 2026-12-20 shows
    `git2-0.22.0-rc.1` at commit
    `b6cc67970864e713be300287a8a5478135fa406c`
    and `libgit2-sys-0.18.9+1.9.8` at commit
    `e70361a89da19dac5225530639a147e78d3081fd`;
    the stable release tag is `git2-0.21.0`.
- Counterevidence and corroboration:
  the libgit2 upstream repository and tags are public;
  the repository's `v2.0.0` release is newer than the pinned `v1.9.3`
  submodule;
  no source is missing for the read claims,
  but the exact vendored `v1.9.3` tree is not checked out in the git2 clone
  and was not read line by line.
- Outcome:
  pass;
  source is available at tags and commits;
  the vendored submodule checkout and `v1.9.3` line-level inspection remain
  recorded limits.

### High-trust inspectability

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` and `v2.0.0` source trees.
- Claim and decision relevance:
  the candidate would run inside the user's prompt and read the user's
  repository,
  so its relevant code must be inspectable and not proprietary.
- Base gate and status:
  screening hard gate,
  high-trust code proprietary or uninspectable;
  pass for source inspectability.
- Primary source:
  `https://github.com/rust-lang/git2-rs`,
  `https://github.com/libgit2/libgit2`,
  `git2-0.21.0:src/status.rs`,
  `git2-0.21.0:src/repo.rs:985-1001`,
  `v1.9.8:src/libgit2/status.c`,
  `v1.9.8:src/libgit2/diff_generate.c`,
  and `v1.9.8:src/libgit2/iterator.c`.
- Findings:
  - All Rust bindings and the libgit2 C source for status,
    diff,
    index,
    iterator,
    config,
    ignore,
    repository,
    refdb,
    stash,
    graph,
    and submodule paths are readable source.
  - The native build path compiles or links inspectable C source:
    `git2-0.21.0:libgit2-sys/build.rs:121-125` may initialize a Git submodule
    when the C source is missing,
    and `:148-187` compiles libgit2,
    llhttp,
    xdiff and pcre sources with `cc`.
  - There is no proprietary component in the status path.
- Counterevidence and corroboration:
  the crate's default features are empty
  (`git2-0.21.0:Cargo.toml:53-57`),
  so optional network and credential bindings are not enabled by default;
  the installed system libgit2 is a distro binary whose build recipe was not
  read,
  recorded in the native and build provenance gates.
- Outcome:
  pass;
  the relevant source is inspectable.

### Native and prebuilt provenance

- Candidate and version:
  `git2` `0.21.0` with `libgit2-sys` `0.18.4+1.9.3`;
  vendored libgit2 source submodule at commit
  `1affb8b19346c4f90e163a9a0364959ff1410f64` (tag `v1.9.3`);
  installed system package `libgit2 1:1.9.8-1.1`,
  `x86_64_v4`.
- Claim and decision relevance:
  the candidate compiles or links a native C library,
  so source-to-artifact mapping and prebuilt provenance are required.
- Base gate and status:
  screening hard gate,
  native,
  Wasm or prebuilt provenance not mappable;
  pass on the upstream source mapping and installed package metadata,
  with recorded limits.
- Primary source:
  `git2-0.21.0:libgit2-sys/Cargo.toml:1-33`,
  `git2-0.21.0:libgit2-sys/build.rs:7-125`,
  `git2-0.21.0:libgit2-sys/build.rs:148-187`,
  `v1.9.8:COPYING:1-23`,
  and the installed package records below.
- Command and output records:

```text
# run in ~/Monochromatic on 2026-12-20
pkg-config --modversion libgit2
1.9.8
# exit 0
```

```text
# pacman -Qi libgit2 (selected fields), 2026-12-20
Name            : libgit2
Version         : 1:1.9.8-1.1
Architecture    : x86_64_v4
Licenses        : LicenseRef-GPL-2.0-only-with-linking-exception
Depends On      : libgcc  glibc  llhttp  zlib  libssh2  libssh2.so=1-64  openssl  libcrypto.so=4-64  libssl.so=4-64  pcre2  libpcre2-8.so=0-64
Installed From  : cachyos-extra-znver4
Build Date      : Tue Dec 15 07:37:41 2026
```

```text
# library files observed on 2026-12-20
/usr/lib/libgit2.so -> libgit2.so.1.9
/usr/lib/libgit2.so.1.9 -> libgit2.so.1.9.8
/usr/lib/libgit2.so.1.9.8
```

- Findings:
  - The tag's `libgit2-sys` manifest says
    `version = "0.18.4+1.9.3"` and `links = "git2"`
    (`git2-0.21.0:libgit2-sys/Cargo.toml:1-8`).
    Its changelog says it updated to libgit2 `1.9.3`
    (`git2-0.21.0:libgit2-sys/CHANGELOG.md:3-9`).
  - `libgit2-sys/build.rs` probes system libgit2 with
    `range_version = "1.9.3".."1.10.0"`
    (`:12`),
    returns early when a system library is found unless the `vendored` or
    `zlib-ng-compat` feature is active
    (`:112-117`),
    and otherwise compiles the vendored C sources
    (`:119-187`).
    On this machine `pkg-config --modversion libgit2` answers `1.9.8`,
    so a default build would dynamically link the system libgit2 1.9.8;
    a `vendored-libgit2` build would compile the pinned 1.9.3 submodule.
  - When vendoring and `libgit2/src` is absent,
    the build script runs `git submodule update --init libgit2`
    (`git2-0.21.0:libgit2-sys/build.rs:121-125`).
    That is a build-time subprocess that can need network access;
    it is not part of a status read.
  - The build script writes a `git2_features.h` with
    `GIT_THREADS 1`,
    `GIT_TRACE 1`,
    `GIT_HTTPPARSER_BUILTIN 1`,
    `GIT_USE_NSEC 1` on non-Android,
    `GIT_IO_POLL 1`,
    `GIT_IO_SELECT 1`,
    and `GIT_SHA1_COLLISIONDETECT 1`
    (`git2-0.21.0:libgit2-sys/build.rs:213-305`).
  - The installed system package names its distro dependencies:
    `libgcc`,
    `glibc`,
    `llhttp`,
    `zlib`,
    `libssh2`,
    `openssl`,
    `pcre2`.
    Its build recipe and distro patch set were not read.
  - The newest libgit2 release `v2.0.0` is not accepted by the `0.21.0`
    build script range:
    its `git_status_options` layout and status API changed in `v2.0.0`
    (`v2.0.0:include/git2/status.h:264-319`,
    `v2.0.0:docs/changelog.md:38-43`),
    and the installed system library is 1.9.8.
- Counterevidence and corroboration:
  the installed package license and version are consistent with the 1.9.x
  source tree;
  the crate's `v1.9.3` submodule is older than installed `1.9.8`,
  and the repository also has later `libgit2-sys` tags such as
  `libgit2-sys-0.18.9+1.9.8`
  (`e70361a89da19dac5225530639a147e78d3081fd`,
  2026-12-16),
  which is semver-compatible with the `0.18.4` requirement but was not
  resolved by this task.
- Outcome:
  pass on the upstream source mapping and observed system package;
  recorded limits:
  distro build recipe unread,
  vendored `v1.9.3` source not separately read line by line,
  and a downstream Cargo resolution could select a later `0.18.x`
  `libgit2-sys` release than the tag's workspace member.

### Build provenance

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.3` submodule commit
  `1affb8b19346c4f90e163a9a0364959ff1410f64`,
  installed system libgit2 `1:1.9.8-1.1`.
- Claim and decision relevance:
  build provenance must be known for the native C code and for any later
  execution manifest.
- Base gate and status:
  screening hard gate,
  build provenance unknown;
  pass on upstream tagged source and build-script mapping,
  with the distro recipe unread.
- Primary source:
  `git2-0.21.0:libgit2-sys/build.rs:7-125`,
  `git2-0.21.0:libgit2-sys/Cargo.toml:1-33`,
  `git2-0.21.0:libgit2-sys/CHANGELOG.md:3-9`,
  `v1.9.8:COPYING:1-23`,
  and `v2.0.0:docs/changelog.md:1-43`.
- Findings:
  - The vendored source commit is pinned by the git submodule gitlink
    `1affb8b19346c4f90e163a9a0364959ff1410f64`,
    which GitHub reports as tag `v1.9.3` and commit subject
    "Final final v1.9.3 updates (#7250)" dated 2026-05-04.
  - libgit2 `v2.0.0` release notes record SHA256 support,
    reftables support,
    the new `git_status_workdir` API,
    and that `git_status_list_new` and `git_status_foreach` are deprecated
    (`v2.0.0:docs/changelog.md:27-43`).
  - The build script invokes `cc` for the C sources and may invoke
    `git submodule update --init libgit2` if vendoring source is absent
    (`git2-0.21.0:libgit2-sys/build.rs:121-125, 305`);
    no checksum file or downloaded binary is named by the crate.
  - The installed package metadata gives version `1:1.9.8-1.1`,
    build date 2026-12-15,
    and build source repository `cachyos-extra-znver4`;
    its exact PKGBUILD and patches were not read.
- Counterevidence and corroboration:
  both upstream repositories are public Git repositories with tagged
  commits;
  the installed 1.9.8 package is newer than the pinned 1.9.3 submodule,
  and the newest upstream release is 2.0.0,
  so the exact binary or vendored artifact depends on which build path a
  later task chooses.
- Outcome:
  pass on upstream provenance;
  distro build recipe and exact `v1.9.3` line-level source remain recorded
  limits for later validation.

### Security boundary

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` and `v2.0.0`.
- Claim and decision relevance:
  the candidate reads a local repository and runs in the user's prompt;
  its file-system,
  parser,
  native-memory,
  credential and process boundaries must be establishable.
- Base gate and status:
  screening hard gate,
  security boundary required by the use cannot be established;
  pass for local status reading with the native-memory and open-question limits
  recorded.
- Primary source:
  `git2-0.21.0:src/status.rs:68-236`,
  `git2-0.21.0:src/repo.rs:985-1001`,
  `v1.9.8:src/libgit2/status.c:261-393`,
  `v1.9.8:src/libgit2/diff_generate.c:628-724`,
  `v1.9.8:src/libgit2/diff_generate.c:803-930`,
  `v1.9.8:src/libgit2/iterator.c:1399-1465`,
  `v1.9.8:src/libgit2/config_file.c:825-830`,
  and `git2-0.21.0:Cargo.toml:18-60`.
- Findings:
  - A status read reads repository metadata and worktree files:
    config,
    refs and HEAD,
    index,
    object database,
    ignore files,
    and worktree directory entries and contents when hashing.
    It does not execute a shell command or open a network connection in the
    status path;
    the only `git` process call found in the candidate source is the build
    script's submodule initialization,
    not the status path
    (`git2-0.21.0:libgit2-sys/build.rs:121-125`).
  - The library's credential helper code can run commands,
    but it is behind the `cred` feature and not used by status
    (`git2-0.21.0:src/cred.rs:336-419`,
    `git2-0.21.0:Cargo.toml:53-57`).
  - The C code parses repository-controlled data with manual memory
    management;
    untrusted repositories are a parser and memory-safety boundary,
    not a sandboxed one.
    libgit2 publishes a security policy at
    `v1.9.8:SECURITY.md:1-14`,
    and `v1.9.8:docs/changelog.md:1-75` records several security fixes in the
    1.9.8 release.
  - Optional `status` options can write the index:
    `GIT_STATUS_OPT_UPDATE_INDEX` sets `GIT_DIFF_UPDATE_INDEX` and
    `git_diff_index_to_workdir` writes the index when changed
    (`v1.9.8:src/libgit2/status.c:326-327`,
    `v1.9.8:src/libgit2/diff_generate.c:1493-1495`);
    the default has no update-index flag.
  - Config loading can follow `include.path` and conditional includes
    (`v1.9.8:src/libgit2/config_file.c:825-830`),
    so a repository config can point libgit2 at other local config files;
    the local user's repository and home config are the trust boundary.
- Counterevidence and corroboration:
  the status path has no process spawn or network client;
  native C memory safety remains a boundary,
  and the xdiff license question is a distribution term rather than a
  runtime privilege.
- Outcome:
  pass for local read-only status use with recorded limits;
  no runtime security test was performed.

### Reproducible validation path

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` and `v2.0.0`.
- Claim and decision relevance:
  there must be an inspectable path to reproduce the candidate's build and
  behavior validation.
- Base gate and status:
  screening hard gate,
  reproducible validation has no inspectable path;
  pass on the existence of an inspectable upstream test,
  CI and build path;
  no build or test was run by this task.
- Primary source:
  `git2-0.21.0:.github/workflows/main.yml:1-70`,
  `git2-0.21.0:tests/end_to_end.rs:245-386`,
  `git2-0.21.0:src/status.rs:368-433`,
  `v1.9.8:docs/contributing.md`,
  `v1.9.8:docs/conventions.md:1-80`,
  `v1.9.8:ci/build.sh:78-79`,
  and `v1.9.8:ci/test.sh:474-481`.
- Findings:
  - `git2-rs` CI runs `cargo test --locked`,
    `cargo test --features https,ssh`,
    `cargo test --features unstable-sha256 -- --test-threads=1`,
    `cargo test --features https,ssh,unstable-sha256`,
    `cargo test -p git2-curl`,
    `cargo run -p systest`,
    `cargo run -p systest --features unstable-sha256`,
    and `cargo fmt -- --check`
    over a stable/beta/nightly/macOS/Windows matrix
    (`git2-0.21.0:.github/workflows/main.yml:11-53`).
  - libgit2 CI configures `-DENABLE_WERROR=ON`
    and builds tests,
    examples and standalone fuzzers
    (`v1.9.8:ci/build.sh:78-79`),
    runs a platform matrix including Linux gcc/clang,
    macOS,
    Windows,
    memory/address/undefined/thread sanitizers,
    valgrind or leak checks,
    and fuzzers when selected
    (`v1.9.8:.github/workflows/main.yml:24-186`,
    `v1.9.8:ci/test.sh:474-481`).
  - The execution manifest in section
    "Execution manifest written and not run" records the commands and
    isolation a later task would use;
    this evidence task executed none of them.
- Counterevidence and corroboration:
  a path exists in source and CI configuration;
  validating the installed `1.9.8` library and the pinned `1.9.3` submodule
  remains unrun.
- Outcome:
  pass on an inspectable validation path;
  execution is a separate task and this file stops before it.

### Required platform

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` and `v2.0.0`;
  host Linux `7.3.9-2-cachyos`,
  `x86_64`.
- Claim and decision relevance:
  the measured deployment context is Linux x86-64 (CachyOS);
  Windows and macOS are outside this task.
- Base gate and status:
  screening hard gate,
  required platform or browser unsupported;
  pass on Linux x86-64 source and package evidence,
  with no build or run performed.
- Primary source:
  `git2-0.21.0:.github/workflows/main.yml:11-28`,
  `git2-0.21.0:libgit2-sys/build.rs:127-207`,
  `v1.9.8:docs/differences-from-git.md:1-40`,
  `v1.9.8:.github/workflows/main.yml:24-74`,
  and the installed package architecture `x86_64_v4`.
- Findings:
  - The crate and libgit2 CI matrices include Linux x86-64,
    macOS and Windows;
    the build script selects Unix and Linux compilation paths
    (`git2-0.21.0:libgit2-sys/build.rs:192-206`).
  - The installed libgit2 package is `x86_64_v4`,
    and the host `uname -srm` printed
    `Linux 7.3.9-2-cachyos x86_64`.
  - No build,
    status read or platform test was run on any platform.
- Counterevidence and corroboration:
  libgit2 documents behavior differences from Git,
  including path trailing slashes and Windows junction points
  (`v1.9.8:docs/differences-from-git.md:1-40`);
  Windows and macOS claims were not tested here.
- Outcome:
  pass on Linux x86-64;
  Windows and macOS are out of scope and untested.

## Overlays and gates not applicable

- Managed service and SaaS gates:
  not applicable;
  `git2` and libgit2 are local library software with no hosted service.
- Proprietary local technology:
  not applicable;
  the candidate is open source with inspectable Rust and C source.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention and geography:
  not applicable to a local status read;
  the library contains optional credential and network code behind features,
  but the status path reads local repository state and starts no network
  client.
- Multi-platform and browser baseline:
  not applicable to this task's Linux x86-64 deployment context;
  Windows and macOS are out of scope.
- Incumbent dependency replacement:
  not applicable;
  this is a capability choice for a new prompt program,
  not removal of a repository dependency.
- NDA-only evidence:
  not used;
  upstream source,
  licenses,
  package metadata,
  repository metadata,
  issues and pull requests were read publicly.
- Human-auditability overlay:
  applicable to code that would run inside the prompt;
  measurements are recorded in section
  "Human-auditability measurements".

## Upstream source and version provenance

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.3` submodule,
  libgit2 `v1.9.8` installed/system source clone,
  libgit2 `v2.0.0` newest release clone.
- Primary URLs:
  `https://github.com/rust-lang/git2-rs/releases/tag/git2-0.21.0`,
  `https://github.com/rust-lang/git2-rs/tree/git2-0.21.0`,
  `https://github.com/libgit2/libgit2/releases/tag/v2.0.0`,
  `https://github.com/libgit2/libgit2/releases/tag/v1.9.8`,
  and `https://github.com/libgit2/libgit2/releases/tag/v1.9.3`.
- Revision records:

```text
# git log -1 in each clone, 2026-12-20
git2-rs-git2-0.21.0  dffaf272eb0e62ac15b74283c4e488252db9afc3  2026-05-18T15:43:48Z  Merge pull request #1256 from weihanglo/changelog
libgit2-v2.0.0       b12839275d3de04acc82014fd689c507afd8d416  2026-12-19T18:00:44Z  v2.0: more changelog typos and errors
libgit2-v1.9.8       22ebbe6b04048de51b74d4735de48503f9f3a7b6  2026-12-14T18:15:25Z  v1.9.8: update version numbers
```

```text
# tag records from git describe and GitHub metadata, 2026-12-20
git2-rs-git2-0.21.0  git2-0.21.0
libgit2-v2.0.0       v2.0.0
libgit2-v1.9.8       v1.9.8
git2-rs tag git2-0.22.0-rc.1  b6cc67970864e713be300287a8a5478135fa406c  2026-12-05T13:13:19Z
libgit2-sys tag libgit2-sys-0.18.9+1.9.8  e70361a89da19dac5225530639a147e78d3081fd  2026-12-16T16:14:18Z
libgit2 tag v1.9.3  1affb8b19346c4f90e163a9a0364959ff1410f64  2026-05-04T21:25:59Z
```

- Which libgit2 the crate builds or links:
  - The tag's `git2` manifest requires `libgit2-sys` version `0.18.4`
    (`git2-0.21.0:Cargo.toml:23`).
    The tag's workspace `libgit2-sys` is version `0.18.4+1.9.3`
    and its submodule gitlink is tag `v1.9.3`
    (`git2-0.21.0:libgit2-sys/Cargo.toml:1-8`,
    `git2-0.21.0:libgit2-sys/CHANGELOG.md:3-9`).
  - The build script accepts system libgit2 in `1.9.3..1.10.0`
    (`git2-0.21.0:libgit2-sys/build.rs:12`).
    On this machine `pkg-config --modversion libgit2` prints `1.9.8`,
    so the default build links the system libgit2 1.9.8 dynamically;
    `vendored-libgit2` compiles the pinned `v1.9.3` C source statically,
    and `LIBGIT2_NO_VENDOR` forces the system library
    (`git2-0.21.0:libgit2-sys/build.rs:91-117`,
    `git2-0.21.0:README.md:28-43`).
  - The newest libgit2 release `v2.0.0` is outside that build script's
    accepted range and changes the status options ABI;
    `git2` `0.21.0` does not link it.
    The pre-release tag `git2-0.22.0-rc.1` names
    `libgit2-sys` `=0.19.0-rc.1`,
    whose manifest version is
    `0.19.0-rc.1+2.0.0-rc.1`;
    that is not the newest stable release.
- Counterevidence and corroboration:
  GitHub has no GitHub Release objects for `git2-rs`
  (`gh api repos/rust-lang/git2-rs/releases/latest` returned HTTP 404),
  so its tags are the release identities;
  libgit2 GitHub releases list `v2.0.0` as latest and `v1.9.8` as prior
  published 2026-12-15;
  the installed package is `1:1.9.8-1.1`,
  newer than the tag's `v1.9.3`
  submodule.
- Outcome:
  upstream versions and clone identities are recorded;
  the crate's default path on this machine is system libgit2 1.9.8,
  its vendored path is pinned libgit2 1.9.3,
  and newest upstream libgit2 is 2.0.0,
  which the stable crate cannot link.

## Status states reported and from what work

### Per-file flags and the two diffs

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` source and `v2.0.0` newest source.
- Claim and decision relevance:
  the prompt's Git status segment needs deleted,
  modified,
  untracked,
  staged and conflict states,
  and the prompt must know which marker each flag represents.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `git2-0.21.0:src/lib.rs:1040-1078`,
  `git2-0.21.0:src/status.rs:239-352`,
  `v1.9.8:include/git2/status.h:34-52`,
  `v1.9.8:src/libgit2/status.c:25-118`,
  `v1.9.8:src/libgit2/status.c:261-393`,
  `v2.0.0:include/git2/status.h:34-52`,
  and `v2.0.0:src/libgit2/status.c:25-118`.
- Source excerpts:

```rust
// git2-0.21.0:src/lib.rs:1050-1077
        const INDEX_NEW = raw::GIT_STATUS_INDEX_NEW as u32;
        const INDEX_MODIFIED = raw::GIT_STATUS_INDEX_MODIFIED as u32;
        const INDEX_DELETED = raw::GIT_STATUS_INDEX_DELETED as u32;
        const INDEX_RENAMED = raw::GIT_STATUS_INDEX_RENAMED as u32;
        const INDEX_TYPECHANGE = raw::GIT_STATUS_INDEX_TYPECHANGE as u32;

        const WT_NEW = raw::GIT_STATUS_WT_NEW as u32;
        const WT_MODIFIED = raw::GIT_STATUS_WT_MODIFIED as u32;
        const WT_DELETED = raw::GIT_STATUS_WT_DELETED as u32;
        const WT_TYPECHANGE = raw::GIT_STATUS_WT_TYPECHANGE as u32;
        const WT_RENAMED = raw::GIT_STATUS_WT_RENAMED as u32;
        const WT_UNREADABLE = raw::GIT_STATUS_WT_UNREADABLE as u32;

        const IGNORED = raw::GIT_STATUS_IGNORED as u32;
        const CONFLICTED = raw::GIT_STATUS_CONFLICTED as u32;
```

```c
// v1.9.8:src/libgit2/status.c:29-51
	switch (head2idx->status) {
	case GIT_DELTA_ADDED:
	case GIT_DELTA_COPIED:
		st = GIT_STATUS_INDEX_NEW;
		break;
	case GIT_DELTA_DELETED:
		st = GIT_STATUS_INDEX_DELETED;
		break;
	case GIT_DELTA_MODIFIED:
		st = GIT_STATUS_INDEX_MODIFIED;
		break;
	case GIT_DELTA_RENAMED:
		st = GIT_STATUS_INDEX_RENAMED;
		if (!git_oid_equal(&head2idx->old_file.id, &head2idx->new_file.id))
			st |= GIT_STATUS_INDEX_MODIFIED;
		break;
	case GIT_DELTA_TYPECHANGE:
		st = GIT_STATUS_INDEX_TYPECHANGE;
		break;
	case GIT_DELTA_CONFLICTED:
		st = GIT_STATUS_CONFLICTED;
		break;
	default:
		break;
	}
```

- Findings:
  - The status list compares HEAD to the index and the index to the working
    directory
    (`v1.9.8:src/libgit2/status.c:342-361`).
    `StatusShow::Index` omits the workdir comparison,
    `StatusShow::Workdir` omits the HEAD comparison,
    and the default is `IndexAndWorkdir`
    (`git2-0.21.0:src/status.rs:20-35`,
    `v1.9.8:src/libgit2/status.c:271-272`).
  - Index-side flags report staged new,
    modified,
    deleted,
    renamed and typechange states;
    workdir-side flags report new,
    modified,
    deleted,
    typechange,
    renamed and unreadable states.
    `GIT_STATUS_CONFLICTED` is set when either diff delta is conflicted
    (`v1.9.8:src/libgit2/status.c:49-51` and `:110-112`).
    Tests cover these paths at
    `git2-0.21.0:tests/end_to_end.rs:332-385`,
    `v1.9.8:tests/libgit2/status/worktree.c:704-743`,
    and `v1.9.8:tests/libgit2/status/renames.c:93-116`.
  - `StatusEntry::status()` returns the bitflags,
    `path_bytes()` and `path()` return the entry path,
    and `Statuses::len()` returns the number of entries
    (`git2-0.21.0:src/status.rs:250-269`,
    `:318-351`).
    The caller counts entries and inspects flags itself;
    the library does not return a ready-made stash,
    deleted,
    modified and untracked summary.
  - `v1.9.8` maps `GIT_DELTA_COPIED` to index new or workdir new;
    `v2.0.0` adds `GIT_STATUS_INDEX_COPIED` and
    `GIT_STATUS_WORKDIR_COPIED`
    and renames the `WT_*` C constants to `WORKDIR_*` with the same bit positions
    (`v2.0.0:include/git2/status.h:34-52`,
    `v2.0.0:src/libgit2/status.c:29-120`).
    git2 `0.21.0` bindings expose the 1.9.x names and flags.
- Counterevidence and corroboration:
  `git2-0.21.0:tests/end_to_end.rs:362-364` notes that its status test does
  not cover `WT_UNREADABLE` or `CONFLICTED`,
  while libgit2 has separate conflict and unreadable tests
  (`v1.9.8:tests/libgit2/status/worktree.c:704-743`,
  `:1086-1194`).
  No test was run.
- Outcome:
  source read;
  the candidate reports the per-file states through one status list for HEAD,
  index and working directory,
  with the option and separate-call limits in the following records.

### Untracked and ignored options

- Candidate and version:
  `git2` `0.21.0` with libgit2 `1.9.x`.
- Claim and decision relevance:
  untracked and deleted markers are part of the prompt requirement,
  and the default option choice changes both what is reported and what is
  scanned.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `git2-0.21.0:src/status.rs:68-152`,
  `git2-0.21.0:src/repo.rs:985-1001`,
  `v1.9.8:include/git2/status.h:209-268`,
  and `v1.9.8:src/libgit2/status.c:268-325`.
- Source excerpts:

```rust
// git2-0.21.0:src/status.rs:68-81
impl StatusOptions {
    /// Creates a new blank set of status options.
    pub fn new() -> StatusOptions {
        unsafe {
            let mut raw = mem::zeroed();
            let r = raw::git_status_init_options(&mut raw, raw::GIT_STATUS_OPTIONS_VERSION);
            assert_eq!(r, 0);
            StatusOptions {
                raw,
                pathspec: Vec::new(),
                ptrs: Vec::new(),
            }
        }
    }
```

```c
// v1.9.8:src/libgit2/status.c:268-274
	git_diff_options diffopt = GIT_DIFF_OPTIONS_INIT;
	git_diff_find_options findopt = GIT_DIFF_FIND_OPTIONS_INIT;
	git_tree *head = NULL;
	git_status_show_t show =
		opts ? opts->show : GIT_STATUS_SHOW_INDEX_AND_WORKDIR;
	int error = 0;
	unsigned int flags = opts ? opts->flags : GIT_STATUS_OPT_DEFAULTS;
```

- Findings:
  - Passing `None` to `Repository::statuses` passes a null options pointer
    to libgit2,
    which uses `GIT_STATUS_OPT_DEFAULTS`,
    namely include ignored,
    include untracked,
    and recurse untracked directories
    (`v1.9.8:include/git2/status.h:209-213`,
    `v1.9.8:src/libgit2/status.c:274`).
  - Passing `Some(&mut StatusOptions::new())` passes a non-null options
    structure initialized by `GIT_STATUS_OPTIONS_INIT`,
    whose flags field is zero
    (`v1.9.8:include/git2/status.h:267-268`,
    `git2-0.21.0:src/status.rs:70-79`).
    In `1.9.x` the caller must explicitly call
    `include_untracked(true)` and optionally `recurse_untracked_dirs(true)`
    or `include_ignored(true)`;
    an empty `StatusOptions::new()` excludes untracked and ignored files.
  - In `v2.0.0`,
    the legacy options path still excludes untracked files
    unless included
    (`v2.0.0:src/libgit2/status.c:252-264`),
    and the newer `git_status_workdir` normalization consults
    `status.showUntrackedFiles`
    (`v2.0.0:src/libgit2/status.c:677-716`).
    That newer path belongs to libgit2 `2.0.0`,
    not to the stable `git2`
    `0.21.0` bindings.
- Counterevidence and corroboration:
  the `git2` status test calls `repo.statuses(None)` for the smoke case
  and sets `include_untracked(true)` for its filter case
  (`git2-0.21.0:src/status.rs:375-404`);
  libgit2 status tests set explicit default flags
  (`v1.9.8:tests/libgit2/status/worktree.c:1049`).
- Outcome:
  source read;
  untracked and ignored reporting is available through explicit options,
  but the null-options default and empty-options default differ;
  the choice changes both result set and scan work.

### Rename detection and conflicts

- Candidate and version:
  `git2` `0.21.0` with libgit2 `1.9.x`.
- Claim and decision relevance:
  the prompt's modified and deleted markers may include renamed files,
  and conflict state is a file state the prompt may show.
- Base gate or overlay:
  targeted source evidence;
  source read.
- Primary source:
  `git2-0.21.0:src/status.rs:166-192`,
  `v1.9.8:include/git2/status.h:150-178`,
  `v1.9.8:src/libgit2/status.c:342-361`,
  `v1.9.8:src/libgit2/diff_generate.c:834-837`,
  `v2.0.0:src/libgit2/status.c:652-675`,
  and `v1.9.8:tests/libgit2/status/renames.c:93-116`.
- Findings:
  - In `1.9.x`,
    rename detection happens only when the caller enables
    `GIT_STATUS_OPT_RENAMES_HEAD_TO_INDEX` or
    `GIT_STATUS_OPT_RENAMES_INDEX_TO_WORKDIR`
    (`git2-0.21.0:src/status.rs:166-175`,
    `v1.9.8:src/libgit2/status.c:347-360`).
    Without those flags,
    a rename is reported as a delete and a new file.
    Rename detection calls `git_diff_find_similar` and may hash or compare
    file contents;
    `rename_threshold` defaults to 50
    (`v1.9.8:include/git2/status.h:257-261`).
  - In `v2.0.0`,
    default rename behavior follows `status.renames` or
    `diff.renames`,
    falling back to HEAD-to-index rename detection
    (`v2.0.0:src/libgit2/status.c:652-675`).
    That configuration path is not present in `v1.9.8`
    (source search found no `status.renames` or `showUntrackedFiles` in
    `v1.9.8`;
    section "What plain Git reads in this checkout" records the
    counts).
  - Conflict detection is independent of rename flags:
    `maybe_modified` reports `GIT_DELTA_CONFLICTED` when either index entry
    is conflicted (`v1.9.8:src/libgit2/diff_generate.c:834-837`),
    and the status conversion sets `GIT_STATUS_CONFLICTED`
    (`v1.9.8:src/libgit2/status.c:49-51`,
    `:110-112`).
- Counterevidence and corroboration:
  libgit2 tests exercise HEAD-to-index renames,
  workdir renames,
  rewrite detection and conflicts
  (`v1.9.8:tests/libgit2/status/renames.c:93-450`,
  `v1.9.8:tests/libgit2/status/worktree.c:704-743`).
  No test was run.
- Outcome:
  source read;
  conflicted files are reported;
  renamed files require enabling rename detection in `1.9.x`,
  and enabling it adds content-comparison work.

### Stash, ahead and behind, branch and detached HEAD, and operation state

- Candidate and version:
  `git2` `0.21.0` with libgit2 `1.9.x`.
- Claim and decision relevance:
  the prompt's Git status segment is defined by the brief as including stash
  and upstream markers,
  and the prompt also shows a branch or detached HEAD and an operation in
  progress.
  These are separate API calls in this candidate.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `git2-0.21.0:src/repo.rs:481-507`,
  `git2-0.21.0:src/repo.rs:823-878`,
  `git2-0.21.0:src/repo.rs:2697-2716`,
  `git2-0.21.0:src/repo.rs:3110-3129`,
  `git2-0.21.0:src/branch.rs:85-109`,
  `git2-0.21.0:src/reference.rs:229-273`,
  `git2-0.21.0:src/stash.rs:151-175`,
  `v1.9.8:src/libgit2/stash.c:1176-1217`,
  `v1.9.8:src/libgit2/graph.c:146-175`,
  `v1.9.8:src/libgit2/repository.c:2922-2982`,
  and `v1.9.8:src/libgit2/repository.c:3699-3736`.
- Source excerpts:

```rust
// git2-0.21.0:src/repo.rs:3110-3129
    /// Loop over all the stashed states and issue a callback for each one.
    ///
    /// Return `true` to continue iterating or `false` to stop.
    pub fn stash_foreach<C>(&mut self, mut callback: C) -> Result<(), Error>
    where
        C: FnMut(usize, &str, &Oid) -> bool,
    {
        unsafe {
            let mut data = StashCbData {
                callback: &mut callback,
            };
            let cb: raw::git_stash_cb = Some(stash_cb);
            try_call!(raw::git_stash_foreach(
                self.raw(),
                cb,
                &mut data as *mut _ as *mut _
            ));
            Ok(())
        }
    }
```

```c
// v1.9.8:src/libgit2/repository.c:3699-3735
int git_repository_state(git_repository *repo)
{
	git_str repo_path = GIT_STR_INIT;
	int state = GIT_REPOSITORY_STATE_NONE;

	GIT_ASSERT_ARG(repo);

	if (git_str_puts(&repo_path, repo->gitdir) < 0)
		return -1;

	if (git_fs_path_contains_file(&repo_path, GIT_REBASE_MERGE_INTERACTIVE_FILE))
		state = GIT_REPOSITORY_STATE_REBASE_INTERACTIVE;
	else if (git_fs_path_contains_dir(&repo_path, GIT_REBASE_MERGE_DIR))
		state = GIT_REPOSITORY_STATE_REBASE_MERGE;
	else if (git_fs_path_contains_file(&repo_path, GIT_REBASE_APPLY_REBASING_FILE))
		state = GIT_REPOSITORY_STATE_REBASE;
	else if (git_fs_path_contains_file(&repo_path, GIT_REBASE_APPLY_APPLYING_FILE))
		state = GIT_REPOSITORY_STATE_APPLY_MAILBOX;
	else if (git_fs_path_contains_dir(&repo_path, GIT_REBASE_APPLY_DIR))
		state = GIT_REPOSITORY_STATE_APPLY_MAILBOX_OR_REBASE;
	else if (git_fs_path_contains_file(&repo_path, GIT_MERGE_HEAD_FILE))
		state = GIT_REPOSITORY_STATE_MERGE;
	else if (git_fs_path_contains_file(&repo_path, GIT_REVERT_HEAD_FILE)) {
		state = GIT_REPOSITORY_STATE_REVERT;
		if (git_fs_path_contains_file(&repo_path, GIT_SEQUENCER_TODO_FILE)) {
			state = GIT_REPOSITORY_STATE_REVERT_SEQUENCE;
		}
	} else if (git_fs_path_contains_file(&repo_path, GIT_CHERRYPICK_HEAD_FILE)) {
		state = GIT_REPOSITORY_STATE_CHERRYPICK;
		if (git_fs_path_contains_file(&repo_path, GIT_SEQUENCER_TODO_FILE)) {
			state = GIT_REPOSITORY_STATE_CHERRYPICK_SEQUENCE;
		}
	} else if (git_fs_path_contains_file(&repo_path, GIT_BISECT_LOG_FILE))
		state = GIT_REPOSITORY_STATE_BISECT;

	git_str_dispose(&repo_path);
	return state;
}
```

- Findings:
  - Stash:
    `Repository::stash_foreach` takes a callback over index,
    message and OID and returns `true` to continue
    (`git2-0.21.0:src/repo.rs:3110-3129`);
    libgit2 looks up `refs/stash`,
    returns zero with no callback when the ref is absent,
    reads the reflog and calls the callback per entry
    (`v1.9.8:src/libgit2/stash.c:1187-1217`).
    There is no direct stash count and no status flag;
    the caller counts callback invocations.
  - Ahead and behind:
    `Branch::upstream()` returns the upstream branch or an error
    (`git2-0.21.0:src/branch.rs:101-109`),
    and `Repository::graph_ahead_behind(local, upstream)` returns the two
    counts via a revwalk
    (`git2-0.21.0:src/repo.rs:2697-2716`,
    `v1.9.8:src/libgit2/graph.c:146-175`).
    The caller resolves local and upstream commits first.
  - Branch or detached HEAD:
    `Repository::head()` resolves HEAD and returns the reference,
    with `GIT_EUNBORNBRANCH` from the C path when HEAD points to an
    unborn branch
    (`git2-0.21.0:src/repo.rs:823-830`,
    `v1.9.8:src/libgit2/repository.c:2963-2982`);
    `head_detached()` returns a boolean
    (`git2-0.21.0:src/repo.rs:868-878`,
    `v1.9.8:src/libgit2/repository.c:2922-2943`);
    `Reference::shorthand()` gives the human-readable branch or reference name
    (`git2-0.21.0:src/reference.rs:229-240`).
  - Operation in progress:
    `Repository::state()` returns a `RepositoryState` enum covering clean,
    merge,
    revert,
    revert sequence,
    cherry-pick,
    cherry-pick sequence,
    bisect,
    rebase,
    interactive rebase,
    rebase merge,
    apply mailbox,
    and apply mailbox or rebase
    (`git2-0.21.0:src/repo.rs:481-507`,
    `git2-0.21.0:src/lib.rs:307-334`).
    libgit2 checks marker files and directories in `repo->gitdir`
    (`v1.9.8:src/libgit2/repository.c:3699-3736`),
    so it reads names rather than parsing contents for this check.
    The Rust wrapper panics on an unknown numeric state
    (`git2-0.21.0:src/repo.rs:484-490`).
- Counterevidence and corroboration:
  no status flag contains stash,
  ahead,
  behind,
  branch or operation state;
  `git2-0.21.0:src/status.rs` and `v1.9.8:src/libgit2/status.c` have no
  such fields.
  The prompt segment thus needs several separate calls,
  with separate work and separate failure modes.
- Outcome:
  source read;
  all these states are available through separate APIs,
  except stash is a callback count and operation state is a separate enum;
  no status call bundles them.

### Submodule state

- Candidate and version:
  `git2` `0.21.0` with libgit2 `1.9.x`.
- Claim and decision relevance:
  a repository with submodules may show a submodule as modified,
  and this checkout has an empty `.gitmodules`.
- Base gate or overlay:
  targeted source evidence;
  source read.
- Primary source:
  `v1.9.8:src/libgit2/diff_generate.c:738-800`,
  `v1.9.8:src/libgit2/diff_generate.c:1155-1171`,
  `v1.9.8:src/libgit2/submodule.c:1839-1896`,
  `git2-0.21.0:src/repo.rs:1896-1911`,
  and `git2-0.21.0:src/status.rs:138-144`.
- Source excerpts:

```c
// v1.9.8:src/libgit2/diff_generate.c:782-797
	if (ign <= 0 && git_submodule_ignore(sub) == GIT_SUBMODULE_IGNORE_ALL)
		/* ignore it */;
	else if ((error = git_submodule__status(
			&sm_status, NULL, NULL, found_oid, sub, ign)) < 0)
		/* return error below */;

	/* check IS_WD_UNMODIFIED because this case is only used
	 * when the new side of the diff is the working directory
	 */
	else if (!GIT_SUBMODULE_STATUS_IS_WD_UNMODIFIED(sm_status))
		*status = GIT_DELTA_MODIFIED;

	/* now that we have a HEAD OID, check if HEAD moved */
	else if ((sm_status & GIT_SUBMODULE_STATUS_IN_WD) != 0 &&
		!git_oid_equal(&info->oitem->id, found_oid))
		*status = GIT_DELTA_MODIFIED;
```

- Findings:
  - During index-to-workdir diff,
    a gitlink entry calls `maybe_modified_submodule`,
    which looks up the submodule and calls `git_submodule__status`
    (`v1.9.8:src/libgit2/diff_generate.c:738-797`).
    A dirty worktree or a moved HEAD marks the submodule delta modified,
    which status converts to `GIT_STATUS_WT_MODIFIED`.
    The status list does not expose the submodule's own dirty/untracked
    detail as separate flags;
    `Repository::submodule_status` is a separate call
    (`git2-0.21.0:src/repo.rs:1896-1911`).
  - `exclude_submodules(true)` sets `GIT_DIFF_IGNORE_SUBMODULES`
    (`git2-0.21.0:src/status.rs:138-144`,
    `v1.9.8:src/libgit2/status.c:324-325`).
  - `git_submodule__status` may open the submodule repository and refresh its
    index and HEAD (`v1.9.8:src/libgit2/submodule.c:1866-1894`),
    so submodules add nested repository work when not excluded.
  - On 2026-12-20 in this checkout `.gitmodules` exists with zero bytes,
    and `git config --file .gitmodules --get-regexp '^submodule\..*\.path$'`
    printed no path,
    so no submodule entries are configured here.
- Counterevidence and corroboration:
  libgit2 tests cover moved submodule HEAD and the exclude-submodules option
  (`v1.9.8:tests/libgit2/status/submodules.c:111-168`).
- Outcome:
  source read;
  submodule changes are reported as modified entries by default,
  can be excluded,
  and this checkout has no configured submodule entries.

## Cost design of a status read

### What a status read reads and walks

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` source.
- Claim and decision relevance:
  the prompt has an asynchronous segment budget and this checkout has many
  tracked files and linked worktrees;
  the design cost decides what the status call must read and walk.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read;
  no timing measured.
- Primary source:
  `v1.9.8:src/libgit2/status.c:281-361`,
  `v1.9.8:src/libgit2/index.c:664-725`,
  `v1.9.8:src/libgit2/diff_generate.c:628-724`,
  `v1.9.8:src/libgit2/diff_generate.c:803-930`,
  `v1.9.8:src/libgit2/diff_generate.c:1045-1128`,
  `v1.9.8:src/libgit2/diff_generate.c:1465-1505`,
  `v1.9.8:src/libgit2/iterator.c:1399-1465`,
  `v1.9.8:src/libgit2/iterator.c:1883-1898`,
  `v1.9.8:src/libgit2/ignore.c:292-368`,
  and `v1.9.8:src/libgit2/config_file.c:825-830`.
- Source excerpts:

```c
// v1.9.8:src/libgit2/status.c:281-299
	if ((error = git_repository__ensure_not_bare(repo, "status")) < 0 ||
		(error = git_repository_index(&index, repo)) < 0)
		return error;

	if (opts != NULL && opts->baseline != NULL) {
		head = opts->baseline;
	} else {
		/* if there is no HEAD, that's okay - we'll make an empty iterator */
		if ((error = git_repository_head_tree(&head, repo)) < 0) {
			if (error != GIT_ENOTFOUND && error != GIT_EUNBORNBRANCH)
				goto done;
			git_error_clear();
		}
	}

	/* refresh index from disk unless prevented */
	if ((flags & GIT_STATUS_OPT_NO_REFRESH) == 0 &&
		git_index_read_safely(index) < 0)
		git_error_clear();
```

```c
// v1.9.8:src/libgit2/iterator.c:1399-1444
	while ((error = git_fs_path_diriter_next(&diriter)) == 0) {
...
		if ((error = git_fs_path_diriter_stat(&statbuf, &diriter)) < 0) {
...
		iter->base.stat_calls++;
```

```c
// v1.9.8:src/libgit2/diff_generate.c:886-903
		/* if the stat data looks different, then mark modified - this just
		 * means that the OID will be recalculated below to confirm change
		 */
		else if (omode != nmode || oitem->file_size != nitem->file_size) {
			status = GIT_DELTA_MODIFIED;
			modified_uncertain =
				(oitem->file_size <= 0 && nitem->file_size > 0);
		}
		else if (!git_index_time_eq(&oitem->mtime, &nitem->mtime) ||
			(use_ctime && !git_index_time_eq(&oitem->ctime, &nitem->ctime)) ||
			oitem->ino != nitem->ino ||
			oitem->uid != nitem->uid ||
			oitem->gid != nitem->gid ||
			git_index_entry_newer_than_index(nitem, index))
		{
			status = GIT_DELTA_MODIFIED;
			modified_uncertain = true;
		}
```

- Findings:
  - Repository and index reads:
    `git_status_list_new` requires a non-bare repository,
    obtains the index,
    resolves the HEAD tree unless a baseline tree is given,
    and refreshes the index from disk unless `GIT_STATUS_OPT_NO_REFRESH`
    is set
    (`v1.9.8:src/libgit2/status.c:281-299`).
    `git_index_read_safely` calls `git_index_read(index, false)`,
    which checks the index file's filestamp and last checksum and parses the
    whole index only when changed or forced
    (`v1.9.8:src/libgit2/index.c:664-725`).
  - HEAD-to-index diff:
    `git_diff_tree_to_index` walks the HEAD tree and the index entries
    (`v1.9.8:src/libgit2/status.c:342-350`).
  - Index-to-workdir diff and worktree walk:
    `git_diff_index_to_workdir` builds an index iterator and a workdir
    iterator and runs the diff over them
    (`v1.9.8:src/libgit2/diff_generate.c:1465-1491`).
    The workdir iterator uses directory iteration and stats every candidate
    entry,
    and skips `.git`
    (`v1.9.8:src/libgit2/iterator.c:1399-1465`,
    `:1883-1898`).
    It loads ignore rules from `.gitignore` files up the path,
    `.git/info/exclude`,
    and `core.excludesfile`
    (`v1.9.8:src/libgit2/ignore.c:342-368`).
  - Stat fast path and hashing:
    for a tracked file,
    the diff compares mode and size,
    mtime and optionally ctime,
    inode,
    uid and gid,
    and whether the entry is newer than the index (racy)
    (`v1.9.8:src/libgit2/diff_generate.c:886-903`).
    Only when the stat looks different or racy does it hash the file
    (`:911-929`);
    hashing opens the file,
    runs clean filters from attributes,
    and computes the object ID
    (`:687-700`).
    With `update_index` it can add the refreshed stat entry and write the
    index
    (`:706-720`,
    `:1493-1495`).
  - Untracked directories:
    even when not recursing into untracked directories,
    the diff inserts a directory record and scans inside it to see whether it
    contains a non-ignored untracked file,
    unless a fast untracked-dir flag is set
    (`v1.9.8:src/libgit2/diff_generate.c:1085-1128`).
    With `recurse_untracked_dirs(true)` it walks every file in untracked
    directories and reports each one.
  - Ignore and attributes:
    the workdir iterator always sets `GIT_ITERATOR_HONOR_IGNORES`,
    and the ignore setup reads `.gitignore` files and `core.excludesfile`
    (`v1.9.8:src/libgit2/iterator.c:2030-2044`,
    `v1.9.8:src/libgit2/ignore.c:292-368`).
    Content hashing loads filter lists for file paths
    (`v1.9.8:src/libgit2/diff_generate.c:687-690`),
    which can read attribute files.
  - Rename detection,
    when explicitly enabled in `1.9.x`,
    adds similarity comparison over deltas
    (`v1.9.8:src/libgit2/status.c:347-360`).
  - Submodule entries add nested submodule status work unless excluded
    (section "Submodule state").
- Counterevidence and corroboration:
  libgit2's own test records stat and object-ID calculation counts for a
  fixture:
  first call 16 stat calls and 5 OID calculations,
  then after an `UPDATE_INDEX` call 0 OID calculations
  (`v1.9.8:tests/libgit2/status/worktree.c:1041-1083`);
  those are upstream test assertions,
  not timings from this task.
- Outcome:
  source read;
  one status read reads the index,
  the HEAD tree,
  worktree directory entries with stat calls,
  ignore and attribute files,
  and file contents only for uncertain or rename-detected entries;
  no timing was measured.

### Index stat data, untracked cache and file-system monitor

- Candidate and version:
  `git2` `0.21.0` with libgit2 `v1.9.8` and `v2.0.0` source.
- Claim and decision relevance:
  this checkout has `core.untrackedCache=true` and `core.fsmonitor=false`;
  a prompt status reader should be known to use or ignore these caches.
- Base gate or overlay:
  targeted source evidence;
  source read and command output.
- Primary source:
  `v1.9.8:src/libgit2/diff_generate.c:886-930`,
  `v1.9.8:src/libgit2/index.c:900-916`,
  `v2.0.0:src/libgit2/diff_generate.c`,
  and repository config probes.
- Source excerpts:

```c
// v1.9.8:src/libgit2/index.c:900-916
void git_index_entry__init_from_stat(
	git_index_entry *entry, struct stat *st, bool trust_mode)
{
	entry->ctime.seconds = (int32_t)st->st_ctime;
	entry->mtime.seconds = (int32_t)st->st_mtime;
#if defined(GIT_USE_NSEC)
	entry->mtime.nanoseconds = st->st_mtime_nsec;
	entry->ctime.nanoseconds = st->st_ctime_nsec;
#endif
	entry->dev  = st->st_rdev;
	entry->ino  = st->st_ino;
	entry->mode = (!trust_mode && S_ISREG(st->st_mode)) ?
		git_index__create_mode(0666) : git_index__create_mode(st->st_mode);
	entry->uid  = st->st_uid;
	entry->gid  = st->st_gid;
	entry->file_size = (uint32_t)st->st_size;
}
```

```text
# command run in ~/Monochromatic on 2026-12-20
for t in fsmonitor untrackedCache untracked_cache split_index sharedindex sparse; do
  printf '%s: ' "$t"
  rg -c -i "$t" libgit2-v1.9.8/src libgit2-v1.9.8/include 2>/dev/null | awk -F: '{s+=$2} END{print s+0}'
done
fsmonitor: 0
untrackedCache: 0
untracked_cache: 0
split_index: 0
sharedindex: 0
sparse: 0
```

```text
# same search on libgit2-v2.0.0 source, 2026-12-20
fsmonitor: 0
untrackedCache: 0
untracked_cache: 0
split_index: 0
sharedindex: 0
sparse: 0
```

- Findings:
  - Index stat data is used:
    `git_index_entry__init_from_stat` records ctime,
    mtime,
    nanoseconds when enabled,
    device,
    inode,
    mode,
    uid,
    gid and size
    (`v1.9.8:src/libgit2/index.c:900-916`),
    and `maybe_modified` compares those fields before hashing
    (`v1.9.8:src/libgit2/diff_generate.c:886-903`).
  - Untracked cache:
    no source match for `untrackedCache` or `untracked_cache` exists in
    either libgit2 source tree;
    libgit2 does not read or write Git's untracked cache.
  - File-system monitor:
    no source match for `fsmonitor` exists in either libgit2 source tree;
    libgit2 does not read `core.fsmonitor` or use a file-system monitor.
  - The workdir iterator stats entries on each walk
    (`v1.9.8:src/libgit2/iterator.c:1432-1444`),
    so this checkout's `core.untrackedCache=true` does not avoid that walk.
  - libgit2 `v2.0.0` changes the default diff and status stat update to
    best-effort index updates when the index is unlocked
    (`v2.0.0:docs/changelog.md:78-82`),
    which the stable `0.21.0` crate does not use.
- Counterevidence and corroboration:
  the checkout probe confirmed the named settings:

```text
# command run in ~/Monochromatic on 2026-12-20, plain git
git config --get core.untrackedCache
true
git config --get core.fsmonitor
false
```

The probe asked each named setting alone,
not a configuration listing.
- Outcome:
  source read and command output;
  index stat data is used for tracked files,
  while the untracked cache and file-system monitor are absent from libgit2
  in both versions.

### Threads and processes

- Candidate and version:
  `git2` `0.21.0` with libgit2 `v1.9.8` and `v2.0.0` source.
- Claim and decision relevance:
  a prompt status segment needs to know whether one read starts background
  threads or child processes that could outlive the prompt.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `v1.9.8:src/libgit2/pack-objects.c:1231-1246`,
  `v2.0.0:src/libgit2/pack-objects.c:1234-1249`,
  `v1.9.8:src/libgit2/status.c`,
  `v1.9.8:src/libgit2/diff_generate.c`,
  `git2-0.21.0:libgit2-sys/build.rs:215-219`,
  and `git2-0.21.0:libgit2-sys/build.rs:121-125`.
- Source excerpt:

```text
# source search run in each clone on 2026-12-20
rg -n 'git_thread_create|pthread_create|thrd_create' src/
```

```c
// v1.9.8:src/libgit2/pack-objects.c:1239-1241
		ret = git_thread_create(&p[i].thread,
					threaded_find_deltas, &p[i]);
		if (ret) {
```

- Findings:
  - In both libgit2 source trees the only source call that creates a thread
    is in `src/libgit2/pack-objects.c`,
    a pack-objects path not called by status.
    A status read starts no libgit2 thread and no child process.
  - The bundled libgit2 build defines `GIT_THREADS 1`
    (`git2-0.21.0:libgit2-sys/build.rs:217`),
    so mutex and thread abstractions are enabled in the compiled library,
    but the status path does not call `git_thread_create`.
  - The `git2` Rust crate calls `git_status_list_new` synchronously in the
    caller's thread and starts no thread itself
    (`git2-0.21.0:src/repo.rs:991-1001`).
  - The only process call found in the candidate source is the build script's
    `git submodule update --init libgit2` fallback when vendoring source is
    missing
    (`git2-0.21.0:libgit2-sys/build.rs:121-125`).
    The credential helper path can spawn a shell or helper process,
    but it is optional and outside status
    (`git2-0.21.0:src/cred.rs:366-419`).
- Counterevidence and corroboration:
  `git2-0.21.0:src/cred.rs` and `libgit2-sys/build.rs` are the only source
  process-spawn sites found by the source search;
  status source has no process call.
- Outcome:
  source read;
  a status read starts no threads and no child processes;
  thread and process isolation for asynchronous display is the caller's
  choice.

## Stopping a status read before it finishes and what the caller gets

- Candidate and version:
  `git2` `0.21.0` with libgit2 `v1.9.8` and `v2.0.0` source.
- Claim and decision relevance:
  the prompt needs to bound a slow status read,
  and the Starship incident records a clean-looking prompt after a status
  scan was cut off.
  The caller must know whether an unfinished read can be told from a
  finished one.
- Base gate or overlay:
  targeted source evidence for hard-constraint fit;
  source read.
- Primary source:
  `git2-0.21.0:src/repo.rs:985-1001`,
  `git2-0.21.0:src/status.rs:239-352`,
  `v1.9.8:include/git2/status.h:222-268`,
  `v1.9.8:src/libgit2/status.c:261-393`,
  `v1.9.8:src/libgit2/status.c:423-452`,
  `v1.9.8:include/git2/diff.h:400-413`,
  `v2.0.0:src/libgit2/status.c`,
  and the Starship timeout record
  [`doc/troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md`](../troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md).
- Source excerpts:

```rust
// git2-0.21.0:src/repo.rs:985-1001
    /// Gather file status information and populate the returned structure.
    ///
    /// Note that if a pathspec is given in the options to filter the
    /// status, then the results from rename detection (if you enable it) may
    /// not be accurate. To do rename detection properly, this must be called
    /// with no pathspec so that all files can be considered.
    pub fn statuses(&self, options: Option<&mut StatusOptions>) -> Result<Statuses<'_>, Error> {
        let mut ret = ptr::null_mut();
        unsafe {
            try_call!(raw::git_status_list_new(
                &mut ret,
                self.raw,
                options.map(|s| s.raw()).unwrap_or(ptr::null())
            ));
            Ok(Binding::from_raw(ret))
        }
    }
```

```c
// v1.9.8:src/libgit2/status.c:380-392
done:
	if (error < 0) {
		git_status_list_free(status);
		status = NULL;
	}

	*out = status;

	if (opts == NULL || opts->baseline != head)
		git_tree_free(head);
	git_index_free(index);

	return error;
```

```c
// v1.9.8:src/libgit2/status.c:423-452
int git_status_foreach_ext(
	git_repository *repo,
	const git_status_options *opts,
	git_status_cb cb,
	void *payload)
{
	git_status_list *status;
	const git_status_entry *status_entry;
	size_t i;
	int error = 0;

	if ((error = git_status_list_new(&status, repo, opts)) < 0) {
		return error;
	}

	git_vector_foreach(&status->paired, i, status_entry) {
		const char *path = status_entry->head_to_index ?
			status_entry->head_to_index->old_file.path :
			status_entry->index_to_workdir->old_file.path;

		if ((error = cb(path, status_entry->status, payload)) != 0) {
			git_error_set_after_callback(error);
			break;
		}
	}

	git_status_list_free(status);

	return error;
}
```

- Findings:
  - No stop signal exists in the status API:
    `git_status_options` has no progress,
    notify,
    timeout,
    or cancel field
    (`v1.9.8:include/git2/status.h:222-268`),
    and `git_status_list_new` builds both diffs and the paired list before
    returning
    (`v1.9.8:src/libgit2/status.c:342-378`).
    A source search for `interrupt` in libgit2 `src/libgit2/` found only the
    word inside an OpenSSL license comment in `v1.9.8`,
    and none in
    `v2.0.0`;
    no interrupt flag exists.
  - A `git_diff_options` structure has `notify_cb` and `progress_cb`
    fields
    (`v1.9.8:include/git2/diff.h:400-413`),
    but `git_status_list_new` initializes its own `diffopt` and sets only
    flags,
    pathspec and rename options;
    it never exposes or sets those callbacks
    (`v1.9.8:src/libgit2/status.c:268-340`).
  - `git_status_foreach_ext` invokes its callback only after
    `git_status_list_new` has completed the whole status list;
    returning nonzero stops the callback loop,
    not the scan
    (`v1.9.8:src/libgit2/status.c:423-452`).
    The libgit2 test named
    `test_status_worktree__interruptable_foreach`
    returns a custom error on the eighth callback and checks that the callback
    stopped
    (`v1.9.8:tests/libgit2/status/worktree.c:650-672`);
    the status computation has already finished by then.
  - On success,
    `Repository::statuses` returns a complete `Statuses` list;
    `Statuses::iter` walks `0..len` over the already-built list
    (`git2-0.21.0:src/status.rs:263-269`,
    `:293-301`).
    Stopping iteration early does not shorten the scan.
  - On failure,
    `git_status_list_new` frees the status,
    sets `*out = NULL`,
    and returns a negative error code
    (`v1.9.8:src/libgit2/status.c:380-392`);
    the Rust wrapper returns `Err(Error)` through `try_call!`
    (`git2-0.21.0:src/repo.rs:991-1001`).
    There is no partial result and no field saying whether the read finished.
  - Therefore a caller that imposes a deadline must run the call in a thread
    or process and drop or kill it;
    the caller gets no result from an abandoned read,
    and cannot tell from this API whether an unfinished read would have
    reported changes.
    If a prompt program presents a default or empty status for an abandoned
    call,
    that presentation is the caller's design,
    not a value returned by git2 or libgit2.
    The Starship record shows the incident where a cut-off scan produced a
    clean-looking prompt
    ([`doc/troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md:10-36`](../troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md)).
- Counterevidence and corroboration:
  `git2` has no timeout option in `StatusOptions`
  (`git2-0.21.0:src/status.rs:14-236`);
  libgit2 `v2.0.0` still has no cancellation field in its status options
  (`v2.0.0:include/git2/status.h:264-319`).
  The only early-stop mechanism found is a pathspec filter or dropping the
  whole call externally;
  neither returns an unfinished-read marker.
- Outcome:
  source read;
  a status read cannot be stopped before it finishes through this API,
  and a finished result is distinguished from an error only by the returned
  `Result`;
  an abandoned or killed read yields no result and cannot be told from a
  completed clean read inside the API.

## What plain Git reads in this checkout

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8` and `v2.0.0`.
- Claim and decision relevance:
  the prompt runs in this checkout with linked worktrees,
  a worktree configuration extension,
  untracked cache enabled,
  file-system monitor disabled,
  and many tracked files.
  A status reader must be checked against what plain Git reads here.
- Base gate or overlay:
  targeted source evidence and command output;
  source read and checkout probes.
- Primary source:
  checkout probe commands below,
  `v1.9.8:src/libgit2/repository.c:45-66`,
  `v1.9.8:src/libgit2/repository.c:200-248`,
  `v1.9.8:src/libgit2/repository.c:519-552`,
  `v1.9.8:src/libgit2/repository.c:790-825`,
  `v1.9.8:src/libgit2/repository.c:1084-1105`,
  `v1.9.8:src/libgit2/repository.c:1261-1450`,
  `v1.9.8:src/libgit2/refdb.c:40-64`,
  `v1.9.8:src/libgit2/refdb_fs.c:402-432`,
  `v1.9.8:src/libgit2/index.c:2689-2732`,
  `v1.9.8:src/libgit2/diff_generate.c:843-845`,
  `v1.9.8:src/libgit2/config_file.c:712-719`,
  `v1.9.8:src/libgit2/config_file.c:825-830`,
  `v1.9.8:src/libgit2/ignore.c:292-368`,
  and `v2.0.0:src/libgit2/refdb.c:54-66`.
- Checkout probe record:

```text
# commands run in ~/Monochromatic on 2026-12-20, plain git
git config --get core.untrackedCache
true
git config --get core.fsmonitor
false
git config --get core.repositoryformatversion
0
git config --get extensions.worktreeConfig
true
git config --get core.splitIndex
# empty output
git config --get core.sparseCheckout
# empty output
git config --get index.sparse
# empty output
git config --get extensions.refStorage
# empty output
git config --get extensions.objectFormat
# empty output
test -d .git/reftable && echo reftable-present || echo reftable-absent
reftable-absent
test -f .gitmodules && echo gitmodules-present || echo gitmodules-absent
gitmodules-present
wc -c .gitmodules
0 .gitmodules
git config --file .gitmodules --get-regexp '^submodule\..*\.path$'
# empty output
git ls-files | wc -l
41874
git worktree list --porcelain | grep -c '^worktree '
19
```

- Findings for each feature:
  - Linked worktrees:
    supported in source.
    The repository item table places the index and `config.worktree` under
    the worktree's `gitdir` and the shared objects,
    refs,
    packed-refs,
    remotes and config under `commondir` with a gitdir fallback
    (`v1.9.8:src/libgit2/repository.c:45-66`).
    `lookup_commondir` reads the `commondir` file or `GIT_COMMON_DIR`
    (`:200-248`),
    `read_gitfile` reads a `.git` file with the `gitdir:` prefix
    (`:519-552`),
    discovery calls it for a regular `.git` file
    (`:790-825`),
    and `repo_is_worktree` detects a `gitdir` file in the git directory
    (`:1084-1105`).
    Per-worktree refs,
    including pseudorefs such as HEAD and `refs/worktree/`,
    are read from the worktree git directory while shared refs come from the
    common directory
    (`v1.9.8:src/libgit2/refdb_fs.c:402-432`).
    The source supports opening a linked worktree and reading its index and
    refs.
    The checkout has linked worktrees:
    `.git/worktrees` exists and `git worktree list --porcelain` printed
    worktree entries.
  - Submodules:
    supported as recorded in section "Submodule state";
    this checkout's `.gitmodules` is zero bytes with no configured submodule
    path.
  - Sparse checkouts:
    partial source support only.
    The index entry extension flag `SKIP_WORKTREE` exists,
    and `maybe_modified` treats an index entry with that flag as unmodified
    (`v1.9.8:src/libgit2/diff_generate.c:843-845`).
    A source search for `sparse` found zero occurrences in `v1.9.8` and
    `v2.0.0` source and include trees;
    libgit2 reads no sparse-checkout patterns or sparse-index directory
    entries.
    The checkout has `core.sparseCheckout` unset and `index.sparse` unset.
  - Split index:
    not supported.
    The index parser treats a lowercase-first extension signature as
    mandatory and fails with
    `unsupported mandatory extension: 'link'`
    (`v1.9.8:src/libgit2/index.c:2707-2727`).
    The libgit2 test named
    `test_index_splitindex__fail_on_open`
    expects `git_repository_index` to fail with that exact message
    (`v1.9.8:tests/libgit2/index/splitindex.c:16-20`,
    `v2.0.0:tests/libgit2/index/splitindex.c:16-20`).
    The checkout has `core.splitIndex` unset.
  - Reference backends:
    `v1.9.8` has only the filesystem refdb backend,
    loose and packed refs,
    in `git_refdb_open`
    (`v1.9.8:src/libgit2/refdb.c:40-64`).
    `v2.0.0` adds a reftable backend and the `refstorage` extension
    (`v2.0.0:src/libgit2/refdb.c:54-66`,
    `v2.0.0:src/libgit2/repository.c:1919-1926`,
    `v2.0.0:docs/changelog.md:27-36`).
    The stable `git2` `0.21.0` links `1.9.x`,
    so its linked library does not read reftable.
    This checkout has `extensions.refStorage` unset,
    no `.git/reftable` directory,
    and uses the filesystem backend.
  - Configuration files:
    libgit2 `load_config` reads local config,
    `config.worktree` when `extensions.worktreeconfig` is true,
    global config,
    XDG config,
    system config,
    and ProgramData on Windows
    (`v1.9.8:src/libgit2/repository.c:1261-1338`).
    It reads `include.path` and conditional `includeIf` conditions for
    `gitdir:`,
    `gitdir/i:` and `onbranch:`
    (`v1.9.8:src/libgit2/config_file.c:712-719`,
    `:825-830`).
    It reads `core.excludesfile`
    (`v1.9.8:src/libgit2/ignore.c:362-368`)
    and attribute configuration
    (`v1.9.8:src/libgit2/attrcache.c:425`).
    It reads `diff.ignoresubmodules`
    (`v1.9.8:src/libgit2/diff_generate.c:560-569`).
    `GIT_CONFIG_NOSYSTEM`,
    `GIT_CONFIG_SYSTEM` and `GIT_CONFIG_GLOBAL` are read only when the
    repository was opened with `GIT_REPOSITORY_OPEN_FROM_ENV`
    (`v1.9.8:src/libgit2/repository.c:1130`,
    `:1362-1400`,
    `git2-0.21.0:src/repo.rs:134-143`,
    `:160-177`);
    the Rust `Repository::open` path uses
    `git_repository_open` with `GIT_REPOSITORY_OPEN_NO_SEARCH`
    (`v1.9.8:src/libgit2/repository.c:1188-1192`),
    while `open_from_env` passes `FROM_ENV`.
    `GIT_CONFIG_COUNT`,
    `GIT_CONFIG_KEY` and `GIT_CONFIG_PARAMETERS` had zero source matches in
    both versions.
    `status.showUntrackedFiles`,
    `status.renames` and `diff.renames` are read by `v2.0.0`
    (`v2.0.0:src/libgit2/status.c:652-675`,
    `:677-716`) but have no matches in `v1.9.8`;
    the stable crate links `1.9.x`.
    This checkout has `extensions.worktreeConfig` true,
    so libgit2 would read `config.worktree` for the worktree;
    `core.untrackedCache` and `core.fsmonitor` are not read by libgit2.
- Counterevidence and corroboration:
  the checkout's `extensions.worktreeConfig=true` is read by libgit2
  `load_config`;
  the checkout's `core.untrackedCache=true` has no effect on libgit2;
  the checkout's files backend matches `v1.9.8`;
  the split index and sparse examples are source/test evidence,
  not tests run here.
- Outcome:
  source read and command output;
  libgit2 reads linked worktrees,
  submodules,
  skip-worktree index flags,
  filesystem refs,
  and the configuration files named in its loader,
  but fails on split-index `link` extension,
  lacks sparse-checkout pattern and sparse-index support,
  lacks reftable in the linked `1.9.x` release,
  and ignores untracked-cache and file-system-monitor settings.

## License, dependency surface and build additions

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.3` vendored source and installed `1:1.9.8-1.1`.
- Claim and decision relevance:
  the skill's open-source gate asks for manifest,
  runtime and optional dependencies,
  transitive tree,
  lifecycle scripts,
  native,
  generated and downloaded artifacts,
  and same-author packages.
- Base gate or overlay:
  open-source technology gate,
  license and dependency surface.
- Primary source:
  `git2-0.21.0:Cargo.toml:18-60`,
  `git2-0.21.0:Cargo.lock`,
  `git2-0.21.0:libgit2-sys/Cargo.toml:23-52`,
  `git2-0.21.0:libgit2-sys/build.rs:121-305`,
  `git2-0.21.0:src/cred.rs:336-419`,
  `v1.9.8:deps/xdiff/xdiff.h:1-20`,
  `v1.9.8:deps/pcre2/LICENCE.md:1-20`,
  `v1.9.8:deps/llhttp/LICENSE-MIT:1-8`,
  and `v1.9.8:deps/zlib/LICENSE:1-25`.
- Findings:
  - Direct crate dependencies for `git2` default features:
    `bitflags` `2.1.0`,
    `libc` `0.2`,
    `log` `0.4.8`,
    and `libgit2-sys` `0.18.4`
    (`git2-0.21.0:Cargo.toml:18-23`).
    Optional dependencies are `url` behind `cred`,
    `openssl-sys` and `openssl-probe` behind `https`,
    and libgit2-sys optional `libssh2-sys` behind `ssh`;
    default features are empty
    (`git2-0.21.0:Cargo.toml:53-60`).
    Dev dependencies are clap,
    time,
    tempfile and url,
    not runtime or build inputs for a library consumer.
  - `libgit2-sys` direct dependencies are `libc`,
    `libz-sys` (default features off,
    `libc` feature),
    optional `libssh2-sys`,
    optional `openssl-sys`,
    and build dependencies `pkg-config` `0.3.15` and `cc` `1.0.43` with
    the `parallel` feature
    (`git2-0.21.0:libgit2-sys/Cargo.toml:23-33`).
  - `Cargo.lock` also lists the build crates `cmake`,
    `jobserver`,
    `shlex`,
    and `vcpkg` through the dependency graph.
    No lifecycle script exists in either crate;
    `build.rs` is a Rust build script.
  - Native compilation adds libgit2 C sources,
    bundled llhttp,
    bundled xdiff,
    bundled pcre in the tag's `v1.9.3` submodule
    (`git2-0.21.0:libgit2-sys/build.rs:148-187`;
    GitHub `deps` listing at `v1.9.3` shows `pcre`),
    and optionally bundled OpenSSL or zlib-ng through features.
    The tag's `v1.9.3` tree has bundled `pcre`,
    while `v1.9.8` has `pcre2`;
    the build script names `libgit2/deps/pcre`.
  - The installed system libgit2 package pulls runtime libraries
    `libgcc`,
    `glibc`,
    `llhttp`,
    `zlib`,
    `libssh2`,
    `openssl`,
    `pcre2`
    as listed in the package metadata;
    a vendored build compiles its own copies instead.
  - Same-author packages:
    `git2-curl`,
    `systest` and `libgit2-sys` are workspace members of `git2-rs`
    (`git2-0.21.0:Cargo.toml:62-63`);
    `libgit2-sys` is the same project's binding crate and the main native
    surface.
  - Downloaded or generated artifacts:
    no downloaded binary is named by the crate;
    the build script may fetch the libgit2 submodule through `git submodule
    update --init` if source is absent,
    and generates `git2_features.h`
    (`git2-0.21.0:libgit2-sys/build.rs:121-125`,
    `:213-305`).
- Counterevidence and corroboration:
  the default build has a small Rust dependency set but adds a native C build
  or a system libgit2 link;
  enabling `https` or `ssh` adds OpenSSL or libssh2 and their dependencies,
  which a status-only program need not enable.
  `git2-curl` and `systest` are workspace members,
  not dependencies of the library's default path.
- Outcome:
  pass on license and dependency surface,
  with the native C build and optional feature surface recorded.

## Native code and provenance details

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.3` submodule,
  installed `libgit2 1:1.9.8-1.1`.
- Claim and decision relevance:
  the native,
  Wasm and prebuilt overlay requires source-to-artifact mapping,
  compiler and linker flags,
  build scripts,
  source archive or commit,
  release workflow and target matrix.
- Base gate or overlay:
  native and prebuilt overlay;
  source and package metadata read.
- Primary source:
  `git2-0.21.0:libgit2-sys/build.rs:7-305`,
  `git2-0.21.0:libgit2-sys/Cargo.toml:1-52`,
  `git2-0.21.0:.github/workflows/main.yml:1-70`,
  `git2-0.21.0:.github/workflows/publish.yml:1-40`,
  `v1.9.8:ci/build.sh:78-79`,
  and the installed package metadata record in section
  "Native and prebuilt provenance".
- Findings:
  - Source-to-artifact mapping for the vendored path is the submodule commit
    `1affb8b19346c4f90e163a9a0364959ff1410f64` (tag `v1.9.3`) plus the
    `libgit2-sys` build script.
  - The build script uses `cc` with C source lists and defines:
    `GIT_THREADS`,
    `GIT_TRACE`,
    `GIT_HTTPPARSER_BUILTIN`,
    `GIT_USE_NSEC` or `GIT_USE_STAT_MTIMESPEC`,
    `GIT_IO_POLL` and `GIT_IO_SELECT` on non-Windows,
    `GIT_SHA1_COLLISIONDETECT`,
    `GIT_SHA256_BUILTIN` unless `https`,
    and feature-dependent `GIT_HTTPS` or `GIT_SSH` defines
    (`git2-0.21.0:libgit2-sys/build.rs:213-305`).
    It sets `-fvisibility=hidden` on non-Windows Unix
    (`:204-206`).
  - The build script's system path uses `pkg-config` for `libgit2` or
    `libgit2-experimental` in `1.9.3..1.10.0`
    (`:7-75`).
    The release workflow publishes crates through
    `git2-0.21.0:.github/workflows/publish.yml:1-40` and
    `git2-0.21.0:ci/publish.sh`,
    and uses `cargo publish --no-verify`
    (`git2-0.21.0:ci/publish.sh:36`).
  - The installed system package is `1:1.9.8-1.1` with package license
    `LicenseRef-GPL-2.0-only-with-linking-exception`;
    its distro build recipe and patches were not read.
  - The upstream tests and CI cover Linux,
    macOS and Windows matrices;
    no build or artifact validation was run here.
- Counterevidence and corroboration:
  the published crate may include vendored libgit2 source in its Cargo
  package;
  this task did not download a crates.io archive and did not resolve a
  published dependency graph,
  recording that as an untested limit.
  The version range does not accept libgit2 2.0.0,
  so the newest libgit2 release is not the library this stable crate builds.
- Outcome:
  pass on upstream source-to-artifact mapping and observed package metadata;
  the distro recipe,
  published archive contents,
  and exact vendored `v1.9.3` source lines remain recorded limits.

## Tests and CI

- Candidate and version:
  `git2` `0.21.0` and libgit2 `v1.9.8` source trees.
- Claim and decision relevance:
  the skill asks for unit,
  integration,
  end-to-end,
  property,
  fuzz,
  mutation,
  fixture,
  platform and feature matrix evidence,
  coverage,
  required and optional CI jobs.
- Base gate or overlay:
  open-source technology gate,
  tests and CI.
- Primary source:
  `git2-0.21.0:src/status.rs:368-433`,
  `git2-0.21.0:tests/end_to_end.rs:245-386`,
  `git2-0.21.0:tests/end_to_end.rs:389-430`,
  `git2-0.21.0:.github/workflows/main.yml:1-70`,
  `v1.9.8:tests/libgit2/status/worktree.c`,
  `v1.9.8:tests/libgit2/status/renames.c`,
  `v1.9.8:tests/libgit2/status/submodules.c`,
  `v1.9.8:tests/libgit2/status/worktree_init.c`,
  `v1.9.8:tests/libgit2/index/splitindex.c:16-20`,
  `v1.9.8:.github/workflows/main.yml:24-186`,
  `v1.9.8:ci/build.sh:78-79`,
  `v1.9.8:ci/test.sh:474-481`,
  `v1.9.8:fuzzers/CMakeLists.txt:1-30`,
  and `v1.9.8:docs/fuzzing.md:1-80`.
- Findings:
  - `git2` has unit tests in `src/status.rs` for smoke status,
    pathspec filtering,
    `.gitignore` query and single-file status
    (`git2-0.21.0:src/status.rs:375-432`),
    and integration tests for status states and a clean repository
    (`git2-0.21.0:tests/end_to_end.rs:245-430`).
    The status integration test explicitly notes it does not cover
    `WT_UNREADABLE` or `CONFLICTED`
    (`git2-0.21.0:tests/end_to_end.rs:362-364`).
    There are 5 test files at the top-level `tests/` directory,
    plus `systest` and `git2-curl` test programs.
  - libgit2 has a large test tree:
    448 files under `tests/libgit2`,
    including status tests for worktree status,
    renames,
    submodules,
    unreadables,
    ignores,
    conflicts,
    skip-worktree fixture open and update-stat-cache behavior,
    and a split-index failure test.
    `git2-0.21.0:src/repo.rs:4791-4798` tests opening a worktree through
    `open_from_worktree`;
    a targeted search found no status test under
    `libgit2/tests/libgit2/worktree/`.
  - `git2-rs` CI matrix:
    stable,
    beta and nightly on Ubuntu,
    macOS stable and Windows stable;
    runs default,
    `https,ssh`,
    `unstable-sha256`,
    combined features,
    `git2-curl` tests,
    `systest`,
    and rustfmt check
    (`git2-0.21.0:.github/workflows/main.yml:11-53`).
    No clippy job or clippy configuration was found in the workflow.
  - libgit2 CI matrix:
    Linux gcc and clang with OpenSSL and mbedTLS,
    older and current Linux images,
    macOS,
    Windows amd64 and x86 with Visual Studio and mingw,
    memory,
    address,
    undefined-behavior and thread sanitizers,
    and valgrind or leak checks
    (`v1.9.8:.github/workflows/main.yml:24-186`).
    CI configures `-DENABLE_WERROR=ON`,
    examples and standalone fuzzers
    (`v1.9.8:ci/build.sh:78-79`),
    and runs fuzz targets through CTest when selected
    (`v1.9.8:ci/test.sh:474-481`).
  - Fuzzing:
    libgit2 has 8 `*_fuzzer.c` targets under `fuzzers/`
    and corpora,
    using libFuzzer or standalone driver mode
    (`v1.9.8:fuzzers/CMakeLists.txt:1-30`,
    `v1.9.8:docs/fuzzing.md:1-80`).
    The target names are commit_graph,
    config_file,
    download_refs,
    midx,
    objects,
    packfile,
    patch_parse,
    and revparse;
    no status fuzzer was found.
  - Mutation and property testing:
    a targeted search for coverage,
    gcov,
    llvm-cov,
    mutation,
    proptest and quickcheck in `.github`,
    `ci`,
    CMake and fuzzers found only the fuzz coverage instructions in
    `docs/fuzzing.md`;
    no mutation harness or committed coverage threshold was found.
  - No test or CI job was run by this task.
- Counterevidence and corroboration:
  the upstream CI and test sources are inspectable and broad;
  the status test coverage has the named gaps in `git2` and no status
  worktree test was found for linked worktrees;
  a test gap is not a hard-gate failure for static screening,
  but validation remains unrun.
- Outcome:
  tests and CI source are inspectable;
  no test or CI job was run;
  recorded gaps:
  no linked-worktree status test found,
  no status fuzzer found,
  and `git2` status integration test excludes unreadable and conflicted
  states.

## Source quality

- Candidate and version:
  `git2` `0.21.0` and libgit2 `v1.9.8` source.
- Claim and decision relevance:
  the skill asks for module and file size,
  type strictness,
  lint policy,
  generated-code boundaries,
  native safety boundaries,
  syntax-boundary tests,
  unreachable-state handling and error propagation.
- Base gate or overlay:
  open-source technology gate,
  source quality.
- Primary source:
  `git2-0.21.0:src/*.rs`,
  `git2-0.21.0:libgit2-sys/lib.rs`,
  `git2-0.21.0:src/repo.rs:481-507`,
  `git2-0.21.0:src/stash.rs:151-175`,
  `v1.9.8:src/libgit2/status.c`,
  `v1.9.8:src/libgit2/diff_generate.c`,
  `v1.9.8:src/libgit2/iterator.c`,
  `v1.9.8:src/libgit2/index.c`,
  `v1.9.8:src/libgit2/repository.c`,
  `v1.9.8:src/libgit2/config.c`,
  `v1.9.8:src/libgit2/refdb_fs.c`,
  `v1.9.8:src/libgit2/submodule.c`,
  `v1.9.8:docs/conventions.md:1-80`,
  and `v1.9.8:CMakeLists.txt:58-63`.
- Measurement record:

```text
# commands run in the clones on 2026-12-20
find git2-rs-git2-0.21.0/src -type f | wc -l
64
wc -l git2-rs-git2-0.21.0/src/*.rs | tail -1
28883 total
wc -l git2-rs-git2-0.21.0/libgit2-sys/lib.rs
4769
wc -l libgit2-v1.9.8/src/libgit2/*.c libgit2-v1.9.8/src/libgit2/*.h | tail -1
92270 total
wc -l libgit2-v1.9.8/src/util/*.c libgit2-v1.9.8/src/util/*.h | tail -1
18346 total
wc -l libgit2-v1.9.8/src/libgit2/status.c libgit2-v1.9.8/src/libgit2/diff_generate.c libgit2-v1.9.8/src/libgit2/iterator.c libgit2-v1.9.8/src/libgit2/index.c libgit2-v1.9.8/src/libgit2/repository.c libgit2-v1.9.8/src/libgit2/config.c libgit2-v1.9.8/src/libgit2/refdb_fs.c libgit2-v1.9.8/src/libgit2/submodule.c
status.c 584
diff_generate.c 1750
iterator.c 2462
index.c 3950
repository.c 4022
config.c 1670
refdb_fs.c 2575
submodule.c 2499
19512 total
```

- Findings:
  - Size and module shape:
    the Rust binding crate has 64 files and 28,883 lines of top-level Rust
    source,
    with `repo.rs` at 4,978 lines and `src/status.rs` at 433 lines;
    the raw C binding file `libgit2-sys/lib.rs` alone is 4,769 lines.
    libgit2's top-level `src/libgit2` C and headers total 92,270 lines,
    and `src/util` adds 18,346 lines;
    the status path spans eight files totaling 19,512 lines.
  - Type strictness:
    the Rust side has Rust's type system and `Result<_, Error>` APIs;
    the C side is portable C99 according to
    `v1.9.8:docs/conventions.md:15-40` (C89 public API,
    C99 subset internal),
    with no memory-safety type system.
    The C library uses manual allocation and pointer handling.
  - Lint policy:
    `git2-rs` CI checks `cargo fmt -- --check`
    (`git2-0.21.0:.github/workflows/main.yml:46-53`);
    no clippy configuration or job was found.
    libgit2 has `.clang-format`,
    conventions documentation and CI `-DENABLE_WERROR=ON`
    (`v1.9.8:ci/build.sh:78-79`);
    no repository lint rule beyond the C compiler warnings was found.
  - Control flow and error handling:
    the Rust wrappers use `try_call!` to turn C return codes into
    `Result`,
    and `panic::wrap` around C callbacks;
    `Repository::state()` panics on an unknown numeric state
    (`git2-0.21.0:src/repo.rs:484-490`),
    and `stash_cb` unwraps UTF-8 conversion of the stash message
    (`git2-0.21.0:src/stash.rs:163`).
    The C code has manual error returns and `goto` cleanup paths
    throughout status,
    diff and index code.
  - Generated-code boundary:
    `libgit2-sys/lib.rs` contains the raw C binding declarations
    and constants;
    no generated marker was found at its top.
    The build script generates `git2_features.h`.
    No generated-code boundary was found inside the status computation.
  - Native safety boundary:
    libgit2 is native C compiled into or dynamically linked with the Rust
    program;
    the native boundary is the FFI declarations in
    `libgit2-sys/lib.rs`,
    with manual C memory management behind it.
    The status path uses no Wasm or interpreter sandbox.
  - Unreachable state and syntax boundaries:
    status source uses `GIT_ASSERT` and explicit error returns;
    `Repository::state()` panics for an unknown state;
    no syntax-boundary test was found for the status output because status
    returns structs,
    not a serialized textual syntax.
- Counterevidence and corroboration:
  the Nul-terminated paths and FFI strings cross the Rust/C boundary,
  and the binding layer's tests include error-path and fixture tests;
  no source quality test or linter was run here.
- Outcome:
  source quality is inspectable;
  the Rust binding is large because it wraps a broad API,
  and the C status path is a large manual-memory codebase;
  validation and compiler checks were not run.

## Maintenance sample

- Candidate and version:
  `git2-rs` `0.21.0` tag and `libgit2` `v2.0.0` / `v1.9.8` releases.
- Claim and decision relevance:
  the skill asks for recent issue and pull-request activity,
  maintainer comments and actions,
  release flow,
  stale bugs,
  security reports,
  and maintainer concentration.
- Base gate or overlay:
  maintenance audit.
- Primary source:
  GitHub API reads of `rust-lang/git2-rs` and `libgit2/libgit2`
  on 2026-12-20,
  `https://github.com/rust-lang/git2-rs`,
  `https://github.com/libgit2/libgit2`,
  `v1.9.8:SECURITY.md:1-20`,
  `v1.9.8:docs/changelog.md:1-75`,
  and `v2.0.0:docs/changelog.md:1-43`.
- Query and result records:

```text
# GitHub search API totals, updated since 2025-12-20, read 2026-12-20
rust-lang/git2-rs issues: 97
rust-lang/git2-rs pull requests: 166
libgit2/libgit2 issues: 161
libgit2/libgit2 pull requests: 400
```

```text
# recent default-branch commit authors since 2025-12-20, first 100 commits
rust-lang/git2-rs: weihanglo 52, DanielEScherzer 27, rust-triage[bot] 12, end41r 3, dkareh 2, robin11030o 2, cleoanka 1, t1mlange 1
libgit2/libgit2: ethomson 80, insaf021 4, velo 4, weihanglo 4, Alind1007 1, DicksonWu654 1, carlosmn 1, csware 1, fajtaiandris 1, hrydarie-1 1, tetsuo 1, vobloeb 1
```

```text
# ten most recently updated git2-rs issues, read 2026-12-20
1348 closed 2026-11-15 created 0 comments closed_by rust-triage[bot]
1347 closed 2026-11-15 created 0 comments closed_by rust-triage[bot]
1322 closed 2026-10-26 created 1 comment closed_by weihanglo
1366 closed 2026-11-28 created 0 comments closed_by rust-triage[bot]
1367 closed 2026-11-28 created 0 comments closed_by rust-triage[bot]
1309 closed 2026-08-12 created 0 comments closed_by rust-triage[bot]
1394 closed 2026-12-17 created 0 comments closed_by rust-triage[bot]
870 closed 2022-08-19 created 2 comments closed_by weihanglo labels enhancement help wanted
1383 closed 2026-12-11 created 0 comments closed_by rust-triage[bot]
1385 closed 2026-12-11 created 0 comments closed_by rust-triage[bot]
```

```text
# ten most recently updated git2-rs pull requests, read 2026-12-20
1371 merged by rust-triage[bot] review weihanglo APPROVED comments raiedition
1400 merged by rust-triage[bot] review weihanglo COMMENTED comments 0
1370 merged by rust-triage[bot] review weihanglo APPROVED comments 0
1399 merged by rust-triage[bot] no review comments weihanglo
1392 merged by rust-triage[bot] review weihanglo APPROVED comments rust-triage[bot]
1398 merged by rust-triage[bot] no review comments weihanglo
1389 merged by weihanglo no review comments 0
1396 merged by rust-triage[bot] review weihanglo COMMENTED comments rust-triage[bot]
1397 merged by rust-triage[bot] no review comments weihanglo
1357 open review DanielEScherzer CHANGES_REQUESTED, fairfairfair-210 COMMENTED comments 6
```

```text
# ten most recently updated libgit2 issues, read 2026-12-20
7122 open created 2025-08-18 comments 3 authors ViscousPot, someusersomeuser
5826 closed by ethomson comments 4 authors aaronfranke, carlosmn, ethomson
7498 closed by ethomson comments 4 authors csware, ethomson, kitknox
7595 open created 2026-12-17 comments 0
7104 open created 2025-07-15 comments 1 author jeanparpaillon
7304 closed by ethomson comments 4 authors csware, ethomson, nulltracer-maker
7574 open created 2026-12-12 comments 0
7590 open created 2026-12-15 comments 0
7586 open created 2026-12-14 comments 0
5564 open created 2020-06-18 comments 7 authors Returner-Pavel, erikmchut, ethomson, olsen232
```

```text
# ten most recently updated libgit2 pull requests, read 2026-12-20
7612 open comments 0 reviews 0
7472 merged by ethomson comments 2 authors AHSauge, ethomson
7471 merged by ethomson comments 2 authors AHSauge, ethomson
7611 open comments 0 reviews 0
7447 merged by ethomson label backport review ethomson APPROVED comments 6 authors ethomson, insaf021, junaid-mahmood
7494 merged by ethomson label backport comments 4 authors ethomson, insaf021
7608 merged by ethomson (v2.0) comments 0 reviews 0
7610 open comments 0 reviews 0
7441 open comments 0 reviews 0
7588 merged by ethomson label backport comments 5 authors ethomson, insaf021
```

```text
# libgit2 releases read 2026-12-20
v2.0.0 published 2026-12-19T18:04:14Z
v1.9.8  published 2026-12-15T11:43:27Z
v1.8.8  published 2026-12-15T11:42:45Z
v2.0.0-rc.1 pre-release published 2026-10-14T20:46:33Z
```

- Findings:
  - `git2-rs` maintenance:
    active commits and merges in the last 12 months,
    with `weihanglo` authoring most recent default-branch commits and
    `rust-triage[bot]` merging many PRs.
    The stable tag `git2-0.21.0` is dated 2026-05-18,
    and GitHub has no release objects for the repository;
    a pre-release tag `git2-0.22.0-rc.1` exists dated 2026-12-05.
    Recent merged work includes progress payload leak fixes
    (`#1371`),
    an index-entry path out-of-bounds fix
    (`#1370`),
    callback payload fixes
    (`#1392`),
    and the `libgit2 v2.0.0` bump
    (`#1396`) on 2026-12-20.
    Of the ten most recently updated PRs,
    nine were merged and one open with changes requested;
    several merged PRs had no review object,
    and issues are often closed by `rust-triage[bot]` after linked PR
    activity.
  - `libgit2` maintenance:
    very active release and review flow around the 2.0.0 release;
    `ethomson` authored most recent default-branch commits,
    reviewed and merged recent PRs,
    and released v2.0.0 on 2026-12-19.
    `v1.9.8` is a security release dated 2026-12-15 with several GHSA
    fixes in `docs/changelog.md:1-75`;
    security reports are directed to GitHub advisories
    (`SECURITY.md:11-18`).
    The issue sample mixes responsive maintainer closures with open
    low-comment issues;
    `#7122` has been open since 2025-08-18,
    and `#5564` since 2020-06-18.
    The ten most recently updated PRs include recent merges and four open
    PRs with no review objects;
    five of the recent merged PRs touched release or backport work.
  - Maintainer concentration:
    high in both projects in the recent 100-commit sample:
    `weihanglo` authored 52 of 100 `git2-rs` commits,
    and `ethomson` authored 80 of 100 `libgit2` commits.
  - Security and compatibility:
    libgit2 publishes security advisories and a supported-version policy
    for the latest two released minor versions;
    the release changelogs record fixed security issues.
    No abandonment signal was found,
    but low-comment open issues and reviewed-versus-unreviewed merge mix are
    recorded limits.
- Counterevidence and corroboration:
  issue count alone is not a maintenance signal;
  the sample records maintainer comments and actions separately from issue
  counts and shows both active releases and some unanswered issues.
- Outcome:
  active maintenance in both projects with high maintainer concentration;
  responsive release flow around 2026-12-19 to 2026-12-20;
  stale open issues and un-reviewed open PRs recorded;
  this is a maintenance finding,
  not a hard-gate failure.

## Human-auditability measurements

- Candidate and version:
  `git2` `0.21.0`,
  `libgit2-sys` `0.18.4+1.9.3`,
  libgit2 `v1.9.8`.
- Claim and decision relevance:
  code that would run inside the prompt should be auditable for feature
  breadth,
  dependency count,
  control-flow shape,
  and filesystem,
  network,
  credential and process concentration.
- Base gate or overlay:
  human-auditability overlay.
- Status:
  measured from source;
  pass as an auditability measurement,
  with the untested runtime limits recorded.
- Primary source:
  `git2-0.21.0:src`,
  `git2-0.21.0:libgit2-sys/lib.rs`,
  `v1.9.8:src/libgit2`,
  `v1.9.8:src/util`,
  `git2-0.21.0:src/status.rs`,
  `git2-0.21.0:src/repo.rs`,
  `v1.9.8:src/libgit2/status.c`,
  and `v1.9.8:src/libgit2/diff_generate.c`.
- Measurement record:
  - Non-test Rust source:
    64 files and 28,883 lines in `git2-rs/src`,
    plus 4,769 lines of raw bindings in
    `git2-rs/libgit2-sys/lib.rs`;
    `repo.rs` is 4,978 lines and `status.rs` is 433 lines.
  - Non-test C and header source:
    top-level `src/libgit2` is 92,270 lines and `src/util` is 18,346 lines;
    the eight status-path files named in section "Source quality" total
    19,512 lines.
  - Runtime dependencies:
    default Rust direct dependencies are four:
    bitflags,
    libc,
    log and libgit2-sys;
    optional https/ssh/cred features add url,
    openssl-sys,
    openssl-probe and libssh2-sys.
    System libgit2 package adds `libssh2`,
    `openssl`,
    `pcre2`,
    `llhttp`,
    `zlib`,
    `glibc` and `libgcc` runtime dependencies.
  - Same-author packages:
    `libgit2-sys` and `git2-curl` are in the same git2-rs workspace;
    libgit2 is a separate upstream project vendored as a submodule.
  - Control-flow shape:
    status is synchronous,
    two-diff and paired-vector C code with a Rust wrapper;
    no event bus or plugin handshake exists in status.
    The workdir iterator is a recursive directory-frame walk
    (`v1.9.8:src/libgit2/iterator.c:1399-1465`);
    the status path has no threads or child process as recorded in section
    "Threads and processes".
  - Credential,
    network,
    filesystem and process concentration:
    status reads local config,
    refs,
    objects,
    index,
    ignore files and worktree files;
    it has no credential or network call.
    The wider crate includes remote,
    credential-helper and network APIs,
    with default features empty;
    the credential helper process path is at
    `git2-0.21.0:src/cred.rs:366-419`.
  - Platform and UI surface:
    POSIX and Windows filesystem and stat handling,
    no TUI or rendering surface;
    libgit2's platform matrix is in its CI.
  - Feature breadth versus verifiability:
    the library covers a broad Git implementation,
    not just status;
    a status-only consumer pays the dependency and native surface of the
    wider library.
- Counterevidence and corroboration:
  the status path itself is a smaller subset of the candidate,
  but the library's whole source and dependency graph are carried by the
  build;
  no static audit tool or runtime profiling was run.
- Outcome:
  measured;
  the status path is inspectable,
  but the candidate carries a large C implementation and a broad Rust binding
  for a prompt status segment.

## Execution manifest written and not run

This manifest is the external execution gate record for a separate task.
It is written and unapproved;
nothing in it was executed for this evidence file.

- Candidate and pinned revision:
  `git2` tag `git2-0.21.0`,
  commit `dffaf272eb0e62ac15b74283c4e488252db9afc3`;
  `libgit2-sys` `0.18.4+1.9.3`
  with libgit2 submodule commit
  `1affb8b19346c4f90e163a9a0364959ff1410f64` (tag `v1.9.3`);
  installed system libgit2 `1:1.9.8-1.1`.
  Clone origins:
  `https://github.com/rust-lang/git2-rs` and
  `https://github.com/libgit2/libgit2`.
  Artifact checksums:
  the source revisions are pinned by Git commit IDs above;
  no downloaded binary archive or release checksum was selected.
- Exact top-level commands proposed:
  not yet approved.
  In a disposable copy of the tagged git2-rs tree with the libgit2 submodule
  checked out at its pinned commit,
  the upstream CI-equivalent commands from
  `git2-0.21.0:.github/workflows/main.yml:36-44` would be:

```sh
# proposed commands, not run
cargo test --locked
cargo test --features https,ssh
cargo test --features unstable-sha256 -- --test-threads=1
cargo test --features https,ssh,unstable-sha256
cargo test -p git2-curl
cargo run -p systest
cargo run -p systest --features unstable-sha256
```

A separate status consumer-boundary probe command is not written here
because the prompt program does not exist yet;
a later task must add that command and inspect it before execution.
- Statically discovered command tree:
  `cargo` builds the Rust workspace and invokes `rustc`;
  `libgit2-sys/build.rs` probes `pkg-config` for `libgit2` in
  `1.9.3..1.10.0`,
  compiles C sources with `cc`,
  and can invoke `git submodule update --init libgit2` when
  `libgit2/src` is absent and vendoring is chosen
  (`git2-0.21.0:libgit2-sys/build.rs:7-125`,
  `:148-305`).
  `git2-rs` `.github/workflows/main.yml` runs `cargo fmt -- --check`
  and the test commands above.
  The files inspected to establish that tree are
  `git2-0.21.0:Cargo.toml`,
  `git2-0.21.0:libgit2-sys/Cargo.toml`,
  `git2-0.21.0:libgit2-sys/build.rs`,
  `git2-0.21.0:.github/workflows/main.yml`,
  and `git2-0.21.0:README.md:28-57`.
  `git2-0.21.0:git2-curl/tests/all.rs:7,67` invokes `git` for the
  git2-curl test target;
  `git2-0.21.0:src/cred.rs:366-419` can spawn a credential helper only if
  the credential feature is exercised.
- Expected reads:
  the disposable source copy,
  the pinned libgit2 submodule source or installed system libgit2 1.9.8,
  system compiler,
  linker,
  `pkg-config`,
  system headers and libraries,
  and test fixture files in a disposable home and scratch volume.
- Expected writes:
  build artifacts under the disposable copy or target directory,
  temporary test repositories under the disposable scratch volume,
  and no writes to the real repository or real home.
- Expected subprocesses:
  `cargo`,
  `rustc`,
  `cc` or the compiler driver,
  `pkg-config`,
  `git` only for the submodule fetch phase or git2-curl tests,
  and the test binaries and shell commands reached by the upstream test
  suite.
  No service manager,
  system bus,
  container runtime outside the chosen isolation boundary,
  or network client is expected after dependency setup.
- Expected network endpoints:
  none during build or status validation after the pinned source and
  toolchain are present;
  any submodule fetch or dependency fetch is a separate inspected phase
  before network is disabled.
- Expected outputs:
  build and test logs with exit statuses,
  status option results from a future consumer probe,
  and a log of any undeclared command,
  write,
  network endpoint or native boundary.
- Isolation boundary,
  image and digest:
  proposed as a disposable container or VM with a pinned image and digest
  before approval;
  no image or digest was selected or fetched by this evidence task.
  Default isolation to apply unless a deviation is recorded and justified:
  2 GiB memory,
  2 CPUs,
  no ambient credentials,
  no real home-directory mount,
  read-only repository mount,
  private scratch write volume,
  and network disabled after the separately inspected dependency phase.
- Proposed ceilings:
  memory 2 GiB,
  CPUs 2,
  processes 256,
  open file descriptors 1024,
  disposable disk 4 GiB,
  build and test wall-clock ceiling 600 seconds,
  and status probe wall-clock ceiling 30 seconds.
  These ceilings are proposed for approval and are not measurements.
  The process or container boundary enforces wall-clock limits rather than
  an external routine timeout command.
- Credential and environment policy:
  no ambient credentials,
  no repository credential file,
  disposable `HOME` and `XDG_RUNTIME_DIR`,
  and no inherited session bus address;
  each run gets one scratch folder under `${HOME}/temp/agent` and keeps
  only a named `keep/`.
- Success conditions:
  build exits 0;
  upstream tests exit 0 and the expected suite and test names appear;
  a future consumer probe shows the expected status flags for staged,
  modified,
  deleted,
  untracked,
  conflicted,
  stash,
  branch and operation states,
  and records how an unfinished call is handled without treating it as
  clean.
- Failure conditions:
  any undeclared command,
  write,
  network endpoint or native boundary stops the run and requires a manifest
  update and inspection before continuing;
  any relevant test failure stops validation;
  any timeout or abandoned read is recorded rather than hidden.
- Cleanup conditions:
  stop processes the run started by recorded process number;
  remove the disposable container or VM through its own tool;
  remove the disposable scratch tree except its named evidence files;
  leave repository files and real home untouched.
- Status:
  written by this evidence task for the external execution gate and not run
  by it;
  execution remains a separate task from this evidence task.

## Other readings checked against source

### Brief readings

- The Starship issue `#301` quotation:
  the brief says a participant wrote in 2019 that another status reader was
  "40 times faster than libgit2 that Starship uses".
  I read issue `#301` and its comments through `gh` on 2026-12-20.
  The quotation is real:
  author `romkatv` wrote on 2019-09-24:
  "The state of the art in Git prompts is
  <https://github.com/romkatv/gitstatus>.
  It's at least 10x faster than any other Git prompt.
  40 times faster than libgit2 that Starship uses."
  The same comment says Starship took 1.8 seconds in a chromium Git repo and
  Powerlevel10k took 45 milliseconds.
  It is a 2019 comparison about Starship's libgit2 use and gitstatus,
  not a measurement of `git2` `0.21.0` or libgit2 `1.9.8`;
  no timing was run here,
  so the reading is corroborated as a historical quotation but not verified
  as a current performance claim.
  In the same issue,
  `matchai` wrote on 2020-02-10 that Starship chose libgit2 over `git status`
  so Git context could work with misconfigured or absent Git,
  and `romkatv` wrote the same day that libgit2 was slow.
  These are historical discussion,
  not primary source or current measurements.
- "I have read none of git2 or libgit2":
  this file supplies the source readings and the clone/line records;
  the brief's statement about its writer is not a claim to reject.
- Measured context:
  the brief names 41,834 tracked files and fifteen worktrees.
  On 2026-12-20 in the main checkout,
  `git ls-files | wc -l` printed `41874`,
  and `git worktree list --porcelain | grep -c '^worktree '` printed `19`.
  Other sessions commit and add worktrees concurrently,
  so the counts differ from the brief's measured context;
  this file does not use those counts as a candidate behavior claim.
  The named settings `core.untrackedCache=true` and
  `core.fsmonitor=false` matched the brief.
- Git status marker wording:
  the planning record at lines 54 to 61 names the `Git status` segment and
  says the owner chose every segment;
  the exact phrase "The stash,
  deleted,
  modified and untracked markers"
  appears in the brief and not in the planning record text read here.
  This file treats that phrase as the task's requirement for the segment.
- No source read by the brief's writer:
  this file records the actual source citations and clone identities;
  no disagreement with the candidate source is asserted from the brief's
  unread state.

### Source readings corrected or qualified

- `git2` version to treat as newest release:
  the repository has no GitHub Releases API objects;
  the stable tag is `git2-0.21.0`,
  while tag `git2-0.22.0-rc.1` is a pre-release.
  This evidence clones and records the stable tag as the newest release,
  and records the pre-release tag separately in section
  "Upstream source and version provenance".
- Which libgit2 is linked:
  the brief asks to record which libgit2 the crate builds or links.
  The tag's own `libgit2-sys` source is `0.18.4+1.9.3` with submodule
  `v1.9.3`,
  but the build script accepts a system library in `1.9.3..1.10.0`,
  and this machine has system libgit2 `1.9.8`.
  The newest libgit2 release `v2.0.0` is not accepted by `git2` `0.21.0`.
  This is a version-boundary qualification,
  not a rejection of the task's
  request to clone the newest releases:
  both `git2-0.21.0` and libgit2
  `v2.0.0` were cloned,
  and `v1.9.8` was additionally cloned to read the 1.9.x library that the
  build would link here.
- No status timeout or partial result:
  the source shows no cancellation or progress callback in the status API;
  an unfinished read is not marked as unfinished because no unfinished result
  is returned.
  A prompt program must impose any timeout outside this API and must not
  present an abandoned call as a finished clean status.

## What stays open

- No candidate build,
  test,
  binary,
  script,
  or status read was executed;
  no runtime timing or display behavior was measured;
  the execution manifest was not run.
- The installed distro libgit2 `1.9.8` build recipe and patches were not read.
- The vendored libgit2 `v1.9.3` source tree was not separately cloned or read
  line by line;
  source lines are cited from `v1.9.8` and `v2.0.0`.
- libgit2 issue `#7104` about xdiff in `COPYING` and the linking exception is
  open;
  its resolution was not known on 2026-12-20.
- Linked-worktree status behavior,
  split-index failure,
  sparse checkout behavior,
  and submodule status were read from source and tests,
  not run.
- No score,
  ranking,
  or recommendation was produced;
  another run writes the vet report and vets `gix`,
  and this file stops at targeted source evidence.
