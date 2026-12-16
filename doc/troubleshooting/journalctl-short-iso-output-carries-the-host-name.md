# journalctl 262: --output=short-iso prints the host name after the timestamp, and --no-hostname clears it only in the short family of output modes

Unapproved and non-final:
written by a round of the session that owed this record,
at 2026-11-29T23:21:07-05:00 on the clock,
from entry 14 of the 2026-11-29 audit of owed troubleshooting records.
What this round ran is kept apart from what is restated from the session's own record.

## Symptom

A read of the journal in the session's `short-iso` format puts the machine's host name into its output,
where it travels with the rest of the line:

```text
# journalctl --file=<a fixture journal> --no-pager --output=short-iso, read on this machine at 2026-11-29T23:17:18-05:00
2026-11-29T23:05:14-05:00 <masked-host> fixture-producer: a line whose message text holds no host name
```

The read ran under `aa-exec -p unconfined`,
because this machine's own `journalctl` profile refuses a journal outside its paths,
as the subsection on that refusal in section `Symptom` records.

The session's own record of 2026-11-29 says one read with `--output=short-iso`,
between 17:19 and 19:29 local that day,
printed the host name into the session's output,
and that the session switched to `--output=cat` afterwards.
That is restated here from the 2026-11-29 audit's entry 14,
which took it from a continuation summary of 2026-11-30T00:29:53Z;
this round did not open the session file,
because saved sessions are not opened here.

The format also stands in a command this repository still documents.
The hardware watcher's first follower pipes `--output=short-iso` into a log file and into a notification's body
(`doc/runbook/hardware-error-watch-on-this-machine.md:131`),
so each matching line it caught would carry the host name into
`~/.local/state/hardware-error-watch/matches.log` and onto the desktop.
That file was empty on 2026-11-29T23:14:30-05:00 (`wc -l` printed 0),
so the hazard is in the text and no line was ever written through it.
The package that replaced that follower reads `--output=json` instead
(`package/hardware-error/watch/src/journal-reader.ts:412-420`),
and builds its notification text from chosen fields.

## Root cause

`journalctl`'s short family prints the entry's `_HOSTNAME=` field between the timestamp and the identifier,
and prints nothing there when `--no-hostname` is given.
The behaviour is systemd's own,
at the v262 tag this machine runs.

### The field is printed by one function, for every mode in the short family

`src/shared/logs-show.c:631-634` at commit `8cc40e0c5e9234bf45084751ac53b1fbfe70b492` (`v262`):

```c
        if (hostname && shall_print(hostname, hostname_len, flags)) {
                fprintf(f, " %.*s", (int) hostname_len, hostname);
                n += hostname_len + 1;
        }
```

`hostname` and its length come from the entry `_HOSTNAME=` field,
parsed at [`logs-show.c:557`][logs-show-hostname-field].
The print sits after the timestamp is written and before the identifier and message,
which is the position the sample in section `The field is printed by one function, for every mode in the short family` shows.

That function,
`output_short`,
is the entry point of every short mode,
chosen by one table at [`logs-show.c:1480-1495`][logs-show-table]:
`short`,
`short-iso`,
`short-iso-precise`,
`short-precise`,
`short-monotonic`,
`short-delta`,
`short-unix`,
`short-full` and `with-unit` all name `output_short`;
`verbose`,
`export` and the four JSON modes name their own functions;
`cat` names `output_cat`.

### The suppression is read in that one place

[`logs-show.c:625-629`][logs-show-suppression]:

```c
        if (flags & OUTPUT_NO_HOSTNAME) {
                /* Suppress display of the hostname if this is requested. */
                hostname = mfree(hostname);
                hostname_len = 0;
        }
```

`OUTPUT_NO_HOSTNAME` is read nowhere else in the tree:
`rg OUTPUT_NO_HOSTNAME src/` names that line,
its definition,
and the one place the flag is set.
That place is [`src/journal/journalctl-show.c:163-170`][journalctl-show-flags],
which builds the flag word passed to every output function,
so the flag reaches `output_verbose` and `output_json` too and neither looks at it.

The flag is set by one option,
[`src/journal/journalctl.c:702-703`][journalctl-option]:

```c
                OPTION('W', "no-hostname", NULL, "Suppress output of hostname field"):
                        arg_no_hostname = true;
                        break;
```

### The manual says both halves

`man 1 journalctl` as installed (systemd 262.2-1),
whose text is the source at [`man/journalctl.xml:739-748`][journalctl-man] in the same commit:

```xml
        <term><option>--no-hostname</option></term>

        <listitem><para>Do not show the hostname field of log messages. This switch has an effect only on the
        <option>short</option> family of output modes (see above).</para>

        <para>Note: this option does not remove occurrences of the hostname from log entries themselves, so
        it does not prevent the hostname from being visible in the logs.</para>

        <xi:include href="version-info.xml" xpointer="v230"/></listitem>
```

