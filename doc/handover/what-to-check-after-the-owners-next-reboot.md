# What to check after the owner's next reboot

Open work that can only be done once this machine has booted again.
A session that finds the machine rebooted reads this page first,
does each item,
writes its result where the item says,
and deletes the item.
Before any reboot,
commit and push (rule RBT in `AGENTS.md`).

## The journal keeps the kernel's first lines

The larger journal cap is in force,
but at the boot of 2026-12-15 the first kernel line stored was of 09:26:31,
for another cause:
journald stored no system entry after an unclean shutdown until it was rotated.
At the first boot after a clean shutdown,
an hour after it,
read `journalctl --boot --identifier=kernel --lines=+1` for a line of the kernel's first second,
and write the result into
`doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md`.

## The IPv6 repair unit mends the rules built before the route

IPv6 works,
and the repair timer's passes since 09:21 on 2026-12-15 all said "nothing to do",
but its boot-time lines were not readable then.
Once the boot's early journal is readable,
read the unit's lines from the boot's first minutes
and record whether it mended a rule at boot.

## The firewall loads its rebuilt kernel program

The pacman hook (`package/config/opensnitch-ebpf-module-rebuild`) rebuilt OpenSnitch's kernel program for kernel 7.3.9-2-cachyos
on 2026-12-17,
while the machine still ran 7.3.8-1.
After the boot,
read in opensnitchd's journal that it loads the program
and that a forked child is judged by its own name,
and write it into `doc/runbook/rebuild-opensnitch-ebpf-module-on-kernel-headers-change.md`.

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

## The hardware counter poll came back

The counter poll of `doc/runbook/hardware-error-watch-on-this-machine.md` should now return after a boot
(issue 6968).
Check that it runs;
if not,
start it from the section "Start it again after a reboot" and reopen the issue.
Tell the owner at once about any sign of a CPU or memory error.

## systemd-pstore archived pstore into the journal

`systemd-pstore.service` was enabled on 2026-12-18 at 14:46,
by the owner's choice,
so a crashed kernel's pstore record reaches the system journal at boot
instead of staying in root-only `/sys/fs/pstore`.
After the boot,
read the unit's journal lines for the boot (`journalctl --boot --unit=systemd-pstore.service --output=cat`),
and record whether it ran and what it archived in `doc/runbook/hardware-error-watch-on-this-machine.md`.
The unit only runs when pstore holds a record,
so an empty pstore leaves no line;
say so if that is what the boot shows.

## The GitHub refusal watcher runs again

The unit `github-refusal-watch-20261218`,
started 2026-12-18 at 15:24 for fourteen days,
waits for the next episode of `github.com` refusing connections
and reads who sends the refusals
(`doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine.md`,
section "How the next episode is read").
A reboot ends it.
If no episode summary has been read since,
start it again from its copy in the repository,
as its own capped unit:

```sh
# doc/handover/what-to-check-after-the-owners-next-reboot.md
systemd-run --user --unit=github-refusal-watch --collect --slice=agent-work.slice --expand-environment=no \
  --property=RuntimeMaxSec=14d --property=MemoryMax=512M --property=MemorySwapMax=512M --property=CPUQuota=100% \
  --property=TasksMax=64 --property=IOWeight=1 \
  --setenv=PATH="$PATH" --setenv=HOME="$HOME" --setenv=GITHUB_REFUSAL_WATCH_KEEP="$HOME/temp/agent/github-refusal-watch/keep" \
  python3 -I -u doc/troubleshooting/github-com-refuses-some-https-connections-from-this-machine-watch/watch.py
```

Its summaries go to that folder and to the unit's journal.
Copy each one's reading into the troubleshooting record and delete this item once an episode is read.

## Issue 1109 can be handed out

mvm's Windows template check of the guest agent times out after the disk switch.
Building the template needs kernel modules that the running kernel lost in the system update of 2026-12-17,
so hand issue 1109 to an agent once the machine runs the new kernel.
