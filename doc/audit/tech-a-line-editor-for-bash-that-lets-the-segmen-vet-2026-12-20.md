# Flyline as a bash line editor for independent prompt segments: technology vet (2026-12-20)

Not final and not approved.
No candidate is recommended and no candidate is scored in this report.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  live vet report;
  Flyline screening recorded in this revision.
- Lifecycle phase in this revision:
  serious alternative.
  Flyline passed the screening hard gates and warrants targeted evidence;
  its hard-gate-confirmed phase is recorded in the targeted evidence revision
  or an earlier exit.
- Candidate ownership:
  this report owns Flyline.
  The candidate ledger names ble.sh and GNU readline kept with a repaint of our own;
  their evidence and gate outcomes belong to their separate runs and files,
  linked from the ledger.
- Recommendation and scoring:
  none.
  Scoring is not reached in this report;
  neither Flyline nor any other candidate receives a rating or score here.
- What was done and checked in this revision:
  read the owner requirement record,
  the handover,
  the governing skill and the repository's decision record on GPL compatibility;
  froze context,
  hard constraints,
  criteria and weights;
  computed the compatibility fingerprint;
  checked for prior compatible reports.
- What is open:
  discovery,
  Flyline screening and Flyline targeted evidence follow in later commits.
  The `before-enter` preference and the choice of what computes each segment remain unresolved owner questions.

## Report metadata

- Subject:
  a line editor for bash that lets the segments of a prompt be computed and displayed independently of each other.
- Scope:
  the line-editor dependency for the owner's bash prompt replacement recorded
  in [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md);
  this report vets Flyline and keeps the candidate ledger for all three named candidates.
  ble.sh evidence:
  [`doc/audit/evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md`](evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md).
  Readline kept with a repaint of our own evidence:
  [`doc/audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md`](evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md).
- Started:
  2026-12-20T09:08:29-05:00.
- Last updated:
  2026-12-20T09:37:08-05:00,
  the first revision.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.claude/skills/choosing-technology/SKILL.md` copy is byte-identical:
  `diff` printed nothing and both files hash to that value.
- Compatibility fingerprint:
  `68976c7a7260f567e9f10700eda2c12864bb8deaf3112092448c4b1bb7ce4e53`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input printed in section "Fingerprint input".
  All strings are ASCII;
  set-valued arrays are sorted and no value repeats.
  The computation ran from the same printed input and produced that value.
- Active audit owner:
  this Pi run,
  Flyline-only vet,
  in the main checkout `/home/user/Monochromatic` on branch `main` with no worktree.
  No second agent wrote this report.
- Prior compatible report:
  none.
  No file under `doc/audit/` carries this subject slug before this report.
  Repository precedent is recorded in the ledger;
  no prior Flyline vet report exists.
- Report lock:
  `~/temp/agent/technology-vet-locks/47abb485fd6bef92002525fa43e0e61ea692bd6de8ffeeacc949e4e18064171d.lock`,
  a create-new lock directory keyed by the SHA-256 of the absolute report path,
  with its `owner.json` records kept in the run scratch `keep/lock-record.json`.
  The first write creates the report path with create-new semantics;
  later revisions write a sibling temporary file,
  re-read the report hash under the lock,
  and rename the temporary file into place.

## Fingerprint input

```jsonc
// doc/audit/tech-a-line-editor-for-bash-that-lets-the-segmen-vet-2026-12-20.md
{
  "schemaVersion": 1,
  "subject": "a line editor for bash that lets the segments of a prompt be computed and displayed independently of each other",
  "decisionScope": "Vet Flyline as the bash line editor for prompt segments computed and displayed independently, for the owner requirement record doc/planning/bash-prompt-to-replace-starship.md; the candidate ledger names ble.sh and GNU readline kept with a repaint of our own, whose evidence is in separate linked files.",
  "hardConstraints": [
    "H1 bash stays: the line editor runs in bash 5.3.20 on Linux x86-64; replacing readline is allowed and changing to fish or zsh is not",
    "H2 each prompt segment is computed and displayed asynchronously relative to every other segment; one slow segment neither delays nor redraws another",
    "H3 a prompt segment that does not fit moves as a whole; broken intermediate display during asynchronous rendering is acceptable",
    "H4 source is inspectable, license is compatible with LGPL-3.0-or-later, and any prebuilt artifact maps to source with a published checksum and release workflow",
    "H5 runs on Linux x86-64 with bash 5.3.20 and OdyTTY 0.17.5 for one user on a workstation"
  ],
  "deployment": {
    "architecture": "x86_64",
    "os": "Linux (CachyOS)",
    "shell": "GNU bash 5.3.20(1)-release",
    "terminal": "OdyTTY 0.17.5",
    "usage": "one user, workstation"
  },
  "trustBoundary": "line editor loaded inside the interactive GNU bash process on the owner workstation; reads prompt strings and shell state and may run configured external commands for prompt segments, with no credentials or network required in the prompt path",
  "incumbent": {
    "name": "GNU readline as bash ships it, kept, with a repaint of this repository's own",
    "version": "bash 5.3.20-3 / readline 8.3.6-1.1"
  },
  "baseCategories": ["inspectable open-source local technology"],
  "overlays": [
    "high-trust execution in an agent, plugin, hook, CI runner, or credential boundary",
    "incumbent dependency replacement",
    "native, Wasm, prebuilt binary, or generated-code boundary"
  ]
}
```

## Context and hard constraints

The owner requirement record is
[`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
section "What the owner requires",
lines 9 to 42 at commit `ef44c20353b`.
Its measured context on 2026-12-20 is Linux x86-64 (CachyOS),
GNU bash,
the terminal OdyTTY 0.17.5,
one user and one workstation.

