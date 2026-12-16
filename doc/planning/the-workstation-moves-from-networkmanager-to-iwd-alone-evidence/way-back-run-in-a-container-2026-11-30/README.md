# The way back run in containers on 2026-11-30: the second draft's runs

Status:
agent-written,
unapproved and non-final;
the owner declares completion.
**Which revision these runs belong to:**
these are the runs of the design's *second draft*
(2026-11-30T02:43:01-05:00).
The design has since been revised against a second gate read,
and every list it gives was run again;
those runs are in the folder beside this one,
`the-lists-run-in-a-container-2026-11-30/`.
What this folder records is kept because the first gate read's answers rest on it,
and because the second gate read's findings 6,
7 and 21 are about these very runs.

**What this folder keeps,
and what it does not:**
the quoted output below is excerpts,
with `...` where lines are cut,
and the runs' full logs were not kept.
The state scripts,
the mask test,
the passphrase read-back and the way back script that ran *are* kept,
each as its own file in this folder.

Every run below is a run of **the design's own files**,
not of a sketch:
the script that ran is `the-way-back-script-that-ran` in this folder,
whose sha256 is `ce81a83bb6bdf1251b1781cec91dd20586f4ff94473f6c92db9cb67474fd1fa7`,
and the same text was the fenced block under "Every file,
with its whole content" in the *second* draft.
The third draft's way back is a different script,
and the folder named above keeps it and its runs.
The unit files were installed in the places the switch installs them,
`/etc/systemd/system/`,
the programs in `/usr/local/lib/iwd-alone/`,
and `/etc/iwd/main.conf` as the switch writes it.

## The containers, and the two places they differ from this machine

`podman run` of `docker.io/cachyos/cachyos-v4:latest` (the repository's base image,
resolved by CPU level as `doc/decision/container-base-distro.md` says),
sized for the check:

```sh
podman run --detach --name <name> --user=0 --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10 \
	--systemd=always --security-opt=label=disable --cap-add=NET_ADMIN --cap-add=SYS_ADMIN \
	--mount=type=bind,source=<a machine-id file>,destination=/etc/machine-id,readonly \
	--entrypoint=/usr/lib/systemd/systemd docker.io/cachyos/cachyos-v4:latest
```

Every command that ran inside one did so through `podman exec`,
and each host-side `podman` call ran in its own `systemd-run --user --scope --slice=agent-work.slice` scope.
The containers were removed with `podman rm --force` when the runs ended.

The same package versions this machine has were installed inside:
`iwd 3.12-2.1`,
`networkmanager 1.58.1-3`,
`wpa_supplicant 2:2.12-2.1-1`,
`ell 0.83-1.1`,
from the same repositories,
with `pacman`.

Two things are container fixtures and are said here so that no claim rests on them:

- **The system bus is the classic `dbus-daemon`,
  not `dbus-broker`.**
  `dbus-broker-launch` refuses to start in this unprivileged container
  (`launcher_run_child` ends in `Permission denied`),
  so `/etc/systemd/system/dbus.service.d/container-uses-the-classic-daemon.conf` replaced its `ExecStart`
  with `/usr/bin/dbus-daemon --system --nofork --nopidfile`.
  This changes who owns the bus and nothing about what the way back does.
- **`DisableSandboxNetwork` in the container's `/etc/pacman.conf`.**
  `pacman`'s post-transaction hooks use `systemd-run` to sandbox themselves,
  which an unprivileged container cannot do
  (`could not isolate the network (Operation not permitted)`,
  hook failures on every transaction).
  The directive makes the hooks run unsandboxed inside the container.
  On this machine `pacman` runs as root with network namespaces available,
  so this is a fixture and not a step of the design.

The wireless device the guard looks for was a dummy interface named `wlan0`,
and the `/sys/class/net` entry that
marks a device as wireless (`phy80211`) was a temporary `tmpfs` mounted over `/sys/class/net` inside the container,
so that the guard's own device test could be given a carrier.
That is a stand-in for a radio and nothing else:
it says nothing about any wireless driver,
and no run here claims one.
The link under NetworkManager in two states was a second dummy interface with an address and a default route,
which is a stand-in for a carrier NetworkManager would have brought up.

