# Tests that were red now and then on GitHub

**Written by Claude** on 2026-12-25.
No owner acceptance,
edit or rejection yet.

This record reads the runs of `.github/workflows/push-checks.yml` from 2026-12-11 to 2026-12-25T07:53:00+00:00:
pushes to `main`,
manual runs and the scheduled run.
Every mend it names was on `main` at `b1f4bb7c1a2` (2026-12-25T04:50:25-05:00).
The red runs behind the counts are in [the evidence file](tests-red-now-and-then-on-github-2026-12-25.evidence.json).

## What counts

A test counts when it was red at one commit and green at another
although its folder,
and the crates and packages it depends on,
held the same files in both,
or when its log and its mend show that the outcome hung on time,
order or what an earlier process left.
A test that was red until the runner was given a program,
or because the content of the repository was wrong,
does not count.

## How the runs were read

- The `one status for this commit` job of each run that ended names every check as passed,
  failed or not needed.
  GitHub shows a job green when a check step in it failed under `continue-on-error`,
  so reading only red jobs misses many failures.
- The logs of red jobs,
  and of green jobs that held a failed check,
  name the tests.
- Each red was set against greens at the same files,
  compared by Git object name.
  A test that a check's task counts as left out was not counted as red.

What this could miss:

- TypeScript package tests and Rust crate tests joined the push checks on 2026-12-24 (local time),
  so they have run few times on `main`.
  A test that fails one time in many may not have failed yet.
- From cancelled runs,
  only package test jobs and heavy Linux jobs that had ended were read.
- "The same files" follows the dependencies that crates and packages declare.
  A test that reads other files can look intermittent when it is not.

## Intermittent and mended

No intermittent test was found open outside the packages other sessions own.
Most red runs come first.

### `rejects a caller abort and kills a child that ignores SIGTERM` in `package/env-local-json/core`

- Red runs: 46.
- Cause:
  the test read the file naming the stand-in child's process before the child had written it.
- Wrong:
  the test.
- Mend:
  `cbf7ba8cf44`.

### The descriptor controls of `package/cargo-shadow/cli`

- Red runs of `a_command_holds_every_descriptor_the_caller_handed_it_and_not_the_marks`: 16.
- Cause:
  they took descriptor numbers 3 to 9,
  which the program that started the tests could have left open,
  and which another thread of the test could still hold.
- Wrong:
  the test.
- Mend:
  `11a9b7ee554` to `1600473112b`.

### `leaves a hidden command to Pi without a poke` in `package/pi-plugin/bash-poke`

- Red runs: 6.
- Cause:
  it asserted the hidden command's line before Pi had drawn it.
- Wrong:
  the test.
- Mend:
  `ac6f2ce1960`.

### `log-lock-records.unit.test.ts` in `package/claude-code-plugin/source`

- Red runs: 5.
- Cause:
  ext4 gives a removed folder's number to the next one made,
  so a peer's new lock compared equal to the judged one and was removed.
- Wrong:
  the program.
- Mend:
  `135156cc51c`.

### `guided-refresh-checkouts.unit.test.ts` in `package/repository-move/cli`

- Red runs: 4.
- Cause:
  a file touched in the second it was made left Git's index as it was.
- Wrong:
  the test.
- Mend:
  `dfdbce78d1b`.

### `refuses_arguments_that_are_not_utf8` and `rejects_invalid_invocation` in `package/codex-plugin/bash-limit`

- Red runs: 4.
- Cause:
  the hook refuses without reading standard input,
  and the test took the broken pipe for a failure of its own.
- Wrong:
  the test.
- Mend:
  `212ab42962e`.

### `watch-stop.unit.test.ts` in `package/hardware-error/watch`

- Red runs: 3.
- Cause:
  a command that the watcher's own stop ended was reported as a failed source.
- Wrong:
  the program.
- Mend:
  `97b29a9d5d7`.

### `tsrs-filter` probe in `package/monorepo-task/core-exec`

- Red runs: 3.
- Cause:
  the test writes a probe under `dist/temp/test`,
  and Pants ended with `ResolveError` for a probe it had listed and could not place.
- Wrong:
  the task's declaration of what it reads.
- Not red since 2026-12-23T07:33:00+00:00;
  today's `test.tsrs-filter` lists no `dist` folder.

### `test:unit` of `package/logger/core.fuzz`

