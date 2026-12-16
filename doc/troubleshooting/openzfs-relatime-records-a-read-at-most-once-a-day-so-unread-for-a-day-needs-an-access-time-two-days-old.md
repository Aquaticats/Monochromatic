# OpenZFS 2.4.4's `relatime` records a read at most once a day, so a test for "unread for a day" needs an access time two days old and a one-day-old access time proves nothing

## Status

Unapproved and non-final;
the owner declares completion.

Written on 2026-11-29 and 2026-11-30 from a Pi run.
Every time in this record is the clock's (`date --iso-8601=seconds`) or a commit's own
(`git log --format=%cI`),
and every count is the one a named command printed.

What was read:
OpenZFS at the tag `zfs-2.4.4` (commit `71a9f9578616a90c3c14bb59629fb4d31bfd68d1`),
the Linux stable tree at the tag `v7.3.6` (commit `1a0388846138eda9f6eb4258ff227a223afc2f52`),
the installed `zfsprops(7)` page,
and this repository's decision record of 2026-11-29.

What was run:
one probe on the home dataset's `noatime` mount and the same probe on three mounts inside a
rootless `podman` container,
set out under Verification.
The ZFS dataset this record is about was not touched:
no ZFS property was set,
no command that changes ZFS ran,
and no file under `~/.cargo` was read.
The clauses of ZFS's own rule were therefore read from the source and witnessed by the one read the session recorded,
not exercised on a dataset this round may set properties on.
That arm is named and left open under "Reading ZFS's own clauses,
and the arm that would show them".

## Symptom

Nothing prints,
and two things go wrong quietly.

`relatime` on a dataset with `atime=on` records a read at most once a day,
so a tool that reads an access time as "when was this file last used" gets an answer that can be a day and a bit wrong:

- a file read an hour ago can carry an access time of yesterday,
  so a cleanup for "nothing read this
  for a day" removes a file that was read today unless it asks for two days;
- on a dataset whose access times were off until recently,
  every access time predates the change,
  so for the first two days after it no access time says anything about use at all.

The page a reader meets first states the rule and stops there.
`zfsprops(7)` as installed on this machine (`zfs-utils 2.4.4-3`,
read on 2026-11-29),
with its line breaks and the hyphen it puts in `relative` at one broken line removed,
reads of `relatime`:

```text
relatime=on|off Controls the manner in which the access time is updated when atime=on is set. Turning this property on causes the access time to be updated relative to the modify or change time. Access time is only updated if the previous access time was earlier than the current modify or change time or if the existing access time hasn't been updated within the past 24 hours. The default value is on. The values on and off are equivalent to the relatime and norelatime mount options.
```

The page's own source at the tag says the same thing,
in the troff the page is built from
([`man/man7/zfsprops.7`, lines 1697 to 1713][zfsprops-relatime]):

```roff
.It Sy relatime Ns = Ns Sy on Ns | Ns Sy off
Controls the manner in which the access time is updated when
.Sy atime Ns = Ns Sy on
is set.
Turning this property on causes the access time to be updated relative
to the modify or change time.
Access time is only updated if the previous
access time was earlier than the current modify or change time or if the
existing access time hasn't been updated within the past 24 hours.
The default value is
.Sy on .
The values
.Sy on
and
.Sy off
are equivalent to the
.Sy relatime
and
.Sy norelatime
mount options.
```

The two agree word for word:
the source's two markups,
`.It Sy relatime Ns = Ns Sy on Ns | Ns Sy off`
and `.Sy on .`,
are the page's `relatime=on|off` and `The default value is on.`,
and no sentence differs.
What the page leaves out is the consequence a reader needs before treating an access time as an age:
because a recorded read moves the access time at most once a day,
one day of quiet is not visible in it,
and two days of quiet is the first that is.

This repository's decision record for the dataset
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "Which time the cleanup's "day" reads:
access time,
with `relatime` on the build folder's dataset")
draws that consequence for the cleanup that will remove cargo build units:

```text
So a read is recorded at most once a day,
and a unit whose access time is between one and two days old may have been read an hour ago.
Only an access time older than two days proves that nothing read the unit within the last day.
```

and its companion section,
"Access times are on for the build folder's dataset since 2026-11-29T19:31:16-05:00",
adds the second half:

```text
Every file's access time until this moment is from before the change,
so the first day after it tells nothing about use:
removal by age is not switched on by this,
and the round that builds it says from which moment an access time can be believed.
```

This record is that round's answer,
and it is the troubleshooting entry for the behaviour itself.

## What the machine records now

Read with `statfs(2)` and from `/proc/self/mounts`,
both at `2026-11-29T21:00:42-05:00`,
from the run's worktree:

```text
statfs of the build folder root: ST_RELATIME=True ST_NOATIME=False ST_NODIRATIME=False
zpcachyos/nosnap/cargo-build /home/user/.cargo/build zfs rw,relatime,xattr,posixacl,casesensitive 0 0
statfs of the home dataset root: ST_NOATIME=True ST_RELATIME=False
```

So the dataset the cleanup works on records reads under `relatime`,
the same host's home dataset records none,
and which of the two a caller gets is decided by the mount the caller's path lands on,
not by anything the caller sets.
A `statfs` of the build folder's root reads no file there and moves no access time:
it resolves the path and asks the superblock for its flags,
which [`fs/statfs.c`][kernel-statfs] builds from the mount's own flags (`flags_by_mnt`:
`ST_NOATIME` at line 27,
`ST_RELATIME` at line 31).

Which *reads* such a mount records is measured under Verification.

## Root cause

The behaviour is three layers,
and only the first is ZFS's.

### The rule the property names is decided in OpenZFS's own code

`module/os/linux/zfs/zfs_znode_os.c` at the tag,
the whole of the decision
([lines 1376 to 1403][znode-relatime]):

```c
/*
 * Determine whether the znode's atime must be updated.  The logic mostly
 * duplicates the Linux kernel's relatime_need_update() functionality.
 * This function is only called if the underlying filesystem actually has
 * atime updates enabled.
 */
boolean_t
zfs_relatime_need_update(const struct inode *ip)
{
	inode_timespec_t now, tmp_atime, tmp_ts;

	gethrestime(&now);
	tmp_atime = zpl_inode_get_atime(ip);
	/*
	 * In relatime mode, only update the atime if the previous atime
	 * is earlier than either the ctime or mtime or if at least a day
	 * has passed since the last update of atime.
	 */
	tmp_ts = zpl_inode_get_mtime(ip);
	if (timespec64_compare(&tmp_ts, &tmp_atime) >= 0)
		return (B_TRUE);

	tmp_ts = zpl_inode_get_ctime(ip);
	if (timespec64_compare(&tmp_ts, &tmp_atime) >= 0)
		return (B_TRUE);

	if ((hrtime_t)now.tv_sec - (hrtime_t)tmp_atime.tv_sec >= 24*60*60)
		return (B_TRUE);

	return (B_FALSE);
}
```

The comment naming the kernel function is at line 1376,
the two comparisons against the modify and change times at 1392 and 1396,
and the twenty-four hours at 1400.
The clock it reads,
`gethrestime`,
is the kernel's coarse real-time clock
([`include/os/linux/spl/sys/time.h`, lines 69 to 72][spl-gethrestime]),
which is the clock behind this host's file times
(`doc/troubleshooting/openzfs-file-times-advance-in-one-millisecond-steps.md`).

What the function returns is whether the caller may record the read;
the caller is `zpl_file_accessed` ([`module/os/linux/zfs/zpl_file.c`, lines 195 to 212][zpl-file-accessed]),
reached at the end of `zpl_iter_read` ([lines 215 to 242, the call at 240][zpl-iter-read]):

```c
static inline void
zpl_file_accessed(struct file *filp)
{
	struct inode *ip = filp->f_mapping->host;

	if (!IS_NOATIME(ip) && ITOZSB(ip)->z_relatime) {
		if (zfs_relatime_need_update(ip))
			file_accessed(filp);
	} else {
		file_accessed(filp);
	}
}
```

