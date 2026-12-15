# How a user unit starts once a drive is mounted after login, measured 2026-12-15

This file records one unapproved,
non-final measurement report written by a Pi run on the project's writer,
and nobody has checked it.
It measures how a unit of an unprivileged user manager can start when a filesystem is mounted at a path after that manager started,
in rootless Podman containers whose user manager was its own.
It changes nothing on the workstation or in the repository,
and it cites no owner acceptance.
The measurements ran on 2026-12-15 from 2026-12-15T20:47:28+00:00 to 2026-12-15T20:57:13+00:00 inside containers whose systemd was `systemd 262 (262.2-1-arch)`,
the version the workstation's user manager reports.

Correction by the coordinating session,
whose brief gave this round a wrong premise:
the workstation's drive is not unlocked by hand.
`mount-860.service`,
a system unit,
unlocks and mounts it some seconds after the account's user manager starts,
so the measured case,
a mount that appears after the manager,
is what happens at every boot.

## What the workstation reads

The workstation was read only,
with no unit or manager change.

```sh
# read-only host commands
systemctl --user --version
findmnt --noheadings --output SOURCE,FSTYPE,OPTIONS /mnt/encrypted
systemctl --user --no-ask-password show mnt-encrypted.mount --property=LoadState,ActiveState,SubState
```

```text
# terminal output on the workstation
systemd 262 (262.2-1-arch)
/dev/mapper/crypt_sda btrfs rw,noatime,compress=zstd:3,ssd,discard=async,space_cache=v2,user_subvol_rm_allowed,subvolid=5,subvol=/
LoadState=loaded
ActiveState=active
SubState=mounted
```

The `findmnt` output holds no identifier of the 8-4-4-4-12 shape.
A further read-only `systemctl --user --no-ask-password show mnt-encrypted.mount` answered `FragmentPath=`,
`SourcePath=/proc/self/mountinfo`,
`Where=/mnt/encrypted`,
`What=/dev/mapper/crypt_sda` and `Type=btrfs`,
so the workstation's user manager already holds a mount unit synthesised from the kernel mount table,
not from a unit file.

## Container method

Every arm ran in its own rootless Podman container whose system manager and user manager were the container's own.
The container used the recipe of `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`,
with the caps the brief required and two additions the container needed.

```sh
# host: one container per arm; --cap-add=SYS_ADMIN was added for mount --bind
podman run --rm --detach --name probe-<arm> \
  --cpus=2 --memory=2g --pids-limit=1024 --blkio-weight=10 \
  --network=none --security-opt label=disable --cap-add=SYS_ADMIN \
  --systemd=always --stop-signal SIGRTMIN+3 \
  docker.io/cachyos/cachyos-v4:latest /usr/lib/systemd/systemd
```

The udev arm used `--privileged` instead of `--cap-add=SYS_ADMIN` because the default container has `/sys` mounted read-only and `systemd-udevd.service` has `ConditionPathIsReadWrite=/sys`;
its status there was `inactive (dead)`.
The automount arm added `--device /dev/autofs` because the image has no `/dev/autofs`.
All containers were stopped and removed with `podman stop --time 5` and `podman rm --force`,
and `--rm` was set on each.

Inside each container a user `probeuser` (uid 1000) was added by appending to `/etc/passwd`,
`/etc/group` and `/etc/shadow`,
and its user manager ran as the container system manager's `user@1000.service`,
started with `loginctl enable-linger probeuser` and `systemctl start user@1000.service`.
Launching `/usr/lib/systemd/systemd --user` directly as uid 1000 failed in the rootless container with `Failed to create /user.slice/user-1000.slice/session-1.scope/init.scope control group: Permission denied`;
the `user@1000.service` route succeeded.
Every user-manager command ran as:

```sh
# inside container; every systemctl call carried --no-ask-password
runuser -u probeuser -- env HOME=<home of the test account> XDG_RUNTIME_DIR=/run/user/1000 \
  DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
  systemctl --user --no-ask-password <verb> <unit>
```

The mount shape matched the workstation:
`/mnt/encrypted` existed as an empty directory before login,
a tmpfs at `/srv/stage` held `pcloud/data.db`,
and the container's root mounted it over the mountpoint only after the user manager was running.

