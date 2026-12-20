# gix as the way a Rust program reads the status of a Git working tree for a shell prompt: technology vet (2026-12-20)

Not final and not approved.
No candidate is recommended and no candidate is scored in this report.
Only the project declares work complete (rule `SGO`).

## Status and lifecycle phase

- Status:
  report created 2026-12-20 with context,
  frozen criteria,
  candidate ledger,
  screening for `gix`,
  and targeted source evidence for `gix`;
  not final and not approved.
- Lifecycle phase:
  serious alternative,
  with targeted source evidence recorded for `gix`.
  This report stops at targeted source evidence.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored,
  and not recommended.
- Candidate ownership:
  this report owns `gix` only.
  The candidate ledger names `git2` and running the `git` program as a child process;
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
  the owner requirement record,
  and the Starship troubleshooting record;
  froze context,
  hard constraints,
  criteria and weights;
  computed the compatibility fingerprint;
  checked for prior reports with the same subject slug;
  recorded discovery and the candidate ledger;
  screened `gix` on release metadata and repository manifests;
  cloned `gix` at tag `v0.62.0`
  (crate version `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`);
  read its status,
  index,
  directory-walk,
  reference,
  configuration,
  build and test source;
  read Starship 1.28.0 at commit
  `ba231256ab937d08262f9081103eae88081d343f`
  to check the brief's readings;
  read repository issue,
  pull-request,
  release and commit metadata with `gh`;
  wrote the external execution manifest and stopped before executing candidate code.
- What is open:
  all execution and consumer-boundary validation;
  a timing and thread-count measurement on this checkout;
  a runtime probe of sparse-index and reftable repositories;
  the exact transitive license closure of a minimal `gix` 0.91.0 build;
  the owner's veto or acceptance of the no-long-running-process rule adopted from `before-enter`;
  and the other two candidates' linked evidence.

## Report metadata

- Subject:
  a way for a Rust program to read the status of a Git working tree for a shell prompt.
- Scope:
  the Git-status source for the Rust prompt program recorded in
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
  sections `What the owner requires`,
  `What is chosen`,
  `What is adopted from precedent` and `What is still to choose`.
  This report vets `gix` and keeps the candidate ledger for all three named candidates.
  It stops at targeted source evidence and stops before validation and scoring.
- Started:
  2026-12-20T11:01:35-05:00.
- Last updated:
  2026-12-20T11:17:09-05:00.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Compatibility fingerprint:
  `02f8eeb38ad94fbe11bd4fc51e0f27489fa039460e2568c4c627975294fafa0a`.
  It is the SHA-256 of the RFC 8785 canonical JSON of the input printed in
  section `Fingerprint input`.
  All strings are ASCII;
  set-valued arrays are sorted by raw UTF-16 code-unit order;
  object keys are sorted recursively;
  no value repeats.
  The computation ran from the same printed input and produced that value.
- Active audit owner:
  the Pi run `pi-vet-gix-for-reading-git-status-in-a-prompt-1`,
  a `gix`-only vet,
  in the main checkout `~/Monochromatic` on branch `main` with no worktree.
  No second agent wrote or reviewed this report.
- Prior compatible report:
  none.
  No other file under `doc/audit/` carries the subject slug
  `tech-a-way-for-a-rust-program-to-read-the-status` before this report.
  Repository precedent is recorded in section `Query schedule and discovery records`.
- Report lock:
  `~/temp/agent/technology-vet-locks/aff78db2f3d249f0bea2ff875b18992b83ed1939ccb6566f06700f457367f493.lock`,
  a create-new lock directory keyed by the SHA-256 of the absolute report path,
  with one `owner.json` record created for the write.
  The report path is created with create-new semantics.
- Other candidate files linked from the ledger:
  [`doc/audit/evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md`](evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md)
  and
  [`doc/audit/evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md`](evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md).
  This report creates or edits neither file.

## Fingerprint input

```jsonc
// doc/audit/tech-a-way-for-a-rust-program-to-read-the-status-vet-2026-12-20.md
{
  "baseCategories": ["inspectable open-source local technology"],
  "decisionScope": "Vet the gix crate as the way a Rust prompt program reads the status of a Git working tree for the owner bash prompt replacement in doc/planning/bash-prompt-to-replace-starship.md; this report owns gix only, keeps the candidate ledger for gix, git2, and running the git program whose evidence lives in separate linked files, and stops at targeted source evidence with no recommendation and no score.",
  "deployment": {
    "architecture": "x86_64",
    "gitConfig": "core.untrackedCache=true, core.fsmonitor=false",
    "license": "LGPL-3.0-or-later",
    "os": "Linux (CachyOS)",
    "repository": "Monochromatic checkout, 41834 tracked files, fifteen worktrees",
    "shell": "GNU bash 5.3.20",
    "usage": "one user, workstation"
  },
  "hardConstraints": [
    "H1 the Git status segment is read by the Rust prompt program on Linux x86-64 and nothing stays running between prompts; the owner may veto the no-long-running-process rule",
    "H2 the Git status segment reports the stash, deleted, modified and untracked markers the owner asked for, and the branch is a separate segment",
    "H3 each segment is computed and displayed asynchronously relative to every other segment, so a slow Git read must not hold the prompt or another segment",
    "H4 the source is inspectable, the license is compatible with LGPL-3.0-or-later, and any prebuilt artifact maps to source",
    "H5 the status read reads what plain Git reads in this checkout, including linked worktrees, submodules, sparse checkouts, split indexes, the configured reference backend, and the configuration files Git honors",
    "H6 the status read can be stopped before it finishes, and the caller can tell an unfinished read from a finished one"
  ],
  "incumbent": {
    "name": "Starship git_status, which reads through gix in process",
    "version": "starship 1.28.0"
  },
  "overlays": [
    "high-trust execution in an agent, plugin, hook, CI runner, or credential boundary",
    "incumbent dependency replacement",
    "native, Wasm, prebuilt binary, or generated-code boundary"
  ],
  "schemaVersion": 1,
  "subject": "a way for a Rust program to read the status of a Git working tree for a shell prompt",
  "trustBoundary": "Git status read inside the Rust prompt program on the owner workstation; reads the checkout, .git metadata, user and repository configuration, and may run configured clean or smudge filter processes; no credentials or network required"
}
```

## Context and hard constraints

