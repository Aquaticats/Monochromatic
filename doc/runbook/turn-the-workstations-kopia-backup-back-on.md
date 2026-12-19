# Turn the workstation's Kopia backup back on

Written 2026-12-15T10:52:45-05:00 by an agent in a repository worktree.
This runbook is unapproved and non-final.
The agent changed nothing on the machine and cites no owner acceptance of this revision.
The owner chose "Look into it (Recommended)" on 2026-12-15,
which authorises the investigation and the steps put in front of the owner,
not running them.
What was checked:
the installed units,
configuration,
timers and mounts were read with read-only commands,
the preserved pCloud client's own `--help` was run,
and the old Kopia logs retained on the encrypted drive were read.
What is open:
the Steps have not been run,
so mounting pCloud and the first snapshot upload are not verified here;
each measurement in this runbook names what read it on 2026-12-15.

Corrected at 2026-12-15T14:34:20-05:00 by the Claude Code session that briefed the agent,
which read the Setup,
Steps,
What to check and Restore sections whole and ran none of them.
The first revision told the owner to run `systemctl --user daemon-reload` in the Steps and in Restore,
and to enable and disable the timer in the form that reloads the user manager.
A reload of this workstation's user manager once ended the graphical session
([the record](../troubleshooting/plasma-session-ended-after-service-manager-timeouts.md)),
so every one of those commands is gone or carries `--no-reload` now,
and the Steps count ten where they counted eleven.

Rewritten in part at 2026-12-15T15:37:53-05:00:
the owner,
asked on 2026-12-15 where the Kopia repository lives,
answered:

> Keep pcloud,
> pcloudcc.
> We are supposed to install from source and fix anything not working ourselves by forking it.

So the Steps no longer install the binary kept from the previous operating system.
They build the client from the fork `Aquaticat/console-client`,
whose `master` holds upstream's source,
eleven build fixes and a Containerfile
([the build record](../research/building-the-pcloud-console-client-from-source-on-cachyos-2026-12-15.md)).
On 2026-12-15 the session built that tree in a container,
ran the built client's `--help` in the container and on this workstation,
and ran every command of Steps 1 to 4 once in its own scratch folder.

State at 2026-12-15T15:51:33-05:00,
after the owner answered "You run everything.
You have sudo passwordless.
And only ask me when I'm really needed.":
the session ran Steps 5 to 11 and the start,
each with its expected line,
and the start met a refused login.
The service read `active` with nothing mounted at `/mnt/pcloud`,
and the client's debug log held `userinfo returned error 2000 Log in failed.`.
Asked directly,
pCloud's API gives the same answer for the session the database saved,
so pCloud no longer accepts that session
([the record](../troubleshooting/pcloud-console-client-stays-up-unmounted-when-pcloud-rejects-its-saved-session.md)).
The session stopped the service,
merged upstream's pull request 209 into the fork,
which asks for the password and a login code,
built and installed that client,
and bounded the unit's restarts.

State at 2026-12-15T16:17:46-05:00:
the owner ran the login by hand,
and it reached `READY`.
AppArmor had refused the mount;
the rule for it is step 11 now.
Kopia then refused the repository because of one corrupt download,
which the session worked around with the repository kept as it is.
The fork's client no longer aborts when it is stopped
([the record](../troubleshooting/pcloud-console-client-finalize-command-aborts-on-free-of-an-unset-pointer.md)).
`pcloud.service` is enabled and mounted,
and the first backup run since 2026-11-16 was started at 2026-12-15T16:17:07-05:00.
That run saved six sources and failed on three whose folders are gone;
the next one,
from 16:25:41 to 16:25:56,
ended with `Result=success`.
The hourly timer is enabled since 2026-12-15T16:26:36-05:00.
So every step has been run once,
and only a boot is still to be seen.
The step numbers in the paragraph before this one are those of its time;
the Steps count seventeen now.
The answer is recorded in
[the decision record of the day](../decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md).

## What this proves

Running the Steps restores the previous design for the off-machine Kopia backup under this operating system:
the pCloud console client mounts the pCloud account at `/mnt/pcloud` over FUSE,
Kopia reads its existing filesystem repository there with the existing configuration and saved password,
and the user service `kopia-snapshot-all.service` creates snapshots
while the hourly timer `kopia-snapshot-all.timer` is enabled.

The Steps do not prove that uploads complete or that a restore works.
The What to check section gives the read-only checks to run after the Steps.

## Steps at a glance

1.  Build the pCloud client from the fork in a container and copy it out.
    Expected:
    the image's `pcloudcc --help` prints `pCloud console client v.2.0.1`.
2.  Install the client and its library,
    then make the dynamic linker find the library.
    Expected:
    `/usr/local/bin/pcloudcc --help` prints `pCloud console client v.2.0.1`.
3.  Copy the client's database aside,
    link `~/.pcloud` to the kept state directory and create the `/mnt/pcloud` mountpoint.
    Expected:
    `readlink --canonicalize ~/.pcloud` prints `/mnt/encrypted/pcloud`.
4.  Let AppArmor's `fusermount` profile mount there,
    and save `~/.config/systemd/user/pcloud.service`.
    Expected:
    the file exists.
5.  Log in to pCloud once by hand in a terminal,
    with the account's password and,
    when pCloud asks,
    a login code,
    then stop that client with **Ctrl+C**.
    Expected:
    a status line ending `status is READY`.
6.  Enable and start the service,
    with no reload of the user service manager.
    Expected:
    `mountpoint /mnt/pcloud` prints `/mnt/pcloud is a mountpoint`.
7.  Check that Kopia reads the repository and run one snapshot.
    Expected:
    `kopia repository status --json | jq --raw-output '.storage.type'` prints `filesystem`,
    and `systemctl --user show kopia-snapshot-all.service --property=Result --value` prints `success`.
8.  Enable the hourly timer.
    Expected:
    `systemctl --user is-enabled kopia-snapshot-all.timer` prints `enabled`.

Full commands and checks:
the Steps and What to check sections.

## Bridges tried and why the steps are manual