```sh
# inside container; prefix timestamps were printed around the mount
mkdir --parents /srv/stage /mnt/encrypted
mount -t tmpfs tmpfs /srv/stage
mkdir --parents /srv/stage/pcloud
printf 'pcloud state file\n' > /srv/stage/pcloud/data.db
echo "mount starting at $(date +%s.%N)"
mount --bind /srv/stage /mnt/encrypted
echo "mount returned at $(date +%s.%N)"
umount /mnt/encrypted
```

The service was a stand-in that wrote its argument and its own clock to `<home of the test account>/starts.log` and slept 600 s:

```sh
# <home of the test account>/record-start.sh
#!/bin/sh
echo "$(date +%s.%N) ${1:-default}" >> <home of the test account>/starts.log
sleep 600
```

Installing without a reload was tested with `systemctl --user --no-ask-password enable --no-reload ...`.
A positive control in its own container proved the journal filter can see a reload:
plain `systemctl --user --no-ask-password enable --now control.service` printed the same symlink and logged these three lines,
while a following `enable --no-reload --now control2.service` logged no new reload lines.

```text
# journal of the reload-control container, _UID=1000, --no-hostname
Dec 15 20:57:13 systemd[110]: Reload requested from client PID 137 ('systemctl')...
Dec 15 20:57:13 systemd[110]: Reloading...
Dec 15 20:57:13 systemd[110]: Reloading finished in 38 ms.
```

No measurement arm logged a reload line.

## Path units

The three path declarations were measured in separate containers with the same unit shape,
changing only the `[Path]` line:
`PathExists=/mnt/encrypted/pcloud/data.db`,
`PathChanged=/mnt/encrypted/pcloud/data.db` and `DirectoryNotEmpty=/mnt/encrypted/pcloud`.
The path unit was enabled before the user manager started,
with a symlink in `paths.target.wants`,
so it was loaded at login while the mount was absent.

```ini
# <home of the test account>/.config/systemd/user/pwatch.path
[Unit]
Description=Watch for pCloud data file
[Path]
PathExists=/mnt/encrypted/pcloud/data.db
[Install]
WantedBy=paths.target
```

```ini
# <home of the test account>/.config/systemd/user/pwatch.service
[Unit]
Description=Stand-in pCloud service for path exists
[Service]
Type=simple
ExecStart=<home of the test account>/record-start.sh pwatch
```

```sh
# inside container: inspect login state, mount, then inspect again
systemctl --user --no-ask-password status pwatch.path --no-pager
systemctl --user --no-ask-password status pwatch.service --no-pager
cat <home of the test account>/starts.log
mount --bind /srv/stage /mnt/encrypted
sleep 3
systemctl --user --no-ask-password status pwatch.path --no-pager
systemctl --user --no-ask-password status pwatch.service --no-pager
cat <home of the test account>/starts.log
```

```text
# at login with the mount absent, PathExists arm
* pwatch.path - Watch for pCloud data file
     Loaded: loaded (<home of the test account>/.config/systemd/user/pwatch.path; enabled; preset: enabled)
     Active: active (waiting) since Tue 2026-12-15 20:47:28 UTC; 183ms ago
   Triggers: * pwatch.service
* pwatch.service - Stand-in pCloud service for path exists
     Loaded: loaded (<home of the test account>/.config/systemd/user/pwatch.service; static)
     Active: inactive (dead)
TriggeredBy: * pwatch.path
LoadState=loaded
ActiveState=inactive
SubState=dead
Result=success
no starts.log
```

```text
# after mount returned at 1797367650.812357487, PathExists arm
mount returned at 1797367650.812357487
Active: active (waiting) since Tue 2026-12-15 20:47:28 UTC; 5s ago
Active: inactive (dead)
LoadState=loaded
ActiveState=inactive
SubState=dead
ActiveEnterTimestamp=
Result=success
no starts.log
```

The `PathChanged` arm wrote and closed `/mnt/encrypted/pcloud/data.db` after the mount;
the path unit stayed `ActiveState=active`,
`SubState=waiting` and no start appeared.
The `DirectoryNotEmpty` arm created `/mnt/encrypted/pcloud/created-after-mount` after the mount;
the path unit stayed `ActiveState=active`,
`SubState=waiting` and no start appeared.
In both arms the path unit's `After=` gained `mnt-encrypted.mount` once the mount existed,
but the service stayed `inactive (dead)`.

The positive controls installed a fresh path unit after the mount existed:

```sh
# inside container with the mount already present
systemctl --user --no-ask-password enable --no-reload --now pwatch2.path
# PathExists: pwatch2.service started immediately, starts.log line 1797367654.021760825 pwatch2
# DirectoryNotEmpty: dnotempty2.service started immediately, starts.log line 1797367707.144073846 dnotempty2
# PathChanged: pchanged2.path waited; after writing data.db, pchanged2.service started, starts.log 1797367693.502460682 pchanged2
```

Each control printed `enable_rc=0`,
`Created symlink .../paths.target.wants/...`,
the usual `Warning: The unit file ... changed on disk` line,
and no reload lines in the journal.

When the mount appears after login,
the service does not start for any of the three path declarations,
and no delay is recorded because no start occurs.
The path unit remains `active (waiting)`.
At login with the mount absent,
the path unit is `active (waiting)`,
the service is `inactive (dead)` with `LoadState=loaded` and `Result=success`,
and `systemctl --user status` shows those states without a failure.
If the service is running from a path unit whose watch was established when the mount was already present,
unmounting the mount leaves both the path unit and service `active (running)`;
the path unit has no `BindsTo=` on the mount.
Installing needs no reload:
`enable --no-reload --now` created the symlink,
returned 0,
and the first load read the file;
the journal held no reload lines,
with the reload-control container showing the lines a real reload writes.
What it stores is only the two unit files and the enablement symlink;
what it gives up is detection of a mount over a directory that existed before the mount.
`src/core/path.c:38-145` installs an inotify watch on the path or its missing parent,
and `src/core/path.c:577-630` enters waiting after that watch;
nothing in the source re-arms the watch when a new filesystem appears over the directory,
which matches the measurement:
the watch stayed on the old directory inode.
`PathExistsGlob=` and `PathModified=` use the same `path_spec_watch` in `src/core/path.c:39-45` and were not separately run.

## The user manager's mount unit and service dependencies

The mount unit was never written to the user unit directory;
the user manager synthesised it from `/proc/self/mountinfo`,
as `systemd.mount(5)` describes.
`systemctl --user show mnt-encrypted.mount` in the container answered `LoadState=loaded`,
`ActiveState=active`,
`SubState=mounted`,
`SourcePath=/proc/self/mountinfo`,
`What=tmpfs`,
`Where=/mnt/encrypted` after the mount,
and `Unit mnt-encrypted.mount could not be found.` before it.

The primary unit text added `WantedBy=mnt-encrypted.mount`,
with `After=` and,
in the stop-on-unmount variant,
`BindsTo=`.
The combined variant also added `default.target` to `WantedBy=`.
It was measured in four variants:
`WantedBy=mnt-encrypted.mount` with `After=`;
that plus `BindsTo=`;
`BindsTo=` and `After=` with only `WantedBy=default.target`;
and `WantedBy=default.target mnt-encrypted.mount` with `BindsTo=` and `After=`.

```ini
# <home of the test account>/.config/systemd/user/pcloud.service, combined variant
[Unit]
Description=Stand-in pCloud service wanted by default target and mount unit
After=mnt-encrypted.mount
BindsTo=mnt-encrypted.mount
[Service]
Type=simple
ExecStart=<home of the test account>/record-start.sh mount-both
[Install]
WantedBy=default.target mnt-encrypted.mount
```

```sh
# inside container: install at runtime, then let the mount appear
systemctl --user --no-ask-password enable --no-reload pcloud.service
systemctl --user --no-ask-password status pcloud.service --no-pager
mount --bind /srv/stage /mnt/encrypted
sleep 3
systemctl --user --no-ask-password status pcloud.service --no-pager
systemctl --user --no-ask-password show mnt-encrypted.mount \
  --property=LoadState,ActiveState,SubState,SourcePath
cat <home of the test account>/starts.log
umount /mnt/encrypted
sleep 2
systemctl --user --no-ask-password status pcloud.service --no-pager
```

```text
# runtime install with WantedBy=mnt-encrypted.mount, BindsTo= and After=, mount absent
Created symlink '<home of the test account>/.config/systemd/user/mnt-encrypted.mount.wants/pcloud.service' -> '<home of the test account>/.config/systemd/user/pcloud.service'.
Unit <home of the test account>/.config/systemd/user/pcloud.service is added as a dependency to a non-existent unit mnt-encrypted.mount.
enable_rc=0
LoadState=loaded
ActiveState=inactive
SubState=dead
Result=success
no starts.log
```

