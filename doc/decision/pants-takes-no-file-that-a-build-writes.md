# Pants takes no file that a build writes

## Status

Accepted by the owner on 2026-12-31.
Asked how to keep Pants from ending a command when one task's build replaces a file another task reads,
the owner chose "Built files out of the inputs" over running named tasks one after another,
starting again after the error,
and leaving it.
The option's text was:
"No task gives Pants a file that a build writes;
each takes it from the build step instead."

## Decision

No `files` list of a committed `BUILD` file holds a file that a build step writes.
A task that runs in the checkout reads the built file there,
after the step that builds it.
A task that runs in a sandbox takes the built file from a step that builds it and hands it over as its output.

## Why

Pants reads its listed files while build steps run.
When a build replaces or removes one of them,
the command can end before the task starts,
with one of the messages in
[the record of this fault](../troubleshooting/pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md).
A file that Pants never reads cannot change under it,
whichever command or session runs the build.

## What it costs

A cached answer can no longer depend on the bytes of a built file.
So Pants keeps the answer of a task that reads one only when the task builds it first.

A type check builds nothing
([the owner's answer of 2026-12-07](owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md)),
and Oxlint reads types the same way.
Their tasks have `cache_scope="session"` where the package imports a built file:
Pants answers them anew in every run.
On four packages without a change since the run before,
a type check took 2 to 6 seconds and Oxlint 6 to 10
(2026-12-31,
on the owner's busy computer).
That is **Written by Claude**,
and the owner has not accepted or rejected it.

## What was not chosen

- One Pants command for each named task:
  a small change,
  and it leaves out the aggregate tasks of the repository root and two sessions in one checkout.
- Starting the same command again after the error:
  the second start can meet it too.
- No change.