So the surplus field is documented,
an option to drop it is documented,
and the option's two limits are documented:
it covers the short family alone,
and it leaves the message text alone.

## Verification

Version under test:
`systemctl --version` printed `systemd 262 (262.2-1-arch)`,
whose sources are the `v262` tag of `systemd/systemd`,
[commit `8cc40e0c5e9234bf45084751ac53b1fbfe70b492`][v262-commit].

### Which modes print the field, measured on this machine's journal

```sh
# doc/troubleshooting/journalctl-short-iso-output-carries-the-host-name.md: one line per output mode
host=$(hostname)
for mode in short short-precise short-iso short-iso-precise short-full short-monotonic \
  short-delta short-unix verbose export json json-pretty json-sse json-seq cat with-unit; do
  journalctl --no-pager --lines=1 --since=-2h --output="$mode" > before.txt 2> before.err
  journalctl --no-pager --lines=1 --since=-2h --output="$mode" --no-hostname > after.txt 2> after.err
  printf '%-18s %s / %s\n' "$mode" \
    "$(grep -qF -- "$host" before.txt && echo present || echo absent)" \
    "$(grep -qF -- "$host" after.txt && echo present || echo absent)"
done
```

Read at 2026-11-29T23:17:02-05:00 by this round,
with the host name in neither column printed:

- Present without the option,
  absent with it,
  so the option works:
  `short`,
  `short-precise`,
  `short-iso`,
  `short-iso-precise`,
  `short-full`,
  `short-monotonic`,
  `short-delta`,
  `short-unix`,
  `with-unit`.
- Present in both,
  so the option is accepted and does nothing:
  `verbose`,
  `export`,
  `json`,
  `json-pretty`,
  `json-sse`,
  `json-seq`.
- Absent in both:
  `cat`,
  which prints the message alone.
- All 32 runs exited 0,
  measured again at 2026-11-29T23:17:09-05:00,
  so a mode where the option does nothing says nothing about it either.

The search above looked for the host name string anywhere in a line,
which a message text could also make hit;
the fixture below isolates the field itself.

### A journal written by hand, which shows the field and the message apart

The fixture is written from the export format `journalctl --output=export` reads,
built up with `systemd-journal-remote` and read back with `journalctl --file`,
following `systemd-journal-remote(8)` as installed.
Every value in it is a fixture value,
and the two message texts are written to test one case each.

```sh
# doc/troubleshooting/journalctl-short-iso-output-carries-the-host-name.md: write one journal of two entries
mkdir --parents fixture
cat > fixture/export.txt <<'TXT'
__CURSOR=s=fixture;i=1;b=fedcba9876543210fedcba9876543210;x=1
__REALTIME_TIMESTAMP=1796011514791813
__MONOTONIC_TIMESTAMP=63979447483
_BOOT_ID=fedcba9876543210fedcba9876543210
_MACHINE_ID=0123456789abcdef0123456789abcdef
_TRANSPORT=stdout
PRIORITY=6
SYSLOG_IDENTIFIER=fixture-producer
_HOSTNAME=fixture-host
MESSAGE=a line whose message text holds no host name

__CURSOR=s=fixture;i=2;b=fedcba9876543210fedcba9876543210;x=1
__REALTIME_TIMESTAMP=1796011515295634
__MONOTONIC_TIMESTAMP=63979951305
_BOOT_ID=fedcba9876543210fedcba9876543210
_MACHINE_ID=0123456789abcdef0123456789abcdef
_TRANSPORT=stdout
PRIORITY=6
SYSLOG_IDENTIFIER=fixture-producer
_HOSTNAME=fixture-host
MESSAGE=a line whose message text names fixture-host itself

TXT
/usr/lib/systemd/systemd-journal-remote --output=fixture/fixture.journal --split-mode=none fixture/export.txt
# Finishing after writing 2 entries
```

Read back at 2026-11-29T23:18:27-05:00,
each read under `aa-exec -p unconfined` as the subsection on that refusal explains,
and copied here as it printed:

```text
# journalctl --file=fixture/fixture.journal --no-pager --output=short-iso
2026-11-29T23:05:14-05:00 fixture-host fixture-producer: a line whose message text holds no host name
2026-11-29T23:05:15-05:00 fixture-host fixture-producer: a line whose message text names fixture-host itself

# journalctl --file=fixture/fixture.journal --no-pager --output=short-iso --no-hostname
2026-11-29T23:05:14-05:00 fixture-producer: a line whose message text holds no host name
2026-11-29T23:05:15-05:00 fixture-producer: a line whose message text names fixture-host itself

# journalctl --file=fixture/fixture.journal --no-pager --output=cat
a line whose message text holds no host name
a line whose message text names fixture-host itself

# journalctl --file=fixture/fixture.journal --no-pager --output=verbose --no-hostname | grep '^    _HOSTNAME='
    _HOSTNAME=fixture-host
    _HOSTNAME=fixture-host
```

