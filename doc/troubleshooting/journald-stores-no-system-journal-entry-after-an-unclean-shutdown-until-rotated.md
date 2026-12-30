# systemd-journald 262.2 and 263 stores no system journal entry before /var/log mounts until rotated

Unapproved and non-final:
observed with root by the coordinating session on 2026-12-15;
the source trace,
tracker searches and this write-up were made by a Pi agent on 2026-12-15.
What was observed and what is inferred are kept apart.
This report cites no owner acceptance.
That first write-up had no reproduction.
On 2026-12-28 a Pi agent reproduced the state in a disposable Google Cloud guest,
without changing this computer and without sudo on this host,
and revised the root cause under "Root cause found by reproduction on 2026-12-28";
nothing was sent to the systemd project.

## Symptom

The machine is on `systemd 262.2-1` (`systemd 262 (262.2-1-arch)`),
`apparmor 5.0.2-2`,
kernel `7.3.8-1-cachyos`,
and `/var/log` is the ZFS dataset `zpcachyos/ROOT/cos/varlog` with 2.5T free.
This boot was the machine's first on AppArmor 5.
`systemd-analyze cat-config systemd/journald.conf` holds `SystemMaxUse=50M` in one file
and `SystemMaxUse=4G` in a later one.
The 50M cap and its drop of early boot lines are recorded in
[journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md](journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md).

The previous boot ended with these last system journal lines:

```text
# 2026-12-15T07:01:01-05:00, system journal of the previous boot
2026-12-15T07:01:01-05:00 <host> systemd-shutdown[1]: Sending SIGTERM to remaining processes...
2026-12-15T07:01:01-05:00 <host> systemd-journald[1006]: Received SIGTERM from PID 1 (systemd-shutdow).
2026-12-15T07:01:01-05:00 <host> systemd-journald[1006]: Journal stopped
```

The kernel ring of the new boot held,
from journald,
only these lines until the rotation:

```text
# 2026-12-15 kernel ring, journald lines of the new boot
[   30.837452] systemd-journald[1013]: Collecting audit messages is disabled.
[   30.940680] systemd-journald[1013]: Received client request to flush runtime journal.
[   30.942250] systemd-journald[1013]: File /var/log/journal/<machine-id>/system.journal corrupted or uncleanly shut down, renaming and replacing: Cannot send after transport endpoint shutdown
```

From then until 2026-12-15T09:20:56-05:00,
two hours and nineteen minutes:

- `sudo journalctl --system --boot=0 --no-pager --quiet | wc --lines` printed `0`.
- `sudo journalctl --boot=0 _PID=1` printed `-- No entries --`.
- A query for the system unit `set-max-cpu-temp.service`,
  restarted twice in that time,
  printed `-- No entries --`;
  its standard error was a journal stream socket.
- User-session entries were stored as usual:
  the boot's first stored entry was a user-session line at 07:01:58;
  in a ten-minute window the stored transports were `journal` 308,
  `stdout` 531 and `syslog` 29,
  with no `kernel` entry.
- `systemd-journald.service` was `active (running)` since 07:01:56 with `NRestarts=0`;
  `systemd-journal-flush.service` was `active (exited)`,
  `Result=success`.
- journald's open files included `/var/log/journal/<machine-id>/system.journal`,
  `user-1000.journal` and one `user-1000@...` archive.
- The directory held,
  beside 64 `user-*` files:

```text
# 2026-12-15 before 09:20:56, selected entries of /var/log/journal/<machine-id>/
-rw-r-----+ 1 root systemd-journal  67108864 2026-12-06 19:05 system@1d01cbfea31144c08c8f82b7efef9fe4-0000000001056b37-000661dc760a64d5.journal
-rw-r-----+ 1 root systemd-journal  67108864 2026-12-08 07:59 system@1d01cbfea31144c08c8f82b7efef9fe4-00000000010d8ffb-000661fffa996bcb.journal
-rw-r-----+ 1 root systemd-journal  83886080 2026-12-13 02:48 system@1d01cbfea31144c08c8f82b7efef9fe4-00000000011b128e-000662569bd2fa94.journal
-rw-r-----+ 1 root systemd-journal  83886080 2026-12-15 01:12 system@1d01cbfea31144c08c8f82b7efef9fe4-0000000001202dbd-0006627f2709b24d.journal
-rw-r-----+ 1 root systemd-journal  16777216 2026-12-15 07:01 system.journal
```

So `system.journal` was still the file last written at the previous boot's shutdown,
and no `system@...journal~` file from this boot existed.
- `/run/log/journal/` was empty.
- `journalctl --disk-usage` said 3.9G and `du` of the directory 4.0G.
- `/var/log/audit/audit.log` held 613 lines with `apparmor="DENIED"`,
  none of them containing `journal`.

At 09:20:56 the repair was `sudo journalctl --rotate`,
exit 0.
Within seconds the system journal stored entries again:

```text
# 2026-12-15T09:20:56-05:00, system journal after the rotation
2026-12-15T09:20:56-05:00 <host> systemd-journald[1013]: Received client request to rotate journal, rotating.
2026-12-15T09:20:56-05:00 <host> systemd-journald[1013]: Vacuuming done, freed 0B of archived journals from /var/log/journal/<machine-id>.
```

The directory then held a new `system.journal` (8388608 bytes at 09:21) and one more archive,
`system@1d01cbfea31144c08c8f82b7efef9fe4-00000000011b128e-000662aaecc4bc87.journal`
(16777216 bytes,
modified 07:01),
which the coordinating session read as the old file.

What is lost:
every kernel,
PID 1 and system-unit line between 07:01:58 and 09:20:56,
except what the kernel ring still holds.

Consequences this repository met:

- A session could not show a system service's new log lines:
  `set-max-cpu-temp.service` restarted twice in the window,
  and its journal query printed `-- No entries --` while its standard error was a journal stream socket.
- Any watch that reads kernel lines from the journal saw none for that time.
  Hardware and kernel messages written in the window remained in the kernel ring only,
  and a journal-based watch saw silence.

## Root cause

The call chain that prints the warning is traced in systemd's source at tag `v262.2`,
commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`
(the latest stable release `v262.2`,
whose package version is `262.2-1`).

The client request to flush the runtime journal at 30.940 is handled by the varlink method `vl_method_flush_to_var()`
([journald-varlink.c][src-journald-varlink-flush]),
which logs the line and calls `manager_full_flush()`:

```c
// src/journal/journald-varlink.c:128-130
log_info("Received client request to flush runtime journal.");
manager_full_flush(m);
log_debug("Client request to flush runtime journal completed.");
```

`manager_full_flush()` calls `manager_flush_to_var()`
([journald-manager.c][src-journald-manager-flush]),
which calls `manager_system_journal_open()` with `flush_requested=true`,
and then returns early when no system journal was opened:

```c
// src/journal/journald-manager.c:1322-1325
(void) manager_system_journal_open(m, /* flush_requested= */ true, /* relinquish_requested= */ false);

if (!m->system_journal)
        return 0;
```

`manager_system_journal_open()` opens `/var/log/journal/<machine-id>/system.journal`
through `manager_open_journal()` with `reliably=true` and `O_RDWR|O_CREAT`
([journald-manager.c][src-journald-manager-open]):

```c
// src/journal/journald-manager.c:374-382
fn = strjoina(m->system_storage.path, "/system.journal");
r = manager_open_journal(
                m,
                /* reliably= */ true,
                fn,
                O_RDWR|O_CREAT,
                m->config.seal,
                &m->system_storage.metrics,
                &m->system_journal);
```

`journal_file_open_reliably()` first calls `journal_file_open()`.
When that returns one of the corruption or state errors,
including `-ESHUTDOWN` annotated `Already archived`,
it prints the warning at line 535
([journal-file-util.c][src-journal-file-util]):

```c
// src/shared/journal-file-util.c:513-523, 535
if (!IN_SET(r,
            -EBADMSG,           /* Corrupted */
            -EADDRNOTAVAIL,     /* Referenced object offset out of bounds */
            -ENODATA,           /* Truncated */
            -EHOSTDOWN,         /* Other machine */
            -EPROTONOSUPPORT,   /* Incompatible feature */
            -EBUSY,             /* Unclean shutdown */
            -ESHUTDOWN,         /* Already archived */
            -EIO,               /* IO error, including SIGBUS on mmap */
            -EIDRM))            /* File has been deleted */
        return r;
