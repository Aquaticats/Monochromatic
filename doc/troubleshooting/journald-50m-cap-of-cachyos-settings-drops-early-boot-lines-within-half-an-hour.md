# The 50M journal cap of cachyos-settings 1:1.4.5-1 (systemd 262.2-1) keeps about half an hour of journal under agent rounds, so a boot's early kernel lines are gone before anyone reads them

Unapproved and non-final:
found and written by the coordinating session of the Git wrapper work on 2026-11-29,
while it set up a watch for hardware errors.
What was observed and what is inferred are kept apart.

## Symptom

On 2026-11-29 the machine booted at about 05:19 (`userspace` began at 05:19:13).
Eight minutes later the journal's first kernel line of that boot was already 05:19:33,
and an hour later it still was:

```sh
# doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md: read at 2026-11-29T06:17
journalctl --boot --no-pager --output=short-iso --identifier=kernel --lines=+1
# 2026-11-29T05:19:33-05:00 <host> kernel: wlan0: authenticate with <masked> ...
journalctl --disk-usage
# Archived and active journals take up 51.4M in the file system.
```

The `<host>` in that line is the host-name field `--output=short-iso` prints between the timestamp and the identifier,
and `--no-hostname` drops it in the short family of modes;
[journalctl-short-iso-output-carries-the-host-name.md](journalctl-short-iso-output-carries-the-host-name.md)
is that behaviour's record.

Every kernel line from power-on to 05:19:33 is missing from the journal,
which is where a machine check found at boot would be logged.
The kernel's own buffer still held them (`sudo dmesg`,
whose first journald lines stand at 20.1 s after the kernel started).
The same boot's journal holds one line of journald's own:
`Suppressed 135959 messages from user@1000.service`.

## Root cause

The distribution caps the journal at 50M.
The file is owned by the package `cachyos-settings` `1:1.4.5-1`
([the same file in its repository][cachyos-journal-size]):

```ini
# /usr/lib/systemd/journald.conf.d/00-journal-size.conf
[Journal]
SystemMaxUse=50M
```

`journald.conf(5)` of systemd 262 says what that one number bounds and what goes when it is reached:
"SystemMaxUse= and RuntimeMaxUse= control how much disk space the journal may use up at most."
([the manual][journald-conf-max-use]),
and "only archived files are deleted to reduce the space occupied by journal files"
([the same page][journald-conf-archived]).
The system's journal and each account's journal are files of the one directory the cap covers.

On this machine the account's journal fills fast.
Read at 2026-11-29T06:17 with `sudo ls -l --time-style=long-iso /var/log/journal/*/`:
eight archived `user-1000@…` files of 6,553,600 bytes each,
written at 05:50,
05:51,
05:58,
06:00,
06:04,
06:09,
06:13 and 06:13,
and two `system*` files.
So one 6.25 MiB file is archived every one to seven minutes while agent rounds run,
and 50M holds about half an hour of them.

Inferred,
not observed:
the archived system file that held the boot's first lines was the oldest file each time the cap was reached,
and was deleted to make room for the account's files.
What was observed is the cap,
the rate,
and the first line the journal still holds.

A reading that was not established:
at each boot the kernel's buffer shows
`systemd-journald[…]: File /var/log/journal/…/system.journal corrupted or uncleanly shut down, renaming and replacing`.
That line renames the file of the boot before.
Nothing shows that it loses the new boot's lines,
and the cap explains the loss without it.

## Verification

Versions:
`systemctl --version` prints `systemd 262 (262.2-1-arch)`;
`pacman --query --owns /usr/lib/systemd/journald.conf.d/00-journal-size.conf` names `cachyos-settings 1:1.4.5-1`.

The setting in force,
before the change this record makes:

```sh
# doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md
systemd-analyze cat-config systemd/journald.conf | grep --invert-match '^#' | grep '='
# SystemMaxUse=50M
```

What still works under the cap:

- Following the journal as it is written.
  A test line reached a `journalctl --system --follow` reader at 2026-11-29T05:28:58-05:00.
- `sudo dmesg`,
  which held the boot's kernel lines from its first second an hour after the boot.

What fails under the cap:

- Any read of the journal for a kernel line older than about half an hour while rounds run,
  early boot first of all.
- `journalctl --boot` as the record of a boot:
  its first line an hour after the boot was a user manager's line of 05:19:17.

## Verified workarounds

Read the kernel's buffer for early boot:
`sudo dmesg`.
Tradeoff:
root only (`kernel.dmesg_restrict` is 1 here),
not kept across a boot,
and overwritten once the buffer fills.
Verified on 2026-11-29 for the boot of 05:19.

A larger cap,
written and not yet in force:

```ini
# /etc/systemd/journald.conf.d/50-keep-more-than-a-day-of-journal.conf, written 2026-11-29T06:18:03-05:00
[Journal]
SystemMaxUse=4G
```

`systemd-analyze cat-config systemd/journald.conf` lists it after the distribution's file,
so its assignment is the later one.
journald reads its configuration when it starts,
and it was not restarted:
eighteen agent rounds were writing through it,
and what a restart does to their streams was not measured here.
So this is verified only as far as the configuration's parse.
The size rests on the measured rate:
one 6.25 MiB file every one to seven minutes is between 54 and 375 MiB an hour,
and 4G holds more than ten hours at the highest of those and about three days at the lowest.
Tradeoff:
up to 4 GiB of the system pool,
which had 1405 GiB free at the last reading.
Undo:
delete that one file.