The binding requirements quoted there:

- bash stays:
  "I'm not moving to fish and I'm not changing anything other than the prompt."
  At lines 31 to 33.
  The later answer allows replacing readline (lines 34 to 37).
- Segment independence and asynchronous rendering:
  "Allow replacing readline,
  but each segment needs to be async vs each other and displayed async vs each other too."
  At lines 34 to 37.
  "A prompt should be (almost) completely async,
  even if displayed weirdly."
  At lines 13 to 15.
  A broken display is accepted for async:
  "It's fine if the display is very broken - I know there has to be some sacrifices
  and I'm willing to sacrifice that for async."
  At lines 16 to 18.
- Whole-segment wrapping:
  "I would expect a better prompt to be able to intelligently wrap the entire clock."
  At lines 29 to 30.
- No ready-made tool is expected:
  "We've seen enough and we can conclude there's no such thing ready-made."
  At lines 41 to 42.
  The planning record says the broad search was therefore not run (lines 141 to 142).

The planning record's handover says no candidate was run and the repaint of a
first line under plain readline is an untested idea
([`doc/handover/bash-prompt-to-replace-starship.md`](../handover/bash-prompt-to-replace-starship.md)).

Base component classification for every candidate in the ledger:
inspectable open-source local technology.

Active overlays:

- incumbent dependency replacement:
  the prompt program replaces Starship and the line editor may replace GNU readline as bash ships it.
- high-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary:
  every candidate's code runs inside the owner's interactive shell.
- native,
  Wasm,
  prebuilt binary,
  or generated-code boundary:
  Flyline ships compiled loadable builtins;
  all candidates load code into or beside bash.

Hard constraints,
frozen before candidate ratings:

- H1 bash stays:
  the line editor runs in bash 5.3.20 on Linux x86-64;
  replacing readline is allowed and changing to fish or zsh is not.
  Source:
  owner requirement lines 31 to 37 and measured context.
- H2 segment independence:
  each prompt segment is computed and displayed asynchronously relative to every other segment;
  one slow segment neither delays nor redraws another.
  Source:
  owner requirement lines 13 to 18 and 34 to 37.
- H3 whole-segment wrapping:
  a prompt segment that does not fit moves as a whole;
  broken intermediate display during asynchronous rendering is acceptable.
  Source:
  owner requirement lines 29 to 30 and 16 to 18.
- H4 inspectability,
  license,
  provenance:
  source is inspectable,
  the license is compatible with LGPL-3.0-or-later,
  and any prebuilt artifact maps to source with a published checksum and release workflow.
  Source:
  repository license (`LICENSE`,
  `LICENSES/LGPL-3.0-or-later.txt`,
  `package/linter/monochromatic-lint/Cargo.toml:6`) and the skill gates.
- H5 platform and terminal:
  runs on Linux x86-64 with bash 5.3.20 and OdyTTY 0.17.5 for one user on a workstation.
  Source:
  the brief's measured context.

That LGPL-3.0-or-later code may combine with GPL-3.0 code is recorded in
[`doc/decision/music-player-third-party-licenses.md`](../decision/music-player-third-party-licenses.md),
lines 77 to 81.

## Frozen criteria and weights

The criteria below were frozen before any candidate-specific rating.
They apply to every candidate in the ledger.
Hard gates are outside arithmetic and cannot be offset by points.
No rating or score is assigned in this report because scoring comes after finalist validation,
which has not run;
Flyline's hard-gate outcome is recorded from targeted evidence.