...
log_warning_errno(r, "File %s corrupted or uncleanly shut down, renaming and replacing: %m", fname);
```

`log_warning_errno()` formats `%m` from `-r`
(`src/basic/log.c:871-873` sets `errno` from the passed error),
so the suffix `Cannot send after transport endpoint shutdown` is `strerror(ESHUTDOWN)`.
In `journal_file_open()`
([journal-file.c][src-journal-file-verify]),
`-ESHUTDOWN` comes only from a header whose state byte is `STATE_ARCHIVED`:

```c
// src/libsystemd/sd-journal/journal-file.c:723-734
state = f->header->state;

if (state == STATE_ARCHIVED)
        return -ESHUTDOWN; /* Already archived */
if (state == STATE_ONLINE)
        return log_debug_errno(SYNTHETIC_ERRNO(EBUSY),
                               "Journal file %s is already online. Assuming unclean closing.",
                               f->path);
if (state != STATE_OFFLINE)
        return log_debug_errno(SYNTHETIC_ERRNO(EBUSY),
                               "Journal file %s has unknown state %i.",
                               f->path, state);
```

After the warning,
`journal_file_open_reliably()` tries to open the old file read-only as a template,
calls `journal_file_dispose()` to rename it to `*.journal~`,
and calls `journal_file_open()` again to create a new `system.journal` from that template
([journal-file-util.c][src-journal-file-util]):

```c
// src/shared/journal-file-util.c:539-551
r = journal_file_open(-EBADF, fname,
                      (open_flags & ~(O_ACCMODE_STRICT|O_CREAT|O_EXCL)) | O_RDONLY,
                      file_flags, 0, compress_threshold_bytes, NULL,
                      mmap_cache, /* template= */ NULL, &old_file);
if (r < 0)
        log_debug_errno(r, "Failed to continue sequence from file %s, ignoring: %m", fname);

r = journal_file_dispose(AT_FDCWD, fname);
if (r < 0)
        return r;

return journal_file_open(-EBADF, fname, open_flags, file_flags, mode, compress_threshold_bytes, metrics,
                         mmap_cache, /* template= */ old_file, ret);
```

`journal_file_dispose()` is the rename that produces the suffix in the warning message
([journal-file.c][src-journal-file-dispose]):

```c
// src/libsystemd/sd-journal/journal-file.c:4452-4474
int journal_file_dispose(int dir_fd, const char *fname) {
        _cleanup_free_ char *p = NULL;

        assert(fname);

        /* Renames a journal file to *.journal~, i.e. to mark it as corrupted or otherwise uncleanly shutdown. ...
         * ...
         */
        if (!endswith(fname, ".journal"))
                return -EINVAL;

        if (asprintf(&p, "%.*s@%016" PRIx64 "-%016" PRIx64 ".journal~",
                     (int) strlen(fname) - 8, fname,
                     now(CLOCK_REALTIME),
                     random_u64()) < 0)
                return -ENOMEM;

        if (renameat(dir_fd, fname, dir_fd, p) < 0)
                return -errno;

        return 0;
}
```

The source does contain a path that leaves the daemon without a writable persistent system journal.
If `journal_file_dispose()` at line 546 fails,
`journal_file_open_reliably()` returns that error without creating a new file.
If the second `journal_file_open()` at line 550 fails after the rename,
only the new open failed and the old file is already `*.journal~`.
In either case `manager_system_journal_open()` logs a ratelimited warning
(not in the kernel ring if ratelimited) and leaves `m->system_journal` NULL
([journald-manager.c][src-journald-manager-open]):

```c
// src/journal/journald-manager.c:387-393
} else {
        if (!IN_SET(r, -ENOENT, -EROFS))
                log_ratelimit_warning_errno(r, JOURNAL_LOG_RATELIMIT,
                                            "Failed to open system journal: %m");

        r = 0;
}
```

`manager_flush_to_var()` then returns at line 1324 before removing the runtime directory
or touching the `flushed` flag.
The runtime journal stays open,
and every later write goes to `manager_find_journal()`
([journald-manager.c][src-journald-manager-find]),
which checks `m->system_journal` and then prefers the runtime journal:

```c
// src/journal/journald-manager.c:519, 525-526, 545
(void) manager_system_journal_open(m, /* flush_requested= */ false, /* relinquish_requested= */ false);
...
if (m->runtime_journal)
        return m->runtime_journal;
...
return m->system_journal;
```

That fallback would keep system lines in `/run/log/journal/<machine-id>/system.journal`,
not leave `/run/log/journal/` empty as observed,
and it would not explain why the old `system.journal` was still listed and held open.

### Where the observed state departs from the source

The warning being in the kernel ring and not in the system journal is expected by the source:
the main journald sets its own log target to `LOG_TARGET_KMSG` when not on a terminal,
so its own messages go to `/dev/kmsg`
(`src/journal/journald.c:50-55`,
[journald.c][src-journald-main]),
and the kernel ring kept the warning when the system journal stored nothing.

The observed error suffix `Cannot send after transport endpoint shutdown` is `ESHUTDOWN`.
At `v262.2` that error comes only from a header with `state == STATE_ARCHIVED`
(`src/libsystemd/sd-journal/journal-file.c:725-726`,
[journal-file.c][src-journal-file-verify]).
A clean journal shutdown sets `STATE_OFFLINE` on a file whose `archive` flag is false
([journal-file-util.c][src-journal-file-util-state]),
and sets `STATE_ARCHIVED` only after `journal_file_archive()` renamed the file to
`system@<seqnum-id>-<seqnum>-<realtime>.journal` and set `f->archive = true`
([journal-file.c][src-journal-file-archive]):

```c
// src/shared/journal-file-util.c:198
f->header->state = f->archive ? STATE_ARCHIVED : STATE_OFFLINE;
```

```c
// src/libsystemd/sd-journal/journal-file.c:4422-4427, 4431, 4447
if (asprintf(&p, "%.*s@" SD_ID128_FORMAT_STR "-%016"PRIx64"-%016"PRIx64".journal",
             (int) strlen(f->path) - 8, f->path,
             SD_ID128_FORMAT_VAL(f->header->seqnum_id),
             le64toh(f->header->head_entry_seqnum),
             le64toh(f->header->head_entry_realtime)) < 0)
        return -ENOMEM;
...
if (rename(f->path, p) < 0 && errno != ENOENT)
        return -errno;
