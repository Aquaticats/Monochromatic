# GitHub Actions cancels a macOS job that gets no machine within fifteen minutes

## Symptom

A run of `push-checks.yml` ends red although no step of ours failed.
One or both of these jobs show `cancelled`,
with no runner name,
no steps and no log:

- `filesystem identity host evidence (macos)`,
  which asks for `macos-latest`;
- `readonly semantic bridge host evidence (macos)`,
  which asks for `macos-15`.

The verdict of the run then names the check as "unreported".

## Root cause

GitHub had no machine.
The job's annotations say so:

```text
# gh api repos/<owner>/<repository>/check-runs/<job id>/annotations
The job was not acquired by Runner of type hosted even after multiple attempts
Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times.
```

The job's `created_at` and `started_at` are the same instant,
and `completed_at` is fifteen minutes and one second later in each case below.
The workflow gives these jobs thirty minutes (`timeout-minutes` in `.github/workflows/push-checks.yml`),
so the bound is GitHub's.

An earlier reading was wrong:
that `macos-latest` alone is short of machines and `macos-15` is not.
Both labels were cancelled in the same minute once.

## Verification

Jobs of 2026-12-23,
read with `gh api repos/<owner>/<repository>/actions/runs/<run>/attempts/<attempt>/jobs`,
times in UTC:

- 07:38:26,
  `macos-15`:
  a machine after 2 seconds;
- 09:30:03,
  `macos-latest`:
  a machine after 5 minutes and 9 seconds;
- 09:34:32,
  `macos-latest`:
  cancelled at 09:49:33;
- 09:34:32,
  `macos-15`:
  a machine after 4 seconds;
- 10:24:03,
  `macos-latest` and `macos-15`:
  both cancelled at 10:39:04;
- 11:12:35,
  `macos-15`:
  a machine after 3 seconds;
- 11:12:35,
  `macos-latest`:
  cancelled at 11:27:36;
- 11:28:44,
  `macos-latest`:
  cancelled at 11:43:45;
- 12:05:42,
  `macos-latest`:
  a machine after 10 minutes and 3 seconds,
  and the check passed.

## Verified workarounds

Start only the failed jobs again:

```sh
# any folder: runs no check a second time that passed
gh run rerun <run> --failed
```

The other checks keep their result,
so it costs nothing but the wait.
Its price:
it can meet the same shortage,
as the attempts of 11:12:35 and 11:28:44 did for `macos-latest`.
A pause of twenty minutes between two attempts was enough that day.

## What does not work

- Naming `macos-15` instead of `macos-latest`:
  it was cancelled as well,
  and it would take the newest macOS out of the evidence,
  which the comment at the job in `push-checks.yml` keeps on purpose.
- A longer `timeout-minutes`:
  the job had thirty minutes and was cancelled after fifteen.

## Upstream filing decision

Nothing to file:
GitHub names the shortage itself in the annotation of each job.