Read-only checks were tried before writing this runbook:
`systemctl --user show` on the two Kopia units and on `pcloud.service`,
`systemctl --user cat kopia-snapshot-all.service`,
`mountpoint` on `/mnt/encrypted` and `/mnt/pcloud`,
`stat` on the units and `/mnt/encrypted/pcloud/data.db`,
`systemctl --user show mnt-encrypted.mount`,
`ldconfig --print-cache`,
`ldd` on the preserved `pcloudcc` binary,
and the preserved binary's `--help`.

Building the client was within the session's reach,
and it did:
the fork's tree builds in a capped container,
and the built client prints its help text there and on this workstation.

Until the afternoon of 2026-12-15 the steps that mount,
write under `/usr/local`,
`/mnt` and `/etc`,
or start units were the owner's.
The owner then gave them to the session,
"You run everything.",
so one step is left that only a person can do:
the login,
which needs the account's password.

### Command forms read

- Kopia `/usr/bin/kopia` 0.23.1-3:
  `--help` and the `--help` of `repository status`,
  `repository connect filesystem`,
  `repository connect s3`,
  `repository sync-to`,
  `snapshot list` and `snapshot create`.
- The preserved `pcloudcc --help` (pCloud console client v.2.0.1)
  and the upstream pCloud Console Client README (`pcloudcom/console-client`) Usage section.
- `systemctl --help` (systemd 262),
  `mountpoint --help`,
  `fusermount --help`,
  `install --help`,
  `ln --help`,
  `readlink --help`,
  `loginctl --help`,
  `journalctl --help`,
  `findmnt --help`,
  `pgrep --help`,
  `ldconfig --help` and `jq --help`.
- `rclone mount --help` (rclone 1.76.1),
  installed `systemd.unit(5)` for `RequiresMountsFor=`,
  and the previous system's `pcloud.service` and Kopia drop-in captures.

## Since when no backup ran

Measured 2026-12-15 unless a date says otherwise:

- The current account's `~/.cache/kopia/cli-logs` holds the logs of one `snapshot list` run
  of 2026-11-26T04:53:46Z and no `snapshot create` log.
  Kopia's `--help` names `~/.cache/kopia` as its default log directory.
- The current account's journal reaches back only to 2026-12-03T23:41,
  and `journalctl --user --unit=kopia-snapshot-all.service --since '2026-12-03 00:00:00' --lines=20
  --no-pager` prints `-- No entries --`.
- `systemctl --user show kopia-snapshot-all.timer --property=UnitFileState,ActiveState,LastTriggerUSec`
  prints `UnitFileState=disabled`,
  `ActiveState=inactive` and an empty `LastTriggerUSec`.
  The service shows `ActiveState=inactive`,
  `Result=success`,
  `ExecMainStatus=0`
  and an empty `ExecMainExitTimestamp`,
  so no service run is recorded since the manager loaded the unit.
- The unit files and their drop-in
  (`~/.config/systemd/user/kopia-snapshot-all.service`,
  `~/.config/systemd/user/kopia-snapshot-all.timer`,
  `~/.config/systemd/user/kopia-snapshot-all.service.d/60-keep-trying.conf`) are dated 2026-11-17T12:32:28-05:00.
- `/mnt/pcloud` does not exist,
  `~/.pcloud` does not exist,
  neither `/usr/local/bin/pcloudcc` nor `/usr/bin/pcloudcc` exists,
  no process named `pcloudcc` runs,
  no unit of the account or the system and no entry in `/etc/fstab` names pcloud.
  The client's state database `/mnt/encrypted/pcloud/data.db` is dated 2026-11-16T20:01:09-05:00.
  The service's drop-in runs `/usr/bin/mountpoint --quiet /mnt/pcloud` before Kopia starts,
  so the service cannot pass its precondition while `/mnt/pcloud` is absent.

The previous operating system's retained Kopia logs narrow the last run further.
They are in `.cache/kopia/cli-logs` under the account's home folder,
inside the copy of the old drive at `/mnt/encrypted/old-nvme-live-files-2026-11-28`:

- The retained `snapshot-create` summaries run from
  `kopia-20261110-133456-1091596-snapshot-create.1.log` (2026-11-10T13:34:56Z start)
  to `kopia-20261116-235511-3247036-snapshot-create.1.log` (2026-11-16T23:55:40Z end):
  112 summaries,
  and every one contains an `ERROR kopia/cli` line.
- The first retained summary naming the encrypted drive's absent sources is
  `kopia-20261112-230121-3625747-snapshot-create.1.log` (2026-11-12T23:01:53Z),
  which reports `/var/mnt/encrypted/Archive` missing.
  Both `/var/mnt/encrypted/Archive` and `/var/mnt/encrypted/low` appear missing
  in the retained summaries from 2026-11-13 onward.
- The last retained run is `kopia-20261116-235511-3247036-snapshot-create.0.log`.
  It started 2026-11-16T23:55:11Z,
  logged seven `Created snapshot with root ... and ID ...` lines between 23:55:13Z and 23:55:39Z,
  and its summary at 23:55:40Z reports `encountered 4 errors`
  for `/var/mnt/encrypted/Archive` and `/var/mnt/encrypted/low`.

So the last observed Kopia snapshot creation ran 2026-11-16T23:55:11Z on the previous operating system,
created seven snapshots,
and exited with errors for the two encrypted-drive sources.
No Kopia snapshot creation has a record under this operating system,
and the cloud mount has been absent on it,
so the job cannot have uploaded anything here.
The exact moment the job stopped after 2026-11-16 cannot be read from these records,
and no error-free run appears in the retained 2026-11-10 to 2026-11-16 logs.

### What cannot be read until the repository is reachable