...
f->archive = true;
```

A file hidden on the root dataset under `/var/log` does reach `STATE_ARCHIVED` at rotation:
`journal_file_archive()` renames the visible path and sets `f->archive = true`
on the hidden open file (`src/libsystemd/sd-journal/journal-file.c:4431-4447`),
and offlining that hidden file then writes `STATE_ARCHIVED`
(`src/shared/journal-file-util.c:198`);
the next boot opens that hidden file before the dataset is mounted,
gets `-ESHUTDOWN`,
and prints the warning.
The archive made at 09:20:56 also has its naming fields from the head entry:
`journal_file_archive()` uses `head_entry_seqnum` and `head_entry_realtime`
(`src/libsystemd/sd-journal/journal-file.c:4422-4426`,
[journal-file.c][src-journal-file-archive]),
and the archive name's realtime field `000662aaecc4bc87` is 2026-12-15T07:01:56.542599-05:00,
the second of the new boot's warning,
not the previous boot's last entry at 07:01:01.
The listing did not record inode numbers or header contents,
so this record does not decide whether the file `--rotate` archived was the old inode or
a file created in the new boot.

The rest of the observed state does not match either source outcome:

- If the source succeeded after the warning,
  `journal_file_dispose()` would leave a `system@<now>-<random>.journal~` file.
  No such file existed,
  and `journal_directory_vacuum()` does not delete a non-empty `*.journal~` unless
  the use or retention limit asks for it
  (`src/libsystemd/sd-journal/journal-vacuum.c:215-260`,
  [journal-vacuum.c][src-journal-vacuum]);
  the observed vacuum at rotation freed `0B`.
- If the source failed to open the system journal,
  `manager_flush_to_var()` would return before removing `/run/log/journal`,
  and `manager_find_journal()` would write to the runtime journal.
  Observed `/run/log/journal/` was empty,
  `systemd-journal-flush.service` succeeded,
  and journald held `/var/log/journal/<machine-id>/system.journal` open.
- If the source succeeded and created a new system journal,
  `manager_flush_to_var()` would copy runtime entries and touch the `flushed` flag,
  and the new system journal would accept later entries.
  Observed matches the runtime removal and `flushed` success,
  but `journalctl --system --boot=0` returned no entries for two hours and nineteen minutes
  and rotation created a new file at 09:21.

The source at `v262.2` therefore showed no branch that prints the warning and then leaves
the daemon holding the old named `system.journal` while storing nothing in it.
That reading was wrong because it assumed `/var/log` was already the mounted ZFS dataset
when journald opened the path.
The path was opened before the dataset was mounted,
so the file the daemon held was a different inode on the root dataset,
hidden under the mount at `/var/log`;
the reproduction and source path under "Root cause found by reproduction on 2026-12-28" settle it.
The earlier guess that journald creates an unnamed file and names it later was also wrong:
`journal_file_open()` creates the file by its path with `openat_report_new()`
at `src/libsystemd/sd-journal/journal-file.c:4201` (`v262.2`,
line 4494 in `v263`),
and no `O_TMPFILE` or `linkat` appears in the path.

### Evidence the next occurrence must keep

To settle which branch ran,
a later occurrence should record these before any rotation:

- Every kernel ring line from `systemd-journald` of that boot with its monotonic timestamp,
  including any `Failed to open system journal`,
  `Failed to continue sequence from file`,
  `Failed to enable post-change timer`,
  `Journal started` and `flushed` lines.
  The ring is where the main daemon's own log goes (`src/journal/journald.c:50`).
- A directory listing with inode numbers,
  sizes and times of every file in `/var/log/journal/<machine-id>/`:
  `sudo ls -lai --time-style=full-iso /var/log/journal/<machine-id>/`,
  including `system.journal`,
  every `system@*.journal` and every `*.journal~`.
- The header of each `system.journal`,
  `system@*.journal` and `*.journal~`,
  with `sudo journalctl --file=<path> --header`,
  or an equivalent dump of state,
  file ID,
  seqnum ID,
  entry counts and head/tail fields.
- Which inodes journald has open:
  `sudo ls -l /proc/<journald-pid>/fd` and `stat` the same files,
  to see whether the open descriptor points at the old inode or a new one.
- `ls -l /run/log/journal/<machine-id>/` and `/run/systemd/journal/flushed`,
  to tell a successful flush from the runtime-journal fallback.
- `sudo journalctl --system --boot=0 --lines=1 --no-pager`
  and `sudo journalctl --boot=0 _PID=1 --lines=1 --no-pager`,
  plus `systemctl show systemd-journald -p MainPID,NRestarts,ActiveEnterTimestamp`.
- `/var/log/audit/audit.log` lines with `apparmor="DENIED"` naming `journal`,
  to rule AppArmor in or out for that boot.

## Verification

Version under test on 2026-12-28:
`systemd 262.2-1` and `systemd 263 (263-1-arch)` on the host,
and `systemd 263-1` in the disposable guest (its first image had 262.2-1);
source tags `v262.2` at commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`
and `v263` at commit `43cffb16c8aa4da3a4511c8636e3ec925fab15c3`,
read from shallow clones of `systemd/systemd`.
The guest reproduction under "Root cause found by reproduction on 2026-12-28" is the runnable harness:
it creates a CachyOS guest with `/var/log` on a ZFS dataset mounted by `zfs-mount.service`,
reboots on 2026-12-28,
and fails as described there.
The other stable lines `v259.11`,
`v260.7` and `v261.5` were not tested.
The source citations were checked against the clones at those commits
and each external link is commit-pinned.

Check at the start of a boot to see whether the system journal is being written:

```sh
# check that the system journal has an entry, a PID 1 entry and the open inode this boot
sudo journalctl --system --boot=0 --lines=1 --no-pager
sudo journalctl --boot=0 _PID=1 --lines=1 --no-pager
sudo ls -lai --time-style=full-iso /var/log/journal/<machine-id>/system.journal
PID=$(systemctl show systemd-journald -p MainPID --value)
sudo ls -l /proc/$PID/fd | grep system.journal
sudo stat -Lc 'dev=%d ino=%i size=%s' /proc/$PID/fd/<fd-of-system.journal>
```

If both queries print `-- No entries --` while user journals have entries,
and the inode of journald's descriptor differs from the named file or the mount order is late,
the system journal is being written to a file the folder does not name.

Patterns observed to work on 2026-12-15 in this state:

- User-session journal files kept storing entries:
  the first stored user-session entry was at 07:01:58,
  and ten minutes of stored transports were `journal` 308,
  `stdout` 531 and `syslog` 29.
- The kernel ring kept its lines,
  including the three journald lines quoted in Symptom.
- `systemd-journald.service` stayed `active (running)` with `NRestarts=0`,
  and `systemd-journal-flush.service` was `active (exited)` with `Result=success`.
- `sudo journalctl --rotate` fixed writing at 09:20:56:
  it exited 0,
  and the next entries were stored.

Patterns observed to fail on 2026-12-15 in this state:

- `sudo journalctl --system --boot=0 --no-pager --quiet | wc --lines` printed `0`.
- `sudo journalctl --boot=0 _PID=1` printed `-- No entries --`.
- `sudo journalctl --boot=0 _SYSTEMD_UNIT=set-max-cpu-temp.service` printed `-- No entries --`
  for a unit that restarted twice while its standard error was a journal stream socket.
- The system journal archive at rotation had mtime 07:01 and size 16777216,
  while a new `system.journal` of 8388608 appeared at 09:21.

Patterns observed in the 2026-12-28 guest reproduction:

- Boot A and Boot B:
  `journalctl --system --boot --lines=3` printed `-- No entries --`
  while user journal entries stored and journald's descriptor pointed at a root-filesystem inode
  (`dev=66307 ino=8049` on Boot A) different from the visible dataset inode (`dev=49 ino=7`).
- Boot B:
  the kernel ring printed the `Cannot send after transport endpoint shutdown` warning,
  and the hidden root directory held a `*.journal~` while the visible directory held none.
- Boot A rotation:
  the visible old inode was archived under a name whose head fields matched the hidden file,
  and the hidden file changed to `State: ARCHIVED`.
- Boot C after the ordering drop-in:
  the system journal stored the current boot's entries,
  journald's descriptor and the visible inode matched (`dev=49 ino=10`),
  and no warning appeared.

## Verified workarounds

### Mount /var/log before the flush

The ordering fix tested in the guest on 2026-12-28 is a drop-in on `systemd-journal-flush.service`:

```ini
# /etc/systemd/system/systemd-journal-flush.service.d/mount-var-log-first.conf
[Unit]
Wants=zfs-mount.service zfs-import.target
After=zfs-mount.service
```

It stands on this computer since 2026-12-29T20:26:00-05:00,
with the owner's yes ([the answer][journal-answer]);
`systemd-analyze verify` had no objection,
and systemd has read it.
The next boot is the first one that uses it.
With it,
`systemd-journal-flush` waited for `zfs-mount` and the dataset was mounted first.
On Boot C the guest measured `zfs-mount` start 5.983 s (`5982654`),
`var-log.mount` active 6.017 s (`6016733`),
and `systemd-journal-flush` start 6.023 s (`6023050`),
against 3.711 s (`3710657`) for the flush and 6.011 s (`6010835`) for `zfs-mount` on Boot B.
The system journal then had entries for the current boot,
journald's descriptor matched the visible inode,
and no warning was printed.
Tradeoff:
the flush itself starts later,
about 2.3 s on the guest (6.023 s against 3.711 s).
The boot as a whole gains no wait for the pool:
`systemd-tmpfiles-setup`,
the next unit ordered after the flush,
is also ordered after `local-fs.target`,
which `zfs-mount` precedes.
On this computer,
at the boot of 2026-12-28,
`zfs-mount` ended at 13.202 s,
`local-fs.target` was reached at 13.203 s and `systemd-tmpfiles-setup` started at 13.218 s;
the flush took 0.038 s (12.086 s to 12.124 s),
which is what the drop-in moves behind the mount.
If the pool import hangs or fails,
the flush waits for that unit to end,
as `local-fs.target` does without the drop-in.
No ordering loop arises on this computer:
none of the 31 units that `zfs-mount` starts after,
followed through every step of `systemctl show --property=After` on 2026-12-28,
is `systemd-journal-flush`.