The comment above it says why OpenZFS keeps a copy of the rule:
datasets with the inherited `relatime` property "aren't necessarily mounted with the MNT_RELATIME
flag (e.g. after `zfs set relatime=...`),
which is what relatime test in VFS by `relatime_need_update()` is based on."
The flag `z_relatime` comes from the dataset property and is kept current by `relatime_changed_cb`
([`zfs_vfsops.c`, lines 123 to 146][zfs-vfsops-callbacks]),
registered at [`zfs_vfsops.c`, lines 307 to 308][zfs-vfsops-register],
and the property's default is on
([`module/zcommon/zfs_prop.c`, lines 500 to 502][zfs-prop-relatime-default]).

### The kernel's copy of the same rule also gates the write here

`zfs set relatime=on` does more than set that flag.
libzfs treats `relatime` as a namespace property
([`module/zfs/zfs_ioctl.c`, lines 2805 to 2822][zfs-ioctl-namespace]) and,
after the property is set,
calls `zfs_mount_setattr` ([`lib/libzfs/libzfs_dataset.c`, lines 2026 to 2033][libzfs-dataset-setattr]),
which decides the mount attribute in [`lib/libzfs/os/linux/libzfs_mount_os.c`, lines 459 to 468][libzfs-atime-attr]:

```c
		attr->attr_clr |= MOUNT_ATTR__ATIME;
		if (!atime)
			attr->attr_set |= MOUNT_ATTR_NOATIME;
		else if (relatime)
			attr->attr_set |= MOUNT_ATTR_RELATIME;
		else
			attr->attr_set |= MOUNT_ATTR_STRICTATIME;
```

and applies it with `mount_setattr(AT_FDCWD, mntpt, 0, &attr, sizeof (attr))`
([`libzfs_mount_os.c`, lines 512 to 520][libzfs-mount-setattr-call]),
falling back to a full remount when the call is unavailable.
The kernel turns `MOUNT_ATTR_RELATIME` into `MNT_RELATIME` ([`fs/namespace.c`, line 4634][kernel-namespace-relatime]),
which is the live flag this record read at 21:00:42,
and the kernel's own rule then gates every `touch_atime` as well
([`fs/inode.c`, lines 2122 to 2153][kernel-relatime]):

```c
static bool relatime_need_update(struct vfsmount *mnt, struct inode *inode,
			     struct timespec64 now)
{
	struct timespec64 atime, mtime, ctime;

	if (!(mnt->mnt_flags & MNT_RELATIME))
		return true;
	/*
	 * Is mtime younger than or equal to atime? If yes, update atime:
	 */
	atime = inode_get_atime(inode);
	mtime = inode_get_mtime(inode);
	if (timespec64_compare(&mtime, &atime) >= 0)
		return true;
	/*
	 * Is ctime younger than or equal to atime? If yes, update atime:
	 */
	ctime = inode_get_ctime(inode);
	if (timespec64_compare(&ctime, &atime) >= 0)
		return true;

	/*
	 * Is the previous atime value older than a day? If yes,
	 * update atime:
	 */
	if ((long)(now.tv_sec - atime.tv_sec) >= 24*60*60)
		return true;
	/*
	 * Good, we can skip the atime update:
	 */
	return false;
}
```

The day is at `fs/inode.c:2147`;
the function is called from `atime_needs_update`
([lines 2277 to 2310][kernel-atime-needs-update]) inside `touch_atime`
([lines 2313 to 2342][kernel-touch-atime]).
The two rules are the same rule,
statement for statement:
the modify and change time clauses first,
then the day,
both compared on whole seconds,
so an update can arrive up to 0.999 s before 24 hours have passed,
since `now.tv_sec` and `atime.tv_sec` are both truncated.

Two consequences follow for anyone reasoning about this dataset:

- the update happens when both gates allow it,
  and both are relatime-shaped,
  so nothing observable differs from applying either alone;
- a dataset whose property is on keeps the rule even where the mount flag is absent,
  which is the case the OpenZFS comment names,
  so a reader cannot escape the rule by which way it reached the mount.

### Where an updated access time is written

`file_accessed` ([`include/linux/fs.h`, lines 2278 to 2282][kernel-file-accessed]) calls
`touch_atime` unless the file was opened with `O_NOATIME`.
`touch_atime` returns early when `atime_needs_update` says no (line 2318) and when it cannot take
the superblock's write lock
([the range][kernel-touch-atime]),
which is what a read-only superblock such as a snapshot's refuses
(`fs/inode.c:2321`);
otherwise it sets the inode's access time and marks the inode dirty.

For ZFS the dirty hook is `zpl_dirty_inode`
([`module/os/linux/zfs/zpl_super.c`, lines 84 to 97][zpl-super-dirty-inode]),
which calls `zfs_dirty_inode` ([`zfs_vnops_os.c`, lines 4022 to 4095][zfs-dirty-inode]);
that function encodes the inode's access,
modify and change times into the dataset's system attributes and commits a transaction,
the access time at line 4073 and the commit at 4091:

```c
	SA_ADD_BULK_ATTR(bulk, cnt, SA_ZPL_ATIME(zfsvfs), NULL, &atime, 16);
```

A second path flushes an access time left dirty by lazytime when the inode is inactivated
(`zfs_inactive`,
[the flush at lines 4131 to 4149][zfs-inactive-flush]).
So an updated access time reaches the dataset's own metadata inside the reading operation,
and the pool's disks at a later transaction group commit,
which is ZFS's usual write path and was not measured here.

### Which paths reach the rule

- A read reaches it:
  [`zpl_iter_read`][zpl-iter-read] calls `zpl_file_accessed` after a successful read
  (`zpl_file.c:240`),
  for a read of any length,
  the 512 bytes a fingerprint reader takes included.
- A directory listing reaches it in the kernel and not in ZFS:
  `zpl_iterate` ([`zpl_file.c`, lines 97 to 113][zpl-iterate]) never calls `zpl_file_accessed`,
  but the kernel calls `file_accessed` after `iterate_shared` returns
  ([`fs/readdir.c`, line 117][kernel-readdir]),
  so the directory inode is the one marked and a listing says nothing about the files it names.
- A memory map does not reach it in ZFS:
  `zpl_mmap` ([`zpl_file.c`, lines 375 to 395][zpl-mmap]) calls `generic_file_mmap` and ZFS reads pages through
  `zpl_readpage`,
  and neither calls `file_accessed`:
  the calls in [`mm/filemap.c`][kernel-filemap] are in [`filemap_read`][kernel-filemap-read],
  [`generic_file_read_iter`][kernel-filemap-direct],
  [splice][kernel-filemap-splice] and [`generic_file_mmap`][kernel-filemap-mmap],
  and none is in the page fault path.
- A `stat` does not reach it:
  [`fs/stat.c`][kernel-stat] has no call to `file_accessed` or `touch_atime` outside
  [`readlinkat`][kernel-stat-readlink],
  and [`do_dentry_open`][kernel-do-dentry-open] has none either,
  so an open
  that reads nothing marks nothing.
- `O_NOATIME` does not reach it:
  `file_accessed` tests the flag ([`include/linux/fs.h`, line 2280][kernel-file-accessed]),
  and the flag may be set only by the file's owner or a capable process
  ([`fs/namei.c`, lines 4289 to 4291][kernel-noatime-owner]:
  "O_NOATIME can only be set by the owner or superuser").

## What "older than two days" proves, and what one to two days leaves open

The rule gives one thing to prove with,
and the cleanup's threshold rests on it,
so it is worth stating exactly.
Let `A` be the access time a reader sees,
and `N` the moment of that reading.
A read of the file at a moment `R` after `A` either moved the access time or did not:

- it moved it if the modify or change time was at least `A`,
  which a write or a metadata change makes true,
  or if `R - A` was at least a day;
- it did not move it only when both were false,
  so only while `R` was less than `A` plus 86400 seconds,
  counted on whole seconds.

Any read that moved it would have left a later access time than `A`,
and the reader sees `A`,
so no read of that file happened after `A` plus a day,
up to the day's own truncation.
That gives three bands:

- `N - A` greater than two days:
  nothing read the file within the last day,
  and in fact nothing read it within `N - A - 86400` seconds before `N`,
  which is more than a day.
  This is the only band that removes safely,
  and the decision record's threshold is its edge.
- `N - A` between one and two days:
  nothing read the file after `A` plus a day,
  and that moment lies inside the last day,
  so a read within the last day is possible.
  The proved quiet span is `N - A - 86400` seconds,
  which is less than a day,
  so a one-day test is not enough.
- `N - A` less than a day:
  nothing is proved,
  because a read a minute ago would have left the access time where it is.

