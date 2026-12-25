# A Pants command that would run nothing is refused

**Written by Claude**,
session "CI setup coverage and rule enforcement",
from the owner's answers of 2026-12-24.

## What was decided

The owner was asked what should happen when someone starts a `run_shell_command` target with `export-codegen`,
which runs nothing and exits 0,
and chose:

> Refuse and name the command (Recommended)

A small program of ours is found before the locked Pants.
It ends such a command with an error that names the right command,
and hands every other command to Pants unchanged.
The question said that it gets a folder of its own,
so that the order of the search path stays as it is for every other tool,
and that it stands in front of Pants on this computer and in CI.

The owner was also asked whether `AGENTS.md` may carry the rule `RSC`,
with its full text,
and chose:

> Add it (Recommended)

Later the same day,
with the program built,
the owner was asked whether it should also cover `system_binary` targets such as `//:node`,
which `export-codegen` skips in the same way,
and chose:

> Cover both (Recommended)

The rule `RSC` then said something that is no longer true
("still exits 0").
Asked whether to change it when the program lands,
with the new text in full,
the owner chose:

> Replace the text (Recommended)

## Why

- A false success looks like a passed check.
  On 2026-12-24 `//package/monorepo-task/core-exec:lint.oxlint` was taken for clean this way while two findings stood.
- Pants 2.34.0 has no option for it,
  and a plugin cannot replace a goal Pants already has.

## What was not chosen

- **Run it the right way.**
  `pants run` takes one target,
  so a command that names several could only be refused anyway.
- **Leave Pants as it is.**
  The rule alone was thought too easy to forget.

The measurements and the ways that do not work are in
[the record of the trial](../audit/pants-command-that-runs-nothing-four-ways-tried-on-2026-12-24.md).

## State

The program is `package/monorepo-task/core-exec/src/pants-command-goal-guard.ts`,
and `AGENTS.md` carries the rule in its new text.
A shell or agent session that was open before the program landed does not find it:
its search path already names the locked tools,
and the new folder is appended behind them.
A new login does.
