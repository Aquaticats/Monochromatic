# The lists run in containers on 2026-11-30: what each cell was, what ran, and how each run ended

Status:
agent-written,
unapproved and non-final;
the owner declares completion.

This is the evidence for one part of `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md`:
"The states,
the lists and how each list ends".
It answers three findings of the second gate read of 2026-11-30
(`../gate-read-of-2026-11-30-a-second-pass-read.md`) with runs rather than with reading:
a command list that could not be run again after the way back had fired,
a hand undo that stopped iwd and then found no NetworkManager,
and a reinstall that an orphan clean-up could break,
plus the property behind all three:
**after any list this page gives,
started from any state the machine can be in and interrupted after any one of its commands,
is there a network,
or a state the page names from which a named list recovers?**

Every list the page gives was run,
and each interruption point of the switch's list was run,
in containers of this repository's base image with this machine's package versions,
a real service manager and the real package manager.

The fifth draft of the page adds three cells,
and they answer the fourth gate read of 2026-11-30's blocking finding and three of its fixes:
the way back's package transaction beside the stand-in package,
with the refused order kept as the control;
the copies kept fresh through a `pacman` hook,
a path unit and a refresh that prepares the way back's transaction at every refresh;
and the guard's first-boot record,
on a first boot that brings the link and on one that brings nothing.
Those are `the-cells/c4-*`,
their output is `the-runs/c4-*.txt`,
and `arm-c4.sh` repeats them.
The cells before them,
`c1-*` and `c2-*`,
are unchanged and carry the limits their own headings state.

The sixth draft of the page adds twelve cells,
and they answer the fifth gate read of 2026-11-30,
which is now this repository's `../gate-read-of-2026-11-30-a-fifth-read.md`:

- the switch's final text,
  run from the untouched machine (twice),
  from it with its passphrase step failing,
  from a machine iwd carries with its configuration step failing,
  and twice from the state the guard leaves,
  once with the fifth draft's own step 10 as the control and once with the corrected one:
  `c5-switch-untouched`,
  `c5-switch-a-fails`,
  `c5-switch-c-fails` and `c5-switch-guard-state`;
- the second moment's own list,
  whole,
  to its read-back,
  which answers 0 for the first time in a container,
  and a second run of it with the copy step made to refuse:
  `c5-second-moment`;
- the guard judging a boot with no route:
  `c5-way-back-judge`;
- the way back's package step over a database lock no process holds,
  over one a process named `pacman` holds,
  and with the copies folder missing under the name a killed refresh leaves:
  `c5-way-back-stale-lock`,
  `c5-way-back-live-lock` and `c5-way-back-gone-folder`;
- a refusal that outlives its run and reaches pacman's own output:
  `c5-refusal-reaches-the-owner`;
- the hand undo,
  twice,
  with a second network's file in iwd's folder:
  `c5-hand-undo`;
- the fifth draft's two renames with a kill between them,
  and the single rename that replaced them:
  `c5-copies-swap`.

Those are `the-cells/c5-*`,
their output is `the-runs/c5-*.txt`,
and `arm-c5.sh` repeats them.
The three `c4-*` cells were run again with this draft's texts,
so no kept log is of a draft the page no longer prints;
their files keep their names.

## Which files in this folder are which

- `the-designs-files/`:
  the design's own files,
  extracted from the page's fenced blocks by `the-fixtures/the-script-that-extracts-the-pages-files.sh`.
  They are byte for byte what the page prints,
  and every cell below ran these and no other copy.
