# The hand check of the dead-issue verdicts, and the closes of 2026-12-15

Written at 2026-12-15T15:03:37-05:00 by the Claude Code session the owner asked that day to cut the backlog.
It is unapproved and non-final:
the session did the check and wrote this,
and nobody has checked the session.
The owner's two answers that bound it are quoted in
[the decision record of the day](../decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md).

## What was checked

Reading rounds of 2026-12-15 marked two sets of open issues as dead.

- The 214:
  issues the review of 2026-10-31 did not file,
  with the verdict "no longer holds" in the twelve parts under
  [open-issues-outside-the-review-of-2026-10-31-read-against-the-tree-2026-12-15](open-issues-outside-the-review-of-2026-10-31-read-against-the-tree-2026-12-15/).
- The 112:
  issues of that review none of whose cited paths stands,
  classed `gone with the code` in
  [the sorted file](the-open-review-issues-of-2026-10-31-whose-cited-paths-are-all-gone-sorted-2026-12-15.md).

A script read every entry of those files and found exactly 214 and 112,
then drew twenty of each with Python's `random.Random('dead-issue-sample-2026-12-15').sample` over the sorted issue numbers.
A verdict counted as right when the finding's own text or state is absent from `origin/main`
and the entry's evidence sentence is true there;
that the cited commit exists was not enough.
Each claim was read with `git show`,
`git grep`,
`git ls-tree` and `git log` against `origin/main` at `b029a30ef9`,
and each sampled issue's body was read beside its entry.

## The 112: every verdict read holds

The twenty drawn were 1826,
5404,
5542,
5545,
5553,
5560,
5565,
5576,
5579,
5580,
5581,
5586,
5594,
5603,
5604,
5634,
5635,
5637,
5638 and 5641.
Nineteen of them cite one deletion,
commit `e7b5130459` of 2026-10-31,
which deleted the TypeScript `file-enforcer` (249 files);
98 of the 112 name that package,
so the draw tested one cluster nineteen times.
The session therefore checked the cluster's shared evidence once
(`doc/decision/file-enforcer-rust-rewrite.md` lists the OS package installer,
the staleness cache and its lock,
and the `exec` export among what stops existing),
and read by hand every entry outside the cluster:
1826,
1828,
1832,
1840,
1841,
2833,
3476,
3501,
3951,
4330,
5462,
5574,
5580 and 6187.

All 32 entries read hold.
One names a replacement file inexactly:
the entry for issue 2833 says `installed-catalog.unit.test.ts`,
and the file is `retirement-rule-over-installed-catalog.unit.test.ts`;
its closing comment carries the right name.
The 80 entries of the cluster that were not drawn rest on their round's reading.

## The 214: one of twenty wrong, and twenty that name a remainder

The twenty drawn were 85,
171,
444,
597,
672,
700,
1067,
1123,
1494,
1789,
1790,
6261,
6269,
6306,
6339,
6659,
6736,
6737,
6805 and 6919.
Nineteen are right.
Issue 444's verdict is wrong as a ground for closing:
it says the provider's hang ended,
and says in the same entry that the issue's other half,
a dispatch line and a default deadline for `pi --print`,
"was not checked here".
The issue calls that half "the part worth fixing".

Because the one wrong verdict said so itself,
the session then read the verdict text of all 214.
Twenty say in their own words that something remains,
and stay open:

- 272:
  "the hardening comment's peer-identity check on the control socket is still absent".
- 444:
  half the issue was not checked.
- 574:
  "enabling it in the repository config is the remaining step".
- 1801:
  "the report and transitive policy the issue keeps open are not built".
- 6339:
  the fix is on `main`,
  and the project's own condition for closing it is a release seen to behave so.
- 6370:
  "the first real batch through the package is the session's step".
- 6648:
  "the live-service reproduction remains undone".
- 6718:
  "the full count was not rerun".
- 6719:
  "The four `PI_TELEMETRY` lines the issue also called inert still stand".
- 6889:
  "The issue stays open only because its first done condition ... is not documented".
- 6923:
  two commits bound the reading,
  and the entry does not say the cost the issue measured is gone.
- 6924:
  "The external Claude Code 2-hour script limit itself remains".
- 6326,
  6376,
  6380,
  6420,
  6435,
  6439,
  6474 and 6650:
  the work is merged,
  and each entry says the owner's sign-off remains open or that the issue was left for the owner to close.

The other 194 name no remainder.
Nineteen of them were in the draw and are right;
the other 175 rest on their round's evidence,
which the session read for consistency and did not check against the tree.
Nineteen right of nineteen still allows about one wrong in seven.

## What was closed

The owner's answer covers the 112 and the 194.
Each close carries one comment that quotes its entry's evidence and names its record,
and ends "Closed on the owner's word for the whole set after a hand-checked sample;
reopen it if this reading is wrong."
The 112 close as not planned.
Of the 194,
fifteen close as not planned because their subject was retired and what they asked was never done
(85,
91,
149,
239,
447,
579,
672,
698,
699,
700,
707,
1078,
1575,
1576 and 1786),
and 179 as completed.
The session set those reasons from its own reading of the 194 verdicts.

An issue that was no longer open,
or that had changed since the export written at 2026-12-15T10:35:33-05:00,
is skipped and listed.
The run ended at 2026-12-15T16:36:52-05:00:
all 306 were closed and none was skipped.
One close carried the wrong reason at first and was set right by the same run.