The newest snapshot of each backed-up folder,
and each folder's error count,
are in the repository.
The repository is on the `/mnt/pcloud` mount and cannot be read until the Steps restore the mount.
The previous record measured on 2026-12-12 and 2026-12-13 found 51 checkout records,
with the newest ending at 2026-11-09T05:04:08Z,
and no newer record for the checkout,
the account's home directory or the filesystem root.
That record is in [ZFS and Sanoid coverage](zfs-sanoid-coverage-and-the-space-guard.md),
and in the [checkout exclusion record][checkout exclusion].
That checkout date is not when the backup stopped:
the checkout is deliberately excluded from `snapshot create --all` by manual scheduling and an ignore wildcard,
so the `--all` runs after 2026-11-09 did not add checkout records.

Once the mount is restored,
this read-only command lists every source and its snapshots:

```sh
# Read-only listing of every source's snapshots
kopia snapshot list --all --show-identical --incomplete
```

The newest entry for each source is its latest timestamp;
add `--json` to read each record's `endTime` and `rootEntry.obj`
as the previous record did.
Kopia's `snapshot list --help` defines `--all` as all snapshots rather than the current user and host,
`--show-identical` as showing identical snapshots,
and `--incomplete` as including incomplete ones.

Also unreadable from here:

- the old systemd journal at
  `/mnt/encrypted/old-nvme-live-files-2026-11-28/var/log/journal` answers `Permission denied`;
- Kopia runs before 2026-11-10 are not in the retained old logs.

## What has an off-machine copy today

Measured 2026-12-15 unless a date says otherwise:

- `~/Plain` has an off-machine copy today through `rclone-bisync-garage.timer`.
  `systemctl --user show rclone-bisync-garage.timer --property=UnitFileState,ActiveState,LastTriggerUSec`
  prints `UnitFileState=enabled`,
  `ActiveState=active` and `LastTriggerUSec=Tue 2026-12-15 10:35:24 EST`.
  `systemctl --user show rclone-bisync-garage.service --property=Result,ExecMainExitTimestamp`
  prints `Result=success` and `ExecMainExitTimestamp=Tue 2026-12-15 10:35:39 EST`,
  and its two `/bin/sh` passes each exited with status 0.
  The [Garage file sync handover](../handover/garage-file-sync.md) says the sync copies `~/Plain`
  to the Garage S3 bucket on the Coolify host,
  with names starting with `.` or `_` syncing on the timer only.
  The account's timer list contains no other off-machine backup job.
- The checkout (`~/Monochromatic` and its worktrees) has no off-machine copy of current edits.
  Its exclusion from Kopia is deliberate,
  and its newest snapshot in the repository ended 2026-11-09T05:04:08Z.
  It is not inside `~/Plain`,
  so the Garage sync does not copy it.
  The [checkout exclusion record][checkout exclusion]
  says the exclusion is deliberate and the job is not a recovery copy for a checkout migration.
- Everything in the home folder outside `~/Plain` has no off-machine copy of changes made since
  the last Kopia snapshot creation of 2026-11-16T23:55:11Z.
  Its older snapshots remain in the pCloud repository,
  which the absent mount keeps unreadable.
- Of the two sources on the encrypted drive,
  `low` was backed up again on 2026-12-15,
  and `Archive` has its snapshot of 2026-11-12T22:01Z
  (the section "Three sources whose folders are gone").
  Neither is in the Garage sync.
- ZFS and Sanoid snapshots,
  the Btrfs snapshots of the encrypted drive,
  and `/mnt/encrypted/old-nvme-live-files-2026-11-28` are on this machine only,
  not off-machine.

## Setup

Status:
TODO | DONE

- Run the command blocks in Bash.
  The account's login shell is Fish,
  and the blocks use Bash syntax.
- `sudo` works and `/mnt/encrypted` is mounted:
  `mountpoint /mnt/encrypted` prints `/mnt/encrypted is a mountpoint`.
  `/etc/systemd/system/mount-860.service` unlocks and mounts it by itself at every boot.
  If it is not mounted,
  read that unit's journal and the
  [migration runbook](migrate-bazzite-to-cachyos-zfsbootmenu.md) describes before continuing.
- `podman` and `git` are installed,
  and the network reaches GitHub,
  the container registry and the CachyOS package mirrors:
  `podman --version` prints a version (`podman version 6.2.1` on 2026-12-15),
  and `git ls-remote https://github.com/Aquaticat/console-client.git refs/heads/master`
  prints one line ending `refs/heads/master`.
  The build's image took 1.72 GB on 2026-12-15.
- The client's kept binary of the previous operating system,
  under `/mnt/encrypted/old-nvme-live-files-2026-11-28/var/usrlocal/`,
  is not used by these Steps and stays where it is.
- FUSE 2 is installed:
  `/usr/bin/fusermount` exists and `pacman --query fuse2` reports `fuse2 2.9.9-6`.
  `/dev/fuse` exists.
- The Kopia configuration exists at `~/.config/kopia/repository.config`,
  dated 2026-06-03,
  with its saved connection and password.
  The existing Kopia units and drop-in are in place:
  `~/.config/systemd/user/kopia-snapshot-all.service`,
  `~/.config/systemd/user/kopia-snapshot-all.timer`,
  and `~/.config/systemd/user/kopia-snapshot-all.service.d/60-keep-trying.conf`,
  all dated 2026-11-17T12:32:28-05:00.
  The drop-in's `ExecStartPre=/usr/bin/mountpoint --quiet /mnt/pcloud` is already present.
- The pCloud state directory `/mnt/encrypted/pcloud` exists with `data.db`
  (dated 2026-11-16T20:01:09-05:00 before these Steps) and `Cache`.
  The session that database saved is no longer accepted by pCloud,
  so step 13 asks for the pCloud password:
  have it ready,
  and have at hand the phone or other device pCloud sends login codes to.
  Have the pCloud account name ready for the `<account>` placeholder in the unit;
  it must be the name the database was made with,
  because the client unlinks the database when another name is given.
- `loginctl show-user "$(id -un)" --property=Linger` prints `Linger=yes`,
  so the user timer fires while no session is logged in.
- The old system's `IOWeight` drop-ins under `~/.config/systemd/user.control/`
  are not present on this operating system;
  `systemctl --user show kopia-snapshot-all.service --property=IOWeight` prints `IOWeight=[not set]`.
  These steps do not change I/O weight;
  the 2026-11-03 record is [the I/O weight handover](../handover/kopia-pcloud-io-weight.md).

