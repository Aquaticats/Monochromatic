# OpenZFS 2.4.4 makes `linkat` of an unnamed temporary file wait for a whole transaction-group sync, so a Qt 6 program that saves through `QSaveFile` stalls on a busy pool

Unapproved and non-final.
Written 2026-11-29T20:59:14-05:00 by the coordinating session,
from measurements it made on this machine on 2026-11-29 between 20:32 and 20:58 (-05:00).
The upstream part,
the six constraints and the answers to what the first version left open
were added on 2026-11-29 between 21:20 and 22:35 (-05:00) by a second round,
whose measurements are the block stamped 2026-11-29T22:03:56-05:00.
The wait is not new in 2.4.4:
it arrived with `O_TMPFILE` in 0.7.0 and stands in every release and branch this round read,
namely 0.7.0,
0.8.6,
2.0.7,
2.1.0,
`zfs-2.2-release`,
2.3.9,
2.4.4 and `master`.
The owner has not declared it complete.
Open:
a prototype of the fix,
which needs a ZFS this repository may change (see "The six constraints",
constraint 6),
and the pool's syncs taking seconds under round load,
which is what a save under the home dataset still waits for.

Spectacle itself was removed from this machine at 2026-11-29T21:17:33-05:00,
by the owner's choice,
and LumineCapture took its keys.
Traced at about 21:19,
LumineCapture saves with a plain `O_CREAT|O_EXCL` open and no `linkat`,
so its saves do not wait here;
every Qt program that saves through `QSaveFile` still does.
What was done:
section "Spectacle removed:
LumineCapture for screenshots,
OBS for recordings" of
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.

## Symptom

The owner:
"Spectacle has extremely low perf.
I am suspecting it's because we're using the old garbage nvme as zram writeback."
Asked which part was slow,
the owner chose "Opening it":
the window or the capture overlay took long to appear.

Nothing prints an error.
The kernel charged Spectacle's cgroup 365 seconds of I/O stall in the first 512 seconds of one process's life
(`io.pressure` of `app-org.kde.spectacle.service`,
read at 20:32:38),
while about forty agent rounds were building on the same pool.

## Root cause

Three facts meet.

### Qt names an unnamed temporary file with `linkat`

`QSaveFile` writes to a temporary file and renames it over the target in `commit()`,
and it builds that temporary file on the same engine `QTemporaryFile` uses,
`QTemporaryFileEngine`
([`src/corelib/io/qsavefile.cpp`, lines 113 to 148][qt-qsavefile-engine]):

```cpp
// qtbase v6.12.1, src/corelib/io/qsavefile.cpp, lines 113 to 148
    const char *directWriteReason = nullptr;
    ...
    fileEngine.reset(new QTemporaryFileEngine(&finalFileName,
                                              QTemporaryFileEngine::Win32NonShared));
```