```text
# after mount returned at 1797367963.207330116
Started Stand-in pCloud service runtime-installed for mount unit.
BindsTo=mnt-encrypted.mount
After=-.mount basic.target app.slice mnt-encrypted.mount
LoadState=loaded
ActiveState=active
SubState=running
Result=success
LoadState=loaded
ActiveState=active
SubState=mounted
SourcePath=/proc/self/mountinfo
1797367963.226274790 mount-runtime

# after unmount returned at 1797367966.322869492
Stopping Stand-in pCloud service runtime-installed for mount unit...
Stopped Stand-in pCloud service runtime-installed for mount unit.
LoadState=loaded
ActiveState=inactive
SubState=dead
Result=success
LoadState=not-found
```

In the pre-enabled `WantedBy=mnt-encrypted.mount` arm without `BindsTo=`,
at login with the mount absent the service was `inactive (dead)`,
`LoadState=loaded`,
`Result=success`,
and `mnt-encrypted.mount` printed `Unit mnt-encrypted.mount could not be found.`.
After the mount returned at `1797367729.857373287`,
the service started at `1797367729.878326923` and `mnt-encrypted.mount` was `active (mounted)` with `SourcePath=/proc/self/mountinfo`;
unmounting left the service `active (running)` while the mount unit became `inactive (dead)`.
Adding `BindsTo=` changed the unmount result to `Stopping`,
`Stopped`,
`ActiveState=inactive`,
`SubState=dead`;
the start occurred at `1797367738.079716123` after the mount returned at `1797367738.049655921`.

The `BindsTo=` and `After=` variant enabled only at `default.target`,
with the mount absent at login,
showed the service `Active: inactive (dead)`,
`LoadState=loaded`,
`SubState=dead`,
`Result=success`;
`systemctl --user is-failed pcloud.service` answered `inactive`,
`systemctl --user list-jobs` answered `No jobs running.`,
and `status mnt-encrypted.mount` answered `Unit mnt-encrypted.mount could not be found.`.
No start log appeared.
When the mount returned at `1797367746.193839504`,
the service stayed `inactive (dead)` and no start log appeared;
the mount unit became `active (mounted)` with an empty `SourcePath=`.
This variant does not start a service when the mount appears.

The combined variant with `WantedBy=default.target mnt-encrypted.mount`,
`BindsTo=` and `After=` at login with the mount absent showed `Wants=pcloud.service` on `default.target`,
`mnt-encrypted.mount not-found inactive dead`,
and `pcloud.service loaded inactive dead`;
no start log appeared.
When the mount returned at `1797368121.613252430`,
the service started at `1797368121.629983290` and was `active (running)`;
unmounting stopped it with `Stopping`,
`Stopped`,
`ActiveState=inactive`,
`SubState=dead`.
With the mount present before the same manager started,
the combined variant started at login,
with a start log at `1797368128.556886374` after the pre-login mount returned at `1797368128.396715426`;
unmounting stopped it.
In contrast,
the `WantedBy=mnt-encrypted.mount` only variant with the mount present before manager start left `mnt-encrypted.mount` active and `pcloud.service` `inactive (dead)` with no start log:
a mount already active at manager startup did not trigger the mount unit's `Wants=`.

The timing comparison was three interleaved rounds in one container,
alternating a manual `systemctl --user start manual.service` control with a mount-triggered start of a `WantedBy=mnt-encrypted.mount` service.
From command invocation to the stand-in's clock,
the mount-trigger arm measured `21.279`,
`22.663` and `22.690` ms,
and the manual-start control measured `37.783`,
`32.974` and `34.878` ms;
the mount-trigger start is `0.56` to `0.69` of the control arm's interval across those rounds.
Those absolute times are context only;
the ratio is the comparison.
In the separate single-run arms,
service starts after the mount command returned were `20.954` ms,
`30.060` ms,
`18.945` ms and `16.731` ms,
with the mount command itself taking 2.4 to 2.6 ms;
those are single-run context,
not a distribution.

When the mount appears after login,
the service starts for `WantedBy=mnt-encrypted.mount` with or without `BindsTo=`,
and for the combined variant;
it does not start for `BindsTo=` and `After=` alone.
At login with the mount absent,
the service stays untouched at `inactive (dead)` with `LoadState=loaded` and `Result=success`;
`status` shows `Active: inactive (dead)`,
and the mount unit prints `Unit mnt-encrypted.mount could not be found.`.
`BindsTo=` alone also leaves `is-failed` at `inactive` and no jobs;
it does not fail or wait.
When the service is running and the mount is unmounted,
`WantedBy=mnt-encrypted.mount` without `BindsTo=` leaves it `active (running)`,
while `BindsTo=` stops it to `inactive (dead)` and the mount unit leaves `LoadState=loaded` then becomes `not-found`.
In the interleaved three rounds,
each remount recreated the mount unit and started the service again.

