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

The run went from 2026-12-15T16:36:40-05:00 to 2026-12-15T19:35:40-05:00.
Its own log names 581 closes,
84 as completed and 497 as not planned,
and no failure.
The eight of round 66 followed it.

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

## The repairs, as they stood at 2026-12-15T17:49:03-05:00

Text that misleads is repaired by rounds of Pi writers,
each owning whole packages or named documents,
on branches named `docs/repairs-of-misleading-text-round-NN`.
A round changes comments,
documentation and names of tests,
and no statement that runs.
The session reads each round's report and whole diff,
runs a check that compares every changed source file with its comments taken out,
and merges it.

- The packages nobody else held:
  all 29 rounds are merged,
  with 436 issues,
  419 of them closed.
- The packages other sessions had held
  (`package/music-player`,
  `package/ssg`,
  `package/upstream-fork` and a few more),
  from the owner's word of 2026-12-15 that those sessions are dead:
  all 17 rounds are merged,
  with 232 issues,
  229 of them closed.
- The repository-wide documents people act on
  (troubleshooting,
  decisions,
  runbooks,
  philosophy,
  agent pages and skills),
  304 issues:
  7 of 20 rounds are merged,
  with 108 issues,
  100 of them closed.
  The other rounds run.

### What stays open on purpose

- Their remedy is code,
  a test or a choice of behaviour.
  As of 2026-12-15T17:56:18-05:00,
  2994,
  3878,
  3881,
  3982,
  4743,
  5193,
  5284,
  5289 and 5401 are repaired and closed.
- In the hands of a round each:
  2081,
  2088,
  2313,
  2727,
  3027,
  3039,
  3628 and 3885.
- With the owner,
  in `doc/handover/questions-for-the-owner.md`:
  2249 and 5205.
- They name documents of several rounds,
  so the last of those rounds closes them:
  1930,
  2366,
  3608,
  3752,
  4052,
  4414,
  5914 and 5915.

### What a reader of these rounds should know

- In a record of a past moment (a decision,
  a diagnosis) the rounds kept the original words and added a dated note.
- The session changed back or reworded what a round had got wrong before or right after its merge:
  round 33 had called a rail line "chosen" that decision D34 of the music player rejects,
  round 36 had dated a dependency's move by the day of its note,
  round 48 had narrowed the rule against `CONTEXT.md` to the root folder,
  round 44 had dropped the `eval` risk of `gray-matter` together with its wrong cause,
  and round 54 had written reasons for an editor preference that no record gives.
- Beside their issues the rounds found that no plugin of `.claude-plugin/marketplace.json` could be installed,
  which is repaired,
  and that the dependency report of issues 3111 and 6926 cannot run,
  which a round of its own works on.

### The last set of rounds, planned at 2026-12-15T18:01:29-05:00

This page said before that 241 issues lie in `doc/planning`,
127 in `doc/audit`,
and 23 name no file.
The last two figures came from a fault of the sorting script:
it had taken the records of this reading for the document an issue is about.
Sorted again by the text of each issue:

- 29 issues are about live files
  (the music player's design pages and Android sources,
  workflows and a few packages).
  3 rounds hold them.
- 362 issues are about plans and audits.
  22 rounds hold them,
  and these rounds add dated notes and keep the original words.

By then 13 of the 20 rounds on repository-wide documents were merged.

### The issues that name documents of several rounds, settled at 2026-12-15T21:47:00-05:00

31 issues named documents that different rounds had in hand,
and none of those rounds could settle one whole.
One run read all of them against `main`:
29 were mended,
and two (5914 and 5915) ask for other wording in records of the past,
which keep their words.
It landed with `edf359424b`,
and each issue was closed with its commit.
With that the repair of what this reading found is over,
apart from what waits with translation repair.

### What waits with translation repair

At 2026-12-15T18:28:43-05:00,
15 of the 25 rounds of the last set were merged.
Three of them do not start.
Every document they hold is a plan of translation repair,
which the owner paused that day (`package-paused/README.md`,
"Currently paused").
Their issues stay open until it comes back:

- `#4899`,
  `#4901`,
  `#4903`,
  `#4904`,
  `#4906`,
  `#4908`,
  `#4909`,
  `#4910`,
  `#4911`,
  `#4913`,
  `#4915`,
  `#4916`,
  `#4917`,
  `#4918`,
  `#4919`,
  `#4920`,
  `#5698`.
- `#4921`,
  `#4922`,
  `#4923`,
  `#4924`,
  `#4925`,
  `#4926`,
  `#4927`,
  `#4928`,
  `#4929`,
  `#4930`,
  `#4931`,
  `#4932`,
  `#4933`,
  `#4934`,
  `#4935`,
  `#4936`,
  `#4937`.
- `#4938`,
  `#4939`,
  `#4940`,
  `#4941`,
  `#4942`,
  `#4943`,
  `#4944`,
  `#4945`,
  `#4946`,
  `#4947`,
  `#4948`,
  `#4949`,
  `#6228`,
  `#6229`,
  `#6230`,
  `#6231`.
