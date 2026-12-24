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
sections "How the owner tries async-prompt,
and the two libraries it builds on"
and "Where async-prompt keeps its files on Windows,
and what a slow segment shows"):
an alpha release installed as `before-enter` is,
`windows` for the job object,
`alacritty_terminal` for the screen tests,
the Windows folders with a set XDG variable winning,
and no give-up limit for a slow segment.
The design record says the same.
[Issue 7146](https://github.com/Aquaticats/Monochromatic/issues/7146) asks every other tool to use the Windows folders.

Landed on 2026-12-21:
the adoption records of `alacritty_terminal` and `windows` (`package/async-prompt/cli/doc/`),
the release wiring,
the Windows folders for configuration and state,
the worker's job object on Windows
(the crate builds for Windows;
a guest test ended a child and a grandchild both ways),
screen tests on `alacritty_terminal` for bash,
zsh,
fish and PowerShell on Linux that wait for the whole frame they assert,
fixtures whose `PATH` holds no installed `async-prompt`,
and the fixes those tests and the owner's first use found:
bash and PowerShell reserved one row too many,
fish and PowerShell hid `start`'s notices,
zsh lost a result that arrived during a `before-enter` question,
the first prompt in a folder cut its character row,
and git status printed its raw counts instead of Starship's marks.
The shell names read `ba`,
`z`,
`fi` and `pw`,
and the clock and durations have no `at ` or `took `
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section "What the prompt says for each shell,
the clock and durations,
and how the masked account reads").
`release.wait` refuses a run that is not a release run.
`before-enter` templates gained `${len:name}` (commit `1cca181e23f`).

`0.1.0-alpha.6` is installed the way `before-enter` is
(`cargo:monochromatic-async-prompt` in the machine-global `chromapm` plan),
with every fix above and the `b*(xN)m` mask;
in a real interactive bash with a throwaway home its account showed as `b*(x21)m` for a 23-character address.
`before-enter` `0.1.0-alpha.11` is installed with `${len:name}`.
A publish run refuses a commit whose crate changed after the version bump
(`package/crate-release/cli/README.md`,
the paragraph on paths the release depends on),
so async-prompt merges wait until a publish run has checked out its commit.

The masked account reads `b*(xN)m` through the template token `${len:name}`,
in async-prompt and `before-enter` alike
(owner answers,
section "How the configuration writes the count in the masked account";
research in `doc/planning/a-regex-replacement-that-writes-a-match-length-for-the-account-mask.md`).
The Windows worker and the PowerShell hook on Windows are merged
(8 screen tests through a pseudo console passed in a Windows guest):
on Windows `start` is the worker,
writes `result` per fresh result,
and ends when its standard input closes.

Pi runs going,
each a writer started 2026-12-21 with its run folder under `~/temp/agent/pi-runs/`:

- `pi-troubleshooting-doc-odytty-erase-in-line-at-a-full-width-row-1`:
  the troubleshooting doc on OdyTTY's erase at the last column.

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

- `0.1.0-alpha.11` is installed (2026-12-23),
  with every accepted finding of the `0.1.0-alpha.8` review fixed
  ([record](../planning/resolving-the-review-of-async-prompt-0.1.0-alpha.8.md)).
  The owner used `0.1.0-alpha.10` in OdyTTY on 2026-12-23 and answered "Looks right".
- A second outside review,
  of `0.1.0-alpha.11` at commit `071f3567769`,
  was read on 2026-12-23;
  its file is outside this repository,
  and nothing it proposes is accepted or built yet.
  Checked here on the released program:
  - In bash each late segment waits half a second when the kernel does not name bash's wait `do_select`.
    This machine answers `do_select` (kernel 7.3.9,
    bash 5.3.20),
    and the last segment landed 58 to 120 ms after Enter over six prompts.
    With `ASYNC_PROMPT_TEST_WCHAN_READING=poll_schedule_timeout.constprop.0`,
    the name the reviewer's kernel gave,
    it landed after 1541 to 1575 ms.
    The test for that fallback asserts that the segment arrives,
    not when.
  - A tool version stays,
    dimmed,
    at later prompts after its file is deleted:
    seen here in bash with `package.json`.

  Read in the code and not run here:
  - bash looks at the terminal,
    then renders,
    then writes,
    so an empty Enter in between can still cost a prompt row
    (the fault of [issue 7186](https://github.com/Aquaticats/Monochromatic/issues/7186),
    which is closed).
  - The PowerShell hook on Linux replaces a profile's own `PSConsoleHostReadLine`.
  - fish writes to the worker's named pipe,
    which blocks when the worker was killed.
  - The worker removes its results once all have arrived,
    so a later redraw in zsh or fish shows them dimmed.
- From `0.1.0-alpha.11` releases carry Windows `.zip` archives that a person places by hand
  ([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section "How async-prompt reaches Windows,
  and the check by hand").
  The published x86-64 program passed the interactive PowerShell tests in a Windows guest.
  The package's tests passed once on GitHub's ARM64 Windows runner on 2026-12-23,
  on a temporary branch;
  no release job runs them.
  Windows needs PowerShell 7;
  the owner declined support for Windows PowerShell 5.1.
- No routine check runs the package's tests on Windows;
  only its lint compiles them there.
  Run them natively in an `mvm` Windows guest before relying on a Windows change:
  [what a bare guest needs](../troubleshooting/rust-tests-on-a-bare-windows-guest-need-dlltool-and-the-visual-cpp-runtime.md).
- The PowerShell tests wait about ten seconds for a first prompt and fail when the run is starved of CPU
  (2026-12-23:
  capped at eight of thirty CPUs on a host with a load average near 100;
  all passed near 55).
  Size the test unit's `CPUQuota` near the host's CPU count.
  A first prompt costs about 0.6 to 2.6 CPU seconds with the hook against 0.3 without it.
- One full test run of the git-status branch failed once in fixture commit-service stops and passed on rerun;
  if it recurs,
  find its measured cause.
