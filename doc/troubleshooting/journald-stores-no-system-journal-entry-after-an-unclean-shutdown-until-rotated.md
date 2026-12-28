# systemd-journald 262.2-1 stores no system journal entry after a boot that prints "corrupted or uncleanly shut down, renaming and replacing" until the journal is rotated

Unapproved and non-final:
observed with root by the coordinating session on 2026-12-15;
the source trace,
tracker searches and this write-up were made by a Pi agent on 2026-12-15.
What was observed and what is inferred are kept apart.
This report cites no owner acceptance.
No reproduction was run:
reproducing the state needs an unclean shutdown,
which is forbidden on this machine.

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

So a file named `system.journal` whose header state is `STATE_ARCHIVED` is not produced by this path:
the previous boot's last line is `Journal stopped`,
a clean stop would set `STATE_OFFLINE`,
and an unclean stop would leave `STATE_ONLINE` (`-EBUSY`),
not `STATE_ARCHIVED`.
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

The source at `v262.2` therefore shows no branch that prints the warning and then leaves
the daemon holding the old named `system.journal` while storing nothing in it.
What is not known:
why journald went on holding the old `system.journal` and stored nothing in it
after printing "renaming and replacing".
No command in the coordinating session reproduced the state,
and reproducing it needs an unclean shutdown,
which is forbidden here.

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

Version under test:
`systemd 262.2-1` (`systemctl --version` prints `systemd 262 (262.2-1-arch)`),
source tag `v262.2` at commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`,
read from a shallow clone of `systemd/systemd`.
The latest stable release listed on 2026-12-15 was `v262.2`;
`v259.11`,
`v260.7` and `v261.5` were the other recent stable lines,
and none was tested because no reproduction exists.

There is no runnable reproduction harness in this record.
Reproducing the failure needs an unclean shutdown of this machine,
which the rules forbid,
and no command in the coordinating session reproduced the state.
The source citations were checked by opening each commit-pinned link in `agent-browser`
at the tag's commit and reading the quoted line from the page's code view.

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

Check at the start of a boot to see whether the system journal is being written:

```sh
# check that the system journal has an entry and a PID 1 entry this boot
sudo journalctl --system --boot=0 --lines=1 --no-pager
sudo journalctl --boot=0 _PID=1 --lines=1 --no-pager
sudo ls -l --time-style=full-iso /var/log/journal/<machine-id>/system.journal
```

If both queries print `-- No entries --` while user journals have entries,
and the kernel ring holds the "corrupted or uncleanly shut down,
renaming and replacing" line,
the system journal is not being written.

## Verified workarounds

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
and the state may return after the next unclean shutdown.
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

Not tried:
restarting `systemd-journald` during a session (not tested here);
reproducing the state,
because that needs an unclean shutdown;
inspecting the file header or inode at the time,
which the observed listing did not record;
testing the other stable release lines.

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
Not filed.
No recommendation to file is made.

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
    Not established.
    The observed state departs from every branch traced in `v262.2`:
    no `*.journal~`,
    no "Failed to open system journal" line,
    an empty `/run/log/journal`,
    an open `system.journal`,
    and a header error code (`ESHUTDOWN`) that means `STATE_ARCHIVED` on a file still named `system.journal`.
    No failing source path or reproduction exists,
    so the cause could be in journald's state handling or in this machine's file state or environment.
2.  Can upstream fix it?
    Not assessable until the failing branch is identified;
    no minimal fix is proposed because no source path producing the state was found.
3.  Are they supporting this use case?
    Not established.
    Persistent system journals under `SystemMaxUse=4G` are supported,
    and no doc or test describes this state;
    the combination of a ZFS `/var/log`,
    the 50M then 4G cap and 64 user journals was not shown to be outside the supported use case.
4.  Would the repository welcome our contribution?
    No:
    `docs/CONTRIBUTING.md` has a policy on Large Language Models (LLMs) and AI tooling.
    It says AI tools cannot be treated as author,
    co-author or be credited,
    that the contributor must have done the thinking,
    planning and understanding before tooling,
    and that "Unguided use of those tools or the inability to prove understanding of the code contributed
    will result in a loss of trust in that contributor by project maintainers which can then lead to exclusion".
    This filing would be drafted by an agent from a report without a reproduction or a human-verified failing path,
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
    Not run.
    Constraints 1 to 5 do not all hold,
    no failing source path was found,
    and no reproduction is possible here.

### Readiness check

1.  Reproduce on the latest release and every other maintained major line:
    not run.
    The release list was read on 2026-12-15:
    latest stable `v262.2` (2026-11-05),
    other recent stable lines `v259.11`,
    `v260.7` and `v261.5`.
    Source was read at `v262.2` commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`.
    No release line was reproduced because reproducing needs an unclean shutdown,
    which is forbidden on this machine.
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
    kernel,
    architecture and anything from the next occurrence.
    No repro exists to fill steps;
    the draft is marked do not file.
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
    The draft has no reproduction;
    the observed state needs an unclean shutdown,
    which is forbidden on this machine.
7.  Make the reproduction runnable by others:
    not run.
    No reproduction repository was made because there is no reproduction,
    and posting anything outside this machine is forbidden.
8.  State the verdict with its evidence:
    not ready,
    and no recommendation to file.
    Blockers the agent cannot clear here:
    the state was not reproduced and the source trace found no branch that produces it;
    a reproduction needs an unclean shutdown,
    forbidden on this machine;
    and `docs/CONTRIBUTING.md` asks a contributor to own the analysis and does not allow AI authorship.
    What would clear it:
    a next occurrence with the evidence under "Evidence the next occurrence must keep",
    or an authorized reproduction in a disposable guest,
    plus a human owner who can understand and answer for the report.

### Risk to the poster

Filing would put a real account in front of systemd's maintainers with no reproduction
and no failing source path,
under a contribution policy that warns that unguided AI tooling and inability to prove understanding
lead to loss of trust and possible exclusion.
Even a source trace lowers the risk of being read as low effort and does not remove it.
The draft in section `Risk to the poster` is the record of an argument,
not a recommendation to post.
Whether to file is the poster's decision.

### The draft, do not file as-is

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
  while the file named `system.journal` in the folder was inode 1054 of 16 MiB,
  both on device 60,
  the ZFS dataset mounted at `/var/log`.
  So journald wrote into a file the folder did not name,
  not into nothing.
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
and the one key touch was used without them)
and the inode of the open descriptor.
So this occurrence shows the same state under systemd 263,
and does not show whether the warning was printed again.

## What stays open

- Why journald kept the old named `system.journal` and stored nothing after the warning is unknown.
  No source branch at `v262.2` produces the observed combination,
  and no command reproduced it.
- No reproduction exists,
  so the other stable release lines were not tested.
- It also follows a clean reboot
  (section "The occurrence after the clean reboot of 2026-12-19T20:51:57-05:00"),
  so a reproduction may need only a reboot of a disposable guest with the same journal settings.
- That occurrence's evidence lacks the headers of the archives and of the unnamed file,
  which was gone before they were read.
- Filing was not done and no recommendation to file is made.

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
