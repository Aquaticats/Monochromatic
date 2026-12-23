# The ZFS route's host setup, real-pool measurement and image build are the agent's act

Recorded 2026-11-26T01:20-05:00.
The owner decided this on 2026-11-26,
answering three questions put through the question tool.

## Why it was asked

The checkout migration of plan steps 12,
18 and 19 was already the agent's act by the owner's answer of 2026-11-24
(`cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
"Who runs the checkout migration").
Every other change the route makes to this machine was kept for the owner
by the designs' own wording ("the owner's act on the owner's authorisation,
never a step's"),
and no recorded failure stood behind that wording.
The owner asked why those steps were theirs when the agent could do them.

## The host setup

The question named the `zfs allow` grants for the account,
the boot and shutdown units,
the ZED hook in `/etc/zfs/zed.d`,
the immutable flag on the root-mode entry,
`sanoid.conf`,
and the snapshot properties on other datasets.
The owner answered "You apply,
logged (Recommended)".

So the agent runs each with sudo once its step is wired and proven in a guest,
and records the exact command,
its output and how to undo it in that step's record.
`doctor` still prints each command,
so a person on another machine can run it themselves.

## The real-pool measurement and the image build

The question named step 22's storage half
(clone adds and removals measured on the real pool after the migration,
read-only measurements first) and step 23's custom CachyOS guest image,
whose build may need loop devices or `pacstrap` on the host.
The owner answered "You run both (Recommended)".

So the agent runs both,
logging what each touched;
the measurement creates and destroys only worktree datasets the route itself made.

## The moments everything stops

The migration runs while no process has the checkout open,
which means every Claude Code and Pi session is stopped,
and the boot units' last control needs this machine rebooted.
The owner answered "You pick,
I prepare (Recommended)".

So before each,
the agent commits and pushes everything,
checks that no other session is mid-work,
and tells the owner the moment is ready;
the owner chooses it,
and the agent runs the migration on the owner's word.
A reboot stays the owner's to choose,
because it ends every session and the desktop,
and because a reboot on this machine's SSD can make uncommitted data unreadable.

## What this changes

The plan's steps 19,
20,
22 and 23 said these were the owner's act;
each now cites this record.

## Two answers of 2026-12-07 (recorded 2026-12-07T11:19:39-05:00)

Put through the question tool by the coordinating session,
which works under the owner's rule "No sudo".

The first asked which holds for the host-setup commands this record names,
the agent running them with `sudo` or the owner running them from a runbook.
The owner answered "Agent runs them (Recommended)".
So the agent runs only the host-setup commands this record names,
with `sudo --non-interactive`,
each logged with its output and its undo;
every other command stays without `sudo`.

The second asked who stops every Claude Code and Pi session before the checkout migration,
which this record's section "The moments everything stops" leaves unsaid.
The owner answered "You stop them (Recommended)".
So the agent says that everything is committed and pushed and lists what still runs;
the owner closes each session;
the agent confirms that no process holds the checkout and then runs the migration.

## Starting the ZFS event daemon at cutover, recorded 2026-12-13T17:50:29+00:00

The owner chose the agent to enable `zfs-zed.service` in the maintenance window the owner chooses.
First verify delivery in the guest and review the installed event scripts on the workstation.
Record the service's existing state and the start,
check a real request through the installed handler,
and restore the previous state if the start or delivery fails.
The owner still chooses when to close sessions and whether to reboot.

The owner started the window on 2026-12-13.
The agent enabled ZED,
verified a real mount and unmount and kept the service enabled.
The [workstation record](../runbook/zfs-checkout-migration-and-boot-setup.md#workstation-cutover-on-2026-12-13)
covers the two retained recovery sources and the exact scope of the owner's cleanup decision.
The reboot remains a separate choice.

## Bringing root's copy of the program up to alpha.110, recorded 2026-12-17T11:37:47-05:00

The Git wrapper's 0.6.1-alpha.110 needs the checkout's mount shared.
Root's own copy of the program was still 0.6.1-alpha.106 on the workstation and kept that mount private,
so new worktrees were copied file by file.
The coordinating session had installed the release before it read the runbook's sentence
that an agent asks before these steps,
and asked then.

The question named four steps,
all with `sudo`:
root's copy is replaced and the old one kept beside it,
the wrapper's boot unit files are written again,
`systemctl daemon-reload`,
and `mount --make-rshared` on the checkout.
The other choices were to leave the mount to the next boot,
and to go back to alpha.109.
The owner answered "Switch now (Recommended)":
a rehearsal in a throwaway VM first,
then the four steps on the workstation,
then a worktree made and removed as a trial,
and then word to the owner that the machine can be rebooted.

The rehearsal went through,
its guest's reboot and the way back included,
and the four steps ran on the workstation at 2026-12-17T12:17:04-05:00 to 12:17:17-05:00.
A first run two minutes before went back by itself,
because the script read the list of unit files from the wrong output stream.
The checkout and all worktree mounts below it were shared afterwards,
and still were after root's next runs.

The rehearsal's verdict was `SAFE`;
its commands,
the way back and what differed are recorded in
[the runbook's release section](../runbook/zfs-checkout-migration-and-boot-setup.md#the-release-that-unmounts-at-the-slot).

## Root's copy follows each release for the rest of the session, recorded 2026-12-17T19:46:30-05:00

Asked whether the coordinating session may replace root's copy with alpha.111 once that release is published,
gated and installed for the account
(the runbook's step 2 alone:
keep the old copy beside it,
install the new one through a temporary name,
compare each copy byte for byte,
read back its version;
no mount,
dataset,
unit or boot setting changes),
the owner answered:
"Replace it,
and I'm giving standing authorization for replacing this session."
So in that session root's copy follows each wrapper release without a new question,
by those steps only.
The same evening the owner pre-approved every AppArmor change for that session
([decision](chromapm-adoption.md#the-folders-in-cache-carry-its-name)).

Root's copy took alpha.111 at 2026-12-17T20:24:24-05:00
and went back to alpha.110 at 2026-12-17T20:39:17-05:00,
the copy kept before the switch,
by the same steps,
with alpha.111 kept beside it as `.withdrawn-0.6.1-alpha.111`.
alpha.111's handler refused every removal at its new request check,
and alpha.110 passed it with the same account wrapper and the same worktree
([issue 7036](https://github.com/Aquaticats/Monochromatic/issues/7036)).
Root's copy takes the release that mends it.
It took alpha.112 at 2026-12-17T22:59:46-05:00 by the same steps,
and removals through it went through at 23:00
([issue 7036](https://github.com/Aquaticats/Monochromatic/issues/7036),
closed).

## One AppArmor line for the unmount at the worktree, recorded 2026-12-17T16:16:01-05:00

After the switch every removal of a ZFS worktree was refused:
the `zed` profile allowed the unmount only in the staging folder the older program used.
The rehearsal's guest did not show it.
Asked in the question tool,
with going back to alpha.106 and leaving it as the other choices,
the owner answered "Add the line (Recommended)":
keep a copy of `/etc/apparmor.d/local/zed`,
add one line that allows unmounting a ZFS file system at a folder of `.claude/worktrees/`,
reload the profile,
and read AppArmor's entries only if a removal was still refused,
which was not needed.
[What was seen and how to undo it](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md).

## Codex may update the root handler without saving a copy, 2026-12-20T18:58:59-05:00

On taking over the coordinating session,
Codex asked whether it could replace the root handler with the published `0.6.1-alpha.123`.
The owner answered,
"Update the handler and I'm giving standing authorization for you too,
and don't keep the old copy manually - because we have zfs snapshots."

This covers replacing the handler as releases reach the account.
It changes the backup step in [the release procedure][release-procedure].
Boot units,
mount settings and the removal of any older backups are outside that instruction.

Codex installed the published release for the account through `native.install`
and replaced the handler through a temporary file in its own directory.
Codex checked both comparisons with `cmp` and read the handler's version at the time of this entry.
It reported `monochromatic-git-policy-cli zfs-root 0.6.1-alpha.123`.
The file was owned by `root:root` with mode `0755`.
No manual backup was made.

The hourly snapshot of the root dataset from 18:00 was listed before replacement,
but the handler was inaccessible through its `.zfs/snapshot` path.
The 19:00 listing no longer included that snapshot.
The toolchain's installed `0.6.1-alpha.122` still answered its version command,
and `gh release view monochromatic-git-policy-cli-v0.6.1-alpha.122` listed the Linux archives.
No restore was performed.

Codex ran `git worktree add --detach` through the installed wrapper,
checked the new slot's `.git` pointer and ran a build there.
`git worktree remove` proved the clone and origin snapshot gone,
removed the registration and exited successfully at 2026-12-20T19:02:18-05:00.
The slot no longer appeared in `git worktree list --porcelain`.

[release-procedure]: ../runbook/zfs-checkout-migration-and-boot-setup.md#the-release-that-unmounts-at-the-slot