The binding requirements are in
[`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md).
Its owner quotes and adopted precedent that bind this subject are:

- "A prompt should be (almost) completely async,
  even if displayed weirdly."
  And:
  "each segment needs to be async vs each other and displayed async vs each other too."
- The first version shows Git status among its segments,
  and the owner chose every segment offered.
  The Git status segment is "The stash,
  deleted,
  modified and untracked markers",
  beside "Folder and git branch".
- The owner chose a Rust program.
  From `before-enter` under rule `EPR`,
  the planning record adopts that nothing stays running between prompts,
  and the owner may veto.
- The owner chose readline kept with a repaint of our own,
  so the prompt program runs once per prompt,
  its segments can be computed independently,
  and a slow segment must not hold the prompt.
- The repository license is `LGPL-3.0-or-later`.

Measured context supplied by the brief or asked by name from plain `git`
on 2026-12-20:

- Linux x86-64 (CachyOS),
  one user at a workstation.
- The `Monochromatic` checkout has 41,834 tracked files and fifteen worktrees.
- Plain `git` on `PATH` is this repository's Git policy wrapper.
- The brief records that `git status --porcelain=2 --branch` through that wrapper
  took 0.060 to 0.072 s here on 2026-12-20.
- Asked by name with `git config --get`:
  `core.untrackedCache` is `true`,
  `core.fsmonitor` is `false`,
  `extensions.refStorage` is unset,
  `core.sparseCheckout` is unset,
  and `index.sparse` is unset.
- The repository license is `LGPL-3.0-or-later`.

The incident to keep in view is
[`doc/troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md`](../troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md).
Starship 1.28.0,
which reads status through `gix`,
showed a clean status for a changed tree when its scan was cut off by
`command_timeout`.
That record diagnoses Starship's handling of the cut-off
and the source it cites in `gix` is checked in section
`Readings checked and disagreements`.

Hard constraints:

- H1:
  the Git status segment is read by the Rust prompt program on Linux x86-64,
  and nothing stays running between prompts;
  the owner may veto the no-long-running-process rule.
- H2:
  the Git status segment reports the stash,
  deleted,
  modified and untracked markers the owner asked for,
  and the branch is a separate segment.
- H3:
  each segment is computed and displayed asynchronously relative to every other segment,
  so a slow Git read must not hold the prompt or another segment.
- H4:
  the source is inspectable,
  the license is compatible with `LGPL-3.0-or-later`,
  and any prebuilt artifact maps to source.
- H5:
  the status read reads what plain Git reads in this checkout,
  including linked worktrees,
  submodules,
  sparse checkouts,
  split indexes,
  the configured reference backend,
  and the configuration files Git honors.
- H6:
  the status read can be stopped before it finishes,
  and the caller can tell an unfinished read from a finished one.

Base component and overlays:

- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  high-trust execution in the prompt path;
  native,
  Wasm,
  prebuilt binary,
  or generated-code boundary.

## Frozen criteria and weights

The criteria were frozen before any candidate-specific rating.
They apply to every candidate in the ledger.
Hard gates are outside arithmetic and cannot be offset by points.
No rating or score is assigned in this report because scoring comes after finalist validation,
which has not run.

- C1 State coverage for the prompt segment,
  weight 5:
  whether staged,
  modified,
  deleted,
  untracked,
  renamed,
  conflicted,
  stash,
  ahead and behind,
  branch or detached head,
  and an in-progress operation can be obtained,
  and at what work.
  Priority comes from the owner's choice of the Git status segment.
- C2 Stopping a read and distinguishing an unfinished read from a finished one,
  weight 5:
  how a read is stopped before it finishes,
  what the caller receives then,
  and whether an unfinished read can be told from a finished clean read.
  Priority comes from the owner's async requirement and the Starship incident.
- C3 Cost design of a status read,
  weight 4:
  what is read and walked,
  whether index stat data,
  the untracked cache and a file-system monitor are used,
  and how many threads or processes are started.
  No timing is measured by this report.
- C4 Agreement with what plain Git reads,
  weight 4:
  linked worktrees,
  submodules,
  sparse checkouts,
  a split index,
  the reference backends,
  and the configuration files Git honors.
- C5 Dependency surface and build provenance,
  weight 4:
  direct and transitive dependencies,
  same-author packages,
  native code,
  build scripts,
  and publication provenance.
- C6 Upstream tests,
  CI and fuzzing strength,
  weight 3:
  unit,
  integration,
  end-to-end,
  property,
  fuzz and mutation evidence,
  platform matrices,
  and coverage wiring.
- C7 Maintenance responsiveness and release cadence,
  weight 3:
  sampled issue and pull-request support,
  merge latency,
  release recency,
  whether merges reach releases,
  and maintainer concentration.

Weights are 1 through 5 from the owner's stated priorities and the active overlays.
No criterion is removed from any denominator.

## Unresolved preferences

- Whether the owner accepts the rule that nothing stays running between prompts,
  adopted from `before-enter` under `EPR`,
  remains open to veto but is treated as binding for this evaluation.
- How the prompt program packages and schedules the Git status read:
  the library choice does not decide whether the program runs one status thread,
  several segment threads,
  or a process boundary.
- Which states the prompt program must show from which calls:
  the owner named the stash,
  deleted,
  modified and untracked markers and a separate branch segment,
  but did not decide whether ahead and behind,
  conflicts or an in-progress operation are part of the Git status segment.
- Whether the prompt program writes refreshed index stat data back to the index:
  `gix` returns the changes and leaves writing to the caller,
  and Starship ignores them.

## Query schedule and discovery records

The owner decided that nothing ready-made fits and the brief limits discovery to
general knowledge and repository precedent,
the case the skill exempts from its check-in.
No registry enumeration and no web peer search was run by this evaluation.
The candidate set is the three named in the brief:
`gix`,
`git2` (Rust bindings to libgit2),
and running the `git` program as a child process.

Literal commands run for discovery and precedent on 2026-12-20,
with working directory `~/Monochromatic` unless noted:

- `rg -n -i '\bgix\b|gitoxide' doc/planning/bash-prompt-to-replace-starship.md doc/troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md doc/decision/cli-git-fence-size-read-keeps-git-ls-tree.md`
  found Starship's in-process gitoxide path in the troubleshooting record,
  the planning record's predecessor context,
  and a prior repository decision that weighed `gix` 0.90 for a different
  object-size read in `doc/decision/cli-git-fence-size-read-keeps-git-ls-tree.md`.
  That prior evaluation recorded `gix` 0.90 as slower on loose objects,
  47 added packages,
  licenses including MPL-2.0,
  Zlib and BSD-3-Clause,
  `unsafe` in its pack reader,
  and a wrong size for a reftable replace ref.
  It is counterevidence on this candidate for dependency surface and native code;
  it did not evaluate status reads.
- `rg -l -i '\bgit2\b|libgit2' doc`
  listed planning and decision files that mention libgit2 or `git2`,
  including `doc/decision/cli-git-policies-platform.md`,
  `doc/planning/cli-git-worktree-place-a-refusal-and-the-setting-it-reads.md`,
  `doc/planning/file-manager.md`,
  `doc/planning/git-wrong-repository-identity-defense.md`
  and `doc/handover/bash-prompt-to-replace-starship.md`.
  None is a prior vet report for reading Git status in a prompt.
- `ls doc/audit | grep -F 'tech-a-way-for-a-rust-program'`
  returned nothing,
  so no report with this subject slug existed.
- `gh release view --repo GitoxideLabs/gitoxide --json tagName,name,publishedAt,targetCommitish`
  returned `tagName` `v0.62.0`,
  `publishedAt` `2026-11-22T21:12:12Z`,
  `targetCommitish` `main`.
- `gh release list --repo GitoxideLabs/gitoxide --limit 15 --json ...`
  returned 15 releases,
  with `v0.62.0` latest and `gix v0.91.0` published at
  `2026-11-22T21:12:11Z`;
  the `--limit 15` request reached its provider limit and is not a saturation proof.
- `gh api repos/GitoxideLabs/gitoxide`
  returned `license` `Apache-2.0` from GitHub's license detector,
  `archived` false,
  `default_branch` `main`,
  `pushed_at` `2026-12-20T15:59:14Z`.
  The package manifest itself declares `MIT OR Apache-2.0`,
  which is checked in section
  `Evidence record: license, dependency surface, native code and build provenance`.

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

### gix

- Candidate:
  `gix` (the GitoxideLabs gitoxide workspace),
  `https://github.com/GitoxideLabs/gitoxide`,
  release tag `v0.62.0` at peeled commit
  `541b4db0a59644b617a8b706b83af23e0b17f7f3`,
  crate version `gix` `0.91.0`,
  published 2026-11-22T21:12:12Z.
  The tag object is `079535dabb094cc64763b8d30216c832b27ab6ac`;
  the clone checked out its peeled commit.
- Discovery source:
  the brief's named candidate,
  general knowledge of Rust Git libraries,
  and repository precedent in the Starship troubleshooting record
  and the `gix` 0.90 decision record.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement,
  high-trust execution in the prompt path,
  native and generated-code boundary.
- Screening result:
  no screening hard gate failed.
  It became a serious alternative and received targeted source evidence in
  section `Targeted source evidence for gix`.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended.

### git2

- Candidate:
  `git2`,
  the Rust bindings to libgit2,
  as named in the brief.
- Discovery source:
  the brief's named candidate and general knowledge.
- Base category:
  inspectable open-source local technology,
  subject to the native-code overlay.
- Overlays:
  incumbent dependency replacement,
  high-trust execution in the prompt path,
  native and prebuilt binary boundary.
- Screening result and evidence:
  owned by the separate `git2` run at
  [`doc/audit/evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md`](evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md);
  this report does not state that candidate's gate outcomes.

### Running the git program as a child process

- Candidate:
  running the `git` program on `PATH` as a child process,
  as named in the brief.
- Discovery source:
  the brief's named candidate,
  the planning record's open choice of "reading Git in process or through `git`",
  and repository precedent in
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md).
- Base category:
  inspectable local technology,
  with the `git` executable as the component and the wrapper on `PATH` as its boundary.
- Overlays:
  incumbent dependency replacement,
  high-trust execution in the prompt path.
- Screening result and evidence:
  owned by the separate running-`git` run at
  [`doc/audit/evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md`](evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md);
  this report does not state that candidate's gate outcomes.

## Screening gates for gix

`gix` is a serious alternative.
No screening hard gate failed,
so targeted evidence is warranted.
Screening facts come from GitHub release metadata,
the repository manifest,
the license files,
the release workflow,
and file presence in the clone at tag `v0.62.0`;
no candidate code was executed.

- Category fit:
  pass.
  `gix` is the Rust library crate of gitoxide,
  described as "Interact with git repositories just like git would",
  and its `status` feature exposes `Repository::status`
  (`gix/Cargo.toml:3-8`,
  `gix/src/status/mod.rs:66-120`).
- H1 Rust on Linux x86-64 and no long-running process:
  pass at screening.
  It is a Rust crate with a `status` feature;
  the status path is blocking and runs in the caller's process,
  and no daemon is required to start a status read.
  The source check that status starts no daemon is in
  section `Evidence record: what a status read costs in its design`.
- H2 state coverage:
  pending targeted evidence at screening;
  source evidence is recorded in
  section `Evidence record: states reported and the work each takes`.
- H3 asynchronous segments:
  pending targeted evidence at screening;
  the library is blocking and the caller must schedule it,
  recorded in section `Evidence record: what a status read costs in its design`.
- H4 license,
  inspectability and provenance:
  pass at screening.
  - License:
    the `gix` manifest declares `MIT OR Apache-2.0`
    (`gix/Cargo.toml:7`),
    and the repository carries `LICENSE-MIT` and `LICENSE-APACHE`.
  - Inspectability:
    full Rust source is in the public clone at the tagged commit.
  - Provenance:
    the repository publishes the `gix v0.91.0` release and source tags,
    and the source builds from the checked-in `Cargo.lock`;
    no prebuilt artifact is required for a Rust library dependency.
- High-trust code is inspectable:
  pass at screening.
  All status code is public source;
  its `unsafe` uses are limited and recorded in
  section `Evidence record: license, dependency surface, native code and build provenance`.
- Required platform unsupported:
  pass at screening for Linux x86-64.
  The repository CI platform list and release matrix include Linux x86-64
  (`tests/it/src/qa/catalog.rs:17-37`,
  `.github/workflows/release.yml:92-109`).
- Unknown build provenance:
  pass at screening.
  The build uses source in the public repository,
  a checked-in `Cargo.lock`,
  and no prebuilt binary;
  the pure-Rust status path has no C compiler step,
  as recorded in section
  `Evidence record: license, dependency surface, native code and build provenance`.
- Reproducible validation has an inspectable path:
  pass at screening.
  The source has `Cargo.toml`,
  `Cargo.lock`,
  unit and integration tests,
  and fixture scripts;
  no validation ran yet and the execution gate is recorded in
  section `External execution manifest for gix`.
- Security boundary inspectable:
  pass at screening.
  Source is readable and the status path's filesystem,
  process and configuration boundaries are audited in
  section `Evidence record: what a status read costs in its design`
  and
  section `Evidence record: linked worktrees, submodules, sparse checkout, split index, reference backends, configuration`.

Screening evidence record for the gate that settles license and provenance:

- Candidate and version:
  `gix` `0.91.0` at tag `v0.62.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`,
  release `v0.62.0` published 2026-11-22T21:12:12Z.
- Claim:
  `gix` is inspectable,
  its license is compatible with `LGPL-3.0-or-later`,
  and a build from source maps to the published tag.
- Gate and status:
  H4 license and provenance,
  pass at screening.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/releases/tag/v0.62.0`
  and `https://github.com/GitoxideLabs/gitoxide/releases/tag/gix%2Fv0.91.0`,
  release metadata and assets listing;
  accessed 2026-12-20.
- Clone path and commit:
  `~/temp/agent/pi-vet-gix-for-reading-git-status-in-a-prompt-1-scratch/gitoxide-at-v0.62.0`,
  `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Source range and excerpt:
  `gix/Cargo.toml:7` `license = "MIT OR Apache-2.0"`;
  `LICENSE-MIT:1-3` permission text;
  `LICENSE-APACHE:1-4` Apache License 2.0 heading.
- Corroboration and counterevidence:
  GitHub's license detector reports `Apache-2.0` for the repository;
  the package manifest offers the dual license `MIT OR Apache-2.0`.
  The prior repository decision on `gix` 0.90 recorded MPL-2.0,
  Zlib and BSD-3-Clause licenses in that dependency tree;
  the exact 0.91.0 transitive license list was not resolved in this report.
- Outcome and reason:
  pass at screening with that transitive-license limit;
  the crate's own license is compatible with `LGPL-3.0-or-later`.

## Targeted source evidence for gix

Clone path for every source citation in this section:
`~/temp/agent/pi-vet-gix-for-reading-git-status-in-a-prompt-1-scratch/gitoxide-at-v0.62.0`,
a shallow clone of `https://github.com/GitoxideLabs/gitoxide` at tag `v0.62.0`,
peeled commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`,
commit date 2026-11-22T22:04:58+01:00.
That clone path is in the run's scratch folder and expires;
the upstream repository URL and commit identify every citation.
The `Cargo.lock` in that clone hashes to
`ca902f88ca3c52fad54a0790afec1b680d1546f63b0fd36e76631201f3df6212`,
and `gix/Cargo.toml` hashes to
`80c31ce97b36f9618d9738ac665972c1bbad5ff3133d2d20079959db9d239d9c`.

Commands run in this phase were reads only:
`gh release view`,
`gh release list`,
`gh api` for repository,
issue,
pull-request,
review,
comment,
commit and release metadata,
`gh issue list`,
`git config --get` for five named keys in `~/Monochromatic`,
`rg`,
`rg --files`,
`wc`,
`nl`,
`sha256sum`,
`python3` reading TOML and lock data,
and `gh repo clone` for gitoxide.
No `gix` build,
test,
binary,
script,
`cargo` command or `source` was run,
and nothing was timed.

### Evidence record: states reported and the work each takes

- Candidate and version:
  `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  which states a status read reports,
  and from what work,
  for criteria C1,
  C3 and C4 and hard constraint H2.