## Steps

Status:
TODO | DONE

1.  Clone the fork's `master` into a new folder:

    ```sh
    # a fresh folder for the client's source, under the account's scratch
    mkdir --parents "$HOME/temp/agent/pcloud-console-client-build"
    cd "$HOME/temp/agent/pcloud-console-client-build"
    git clone --depth 1 --branch master https://github.com/Aquaticat/console-client.git
    ```

    Expected:
    `test -f console-client/Containerfile && echo 'Containerfile: present'` prints `Containerfile: present`.

2.  Build the client in a container:

    ```sh
    # builds the image localhost/pcloudcc from the cloned tree
    cd "$HOME/temp/agent/pcloud-console-client-build/console-client"
    podman build --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest \
      --memory=4g --cpu-quota=200000 --force-rm --tag localhost/pcloudcc .
    ```

    Expected:
    the output holds `Successfully tagged localhost/pcloudcc:latest` near its end.
    The session's own build of this tree took 76 seconds with the base image and the packages already fetched;
    a first build also downloads them.

3.  Check the built client inside the image:

    ```sh
    # the client's help text, run in a container of the new image
    podman run --rm --cpus=1 --memory=512m --pids-limit=128 localhost/pcloudcc \
      sh -c 'LD_LIBRARY_PATH=/src/console-client/pCloudCC /src/console-client/pCloudCC/pcloudcc --help'
    ```

    Expected:
    the first line is `pCloud console client v.2.0.1`,
    and the lines after it list `--username`,
    `--daemonize`,
    `--mountpoint` and `--commands_only`.

4.  Copy the client and its library out of the image:

    ```sh
    # pcloudcc and libpcloudcc_lib.so, beside the cloned tree
    cd "$HOME/temp/agent/pcloud-console-client-build"
    podman create --name pcloudcc-artifacts localhost/pcloudcc
    podman cp pcloudcc-artifacts:/src/console-client/pCloudCC/pcloudcc ./pcloudcc
    podman cp pcloudcc-artifacts:/src/console-client/pCloudCC/libpcloudcc_lib.so ./libpcloudcc_lib.so
    podman rm pcloudcc-artifacts
    ```

    Expected:
    `LD_LIBRARY_PATH="$PWD" ./pcloudcc --help` prints `pCloud console client v.2.0.1` as its first line,
    and `LD_LIBRARY_PATH="$PWD" ldd ./pcloudcc | grep --fixed-strings 'not found'` prints nothing.
    The session's two files were 536448 and 5279264 bytes.

5.  Install the client binary:

    ```sh
    # /usr/local/bin/pcloudcc
    sudo install --mode=0755 \
      "$HOME/temp/agent/pcloud-console-client-build/pcloudcc" \
      /usr/local/bin/pcloudcc
    ```

    Expected:
    no output.
    `test -x /usr/local/bin/pcloudcc && echo 'pcloudcc executable: present'` prints `pcloudcc executable: present`.

6.  Install the client library:

    ```sh
    # /usr/local/lib/libpcloudcc_lib.so
    sudo install --mode=0755 \
      "$HOME/temp/agent/pcloud-console-client-build/libpcloudcc_lib.so" \
      /usr/local/lib/libpcloudcc_lib.so
    ```

    Expected:
    no output.

7.  Add `/usr/local/lib` to the dynamic linker configuration:

    ```sh
    # /etc/ld.so.conf.d/pcloudcc.conf
    printf '%s\n' '/usr/local/lib' | sudo tee /etc/ld.so.conf.d/pcloudcc.conf
    sudo ldconfig
    ```

    Expected:
    `tee` prints `/usr/local/lib` and `ldconfig` prints nothing.
    `ldconfig --print-cache | grep --fixed-strings libpcloudcc_lib.so`
    prints a line ending in `/usr/local/lib/libpcloudcc_lib.so`.
    `ldd /usr/local/bin/pcloudcc | grep --fixed-strings 'not found'` prints nothing.
    `/usr/local/bin/pcloudcc --help` prints `pCloud console client v.2.0.1` as its first line.
    This step is needed because `/etc/ld.so.conf` does not include `/usr/local/lib` on this operating system,
    and the built binary's `RUNPATH` names the folder it was built in,
    `/src/console-client/pCloudCC:`,
    which exists only inside the image:
    without this step `ldd` answers `libpcloudcc_lib.so => not found`.

8.  Copy the client's database aside,
    before a client built from newer source opens it:

    ```sh
    # /mnt/encrypted/pcloud-database-before-the-source-built-client/
    mkdir --parents /mnt/encrypted/pcloud-database-before-the-source-built-client
    cp --archive --no-clobber /mnt/encrypted/pcloud/data.db* \
      /mnt/encrypted/pcloud-database-before-the-source-built-client/
    ```

    Expected:
    no output.
    `ls /mnt/encrypted/pcloud-database-before-the-source-built-client/` prints `data.db`.
    The client upgrades this database in place when the version it stores is below 22
    ([the build record](../research/building-the-pcloud-console-client-from-source-on-cachyos-2026-12-15.md),
    section "What the source says about the state database"),
    and the kept file stores version 24,
    read on 2026-12-15,
    so no upgrade runs.
    The client kept from the previous operating system carries the same library,
    version 1.5.1 with database version 22,
    and ran on this database until 2026-11-16;
    the settings the database holds for a desktop application suggest that pCloud's own application once raised its version.
    Should the first start go wrong,
    Restore step 2 stops the client and this copy is the database as the old client left it.

9.  Point `~/.pcloud` at the kept state directory:

    ```sh
    # ~/.pcloud
    ln --symbolic --no-dereference /mnt/encrypted/pcloud "$HOME/.pcloud"
    ```

    Expected:
    no output.
    `readlink --canonicalize "$HOME/.pcloud"` prints `/mnt/encrypted/pcloud`.

