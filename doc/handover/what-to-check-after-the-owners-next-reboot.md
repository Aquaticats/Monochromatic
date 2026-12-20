# What to check after the owner's next reboot

Open work that can only be done once this machine has booted again.
A session that finds the machine rebooted reads this page first,
does each item,
writes its result where the item says,
and deletes the item.
Before any reboot,
commit and push (rule RBT in `AGENTS.md`).

## The coordinating session resumes, then starts the held issues

The owner allowed the coordinating session to reboot by itself on 2026-12-19,
between 20:08:35 and 20:10:01,
before the held issues start
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
"The reboot comes before the held issues").
The machine rebooted at 20:51:57.
The resumed session read the state,
checked the units,
found the two-hourly cron still standing,
started the waiting-brief starter and the agent watch again,
and sent mvm round 3 back into its own conversation.
Left:
finish what section "The coordinating session's open work" of
[the coordinating handover](cli-git-rust-implementation.md) still lists,
then start the held issues (task 1126).

## Unit files changed by hand on 2026-12-19 from 20:12:05

chromapm `0.3.0-alpha.10` makes no link for a tool it takes from the distribution
and removes the links that exist,
and installed user units named such a link.
The coordinating session changed each installed file's `ExecStart` line by hand,
without a manager reload,
so the change takes effect at the boot.
The originals,
with the home folder written as `%h`:

- `toolchain-daily-update.service`:
  `ExecStart=%h/Monochromatic/.cache/chromapm-bin/node %h/Monochromatic/package/environment/launcher/src/bin/launcher.ts exec -- node %h/Monochromatic/package/monorepo-task/core-exec/src/daily-update.ts`,
  now `/usr/bin/node` in place of the link.
  Its installer,
  `package/monorepo-task/core-exec/src/daily-update-timer-install-logic.ts`,
  writes the `node` the installing `PATH` names,
  which is now `/usr/bin/node`,
  and it reloads the manager,
  so it was not run.
- `pi-plugins-refresh.service`:
  `ExecStart=%h/Monochromatic/.cache/chromapm-bin/node %h/Monochromatic/package/pi-shared/subagent-driver/src/refresh-the-built-files-while-main-moves.ts --repository %h/Monochromatic`,
  now `/usr/bin/node` in place of the link;
  its installer (`package/pi-shared/subagent-driver/src/the-pi-plugins-rebuild-unit.ts`) picks `node` the same way.
  Until the boot each move of `main` fails it with status 203,
  and Pi's rebuild before load covers that.
- `claude-cpu-watch.service`:
  `ExecStart=%h/.local/share/monochromatic-dev/toolchain-global/exposure/node %h/.local/share/claude-cpu-cap/daemon/current/cpu-watch.mjs`,
  now `ExecStart=node …`,
  the line of its source on `main` (`package/claude-cpu-cap/daemon/systemd/claude-cpu-watch.service`).
- `kopia-snapshot-all.service`:
  `ExecStart=%h/.local/share/monochromatic-dev/toolchain-global/exposure/kopia snapshot create --all`,
  now `/usr/bin/kopia`;
  no generator writes this unit
  (`doc/handover/file-enforcer-rust-rewrite.md` records the line set by hand during the Mise removal).

Checked after the boot of 20:51:57:
`claude-cpu-watch.service` runs `/usr/bin/node`;
`kopia-snapshot-all.service` failed its first start at 20:53:32 because `/mnt/pcloud` was not mounted yet,
and its retry ended `success` once pCloud had mounted;
`pi-plugins-refresh.service` ran at 20:58:20 and ended `success`.
Still to check:
the daily update,
whose timer next fires at 01:29:56 on 2026-12-20,
runs `chromapm:install:global`,
which removes the global links of the tools the distribution supplies;
afterwards `chromapm list -g` shows no drift and the next backup still ends `success`.
Delete this section once that holds.

## The journal stores from the boot's start, and keeps the kernel's first lines

At the boots of 2026-12-15 and 2026-12-19,
the second after a clean reboot,
journald stored no system entry until it was rotated,
so the larger journal cap's test could not be read either time.
Within a few minutes of the next boot,
read `sudo journalctl --system --boot --lines=+1 --no-pager`.
When it prints `-- No entries --`,
keep the evidence that
`doc/troubleshooting/journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md`
lists under "Evidence the next occurrence must keep",
headers of every archive included,
then rotate with `sudo journalctl --rotate`,
which changes state and so needs the owner's word.
When it prints a line of the boot's first seconds,
read `journalctl --boot --identifier=kernel --lines=+1` an hour after the boot for a line of the kernel's first second,
and write the result into
`doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md`.

## The IPv6 repair unit mends the rules built before the route

IPv6 works,
and the repair timer's passes since 09:21 on 2026-12-15 all said "nothing to do".
After the boot of 2026-12-19 20:51:57,
`ivpn-ipv6-rule-repair.service` had written no journal line when read before 21:01:15,
so it did not run in the boot's first minutes;
its timer starts it later.
Record whether a pass after a boot mends a rule,
from the first pass's lines.

## Podman sees worktrees made after its pause process started

On 2026-12-17 checks that start a container failed in fresh worktrees with "cannot chdir to <worktree>/...",
because Podman's pause process predated the worktree
(`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`).
The checkout has been shared since that day,
so a pause process started after the reboot should see later worktrees.
Make a worktree,
run `task-run //package/config/pnpr:build` in it,
and add the result to that page,
or find the reason if it fails.

## The chromapm folder names take effect

The three user unit files name the chromapm folders,
written without a manager reload on 2026-12-18
(copies of the old files are under `~/temp/agent/unit-files-before-the-chromapm-names-2026-12-18`,
which may have expired).
After the boot,
run the runbook checks of issue 7025,
remove the old AppArmor lines,
and release the chromapm that drops the old links.

## The GitHub refusal watcher runs again

The unit `github-refusal-watch`,
started again after the boot of 2026-12-19 20:51:57 for fourteen days,
waits for the next episode of `github.com` refusing connections
and reads who sends the refusals
(`doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md`,
section "How the next episode is read").
Its summaries go to `~/temp/agent/github-refusal-watch/keep` and to the unit's journal.
Copy each one's reading into the troubleshooting record and delete this item once an episode is read;
after another reboot,
start it again from `doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine-watch/watch.py`
as its own capped unit.

## Issue 1109 can be handed out

mvm's Windows template check of the guest agent times out after the disk switch.
Building the template needs kernel modules that the running kernel lost in the system update of 2026-12-17,
so hand issue 1109 to an agent once the machine runs the new kernel.
