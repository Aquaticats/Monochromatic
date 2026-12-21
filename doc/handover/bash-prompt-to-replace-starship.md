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

Each is a Pi unit with its run folder under `~/temp/agent/pi-runs/`.

- `pi-validate-vt100-for-reading-a-shells-screen-in-tests-1`,
  `pi-validate-wezterm-term-for-reading-a-shells-screen-in-tests-1` and `pi-validate-alacritty-terminal-for-reading-a-shells-screen-in-tests-1` validate the three finalists for reading a shell's screen in tests,
  one each;
  no program the tests drive emits the sequences `vt100` lacks
  (`doc/audit/which-shells-and-line-editors-emit-csi-s-csi-u-csi-a-or-csi-e-2026-12-20.md`).
  When all three end:
  score them with frozen criteria and sensitivity as the `choosing-technology` skill says,
  then put the ranking to the owner.
- `pi-file-enforcer-no-op-write-answers-fast-1` in `.claude/worktrees/file-enforcer-a-no-op-write-answers-fast`
  finds why `file-enforcer write --outputs local` waited 23.2 s on its server's socket with nothing to write,
  and fixes it in `file-enforcer`.
  That wait is what made the CPU watcher end the session-start hook;
  the hook now claims its own deadline
  (`package/claude-code-plugin/session-start-housekeeping/README.md`,
  "The CPU watcher's claim"),
  so the run only makes the hook's warning about stale local files rarer.

Merged into `main`:
the package,
the state files,
the text made safe for each shell
(bash text reaches `PS1` through a variable),
the configuration (`libc` locked at 0.2.191,
the owner's choice over waiting),
the segments known at once,
the Google Cloud account and region
(its test helpers live in `tests/google_cloud_fixtures/`,
apart from the fast piece's `tests/common/`),
and the layout.
Step 2 of the build order is done.

## Worktrees the Git wrapper could not remove

- `async-prompt-cli-the-package-and-its-version`,
  `async-prompt-cli-tool-versions-from-entries`,
  `async-prompt-cli-reading-git-status`,
  `async-prompt-cli-tool-versions-of-c-gradle-terraform-and-package`,
  `async-prompt-cli-tool-versions-of-rust-python-and-java`,
  `async-prompt-cli-the-worker-on-linux`,
  `async-prompt-cli-the-worker-runs-code-backed-tool-versions` and `async-prompt-cli-render-draws-the-prompt`:
  their branches are merged;
  system services' mount namespaces hold their clones mounted
  (issue 7135;
  `systemd-userdbd` held the last four through 15 tries a minute apart on 2026-12-21,
  as the issue's comment records).
  Every async-prompt worktree made since about 2026-12-21T00:40Z has stayed held,
  so expect the same of the next until the issue is fixed.
- `async-prompt-cli-layout`:
  the add failed twice because the clone's copied index could not be read (`TooLarge`,
  issue 7134),
  and the slot holds a copy of the main checkout as it stood,
  including an older copy of another session's draft,
  so it is kept rather than removed with `--force`.
  Its branch `feat/async-prompt-cli-layout` has no commit of its own.

## Next

- Piece 3 of the design's section `How it is built`,
  the worker,
  is merged on Linux:
  `async-prompt start` starts the worker as a process-group leader holding the shell's pipe (`--liveness-fd`),
  and the worker runs `git-status`,
  `gcloud`,
  every switched-on tool entry and the seven code-backed tool versions at once,
  writes each result as it arrives,
  and ends its group when the pipe closes.
  The code-backed parts added `quick-xml` (locked at 0.42.0,
  Starship 1.28.0's own pin),
  `rust-ini`,
  `semver`,
  `versions` and `yaml-rust2`,
  the crates Starship 1.28.0 reads those files with.
- `async-prompt render` and the worker's painting of late results in bash and PowerShell on Linux are merged,
  with the look the owner chose:
  Starship's no-nerd-font preset,
  old values dimmed.
- Piece 4 on Linux:
  `pi-build-async-prompt-init-bash-1` builds `async-prompt init <shell>` and the bash hook in `.claude/worktrees/async-prompt-cli-init-and-the-bash-hook`,
  with a placeholder file each for zsh,
  fish and `pwsh`;
  when it lands,
  start one run each to fill those three.
  The owner's own shell startup files change only when the owner asks.
- Before piece 3 on Windows:
  choose who makes the job object,
  the PowerShell hook or the program through a Windows library.
  The vet (`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`) has seven finalists:
  the PowerShell hook,
  `windows-sys`,
  `windows`,
  `win32job`,
  `process-wrap`,
  `command-group` and `processkit`.
  `pi-discover-ways-to-make-the-windows-job-object-1` completes its discovery,
  as the owner chose a Pi run for it.
  One validation per finalist runs now,
  each in its own local Windows guest,
  as the owner chose on 2026-12-21 ("Use Win vm locally anyway"):
  the units `pi-validate-windows-job-object-<finalist>-1`,
  each writing `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/<finalist>.md`.
  A finalist the discovery run adds gets its own validation.
  Then score them and put the choice to the owner.
- When the three finalist validations end:
  score them and put the choice of library to the owner.
