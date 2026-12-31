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

A cached answer no longer depends on the bytes of built files.
It depends on the sources they are made from,
so a task must name those sources and run the build before it reads the result.

## What was not chosen

- One Pants command for each named task:
  a small change,
  and it leaves out the aggregate tasks of the repository root and two sessions in one checkout.
- Starting the same command again after the error:
  the second start can meet it too.
- No change.
