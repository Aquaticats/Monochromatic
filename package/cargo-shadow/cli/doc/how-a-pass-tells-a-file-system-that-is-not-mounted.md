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
and `awk '$1 !~ /^#/ && NF >= 2 {print $2}' /etc/fstab` printed `/boot` and `none`),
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
for a path,
over the folders at and above it:

1. the mount table could not be read,
   so no folder can be qualified:
   **kept**;
2. a folder between the path and the folder that is there is a register's or the record's mount point and no file system is mounted at it:
   **kept**,
   naming that folder;
3. the folder that held the path is the root of a mount now,
   which the kernel answers about that one folder (`statx(2)`,
   `STATX_ATTR_MOUNT_ROOT`,
   `src/lean_mounts/is_a_file_system_mounted_there_now.rs`):
   **gone**,
   whatever the folder holds;
   the table this pass read named it and the kernel says no file system is mounted at it now:
   **kept**,
   and the sentence says the file system left while the pass ran;
   the mount's line mounts a folder of a file system rather than a whole one,
   which is what a bind mount does,
   and a register or the record names a folder at or above where that bind leads:
   **kept**,
   naming that folder,
   because the bind holds a mount of its own while the file system its folders come from is away
   (`src/lean_mounts/where_a_bind_mount_leads.rs`);
4. a register of mounts names it:
   **kept**,
   and the sentence says a register names it;
5. the record could not be read:
   **kept**,
   and the sentence says the record could not be read;
6. a pass of this tool saw a file system mounted there:
   **kept**,
   and the sentence says so;
7. a folder above it is a register's or the record's mount point and no file system is mounted at it,
   and no folder above it is a mount point of the table:
   **kept**,
   naming that folder;
8. the folder holds nothing:
   **kept**,
   and the sentence says a file system that is not mounted there answers as it does;
9. otherwise:
   **gone**.

The first answer is why a mount table this pass could not read removes nothing.
The third is why an empty dataset that is mounted does not keep every tree that was deleted from inside it,
and its second half is why a file system unmounted while the pass ran keeps the trees whose workspaces were on it:
the table is read once and a pass may last five hours (`RUN_DEADLINE_SECONDS` in `src/lean_policy.rs`),
so the reading alone cannot say whether what it names is still there
(H-1 of the second-pass read of `0.1.5-alpha.30`,
and the record of the round that answered it,
[the-file-system-that-left-during-a-pass-2026-12-01.md](the-file-system-that-left-during-a-pass-2026-12-01.md)).
What that question costs is one `statx` of one path,
1.0251 times the pass before this one over 40,000 trees,
and what it leaves open is the window between the question and the removal:
the locks,
the second activity read,
the process scan and the rename all follow it.
The third answer's last part is why a workspace reached through a bind mount is kept:
the bind's mount point is the root of a mount now,
so the kernel's answer about it says nothing about the file system its folders come from,
and the fourth field of the table's line for it is the only place that file system's folder is named.
The folders at or above where the bind leads are asked the same three questions,
and the answer is one of the facts the rule already had,
so the line names the folder a person mounts.
A bind mount of a folder of a file system that is mounted now answers nothing new,
because the folders where it leads are passed over as mounted,
so a workspace deleted from inside it is still **gone**.
What the match costs is one lookup of the mount point in the table the pass read,
and five `statx` calls for a path a bind mount stands above:
one resolution of the folder where the bind leads,
and the kernel's answer about the folders above it,
each kept for the rest of the pass.
A dry pass over 4,001 trees on a rented machine made the same `statx` calls before and after the mend,
because no bind mount stood above any of those trees,
and the pass with the match was 0.9256 to 1.0387 times the pass before it,
which is inside the spread of that machine's own arm against itself,
which was 593 to 645 ms
([the-workspace-reached-through-a-bind-mount-2026-12-01.md](the-workspace-reached-through-a-bind-mount-2026-12-01.md),
section "Step 4").
The sixth is the one the record adds,
and it is what closes the first read's second state:
a mount point that something wrote into while the dataset was away reads as a folder a workspace was deleted from,
unless a pass saw a file system mounted there.
The second and the seventh are what the second-pass read of `0.1.5-alpha.27` added:
the mount point is the fact wherever it stands above the path,
because a folder written into the bare mount point puts a folder nothing names between the two,
and what a build recreates there can be several folders deep.
The folders of both questions are asked about under two spellings:
the spelling the path was given and the spelling its symbolic links lead to,
so a link that stands beside a mount point and leads to a folder below it is answered by the mount point
(`src/lean_mounts/one_folder_in_two_spellings.rs`,
`ancestors_under_every_spelling`;
H-2 of the second-pass read of `0.1.5-alpha.29`).
A path whose entry is there is asked steps two and seven only,
and answers `Present` when neither fires:
a bare mount point is an ordinary folder that holds what was written into it while its file system was away,
so `Present` there is the copy the outage made and not the file system.
No walk past a mount point of the table happens,
because what is missing below a mounted file system is missing.

