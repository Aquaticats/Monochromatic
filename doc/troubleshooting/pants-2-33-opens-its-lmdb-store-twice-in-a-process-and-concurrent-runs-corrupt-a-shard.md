# Pants 2.33.2 opens its local LMDB store twice in one process and drops its locks, so concurrent runs corrupt a shard (`MDB_INVALID`, `MDB_CORRUPTED`)

Every `pants` run of release 2.33.2 opens each shard of the shared store,
`~/.cache/pants/lmdb_store`,
twice in one process
and then closes the first copy,
which releases the process's locks on that shard while it goes on using it.
A second Pants process that starts at that moment sets the shard's lock file up again,
and two writers can then write one shard at once.
On 2026-12-20 two shards of this workstation's store were damaged that way,
and every Pants run that touched one of them failed until the shard was moved aside.
Pants fixed this in release 2.34.0
([pull request 23746](https://github.com/pantsbuild/pants/pull/23746#:~:text=A%20pants%20process%20that%20opened%20the%20local%20store%20more%20than%20once)).

## Symptom

A Pants run ends before any task starts,
with one of three errors that name a shard folder of the store:

```text
IntrinsicError: Snapshot failed: Failed to digest inputs: Throw { val: Error making env for store at "~/.cache/pants/lmdb_store/files/f": MDB_INVALID: File is not an LMDB file
```

```text
IntrinsicError: Snapshot failed: Failed to digest inputs: Throw { val: Error creating/opening content database at "~/.cache/pants/lmdb_store/files/7": MDB_CORRUPTED: Located page was wrong type
```

```text
IntrinsicError: Snapshot failed: Failed to digest inputs: Throw { val: Error creating/opening content database at "~/.cache/pants/lmdb_store/files/d": MDB_PAGE_NOTFOUND: Requested page not found
```

The first appears when a shard's first page is no longer a meta page.
The second appears when a page inside a shard's trees is not the kind its parent names.
Which task was asked for makes no difference:
any run that reads a file whose digest falls in the damaged shard fails.

What failed on 2026-12-20:

- `toolchain-daily-update.service`,
  started at 01:29:59-05:00,
  ended at 01:35:31-05:00 with the first error on `files/f`,
  and landed nothing from its dependency-locks group.
- Its rerun at 08:02:09-05:00 ended with the second error on `files/7`.
- Hand builds of three Pi plugins at 08:04-05:00 ended with the second error on `files/7`.
- A third run of the daily update,
  started at 08:08:52-05:00 after both shards had been moved aside,
  had Pants processes end on `SIGSEGV` and `SIGABRT` inside LMDB.
  Its journal holds 80 stack lines naming `mdb_txn_renew0`,
  `mdb_freelist_save` or `mdb_cursor_del0` for that day and none for the three days before,
  and 682 lines of failed checks against two to ten on those days.
  That run was stopped by hand at 08:24:36-05:00.
  It had filed 56 issues in this repository from checks that failed without examining anything
  (numbers 7059 to 7114,
  each titled "fails after the daily update");
  all were closed as not planned with the reason.
- A check run by hand at 08:24:36-05:00 ended with the third error on `files/d`.

## Root cause

### LMDB forbids two open copies of one store in a process

The header of the LMDB release Pants 2.33.2 bundles says so,
[`libraries/liblmdb/lmdb.h` lines 101 to 104](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/lmdb.h#L101-L104):

```c
// libraries/liblmdb/lmdb.h
 *	- Do not have open an LMDB database twice in the same process at
 *	  the same time.  Not even from a plain open() call - close()ing it
 *	  breaks fcntl() advisory locking.  (It is OK to reopen it after
 *	  fork() - exec*(), since the lockfile has FD_CLOEXEC set.)
```

The reason is in how LMDB decides who sets a lock file up.
Each open first asks for an exclusive `fcntl` lock on the lock file and falls back to a shared one,
[`mdb.c` lines 4607 to 4628](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/mdb.c#L4607-L4628):

```c
// libraries/liblmdb/mdb.c
	lock_info.l_type = F_WRLCK;
	lock_info.l_whence = SEEK_SET;
	lock_info.l_start = 0;
	lock_info.l_len = 1;
	while ((rc = fcntl(env->me_lfd, F_SETLK, &lock_info)) &&
			(rc = ErrCode()) == EINTR) ;
	if (!rc) {
		*excl = 1;
	} else
```

An open that got the exclusive lock takes itself for the only user
([line 4807](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/mdb.c#L4807-L4807),
`if (*excl > 0) {`) and makes the writer and reader mutexes anew and empties the reader table,
[lines 4891 to 4901](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/mdb.c#L4891-L4901):

```c
// libraries/liblmdb/mdb.c
		if (!rc) rc = pthread_mutex_init(env->me_txns->mti_rmutex, &mattr);
		if (!rc) rc = pthread_mutex_init(env->me_txns->mti_wmutex, &mattr);
		pthread_mutexattr_destroy(&mattr);
		if (rc)
			goto fail;
#endif	/* _WIN32 || MDB_USE_POSIX_SEM */

		env->me_txns->mti_magic = MDB_MAGIC;
		env->me_txns->mti_format = MDB_LOCK_FORMAT;
		env->me_txns->mti_txnid = 0;
		env->me_txns->mti_numreaders = 0;
```

A POSIX `fcntl` lock belongs to the process,
never to the file descriptor:
a second open in the same process is granted the exclusive lock although the first copy holds one,
and closing either descriptor releases every lock the process holds on that file.
A closing copy also clears every reader slot that carries its process number,
the live copy's among them,
[lines 5104 to 5106](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/mdb.c#L5104-L5106):

```c
// libraries/liblmdb/mdb.c
		for (i = env->me_close_readers; --i >= 0; )
			if (env->me_txns->mti_readers[i].mr_pid == pid)
				env->me_txns->mti_readers[i].mr_pid = 0;
```

### Pants 2.33.2 makes two schedulers in every run, and each opens the store

Every run builds an `OptionsInitializer`,
whose constructor makes a bootstrap scheduler,
[`src/python/pants/init/options_initializer.py` lines 140 to 146](https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/init/options_initializer.py#L140-L146):

```python
# src/python/pants/init/options_initializer.py
    def __init__(
        self,
        options_bootstrapper: OptionsBootstrapper,
        executor: PyExecutor,
    ) -> None:
        self._bootstrap_scheduler = create_bootstrap_scheduler(options_bootstrapper, executor)
        self._plugin_resolver = PluginResolver(self._bootstrap_scheduler)
```

`create_bootstrap_scheduler` calls `EngineInitializer.setup_graph`
([lines 106 to 122](https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/init/options_initializer.py#L106-L122)),
and the runner then calls it again for the scheduler that does the work,
[`src/python/pants/bin/local_pants_runner.py` lines 130 to 132](https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/bin/local_pants_runner.py#L130-L132):

```python
# src/python/pants/bin/local_pants_runner.py
            scheduler = EngineInitializer.setup_graph(
                bootstrap_options, build_config, dynamic_remote_options, executor
            )
```

Each scheduler's core makes its own store on the one configured folder,
[`src/rust/engine/src/context.rs` lines 193 to 198](https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/rust/engine/src/context.rs#L193-L198):

```rust
// src/rust/engine/src/context.rs
        let local_only = Store::local_only_with_options(
            executor.clone(),
            local_store_options.store_dir.clone(),
            local_execution_root_dir,
            local_store_options.into(),
        )?;
```

That store makes a `ShardedLmdb` for each family
([`src/rust/fs/store/src/local.rs` lines 588 to 595](https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/rust/fs/store/src/local.rs#L588-L595)),
and each `ShardedLmdb` opens an LMDB environment for each shard,
[`src/rust/sharded_lmdb/src/lib.rs` lines 243 to 247](https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/rust/sharded_lmdb/src/lib.rs#L243-L247):

```rust
// src/rust/sharded_lmdb/src/lib.rs
            .set_flags(EnvironmentFlags::NO_SYNC | EnvironmentFlags::NO_TLS)
            // 2 DBs; one for file contents, one for leases.
            .set_max_dbs(2)
            .set_map_size(max_size_per_shard)
            .open(dir)
```

This repository configures no Pants plugin
(`pants.toml` names two built-in `backend_packages` and no `plugins`),
so the double open needs none.

### Measured on this workstation

One run was traced on one shard's lock file,
by the command under "Verification",
on 2026-12-20 at 08:08-05:00.
One process opened the lock file,
got the exclusive lock,
opened the same file again,
got the exclusive lock again,
and closed the first descriptor from another thread:

```text
# strace of `pants --no-pantsd roots`, Pants 2.33.2; the home folder is written as ~
1830702 1797772122.184 openat(AT_FDCWD, "~/.cache/pants/lmdb_store/files/0/lock.mdb", O_RDWR|O_CREAT|O_CLOEXEC, 0644) = 12
1830702 1797772122.185 fcntl(12, F_SETLK, {l_type=F_WRLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
1830702 1797772122.185 fcntl(12, F_SETLK, {l_type=F_RDLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
1830702 1797772122.599 openat(AT_FDCWD, "~/.cache/pants/lmdb_store/files/0/lock.mdb", O_RDWR|O_CREAT|O_CLOEXEC, 0644) = 160
1830702 1797772122.599 fcntl(160, F_SETLK, {l_type=F_WRLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
1830702 1797772122.599 fcntl(160, F_SETLK, {l_type=F_RDLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
1830923 1797772122.678 close(12)        = 0
```

After the `close(12)` the process holds no lock on the shard and still uses it through descriptor 160.

### From lost locks to a damaged shard

What was read and measured ends at the lost locks.
That two writers then met in a shard here was not observed as it happened;
it is what the lock code quoted in this section allows,
and what Pants' own fix describes and reproduced:
"A pants process that opened the local store more than once and dropped one copy lost its LMDB locks
while the other copy kept writing.
So another process could write the same shard at the same time and corrupt it on disk."
([pull request 23746](https://github.com/pantsbuild/pants/pull/23746#:~:text=A%20pants%20process%20that%20opened%20the%20local%20store%20more%20than%20once)).
The daily update runs several Pants processes at once
(its journal of 01:30 to 01:31 shows tasks of six to thirteen seconds ending one to two seconds apart),
and agent rounds add more.

The damage found fits two writers sharing one free list:

- `files/f` (56,913,920 bytes,
  last changed 2026-12-20T01:32:38-05:00):
  page 0 holds a branch page of 39 entries that carries the page number 0,
  where the first meta page belongs.
  LMDB refuses a store whose page 0 or 1 is no meta page,
  [`mdb.c` lines 3710 to 3713](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/mdb.c#L3710-L3713):

  ```c
  // libraries/liblmdb/mdb.c
  		if (!F_ISSET(p->mp_flags, P_META)) {
  			DPRINTF(("page %"Z"u not a meta page", p->mp_pgno));
  			return MDB_INVALID;
  		}
  ```

- The second meta page of `files/f` names transaction 4937 and holds the map size 996996333550439390.
  Bytes 32 to 39 of page 0,
  read as a number,
  are that same value.
  A commit copies the map size from the other meta page
  ([lines 3830 to 3833](https://github.com/mozilla/lmdb/blob/b7df2cac50fb41e8bd16aab4cc5fd167be9e032a/libraries/liblmdb/mdb.c#L3830-L3833),
  `mapsize = env->me_metas[toggle ^ 1]->mm_mapsize;`),
  so a transaction committed after page 0 had been overwritten,
  by a process that still had the shard open.
- Inside `files/f`,
  two pages a branch page names carry page numbers that read as user-space addresses
  (140706685403232 and 140706685419664).
- `files/7` (1,338,753,024 bytes apparent,
  658 MiB on disk,
  last page 14427):
  a branch page of the free list names pages 16290 and 21189,
  past the last page,
  and the file reaches far past its last page.

### Readings that were wrong

- The first reading was that one shard was damaged.
  After `files/f` was moved aside the rerun failed on `files/7`.
  The walk under "Verification" was written to check every shard at once.
- The walk's first version called a shard damaged when a meta page's map size was no multiple of the page size.
  Every shard of the `cache` family holds such a size in both meta pages,
  so it is a configured value;
  the check now names only a size smaller than the store's own pages or larger than a process can map.

- The first repair made the damage worse.
  A shard moved aside is made again empty,
  and every Pants process then running stores the same missing file contents into it at once,
  which is the meeting of writers this defect cannot bear.
  `files/f` and `files/7` were made again at 08:00 and 08:08 and were both damaged at 08:10:25-05:00,
  with `files/8` after them:
  the walk of 08:16:41-05:00 found three damaged shards and the walk of 08:25:07-05:00 five
  (`files/6`,
  `files/7`,
  `files/8`,
  `files/d` and `files/f`),
  each grown to an apparent size no disk holds by a page written at a page number that reads as an address.
  A shard is moved aside only once a holder of shared locks runs (the second workaround under "Verified workarounds"),
  or once no other Pants process runs.

- The holder of shared locks was first written into this record as in place and working while damaged shards still stood.
  From its start at 08:19:30-05:00 until the daily update was stopped,
  110 of its checks failed and two passed,
  because the holder prevents new damage and repairs none.
  Counting stack lines that name LMDB functions showed nothing either way:
  a run that fails on a damaged shard prints an error and no stack.

## Verification

Versions under test:
Pants 2.33.2 (tag `release_2.33.2`,
commit `d8a3214603f98ff9685f0d34eeb0625ad9543584`),
whose `src/rust/Cargo.toml` takes `lmdb-rkv` from `pantsbuild/lmdb-rs` at `6ae7a552aa2c932c3ddf652a68cdde2fed547cbc`,
whose `lmdb-sys/lmdb` submodule is `mozilla/lmdb` at `b7df2cac50fb41e8bd16aab4cc5fd167be9e032a`
(`gh api "repos/pantsbuild/lmdb-rs/contents/lmdb-sys/lmdb?ref=6ae7a552aa2c932c3ddf652a68cdde2fed547cbc"`),
LMDB 0.9.24.
The fix commit `21913fe474111bc3292f2e2b818cd30071d6d623` is behind `release_2.34.0` and not behind `release_2.33.2`
(`gh api repos/pantsbuild/pants/compare/<fix>...release_2.34.0` answers `ahead`,
and with `release_2.33.2` it answers `diverged`).

### The trace

```sh
# run from the repository's root; prints one shard's opens, locks and closes
lock="${HOME}/.cache/pants/lmdb_store/files/0/lock.mdb"
strace --follow-forks --trace=openat,close,fcntl --trace-path="${lock}" \
  --timestamps=format:unix,precision:ms --output=trace.txt pants --no-pantsd roots
rg --invert-match 'exited with' trace.txt
```

Fails (the defect shows):
two `openat` lines for one process,
each followed by `F_SETLK` with `F_WRLCK` answering `0`,
then a `close` of the first descriptor,
as quoted under "Measured on this workstation".

Works (no second set-up of the lock file):
the same run while another process holds a shared lock on byte 0 of that lock file,
measured on 2026-12-20 at 08:10-05:00:

```text
# the same trace while a stand-in process held a shared fcntl lock on the lock file
1869294 1797772224.521 openat(AT_FDCWD, "~/.cache/pants/lmdb_store/files/0/lock.mdb", O_RDWR|O_CREAT|O_CLOEXEC, 0644) = 12
1869294 1797772224.521 fcntl(12, F_SETLK, {l_type=F_WRLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = -1 EAGAIN (Resource temporarily unavailable)
1869294 1797772224.521 fcntl(12, F_SETLKW, {l_type=F_RDLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
1869294 1797772225.493 openat(AT_FDCWD, "~/.cache/pants/lmdb_store/files/0/lock.mdb", O_RDWR|O_CREAT|O_CLOEXEC, 0644) = 160
1869294 1797772225.493 fcntl(160, F_SETLK, {l_type=F_WRLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = -1 EAGAIN (Resource temporarily unavailable)
1869294 1797772225.493 fcntl(160, F_SETLKW, {l_type=F_RDLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
1869669 1797772225.560 close(12)        = 0
```

### The walk of every shard

The walk reads each `data.mdb` without opening it through LMDB and changes nothing.

```python
# walk-every-shard-of-the-pants-store.py; run as: python3 -I walk-every-shard-of-the-pants-store.py ~/.cache/pants/lmdb_store
"""Reads every shard of Pants' local store without opening it through LMDB, and says which are damaged.

For each `data.mdb` it checks both meta pages, picks the meta page with the newer transaction, and walks the
free-list tree, the main tree and every named tree under the main tree. A page reached from a parent must carry its
own page number and be a branch or leaf page; an overflow pointer must reach an overflow page. Nothing is written.
"""
import os
import struct
import sys
import time

PAGE = 4096
BRANCH, LEAF, OVERFLOW, META = 0x01, 0x02, 0x04, 0x08
LEAF_OF_FIXED_SIZE_ITEMS = 0x20
BIGDATA, SUBDATA = 0x01, 0x02
MAGIC = 0xBEEFC0DE
# A user-space mapping on x86-64 cannot be larger than this, so a larger map size was never configured by anyone.
ADDRESS_SPACE = 1 << 47
NO_PAGE = 0xFFFFFFFFFFFFFFFF
PROBLEMS_SHOWN = 6


def header(page):
    """Own page number, flags, lower and upper of one page."""
    number, _pad, flags, lower, upper = struct.unpack_from('<QHHHH', page, 0)
    return number, flags, lower, upper


def meta_of(page):
    """The fields of a meta page this check reads, or None when the page is no meta page."""
    number, flags, _lower, _upper = header(page)
    if not flags & META:
        return None
    magic, version = struct.unpack_from('<II', page, 16)
    if magic != MAGIC:
        return None
    return {
        'number': number, 'version': version, 'mapsize': struct.unpack_from('<Q', page, 32)[0],
        'free_root': struct.unpack_from('<Q', page, 80)[0], 'main_root': struct.unpack_from('<Q', page, 128)[0],
        'last': struct.unpack_from('<Q', page, 136)[0], 'txn': struct.unpack_from('<Q', page, 144)[0],
    }


def walk(handle, root, last, problems, seen, tree):
    """Walks one tree with a work stack and appends what it finds wrong to `problems`."""
    if root == NO_PAGE:
        return
    stack = [(root, 'root')]
    while stack and len(problems) < PROBLEMS_SHOWN:
        number, parent = stack.pop()
        if number > last:
            problems.append(f'{tree}: page {number} named by {parent} lies past the last page {last}')
            continue
        if number in seen:
            problems.append(f'{tree}: page {number} is reached twice (again from {parent})')
            continue
        seen.add(number)
        handle.seek(number * PAGE)
        page = handle.read(PAGE)
        own, flags, lower, _upper = header(page)
        if own != number:
            problems.append(f'{tree}: page {number} named by {parent} carries the page number {own}')
            continue
        if flags & BRANCH:
            for offset in struct.unpack_from(f'<{(lower - 16) // 2}H', page, 16):
                low, high, node_flags, _key = struct.unpack_from('<HHHH', page, offset)
                stack.append((low | (high << 16) | (node_flags << 32), f'branch page {number}'))
        elif flags & LEAF:
            if flags & LEAF_OF_FIXED_SIZE_ITEMS:
                continue
            for offset in struct.unpack_from(f'<{(lower - 16) // 2}H', page, 16):
                _low, _high, node_flags, key_size = struct.unpack_from('<HHHH', page, offset)
                data_at = offset + 8 + key_size
                if node_flags & BIGDATA:
                    target = struct.unpack_from('<Q', page, data_at)[0]
                    if target > last:
                        problems.append(f'{tree}: overflow page {target} named by leaf {number} lies past the last page')
                        continue
                    handle.seek(target * PAGE)
                    target_own, target_flags, _l, _u = header(handle.read(16))
                    if target_own != target or not target_flags & OVERFLOW:
                        problems.append(f'{tree}: leaf {number} names overflow page {target}, which carries number {target_own}')
                elif node_flags & SUBDATA and tree == 'main':
                    sub_root = struct.unpack_from('<Q', page, data_at + 40)[0]
                    walk(handle, sub_root, last, problems, seen, f'named tree under leaf {number}')
        else:
            problems.append(f'{tree}: page {number} named by {parent} is neither branch nor leaf (flags {flags:#x})')


def check(path):
    """One line of findings for one shard file."""
    size = os.path.getsize(path)
    problems = []
    with open(path, 'rb') as handle:
        metas = [meta_of(handle.read(PAGE)), meta_of(handle.read(PAGE))]
        for index, meta in enumerate(metas):
            if meta is None:
                problems.append(f'page {index} is no meta page')
            elif meta['mapsize'] < (meta['last'] + 1) * PAGE or meta['mapsize'] > ADDRESS_SPACE:
                problems.append(f"meta page {index} holds a map size no store can have ({meta['mapsize']})")
        valid = [meta for meta in metas if meta is not None]
        if valid:
            newest = max(valid, key=lambda meta: meta['txn'])
            seen = set()
            walk(handle, newest['free_root'], newest['last'], problems, seen, 'free list')
            walk(handle, newest['main_root'], newest['last'], problems, seen, 'main')
            summary = f"transaction {newest['txn']}, last page {newest['last']}"
        else:
            summary = 'no valid meta page'
    changed = time.strftime('%Y-%m-%dT%H:%M:%S', time.localtime(os.path.getmtime(path)))
    return f"{'DAMAGED' if problems else 'whole  '} {size:>11} bytes, changed {changed}, {summary}" + ''.join(f'\n      {p}' for p in problems)


store = sys.argv[1]
for family in sorted(os.listdir(store)):
    for shard in sorted(os.listdir(os.path.join(store, family))):
        data = os.path.join(store, family, shard, 'data.mdb')
        if os.path.isfile(data):
            print(f'{family}/{shard}: {check(data)}', flush=True)
```

Fails (shown first on the shard already known to be damaged,
as the control that the walk can find damage):

```text
# the walk on the copy of files/f that was moved aside
kept-corrupt/f: DAMAGED    56913920 bytes, changed 2026-12-20T01:32:38, transaction 4937, last page 13894
      page 0 is no meta page
      meta page 1 holds a map size no store can have (996996333550439390)
      named tree under leaf 2919: page 2784 named by branch page 2921 carries the page number 140706685403232
      named tree under leaf 2919: page 2790 named by branch page 0 carries the page number 140706685419664
```

```text
# the walk of the live store at 2026-12-20T08:06:27-05:00, after files/f had been moved aside
files/7: DAMAGED  1338753024 bytes, changed 2026-12-20T08:02:55, transaction 5306, last page 14427
      free list: page 16290 named by branch page 3888 lies past the last page 14427
      free list: page 21189 named by branch page 3888 lies past the last page 14427
```

Works:
the other 47 shards of that walk read `whole`,
and after `files/7` was moved aside at 08:07:47-05:00 all 48 did,
until the damage of 08:10:25-05:00.
After the five damaged shards of the 08:25:07-05:00 walk were moved aside,
with the holder of shared locks running and the daily update stopped,
the walk of 08:25:35-05:00 read 48 shards `whole`.

## Verified workarounds

### Move the damaged shard aside

```sh
# name the shard the error names; nothing may hold it (fuser prints nothing)
fuser ~/.cache/pants/lmdb_store/files/f/data.mdb ~/.cache/pants/lmdb_store/files/f/lock.mdb
mkdir --parents ~/.cache/pants/lmdb_store-shards-moved-aside
mv --no-target-directory ~/.cache/pants/lmdb_store/files/f ~/.cache/pants/lmdb_store-shards-moved-aside/files-f
```

The next Pants run makes the shard again and passes
(`pants --no-pantsd export-codegen //:lint.chromapm-cache-folder-names` exited 0 at 08:00:38-05:00 with a new `files/f`).
The shard goes to a sibling folder on the same file system,
never to another one:
a damaged `data.mdb` can report an apparent size of hundreds of petabytes,
and a move across file systems copies.
Tradeoff:
the file contents cached in that shard are read and stored again,
the damage can return as long as release 2.33.2 runs,
and done while other Pants processes run without a holder of shared locks it brings the damage back within minutes
("Readings that were wrong").
Run the walk afterwards:
a second shard was damaged here and only the walk showed it before a run met it.

### A process that holds a shared lock on each lock file, in place from 2026-12-20T08:19:30-05:00 to 09:31:12-05:00

While another process holds a shared `fcntl` lock on byte 0 of a shard's `lock.mdb`,
neither open of a Pants run is granted the exclusive lock
(the second trace under "Verification"),
so no run sets the lock file up again under a running writer.
Tradeoffs:
it does not stop a closing copy from clearing the live copy's reader slots,
so a read in that process can still meet pages a writer reused;
it covers a shard only while the holder lives and only shards that existed when it started,
so a shard made again after a move is uncovered until the holder starts again;
with no set-up of a lock file ever happening again,
the reader slots of crashed Pants processes are no longer wiped,
so a shard can in time answer `MDB_READERS_FULL`,
which stopping the holder ends;
and it is a stopgap for a tool's defect that the tool's own release removes.
It was measured on one shard for one run,
then started as the capped user unit `pants-store-shared-lock-holder.service`,
which held 48 shared locks at its start
(`lslocks --pid <its process>` listed 48 read locks)
and took the lock of each of the five shards that were made again at 08:25-05:00.
What it carried:
one check at 08:25:35-05:00,
three plugin builds run at once at 08:26:04-05:00,
and the daily update that ran from 08:40:19-05:00 to 09:24:05-05:00 on Pants 2.34.0,
whose journal holds no `MDB_` line.
It was stopped at 09:31:12-05:00,
once the repository ran Pants 2.34.0 and no tree on 2.33.2 was left.
Its script was never part of the repository;
it is kept here for a tree that still runs Pants 2.33:

```python
# hold-a-shared-lock-on-every-shard-of-the-pants-store.py
"""Stopgap for Pants 2.33.2 until the checkout runs Pants 2.34.0: holds a shared fcntl lock on byte 0 of every
`lock.mdb` of Pants' local store, so no Pants process is granted the exclusive lock and none sets a lock file up again
under a running writer (doc/troubleshooting/pants-2-33-opens-its-lmdb-store-twice-in-a-process-and-concurrent-runs-corrupt-a-shard.md).

It locks only a lock file LMDB has already set up (its first four bytes are LMDB's magic), opens each file once and
never closes a descriptor it holds a lock through, because closing any descriptor of a file drops every lock the
process holds on it. A shard that is made again under the same name is picked up at the next scan.

Known limit: with no set-up of the lock file ever happening again, the reader slots of crashed Pants processes are no
longer wiped, so a shard can in time answer MDB_READERS_FULL. Stopping this unit ends that state.

Usage: python3 -I hold-a-shared-lock-on-every-shard-of-the-pants-store.py <lmdb_store folder>
"""
import fcntl
import os
import sys
import time

LMDB_MAGIC_BYTES = bytes.fromhex('dec0efbe')
SECONDS_BETWEEN_SCANS = 0.2


def say(*words):
    print(time.strftime('%H:%M:%S'), *words, flush=True)


def lock_files_of(store):
    """Every shard's lock file path under the store."""
    for family in sorted(os.listdir(store)):
        family_folder = os.path.join(store, family)
        if not os.path.isdir(family_folder):
            continue
        for shard in sorted(os.listdir(family_folder)):
            yield os.path.join(family_folder, shard, 'lock.mdb')


def main():
    store = sys.argv[1]
    held = {}
    while True:
        for path in lock_files_of(store):
            try:
                status = os.stat(path)
            except FileNotFoundError:
                continue
            identity = (status.st_dev, status.st_ino)
            known = held.get(path)
            if known is not None and known[0] == identity:
                continue
            if known is not None:
                os.close(known[1])
                del held[path]
                say('released the lock on the file that stood at', path, 'before it was made again')
            if status.st_size < len(LMDB_MAGIC_BYTES):
                continue
            descriptor = os.open(path, os.O_RDWR)
            taken = False
            try:
                if os.pread(descriptor, len(LMDB_MAGIC_BYTES), 0) == LMDB_MAGIC_BYTES:
                    fcntl.lockf(descriptor, fcntl.LOCK_SH | fcntl.LOCK_NB, 1, 0, os.SEEK_SET)
                    taken = True
            except BlockingIOError:
                # A process holds the exclusive lock while it sets the file up; the next scan tries again.
                taken = False
            if taken:
                held[path] = (identity, descriptor)
                say('holding a shared lock on', path, '| held now:', len(held))
            else:
                os.close(descriptor)
        time.sleep(SECONDS_BETWEEN_SCANS)


main()
```

## What does not work

- Running the task again:
  every run fails on the same shard until that shard is gone.
- Moving one shard aside and assuming the store is whole:
  see "Readings that were wrong".
- Passing `--no-pantsd`,
  or dropping it:
  the bootstrap scheduler is made in the constructor every run goes through,
  and the fix's own text names `--no-pantsd` runs as a case.
  A run with the daemon was not traced here.

## Upstream filing decision

Nothing is filed and nothing is posted.

- `.out-of-scope/` was read on 2026-12-20 and holds no entry about Pants or LMDB.
- Duplicate search on 2026-12-20,
  `gh search issues --repo pantsbuild/pants` with `MDB_INVALID`,
  `File is not an LMDB file` and `MDB_CORRUPTED`:
  the first two found nothing,
  the third found [issue 18726](https://github.com/pantsbuild/pants/issues/18726#:~:text=you%20likely%20have%20a%20corrupted%20LMDB%20store)
  (open,
  about a damaged store whose cause was unknown) and issue 19502 (closed,
  about another error).
- Work on the code path,
  `gh search prs --repo pantsbuild/pants` with `lmdb`,
  `bootstrap scheduler` and `sharded_lmdb`:
  pull request 23746,
  "Share one LMDB environment per shard per process",
  merged on 2026-11-05 and part of `release_2.34.0`.
  It describes this defect and removes it.

The six constraints:

1.  Upstream's fault:
    yes,
    Pants opened one store twice in a process against LMDB's written rule.
2.  Upstream can fix it:
    yes,
    it did.
3.  The use is supported:
    yes,
    one store shared by every Pants process of an account is the default.
4.  A contribution would be welcome:
    not weighed further,
    since nothing is contributed;
    `docs/docs/contributions/index.mdx` on the default branch,
    read on 2026-12-20,
    welcomes LLM-assisted code contributions with disclosure.
5.  Upstream will likely fix it:
    it is fixed.
6.  A prototype of a fix:
    none of ours is needed.
    The candidate fix was checked against this incident first:
    it is absent from the installed release and present in the next one
    (the compare answers under "Verification"),
    and the trace of the installed release shows the double open the fix removes.

A comment on issue 18726 would add nothing its thread and the merged pull request do not already hold,
so none is drafted.
No draft exists,
so there is no risk to a poster to weigh and no readiness check to run.

## What this repository does

The repository runs Pants 2.34.0 since the merge `ec7734ffa60` of 2026-12-20T08:37:49-05:00:
the `pants` entry of `chromapm.plan.jsonc`,
its lock row in `chromapm.lock.json` and `pants_version` in `pants.toml` moved together,
the plan picks the free-threaded `cp314t` release asset on purpose,
and the `sandboxer` sidecar keeps its new default of on.
Measured in the main checkout right after its install:

```text
# the trace of "The trace" on Pants 2.34.0, one run: one open of the lock file and no close
2757227 1797773909.247 openat(AT_FDCWD, "~/.cache/pants/lmdb_store/files/0/lock.mdb", O_RDWR|O_CREAT|O_CLOEXEC, 0644) = 13
2757227 1797773909.247 fcntl(13, F_SETLK, {l_type=F_WRLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = -1 EAGAIN (Resource temporarily unavailable)
2757227 1797773909.247 fcntl(13, F_SETLKW, {l_type=F_RDLCK, l_whence=SEEK_SET, l_start=0, l_len=1}) = 0
```

(the exclusive lock is refused there because the holder of shared locks still ran).
`//:check.files`,
and `build`,
`lint.types` and `test.unit` of `package/monorepo-task/core-exec` exited 0 under it,
and the walk of 08:39:34-05:00 read 48 shards `whole`.

Two things a move of the Pants version meets:

- Pants refuses a tree whose `pants_version` differs from the program that runs
  (`Version mismatch: Requested version was 2.34.0, our version is 2.33.2.`),
  so the check a landing runs right after the merge fails until the main checkout has installed the new release,
  and a worktree still on the old version fails the other way round until it merges `main`.
- `pants run //:chromapm.install` cannot start under the old program for the same reason;
  `node package/monorepo-task/core-exec/src/chromapm.ts install` is the same entry without Pants.

The unit that held the shared locks was stopped at 2026-12-20T09:31:12-05:00.
A trace of one run right after,
with four other Pants processes running,
showed one open of the lock file and no close,
and the walk at 09:31:17-05:00 read 48 shards `whole`.
What is not yet shown is a heavy load without that unit:
the first is the daily update of 2026-12-21,
and [the handover](../handover/cli-git-rust-implementation.md) says what to read after it.
