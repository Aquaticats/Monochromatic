# The switch's undo, run from the states it can start in, and the stand-in for the two libraries

Status:
agent-written,
unapproved and non-final;
the owner declares completion.

This folder holds five runs of `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md`,
made on 2026-11-30 for its fourth draft,
and the whole of each run's output,
under names this repository's ignore rules do not drop
(`git check-ignore --verbose` answers nothing for a `.txt` path in `the-runs/`,
and names `.gitignore:130:*.log` for a `.log` path).

The reading of one cell per heading below is the same file in `the-runs/`,
`c3-<the cell>.txt`.

## What these runs are for

The third gate read of the design,
a second pass by a reader of the same vendor and not an independent review,
found one defect that blocked the design:
the switch's own undo ran for a failure at any step and disabled `iwd.service`,
its waiter and the guard's timer,
which on a machine iwd carries leaves no daemon and no guard,
and which also stops the list from being run at all from that state,
because its passphrase step needs a running NetworkManager and the real `nmcli` refuses without one.

So each of the first four cells is run twice over:
the list this draft replaces,
and the list this draft prints,
from the same state,
with the same step made to fail,
and with the **real** `nmcli` and no stand-in for it.
The fifth cell shows the stand-in package for `libnm` and `lib32-libnm` working before the design relies on it,
with a control arm that shows what a plain removal does.

## The container, and what in it is a fixture

```sh
podman run --detach --rm --name <name> --user=0 \
  --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10 \
  --systemd=always --security-opt=label=disable --cap-add=NET_ADMIN --cap-add=SYS_ADMIN \
  --entrypoint=/usr/lib/systemd/systemd docker.io/cachyos/cachyos-v4:latest
```

A real systemd as the container's first process,
the real package manager,
and the packages this machine has:
`iwd 3.12-2.1`,
`ell 0.83-1.1`,
`networkmanager 1.58.1-3` and `lib32-libnm 1.58.1-2`,
installed by `pacman --sync` inside the container.

Three things in it are fixtures,
and no claim rests on them:

- **the wireless device.**
   The container has no radio.
  These cells do not need one:
  what they read is unit state,
  a network file and a package database.
  The two states are built the way the design's own units describe them,
  and the device is absent,
  so `way-back`'s own "no wireless device" path is what a guard would take here,
  which none of these cells runs.
- **the passphrase and the network's name.**
  `/var/lib/iwd/EXAMPLE.psk` is written by the cell with a made-up passphrase,
  because a container has no Wi-Fi connection for the mover to read.
  The mover itself never runs in these cells:
  in the state iwd carries,
  the real `nmcli` answers `Error: NetworkManager is not running.` with status 8,
  which is the point of the two "before" cells.
- **the mirror.**
  The image's `cachyos-v4` mirror list starts with a mirror that answers 404 for the files its own database
  names (`lib32-glibc` and `lib32-gcc-libs`,
  read at 2026-11-30T15:43-05:00),
  so `the-cells/c3-container-setup.sh` points that entry at one that answers 200.
  It is a property of the mirror and not of the design.

## The two states

- **C**,
  "iwd carries the machine":
  the design's three units installed,
  `NetworkManager.service`,
  `NetworkManager-wait-online.service` and `NetworkManager-dispatcher.service` masked,
  `iwd.service`,
  `iwd-wait-online.service` and `iwd-alone-way-back.timer` enabled,
  `/etc/iwd/main.conf` written,
  one network file under `/var/lib/iwd`,
  and no runtime mask,
  because a reboot ends it.
  `iwd` itself cannot run in the container,
  and no cell's ending rests on its starting:
  what is read is what the next boot would start.
- **I**,
  "the second moment is done":
  C,
  with `networkmanager` and `wpa_supplicant` removed by `pacman`,
  and one package file in `/var/cache/iwd-alone-way-back` so the copies folder is not empty.
  `nmcli` is gone with the package.

## The five cells

### c3-switch-c-fails-before: the list this draft replaces, from C

It builds C,
prints what the real `nmcli` answers there,
runs the list,
and the list never reaches the step the cell made to fail:
step 9 runs the mover,
`nmcli` answers `Error: NetworkManager is not running.` with status 8,
the mover refuses,
and the undo disables `iwd.service`,
its waiter and `iwd-alone-way-back.timer`
and unmasks NetworkManager's three units.
Ending:
no daemon for the next boot and no guard.

### c3-switch-c-fails: the list this draft prints, from C