Installing needs no reload:
`systemctl --user --no-ask-password enable --no-reload pcloud.service` returned 0,
created the `mnt-encrypted.mount.wants` symlink,
printed `Warning: The unit file, source configuration file or drop-ins of pcloud.service changed on disk. Run 'systemctl --user daemon-reload' to reload units.`,
and left no reload lines;
the manager read the new service on first load and read the new `.wants` symlink when the mount unit first loaded.
`src/core/load-dropin.c:115-117` loads `.wants` symlinks when a unit loads,
`src/core/mount.c:1930-1967` and `src/core/mount.c:2195-2272` create and activate the synthetic mount unit from `/proc/self/mountinfo`,
and `src/core/unit.c:2805-2813` retroactively starts dependencies of a unit whose state changes without a job,
which is the route that starts the service.
What it stores is the service unit and one or two enablement symlinks,
with pCloud state still under `/mnt/encrypted/pcloud`;
it gives up automatic start when the mount is already present at login for the `WantedBy=mnt-encrypted.mount` only form,
and it gives up stopping on unmount without `BindsTo=`.
The user manager treats mount units as extrinsic in user mode (`src/core/mount.c:388-399`),
so it does not mount the filesystem itself;
it only follows the mount table.

## RequiresMountsFor and WantsMountsFor

`RequiresMountsFor=/mnt/encrypted` was measured as the runbook's content has it,
with `WantedBy=default.target`,
enabled before manager startup,
and again installed at runtime with `enable --no-reload --now`.
`WantsMountsFor=/mnt/encrypted` was measured as a separate enabled unit.
The service was the same stand-in,
with `ExecStart=<home of the test account>/record-start.sh requiresmountsfor` or `wantsmountsfor`.

```ini
# <home of the test account>/.config/systemd/user/pcloud.service
[Unit]
Description=Stand-in pCloud service with RequiresMountsFor only
RequiresMountsFor=/mnt/encrypted
[Service]
Type=simple
ExecStart=<home of the test account>/record-start.sh requiresmountsfor
[Install]
WantedBy=default.target
```

```text
# login with mount absent, RequiresMountsFor
Started Stand-in pCloud service with RequiresMountsFor only.
Requires=app.slice basic.target
After=app.slice basic.target -.mount
RequiresMountsFor=/mnt/encrypted
LoadState=loaded
ActiveState=active
SubState=running
Result=success
Unit mnt-encrypted.mount could not be found.
1797367824.180589984 requiresmountsfor

# after mount returned at 1797367826.409257180
Requires=app.slice basic.target
After=app.slice basic.target -.mount mnt-encrypted.mount
ActiveState=active
SubState=running
1797367824.180589984 requiresmountsfor

# after unmount returned at 1797367829.530443913
ActiveState=active
SubState=running
LoadState=loaded
ActiveState=inactive
SubState=dead
```

At login with the mount present before the manager started,
the same unit was `active (running)`,
start log `1797367834.352550995` after mount return `1797367834.176609887`;
`show` answered `After=app.slice -.mount mnt-encrypted.mount basic.target` and `Requires=app.slice basic.target`,
with no mount unit in `Requires=`.
After unmounting it stayed `active (running)` while the mount unit went `inactive (dead)`.
`WantsMountsFor=` at login with the mount absent started the service immediately,
with start log `1797368009.110420195`,
`WantsMountsFor=/mnt/encrypted`,
`Requires=basic.target app.slice`,
and `mnt-encrypted.mount` not found;
after the mount returned at `1797368011.287228840`,
`After=` gained `mnt-encrypted.mount`,
no new start appeared,
and unmounting left it `active (running)`.
Runtime `enable --no-reload --now` with `RequiresMountsFor=` and the mount absent returned `enable_rc=0`,
started the service at `1797367971.316814659`,
and printed no reload lines;
after the mount appeared it added only `After=mnt-encrypted.mount` and started nothing new.