- C1 Segment independence and asynchronous display behavior,
  weight 5:
  whether one slow segment neither delays nor redraws another,
  and whether pending and previous output stay visible while a segment computes.
  Priority comes from the owner's explicit async requirement.
- C2 Whole-segment layout and wrapping,
  weight 4:
  whether a segment that does not fit moves as a whole and keeps its content;
  broken intermediate display is accepted,
  settled layout is measured.
  Priority comes from the owner's clock-wrapping expectation.
- C3 Human-auditability of code running inside the shell,
  weight 5:
  source size,
  unsafe or FFI surface,
  control-flow and rendering surface,
  credential,
  network,
  filesystem and process-execution boundaries.
  Priority comes from the high-trust overlay.
- C4 Dependency surface and build provenance,
  weight 4:
  direct and transitive dependencies,
  same-author dependencies,
  prebuilt artifacts,
  checksums,
  release workflow and reproducibility limits.
- C5 Terminal feature footprint on OdyTTY 0.17.5,
  weight 3:
  terminal modes,
  escape queries and protocols required for the editor to work,
  and whether OdyTTY is known to support them.
- C6 Integration fit for our own segment computation,
  weight 3:
  how segments are declared and how our own segment program would feed them;
  this does not score `before-enter` because that is an unresolved preference.
- C7 Upstream tests and CI strength,
  weight 3:
  unit,
  integration,
  end-to-end,
  property,
  fuzz and mutation evidence,
  platform matrices and required CI jobs.
- C8 Maintenance responsiveness and release cadence,
  weight 3:
  sampled issue and pull-request support,
  merge latency,
  release recency,
  whether merges reach releases,
  and maintainer concentration.

Weights are 1 through 5 from the owner's stated priorities and the active overlays;
unspecified priorities default to 1 but none here is unassigned.
No criterion is removed from any denominator.

## Unresolved preferences

These are owner questions,
not hard constraints and not scored here:

- Whether `before-enter` must keep working under a line editor that replaces readline:
  the owner has not been asked
  ([`doc/handover/bash-prompt-to-replace-starship.md`](../handover/bash-prompt-to-replace-starship.md),
  line 32).
  Each candidate's evidence records what it offers for a function before a typed line is accepted;
  this report does not reject a candidate on this preference.
- What computes each prompt segment and in what language:
  the planning record lists it as a separate dependency to put to the owner
  (lines 143 to 149).
  Flyline's custom prompt widget launches an executable command,
  not an in-shell function,
  so this preference affects integration fit.
- Whether the owner waives or narrows H3 if Flyline's renderer does not move a whole segment:
  H3 is frozen as a binding requirement from the owner's words;
  changing it would change Flyline's hard-gate outcome and requires a new screening.
- Whether a terminal feature required by a candidate must be confirmed against OdyTTY before adoption:
  no candidate code and no OdyTTY probe was run in this evaluation.

## Query schedule and discovery records

The owner decided that nothing ready-made fits:
"We've seen enough and we can conclude there's no such thing ready-made."
That is in [the owner requirement record](../planning/bash-prompt-to-replace-starship.md),
lines 41 to 42.
The record then says the broad search the skill offers was not run
(lines 141 to 142).
The brief therefore limits discovery to the candidate sources the skill exempts from check-in:
the agent's general knowledge,
the owner's picks,
and repository precedent.
No registry enumeration and no web peer search was run by this evaluation;
their absence is an owner decision recorded in the requirements,
not a blocked provider.

The literal schedule that was run:

- Repository precedent and prior reports:
  - `rg -i '\bflyline\b' doc package .agents -l` found `doc/planning/bash-prompt-to-replace-starship.md` and
    `doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md`.
  - `rg -i '\bble\.sh\b|ble-sh' doc package .agents -l` found the same planning record and prior-art research,
    plus unrelated matches in planning JSON and tests.
  - `rg -n -i 'readline' doc/planning doc/decision doc/handover doc/troubleshooting -l`
    found `doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md`,
    `doc/planning/bash-prompt-to-replace-starship.md` and unrelated tools.
  - `ls doc/audit | rg 'vet|bash|prompt|editor|flyline|ble|readline'` listed existing vet reports;
    none has this subject slug and none vets Flyline,
    ble.sh or readline kept.
  - `rg -n '"incumbent"' doc/audit/*.md | head -10` showed incumbent patterns in other reports;
    no prior line-editor vet.
  - Planning record sections "Candidates against the requirements"
    (lines 88 to 124) and "Next step" (lines 139 to 150) named the three line-editor candidates.
