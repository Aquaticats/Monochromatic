# Flyline as a bash line editor for independent prompt segments: technology vet (2026-12-20)

Not final and not approved.
No candidate is recommended and no candidate is scored in this report.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  report complete for Flyline,
  not final and not approved.
- Lifecycle phase in this revision:
  serious alternative.
  Flyline exited on hard constraint H3 in targeted evidence,
  so it never reached hard-gate confirmed.
  The terminal outcome for Flyline is no validated finalist;
  no candidate is recommended and no score is assigned
  (score:
  not applicable).
- Candidate ownership:
  this report owns Flyline only.
  The candidate ledger names ble.sh and GNU readline kept with a repaint of our own;
  their evidence is in the linked files and their gate outcomes belong to those runs.
- Recommendation and scoring:
  none.
  Score:
  not applicable.
  This report stops at the targeted-evidence hard gate,
  before finalist validation and scoring.
- What was done and checked:
  read the owner requirement record,
  the handover,
  the governing skill and the repository's decision record on GPL compatibility;
  froze context,
  hard constraints,
  criteria and weights;
  computed the compatibility fingerprint;
  checked for prior compatible reports;
  recorded discovery and the candidate ledger;
  screened Flyline on release metadata;
  read Flyline's source at `v1.11.0` for prompt computation,
  right-aligned prompt layout,
  key bindings,
  terminal features,
  dependencies and build provenance;
  audited its tests,
  CI and maintenance sample;
  and wrote its execution manifest.
  No candidate code was executed.
- What is open:
  the candidate's unresolved owner preferences:
  `before-enter` compatibility,
  the segment-computation language and H3's waiver question;
  finalist validation and scoring,
  which are not reached because H3 failed;
  and the other two candidates' linked evidence.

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
  2026-12-20T09:40:38-05:00,
  the fourth revision.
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
  with one `owner.json` record created for each write and removed after the lock is released.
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
  passed screening and became a serious alternative;
  exited on hard constraint H3 in targeted evidence;
  not hard-gate confirmed,
  not validated,
  not scored and not recommended.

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

## Targeted evidence for Flyline

Clone path for every source citation in this section:
`/home/user/temp/agent/pi-vet-bash-line-editors-for-independent-prompt-segments-1-scratch/flyline-2026-12-20`,
shallow clone of `https://github.com/HalFrgrd/flyline` at tag `v1.11.0`,
commit `bc658cff3919d6917986253be02ba1588a6843a3`,
dated 2026-11-16T20:46:50Z.
That clone path is in the run's scratch folder and expires;
the upstream repository URL and commit identify every citation.
Commands run in this phase were reads only:
`gh release view`,
`gh release list`,
`gh api` for repository metadata,
issues and pull requests,
`gh pr view`,
`curl` for the published `.sha256` sidecar and the GNU tarballs used to read readline,
`rg`,
`rg --files`,
`wc`,
`sha256sum`,
`tar xzf`,
and `gh repo clone` for Flyline and ble.sh.
No Flyline installer,
build,
test,
binary,
`source`,
or script was run.

### Evidence record: segment computation and asynchronous display (H2)

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`,
  `libflyline-v1.11.0-x86_64-unknown-linux-gnu.tar.gz`.
- Claim and decision relevance:
  whether each prompt segment is computed and displayed asynchronously relative to every other segment,
  so one slow segment neither delays nor redraws another;
  this is hard constraint H2 and criterion C1.
- Gate and status:
  H2 targeted evidence;
  pass with caveats recorded below.
- Primary URL and section:
  `https://github.com/HalFrgrd/flyline` `README.md` sections "Rich prompts" and "Custom command widget",
  and the cloned source at the commit above;
  accessed 2026-12-20.
