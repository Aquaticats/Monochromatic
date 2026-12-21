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

## Runs still going

Each Pi unit has its run folder under `~/temp/agent/pi-runs/`.

- The Windows job-object vet is scored,
  and its recommendation (`win-custody`) is suspended:
  only two of its seven weights name a source,
  and at the skill's default weights,
  valuing dependency surface or catalog fit at 3 or more puts `windows-sys` or `windows` first
  (the report's section "Status and lifecycle phase").
  The owner's preference decides;
  the session recommends `windows`,
  then `windows-sys`,
  then `win-custody`.
- `pi-score-the-screen-reading-finalists-3` scores `wezterm-term`,
  whose Windows part now passed,
  beside `alacritty_terminal` (76.6) and `vt100` (75.8),
  both standing after one rule for resize differences,
  and runs each unsourced weight from 1 to 5.
  When it ends,
  put the ranking or the controlling preference to the owner.
- The user unit `merge-and-release-file-enforcer-fixes` merges the watch fix
  (branch `fix/file-enforcer-core-rust-watch-renamed-folder-test`:
  a rename's rescan forgot every watch and re-armed a loop later,
  so a write closing in that gap was lost;
  the code before the no-op fix fails its deterministic test the same way),
  then releases the core as `0.1.3-alpha.12` and the CLI as `0.1.4-alpha.11`,
  then updates the CLI's lock;
  its log is `~/temp/agent/starship-prompt-cost-in-monochromatic-2026-12-20/keep/merge-and-release-file-enforcer.log`.
  When it ends,
  review and commit the `chromapm.lock.json` diff,
  install,
  and time the installed no-op write in the main checkout against a `file-enforcer --version` control;
  before,
  `0.1.4-alpha.10` took 2.207,
  1.680 and 1.803 s against a 0.002 s control.
  On 2026-12-21 it stopped before merging:
  with `main` merged in (only a version bump changed),
  `watch::tests::a_hand_edit_beside_a_source_change_in_one_round_is_still_reported` failed once,
  a test that passed on the same code before.
  `pi-fix-file-enforcer-watch-renamed-folder-test-2` resumes the watch fix's session to make it deterministic and fix it;
  when it lands,
  start `~/temp/agent/starship-prompt-cost-in-monochromatic-2026-12-20/merge-and-release-file-enforcer.sh` again in that unit.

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

- Ask the owner how to try async-prompt:
  release an alpha and install it the way `before-enter` is (recommended),
  build and copy it here,
  or wait.
  The question went out twice on 2026-12-21 and each wait ended after two hours unanswered.
  Installing it in the owner's shell start files stays the owner's step.
- Piece 5,
  the screen tests,
  waits for the owner's choice of screen-reading library after its scoring run.
- Pieces 3 and 4 on Windows wait for the owner's choice of job-object library
  (the owner chose that the worker holds its own job object:
  `doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`,
  "The worker holds its own job object on Windows").
  The question went out on 2026-12-21 with the one about trying async-prompt,
  and its wait ended after two hours unanswered.
- Piece 6,
  installing and the OdyTTY check,
  waits for the owner's answer on trying it.