- Named-candidate metadata reads with `gh` on 2026-12-20:
  - `gh release view --repo HalFrgrd/flyline` and `gh release view --repo HalFrgrd/flyline --json ...`
    (release v1.11.0,
    published 2026-11-16T20:52:48Z,
    assets and sizes);
    `gh release list --repo HalFrgrd/flyline --limit 10` (10 releases);
    `gh api repos/HalFrgrd/flyline`
    (GPL-3.0 license field,
    1457 stars,
    69 open issues and PRs,
    pushed 2026-12-15T18:42:24Z,
    not archived).
  - `gh release view --repo akinomyoga/ble.sh`
    (latest v0.4.0-devel3,
    published 2023-04-03T14:21:06Z;
    nightly prerelease listed);
    `gh release list --repo akinomyoga/ble.sh --limit 10` (10 releases);
    `gh api repos/akinomyoga/ble.sh`
    (BSD-3-Clause,
    5001 stars,
    95 open issues and PRs,
    pushed 2026-10-31T08:31:47Z,
    not archived).
  - `gh pr view 7708 --repo starship/starship --json ...` and `gh pr view 7772 --repo starship/starship --json ...`
    verified the Starship reading,
    and fetched `src/init/starship.bash` at PR 7772 head `15c10e1c912ec8755e7618d3ff45eb7d9fc4049e`.
  - No pagination was needed for the named repositories' metadata reads;
    the release lists were capped at 10 by `--limit 10` and each returned 10 entries,
    which is recorded as a provider limit and not as saturation of a discovery class.

No query returned new candidates beyond the three below.
The general-knowledge source added no candidate because the owner concluded no
ready-made tool fits and named bash line editors only.

Discovery result:
"covered by the owner's picks and repository precedent,
with no broad search by owner decision;
three candidates named".

## Candidate ledger

Each row is a subsection giving candidate,
discovery source,
base category,
overlays and screening result.

### Flyline

- Candidate:
  Flyline,
  `https://github.com/HalFrgrd/flyline`,
  release `v1.11.0` at commit `bc658cff3919d6917986253be02ba1588a6843a3`,
  published 2026-11-16T20:52:48Z.
- Discovery source:
  the owner's pick,
  named at [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md)
  lines 97 to 100 and 145;
  prior-art research mentions it at
  [`doc/research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md`](../research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md),
  `Others`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement,
  high-trust execution inside the interactive shell,
  native and prebuilt binary boundary.
- Screening result:
  recorded in the screening phase commit of this report.

### ble.sh

- Candidate:
  ble.sh,
  `https://github.com/akinomyoga/ble.sh`,
  clone at commit `152942758f567e51fd17bdc7b3783d27b3c476aa`,
  working-tree version `0.4.0-devel4`,
  latest non-prerelease `v0.4.0-devel3`.
- Discovery source:
  named in the planning record's Starship bullet (lines 115 to 122) as what bash needs for a right prompt,
  and mentioned in the prior-art research.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement,
  high-trust execution inside the interactive shell.
- Screening result and evidence:
  owned by the separate ble.sh run at
  [`doc/audit/evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md`](evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md);
  this report does not state that candidate's gate outcomes.

### GNU readline as bash ships it, kept, with a repaint of this repository's own

- Candidate:
  GNU readline as bash ships it (`bash 5.3.20-3`,
  `readline 8.3.6-1.1` on this machine),
  kept,
  with a repaint of this repository's own.
- Discovery source:
  incumbent named by the owner's requirement "Allow replacing readline"
  (planning record lines 34 to 37) and the planning record's line-editor
  candidate "readline with a repaint of our own" (lines 145 to 146).
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement,
  high-trust execution inside the interactive shell.
- Screening result and evidence:
  owned by the separate readline run at
  [`doc/audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md`](evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md);
  this report does not state that candidate's gate outcomes.

## Screening gates for Flyline

Flyline is a serious alternative.
No screening hard gate failed,
so targeted evidence is warranted.
Screening facts come from GitHub release metadata,
the repository README,
the release and CI workflow files,
and file presence in the clone at tag `v1.11.0`;
no candidate code was executed.

- Category fit:
  pass.
  Flyline is a bash line editor,
  loaded as a bash loadable builtin (`README.md:100,110,137`),
  and its README calls it a readline replacement (`README.md:16,920`).
  This fits the required line editor for bash.
- H1 bash stays:
  pass at screening.
  It runs inside GNU bash as a loadable builtin;
  the release publishes `x86_64-unknown-linux-gnu` assets
  (`gh release view`,
  release `v1.11.0`,
  2026-11-16T20:52:48Z),
  and CI runs bash integration tests on 4.4,
  5.0 and 5.3
  (`.github/workflows/ci.yml:47-85`).
  Replacing readline is allowed by the owner requirement (lines 34 to 37).