KDE's settings code saves through exactly that class.
`KConfig`'s INI backend hands the new file to `QSaveFile`
([`src/core/kconfiginibackendreader_p.h`, lines 250 to 251][kconfig-qsavefile],
KDE's `kconfig` at commit `3dfaa0f799b75a0d07c9bbfdbeadb04a10940cc4`):

```cpp
// kconfig, src/core/kconfiginibackendreader_p.h, lines 250 to 266
    if (createNew) {
        QSaveFile file(filePath());
        if (!file.open(QIODevice::WriteOnly)) {
```

That engine opens an unnamed file with `O_TMPFILE`
([`src/corelib/io/qtemporaryfile.cpp`, line 256][qt-tmpfile]) and gives the file its name with `linkat`
([lines 426 to 442][qt-linkat]):

```cpp
// qtbase v6.12.1, src/corelib/io/qtemporaryfile.cpp, line 256 and lines 426 to 442
    file = QT_OPEN(p, O_TMPFILE | QT_OPEN_RDWR | QT_OPEN_LARGEFILE,

bool QTemporaryFileEngine::materializeUnnamedFile(const QString &newName, QTemporaryFileEngine::MaterializationMode mode)
{
    Q_ASSERT(isUnnamedFile());

#ifdef LINUX_UNNAMED_TMPFILE
    Q_D(QFSFileEngine);
    const QByteArray src = "/proc/self/fd/" + QByteArray::number(d->fd);
    auto materializeAt = [=](const QFileSystemEntry &dst) {
        return ::linkat(AT_FDCWD, src, AT_FDCWD, dst.nativeFilePath(), AT_SYMLINK_FOLLOW) == 0;
```

Qt documents the unnamed file as a feature of `QTemporaryFile` on Linux
([lines 617 to 621][qt-unnamed-doc]):

```cpp
// qtbase v6.12.1, src/corelib/io/qtemporaryfile.cpp, lines 617 to 621
    \note On Linux, QTemporaryFile will attempt to create unnamed temporary
    files. If that succeeds, open() will return true but exists() will be
    false. If you call fileName() or any function that calls it,
    QTemporaryFile will give the file a name, so most applications will
    not see a difference.
```

### OpenZFS makes that `linkat` wait for the transaction group

An unnamed file's creation is not written to the intent log,
so `zfs_link` waits for the sync instead,
on every dataset whose `sync` property is not `disabled`
([`module/os/linux/zfs/zfs_vnops_os.c`, lines 3706 to 3722][zfs-link-wait];
`is_tmpfile` is set at [lines 3553 to 3554][zfs-is-tmpfile] from a link count of zero):

```c
// OpenZFS zfs-2.4.4, module/os/linux/zfs/zfs_vnops_os.c, lines 3706 to 3722

    zfs_dirent_unlock(dl);

    if (error == 0) {
        if (!is_tmpfile && zfsvfs->z_os->os_sync == ZFS_SYNC_ALWAYS)
            error = zil_commit(zilog, 0);

        if (is_tmpfile && zfsvfs->z_os->os_sync != ZFS_SYNC_DISABLED) {
            txg_wait_flag_t wait_flags =
                spa_get_failmode(dmu_objset_spa(zfsvfs->z_os)) ==
                ZIO_FAILURE_MODE_CONTINUE ? TXG_WAIT_SUSPEND : 0;
            error = txg_wait_synced_flags(
                dmu_objset_pool(zfsvfs->z_os), txg, wait_flags);
            if (error != 0) {
                ASSERT3U(error, ==, ESHUTDOWN);
                error = SET_ERROR(EIO);
            }
        }
    }
```

The code in section `OpenZFS makes that linkat wait for the transaction group` the wait gives the reason in a comment
([lines 3682 to 3690][zfs-no-zil]):

```c
// OpenZFS zfs-2.4.4, module/os/linux/zfs/zfs_vnops_os.c, lines 3682 to 3690
            /*
             * tmpfile is created to be in z_unlinkedobj, so remove it.
             * Also, we don't log in ZIL, because all previous file
             * operation on the tmpfile are ignored by ZIL. Instead we
             * always wait for txg to sync to make sure all previous
             * operation are sync safe.
             */
```

### The wait is not new in 2.4.4

The wait arrived with `O_TMPFILE` support,
commit `ace1eae84cca8579596f46262d99df19f6d7e963`,
"Add support for O_TMPFILE",
dated 2016-11-04T17:46:40Z by Chunwei Chen,
and its message says why
([the commit][zfs-otmpfile-commit]):

```text
We also add support for linkat(2) to link tmpfile. However, since all previous
file operation will skip ZIL, we force a txg_wait_synced to make sure we are
sync safe.
```

That commit is in 0.7.0,
where the wait is unconditional
([`module/zfs/zfs_vnops.c`, lines 4089 to 4090][zfs-0.7.0-wait]):

```c
// OpenZFS zfs-0.7.0, module/zfs/zfs_vnops.c, lines 4089 to 4090
	if (is_tmpfile)
		txg_wait_synced(dmu_objset_pool(zfsvfs->z_os), txg);
```

The escape through `sync=disabled` is newer;
by 2.4.4 the condition reads `is_tmpfile && zfsvfs->z_os->os_sync != ZFS_SYNC_DISABLED`,
and the same condition stands in the release branches `zfs-2.2-release`
([lines 3645 to 3646][zfs-2.2-wait]),
`zfs-2.3.9` ([lines 3701 to 3702][zfs-2.3.9-wait]),
`zfs-2.4.4`,
and `master` ([commit `a45cdc032be8e084b31d4a046fa60c179f6870cb`, lines 3792 to 3802][zfs-master-wait]).
No release removed the wait;
the condition around it changed once,
when the `sync=disabled` escape was added,
and later commits changed the error handling and the suspend flag
(see "Whether newer releases changed the wait").

### What one sync costs on this pool

On a loaded pool a sync takes seconds.
Read at 20:50:33,
the pool's last transaction groups
(`/proc/spl/kstat/zfs/<pool>/txgs`:
seconds open,
seconds syncing,
MiB written):

```text
txg 306257: open 1.42 quiesce 0.00 wait 0.00 sync 2.14 | 1283 MiB
txg 306258: open 2.16 quiesce 0.00 wait 0.00 sync 1.06 | 1160 MiB
txg 306259: open 2.05 quiesce 0.00 wait 0.00 sync 3.61 | 1119 MiB
txg 306260: open 3.61 quiesce 0.00 wait 0.00 sync 1.80 | 2362 MiB
txg 306261: open 1.90 quiesce 0.00 wait 0.00 sync 0.91 | 935 MiB
txg 306262: open 1.89 quiesce 0.00 wait 0.00 sync 9.85 | 1016 MiB
txg 306263: open 9.85 quiesce 0.00 wait 0.00 sync 1.33 | 2223 MiB
txg 306264: open 2.47 quiesce 0.00 wait 0.00 sync 1.04 | 1071 MiB
txg 306265: open 5.06 quiesce 0.00 wait 0.00 sync 4.92 | 619 MiB
txg 306266: open 4.92 quiesce 0.00 wait 0.00 sync 3.77 | 576 MiB
txg 306267: open 4.20 quiesce 0.00 wait 0.00 sync 26.15 | 392 MiB
txg 306268: open 26.15 quiesce 0.00 wait 0.00 sync 12.61 | 1176 MiB
```

So each file a Qt program saves cost one sync,
up to 26 seconds here,
and a program that saves several while it starts takes minutes to appear.
Measured again at 22:04 with the harness in section `What one sync costs on this pool`,
one `linkat` of a 4 KiB unnamed file waited 31.1 seconds
("Verification",
the run stamped 2026-11-29T22:03:56-05:00),
the pool's syncs having come back to seconds by then ("Verified workarounds").

### Where Spectacle waited, read from the kernel

A watcher ran from 20:49:08 to 20:50:52 while the owner opened a Spectacle that had been running for 1497 s,
and wrote sixty records,
one for every second between 20:49:47 and 20:50:52 in which the process's cgroup gained more than 200 ms
of I/O stall or held a thread in uninterruptible wait.
or held a thread in uninterruptible wait.
Fifty-seven of the sixty records held one thread in that wait,
one record held three,
and two held none,
which is sixty thread-slots over those sixty-five seconds.
Of the fifty-eight thread stacks it could read:

- fifty-three were in `cv_wait_common < txg_wait_synced_flags < zfs_link < zpl_link < vfs_link < filename_linkat`,
  the wait this record is about;
- three were in `__cv_timedwait_common < zio_wait < dmu_buf_hold_array_by_dnode < dmu_read_impl < dmu_read < zfs_fillpage`,
  a page of a program file read from the pool;
- two were in `submit_bio_wait < swap_bdev_submit_read < swap_read_submit < swapin_sync < do_swap_page`,
  a page coming back from swap.

The other two thread-slots were in the record stamped 20:50:39,
which counted three threads in that wait and printed one stack:
`/proc/<pid>/task/<tid>/stack` answered with nothing for the other two.

### Two readings that were wrong

The first reading followed the owner's suspicion and blamed swap.
At 20:35 Spectacle had 130 MiB resident and 2773 MiB in swap,
and the session told the owner its memory was being pushed out wholesale.
That was true and was not the cause:
at 20:32:38,
with the 365 seconds of stall already charged,
the same process had 2796 MiB resident and 118 MiB in swap.
The stall came before the swap-out.

The second was the count of the watcher's records.
The first version of this record called the sixty records
"sixty samples of a thread in uninterruptible wait" and gave fifty-three,
three and two as its three stacks,
which accounts for fifty-eight threads and not sixty.
Re-counted from the watcher's own output on 2026-11-29 at 21:57,
the sixty records hold sixty thread-slots,
of which fifty-eight carry a readable stack.
The count of the three stacks was right;
the sentence that introduced them was not,
and the two unreadable stacks were not named.

## Verification

### Versions under test

- OpenZFS `2.4.4-1` (`/sys/module/zfs/version`),
  source read at tag `zfs-2.4.4`,
  commit `71a9f9578616a90c3c14bb59629fb4d31bfd68d1`.
- `qt6-base 6.12.1-1`,
  source read at tag `v6.12.1`,
  commit `5af1a37e31a869cd6eb8a73d82e2c71a450e6634`.
- `spectacle 1:6.8.3-1.1`.
- Linux `7.3.6-3-cachyos`.

### Harness

It saves a 4 KiB file both ways in each folder it is given and times each step.
Neither way calls `fsync`.
It reads the number of rounds from its first argument and the folders from the rest,
so a run is `python3 <this file> <rounds> <folder>...`.

```python
# time-saving-a-file-the-way-qt-does.py
# Saves a small file two ways in each folder given and times every step:
#   "unnamed, then linked": open(folder, O_TMPFILE), write, linkat() to give it a name. Qt's QSaveFile and
#       QTemporaryFile do this on Linux, so every KDE program saves settings and files this way.
#   "named, then renamed": create a named temporary file, write, rename() over the target: the older way.
# Neither arm calls fsync. Each folder gets a few rounds, the two ways alternating. The files it makes are
# removed by their literal names at the end of each round.
import os, sys, time, datetime
rounds = int(sys.argv[1]); folders = sys.argv[2:]
AT_FDCWD = -100; AT_SYMLINK_FOLLOW = 0x400
def now(): return datetime.datetime.now().astimezone().isoformat(timespec="seconds")
def ms(t): return (time.perf_counter() - t) * 1000
for d in folders:
    os.makedirs(d, exist_ok=True); shown = d.replace(os.path.expanduser("~"), "~")
    for r in range(rounds):
        a = os.path.join(d, "saved-unnamed-then-linked"); b = os.path.join(d, "saved-named-then-renamed"); tmp = b + ".part"
        for p in (a, b, tmp):
            if os.path.exists(p): os.unlink(p)
        t = time.perf_counter(); fd = os.open(d, os.O_TMPFILE | os.O_WRONLY, 0o600); os.write(fd, b"x" * 4096); t_write = ms(t)
        t = time.perf_counter(); os.link(f"/proc/self/fd/{fd}", a, src_dir_fd=None, dst_dir_fd=None, follow_symlinks=True); t_link = ms(t); os.close(fd)
        t = time.perf_counter(); fd = os.open(tmp, os.O_CREAT | os.O_WRONLY | os.O_EXCL, 0o600); os.write(fd, b"x" * 4096); os.close(fd); os.rename(tmp, b); t_rename = ms(t)
        print(f"{now()} | {shown} | unnamed, then linked: write {t_write:.1f} ms, link {t_link:.0f} ms | named, then renamed: {t_rename:.1f} ms", flush=True)
        os.unlink(a); os.unlink(b)
    os.rmdir(d)
```

Run on a RAM file system,
on the dataset under `~/.cache`,
and on the home dataset,
before any setting changed:

```text
2026-11-29T20:52:12-05:00 | /dev/shm/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 18.9 ms
2026-11-29T20:52:12-05:00 | /dev/shm/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:52:12-05:00 | /dev/shm/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:52:12-05:00 | /dev/shm/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:52:14-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.1 ms, link 1669 ms | named, then renamed: 3.7 ms
2026-11-29T20:52:15-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 1555 ms | named, then renamed: 4.2 ms
2026-11-29T20:52:19-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.1 ms, link 4269 ms | named, then renamed: 0.2 ms
2026-11-29T20:52:26-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 6345 ms | named, then renamed: 0.1 ms
2026-11-29T20:52:27-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.1 ms, link 877 ms | named, then renamed: 0.1 ms
2026-11-29T20:52:27-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.0 ms, link 96 ms | named, then renamed: 0.1 ms
2026-11-29T20:52:27-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.1 ms, link 124 ms | named, then renamed: 0.1 ms
2026-11-29T20:52:27-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.0 ms, link 94 ms | named, then renamed: 0.1 ms
```

And once more on 2026-11-29 after the upstream round began,
in a folder of this round's scratch folder on the home dataset,
with the same file as printed in section `Harness`:

```text
2026-11-29T22:03:56-05:00 | ~/temp/agent/<this round's scratch>/saving-a-file-the-way-qt-does-2026-11-29b | unnamed, then linked: write 0.0 ms, link 10432 ms | named, then renamed: 10.9 ms
2026-11-29T22:04:27-05:00 | ~/temp/agent/<this round's scratch>/saving-a-file-the-way-qt-does-2026-11-29b | unnamed, then linked: write 0.0 ms, link 31073 ms | named, then renamed: 0.1 ms
2026-11-29T22:04:27-05:00 | ~/temp/agent/<this round's scratch>/saving-a-file-the-way-qt-does-2026-11-29b | unnamed, then linked: write 0.1 ms, link 128 ms | named, then renamed: 0.2 ms
2026-11-29T22:04:27-05:00 | ~/temp/agent/<this round's scratch>/saving-a-file-the-way-qt-does-2026-11-29b | unnamed, then linked: write 0.1 ms, link 39 ms | named, then renamed: 0.1 ms
```

A second round of four fell inside one sync:
the second `linkat` waited 31.1 seconds without an `fsync` anywhere in the arm,
and the two after it found the sync already done.

### Catalogue: what works

- Saving by a named temporary file and `rename`,
  on every file system tried:
  0.0 to 10.9 ms,
  apart from one first call on the RAM file system.
- Saving the Qt way on a RAM file system:
  the link took 0 ms.
- Saving the Qt way on a dataset with `sync=disabled`:
  the link took 0 ms,
  five times of five
  ("Verified workarounds").

### Catalogue: what fails

- Saving the Qt way on the dataset under `~/.cache` with `sync=standard`:
  the link took 1555 to 6345 ms.
- Saving the Qt way on the home dataset with `sync=standard`:
  the link took 94 to 877 ms in the first run and 12 to 26 ms in the second,
  when the pool's syncs had become short,
  and 128 ms,
  10.4 seconds and 31.1 seconds in the run of 22:03.
  The wait is one sync,
  whatever a sync costs at that moment.

### The watcher

Run as root.
It writes function names only.

```python
# record-where-a-program-waits-in-the-kernel-when-it-stalls.py
# Watches every process with the given name. Each second it reads the I/O stall time the kernel charges to the
# process's cgroup; when that grew by more than a fifth of the second, or a thread sits in uninterruptible wait,
# it writes the kernel call chain of each such thread (function names only). Run as root; it changes nothing.
# Arguments: the program's name, how many seconds to watch, how many records to write at most.
import os, re, sys, time, datetime, collections
name, seconds, limit = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
def rd(p):
    try: return open(p).read()
    except Exception: return ""
def io_total(pid):
    cg = "/sys/fs/cgroup" + rd(f"/proc/{pid}/cgroup").strip().split("::")[-1]
    m = re.search(r"some .*total=(\d+)", rd(cg + "/io.pressure")); return int(m.group(1)) if m else 0
def arc_gib():
    m = re.search(r"^size\s+\d+\s+(\d+)", rd("/proc/spl/kstat/zfs/arcstats"), re.M); return int(m.group(1)) / 2**30 if m else 0
last = {}; written = 0; end = time.time() + seconds; seen = set()
print(datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "| watching for", name, flush=True)
while time.time() < end and written < limit:
    time.sleep(1)
    for p in os.listdir("/proc"):
        if not p.isdigit() or rd(f"/proc/{p}/comm").strip() != name: continue
        if p not in seen:
            seen.add(p); print(datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "| a process of that name is running since", round(time.time() - os.stat(f"/proc/{p}").st_mtime), "s ago", flush=True)
        tot = io_total(p); grew = (tot - last.get(p, tot)) / 1000; last[p] = tot
        chains = collections.Counter()
        for t in os.listdir(f"/proc/{p}/task"):
            st = rd(f"/proc/{p}/task/{t}/stat").rsplit(") ", 1)
            if len(st) == 2 and st[1][:1] == "D":
                frames = [re.sub(r"\+0x.*", "", l.split("] ", 1)[-1]).strip() for l in rd(f"/proc/{p}/task/{t}/stack").splitlines()]
                chains[" < ".join(frames[:14])] += 1
        if grew > 200 or chains:
            written += 1
            print(datetime.datetime.now().astimezone().isoformat(timespec="seconds"), f"| I/O stall grew {grew:.0f} ms in the last second | cache {arc_gib():.1f} GiB | threads in uninterruptible wait: {sum(chains.values())}", flush=True)
            for c, n in chains.most_common(4): print(f"    x{n}: {c}", flush=True)
print(datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "| watch ended after", written, "records", flush=True)
```

## Verified workarounds

### `sync=disabled` on the datasets that hold only caches

Applied on 2026-11-29 at 20:57:22 on the owner's words,
"Cache only,
but we probably have more than just ~/.cache for datasets that only store cache."
The session took the five datasets whose mount points are caches by their nature:
`~/.cache`,
`~/.cargo/build`,
`~/.cargo/registry`,
`~/.npm` and `/var/cache`.
It left `zpcachyos/nosnap/vm-builder-output` and `zpcachyos/nosnap/libvirt-images` alone,
because a builder's output and guest images are not caches,
and it left the home and root datasets alone.
The owner destroyed `zpcachyos/nosnap/vm-builder-output` on 2026-11-30,
so the property captures of it here are what the machine said on 2026-11-29 and
that dataset answers no `zfs get` now;
`libvirt-images` is unchanged.

The property before and after,
and the harness again with the home dataset as the control that must still wait:

```text
before, 2026-11-29T20:57:22-05:00:
zpcachyos/ROOT/cos/home	standard	default
zpcachyos/ROOT/cos/varcache	standard	default
zpcachyos/nosnap/cargo-build	standard	default
zpcachyos/nosnap/cargo-registry	standard	default
zpcachyos/nosnap/libvirt-images	standard	default
zpcachyos/nosnap/npm	standard	default
zpcachyos/nosnap/user-cache	standard	default
zpcachyos/nosnap/vm-builder-output	standard	default
zfs set exit 0
after, 2026-11-29T20:57:23-05:00:
zpcachyos/ROOT/cos/home	standard	default
zpcachyos/ROOT/cos/varcache	disabled	local
zpcachyos/nosnap/cargo-build	disabled	local
zpcachyos/nosnap/cargo-registry	disabled	local
zpcachyos/nosnap/libvirt-images	standard	default
zpcachyos/nosnap/npm	disabled	local
zpcachyos/nosnap/user-cache	disabled	local
zpcachyos/nosnap/vm-builder-output	standard	default
the harness again, the home dataset as the control that must still wait:
2026-11-29T20:57:23-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.2 ms, link 0 ms | named, then renamed: 10.5 ms
2026-11-29T20:57:23-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.1 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:57:23-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:57:23-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:57:23-05:00 | ~/.cache/time-saving-a-file-the-way-qt-does-2026-11-29 | unnamed, then linked: write 0.0 ms, link 0 ms | named, then renamed: 0.0 ms
2026-11-29T20:57:23-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.1 ms, link 26 ms | named, then renamed: 0.1 ms
2026-11-29T20:57:23-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.0 ms, link 26 ms | named, then renamed: 0.1 ms
2026-11-29T20:57:23-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.0 ms, link 12 ms | named, then renamed: 0.1 ms
2026-11-29T20:57:23-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.0 ms, link 12 ms | named, then renamed: 0.1 ms
2026-11-29T20:57:23-05:00 | ~/temp/agent/<scratch>/saving-a-file-the-way-qt-does | unnamed, then linked: write 0.0 ms, link 24 ms | named, then renamed: 0.1 ms
```

The pool's transaction groups at 20:57:45:

```text
txg 306386: open 0.03 s, sync 0.01 s, 9 MiB
txg 306387: open 0.01 s, sync 0.01 s, 7 MiB
txg 306388: open 0.01 s, sync 0.02 s, 7 MiB
txg 306389: open 5.48 s, sync 0.20 s, 328 MiB
txg 306390: open 5.12 s, sync 0.11 s, 164 MiB
txg 306391: open 1.76 s, sync 0.14 s, 162 MiB
txg 306392: open 5.41 s, sync 0.36 s, 532 MiB
txg 306393: open 0.50 s, sync 0.05 s, 48 MiB
txg 306394: open 1.31 s, sync 0.09 s, 107 MiB
```

Syncs fell from between 0.91 and 26.15 seconds to between 0.01 and 0.36 seconds,
and the megabytes a sync carried fell with them.
Over the next forty seconds the main drive read 61 to 93 percent busy,
where it had read 100 percent in every sample for the half hour before,
and the machine's I/O pressure (`some avg10`) read 5 to 14,
where it had read 39 to 58.
The largest of the five is the build folder,
where every round's builds call `fsync`,
so most of that change is taken to come from there.
That attribution is an inference:
the load itself moves from minute to minute,
and no arm changed one dataset alone.

The owner's own next opening of Spectacle,
at 20:59:53,
with the watcher running again:
in the process's first six seconds it took four samples of a thread in uninterruptible wait,
every one in `zio_wait < dmu_buf_hold_array_by_dnode < dmu_read_impl < dmu_read < zfs_fillpage`,
a page of a program file read from the pool,
with 0 to 51 ms of I/O stall charged in each of those seconds,
and none in `zfs_link`.
The watcher recorded nothing more in the three minutes after.
That does not tell which dataset Spectacle's own files are on:
a save on the home dataset cost 12 to 26 ms at 20:57,
and a watcher that samples once a second cannot see a wait that short.

The fall in sync times did not hold.
At 21:19:27,
with more rounds adding worktrees on the home dataset,
the pool's last seven syncs took 0.22 to 3.41 seconds
and the machine's I/O pressure (`some avg10`) read 34.
The harness in that minute:

```text
~/.cache, unnamed then linked: link 1 ms, 0 ms, 0 ms
the home dataset, unnamed then linked: link 3396 ms, 1533 ms, 304 ms
```

So the setting removes the wait on the five datasets whatever the pool is doing,
and it does not keep the pool's syncs short:
a Qt program saving under the home dataset waits seconds again under this load.
Undo:
`sudo zfs inherit sync <dataset>` for each.

Trade-offs:

- On those five datasets `fsync` means nothing any more.
  After a power cut or a kernel crash,
  whatever was written and not yet committed is gone,
  even where a program asked for it to be on disk,
  because ZFS then commits transactions only periodically.
  The manual names no bound,
  and this pool's transaction groups closed between 0.01 and 26.15 seconds apart
  (both listings in section `sync=disabled on the datasets that hold only caches`),
  so the exposure is up to the commit interval in force at the time,
  whose tunable,
  `zfs_txg_timeout`,
  the earlier reading recorded as 5.
  ZFS stays consistent;
  what is lost is what had not been committed.
  All five hold data that can be made again.
- The home dataset keeps `sync=standard` by the owner's choice,
  so a Qt program saving settings under `~/.config` or a picture under `~/Pictures` still waits one sync per file.
  That wait is short while the pool's syncs are short and comes back with them.
- `zfsprops(7)` names what the setting gives up
  ([lines 1911 to 1929][zfsprops-sync]),
  quoted with its troff markup resolved into the words a reader sees:

  ```text
  sync=standard | always | disabled
  Controls the behavior of synchronous requests (e.g. fsync, O_DSYNC).
  standard is the POSIX-specified behavior of ensuring all synchronous requests
  are written to stable storage and all devices are flushed to ensure
  data is not cached by device controllers (this is the default). always
  causes every file system transaction to be written and flushed before its
  system call returns. This has a large performance penalty. disabled
  disables synchronous requests. File system transactions are only committed
  to stable storage periodically. This option will give the highest performance.
  However, it is very dangerous as ZFS would be ignoring the synchronous
  transaction demands of applications such as databases or NFS.
  Administrators should only use this option when the risks are understood.
  ```

  None of the five datasets holds a database or an NFS export.

## What does not work

- The old NVMe behind zram is not on this path.
  A probe paged its own memory out,
  let the writeback unit move it to the backing device,
  and timed each page coming back,
  with a block read back from zram in the same minute as the control:

  ```text
  2026-11-29T20:36:16-05:00 | zram, at once: 16384 pages in 0.06 s = 273485 pages/s | per page microseconds: median 3 mean 4 p90 4 p99 6 max 102 | pages zram read from its backing device meanwhile (whole machine): 62
  2026-11-29T20:46:31-05:00 | zram, interleaved: 16384 pages in 0.14 s = 115725 pages/s | per page microseconds: median 4 mean 8 p90 5 p99 24 max 6544 | pages zram read from its backing device meanwhile (whole machine): 156
  2026-11-29T20:46:33-05:00 | backing device: 16384 pages in 2.19 s = 7467 pages/s | per page microseconds: median 80 mean 133 p90 194 p99 1014 max 11543 | pages zram read from its backing device meanwhile (whole machine): 32326
  
  ```

  A page from the backing device took 0.13 ms on average,
  7,400 pages a second,
  and the device itself answered a read in 0.07 to 0.1 ms (`/proc/diskstats`),
  also during a writeback burst of 584 MiB a second.
  That is 18 to 38 times a page from zram,
  and far from enough to stall a program for minutes.
- Raising `vm.page-cluster` does not make pages come back in groups.
  The fault path skips readahead for a synchronous swap device
  ([`mm/memory.c`, lines 5008 to 5014][k-swapin]),
  and zram reads a written-back page one at a time through a worker
  ([`drivers/block/zram/zram_drv.c`, lines 1497 to 1508][k-zram-sync]).
  Measured with the setting at 0 and at 3,
  in address order and shuffled:

  ```text
    2026-11-29T20:46:33-05:00 | page-cluster 0 | in order: 16384 pages in 2.22 s = 7381 pages/s = 28.8 MiB/s | per page microseconds: median 81 mean 135 p90 198 p99 1015 max 11427 | backing-device reads meanwhile, whole machine: 32907
  2026-11-29T20:46:36-05:00 | page-cluster 0 | shuffled: 16384 pages in 2.32 s = 7071 pages/s = 27.6 MiB/s | per page microseconds: median 85 mean 141 p90 209 p99 1162 max 11559 | backing-device reads meanwhile, whole machine: 29978
  2026-11-29T20:46:39-05:00 | page-cluster 3 | in order: 16384 pages in 1.84 s = 8921 pages/s = 34.8 MiB/s | per page microseconds: median 76 mean 112 p90 132 p99 756 max 12692 | backing-device reads meanwhile, whole machine: 17145
  2026-11-29T20:46:41-05:00 | page-cluster 3 | shuffled: 16384 pages in 1.82 s = 9017 pages/s = 35.2 MiB/s | per page microseconds: median 80 mean 110 p90 131 p99 680 max 2010 | backing-device reads meanwhile, whole machine: 19085
  
  ```

  The arms differ by a quarter at most,
  and this probe has no arm that shows it can see a larger effect.
- A floor under the ZFS cache.
  The cache swings between its default floor of 1.9 GiB and about 18 GiB every few minutes,
  because `zfs_arc_sys_free` asks it to leave 8 GiB free.
  The session raised `zfs_arc_min` to 8 GiB at 20:50:30 as a trial.
  Within two minutes free memory fell to 0.3 GiB and swap traffic rose to 142,574 pages a second out and 44,340 in,
  so it put the floor back at 20:54:12:

  ```text
  time     | cache GiB (floor) | hits/s misses/s (data meta) hit% | main drive: reads/s rwait_ms wwait_ms busy% | swap out/s in/s | free avail GiB | pressure io cpu mem
  20:50:20 |   9.1 ( 1.9) |  135943   6869 ( 2798  1355)  95.2 |   7628   2.2    1.3  100 |  29126   6350 |  6.5  10.6 | 54.69 52.07  1.26
  20:50:30 |   8.8 ( 8.0) |  151475  10539 ( 5428  1433)  93.5 |  10841   1.4    0.2  100 |  18416  13337 |  4.0   7.4 | 58.56 42.35  1.85
  20:52:30 |   9.8 ( 8.0) |  460535   8460 ( 2571  3674)  98.2 |   9632   1.3    1.2  100 |      0   1797 |  5.3  10.8 | 31.89 76.34  0.09
  20:52:40 |   8.0 ( 8.0) |  499204  17048 ( 3239  8100)  96.7 |  17139   0.2    0.1   81 |      0   3511 |  2.5   7.9 | 16.06 86.74  0.53
  20:52:50 |   8.0 ( 8.0) |  544999  15276 ( 2635  6591)  97.3 |  15132   0.6    0.1   93 |  53354   3068 |  0.3   2.0 | 17.86 87.73  7.53
  20:53:00 |   7.9 ( 8.0) |  197678   7648 ( 3197  2975)  96.3 |   7854   0.6    0.1   70 | 142574  23789 |  0.4   1.8 | 20.48 93.41 25.72
  20:53:10 |   7.8 ( 8.0) |  290026   7916 ( 3969  2373)  97.3 |   8240   0.5    0.1   79 |  30595  44340 |  4.2   6.5 | 17.66 95.15 19.06
  20:53:30 |   8.0 ( 8.0) |  266557   8312 ( 3465  2594)  97.0 |   8357   0.4    0.1   76 |  50663  32787 |  0.4   2.8 | 11.44 97.24  8.53
  
  ```

  Writing 0 to `zfs_arc_min` did not lower the floor in use (`c_min` still read 8.0 GiB);
  writing the default's own value,
  a thirty-second of memory,
  did.
- No switch in Qt turns the unnamed file off.
  `QSaveFile::open` builds a `QTemporaryFileEngine` for every target that is absent or is a regular file,
  and the engine's open calls `createUnnamedFile` first
  ([lines 331 to 343][qt-engine-open]):

  ```cpp
  // qtbase v6.12.1, src/corelib/io/qtemporaryfile.cpp, lines 331 to 343
      CreateUnnamedFileStatus st = createUnnamedFile(file, tfn, fileMode, &error);
      if (st == CreateUnnamedFileStatus::Success) {
          unnamedFile = true;
          d->fileEntry.clear();
      } else if (st == CreateUnnamedFileStatus::NotSupported &&
                 createFileFromTemplate(file, tfn, fileMode, flags, error)) {
          filePathIsTemplate = false;
          unnamedFile = false;
          d->fileEntry = QFileSystemEntry(tfn.path, QFileSystemEntry::FromNativePath());
      } else {
          setError(QFile::OpenError, error.toString());
          return false;
      }
  ```

  The named file is used only when the open with `O_TMPFILE` fails with `EOPNOTSUPP` or `EISDIR`,
  or when `/proc` is not mounted,
  and `QSaveFile::setDirectWriteFallback(true)` covers only a target that is not a regular file and an `EACCES` on open.
  Nothing an application or an administrator sets chooses the named file.
- No switch in KDE's settings code either.
  `KConfig`'s INI backend writes through `QSaveFile` when it creates a new file,
  and writes straight into the existing file with `QFile` only when that file exists and is not owned by the user,
  which is not a setting.
- An SLOG does not remove the wait.
  The wait is for the pool's transaction group to reach disk,
  not for a log record to be written,
  and the 2022 report behind #13446 asked why the log is not used,
  with one comment pointing at the 2016 pull request that decided it
  (openzfs/zfs#13441).
- The `dirsync` property proposed in openzfs/zfs#19660 does not change this path.
  Its own description says so:
  "Linking an `O_TMPFILE` file keeps its current behaviour (it waits for the txg and is not logged)."

## Upstream filing decision

Searched,
drafted,
not filed:
the artifact below is marked "do not file as-is".
Filing is the owner's decision and nothing was filed.

What was searched,
when,
with what,
and what each query returned.
All dates are this machine's clock,
2026-11-29,
-05:00.
The GitHub queries ran through `gh` as account `Aquaticat`.

### Duplicate search: OpenZFS's tracker

Issues,
with `gh search issues --repo openzfs/zfs "<query>" --limit 40`:

- `O_TMPFILE`,
  asked at 21:22:
  nine results,
  of which two are this behavior:
  openzfs/zfs#13446 "performance issues with hard linking O_TMPFILE" (open,
  created 2022-05-10T20:18:25Z,
  labelled `Type: Defect`,
  no assignee) and openzfs/zfs#15715 "Dirty data never written to files opened with O_TMPFILE" (open,
  a data-loss report,
  a different defect).
  The rest are other `O_TMPFILE` defects (umask,
  a 6.1 open failure,
  a panic) and unrelated hits.