10. Create the `/mnt/pcloud` mountpoint owned by the account:

    ```sh
    # /mnt/pcloud
    sudo install --directory --mode=0755 \
      --owner="$(id -un)" --group="$(id -gn)" /mnt/pcloud
    ```

    Expected:
    no output.
    `ls --directory --format=long /mnt/pcloud` shows a `drwxr-xr-x` directory owned by the account,
    and `mountpoint /mnt/pcloud` prints `/mnt/pcloud is not a mountpoint` and exits with status 32.

11. Let the `fusermount` AppArmor profile mount at `/mnt/pcloud`:

    ```sh
    # /etc/apparmor.d/local/fusermount (three rules appended)
    printf '%s\n' '/mnt/pcloud/ r,' 'mount fstype={fuse,fuse.*} -> /mnt/pcloud/,' 'umount /mnt/pcloud/,' \
      | sudo tee --append /etc/apparmor.d/local/fusermount
    sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/fusermount
    ```

    Expected:
    `tee` prints the three rules,
    and `sudo grep --count /mnt/pcloud/ /etc/apparmor.d/local/fusermount` prints `3` or more.
    Skip this step when that command already prints `3` or more.
    Without it the client logs in,
    reaches `READY`,
    and prints `fusermount: failed to open mountpoint for reading: Permission denied`
    ([the record](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md)).

12. Save `~/.config/systemd/user/pcloud.service` with this content,
    replacing `<account>` with the pCloud account name:

    ```ini
    # ~/.config/systemd/user/pcloud.service
    [Unit]
    Description=pCloud Drive (FUSE mount at /mnt/pcloud)
    # Data dir ~/.pcloud is a symlink onto the encrypted drive at /mnt/encrypted,
    # so the encrypted mount must be present before pcloudcc opens its database.
    # mount-860.service mounts that drive some seconds after this manager starts. BindsTo= keeps this
    # unit untouched until then; being wanted by the mount unit is what starts it when the drive appears.
    BindsTo=mnt-encrypted.mount
    After=mnt-encrypted.mount
    # A crash may be followed by a new start, but only a few times: every start logs in to the account.
    StartLimitIntervalSec=300
    StartLimitBurst=3

    [Service]
    Type=forking
    ExecStart=/usr/local/bin/pcloudcc --username <account> --daemonize --mountpoint /mnt/pcloud
    # Ask the running daemon to finalize (flush DB/cache, stop sync), then make
    # sure the FUSE mountpoint is released even if the control socket is gone.
    ExecStop=/bin/sh -c 'echo finalize | /usr/local/bin/pcloudcc --commands_only'
    ExecStopPost=-/usr/bin/fusermount -u /mnt/pcloud
    Restart=on-failure
    # The daemon exits 1 when it needs a person (pCloud rejected the saved session, or asks for a login
    # code). Starting it again would only repeat a failed login against the account every few seconds.
    RestartPreventExitStatus=1
    RestartSec=5
    TimeoutStopSec=20

    [Install]
    WantedBy=default.target mnt-encrypted.mount
    ```

    Expected:
    the file exists.
    `grep --fixed-strings 'BindsTo=mnt-encrypted.mount' ~/.config/systemd/user/pcloud.service` prints the line.
    The old unit's `RequiresMountsFor=` holds nothing back here:
    the user manager makes the mount's unit from the kernel's mount table,
    and a service that names only `RequiresMountsFor=` starts at a login where the drive is still away
    ([measured in a container](../research/how-a-user-unit-starts-once-a-drive-is-mounted-after-login-measured-2026-12-15.md)).
    The `finalize` command is listed in the upstream pCloud Console Client README's Usage section
    as stopping the running daemon.
    The three restart settings are the session's of 2026-12-15:
    without them the manager's own limit,
    five starts in ten seconds,
    is never reached at one start every five seconds,
    so a daemon that exits on a rejected session would be started,
    and would log in,
    without end.

13. Log in to pCloud once by hand.
    Open a terminal of your own
    (not a command typed into an agent's prompt,
    whose output goes to its model provider) and run:

    ```sh
    # one login in the foreground; the account name is read from the unit file of step 12
    bash -c '/usr/local/bin/pcloudcc --username "$(sed --quiet "s/^ExecStart=.* --username \([^ ]*\) .*/\1/p" ~/.config/systemd/user/pcloud.service)" --password --savepassword --mountpoint /mnt/pcloud'
    ```

    Expected:
    the first line is `pCloud console client v.2.0.1`,
    and the next is `Please, enter password`.
    Type the pCloud account's password and press **Enter**;
    the terminal shows nothing while you type.
    When the client prints `Enter login code (prefix with 'r:' for recovery code):`,
    type the code pCloud sent to your device and press **Enter**;
    the line before that prompt says where the code went.
    The login is done when a line ends `status is READY`,
    and `mountpoint /mnt/pcloud`,
    run in a second terminal,
    then prints `/mnt/pcloud is a mountpoint`.
    Press **Ctrl+C** in the first terminal to stop this client,
    so that the service of the next step can take its place;
    `mountpoint /mnt/pcloud` then prints `/mnt/pcloud is not a mountpoint` again.

    What the options do,
    by the client's source:
    `--password` asks for the password at the start,
    and `--savepassword` writes it to the database's `pass` setting and turns on saving the session.
    After a login that pCloud accepts,
    the client stores the new session as `auth` and deletes `pass`
    (`pCloudCC/lib/pclsync/psynclib.c`,
    `psync_set_user_pass`,
    and `pCloudCC/lib/pclsync/pdiff.c`,
    `get_connected_socket`).
    So a login stopped before `READY` can leave the password in that database,
    which lives on the encrypted drive:
    `sqlite3 -readonly /mnt/encrypted/pcloud/data.db "select count(*) from setting where id='pass'"`
    prints `0` when none is left.
    The owner ran this step on 2026-12-15 and reached `status is READY`.
    Whether pCloud asked for a login code that day is not recorded.

