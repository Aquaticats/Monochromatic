# Handover: a bash prompt to replace Starship

State on 2026-12-20T10:15:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## A run still going

Each is a Pi unit with its run folder under `~/temp/agent/pi-runs/`.
When one ends,
read `summary.json` in its run folder and what it committed.

- `pi-prototype-before-enter-in-full-under-flyline-1` tests in a container whether `before-enter` can rewrite,
  warn,
  ask and refuse under Flyline,
  and writes what it showed to
  `doc/planning/bash-prompt-to-replace-starship-evidence/before-enter-in-full-under-flyline-2026-12-20.md`.

## The Flyline vet is in

[The vet report](../audit/tech-a-line-editor-for-bash-that-lets-the-segmen-vet-2026-12-20.md) holds Flyline as a serious alternative,
screened again after the owner's answers of 2026-12-20.
On independent segments it passes with caveats the report lists.
Moving or hiding a whole segment needs a change to Flyline,
which the owner accepts.
`before-enter` working in full is unconfirmed until refusing a line is shown to work there.

## The ble.sh vet is in

[Its evidence file](../audit/evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md) takes ble.sh out at screening.
It has prompt regions and no segments:
an update traces the whole `PS1` again and redraws the whole text area,
and its idle tasks run inside the shell,
where one can hold up another and the input.
A right prompt that does not fit is hidden whole.

## The readline vet is in

[Its evidence file](../audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md) finds no failure proven from source and none ruled out:
readline as shipped has no independent segments,
and the repaint of our own is untested.
A change of window size redraws the last prompt line alone;
other forced displays print the cached first line again.
The installed bash links the system readline,
not its bundled copy.

## The repaint prototype is in

[Its evidence file](../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md) answers yes for the plain case:
with rows reserved for it in `PS1`,
a process other than bash painted each segment when its result arrived,
typing went on,
and a whole segment moved to a second reserved row.
It went wrong,
and mended at the next prompt,
when the cursor left the prompt row (a wrapped input line,
a continuation prompt),
when readline added or dropped a row (a completion listing,
clear screen,
a forced display),
when a row was wider than the window,
and when a segment arrived after Enter.
It ran under `tmux` in a container,
not in OdyTTY.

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