Two limits sit beside that argument,
and a reader who uses the threshold must carry both:

- the argument holds only where the mount records reads.
  On `noatime`,
  `A` is the time the file was written or explicitly stamped,
  and the argument's premise,
  that every read after `A` would have moved it,
  is false.
  The measured arm under "Reads that do not move the access time" shows every
  kind of read leaving `A` alone on this host's home dataset.
- the argument says nothing about a file written since it was last read,
  and needs nothing to:
  a write moves the modify and change times past the access time,
  so the next read is recorded whatever the day has done,
  which is what ends the argument's window at `A` plus a day.

## Verification

### Versions under test

```text
read at 2026-11-29T21:06:26-05:00
kernel            7.3.6-3-cachyos (pacman --query linux-cachyos)
kernel reported   7.3.6-3-cachyos (uname --all)
zfs module        2.4.4-1 (modinfo zfs, version line)
zfs userland      zfs-2.4.4-1 (zfs --version), zfs-utils 2.4.4-3 (pacman --query zfs-utils)
podman            6.2.1 (podman --version)
python            3.14.10 (python3 --version)
container image   localhost/monochromatic-playwright:latest,
                  3f779bd8c88ce009d7a0aa4963f5b0a01a353eb8f4f5884fea79c54c2c368e3f,
                  created 2026-11-10T07:05:39Z (podman image inspect)
cpus reported     3 (nproc), measured while this machine carried other agents' work
```

The kernel tree cited for the kernel's rule is the stable tree's tag `v7.3.6`
(commit `1a0388846138eda9f6eb4258ff227a223afc2f52`,
"Linux 7.3.6",
committed 2026-11-23).
This host ships kernel headers only,
and `/usr/src/linux-cachyos` carries no `fs/inode.c`,
so the file system code was read from that release tree and not from the machine's own patched file.

One `zfs --version` call printed `zfs_version_kernel() failed: Permission denied` before its version line.
That run used `modinfo` for the module version.
Its message alone did not establish which access failed.
At 2026-12-13T16:20:53+00:00 the [audit log](cachyos-apparmor-enforcement-workload-tuning.md)
identified a denied read of `/sys/module/zfs/version` on a repeat.
A rule for that file restored the running version check.

### The harness

Two mounts take part,
and neither needs a property set:

- the run's own scratch folder,
  which is a folder of the home dataset mounted `noatime`,
  where a read writes nothing:
  the arm that shows what a mount recording no reads looks like;
- a `tmpfs` mounted inside a rootless `podman` container three times,
  with `relatime`,
  `strictatime` and `noatime`,
  where the kernel's own rule runs and the clock stamping the times is the same coarse real-time clock ZFS reads.

The probe is one file and prints one line per kind of access:

```python
#!/usr/bin/env python3
# probe-read-kinds.py
# Which kinds of access move a file's access time, on one mount.
# Run: probe-read-kinds.py <fixture-root> <label>
#
# One file per kind, created for it and then primed with one whole-file read:
# under relatime a freshly written file's access time equals its modify and change
# times, so the first access moves it and later ones do not. Priming puts the
# access time ahead of both, the state of a file nothing has written since it was
# last read. A time is the clock's, in microseconds, as ISO 8601 with the offset.
import ctypes
import mmap
import os
import sys
import time

root = sys.argv[1]
label = sys.argv[2]
os.makedirs(root, exist_ok=True)


def iso(seconds):
    return (time.strftime("%Y-%m-%dT%H:%M:%S", time.localtime(seconds))
            + f".{int(seconds * 1e6) % 10**6:06d}"
            + time.strftime("%z", time.localtime(seconds)))


def atime(path):
    return os.stat(path).st_atime


def new_file(name):
    path = os.path.join(root, name)
    with open(path, "wb") as handle:
        handle.write(b"0123456789abcdef" * 64)
    return path


def prime(path):
    with open(path, "rb") as handle:
        handle.read()


def report(kind, before, after, extra=""):
    moved = "moved" if before != after else "unchanged"
    print(f"{label}\t{kind}\tatime {moved}\t{iso(before)} -> {iso(after)}{extra}")


def read_only(path):
    return path


def read_first_16_bytes(path):
    with open(path, "rb") as handle:
        handle.read(16)


def read_whole_file(path):
    with open(path, "rb") as handle:
        handle.read()


def open_and_close(path):
    os.close(os.open(path, os.O_RDONLY))


def map_and_read_a_page(path):
    with open(path, "rb") as handle:
        with mmap.mmap(handle.fileno(), 0, prot=mmap.PROT_READ) as mapped:
            mapped[0:16]


def map_without_touching_a_page(path):
    with open(path, "rb") as handle:
        with mmap.mmap(handle.fileno(), 0, prot=mmap.PROT_READ):
            pass


def open_with_noatime_and_read(path):
    descriptor = os.open(path, os.O_RDONLY | os.O_NOATIME)
    try:
        os.read(descriptor, 16)
    finally:
        os.close(descriptor)


def kind(name, operation):
    path = new_file(name)
    prime(path)
    before = atime(path)
    operation(path)
    report(name, before, atime(path))


# The controls for the observer itself: without them an "unchanged" could be the
# probe failing to see any movement at all.
path = new_file("control-first-read-of-a-fresh-file")
before = atime(path)
prime(path)
report("control: first read of a file just written", before, atime(path))

path = new_file("control-utimensat-an-hour-into-the-past")
prime(path)
os.utime(path, (time.time() - 3600, os.stat(path).st_mtime))
primed = atime(path)
read_whole_file(path)
report("control: utimensat an hour into the past, then read", primed, atime(path),
       f"\tafter utimensat {iso(primed)}")

kind("stat", read_only)
kind("read-the-first-16-bytes", read_first_16_bytes)
kind("read-the-whole-file", read_whole_file)
kind("open-and-close-without-reading", open_and_close)
kind("map-and-read-a-page", map_and_read_a_page)
kind("map-without-touching-a-page", map_without_touching_a_page)
kind("open-with-O_NOATIME-and-read", open_with_noatime_and_read)

# A write moves the modify and change times past the access time, so the next
# read is one relatime records whatever the day has done.
path = new_file("change-then-read")
prime(path)
with open(path, "ab") as handle:
    handle.write(b"x")
after_write = atime(path)
read_whole_file(path)
report("change then read (the modify-time clause)", after_write, atime(path))

# A directory listing, through getdents64(2) itself so Python adds no read of its
# own. The first call reads the listing once; the measured call waits past a tick,
# because a stamp equal to the one recorded is skipped.
syscall = ctypes.CDLL("libc.so.6", use_errno=True).syscall


def one_getdents(directory):
    descriptor = os.open(directory, os.O_RDONLY | os.O_DIRECTORY)
    try:
        buffer = ctypes.create_string_buffer(32768)
        count = syscall(217, descriptor, buffer, ctypes.c_size_t(len(buffer)))
        if count < 0:
            raise OSError(ctypes.get_errno(), "getdents64 failed")
        return count
    finally:
        os.close(descriptor)


directory = os.path.join(root, "a-directory-to-list")
os.makedirs(directory, exist_ok=True)
for index in range(3):
    with open(os.path.join(directory, f"file-{index}"), "w", encoding="utf-8") as handle:
        handle.write("x")
first = one_getdents(directory)
time.sleep(0.01)
before = atime(directory)
second = one_getdents(directory)
report("list-a-directory", before, atime(directory),
       f"\tatime of the directory inode, getdents64 returned {first} then {second} bytes")

flags = os.statvfs(root).f_flag
print(f"{label}\tmount flags\tST_NOATIME={bool(flags & os.ST_NOATIME)}"
      f" ST_RELATIME={bool(flags & os.ST_RELATIME)}"
      f" ST_NODIRATIME={bool(flags & os.ST_NODIRATIME)}"
      f" ST_RDONLY={bool(flags & os.ST_RDONLY)}")
```

The arm on the home dataset,
run at `2026-11-29T21:08:46-05:00` in its own capped scope:

```sh
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=512M --property=CPUQuota=100% --property=TasksMax=64 \
  --property=IOWeight=1 --property=RuntimeMaxSec=300 --expand-environment=no \
  -- python3 probe-read-kinds.py <fixture-root-on-the-home-dataset> zfs-home-noatime
```