- H2 segment independence:
  pending targeted evidence.
  The README advertises background prompt widgets
  (`README.md:361-405`);
  source behavior is not read until targeted evidence.
- H3 whole-segment wrapping:
  pending targeted evidence.
  No README or release metadata settles what the renderer does when a right-aligned segment does not fit.
- H4 license,
  inspectability and provenance:
  pass at screening.
  - License:
    source is MIT (`LICENSE-MIT:1-3`),
    distributed binaries and combined works are GPL-3.0 because they load into GNU bash (`LICENSE-GPLv3:1-4`,
    `README.md:978-984`),
    and the GitHub API license field is `GPL-3.0`.
    GPL-3.0 is compatible with the repository's LGPL-3.0-or-later
    (`doc/decision/music-player-third-party-licenses.md:77-81`).
  - Inspectability:
    full Rust source is in the public clone at the tagged commit `bc658cff3919d6917986253be02ba1588a6843a3`.
  - Provenance:
    each release asset is built by `.github/workflows/release.yml:38-110` from the pushed tag in this repository;
    the workflow builds `libflyline.so` with cross or cargo,
    writes a `.sha256` sidecar,
    and uploads both assets.
    The published sidecar for the Linux gnu archive was read:
    `40b30c88aabc8baf23e547af9ffd3388cbfa4b044df1ab53f2ba997a66bf436a`
    for `libflyline-v1.11.0-x86_64-unknown-linux-gnu.tar.gz`.
  - `build.rs:1-60` uses only `git rev-parse`,
    `rustc --version`,
    `TARGET` and `SOURCE_DATE_EPOCH` for embedded build strings.
  - Local build and upstream CI commands are inspectable in `docker-bake.hcl`,
    `Cargo.toml` and `docker/builder.Dockerfile:1-58`.
- High-trust code is inspectable:
  pass at screening.
  All code that would run in the shell is public source.
- Required platform unsupported:
  pass at screening for Linux x86-64.
  The release matrix includes `x86_64-unknown-linux-gnu`
  (`.github/workflows/release.yml:47`).
  OdyTTY 0.17.5 terminal feature support is pending targeted evidence.
- Unknown build provenance:
  pass at screening.
  The tag-to-build workflow,
  source and checksum sidecar are public;
  targeted evidence records the limits (unpinned toolchains and unpinned action versions in the workflow).
- Reproducible validation has inspectable path:
  pass at screening.
  The source has `Cargo.toml`,
  `Cargo.lock`,
  unit test library target and Docker-based integration test harness.
  No validation ran yet;
  the execution gate is recorded in this report.
- Security boundary inspectable:
  pass at screening.
  Source is readable;
  its unsafe FFI and process execution surface are audited in targeted evidence.

Screening evidence record for the gate that settles provenance and license:

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`,
  Linux x86-64 release asset `libflyline-v1.11.0-x86_64-unknown-linux-gnu.tar.gz` with published SHA-256
  `40b30c88aabc8baf23e547af9ffd3388cbfa4b044df1ab53f2ba997a66bf436a`.
- Claim:
  Flyline's license and published prebuilt map to inspectable source and a compatible license.
- Gate and status:
  H4 license and provenance,
  pass at screening.
- Primary URL and section:
  `https://github.com/HalFrgrd/flyline/releases/tag/v1.11.0`,
  assets listing;
  `README.md` section "Licensing & Acknowledgements";
  accessed 2026-12-20.
- Clone path and commit:
  `/home/user/temp/agent/pi-vet-bash-line-editors-for-independent-prompt-segments-1-scratch/flyline-2026-12-20`,
  `bc658cff3919d6917986253be02ba1588a6843a3`.
- Source range and excerpt:
  `LICENSE-MIT:1-3` "MIT License / Copyright (c) 2026 Hal Frigaard";
  `README.md:983` "precompiled binaries & combined works ... governed by the GNU General Public License v3";
  `.github/workflows/release.yml:98-110` tar,
  `shasum -a 256`,
  upload.
- Corroboration and counterevidence:
  GitHub API license field `GPL-3.0`;
  published sidecar hash matches the asset name in the release listing;
  the workflow uses unpinned `dtolnay/rust-toolchain@stable` and `cross` under `taiki-e/install-action@v2`,
  which limits reproducing the exact binary later and is carried to targeted evidence.
- Outcome and reason:
  pass at screening;
  source and provenance are not hidden,
  and the license is compatible with LGPL-3.0-or-later.
