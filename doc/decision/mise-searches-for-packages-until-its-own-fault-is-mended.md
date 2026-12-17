# `mise` searches for packages until its own fault is mended

The owner chose on 2026-12-16,
recorded 2026-12-16T20:54:49-05:00:
"Now,
warning visible (Recommended)".

## What is decided

The root `mise.toml` lists no `config_roots`.
`mise` searches three levels deep for packages and leaves out the folders that `task.monorepo_exclude_dirs` names.
Agents and people both see the line that `mise` then prints on every call:
`mise WARN deprecated [monorepo_auto_discovery]: Automatic monorepo discovery is deprecated.`

## Why

With the list,
`mise` 2026.12.8 resolves every package folder again for every package.
A small `mise run` cost 7 to 9 seconds of processor time,
and without the list 2.1 to 2.5 seconds,
with the same tasks.
The measurements are in [the planning page](../planning/mise-run-processor-time.md).

## What was not chosen

- The same change with `MISE_LOG_LEVEL=error` for agents:
  it hides every other warning of `mise` from them too.
- Waiting for a `mise` that does not have the fault:
  the cost stays until then,
  and no date is known.

## When this ends

Once a released `mise` no longer resolves every folder for every package,
the list `config_roots = ["package/*/*"]` comes back and the warning goes.
Whether the fault is reported to `mise` is a question of its own for the owner.