- Gate and status:
  H2 targeted source evidence;
  recorded below without a score.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/tree/v0.62.0`,
  `gix/src/status`,
  `gix-status/src`,
  `gix-dir/src`,
  `gix/src/head`,
  `gix/src/repository/state.rs`,
  `gix/src/repository/revision.rs`;
  accessed 2026-12-20.
- Status entry point:
  `Repository::status` builds a `Platform`.
  Its documentation says the default is most similar to
  `git status --ignored=no`,
  respects `status.showUntrackedFiles`,
  and implies submodule information is provided by default
  (`gix/src/status/mod.rs:68-119`):

  ```rust
  // gix/src/status/mod.rs:68-75
  /// Obtain a platform for configuring iterators for traversing git repository status information.
  ///
  /// By default, this is set to the fastest and most immediate way of obtaining a status,
  /// which is most similar to
  ///
  /// `git status --ignored=no`
  ///
  /// which implies that submodule information is provided by default.
  ```

- Two item kinds and the three operations:
  `Item::TreeIndex` is the `HEAD` tree to index change,
  and `Item::IndexWorktree` is the index-to-worktree change,
  which also carries untracked entries
  (`gix/src/status/iter/types.rs:53-62`).
  With the `parallel` feature,
  the iterator runs a dirwalk,
  a tracked-file modification check
  and a tree-index comparison at once,
  in undefined order
  (`gix/src/status/iter/mod.rs:28-40`).

  ```rust
  // gix/src/status/iter/types.rs:53-62
  pub enum Item {
      /// A change between the index and the worktree.
      ///
      /// Note that untracked changes are also collected here.
      IndexWorktree(index_worktree::Item),
      /// A change between the three of `HEAD` and the index.
      TreeIndex(gix_diff::index::Change),
  }
  ```

- Staged states:
  the tree-index side is a diff of the `HEAD` tree against the index,
  and its change kinds are `Addition`,
  `Deletion`,
  `Modification`
  and `Rewrite`
  (`gix-diff/src/index/mod.rs:29-120`).
  Rename tracking is on by default under `status.renames` or `diff.renames`,
  falling back to a 50 percent similarity rewrite configuration when unset
  (`gix/src/status/tree_index.rs:4-14,55-66`,
  `gix/src/diff.rs:150-183`,
  `gix-diff/src/rewrites/mod.rs:98-106`).
  `TreeIndex` items are therefore staged added,
  deleted,
  modified and type-changed files,
  with staged renames or copies when rewrite tracking is enabled.
- Modified,
  deleted and type-changed worktree states:
  `Change` has `Removed`,
  `Type { worktree_mode }`,
  `Modification { executable_bit_changed, content_change, set_entry_stat_size_zero }`
  and `SubmoduleModification`
  (`gix-status/src/index_as_worktree/types.rs:103-146`).
  `EntryStatus` adds `Conflict`,
  `Change`,
  `NeedsUpdate` and `IntentToAdd`
  (`gix-status/src/index_as_worktree/types.rs:178-206`).
  `Summary` exposes `Removed`,
  `Added`,
  `Modified`,
  `TypeChange`,
  `Renamed`,
  `Copied`,
  `IntentToAdd` and `Conflict`
  (`gix-status/src/index_as_worktree_with_renames/types.rs:124-174`).
- Conflicts:
  an index entry with a nonzero stage is reported as
  `EntryStatus::Conflict` with one of
  `BothDeleted`,
  `AddedByUs`,
  `DeletedByThem`,
  `AddedByThem`,
  `DeletedByUs`,
  `BothAdded`
  and `BothModified`,
  plus the stage entries,
  and the comparison skips the later stages of the same path
  (`gix-status/src/index_as_worktree/function.rs:304-328`,
  `gix-status/src/index_as_worktree/types.rs:214-234`).
- Untracked files:
  they come from the `gix-dir` walk as
  `Item::DirectoryContents` with status `Untracked`
  (`gix/src/status/index_worktree.rs:403-414`,
  `gix/src/status/index_worktree.rs:555-560`).
  The default `status.showUntrackedFiles` selects collapsed directories,
  and the walk options default to emitting no ignored files,
  no tracked entries and no empty directories
  (`gix/src/status/mod.rs:107-119`,
  `gix/src/dirwalk/options.rs:7-23`).
  Ignored files are available only when the caller sets `emit_ignored`.
- Worktree renames:
  `index_worktree_rewrites` is `None` by default and must be set by the caller;
  the documentation notes that Git has no configuration for index-to-worktree rename tracking
  (`gix/src/status/platform.rs:86-102`).
  `Item::Rewrite` is produced only when rewrite tracking is enabled
  (`gix/src/status/index_worktree.rs:415-440`),
  and `Summary::Renamed`/`Copied` say that rewrite tracking must be enabled
  or the source is `Removed` and the destination is `Added`
  (`gix-status/src/index_as_worktree_with_renames/types.rs:143-158`).
- Submodules:
  `Submodule::AsConfigured { check_dirty }` is the default,
  consulting eligible `diff.ignoreSubmodules`
  and the submodule's own ignore setting,
  and opening the submodule repository to compute its status
  (`gix/src/status/mod.rs:20-62`,
  `gix/src/status/index_worktree.rs:228-328`,
  `gix/src/submodule/mod.rs:530-612`).
  A submodule's status can include its checked-out HEAD,
  worktree changes and untracked files,
  and `check_dirty` stops at the first change when enabled
  (`gix/src/submodule/mod.rs:614-629`).
- Stash:
  `gix` has no stash status item and no `gix-stash` crate in the workspace.
  `crate-status.md` lists `stash`,
  `am` and `apply` workflow plumbing as unchecked
  and a `gix-stash` section with all entries unchecked
  (`crate-status.md:52`,
  `crate-status.md:761-767`).
  A caller can read `refs/stash` and its reflog with `gix`'s reference API:
  `Reference::log_iter` exists
  (`gix/src/reference/log.rs:11-20`),
  and Starship's separate stash count does exactly that,
  checked in section `Readings checked and disagreements`.
  The stash is therefore not part of a `gix` status read;
  it is a separate reference and reflog read the caller must add.
- Ahead and behind:
  `Repository::ahead_behind_counts(tip, base)` computes
  `git rev-list --left-right --count tip...base` style counts
  over commits,
  with a graph-reuse variant
  (`gix/src/repository/revision.rs:204-243`).
  It is not part of `Repository::status`.
  Resolving the branch's upstream uses
  `branch_remote_ref_name` and `branch_remote_tracking_ref_name`,
  which read `branch.<name>.merge`,
  `branch.<name>.remote`
  and remote fetch refspecs from trusted configuration
  (`gix/src/repository/config/branch.rs:35-140`).
  Starship's `ahead_behind` implements that lookup and calls
  `ahead_behind_counts` separately from the status scan
  (`src/modules/git_status.rs:581-620` at commit `ba231256`).
- Branch and detached head:
  `Head::Kind` has `Symbolic(Reference)`,
  `Unborn(FullName)` and `Detached { target, peeled }`,
  with `Head::referent_name()` returning `None` when detached
  and `is_detached()` and `is_unborn()` accessors
  (`gix/src/head/mod.rs:11-31,65-82,109-133`).
  This is a separate call from status.
- Operation in progress:
  `Repository::state()` returns `state::InProgress` or `None`,
  checking `rebase-apply/applying`,
  `rebase-apply/rebasing`,
  `rebase-apply`,
  `rebase-merge/interactive`,
  `rebase-merge`,
  `CHERRY_PICK_HEAD` with or without `sequencer/todo`,
  `MERGE_HEAD`,
  `BISECT_LOG`,
  and `REVERT_HEAD` with or without `sequencer/todo`
  (`gix/src/repository/state.rs:8-43`).
  Its variants are `ApplyMailbox`,
  `ApplyMailboxRebase`,
  `Bisect`,
  `CherryPick`,
  `CherryPickSequence`,
  `Merge`,
  `Rebase`,
  `RebaseInteractive`,
  `Revert`
  and `RevertSequence`
  (`gix/src/state.rs:3-25`).
  This too is a separate call from status.
- Outcome and reason:
  a `gix` status iterator can supply staged,
  modified,
  deleted,
  type-changed,
  untracked,
  conflicted,
  submodule,
  intent-to-add,
  and optionally worktree-renamed states.
  It does not supply the stash,
  ahead and behind,
  the branch or detached head,
  or an in-progress operation;
  those are separate `gix` calls or,
  for the stash,
  a separate reference and reflog read.

### Evidence record: what a status read costs in its design

- Candidate and version:
  `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  what a status read reads and walks,
  whether it uses index stat data,
  the untracked cache and a file-system monitor,
  and how many threads or processes it starts;
  this is criterion C3 and feeds C2 and H3.
  No timing is measured because the brief forbids running any candidate code.