- `linkat`,
  asked at 21:22:
  the same #13446 first,
  then unrelated matches.
- `tmpfile`,
  asked at 21:22:
  #13446,
  #15715 and unrelated hits.
- `txg_wait_synced zfs_link`,
  asked at 21:22:
  one result,
  #13446.
- `unnamed temporary file`,
  asked at 21:22:
  no results.
- `O_TMPFILE link slow`,
  asked at 21:22:
  no results.
- `konsole`,
  asked at 22:05:
  #13446 and unrelated hits.
- `KDE plasma slow`,
  `Spectacle` and `QSaveFile`,
  asked at 22:05:
  no results.
- `Gwenview`,
  asked at 22:05:
  #13446 and one unrelated freeze report.

The discussion that precedes the issue,
openzfs/zfs#13441 "opeing KDE konsole (and other kde apps) is slow (Hard linking o_tmpfile is slow)",
created 2022-05-10T00:42:08Z,
was read in full at 21:31:
it reports the same `linkat` pause in `strace`,
asks why the wait is needed instead of a ZIL commit,
and its one comment links the 2016 pull request that chose the wait.

openzfs/zfs#13446 was read in full,
body and all five comments,
at 21:23.
It carries what this record has and more:

- the same mechanism,
  from the same line of `zfs_vnops_os.c`;
