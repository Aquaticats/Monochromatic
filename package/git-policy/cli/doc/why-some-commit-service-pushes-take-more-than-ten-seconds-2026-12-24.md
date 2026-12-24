# Why some commit service pushes take more than ten seconds

2026-12-24T07:40:32-05:00.

Status:
unapproved and non-final.
Written and measured by one agent round.
Done and checked so far:
the journal count of the task is checked,
the push path in `package/git-policy/cli/src` is read,
and the maintenance and concurrency records in the journal are compared with the slow pushes.
Open:
the step-by-step timings of a push,
the comparison of a slow push with a quick one by its steps,
the answer about a person waiting for a push,
and the smallest repair are still to be measured.
This file is a draft and not yet a decision record.

## The journal count of the task holds

Read with `journalctl --user --output=cat --since 2026-12-23T07:00 --lines 500000`
at 2026-12-24T07:40:32-05:00,
1,858 lines match
`pushed branch="refs/heads/..." oid=... items=... outcome=done push_ms=...`
on a branch name holding a slash.

- 292 are first pushes of their branch and 1,566 are later pushes of the same branch,
  counted by first appearance of the branch name in the file.
- First pushes:
  median 3,677.5 ms,
  95th percentile 35,607 ms,
  31 over 10 s,
  highest 123,778 ms.
- Later pushes:
  median 3,579.5 ms,
  95th percentile 31,090 ms,
  112 over 10 s,
  highest 193,163 ms.
- All 1,858:
  median 3,597 ms,
  143 over 10 s.
- 407 more `outcome=done` lines in the same file have a branch name with no slash,
  all of them `main` or `master`.
  Read again with `--identifier=monochromatic-git-policy-cli-service --no-hostname`,
  those lines come from services of test fixtures,
  whose repositories sit below `/home/user/.cargo/build/` or `test-fixtures`,
  while the pushes with a slash come from services of this repository's worktrees.
  One slashed push came from another real repository at
  `/home/user/temp/agent/odytty-pr-12-maintainer-requested-changes-2026-12-23/odytty`.
- Lines with `outcome=skipped`,
  `outcome=retrying` or `outcome=failed` are not counted.

So the first push of a branch and the later pushes do not differ in the journal,
and the question is what makes 143 of the 1,858 pushes take longer than 10 seconds.

## What the slow pushes do not follow in the journal

Measured over the same service journal,
with each service process's repository path read from
its own `answered request=...` lines:

- Other pushes at the same start moment:
  mean 0.15 other pushes running when a slow push starts,
  and 0.15 when a quick push starts.
  In the minute before its start,
  a slow push has 1.15 pushes started and a quick push 1.55.
- Automatic maintenance:
  the journal holds 3,068 `automatic maintenance ran maintenance_ms=...` lines,
  median 475 ms and highest 24,889 ms.
  A maintenance run was active when 89 of 144 slow pushes started (62%) and when
  1,159 of 1,727 quick pushes started (67%).
  Per second of push duration,
  slow pushes overlap fewer maintenance runs than quick ones.
- The number of items in the push:
  142 of 143 slow pushes have `items=1`,
  as do 1,852 of the 1,858 pushes in all.

## Open questions this draft leaves

- Which programs run in a push,
  and how many seconds each takes for a first push and for a later push.
- Which step is longer in a slow push than in a quick one.
- Whether a person waits for the service's push after a commit or during a second commit.
- The smallest repair and what it would save.