When the mount appears after login,
no service start is caused by the mount;
the service either already started at login or does not start.
No delay is recorded.
At login with the mount absent,
the service starts immediately at `active (running)` despite the absent mount,
and `systemctl --user status mnt-encrypted.mount` prints `Unit mnt-encrypted.mount could not be found.`.
When the drive is unmounted while the service runs,
the service stays `active (running)`.
Installing needs no reload:
`enable --no-reload --now` read the new file on first load and started it with no reload lines.
It stores the unit file and the `default.target.wants` symlink;
it gives up the mount dependency that the manual wording suggests,
because `src/core/unit.c:1600-1610` and `src/core/mount.c:296-306` add `Requires=` or `Wants=` only when the mount unit has a `fragment_path`,
and a mount unit synthesised from `/proc/self/mountinfo` has none.
That is why `Requires=` stayed `app.slice basic.target` and only `After=mnt-encrypted.mount` appeared after mount.
The stand-in started at login;
the runbook's `pcloudcc` would in turn meet its missing `~/.pcloud` state folder,
which is the runbook's description and was not run here.

## Automount

The automount arm wrote a user `mnt-encrypted.automount`,
a user `mnt-encrypted.mount` and a stand-in service,
enabled the automount at login or with `enable --no-reload --now`,
and ran in a container with the host's `/dev/autofs` passed through.
The journal line is the exact failure.

```ini
# <home of the test account>/.config/systemd/user/mnt-encrypted.automount
[Unit]
Description=Probe automount for /mnt/encrypted enabled at login
[Automount]
Where=/mnt/encrypted
TimeoutIdleSec=0
[Install]
WantedBy=default.target
```

```ini
# <home of the test account>/.config/systemd/user/mnt-encrypted.mount
[Unit]
Description=Probe mount for /mnt/encrypted
[Mount]
What=tmpfs
Where=/mnt/encrypted
Type=tmpfs
```

```text
# login with mount absent, /dev/autofs present
Wants=mnt-encrypted.automount
x mnt-encrypted.automount - Probe automount for /mnt/encrypted enabled at login
     Loaded: loaded (<home of the test account>/.config/systemd/user/mnt-encrypted.automount; enabled; preset: enabled)
     Active: failed (Result: resources)
   Triggers: * mnt-encrypted.mount
   Where: /mnt/encrypted
systemd[116]: Failed to mount systemd-116 (type autofs) on /mnt/encrypted (0 "fd=36,pgrp=116,minproto=5,maxproto=5,direct"): Operation not permitted
systemd[116]: mnt-encrypted.automount: Failed with result 'resources'.
systemd[116]: Failed to set up automount Probe automount for /mnt/encrypted enabled at login.
ActiveState=failed
SubState=failed
Result=resources
* mnt-encrypted.mount - Probe mount for /mnt/encrypted
     Active: inactive (dead)
* pcloud.service - Stand-in pCloud service for automount
     Active: inactive (dead)
no starts.log
```

The runtime-install arm with `enable --no-reload --now mnt-encrypted.automount` after login printed `Job failed. See "journalctl -xe" for details.`,
`enable_rc=1`,
the symlink was created,
the automount ended `failed (Result: resources)`,
the mount unit `inactive (dead)`,
and no start appeared;
the journal held no reload lines.
The user manager reported `is-system-running` as `degraded` after the failed automount start.
If the mount later appears,
the automount was already failed and the service started by nothing.

When the mount appears after login,
no service starts through this route and no delay is recorded.
At login with the mount absent,
the automount fails with `Result=resources` and `Operation not permitted`,
not waiting;
`systemctl --user status` shows `Active: failed (Result: resources)` and the mount unit `inactive (dead)`.
Unmounting while a service runs was not reached because no service ran.
Installing needs no user-manager reload:
`enable --no-reload --now` read the new file on first load and created the symlink,
and the journal held no reload lines,
but the start job failed.
What it stores is the automount,
mount and service unit files;
what it gives up is availability in an unprivileged user manager.
`systemd.automount(5)` states that automount support is privileged and available only in the system service manager and root's user service manager,
not in unprivileged users' service managers;
`src/core/automount.c:698` mounts the autofs filesystem,
and `src/core/automount.c:1135-1144` also requires `/dev/autofs` to exist.
The default container image lacks `/dev/autofs`,
and the failed mount confirms the privilege limit even when the device node is passed in.

## udev and systemd.device