`src/lean_mounts/remembered_mount_points.rs` keeps the record:
`lean-mount-points` in `$XDG_STATE_HOME/cargo-shadow`,
one `mount <path>` a line,
written through the same created-and-renamed staging name the progress record uses
(`lean_progress::save_staged`).
A pass adds the mount points of the table it reads and removes no line,
so the record only grows,
by every mount point a pass met that no earlier pass did.
That is its stated limit:
a folder that will never hold a file system again keeps every absence below it open until a person removes its line,
and dropping a line is a person's decision about a file system the tool cannot see
(Low 4 of the second-pass read of `0.1.5-alpha.27`).
Mounting such a folder and running a pass adds its line again.
A pass that saw nothing new writes nothing.
A record a build that bounded the record wrote is read as well:
its line `mount <ten digits> <path>` names the folder after its second,
and the pass writes the whole file again as one line a folder,
so the file a person opens is one shape.
A record this pass cannot read is not overwritten:
it is named in one line,
and every absence it would have qualified stays open.
It is read as a regular file and never through a link,
as the progress,
clock and access records are,
so a link at `lean-mount-points` is refused and named in that one line,
and a folder whose path holds a line feed is left out of the record and named in a line of its own:
one mount point is one line,
and no escape is a folder `0.1.5-alpha.29` reads.
The record's last line says the file is whole,
so a text a write stopped inside its last line is refused;

what no reader can settle is a text that ends at a line's end and carries no such mark,
which is a whole record an older release wrote and also a record a power loss cut exactly between two lines.

`pins_in_workspaces_of` asks two questions about the base before it reads a ledger:

- whether the base itself,
  or a folder above it,
  is a mount point a register or the record names and no file system is mounted at now
  (`absent_file_system_at`);
- whether the folder the ledgers live in may be the mount point of a file system that is not mounted,
  which is what a base that exists and holds nothing answers.

Either answer keeps every dated nightly and puts one line in the pass's own output,
the first naming the base and the second naming `<base>/toolchain`,
whichever way the file system that holds the base is mounted,
and a base whose own folder is not there at all is a third answer of the same kind.

## What this does not cover

- A record an older release wrote that a power loss cut exactly between two lines is read as whole,
  once,
  and the pass writes the mark into it,
  so the line that was lost is gone from the file for good.
  The rule then reads the lost line's folder as gone,
  and the build trees of the workspaces below it are removed once they are idle seven days while their file
  system is away.
  The owner accepted that state on 2026-12-01
  as a stated limit of the bar for turning the cleanup service on,
  and nothing about the rule changes.
  The decision is in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "An older release's record of mount points that a power loss cut between two lines",
  recorded at 2026-12-01T16:05:08-05:00;
  the owner chose `Stated limit (Recommended)`.
  What it can cost,
  in the owner's own words:
  "on an account whose older record a power loss cut between two lines,"
  trees below the lost folder can be removed while its file system is away,
  and no line says so."
  The state in the owner's example:
  "a record lost its line for a drive's mount point in a power cut last month;
  the drive is unplugged;
  a tree whose workspace is on it has been idle eight days and is removed;
  its next build compiles from scratch."
  The bar for turning the cleanup service on now reads with one more exception,
  beside the mount-point state and the three clock states.
