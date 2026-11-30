# How a pass tells a file system that is not mounted from an empty folder

Status:
**unapproved and non-final**.
Written by the round that answered Medium 1 and Medium 2 of the second-pass read of `0.1.5-alpha.26`;
the owner declares completion.

## The question

A path that is not there answers `NotFound`,
and so does every path under a file system that is not mounted,
because the mount point stays behind as an ordinary directory.
`lean run` removes trees and retires nightlies on such an absence,
so what it may rest on decides whether a live workspace keeps its trees.

A program without privilege can read two things about mounts:

- `/proc/self/mountinfo`,
  written by the kernel of this process's namespace,
  naming every file system mounted now and never one that is not
  (`proc_pid_mountinfo(5)`);
- `/etc/fstab`,
  the register a boot of this kind of machine reads,
  naming file systems that are meant to be mounted
  (`fstab(5)`).

Neither says where a file system *was* mounted.
On this account the build folder is a ZFS dataset mounted by its own `mountpoint` property,
and `/etc/fstab` names no row for it:
the second-pass read of `0.1.5-alpha.26` measured both on 2026-11-30
(`zfs get` answered `mountpoint /home/user/.cargo/build`,
and `awk '$1 !~ /^#/ && NF >= 2 {print $2}' /etc/fstab`
printed `/boot` and `none`),
this round ran no `zfs` command on the host,
and a guard that asked the register froze nothing here
(Medium 1 of that read).

## What each way of asking costs, and what it reads wrongly

- **`/proc/self/mountinfo` alone** says what is mounted now.
  Read wrongly,
  it takes an unmounted dataset for a folder:
  the direction is removal,
  which is how the read's two states arose.
- **`/etc/fstab`** covers a row a person wrote,
  an `ext4` or `nfs` line,
  and misses every ZFS dataset mounted by its property,
  every bind mount made after boot,
  and every automount whose unit no fstab row generated.
  Read wrongly,
  it names no folder and the absence stays removal.
- **`statx(2)`**,
  with `STATX_ATTR_MOUNT_ROOT` (Linux 6.11 and later),
  or by comparing the folder's `st_dev` with its parent's,
  says whether a folder is a mount root *now*,
  and nothing about what should be.
  A negative answer cannot tell an unmounted dataset from a folder,
  and the positive answer is what the mount table already gives.
- **`findmnt(8)`** is a reader of the same two files (`--fstab` reads the register),
  so it adds a process start to every question and no fact;
  `findmnt --target` answers the mount a path is on,
  which is the table's own fifth field.
- **systemd's mount and automount units on disk** (`Where=` in `/etc/systemd/system`,
  `/run/systemd/generator` and `/usr/lib/systemd/system`)
  would cover a ZFS dataset on a machine where `zfs-mount-generator` wrote a unit,
  and they are readable without the bus.
  They are not read here:
  the generator's output depends on a cache a person enables,
  drop-ins and units generated at runtime are elsewhere,
  and a machine without the generator would read as the register does,
  which is silence.
- **ZFS's own property** (`zfs get mounted`) needs `/dev/zfs`,
  which no agent of this repository may open on the host,
  and it answers only what is mounted now.
- **This tool's own record of the mount points it has seen** answers the question the others cannot,
  for every mechanism at once,
  because it records what the kernel showed:
  a ZFS property,
  a register row,
  an automount that fired,
  a bind mount,
  or a network file system.
  It needs no privilege and no mount,
  and it is read wrongly in one direction only:
  a folder a file system was mounted at once and never again keeps absences under it unconfirmed,
  so a person removes its line when nothing will be mounted there again,
  and that is the direction that never destroys.

## What the pass does

`src/lean_mounts.rs` reads the three facts once per process,
and the rule in `src/lean_mounts/absence.rs` answers,
for the deepest folder above a missing path:

1. the mount table could not be read,
   so no folder can be qualified:
   **kept**;
2. that folder is a mount point of the table:
   **gone**,
   whatever the folder holds;
3. a register of mounts names it:
   **kept**,
   and the sentence says a register names it;
4. the record could not be read:
   **kept**,
   and the sentence says the record could not be read;
5. a pass of this tool saw a file system mounted there:
   **kept**,
   and the sentence says so;
6. the folder holds nothing:
   **kept**,
   and the sentence says a file system that is not mounted there answers as it
   does;
7. otherwise:
   **gone**.

The first answer is why a mount table this pass could not read removes nothing.
The second is why an empty dataset that is mounted does not keep every tree that was deleted from inside it.
The fifth is the one the record adds,
and it is what closes the read's second state:
a mount point that something wrote into while the dataset was away reads as a folder a workspace was deleted from,
unless a pass saw a file system mounted there.

`src/lean_mounts/remembered_mount_points.rs` keeps the record:
`lean-mount-points` in `$XDG_STATE_HOME/cargo-shadow`,
one `mount <path>` a line,
written through the same created-and-renamed staging name the progress record uses
(`lean_progress::save_staged`).
A pass adds the mount points of the table it reads and drops none,
and a pass that saw nothing new writes nothing.
A record this pass cannot read is not overwritten:
it is named in one line and every absence it would have qualified stays
open.

`pins_in_workspaces_of` asks the same rule about the base itself,
so a base that exists and holds nothing keeps every dated nightly and one line names it,
whichever way the file system that holds it is mounted.

## What this does not cover

- A folder that holds entries,
  that a file system was mounted at once,
  and that no pass of this tool ever saw mounted,
  still reads as gone.
  The record closes it on any machine whose passes ran while the file system was mounted,
  and the service's own schedule is a pass a minute.
- A mount point that is not there at all cannot be told from a folder that was deleted,
  and it reads as gone:
  a unit that requires the mount covers that state
  (`RequiresMountsFor=` in `systemd.unit(5)`),
  and the unit this tool writes names no mount
  (Low 4 of the second-pass read of `0.1.5-alpha.26`).
- A folder whose name is not valid UTF-8 is not written into the record,
  because a lossy copy would name a different folder.
  This account's pool refuses such a name (`utf8only=on`,
  issue 6550).
- The rule is asked of the folder above a missing path only,
  so a mount point *between* two existing paths is the mount table's answer and not the record's.
