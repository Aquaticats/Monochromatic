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

## The journal stores from the boot's start, and keeps the kernel's first lines

At the boots of 2026-12-15,
2026-12-19 and 2026-12-28,
the last two after a clean reboot,
journald stored no system entry until it was rotated,
so the larger journal cap's test could not be read at any of them.
The cause was reproduced in a guest on 2026-12-28:
journald opens its file before ZFS mounts `/var/log`,
and then writes behind the mount.
The remedy is the drop-in in section "Mount /var/log before the flush" of the page named in this section.
It is not installed:
it needs root,
and the owner is asked for it together with the root half of `0.6.1-alpha.150`.
A boot without it can be silent again.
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
