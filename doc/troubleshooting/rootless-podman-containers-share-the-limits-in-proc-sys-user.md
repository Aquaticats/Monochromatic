# A limit one rootless Podman 6.2.1 container writes in `/proc/sys/user` holds for every other container too

**Written by Claude**,
2026-12-30.
Unapproved and non-final.

## Symptom

No program in any container of the account can watch a file,
although the computer allows millions of watches:

```text
# a watch asked for in Podman's namespace, 2026-12-30T07:55-05:00
inotify_add_watch: No space left on device (28)
```

A program that reports it by name says that the watch limit is reached,
or silently stops seeing changes.
Met on 2026-12-30:
the README recording of `package/file-enforcer/cli` (`watch-updates-and-warns`) could not be made again.
In a container `/proc/sys/fs/inotify/max_user_watches` still shows the large number of the computer;
the limit that is used up stands in another file,
`/proc/sys/user/max_inotify_watches`,
and reads `0`.

## Root cause

Two facts together.

1.  The files in `/proc/sys/user` hold the limits of one user namespace,
    and a limit of a namespace counts for every namespace below it.
2.  Rootless Podman puts all containers of an account into one user namespace.
    `podman-run(1)` of Podman 6.2.1 says:
    "Otherwise, --userns=host is assumed",
    and its table explains `host` for a rootless account as "rootless user namespace".
    One small process,
    `catatonit -P`,
    keeps that namespace from the first `podman` command after a boot on.

So a container that writes such a limit writes it for all containers that run now or start later,
until that process ends.
It looks like a setting of the container alone,
because the files are its own under `/proc` and the host shows nothing.

What happened here:
Podman's process started on 2026-12-28 at 03:16:59-05:00,
soon after a restart of the computer.
Shortly after 04:14:34-05:00 of that day a trial of the music player wrote `0` into
`/proc/sys/user/max_inotify_watches` in its container,
to see how the player does without room for watches.
On 2026-12-30 every container still had the `0`.
On 2026-12-31 at 02:43 -05:00 it was set back to `2147483647` in `podman unshare`,
and a watch in a container worked right after.

## Verification

Versions under test:
Podman 6.2.1,
kernel 7.4.0-6-cachyos.

`readlink /proc/self/ns/user` gave the same name in `podman unshare` and in two containers,
and another one in a container with `--userns=auto`.

A watch on `/etc` asked for with `inotify_add_watch`:

- on the host:
  works;
- in a fresh namespace of the host (`unshare --user --map-root-user`):
  works;
- in `podman unshare`:
  "No space left on device";
- in a fresh namespace below Podman's (`podman unshare unshare --user --map-root-user`):
  the same error,
  because the limit above it counts.

That a write stays in its own namespace was shown without touching Podman's:

```sh
# any shell; the namespace ends with the command
unshare --user --map-root-user sh -c 'echo 0 > /proc/sys/user/max_inotify_watches; cat /proc/sys/user/max_inotify_watches'
unshare --user --map-root-user cat /proc/sys/user/max_inotify_watches
```

The first prints `0`,
the second `2147483647`,
the value a new namespace starts with.

## Verified workarounds

For a trial that needs a small limit:
give it a namespace of its own and write the limit there,
as the command under "Verification" does.
The program to be tried is started by the same `sh -c`.
What it costs:
the program runs as the root of a namespace with a single account,
so files of other accounts show as `nobody`.

To see whether the shared limit is still the normal one:

```sh
# prints 2147483647 for each limit nobody has changed
podman unshare sh -c 'for f in /proc/sys/user/*; do echo "$f $(cat "$f")"; done'
```

To bring it back there are two ways,
and neither has been tried here:

- write the normal number back in Podman's namespace,
  which changes nothing else:
  `podman unshare sh -c 'echo 2147483647 > /proc/sys/user/max_inotify_watches'`;
- let Podman's process end,
  which a restart of the computer does.

## What does not work

- Raising `fs.inotify.max_user_watches`:
  that number was never used up.
- `--userns=auto` for a container while the shared limit is `0`:
  its namespace lies below the shared one.
  Before anybody has written a limit it does keep a trial's write to itself.

## Upstream filing decision

Nothing to file.
Podman does what its manual says and the kernel keeps the limit where it was written;
the mistake was ours.