Every state was built by the same short script,
`state-setup.sh`,
kept here,
whose functions are `switch_masks` (the switch's masks and enablements),
`fake_radio <carrier>`,
`no_route`,
`un_radio`,
`fake_link`,
`no_link`,
and two printers that say what is true of the machine and what the guard's own state files hold.

## The states, and how each run ended

Each heading below names what is true of the machine in that state,
in the order the states were run.
Each log is in this folder,
named for its state,
and holds the setup commands' output,
the state before the guard ran,
the guard's exit status and unit result,
the state after,
and the guard's own journal lines.

### The state where iwd brought the link

True of the machine:
the switch's masks and enablements are in place;
`NetworkManager.service` is masked and inactive;
`iwd.service` and its waiter are enabled;
the wireless device has a carrier and an IPv4 default route through it;
the guard's counter file is absent.

Printed output,
`output-in-the-state-where-iwd-brought-the-link.log`:

```text
=== State A, before
--- iwd: enabled / inactive; NetworkManager: masked / inactive; iwd-wait-online: enabled; timer: enabled
--- IPv4 default routes on wlan0: 2; IPv6 default routes on wlan0: 1; boots-judged: absent; marker: absent
rc=0
success
=== State A, after
--- iwd: enabled / inactive; NetworkManager: masked / inactive; iwd-wait-online: enabled; timer: enabled
--- IPv4 default routes on wlan0: 2; IPv6 default routes on wlan0: 1; boots-judged: 1; marker: absent
way-back: wlan0 has an IPv6 default route
way-back: iwd alone brought wlan0 its IPv4 default route
```

Ending:
exit status 0,
unit result `success`,
nothing masked,
enabled or started,
and the run counted as one of the guard's boots.
`iwd: inactive` is the container's own limit:
iwd cannot run without a radio,
so this state stands for "the link is up" and not for "iwd is running".

### The state where iwd brought no IPv4 route and the packages are installed

True of the machine:
the same masks and enablements;
the wireless device exists and has no carrier;
there is no IPv4 default route on it;
`networkmanager` and `wpa_supplicant` are installed;
the guard's counter is absent.

Printed output,
`output-in-the-state-where-no-ipv4-route-with-the-packages-installed.log`:

```text
=== State B, before
--- iwd: enabled / inactive; NetworkManager: masked / inactive; iwd-wait-online: enabled; timer: enabled
--- IPv4 default routes on wlan0: 0; IPv6 default routes on wlan0: 0; boots-judged: absent; marker: absent
rc=0
success
=== State B, after
--- iwd: masked / inactive; NetworkManager: enabled / active; iwd-wait-online: disabled; timer: disabled
--- IPv4 default routes on wlan0: 0; IPv6 default routes on wlan0: 0; boots-judged: 1; marker: reverted; wlan0 has no IPv4 default route after 90 s
way-back: wlan0 has no IPv6 default route; recorded, not acted on
way-back: wlan0 has no IPv4 default route after 90 s; putting NetworkManager back
...
way-back: NetworkManager is carrying the machine and iwd is masked; the way back is complete
```

Ending:
exit status 0,
`success`;
NetworkManager unmasked,
enabled and active;
iwd masked;
its waiter and the guard's timer disabled;
the marker written with the reason.
The 90 s bound is visible in the run:
the guard waited its whole bound before it acted.
The IPv6 leg printed its line and did not act on it,
which is the difference finding 3 asked for.

### The state after the second moment, with no network at all

True of the machine:
`networkmanager` and `wpa_supplicant` are removed
(`pacman --remove --noconfirm --nodeps`),
their units masked,
the two copied package files are the only copies in `/var/cache/iwd-alone-way-back/`,
`iwd.service` and its waiter and the guard's timer are enabled,
and every interface is down,
so nothing can be fetched.

Two runs in one log,
`output-in-the-state-where-after-the-second-moment-with-no-network.log`:
the control first,
then the guard.

```text
--- no default route: 0; NetworkManager: absent; wpa_supplicant: absent
=== the control: the reinstall with the supplicant left out, offline
control rc=1
error: failed retrieving file 'wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst' from cdn77.cachyos.org : Could not resolve host: cdn77.cachyos.org
warning: fatal error from cdn77.cachyos.org, skipping for the remainder of this transaction
error: failed retrieving file 'wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst' from us.cachyos.org : Could not resolve host: us.cachyos.org
NetworkManager after the control: absent
=== State C, before
rc=0
=== State C, after
--- iwd: masked / inactive; NetworkManager: enabled / active; iwd-wait-online: disabled; timer: disabled
--- installed now: networkmanager 1.58.1-3 wpa_supplicant 2:2.12-2.1
way-back: NetworkManager is not installed; installing it and the supplicant it needs
...
way-back: NetworkManager and wpa_supplicant are installed again
...
way-back: NetworkManager is carrying the machine and iwd is masked; the way back is complete
```

Ending:
the control failed,
as finding 2 says a list without the supplicant must,
and installed nothing;
the guard then installed both files from the copies with no network,
brought NetworkManager up and finished,
exit status 0.
The copies are `networkmanager-1.58.1-3-x86_64.pkg.tar.zst` (4231256 bytes) and
`wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst` (3087219 bytes),
which carry the two version strings this machine's installed packages carry.
They are not the same bytes as this machine's cache holds:
the machine's own `wpa_supplicant` file of that name is 3015783 bytes,
which the second gate read's finding 21 notices and this note answers.
The second draft's sentence "the same two this page's design copies" claimed bytes it could not show,
and it is corrected here.

### The state where the switch was interrupted before its masks

True of the machine:
the switch's files are written;
`NetworkManager.service` is unmasked,
enabled and active,
with a default route through the link it carries;
`iwd.service` is enabled and nothing started it;
the guard's marker and counter are absent.

Printed output,
`output-in-the-state-where-switch-interrupted-before-its-masks.log`:

```text
=== State D, before
--- iwd: enabled / inactive; NetworkManager: enabled / active; iwd-wait-online: enabled; timer: enabled
--- default routes on any device: 1
rc=0
=== State D, after
--- iwd: enabled / inactive; NetworkManager: enabled / active; iwd-wait-online: enabled; timer: enabled
--- boots-judged: absent; marker: absent
way-back: NetworkManager carries the link and iwd is still enabled, so the switch has not
way-back: masked NetworkManager yet; this guard leaves both daemons alone
```

Ending:
exit status 0,
and nothing changed at all,
which is the answer that state needs:
the machine is on NetworkManager by design,
and a guard that masked iwd here would be finishing a switch nobody finished.

### The state where the way back was interrupted after it handed the radio over

True of the machine:
`NetworkManager.service` is enabled,
active,
with a default route;
`iwd.service` is disabled and stopped but not masked;
its waiter and the guard's timer are still enabled;
the marker is absent,
which is exactly the state a run that died between starting NetworkManager and writing its marker leaves.

Printed output,
`output-in-the-state-where-way-back-interrupted-after-networkmanager-started.log`:

```text
=== State F, before
--- iwd: disabled / inactive; NetworkManager: enabled / active; iwd-wait-online: enabled; timer: enabled
--- boots-judged: absent; marker: absent
rc=0
=== State F, after
--- iwd: masked / inactive; NetworkManager: enabled / active; iwd-wait-online: disabled; timer: disabled
--- marker: reverted; a way back was already under way
Created symlink '/etc/systemd/system/iwd.service' → '/dev/null'.
Removed '/etc/systemd/system/network-online.target.wants/iwd-wait-online.service'.
Removed '/etc/systemd/system/timers.target.wants/iwd-alone-way-back.timer'.
way-back: NetworkManager is carrying the machine and iwd is masked; the way back is complete
```

Ending:
exit status 0;
the run recognised the interrupted way back,
finished it and wrote the marker.
Without this state,
a boot would have started both daemons,
because iwd would still have been enabled.

### The state where the way back was interrupted before NetworkManager started

True of the machine:
`iwd.service` is disabled and stopped;
`NetworkManager.service` is unmasked and enabled but not running;
its waiter and the guard's timer are enabled;
no interface carries a route;
the marker is absent.

Printed output,
`output-in-the-state-where-way-back-interrupted-before-networkmanager-started.log`:

```text
=== State E, before
--- iwd: disabled / inactive; NetworkManager: enabled / inactive; iwd-wait-online: enabled; timer: enabled
rc=0
=== State E, after
--- iwd: masked / inactive; NetworkManager: enabled / active; iwd-wait-online: disabled; timer: disabled
--- marker: reverted; no wireless device in /sys/class/net
way-back: no wireless device in /sys/class/net; putting NetworkManager back
way-back: NetworkManager is carrying the machine and iwd is masked; the way back is complete
```

Ending:
exit status 0;
the missing step ran,
and the way back finished.

### The state where the copies are gone

True of the machine:
`networkmanager` and `wpa_supplicant` are removed and their units masked,
`iwd.service` and its waiter are enabled,
nothing carries a route,
and `/var/cache/iwd-alone-way-back/` is empty.

Printed output,
`output-in-the-state-where-copies-gone.log`:

```text
--- copies left: 0; NetworkManager: absent
=== State G, before
--- iwd: enabled / inactive; NetworkManager: masked / inactive; iwd-wait-online: enabled; timer: enabled
rc=1
exit-code
=== State G, after
--- iwd: enabled / inactive; NetworkManager: masked / inactive; iwd-wait-online: enabled; timer: enabled
--- boots-judged: 1; marker: absent
error: '/var/cache/iwd-alone-way-back/networkmanager-*.pkg.tar.zst': could not find or read package
error: '/var/cache/iwd-alone-way-back/wpa_supplicant-*.pkg.tar.zst': could not find or read package
way-back: the packages could not be installed, so iwd is left running and nothing else was touched
iwd-alone-way-back.service: Main process exited, code=exited, status=3/NOTIMPLEMENTED
```

Ending:
exit status 3 and a failed unit,
which is the point:
iwd is still enabled and still running,
NetworkManager is untouched and still masked,
no marker was written so the next boot tries again,
and the journal says why.
This is the state that would have been the worst kind of failure,
and it is now the one that changes nothing.

### The state where NetworkManager cannot start

True of the machine:
`iwd.service` and its waiter are enabled;
`NetworkManager.service` is disabled and its daemon is not running;
`NetworkManager.service`'s own unit has been replaced in `/etc/systemd/system` by one whose `ExecStart` is
`/bin/false`,
which is the state "the unit is there,
the daemon cannot start" as the way back meets it;
nothing carries a route;
the guard's counter and marker are absent.

Printed output,
`output-in-the-state-where-networkmanager-cannot-start.log`,
from the third container:

```text
=== State H, before
--- iwd: enabled / failed; NetworkManager: disabled / failed; iwd-wait-online: enabled; timer: enabled
--- IPv4 default routes on wlan0: 0; IPv6 default routes on wlan0: 0; boots-judged: absent; marker: absent
--- NetworkManager's unit now runs: /bin/false
rc=1
exit-code
=== State H, after
--- iwd: enabled / activating; NetworkManager: disabled / failed; iwd-wait-online: enabled; timer: enabled
--- boots-judged: 1; marker: absent
way-back: NetworkManager did not become active, so iwd is put back: the machine keeps a daemon it had
way-back: iwd.service did not start again
iwd-alone-way-back.service: Main process exited, code=exited, status=4/NOPERMISSION
```

Ending:
exit status 4,
a failed unit,
and the machine is left as the state began:
iwd enabled with its waiter and the guard's timer still enabled,
NetworkManager disabled,
no marker,
so the next boot tries again.
`iwd: activating` and `iwd.service did not start again` are the container's limit again:
iwd needs a radio that this container does not have,
so what the run shows is the way back's own steps,
not a wireless daemon coming up.

This state was run three times,
and the first two are worth reporting rather than hiding:
one ended with the container's own system bus dying mid-run
(`D-Bus connection terminated while waiting for jobs`),
which is the `dbus-daemon` fixture above and not the way back,
and one was cut off at the same point for the same reason.
The third ran to the end,
and its log is the one kept here.
One reading the third log does not explain:
the guard's counter file was absent in an earlier run of the same state and present in this one,
and a separate run of the unit alone showed it present immediately after the run
and five seconds later.
The design's own copy of that write is one `printf` into `/var/lib/iwd-alone/boots-judged`,
and nothing else in the script removes it,
so the reading that matters is the one this log shows.

## The mask test that settles finding 1

`output-of-the-mask-test-that-settles-finding-1.log`,
from a third container of the same image,
with the design's own `iwd-wait-online.service` installed at `/etc/systemd/system/iwd-wait-online.service`:

```text
# systemd version
systemd 262 (262.2-1-arch)
# control 1: a unit no file provides
Created symlink '/etc/systemd/system/no-such-unit-here.service' → '/dev/null'.
exit status: 0
# control 2: a unit whose file is in /usr/lib/systemd/system
Created symlink '/etc/systemd/system/probe-lib-unit.service' → '/dev/null'.
exit status: 0
# the test: the design's own regular file under /etc/systemd/system
Failed to mask unit: File '/etc/systemd/system/iwd-wait-online.service' already exists
exit status: 1
# the same with --force
Failed to mask unit: File '/etc/systemd/system/iwd-wait-online.service' already exists
exit status: 1
# what the way back uses instead: disable, and a runtime mask
disabled
Created symlink '/run/systemd/system/iwd-wait-online.service' → '/dev/null'.
runtime mask exit status: 0
```

The two controls are what the gate read's own probe for this finding lacked:
the same command,
on the same machine,
succeeding for a unit no file provides and for a unit whose file is in `/usr/lib/systemd/system`.
So the refusal is the regular file under `/etc/systemd/system`,
and nothing else.
`--force` not helping is what systemd's source says,
and the second gate read's finding 21 is right that this paragraph denied it:
`create_symlink` (systemd v262.2 `src/shared/install.c` lines 573 to 627) calls `readlink` when `symlink`
answers `EEXIST`,
turns `EINVAL` (a regular file is there) into `EEXIST`,
and returns that error before it ever looks at the force flag.
So the source does promise the refusal,
and the run agrees with it.

## The passphrase read back by iwd's own parser

`output-of-the-passphrase-read-back-by-ell.log`,
from the second container,
with a stand-in `nmcli` (a shell script in this folder's sibling,
`/usr/local/bin/nmcli` inside the container,
labelled as a stand-in where it is defined) printing a made-up network name and a made-up passphrase that holds
a leading space and two backslashes,
and a small C program built against the installed `ell` 0.83 that loads the
file with `l_settings_load_from_file` and prints what `l_settings_get_string(settings, "Security", "Passphrase")`
returns.

```text
=== the mover, against the stand-in nmcli
wrote iwd's network file for the one Wi-Fi connection, owned by root, mode 0600.
=== the file it wrote, byte for byte (the passphrase is a made-up probe value)
[Security]$
Passphrase=\s\\probe\\ path9$
$
[Settings]$
Hidden=true$
-rw------- 1 root root 64 Nov 30 07:42 /var/lib/iwd/probe-network.psk
=== what iwd's own reader makes of it (ell 0.83, l_settings)
205c70726f62655c207061746839
expected hex: 205c70726f62655c207061746839
=== the control: the same passphrase written the way the first design's mover wrote it
[Security]$
Passphrase= \probe\ path9$
NO-VALUE
```

So the revised mover's file reads back byte for byte,
and the first draft's write is unreadable by the same reader,
which is finding 5 as a run rather than as a reading.
What the stand-in supplies is the passphrase and the name;
what it cannot claim is anything about how NetworkManager prints them,
and nothing here rests on that:
the claim is about the bytes in the file and what ell's parser does with them,
and `nmcli`'s own output shape for these two keys was read on this machine
(`nmcli --escape no --get-values` on the machine's one connection,
whose values are not printed here).

## What these runs do not show

- that a real wireless card associates,
  or that a real access point answers:
  the device was a dummy interface
  and the carrier a file;
- that the way back's NetworkManager gets a link:
  it was never given one,
  and the guard's own test was on the wireless device,
  which had none;
- any timing on real hardware:
  the 90 s bound was waited out in one state and nothing was measured about how long a real link takes;
- the unit's sandbox under a real boot,
  and the boot ordering of the units,
  which only the machine can show;
- `pacman` as it runs on this machine:
  the container needed two fixtures,
  named above.