- Gate and status:
  source evidence recorded;
  no timing,
  no memory measurement and no execution.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/tree/v0.62.0`,
  `gix/src/status`,
  `gix-status/src`,
  `gix-dir/src`,
  `gix-index/src`,
  `gix-parallel/src`,
  `gix-filter/src`;
  accessed 2026-12-20.
- Opening the repository and configuration:
  `Repository` discovery resolves `commondir`,
  worktree and private Git directory,
  then loads configuration from the git installation source only when
  `Config::git_binary` is enabled (default false),
  the system source,
  the XDG/global source,
  `~/.gitconfig`,
  the common dir `config`,
  and `config.worktree` when `extensions.worktreeConfig` is enabled,
  plus `GIT_CONFIG_COUNT`/`GIT_CONFIG_KEY_*`/`GIT_CONFIG_VALUE_*` environment overrides,
  CLI and API overrides.
  This is recorded in section
  `Evidence record: linked worktrees, submodules, sparse checkout, split index, reference backends, configuration`.
- Reading `HEAD`'s tree:
  `into_iter` obtains `HEAD^{tree}`
  and `tree_index_status` calls `self.index_from_tree(tree_id)`
  (`gix/src/status/iter/mod.rs:48-59`,
  `gix/src/status/tree_index.rs:53-54`).
  `index_from_tree` documentation calls it "an expensive operation as it requires
  recursively traversing the entire tree to unpack it into the index",
  and `State::from_tree` walks the tree with `gix_traverse::tree::depthfirst`
  and produces no extension data
  (`gix/src/repository/index.rs:206-215`,
  `gix-index/src/init.rs:37-62`).
  In this checkout of 41,834 tracked files,
  that is a full `HEAD` tree traversal on every status read,
  before the tree-index diff.
- Reading the index:
  `into_iter` uses `self.repo.index_or_empty()`
  (`gix/src/status/iter/mod.rs:43-46`).
  `open_index` passes `index.threads`,
  `index.skipHash` and
  `min_extension_block_in_bytes_for_threading: 0`
  to `gix_index::File::at`
  (`gix/src/repository/index.rs:29-59`).
  `File::at` memory maps the index with `memmap2::MmapOptions::map_copy_read_only`,
  verifies the index checksum by reading the file and hashing all bytes except the
  trailing hash unless `index.skipHash` is true,
  decodes the entries and extensions,
  and dissolves a `link` extension by opening `sharedindex.<checksum>`
  (`gix-index/src/file/init.rs:64-126`,
  `gix-index/src/extension/link.rs:44-58`).
  `State::from_bytes` uses `gix_parallel::num_threads(thread_limit)`;
  when the index has an end-of-index marker and more than one thread,
  it spawns a scoped thread for extension loading when the extension block is longer
  than the threshold (zero from `open_index`),
  and when an index-entry-offset-table extension exists it spawns chunked entry-reading
  threads named `gix-index.from_bytes.read-entries.<id>`
  (`gix-index/src/decode/mod.rs:77-145`).
  The index parse therefore may start threads even before the status iterator starts.
- Tracked-file modification check:
  `index_as_worktree` iterates the index in chunks and runs
  `in_parallel_if(|| true, ..., thread_limit, ...)`
  (`gix-status/src/index_as_worktree/function.rs:147-158`).
  `thread_limit` defaults to `None` except on macOS where it defaults to `Some(3)`;
  `None` and `Some(0)` use the available logical cores
  (`gix-status/src/index_as_worktree/types.rs:8-35`).
  With the `parallel` feature,
  `in_parallel` spawns one worker thread per thread limit
  plus a feed thread,
  for example `gitoxide.in_parallel.produce.<n>` and
  `gitoxide.in_parallel.feed`
  (`gix-parallel/src/in_parallel.rs:49-98`).
  Starship sets `opts.thread_limit` explicitly to its configured rayon thread count
  on macOS and `Some(num_rayon_threads())` elsewhere
  (`src/modules/git_status.rs:407-412` at commit `ba231256`).
- Index stat data:
  each index entry is checked for flags `UPTODATE`,
  `SKIP_WORKTREE`,
  `ASSUME_VALID` and `FSMONITOR_VALID`,
  and matching entries are skipped
  (`gix-status/src/index_as_worktree/function.rs:277-285`).
  For every remaining entry the code reads `lstat` metadata,
  compares type and executable bit,
  and compares the new stat with the index entry's stat using
  `new_stat.matches(&entry.stat, self.options.stat)`;
  when the stat matches and the entry is not racy-clean it returns clean without
  opening or hashing the file
  (`gix-status/src/index_as_worktree/function.rs:451-473`).
  When stat differs,
  or the entry is racy-clean,
  or size is zero with a non-empty blob,
  it opens the worktree file,
  applies the configured worktree filters,
  and hashes the stream to compare with the index blob id
  (`gix-status/src/index_as_worktree/function.rs:509-524`,
  `gix-status/src/index_as_worktree/traits.rs:130-157`).
  `FastEq` returns changed without reading when the file size differs from the
  index stat size for a non-empty blob
  (`gix-status/src/index_as_worktree/traits.rs:149-151`).
  The `UPTODATE` flag is an in-memory flag not stored in the on-disk index
  (`gix-index/src/entry/flags.rs:21-25`,
  `gix-worktree/tests/worktree/sparse.rs:87-88`);
  `gix::status` opens the index from disk and does not set `UPTODATE` before
  passing it to the status operations,
  while `gix-dir`'s documentation says the index must have been validated so
  entries considered up-to-date carry `UPTODATE` or a disk access may occur
  (`gix-dir/src/walk/mod.rs:219-225`).
  The status outcome reports `NeedsUpdate(new_stat)` and `entries_to_update`,
  and `gix::status` collects them but writes them only if the caller calls
  `Outcome::write_changes()`
  (`gix/src/status/iter/mod.rs:292-308`,
  `gix/src/status/iter/types.rs:78-116`).
- Directory walk for untracked files:
  when `dirwalk_options` is present,
  `index_as_worktree_with_renames` spawns a scoped thread named
  `gix_status::dirwalk` that runs `gix_dir::walk`
  (`gix-status/src/index_as_worktree_with_renames/mod.rs:86-129`).
  `gix-dir` walks directories recursively and its source says
  "Parallel traversal is abandoned as it's not worth managing a thread-pool over this,
  also given that traversal is rare in typical Git usage"
  (`gix-dir/src/walk/function.rs:36-49`).
  The walk reads directory entries,
  consults the index for tracked paths and exclusion,
  reads `.gitignore` and `.gitattributes` state through the attribute and exclude stacks
  (`gix-status/src/index_as_worktree_with_renames/mod.rs:81-85`,
  `gix-dir/src/walk/mod.rs:203-266`),
  and emits untracked entries in the configured mode.
- Untracked cache:
  `gix-index` decodes the Git `UNTR` extension into `State::untracked`
  (`gix-index/src/extension/untracked_cache.rs:265-330`),
  exposes it through `State::untracked()`
  (`gix-index/src/access/mod.rs:659-662`),
  and preserves it when writing the index
  (`gix-index/src/write.rs:148-154`).
  `gix-dir`'s walk `Context` has no untracked-cache input:
  it passes `index`,
  `pathspec`,
  `excludes`,
  `objects` and other walk state,
  not an untracked cache
  (`gix-dir/src/walk/mod.rs:203-266`).
  The release's `crate-status.md` lists
  "big-repo accelerators (`commit-graph`,
  bitmaps,
  split-index,
  sparse-index,
  fsmonitor,
  untracked-cache)" as unchecked
  (`crate-status.md:58`)
  and "sparse-index and split-index aware status acceleration" as unchecked
  (`crate-status.md:824`).
  Open pull request `#3153`,
  `gix status performance`,
  which is not in tag `v0.62.0`,
  describes adding untracked-cache reuse and file-system monitor support;
  its body is cited in section `Evidence record: maintenance audit`.
  In this checkout `core.untrackedCache` is `true`,
  so Git maintains an untracked cache,
  but `gix` 0.91.0 status does not use it to skip directory reads.
- File-system monitor:
  `gix-index` decodes the Git `FSMN` extension into `State::fs_monitor`,
  and its `Token` enum is marked `dead_code` with the comment
  "for the time when we actually support the git status daemon,
  this just models its data"
  (`gix-index/src/extension/fs_monitor.rs:8-20`).
  `gix-status` skips an entry whose flags include `FSMONITOR_VALID`
  (`gix-status/src/index_as_worktree/function.rs:277-285`),
  but nothing in the status path queries a file-system monitor,
  reads `core.fsmonitor`,
  or starts a monitor daemon.
  `gix` exposes a separate optional `fsmonitor` feature and client module,
  described as exposing hook and native daemon clients
  (`gix/Cargo.toml:175-190`,
  `gix-fsmonitor/src/client/mod.rs:1-4`),
  which the status path does not call.
  In this checkout `core.fsmonitor` is `false`.
- Threads and processes:
  with `gix`'s `parallel` feature,
  `into_iter` starts two producer threads named
  `gix::status::tree_index::producer` and
  `gix::status::index_worktree::producer`
  when there is a `HEAD` tree to compare
  (`gix/src/status/iter/mod.rs:70-151`).
  The index-worktree producer then runs
  `gix_parallel::threads` with a `gix_status::dirwalk` scoped thread
  and a `gix_status::index_as_worktree` scoped thread
  (`gix-status/src/index_as_worktree_with_renames/mod.rs:86-182`).
  The tracked-file worker starts the `in_parallel` worker threads described in
  the tracked-file modification paragraph.
  A status read therefore starts several threads even for one repository:
  at least the two iterator producers,
  the dirwalk thread,
  one tracked-file worker coordinator thread,
  and one feed thread plus the worker threads sized to `thread_limit`,
  plus any optional index-decode threads and any threads started recursively by
  submodule status checks.
  `submodule::Status::with_worktree_status` calls `repo.status(...).into_iter(None)`
  for each submodule it checks
  (`gix/src/submodule/mod.rs:578-610`).
  Without the `parallel` feature,
  the iterator computes all status in advance and is documented as not interruptible
  (`gix/src/status/iter/types.rs:23-33`,
  `gix/src/status/iter/mod.rs:157-225`).
- Processes:
  the status path itself starts no child process except configured worktree filter
  drivers.
  When a file must be converted to Git form,
  `gix-filter` may spawn `filter.<driver>.process`
  or single-file clean/smudge commands through `std::process::Command` and
  `gix_command::prepare`
  (`gix-filter/src/driver/init.rs:77-94`,
  `gix-filter/src/pipeline/convert.rs:100-116`),
  which `stream_worktree_file` calls for a changed file
  (`gix-status/src/index_as_worktree/function.rs:613-628`).
  Submodule status opens and reads the submodule repository in process;
  no submodule command is spawned by the status path.
  No network is used by status.
- Outcome and reason:
  a status read reads configuration,
  the index (possibly a shared index),
  the full `HEAD` tree into an in-memory index,
  and the worktree directory tree;
  it `lstat`s every tracked index entry not skipped by flags and hashes files whose stat
  differs or is racy;
  it uses index stat data on the fast path,
  does not use the untracked cache,
  does not query a file-system monitor,
  and starts multiple threads;
  configured filter drivers can add child processes.
  No timing measurement was made.

### Evidence record: stopping a read early and what the caller receives

- Candidate and version:
  `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  how a read is stopped before it finishes,
  what the caller gets then,
  and whether an unfinished read can be told from a finished one;
  this is hard constraint H6 and criterion C2.
- Gate and status:
  targeted source evidence;
  the answer is a qualified yes with caller-side work and several limits.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/tree/v0.62.0`,
  `gix/src/status`,
  `gix-status/src`,
  `gix-dir/src`,
  `gix/src/util.rs`;
  accessed 2026-12-20.
- The caller sets the stop flag on the platform:
  `should_interrupt_shared(&'static AtomicBool)`
  or `should_interrupt_owned(Arc<AtomicBool>)`;
  documentation says "If it is `true`,
  the iteration will stop immediately"
  (`gix/src/status/platform.rs:44-62`).
- Where the flag is checked:
  - the tree-index producer checks it in its callback after each change
    (`gix/src/status/iter/mod.rs:100-108`);
  - the status iterator polls its channel with a 25 ms timeout and returns `None`
    when the flag is set
    (`gix/src/status/iter/mod.rs:236-250`);
  - the tracked-file check wraps its chunk iterator in `gix_utils::interrupt::Iter`
    and breaks out of a chunk when the flag is set
    (`gix-status/src/index_as_worktree/function.rs:147-170`);
  - the directory walk checks it before entering a directory and bails with
    `cancelled("Interrupted")`
    (`gix-dir/src/walk/readdir.rs:43-46`),
    and its status delegate returns `ControlFlow::Break` after emitting an entry when
    the flag is set
    (`gix-status/src/index_as_worktree_with_renames/mod.rs:421-434`).
