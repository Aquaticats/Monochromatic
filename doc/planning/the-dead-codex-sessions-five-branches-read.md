# The dead Codex session's five branches read

Unapproved and non-final.
Prepared by agent `the-dead-codex-sessions-five-branches-are-read` on 2026-12-18.
No review by another model vendor has read it.
No owner acceptance of this report exists.

Owner words,
from the task and `doc/handover/cli-git-rust-implementation.md` on main:
the owner said on 2026-12-18,
"The codex session is now dead.",
and answered about the five branches,
"Read them and decide what exactly to do.
Some need to be just removed."

## Summary

All five branch tips are ancestors of `origin/main`.
`git log origin/main..<branch>` is empty and `git cherry origin/main <branch>` is empty for every one.
`git merge-tree --write-tree origin/main origin/<branch>` exited 0 for every branch,
and wrote the same tree that `origin/main` already holds
(`0f91c2843bf96f4768b07df9d3116100df72d416`).
Each branch is already in `main` through the merge commit named under its heading.
The recommendation for all five is **remove,
already on `main`**.
No branch needs finish-first work,
none should be landed as it stands because the change is already there,
and none is unwanted.

`origin/main` moved during the run (from `a838f301470` through `57e70438b28` to `f55535de0e3` and later commits).
All five branch tips remained ancestors at every read.
For every path touched by the five branches,
the worktree at `f6bb0bdcd71` and `origin/main` were identical
at the time of the checks,
except that later `origin/main` raised `package/monorepo-task/core-exec/package.json`
from `0.0.8` to `0.0.9` only.

## How the runs were made, and what could not run

The run's worktree is `docs/the-dead-codex-sessions-five-branches-are-read` at `f6bb0bdcd71`.
Every non-trivial command ran in its own `systemd-run --user --scope --slice=agent-work.slice`
with `--expand-environment=no`,
`CPUQuota`,
`MemoryMax`,
`TasksMax` and `IOWeight=1`.

A throwaway worktree could not be made in this run.
`git worktree add --detach` at
`/home/user/Monochromatic/.claude/worktrees/five-branches-merged-into-main-checked` from `origin/main`
failed with `could not create directory of
'/home/user/Monochromatic/.git/worktrees/five-branches-merged-into-main-checked': Read-only file system`.
The shared `.git/worktrees` folder is mounted read-only for this run.
A path under the run's scratch was refused first by the repository's `worktree-place` policy,
and would have hit the same read-only shared Git folder.
Merge cleanliness was therefore proved with `git merge-tree --write-tree` and ancestry,
not with a throwaway worktree.
This is a check that could not be run in the shape the brief named,
not a failed merge check.
The branches are ancestors of `main`,
so a real merge is `Already up to date` and changes no tree.

`podman` does not see this worktree
(`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`).
`podman run ... ls <worktree path>` answered `No such file or directory`,
and `task-run //package/music-player/desktop-app:build:container` failed at `podman build`
with `cannot chdir to .../package/music-player/desktop-app: No such file or directory`.
This is the known condition where the container check did not run;
it is not a failed check.
No `podman system migrate` was run,
and no container of another run was touched.

Beam was full throughout.
The first `mvm --backend beam run-commit --prefix db -- task-run //package/music-player/desktop-app:build`
was refused on `spot` with `the account's processors are all in use on Beam
(Error: concurrency_limit_reached: cpu quota exceeded)`.
That refused create left one machine in `error` state under prefix `db`;
it was destroyed,
and `mvm --backend beam list --prefix db` answered `no VM begins this round's prefix`.
A bounded wait then polled the account while it stayed at 30 running vCPUs across other sessions' machines,
and stopped before any successful `run-commit`,
so no template or running machine was made.
The desktop app's Rust build,
clippy and tests therefore did not run at Beam either.
They remain checks that did not run from this worktree;
the main checkout sees the worktree path,
so the coordinating session can run them there.

The package `package/music-player/design` has no package manifest (`package.json`,
`Cargo.toml`,
build script),
so `task-run` refuses it with `no package manifest at package/music-player/design`.
Its tasks were run through `mise run //package/music-player/design:<task>`,
which is how the package's `README.md` and `HANDOFF.md` name them.

