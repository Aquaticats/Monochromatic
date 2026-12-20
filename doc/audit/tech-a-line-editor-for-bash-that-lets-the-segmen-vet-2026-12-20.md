# Flyline as a bash line editor for independent prompt segments: technology vet (2026-12-20)

Not final and not approved.
No candidate is recommended and no candidate is scored in this report.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  live vet report;
  context and rubric frozen in this revision.
- Lifecycle phase in this revision:
  context and rubric freeze,
  before discovery,
  screening and targeted evidence.
  The report's later commits record discovery,
  Flyline's screening gates and Flyline's targeted source evidence as far as that evidence carries it.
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
  2026-12-20T09:31:23-05:00,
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

## Candidate ledger

The ledger is recorded in the discovery phase commit of this report.