- What the caller receives:
  there is no `Item::Interrupted` and no `Error` variant dedicated to a stopped read.
  The item stream is `Iterator<Item = Result<Item>>`;
  when the 25 ms timeout path sees the flag,
  `Iter::next` returns `None`
  without joining either producer
  (`gix/src/status/iter/mod.rs:246-250`).
  A caller that collects `Result<Item>` therefore receives the items produced before the
  stop and an ordinary end of iteration.
  `Iter::into_outcome()` returns `None` if the iterator is not complete or errored
  (`gix/src/status/iter/mod.rs:278-289`),
  so a caller that calls it sees `None` for an interrupted read that ended by that path,
  but a caller that ignores the outcome sees no difference from a clean end.
  If a worker returns an error,
  the disconnected branch yields `Some(Err(err))`
  after joining the handles
  (`gix/src/status/iter/mod.rs:251-269`).
  The directory walk can produce either `Ok` with a partial walk outcome when its
  delegate breaks,
  or `Err(cancelled("Interrupted"))` when the flag is seen at the start of a directory
  (`gix-dir/src/walk/readdir.rs:43-46,125-131`,
  `gix-dir/src/walk/function.rs:113-128`),
  so the error is path-dependent.
  The only explicit partial-progress signal in the outcome is
  `entries_processed` versus `entries_to_process`,
  whose documentation says "If this isn't the entire set,
  the operation was interrupted"
  (`gix-status/src/index_as_worktree/types.rs:62-66`).
  `gix::status::Outcome` contains that outcome under
  `index_worktree.tracked_file_modification`
  (`gix/src/status/iter/types.rs:64-75`),
  but it is only available when the iterator completed enough for `self.out` to be filled.
- Limits of stopping:
  - without the `parallel` feature,
    the iterator computes all status in advance and is documented as non-interruptible
    (`gix/src/status/iter/types.rs:23-29`);
  - `index::from-tree` is not interruptible:
    the source comment says "on big repositories it can go up to 500ms which aren't interruptible"
    (`gix/src/status/iter/mod.rs:243-246`),
    and `tree_index_status` calls `index_from_tree` without passing the flag
    (`gix/src/status/tree_index.rs:53-54`);
  - worktree file hashing passes `&AtomicBool::default()` to
    `compute_stream_hash`,
    so reading and hashing a file is not stopped by the caller's flag
    (`gix-status/src/index_as_worktree/traits.rs:104-111`);
  - the directory walk is not parallel;
    its stop checks happen at directory boundaries and after emitting a delegate entry,
    so a large directory can still be read before the flag is noticed
    (`gix-dir/src/walk/readdir.rs:43-46`,
    `gix-dir/src/walk/function.rs:36-49`);
  - dropping an `Iter` before completion calls `parallel_iter_drop`,
    which sets the flag,
    drops the join handles without joining them,
    and then restores the previous flag value with a compare-and-swap
    (`gix/src/util.rs:64-95`).
    A caller that drops an iterator early without its own flag state can therefore leave
    worker threads running and can restore the flag to false before a worker observes it.
- Related released-source defect:
  in `v0.62.0` the status reducer does
  `let (entry, entry_index, path, status) = item?;`
  inside its feed loop
  (`gix-status/src/index_as_worktree/function.rs:544-550`),
  so one entry error aborts the rest of the tracked-file comparison.
  Issue `#3333` reports that on `gix` 0.91.0 an unreadable tracked file ends the whole
  index-worktree status and loses other entries;
  it was closed 2026-12-14,
  and commits `3a37e63921bb` and `9587580afc91` on `main`
  after the `v0.62.0` tag change the error handling.
  The released tag inspected here still has the `item?` propagation.
- Outcome and reason:
  a stop can be requested and the iterator will usually end promptly once the flag is
  seen,
  but the result is not self-describing:
  the item stream ends like a finished one,
  the caller must keep the flag or inspect an outcome that may be `None`,
  and the `HEAD`-tree traversal,
  file hashing and directory reads are not fully interruptible.
  An interrupted read is distinguishable from a finished clean read only if the caller
  keeps the flag,
  checks `into_outcome() == None`
  or `entries_processed < entries_to_process`,
  or treats an `Err` item as failure.
  This is the source-level shape behind the Starship incident's silent reset.

### Evidence record: linked worktrees, submodules, sparse checkout, split index, reference backends, configuration

- Candidate and version:
  `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  whether a status read sees what plain Git reads in this checkout and in the
  repository layouts named in hard constraint H5.
- Gate and status:
  targeted source evidence;
  supported layouts and gaps recorded;
  no runtime probe of a sparse-index or reftable repository.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/tree/v0.62.0`,
  `gix/src/open/repository.rs`,
  `gix/src/config`,
  `gix-config/src`,
  `gix-index/src`,
  `gix-ref/src`,
  `gix-diff/src`;
  accessed 2026-12-20.
- Linked worktrees:
  opening reads `commondir` from the private Git directory and resolves the common
  directory (`gix/src/open/repository.rs:269-275`),
  builds the reference store with
  `RefStore::for_linked_worktree_opts(git_dir, common_dir, ...)`
  (`gix/src/open/repository.rs:329-345`),
  resolves configuration against the common directory
  (`gix/src/open/repository.rs:351-366`),
  and resolves the index path from the private Git directory's `index`
  (`gix/src/open/repository.rs:522-537`).
  `Repository::worktrees()` lists linked worktrees by reading
  `<common-dir>/worktrees`,
  and `worktrees_including_main()` yields the main repository and linked ones
  (`gix/src/repository/worktree.rs:52-93`).
  This matches Git's linked-worktree split between common and private Git dirs
  at source level.
- Submodules:
  submodule status is described in section
  `Evidence record: states reported and the work each takes`.
  It opens each submodule's repository,
  computes its HEAD and worktree status recursively,
  honors `diff.ignoreSubmodules` and the submodule's ignore setting,
  and treats uninitialized submodules as clean when they have files
  (tests in `gix/tests/gix/status.rs:454-490`).
  The source has tests for submodule tree-index and worktree cases,
  including `submodule_tree_index_modification`,
  `submodule_fully_ignored_by_override`,
  `submodule_fully_ignored_by_configuration`,
  `uninitialized_submodule_with_files_is_clean`,
  and `gitlinks_match_git`
  (`gix/tests/gix/status.rs:189-330,466-490,639-750`).
- Sparse checkout and sparse index:
  `gix-index` decodes the sparse extension and marks `State::is_sparse`
  when a directory entry with `Mode::DIR` is present
  (`gix-index/src/decode/mod.rs:232-244`,
  `gix-index/src/entry/mode.rs:1-8`,
  `gix-index/src/access/mod.rs:437-442`).
  The tracked-file check skips entries with `SKIP_WORKTREE`
  (`gix-status/src/index_as_worktree/function.rs:277-285`),
  and the directory walk treats a path inside an excluded directory or a sparse
  directory as tracked-excluded
  (`gix-dir/src/walk/classify.rs:437-490`).
  A sparse checkout with a full index is tested as clean against Git in
  `gix/tests/gix/repository/worktree.rs:1028-1083`,
  with the test asserting `!index.is_sparse()`
  and the comment "sparse checkout can retain a full index while we can't do better".
  A sparse index itself is rejected by the tree-index diff:
  `gix_diff::index::diff` says "sparse indices aren't supported,
  they must be
  unsparsed before" and bails with
  `validation("Cannot diff indices that contain sparse entries")`
  when either index is sparse
  (`gix-diff/src/index/function.rs:31-45`).
  `tree_index_status` calls that diff with the worktree index unchanged
  (`gix/src/status/tree_index.rs:53-54`,
  `gix/src/status/tree_index.rs:95-99`),
  and no code in `gix/src/status` unsparses the index.
  Therefore a repository with `index.sparse` enabled would return a status error
  from the tree-index side at source level.
  This checkout has `core.sparseCheckout` and `index.sparse` unset,
  so that path is not triggered here.
  The repository list also records "sparse-index and split-index aware status
  acceleration" as unchecked
  (`crate-status.md:824`).
- Split index:
  `File::at` reads the index,
  and when the `link` extension is present it calls `dissolve_into`,
  which opens `sharedindex.<checksum>` in the same directory and merges its entries
  (`gix-index/src/file/init.rs:120-124`,
  `gix-index/src/extension/link.rs:44-155`).
  `gix-index` tests include `v2_split_index`,
  `v2_split_index_recursion_is_handled_gracefully`,
  and `split_index_and_regular_index_of_same_content_are_indeed_the_same`
  (`gix-index/tests/index/file/read.rs:752-806`).
  I found no status test that exercises a split index;
  status uses the same `open_index` path,
  so it should read the dissolved entries at source level,
  but the end-to-end status path was not tested or run here.
- Reference backend:
  the reference store is the file store,
  using loose reference files and `packed-refs`;
  `gix-ref`'s loose reference decoder raises
  `"This reference uses an unsupported storage backend, such as reftable"`
  for the Git reftable sentinel
  (`gix-ref/src/store/file/loose/reference/decode.rs:24-30`).
  `crate-status.md` lists Git 3.0 compatibility (`SHA-256`,
  `reftable`) unchecked and a `gix-reftable` crate whose read and write of reftable stacks is unchecked
  (`crate-status.md:56,1085-1097`).
  The `gix` source has a `FormatVersion::V1` comment naming `refStorage` as a
  version-1 extension but no backend selection code in the store setup
  (`gix/src/repository/mod.rs:40-48`,
  `gix/src/open/repository.rs:329-345`).
  Starship 1.28.0 has an explicit `uses_reftables()` branch that skips the
  `gix` status path for reftable repositories
  (`src/modules/git_status.rs:366-371` at commit `ba231256`),
  saying in its comment "Gitoxide cannot read reftable refs".
  In this checkout `extensions.refStorage` is unset,
  so the configured backend is the files backend at source level.
  SHA-256 object repositories are gated by the `sha256` feature and read by
  `gix-hash`/`gix-object`;
  the `sha256` feature is part of the feature set Starship uses.
- Configuration files Git honors:
  `gix-config` source locations are
  `GitInstallation` (`$(prefix)/etc/gitconfig` or similar),
  `System`,
  `Git` (`$GIT_CONFIG_GLOBAL` or XDG `git/config`),
  `User` (`~/.gitconfig`),
  `Local` (`config` under the common directory),
  `Worktree` (`config.worktree` under the private Git directory),
  and environment/CLI/API overrides
  (`gix-config/src/source.rs:51-115`).
  `GIT_CONFIG_NOSYSTEM` suppresses installation and system sources;
  `GIT_CONFIG_SYSTEM` overrides the system path;
  `GIT_CONFIG_GLOBAL` overrides the global path.
  `GIT_CONFIG_COUNT` with `GIT_CONFIG_KEY_<i>` and `GIT_CONFIG_VALUE_<i>`
  is read as environment configuration
  (`gix-config/src/file/init/from_env.rs:8-68`).
  `include` and `includeIf` are followed with conditional context for
  `gitdir` and `onbranch`
  (`gix/src/config/cache/init.rs:342-352`,
  `gix-config/src/file/init/comfort.rs:120-152`).
  Worktree configuration is loaded when `extensions.worktreeConfig` is true
  (`gix/src/config/cache/incubate.rs:79-98`),
  from the private Git directory's `config.worktree`.
  Repository-local configuration is loaded from the common directory's `config`
  (`gix/src/config/cache/incubate.rs:45-54`).
  The default config permissions load `system`,
  `git`,
  `user`,
  `env` and `includes`,
  but set `git_binary` to false,
  so the git installation config is not loaded by default as it "may involve executing
  the git binary once per execution of the application"
  (`gix/src/open/permissions.rs:10-46`).
  `gix` therefore reads system,
  XDG global,
  user,
  local,
  worktree and environment configuration and conditional includes,
  but not the installation config that Git derives from its own binary by default.
  In this checkout the measured keys are read by plain `git` and would also be read
  from the same files by `gix` at source level;
  no runtime comparison of effective configuration was run.
