# A bound unix socket refuses a clone's unmount, and an abstract one does not

Unapproved and non-final:
the owner declares completion,
and this page records one round's measurement and nothing the owner decided.

## What this page answers

Round C1 of the read before the first unmount reads no bound sockets until a guest shows that one
refuses an unmount at all
(`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`,
the section "Round C1:
the path holders of the command's own namespace are read").
The reason is that a read of a holder no unmount refuses would end a process nothing needs ended.
This page is that answer,
measured in a guest with a file-backed pool on 2026-12-01,
so the round reads the sockets it built a read for.

## The method

One rented machine of the round's own prefix was made through
`mise run //package/git-policy/cli:e2e:forced-act -- create`,
which is the ZFS binding's own guest recipe,
and prepared by the same task's `prepare` step:
Ubuntu 24.04,
kernel `6.8.0-136-generic`,
OpenZFS `2.4.4-1` built from its own tarball in that guest.
The machine was destroyed when the probe had answered,
and no machine of the round stands.

Inside the guest the probe made one file-backed pool of a 1 GiB sparse image with
`zpool create -o cachefile=none -O mountpoint=none`,
one dataset with its `mountpoint` set to a folder under the guest's own root disk,
and mounted that dataset there.
For each holder shape it started one process of its own,
asked the kernel for that mount's unmount through `umount2` and printed the answer,
then ended the process it started and asked again.
Every holder is a process the probe started and ended by a number its own shell got back,
and nothing of the probe touched any host.

The answers are the kernel's own errno,
and not a program's phrasing of it,
because `umount` prints `not mounted` for the `EINVAL` a mount that is no longer there answers.
The same reason is why the user-manager measurement of the forced act's arms calls `umount2`
through `ctypes` rather than reading `umount`'s words (`e2e/README.md`,
"The measurement that step the arms owed").

The probe is `socket-probe.sh` with `holder.py` and `umount2.py` beside it,
kept in the run's scratch folder and,
with its output,
in that folder's `keep/`.
It is not a file of this package:
a round that wants it again runs it the same way,
and the arms of `e2e/forced-act-guest.ts` are where a durable guest phase would go.

## What the kernel answered

One line per shape,
as the probe printed it:

- a process whose working directory is the dataset's mount:
  `answer=errno-16` (`EBUSY`) while it holds the mount,
  and `answer=accepted` once it is gone;
- a process with a file of the mount open:
  `answer=errno-16` while it holds it,
  and `answer=accepted` once it is gone;
- a process that bound a unix socket at `<mount>/held.sock`:
  `answer=errno-16` while the socket is bound,
  and `answer=accepted` once the process is gone;
- a process that bound and listens at `<mount>/listened.sock`:
  `answer=errno-16` while it listens,
  and `answer=accepted` once it is gone;
- a process bound to an abstract socket whose name spells the mount's own path:
  `answer=accepted` while it is bound,
  so that shape refuses nothing;
- the same bound socket file on the guest's root disk,
outside the mount:
  `answer=accepted`,
  which is the control that the refusal above belongs to the mount and not to the probe.

The first two shapes are the controls:
the probe can see a refusal,
so `accepted` for a socket means what it says.

## What it licenses, and what it does not

Licensed:
- the read of round C1 reads a bound socket,
  whose address it takes from the table `/proc/net/unix` joined to a descriptor by the socket's inode,
  because such a holder refuses the clone's own unmount as a working directory or an open file does;
- an abstract socket's name is no path of the clone's filesystem,
  and the measurement is why the read compares an address and never a name:
  nothing is refused by it.

Not licensed:
- nothing here says which of the two shapes a clone on this workstation's pool meets,
  because the measurement is one guest's kernel's,
  and it is the kernel the arms of this package run on;
- nothing here sizes the wait between an ending and the pool's own release of the mount.
  The forced act's `release-*` phases measure that (`e2e/README.md`,
  "The release the destroy's re-ask waits for,
measured").

## What the probe itself got wrong, and why no answer rests on it

After a refusal the probe asked the pool to mount the dataset again,
and the dataset had never been unmounted,
so the guest answered `cannot mount 'socketprobe/slot': filesystem already mounted` once.
No line above rests on that:
every refusal is followed by a `...-gone-umount` line,
and each of those asked for the unmount of a mount that stood at that moment,
which is the positive control the refusals need.
