# Handover: a bash prompt to replace Starship

State on 2026-12-20T09:08:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## Runs still going

- Pi unit `pi-record-starship-blank-git-status-1` writes the troubleshooting record
  for Starship showing no Git status and no warning when its scan passes `command_timeout`.
  Its run folder is `~/temp/agent/pi-runs/record-starship-blank-git-status-1`.
  When it ends:
  read `summary.json` there,
  read what it committed with `git log`,
  and link the record from the planning record's bullet on the 0.52 s run.
- Pi unit `pi-vet-bash-line-editors-for-independent-prompt-segments-1` writes the vet report
  on Flyline,
  ble.sh and readline kept with a repaint of our own,
  through targeted source evidence and no further.
  Its run folder is `~/temp/agent/pi-runs/vet-bash-line-editors-for-independent-prompt-segments-1`.
  When it ends:
  read `summary.json` there and the report it committed under `doc/audit/`.

## Next

- With the vet report read,
  put the design's dependencies to the owner,
  one question each:
  the line editor,
  what computes each segment,
  and the language of our own parts.
- Ask the owner whether `before-enter` must keep working under a line editor that replaces readline.

## Not started

- No candidate was run.
  Running one waits for the execution gate of the `choosing-technology` skill.
- The repaint of a prompt's first line under plain readline is an untested idea.