- Outcome and reason:
  linked worktrees,
  submodules,
  split-index decoding,
  files-backend refs,
  and system/XDG/user/local/worktree/environment configuration with includes are
  supported at source level.
  Sparse-index status returns a validation error from the tree-index diff;
  reftable refs are unsupported;
  installation configuration is off by default;
  and the untracked cache and file-system monitor are not used by status
  (section `Evidence record: what a status read costs in its design`).
  In this checkout,
  `extensions.refStorage`,
  `core.sparseCheckout` and `index.sparse` are unset,
  and `core.untrackedCache` and `core.fsmonitor` are true and false respectively.

### Evidence record: license, dependency surface, native code and build provenance

- Candidate and version:
  `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  whether the license is compatible with `LGPL-3.0-or-later`,
  what the crate adds to a build,
  and whether native code and build provenance are inspectable;
  this is hard constraint H4 and criterion C5.
- Gate and status:
  targeted source evidence;
  pass with the transitive-license limit recorded.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/tree/v0.62.0`,
  `gix/Cargo.toml`,
  `LICENSE-MIT`,
  `LICENSE-APACHE`,
  `deny.toml`,
  `gix-zlib/Cargo.toml`,
  `gix-hash/Cargo.toml`,
  `gix-encoding/build.rs`;
  accessed 2026-12-20.
- License:
  the `gix` package declares `license = "MIT OR Apache-2.0"`
  (`gix/Cargo.toml:3-9`).
  `LICENSE-MIT` is the MIT permission text
  (`LICENSE-MIT:1-17`),
  and `LICENSE-APACHE` is the Apache License 2.0 text
  (`LICENSE-APACHE:1-4`).
  In the workspace manifests,
  70 crates declare `MIT OR Apache-2.0`,
  one `gix-imara-diff` declares `Apache-2.0`,
  and no other license string appears
  (command `rg -n '^license' gix*/Cargo.toml`).
  `deny.toml` allows Apache-2.0,
  BSD-3-Clause,
  BSL-1.0,
  CC0-1.0,
  CDLA-Permissive-2.0,
  MIT,
  MIT-0,
  ISC,
  Zlib,
  MPL-2.0 and Unicode-3.0
  (`deny.toml:23-39`).
  This repository's decision record says
  `MIT`,
  `Apache-2.0`,
  `Zlib`,
  `BSD-3-Clause`,
  `MPL-2.0` and the other permissive licenses in that list
  are compatible with `LGPL-3.0-or-later`
  (`doc/decision/music-player-third-party-licenses.md:573-598`,
  read in `~/Monochromatic`).
  The prior repository evaluation of `gix` 0.90 recorded
  47 added packages and licenses including MPL-2.0,
  Zlib and BSD-3-Clause
  (`doc/decision/cli-git-fence-size-read-keeps-git-ls-tree.md:47-59`).
  The exact transitive license closure of `gix` 0.91.0 was not resolved in this report,
  so the pass is on the crate's own license and the allowed-license policy,
  not on a complete 0.91.0 graph audit.
- Dependency surface:
  the `gix` manifest names 67 direct dependencies:
  35 non-optional
  and 32 optional
  (`gix/Cargo.toml:405-520`).
  Of the 35 non-optional,
  33 are same-author `gix-*` workspace crates
  and two are external `nonempty` and `smallvec`.
  With `default-features = false` and the features Starship 1.28.0 uses
  (`max-performance`,
  `revision`,
  `status`,
  `sha1`,
  `sha256`,
  `zlib-sirocco`;
  `Cargo.toml:45-53` at commit `ba231256`),
  the manifest's feature wiring enables ten optional workspace crates:
  `gix-filter`,
  `gix-dir`,
  `gix-index`,
  `gix-attributes`,
  `gix-ignore`,
  `gix-worktree`,
  `gix-pathspec`,
  `gix-submodule`,
  `gix-status` with `worktree-rewrites`,
  and `gix-command`
  (`gix/Cargo.toml:150-216,233,353,405-495`).
  That is 45 direct dependencies in the build,
  43 of them same-author workspace crates.
  The full transitive external closure was not resolved because dependency resolution
  and building were not run;
  the clone's `Cargo.lock` closure over all workspace features is not a minimal
  `gix` surface.
  `gix` has no `build.rs`;
  the only `build.rs` in the `gix-*` workspace crates is
  `gix-encoding/build.rs`,
  which reads compressed encoding tables and writes compressed tables with
  `gix_zlib` using only Rust
  (`gix-encoding/build.rs:1-47`).
- Native code and build provenance:
  the `gix` crate and its status stack have no C compiler dependency on the pure path.
  `gix-zlib` depends on pure-Rust `zlib-rs` and optional `sirocco`
  (`gix-zlib/Cargo.toml:21-30`),
  `gix-hash` uses `sha1dc` and `sha2` for SHA-1 and SHA-256
  (`gix-hash/Cargo.toml:19-42`),
  and no `cc`,
  `cmake`,
  `pkg-config`,
  `openssl-sys`,
  `curl-sys` or `libz-sys` dependency appears in the `gix-*` manifests used by the
  status path.
  The optional network features can pull `curl` and OpenSSL
  (`gix/Cargo.toml:274-318`),
  but `gix`'s default features and the features Starship uses do not enable a network
  client or HTTP transport.
  The source has no prebuilt binary requirement:
  the release workflow builds binaries for the `gitoxide` CLI,
  while `gix` is a library crate built from source;
  the release matrix covers Linux x86-64 gnu and musl
  (`.github/workflows/release.yml:92-109`),
  and the `gix v0.91.0` release is tagged.
  Unsafe code is restricted:
  `gix` and `gix-status` and `gix-index` and `gix-ref` deny `unsafe_code` at crate
  level
  (`gix/src/lib.rs:128`,
  `gix-status/src/lib.rs:29`,
  `gix-index/src/lib.rs:7`,
  `gix-ref/src/lib.rs:36`),
  `gix-dir` forbids it
  (`gix-dir/src/lib.rs:2-3`),
  and the inspected occurrences are private memory mapping in
  `gix-index/src/file/init.rs:79-82`,
  unsafe `Send`/`Sync` wrapper implementations in
  `gix-parallel/src/serial.rs:26-27` and `gix-parallel/src/in_parallel.rs:274-303`,
  signal handling in `gix/src/interrupt.rs:53-152`,
  and packed-reference and name handling in `gix-ref`
  (`gix-ref/src/store/packed/buffer.rs:85-86`,
  `gix-ref/src/name.rs:52-63`).
  The prior repository evaluation of `gix` 0.90 noted `unsafe` in its pack reader;
  the status code inspected here is `unsafe`-free except for the shared index
  memory mapping and parallel primitives.
- Outcome and reason:
  `MIT OR Apache-2.0` is compatible with `LGPL-3.0-or-later`,
  the status stack is inspectable pure Rust with no C build step on the features used,
  and no prebuilt artifact is needed.
  The build adds a large same-author dependency surface and
  the exact 0.91.0 transitive license list is unmeasured.

### Evidence record: tests, CI, fuzzing and mutation

- Candidate and version:
  `gix` `0.91.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  the strength of the tests and CI behind the status code;
  this is criterion C6.
- Gate and status:
  targeted source evidence;
  no test was run by this report because the brief forbids executing candidate code.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide/tree/v0.62.0`,
  `gix-status/tests`,
  `gix/tests/gix/status.rs`,
  `.github/workflows/ci.yml`,
  `.github/workflows/cifuzz.yml`,
  `.github/workflows/codeql.yml`,
  `.github/workflows/cron.yml`;
  accessed 2026-12-20.
- Unit and integration tests:
  `gix-status` has 1,934 lines in
  `gix-status/tests/status/index_as_worktree.rs`,
  573 lines in `index_as_worktree_with_renames.rs`,
  and test names covering removed,
  modified,
  filter,
  racy-git,
  conflict,
  intent-to-add,
  submodule,
  symlink and non-file cases
  (`gix-status/tests/status/index_as_worktree.rs:353-1763`).
  `gix/tests/gix/status.rs` has 1,119 lines with
  conflict paths reported once like Git,
  submodule tree-index and worktree cases,
  rename tracking,
  racy git,
  untracked settings,
  symlinked directory removal,
  `is_dirty`,
  and an early-drop test
  (`gix/tests/gix/status.rs:21-1105`).
  `gix-status/tests/status/main.rs:9-13` declares the test modules,
  with `worktree-rewrites` gated.
  Fixtures are shell scripts with generated tar archives under
  `gix-status/tests/fixtures` and `gix/tests/fixtures`.
- Gaps in status tests:
  I found no end-to-end status test that sets `should_interrupt` and asserts the
  interrupted outcome;
  the only interruption-named test is
  `hash_errors_preserve_io_kinds`,
  which tests `gix_object::compute_stream_hash` directly with an `AtomicBool`
  (`gix-status/tests/status/index_as_worktree.rs:301-333`).
  I found no status test for a sparse index
  (the sparse checkout status test asserts `!index.is_sparse()`),
  no status test for a split index
  (only decoder tests),
  and no status test for a reftable backend.
- CI:
  `.github/workflows/ci.yml` first runs a planner,
  then a matrix over platforms,
  with `continue-on-error` for non-blocking jobs
  (`.github/workflows/ci.yml:51-75`).
  The platform list is
  linux-x86_64,
  linux-aarch64,
  linux-x86,
  linux-arm,
  macOS-aarch64,
  macOS-x86_64,
  windows-x86_64,
  windows-aarch64
  and freebsd-x86_64
  (`tests/it/src/qa/catalog.rs:17-37`);
  the CI platform list excludes macOS x86-64.
  Tasks include native tests through nextest,
  feature builds,
  clippy,
  docs,
  journey,
  API checks,
  MSRV,
  downstream consumer checks,
  and an optional coverage collection
  (`tests/it/src/qa/catalog.rs:453-465`,
  `.github/workflows/ci.yml:198-225`).
  Coverage is controlled by the `QA_COVERAGE` variable;
  when enabled,
  coverage indexes are collected and uploaded as `qa-coverage-<job>` artifacts,
  not published as a report link
  (`.github/workflows/ci.yml:71-75,217-225`).
  CodeQL analyzes Rust and GitHub Actions on push,
  pull request and a weekly schedule
  (`.github/workflows/codeql.yml:1-60`).
  A cron workflow runs `make stress` on large repositories twice a day
  (`.github/workflows/cron.yml:1-30`).
