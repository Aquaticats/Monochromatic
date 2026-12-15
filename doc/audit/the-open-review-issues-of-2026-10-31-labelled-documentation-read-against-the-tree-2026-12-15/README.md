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