- Red runs: 2.
- Cause:
  Pants listed a folder that a build step of the same task then wrote again,
  and ended with `must have 1 file, but it had 0 files`.
- Wrong:
  the task's declaration.
- Mend:
  `44f343ca4fb`.

### `wayland-control.unit.test.ts` in `package/electron-infra/core`

- Red runs: 2.
- Cause:
  the client dropped a reply that had arrived when its write then failed.
  Only the test's stand-in server makes that order:
  the real compositor reads a whole line before it writes.
- Wrong:
  the program.
- Mend:
  `bb0ddf836a1`.

### `kernel-buffer.unit.test.ts` in `package/hardware-error/watch`

- Red runs: 2.
- Cause:
  the pass that read an answering command had the 300 ms deadline of the hung passes.
  The program also threw away an answer it looked at late.
- Wrong:
  both.
- Mend:
  `88f9a4a8b91`.

### `reviewer-run.unit.test.ts` in `package/advisor/claude-code-mcp`

- Red runs: 1.
- Cause:
  two processes had 400 ms of real time to start.
  The program also reported a reviewer that had exited as over its deadline.
- Wrong:
  both.
- Mend:
  `61fecdade22` and `1ef3ddbb36a`.

The fish speed test of `package/async-prompt/cli`,
which has a workflow of its own,
is mended in `a8639431a21`.
The hang of `package/mvm/cli` and the player page's fade are known elsewhere and not covered here.

## Open in packages other sessions own

Nothing was changed there.

### `package/git-policy`

In `cli.container-tests`.
Their test files have had only formatting commits since the reds,
except the `base_image` one,
unchanged since before them.
Each but the last was green and red at the same files of its crate.
The causes were not investigated,
and these tests read files of the repository beyond their crate.

- `accepted_cases_match_evidence_and_cleanup`:
  5 red runs.
  Between a green and a red only documents,
  one skill and `monochromatic-git-policy-cli.config.jsonc` differed
  (`426016549` and `8ce836f18`).
- `captured_test_container_workflow_cases_match`:
  4 red runs.
  Other files differed too,
  Cargo manifests among them,
  so this one may be wrong content.
- `deadline_stops_the_stand_in_and_its_child`:
  4 red runs.
  Only two planning documents differed between a green and a red (`f830bf893` and `19c3d0690`).
- `rejected_check_cases_match_final_manifest_without_passed`:
  1 red run.
  Only documents and `package/mvm` differed.
- `a_redirected_archive_arrives_whole`:
  1 red run,
  `BrokenPipe` as the test's server wrote its answer's head.

### `package/mvm`

`gcloud-round-3.unit.test.ts`,
"waits after a family quota refusal and a capacity refusal and takes the machine the second pass offers":
red in runs 51688631828,
51698837273,
51706823465 and 51718966390,
green in 51682254846 and 51712529308.
The package changed between them,
so this is not proven intermittent.

### `package/music-player`

`OpeningTrackWiringTest` > `playWithNothingLoadedMarksTheRowAfterTheSameWait`:
red once,
in run 51736105652,
with one rectangle more than it expected ("the row moved").
No run held the same files,
so it is not proven either way.

### `package/ide` and `package/secret-store`

None seen.

## Red from a service outside the repository, not mended

- Docker Hub refused a token while a test pulled `ubuntu:latest`
  (`env-local-json` container matrix,
  2026-12-16).
- `packages.microsoft.com` answered 403 at `apt-get update` on the runner (2026-12-12 to 2026-12-16).
  The push checks still update with the runner's own source lists;
  removing third-party lists first would take this away.
- GitHub's release API answered 403 to the `toml-test` download (2026-12-18 and 2026-12-19).
  The download can send a token now (`runner-release.ts`).
- Fetching the repository from GitHub failed (2026-12-13,
  2026-12-14 and 2026-12-18).
- `rustc` reported `higher-ranked lifetime error` once (git-policy fuzz type check,
  2026-12-18).

## Red for a stated reason

- A runner lacked a program,
  a library or a user setting,
  and was then given it.
- A fault planted on purpose to prove a check.
- A check of the repository's content:
  the ledger of container starts,
  documented claims,
  generated files,
  release pins and the like.
- Git's recordings in `package/git-policy` that had not followed the pinned Rust release,
  until `d0fdb0ea51f`.

Nextest also prints `FAIL` for tests of `package/cargo-shadow/cli` that cannot build their schedule on the runner.
The suite's task counts those as left out,
so such a line is not a red.