14. Enable and start the pCloud service,
    with no reload of the user service manager before it:

    ```sh
    # let it start by itself from the next boot on, then start the FUSE mount now;
    # the manager reads the new unit file at this first load
    systemctl --user enable --no-reload pcloud.service
    systemctl --user start pcloud.service
    ```

    Never run `systemctl --user daemon-reload` for this runbook.
    A reload of this workstation's user manager once took 139770 ms,
    timed out inside the manager,
    and ended the graphical session with every application in it
    ([the record](../troubleshooting/plasma-session-ended-after-service-manager-timeouts.md)).
    No reload is needed:
    the manager reads a unit file when it first loads that unit
    ([measured on this systemd version](../troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md)),
    and it holds no `pcloud.service`;
    `systemctl --user show pcloud.service --property=LoadState --value` printed `not-found`
    at 2026-12-15T14:34:20-05:00.

    Expected:
    `enable` prints two `Created symlink` lines,
    one under `default.target.wants` and one under `mnt-encrypted.mount.wants`,
    and a line that the second is a dependency of a unit that does not exist;
    both links are wanted.
    `mountpoint /mnt/pcloud` prints `/mnt/pcloud is a mountpoint`,
    within a few seconds of the start.
    That line is the test:
    `systemctl --user is-active pcloud.service` printing `active` proves nothing by itself,
    since on 2026-12-15 the service read `active` for forty seconds with nothing mounted,
    while pCloud refused its login.
    `systemctl --user show pcloud.service --property=LoadState --value` prints `loaded`.
    When the start prints
    `Warning: The unit file, source configuration file or drop-ins of pcloud.service changed on disk. Run 'systemctl --user daemon-reload' to reload units.`,
    the start still ran;
    do not run the command that line names
    ([why the line appears](../troubleshooting/systemctl-start-warns-that-a-unit-changed-on-disk-after-an-enable-set-needdaemonreload-manager-wide.md)).
    `findmnt --noheadings --output FSTYPE /mnt/pcloud` prints `fuse`.
    If nothing is mounted,
    `/tmp/psync_err.log` holds the client's warnings and errors
    (the fork writes no notices there;
    [why](../troubleshooting/pcloud-console-client-writes-every-file-lookup-to-a-debug-log-in-tmp.md))
    and `journalctl --user --unit=pcloud.service --lines=100 --no-pager` shows the service's output.
    A line `userinfo returned error 2000 Log in failed.` in the first,
    or `Saved login token rejected by pCloud (BAD_LOGIN_TOKEN)` in the second,
    means pCloud rejected the saved session:
    run step 13 again.
    The unit does not start the client again after such an exit,
    so one start is one login.

15. Check that Kopia reads the repository and list the existing snapshots:

    ```sh
    # Read-only checks against the restored repository
    kopia repository status --json | jq --raw-output '.storage.type'
    kopia snapshot list --all --show-identical --incomplete
    ```

    Expected:
    the first command prints `filesystem`,
    using the existing `~/.config/kopia/repository.config` and saved password without typing a password.
    The second lists the repository's sources and their existing snapshots,
    with the newest timestamp per source readable in each block.
    The checkout's newest record remains 2026-11-09T05:04:08Z because of its exclusion policy.

    When the first command prints nothing and Kopia says `cipher: message authentication failed`,
    do not initialize the repository again and run no `kopia index recover`:
    on 2026-12-15 one of pCloud's two download hosts sent a corrupt copy of one index file
    while the stored file was good.
    [The record](../troubleshooting/pcloud-download-host-sends-a-corrupt-copy-of-one-kopia-index-file.md)
    says how to tell and what was done.

16. Run one snapshot now and wait for it to finish:

    ```sh
    # one snapshot run through the installed service
    systemctl --user start kopia-snapshot-all.service
    ```

    Expected:
    the command returns when the oneshot job ends
    (the previous record measured a manual start taking just under an hour;
    a run can be shorter or longer).
    The service then shows:
    `ActiveState=inactive`,
    `Result=success`,
    and an `ExecMainExitTimestamp` with today's date.
    Check with:
    `systemctl --user show kopia-snapshot-all.service --property=ActiveState,Result,ExecMainExitTimestamp`.
    `journalctl --user --unit=kopia-snapshot-all.service --lines=100 --no-pager`
    contains `Created snapshot` and no `ERROR kopia/cli` line.
    `kopia snapshot list --all --show-identical --incomplete`
    now shows a new snapshot with today's timestamp for each backed-up source.
    If the result is not `success`,
    the journal names the failing source;
    do not enable the timer until the run succeeds.

17. Enable the hourly timer and start it,
    with no reload of the user service manager:

    ```sh
    # enable and start the Kopia timer; a plain enable reloads the manager, and --no-reload stops that
    systemctl --user enable --no-reload --now kopia-snapshot-all.timer
    ```

    Expected:
    `systemctl --user is-enabled kopia-snapshot-all.timer` prints `enabled`.
    When this or a later `systemctl --user start` prints a `Warning:` line that ends
    `Run 'systemctl --user daemon-reload' to reload units.`,
    the command still ran;
    do not run the command that line names.
    `systemctl --user is-active kopia-snapshot-all.timer` prints `active`.
    `systemctl --user list-timers kopia-snapshot-all.timer --no-pager`
    shows a row for `kopia-snapshot-all.timer` with a `NEXT` timestamp within one minute,
    then hourly (`OnActiveSec=1min` and `OnUnitActiveSec=1h` in the installed timer).
    The timer starts another run about a minute after it is enabled;
    keep `/mnt/pcloud` mounted.
    After a reboot nothing is to be done by hand:
    the account lingers,
    so its user manager starts at boot;
    `mount-860.service` then unlocks and mounts the drive;
    `pcloud.service` starts when it appears;
    and a timer run that comes too early fails its `/mnt/pcloud` check and tries again five minutes later.
    This has not been seen across a boot yet.

## What to check

Status:
TODO | DONE

Run each and match the exact string:

- `mountpoint /mnt/encrypted` prints `/mnt/encrypted is a mountpoint`.
- `mountpoint /mnt/pcloud` prints `/mnt/pcloud is a mountpoint`.
- `findmnt --noheadings --output FSTYPE /mnt/pcloud` prints `fuse`.
- `pgrep --exact pcloudcc` prints at least one process number.
- `systemctl --user is-active pcloud.service` prints `active`.
- `systemctl --user is-enabled kopia-snapshot-all.timer` prints `enabled`.
- `systemctl --user is-active kopia-snapshot-all.timer` prints `active`.
- `systemctl --user list-timers kopia-snapshot-all.timer --no-pager`
  shows `kopia-snapshot-all.timer` with a `NEXT` timestamp within one minute right after enabling,
  and within the hour after a run.
- `systemctl --user show kopia-snapshot-all.service --property=Result --value` prints `success`.
  With `--property=ActiveState,ExecMainExitTimestamp`,
  it prints `ActiveState=inactive`
  and a non-empty `ExecMainExitTimestamp`.
- `journalctl --user --unit=kopia-snapshot-all.service --lines=100 --no-pager`
  contains `Created snapshot` and no `ERROR kopia/cli` line.
- `kopia repository status --json | jq --raw-output '.storage.type'` prints `filesystem`.
- `kopia snapshot list --all --show-identical --incomplete`
  lists every backed-up source with its newest snapshot timestamp from today's run.
  A source whose newest timestamp is older than today did not run or failed.
- `loginctl show-user "$(id -un)" --property=Linger` prints `Linger=yes`.
- `systemctl --user cat kopia-snapshot-all.service` contains `ExecStartPre=/usr/bin/mountpoint --quiet /mnt/pcloud`.

## Restore

Status:
TODO | DONE

These undo the Steps and return the system to its pre-step state.
They do not delete the preserved copies under `/mnt/encrypted/old-nvme-live-files-2026-11-28`,
the pCloud state directory `/mnt/encrypted/pcloud`,
the Kopia configuration,
the Kopia unit files,
or the snapshots already in the repository.

1.  Disable and stop the Kopia timer,
    with no reload of the user service manager:

    ```sh
    # disable the hourly snapshot timer; a plain disable reloads the manager, and --no-reload stops that
    systemctl --user disable --no-reload --now kopia-snapshot-all.timer
    ```

    Expected:
    no output.
    `systemctl --user is-enabled kopia-snapshot-all.timer` prints `disabled`.
    `systemctl --user is-active kopia-snapshot-all.timer` prints `inactive`.

2.  Stop the pCloud service:

    ```sh
    # finalize the client and unmount /mnt/pcloud
    systemctl --user stop pcloud.service
    ```

    Expected:
    no output.
    `systemctl --user is-active pcloud.service` prints `inactive`.
    `mountpoint /mnt/pcloud` prints `/mnt/pcloud is not a mountpoint` and exits with status 32.
    The unit's `ExecStop` and `ExecStopPost` run `finalize` and `fusermount -u /mnt/pcloud`.
    Then run `systemctl --user disable --no-reload pcloud.service`,
    which removes the two links,
    and expect `systemctl --user is-enabled pcloud.service` to print `disabled`.

3.  Remove the unit file:

    ```sh
    # ~/.config/systemd/user/pcloud.service
    rm ~/.config/systemd/user/pcloud.service
    ```

    Expected:
    no output and the file no longer exists.
    Run no `systemctl --user daemon-reload` after it:
    the manager lets go of a stopped unit without one,
    and a reload is what the Steps avoid.

4.  Remove the `~/.pcloud` symlink:

    ```sh
    # ~/.pcloud
    rm ~/.pcloud
    ```

    Expected:
    no output.
    `/mnt/encrypted/pcloud/data.db` still exists.

5.  Remove the empty mountpoint:

    ```sh
    # /mnt/pcloud
    sudo rmdir /mnt/pcloud
    ```

    Expected:
    no output and the directory no longer exists.

6.  Remove the dynamic linker configuration:

    ```sh
    # /etc/ld.so.conf.d/pcloudcc.conf
    sudo rm /etc/ld.so.conf.d/pcloudcc.conf
    ```

    Expected:
    no output and the file no longer exists.

7.  Rebuild the dynamic linker cache:

    ```sh
    # refresh the library cache after removing the config
    sudo ldconfig
    ```

    Expected:
    no output.
    `ldconfig --print-cache | grep --fixed-strings libpcloudcc_lib.so` prints nothing.

8.  Remove the installed client files:

    ```sh
    # /usr/local/bin/pcloudcc and /usr/local/lib/libpcloudcc_lib.so
    sudo rm /usr/local/bin/pcloudcc /usr/local/lib/libpcloudcc_lib.so
    ```

    Expected:
    no output and both files no longer exist.

9.  Remove the image the build made:

    ```sh
    # the image of Steps 2 to 4
    podman rmi localhost/pcloudcc
    ```

    Expected:
    the first line printed is `Untagged: localhost/pcloudcc:latest`.
    The cloned tree and the two copied files under `~/temp/agent/pcloud-console-client-build` are left;
    that folder is scratch and expires by itself a day after its last change.
    The database copied aside in step 8,
    `/mnt/encrypted/pcloud-database-before-the-source-built-client/`,
    is left too:
    put its `data.db` back over `/mnt/encrypted/pcloud/data.db` only when the new client changed that file and the old client is wanted again.

## What the owner has not decided and could

These are suggestions,
not requirements.
None changes a decision already recorded in the repository;
the checkout exclusion is deliberate and documented in the [checkout exclusion record][checkout exclusion].

### Where the Kopia repository lives

The Steps keep the previous location on pCloud.
Other locations the owner could choose,
with their mechanism,
storage and cost:

- **Keep pCloud through pcloudcc (the Steps).**
  Mechanism:
  pcloudcc mounts the pCloud account at `/mnt/pcloud` over FUSE,
  its SQLite database and cache stay in `~/.pcloud` (the symlink to `/mnt/encrypted/pcloud`)
  to give local read-after-write while uploading asynchronously,
  and Kopia stores a filesystem repository as ordinary files under the mount.
  What it stores and where:
  Kopia's encrypted packs,
  indexes and manifests stay in the pCloud folder;
  the client's database and cache stay on the encrypted drive at `/mnt/encrypted/pcloud`;
  Kopia's cache stays under `~/.cache/kopia`.
  Gives up:
  the unmaintained pCloud 2.0.1 console client pinned from the previous operating system,
  FUSE 2 and the loader configuration,
  (this page said until 2026-12-15 that the drive is unlocked by hand after each boot;
  it is not:
  `mount-860.service` unlocks and mounts it when the account's user manager starts),
  and one provider for the off-machine copy;
  the [Kopia missing pack repair](../troubleshooting/kopia-missing-pack-repair.md)
  found missing pack blobs with FUSE visibility consistent,
  though the root cause was not proven.
  Pro:
  keeps every existing snapshot and the configuration with no data movement.
- **Mount the existing pCloud account with rclone.**
  Mechanism:
  the installed rclone 1.76.1 already has a `pcloud:` remote;
  `rclone mount pcloud: /mnt/pcloud --daemon --vfs-cache-mode writes` exposes it over FUSE,
  and Kopia keeps its filesystem repository and configuration unchanged.
  What it stores and where:
  Kopia's files stay in the pCloud folder;
  rclone's VFS cache stores files written through the mount under the user cache directory
  or the directory named by `--cache-dir`,
  as `rclone mount --help` describes.
  Gives up:
  pcloudcc's local SQLite cache;
  the owner recorded rclone's VFS cache as unreliable and its rough edges in the
  [Kopia handover](../handover/kopia-pcloud-android.md);
  a FUSE mount and a user service for rclone remain (`rclone mount --help` says the mount runs
  in the foreground by default and `--daemon` detaches it).
  Pro:
  uses an installed,
  maintained tool and needs no old client binary.
- **Move the repository to a new bucket on the Garage S3 store.**
  Mechanism:
  Kopia's native S3 backend (`kopia repository create s3` or `connect s3`,
  whose flags include `--bucket`,
  `--endpoint`,
  `--access-key` and `--secret-access-key`)
  writes encrypted blobs directly to a bucket on the Garage S3 store the `garage:` rclone remote uses;
  `kopia repository sync-to s3` can copy the existing repository first if old history is to be kept.
  What it stores and where:
  repository blobs,
  indexes and manifests as S3 objects in the new bucket on the Coolify host;
  Kopia's configuration stays under `~/.config/kopia`
  and cache under `~/.cache/kopia`;
  no FUSE mount is needed.
  Gives up:
  the single-node Garage host becomes a shared failure domain with the `~/Plain` sync
  and holds the only off-machine Kopia copy unless another copy exists;
  old snapshots need the `sync-to` transfer (time and bandwidth) or are left behind;
  and a new bucket and its credentials must be created and maintained.
  Pro:
  a native Kopia backend with no FUSE mount,
  no abandoned client
  and no mount to keep up.
- **Move to a different S3-compatible provider.**
  Mechanism:
  the same Kopia S3 backend with another provider's endpoint and bucket
  (`kopia repository connect s3 --help` lists `--endpoint`,
  `--bucket` and the key flags),
  with `kopia repository sync-to s3` to copy old blobs or a fresh repository.
  What it stores and where:
  the encrypted repository objects at that provider;
  Kopia's configuration and cache stay local as in the Garage option.
  Gives up:
  a new account,
  credentials and ongoing cost;
  a second off-machine vendor to monitor;
  and the same history transfer or fresh start.
  Pro:
  a failure domain independent of both pCloud and the Garage host.

Ranking:
pcloudcc on pCloud > Garage S3 bucket > another S3 provider > rclone mount.
Keep pCloud through pcloudcc ranks first because it restores the existing repository and history
with no data movement using the preserved client;
a Garage S3 bucket ranks next because it removes FUSE and the old client at the cost of a new bucket
and moving history onto the same host as the `~/Plain` sync;
a different S3-compatible provider ranks next because it removes the shared Garage failure domain
at the cost of a new paid account and the same history move;
rclone mount ranks last because it puts Kopia's storage contract on a VFS cache
the owner already recorded as unreliable,
without a gain over the Steps beyond using an installed binary.

### Whether the checkout gets an off-machine copy

Mechanism:
the checkout's Kopia policy has manual scheduling and an ignore wildcard,
so `snapshot create --all` skips it and an explicit snapshot of the checkout produces an empty copy;
its newest snapshot ended 2026-11-09T05:04:08Z and the Garage sync covers only `~/Plain`.
Keeping the exclusion gives up any off-machine copy of current checkout edits.
Adding the checkout would need a separate repository source or a service that snapshots it explicitly,
and the [checkout exclusion record][checkout exclusion]
notes that changing one file rule with `policy set` can clear the manual setting in this build.
Adding it stores the checkout tree in the repository and grows the hourly upload by the checkout's size,
and reverses a deliberate exclusion.
The owner has not chosen whether to add it.

### Three sources whose folders are gone

Settled by the session on 2026-12-15,
with the owner's veto open.
The first run under this operating system backed up six of the ten sources and failed on three whose folders do not exist:

- `/var/mnt/encrypted/Archive`,
  which is the file `Archive.sqfs` on the same drive now;
- the place `~/Plain` had on the previous operating system;
- a temporary folder of an application that was installed another way there.

The tenth is the checkout,
left out on purpose.

Each of the three now has the policy `manual`,
so `snapshot create --all` passes over it.
Its snapshots stay in the repository and can be restored.
To undo it for one:
`kopia policy set --manual=false <account>@<host>:<path>`,
the name `kopia snapshot list --all` prints.

One missing source costs more than itself:
Kopia runs its maintenance only after a command that ended without an error
([`cli/app.go`](https://github.com/kopia/kopia/blob/v0.23.1/cli/app.go#L523-L529)),
so no maintenance ran from 2026-11-12,
the day `Archive` went missing,
until the sources were set aside.

What it gives up:
changes made to the archive after its snapshot of 2026-11-12T22:01Z,
if any,
have no off-machine copy.
`Archive.sqfs` itself is not backed up.

[checkout exclusion]: ../troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