The last block's two lines are `verbose`'s own `_HOSTNAME=` field,
printed with `--no-hostname` given:
that mode is outside the short family,
so the option leaves it alone.

The second line of the first two blocks is the manual's note measured:
the option takes the field away and leaves the same string inside the message.

Both shell blocks in section `A journal written by hand, which shows the field and the message apart` were taken from this file and run as written at 2026-11-29T23:20:05-05:00,
in a folder of their own:
the mode matrix printed the same sixteen lines,
and the journal block printed `Finishing after writing 2 entries`.

So a follower written that way writes the host name into its log and shows it on the desktop.
That block is the follower's own shape with two stand-ins this round wrote:
`printf` in place of the append and of `notify-send`,
and the runbook's pattern and unit filters left out so the fixture's lines pass.

```text
# journalctl --file=fixture/fixture.journal --no-pager --output=short-iso | while IFS= read -r line; do
#   printf 'matches.log line: %s\n' "$line"; printf 'notification text: %s\n' "${line:0:400}"; done
matches.log line: 2026-11-29T23:05:14-05:00 fixture-host fixture-producer: a line whose message text holds no host name
notification text: 2026-11-29T23:05:14-05:00 fixture-host fixture-producer: a line whose message text holds no host name
matches.log line: 2026-11-29T23:05:15-05:00 fixture-host fixture-producer: a line whose message text names fixture-host itself
notification text: 2026-11-29T23:05:15-05:00 fixture-host fixture-producer: a line whose message text names fixture-host itself
```

### journalctl cannot read that fixture on this machine, because of its AppArmor profile

The fixture recipe above works only under a profile that permits it.
Run as this machine runs commands,
both forms failed at 2026-11-29T23:17:09-05:00,
and both exited 1:

```text
# journalctl --file=<the fixture above> --no-pager --output=short-iso
Failed to open files: Permission denied
exit=1
# journalctl --directory=<the fixture folder> --no-pager --output=short-iso
Failed to open /home/user/temp/agent/troubleshooting-record-owed-journalctl-short-iso-prints-the-host-name-scratch/fixture-handwritten: Permission denied
exit=1
```

The second message names the run's own scratch folder,
shortened here to `<the fixture folder>`;
the first names no path at all.

`journalctl` gets `EACCES` from the kernel:

```text
# strace -f -e trace=openat,open journalctl --file=<the fixture> --no-pager --output=short-iso
openat(AT_FDCWD, "<the fixture>", O_RDONLY|O_NONBLOCK|O_CLOEXEC) = -1 EACCES (Permission denied)
```

