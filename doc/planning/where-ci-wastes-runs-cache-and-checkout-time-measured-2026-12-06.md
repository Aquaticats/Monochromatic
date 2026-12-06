# Where CI wastes runs, cache and checkout time, measured 2026-12-06

Status:
unapproved and non-final.
Written by a Claude Code session on 2026-12-06 while it questions the owner about what to fix.
No review by another vendor has read it.
Nothing here is adopted by this file;
each fix waits for the owner's answers recorded under "Answers".

## What was read

- `gh run list --limit 1000` at 2026-12-06T10:52Z:
  1000 runs from 2026-12-04T15:07:14Z to 2026-12-06T10:50:18Z,
  every one started by a `push`, a `schedule`, a `workflow_dispatch` or an issue event;
  none by a `pull_request` or a `merge_group`.
- `gh run list --workflow advisory-core.yml --limit 1000`:
  1000 runs from 2026-12-01T10:23:55Z to 2026-12-06T10:53:04Z.
- `gh api repos/{owner}/{repo}/actions/cache/usage` and the cache listing, both at 2026-12-06T10:52Z.
- `gh run view --json jobs` for one green run of each per-push workflow,
  and `gh run view --log-failed` for the newest failures of three of them.
- Every file in `.github/workflows/`,
  [the CI provider decision](../decision/ci-provider.md)
  and [the CI caching policy](../decision/ci-caching.md).

The repository is public,
so standard hosted runner minutes cost nothing
(the CI provider decision quotes GitHub's billing page).
What CI can waste here is a result that never arrives,
a slot of the twenty concurrent jobs,
the 10 GB cache cap,
and the time a person waits on a push.

## Defects found

### The advisory-core gate admits almost nothing, and what it admits it admits by failing

The `core` job of `advisory-core.yml` ran in 2 of 1000 runs:
2026-12-04T01:20:26Z (218 s, `success`) and 2026-12-04T01:21:13Z (191 s, `success`).
Every other run was the gate job alone.
The cause was already measured and written in
[the hosted runners proposal](github-hosted-runners-for-package-checks-and-a-guest.md),
"What a push does today, measured":
the gate counts every run of the workflow,
including the runs it refused,
against a window of 8 a day,
so the window never empties while pushes arrive.
That proposal puts the fix to the owner as its question 1a.

New in this reading:
the run list holds 219 and 220 runs in the 24 hours before those two admissions,
so a count that read the list would have refused both.
The gate reads the list with `gh run list ... 2>/dev/null || echo '[]'`,
so a failed read counts as an empty history and admits.
That the read failed is inferred from the counts;
the run logs hold the script's source and not its summary,
so it was not seen.

### About 7.5 GB of the cache can never be restored

The cache held 10,809,567,457 bytes in 19 entries against the 10 GB cap.
11 entries,
7,524,305,547 bytes,
belong to `refs/heads/build/music-player-desktop-app-the-musl-release-builds-on-the-newest-alpine-stable`.
That branch merged at `ee99e9b4dc` (2026-12-05T03:21:33-05:00),
and `gh api repos/Aquaticats/Monochromatic/branches/<that branch>` answers 404
where the same call for `main` answers 200.
A cache entry is restored only from its own ref and the default branch,
so nothing can read these entries,
and at the cap GitHub evicts the least recently used entry of any workflow,
which can be one of `main`'s 3,285,261,910 bytes.

The caching policy already says what to do,
under "Rules for the music player workflows":
"Delete the entries a feature branch wrote once the branch has merged or been dropped."
`cache-prune.yml` keeps the newest entry of each family on each ref,
and never deletes the entries of a ref that is gone,
so nothing carries that rule out.

### The Scorecard gate fails on GitHub API errors

21 of 223 Scorecard runs failed,
each in the gate step `Count recent analysis runs`,
the newest on `RequestError [HttpError]: <html>` at 2026-12-06T10:31:35Z.
The failures are single runs between green ones,
not a streak,
so they are the API's errors and not a state of the code.
The analysis itself ran 16 times in that window,
the gate's budget of 8 a day working as written.

## Measured, for the questions

### What a push starts

222 pushes to `main` in the window.
Each starts `forbidden-strings`, `catalog-specifiers`, `advisory-core` and `Scorecard supply-chain security`,
and path filters add others:

- `forbidden-strings`: 221 runs, 260 runner minutes, 55 cancelled by a newer push.
- `git-policy-cli-fuzz`: 67 runs, 267 runner minutes, 12 cancelled.
- `catalog-specifiers`: 222 runs, 153 runner minutes, 30 cancelled.
- `Scorecard supply-chain security`: 223 runs, 119 runner minutes.
- `advisory-core`: 222 runs, 34 runner minutes, nearly all of it the gate job.

### Checkout is most of each per-push job

One green run each, so no spread is known yet:

- `forbidden-strings` (run 47640569679): checkout 41 s of a 53 s job, with `fetch-depth: 0`.
- `catalog-specifiers` (run 47640569603): checkout 31 s of a 42 s job at the default depth;
  its log spends 24 s in "Fetching the repository" and then writes 35,000 files.
- `git-policy-cli-fuzz` (run 47639070337): checkout 42 s of a 227 s job, with `fetch-depth: 0`.

The tree at `HEAD` holds 35,001 files and 649,990,537 bytes (`git ls-tree -r -l HEAD`).
The largest are design question pages under `package/music-player/design/questions/` (about 20 MB each)
and evidence files under `doc/audit/` (up to 18.7 MB).

### Release workflow size

`cargo-publish.yml` is 4,254 lines with 57 jobs,
most of them per-crate copies of the same detect, publish, release-state, build and release jobs.
`music-player-release.yml` is 2,863 lines.
They ran 3 and 5 times in the window.

## Not CI waste

`forbidden-strings` failed 64 times from 2026-12-04T15:12Z to 2026-12-05T00:15Z and passed 102 times after;
the failures name a finding (`rule=ncd-reserved`) in a committed document.
`git-policy-cli-fuzz` failed 39 times from 2026-12-04T15:41Z to 2026-12-05T05:21Z and passed 15 times after;
the failures are its type-check of the sidecar against the wrapper.
Each is one ended streak of a real finding:
a red `main` that was fixed,
not a check that wastes runs.

## Settled by records, adopted here with the owner's veto open

- Standard hosted runners stay
  ([the CI provider decision](../decision/ci-provider.md)).
- Per-push workflows keep `cancel-in-progress: true` (the same decision, "Scaling plan").
- No pnpm store cache ([the CI caching policy](../decision/ci-caching.md), "pnpm store").
- The dead branch entries are deleted,
  and `cache-prune.yml` gains a pass that deletes the entries of any ref that no longer exists,
  which is the caching policy's own rule carried out by the workflow that already owns pruning.

## Questions put to the owner

Round one, asked 2026-12-06:

- Which costs count when minutes are free.
- How the advisory-core gate is fixed (the hosted runners proposal's question 1a).
- How Scorecard is triggered.
- Whether restructuring `cargo-publish.yml` is part of this work.

Checkout options wait for a spread over several runs per workflow,
measured next.

## Answers

None yet.