An alternative with no drop-in is to make systemd know `var-log.mount` before boot,
by keeping `/etc/zfs/zfs-list.cache/<pool>` through the ZED cacher or by a static mount unit or `/etc/fstab` entry;
then `RequiresMountsFor=/var/log/journal` orders the flush after that mount.
That alternative was not tested in the guest here,
and its cost is keeping that cache or unit in step with the pool.
A unit that rotates once after boot when the system journal is silent was not chosen
because it still loses the boot's entries before the rotation and treats the symptom.

### Rotate the journal as root

Rotate the journal as root:

```sh
# 2026-12-15T09:20:56-05:00, verified in the observed boot
sudo journalctl --rotate
```

Exit 0;
within seconds journald logged the rotation and vacuum lines and stored system entries again.
Tradeoff:
the entries from 07:01:58 to 09:20:56 are already lost and rotation does not recover them;
the rotation request is handled by `vl_method_rotate()`
([journald-varlink.c][src-journald-varlink-rotate]) and `manager_rotate()` rotates every open journal,
system and user,
and archives offline user journals
(`src/journal/journald-manager.c:714-740`,
[journald-manager.c][src-journald-manager-rotate]),
so user journal files also start new archive segments;
it treats the symptom,
not the cause,
and after a clean reboot the same hidden root file is opened again unless the order is fixed;
rotation also sets the hidden file to `STATE_ARCHIVED`,
so the next boot prints the warning.
The rotation path archives the open system journal and opens a new one through `journal_file_rotate()`
(`src/shared/journal-file-util.c:447-486`,
[journal-file-util.c][src-journal-file-util-rotate]),
which is why writing resumes.

Before rotating,
keep the evidence listed under "Evidence the next occurrence must keep";
otherwise the rotation replaces the file and loses the chance to tell which branch ran.

## What does not work

- Reading the journal for the missing window:
  `journalctl --system --boot=0`,
  `journalctl --boot=0 _PID=1` and a unit query all returned no entries,
  and the unit that restarted twice had no stored lines although its standard error was a journal stream socket.
- Waiting for recovery without rotating:
  from 07:01:56 to 09:20:56 the system journal stored nothing,
  journald stayed `active (running)` with `NRestarts=0`,
  and `systemd-journal-flush.service` had already succeeded.
- Blaming the 50M cap or vacuum:
  the later `SystemMaxUse=4G` assignment wins over the 50M file,
  disk usage was 3.9G of 4.0G by `du`,
  rotation vacuum freed `0B`,
  and the old archives from 2026-12-06 and 2026-12-08 were still present.
- Blaming an AppArmor denial on this first AppArmor 5 boot:
  `/var/log/audit/audit.log` had 613 `apparmor="DENIED"` lines,
  none containing `journal`.
- Treating the warning in the kernel ring as stored in the journal:
  the warning goes to `/dev/kmsg`,
  not to the system journal.

Rejected with the evidence of 2026-12-28:

- An unclean shutdown as the trigger:
  the 2026-12-28 guest reproduced after clean `systemctl reboot`,
  and the 2026-12-19 host occurrence also followed a clean reboot.
- The guess that journald creates an unnamed file and names it later:
  `journal_file_open()` uses `openat_report_new()` by path at line 4201 in `v262.2`,
  and no `O_TMPFILE` or `linkat` exists in this path.
- An initrd journald handing over a persistent file:
  `journald-config.c:122-124` forces `STORAGE_VOLATILE` in the initrd,
  and the guest with a `systemd` initrd hook reproduced the same failure.
- ZFS rename,
  reflink,
  `copy_file_range`,
  fs-verity or `chattr +C` as the failing step:
  the guest reproduced without them,
  and rotation over an existing name worked on the ZFS dataset.
- The 4G cap or vacuum deleting the new file:
  vacuum runs before the flush opens the file,
  scans the visible directory after mount,
  and disk usage was 3.6G to 3.7G of 4G.

Not tried:
restarting `systemd-journald` during a session;
inspecting the hidden root files on this host;
testing other systemd release lines or other ZFS mount arrangements.

## Upstream filing decision

`.out-of-scope/` was read on 2026-12-15:
none of `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md` or `typescript-project-references.md` covers systemd,
journald or this symptom,
so no exemption matches.
Not filed,
and nothing was sent to the systemd project.
No recommendation to file is made.
The 2026-12-28 reproduction and source path under "Root cause found by reproduction on 2026-12-28"
update the factual basis of the six constraints,
but constraint 4 still fails and no human owner has accepted the analysis.

### Duplicate search

Queries were run with `gh` on 2026-12-15 against `systemd/systemd`,
open and closed issues and pull requests:

- `gh search issues --repo systemd/systemd --state open --limit 50 "journal corrupted or uncleanly shut down renaming and replacing"`
  returned five issues:
  `#16173` (open,
  log the corruption warning to the journal once done with it,
  not just kmsg),
  `#38002` (open,
  journald crashes with SIGABRT),
  `#32223` (soft-reboot SIGKILLs units),
  `#23005` (network DHCP) and `#42615` (TPM2).
  Only `#16173` and `#38002` are journald records.
- `gh search issues --repo systemd/systemd --state closed --limit 50 "journal corrupted or uncleanly shut down renaming and replacing"`
  returned fifteen issues;
  the matching journal ones were `#29451` (closed,
  "About File system.journal corrupted or uncleanly shut down,
  renaming and replacing",
  2023,
  systemd 253,
  one comment "same error",
  no diagnosis),
  `#23651` (closed,
  journal-remote version too ancient),
  `#35648` (closed journald SIGABRT),
  `#43168` (closed journald core dump after sleep),
  `#8711` (closed `journal_file_rotate()` E2BIG),
  `#30195` (closed SIGKILL on soft-reboot),
  `#28250` (closed rotation on monotonic clock jump),
  `#29167` (closed journalctl assertion on corrupted journal) and `#4449` (closed journal-flush restart loop).
- `gh search issues --repo systemd/systemd --state open --limit 50 "journald system journal"` returned none.
- `gh search issues --repo systemd/systemd --state closed --limit 50 "journald system journal"` returned none.
- `gh search issues --repo systemd/systemd --state open --limit 50 "journald system journal empty after boot"` returned none;
  the same closed query returned none.
- `gh search issues --repo systemd/systemd --state open --limit 50 "journald not writing system journal until rotate"` returned none;
  the same closed query returned none.
- `gh search issues --repo systemd/systemd --state open --limit 50 "system.journal no entries after boot"` returned none;
  the same closed query returned none.
- `gh search issues --repo systemd/systemd --state open --limit 50 "journald ESHUTDOWN system.journal"` returned none;
  the same closed query returned none.
- `gh search issues --repo systemd/systemd --state open --limit 50 "system.journal rotate no entries"` returned none;
  the same closed query returned none.
- `gh search prs --repo systemd/systemd --state open --limit 50 "journal corrupted or uncleanly shut down"` returned none.
- `gh search prs --repo systemd/systemd --state closed --limit 50 "journal corrupted or uncleanly shut down"`
  returned `#43507` (merged,
  log the error that made a journal file unusable),
  `#22796` (closed,
  journal fix when var is full) and `#24058` (merged,
  log filtering per unit),
  none about silent system journal writes.
- `gh search prs --repo systemd/systemd --state open --limit 50 "journal_file_open_reliably"` returned `#43467` (open,
  torn header reads against a live writer).
- `gh search prs --repo systemd/systemd --state closed --limit 50 "journal_file_open_reliably"`
  returned `#44226` (merged,
  set sequence number ID at creation),
  `#43507` and `#9014` (journal-remote fuzzer).

The matching threads were read in full:
`#29451` has a systemd 253 Fedora 38 report of the warning appearing at every boot,
with no diagnosis and one "same error" comment;
`#16173` asks for the corruption message to be logged to the journal after rotation,
not a missing system journal;
`#38002` is a journald SIGABRT watchdog record and not this symptom.
No existing issue or pull request reports that a boot stores no system journal entry until rotation.

### Work in progress

Searched on 2026-12-15:

- `gh pr list --repo systemd/systemd --state open --limit 50 --search "journal-file"`
  returned 50 open pull requests touching journal files or nearby code.
  The journal-file ones were `#44100` (segmented format,
  draft),
  `#45201` (fuzz-journal-file),
  `#43510` (skip empty journal files on open),
  `#44579` (sd-journal entry comparison),
  `#43769` (journal-verify online files),
  `#43467` (torn header reads),
  `#45378` (journalctl `--rotate` with vacuum options),
  `#44773` (cursor file with since),
  `#44797` (journal-remote retention),
  `#31276` (object cache draft),
  `#44702` (journal-remote size limit),
  `#8654` (fsync errors),
  `#44024` (journal-remote naming),
  `#43819` (keep-free percentages),
  `#45001` (boottime) and `#42640` (FDStore varlink).
  None is about this symptom.
