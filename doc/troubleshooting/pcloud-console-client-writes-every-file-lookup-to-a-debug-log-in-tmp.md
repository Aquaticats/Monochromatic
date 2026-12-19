# pCloud console client 2.0.1 writes every file lookup to `/tmp/psync_err.log`, which grows without bound

Written by a Claude Code session on 2026-12-19 from its own measurements on this workstation.

## Symptom

The client's library appends a line to `/tmp/psync_err.log` for routine events:
each file lookup,
each directory read,
each status change.
Nothing rotates or caps the file.
On this workstation `/tmp` is a RAM-backed file system,
so the file holds memory:

```text
# this workstation, 2026-12-19T00:36-05:00
/tmp/psync_err.log   2.28572 GiB, written by the daemon started 2026-12-15T16:15:07-05:00
```

The most common line shapes in its last 2,000 lines were:

```text
status change NOTICE: pcallbacks.c:N (function status_change_thread): sending status
psync_fs_readdir NOTICE: pfs.c:N (function psync_fs_readdir): returning N
psync_fs_getattr NOTICE: pfs.c:N (function psync_fs_getattr): returning ENOENT for /
psync_fs_getattr NOTICE: pfs.c:N (function psync_creat_to_file_stat): getting stat f
```

Upstream users report the same file at 6 GB,
47 GB,
265.9 GB and over 100 GB
([issue 54](https://github.com/pCloud/console-client/issues/54),
[issue 178](https://github.com/pCloud/console-client/issues/178)).

## Root cause

Three facts meet.

The library's default level is `D_NOTICE`,
the most detailed one,
and nothing in the build sets another
([`plibs.h` lines 53 to 59](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/plibs.h#L53-L59)):

```c
// pCloudCC/lib/pclsync/plibs.h
#ifndef DEBUG_LEVEL
#define DEBUG_LEVEL D_NOTICE
#endif

#define IS_DEBUG (DEBUG_LEVEL>=D_WARNING)

#define DEBUG_FILE "/tmp/psync_err.log"
```

`pCloudCC/CMakeLists.txt` builds the library with `make fs`;
the only line that sets `DEBUG_LEVEL` is the Makefile's `debugfs` target,
which the build never calls.

The `debug()` macro compares the level with `DEBUG_LEVEL`,
but three return macros call the writer directly at `D_NOTICE`
([`plibs.h` lines 113 to 115](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/plibs.h#L113-L115)):

```c
// pCloudCC/lib/pclsync/plibs.h
#define PRINT_RETURN(x) ((x)*psync_debug(__FILE__, __FUNCTION__, __LINE__, D_NOTICE, "returning %d", (int)(x)))
#define PRINT_RETURN_CONST(x) ((x)*psync_debug(__FILE__, __FUNCTION__, __LINE__, D_NOTICE, "returning " #x))
#define PRINT_RETURN_FORMAT(x, format, ...) ((x)*psync_debug(__FILE__, __FUNCTION__, __LINE__, D_NOTICE, "returning %d" format, (int)(x), __VA_ARGS__))
```

They are defined this way whenever `IS_DEBUG` holds,
that is at `D_WARNING` and `D_NOTICE`.
The writer itself never compares the level:
it looks up the level's name and opens the file
([`plibs.c` lines 2456 to 2481](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/plibs.c#L2456-L2481)):

```c
// pCloudCC/lib/pclsync/plibs.c
int psync_debug(const char *file, const char *function, int unsigned line, int unsigned level, const char *fmt, ...){
  // ...
  errname="BAD_ERROR_CODE";
  for (i=0; i<ARRAY_SIZE(debug_levels); i++)
  // ...
    log=fopen(DEBUG_FILE, "a+");
```

So lowering `DEBUG_LEVEL` to `D_WARNING` alone still writes a line for every file system reply that ends in one of these macros.

The one line that names a session pCloud refuses is itself a notice
([`pdiff.c` line 397](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/pdiff.c#L397)):

```c
// pCloudCC/lib/pclsync/pdiff.c
      debug(D_NOTICE, "userinfo returned error %lu %s", (unsigned long)result, psync_find_result(res, "error", PARAM_STR)->str);
```

[The page on a rejected session](pcloud-console-client-stays-up-unmounted-when-pcloud-rejects-its-saved-session.md)
relies on that line,
so a change of level that drops notices must raise it.

## Verification

Builds compared,
each made by the steps of [the backup runbook](../runbook/turn-the-workstations-kopia-backup-back-on.md)
from the fork `Aquaticat/console-client`:

- the build installed on 2026-12-15,
  from fork commit `7d98d2c`,
  whose library sets `D_NOTICE`;
- fork commit [`15738a3`](https://github.com/Aquaticat/console-client/commit/15738a319df2113f14db48263285249ad49847c9),
  `D_WARNING` with the rejected-session line raised;
- fork commit [`abae94f`](https://github.com/Aquaticat/console-client/commit/abae94f4f77c97a48c8b78726607c7ace9c8cff0),
  which adds the level check to the return macros.

Each library's text for the constant return macro,
counted with `strings libpcloudcc_lib.so | grep --count 'returning PSYNC_CRYPTO_'`:
31 in the 2026-12-15 build,
31 in `15738a3`,
0 in `abae94f`.

The running daemon's own lines,
by level,
read from `/tmp/psync_err.log` by their timestamps:

- 2026-12-15 build,
  ten minutes after the file was emptied at about 00:36:
  4 `NOTICE` and 1 `WARNING`.
- `15738a3`,
  started 00:43:55:
  warnings and one `NOTICE` from `pfs.c:922`,
  which is `return PRINT_RETURN(0);` in `psync_fs_readdir`.
- `abae94f`,
  started 00:47:01,
  after a listing of 57 entries two levels deep under `/mnt/pcloud`:
  5 `WARNING` lines and no `NOTICE`.

The drive mounted one second after each start.

The Kopia backup snapshot that ran from 01:28:19 to 01:28:40 on 2026-12-19 ended `Result=success`,
with the drive mounted throughout.
From the `abae94f` start to its end the daemon wrote 93 `WARNING`,
6 `ERROR` and 4 `BUG` lines,
no `NOTICE`,
and the file held 24,574 bytes.
The `ERROR` and `BUG` lines are the library's own database failures on unlinks of its `.refresh` cache markers during folder refreshes around the snapshot,
not on the snapshot's `.tmp` files
(`plibs.c:1492` `FOREIGN KEY constraint failed: INSERT OR IGNORE INTO fstaskde…`,
`plibs.c:1497` `transaction query failed, this may lead to restarting transaction over and over`,
`plibs.c:867` `rolling back transaction as some statements failed`).
[The foreign-key record](pcloud-console-client-foreign-key-rollbacks-lose-no-files.md)
traces the failing statements and checks every PutBlob file on pCloud with its logged length:
no repository file is lost.
The level change cannot cause them:
it only drops lines below `D_WARNING`,
and `IS_DEBUG` and the assert checks are unchanged.

## Verified workarounds

The fork's three commits:
[`6b602c8`](https://github.com/Aquaticat/console-client/commit/6b602c89835580f8f7e0c9bd6c6fabfbfeb65a00) sets the default to `D_WARNING`,
`15738a3` logs the rejected-session line at `D_WARNING`,
and `abae94f` makes the three return macros check the level as `debug()` does.
At `D_NOTICE` they behave as before.
Tradeoffs:
notice detail is gone from the file;
the file still lives in `/tmp` with no cap,
growing at the rate of warnings;
`IS_DEBUG` and the assert checks are unchanged.

## What does not work

- Setting only `DEBUG_LEVEL` to `D_WARNING`:
  the return macros keep writing notices,
  as the `15738a3` daemon's `pfs.c:922` line shows.
- Not tried here,
  and why:
  `D_ERROR`,
  the setting suggested in both upstream threads,
  also turns `IS_DEBUG` off,
  which removes the assert checks and every block under `#if IS_DEBUG`,
  a change of behaviour beyond logging,
  and it drops the rejected-session line unless that is raised to an error.
  Linking the file to `/dev/null`,
  suggested in issue 54,
  is refused by the fork's writer,
  which opens the file with `O_NOFOLLOW`,
  and would drop the rejected-session line too.

## Upstream filing decision

`.out-of-scope/` has no entry for this client.
The behaviour is reported:
[issue 54](https://github.com/pCloud/console-client/issues/54) (2018,
"Debug log should be disabled by default.")
and [issue 178](https://github.com/pCloud/console-client/issues/178) (2023),
both open,
with no reply from a maintainer.
Searched on 2026-12-19 with `gh search issues --repo pCloud/console-client --include-prs` for `psync_err.log`,
`psync_err`,
`DEBUG_LEVEL`,
`log file size` and `PRINT_RETURN`.
The only open pull request touching `plibs.h` is [30](https://github.com/pCloud/console-client/pull/30),
which adds syslog output.

1.  Upstream's fault:
    yes,
    the default and the macros are in its source.
2.  Upstream can fix it:
    yes,
    the fork's three commits are the fix.
3.  Supported use:
    yes,
    the daemon as shipped.
4.  Contributions welcome:
    the repository holds no contribution policy,
    issue template or trust list
    (its root lists `.gitignore`,
    `README.md`,
    `gitcommit.h`,
    `pCloudCC`,
    `pdevice_monitor.c` and `pdevice_monitor.h`;
    it has no `.github` folder);
    no ban was found.
5.  Likely to fix:
    no signal either way;
    the last upstream commit is dated 2026-03-02.
6.  Prototype:
    yes,
    the fork's commits,
    verified as the section "Verification" records.

A new issue would duplicate both threads,
so the contribution is a comment on issue 54,
carrying only what the threads lack:
the return macros that ignore the level,
what `D_ERROR` turns off,
and the rejected-session line.
Posting it puts the poster's account before strangers,
and the readiness check of the troubleshooting skill has not been run,
so this page makes no recommendation;
filing is the owner's decision.

~~~md
Setting `DEBUG_LEVEL` to `D_WARNING` in `plibs.h` is not enough to stop the growth: `PRINT_RETURN`, `PRINT_RETURN_CONST` and `PRINT_RETURN_FORMAT` ([plibs.h lines 113 to 115](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/plibs.h#L113-L115)) call `psync_debug` directly at `D_NOTICE`, and `psync_debug` never compares the level, so every FUSE reply that uses them still writes a line. `D_ERROR` stops them, but it also turns `IS_DEBUG` off, which removes the `assert` checks and every `#if IS_DEBUG` block. It also drops [pdiff.c line 397](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/pdiff.c#L397), the only line that names a saved session pCloud refuses.

A fix that keeps both: default to `D_WARNING`, log the `userinfo returned error` line at `D_WARNING`, and give the three macros the check `debug()` makes, `((D_NOTICE<=DEBUG_LEVEL)?(x)*psync_debug(...):(x))`. Commits: https://github.com/Aquaticat/console-client/commit/6b602c89835580f8f7e0c9bd6c6fabfbfeb65a00, https://github.com/Aquaticat/console-client/commit/15738a319df2113f14db48263285249ad49847c9 and https://github.com/Aquaticat/console-client/commit/abae94f4f77c97a48c8b78726607c7ace9c8cff0. With all three, the daemon wrote 5 warning lines and no notice after listing 57 entries of its drive; with only the level change it still wrote `returning N` notices from `psync_fs_readdir`.

This comment was drafted with AI assistance; the measurements were taken on one Linux workstation.
~~~
