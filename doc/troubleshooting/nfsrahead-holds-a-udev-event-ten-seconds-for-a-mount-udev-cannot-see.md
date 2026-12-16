# nfs-utils 3.2.1 `nfsrahead` stalls udev ten seconds per FUSE mount in another namespace, so `udevadm settle` waits

Status at 2026-11-28T23:07:49-05:00:
agent-written;
not reviewed or approved by the owner.
The ten-second hold is reproduced.
It does not account for all of the pacman hook's two-minute settle timeout that started this investigation;
the rest is unknown.
No workaround is applied on the host.

## Symptom

A `pacman -Syu` started at 2026-11-28T22:42:48-05:00.
Its transaction completed,
and `/var/log/pacman.log` then shows the udev reload hook hitting its settle timeout:

```text
[2026-11-28T22:43:21-0500] [ALPM] transaction completed
[2026-11-28T22:43:24-0500] [ALPM] running '35-systemd-udev-reload.hook'...
[2026-11-28T22:45:26-0500] [ALPM-SCRIPTLET] Timed out while waiting for udev queue to empty.
[2026-11-28T22:45:26-0500] [ALPM] running '35-systemd-update.hook'...
```

The hooks after it ran.
The owner then ran `sudo udevadm settle --timeout=10` at 2026-11-28T22:46:46-05:00,
which printed the same message and exited 1.
About fifteen seconds later `systemctl status systemd-udevd` listed two `(udev-worker)` processes
and one `/usr/bin/nfsrahead 0:94` in the unit's worker cgroup,
with the status text `Processing with 80 children at max`.

By 2026-11-28T22:49:52-05:00 `/run/udev/queue` was absent and no worker was running.
Three `udevadm settle --timeout=10` runs at 22:57:52,
22:58:12 and 22:58:32 (-05:00) each exited 0.

## Root cause

### The udev rule runs `nfsrahead` for every new backing device

nfs-utils installs `/usr/lib/udev/rules.d/99-nfs.rules` from [`tools/nfsrahead/99-nfs.rules.in:1`][rule]:

```udev
# /usr/lib/udev/rules.d/99-nfs.rules
SUBSYSTEM=="bdi", ACTION=="add", PROGRAM="/usr/bin/nfsrahead %k", ATTR{read_ahead_kb}="%c"
```

The rule matches every `bdi` (backing device) add event,
whatever filesystem created it,
and `PROGRAM` runs inside the udev event,
so the event is not finished until `nfsrahead` exits.
On this host the backing devices of FUSE mounts are named by an anonymous device number:
`/sys/class/bdi` held `0:78` (`fuse.gvfsd-fuse`),
`0:87` (`fuse.portal`) and `0:89` (`fuse.lxcfs`),
while ZFS and Btrfs ones are named `zfs-1` to `zfs-10` and `btrfs-7`.

### `nfsrahead` waits up to ten seconds for the mount to appear

In nfs-utils 3.2.1,
names that do not start with `0:` are rejected at once
([`tools/nfsrahead/main.c:134`][fastpath]):

```c
// tools/nfsrahead/main.c, nfs-utils-3-2-1, lines 128 to 135
	/*
	 * Fast-path rejection:
	 * NFS backing devices always use the anonymous block device major number (0).
	 * If the device number does not start with "0:", it is a physical block device
	 * and will never be an NFS mount. Exit immediately to prevent blocking udev.
	 */
	if (strncmp(device_number, "0:", 2) != 0)
		return -ENODEV;
```

A `0:N` name is looked up in `/proc/self/mountinfo`;
when it is not there,
the helper watches for mount changes until `MNT_NM_TIMEOUT` runs out
([line 21][timeout],
[line 153][wait]):

```c
// tools/nfsrahead/main.c, nfs-utils-3-2-1, line 21 and lines 152 to 168
#define MNT_NM_TIMEOUT 10000

	while (remaining_ms > 0) {
		int rc = mnt_monitor_wait(mn, remaining_ms);
		if (rc > 0) {
			ret = get_mountinfo(device_number, device_info, MOUNTINFO_PATH);
			if (ret == 0) {
				mnt_unref_monitor(mn);
				return 0;
			}
		} else {
			break;
		}

		clock_gettime(CLOCK_MONOTONIC, &now);
		long elapsed_ms = (now.tv_sec - start.tv_sec) * 1000 +
				  (now.tv_nsec - start.tv_nsec) / 1000000;
		remaining_ms = MNT_NM_TIMEOUT - elapsed_ms;
	}
```