- A folder that holds entries,
  that a file system was mounted at once,
  and that no pass of this tool ever saw mounted,
  still reads as gone,
  and so does everything below it.
  The record closes it on any machine whose passes ran while the file system was mounted,
  and the service's own schedule is a pass a minute;
  the first pass after a mount point was created and unmounted within that window has no line to read.
  The part of that state no pass can close is an accepted limit,
  and the owner accepted it on 2026-12-01:
  where the file system was away before any pass saw it mounted,
  no pass holds a line to close the folder with,
  and the absence under it stays gone with what stands on it.
  Nothing about the rule changes.
  The decision is in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "Four answers of the morning of 2026-12-01",
  recorded at 2026-12-01T06:15:07-05:00;
  the owner chose `B: keep the rule, accept the limit`.
  What it can cost is a build tree a build makes again.
  Every other wrong removal still counts against the bar for turning the cleanup service on,
  and the states the second-pass read of `0.1.5-alpha.29` names are not accepted:
  a dated nightly weighed against the raw wall clock (H-1 of that read),
  a path reached through a link to a folder below a recorded mount point (H-2),
  a clock put back by less than the step counted (H-3),
  and a clock record that cannot be read (H-4).
  A fix round answers each of them,
  because that record's section "The cleanup timer's bar" sends each finding to a fix round and a new alpha.
- A path reached through a symbolic link is matched by the folder rather than by the bytes of its spelling
  (`src/lean_mounts/one_folder_in_two_spellings.rs`,
  which follows the links of the part of the path that is there and keeps the missing part as it was written),
  so an unmounted mount point that holds strays and that the record names keeps the trees whose workspaces lie
  under a link to it
  (Low 3 of the second-pass read of `0.1.5-alpha.27`,
  and the fourth fault state of the read of `0.1.5-alpha.28`),
  and the folders above the folder a link leads to are asked about as well,
  so a link that leads to a folder below the mount point is answered by the mount point
  (H-2 of the second-pass read of `0.1.5-alpha.29`).
- A path reached under a bind mount whose line no other mount of its file system places in this namespace is matched with no line of the record:
  a bind mount holds the file system it shows alive,
  so what is missing below it is missing rather than away,
  and the pass answers as it did before that match.
  The same is true one bind deep:
  a bind mount that stands among the folders above where another bind leads is passed over as mounted,
  because only the mount at the folder a path was asked about is followed.
  A mount table line's root and the device it names are what places a bind,
  and a file system that has no mount left in the table is placed by nothing
  (`src/lean_mounts/where_a_bind_mount_leads.rs`).
- A link that leads nowhere is a fact of its own rather than the kernel's answer that a folder was deleted:
  the rule keeps the absence under it and names the link,
  and a person mounts what it names or removes the link
  (`src/lean_mounts/absence.rs`,
  the fact `ALinkLeadsNowhere`).
- A mount point whose own folder went with its dataset cannot be told from a folder that was deleted,
  and it reads as gone for a path below it that no line of the record names:
  a unit that requires the mount covers that state
  (`RequiresMountsFor=` in `systemd.unit(5)`),
  and the unit this tool writes names no mount
  (Low 4 of the second-pass read of `0.1.5-alpha.26`).
  A line of the record covers it once a pass has seen the file system mounted there.
  The one folder a pass asks about on purpose is answered even with no line to read:
  the build base whose own folder is not there at all keeps every dated nightly,
  and one line names the base,
  because its ledgers are then out of reach rather than empty
  (the third fault state of the read of `0.1.5-alpha.28`).
  What that costs:
  an account whose base folder is gone on purpose keeps its dated nightlies until a build makes the base again.
- The record only grows,
  so a folder that will never hold a file system again keeps every absence below it open until a person removes its line,
  and a pass in that state keeps more than it removes
  (Low 4 of the second-pass read of `0.1.5-alpha.27`).
  No pass drops a line,
  whichever way the file system went and whether the mount point's own folder is still there.
- A folder whose name is not valid UTF-8 is not written into the record,
  because a lossy copy would name a different folder.
  This account's pool refuses such a name (`utf8only=on`,
  issue 6550).