- `strace` of Konsole pausing in `linkat`,
  and the reporter's note that KDE applications do this several times per launch
  to update their config and session files;
- a 2026-03-01 comment reporting the same wait while Gwenview loads an image,
  through `QTemporaryFile`,
  which is the Qt path this record traces;
- a 2026-08-30 comment that it also stalls SSD pools and NixOS `switch-to-configuration`;
- a 2026-10-07 comment with a kernel stack
  (`cv_wait_common < txg_wait_synced_flags < zfs_link < zpl_link < vfs_link < ovl_copy_up_one`),
  a measurement of 8,469 overlayfs copy-ups at 2.6 files a second on a RAIDZ2 of hard disks,
  and the workaround of publishing in parallel so that concurrent links share a transaction group;
- a 2026-10-07 reply from a contributor naming openzfs/zfs#19203 as the fix,
  with the note that "today every `zfs_link()` of an unnamed inode ends in `txg_wait_synced()`".

Nothing in the thread measures a KDE desktop's own wait against the pool's sync times,
and nothing in it names `sync=disabled` on a dataset as a way out,
which is what this record adds.

### Duplicate search: Qt's tracker

Qt does not take issues on GitHub:
`gh api repos/qt/qtbase --jq .has_issues` answered `false` at 21:23,
and the repository's `CONTRIBUTING.md` says all contributions go through Gerrit
(quoted under constraint 4).
Qt's tracker is Jira at `bugreports.qt.io`,
which answered a redirect to `qt-project.atlassian.net` and takes the current search API `/rest/api/3/search/jql`.