The wait covers the moment between the backing device's creation and the mount's completion.
`nfsrahead` runs as a child of `systemd-udevd`,
so it reads the host's mount table.
A mount made inside another mount namespace never appears there,
so for such a mount the helper always waits the full ten seconds.

### Rootless podman containers make such mounts here

A rootless podman container on this host ran
`/usr/bin/fuse-overlayfs -o lowerdir=/home/user/.local/share/containers/storage/overlay/…`
as a child of the user's service manager,
in mount namespace `mnt:[4026533552]`,
while the host shell was in `mnt:[4026531832]`.
`podman info --format '{{.Store.GraphDriverName}} {{index .Store.GraphOptions "overlay.mount_program"}}'`
printed `overlay <no value>`,
so that output does not show whether containers use `fuse-overlayfs`;
the process list does.
A throwaway default container,
`podman run --rm --cpus 1 --memory 256m --pids-limit 64 --entrypoint true docker.io/library/ubuntu:24.04`,
lived 0.3 s,
yet udev finished its backing device's add event 10.05 s after the kernel sent it,
and a settle started right after it exited took 9.740 s.

During the pacman hook,
`podman events` shows a loop starting one container of
`localhost/monochromatic-lint-fuzz-run:sidecar-base-20261129` about every half minute:
starts at 22:43:43,
22:44:16,
22:44:48,
22:45:21,
22:45:54 and 22:46:29 (-05:00),
each removed about half a minute later.
Those containers were not checked themselves:
their image was gone by 2026-11-28T23:14-05:00,
so the default container stands in for them.
No container started between 22:51:00 and 22:54:36,
the window in which the queue was busy in 1 of 296 samples.

`udevadm settle` waits until the whole queue is empty,
so every such container start keeps any concurrent settle waiting for about ten seconds.

### What this does not explain

Container starts about half a minute apart,
each holding the queue for ten seconds,
leave gaps of about twenty seconds,
and settle returns as soon as the queue is empty.
They alone do not keep the queue busy for the two minutes from 22:43:24 to 22:45:26.
The hook had just run `udevadm trigger -c change` over every device
(`udevadm info --export-db` lists 1284 devices),
on a host whose load average was 38.98 on 30 threads at 22:49:11.
How long those change events took was not recorded.
`systemd-udevd` warns `Worker [PID] processing SEQNUM=N is taking a long time.`
once an event outlives a fraction of the worker timeout
([`src/udev/udev-manager.c:369`][warn]).
That timeout defaults to three minutes ([`src/udev/udev-worker.h:7`][worker-timeout]),
and `/etc/udev/udev.conf` does not change it;
the journal for 22:40 to 22:50 has no such warning.

The `nfsrahead 0:94` seen at about 22:47 does not line up with the container loop either:
the nearest start was at 22:46:29,
whose ten-second hold would have ended by 22:46:40.
What made `0:94` was not found;
it was gone by 22:49.

An earlier settle timeout on this machine,
whose events were also not identified,
is recorded in [`doc/handover/disk-zstd-level-three.md`](../handover/disk-zstd-level-three.md)
under "Diagnostics and limits".

### The status text is not a load signal

`Processing with 80 children at max` is the readiness message `systemd-udevd` sends once at startup
([`src/udev/udev-manager.c:287`][status]),
naming its configured worker ceiling.
It read the same at 22:49:52,
when no worker was running.

## Verification

Versions:
nfs-utils `3.2.1-1.1` (CachyOS build;
Arch's `PKGBUILD` for `3.2.1-1` builds the kernel.org release tarball with sha256
`a54163d8dd589fc87048c6029011bda101a580c27770a377558be2422a976afb` and lists no patches,
and that tarball's `tools/nfsrahead/main.c` is identical to the `nfs-utils-3-2-1` tag's),
systemd `262.2-1`,
kernel `7.3.5-2-cachyos`,
fuse-overlayfs `1.18` with FUSE `3.18.3`,
podman `6.2.1`.

### Harness

It needs no root,
unprivileged user namespaces (`kernel.unprivileged_userns_clone = 1`),
and a host with no other FUSE mount starting during the run:

```bash
# nfsrahead-hidden-mount-holds-udev.sh
set -u
dir="${HOME}/temp/agent/nfsrahead-hidden-mount-holds-udev-$(date +%Y-%m-%dT%H%M%S)"
mkdir --parents "${dir}"/{lower,host-upper,host-work,host-mnt,ns-upper,ns-work,ns-mnt}
cd -- "${dir}"
elapsed() { awk -v a="$1" -v b="${EPOCHREALTIME}" 'BEGIN { printf "%.3f", b - a }'; }

# Control: a FUSE mount the host mount table shows
fuse-overlayfs -o lowerdir=lower,upperdir=host-upper,workdir=host-work host-mnt
start=${EPOCHREALTIME}; udevadm settle --timeout=30
echo "visible mount: settle exit $? after $(elapsed "${start}") s"
fusermount3 -u host-mnt
sleep 12

# Arm: the same mount inside a private user and mount namespace
unshare --user --map-root-user --mount sh -c \
  'fuse-overlayfs -o lowerdir=lower,upperdir=ns-upper,workdir=ns-work ns-mnt && sleep 20; umount ns-mnt' &
sleep 1
ps -eo etimes,args | grep '[n]fsrahead'
start=${EPOCHREALTIME}; udevadm settle --timeout=30
echo "hidden mount: settle exit $? after $(elapsed "${start}") s"
wait
```

Run `udevadm monitor --kernel --udev --subsystem-match=bdi` beside it
to see when the kernel added each backing device and when udev finished it.

### Fast cases

- Host-visible `fuse-overlayfs` mount:
  kernel `add /devices/virtual/bdi/0:103` at monotonic 460209.271619,
  udev finished it at 460209.303386,
  and settle took 0.034 s.
- `nfsrahead -F 0:10` (a `securityfs` mount the host shows):
  exit 234 after 0.002 s,
  printing `not setting readahead for non supported fstype securityfs on device 0:10`.
- `nfsrahead -F zfs-1` and `nfsrahead -F btrfs-7`:
  exit 237 after at most 0.002 s,
  printing `skipping non-NFS device zfs-1`.

### Ten-second cases

- The same `fuse-overlayfs` mount inside `unshare --user --map-root-user --mount`:
  the host mount table had no line for it,
  `ps` showed `/usr/bin/nfsrahead 0:103`,
  kernel `add` at 460221.362783,
  udev finished it at 460231.393541,
  and a settle started about a second after the mount took 8.988 s.
- A default rootless podman container (the `podman run` command in "Rootless podman containers make such mounts here"):
  kernel `add /devices/virtual/bdi/0:95` at 460982.119665 and `remove` at 460982.420918,
  udev finished the add at 460992.170637,
  and the settle after it took 9.740 s.
- `nfsrahead -F 0:9999` (no such mount):
  exit 2 after 10.012 s,
  printing `unable to find device 0:9999`.

### Probe limits

A 180-second `udevadm monitor --kernel --property` capture from 22:57:52 recorded no event at all,
and a `/sys/class/bdi` poll over the same three minutes saw no new device;
the harness run afterwards showed the same monitor reporting `bdi` events,
so the quiet window was quiet,
not blind.
None of this ran during the pacman hook,
so the hook window's events are known only from the journal,
`pacman.log` and `podman events`.

## Candidate workarounds (none applied or tested)

The owner decides whether to apply any of these;
each changes the host's system configuration.

### Mask the nfs-utils rule

```bash
# mask-nfsrahead-udev-rule.sh
sudo ln --symbolic /dev/null /etc/udev/rules.d/99-nfs.rules
sudo udevadm control --reload
```

A file of the same name in `/etc/udev/rules.d` overrides the packaged one,
and a link to `/dev/null` disables it (`udev(7)`).
Tradeoff:
an NFS mount would keep the kernel's readahead instead of the value `nfsrahead` sets from `/etc/nfs.conf`.
On 2026-11-28 this host had no NFS mount,
no `nfs` line in `/etc/fstab`,
no NFS or RPC unit loaded,
and the `[nfsrahead]` values in `/etc/nfs.conf` commented out.

### Remove nfs-utils

`pacman -Qi nfs-utils` reports it explicitly installed,
required by nothing and optional for nothing.
Tradeoff:
no NFS client or server tools until it is reinstalled.
Whether the owner mounts NFS shares by hand is not known.

### Skip the pacman hook's trigger and settle

The Arch hook script skips both steps when a flag file exists
([`systemd-hook` lines 64 to 71][hook]):

```sh
# /usr/share/libalpm/scripts/systemd-hook, systemd 262.2-1, lines 64 to 71
  udev-reload)
    udevd_live
    /usr/bin/udevadm control --reload
    if [ ! -e /etc/systemd/do-not-udevadm-trigger-on-update ]; then
      /usr/bin/udevadm trigger -c change
      /usr/bin/udevadm settle
    fi
    ;;
```

Tradeoff:
changed rules reach existing devices only after a reboot or a manual `udevadm trigger`,
and other `udevadm settle` callers still wait on the ten-second holds.

### Do nothing

The hook's timeout does not stop the transaction or the hooks after it.
A settle that times out while a container starts can simply be run again.

