# `journalctl --file` on this machine refuses a journal file that the account owns, with `Failed to open files: Permission denied`

Recorded 2026-11-30T16:38:00-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final;
the owner declares completion.

## Symptom

`journalctl` reads this workstation's own journal,
and refuses every journal file whose path is given to it with `--file` or `--verify --file`,
including a copy of a journal that this account owns,
mode 0644,
in this account's own scratch folder:

```console
$ journalctl --file <copy>/system.journal --lines=2 --output=cat --no-pager
Failed to open files: Permission denied

$ journalctl --verify --file <copy>/system.journal
Failed to open files: Permission denied
```

The same account reads the same file with `cat`,
with `od`,
and with Node given the exact flags `journalctl` passes:

```console
$ head -c 16 <copy>/system.journal | od -c | head -1
0000000   L   P   K   S   H   H   R   H 002  \0  \0  \0 034  \0  \0  \0

$ node -e '...openSync(p, O_RDONLY|O_NONBLOCK|O_CLOEXEC)...'
opened 20
```

The machine's own journal reads without `--file`,
which is the same binary and the same account:

```console
$ journalctl --lines=2 --no-pager --output=cat
[opensnitch inbound drop] IN=wlan0 OUT= ...
Started [systemd-run] /usr/bin/journalctl --lines=2 --no-pager --output=cat.
```

## Root cause

Not established.
What is established is where the refusal is produced:

```console
$ strace -f -e trace=openat journalctl --verify --file <copy>/system.journal
openat(AT_FDCWD, "<copy>/system.journal", O_RDONLY|O_NONBLOCK|O_CLOEXEC) = -1 EACCES (Permission denied)
Failed to open files: Permission denied
```

The refused call is the open itself,
and no file mode explains it:
the file is `-rw-r--r--` and owned by the account that runs `journalctl`,
its folder is this account's own `0700` scratch folder,
and the read-only open of the same path with the same flags succeeds from another program.
A second observation points the same way:
inside a throwaway container whose user manager was its own,
`journalctl` refused that manager's journal file the same way,
`-rw-r----- root:systemd-journal`,
after its own root had `chmod 0644` it,
while `cat` read the same file.

What the refusal was not:

- Not the account's group membership.
`/var/log/journal` is `drwxr-sr-x root:systemd-journal` with ACL entries,
the account is in neither `systemd-journal` nor `adm`,
and the machine's own journal still reads.
- Not `--verify` writing a temporary file.
The bare `--file … --lines=2 --output=cat` refuses with the same line,
and on the machine's own journal file `--verify` gets further and then fails on its data file
(`Failed to create data file: Permission denied`),
which is a different message.

The hypothesis left is a confinement rule that refuses `journalctl`'s own reads of journal files outside the machine's,
since AppArmor is loaded here
(`/sys/module/apparmor/parameters/enabled` is `Y`;
`systemd 262 (262.2-1-arch)` reports `+APPARMOR`).
It stays a hypothesis:
`/var/log/audit/audit.log` is not readable by this account
(`ls: cannot open directory '/var/log/audit/': Permission denied`),
and `aa-status` answers "You do not have enough privilege to read the profile set",
so no denial record was read.

## Verification

Version under test:
`journalctl` from `systemd 262 (262.2-1-arch)`,
the installed one (`/usr/bin/journalctl`).

What works,
measured 2026-11-30:

- `journalctl --lines=2 --no-pager --output=cat` prints the machine's own journal.
- `cat` reads the journal copy the same account owns.
- `od` reads the same copy.
- Node's `openSync` with `O_RDONLY|O_NONBLOCK|O_CLOEXEC` reads the same copy.
- `journalctl --verify --file /var/log/journal/<machine id>/system.journal` opens the file and then fails on its data file.

What fails,
measured 2026-11-30:

- `journalctl --file <this account's 0644 journal copy> --lines=2 --output=cat --no-pager` refuses with the line quoted in section `Verification`.
- `journalctl --verify --file <the same copy>` refuses the same way.
- Inside a throwaway container with its own user manager `journalctl --file /var/log/journal/system.journal` refuses the same way.
- Inside that container `journalctl --user` refuses the same way.

## What this cost, and the way round it

A systemd user service's own lines go to the journal and nowhere else,
so a round that shows a unit working in a container needs a way to read them.
On 2026-11-30 the round that measured the units for Pi's built plugin files could not read the container's journal,
and read the same lines through a drop-in it added inside the container only:

```ini
# /root/.config/systemd/user/pi-plugins-refresh.service.d/append-a-copy.conf, inside the container only
[Service]
StandardOutput=append:/work/service-output.txt
StandardError=append:/work/service-error.txt
```

The shipped unit still sends its lines to the journal,
and the drop-in existed only to copy them where this workstation could read them.
The same route works for any unit a reader must inspect while this refusal stands:
add a drop-in that appends the output to a file,
run the unit once,
and read the file.

## Out of scope

No upstream report is filed:
the tool is the distribution's,
the refusal is not in `journalctl`'s own code as far as this round read it,
and the record that would name the refusing rule is not readable by this account.
The owner's decision is what to do about the workstation's confinement.
