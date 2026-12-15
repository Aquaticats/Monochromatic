# The open review issues of 2026-10-31 labelled `documentation`, read against the tree on 2026-12-15

This folder holds what the rounds of one reading pass wrote,
one file per round.
It is unapproved and non-final:
a Pi run on the project's writer wrote each file,
and nobody has checked the verdicts.
The Claude Code session that started the rounds wrote this page.

## Why the pass ran

The review of the whole repository on 2026-10-31 left 3,615 open issues whose cited paths all still stand,
1,976 of them labelled `documentation`.
A sample of twenty read on 2026-12-15 found five that no longer hold
([the sample](../the-open-review-issues-of-2026-10-31-a-sample-of-twenty-labelled-documentation-read-against-the-tree-2026-12-15.md)).
Asked whether rounds should read the rest,
the owner chose "Documentation only (Recommended)",
and asked what becomes of the issues that still hold,
"Close what loses nothing (Recommended)".
Both answers are quoted whole in
[the decision record of the day](../../decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md).

## How a round read

The 1,956 issues the sample had not read were cut,
in order of their numbers,
into 98 rounds of twenty,
the last of sixteen.
Each round got its issues' titles and bodies in one file,
taken from an export of every open issue written at 2026-12-15T10:35:33-05:00,
and asked GitHub only for the comments of an issue that had any.
It read the code or document each issue names at `origin/main` and wrote one entry per issue:

- the verdict,
  one of `holds`,
  `no longer holds` and `cannot tell`,
  with the path and line or the commit behind it;
- whether a real run met the state,
  `met by a run` or `a reader's observation`,
  by the issue's own evidence;
- what is lost while it stays,
  one of `work`,
  `a wrong result`,
  `time` and `nothing a user meets`,
  with one sentence of reason.

The owner's rule closes an issue that holds,
that no run met,
and that loses nothing a user meets.
The class is each round's judgement.

## What the session changed in the files

Each file is the round's own,
copied from its scratch folder,
with these changes:

- a path under a home folder is replaced by `<a path under the home folder>`,
  and the checkout's own path by `<checkout>`,
  because the repository holds no home folder path;
- an identifier of the 8-4-4-4-12 shape is replaced by words that say so;
- line breaks the linter reports are mended,
  by its own `--fix` and by joining the two lines at each break it says stands at no boundary;
- a bare URL is wrapped in angle brackets.

No verdict,
evidence or class was changed.

## What the pass found, with 97 of the 98 rounds here at 2026-12-15T16:14:11-05:00

Round 66 still runs.
The 97 files hold 1,936 entries,
counted by the session's script from each entry's own class lines:

- 908 hold,
  met by no run,
  and cost a reader a wrong result.
- 497 hold,
  met by no run,
  and lose nothing a user meets.
- 427 hold,
  met by no run,
  and cost a reader time.
- 84 no longer hold.
- 17 hold and were met by a run.
- 2 could not be told,
  and 1 that no run met could cost work.

The session checked these of the 84 by hand against the tree,
by the text each entry quotes:
2143,
2274,
2468,
2965,
3492,
3694,
3716,
4734,
5023,
5301,
5478 and 5506.
Every verdict was right,
and every commit the 84 cite is on `main`.

## What is closed from it

The user unit `close-the-issues-of-the-documentation-pass` closes 581 issues,
one every sixteen seconds,
once the earlier close run has ended:

- the 84 that no longer hold,
  as completed,
  each comment quoting its evidence;
- the 497 that hold and lose nothing,
  as not planned,
  by the owner's rule.

This page first meant the 84 to go back to the owner as a set.
The owner then asked to be brought only what really needs them,
so the session closes them on the hand check,
and each comment says to reopen the issue if its reading is wrong.

## Round 66, landed last

Round 66 ended at 2026-12-15T16:38:22-05:00 and its file is here,
so all 98 rounds are,
with 1956 entries:

- 918 hold,
  met by no run,
  and cost a reader a wrong result.
- 502 hold,
  met by no run,
  and lose nothing a user meets.
- 429 hold,
  met by no run,
  and cost a reader time.
- 87 no longer hold.
- 17 hold and were met by a run.
- 2 could not be told,
  and 1 that no run met could cost work.

The session checked the round's three verdicts of `no longer holds` by hand,
4702,
4704 and 4706,
and all three are right.
Those three and the five that hold and lose nothing close after the 581,
by a second run of the same script.

## The repairs, as they stood at 2026-12-15T17:19:57-05:00

Text that misleads is repaired by rounds of Pi writers,
each owning whole packages,
on branches named `docs/repairs-of-misleading-text-round-NN`.
A round changes comments,
documentation and names of tests,
and no statement that runs.
The session reads each round's report and whole diff,
runs a check that compares every changed source file with its comments taken out,
and merges it.

The 29 rounds were given 436 issues of 138 packages:
301 that cost a reader a wrong result and 135 that cost time in the same packages.

- Eighteen rounds are merged.
  They held 272 issues and 263 of them are closed.
- Nine stay open because their remedy changes code and not text:
  2081,
  2088,
  2727,
  2994,
  3628,
  3878,
  3881,
  3885 and 5401.
- Eleven rounds run,
  with the other 164 issues.

What the rounds found beside their issues and the session repaired:
all nine plugins of `.claude-plugin/marketplace.json` named a folder renamed on 2026-07-15,
so none could be installed,
and a test of `package/config/tofu` had failed since the locks of 2026-11-16.

### What no round holds yet

630 more issues cost a reader a wrong result:

- about 425 lie in `doc/`:
  157 in `doc/planning`,
  100 in `doc/audit`,
  99 in `doc/troubleshooting`,
  65 in `doc/decision`
  and a few in its other folders;
- 131 lie in `package/music-player`,
  which another session works in;
- the rest are a few each in `package/ssg`,
  `package/upstream-fork`,
  the skills and root files.

The troubleshooting,
decision,
runbook and skill files come next,
because people and agents act on them today.
Plans and audits record a past moment,
so there a moved name gets a dated note in place and the text stays.