## What was applied on 2026-11-29

The owner,
asked which of the candidate workarounds to take,
answered:
"What would we lose if you remove and blocklist nfs-utils?
If nothing now,
do it and mask the rule as an additional precaution."
Nothing on the machine used the package,
so between 06:13:04 and 06:13:34 on 2026-11-29 another session removed `nfs-utils`,
added `IgnorePkg = nfs-utils` to `/etc/pacman.conf`,
and linked `/etc/udev/rules.d/99-nfs.rules` to `/dev/null`,
then reloaded udev's rules.
What was read first,
what the ignore list does and does not do,
and what was left installed are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
What `IgnorePkg` does and does not stop,
with a harness that measures every operation a listed package can arrive through,
is in
[pacman-ignorepkg-ignores-upgrades-only-and-is-no-blocklist.md](pacman-ignorepkg-ignores-upgrades-only-and-is-no-blocklist.md).
The hold itself was not measured again after the change.

## What does not work

- Reading the status text `Processing with 80 children at max` as udev being saturated:
  it is the startup message,
  as "The status text is not a load signal" shows.
- Blaming `nfsrahead` for ZFS or Btrfs mounts:
  their backing devices are named `zfs-N` and `btrfs-N`,
  which the fast path rejects in 0.002 s or less.
- Blaming the `modprobe zfs` failure logged at 22:43:26 for the timeout:
  `modprobe` fails at once,
  and that failure has its own cause,
  recorded in [`kernel-upgrade-without-reboot-removes-running-kernel-modules.md`][kernel-doc].
- `udevadm control --ping` without root:
  `Failed to connect to udev via varlink: Permission denied`.
- Timing with `/usr/bin/time` or `bc`:
  neither is installed;
  bash's `EPOCHREALTIME` works.

## Upstream filing decision

Nothing filed and no draft kept;
the audit is incomplete.
`.out-of-scope/` has no nfs-utils,
udev or systemd entry (checked 2026-11-28).

1.  Is it upstream's fault?
    Partly.
    The rule runs a blocking ten-second wait inside the udev event for every anonymous-device mount,
    including mounts the helper can never see from udev's namespace,
    and upstream's own comment at `main.c:132` says the fast path exists "to prevent blocking udev".
2.  Can upstream fix it?
    Not ruled out;
    no fix was designed.
3.  Is the use case supported?
    Not evaluated.
4.  Would the project welcome the contribution?
    Not evaluated:
    nfs-utils takes patches on the linux-nfs mailing list,
    and its contribution notes were not read.
5.  Will they likely fix it?
    Not evaluated:
    on 2026-11-28 `https://lore.kernel.org/linux-nfs/?q=nfsrahead&x=A` answered `403 Forbidden` to `curl`,
    and the `search-fetch` MCP server's `web_fetch` got only its Anubis challenge page,
    so no duplicate search ran.
6.  Is there a prototype?
    No.

## Link verification

On 2026-11-28 `agent-browser` could not confirm any link in this file:
`git.linux-nfs.org` and `gitlab.archlinux.org` served a challenge page titled `Oh noes!`,
and GitHub served `Unicorn! · GitHub` on both tries.
The quoted text was checked by other routes:
`curl` of the `nfs-utils-3-2-1` tag's `main.c` matched the release tarball byte for byte,
`gh api` returned the systemd lines at the `v262` tag's commit,
and `curl` of Arch's raw `systemd-hook` at tag `262.2-1` matched the installed file.

[rule]: https://git.linux-nfs.org/?p=steved/nfs-utils.git;a=blob;f=tools/nfsrahead/99-nfs.rules.in;hb=nfs-utils-3-2-1#l1
[fastpath]: https://git.linux-nfs.org/?p=steved/nfs-utils.git;a=blob;f=tools/nfsrahead/main.c;hb=nfs-utils-3-2-1#l134
[timeout]: https://git.linux-nfs.org/?p=steved/nfs-utils.git;a=blob;f=tools/nfsrahead/main.c;hb=nfs-utils-3-2-1#l21
[wait]: https://git.linux-nfs.org/?p=steved/nfs-utils.git;a=blob;f=tools/nfsrahead/main.c;hb=nfs-utils-3-2-1#l153
[status]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/udev/udev-manager.c#L287-L288
[warn]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/udev/udev-manager.c#L365-L371
[worker-timeout]: https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/udev/udev-worker.h#L7
[kernel-doc]: kernel-upgrade-without-reboot-removes-running-kernel-modules.md
[hook]: https://gitlab.archlinux.org/archlinux/packaging/packages/systemd/-/blob/262.2-1/systemd-hook#L64-71