The udev arm ran in a `--privileged` container so `/sys` was read-write and `systemd-udevd` was `active`;
`/run/udev/control` pointed at `/run/udev/io.systemd.Udev`.
The user manager was `probeuser`'s unprivileged manager.
A rule set `SYSTEMD_USER_WANTS` on a device tagged `systemd`;
the service unit was written before the manager started in one arm and after it started in the first arm.

```ini
# /etc/udev/rules.d/99-probe-user-wants.rules
SUBSYSTEM=="net", KERNEL=="lo", TAG+="systemd", ENV{SYSTEMD_USER_WANTS}="pcloud.service"
```

```ini
# <home of the test account>/.config/systemd/user/pcloud.service
[Unit]
Description=Stand-in pCloud service started from device unit
[Service]
Type=simple
ExecStart=<home of the test account>/record-start.sh udev
```

```sh
# inside privileged container
udevadm control --reload-rules
date +%s.%N > <home of the test account>/udev-trigger-time
udevadm trigger --action=change --sysname-match=lo
sleep 2
udevadm info /sys/class/net/lo
systemctl --user --no-ask-password list-units --all --no-pager --no-legend '*device*'
systemctl --user --no-ask-password status pcloud.service --no-pager
```

```text
# login with mount absent, no udev rule yet
* pcloud.service - Stand-in pCloud service started from device unit
     Loaded: loaded (<home of the test account>/.config/systemd/user/pcloud.service; static)
     Active: inactive (dead)
LoadState=loaded
ActiveState=inactive
SubState=dead
Result=success
no starts.log

# mount drive without any udev rule or event; mount returned at 1797367995.058724457
Active: inactive (dead)
LoadState=loaded
ActiveState=inactive
SubState=dead
Result=success
no starts.log
```

```text
# after udev rule and change trigger
E: SUBSYSTEM=net
E: SYSTEMD_USER_WANTS=pcloud.service
E: TAGS=:systemd:
E: CURRENT_TAGS=:systemd:
sys-devices-virtual-net-lo.device loaded active plugged /sys/devices/virtual/net/lo
* pcloud.service - Stand-in pCloud service started from device unit
     Loaded: loaded (<home of the test account>/.config/systemd/user/pcloud.service; static)
     Active: active (running) since Tue 2026-12-15 20:53:17 UTC; 2s ago
Started Stand-in pCloud service started from device unit.
WantedBy=sys-devices-virtual-net-lo.device
After=app.slice basic.target -.mount
LoadState=loaded
ActiveState=active
SubState=running
Result=success
trigger 1797367997.161975319
1797367997.189835061 udev
```

The trigger marker to stand-in clock was `27.860` ms in that single run,
context only and not a control comparison.
After `umount /mnt/encrypted` returned at `1797367999.282398070`,
the service stayed `ActiveState=active`,
`SubState=running`,
`Result=success`,
while the mount unit went `LoadState=not-found`,
`ActiveState=inactive`,
`SubState=dead`;
no reload lines appeared.
The earlier udev arm wrote the service file after the manager started,
loaded the rule,
and triggered the same device event;
the service started then too,
with no reload lines.

When the mount appears after login,
this route does not start the service:
the mount alone with no udev rule or event left the service `inactive (dead)` and no start log.
A udev device event starts the service,
measured at 27.860 ms after the trigger marker before `udevadm trigger` (context only).
At login with the mount absent,
the service is `inactive (dead)` and `status` shows `Active: inactive (dead)`;
it is untouched until a device event.
Unmounting while the service runs leaves it `active (running)`.
Installing needs no user-manager reload:
the rule is reloaded by `udevadm control --reload-rules`,
the service file is read on first load when the device event creates the device unit,
and no user-manager reload line appeared.
What it stores is a udev rule and the service unit,
relying on udev's database and the `systemd` tag;
what it gives up is any relation to the mount path.
It responds to a device uevent,
not to mounting `/mnt/encrypted`:
it did nothing on the mount alone and could start before a later manual mount when the encrypted block device appears.
`systemd.device(5)` documents `SYSTEMD_USER_WANTS=` as a device-unit `Wants=` property read by user managers,
and `src/core/device.c:543-626` reads it and adds the job;
`src/core/device.c:1029-1058` watches devices tagged `systemd`,
and `src/shared/udev-util.c:397-407` disables device units when `/sys` is read-only.

## Other documented routes and conditions