- Source ranges and excerpts (path relative to clone):
  - `src/bash_builtin.rs:104-180` and `291-310`:
    Flyline installs `flyline_get_char` as the bash input getter;
    `app::get_command` is called when the bash input stream needs input
    (`src/bash_builtin.rs:141-143`).
  - `src/app/mod.rs:249-260`,
    `src/app/mod.rs:506-527`,
    `src/prompt_manager.rs:1314-1535`:
    `get_command` creates an `App` and `PromptManager` per command input;
    `PromptManager::new` parses `PS1`,
    `RPS1`/`RPROMPT`,
    `PS1_FILL`,
    `PROMPT_RULER`,
    `PS2` and creates prompt segments,
    including widget segments.
  - `src/prompt_manager.rs:158-172`:
    "A custom-command widget.
    On each render the child process is polled with `try_wait`;
    once it exits the output ... is shown.
    While still pending the placeholder string is shown.";
    "Each segment is fully independent:
    two occurrences of the same widget name in a prompt string each run their own process."
  - `src/prompt_manager.rs:639-687`:
    each `PromptWidget::Custom` occurrence calls `spawn_widget_child`;
    `let timeout_ms = w.block.unwrap_or(0);`
    (comment at lines 643-646:
    "Default to 0 ms when `block` is not specified;
    a 0 ms timeout performs a single non-blocking `try_wait` and moves on immediately");
    a still-running child becomes `WidgetCustomState::Pending` with `resolve_placeholder(w)` (lines 674-682).
  - `src/settings.rs:152-180`:
    default placeholder is `Placeholder::Prev`;
    its doc says "Show the previous output of the command (empty on the very first run)";
    `block` doc says `None` defaults to 0 and the command immediately goes to the background if it has not finished.
  - `src/prompt_manager.rs:1213-1254`:
    `spawn_widget_child` splits the configured `command` into program and
    arguments and calls `std::process::Command::new(prog).args(args)` with piped stdout and stderr;
    the command is an argv program,
    not a shell function or shell string.
  - `src/cli.rs:1259-1268`:
    `--command` is split by `shlex::split(&command)`;
    no shell is involved at spawn time.
  - `src/prompt_manager.rs:1004-1037`:
    `advance_pending_widgets` iterates widgets and calls `child.try_wait()`;
    `Ok(None) => None` leaves the placeholder;
    `Ok(Some(status))` calls `collect_and_finalize`.
  - `src/prompt_manager.rs:1262-1312`:
    `collect_and_finalize` reads stdout and stderr,
    logs exit,
    converts successful stdout to spans,
    stores it in `prev_output`,
    and otherwise builds `WidgetCustomState::Failed`.
  - `src/prompt_manager.rs:1537-1618`:
    `get_ps1_lines` calls `advance_pending_widgets` on every left prompt line,
    right prompt line,
    fill and ruler,
    then `format_prompt_line` converts segments to tagged spans.
  - `src/app/mod.rs:993-1001` and `1174-1178`:
    the event loop uses `frame_rate` 24 by default and `idle_frame_rate` 0.2
    after `IDLE_TIMEOUT` 30 s (`src/app/mod.rs:87`,
    `src/settings.rs:441-442`);
    a periodic redraw happens when the refresh interval elapses.
  - `src/app/mod.rs:864` and `983`:
    each draw is bracketed by `begin_synchronized_update` and `end_synchronized_update`.
  - `src/app/ui.rs:576-692`:
    `create_content` requests prompt lines from `get_ps1_lines` and draws them
    as one content frame.
- Outcome and reason:
  computation is per-segment and non-blocking by default:
  each widget occurrence runs its own child command,
  polling is non-blocking `try_wait` on each render,
  and a still-pending segment displays its placeholder or previous output.
  One slow segment does not block another segment from starting or from showing its own output at the next frame.
  Caveats:
  (a) a widget result is shown by repainting the whole prompt panel,
  not by updating one segment's cells in isolation;
  any widget completion therefore repaints the whole prompt,
  though it does not delay the other segments' values;
  (b) after 30 s idle the refresh rate drops to 0.2 fps,
  so an idle prompt may take up to about 5 s to display a finished result;
  (c) `prev_output` is shared per widget definition across occurrences,
  and the default placeholder shows the previous output,
  not per-occurrence history;
  (d) a widget command is an argv process,
  not a shell function;
  if the owner's segment code is a shell function it needs a wrapper program
  or an external program.
  H2 is not the gate that failed;
  H3 is.

### Evidence record: right-aligned prompt part that does not fit (H3)

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  what the editor does when the right-aligned part of a prompt line does not fit;
  the owner requires that a segment that does not fit moves as a whole
  (H3 and criterion C2).
- Gate and status:
  H3 targeted evidence;
  fail.
- Primary URL and section:
  `https://github.com/HalFrgrd/flyline` `README.md` sections "RPS1 / RPROMPT" and "PS1_FILL",
  and cloned source at the commit above;
  accessed 2026-12-20.
- Source ranges and excerpts (path relative to clone):
  - `README.md:164-171` documents `RPS1`/`RPROMPT` as the right prompt;
    `README.md:173-184` documents `PS1_FILL` as the gap filler;
    neither section documents a whole-segment overflow rule,
    and no `overflow` setting was found in `src/settings.rs` or `src/cli.rs`.
  - `src/prompt_manager.rs:1582-1596` produces the left and right prompt
    as `Vec<TaggedLine>`;
    `src/app/ui.rs:680-697` passes them to `content.write_tagged_line_lrjustified(tagged_l, fill, tagged_r, ...)`.
  - `crates/flycontent/src/builder.rs:408-484` is that function.
    Its doc comment at lines 408-411 says "Write a tagged line left-aligned,
    fill the gap,
    then write another tagged line right-aligned — all on the same terminal row.
    If the left line wraps to a second row the fill and right line are skipped."
    Its body does:
    - line 421:
      `let r_width = r_line.width();`
    - line 423:
      `self.write_tagged_line(l_line, false);`
    - line 427:
      `if self.cursor_pos.row == starting_row {`
    - line 428:
      `let target_col = self.width.saturating_sub(r_width);`
    - lines 450-478:
      move or draw fill up to `target_col`;
    - line 481-483:
      `if r_width > 0 { self.write_tagged_line(r_line, false); }`
      outside the `if` that tests whether the left line wrapped.
    The actual code therefore does not skip the right line when the left wraps;
    it writes the right line at the current cursor on the next row.
  - `crates/flycontent/src/builder.rs:324-390` `write_span_internal` writes
    every grapheme at the cursor and wraps a grapheme to the next row when `cursor_pos.col + graph_w > right`
    (`move_to_next_insertion_point`,
    lines 250-322);
    a wide or long segment is split between graphemes,
    not moved as a whole.
  - `crates/flycontent/src/builder.rs:1383-1438` and `1441-1504` test generic wrapping,
    truncation and area writes,
    but no test calls `write_tagged_line_lrjustified`
    (`rg -n 'lrjustified' src crates tests` matched only the definition and the calls in `src/app/ui.rs:670,685,692`).
- Outcome and reason:
  FAIL H3.
  When the right prompt fits,
  it is positioned at `width - r_width` and overwrites any left prompt cells already there;
  when `r_width > width`,
  `target_col` saturates to 0 and the right prompt starts at column 0 and wraps grapheme by grapheme;
  when the left line wraps,
  the right prompt is written after the wrapped left text on the second row rather than moved as a whole.
  There is no whole-segment move,
  hide or reflow mode.
  This contradicts the owner requirement at lines 29 to 30 of the planning record.

### Evidence record: shell function before a typed line is accepted

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  what is offered for running a shell function before a typed line is accepted,
  and whether that function can replace or refuse the line;
  this is an unresolved owner preference,
  not a hard gate.
- Gate and status:
  preference evidence;
  not scored and not used to fail any gate.
- Primary URL and section:
  `README.md` sections "Keybindings" and "Launching third party apps";
  cloned source at the commit above;
  accessed 2026-12-20.
- Source ranges and excerpts (path relative to clone):
  - `src/bash_builtin.rs:291-310, 352-370`:
    Flyline replaces bash's input getter (`flyline_get_char`) and
    comments "This is how we ensure that our custom input stream is used by bash instead of readline."
    `README.md:920`:
    "Flyline completely replaces readline so other TUIs that help you write commands don't work immediately."
  - The repository's `before-enter` bash hook depends on readline:
    [`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash`](../../package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash)
    lines 8-16 bind Enter and Ctrl+J to a readline macro consisting of two key sequences,
    and lines 153-159 use `bind -m ... -x` and macro bindings to run `__before_enter_check`;
    [`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md`](../planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md)
    lines 760-763 state that bash binds Enter and Ctrl+J to a readline macro
    that runs the check and then a second key sequence.
    Under Flyline,
    readline is not the input line editor,
    so those readline bindings are not the active keymap.
  - `README.md:788-870` documents `flyline key bind`:
    `flyline key bind Enter always=submitOrNewline`,
    and examples with `runBashCommand(my_custom_function)`.
  - `src/app/actions/keyboard.rs:284-310` defines `RunBashCommand`;
    `src/app/actions/keyboard.rs:1130-1132` runs it;
    `src/app/mod.rs:1316-1381` implements `run_bash_command`:
    exports `READLINE_LINE`,
    `READLINE_POINT`,
    `READLINE_MARK`,
    `READLINE_ARGUMENT`,
    calls `shell::backend().evaluate_shell_string(cmd)`,
    then reads those variables back into the editor buffer;
    `src/shell/bash/funcs.rs:508-537` evaluates it with bash
    `evalstring` and flags `SEVAL_NOHIST|SEVAL_NOOPTIMIZE|SEVAL_NOTIFY`.
  - `src/app/actions/keyboard.rs:630-636` implements `SubmitOrNewline` by calling `app.try_submit_current_buffer()`;
    `src/app/mod.rs:2155-2162` submits the buffer when bash would accept it.
  - `src/app/actions/keyboard.rs:3596-3605` runs a key binding's actions in
    order and breaks only when `self.mode.is_running()` is false;
    `run_bash_command` has no return value and does not change the mode.
- Outcome and reason:
  Flyline offers `runBashCommand` to run arbitrary configurable bash code on a key binding,
  and that code can inspect and replace `READLINE_LINE` before the buffer is submitted,
  so a binding chain can run a function and then submit a rewritten line.
  No built-in action was found that makes `runBashCommand` refuse or cancel a
  following `submitOrNewline` in the same chain;
  the action loop only stops when the app mode changes,
  and `run_bash_command` returns `()`.
  Existing `bind -x` and readline macro bindings for `before-enter` do not
  survive as the active keymap because Flyline replaces readline.
  Whether `before-enter` must keep working is left unresolved for the owner;
  this report does not reject Flyline on it.

### Evidence record: terminal features needed

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  what terminal modes,
  escape queries and protocols the editor uses,
  to compare with OdyTTY 0.17.5;
  this is hard constraint H5 and criterion C5.
- Gate and status:
  H5 platform and terminal targeted evidence;
  pass for Linux x86-64,
  pending confirmation of terminal support on OdyTTY 0.17.5.
- Primary URL and section:
  cloned source at the commit above;
  GitHub README of `ghreprimand/odytty` at `https://github.com/ghreprimand/odytty`,
  lines 133-154 of the README as read on 2026-12-20;
  accessed 2026-12-20.
- Source ranges and excerpts (path relative to clone):
  - `src/app/mod.rs:149-167` `configure_terminal` enables bracketed paste
    (`set_mode(DecPrivateMode::BracketedPaste)`),
    pushes Kitty keyboard flags `DISAMBIGUATE_ESCAPE_CODES | REPORT_ALTERNATE_KEYS`,
    and enables mouse capture;
    `src/app/mod.rs:90-98` resets bracketed paste,
    focus tracking (DECSET 1004) and Kitty keyboard flags on restore;
    `src/settings.rs:365,444`:
    `enable_extended_key_codes: true` by default.
  - `src/app/mod.rs:1958-1971` enables `FocusTracking` after delayed startup;
    `src/app/mod.rs:1138-1148` handles focus gain/loss.
  - `src/mouse_state.rs:101-123`:
    mouse capture uses DECSET `MouseTracking`,
    `ButtonEventMouse`,
    `AnyEventMouse`,
    `SGRMouse` plus `XtShiftEscape::Enable` writing `"\x1b[>1s"`
    (lines 276-286);
    `src/settings.rs:217-235,342,436` makes `MouseMode::Smart` the default,
    so mouse capture is on by default unless disabled.
  - `src/app/mod.rs:558-574` requests cursor position report with
    `Csi::Cursor(CsiCursor::RequestActivePositionReport)` (`CSI 6n`) and waits for `ActivePositionReport`;
    `src/term_info.rs:525-555` requests device attributes with
    `Csi::Device(RequestSecondaryDeviceAttributes)` (`CSI > c`).
  - `src/app/mod.rs:864,983` uses `begin_synchronized_update` and `end_synchronized_update` on the terminal backend.
  - `src/app/actions/keyboard.rs:247-253,950-986`,
    `src/app/actions/mouse.rs:1275` use OSC 52 clipboard set/read;
    `src/changelog.rs:25` notes OSC 52 paste uses crossterm's `RequestClipboardContents`.
  - `src/shell_integration.rs:117-185` emits OSC 7,
    OSC 133 and OSC 633 shell integration codes;
    `src/settings.rs:243-253,443` defaults to `OnlyPromptPos`
    (prompt start/end codes).
  - `README.md:612-672` recommends a feature-complete terminal,
    requires 24-bit colour for the default Flyline cursor under GNU Screen,
    and notes special settings for Ghostty,
    Kitty,
    VS Code and macOS.
  - The OdyTTY README (`https://github.com/ghreprimand/odytty`,
    lines 133-154) says OdyTTY v0.17.5 has an owned PTY and DEC/xterm parser,
    Kitty keyboard,
    mouse modes,
    IME,
    search,
    shell integration prompt and command-output actions,
    Unicode 17 widths,
    and inline media;
    it does not state support for `XtShiftEscape` `CSI > 1 s`,
    synchronized updates,
    focus tracking,
    DA2/CPR responses,
    or OSC 52 clipboard in the README text read.
- Outcome and reason:
  Flyline requires at minimum a terminal with ANSI cursor control,
  raw mode,
  and enough of the xterm/Kitty protocols for its startup mode pushes and input parsing;
  by default it also pushes Kitty keyboard flags,
  enables mouse capture with SGR mouse and `CSI > 1 s`,
  enables focus tracking,
  sends CPR and DA2 queries,
  uses synchronized update calls,
  and uses OSC 52 for copy/paste and OSC 133 for prompt positions.
  OdyTTY 0.17.5's own README confirms Kitty keyboard and mouse modes and a DEC/xterm parser,
  but the other features were not confirmed and OdyTTY was not executed.
  No terminal probe was run in this evaluation.
  This gate is not a proven failure;
  compatibility must be checked at the consumer boundary before adoption.

### Evidence record: license, dependency surface and build provenance (H4)

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  whether the license is compatible,
  whether the dependency surface is auditable,
  and whether the prebuilt artifact maps to source;
  H4 and criteria C3,
  C4.
- Gate and status:
  H4 targeted evidence;
  pass with serious risks recorded for C3 and C4.
- Primary URL and section:
  cloned source at the commit above;
  `https://github.com/HalFrgrd/flyline/releases/tag/v1.11.0`;
  accessed 2026-12-20.
- Source ranges and excerpts (path relative to clone):
  - `LICENSE-MIT:1-3`:
    "MIT License / Copyright (c) 2026 Hal Frigaard";
    `LICENSE-GPLv3:1-4`:
    GNU General Public License version 3 text;
    `README.md:978-984`:
    source MIT,
    Bash lexer derived from `flash` GPL-3.0,
    precompiled binaries and combined works GPL-3.0.
  - `Cargo.toml:1-117`:
    workspace members `crates/flybuffer`,
    `crates/flycontent`;
    `Cargo.toml:50-84` lists the root dependencies,
    34 direct dependency entries read from the file;
    `Cargo.toml:89-90` dev-dependency `rusty-fork`;
    `Cargo.toml:98-99` build-dependency `chrono`;
    `Cargo.toml:27-30,61` and `115-117` use five same-author GitHub repositories:
    `HalFrgrd/ansi-to-tui` (branch `main`),
    `HalFrgrd/ratatui` (branch `inline_viewport_improvments`),
    `HalFrgrd/skim` (rev `7908ee8...`),
    `HalFrgrd/termina` (rev `dfa34e7...`),
    `HalFrgrd/flycomp` (rev `754be16...`).
  - `Cargo.lock`:
    279 `[[package]]` entries;
    12 package entries from git sources:
    `ansi-to-tui` 1,
    `flycomp` 1,
    `ratatui` family 8,
    `skim` 1,
    `termina` 1
    (`Cargo.lock:38,670,1586,1603,1624,1636,1645,1656,1666,1675,1960,2062`).
  - `build.rs:1-60`:
    build script runs `git rev-parse --short HEAD`
    (line 5-6),
    `rustc --version` (line 31-33),
    reads `TARGET` and `SOURCE_DATE_EPOCH`,
    reads `.git/HEAD` and `examples/agent_mode.sh` for rerun tracking;
    no network or file copy.
  - `.github/workflows/release.yml:38-110`:
    matrix includes `x86_64-unknown-linux-gnu` with `build_tool: cross`
    (line 47),
    `dtolnay/rust-toolchain@stable` (line 74),
    `taiki-e/install-action@v2` for `cross` (lines 78-82),
    `cross build --release --target ...` (line 85),
    `tar czf` and `shasum -a 256` (lines 98-100),
    `gh release upload` of archive and sha256 (lines 104-110).
    `release.yml:123-139` uploads `install.sh` and marks the release prerelease;
    `release.yml:141-157` runs installation tests on Alpine,
    Ubuntu,
    Arch,
    Termux and Bash 3.2.57 Docker targets.
  - `install.sh:91-110,236-245,320-371`:
    `install.sh` downloads the archive and its `.sha256` from GitHub with `curl` or `wget`,
    runs `sha256sum -c` or `shasum -a 256 -c`,
    extracts with `tar xzf` into `$FLYLINE_INSTALL_DIR` or `$HOME/.local/lib`,
    and updates `~/.bashrc` with the `enable -f` line
    (lines 404-445).
  - `Cargo.lock` and clone file list contain no `package.json`,
    no npm lifecycle scripts and no downloaded binaries in the Rust build.
    `.cargo/config.toml` sets dynamic musl linking flags and macOS `-undefined dynamic_lookup` for bash symbols.
  - No `SECURITY.md` file at repository root or `.github/`
    (`ls SECURITY.md .github/SECURITY.md` found neither).
- Corroboration and counterevidence:
  GitHub API license field `GPL-3.0`;
  `gh release view` shows assets `libflyline-v1.11.0-x86_64-unknown-linux-gnu.tar.gz`
  (2,660,147 bytes) and `.sha256` (117 bytes);
  the fetched sidecar reads `40b30c88aabc8baf23e547af9ffd3388cbfa4b044df1ab53f2ba997a66bf436a`.
  Release workflow toolchain and cross installer versions are unpinned,
  the base Docker images are not digest-pinned
  (`docker/builder.Dockerfile:9` uses `ubuntu:16.04`,
  `docker/cross/x86_64-unknown-linux-gnu.Dockerfile:1` uses `ghcr.io/cross-rs/x86_64-unknown-linux-gnu:main-centos`),
  and the checksum sidecar is generated by the same workflow run as the artifact;
  an independent rebuild is not promised by the release workflow.
- Outcome and reason:
  license is compatible with the repository's LGPL-3.0-or-later
  (GPL-3.0 combined work is permitted by the repository's own decision record);
  source and build path map to the release artifact,
  so H4 is not failed.
  The dependency surface is very large for a trust boundary that loads into bash:
  279 locked packages,
  12 git-sourced packages from five repositories owned by the same author,
  `mimalloc`,
  `nix`,
  `libc`,
  `parking_lot`,
  `ratatui`,
  and 102 `unsafe` occurrences in source;
  this is a serious concern for C3 and C4 and is reported as such,
  not scored in this report.

### Evidence record: production source and source quality

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  what the source implementing the promised behavior,
  integration boundary,
  error handling,
  filesystem,
  process and parser boundaries looks like;
  criteria C3,
  C6 and the high-trust overlay.
- Gate and status:
  source quality evidence;
  pass hard gate with serious auditability risks.
- Source ranges and excerpts (path relative to clone):
  - `src/bash_builtin.rs:13-138` wraps the C FFI entry points in `catch_unwind_safe`;
    a panic in `flyline_get_char` prints "flyline:
    app panicked;
    recovering with EOF" and returns `EOF`
    (lines 36-45);
    `flyline_call_command` catches panics and returns a usage exit code
    (lines 75-83).
  - `src/bash_builtin.rs:291-370` replaces bash's input stream getter and ungetter;
    `src/bash_builtin.rs:104-180` creates an `App` per input read and turns
    accepted command text into bytes fed back to bash.
  - `src/app/mod.rs:460-465` calls `PlatformTerminal::with_reader(...).unwrap()`
    and `enter_raw_mode().unwrap()` at startup;
    24 `unwrap()`/`expect(` occurrences were counted across `src/app/mod.rs`,
    `src/prompt_manager.rs` and `src/bash_builtin.rs`.
  - `src/shell/bash/symbols.rs:387-391,481` declares C symbols from bash internals (`evalstring`,
    `parse_and_execute`,
    `bash_input`,
    `stream_list`,
    `save_parser_state`);
    the crate loads as `cdylib` (`Cargo.toml:47-48`) and calls bash's non-thread-safe allocator through shared symbols.
  - `docs/threads_and_locking.md:1-12` says threads were removed because
    bash's allocator is not thread-safe and glibc calls it;
    Flyline uses `fork` for parallel work
    (`src/subshell_ipc.rs:274-300`).
  - Runtime process boundaries:
    `src/git.rs:194,294,313,329` spawns `git`;
    `src/history/importing.rs:99,301` spawns `python3` only for optional zsh history import;
    `src/cli.rs:1927,1973,2003,2021` spawns `ldd`,
    `ld`,
    `sw_vers`,
    `freebsd-version` only for `flyline version` diagnostics;
    `src/prompt_manager.rs:1213-1254` spawns configured prompt widget commands;
    `src/app/mod.rs:1996,2129` spawns tab-completion subshells and agent-mode commands;
    `src/shell/bash/funcs.rs:508-537` evaluates shell code through bash
    `evalstring` for `runBashCommand` and `flycomp`.
  - Runtime filesystem boundaries:
    `src/history/backend.rs:38-46,123-143` creates and appends
    `$XDG_DATA_HOME/flyline/history.jsonl` (or local data dir) only with the Flyline history backend;
    `src/shell/mod.rs:222-245,` `src/shell/bash/funcs.rs:863-880` write
    completion scripts under `~/.local/share/bash-completion/completions/`
    when `flycomp` succeeds;
    `src/logging.rs:212-236` opens a user-chosen log path only for `flyline log stream`;
    settings are not persisted by default;
    `README.md:141-144` tells the user to copy `flyline` commands into `.bashrc` to persist settings.
  - Network:
    no HTTP client dependency in `Cargo.toml` or `Cargo.lock`;
    source text mentions URLs only in comments and generated help;
    runtime network only through user-configured prompt widget,
    `runBashCommand`,
    or agent-mode command.
  - Source size and concentration:
    `src/prompt_manager.rs` 3,058 lines,
    `src/app/mod.rs` 2,778,
    `crates/flycontent/src/builder.rs` 1,723,
    `src/shell/bash/funcs.rs` 1,190,
    `src/shell/bash/symbols.rs` 885,
    `src/bash_builtin.rs` 500;
    the clone has 66 `.rs` files in `src/` and `crates/`,
    60,917 total lines including tests,
    about 36,605 non-test lines by counting lines before a top-level
    `#[cfg(test)] mod` block per file and excluding `*_tests.rs`,
    and 102 `unsafe` occurrences
    (method and counts measured in this run and restated here).
  - Error handling and prompts:
    failed widget commands produce `WidgetFailure` and the prompt shows
    `command failed (exit N)` with red bold slow-blink style
    (`src/prompt_manager.rs:79-110`);
    a missing spawn is shown as `command failed`;
    widget stderr is logged and not shown in the prompt.
- Outcome and reason:
  the behavior is inspectable and the implementation logs errors and recovers at FFI boundaries;
  however the code runs inside the interactive bash process,
  uses bash internal symbols with `unsafe` FFI,
  relies on fork and bash's allocator,
  and has a large rendering and event-loop surface
  (66 files,
  about 36.6k non-test lines,
  102 unsafe occurrences).
  This is a serious C3 auditability risk,
  not a hard failure,
  and is recorded for finalist scoring if this candidate were to survive other gates.

### Evidence record: tests, CI, fuzzing and mutation

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  test and CI strength;
  criterion C7.
- Gate and status:
  tests and CI evidence;
  pass with gaps recorded.
- Source ranges and excerpts (path relative to clone):
  - `#[test]` count 1,099 across `src/` and `crates/`;
    counts by file include `src/grammar/lexer_tests.rs` 124,
    `src/grammar/lexer.rs` 123,
    `src/completions/context.rs` 118,
    `src/prompt_manager.rs` 84,
    `src/app/actions/keyboard.rs` 77,
    `src/grammar/dparser.rs` 66,
    `src/completions/tab_completion.rs` 58,
    `crates/flycontent/src/unicode.rs` 52,
    `crates/flybuffer/src/editing_advanced.rs` 25,
    `crates/flycontent/src/builder.rs` 15.
  - Unit tests are run by `docker/builder.Dockerfile:50-52`:
    `FROM flyline-builder AS flyline-lib-tests` and
    `RUN cargo test --release ${CARGO_FEATURES:+--features $CARGO_FEATURES} --lib`.
  - Integration tests:
    `tests/docker_integration_tests.rs:1-37` defines tests for bash 3.2.57,
    4.4-rc1,
    4.4.18,
    5.0 and 5.3;
    `tests/common/mod.rs:4-29` runs `docker buildx bake -f docker-bake.hcl`;
    `docker-bake.hcl:83-97` names the integration test targets;
    `docker/bash_integration_test.Dockerfile:1-17` loads the built `libflyline.so` into bash,
    runs `flyline --version` and `python3 /focus_report_handoff.py`;
    `tests/focus_report_handoff.py:20-80` drives a pty and asserts focus
    report codes do not leak across prompt handoff.
  - CI workflow `.github/workflows/ci.yml:18-125`:
    `build-ubuntu-1604` runs Docker bake targets `extract-integration-test-build-artifact`,
    `extract-pre-bash-4-4-integration-test-build-artifact` and `lib-tests`;
    integration matrices run bash 4.4-rc1,
    4.4.18,
    5.0,
    5.3 and pre-4.4 3.2.57.
  - `.github/workflows/code-quality.yml:25-44`:
    container `docker.io/rust:1.94.1-slim-trixie` runs `cargo fmt --all -- --check`,
    `cargo clippy --workspace --quiet --all-features -- -D warnings`,
    `cargo doc --workspace --quiet --no-deps --document-private-items`.
  - No fuzzing,
    property testing,
    mutation testing or coverage configuration was found:
    `rg -n -w 'fuzz|proptest|mutants|quickcheck|tarpaulin|grcov'` returned no project hits in source,
    manifests or workflows;
    the clone has VHS demo tapes and demo Dockerfiles under `tapes/` and `docker/`,
    not fuzz targets.
  - Prompt widget tests cover frame spans,
    dynamic time,
    CWD segmentation,
    widget pending/done/failed rendering
    (`src/prompt_manager.rs:1733-...` test module;
    `WidgetCustom` cases at 2643-2780);
    no test calls `write_tagged_line_lrjustified`,
    and no test covers a right-aligned segment wider than the terminal or a wrapped left line with a right segment.
- Command and run status:
  none of these tests ran in this evaluation;
  only files and CI definitions were read.
- Outcome and reason:
  unit test count and multi-bash-version integration workflow are substantial
  for a line editor;
  CI runs on push and pull request;
  gaps are absent coverage/fuzz/property/mutation evidence,
  no test for the whole-segment right-prompt behavior that fails H3,
  and the integration tests require Docker buildx and network access to build images and bash sources.
  Test duration and pass rate were not measured because the execution gate was not passed.

### Evidence record: maintenance audit

- Candidate and version:
  Flyline `v1.11.0`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Claim and decision relevance:
  maintenance activity,
  responsiveness,
  release cadence and maintainer concentration;
  criterion C8.
- Gate and status:
  maintenance evidence;
  low-signal strong activity with sparse public support.
- Primary URL and access date:
  GitHub REST and search API for `HalFrgrd/flyline` accessed 2026-12-20;
  the sampled items and counts are restated below.
- Measurements:
  - Search `repo:HalFrgrd/flyline updated:>=2025-12-20 is:issue` returned 344 total;
    `is:pr` returned 740 total;
    the sampled numbers and their states are restated below.
  - Top 10 most recently updated issues:
    1096 (open,
    0 comments,
    created 2026-12-13),
    1086 (closed 2026-12-12,
    1 comment),
    1068 (closed 2026-12-12,
    2 comments),
    1094 (open,
    0,
    2026-12-11),
    1090 (open,
    0,
    2026-12-11),
    1055 (open,
    1 comment by another user,
    2026-10-31),
    1082 (open,
    0,
    2026-12-04),
    1079 (open,
    0,
    2026-12-02),
    1072 (open,
    2,
    2026-11-21),
    1076 (open,
    0,
    2026-11-26).
    Maintainer `HalFrgrd` commented on 2 of 10 issues
    (1068 and 1072);
    maintainer actions in the event sample:
    closed 2 issues (1068, 1086) and referenced 1068.
  - Top 10 most recently updated pull requests:
    1099 (open,
    no reviews/comments),
    1075 (open,
    author comment only),
    1077 (open,
    dependabot),
    1098 (open,
    none),
    1097 (open,
    none),
    974 (open,
    author HalFrgrd,
    comments),
    1087 (closed,
    merged 2026-12-12 by HalFrgrd,
    no comments/reviews),
    1085 (closed,
    merged 2026-12-12 by HalFrgrd,
    1 maintainer comment),
    1081 (open,
    1 maintainer comment 2026-12-12),
    1069 (closed,
    merged 2026-12-12 by HalFrgrd,
    1 maintainer comment).
    Three of ten were merged by the maintainer;
    no formal review records were returned for the ten;
    seven remain open.
  - First 100 commits since 2025-12-20 by author:
    59 HalFrgrd,
    8 elseawhy,
    5 github-actions[bot],
    5 dependabot[bot],
    4 jakob1379,
    3 each WynandVStaden and lenitain and georglauterbach,
    2 ChanningHe,
    and 1 each for five other authors.
  - Releases:
    `gh release list --repo HalFrgrd/flyline --limit 10` shows v1.11.0 (2026-11-16),
    v1.10.0 (2026-10-17),
    v1.9.0 (2026-09-20),
    v1.8.0 (2026-09-09),
    v1.7.1 (2026-08-19),
    v1.7.0 (2026-08-16),
    v1.6.2,
    v1.6.1,
    v1.6.0 (2026-08-10 to 2026-08-09),
    v1.5.0 (2026-08-03):
    frequent releases roughly monthly to days apart.
    Merges of 2026-12-12 (PRs 1069,
    1085, 1087) are newer than the latest release v1.11.0 (2026-11-16);
    no later release was listed,
    so those merges had not reached a release by 2026-12-20.
  - `.github/dependabot.yml:1-52` configures weekly grouped cargo,
    GitHub Actions and Docker updates with one open PR each.
- Outcome and reason:
  active release cadence,
  active maintainer commits and merges,
  but maintainer concentration is very high (59 of 100 recent commits),
  and public issue support in the sample is sparse:
  six of ten top issues have zero comments and several recent bugs and open
  pull requests received no maintainer reply at access date.
  This is low-signal tracker activity with clear active development,
  not abandonment;
  it is recorded as positive release activity and weak issue responsiveness.

### Replacement parity overlay

Incumbent:
GNU readline as bash ships it,
plus the repository's own `before-enter` bash hook and Starship prompt rendering from the owner requirement record.
Inventory of consumed line-editor responsibilities and Flyline parity:

- Interactive line editing and key bindings:
  Flyline replaces bash's input stream with its own editor
  (`src/bash_builtin.rs:291-370`,
  `README.md:920`);
  readline editing code is not used.
  No consumer-boundary parity exercise was run.
- Prompt display from `PS1`,
  `PS2` and bash prompt escapes:
  Flyline reads `PS1`,
  `PS2`,
  `RPS1`/`RPROMPT`,
  `PS1_FILL`,
  `PROMPT_RULER` and their `_FINAL` variants,
  and passes the raw string through bash `decode_prompt_string`
  (`src/prompt_manager.rs:221-252,401-431,1417-1509`);
  custom widget output is passed through bash prompt decoding too
  (`src/prompt_manager.rs:981-1002`).
  Parity appears present in source for text prompt decoding,
  but not exercised at the consumer boundary.
- Right prompt and whole-segment wrapping:
  incumbent bash/readline has no right prompt or segment overflow logic;
  Flyline adds `RPS1`/`RPROMPT`,
  but its layout fails the owner's whole-segment wrap requirement as recorded under H3.
  Parity is absent.
- `before-enter` bash hook:
  the incumbent hook uses readline `bind -x` and a two-key readline macro
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:8-16,153-159`);
  readline is replaced by Flyline,
  and Flyline's `runBashCommand` action rewrites the line but has no same-chain refusal action.
  Parity is absent unless `before-enter` gains a Flyline-specific hook or the owner drops the preference.
- History and completion:
  Flyline provides its own history backend and completion integration
  (`README.md:452-591`,
  `src/history/backend.rs:38-46`);
  the incumbent bash history and completion paths are replaced.
  Migration and parity were not exercised.
- Terminal interaction footprint:
  incumbent readline needs terminfo and cursor movement;
  Flyline adds Kitty keyboard,
  mouse capture,
  focus tracking,
  CPR/DA2 queries,
  synchronized updates,
  OSC 52 and OSC 133.
  This is a wider terminal requirement;
  OdyTTY support was not probed.

Removal of the incumbent is not recommended here:
this report makes no recommendation,
and the replacement candidate failed H3.

### Human-auditability overlay

Measured in this run:

- non-test source lines:
  about 36,605 across 66 `.rs` files
  (60,917 total lines including inline tests and `*_tests.rs`);
- runtime dependency count:
  34 direct entries in root `Cargo.toml`,
  279 packages in `Cargo.lock`;
- same-author dependency count:
  five GitHub repositories under `HalFrgrd`,
  12 locked package entries;
- control-flow shape:
  single in-process line editor state machine,
  ratatui/flycontent renderer,
  bash FFI symbols,
  forked subshell IPC,
  prompt widget child processes,
  bash `evalstring` for `runBashCommand`,
  and a self-written parser/lexer for bash syntax completion;
- event,
  plugin and generated-code boundaries:
  key binding action engine and prompt widget settings,
  no generated code checked in,
  embedded example file `examples/agent_mode.sh` included by `build.rs`
  (line 56);
- concentration of credentials,
  network,
  filesystem and process execution:
  no credentials handled;
  no network client in source;
  process execution in `git`,
  prompt widgets,
  agent mode,
  `runBashCommand`,
  completion subshells and diagnostic commands listed above;
  filesystem writes for optional history,
  completion scripts and logs;
- UI and rendering surface:
  a full ratatui TUI with mouse,
  tooltips,
  fuzzy history,
  tab completion,
  inline suggestions,
  animations,
  cursor effects,
  matrix background,
  agent mode,
  tutorial,
  and shell integration codes.

Tradeoff between feature breadth and verifiability:
Flyline has a broad feature set,
but for the owner's use only independent prompt segments,
whole-segment wrapping and line editing are needed;
most of the 36.6k non-test lines and 279 locked packages serve features the prompt task does not use.
The large unsafe FFI and terminal rendering surface makes verification harder
than a leaner line editor;
unused features receive no positive weight.

### Native and prebuilt overlay

- Source-to-artifact mapping:
  tag `v1.11.0` -> commit `bc658cff3919d6917986253be02ba1588a6843a3` ->
  `.github/workflows/release.yml` builds in GitHub Actions -> uploaded archive and `.sha256` sidecar.
- Compiler and linker flags:
  `.cargo/config.toml` sets musl `-C target-feature=-crt-static` and macOS dynamic lookup;
  `Cargo.toml:92-96` release profile:
  `panic = "unwind"`,
  `overflow-checks = true`,
  `lto = true`,
  `codegen-units = 1`;
  cross builds use `docker/cross/x86_64-unknown-linux-gnu.Dockerfile`
  (CentOS-based cross image,
  gcc wrappers) and `docker/specific_bash_version.Dockerfile`
  for integration bash builds.
- Imported and exported host functions:
  `src/shell/bash/symbols.rs` declares bash internal symbols loaded at runtime
  (e.g. `evalstring` line 389,
  `bash_input`,
  `stream_list`,
  `save_parser_state`,
  `xmalloc`);
  the cdylib exports `flyline_struct` and C callbacks
  (`src/bash_builtin.rs:35-85,220-233`).
- Build scripts:
  `build.rs:1-60` documented above.
- Source archive and checksum:
  archive and sidecar published at the v1.11.0 release;
  sidecar text `40b30c88aabc8baf23e547af9ffd3388cbfa4b044df1ab53f2ba997a66bf436a`.
- Target matrix:
  Linux gnu/musl x86_64,
  aarch64,
  armv7,
  i686,
  riscv64,
  powerpc64le,
  pre-bash-4.4 x86_64,
  FreeBSD x86_64,
  Android,
  macOS x86_64/aarch64 (`.github/workflows/release.yml:44-67`).
- Reproducible verification:
  possible in principle from the tag and `Cargo.lock`,
  limited by unpinned Rust stable and cross tool versions in the workflow
  and unpinned Docker image tags;
  `SOURCE_DATE_EPOCH` is honored by `build.rs` for embedded time strings.
- Outcome and reason:
  source-to-artifact mapping is present and the published checksum matches the asset listing;
  this gate passes with the reproducibility limits above.

## External execution manifest for Flyline

No execution was run.
The execution gate is not passed.
This manifest records what would run if an execution request came next,
so that running it is a separate approved step.

- Candidate and pinned revision:
  Flyline `v1.11.0`,
  clone origin `https://github.com/HalFrgrd/flyline`,
  commit `bc658cff3919d6917986253be02ba1588a6843a3`.
- Artifact checksums:
  published sidecar for `libflyline-v1.11.0-x86_64-unknown-linux-gnu.tar.gz` is
  `40b30c88aabc8baf23e547af9ffd3388cbfa4b044df1ab53f2ba997a66bf436a`;
  archive size 2,660,147 bytes per release metadata;
  `install.sh` size 17,190 bytes;
  the archive itself was not downloaded or executed.
- Top-level command that would be proposed:
  a resource-bounded container from a pinned base image,
  mounting the clone read-only and a private write scratch volume,
  running `cargo test --release --lib` after an inspected dependency-fetch phase.
  Exact proposed form:
  `podman run --rm --memory=2g --cpus=2 --pids-limit=256 --blkio-weight 10
  --network=none --read-only --tmpfs /tmp:rw,noexec,nosuid,size=256m -v <clone>:/src:ro -v <scratch-target>:/target:rw
  -w /src <pinned-image-and-digest> cargo test --release --lib`.
  A separate dependency-fetch phase would run `cargo fetch` with network
  enabled and a pinned registry source before that command;
  the exact image and digest were not resolved because no execution ran.
- Statically discovered commands reachable from the candidate tree:
  - `build.rs:5-6,31-33`:
    `git rev-parse --short HEAD` and `rustc --version` at build time;
  - `cargo`/`rustc`/linker as normal Rust build commands;
  - `.github/workflows/ci.yml` and `docker/bake-action` invoke `docker buildx bake` targets;
  - `docker/builder.Dockerfile:15-26` runs `apt-get update`,
    `apt-get install` for curl,
    build-essential,
    pkg-config,
    binutils,
    and downloads `https://sh.rustup.rs` via curl,
    installs cargo-chef via `cargo install cargo-chef --locked`;
  - `docker/specific_bash_version.Dockerfile:5-31` runs `apt-get install` with `libreadline-dev`,
    `libncurses-dev`,
    bison,
    yacc,
    python3,
    autotools,
    downloads `https://ftp.gnu.org/gnu/bash/bash-${DOCKER_BASH_VERSION}.tar.gz`
    via curl,
    configures and builds bash;
  - `docker/bash_integration_test.Dockerfile:16-17` runs the built bash with `script -q`,
    `flyline --version`,
    and `python3 /focus_report_handoff.py`;
  - `tests/focus_report_handoff.py` uses Python `pty`,
    `select`,
    `fcntl`,
    `termios` and `os.execve` on bash;
  - runtime source commands described in the production source evidence:
    configured prompt widget argv (`src/prompt_manager.rs:1213-1254`),
    `git` (`src/git.rs:194-329`),
    `python3` (`src/history/importing.rs:99,301`),
    `ldd`,
    `ld`,
    `sw_vers`,
    `freebsd-version` (`src/cli.rs:1927-2021`),
    `runBashCommand` through bash `evalstring`
    (`src/app/mod.rs:1316-1381`),
    agent-mode command (`src/app/mod.rs:2129`),
    and `fork` for subshells (`src/subshell_ipc.rs:274-300`);
  - `install.sh` would download from GitHub releases with curl/wget,
    verify sha256,
    extract tar into `~/.local/lib`,
    symlink `libflyline.so`,
    test load with `enable -f`,
    and modify `~/.bashrc`
    (`install.sh:320-445`).
    These installer paths would not be part of a `cargo test --lib` validation run.
- Files inspected to establish the tree:
  `Cargo.toml`,
  `Cargo.lock`,
  `build.rs`,
  `src/**/*.rs`,
  `crates/**/*.rs` and their `Cargo.toml` files,
  `tests/**`,
  `.github/workflows/*.yml`,
  `.github/dependabot.yml`,
  `docker-bake.hcl`,
  `docker/**/*.Dockerfile`,
  `install.sh`,
  `.cargo/config.toml`,
  `README.md`,
  `AGENTS.md`,
  `docs/threads_and_locking.md`.
- Expected reads,
  writes,
  subprocesses,
  network and outputs:
  - reads:
    clone source and manifests;
    bash environment and prompt variables;
    terminal input;
    optional history and git metadata;
  - writes in a test container:
    build target directory in the private write volume,
    temporary test directories;
    outside a container,
    runtime writes are optional `~/.local/share/flyline/history.jsonl`,
    optional completion scripts under `~/.local/share/bash-completion/completions`,
    and a user-chosen log file;
  - subprocesses:
    compiler/linker,
    test child processes,
    `docker buildx bake` in integration tests,
    `python3` pty script,
    `sleep` in tests,
    and the runtime subprocesses listed above;
  - network endpoints:
    crates.io and GitHub git dependencies during dependency fetch;
    Docker image registries (`ghcr.io`,
    Docker Hub) and `sh.rustup.rs`,
    `ftp.gnu.org` during upstream Docker integration tests;
    none of these run during unit library tests after dependency fetch;
  - outputs:
    test process exit status and logs,
    built `libflyline.so`,
    and optional test temporary files.
- Container or VM image and digest:
  none used in this evaluation.
  For a future validation run the upstream image definitions are known
  but not digest-pinned;
  an approved run must resolve and record the exact immutable image digest first.
- Resource ceilings:
  2 GiB memory,
  2 CPUs,
  256 processes,
  private scratch volume,
  no network after the dependency-fetch phase,
  and a wall-clock deadline owned by the process or container boundary.
  These ceilings are the skill defaults,
  not measured from a run;
  no duration measurement exists because nothing was executed.
- Credential,
  environment,
  home and mount policy:
  no ambient credentials,
  no real home-directory mount,
  disposable `HOME`,
  `XDG_RUNTIME_DIR` and `TMPDIR` under the scratch folder,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  read-only repository/source mount,
  private scratch write volume,
  network disabled after dependency fetch.
- Success,
  failure,
  cleanup and stop conditions:
  success would require the build to complete and `cargo test --release --lib` to pass with the expected test names;
  failure stops the run and keeps the complete output once under its own log path outside the repository;
  any undeclared command,
  write,
  network endpoint or native boundary stops execution,
  updates this manifest and re-inspects before continuing;
  cleanup removes the container and disposable home and scratch;
  a deadline stops the run and records the partial output.
- Deviations from default isolation:
  none yet because no command ran;
  a dependency-fetch phase with network enabled is the only planned
  deviation from the skill's network-disabled default and needs its own inspected step;
  container base images are not digest-pinned by upstream
  and must be pinned by the execution step.

## Hard-gate outcomes for Flyline

- Category fit:
  pass.
  Bash loadable line editor replacing readline is the required category.
- H1 bash stays and Linux x86-64 runs:
  pass.
  GNU bash loadable builtin,
  Linux gnu release asset and bash 3.2 to 5.3 CI targets;
  source runs in the installed bash 5.3.20 by claim;
  no execution was done at the consumer boundary.
- H2 segment computation and asynchronous display:
  pass with caveats.
  Per-segment child commands,
  non-blocking polling and default previous-output placeholder;
  whole-prompt repaint and idle refresh slowdown are recorded.
- H3 whole-segment wrapping of a segment that does not fit:
  fail.
  `write_tagged_line_lrjustified` overwrites or grapheme-wraps the right line
  and writes it after a wrapped left line;
  it does not move a segment as a whole.
- H4 license,
  inspectability and publication provenance:
  pass with reproducibility limits.
  MIT source,
  GPL-3.0 binaries compatible with LGPL-3.0-or-later,
  source-to-artifact workflow and published checksum.
- H5 platform and OdyTTY 0.17.5:
  pass for Linux x86-64 by metadata;
  OdyTTY terminal feature support remains unconfirmed because no terminal probe or candidate run happened.

Flyline is exited on hard constraint H3 at targeted evidence.
It is not hard-gate confirmed,
not validated,
not scored,
and not recommended.

## Pros and cons of Flyline

Pros:

- Runs inside bash and replaces readline,
  which the owner's requirement explicitly allows.
- Each custom prompt widget occurrence gets its own child process and is polled non-blockingly with `try_wait`;
  pending widgets show a placeholder or previous output.
- Prompt text and widget output go through bash's own prompt decoding,
  preserving bash prompt escapes.
- Active project with frequent releases,
  recent commits and a large unit test suite;
  CI builds against multiple bash versions.
- Release artifacts have a source-mapped workflow and published checksums;
  license is compatible.

Cons:

- Fails the whole-segment wrapping requirement:
  right prompt overflow overwrites or splits the segment,
  and no whole-segment overflow mode exists.
- Existing `before-enter` bash key bindings rely on readline `bind -x` and macros and would stop working;
  Flyline has `runBashCommand` but no documented same-action refusal.
- Very large dependency and unsafe FFI surface inside the interactive shell:
  279 locked packages,
  12 git entries from five same-author repositories,
  102 unsafe occurrences,
  about 36.6k non-test Rust lines.
- Whole-prompt redraw at frame rate with 0.2 fps idle refresh;
  a slow widget's result may not be displayed promptly after idle.
- Wide terminal feature footprint compared with readline
  (Kitty keyboard,
  mouse capture,
  `CSI > 1 s`,
  focus tracking,
  CPR/DA2,
  synchronized updates,
  OSC 52,
  OSC 133),
  unconfirmed on OdyTTY 0.17.5.
- Public issue support in the sampled recent issues is sparse and maintainer concentration is high;
  recent December merges are newer than the latest release.
- No test covers right-prompt overflow/wrapping,
  and no coverage,
  fuzz or mutation evidence was found.

## Readings checked and disagreements

- Release date reading:
  the brief says Flyline release `v1.11.0` on 2026-12-20.
  The GitHub release view returns `publishedAt: 2026-11-16T20:52:48Z`,
  and the tag commit is dated 2026-11-16T20:46:50Z;
  2026-12-20 is the date of this evaluation and of the access,
  not the release date.
  This is the one disagreement with the brief's reading.
- Flyline README reading:
  the README does say custom prompt widgets are "Non-blocking (default):
  runs in the background;
  shows the previous output
  while the command is running (empty on the first render)" (`README.md:373-374`),
  and "Flyline completely replaces readline" (`README.md:920`);
  source confirms each widget spawns a child and polls `try_wait`.
  Two qualifications from source:
  the non-blocking behavior is the default because `block` defaults to 0,
  so `--block` can intentionally make a widget wait before the prompt;
  and a widget command is an argv process parsed by `shlex`,
  not a shell function or shell string.
- Starship pull request reading:
  `gh pr view 7708 --repo starship/starship` returns the exact quoted sentence
  "Bash streaming requires ble.sh 4.0 or later.
  Without ble.sh,
  Starship renders the completed prompt synchronously."
  The replacement PR 7772 is open at access date and its
  `src/init/starship.bash` at head `15c10e1c912ec8755e7618d3ff45eb7d9fc4049e`
  confirms the ble.sh streaming integration.
  No disagreement with the brief;
  the Starship integration is not a Flyline feature and was not counted as one.
- Readline repaint reading:
  the untested idea that readline owns the second line and a background
  writer could repaint the first was checked in upstream readline source:
  `rl_expand_prompt` splits on the last newline into `local_prompt_prefix`
  and `local_prompt` (`readline-8.3/display.c:596-657`),
  and `rl_redisplay` outputs the prefix only when `forced_display`
  (`display.c:898-904`).
  The idea remains untested;
  notes were written outside the repository for the readline candidate run.
- Narrowed candidate reading:
  this report treats Flyline as its own candidate only;
  ble.sh and GNU readline kept with a repaint of our own are linked in the
  ledger and their gate outcomes are left to their separate runs.

## Evidence limits and what was not done

- No candidate's code was executed:
  no installer,
  build,
  test,
  binary,
  script or `source` of Flyline or ble.sh;
  no bash or terminal probe.
- The external execution manifest is written but not approved or run;
  finalist validation and scoring are not reached.
- No compile or test result confirms bash 5.3.20 compatibility,
  loading via `enable -f`,
  OdyTTY 0.17.5 behavior,
  measured startup or prompt latency,
  or CPU use.
- The maintenance audit samples the 10 most recently updated issues and pull
  requests from the last 12 months under the skill's sample rule;
  it does not inspect all 344 issues or 740 pull requests.
- The release list request used `--limit 10`;
  it returned 10 entries and is a provider limit,
  not a saturation proof.
- General-knowledge and owner-pick discovery was used as the brief allows;
  no registry or broad web enumeration was run,
  so no saturation claim over external registries is made.
- Notes for the other candidates were written outside the repository in this
  run's scratch `keep/` folder and are named in the run's final report.
  Flyline measurement output and GitHub API JSON files were kept there too;
  every count and sampled item used as evidence is restated inline in this report.

## Terminal result for this report

- Terminal outcome:
  no validated finalist for Flyline.
  Flyline passed discovery and screening,
  became a serious alternative,
  then failed hard constraint H3 at targeted evidence.
  It is exited and not recommended.
- Recommendation:
  none.
- Score:
  not applicable;
  no finalist validation and no scoring.
- Other candidates:
  ble.sh evidence is in the linked ble.sh file,
  and readline kept with a repaint of our own evidence is in its linked file;
  this report states no gate outcome for either.

The project decides completion (rule `SGO`).