Searched through that API at 21:24,
21:26 and 21:29,
with these JQL queries:

- `text ~ "O_TMPFILE"`:
  eighteen results,
  none of them this wait.
  The closest are QTBUG-34562 "Use O_TMPFILE for QTemporaryFile" (Closed,
  Fixed,
  created 2013-11-04,
  the request that brought the unnamed file to Qt)
  and QTBUG-149444 "QSaveFile creates and deletes an extra file on every open() of a new target" (Reported,
  2026-08-24,
  about how many files `QSaveFile` makes,
  not about a wait).
- `text ~ "linkat" AND text ~ "temporary"`:
  seven results,
  all Android or cross-device rename defects.
- `text ~ "zfs"`:
  eleven results,
  none about saving a file.
- `summary ~ "O_TMPFILE"`:
  one result,
  QTBUG-34562.
- `text ~ "QSaveFile" AND text ~ "slow"`:
  three results,
  none about `linkat`.
- `text ~ "unnamed file"` and `text ~ "O_TMPFILE" AND text ~ "performance"`:
  QTBUG-149444 again and unrelated hits.

QTBUG-34562 was read at 21:31:
its whole description is "Linux >= 3.11 introduces O_TMPFILE,
which opens an 'already unlinked' file.
Could it be useful for QTemporaryFile?",
and its resolution is Fixed.
Qt chose this behavior deliberately,
and its documentation describes it (the note quoted under "Root cause").