What the next boot must show for this to count as a fix:
an hour after the boot,
`journalctl --boot --identifier=kernel --lines=+1` prints a line of the kernel's first second,
and `journalctl --disk-usage` reads more than 50M.

### Read at 2026-12-15T10:10:40-05:00, for the boot of 2026-12-15T07:01:25-05:00

Read by the Claude Code session that wrote this page,
three hours nine minutes after the boot.
Unapproved and non-final.

The larger cap is in force:
`journalctl --disk-usage` read 3.9G.
The second half of the test failed all the same:
`journalctl --boot --identifier=kernel --lines=+1` printed a line of 09:26:31,
and `journalctl --boot --dmesg` held 45 lines.
The cap did not cause that.
For two hours nineteen minutes of this boot journald stored no system entry at all,
because the boot before it ended without a clean shutdown,
and `journalctl --rotate` at 09:20:56 made it store again.
That behaviour has a page of its own,
[journald stores no system journal entry after an unclean shutdown until rotated](journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md),
written by another session.

So the larger cap is shown only to be in force.
Whether it keeps a boot's first kernel lines for an hour is still not shown,
and a boot at which journald stores system entries from its start can show it.
The hardware error watcher does not depend on it:
it reads the kernel's buffer once at each start
(`doc/runbook/hardware-error-watch-on-this-machine.md`).

### Read at 2026-12-19T21:54:24-05:00, for the boot of 2026-12-19T20:51:57-05:00

Read by the coordinating Claude Code session,
an hour and two minutes after a clean,
owner-authorized reboot.
Unapproved and non-final.

`journalctl --boot --identifier=kernel --lines=+1` printed `-- No entries --`,
with and without `sudo`,
and `journalctl --disk-usage` read 3.9G.
The cap did not cause it:
journald stored no system entry of this boot until it was rotated at 21:56:37,
though the shutdown before it was clean
([journald stores no system journal entry after an unclean shutdown until rotated](journald-stores-no-system-journal-entry-after-an-unclean-shutdown-until-rotated.md),
section "The occurrence after the clean reboot of 2026-12-19T20:51:57-05:00").
So whether the larger cap keeps a boot's first kernel lines for an hour is still not shown;
a boot at which journald stores system entries from its start can show it.

## What does not work

- Reading `journalctl --boot` for hardware lines of early boot on this machine before the larger cap is in force.
- Taking an empty search of the journal as "no machine check at boot":
  the lines that would say so are the ones that are gone.

Not tried:
restarting journald while rounds run;
and finding what writes the account's journal that fast,
which the `Suppressed 135959 messages from user@1000.service` line points at and which is its own defect to trace.

## Upstream filing decision

`.out-of-scope/` was read for journald and for `cachyos-settings`;
no entry matches.
Not filed.

1.  Is it upstream's fault?
    No.
    The cap is a distribution's stated setting and does what the manual says.
    The loss comes from this machine's logging rate.
2.  Can upstream fix it?
    A larger number is one line,
    so nothing stops them.
3.  Are they supporting this use case?
    Nothing was found that says the cap is meant to hold on a machine that writes hundreds of mebibytes of journal an hour.
4.  Would the repository welcome the contribution?
    Not checked,
    because the first constraint already fails.
5.  Will they likely fix it?
    Not checked,
    for the same reason.
6.  Is a minimal fix prototyped?
    None is needed upstream;
    the drop-in under "Verified workarounds" is the fix at our own boundary.

Searches of `CachyOS/CachyOS-Settings` on 2026-11-29:
`gh search issues --repo CachyOS/CachyOS-Settings 'journal SystemMaxUse'` returned nothing,
and `gh search prs --repo CachyOS/CachyOS-Settings 'journal'` returned four pull requests,
none about the journal's size.

Filing is the poster's decision and carries the poster's name:
a report a maintainer judges low-effort can be held against the account that posts it.
This one fails the first constraint,
so no recommendation to file is made.

The draft,
kept as a record.
Do not file as-is.

~~~md
Title: journald: the 50M cap drops a boot's early kernel lines within half an hour on a machine that logs heavily

`/usr/lib/systemd/journald.conf.d/00-journal-size.conf` sets `SystemMaxUse=50M` (cachyos-settings 1:1.4.5-1, systemd 262.2-1).
On a machine whose user journal archives a 6.25 MiB file every one to seven minutes, the cap holds about half an hour.
An hour after a boot, `journalctl --boot --identifier=kernel --lines=+1` printed a line from twenty seconds after userspace began; every earlier kernel line was gone from the journal and was still in `dmesg`.

This is the documented behaviour of the setting, not a defect.
The report only asks whether the number is meant to cover such a machine.
~~~

[cachyos-journal-size]: https://github.com/CachyOS/CachyOS-Settings/blob/eeaa3d95710c52d86b5a99707de808f02bde44d9/usr/lib/systemd/journald.conf.d/00-journal-size.conf#L1-L2
[journald-conf-max-use]: https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html#:~:text=control%20how%20much%20disk%20space%20the%20journal%20may%20use%20up%20at%20most
[journald-conf-archived]: https://www.freedesktop.org/software/systemd/man/latest/journald.conf.html#:~:text=only%20archived%20files%20are%20deleted%20to%20reduce%20the%20space%20occupied%20by%20journal%20files