- `the-cells/`:
  one script per cell,
  plus the helpers each cell sources:
  `state.sh` (the state in the table's own words),
  `check.sh` (has the switch reached a named point),
  `kill-at.sh` (run the switch and kill it the moment that point first holds),
  `wait-guard.sh` (wait for this boot's guard run and print its journal),
  `fingerprint.sh` (every unit,
  link,
  file and counter,
  sorted,
  for comparing two runs),
  `00-reset.sh` (back to the machine this design has not touched),
  `after-boot.sh` (what to print after a boot),
  `fixture-route.sh` (the stand-in device up or down inside a running container).
- `the-fixtures/`:
  everything that is a stand-in and is not the design:
  the wireless device and its carrier,
  the unit that installs them at every boot,
  the stand-in `nmcli` (the container has no Wi-Fi connection for the real one to read),
  and the drop-in that makes NetworkManager unable to start.
- `the-runs/`:
  the whole output of the five cells this folder's record names
  (`the-runs-kept-of-the-fourth-draft-2026-11-30.md`),
  one `.txt` per cell,
  under names this repository's ignore rules do not drop.
  The cells of the draft that first wrote this folder have no kept output:
  that draft said theirs was here,
  and it was not,
  and a `.log` name is dropped by `.gitignore:130`.
- `arm-c1.sh`,
  `arm-c2.sh`,
  `arm-c3.sh`,
  `arm-c4.sh`,
  `arm-c5.sh` and `lib.sh`:
  the host-side drivers,
  which is how the cells were run.
  `lib.sh` belongs to the fourth draft's runs and names a scratch folder that has expired;
  `arm-c3.sh`,
  `arm-c4.sh` and `arm-c5.sh` are self-contained and are the three to repeat from.
  Each `podman` call went through `systemd-run --user --scope --slice=agent-work.slice` with memory,
  CPU,
  task and I/O limits,
  and the container itself ran with `--cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10`.

## The container, and the four things in it that are fixtures

`podman run --detach --rm --user=0 --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10
--systemd=always --security-opt=label=disable --cap-add=NET_ADMIN --cap-add=SYS_ADMIN
--mount=type=bind,source=<a machine-id file>,destination=/etc/machine-id,readonly
--entrypoint=/usr/lib/systemd/systemd docker.io/cachyos/cachyos-v4:latest`

The packages are this machine's versions,
installed from the same repositories:
`iwd 3.12-2.1`,
`ell 0.83-1.1`,
`networkmanager 1.58.1-3`,
`wpa_supplicant 2:2.12-2.1`,
and,
for the second moment's first stage,
`plasma-nm 6.8.3-1.1`,
`networkmanager-qt 6.32.0-1.1`,
`networkmanager-openvpn 1.12.5-2.1`,
`networkmanager-vpn-plugin-openvpn 1.12.5-2.1`,
`libnma-gtk4 1.10.6-3.1`,
`libnma-common 1.10.6-3.1`,
and `modemmanager 1.24.2-2.1`,
which is what keeps `libmm-glib` and `mobile-broadband-provider-info` required on this machine.

Four things in it are fixtures,
and no claim rests on them:

- **The wireless device.**
  The container has no radio.
  A unit installs,
  at every boot and before any unit of the design,
  a dummy interface named `wlan0`,
  a `phy80211` marker for it (a tmpfs over `/sys/class/net`,
  because `/sys` cannot be written),
  a carrier from `/etc/iwd-alone-fixtures/carrier`,
  and a documentation-range default route on it when `/etc/iwd-alone-fixtures/route` says so.
  Its address is `192.0.2.10/24` and its gateway `192.0.2.1`,
  both from the documentation range.
  So "the link is up" in a cell means this fake carrier and this fake route,
  and "iwd brought the link" is never shown.
- **The stand-in `nmcli`.**
  The container has no NetworkManager connection to read,
  so the mover is given a script that prints a made-up network name and a made-up passphrase,
  in the shapes the real `nmcli` prints them.
  The passphrase holds a leading space and two backslashes on purpose.
  The shapes were read on this machine;
  the values are invented and labelled so where they are defined.
- **The container's own link.**
  Its interface is `eth0`,
  and a cell whose boot must be judged with no network at all takes it down
  (`/etc/iwd-alone-fixtures/ethernet`).
- **`/etc/resolv.conf`.**
  `podman` bind-mounts that file,
  so the switch's link step cannot replace it.
  The fixture unit unmounts it at every boot and writes a plain file with the nameservers that answered at
  that moment,
  and the same bytes at `/run/systemd/resolve/stub-resolv.conf`,
  which on this machine is what `systemd-resolved` writes and in the container has to be a fixture.
  One consequence is visible in a cell's output:
  `resolv.conf-is-link=no` after a boot,
  because the fixture put a plain file back.
  The switch's link step itself was exercised in every cell that ran the list (step 2 and step 11's test).

## The cells, and how each ended

Each heading names the cell and the state it starts in;
"ending" is the state it leaves,
in the letters of the design's table:
A the machine this design has not touched,
B the switch written and not yet rebooted,
C the first boot with iwd carrying the link,
D the first boot with iwd bringing nothing,
E the guard has fired and NetworkManager carries,
F the switch interrupted before its masks,
G the switch interrupted between its masks and its files,
H a way back interrupted after it began taking things away,
I the second moment done,
J that state on a boot with no link,
K NetworkManager cannot start,
L the guard's window is over,
M the copies and the packages both gone.

### c1-01: the switch's list, run twice from A

No run output is kept for this cell:
its script is `the-cells/c1-01-switch-twice.sh`,
and the owner's runs of 2026-11-30 kept none.

The first run ends in B,
exit 0.
The second run ends in B,
exit 0,
and the fingerprint of the two states (every unit's `is-enabled`,
every file and link under `/etc/systemd/system` and `/run/systemd/system`,
the two iwd files,
the guard's counter and marker) is identical:
`no difference`.
This cell is the first gate read's finding 1 as a run,
and it is why the list clears iwd's runtime mask as well as its persistent one.

### c1-02: the switch again after a way back has fired, from E

No run output is kept for this cell:
its script is `the-cells/c1-02-switch-after-way-back.sh`,
and the owner's runs of 2026-11-30 kept none.

The switch runs from A to B,
the guard then runs with no link and fires,
ending in E,
and the switch runs again from E:
exit 0,
ending in B.
The earlier revision's list stopped at this point with
`Failed to enable unit: Unit /etc/systemd/system/iwd.service is masked`,
which is the second gate read's finding 1.

### c1-03 to c1-09: the switch killed at each of its steps, then a boot

No run output is kept for these cells:
their scripts are `the-cells/c1-03-kill-after-the-guard-is-armed.sh` to `the-cells/c1-09-kill-after-the-configuration.sh`,
and the owner's runs of 2026-11-30 kept none.

Each cell resets to A,
runs the design's own switch,
kills it with `SIGKILL` the moment the named condition first holds (checked every fifth of a second),
prints the state it left,
and the arm then reboots the container's own systemd and waits for the guard.

- `c1-03`,
  the timer enabled:
  the kill landed one command later,
  inside step 6,
  with `NetworkManager.service` and its waiter masked and the dispatcher not.
  The boot had no daemon;
  the guard judged,
  found no route,
  and put NetworkManager back.
  Ending:
  **E**.
- `c1-04`,
  `NetworkManager.service` masked:
  the same,
  ending **E**.
- `c1-05`,
  all three NetworkManager units masked:
  the boot started iwd's unit with no configuration,
  which failed because the container has no radio,
  and the guard put NetworkManager back.
  iwd itself never runs in a container,
  as "What these runs do not show" says.
  Ending:
  **E**.
- `c1-06`,
  iwd enabled:
  the same,
  ending **E**.
- `c1-07`,
  the runtime mask of iwd in place:
  the same,
  ending **E**.
- `c1-08`,
  iwd's network file written:
  the list was in fact complete but for its read-back,
  and the boot had no carrier,
  so what ran is D to E.
  Ending:
  **E**.
- `c1-09`,
  `/etc/iwd/main.conf` written:
  the same,
  ending **E**.

No interruption of the switch's list ends with no daemon and no guard.

### c1-10: a step fails after the decisive mask, from A

No run output is kept for this cell:
its script is `the-cells/c1-10-failure-rolls-back.sh`,
and the owner's runs of 2026-11-30 kept none.

`/var/lib/iwd` is replaced by a regular file,
so the passphrase step fails at step 9.
The list's own undo runs:
NetworkManager's three units unmasked,
iwd's two units and the guard's timer disabled,
iwd's masks cleared,
exit 1.
Ending:
**A**,
except that `/etc/resolv.conf` is the resolver's stub link,
which is the file both daemons hand their servers to.
This cell is the first read's finding 4 (a list that carried on after a failure) as a run.

### c1-11: NetworkManager unmasked with iwd enabled, the state only an edit by hand makes

No run output is kept for this cell:
its script is `the-cells/c1-11-guard-both-enabled.sh`,
and the owner's runs of 2026-11-30 kept none.

The guard stops iwd,
disables its waiter,
and leaves NetworkManager carrying.
Ending:
**A**'s units,
with the guard's timer still enabled and nothing to judge.

### c1-12a and c1-12b: the switch complete, and a boot that brings the link

No run output is kept for these cells:
their scripts are `the-cells/c1-12a-guard-success-armed.sh`,
and the boot the second one describes is `after-boot.sh`.

The guard runs 28 s into the boot,
records the boot,
writes what IPv6 did,
says `iwd alone brought wlan0 its IPv4 default route`,
and changes nothing.
Ending:
**C**,
count 1.

### c1-13: the guard's window over, then the way back by hand

No run output is kept for this cell:
its script is `the-cells/c1-13-guard-window-closed.sh`,
and the owner's runs of 2026-11-30 kept none.

With the counter at five the guard judges nothing and says so,
and the machine stays in **L**.
`way-back --force` then does what the page tells the owner to run:
the packages are installed,
NetworkManager comes back,
iwd is masked,
the timer disabled.
Ending:
**E**.

### c1-14: a way back that was interrupted, from H

No run output is kept for this cell:
its script is `the-cells/c1-14-guard-progress-marker.sh`,
and the owner's runs of 2026-11-30 kept none.

A marker is left as a killed run leaves it,
and the guard finishes the way back at once,
in 2 s and without waiting a bound.
Ending:
**E**.

### c1-15: the hand undo, from C

No run output is kept for this cell:
its script is `the-cells/c1-15-hand-undo.sh`,
and the owner's runs of 2026-11-30 kept none.

The hand undo runs `way-back --force` and then removes the design's files:
exit 0,
ending in **E** with iwd's unit unmasked and disabled and the design's files gone.
A second run of the same list changes nothing to the machine and completes nothing that is left,
because the way back's script is gone and its first step says so.
The switch then runs again from that state and ends in B,
which is how iwd comes back.

### c1-16: NetworkManager cannot start, from C

No run output is kept for this cell:
its script is `the-cells/c1-16-nm-cannot-start.sh`,
and the owner's runs of 2026-11-30 kept none.

NetworkManager's own unit is left in `/usr/lib/systemd/system`,
a drop-in makes its `ExecStart` `/bin/false`,
and the daemon is stopped,
so the guard meets a daemon that cannot start.
After its 90 s poll it puts iwd back,
masks NetworkManager again,
and exits 4.
Ending:
**C**'s unit state with the count one higher,
so the next boot tries again.

### c1-17a and c1-17b: the switch complete, and a boot with no link

No run output is kept for these cells:
their scripts are `the-cells/c1-17a-switch-complete.sh`,
and the boot the second one describes is `after-boot.sh`.

The boot's guard runs 122 s in,
judges the link with the route absent (which is what the second gate
read's finding 4 says the earlier runs never showed),
and puts NetworkManager back.
Ending:
**E**.

### c1-18: the waiter no longer starts iwd

No run output is kept for this cell:
its script is `the-cells/c1-18-waiter-does-not-start-iwd.sh`,
and the owner's runs of 2026-11-30 kept none.

The design's waiter is started alone and iwd stays inactive;
the control is NetworkManager's own waiter,
which still requires its daemon and does start it
(`inactive` before,
`active` after).
So the command pattern is one that starts a daemon when the unit asks for it,
and the design's unit does not ask.

### c1-20: state F, built rather than caught, and the guard's answer

No run output is kept for this cell:
its script is `the-cells/c1-20-guard-in-the-state-before-the-masks.sh`,
and the owner's runs of 2026-11-30 kept none.

The window between the guard's arming (step 5) and the first mask (step 6) is a few milliseconds wide,
so a kill aimed at it landed after step 6 every time it was tried.
The state is what matters,
and the cell builds it:
the timer enabled and nothing else taken away.
The guard says `NetworkManager is not masked and iwd is not enabled, so no switch is waiting to be judged`,
and changes nothing.
Ending:
**F**,
from which the next boot comes up on NetworkManager.

### c2-00a and c2-01: the switch, a boot, and the second moment

No run output is kept for these cells:
their scripts are `the-cells/c2-00a-switch.sh` and `the-cells/c2-01-second-moment.sh`.

The container's cache is given this machine's condition first:
`libndp` 1.9-1.2 removed from it,
so the copy step must fetch the installed version.
The switch ends in B,
the boot ends in C,
and the second moment then copies,
removes in two stages,
and reads back.

The copy step names twelve packages in this container
(a larger set than this machine's eight,
for the reasons the page gives),
copies them into `/var/cache/iwd-alone-way-back` (12M,
at the versions installed now),
and the two stages then remove the six packages of stage one and the two of stage two:
the state after it is **I**.
The cell's own exit status was 1,
and that is worth saying rather than hiding:
the read-back that ends the second moment refused,
because this container's package database had already
been through several arms of these runs and the names the read-back asks `pacman` about were no longer the
ones it had recorded.
What the cell shows is the copy step and both removals;
the read-back's own clean pass is left to the machine,
and it is one `pacman --query` per name against `/root/iwd-alone/the-copies-installed`.

### c2-02: the offline reinstall, after every package the switch and an orphan clean-up can remove

No run output is kept for this cell:
its script is `the-cells/c2-02-offline-reinstall.sh`,
and the owner's runs of 2026-11-30 kept none.

The cell removes the packages the clean-up would take,
takes the container's own link down,
runs `way-back --packages-only`,
and then `way-back --force`.

The reinstall (`way-back --packages-only`) answered 3 on its first attempt and 0 on its second,
and the difference is the interesting part:
the first attempt met a stale `pacman` lock that an earlier arm of these runs had left
(`error: failed to init transaction (unable to lock database)`),
and the second,
after the lock was gone,
installed every file.
So the failure path changed nothing (iwd kept running,
NetworkManager stayed absent),
which is what the step is built to do,
and the success path installed twelve packages from the copies with the container's own link down.
This is the cell that shows the first gate read's finding 2 and the second's finding 3 as runs.

### c2-03: the control, one copy taken away

No run output is kept for this cell:
its script is `the-cells/c2-03-reinstall-control.sh`,
and the owner's runs of 2026-11-30 kept none.

The control's removals were refused because NetworkManager was no longer installed
(`:: removing networkmanager breaks dependency ...`),
so the state it needed was not the state it started from,
and its two `--packages-only` runs answered 0 by finding NetworkManager already installed.
The control therefore did not show what it was for.
It is not shown by `c2-10` either,
which runs the reinstall alone and takes no copy away:
the design page said twice on 2026-11-30's third draft that `c2-10` held the control,
and both sentences were withdrawn (the third gate read's finding 3).
No cell of the third draft's walk holds the missing-copy control.
The fifth draft's `c4-copies-kept-fresh` does,
through the refresh's dry run rather than by a hand-run arm:
a name taken out of the machine and out of the copies is refused in pacman's own words,
a name taken out of the copies while the machine still has it changes nothing,
and the folder is rebuilt afterwards.
The page claims only what that cell shows.

### c2-04: the copies cannot be had at the installed version

No run output is kept for this cell:
its script is `the-cells/c2-04-copies-cannot-be-had.sh`,
and the owner's runs of 2026-11-30 kept none.

The container's cache was made to lose the installed `libndp`,
the copies folder was emptied,
and the container's own link was taken down.
The second moment refused (`rc=1`) and NetworkManager was left where it was:
that is the refusal the copy step is for,
and it is the state the page says the second moment must never pass through.
The container's package set was degraded by the earlier arms of these runs at that point
(NetworkManager absent),
so the refusal is shown rather than the fuller "still installed and masked" state;
the check itself is four `pacman --query` calls and does not depend on that.

### c2-05a and c2-05b: the second moment, the clean-up, and a boot with no network at all

No run output is kept for these cells:
their scripts are `the-cells/c2-05a-second-moment-and-cleanup.sh`,
and the boot the second one describes is `after-boot.sh`.

`c2-05a` ran the second moment from a booted machine and then the orphan clean-up,
and `c2-05b` was the boot after it,
with the container's link down.
The second moment was refused (`rc=1`) by the same read-back as `c2-01`,
and by then the machine was no longer the state it needed,
so `c2-05b`'s guard found the wireless device's route already in place and reported success:
its ending was **C**'s unit state rather than **J** to **E**.
The cell that does show the guard reinstalling with no network is `c2-10`,
below;
what `c2-05b` shows is the boot,
the fixture and the guard's own run,
which is why it is kept.

### c2-06: the copy step's download, when the container has no network

No run output is kept for this cell:
its script is `the-cells/c2-06-the-download-when-the-container-has-no-network.sh`,
and the owner's runs of 2026-11-30 kept none.

This machine's cache holds `libndp` only at 1.9-1.1 while 1.9-1.2 is installed,
so the copy step fetches the installed version.
The cell ran that path and the container could not resolve any mirror
(`Resolving timed out after 10004 milliseconds`,
once per mirror),
so the step stopped with exit 1 and nothing was removed:
the copy step fails closed,
which is the property the second moment needs.
The successful side of the same path was shown by putting the file the mirror serves
(`libndp-1.9-1.2-x86_64_v4.pkg.tar.zst`,
20552 bytes,
fetched on this machine) into the container's cache,
which is what `c2-01` and `c2-10` did.

### c2-10: the offline reinstall alone, from the copies

No run output is kept for this cell:
its script is `the-cells/c2-10-offline-reinstall-alone.sh`,
and the owner's runs of 2026-11-30 kept none.

This is the cell the finding rests on,
and it is the one that ran clean:

- the copies held twelve packages,
  12M,
  at the versions installed now;
- stage one removed six packages and stage two removed two,
  both exit 0;
- `libndp`,
  `libnewt` and `libteam` were marked as this machine marks them
  (`pacman --query --info` says "Installed as a dependency for another package"),
  because an earlier reinstall in this container had left them explicit,
  and the orphan clean-up then removed exactly those three;
- the container's own link was taken down;
- `way-back --packages-only` installed `libndp` 1.9-1.2,
  `libnewt`,
  `libteam`,
  `wpa_supplicant` and `networkmanager` from the copies,
  exit 0 after 3 s,
  and `pacman --query` then answered for all of them;
- `way-back --force` then finished the way back,
  exit 0,
  ending in **E**.

So the offline reinstall works with no network after every package the switch and an orphan clean-up can
remove is gone,
which is what both gate reads said it did not do.

## What the record of the fourth draft adds

`the-runs-kept-of-the-fourth-draft-2026-11-30.md`,
beside this file,
is the record of the five runs made for the design page's fourth draft:
the switch's list from the state iwd carries and from the state after the second moment,
each run twice (the list the fourth draft replaces,
and the list it prints),
with a step made to fail and with the real `nmcli`,
and the stand-in package for `libnm` and `lib32-libnm`.
Their whole output is in `the-runs/`,
and `arm-c3.sh` repeats them.
What those five logs do not hold is the container's package set-up,
which went to the driver's terminal,
so they do not say which `iwd` and `ell` ran;
the three below do,
and the difference is the fourth gate read's minor 2.

## The three cells of the fifth draft

Each has its whole output in `the-runs/`,
its container's package set-up included,
and `arm-c4.sh` repeats it.

### c4-way-back-beside-the-stand-in: the way back's transaction beside the stand-in

Two arms in one container,
from the state the second moment leaves:
the copies on disk,
the stand-in installed,
NetworkManager's packages gone,
a package built in the cell that needs `lib32-libnm` by name,
and the container's own link down.

1. The control is `the-designs-files/way-back-before-this-round`,
   which is what the page printed before this round.
   It answers 3 with `error: failed to prepare transaction (could not satisfy dependencies)` and
   `:: removing libnm-stand-in breaks dependency 'lib32-libnm' required by lib32-consumer`,
   and NetworkManager is still absent afterwards.
2. The way back this round prints answers 0:
   the copies install with the stand-in still there,
   and the stand-in goes after them,
   when the two real libraries satisfy its two names.

### c4-copies-kept-fresh: the marker, the refresh and the dry run

Four arms in one container,
with the design's own hook,
path unit,
service,
marker writer and refresh script:

1. the four files installed,
   the path unit `active` and no marker;
2. a real transaction that upgrades `libnewt`,
   which is a member of the set:
   the hook writes `marked ...` and `touched libnewt`,
   the path unit starts the service,
   the refresh finds one name that is not what the copies hold,
   fetches it,
   replaces the folder and writes `ready ...: the way back's transaction is 19 packages,
   every one of them a file in /var/cache/iwd-alone-way-back`,
   and the marker is gone;
3. a name taken out of the machine and out of the copies:
   the first dry run refuses it in pacman's own words,
   the same refresh rebuilds the folder and answers `ready` again,
   and the refusal is kept in `/var/lib/iwd-alone/copies-refused`;
4. the same with the container's own link down:
   the fetch fails with `Could not resolve host`,
   nothing is replaced,
   the marker stays and the line says so.

### c4-first-boot-record: the guard's record on the first judged boot

Two arms,
from the state the switch's own boot leaves:

1. the first judged boot brings the link:
   the record is written and the second judged boot does not overwrite it;
2. the first judged boot brings nothing:
   the guard waits its bound,
   the record is written with `ipv4-default-route wlan0 has no IPv4 default route after 90 s`,
   and `iwd.service` is masked afterwards,
   so no later boot is judged.

## What the three cells do not show

- an upgrade of a name that only a mirror has published:
  a container's mirror cannot be made to publish one,
  so cell `c4-copies-kept-fresh` puts the record one version behind for one name,
  which is what a mirror that moved looks like to the refresh;
- NetworkManager starting from the copies,
  and Steam starting without the library:
  the container has no radio and no Steam;
- the refresh on a real boot,
  where it runs after the design's own waiter has reached `network-online.target`.

## What these runs do not show

- **iwd never runs.**
  The container has no radio,
  so no cell's ending rests on a wireless daemon starting.
  What the cells show is every list's own steps and every unit's own state.
- **a real boot's clock.**
  The container's boot does empty `/run` and does fire the guard's timer,
  which is what the interruption cells need,
  but `OnBootSec=30s` against a real initrd is not shown.
- **a real association,
  a real access point,
  a real passphrase,
  and this card's driver.**
  Nothing here shows them.
- **the gap between stopping iwd and NetworkManager claiming the radio.**
  In the container iwd cannot run,
  so the gap is not measured.
- **`pacman` as it runs on this machine.**
  Same version,
  and not the same hooks:
  this machine has 78 hook files
  (`ls /usr/share/libalpm/hooks | wc --lines` answers 77 and `ls /etc/pacman.d/hooks | wc --lines` answers 1)
  and a container of these cells prints seven hook lines.
  Four of the machine's can fire for this design's transactions and none of these cells shows them:
  `30-systemd-daemon-reload-system.hook` (`systemctl --system daemon-reload`),
  `dbus-reload.hook` (`systemctl try-reload-or-restart dbus.service`),
  `35-systemd-udev-reload.hook` (`udevadm control --reload`,
  `udevadm trigger -c change`,
  `udevadm settle`) and `apparmor.hook` (`aa-install --install` on every transaction on every package).
  What each asks of the system,
  and what the page says about `aa-install`,
  is in "What the commands ask of the system's service manager" in the page.
  `DisableSandboxNetwork` is in the container's own `pacman.conf`,
  because an unprivileged container cannot make the network namespace those hooks ask for.
- **a desktop notification.**
  A container of these cells has no logged-in session and no notification service,
  so the notification half of a refusal is shown by no cell;
  cell `c5-refusal-reaches-the-owner` shows the other half,
  in pacman's own output,
  and the notification is read from the script and from the CachyOS hook it copies.
- **iwd running.**
  In every cell that builds state C,
  `iwd.service` is enabled and inactive,
  because the container has no radio and the daemon exits,
  so the switch's step 8 takes its masking branch there and not the branch a machine with a running iwd takes.
  The page says so where the step is described.

## How to repeat a cell

1. Start a container as the command above says.
2. Install the packages named above with `pacman --sync`.
3. `systemctl enable NetworkManager.service NetworkManager-wait-online.service`.
4. Copy `the-designs-files/*` to `/root/iwd-alone/`,
   `the-fixtures/wireless-device` to
   `/usr/local/lib/iwd-alone-fixtures/` and `the-fixtures/stand-in-nmcli` to `/usr/local/bin/nmcli`,
   and make both executable.
5. Copy `the-fixtures/fixture-wireless-device.service` to `/etc/systemd/system/zz-fixture-wireless-device.service`
   and enable it.
6. Copy `the-cells/*.sh` to `/root/cells/`,
   and run one with `sh /root/cells/<the cell>.sh`.
7. A cell that needs a boot is run by `podman restart`,
   after writing the three fixture files.

The drivers `arm-c1.sh`,
`arm-c2.sh`,
`arm-c3.sh`,
`arm-c4.sh` and `arm-c5.sh` do all of that,
`arm-c4.sh` and `arm-c5.sh` on their own and the first three through `lib.sh`,
and their cell order is the order the cells were run in.
`arm-c5.sh` copies this folder's `the-cells/` as a folder,
which creates `/root/cells` itself:
a destination that exists would hold the folder inside it instead of its files.

## How a kept log was made readable

Each kept log is the cell's own standard output and standard error,
in order,
with nothing added but the five lines of header `arm-c4.sh` and `arm-c5.sh` write.
Two of them carried NUL bytes and terminal colour escapes from `pacman`'s output,
which made a reader's `grep` call them binary,
and left the escape sequences around every coloured line.
Those bytes were taken out and nothing else was touched,
with the script below and with the same three lines over each file:

```python
# the four .txt files under the-runs/ that held them, each with its own name
import re

name = "the-runs/c5-second-moment.txt"
raw = open(name, "rb").read()
text = raw.replace(b"\x00", b"")
text = re.sub(rb"\\x1b\\[[0-9;?]*[A-Za-z]", b"", text)
open(name, "wb").write(text)
```

All twenty logs are UTF-8 and hold no control byte now.

## Privacy

Nothing in this folder holds an address of this machine's network,
a hardware address,
a network name,
a host name,
a key or an account.
The only addresses are `127.0.0.1`,
`192.0.2.0/24` (documentation) and the public names of the package mirrors that `pacman` printed.
The network name and the passphrase the stand-in prints are made-up values,
labelled as made-up where they are defined,
and the design's own scripts print neither.