### Search for work in progress

- `gh search prs --repo openzfs/zfs tmpfile --limit 30`,
  at 21:23:
  two open pull requests touch the path,
  openzfs/zfs#19203 "Log O_TMPFILE publication in the ZIL (ziltmpfile feature)" and openzfs/zfs#19202 "ZTS:
  dm-log-writes crash-state tests for O_TMPFILE publication".
- `gh search prs --repo openzfs/zfs zfs_link --limit 15`,
  at 22:05:
  #19203 again,
  plus openzfs/zfs#19660 "Add a dirsync property",
  whose description says it leaves the `O_TMPFILE` link waiting as it is.
- openzfs/zfs#19203 was read at 21:23 and 22:00.
  It is open,
  not a draft,
  created 2026-09-28T03:27:03Z by `kcid9660`,
  updated 2026-11-20T19:56:29Z,
  seven commits,
  175 files,
  +9,745 and -116 lines,
  labelled `Type: Feature`,
  `Type: Documentation`,
  `Type: Performance`,
  `Status: Code Review Needed`,
  `Status: Design Review Needed`,
  `Type: Library API Change`,
  `Status: Reviewed`,
  `Size: XXL`,
  `Priority: Medium`.
  It adds a read-only-compatible pool feature `org.openzfs:ziltmpfile`
  that logs an eligible publication in the ZIL instead of waiting for the transaction group,
  and it says it "addresses #13446".
  It has six reviews,
  five of them from `tigerblue77` and the sixth from a security bot,
  and six inline review comments;
  the last two reviews,
  on 2026-10-19 and 2026-11-20,
  are `APPROVED` from `tigerblue77`,
  who reports ZTS test-suite runs and dm-log-writes crash-state runs of their own.
  Its body discloses that much of the code,
  tests and write-up was generated with Claude Code.
  Its mergeable state is `blocked`.
- `gh search prs --repo qt/qtbase qtemporaryfile`,
  at 21:29:
  no results.
- `gh api repos/qt/qtbase/commits?path=src/corelib/io/qtemporaryfile.cpp`,
  at 21:29:
  the last ten commits in the file,
  the newest on 2026-08-29 ("QSaveFile:
  skip the permission dry-run where the mode is ignored"),
  none of them about a wait.
- Recent commits on OpenZFS's file
  (`gh api repos/openzfs/zfs/commits?path=module/os/linux/zfs/zfs_vnops_os.c`),
  at 21:33:
  the newest eight,
  from 2026-08-21 to 2026-11-11,
  are error wrapping,
  credential handling,
  a znode release and a cookie read,
  none of them near the wait.
- Gerrit could not be searched:
  `https://codereview.qt-project.org/changes/?q=file:src/corelib/io/qtemporaryfile.cpp status:open`
  answered `403 Forbidden` at 21:29,
  with and without `Accept: application/json`.
  So Qt's open changes are not covered by this search,
  and the GitHub mirror's `dev` branch above is what was read instead.

### Whether newer releases changed the wait

No.
`2.4.4` is the newest release (released 2026-08-21T23:34:10Z),
and its code is the block quoted under "Root cause".
`master` at `a45cdc032be8e084b31d4a046fa60c179f6870cb`
(a commit whose own date is 2026-11-27T16:27:48Z,
read at 21:33) carries the same wait with two later edits near it:
`zil_commit(zilog, 0)` now returns an error (`967b15b`,
2025-08-08) and the wait passes `TXG_WAIT_SUSPEND` when the pool's failmode is `continue` (`af7d609`,
2025-06-05).
The release branches carry it as quoted in section `Whether newer releases changed the wait`.
A blame of those lines on `zfs-2.4.4`,
at 22:07,
attributes them to `ace1eae` (2016),
`967b15b` and `af7d609`,
so no commit removed or narrowed the wait.