- Fuzzing:
  CIFuzz runs on pull requests touching `.github/**`,
  `ci/**`,
  `etc/**`,
  `src/**`,
  `tests/**`,
  `cargo-*/**`,
  `gix*/**`,
  `*.toml` or `Makefile`,
  builds OSS-Fuzz project `gitoxide` and runs its fuzzers for 600 seconds
  (`.github/workflows/cifuzz.yml:3-38`).
  The action references `google/oss-fuzz/infra/cifuzz/actions/...@master`
  are unpinned by design with a zizmor ignore comment
  (`.github/workflows/cifuzz.yml:28,34`).
  The tree has fuzz targets for `gix-index` (`index_file.rs`),
  `gix-config`,
  `gix-ref`,
  `gix-object`,
  `gix-attributes`,
  `gix-ignore`,
  `gix-commitgraph` and `gix-pack`
  (`gix-index/fuzz/fuzz_targets/index_file.rs:1-71`,
  and the other `*/fuzz/fuzz_targets` files).
  I found no fuzz target for `gix-status` or `gix-dir`
  (search `rg --files -g '*fuzz*' | rg -i 'status|dir|worktree'` returned nothing).
  `gix-index`'s index fuzzer exercises `state.untracked()`,
  `state.fs_monitor()`,
  `state.link()`,
  `state.is_sparse()` and index verification,
  so the index decode path used by status is fuzzed,
  but the status comparison and directory walk are not.
- Mutation:
  I found no cargo-mutants,
  mutation campaign or mutation harness in the tree;
  searches for `mutant` and `mutation` matched only ordinary code comments and
  "mutation" APIs,
  not mutation testing.
- Outcome and reason:
  status has substantial unit and integration tests and a broad CI platform matrix,
  and index parsing has fuzz coverage;
  status interruption,
  sparse-index status,
  split-index status,
  reftable status and status/dir fuzzing are absent from the tested surface,
  and no mutation testing was found.

### Evidence record: maintenance audit

- Candidate and version:
  `gix` `0.91.0`,
  tag `v0.62.0`,
  commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
- Claim and decision relevance:
  maintenance responsiveness and release cadence;
  this is criterion C7.
- Gate and status:
  metadata audit;
  no candidate code run;
  sample limited to the skill's rule.
- Primary URL and section:
  `https://github.com/GitoxideLabs/gitoxide`,
  issues,
  pull requests,
  releases and commits API;
  accessed 2026-12-20.
- Release cadence:
  `gh release list --repo GitoxideLabs/gitoxide --limit 15`
  lists monthly releases from `v0.50.0` on 2026-01-22 through
  `v0.62.0` on 2026-11-22,
  with `v0.61.0` on 2026-10-22 and `v0.60.0` on 2026-10-08.
  `gix v0.91.0` was published at the same time as `v0.62.0`.
  HEAD on `main` is pushed frequently (`pushed_at` 2026-12-20T15:59:14Z).
- Issue sample:
  `gh api 'search/issues?q=repo:GitoxideLabs/gitoxide+type:issue+updated:>=2025-12-20&sort=updated&order=desc&per_page=10'`
  returned `total_count` 320,
  so the skill's 10 most recently updated issues were inspected.
  All ten are closed:
  `#3333` (open 2026-12-13,
  closed 2026-12-14 by Byron),
  `#3308` (closed by oss-fuzz-robot),
  `#3290` (closed by Byron after reporter withdrew it),
  `#3015` (closed by Byron),
  `#3294` (closed by Byron),
  `#3286` (closed by its author),
  `#3201` (closed by Byron),
  `#3063` (closed by Byron),
  `#2878` (closed by Byron)
  and `#3273` (closed by oss-fuzz-robot).
  Comments were mostly one from the reporter or Byron;
  issue `#3333` had one reporter comment and a maintainer commit reference,
  and issue `#3290` had two reporter comments and no maintainer reply.
  `gh issue list --state open` returned no open issues,
  so the `open_issues` count of 9 from the repository API is pull requests.
  There were no stale unanswered open bug issues in the sample.
- Pull-request sample:
  `gh api 'search/issues?q=repo:GitoxideLabs/gitoxide+type:pr+updated:>=2025-12-20&sort=updated&order=desc&per_page=10'`
  returned `total_count` 843,
  so the 10 most recently updated pull requests were inspected.
  Five were open:
  `#3153` `gix status performance`,
  authored by Byron,
  opened 2026-11-03,
  72 commits,
  164 files,
  15,433 additions and 1,515 deletions,
  with 3 review comments,
  all comments from Byron or a security bot;
  `#3376` (Byron),
  `#3375` (Byron),
  `#3060` `Grix Improvements` (Byron,
  198 commits and 476 files),
  and `#3041` `tix improvements` (Byron,
  107 commits and 80 files).
  Five were closed or merged:
  `#3212` merged 2026-12-20 by Byron,
  `#3371` merged 2026-12-20 by EliahKagan,
  `#3373` merged 2026-12-20 by EliahKagan,
  `#3374` merged 2026-12-20 by Byron,
  and `#3370` by Meloneat closed 2026-12-20 without merge
  after a maintainer-authored `#3374` covered the same parser fix.
  Recent external PRs received bot review and maintainer review;
  the sample's large open branches are by Byron.
  The body of `#3153` says it is generated by `Codex` on behalf of Byron and
  describes status honoring trusted `core.fsmonitor` and reusing Git's warmed
  `UNTR` directory cache,
  with query selection,
  invalidation and writeback;
  it is open and not in `v0.62.0`.
  The body of `#3212`,
  merged 2026-12-20,
  adds status-monitor support and is also
  after the `v0.62.0` tag.
- Maintainer concentration:
  `gh api 'repos/GitoxideLabs/gitoxide/commits?since=2026-11-20T00:00:00Z&per_page=100' --paginate`
  returned 623 commits in the 30-day window from 2026-11-20 to 2026-12-20.
  Author names were Byron 327,
  Sebastian Thiel 83,
  Eliah Kagan 66,
  Codex 30,
  Codex GPT-6 24,
  Mark Blum 22,
  with the rest smaller.
  Byron and Sebastian Thiel are the same maintainer identity in this project's
  metadata,
  so a large majority of commits come from one maintainer.
  Release notes and `gix/Cargo.toml` name Sebastian Thiel as author.
- Merges reaching releases:
  `v0.62.0` was published 2026-11-22;
  many PRs merged on 2026-12-20 are not in that release,
  including `#3212` and the status-performance work in `#3153`.
  The next release is not present at access date,
  so "merges reach releases" is normal monthly cadence but recent December merges
  are unreleased.
- Defects and fixes relevant to the subject:
  issue `#3333` reported a `gix-status` 0.91.0 failure on an unreadable tracked file
  that ends the whole status and loses other entries,
  matching the `item?` in the released source;
  it was fixed by commit `3a37e63921bb` on `main` on 2026-12-14,
  after the `v0.62.0` tag,
  and a later breaking change `9587580afc91` on 2026-12-18
  records worktree entry errors alongside changes.
  The released version inspected here does not contain that fix.
- Outcome and reason:
  active monthly releases,
  a small open issue count with fast closures,
  a small maintainer group dominated by Byron,
  recent work in status performance,
  fsmonitor and untracked-cache support not yet released,
  and an entry-error defect fixed on `main` after the release tag.

### Source-evidence advantages and limits of gix

This list is factual source evidence and is not a score,
rating or recommendation.

Advantages shown by source:

- The status API exposes a structured iterator of staged and worktree items,
  with distinct conflict summaries,
  untracked entries,
  submodule status,
  intent-to-add and type changes.
- The caller can configure thread limits,
  untracked modes,
  submodule ignore modes,
  rewrite tracking and an interrupt flag.
- `gix` supports linked worktrees,
  submodules,
  split-index decoding,
  files-backend refs,
  conditional config includes,
  worktree config and environment config.
- The status stack is pure Rust on the features used,
  has no `build.rs` in `gix`,
  and denies or forbids `unsafe_code` in the status and index crates.
- The status tests cover conflicts,
  submodules,
  renames,
  filters,
  racy git,
  untracked modes and symlinks,
  and index parsing has fuzzing.

Limits shown by source:

- `gix` status does not include the stash,
  ahead and behind,
  branch or detached head,
  or an in-progress operation;
  the caller must make separate calls.
- Worktree rename tracking is off by default and must be enabled by the caller.
- A status read walks `HEAD`'s tree into an in-memory index,
  reads and checks the index,
  walks the worktree directories,
  and `lstat`s tracked entries;
  it does not use the untracked cache,
  does not query a file-system monitor,
  and starts multiple threads.
- Stopping is cooperative and incomplete:
  the item stream ends like a normal end,
  there is no interrupted item,
  `index::from-tree` and file hashing are not interruptible,
  and dropping an iterator restores the flag after detaching handles.
- Sparse-index status returns a validation error;
  reftable refs are unsupported;
  installation configuration is off by default.
- The release tag has an entry-error propagation defect fixed only on `main` after the
  tag.
- No end-to-end interrupt test,
  sparse-index status test,
  split-index status test or status/dir fuzz target was found,
  and no mutation testing was found.
- The crate has a large same-author dependency surface,
  and its 0.91.0 transitive license closure was not resolved.

## Hard-gate outcomes for gix

- Category fit:
  pass at screening and source evidence.
  `gix` is the Rust Git library and has a status platform.
- H1 Rust on Linux x86-64 and no long-running process:
  pass at source level for the library;
  the status read is blocking in the caller's process and starts no daemon.
  A prompt program can run it in a thread and exit the process after the prompt,
  subject to H3 and H6 limits.
- H2 state coverage:
  pass with recorded gaps.
  Status supplies staged,
  modified,
  deleted,
  type-changed,
  untracked,
  conflicted,
  submodule,
  intent-to-add
  and optionally worktree-renamed states.
  The stash,
  ahead and behind,
  branch or detached head,
  and in-progress operation are separate `gix` calls or a separate reference/reflog
  read.
- H3 asynchronous segments:
  not a library failure;
  `gix` is synchronous and the caller must schedule it.
  Its interrupt behavior and thread use are recorded under C2 and C3.
- H4 license,
  inspectability and provenance:
  pass with the transitive-license limit recorded.
  The crate is `MIT OR Apache-2.0`,
  both texts are present,
  the source is public,
  and the status build path is pure Rust with no prebuilt artifact.
- H5 agreement with plain Git:
  pass at source level for this checkout's recorded settings,
  with limits.
  Linked worktrees,
  submodules,
  split-index decoding,
  files refs and the named configuration sources are supported.
  A sparse index causes a validation error in the tree-index diff;
  reftable refs are unsupported;
  installation configuration is off by default;
  the untracked cache and file-system monitor are not used by status.
  In this checkout `extensions.refStorage`,
  `core.sparseCheckout` and `index.sparse` are unset,
  and `core.untrackedCache` is true while `core.fsmonitor` is false.
  No runtime comparison was run.