## The branches

### `fix/the-music-players-workflow-steps-hold-one-command-each`

What it was for:
its commits moved the Music Player release composite actions' shell steps into tested Node programs under
`package/monorepo-task/core-exec/src`,
kept each action step to one command,
and made captured program output
drop both CRLF and LF endings.
Its own commits are `d94668f405f`,
`2f0e38c1e97`,
`c209d821802` and `98744cb9a49`.
The records naming the work are the merge commit `6da91beefd1` (2026-12-17:
"Steps that held whole shell scripts
now start one program each,
with tests.
A dry run of the release workflow was green on all seven platforms,
among them Windows,
where a program answers with other line endings.")
and the dead-session entry in
`doc/handover/cli-git-rust-implementation.md`,
which names the task
`the-music-players-workflow-steps-hold-one-command-each` beside the open lint of
`.github/actions/music-player-*/action.yml`.
No issue number is named by its own commits.

How much `main` holds:
the tip `98744cb9a49` is an ancestor of `origin/main` through `6da91beefd1`.
`git log origin/main..origin/fix/the-music-players-workflow-steps-hold-one-command-each`
and `git cherry` are empty.
All four merged files remain on `main`;
only the container start-site ledger test changed later,
in `d3d76d5ac1e`,
to name the moved Alpine start sites.
The four composite actions on `main` still have their single-command steps.

Finished:
yes.
The dry run it reports was green on all seven platforms;
the later ledger change on `main` keeps the moved
start sites listed.

Merge and checks:
the branch is a no-op ancestor.
Packages it touches:
`package/monorepo-task/core-exec` and `package/container-limit/core`;
the four composite actions are exercised by the core-exec tests.
`task-run //package/container-limit/core:test:unit`:
exit 0;
includes the container start-site ledger case.
`task-run //package/container-limit/core:lint`:
exit 0.
`task-run //package/monorepo-task/core-exec:build`:
exit 0.
`task-run //package/monorepo-task/core-exec:test`:
exit 0 after 154 seconds;
its log has no `[FAIL]` or
`ERROR task failed` line and includes the Music Player action and line-ending suites.
`task-run //package/monorepo-task/core-exec:lint:types`:
exit 0.
`task-run //package/monorepo-task/core-exec:lint`:
exit 1 from `lint:oxlint`,
with 5 warnings and 0 errors
in `src/daily-update-whole-path-scripts-fixture.ts` (lines 136 to 138) and
`src/daily-update-whole-path-repository-fixture.ts` (line 209).
Those two files came to `main` in `c731c06099a` on 2026-12-18 03:41:35 -0500,
after this branch's commits,
and are identical in `origin/main` and this worktree;
neither branch 1 nor branch 5 touched them.
The lint failure is therefore a `main` state,
not a branch fault,
and the same failure appears in the `ci/music-player-release-proof-runs-build-chosen-platforms` section's
package lint.
No check result differs before and after this branch's no-op merge.

Recommendation:
**remove,
already on `main`** (`6da91beefd1`).

### `feat/music-player-the-design-pages-render-without-the-network`

What it was for:
its commits made the Design Component runtime load React,
ReactDOM and Babel from
`package/music-player/design/vendor`,
gave every `.dc.html` page shipped typefaces,
and added static and
browser guards that fail on external references;
it closes issue 1441.
Its own commits run from `7cdebb2c482` through `3cded0f46f5`,
including the vendored builds,
the font replacement,
the offline probes and the documentation records.
The merge commit `8f6c2b6cc86` says:
"React,
ReactDOM and Babel lie beside the pages,
and each page uses a
typeface this repository ships.
97 pages rendered with the network refused,
light and dark:
no error,
no request outside,
the same text as before.
The letters are a little narrower than the Roboto and Noto Sans
they were fetched with (issue 1441)."
The `git log` of its own commits names only issue 1441.

How much `main` holds:
the tip `3cded0f46f5` is an ancestor of `origin/main` through `8f6c2b6cc86`;
`git log origin/main..<branch>` and `git cherry` are empty.
`main` later edited the design pages and `vendor/README.md` in `b7aebdef41e`,
`8135febeb0a`,
`41fee350b5b`,
`61be04f21fc` and other commits,
but the vendored builds,
shipped faces and offline guards
remain.
A search of `package/music-player/design` for `unpkg.com` and `fonts.googleapis.com` outside `vendor/`
returns no hit.

Finished:
yes.
Issue 1441 was closed 2026-12-16.
The owner's written answer to issue 1441 is in `package/music-player/desktop-app/README.md`:
"Asked how the music player's design pages should carry React (issue 1441),
the owner answered at
2026-11-10T08:16:10-05:00:
'Bundle everything'."
That answer is what this branch implemented.

Merge and checks:
no-op ancestor.
Package touched:
`package/music-player/design`.
`mise run //package/music-player/design:build`:
exit 0,
and the worktree stayed clean.
`mise run //package/music-player/design:test:unit`:
exit 0;
its `offline-design-pages-test.ts` step printed
`Offline design pages: 97 pages and 5 guards, each proven able to fail.`
`mise run //package/music-player/design:lint`:
exit 0.
`mise run //package/music-player/design:test:offline-pages:render`:
exit 0;
printed `Offline design pages in a browser: 97 pages rendered, 906 requests all answered inside this tree,
every shipped face loaded.`
No check result differs before and after this branch's no-op merge.

Recommendation:
**remove,
already on `main`** (`8f6c2b6cc86`).

### `perf/music-player-one-ogg-reader-for-both-scans-is-measured`

What it was for:
its three documentation commits (`292b03946fc`,
`5bd949d1030`,
`adee0ffe180`) measured the cost of reusing
one Ogg reader across the duration and true-peak scans and recorded that both opens stay.
The merge commit `1b7c2561ff3` says:
"One reader for the length scan and the peak scan would save 0.12 to
0.14 ms a track against 106 to 221 ms of decoding,
less than the sweep varies from run to run.
Both opens stay (issue 6941)."
The records naming it are `doc/troubleshooting/music-player-symphonia-ogg-log-flood.md`
("The duplicate reader initialization was measured for issue 6941") and
`package/music-player/desktop-app/README.md`,
section "Cold-scan Ogg opens".

How much `main` holds:
the tip `adee0ffe180` is an ancestor of `origin/main` through `1b7c2561ff3`;
`git log origin/main..<branch>` and `git cherry` are empty.
Later `main` commits changed the same two documents (notably `f3b17f0fb48` "the note on Ogg opens is
reviewed",
and layout and prose commits),
and the current README keeps the measurement and the decision
"reusing the initialized reader across the two scans was measured and not built".
The branch's conclusion is on `main`.

Finished:
yes.
Issue 6941 has the owner's comment of 2026-12-16:
"Measured on 2026-12-15:
the second open of a track costs
0.12 to 0.14 ms against 106 to 221 ms of decoding it,
and a whole cold sweep of 32 tracks varies by 147 ms
from run to run.
One reader for both scans cannot win by more than that,
so both opens stay."
The issue is closed.
No owner hold on issue 6941 appears in `doc/decision`,
`doc/handover/questions-for-the-owner.md`,
or the package README.

Merge and checks:
no-op ancestor.
Packages touched:
`package/music-player/desktop-app` (README only) and `doc/troubleshooting` (repository
documentation).
Its code paths share the `package/music-player/desktop-app` check result in the
`fix/music-player-the-ogg-reader-writes-no-routine-lines` section below.
No check result differs before and after this branch's no-op merge.

Recommendation:
**remove,
already on `main`** (`1b7c2561ff3`,
later edited on `main`).

### `fix/music-player-the-ogg-reader-writes-no-routine-lines`

What it was for:
its two commits (`60988e8b144`,
`fd215bbee19`) added `symphonia_format_ogg::demuxer=warn` to the desktop
player's fallback log filter and pinned the Ogg demuxer levels in tests.
The merge commit `26277122f78` says:
"A scan of new Opus tracks filled the terminal with setup lines of the
Ogg reader.
They are left out by default,
its warnings and errors stay,
and a RUST_LOG of your own is taken
as written (issue 6940)."
Its own commit closes issue 6940.

How much `main` holds:
the tip `fd215bbee19` is an ancestor of `origin/main` through `26277122f78`;
`git log origin/main..<branch>` and `git cherry` are empty.
Both files it changed (`package/music-player/desktop-app/src/logging.rs` and `src/logging_tests.rs`) are
identical between the branch tip and `origin/main`;
no later commit touched them.
The current `logging.rs` has `DEFAULT_QUIET_TARGETS = "symphonia_format_ogg::demuxer=warn"` and the
fallback filter uses it only when `RUST_LOG` is absent or blank.

Finished:
yes.
Issue 6940 was closed 2026-12-16.
No owner hold on issue 6940 appears in `doc/decision`,
`doc/handover/questions-for-the-owner.md`,
or the package README.

Merge and checks:
no-op ancestor.
Package touched:
`package/music-player/desktop-app`.
`task-run //package/music-player/desktop-app:lint:types`:
exit 0.
`task-run //package/music-player/desktop-app:lint:slint`:
exit 0.
`task-run //package/music-player/desktop-app:build:container`:
did not run because Podman cannot see the
worktree;
its log ends at `cannot chdir to ...: No such file or directory`.
The Rust build,
clippy and test checks did not run at Beam because the account stayed at its 30 vCPU cap.
No check result differs before and after this branch's no-op merge.

Recommendation:
**remove,
already on `main`** (`26277122f78`).

### `ci/music-player-release-proof-runs-build-chosen-platforms`

What it was for:
its commits (from `2cc63e168f3` to `a306aaa2240`) made a branch dry-run dispatch of
`.github/workflows/music-player-release.yml` build only the platforms the `platforms` input names,
with a tested selection program,
platform table,
checksums check and release refusal of a subset;
it amended the runbook and decision and added tests.
The merge commit `8646ea64513` names the owner's choice:
"The owner chose 'Touched only (Recommended)' on
2026-12-06."
Its body says the platform selection,
asset checks and workflow wiring are exercised through
the steps,
with the shell-step budget control failing a planted 284-line step,
and calls the round
unapproved and non-final.
The owner's decision is in `doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
round two,
"Touched only",
and is quoted in the runbook and decision amendments.
No issue number is named by its own commits.

How much `main` holds:
the tip `a306aaa2240` is an ancestor of `origin/main` through `8646ea64513`;
`git log origin/main..<branch>` and `git cherry` are empty.
Later `main` commits refactored and extended the release selection files (`music-player-release-jobs.ts`,
`music-player-release-job-matchers.ts`,
and changes in `music-player-release-plan.ts`,
`-platforms.ts`,
`-selection.ts`),
but the current workflow still has the `platforms` dispatch input,
the detect job output
and the per-job switches.
The feature is on `main` in its later form.

Finished:
yes as the branch's own scope;
the later `main` changes are follow-on refactoring,
not missing branch work.

Merge and checks:
no-op ancestor.
Packages touched:
`package/monorepo-task/core-exec` (release selection programs and tests),
`.github/workflows/music-player-release.yml`,
`doc/runbook/release-the-music-player.md`,
`doc/decision/music-player-releases.md`.
`task-run //package/monorepo-task/core-exec:build`:
exit 0.
`task-run //package/monorepo-task/core-exec:test`:
exit 0 after 154 seconds;
its log includes the
`music-player release platform plan`,
`music-player release selection`,
`music-player release platforms`,
`music-player release asset checks` and `music-player release workflow wiring` suites,
with no `[FAIL]` or `ERROR task failed` line.
`task-run //package/monorepo-task/core-exec:lint:types`:
exit 0.
`task-run //package/monorepo-task/core-exec:lint`:
exit 1 from `lint:oxlint`,
with the same 5 warnings in
the two `daily-update-whole-path-*fixture.ts` files added on `main` in `c731c06099a`,
neither of which this branch touched.
No check result differs before and after this branch's no-op merge.

Recommendation:
**remove,
already on `main`** (`8646ea64513`,
later refactored on `main`).

## Checks and their results

- `task-run //package/container-limit/core:test:unit`:
  exit 0,
  including the container start-site ledger.
- `task-run //package/container-limit/core:lint`:
  exit 0.
- `task-run //package/monorepo-task/core-exec:build`:
  exit 0.
- `task-run //package/monorepo-task/core-exec:test`:
  exit 0 after 154 s.
- `task-run //package/monorepo-task/core-exec:lint:types`:
  exit 0.
- `task-run //package/monorepo-task/core-exec:lint`:
  exit 1,
  5 warnings in
  `daily-update-whole-path-scripts-fixture.ts` and `daily-update-whole-path-repository-fixture.ts`,
  both from `main` commit `c731c06099a` and not in either branch;
  0 errors.
- `mise run //package/music-player/design:build`:
  exit 0,
  no worktree change.
- `mise run //package/music-player/design:test:unit`:
  exit 0,
  97 pages and 5 guards.
- `mise run //package/music-player/design:lint`:
  exit 0.
- `mise run //package/music-player/design:test:offline-pages:render`:
  exit 0,
  97 pages rendered,
  906 requests all answered inside this tree,
  every shipped face loaded.
- `task-run //package/music-player/desktop-app:lint:types`:
  exit 0.
- `task-run //package/music-player/desktop-app:lint:slint`:
  exit 0.
- `task-run //package/music-player/desktop-app:build:container`:
  did not run because Podman cannot see the
  worktree (`cannot chdir to ...: No such file or directory`).
- `mvm --backend beam run-commit --prefix db -- task-run //package/music-player/desktop-app:build`:
  refused on `spot` with `concurrency_limit_reached: cpu quota exceeded`;
  the one error machine the refused
  create left under prefix `db` was destroyed,
  and `mvm --backend beam list --prefix db` answers
  `no VM begins this round's prefix`.
- The desktop app's Rust build,
  clippy and tests:
  did not run at Beam after the bounded wait found the
  account still at 30 running vCPUs,
  and did not run in a container because Podman cannot see the worktree.

## Guards shown red

None;
this run added no guard or test and changed no code.

## Left out, and why

- The desktop app's Rust build,
  clippy and tests from this worktree:
  the container path cannot see the
  worktree (known Podman/ZFS mount state),
  and Beam's account was at its 30 vCPU cap.
- A real throwaway worktree merge:
  shared `.git/worktrees` is read-only for this run;
  `git merge-tree --write-tree` and ancestry stand in,
  and all five tips are ancestors of `origin/main`.
- Any release:
  the brief forbids it,
  and the handover says the music player is still not released.
- Any change to the five branches,
  any merge,
  any deletion,
  or any post to GitHub:
  the coordinating session does those.

## Disagreements with the brief's reading

- The brief asks for the merge trial in a throwaway worktree;
  this run could not create one because the
  shared Git worktrees directory is read-only and the scratch path is refused by the repository's
  worktree-place policy.
  The merge-tree and ancestry checks are the evidence used instead.
- The brief says a package without `task.ts` is handed to `mise run` by `task-run`;
  `package/music-player/design` has no package manifest at all,
  so `task-run` refuses it before the
  handover,
  and its tasks had to be run with `mise run` directly.
- The brief says a container check that did not run will run in the main checkout when the branch lands.
  These five branches are already on `main`,
  so there is no later landing of theirs from which to run it;
  the container check remains a check that did not run from this worktree and can be run in the main
  checkout by the coordinating session.

## One line for each issue

- Issue #1441 (closed 2026-12-16):
  the owner's recorded answer in
  `package/music-player/desktop-app/README.md` is "Bundle everything"
  (2026-11-10T08:16:10-05:00);
  no hold appears in `doc/decision` or
  `doc/handover/questions-for-the-owner.md`;
  leave the issue as it is.
- Issue #6940 (closed 2026-12-16):
  no owner words or hold found in `doc/decision`,
  `doc/handover/questions-for-the-owner.md` or the package README;
  leave the issue as it is.
- Issue #6941 (closed 2026-12-16):
  the owner's comment of 2026-12-16 says both opens stay after the
  measurement;
  the package README's "Cold-scan Ogg opens" records "reusing the initialized reader across
  the two scans was measured and not built";
  no hold appears in `doc/decision` or
  `doc/handover/questions-for-the-owner.md`;
  leave the issue as it is.
