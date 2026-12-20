# Handover: a bash prompt to replace Starship

State on 2026-12-20T16:14:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## Runs still going

Each is a Pi unit with its run folder under `~/temp/agent/pi-runs/`.
When one ends,
read `summary.json` in its run folder and the case results of the file it committed,
and check that the images it built are removed.

- `pi-prototype-before-enter-beside-the-repaint-in-bash-1` runs the real `before-enter` hook and the bash writer together,
  and ends the writer at Enter through `PS0`.
  It writes `doc/planning/bash-prompt-to-replace-starship-evidence/before-enter-beside-the-repaint-in-bash-2026-12-20.md`.
- `pi-prototype-repaint-of-a-prompt-in-powershell-on-linux-3` is the author of the PowerShell on Linux record,
  resumed to find a route that paints every late result while nothing is typed.
- `pi-record-how-google-clouds-active-account-and-region-are-resolved-1` records how Google Cloud's active account and region are resolved,
  in `doc/planning/bash-prompt-to-replace-starship-evidence/how-google-clouds-active-account-and-region-are-resolved-2026-12-20.md`.
  Check that no value of the owner's configuration is in it.
- `pi-record-what-starship-prints-for-each-tool-version-and-from-what-1` records what Starship prints for each tool version and from what,
  in `doc/planning/bash-prompt-to-replace-starship-evidence/what-starship-prints-for-each-tool-version-and-from-what-2026-12-20.md`.


## The PowerShell prototypes are in

What each showed is in the planning record,
section `What each shell's prototype showed`:
Linux on `pwsh` 7.4.7 and again on 7.7.1,
Windows on 7.7.1 in a guest under `mvm`.

## The zsh and fish prototypes are in

Both shells draw their own prompt again,
and what each showed is in the planning record,
section `What each shell's prototype showed`.
Their runs' scratch folders hold only `keep/`,
and the fish run removed the image it built.

## The vets of reading Git status are in

[The vet report](../audit/tech-a-way-for-a-rust-program-to-read-the-status-vet-2026-12-20.md) holds `gix`,
and links the evidence files for `git2` and for running the `git` program.
Each stopped at source evidence;
none was run for it.

- `gix` stops a read through a flag the caller sets,
  and an interrupted read ends like a finished one unless the caller keeps that flag.
- `git2` cannot stop a read at all,
  and binds a C library under `GPL-2.0-only` with a linking exception.
- Running `git` gives every state the first version needs from one call,
  can be ended at any moment,
  and is judged finished by its exit status.

The owner chose running `git` on 2026-12-20.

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

- The design of `async-prompt` is being written in `doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`.
  Its bash section and its PowerShell on Linux section wait for the two runs.
  It then goes to a review at its gate and to the owner for acceptance;
  nothing is built before that.
- The owner chose to leave the commit that named two home folders as it is.

## Not started

- No design of the program exists yet,
  and nothing was run in OdyTTY.