- H6 stopping and telling an unfinished read from a finished one:
  qualified pass with caller-side work and limits recorded.
  The caller can request a stop with an `AtomicBool`;
  an interrupted iterator returns `None` like a completed one,
  has no interrupted item,
  and its outcome is `None` unless the iteration filled it,
  while a caller that keeps the flag or checks
  `entries_processed < entries_to_process` can tell.
  `HEAD`-tree construction and file hashing are not interruptible,
  and dropping an iterator detaches handles and restores the flag.
- Overall:
  no screening hard gate failed and no hard-gate exit is proven by the source
  evidence recorded in this report.
  It is not hard-gate confirmed,
  not validated,
  not scored and not recommended,
  because this task stops at targeted source evidence.

## External execution manifest for gix

No execution was run.
The execution gate is not passed.
This manifest records what would run if an execution request came next,
so that running it is a separate approved step.

- Candidate and pinned revision:
  `gix` `0.91.0` in the gitoxide workspace at tag `v0.62.0`,
  peeled commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`,
  clone origin `https://github.com/GitoxideLabs/gitoxide`.
- Artifact checksums:
  no release artifact was downloaded.
  Source files used for pinning:
  `Cargo.lock` SHA-256
  `ca902f88ca3c52fad54a0790afec1b680d1546f63b0fd36e76631201f3df6212`,
  `Cargo.toml` SHA-256
  `6ba4da733b9f3aaa5d30d7f6b4bff840867a78eb50cb8061ba5e0071a36a701a`,
  `gix/Cargo.toml` SHA-256
  `80c31ce97b36f9618d9738ac665972c1bbad5ff3133d2d20079959db9d239d9c`.
- Top-level command that would be proposed:
  a resource-bounded container from a pinned base image,
  mounting the clone read-only and a private write scratch volume,
  running `cargo test --locked --release -p gix-status` plus a focused
  `cargo test --locked --release -p gix --test gix status`
  after an inspected dependency-fetch phase.
  Exact proposed form:
  `podman run --rm --memory=2g --cpus=2 --pids-limit=256 --blkio-weight 10
  --network=none --read-only --tmpfs /tmp:rw,noexec,nosuid,size=256m
  -v <clone>:/src:ro -v <scratch-target>:/target:rw
  -w /src <pinned-image-and-digest>
  cargo test --locked --release -p gix-status`.
  A separate dependency-fetch phase would run `cargo fetch --locked` with network
  enabled and a pinned registry source before that command;
  the exact image and digest were not resolved because no execution ran.
- Statically discovered commands reachable from the candidate tree:
  - normal Rust build commands `cargo`,
    `rustc` and the linker;
  - `gix-encoding/build.rs` reads `src/tables/*.bin` and compresses them with pure-Rust
    `gix_zlib`;
    `gix` has no `build.rs`
    (`gix-encoding/build.rs:8-47`);
  - test fixture scripts under `gix-status/tests/fixtures` and
    `gix/tests/fixtures` invoke `bash` and `git` and create temporary repositories;
  - test binaries use `gix-testtools`,
    which invokes `git` for fixtures;
  - CIFuzz and `.github/workflows/ci.yml` are upstream CI paths,
    not part of a local
    validation command;
  - the runtime status path can spawn configured worktree filter commands through
    `gix-filter` (`gix-filter/src/driver/init.rs:77-94`);
  - submodule status opens submodule repositories in process;
  - no status-path network client is enabled by the features used.
- Files inspected to establish the tree:
  `Cargo.toml`,
  `Cargo.lock`,
  `gix/Cargo.toml`,
  `gix/src/status/**`,
  `gix-status/Cargo.toml`,
  `gix-status/src/**`,
  `gix-status/tests/**`,
  `gix-dir/src/**`,
  `gix-index/src/**`,
  `gix-ref/src/**`,
  `gix-config/src/**`,
  `gix-parallel/src/**`,
  `gix-filter/src/**`,
  `gix/Cargo.toml`,
  `gix-hash/Cargo.toml`,
  `gix-zlib/Cargo.toml`,
  `gix-encoding/build.rs`,
  `deny.toml`,
  `.github/workflows/ci.yml`,
  `.github/workflows/cifuzz.yml`,
  `.github/workflows/codeql.yml`,
  `.github/workflows/cron.yml`,
  `.github/workflows/release.yml`,
  `tests/it/src/qa/catalog.rs`,
  `tests/it/src/qa/*.rs`,
  `crate-status.md`,
  `README.md`,
  `SECURITY.md`.
- Expected reads,
  writes,
  subprocesses,
  network and outputs:
  - reads:
    the clone source and manifests;
    repository configuration,
    `.gitignore` and `.gitattributes`,
    the index and any shared index,
    `HEAD` and tree objects,
    loose and packed objects,
    reference files and reflogs,
    submodule repositories and worktree metadata;
    source fixtures invoke `git` and shell utilities in temporary repositories;
  - writes:
    a test container writes only the build target volume and test temporary
    directories;
    a production status read writes the index only if the caller calls
    `Outcome::write_changes()`;
    filter drivers may write whatever those configured commands write;
  - subprocesses:
    compiler/linker and test helpers;
    fixture `git` and shell commands;
    configured filter commands during status if attributes match them;
    no monitor daemon is started by status;
  - network endpoints:
    crates.io during dependency fetch;
    no network in the status path after dependency fetch;
  - outputs:
    test process exit status and logs,
    built library artifacts,
    test temporary repositories.
- Container or VM image and digest:
  none used in this evaluation.
  For a future validation run the upstream CI images are not digest-pinned in this
  report;
  an approved run must resolve and record an immutable image digest first.
- Resource ceilings:
  2 GiB memory,
  2 CPUs,
  256 processes,
  private scratch write volume,
  no network after dependency fetch,
  and a wall-clock deadline owned by the process or container boundary.
  These are the skill defaults,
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
  read-only repository or source mount,
  private scratch write volume,
  network disabled after dependency fetch.
- Success,
  failure,
  cleanup and stop conditions:
  success requires the build to complete and the named test suites to pass with the
  expected test names;
  a focused status validation should also run with a disposable `HOME` and an
  explicit `should_interrupt` case,
  a sparse-index fixture,
  a split-index fixture and a submodule fixture;
  failure stops the run and keeps the complete output once under its own log path
  outside the repository;
  any undeclared command,
  write,
  network endpoint or native boundary stops execution,
  updates this manifest and re-inspects before continuing;
  cleanup removes the container and disposable home and scratch;
  a deadline stops the run and records the partial output.
- Deviations from default isolation:
  none yet because no command ran;
  a dependency-fetch phase with network enabled is the only planned deviation from
  the skill's network-disabled default and needs its own inspected step;
  container base images are not digest-pinned in this report and must be pinned by the
  execution step.

## Readings checked and disagreements

- Starship 1.28.0 status reading:
  the brief's line numbers match
  `src/modules/git_status.rs` at commit
  `ba231256ab937d08262f9081103eae88081d343f`:
  the timer thread is at lines 375 to 388,
  `should_interrupt_owned` is at line 433,
  and the reset block is at lines 538 to 544.
  Starship uses `gix` `0.91.0` with `default-features = false` and features
  `max-performance`,
  `revision`,
  `status`,
  `sha1`,
  `sha256` and `zlib-sirocco`
  (`Cargo.toml:45-53` at that commit),
  the same `gix` version as the newest release tag in this report.
  Two qualifications come from the source read:
  Starship reaches that branch only when `repo.uses_reftables()` is false;
  a reftable repository takes the branch at lines 366 to 371 and calls external git
  for ahead and behind,
  with the comment "Gitoxide cannot read reftable refs".
  Starship loops with `status.filter_map(Result::ok)` at line 444,
  so a `gix` error item is discarded without a warning too.
  The brief's reading is accurate about the timer,
  flag and reset;
  the `gix` source shows that the stop is cooperative and not a guaranteed immediate
  end of work,
  as recorded in section
  `Evidence record: stopping a read early and what the caller receives`.
- Starship stash reading:
  the brief says Starship counts the stash apart from that scan.
  That is confirmed:
  `get_stashed` goes through `get_stashed_count`,
  which opens `refs/stash`,
  takes `reference.log_iter().all()` and counts reflog entries
  (`src/modules/git_status.rs:231-237,627-651` at commit `ba231256`).
  The debug message "git stash execution failed" in that function is misleading;
  the code uses the `gix` reference and reflog API,
  not the `git` program.
  The stash is not part of the `gix` status scan,
  and `gix` has no stash crate or stash status item;
  the caller must make this separate read,
  as Starship does.
- "I have read none of gix itself":
  this report read the released `gix` source in the clone,
  and found that the released source's `item?` error propagation
  and the incomplete interrupt result are the source facts behind the Starship behavior.
  No disagreement with the brief's statements remains on this point.
- Prior repository `gix` reading:
  the prior decision record for `gix` 0.90
  (`doc/decision/cli-git-fence-size-read-keeps-git-ls-tree.md:47-59`)
  weighed object-size reading,
  not status reading;
  its statement of 47 added packages and license names is counterevidence on
  dependency surface and native code,
  not a status verdict.
- Other candidates:
  this report treats `git2` and running the `git` program as linked candidates only.
  It states no gate outcome for either and creates or edits neither linked file.
  The files are linked as required for the other runs;
  this report creates or edits neither.

## Evidence limits and what was not done

- No candidate code was executed by this report:
  no build,
  test,
  binary,
  script,
  cargo command or fixture run of `gix` or Starship;
  no timing,
  memory,
  thread-count or file-descriptor measurement was made.
- The external execution manifest is written but not approved or run.
  Finalist validation,
  scoring,
  sensitivity,
  ranking and recommendation are not reached.
- Source citations come from the shallow clone at tag `v0.62.0`,
  peeled commit `541b4db0a59644b617a8b706b83af23e0b17f7f3`.
  The clone path expires;
  the upstream URL and commit identify all citations.
- The sparse-index status failure and reftable limitation are source findings;
  no sparse-index or reftable repository was created or run.
  This checkout has no sparse checkout and no reftable ref storage,
  so those paths are not triggered in the measured repository.
- The exact transitive dependency closure and transitive license list of a minimal
  `gix` 0.91.0 build were not resolved because dependency resolution and building
  were not run.
  The 45 direct enabled dependencies were counted from the manifest,
  not from a resolved build.
- The maintenance audit samples the 10 most recently updated issues and the
  10 most recently updated pull requests in the 12-month search,
  plus a 30-day commit-author sample;
  it does not inspect all 320 issues or all 843 pull requests.
- The Starship source was fetched and read at the cited commit to check the brief's
  readings;
  no Starship binary was run.
- No second-vendor or second-agent reviewer checked this report.
  The report is unapproved and non-final.

## Terminal result for this report

- Terminal outcome:
  stopped at targeted source evidence for `gix`.
  The candidate passed screening as a serious alternative,
  and its source evidence is recorded.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored,
  and not recommended.
  This task does not produce a recommendation or a terminal failure.
- Recommendation:
  none.
- Score:
  not applicable;
  no finalist validation and no scoring.
- Other candidates:
  `git2` evidence is linked at
  [`doc/audit/evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md`](evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md)
  and running the `git` program evidence is linked at
  [`doc/audit/evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md`](evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md);
  this report states no gate outcome for either.

The project decides completion (rule `SGO`).