- The bodies of `#43467` and `#43510` were read:
  `#43467` fixes torn header reads by readers racing a live writer,
  and `#43510` skips a zero-length file created before its header;
  neither concerns a system journal that keeps its old file and stores nothing.
- `gh api "repos/systemd/systemd/branches?per_page=100" --paginate --jq ".[].name"`
  piped to a case-insensitive match for `journal`,
  `rotate` or `corrupt` printed no branch.
- Recent commits touching the traced files were listed:
  `src/shared/journal-file-util.c` has no commit after `eef530057006` (2026-09-10) in the 20 returned;
  `src/libsystemd/sd-journal/journal-file.c` has commits on 2026-12-07 (`468d4ce29bff`,
  `88e7fc580e8d`),
  2026-12-03 (`dd7d1da7a512`),
  2026-11-16 (`c60341fa3768`),
  none named for this state.
- The cited warning line and the `return -ESHUTDOWN; /* Already archived */` line still exist
  on `main` on 2026-12-15 (checked through the contents API).

### The six constraints

1.  Is it really upstream's fault?
    Mostly yes,
    reproduced in the guest:
    journald opens `/var/log/journal/<machine-id>/system.journal` before the ZFS dataset is mounted,
    writes the hidden root inode,
    and rotation renames the visible file using the hidden file's header fields.
    Part of the trigger is the host's ZFS setup having no mount unit known to systemd before boot,
    but the silent hidden write and the rename using another file's header are journald's behavior.
2.  Can upstream fix it?
    Yes:
    ordering or a check that the path's mount has not changed could avoid it,
    and the ordering drop-in was verified in the guest;
    no minimal upstream source patch was prototyped.
3.  Are they supporting this use case?
    Partly established.
    Persistent system journals under `SystemMaxUse=4G` are supported,
    and no doc or test describes this state;
    the combination of a ZFS `/var/log` mounted by `zfs-mount.service`,
    the 50M then 4G cap and many user journals was not shown to be outside the supported use case.
4.  Would the repository welcome our contribution?
    No:
    `docs/CONTRIBUTING.md` has a policy on Large Language Models (LLMs) and AI tooling.
    It says AI tools cannot be treated as author,
    co-author or be credited,
    that the contributor must have done the thinking,
    planning and understanding before tooling,
    and that "Unguided use of those tools or the inability to prove understanding of the code contributed
    will result in a loss of trust in that contributor by project maintainers which can then lead to exclusion".
    This filing would be drafted by an agent from an analysis without a human owner who did the thinking,
    so a human filing it could not truthfully own the analysis as the policy asks.
    No separate trust or blocklist file was found in the repository:
    searches for `vouch`,
    `blocklist`,
    `denylist` and `trust list` over the tree and `.github/` found none,
    and `.github/workflows/` has no auto-close or trust-list workflow for issues.
5.  Will they likely fix it?
    Not established.
    No existing issue matches,
    and no maintainer has declined a comparable request;
    absence of a matching report is not a signal either way.
6.  Has a minimal fix been prototyped?
    An ordering drop-in was verified in the guest,
    but no minimal upstream source patch was prototyped.
    Constraint 4 does not hold,
    so the auto-prototype trigger does not apply.

### Readiness check

1.  Reproduce on the latest release and every other maintained major line:
    reproduced on `v263` (`systemd 263-1`) in the disposable guest on 2026-12-28;
    source was read at `v262.2` commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`
    and `v263` commit `43cffb16c8aa4da3a4511c8636e3ec925fab15c3`.
    The release list was read on 2026-12-15:
    `v262.2`,
    `v259.11`,
    `v260.7` and `v261.5`;
    `v259.11`,
    `v260.7` and `v261.5` were not tested.
2.  Read prior art in the code the bug touches:
    run on 2026-12-15.
    Read `#29451`,
    `#16173`,
    `#38002`,
    `#43507`,
    `#44226`,
    `#43467` and `#43510`
    as recorded under Duplicate search and Work in progress.
3.  Fit the target's intake:
    read on 2026-12-15,
    not applied to a filing.
    `docs/CONTRIBUTING.md`,
    `.github/ISSUE_TEMPLATE/bug_report.yml`,
    `.github/ISSUE_TEMPLATE/config.yml` and `.github/ISSUE_TEMPLATE/feature_request.yml` were read.
    Issues must name the systemd version and distribution and explain how to reproduce;
    the bug form asks for version (required),
    distribution,
    kernel,
    architecture,
    component,
    expected and unexpected behaviour,
    steps to reproduce and additional output.
    Blank issues are enabled (`blank_issues_enabled: true`).
    Required fields:
    version;
    fields only a reporter can answer:
    distribution,
    kernel and architecture.
    A reproduction now exists under "Root cause found by reproduction on 2026-12-28";
    the earlier draft is still marked do not file because constraint 4 fails and no human owner accepted the analysis.
4.  Read what automation does to a new filing:
    run on 2026-12-15.
    `.github/workflows/issue-labeler.yml` runs on opened issues,
    parses the bug or feature form and applies labels from the component field through
    `.github/advanced-issue-labeler.yml`;
    `.github/workflows/development-freeze.yml` applies to pull requests only;
    `.github/workflows/claude-review.yml` runs on PR labels or comments,
    not on a new issue.
    No issue auto-close,
    stale or trust-list workflow was found in `.github/workflows/`.
5.  Re-run the duplicate search,
    work-in-progress check and trust-system search on the day,
    with queries written down,
    and confirm cited code on the default branch:
    run on 2026-12-15.
    Queries and results are under Duplicate search and Work in progress;
    the cited warning and `ESHUTDOWN` lines were confirmed on `main` through the contents API;
    no trust list was found and the LLM policy is in `docs/CONTRIBUTING.md`.
    The live repository should be checked again on any later day of posting.
6.  Run the draft's reproduction exactly as written:
    not run.
    The draft's old steps have no reproduction;
    the new guest reproduction under "Root cause found by reproduction on 2026-12-28" was run instead.
7.  Make the reproduction runnable by others:
    not run as a public repository;
    the guest recipe and commands are recorded in this doc,
    and nothing was posted outside this machine.
8.  State the verdict with its evidence:
    reproduced with a source path on 2026-12-28,
    not ready to file and no recommendation to file.
    Blockers the agent cannot clear here:
    `docs/CONTRIBUTING.md` asks a contributor to own the analysis and does not allow AI authorship,
    and no human owner has accepted the analysis;
    nothing was sent to the systemd project.
    What would clear it:
    a human owner who understands and answers for the report,
    and the upstream tracker checks re-run on a day of posting.

### Risk to the poster

Filing would put a real account in front of systemd's maintainers with an agent-made analysis,
under a contribution policy that warns that unguided AI tooling and inability to prove understanding
lead to loss of trust and possible exclusion.
Even the reproduction and source trace lower the risk of being read as low effort and do not remove it.
The draft in section `Risk to the poster` is the record of an argument,
not a recommendation to post.
Whether to file is the poster's decision.

### The draft, do not file as-is

This earlier draft is kept for the audit trail.
Its "Not reproduced" and "None proposed yet" lines are superseded by the 2026-12-28 reproduction and root cause under
"Root cause found by reproduction on 2026-12-28";
it was never sent.

~~~md
### systemd-journald 262.2-1 stores no system journal entry after "system.journal corrupted or uncleanly shut down, renaming and replacing" until the journal is rotated

### System information

systemd version: 262.2-1 (systemd 262 (262.2-1-arch)).
Distribution: CachyOS with AppArmor 5.0.2-2, kernel 7.3.8-1-cachyos, `/var/log` on ZFS (`zpcachyos/ROOT/cos/varlog`).
Component: systemd-journald.

### Expected behaviour you didn't see

After a boot whose previous boot ended with `systemd-journald: Journal stopped`,
the persistent system journal should store entries for the new boot.

### Unexpected behaviour you saw

The new boot's kernel ring printed:

```text
[   30.942250] systemd-journald[1013]: File /var/log/journal/<machine-id>/system.journal corrupted or uncleanly shut down, renaming and replacing: Cannot send after transport endpoint shutdown
```