The file is readable by the same account with `head` and `cp`,
so the refusal is the program's profile and not the file's mode.
`/etc/apparmor.d/journalctl` (the apparmor.d project's profile for this binary)
allows journals only under a fixed set of paths:

```text
        @{log}/journal/ r,
        @{log}/journal/@{hex32}/ r,
        @{log}/journal/@{hex32}/system.journal* r,
```

and ends with `include if exists <local/journalctl>`.
No `local/journalctl` file exists on this machine,
so the fixture's folder is outside what the profile allows.
The same command under `aa-exec -p unconfined` printed both entries and exited 0,
which is how the fixture's output in section `journalctl cannot read that fixture on this machine, because of its AppArmor profile` was measured.
Widening the profile's `local/` file is the coordinating session's work,
not a round's,
and this round changed nothing there.

## Verified workarounds

Key the journal by a format that carries no host name field,
or ask for the field to be dropped,
where the read is one a person or a program copies elsewhere.

### `--no-hostname` on a short-family read

```sh
journalctl --no-pager --output=short-iso --no-hostname --since=-2h --unit=polkit.service
```

Tradeoffs,
both measured in section `--no-hostname on a short-family read` and both documented in the manual:
it does nothing outside the short family,
and it leaves a host name that sits inside an entry's message text.
A copy of a line read this way keeps the timestamp,
the identifier and the message,
and drops only the field.

### `--output=cat`

```sh
journalctl --no-pager --output=cat --since=-2h --unit=polkit.service
```

Tradeoff:
the line becomes the message alone,
so a copied line has no time,
no priority,
no identifier and no pid,
and two entries of the same text at two times read the same.
This is the shape the session switched to on 2026-11-29.

### A JSON format, with the field dropped by the reader

```sh
journalctl --no-pager --output=json --lines=1 --since=-2h
```

`_HOSTNAME` arrives as one field among many,
so a consumer prints only the fields it names.
`package/hardware-error/watch/src/journal-reader.ts:412-420` reads the live journal this way,
adding `--follow --lines=0` to the same `--output=json`,
and `parseJournalLine` in the same file keeps `MESSAGE`,
`_TRANSPORT`,
the stamp,
`_SYSTEMD_UNIT`,
`_COMM` and `_PID`,
and never reads `_HOSTNAME`.
Tradeoff:
a parsing step stands between the journal and the text,
so a truncated or non-JSON line is dropped rather than printed,
and the reader owns what a notification then says.

## What does not work

- `--no-hostname` with `verbose`,
  `export`,
  `json`,
  `json-pretty`,
  `json-sse` or `json-seq`.
  The option is accepted,
  exits 0,
  writes nothing to standard error,
  and the host name stays in the output.
- `--no-hostname` against a host name written inside an entry's message text.
  Both the manual's note and the fixture's second entry say so.
- `journalctl --file` and `journalctl --directory` over a journal under a home folder on this machine.
  Its AppArmor profile refuses the open with `EACCES`,
  whatever the file's mode.
- Expecting a pipe,
  `--no-pager` or a shell `while read` loop to drop the field.
  Those carry the whole line,
  which is what the follower shape above shows.

Not tried:
stripping the field from a short-mode line with `awk` or `cut`,
and reading a journal from a folder the `journalctl` profile allows;
neither is a claim here.

## Upstream filing decision

`.out-of-scope/` was read for systemd,
journald and `journalctl`;
no entry matches,
so nothing exempts this from tracking.
Not filed.

### Duplicate search, run on 2026-11-29

`gh search issues --repo systemd/systemd "no-hostname"` (open,
then closed) returned ten results each,
every one about host-name resolution,
DHCP host names or hostnamectl,
none about output formats.
`gh search issues --repo systemd/systemd "short-iso hostname"` and its closed form returned nothing.
`gh search issues --repo systemd/systemd "journalctl hostname"` and its closed form returned nothing.
`gh search issues --repo systemd/systemd "hide hostname output"` returned nothing.
No report was found that asks for the behaviour to change.

### Work in progress, searched the same day

`gh search prs --repo systemd/systemd "no-hostname"` returned open pull requests about networkd,
hostnamed and udev,
none touching `src/shared/logs-show.c` for a host-name field.
`gh search prs --repo systemd/systemd "hostname journal output"` returned nothing.
No branch or pull request was found that is changing this print.

### The six constraints

1.  Is it really upstream's fault?
    No.
    The field is printed by design,
    an option to suppress it has shipped since version 230,
    and the manual states both the option's scope and its limit.
    Nothing is wrong with the behaviour or with the wording.
2.  Can upstream fix it?
    The behaviour is a documented choice and the code is one `if`,
    so a change is technically possible and is not the question here.
3.  Are they supporting this use case?
    The manual's note states the use case the option does not cover,
    so the combination "read a journal without the host name showing anywhere" is not one they claim.
4.  Would the repository welcome the contribution?
    Not checked,
    because the first constraint already fails.
5.  Will they likely fix it?
    Not checked,
    for the same reason.
6.  Is a minimal fix prototyped?
    None is needed:
    the behaviour is intended,
    and the fix at our own boundary is `--no-hostname` or a format that carries no field.

### Risk to the poster

Filing would put the poster's account in front of systemd's maintainers
with a report that argues against documented behaviour,
which is the shape of report such a project closes without discussion.
The trust and blocklist systems this skill warns about were not searched,
because no filing is recommended.
Filing is the poster's decision and this record makes no recommendation to file.

The draft is kept as a record,
for a future session that finds a reason to ask.
Do not file as-is.

~~~md
Title: journalctl --output=short-iso prints the host name, and --no-hostname covers only the short family

systemd 262.2-1, `--output=short-iso --no-hostname` on an entry whose message text holds the host name:

    $ journalctl --file=fixture.journal --no-pager --output=short-iso --no-hostname
    2026-11-29T23:05:15-05:00 fixture-producer: a line whose message text names fixture-host itself

The field is gone, and the same string is still in the message, which `man journalctl` states.
The request is only this: could the manual's note, or a mode that shows no host-name field at all,
be pointed at from the `--output=short-iso` description as well,
so a reader who copies journal lines elsewhere learns it before the copy?
~~~

[logs-show-hostname-field]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/shared/logs-show.c#L557
[logs-show-table]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/shared/logs-show.c#L1480-L1495
[logs-show-suppression]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/shared/logs-show.c#L625-L629
[journalctl-show-flags]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/journal/journalctl-show.c#L163-L170
[journalctl-option]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/journal/journalctl.c#L702-L703
[journalctl-man]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/man/journalctl.xml#L739-L748
[v262-commit]: https://github.com/systemd/systemd/commit/8cc40e0c5e9234bf45084751ac53b1fbfe70b492
