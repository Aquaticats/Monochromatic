# OpenZFS 2.4.4 makes `linkat` of an unnamed temporary file wait for a whole transaction-group sync, so every Qt 6 program stalls when it saves a file on a busy pool

Unapproved and non-final.
Written 2026-11-29T20:59:14-05:00 by the coordinating session,
from measurements it made on this machine on 2026-11-29 between 20:32 and 20:58 (-05:00).
The owner has not declared it complete.
Open:
the upstream search and filing decision,
which a round follows up,
and the pool's syncs taking seconds under round load,
which is what a save under the home dataset still waits for.

Spectacle itself was removed from this machine at 2026-11-29T21:17:33-05:00,
by the owner's choice,
and LumineCapture took its keys.
Traced at about 21:19,
LumineCapture saves with a plain `O_CREAT|O_EXCL` open and no `linkat`,
so its saves do not wait here;
every Qt program still does.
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

Qt saves a file by writing an unnamed temporary file and naming it afterwards.
`QTemporaryFile`,
which `QSaveFile` builds on and KDE's settings code saves through,
opens with `O_TMPFILE`
([`src/corelib/io/qtemporaryfile.cpp`, line 256][qt-tmpfile])
and gives the file its name with `linkat`
([lines 434 to 442][qt-linkat]):

```cpp
// qtbase v6.12.1, src/corelib/io/qtemporaryfile.cpp, line 256 and lines 434 to 442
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

OpenZFS makes that `linkat` wait until the transaction group holding it has reached the disk.
An unnamed file's creation is not written to the intent log,
so `zfs_link` waits for the sync instead,
on every dataset whose `sync` property is not `disabled`
([`module/os/linux/zfs/zfs_vnops_os.c`, lines 3705 to 3718][zfs-link-wait];
`is_tmpfile` is set at [line 3553][zfs-is-tmpfile] from a link count of zero):

```c
// OpenZFS zfs-2.4.4, module/os/linux/zfs/zfs_vnops_os.c, lines 3705 to 3718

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
```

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

### Where Spectacle waited, read from the kernel

A watcher sampled the running Spectacle once a second while the owner opened it,
from 20:49:47 to 20:50:52.
Of its sixty samples of a thread in uninterruptible wait:

- fifty-three were in `cv_wait_common < txg_wait_synced_flags < zfs_link < zpl_link < vfs_link < filename_linkat`,
  the wait this record is about;
- three were in `zio_wait < dmu_buf_hold_array_by_dnode < dmu_read_impl < dmu_read < zfs_fillpage`,
  a page of a program file read from the pool;
- two were in `submit_bio_wait < swap_bdev_submit_read < swap_read_submit < swapin_sync < do_swap_page`,
  a page coming back from swap.

### A reading that was wrong

The first reading followed the owner's suspicion and blamed swap.
At 20:35 Spectacle had 130 MiB resident and 2773 MiB in swap,
and the session told the owner its memory was being pushed out wholesale.
That was true and was not the cause:
at 20:32:38,
with the 365 seconds of stall already charged,
the same process had 2796 MiB resident and 118 MiB in swap.
The stall came before the swap-out.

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

### Catalogue: what works

- Saving by a named temporary file and `rename`,
  on every file system tried:
  0.0 to 4.2 ms,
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
  when the pool's syncs had become short.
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
  whatever was written in the last transaction group is gone,
  even where a program asked for it to be on disk.
  ZFS stays consistent;
  what is lost is the last seconds.
  All five hold data that can be made again.
- The home dataset keeps `sync=standard` by the owner's choice,
  so a Qt program saving settings under `~/.config` or a picture under `~/Pictures` still waits one sync per file.
  That wait is short while the pool's syncs are short and comes back with them.
- `zfsprops(7)` calls the setting "very dangerous" for "applications such as databases or NFS";
  none of the five datasets holds either.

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
- No switch in Qt.
  `qtemporaryfile.cpp` falls back to a named file only when the open with `O_TMPFILE` fails
  (its line 262:
  "fs or kernel doesn't support O_TMPFILE"),
  and the lines read hold no setting that turns the unnamed file off.

## Upstream filing decision

Not made.
No search of OpenZFS's or Qt's trackers has been run,
no constraint has been walked,
and nothing has been filed.
A round follows this record with the duplicate search,
the work-in-progress search,
the six constraints and a draft marked do-not-file;
filing anything is the owner's decision.

[qt-tmpfile]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L256
[qt-linkat]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/io/qtemporaryfile.cpp#L434-L442
[zfs-link-wait]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3705-L3718
[zfs-is-tmpfile]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3553
[k-swapin]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/mm/memory.c#L5008-L5014
[k-zram-sync]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/drivers/block/zram/zram_drv.c#L1497-L1508