### The six constraints

Constraint 1,
is it really upstream's fault?
Verdict:
yes,
with Qt's part named.
The behavior is OpenZFS's:
`zfs_link` chooses to wait for a transaction group when the file it names was never linked,
although POSIX asks `linkat` for no durability,
and the same call on a named file costs nothing.
Qt's part is a deliberate,
documented choice to use an unnamed file,
which Qt is entitled to make;
its cost only appears because of the wait.
This is behavior,
not wording and not an architectural restriction.

Constraint 2,
can upstream fix it?
Verdict:
yes,
and one attempt is open.
The wait exists because nothing logged the file's earlier writes,
so the fix is to log them:
openzfs/zfs#19203 does exactly that with a pool feature,
175 files of it.
Nothing here is impossible;
the constraint asks only whether upstream can,
and it can.

Constraint 3,
are they supporting this use case?
Verdict:
yes.
The issue tracker keeps #13446 open and labelled `Type: Defect`,
a contributor answered it with the fix in flight,
and the reports come from people running KDE applications.
The tracker's `CONTRIBUTING.md` asks for a source-level account of the bug,
which this record has.

Constraint 4,
would the repo welcome our contribution?
Verdict:
yes,
no ban found.
Checked at 21:33 and 22:00:
`.github/CONTRIBUTING.md`,
`.github/ISSUE_TEMPLATE/bug_report.md`,
`.github/PULL_REQUEST_TEMPLATE.md`,
`.github/workflows/` (twelve entries),
`.github/stale.yml`,
`.github/no-response.yml`,
`.github/codecov.yml`,
the root tree,
and a code search for `vouch` in the repository.
`CONTRIBUTING.md` has no word about AI,
LLM or assisted contributions;
it asks reporters to search the tracker first,
to file a bug with the system-information template,
and to keep support requests off the tracker.
The pull request template asks for benchmarks for a performance change and for a signed-off-by.
The repository's own open pull request #19203 discloses that Claude Code wrote much of it
and has two approvals,
which is the closest thing to a policy statement found:
AI-assisted work is not banned there.

Constraint 5,
will they likely fix it?
Verdict:
yes,
work is under way.
#13446 stayed open through four years,
then in 2026 it drew a contributor who opened #19203 with benchmarks and tests
and answered another reporter that the fix is "probably remedial for you".
No maintainer has declined it in what was read,
which is the issue's comments and the pull request's reviews.
The mergeable state is `blocked`,
which means review,
not refusal,
so the timing is unknown.

Constraint 6,
have we prototyped a minimal fix compatible with their architecture?
Verdict:
no,
and it cannot be done within this repository's reach.
A prototype needs a ZFS whose behavior it may change:
a file-backed pool inside a guest or a container of the run's own.
This round was told to change nothing on the host,
to open no `/dev/zfs` on the host,
to start no local guest,
and to make no call to a rented machine's API,
and no other implementation is available here:
ZFS is in the host kernel and its only device is `/dev/zfs`,
no container gets a ZFS of its own without that device,
and no unprivileged implementation is installed (`zfs-fuse` is not).
So the constraint stays at no,
and the draft in section `The six constraints` stays "do not file as-is".
What would close it is a guest of the run's own with a file-backed pool,
which the next round can start under the rules that allow guests.

### `.out-of-scope/`

Checked at 21:22:
the folder holds eleven exemptions
(`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`),
and a case-insensitive search for `zfs`,
`openzfs`,
`qtbase`,
`qt6` and `kde` in all of them returned no file.
No exemption matches.

### Trust and blocklist systems

Searched at 21:30 and 22:05.

- openzfs/zfs:
  the root tree has no `VOUCHED`-like file
  (the only names matching `vouch`,
  `trust`,
  `CODE_OF` or `CONTRIBUT` are `CODE_OF_CONDUCT.md` and `.github/CONTRIBUTING.md`),
  `.github/` holds no trust workflow,
  and `gh search code --repo openzfs/zfs vouch` returned two unrelated comments in `vdev_label.c` and `vdev_draid.c`.
  No trust or blocklist system was found.
- qt/qtbase:
  the root tree has `CONTRIBUTING.md` and nothing matching `vouch` or `trust`,
  `.github/` holds only `workflows`,
  and `gh search code --repo qt/qtbase VOUCHED` returned nothing.
  No trust or blocklist system was found.
- Both are large public projects with no list found;
  that is not the same as no list existing,
  and the owner should look again on the day of posting.

### Risk to the poster

The work is under the owner's GitHub account `Aquaticat`.
No trust or blocklist system was found in either repository,
so no denouncement machinery is known to exist here.
What remains:

- The comment would be public under that account,
  on an issue that four other people have already commented on,
  and a maintainer who reads it as noise can say so in public.
- The issue is not stale yet but is watched by a stale bot:
  `stale.yml` marks an issue stale after 365 days of inactivity and closes it 90 days later.
  A comment resets that clock,
  which is a consequence to accept,
  not a reason to post.
- A comment that repeats what the thread says is the case these systems exist for,
  even without a list.
  This one is worth considering only because of the measured KDE-side wait and the dataset-level workaround,
  which the thread lacks.
- Filing is the owner's decision.
  This record makes no recommendation to file it,
  because constraint 6 is not met.

### The comment draft, do not file as-is

Not fileable:
constraint 6 is not met,
and a reviewer of the existing thread could reasonably ask whether its 2026-10-07 comment
already says everything worth saying.
If it is posted one day,
it goes on openzfs/zfs#13446 as a comment,
not as a new issue.

~~~md
Measured on a KDE desktop (OpenZFS 2.4.4, Qt 6.12.1), to add two things to this thread: what the
wait costs a program that saves a settings file, and a dataset-level way out.

**What one `linkat` costs.** Qt's `QSaveFile` writes through `QTemporaryFileEngine`, which opens
`O_TMPFILE` and names the file with `linkat`. On this machine, timing a 4 KiB save both ways in the
same folder, the unnamed-then-linked arm and a named-then-renamed arm:

    unnamed, then linked: link 10432 ms | named, then renamed: 10.9 ms
    unnamed, then linked: link 31073 ms | named, then renamed: 0.1 ms
    unnamed, then linked: link   128 ms | named, then renamed: 0.2 ms

Neither arm calls `fsync`. The link is one transaction-group sync; the pool's syncs that evening ran
up to 26 s (its `txgs` kstat read at 20:50:33: `txg 306267 ... sync 26.15`, 392 MiB). Spectacle,
watched while the owner opened it, held a thread in
`cv_wait_common < txg_wait_synced_flags < zfs_link < zpl_link < vfs_link < filename_linkat` in 53 of
58 readable stacks, with `io.pressure` charging its cgroup 365 s of stall in 512 s of life.

**The way out I used, and what it costs.** The wait is skipped when the dataset's `sync` property is
`disabled`: on five cache-only datasets the same link took 0 ms, five times of five, and the pool's
syncs fell from 0.91 to 26.15 s into 0.01 to 0.36 s. `zfsprops(7)` names the price: "File system
transactions are only committed to stable storage periodically ... it is very dangerous as ZFS would
be ignoring the synchronous transaction demands of applications such as databases or NFS". On a
cache dataset that is a fair trade; on the home dataset it would not be, which is why the settings
files these applications rewrite keep waiting today.