For the next two hours and nineteen minutes, `journalctl --system --boot=0` printed zero lines,
`journalctl --boot=0 _PID=1` and a query for a system unit restarted twice printed `-- No entries --`,
while user-session journal files stored entries normally.
`/run/log/journal/` was empty,
`systemd-journald.service` was active with `NRestarts=0`,
`systemd-journal-flush.service` succeeded,
journald held `/var/log/journal/<machine-id>/system.journal` open,
and no `*.journal~` file existed.
`journalctl --disk-usage` read 3.9G of a 4G cap.

`sudo journalctl --rotate` exited 0 at 09:20:56 and system entries were stored within seconds.

### Steps to reproduce the problem

Not reproduced. The state needs an unclean shutdown; we have not found a command that reaches it.
Evidence to capture on the next occurrence before rotating:
all `systemd-journald` kernel ring lines of the boot,
`ls -lai` of `/var/log/journal/<machine-id>/`,
`journalctl --file=<path> --header` for `system.journal`, its `system@*.journal` archives and any `*.journal~`,
journald's open file inodes from `/proc/<pid>/fd`,
`/run/log/journal` contents and `/run/systemd/journal/flushed`.

### Additional program output to the terminal or log subsystem illustrating the issue

Source trace at v262.2 (commit 63511d7283d7d0e2a2fc28075481afaf1a7be8f5):
`journal_file_open_reliably()` prints the warning on `-ESHUTDOWN`, which
`journal_file_open()` returns only for `state == STATE_ARCHIVED`
([journal-file-util.c](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/journal-file-util.c#L502-L551),
[journal-file.c](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-file.c#L723-L737)).
It then calls `journal_file_dispose()` to rename the old file to `*.journal~`
([journal-file.c](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-file.c#L4452-L4475))
and opens a new `system.journal`
([journal-file-util.c](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/journal-file-util.c#L539-L551)).
If either step fails, `manager_system_journal_open()` leaves the system journal NULL
and `manager_flush_to_var()` keeps the runtime journal,
which would leave `/run/log/journal` non-empty
([journald-manager.c](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-manager.c#L1301-L1453)).
Observed is none of those source outcomes.

### Suggested fix

None proposed yet: no source path producing the observed state was found.
The next step is debug and header evidence from a recurrence.
~~~

## The occurrence after the clean reboot of 2026-12-19T20:51:57-05:00

Read by the coordinating Claude Code session from 21:54:24 to 21:57,
with read-only `sudo` the owner allowed for the session and a rotation the owner approved.
Unapproved and non-final.

The boot followed a clean,
owner-authorized `systemctl reboot`,
and the previous boot's `system.journal` header read `State: OFFLINE` with its tail at 20:51:33,
so the old file was closed cleanly.
journald still printed,
in the kernel ring:

```text
# sudo dmesg, this boot, host and machine id masked
[   18.486892] systemd[1]: Starting Journal Service...
[   18.654345] systemd-journald[1012]: Received client request to flush runtime journal.
[   18.659408] systemd-journald[1012]: File /var/log/journal/<machine-id>/system.journal corrupted or uncleanly shut down, renaming and replacing: Cannot send after transport endpoint shutdown
```

The evidence this page asks for,
as far as it was taken:

- journald (no restart since 20:52:16) held `system.journal` open as descriptor 23,
  and that descriptor's file was inode 1409280 of 8 MiB,
  while the file named `system.journal` in the folder was inode 1054 of 16 MiB.
  So journald wrote into a file the folder did not name,
  not into nothing.
  That note also recorded both on device 60;
  on this host as read on 2026-12-28 `stat -c '%d' / /var/log` printed 32 and 60,
  and the reproduced pair was device 66307 on the root filesystem and 49 on ZFS,
  so the device 60 on the open descriptor is wrong or was read from the named path.
- No `*.journal~` file stood in the folder,
  `/run/log/journal` was empty,
  and `/run/systemd/journal/flushed` was written at 20:52:16.
- `journalctl --system --boot=0` and `journalctl --boot=0 _PID=1`,
  with `sudo`,
  printed `-- No entries --`.
- `/var/log/audit/audit.log` held no `apparmor="DENIED"` line naming `journal`.

`sudo journalctl --rotate` at 21:56:37 exited 0,
and system entries were stored again from 21:56:37 in a new `system.journal` (inode 389).
No archive in the folder had inode 1409280 afterwards:
the rotation archived the file the name pointed at (inode 1054),
and the file journald had written since 20:52:16 was released when its descriptor closed,
so this boot's system and kernel entries up to 21:56:37 are lost.
The kernel ring kept its own lines for the hardware watcher,
which reads it at each start.

A guess,
not checked against the source:
journald may create a new journal file unnamed and give it the name only when it is ready,
and the naming may fail while the old file still holds the name,
which would leave it writing into an unnamed file as seen here.
The next investigator should read how `v262.2` creates and names a new journal file before relying on this.

## The occurrence after the clean reboot of 2026-12-28T02:55:54-05:00

Read by a Claude Code session from 03:16:12,
under systemd 263-1 and kernel 7.4.0-6-cachyos;
the rotation was allowed by the owner.
Unapproved and non-final.

The owner rebooted.
The previous boot's `system.journal` header read `State: OFFLINE` with its tail at 02:55:54
("Journal stopped"),
so this file too was closed cleanly.

- `journalctl --system --boot` printed `-- No entries --`,
  as the account's own user and as root,
  until the rotation 22 minutes after the boot.
  The user journals stored entries the whole time.
- The file named `system.journal` still held the previous boot (boot ID and tail of 02:55:54),
  with no `*.journal~` beside it.
- journald (started 02:57:15,
  no restart) held an open descriptor whose link read `system.journal`,
  with no `(deleted)` behind it.
- `/run/log/journal` was empty,
  and `/run/systemd/journal/flushed` was written at 02:57:15.
- `sudo journalctl --rotate` exited 0,
  and system entries were stored again within three seconds.
  The boot's earlier system and kernel entries are in no file:
  `journalctl --boot --identifier=kernel` printed `-- No entries --` afterwards.

Not taken:
the kernel ring lines of journald
(the ring is readable by root only,
and the one key touch was used without them) and the inode of the open descriptor.
So this occurrence shows the same state under systemd 263,
and does not show whether the warning was printed again.

## Root cause found by reproduction on 2026-12-28

`/var/log` is a ZFS dataset mounted by `zfs-mount.service` after `systemd-journal-flush.service` has already opened
`/var/log/journal/<machine-id>/system.journal`.
Before the mount,
that path resolves on the root dataset;
after the mount,
the open file is hidden under `/var/log` and the directory now shows another file or none.

### Ordering on this computer and why the unit ordering did not stop it

Measured on the host boot running when read on 2026-12-28 with `systemctl show`:

- `systemd-journald.service` started at 11.968 s (`ExecMainStartTimestampMonotonic=11967714`).
- `systemd-journal-flush.service` started at 12.086 s (`12085816`).
- `zfs-mount.service` started at 12.964 s (`12964248`).
- `var-log.mount` became active at 13.116 s (`13116171`).

`/etc/fstab` has no `/var/log` entry (`grep /var/log /etc/fstab` printed nothing),
`/etc/zfs/zfs-list.cache` does not exist (`ls` failed),
and `systemctl show var-log.mount -p FragmentPath -p SourcePath` printed `FragmentPath=` and
`SourcePath=/proc/self/mountinfo`.
So systemd learned of `/var/log` only after `zfs-mount.service` ran `zfs mount -a`.

`systemd-journal-flush.service` carries `RequiresMountsFor=/var/log/journal`
(`units/systemd-journal-flush.service:21`,
[src-journald-flush-unit-v263][]),
and `After=var-log.mount` appeared in `systemctl show` only because that mount unit now exists;
before the mount there was no `var-log.mount` for `RequiresMountsFor` to pull in.
The host's `/etc/mkinitcpio.conf` line 55 has `HOOKS` with no `systemd` hook,
and `/etc/initrd-release` does not exist.

### Source chain in v262.2 and v263

Tag `v262.2` is commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`;
tag `v263` is commit `43cffb16c8aa4da3a4511c8636e3ec925fab15c3`.
The path is the same in both,
with the line shift noted where it differs.

1.  On a cold boot `/run/systemd/journal/flushed` is absent,
    so `manager_system_journal_open(flush_requested=false)` in `manager_init()` does not open the persistent journal
    (`src/journal/journald-manager.c:360-362, 2535` in `v262.2`;
    `357-359, 2612` in `v263`;
    [src-journald-manager-open][],
    [src-journald-manager-init-v263][]).
2.  `journald.c` runs `manager_vacuum()` at line 78 and `manager_flush_to_var(require_flag_file=true)` at line 79
    (`v263` lines 89 and 90;
    [src-journald-main][],
    [src-journald-main-v263][]).
3.  `systemd-journal-flush.service` runs `journalctl --flush`
    (`units/systemd-journal-flush.service:27`,
    [src-journald-flush-unit-v263][]),
    which calls `manager_flush_to_var()`,
    which calls `manager_system_journal_open(flush_requested=true)`
    (`src/journal/journald-manager.c:1322` in `v262.2`,
    `1339` in `v263`;
    [src-journald-manager-flush][],
    [src-journald-manager-flush-v263][]).
4.  `manager_system_journal_open()` builds the path
    `/var/log/journal/<machine-id>/system.journal` and calls `manager_open_journal()` with `reliably=true`
    and `O_RDWR|O_CREAT`
    (`src/journal/journald-manager.c:374-382` in `v262.2`,
    `385-393` in `v263`;
    [src-journald-manager-open][],
    [src-journald-manager-open-v263][]).
5.  `journal_file_open_reliably()` calls `journal_file_open()`,
    which creates or opens the file by its path with `openat_report_new(AT_FDCWD, fname, ...)`
    (`src/libsystemd/sd-journal/journal-file.c:4201` in `v262.2`,
    `4494` in `v263`;
    [src-journal-file-open-v262][],
    [src-journal-file-open-v263][]).
    No `O_TMPFILE`,
    `linkat`,
    or temporary name exists in this path;
    `fd_get_path()` records the path string `/var/log/journal/<machine-id>/system.journal` in `f->path`
    (`src/libsystemd/sd-journal/journal-file.c:4214` in `v262.2`).
6.  At this point `/var/log` is still the directory on the root dataset,
    so the created or opened inode is there.
    `zfs-mount.service` then mounts the ZFS dataset over `/var/log`,
    hiding that inode while journald keeps writing to its descriptor.
    The file under the visible name in `/var/log` is the old dataset file.
7.  If the hidden file's header is `STATE_ARCHIVED`,
    `journal_file_open()` returns `-ESHUTDOWN`
    (`src/libsystemd/sd-journal/journal-file.c:725-726` in `v262.2`,
    [src-journal-file-verify][]),
    and `journal_file_open_reliably()` prints the warning
    (`src/shared/journal-file-util.c:535` in `v262.2`,
    `550` in `v263`;
    [src-journal-file-util][],
    [src-journal-file-util-v263][]).
    It then calls `journal_file_dispose()`,
    whose `renameat()` moves the hidden path
    to `system@<now>-<random>.journal~` in the root directory hidden under `/var/log`
    (`src/libsystemd/sd-journal/journal-file.c:4452-4474` in `v262.2`,
    `4745-4767` in `v263`;
    [src-journal-file-dispose][],
    [src-journal-file-dispose-v263][]),
    and opens a new hidden file at the same path.
    That leaves no `*.journal~` beside the visible dataset file,
    as observed on 2026-12-28.
8.  Rotation is the step that mixes the two files.
    `journal_file_archive()` builds the archive name from the open file's header
    (`seqnum_id`,
    `head_entry_seqnum`,
    `head_entry_realtime`) (`src/libsystemd/sd-journal/journal-file.c:4422-4426` in `v262.2`,
    `4715-4719` in `v263`;
    [src-journal-file-archive][],
    [src-journal-file-archive-v263][]),
    but renames `f->path` by pathname (`rename(f->path, p)` at line 4431 in `v262.2`,
    4724 in `v263`),
    which acts on the visible `/var/log` directory and renames the old dataset file.
    It sets `f->archive = true` on the hidden file;
    offlining that hidden file then writes `STATE_ARCHIVED` into it,
    so the next boot hits `-ESHUTDOWN` again and prints the warning.
    A new visible `system.journal` is then opened by `journal_file_rotate()` at `f->path`
    (`src/shared/journal-file-util.c:447-486` in `v262.2`;
    [src-journal-file-util-rotate][]).

`journal_file_open_reliably()` and `journal_file_dispose()` are the same in `v263`
(`src/shared/journal-file-util.c:502-567`,
[src-journal-file-util-v263][]).

### Evidence that the rotation named the old file with the hidden header

The 2026-12-28 evidence folder recorded the visible `system.journal` as inode 9911 of 33,554,432 bytes,
its header's head sequential number 27518775 (`1a3e737`) and head realtime 2026-12-27T02:17:09.295-05:00
(`header-system.txt`).
After the rotation,
the same inode 9911 and size 33,554,432 bytes carried the archive name
`system@1d01cbfea31144c08c8f82b7efef9fe4-00000000014a0893-000663ad05a84c01.journal`
(`ls -lai` on 2026-12-28).
The name's head sequential number is 21629075 (`14a0893`) and its head realtime is 2026-12-28T02:57:15.672-05:00,
the new boot's flush time,
not the visible file's header values.
So the archive name came from the hidden file's header while the rename moved the visible dataset file.

### Why the persistent settings, vacuum and initrd do not cause it

- `journald` reads `/usr/lib/systemd/journald.conf.d/00-journal-size.conf` with `SystemMaxUse=50M`
  and later `/etc/systemd/journald.conf.d/50-keep-more-than-a-day-of-journal.conf` with `SystemMaxUse=4G`;
  `systemd-analyze cat-config systemd/journald.conf` on 2026-12-28 printed 50M then 4G,
  so 4G is the effective cap.
  `journalctl --disk-usage` printed 3.7G in the 2026-12-28 evidence (`disk-usage.txt`)
  and 3.6G on the host on 2026-12-28.
- `manager_vacuum()` at `src/journal/journald.c:78` runs before the flush at line 79;
  at that point the persistent journal is not open and the new hidden file does not exist.
  `journal_directory_vacuum()` scans the directory named in the path with `opendir()`
  (`src/libsystemd/sd-journal/journal-vacuum.c:152` in both tags;
  [src-journal-vacuum][],
  [src-journal-vacuum-v263][]);
  after the mount that directory is the dataset,
  which does not contain the hidden file.
  So vacuum does not delete the hidden file,
  by name,
  sequence number,
  or age.
- In the initrd `manager_merge_configs()` forces `STORAGE_VOLATILE`
  when `in_initrd()` is true
  (`src/journal/journald-config.c:122-124` in both tags;
  [src-journald-config-v262][],
  [src-journald-config-v263][]),
  so an initrd journald never opens `/var/log` and hands over no persistent journal file.
  The host has no `systemd` mkinitcpio hook,
  and `systemd-journal-flush.service` has
  `ConditionPathExists=!/etc/initrd-release` (`units/systemd-journal-flush.service:14`).
  The guest's initrd did run `systemd-journald`
  (PID 91 started at [1.219633] and got SIGTERM at [2.486598],
  host journald PID 220 started at [3.665101]),
  and the failure still reproduced,
  so initrd handover is neither cause nor fix.
- The ZFS details in the question are not on this path:
  no `copy_file_range`,
  reflink,
  fs-verity,
  or `chattr +C` call occurs here,
  rename over the existing visible name succeeded on ZFS in the guest rotation,
  and the guest dataset mounted with `rw,relatime,xattr,noacl,casesensitive`
  printed only an ACL warning for `user-1000.journal` (`Failed to set ACL ... Operation not supported`)
  while the system journal was silent in the same way.

### Reproduction in a disposable Google Cloud guest

Made with `mvm --backend gcloud create --image cachyos-plain --needs-vm own-kernel --delete-after 45m journald-boot`
from `package/mvm/cli` and destroyed with `mvm --backend gcloud destroy journald-boot` after the checks;
`mvm --backend gcloud list` then answered `no VMs found`.
The guest ran CachyOS Server Edition,
systemd 263-1,
kernel 7.3.9-1-cachyos-server,
OpenZFS 2.4.5-1;
its first image had systemd 262.2-1 and the package upgrade that installed the ZFS module also installed 263-1.
Root was ext4 (device 66307);
a 2 GiB file-backed pool `journaldpool` had dataset `journaldpool/varlog` mounted at `/var/log` by `zfs-mount.service`,
with `/etc/zfs/zpool.cache` and no `/etc/zfs/zfs-list.cache`.
`/etc/systemd/journald.conf.d/50-keep-more.conf` set `SystemMaxUse=4G`
over the image's `10-server-journal.conf` (`Storage=persistent`,
`SystemMaxUse=1G`).
Two `journalctl --rotate` runs seeded several `system@*.journal` files before the pool was made;
the `/var/log` tree was copied to the dataset while journald was stopped,
leaving the same files,
including `system.journal`,
hidden on the root filesystem under `/var/log`.
Checks after each boot read `journalctl --system --boot --lines=3`,
`stat -Lc` of journald's `system.journal` descriptor in `/proc/<pid>/fd`,
`stat -c` and `journalctl --file --header` of the visible file,
and the same for the root filesystem through `mount --bind / /mnt/rootunder`.

Boot A,
2026-12-28T09:43:32Z (`systemctl show` monotonic times):

- `systemd-journald` started at 3.743 s (`3743194`),
  `systemd-journal-flush` at 3.797 s (`3797284`),
  `zfs-mount` at 6.118 s (`6117634`),
  `var-log.mount` active at 6.156 s (`6156015`).
- journald's descriptor 24 pointed at `/var/log/journal/<machine-id>/system.journal`
  with `dev=66307 ino=8049 size=8388608`,
  the root filesystem.
- The visible file was `dev=49 ino=7 size=8388608`,
  header `Boot ID` of the previous boot,
  tail 2026-12-28T09:38:15Z,
  state `ONLINE`.
- The hidden file inode 8049 was open on the current boot,
  tail 2026-12-28T09:43:32Z.
- `journalctl --system --boot --lines=3` and `journalctl --boot --identifier=kernel` printed `-- No entries --`;
  user journal entries were stored.

After `journalctl --rotate` in Boot A:

- The visible old inode 7 was renamed to `system@<seqnum-id>-0000000000000e62-000663ae6d13c68f.journal`
  while a new visible `system.journal` inode 10 appeared.
- The hidden inode 8049 changed to `State: ARCHIVED` with tail 2026-12-28T09:43:57Z.

Boot B,
2026-12-28T09:44:46Z:

- `systemd-journal-flush` started at 3.711 s (`3710657`),
  `zfs-mount` at 6.011 s (`6010835`),
  `var-log.mount` active at 6.059 s (`6059354`).
- The kernel ring printed the `corrupted or uncleanly shut down, renaming and replacing` warning
  with monotonic timestamp `[    3.729253]` and suffix `Cannot send after transport endpoint shutdown`.
- journald's descriptor 26 was `dev=66307 ino=7980`,
  the new hidden root file.
- The visible `system.journal` was `dev=49 ino=10`,
  state `OFFLINE`,
  previous boot's tail 2026-12-28T09:44:17Z.
- The hidden directory held `system@000663ae851aea5b-b0267b50424c1a1f.journal~` as inode 8049,
  state `ARCHIVED`,
  and no `*.journal~` stood in the visible dataset directory.
- `journalctl --system --boot --lines=3` printed `-- No entries --`.

Boot C,
2026-12-28T09:45:34Z,
after adding the ordering drop-in under "Verified workarounds":

- `zfs-mount` started at 5.983 s (`5982654`),
  `var-log.mount` active at 6.017 s (`6016733`),
  and `systemd-journal-flush` started at 6.023 s (`6023050`).
- journald's descriptor 28 was `dev=49 ino=10`,
  matching the visible file.
- `journalctl --system --boot --lines=3` showed the current boot's entries and no warning was printed.

The host's 2026-12-28 evidence also matches each part:
visible `system.journal` inode 9911 held the previous boot with state `OFFLINE`,
the visible folder had no `*.journal~`,
journald's descriptor link read `system.journal` with no `(deleted)`,
and `/run/log/journal` was empty with flushed flag written.
The hidden root file on the host itself was not inspected because that needed root on this host.

### Answers to the ZFS and open-file questions

- How the file is opened,
  replaced and named:
  by path with `openat_report_new()` (`O_CREAT`),
  replaced with `renameat()` to `system@<now>-<random>.journal~` on the warning path,
  and rotated with `rename(f->path, p)` to `system@<seqnum-id>-<head-seqnum>-<head-realtime>.journal`.
  There is no `O_TMPFILE`,
  temporary name,
  or `linkat` in either tag.
- The step that leaves the old file under the name and the new one without it:
  the flush opens `/var/log/.../system.journal` before `zfs-mount` mounts the dataset,
  then the mount hides the open inode;
  rotation renames the visible old file using the hidden file's header values,
  then opens a new visible file.
- ZFS itself is not failing the rename or copy;
  the separate late mount of `/var/log` is the difference.
  Rename over an existing name worked on the ZFS dataset in the guest.
  Reflink,
  `copy_file_range`,
  fs-verity and `chattr +C` are absent from the path,
  and the guest reproduced with `noacl` as well.

## What stays open

- The hidden files on this computer's root dataset under `/var/log` were not read or removed:
  that needs root and a bind mount of `/`,
  which the 2026-12-28 investigation did not take on this host.
  The guest showed hidden `system.journal`,
  `*.journal~` and archive files on the root filesystem.
  A follow-up cleanup after the ordering remedy needs root on this host.
- The ordering on the host was measured only on the boot of 2026-12-28;
  the early lines of the three affected boots were not stored,
  so their unit timestamps are not known.
- The Dec 28 occurrence lacks the kernel ring lines and the inode of journald's open descriptor.
  Under this cause the warning is expected if the hidden root file was `STATE_ARCHIVED` from a prior rotation,
  and Dec 28's rotation archived the visible file with the hidden header's name,
  which is the same signature.
- The 2026-12-19 note recorded both files on device 60,
  which conflicts with the current host devices (32 and 60) and the guest pair (66307 and 49);
  the device of the open descriptor in that occurrence remains unverified.
- Other systemd release lines and other ZFS mount arrangements
  (`/etc/zfs/zfs-list.cache` generated mount unit,
  `/etc/fstab` mount unit,
  mount in initrd) were not tested in a guest.
- `copy_file_range`,
  reflink,
  fs-verity and `chattr +C` were not separately tested
  because none is on this path in the source;
  the guest reproduced without them.
- Nothing was sent to the systemd project and no recommendation to file is made.

[journal-answer]: ../decision/owner-answers-of-2026-12-29-on-version-152-root-and-the-system-log.md#the-system-log-waits-for-its-folder-at-boot
[src-journal-file-util]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/journal-file-util.c#L502-L551
[src-journal-file-util-state]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/journal-file-util.c#L198
[src-journal-file-util-rotate]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/journal-file-util.c#L447-L486
[src-journal-file-dispose]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-file.c#L4452-L4475
[src-journal-file-verify]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-file.c#L723-L737
[src-journal-file-archive]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-file.c#L4406-L4447
[src-journal-vacuum]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-vacuum.c#L215-L260
[src-journald-manager-open]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-manager.c#L360-L443
[src-journald-manager-flush]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-manager.c#L1301-L1453
[src-journald-manager-find]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-manager.c#L507-L545
[src-journald-manager-rotate]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-manager.c#L714-L741
[src-journald-varlink-rotate]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-varlink.c#L88-L108
[src-journald-varlink-flush]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-varlink.c#L110-L132
[src-journald-main]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald.c#L45-L55
[src-journald-main-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/journal/journald.c#L85-L91
[src-journal-file-open-v262]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-journal/journal-file.c#L4196-L4221
[src-journal-file-open-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/libsystemd/sd-journal/journal-file.c#L4489-L4502
[src-journal-file-archive-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/libsystemd/sd-journal/journal-file.c#L4699-L4742
[src-journal-file-dispose-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/libsystemd/sd-journal/journal-file.c#L4745-L4768
[src-journal-file-util-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/shared/journal-file-util.c#L502-L567
[src-journald-manager-open-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/journal/journald-manager.c#L357-L410
[src-journald-manager-flush-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/journal/journald-manager.c#L1318-L1343
[src-journald-manager-init-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/journal/journald-manager.c#L2588-L2615
[src-journald-config-v262]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/journal/journald-config.c#L118-L125
[src-journald-config-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/journal/journald-config.c#L118-L125
[src-journal-vacuum-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/src/libsystemd/sd-journal/journal-vacuum.c#L126-L155
[src-journald-flush-unit-v263]: https://github.com/systemd/systemd/blob/43cffb16c8aa4da3a4511c8636e3ec925fab15c3/units/systemd-journal-flush.service#L14-L27
