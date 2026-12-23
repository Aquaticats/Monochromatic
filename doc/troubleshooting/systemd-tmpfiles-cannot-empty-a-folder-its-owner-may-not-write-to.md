# systemd-tmpfiles 262 cannot remove what is in a folder its owner may not write to, so a Go module cache fails every clean

Measured on 2026-12-23 with systemd 262 (262.3-1-arch) and Go 1.27.5.

## Symptom

The account's daily clean of `~/temp` (`systemd-tmpfiles-clean.service` of the user manager) ended with an error
on every day from 2026-12-19 to 2026-12-22:

```text
systemd-tmpfiles[3106078]: Failed to remove "/home/user/temp/agent/<run>/gomodcache/<module>/<file>", ignoring: Permission denied
systemd[2607]: systemd-tmpfiles-clean.service: Main process exited, code=exited, status=73/CANTCREAT
```

The journal of those days holds 55,851 such lines for files and 4,776 for folders.
Everything else that was old enough did go,
so the error shows only in the unit's state and in what stays behind.

## Cause

Removing a file needs write permission on the folder that holds it.
Go makes the folders of its module cache read-only on purpose:
`go help build` says of `-modcacherw` that it leaves
"newly-created directories in the module cache read-write instead of making them read-only".
`systemd-tmpfiles --user` runs as the account,
which owns those folders and may not write to them,
and it does not change a mode to get at what is inside.
`man systemd-tmpfiles` gives status 73 for a configuration that "could not be executed (lack of permissions, ...)".

Four module caches in run folders made 59,034 of the lines.

A second group is smaller:
files a container wrote into a run folder belong to the account's subordinate user ids
(here 101000 and others),
and the account may not remove those either.
13,184 of them stood in `~/temp`.

## Repair on this computer

`~/.config/systemd/user/systemd-tmpfiles-clean.service.d/folders-that-refuse-a-removal.conf` adds two preparations
that run before the removal:

```ini
# ~/.config/systemd/user/systemd-tmpfiles-clean.service.d/folders-that-refuse-a-removal.conf
[Service]
ExecStartPre=-/usr/bin/find %h/temp -xdev -type d -uid %U ! -perm -u=rwx -mmin +1440 -cmin +1440 -exec /usr/bin/chmod u+rwx {} \;
ExecStartPre=-/usr/bin/podman unshare /usr/bin/find %h/temp -xdev ! -uid 0 ! -uid 65534 -mmin +1440 -cmin +1440 -exec /usr/bin/chown --no-dereference 0:0 {} +
```

- The first gives the owner back the right to write to a folder.
  It runs `chmod` for each folder by itself,
  because `find` can only go into a folder it was refused before once that is done.
- The second gives a container's files back to the account.
  Inside `podman unshare` the account is user 0,
  and user 65534 stands for every owner outside the account's own ranges,
  which it cannot change.
- Both touch only what is itself older than a day.
  Changing a mode or an owner makes the entry young again,
  and the rule in `~/.config/user-tmpfiles.d/temp.conf` counts that time
  ([the owner's answer of 2026-12-06](../decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md)).
  So what is in a locked folder goes in the same run,
  and the folder itself,
  and a container's files,
  one day later.
  This happens once for each entry and keeps nothing alive for longer than that.

What it costs:
two walks over all of `~/temp` before the removal,
at the idle disk priority the unit has.

## What does not work

- A line of `tmpfiles.d` that sets a mode (`Z`,
  `m`) acts at `--create` and not at `--clean`,
  and it would renew every entry it matches.
- Leaving the change time out of the rule's age would remove the folders in the same run,
  against the owner's answer.
- Running the clean as root removes everything,
  and gives a daily job of one account the rights of the whole computer.

## What a program that makes scratch folders can do

Pass `-modcacherw` (or `GOFLAGS=-modcacherw`) where a run gets a module cache of its own.

## Upstream

Nothing is filed.
The program does what its manual says,
and Go's folders are read-only by design.