The three container arms,
run at `2026-11-29T21:08:53-05:00`,
each mount created in turn:

```sh
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=2G --property=CPUQuota=200% --property=TasksMax=256 \
  --property=IOWeight=1 --property=RuntimeMaxSec=300 --expand-environment=no \
  -- podman run --rm --cpus=1 --memory=256m --pids-limit=64 --cap-add=sys_admin \
       --volume <probe-read-kinds.py>:/probe-read-kinds.py:ro \
       localhost/monochromatic-playwright:latest \
       sh -c 'for opts in relatime strictatime noatime; do
                mkdir --parents /mnt/probe-$opts
                mount -t tmpfs -o $opts,size=8m tmpfs /mnt/probe-$opts || echo "mount failed $opts"
                python3 /probe-read-kinds.py /mnt/probe-$opts tmpfs-$opts
              done'
```

`--cap-add=sys_admin` is needed,
and was found by trying without it:
a rootless container's default capability set has no `CAP_SYS_ADMIN` (`CapEff 00000000800405fb`),
so `mount` answered `permission denied` and the probe measured the container's own `noatime` root instead.
No file system was mounted on this host,
and nothing outside the container's own namespace was mounted.

### Reads that move the access time

The strictatime container arm,
where the kernel records every access.
The lines quoted are the probe's own,
cut from the run's log without any part of them changed:

```text
tmpfs-strictatime	read-the-first-16-bytes	atime moved	2026-11-30T02:08:53.068930+0000 -> 2026-11-30T02:08:53.068941+0000
tmpfs-strictatime	read-the-whole-file	atime moved	2026-11-30T02:08:53.069042+0000 -> 2026-11-30T02:08:53.069055+0000
tmpfs-strictatime	map-and-read-a-page	atime moved	2026-11-30T02:08:53.069167+0000 -> 2026-11-30T02:08:53.069186+0000
tmpfs-strictatime	list-a-directory	atime moved	2026-11-30T02:08:53.069586+0000 -> 2026-11-30T02:08:53.079754+0000	of the directory inode, getdents64 returned 144 then 144 bytes
```

Under `relatime` the same probes move the access time only where the rule allows it,
which is the two controls and one read after a change:

```text
tmpfs-relatime	control: first read of a file just written	atime moved	2026-11-30T02:08:53.006754+0000 -> 2026-11-30T02:08:53.007617+0000
tmpfs-relatime	control: utimensat an hour into the past, then read	atime moved	2026-11-30T01:08:53.007704+0000 -> 2026-11-30T02:08:53.007722+0000	after utimensat 2026-11-30T01:08:53.007704+0000
tmpfs-relatime	change then read (the modify-time clause)	atime moved	2026-11-30T02:08:53.009661+0000 -> 2026-11-30T02:08:53.009683+0000
tmpfs-relatime	read-the-first-16-bytes	atime unchanged	2026-11-30T02:08:53.008410+0000 -> 2026-11-30T02:08:53.008410+0000
tmpfs-relatime	read-the-whole-file	atime unchanged	2026-11-30T02:08:53.008775+0000 -> 2026-11-30T02:08:53.008775+0000
```

The first line is the clause about the modify and change times in the flesh:
a file just written has an access time equal to them,
so its first read is recorded.
The second is the same clause reached from the other side:
`utimensat` set the access time an hour back,
which made it older than the change time that same call stamped,
so the next read was recorded.
The third is a file written after its access time,
which is why a unit built inside the last day can never look quiet.

### Reads that do not move the access time

The home dataset's `noatime` mount,
where nothing is recorded and every kind agrees:

```text
zfs-home-noatime	stat	atime unchanged	2026-11-29T21:08:46.368782-0500 -> 2026-11-29T21:08:46.368782-0500
zfs-home-noatime	read-the-first-16-bytes	atime unchanged	2026-11-29T21:08:46.369783-0500 -> 2026-11-29T21:08:46.369783-0500
zfs-home-noatime	read-the-whole-file	atime unchanged	2026-11-29T21:08:46.369783-0500 -> 2026-11-29T21:08:46.369783-0500
zfs-home-noatime	open-and-close-without-reading	atime unchanged	2026-11-29T21:08:46.369783-0500 -> 2026-11-29T21:08:46.369783-0500
zfs-home-noatime	map-and-read-a-page	atime unchanged	2026-11-29T21:08:46.374782-0500 -> 2026-11-29T21:08:46.374782-0500
zfs-home-noatime	map-without-touching-a-page	atime unchanged	2026-11-29T21:08:46.377782-0500 -> 2026-11-29T21:08:46.377782-0500
zfs-home-noatime	open-with-O_NOATIME-and-read	atime unchanged	2026-11-29T21:08:46.379783-0500 -> 2026-11-29T21:08:46.379783-0500
zfs-home-noatime	change then read (the modify-time clause)	atime unchanged	2026-11-29T21:08:46.380782-0500 -> 2026-11-29T21:08:46.380782-0500
zfs-home-noatime	list-a-directory	atime unchanged	2026-11-29T21:08:46.382782-0500 -> 2026-11-29T21:08:46.382782-0500	of the directory inode, getdents64 returned 144 then 144 bytes
zfs-home-noatime	mount flags	ST_NOATIME=True ST_RELATIME=False ST_NODIRATIME=False ST_RDONLY=False
```

And on the three mounts that do record reads,
three kinds that never move an access time:

```text
tmpfs-relatime	stat	atime unchanged	2026-11-30T02:08:53.007770+0000 -> 2026-11-30T02:08:53.007770+0000
tmpfs-relatime	open-and-close-without-reading	atime unchanged	2026-11-30T02:08:53.008820+0000 -> 2026-11-30T02:08:53.008820+0000
tmpfs-relatime	open-with-O_NOATIME-and-read	atime unchanged	2026-11-30T02:08:53.009621+0000 -> 2026-11-30T02:08:53.009621+0000
tmpfs-strictatime	stat	atime unchanged	2026-11-30T02:08:53.068814+0000 -> 2026-11-30T02:08:53.068814+0000
tmpfs-strictatime	open-and-close-without-reading	atime unchanged	2026-11-30T02:08:53.069114+0000 -> 2026-11-30T02:08:53.069114+0000
tmpfs-strictatime	open-with-O_NOATIME-and-read	atime unchanged	2026-11-30T02:08:53.069282+0000 -> 2026-11-30T02:08:53.069282+0000
```

A map counts as reading under `strictatime` even when no page is touched
(`map-without-touching-a-page`,
moved),
because the kernel's `generic_file_mmap` and [`shmem_mmap_prepare`][kernel-shmem-mmap] call `file_accessed` when the
mapping is made.
That is one more file outside ZFS that marks,
and one fewer for a reader that maps a fingerprint instead of reading it.

### Reading ZFS's own clauses, and the arm that would show them

The twenty-four hours are at `zfs_znode_os.c:1400`,
and the session's one recorded read is the only witness this round has of them on ZFS.
The decision record's section "Access times are on for the build folder's dataset since 2026-11-29T19:31:16-05:00"
records it:

```text
a file of the build folder whose access time read 2026-11-18T21:47:56 was read once at 19:31:25,
and its access time then read 2026-11-29T19:31:25.
```

That read happened nine seconds after the property changed,
and the access time it replaced was eleven days old,
so both clauses allowed it and the record cannot say which one did.
What it witnesses is that on that dataset a read is recorded,
which is the half this record needed.
The twenty-four hours clause needs an access time a day old while the modify and change times are older still,
and no userspace call can make one (see "What does not work"),
so showing it needs a dataset whose properties a test may set and a clock a test may move,
which is a rented guest and not this round.

Named as open,
that arm would be:

