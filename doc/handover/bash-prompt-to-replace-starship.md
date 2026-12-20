# Handover: a bash prompt to replace Starship

State on 2026-12-20T08:58:00-05:00.
Background and evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## Waiting on the owner

- Which requirement gives way,
  or that this repository builds its own prompt:
  asked in the conversation of 2026-12-20 and not yet answered.
- Who runs the broad search for candidates that the `choosing-technology` skill asks for.

## A run still going

- Pi unit `pi-record-starship-blank-git-status-1` writes the troubleshooting record
  for Starship showing no Git status and no warning when its scan passes `command_timeout`.
  Its run folder is `~/temp/agent/pi-runs/record-starship-blank-git-status-1`.
- When it ends:
  read `summary.json` there,
  read what it committed with `git log`,
  and link the record from the planning record's bullet on the 0.52 s run.

## Not started

- No candidate was run.
  Running one waits for the execution gate of the `choosing-technology` skill.
- The repaint of a prompt's first line in plain bash is an untested idea.