`WantsMountsFor=` is documented in `systemd.unit(5)` as the `Wants=` form of `RequiresMountsFor=`;
it was measured and answered like `RequiresMountsFor=` because `src/core/unit.c:1600-1610` applies the same `fragment_path` condition.
`After=` alone adds ordering only;
the measurements showed it appearing on a `RequiresMountsFor=` service and a path unit only after the synthetic mount appeared,
with no start.
`ConditionPathExists=` and `ConditionPathIsMountPoint=` are conditions checked when a unit is started,
not a mount trigger;
the path-unit measurement shows the consequence of treating a path as a trigger and finding no inotify event.
A timer starts on time,
not on the mount;
it was not measured as a mount-trigger route.
A user `.mount` unit file with a `fragment_path` was not measured because the unprivileged user manager cannot perform the mount;
the source condition at `src/core/unit.c:1600` is the only distinction for `Requires=`/`Wants=`.

## Which ways work, ranked for unlocking the drive by hand

Ranking:
`WantedBy=default.target mnt-encrypted.mount` with `BindsTo=` and `After=` > `WantedBy=mnt-encrypted.mount` with `BindsTo=` and `After=` > `WantedBy=mnt-encrypted.mount` with `After=` > udev `SYSTEMD_USER_WANTS` > path units > `RequiresMountsFor=` or `WantsMountsFor=` > `.automount`.

The combined `WantedBy=default.target mnt-encrypted.mount` unit ranks first because it delivered a start at a mount appearing after login,
a stop at unmount,
and a start at a login where the mount was already present;
the mount-only `WantedBy=mnt-encrypted.mount` unit ranks next because it delivered a start after login and a stop at unmount but stayed `inactive (dead)` when the mount was already present at manager startup.
The mount-only `BindsTo=` form ranks above the mount-only form without `BindsTo=` because both started when the mount appeared,
but only `BindsTo=` stopped the service when the mount was unmounted;
the form without `BindsTo=` left it `active (running)`.
The mount-only form ranks above udev because the mount unit reacts to the mount at `/mnt/encrypted` itself,
while the udev route stayed `inactive (dead)` through the mount and required a separate device event.
The udev route ranks above path units because it at least started the service on a device event,
whereas every measured path directive started nothing when the mount appeared and nothing when files were created or changed inside the mounted filesystem;
the path units only worked after they were activated with the mount already present.
Path units rank above `RequiresMountsFor=` and `WantsMountsFor=` because a path unit can start when re-activated after the mount and carries a path condition,
while the `*MountsFor=` units started at login with the mount absent and never started on the mount;
`RequiresMountsFor=` ranks above `.automount` because the service ran with the `*MountsFor=` unit,
while `.automount` failed with `Operation not permitted` and left the manager degraded.
None of the working routes moves `~/.pcloud` off `/mnt/encrypted`,
stores a new unlock key or replaces the manual unlock;
all keep the encrypted drive and pcloud state where they are.

## What could not be measured

The pCloud client,
its FUSE mount and a real `/mnt/encrypted` btrfs filesystem were not measured;
every service was the shell stand-in and every mount was a tmpfs bind mount.
The container image has no usable loop device (`losetup: cannot find an unused loop device: Permission denied`),
so no loop-file mount or block-device uevent was measured;
the udev arm used a `lo` network device's change event.
Directly starting `/usr/lib/systemd/systemd --user` as uid 1000 failed in rootless containers with the cgroup permission error quoted in `## Container method`,
so all arms used the container system manager's `user@1000.service` with linger instead;
the host's user manager was never touched.
The udev arm needed `--privileged` for a read-write `/sys` and an active `systemd-udevd`;
the default capped container had `/sys` read-only and `systemd-udevd` inactive,
and the workstation's udev is not probed here.
The automount arm passed the host's `/dev/autofs` into the container;
the image lacks it,
and root's user manager or the system manager was not measured because the workstation account is unprivileged and the manual states automount is only available to the system manager and root's user manager.
`PathExistsGlob=` and `PathModified=` were not separately measured;
they share the `path_spec_watch` source path.
The `.mount` unit-file fragment variant,
`ConditionPathExists=` and timer routes were not measured.
The timing comparison covers three interleaved rounds for the mount trigger against a manual-start control,
plus single runs in the other arms;
no run-to-run spread under host load was measured,
and absolute timings are context rather than findings.
No host unit,
user manager reload,
mount,
`sudo` call or repository file was changed,
and no container or process from this run remains.