1.  A guest of the run's own through `mvm`
    (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`),
    with a file-backed pool created inside it,
    so no host pool is in reach.
2.  `zfs create` a dataset,
    `zfs set atime=on` and `zfs set relatime=on` it,
    mount it,
    write one file.
3.  Read it twice a second apart and read its three stamps:
    the first read recorded,
    the second not.
4.  Move the guest's clock past 25 hours (`date --set`,
    which a guest's own clock permits),
    read it again and read the stamps:
    the twenty-four hours clause fires although the modify and change times are older than the access time.
5.  Move the clock back an hour and read again:
    nothing recorded,
    which is the band between one and two days.
6.  Mount the same dataset with the temporary option `strictatime` while the property stays `relatime=on`,
    and read:
    the property's own gate still holds,
    which is the case `zpl_file.c:195` exists for.
7.  Snapshot it,
    read a file through the snapshot's mount point,
    and read a clone of it the same way:
    the suite asserts a snapshot records nothing and a clone does,
    and the guest would show it.

## The three reports nobody had checked

Three statements came from a fork of the coordinating session and had not been checked.
Each is set out here with what became of it.

### Every access time from before the change is stale

The claim:
"Every file's access time until this moment is from before the change,",
so for the first two days after it an old access time says nothing about use.

True,
and for a stronger reason than the sentence gives.
Until `atime=on` was set the mount recorded nothing,
and on a mount that records nothing no read writes an access time at all,
so an access time there is the time the file was written or explicitly stamped.
The `noatime` arm above is what such a mount does to every kind of read.
No file of the build folder was stat'ed to confirm its dates,
deliberately:
the round's rule is that nothing under `~/.cargo` is read,
and one sample would be weaker evidence than the property history
and the mount measurements already give.

The consequence for the cleanup is the sharper half:
an access time older than the change instant is not evidence of disuse,
so the moment a time can be believed is `2026-12-01T19:31:16-05:00`,
two days after the change,
which is when an access time can first be older than two days while also being a time the dataset recorded.

### A tool that reads a file in order to judge it is itself a reader

The claim:
`cargo-shadow`'s own pass reads the head of each unit's first `*.json`,
a dry run included.

True,
and the reader is `package/cargo-shadow/cli/src/lean_unit_reader.rs`.
`fn compiler_in(fingerprint_directory: &Path)` lists the directory,
sorts the `*.json` names and takes the first (`lean_unit_reader.rs:241` to `249`),
then reads its head through `read_head`
(`lean_unit_reader.rs:185`),
which opens the file and reads `FINGERPRINT_HEAD_BYTES`
(512,
`lean_unit_reader.rs:47`) into a buffer:

```rust
    let mut file: fs::File = fs::File::open(path).ok()?;
    let mut buffer: Vec<u8> = vec![0; FINGERPRINT_HEAD_BYTES];
    let count: usize = file.read(&mut buffer).ok()?;
```

What the measurements make of it:
a read of 16 bytes and a read of a whole file are both recorded by a mount that records reads,
and both leave the access time alone only where the day's rule or `noatime` says so.
So the reader marks the unit it judges,
at most once a day,
and a cleanup that judges by access time and reads the files it judges spends its own signal:
after a pass,
every unit it looked at carries an access time of that pass.

The removal's own round then took the other way out,
and its code has landed in this repository since this record's first draft (commit `63fed65186` on `main`,
merged here at `44b5c6a6a9`).
It no longer reads the file it judges:
`fn last_use_beside(fingerprint_json: &Path)` takes the times of the file a reusing build reads
(`lean_unit_reader.rs:210`),
which the units pass never opens,
and the pass says in its own words that the rule therefore "needs no `O_NOATIME` trick"
(`package/cargo-shadow/cli/doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md`).
The mark it judges was left by a build instead of by itself,
which is the sounder of the two answers,
and it makes the `O_NOATIME` advice below a fallback for a reader that has time to make one.

### `touch` cannot age a file, because it moves the change time

The claim:
setting an access time into the past with `touch` moves the file's status-change time to now,
so the next read updates the access time again,
and a test cannot age a file that way.

True,
and it is the second line of the relatime arm,
where `utimensat` set the access time an hour back and the very next read was recorded:

```text
tmpfs-relatime	control: utimensat an hour into the past, then read	atime moved	2026-11-30T01:08:53.007704+0000 -> 2026-11-30T02:08:53.007722+0000	after utimensat 2026-11-30T01:08:53.007704+0000
```

The call left the change time at the moment it ran,
so the access time became older than the change time,
which is a read's licence to record.
A test that wants "an access time a day old and older than nothing else" cannot get there by setting the access time.

## Where this brief's readings were wrong

- "OpenZFS decides this in code of its own and not through the kernel's generic rule" was a guess,
  and it is half right.
  OpenZFS does decide in code of its own,
  and that code is the gate `zpl_iter_read` consults.
  On this machine the kernel's own rule also gates the write,
  because `zfs set relatime=on` reaches the mount through `mount_setattr(2)` and sets the live flag.
  The two rules are the same rule,
  so nothing observable turns on it,
  but a record that said only "ZFS's own code" would misdescribe where the decision sits today.
- "when an updated access time reaches the disk" was a guess.
  It is written into the dataset's system attributes inside the reading operation,
  and it reaches the pool at a transaction group's commit,
  which this round did not measure.
- The brief's reading of the two mounts is right as of its time,
  and the live reading at `2026-11-29T21:00:42-05:00` agrees.
- The brief's `fn compiler_in` description is right,
  with the detail that the read is 512 bytes through `read_head` and not a whole file.
- One reading needs a correction of emphasis and not of fact:
  the page's sentence and the decision record's rule agree,
  and the page is the source of the rule,
  so "two days" here is arithmetic over the page's own words and not a second rule.
- The brief said the run's scratch folder's mount is "the `noatime` arm",
  which is right,
  and it is worth saying that this makes the arm a measurement of a mount that records nothing rather than of
  ZFS as a file system:
  ZFS's own side of the silence is read from the source.

## What a tool that judges by access time must do

Three obligations,
each with the evidence that makes it one.

### Do not read what it judges

The judgement is "nothing read this for a day",
and every read the judge makes is a read.
`cargo-shadow`'s 512-byte fingerprint head is the measured example,
and a reader that must open the file it judges has one flag to open it with:
`O_NOATIME`.
A reader that can choose a file no pass opens,
as the removal's round chose,
does not need the flag at all.
`File::open` takes no flags,
so the shape is `std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOATIME).open(path)`.
A listing of the unit's directory does not mark the files it names,
but it does mark the directory,
so a judgement that reads directory times must open the directory with `O_NOATIME` too,
or accept that it keeps the directory's time fresh.
`O_NOATIME` needs the file's owner or `CAP_FOWNER` ([`fs/namei.c`, line 4289][kernel-noatime-owner]),
which a cleanup running as the build's owner has and a pass running as another account does not.

What it costs:
a reader that does not mark its subjects cannot be audited by them,
so its own trail must be its log.
And the flag is per open,
so a pass that reads through a library which opens the file itself must be told to,
or the library's own open marks the unit.

### Say from which moment an access time can be believed

Two constraints,
both arithmetic,
and both belong in the reader's report and in its refusal:

- the dataset's switch to `atime=on`,
  `2026-11-29T19:31:16-05:00` on this machine,
  because every access time older than it predates any recording;
- two days after that switch,
  `2026-12-01T19:31:16-05:00`,
  because before then no access time can be two days old and still be a time the dataset recorded.

Before the second moment the honest answer is "not yet known" for every unit.
A reader that says "no unit was left unread for a day" before then reports a fact about the
dataset's history and not about the build folder.

### Refuse on a mount that records no reads

[`ST_NOATIME`][kernel-statfs] on a `statfs` of the build folder's root is the test,
and `ST_RELATIME` is what says the day's rule is in force instead.
On `noatime` the judgement is empty:
the measured arm shows every kind of read leaving the access time where it was,
so every unit looks as old as the day it was built.
A reader must say so and stop,
or say which other time it falls back on;
the decision record's "newer of the two times" rule already pairs the access time with the status-change time for the copied-tree case.

### What the removal's builder must know

The removal's round built the rule while this record was being written,
and its code is in this repository at commit `63fed65186` (merged here at `44b5c6a6a9`).
Checked against what this record measured,
that code already carries four of the five points below,
through its own route where its route differs,
and the fifth is the one to keep:

- **It reads nothing it judges,
  by choosing a file no pass reads**:
  the mark is the hash file beside each fingerprint,
  which only a reusing build opens,
  and not the `*.json` head its own reader opens.
  A pass that cannot choose such a file needs `O_NOATIME` on every file and directory it opens,
  in a dry run as much as in a real one.
- **Its bar is two days**,
  derived from the day plus the window in which the file system records at most one read (`UNIT_AGE_BAR_SECONDS`,
  `package/cargo-shadow/cli/src/lean_policy.rs:50`).
- **It refuses until a moment has passed**:
  `AgeRule::recorded_since` is `None` on a mount that records no reads,
  which the pass reports as never recorded,
  and it waits while the bar has not passed since the moment reads were first recorded
  (`lean_age_plan.rs:196` and after).
  The moment this record can name for this machine is `2026-11-29T19:31:16-05:00`,
  and the first moment a removal may be believed is `2026-12-01T19:31:16-05:00`.
- **It refuses on a mount that records no reads**,
  by reading the mount's own options out of `/proc/self/mountinfo`
  (`package/cargo-shadow/cli/src/lean_age_record.rs`),
  which is the same question this record answered with `statfs` and `ST_NOATIME` and a different way to ask it.
- **A unit written inside the last day can never be two days old**,
  because a write moves the modify and change times past the access time,
  and the rule's floor of the newer of the two times keeps it that way.
- One thing no reader can see and this record has measured:
  a read that happened inside the day before a file's last recorded access is invisible,
  so the bar is right and a bar of one day would be wrong by up to a day and 0.999 s.

## Verified workarounds

### A judge that reads without marking: `O_NOATIME`

What it stores or changes:
nothing.
The read happens and the access time is left alone,
which the measured arms show on every mount:
`open-with-O_NOATIME-and-read` unchanged in all four,
while `read-the-first-16-bytes` moved in the strictatime arm.

What it gives up:
the file must be owned by the caller or the caller must be capable
([`fs/namei.c`, line 4289][kernel-noatime-owner]),
so a cleanup running as another account cannot use it;
and the flag is per open,
so a library that opens the file itself must be given it too.

### A judge that only stats: no read at all

`stat(2)` moves no access time on any of the four mounts,
and the source says why:
`fs/stat.c` has no call to `file_accessed` or `touch_atime` outside `readlinkat`,
and `do_dentry_open` has none.
A pass that lists names and stats them marks the directories it lists and nothing else.

What it gives up:
it cannot read a fingerprint,
so a judgement that needs the fingerprint's content must read it and then needs `O_NOATIME`.

### Keep the property and change the judgement

An access time under `relatime` is at most a day behind,
so a two-day rule is the price of keeping the property.
Turning `relatime` off,
or mounting `strictatime`,
records every read and writes metadata on every read,
which is the write traffic the property exists to avoid:
the page's own reason for `atime=off` is that it "can result in significant performance gains".
The measured arms show which side of that trade each mount is on:
the strictatime arm moved the access time on every read of a file,
the relatime arm on one of nine kinds after the file existed.

## What does not work

- **Aging a file with `touch` or `utimensat` so a test can watch the twenty-four hours.**
  Measured:
  the call stamps a change time of now,
  so the next read is recorded,
  which is the third report in section `What does not work`.
  The test learns the modify-time clause and never the day.
- **A time namespace to reach the day.**
  Measured:
  `unshare --user --map-root-user --time --monotonic=-86400 --boottime=-86400 --fork` answered
  `failed to write to /proc/self/timens_offsets: Numerical result out of range` on this host
  (`CLOCK_MONOTONIC` was 56942.154 s,
  so an offset of a day left it negative),
  and the source says why:
  the offset is added to the clock and must stay inside the kernel's range
  ([`kernel/time/namespace.c`, lines 296 to 308][kernel-timens-range]),
  and only `CLOCK_MONOTONIC`
  and `CLOCK_BOOTTIME` can be offset at all ([lines 285 to 294][kernel-timens-clocks]),
  while an access time and the rule's `now` come from the real-time clock
  ([`fs/inode.c`, `current_time`, line 2441][kernel-current-time]).
  A guest whose clock a test may set is the reachable route,
  and it is the open arm.
- **Reading a little to avoid being counted.**
  Measured:
  16 bytes moves the access time exactly as a whole file does,
  because `zpl_iter_read` calls `zpl_file_accessed` after any successful read.
- **Racing two reads inside one tick to see an update.**
  Measured,
  and it is why the harness waits:
  a stamp equal to the one already recorded is skipped ([`fs/inode.c`, line 2307][kernel-atime-needs-update]),
  and this host's coarse clock advances once per tick,
  so a second access inside the same tick leaves the access time unchanged on a mount that records every access
  (`doc/troubleshooting/openzfs-file-times-advance-in-one-millisecond-steps.md`).
- **Reading through a snapshot to test the rule.**
  ZFS's own suite asserts the opposite
  ([`tests/zfs-tests/tests/functional/atime/root_relatime_on.ksh`, lines 36 to 77][zts-root-relatime],
  whose header says the access time "is updated when first read but not on second" for a file system
  and a clone but that "To snapshot,
  it is unavailable",
  and [`atime_common.kshlib`, lines 44 to 73][zts-atime-common],
  which is the check itself),
  and the kernel gives the reason:
  `touch_atime` returns early when the superblock's write lock cannot be taken,
  which a read-only superblock refuses ([`fs/inode.c`, line 2321][kernel-touch-atime]).
- **`mount -o strictatime` on the host to get a mount that records everything.**
  Not run:
  it changes a mount the owner uses,
  and this round changes nothing on this machine outside its worktree and its scratch folder.
- **Setting the dataset's `relatime` off so that one day would be enough.**
  Not run,
  for the same reason,
  and it is the wrong direction:
  it turns a day's delay into a metadata write on every read.

## Upstream filing decision

Nothing is filed and nothing is recommended for filing;
the decision is the owner's.

### Checked before drafting: `.out-of-scope/`

The directory exists (`.out-of-scope/`) and its entries are `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md` and `typescript-project-references.md`.
None covers OpenZFS,
ZFS properties,
file times or build-folder cleanup:
a search of the folder for `build folder`,
`.cargo/build` and "by age" found nothing.
So no exemption applies,
and the gate below decides.

### The six constraints, one by one

For the behaviour:
`relatime` recording at most one read a day is what the page says and what the code does,
so there is no behaviour defect,
and constraint 1 fails for the behaviour.
No prototype of a behaviour fix exists,
for that reason.

What remains is the page's wording,
and the constraints are walked for that.

1.  **Is it really upstream's fault?**
    For wording,
    weakly yes.
    The page states the rule correctly and completely;
    what it does not state is the consequence a reader needs before trusting an access time as an age.
    That is a documentation improvement and not a defect,
    and a reader who wants the number can derive it in one step from the page's own sentence.
2.  **Can upstream fix it?**
    Yes,
    in the page's own source with a sentence;
    nothing architectural stands in the way,
    and the prototype under "The draft about the page's wording" is that sentence.
3.  **Are they supporting this use case?**
    Partly.
    The property is documented and tested,
    and issue #15589 is a user asking for exactly the "which files have not been accessed in the last 30
    days" judgement and being pointed at `relatime`.
    OpenZFS does not document judging staleness by access time as a supported use,
    so this constraint is a soft yes at best.
4.  **Would the repo welcome our contribution?**
    No ban found.
    `.github/CONTRIBUTING.md`,
    `.github/PULL_REQUEST_TEMPLATE.md`,
    `.github/ISSUE_TEMPLATE/bug_report.md`,
    `.github/ISSUE_TEMPLATE/feature_request.md` and `.github/ISSUE_TEMPLATE/config.yml` were read:
    the tracker takes bug reports and feature requests,
    blank issues are off,
    and a search of those files for AI-assistance,
    LLM or machine-generated text found nothing,
    so there is no disclosure rule to follow and no ban to record.
    Man page text goes through ordinary pull requests,
    and `man/man7/zfsprops.7` appears in the file lists of such pull requests (#13614 among them).
5.  **Will they likely fix it?**
    No signal against and no signal for.
    The thread of #15589 already
    holds a reader saying the paragraph did not convey the effect to him and an answer naming
    `relatime` and its hardcoded 24 hours,
    which is where a wording change would land.
    This constraint is not a fail,
    and that thread is also why an addition has to be more than "this paragraph is unclear".
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes,
    for the wording:
    the diff in section `The six constraints, one by one` is two lines in `man/man7/zfsprops.7`,
    it renders in the right paragraph under `groff -mandoc -Tutf8`,
    and it changes no code.

### Duplicate search

Run on 2026-11-29 from 21:03:09 to 21:03:25 with `gh search issues` and `gh search prs` against `openzfs/zfs`,
open and closed,
with these queries and these results:

```text
issues open   "relatime"              10 results, none a duplicate
issues closed "relatime"              10 results, none a duplicate
issues open   "atime 24 hours"        no results
issues closed "atime 24 hours"        one unrelated result (#24, zpios, 2010)
issues open   "atime is not updated"  no results
issues closed "access time relatime"  no results
issues open   "atime"                 10 results, two near misses below
issues open   "access time"           10 results, none a duplicate
issues open   "norelatime"            1 result, #15589
issues open   "noatime"               10 results, none a duplicate
prs    open   "relatime"              2 results, neither a duplicate
prs    closed "relatime"              10 results, none a duplicate
prs    open   "atime"                 10 results, none a duplicate
```

Two results are near misses,
and both were read in full:

- #18325,
  open since 2026-03-14,
  "`readdir` vs `atime` behavior on Linux vs FreeBSD":
  a directory listing raises the dataset's `written` on Linux and not on FreeBSD.
  That is the directory-listing half of "which reads move the time",
  and not this record's question;
  its Linux side matches what was measured here,
  `iterate_dir` calling `file_accessed`.
- #15589,
  open since 2023-11-27,
  "Feature request:
  customizable granularity for atime":
  the thread names `relatime` as the existing middle ground,
  a maintainer states that the 24-hour interval is hardcoded,
  and one reader records that the paragraph did not convey the effect to him.
  Nothing in it is about the consequence for judging staleness,
  which is what a wording change would add,
  and nothing in it is something this record could correct.

So no duplicate report exists for the behaviour,
and the wording question has a thread to land on.

### Work in progress

Searched on 2026-11-29 at 21:03:25,
with what each query returned:

- `gh search prs --state open -- "atime"` returned #19626 ("Linux:
  keep the saved atime state current"),
  #19249 ("Linux:
  Restore explicit access times during ZIL replay") and #9850 (lazytime),
  among others.
  #19626 changes how a temporary `atime` mount option is reported and not the rule;
  #19249 restores access times during ZIL replay,
  which touches the same metadata and not the decision.
  Both were read,
  and neither changes `zfs_relatime_need_update`.
- #19674 ("mount:
  preserve positive temporary mount overrides") and #19599 (a ZFS test suite check of
  delegated mount properties) touch the mount-option path that `mount_setattr(2)` walks.
  Maintainer work on `module/os/linux/zfs/zfs_vfsops.c`,
  the file whose callbacks carry the property,
  is therefore live;
  it is not work on the rule.
- No open pull request,
  branch or comment claims the rule's behaviour or the page's wording.

### A trust or blocklist system

The repository was searched on 2026-11-29 at 21:04:42 at commit
`71a9f9578616a90c3c14bb59629fb4d31bfd68d1` for a trust or blocklist system:

- `.github/` was listed whole,
  its workflows directory included,
  and searched for `vouch`,
  `blocklist`,
  `deny list`,
  `trusted users`,
  `AI-generated`,
  `AI assistance`,
  `ChatGPT` and `LLM`;
  no hit;
- the same search over `.github/CONTRIBUTING.md`,
  `README.md` and the issue and pull request templates found nothing;
- the repository root holds no `VOUCHED` file or equivalent list.

So no trust or blocklist system of this repository's own was found.
That is a statement about this commit and this day:
the skill asks the filer to check the live repository again on the day of posting,
and this record does not attempt to survey aggregate lists other projects keep.

### The risk to the poster

Filing anything puts a real person's account in front of strangers,
and OpenZFS's tracker is large
and busy.
The risks that bear on this draft:

- an agent-written report that a maintainer judges low-effort is the case trust and blocklist systems exist for,
  and a wording suggestion on a page that is already correct is easy to read as noise,
  above all beside #15589,
  where the same paragraph was discussed;
- a denouncement can follow a person to other projects,
  and other people may see it;
  it is not private and cannot be undone;
- the evidence here,
  a source trace,
  three measurements and a rendered prototype,
  lowers that risk
  and does not remove it.

No recommendation to file is made.
What the record would need before one:
the two-day consequence shown on a ZFS dataset in a guest,
the page read on the other maintained release lines,
and the owner's decision.

### Readiness check

Run on 2026-11-29 against the tag `zfs-2.4.4` and the Linux 7.3.6 rule.
Each item says what was observed,
and the items that did not run say so.

1.  **Reproduce on the latest release and every other maintained line.**
    Not run as a reproduction:
    there is no failure to reproduce,
    only a reading of the rule.
    The rule was read at the tag `zfs-2.4.4`,
    the release installed here.
    Other release lines were not read,
    so whether 2.2 and 2.3 say the same in their pages is unchecked.
2.  **Read prior art in the code the change touches.**
    Done:
    #13614 ("Relatime:
    set on by default",
    merged 2022-08-12) changed the default to on and the page's sentence with it;
    #16393 ("Linux:
    mount.zfs(8) didn't propagate dataset properties into mount options",
    merged 2024-07-28) is the mount-option path;
    #15589's thread holds the reading complaint.
    None records a decision against stating the consequence.
3.  **Fit the target's intake.**
    Read:
    `.github/ISSUE_TEMPLATE/bug_report.md` requires distribution,
    kernel,
    architecture and OpenZFS versions,
    a problem statement,
    a reproduction and logs;
    `feature_request.md` exists and blank issues are off.
    A wording change is a pull request and follows `.github/PULL_REQUEST_TEMPLATE.md`,
    whose sections were read.
    A field only the poster can answer:
    the checklist's statement that the contributor ran the change's tests,
    since man page text has no test beyond rendering it.
4.  **Read what automation does to a new filing.**
    Read:
    `.github/no-response.yml` and `.github/stale.yml` exist,
    so an idle issue is nudged or closed by automation,
    and `.github/workflows/labels.yml` labels filings by path.
    No workflow that closes filings from a trust list was found.
5.  **Re-run the duplicate,
    work-in-progress and trust searches on the day.**
    Done for 2026-11-29,
    with the queries recorded in section `Readiness check`.
    They were not re-run for a later day because nothing is posted.
6.  **Run the draft's reproduction exactly as written.**
    There is no reproduction:
    the draft's claim is about a sentence.
    What was run is the render of the prototype,
    under "The draft about the page's wording".
7.  **Make the reproduction runnable by others.**
    Not done,
    and not applicable:
    no repository,
    no workflow,
    and no failure a red run would show.
8.  **State the verdict with its evidence.**
    The verdict is nothing to file,
    by the round's own rule
    and by the owner's authority,
    with the draft kept as a record.

### The draft about the page's wording, do not file

The prototype was made in the disposable clone of the tag under the run's scratch folder,
whose `origin` was checked to be `openzfs/zfs` at `zfs-2.4.4` (`git describe --tags` answered `zfs-2.4.4`)
before the edit,
and whose push URL was set to `DISABLED` before anything else ran there.
The patch,
saved beside the run's logs as `man-page-wording-prototype.patch` and quoted in full here:

```diff
--- a/man/man7/zfsprops.7
+++ b/man/man7/zfsprops.7
@@ -1714,6 +1714,8 @@ are equivalent to the
 and
 .Sy norelatime
 mount options.
+A read is therefore recorded at most once a day, so an access time more than
+two days old is the first that shows nothing read the file within the last day.
 .It Sy reservation Ns = Ns Ar size Ns | Ns Sy none
 The minimum amount of space guaranteed to a dataset and its descendants.
 When the amount of space used is below this value, the dataset is treated as if
```

Rendered with `groff -mandoc -Tutf8 man/man7/zfsprops.7`,
the paragraph now ends
(these three lines are the renderer's own,
spacing and all):

```text
       the  relatime and norelatime mount options.  A read is therefore recorded
       at most once a day, so an access time more than two days old is the first
       that shows nothing read the file within the last day.
```

The clone's working tree was restored to the tag afterwards
(`git restore --no-enforce-worktree -- man/man7/zfsprops.7`,
after which `git status --short` printed nothing),
so the clone holds no edit and the line numbers cited above are the tag's.

Draft,
marked do not file:

~~~md
zfsprops(7): say what relatime's once-a-day record means for an access time

The relatime paragraph states the rule and leaves its consequence to the reader:

  Access time is only updated if the previous access time was earlier than the
  current modify or change time or if the existing access time hasn't been
  updated within the past 24 hours.

Because a read is recorded at most once a day, a reader who treats an access time
as "when was this file last used" cannot tell a day of quiet from a file read a
minute ago. One sentence says so, and makes the property usable for the
judgement users already make with it, which is the one in #15589's thread
("which files have not been accessed in the last 30 days").

Diff, against man/man7/zfsprops.7 at zfs-2.4.4:

  +A read is therefore recorded at most once a day, so an access time more than
  +two days old is the first that shows nothing read the file within the last day.

The rule itself is in the kernel module, not the page: zfs_relatime_need_update
(module/os/linux/zfs/zfs_znode_os.c:1381), with the twenty-four hours at line
1400. The kernel's own copy of the same rule is fs/inode.c:2122 in Linux 7.3.6,
whose day is at line 2147. Nothing here asks for a behaviour change.

Rendered with groff -mandoc -Tutf8 after the change:

       the  relatime and norelatime mount options.  A read is therefore recorded
       at most once a day, so an access time more than two days old is the first
       that shows nothing read the file within the last day.
~~~

The draft's own copies of the source claims,
each link opened in `agent-browser` in this round
and confirmed to land on the quoted line:
[zfs_relatime_need_update][znode-relatime],
[the twenty-four hours][znode-day],
[the kernel's copy][kernel-relatime],
[its day][kernel-day].

## What this rests on

Each claim and its basis,
so a reader can tell a measurement from a reading.

- **The rule is decided in OpenZFS's own code and mirrors the kernel's** and **an access time is
  written into the dataset's system attributes inside the read**:
  read from [zfs_znode_os.c:1376 to 1403][znode-relatime],
  [zpl_file.c:195 to 242][zpl-file-accessed],
  [zpl_super.c:84 to 97][zpl-super-dirty-inode] and [zfs_vnops_os.c:4022 to 4149][zfs-dirty-inode].
  The pool's commit timing is ZFS's transaction model and was not measured.
- **The rule reaches the live mount's own flag**:
  read from [libzfs_mount_os.c:459 to 520][libzfs-atime-attr],
  [libzfs_dataset.c:2026 to 2033][libzfs-dataset-setattr],
  [zfs_ioctl.c:2805 to 2822][zfs-ioctl-namespace] and `fs/namespace.c:4634`;
  confirmed live by `statfs` printing `ST_RELATIME=True` for the build folder's root at `2026-11-29T21:00:42-05:00`.
- **A read of 16 bytes,
  a read of a whole file and a map each move the access time where the mount records reads,
  and `stat`,
  an open without a read,
  and `O_NOATIME` move nothing anywhere**:
  measured on four mounts,
  output quoted under Verification.
- **A directory listing moves the directory's access time and no file's**:
  measured through `getdents64(2)` with the tick waited out,
  and read from [fs/readdir.c:117][kernel-readdir] and [zpl_file.c:97 to 113][zpl-iterate].
- **A read after a write is always recorded**:
  measured (`change then read (the modify-time clause)`),
  and read from the modify-time clause at [zfs_znode_os.c:1392][znode-relatime] and [fs/inode.c:2134][kernel-relatime].
- **`cargo-shadow`'s reader opens and reads the fingerprint head,
  and a dry run takes the same path**:
  read from `package/cargo-shadow/cli/src/lean_unit_reader.rs:185` to `252`.
  The dry-run claim rests on the reader being the pass's only source of units;
  the round building the removal owns that check.
- **The page's sentence and the code agree**:
  read from [man/man7/zfsprops.7:1697 to 1716][zfsprops-relatime] at the tag,
  from the installed page,
  and from the code quoted under Root cause.
- **A snapshot records nothing**:
  read from [the ZFS suite's own test][zts-root-relatime] and its [check][zts-atime-common],
  and from `touch_atime`'s write-lock check at `fs/inode.c:2321`.
  Not measured here.
- **The host's tick and stamp behaviour**:
  from `doc/troubleshooting/openzfs-file-times-advance-in-one-millisecond-steps.md`,
  relied on only for why the harness waits out a tick.

## What is not claimed

- Nothing was measured on a ZFS dataset whose properties a test may set,
  and the twenty-four hours clause was not exercised.
  The open arm above is what would do it.
- Nothing under `~/.cargo` was read,
  stat'ed or sampled.
  What is written about that dataset comes from the property history in the decision record,
  from `statfs` on its root,
  and from the source.
- Snapshots,
  clones and send and receive were not measured.
  What is written about them is read from ZFS's suite and from `touch_atime`'s read-only check.
- The moment a pool writes an updated access time to disk was not measured;
  only the code path that puts it into the dataset's metadata is cited.
- The container arms ran one container with three mounts,
  `--cpus=1`,
  `--memory=256m` and `--pids-limit=64`.
  Nothing in this record uses their timing,
  and none of them says anything about this host's throughput.
- The comparison of this host's kernel against the 7.3.6 release tree is by version,
  `7.3.6-3-cachyos` against "Linux 7.3.6";
  the host's own patched file is not in evidence.

## Open questions

- Whether the cleanup should carry the two-day threshold,
  or the dataset's switch instant and a refusal before `2026-12-01T19:31:16-05:00`,
  or both.
  Both are in "What a tool that judges by access time must do",
  and the choice is the owner's.
- Whether the wording draft is worth filing.
  Its constraint 3 is a soft yes,
  the page is already correct,
  and the thread at #15589 is where it would land.
- Whether ZFS's per-dataset gate and the mount's own flag can disagree in a way that matters here.
  They are the same rule today,
  and a future change to one of them is the case to watch.

[znode-relatime]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_znode_os.c#L1376-L1403
[znode-day]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_znode_os.c#L1400
[spl-gethrestime]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/include/os/linux/spl/sys/time.h#L69-L72
[zpl-file-accessed]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_file.c#L195-L212
[zpl-iter-read]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_file.c#L215-L242
[zpl-iterate]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_file.c#L97-L113
[zpl-mmap]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_file.c#L375-L395
[zpl-super-dirty-inode]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_super.c#L84-L97
[zfs-dirty-inode]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L4022-L4095
[zfs-inactive-flush]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L4131-L4149
[zfs-vfsops-callbacks]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vfsops.c#L123-L146
[zfs-vfsops-register]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vfsops.c#L307-L308
[zfs-ioctl-namespace]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/zfs_ioctl.c#L2805-L2822
[libzfs-dataset-setattr]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/lib/libzfs/libzfs_dataset.c#L2026-L2033
[libzfs-atime-attr]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/lib/libzfs/os/linux/libzfs_mount_os.c#L459-L468
[libzfs-mount-setattr-call]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/lib/libzfs/os/linux/libzfs_mount_os.c#L512-L520
[zfs-prop-relatime-default]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zcommon/zfs_prop.c#L500-L502
[zfsprops-relatime]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/man/man7/zfsprops.7#L1697-L1716
[zts-root-relatime]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/tests/zfs-tests/tests/functional/atime/root_relatime_on.ksh#L36-L77
[zts-atime-common]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/tests/zfs-tests/tests/functional/atime/atime_common.kshlib#L44-L73
[kernel-relatime]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/inode.c#L2122-L2153
[kernel-day]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/inode.c#L2147
[kernel-atime-needs-update]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/inode.c#L2277-L2310
[kernel-touch-atime]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/inode.c#L2313-L2342
[kernel-file-accessed]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/include/linux/fs.h#L2278-L2282
[kernel-readdir]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/readdir.c#L117
[kernel-filemap-mmap]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/mm/filemap.c#L4040-L4048
[kernel-noatime-owner]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/namei.c#L4289-L4291
[kernel-timens-range]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/kernel/time/namespace.c#L296-L308
[kernel-timens-clocks]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/kernel/time/namespace.c#L285-L294
[kernel-current-time]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/inode.c#L2441
[kernel-statfs]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/statfs.c#L14-L35
[kernel-namespace-relatime]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/namespace.c#L4634
[kernel-stat]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/stat.c#L560-L600
[kernel-stat-readlink]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/stat.c#L586
[kernel-do-dentry-open]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/open.c#L934
[kernel-filemap]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/mm/filemap.c
[kernel-filemap-read]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/mm/filemap.c#L2907
[kernel-filemap-direct]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/mm/filemap.c#L3002
[kernel-filemap-splice]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/mm/filemap.c#L3170
[kernel-shmem-mmap]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/mm/shmem.c#L2965-L2975
