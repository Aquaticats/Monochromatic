# The linter reported a new page as matching no supported source files

Written by a round on 2026-11-30 that linted a page it had just written,
between 2026-11-30T17:56:26-05:00 and 2026-11-30T18:05:34-05:00
(`date --iso-8601=seconds`).
Unapproved and non-final.

## What was seen

A page was written into `doc/planning/` and linted:

```text
$ /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint doc/planning/<the new page>.md
monochromatic-lint: Lint input doc/planning/<the new page>.md matched no supported source files. Correct the path/pattern or use --no-error-on-unmatched-pattern.
$ echo $?
2
```

The same path with an absolute one answered the same way,
and the file was there:
`ls -l` printed its 62,900 bytes and `sed` read it.
`git check-ignore --verbose` named no rule and exited 1.

The next command added it to the index and the same path linted:

```text
$ git add --intent-to-add doc/planning/<the new page>.md
$ /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint doc/planning/<the new page>.md
{"message":"A line break belongs here, after a prose break-point character.","code":"markdown/semantic-line-breaks",...
```

## What was tried to find the cause

- A small untracked file in the same folder,
  with a short name:
  linted,
  exit 0.
- A copy of the same page under a short untracked name:
  linted,
  exit 0.
- A small untracked file carrying the page's long name:
  linted,
  exit 0.
- A one-page untracked folder of the same shape as the page's evidence folder:
  linted,
  exit 0.

So neither the name,
nor the size,
nor being untracked is enough on its own,
and the cause was not found.
What is known is that the message names the path rather than the index,
which sends a reader after a wrong path or a wrong glob,
and that the tool does read a file it holds no index entry for.

## What a round should do

- Read the exit status and the message:
  a run that prints `matched no supported source files` has linted nothing,
  and its status is 2,
  not 0,
  so a bare `lint && echo ok` does not pass by accident.
- When a new file meets it,
  run `git add --intent-to-add <path>` and lint the same path again,
  which is what worked here,
  or lint again after the first commit.
- Do not conclude that the file is clean from an invocation that named it and exited 2.

## What this record does not claim

It does not name the trigger.
The two failing invocations were the first ones after the file was written,
and no other file reproduced it,
so a reader with the same symptom has this workaround and no cause.
