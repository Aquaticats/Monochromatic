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

## Root cause

Removing a file needs write permission on the folder that holds it.
Go makes the folders of its module cache read-only on purpose:
`go help build` says of `-modcacherw` that it leaves
"newly-created directories in the module cache read-write instead of making them read-only".
`systemd-tmpfiles --user` runs as the account,
which owns those folders and may not write to them,
and it does not change a mode to get at what is inside.
`man systemd-tmpfiles` gives status 73 for a configuration that "could not be executed (lack of permissions, ...)".

A second group is smaller:
files a container wrote into a run folder belong to the account's subordinate user ids,
and the account may neither remove them nor open such a folder.

A failed removal also makes the folder young again.
[The clean notes an entry as deleted whether or not it could remove it](https://github.com/systemd/systemd/blob/23650e6f09a1049b7336be2d3ab9675cdba6d3f8/src/tmpfiles/tmpfiles.c#L885-L890),
and [then sets the folder's times back](https://github.com/systemd/systemd/blob/23650e6f09a1049b7336be2d3ab9675cdba6d3f8/src/tmpfiles/tmpfiles.c#L895-L918),
which gives the folder a new change time:

```c
// src/tmpfiles/tmpfiles.c:885
if (!arg_dry_run &&
    unlinkat(dirfd(d), de->d_name, 0) < 0 &&
    errno != ENOENT)
        r = log_warning_errno(errno, "Failed to remove \"%s\", ignoring: %m", sub_path);

deleted = true;
```

The rule in `~/.config/user-tmpfiles.d/temp.conf` counts the change time of a folder
([the owner's answer of 2026-12-06](../decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md)),
so such a folder is renewed by every failed clean.

## Verification

A folder with one entry of each kind,
some three days old and some new,
and a rule of its own (`e %h/temp - - - mM:24h -`):

- old,
  in a folder with mode 0555:
  refused for the account,
  removed in a user namespace.
- old,
  owned by a subordinate id with mode 0700:
  not even opened by the account,
  removed in a user namespace.
- new,
  of both kinds:
  left alone in both.
- The exit status was 0 in the user namespace.

## Verified workaround

`~/.config/systemd/user/systemd-tmpfiles-clean.service.d/folders-that-refuse-a-removal.conf`
starts the clean in a user namespace of its own:

```ini
# ~/.config/systemd/user/systemd-tmpfiles-clean.service.d/folders-that-refuse-a-removal.conf
[Service]
ExecStart=
ExecStart=/usr/bin/unshare --user --map-root-user --map-auto /usr/bin/systemd-tmpfiles --user --clean
```

The first run with it ended with status 0 on 2026-12-23T15:27:12-05:00,
after four and a half minutes,
the first one without an error since 2026-12-19.
The run before it had one error left:
a folder of root in `~/temp`,
which no right of the account reaches.
It moved to where root keeps such things.

There the account is user 0 over its own files and over those of its subordinate ids,
so neither a mode nor such an owner stops a removal.
It gets no right over a file of anyone else.
It changes no mode and no date of what it leaves,
and it makes no mount namespace,
which would hold copies of worktree mounts for as long as it runs.

What it costs:
a folder somebody made read-only to protect it is removed like any other once it is a day old.
`~/temp` is scratch,
where that is wanted.

## What does not work

- Preparing the folders before the clean,
  with `find ... -exec chmod u+rwx` and `podman unshare find ... -exec chown`,
  each for what is older than a day.
  Tried on 2026-12-23:
  the run removed over half of what stood there and still ended with status 73,
  30,695 files left.
  The failed clean of the evening before had renewed the change time of 4,975 folders,
  so the preparation took them for young.
- A line of `tmpfiles.d` that sets a mode (`Z`,
  `m`) acts at `--create` and not at `--clean`,
  and it would renew every entry it matches.
- Running the clean as root removes everything,
  and gives a daily job of one account the rights of the whole computer.

## What a program that makes scratch folders can do

Pass `-modcacherw` (or `GOFLAGS=-modcacherw`) where a run gets a module cache of its own.

## Upstream filing decision

Nothing is filed.

1. **Is it really upstream's fault?**
   Not the refused removal:
   the program does what its manual says,
   and Go's folders are read-only by design.
   That a failed removal counts as a removal,
   and so renews the folder,
   is upstream's.
2. **Can upstream fix it?**
   It would be setting `deleted` only after a removal that worked;
   not tried.
3. **Are they supporting this use case?**
   Not looked up.
4. **Would the repo welcome our contribution?**
   Not looked up.
5. **Will they likely fix it?**
   Not looked up.
6. **Have we prototyped a minimal fix?**
   No:
   in a user namespace no removal fails,
   so nothing here meets it any more.
