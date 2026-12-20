# Handover: a bash prompt to replace Starship

State on 2026-12-20T09:58:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## A run still going

Pi unit `pi-prototype-repaint-of-a-prompts-first-line-under-readline-1`,
with its run folder under `~/temp/agent/pi-runs/`,
prototypes the repaint of a prompt's first line under plain readline in a throwaway
and writes what it showed to
`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md`.
When it ends,
read `summary.json` in its run folder and what it committed.

## The Flyline vet is in

[The vet report](../audit/tech-a-line-editor-for-bash-that-lets-the-segmen-vet-2026-12-20.md) took Flyline out at one hard constraint:
its right-aligned prompt part is cut or wrapped by character when it does not fit,
never moved as a whole.
On independent segments it passed with caveats the report lists.
Whether that constraint binds the line editor,
or the prompt as a whole,
is the owner's to say.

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
