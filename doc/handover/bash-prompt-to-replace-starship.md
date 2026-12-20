# Handover: a bash prompt to replace Starship

State on 2026-12-20T11:01:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## Runs still going

Each is a Pi unit with its run folder under `~/temp/agent/pi-runs/`,
vetting one way for a Rust program to read the status of a Git working tree,
through targeted source evidence and no further.
When one ends,
read `summary.json` in its run folder and what it committed.

- `pi-vet-gix-for-reading-git-status-in-a-prompt-1` writes the vet report under `doc/audit/` and vets `gix`.
- `pi-vet-git2-for-reading-git-status-in-a-prompt-1` vets `git2` into `doc/audit/evidence-on-git2-for-reading-git-status-in-a-prompt-2026-12-20.md`.
- `pi-vet-running-git-for-reading-git-status-in-a-prompt-1` vets running the `git` program into `doc/audit/evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md`.

## The Flyline vet is in

[The vet report](../audit/tech-a-line-editor-for-bash-that-lets-the-segmen-vet-2026-12-20.md) holds Flyline as a serious alternative that is not confirmed at its hard gates:
as shipped it fails `before-enter` in full,
and moving a whole segment needs a change to it.
The owner has since chosen readline kept,
so nothing more is owed on Flyline.

## The ble.sh vet is in

[Its evidence file](../audit/evidence-on-ble-sh-as-a-bash-line-editor-for-independent-prompt-segments-2026-12-20.md) takes ble.sh out at screening.
It has prompt regions and no segments:
an update traces the whole `PS1` again and redraws the whole text area,
and its idle tasks run inside the shell,
where one can hold up another and the input.
A right prompt that does not fit is hidden whole.

## The readline vet is in

[Its evidence file](../audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md) passes the candidate at its hard-constraint gate with limits,
on the strength of the repaint prototype.
It names what that prototype did not show:
a declared layout,
`before-enter` running beside the repaint,
and OdyTTY.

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

## The before-enter test under Flyline is in

[Its evidence file](../planning/bash-prompt-to-replace-starship-evidence/before-enter-in-full-under-flyline-2026-12-20.md) finds that `before-enter` works in part under Flyline `v1.11.0` as shipped.
Rewriting,
warning and asking gave the same commands,
files and history as under readline.
Refusing a line was only approximated,
the answer that keeps a line for editing ran it,
and Ctrl+C while a check ran left the shell unusable.
A small change to Flyline made refusing and editing work;
the screen differences and the Ctrl+C fault stayed.
It ran under `tmux` in a container,
not in OdyTTY.

## Next

- The owner chose every segment offered,
  asked for fish,
  zsh and PowerShell beside bash,
  and chose regular expressions for transforming a value;
  the planning record holds each.
- With the three vets read,
  put the way of reading Git to the owner,
  then the rest of the planning record's section `What is still to choose`,
  one question each.
- Ask the owner whether PowerShell means Linux alone or Windows too.

## Not started

- No design of the program exists yet,
  and nothing was run in OdyTTY.