That last point is why I am not asking for a workaround instead of a fix: this is the per-link
`txg_wait_synced` in `zfs_link`, and #19203 is the fix I am waiting for.

Source, if useful: https://github.com/openzfs/zfs/blob/zfs-2.4.4/module/os/linux/zfs/zfs_vnops_os.c#L3706-L3722
~~~

### Why nothing goes to Qt

Constraint 1 puts the defect in OpenZFS.
Qt's alternative would be an opt-out from unnamed temporary files,
which is a design change to a documented behavior,
taken deliberately in QTBUG-34562 and used by every Linux `QSaveFile` caller.
Nothing in this record shows a Qt-side defect.
A Qt change could dodge the wait by not using an unnamed temporary file,
and the harness in section `Why nothing goes to Qt` measures that way at 0.0 to 10.9 ms:
it keeps synchronous writes,
where `sync=disabled` throws them away,
and it gives up the atomic publish a save to an existing file needs.
That trade is Qt's to make,
and nothing here asks it to.
So no Qt artifact is kept.

### Readiness check before anyone files

Each item with the date it was done and what was observed,
as the round of 2026-11-29 left it.

1. Reproduce on the latest release and on every maintained line.
   Partly done:
   reproduced on 2026-11-29 at 22:03 for `2.4.4`,
   which is the newest release;
   `2.2-release`,
   `2.3.9`,
   `2.4.4` and `master` were read at 22:04 to 22:08 and carry the same wait.
   No other ZFS was run:
   the reproduction is on one pool,
   one kernel.
2. Read prior art in the code the bug touches.
   Done at 21:31:
   openzfs/zfs#13441 (the discussion),
   #13446 and its five comments,
   #19203 and its reviews,
   #19660,
   #16772 (a 2024 inode-hash rework that closed unmerged) and the commit that introduced the wait,
   with its message.
   No maintainer has stated a reason for the current behavior beyond the 2016 commit message,
   and the thread does not quote it.
3. Fit the target's intake.
   Done at 22:00:
   a comment on an issue follows no template;
   `CONTRIBUTING.md` asks a reporter to search first,
   which is what this section records.
   No required field belongs to the poster alone.
4. Read what automation does to a new filing.
   Done at 22:00:
   `stale.yml` marks an issue stale after 365 days of inactivity and closes it after 90 more,
   `no-response.yml` closes an issue 31 days after a request for information if none comes,
   and `labels.yml` labels pull requests and runs its other jobs over issues only when they are closed or reopened.
   A comment keeps the stale clock at zero and needs no other action.
5. Re-run the duplicate search,
   the work-in-progress check and the trust search on the day.
   Done on 2026-11-29 at 21:22 to 22:05,
   which is the day this record was written.
   The cited code was confirmed on `master` at `a45cdc0` and on `zfs-2.4.4` on that day.
6. Run the draft's reproduction exactly as written.
   Not done for the draft's three-line quotation:
   the numbers are copied from the run of 22:03 whose command is the harness in section `Readiness check before anyone files`,
   and the draft does not print that command.
   Anyone re-running it needs the twenty-four-line harness,
   and a draft that omits it asks a reader to take the numbers on trust.
   **That is a gap in the draft,
   not in the measurement.**
7. Make the reproduction runnable by others.
   Not done:
   no reproduction repository was created and no clean-runner workflow exists,
   because filing was not attempted.
   A Python harness of twenty-four lines,
   pasted into the comment,
   would be the cheaper form here.
8. State the verdict with its evidence.
   Done:
   the verdict is "not ready",
   with constraint 6 open and item 6 named as the gap this round could close next.

## What the first version left open

### Whether newer OpenZFS releases changed the wait

No.
Answered under "Whether newer releases changed the wait";
`2.4.4` is the newest release and carries the wait,
`master` carries it,
and the only change in flight is openzfs/zfs#19203,
open since 2026-09-28 with approvals on 2026-10-19 and 2026-11-20 and a `blocked` merge state.

### Whether KDE's settings code or Qt offers a way to save without an unnamed file

Neither does,
and now with the lines to show it.

- Qt:
  `QSaveFile` always builds a `QTemporaryFileEngine` for a regular or absent target
  (`qsavefile.cpp`,
  lines 147 and 148),
  that engine always tries `createUnnamedFile` first (`qtemporaryfile.cpp`,
  lines 331 to 343),
  and the named file is a fallback for `EOPNOTSUPP`,
  `EISDIR` or a missing `/proc`,
  not a choice.
  `QSaveFile::setDirectWriteFallback` covers a target that is not a regular file and an `EACCES` on open,
  and the file engine has no option naming the unnamed file.
  The nearest thing to an opt-out is an application writing its own named temporary file and renaming it,
  which is a change to every caller.
- KDE:
  `KConfig`'s INI backend writes through `QSaveFile` when it creates a new file
  (`kconfiginibackendreader_p.h`,
  lines 250 to 251),
  and takes the direct `QFile` path only when the target exists and is not owned by the user
  (lines 242 to 248),
  which is not a setting a user or an administrator can turn on.

### What `sync=disabled` gives up, in the manual's words

Quoted whole under "Verified workarounds" from `zfsprops(7)`,
lines 1911 to 1929 of the `zfs-2.4.4` tree:
"File system transactions are only committed to stable storage periodically.
This option will give the highest performance.
However,
it is very dangerous as ZFS would be ignoring the synchronous transaction demands of applications such as databases or NFS.
Administrators should only use this option when the risks are understood."
What that means in seconds is the pool's commit interval,
`zfs_txg_timeout`,
which this pool had at 5.

### The prototype the record did not have

Still open,
and now with a reason:
"No ZFS you may change was within reach this round",
under constraint 6.

[qt-qsavefile-engine]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qsavefile.cpp#L113-L148
[kconfig-qsavefile]: https://github.com/KDE/kconfig/blob/3dfaa0f799b75a0d07c9bbfdbeadb04a10940cc4/src/core/kconfiginibackendreader_p.h#L250-L265
[qt-tmpfile]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L256
[qt-linkat]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L426-L442
[qt-unnamed-doc]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L617-L621
[qt-engine-open]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L331-L343
[zfs-link-wait]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3706-L3722
[zfs-is-tmpfile]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3553-L3554
[zfs-no-zil]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3682-L3690
[zfs-otmpfile-commit]: https://github.com/openzfs/zfs/commit/ace1eae84cca8579596f46262d99df19f6d7e963
[zfs-0.7.0-wait]: https://github.com/openzfs/zfs/blob/zfs-0.7.0/module/zfs/zfs_vnops.c#L4089-L4090
[zfs-2.2-wait]: https://github.com/openzfs/zfs/blob/zfs-2.2-release/module/os/linux/zfs/zfs_vnops_os.c#L3645-L3646
[zfs-2.3.9-wait]: https://github.com/openzfs/zfs/blob/zfs-2.3.9/module/os/linux/zfs/zfs_vnops_os.c#L3701-L3702
[zfs-master-wait]: https://github.com/openzfs/zfs/blob/a45cdc032be8e084b31d4a046fa60c179f6870cb/module/os/linux/zfs/zfs_vnops_os.c#L3792-L3802
[zfsprops-sync]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/man/man7/zfsprops.7#L1911-L1929
[k-swapin]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/mm/memory.c#L5008-L5014
[k-zram-sync]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/drivers/block/zram/zram_drv.c#L1497-L1508
