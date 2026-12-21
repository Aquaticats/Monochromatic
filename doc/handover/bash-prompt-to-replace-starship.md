# Handover: a bash prompt to replace Starship

State on 2026-12-20T19:13:00-05:00.
Background,
the owner's requirements and the evidence:
[the planning record](../planning/bash-prompt-to-replace-starship.md).

## The design is accepted

The owner accepted the design on 2026-12-20.
Its section `How it is built` lists the pieces in order.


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

## State on 2026-12-21

Merged into `main`:
every piece of the design's section "How it is built" up to the hooks on Linux:
the package,
the state files,
the text made safe for each shell,
the configuration,
the segments,
the layout,
the worker with every slow segment,
`render`,
the painting of late results,
`init` and the hooks for bash,
zsh,
fish and PowerShell on Linux,
and the package README.
The PowerShell hook tests run PowerShell 7.7.1,
which `chromapm` installs into the checkout;
the test that loads `before-enter` beside the PowerShell hook is ignored until `before-enter` has a PowerShell hook
(`package/async-prompt/cli/tests/pwsh_hook.rs`).

The owner answered on 2026-12-21
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
sections "How the owner tries async-prompt, and the two libraries it builds on"
and "Where async-prompt keeps its files on Windows, and what a slow segment shows"):
an alpha release installed as `before-enter` is,
`windows` for the job object,
`alacritty_terminal` for the screen tests,
the Windows folders with a set XDG variable winning,
and no give-up limit for a slow segment.
The design record says the same.
[Issue 7146](https://github.com/Aquaticats/Monochromatic/issues/7146) asks every other tool to use the Windows folders.

Pi runs going,
each a writer started 2026-12-21 with its run folder under `~/temp/agent/pi-runs/`:

- `pi-wire-async-prompt-into-the-release-like-before-enter-1`:
  branch `ci/async-prompt-release-like-before-enter`,
  worktree `.claude/worktrees/wire-async-prompt-into-the-release-like-before-enter-1`.
- `pi-async-prompt-screen-tests-in-bash-with-alacritty-terminal-1`:
  branch `test/async-prompt-cli-screen-tests-in-bash`,
  worktree `.claude/worktrees/async-prompt-screen-tests-in-bash-with-alacritty-terminal-1`.
- `pi-async-prompt-keeps-its-files-in-the-windows-folders-on-windows-1`:
  branch `feat/async-prompt-cli-windows-folders`,
  worktree `.claude/worktrees/async-prompt-keeps-its-files-in-the-windows-folders-on-windows-1`.
- `pi-async-prompt-worker-holds-its-own-job-object-on-windows-1`:
  branch `feat/async-prompt-cli-windows-job-object`,
  worktree `.claude/worktrees/async-prompt-worker-holds-its-own-job-object-on-windows-1`.
- `pi-adopt-windows-for-async-prompts-job-object-1`:
  writes in the main checkout.
- `pi-adopt-alacritty-terminal-for-async-prompts-screen-tests-1`:
  writes in the main checkout.

## Incomplete Git worktree

The [test service investigation][holders] identified open test logs in issue 7135.
The merged worktrees were removed normally after the verified test services retired.
Keep system services running.

[holders]: ../../package/git-policy/cli/doc/why-git-test-services-held-merged-zfs-worktrees-2026-12-20.md

- `async-prompt-cli-layout`:
  the add failed twice because the clone's copied index could not be read (`TooLarge`,
  issue 7134),
  and the slot holds a copy of the main checkout as it stood,
  including an older copy of another session's draft,
  so it is kept rather than removed with `--force`.
  Its branch `feat/async-prompt-cli-layout` has no commit of its own.

## Next

- When the release wiring lands:
  merge it,
  release `monochromatic-async-prompt` as an alpha,
  add `cargo:monochromatic-async-prompt` to the machine-global `chromapm` plan,
  shaped like `cargo:monochromatic-before-enter`,
  install it,
  and run `async-prompt --version` from `~/.local/bin`.
  The owner adds the `init` line to their own shell start file,
  then checks it by hand in OdyTTY (piece 6).
- When the bash screen tests land:
  merge them,
  then one run each for zsh,
  fish and PowerShell on Linux on the same harness.
- When the Windows folders and the job object land:
  merge them,
  then the PowerShell hook on Windows (piece 4) and its screen tests in a Windows guest.
  How the program reaches `PATH` on Windows is still undecided (the design's section "Not decided").
- When the two adoption records land:
  read them against their vet reports.
