# Removal under a shared parent, tried with a real pool in a virtual machine

Measured 2026-12-16T16:27:09-05:00 in one throwaway `mvm` guest made from the local
CachyOS template `cachyos-7.3.5-1-zfs-2.4.4.qcow2` and destroyed after the run.
The guest ran kernel `7.3.5-1-cachyos` and OpenZFS `2.4.4-1`.
The trial answers the sentence in
[the 2026-12-16 note](../decision/cli-git-zfs-forced-removal-authority-and-reach.md)
that said a real pool had not been tried.

## What was built

A 2 GiB file-backed pool `trialunmount` with `mountpoint=none`.
Two children hold the checkout datasets and the clone datasets.
A `tmpfs` at `/root/trial/home` is made shared and stands for `/home`.
Three parents sit beneath it,
each a `tmpfs` with one legacy-mountpoint checkout dataset mounted
at `<parent>/checkout`:

- `shared`:
  its own `tmpfs` is shared,
  standing for a checkout whose mount is shared.
- `private`:
  its own `tmpfs` is private,
  and the ZFS checkout is mounted before it stays private,
  standing for today's checkout.
- `worktrees`:
  its own `tmpfs` is private,
  the ZFS checkout is mounted,
  and then a bind of `.claude/worktrees` onto itself is made shared,
  standing for a shared mount below the private checkout for the worktrees alone.

Each checkout has `.claude/worktrees/slot`,
a file at `trial-file`,
a file at the clone root,
and a snapshot `@base`.
For each of the three kinds and three modes,
one clone is made from `@base`,
mounted at the slot with `mount -t zfs`,
and a stand-in is started while the clone stands:

- `idle`:
  `unshare --user --map-root-user --mount --propagation slave sh -c 'exec sleep 60'`.
  It has a user namespace and a mount namespace of its own and its copies follow the host,
  as Steam's container does.
- `open`:
  the same stand-in,
  and the host opens `trial-file` through
  `/proc/<standin>/root<slot>/trial-file` on a descriptor held by the shell.
- `detached`:
  the same command with `--propagation private` and a shell that makes
  its tree private before sleeping.
  It detaches its view on purpose.

Each case prints the host clone row and the stand-in's copy row,
runs `umount <slot>`,
prints the host and stand-in rows after it,
runs `zfs destroy <clone>`,
and when destroy refuses ends the stand-in and retries destroy.

## What each case said before and after

The first two runs failed on the trial's own dataset naming and on the ordering of the
`worktrees` bind against the checkout mount;
their logs were discarded and the script was fixed.
The fifth run completed every case and printed:

```text
Running as unit: run-p1861462-i14428095.scope; invocation ID: 7d2ec349e7554a9d99281a25893c8ef4
== host facts
7.3.5-1-cachyos
2.4.4-1
== checkout kind=shared
/root/trial/shared/checkout trialunmount/checkouts/shared zfs shared
/root/trial/shared/checkout trialunmount/checkouts/shared zfs shared
== checkout kind=private
/root/trial/private/checkout trialunmount/checkouts/private zfs private
/root/trial/private/checkout trialunmount/checkouts/private zfs private
== checkout kind=worktrees
/root/trial/worktrees/checkout trialunmount/checkouts/worktrees zfs private
/root/trial/worktrees/checkout/.claude/worktrees trialunmount/checkouts/worktrees[/.claude/worktrees] zfs shared
== case kind=shared mode=idle clone=trialunmount/clones/shared-idle
host clone row: /root/trial/shared/checkout/.claude/worktrees/slot trialunmount/clones/shared-idle zfs shared
standin pid=490 comm=sleep
standin copy rows:
343 342 0:62 / /root/trial/shared/checkout/.claude/worktrees/slot rw,relatime master:269 - zfs trialunmount/clones/shared-idle rw,xattr,noacl,casesensitive
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
none
zfs destroy trialunmount/clones/shared-idle status=0 err=
== case kind=private mode=idle clone=trialunmount/clones/private-idle
host clone row: /root/trial/private/checkout/.claude/worktrees/slot trialunmount/clones/private-idle zfs private
standin pid=514 comm=sleep
standin copy rows:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-idle rw,xattr,noacl,casesensitive
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-idle rw,xattr,noacl,casesensitive
zfs destroy trialunmount/clones/private-idle status=1 err=cannot destroy 'trialunmount/clones/private-idle': dataset is busy 
standin ended
zfs destroy trialunmount/clones/private-idle after standin ended status=0 err=
== case kind=worktrees mode=idle clone=trialunmount/clones/worktrees-idle
host clone row: /root/trial/worktrees/checkout/.claude/worktrees/slot trialunmount/clones/worktrees-idle zfs shared
standin pid=538 comm=sleep
standin copy rows:
342 341 0:62 / /root/trial/worktrees/checkout/.claude/worktrees/slot rw,relatime master:269 - zfs trialunmount/clones/worktrees-idle rw,xattr,noacl,casesensitive
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
none
zfs destroy trialunmount/clones/worktrees-idle status=0 err=
== case kind=shared mode=open clone=trialunmount/clones/shared-open
host clone row: /root/trial/shared/checkout/.claude/worktrees/slot trialunmount/clones/shared-open zfs shared
standin pid=558 comm=sleep
standin copy rows:
343 342 0:62 / /root/trial/shared/checkout/.claude/worktrees/slot rw,relatime master:269 - zfs trialunmount/clones/shared-open rw,xattr,noacl,casesensitive
opened file through copy on fd 9: clone-root-file-shared
host umount status=32 err=umount: /root/trial/shared/checkout/.claude/worktrees/slot: target is busy. 
host slot rows after unmount: 1
standin copy rows after unmount:
343 342 0:62 / /root/trial/shared/checkout/.claude/worktrees/slot rw,relatime master:269 - zfs trialunmount/clones/shared-open rw,xattr,noacl,casesensitive
closed fd 9
host umount after close status=0 err=
standin copy rows after second unmount:
none
zfs destroy trialunmount/clones/shared-open status=0 err=
== case kind=private mode=open clone=trialunmount/clones/private-open
host clone row: /root/trial/private/checkout/.claude/worktrees/slot trialunmount/clones/private-open zfs private
standin pid=586 comm=sleep
standin copy rows:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-open rw,xattr,noacl,casesensitive
opened file through copy on fd 9: clone-root-file-private
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-open rw,xattr,noacl,casesensitive
closed fd 9
host umount after close status=32 err=umount: /root/trial/private/checkout/.claude/worktrees/slot: not mounted. 
standin copy rows after second unmount:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-open rw,xattr,noacl,casesensitive
zfs destroy trialunmount/clones/private-open status=1 err=cannot destroy 'trialunmount/clones/private-open': dataset is busy 
standin ended
zfs destroy trialunmount/clones/private-open after standin ended status=0 err=
== case kind=worktrees mode=open clone=trialunmount/clones/worktrees-open
host clone row: /root/trial/worktrees/checkout/.claude/worktrees/slot trialunmount/clones/worktrees-open zfs shared
standin pid=618 comm=sleep
standin copy rows:
342 341 0:62 / /root/trial/worktrees/checkout/.claude/worktrees/slot rw,relatime master:269 - zfs trialunmount/clones/worktrees-open rw,xattr,noacl,casesensitive
opened file through copy on fd 9: clone-root-file-worktrees
host umount status=32 err=umount: /root/trial/worktrees/checkout/.claude/worktrees/slot: target is busy. 
host slot rows after unmount: 1
standin copy rows after unmount:
342 341 0:62 / /root/trial/worktrees/checkout/.claude/worktrees/slot rw,relatime master:269 - zfs trialunmount/clones/worktrees-open rw,xattr,noacl,casesensitive
closed fd 9
host umount after close status=0 err=
standin copy rows after second unmount:
none
zfs destroy trialunmount/clones/worktrees-open status=0 err=
== case kind=shared mode=detached clone=trialunmount/clones/shared-detached
host clone row: /root/trial/shared/checkout/.claude/worktrees/slot trialunmount/clones/shared-detached zfs shared
standin pid=646 comm=sleep
standin copy rows:
343 342 0:62 / /root/trial/shared/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/shared-detached rw,xattr,noacl,casesensitive
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
343 342 0:62 / /root/trial/shared/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/shared-detached rw,xattr,noacl,casesensitive
zfs destroy trialunmount/clones/shared-detached status=1 err=cannot destroy 'trialunmount/clones/shared-detached': dataset is busy 
standin ended
zfs destroy trialunmount/clones/shared-detached after standin ended status=0 err=
== case kind=private mode=detached clone=trialunmount/clones/private-detached
host clone row: /root/trial/private/checkout/.claude/worktrees/slot trialunmount/clones/private-detached zfs private
standin pid=671 comm=sleep
standin copy rows:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-detached rw,xattr,noacl,casesensitive
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
339 338 0:62 / /root/trial/private/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/private-detached rw,xattr,noacl,casesensitive
zfs destroy trialunmount/clones/private-detached status=1 err=cannot destroy 'trialunmount/clones/private-detached': dataset is busy 
standin ended
zfs destroy trialunmount/clones/private-detached after standin ended status=0 err=
== case kind=worktrees mode=detached clone=trialunmount/clones/worktrees-detached
host clone row: /root/trial/worktrees/checkout/.claude/worktrees/slot trialunmount/clones/worktrees-detached zfs shared
standin pid=696 comm=sleep
standin copy rows:
342 341 0:62 / /root/trial/worktrees/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/worktrees-detached rw,xattr,noacl,casesensitive
host umount status=0 err=
host slot rows after unmount: 0
standin copy rows after unmount:
342 341 0:62 / /root/trial/worktrees/checkout/.claude/worktrees/slot rw,relatime - zfs trialunmount/clones/worktrees-detached rw,xattr,noacl,casesensitive
zfs destroy trialunmount/clones/worktrees-detached status=1 err=cannot destroy 'trialunmount/clones/worktrees-detached': dataset is busy 
standin ended
zfs destroy trialunmount/clones/worktrees-detached after standin ended status=0 err=
== cleanup
== done
```

## What the run shows

- Under a shared checkout and under a shared bind at `.claude/worktrees` below a private checkout,
  an idle stand-in's copy follows the host's unmount and goes in the same call.
  `zfs destroy` then succeeds without the stand-in ending.
- Under a private checkout,
  an idle stand-in's copy stays after the host unmount,
  and `zfs destroy` answers `dataset is busy` until the stand-in ends.
- With a file open through the copy,
  the host unmount refuses `target is busy`
  under both shared parents.
  The copy goes with the host's next unmount after the descriptor closes.
- A stand-in that made its view private keeps its copy under every parent,
  and `zfs destroy` refuses until it ends.

The trial did not exercise the wrapper's staging move,
its holder preflight,
or a forced removal.
It establishes that an unmount at the slot under a shared parent reaches the copies
that follow the host,
and that the open-file and detached-view cases still stop
the unmount or the destroy as the design says.
