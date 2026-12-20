# Handover: a bash prompt to replace Starship

State on 2026-12-20T09:26:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## Runs still going

Each is a Pi unit with its run folder under `~/temp/agent/pi-runs/`.
When one ends,
read `summary.json` in its run folder and what it committed.

- `pi-vet-bash-line-editors-for-independent-prompt-segments-1` writes the vet report under `doc/audit/` and vets Flyline.
  It was started with three candidates and narrowed to this one.
- `pi-vet-ble-sh-for-independent-prompt-segments-1` vets ble.sh into
  `doc/audit/evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md`.
- `pi-vet-readline-kept-for-independent-prompt-segments-1` vets readline kept with a repaint of our own into
  `doc/audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md`.
- `pi-reproduction-repository-for-starship-dropped-git-status-1` makes the public reproduction repository
  for the record of Starship's dropped Git status and writes the outcome into that record.
  It posts nothing on `starship/starship`.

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