Same state,
same failing step:
`/etc/iwd` is made a regular file before the first run,
so step 10 cannot write `main.conf`.
That first run answers 1,
and the state it leaves is the state it started in:
`iwd`'s enablement link present,
`masked-runtime` for this boot from its own step 8,
its waiter enabled,
the timer enabled,
NetworkManager's three still masked,
and one network file.
The cell then mends the cause and runs the same list once more,
which answers 0 and ends in B,
because step 9 finds iwd's network file and does not run the mover at all.

### c3-switch-i-fails-before: the list this draft replaces, from I

The same,
one step later in the design's life:
NetworkManager's packages are gone,
`nmcli` is gone,
and the old list's step 9 takes its `elif` branch,
which passes because iwd has its file,
so this cell reaches step 10 and fails there.
Its undo disables iwd,
its waiter and the timer and tries to unmask three units whose files are gone
(`Removed '/etc/systemd/system/NetworkManager.service'` and the other two).
Ending:
no daemon and no guard,
on a machine with no wired interface.
The cell then runs the list once more from that ending,
and it answers 0 and puts iwd alone back:
the machine is not lost,
and what the undo costs is the guard and the next boot.

### c3-switch-i-fails: the list this draft prints, from I

Same state,
same failing step,
and the state it leaves is the state it started in,
as in C's cell,
with the same completing run after it.
This is the cell the blocking finding was about,
and it is why the undo reads the starting state rather than the failing step's number.

### c3-libnm-stand-in: the stand-in package for the two libraries

Two arms,
in one container,
with the design's own script unchanged:

- **the control**:
  `pacman --remove --nodeps --nodeps libnm lib32-libnm`,
  then `pacman --deptest libnm lib32-libnm` (both names unsatisfied),
  then `pacman --sync libnma-common`,
  which installs `libnm` back.
  `libnma-common` is the consumer because it depends on `libnm` by name exactly as `steam` and
  `proton-cachyos-slr` depend on `lib32-libnm`;
  Steam's own 48 dependencies are not what this question is about.
  This is the shape the session measured at 2026-11-30T15:24:20-05:00 with `jq` and `oniguruma`.
- **the design's arm**:
  the same removal,
  then `/root/iwd-alone/the-libnm-stand-in`,
  then the same `pacman --sync libnma-common`,
  which reinstalls `libnma-common` alone and installs nothing else;
  `pacman --query libnm` and `pacman --query lib32-libnm` both answer `libnm-stand-in 1.0-1`,
  `pacman --query --list libnm-stand-in` holds no file,
  `pacman --deptest libnm lib32-libnm` answers nothing,
  `pacman --sync --sysupgrade --print` names neither library nor the stand-in,
  and the plan for `steam` names neither library.

What it cannot show:
Steam starting without the library.
Nothing here runs Steam,
and the owner's words are "Yes Steam and the like haven't been tried,
but we can try
as soon as we do it."

## How to repeat a cell

`arm-c3.sh` does all of it,
on the host,
from this folder:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=1024 -p IOWeight=1 -p RuntimeMaxSec=1800 \
  -- sh arm-c3.sh switch-c-fails
```

Its words are `switch-c-fails-before`,
`switch-c-fails`,
`switch-i-fails-before`,
`switch-i-fails` and `libnm-stand-in`.
Each run starts a container of its own and removes it when it ends,
copies the design's own files from `../the-lists-run-in-a-container-2026-11-30/the-designs-files/`
and one cell from `../the-lists-run-in-a-container-2026-11-30/the-cells/`,
and writes the whole output of the run into that folder's `the-runs/`,
under `c3-<the cell>.txt`.

## What these runs do not show

- **iwd running.**
   The container has no radio,
  so no cell's ending rests on a wireless daemon starting;
  what they show is which daemon the next boot would start.
- **a boot.**
   None of these cells reboots the container.
  What a boot does with the state each cell leaves is the third draft's walk
  (`c1-*` and `c2-*`),
  whose output was not kept.
- **the mover's own steps.**
   No cell reaches them:
  the mover needs a running NetworkManager with one Wi-Fi connection,
  and a container has neither.
- **the second moment's own list.**
   No cell runs `the-second-moment`.
  What cell `c3-switch-i-fails` builds is its result,
  by hand.
- **the guard's reinstall under its own unit limits.**
   No cell starts `iwd-alone-way-back.service`;
  every reinstall the third draft ran,
  ran from a shell.

## Privacy

Nothing here holds an address of this machine's network,
a hardware address,
a network name,
a host name,
a key or an account.
The only addresses are the container's own and the documentation ranges,
and the passphrase and network name the cell writes are made-up values,
labelled so where they are written.
