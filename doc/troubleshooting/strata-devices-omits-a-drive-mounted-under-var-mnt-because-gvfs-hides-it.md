# Strata 1.2.2 shows no Devices row for the 860 drive at `/var/mnt/encrypted`, because GVfs 1.62.0 hides mounts outside `$HOME`, `/media` and `/run/media/$USER`

Status:
cause found,
and the workaround "Add `x-gvfs-show` to the unit's mount line" applied at the owner's choice on 2026-12-08T11:11:23-05:00;
GIO now lists the drive's volume and mount,
and the owner saw its row in Strata's Devices section.
The drive then moved to `/mnt/encrypted` at the owner's choice on 2026-12-08T12:16:44-05:00
(section "Moved to `/mnt` on 2026-12-08").
Unapproved and non-final.
Investigated on 2026-12-08 by a Claude Code session;
nobody else has checked this.
The question put was whether AppArmor hides the drive from Strata;
it does not,
as the section "Why AppArmor is not the cause" shows.

## Symptom

Strata's sidebar section Devices has no row for the Samsung SSD 860 EVO 4TB (`/dev/sda`),
although the drive is unlocked as `/dev/mapper/crypt_sda` and mounted
(`findmnt --real`,
2026-12-08T10:20:14-05:00):

```text
└─/var/mnt/encrypted  /dev/mapper/crypt_sda  btrfs  rw,noatime,compress=zstd:3,ssd,discard=async,space_cache=v2,user_subvol_rm_allowed,subvolid=5,subvol=/
```

GIO,
which Strata asks for its device list,
knows the drive but offers no volume and no mount on it.
From `gio mount --list --detail`,
with the icon lines cut:

```text
Drive(2): Samsung SSD 860 EVO 4TB
  Type: GProxyDrive (GProxyVolumeMonitorUDisks2)
  ids:
   unix-device: '/dev/sda'
  is_removable=0
  is_media_removable=0
  has_media=1
  can_eject=0
  start_stop_type=shutdown
  sort_key=00coldplug/00fixed/sd____a
```

The NVMe system drive in the same listing has a `Volume(0): zpcachyos` entry under it;
the Samsung drive has neither a `Volume` nor a `Mount` entry,
and no `Mount` entry anywhere in the listing names `/var/mnt/encrypted`.

Nothing refuses the folder itself to Strata:
the Strata process runs unconfined
(`/proc/<pid>/attr/current` reads `unconfined`) and `/var/mnt/encrypted` is mode 777.
Opening it by path inside Strata was not tried in this session.

## Root cause

1.  `mount-860.service` mounts the drive itself,
    and `/etc/fstab` has no line for `/var/mnt/encrypted`.
    The unit's mount line,
    from `systemctl cat mount-860.service`:

    ```bash
    # /etc/systemd/system/mount-860.service (ExecStart, one line of it)
    mount -o compress=zstd:3,noatime,user_subvol_rm_allowed,discard=async /dev/mapper/crypt_sda /var/mnt/encrypted
    ```

    The section "What this machine runs since 2026-11-28T01:50:27-05:00" of
    [the migration runbook](../runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md)
    records that the planned fstab line was never added.

1.  GVfs's udisks2 volume monitor decides by mount path whether a mount is shown,
    in `should_include()`
    ([`gvfsudisks2volumemonitor.c:848-918`][gvfs-should-include]):

    ```c
    // monitor/udisks2/gvfsudisks2volumemonitor.c (gvfs 1.62.0), lines 858 to 914, shortened
      /* The x-gvfs-show option trumps everything else */
      if (options != NULL)
        {
          value = gvfs_udisks2_utils_lookup_fstab_options_value (options, "x-gvfs-show");
          if (value != NULL) { ret = TRUE; goto out; }
          /* x-gvfs-hide returns FALSE the same way */
        }
      /* Never display internal mountpoints */
      if (g_unix_is_mount_path_system_internal (mount_path))
        goto out;
      /* Check home dir */
      if (g_str_has_prefix (mount_path, home_dir) && mount_path[strlen (home_dir)] == G_DIR_SEPARATOR)
        { ret = TRUE; goto out; }
      /* Display mounts that are direct descendants of /media/ resp. /run/media/,
       * or mounts with /media/$USER/ resp. /run/media/$USER/ prefix.
       */
      p = mount_path;
      if (g_str_has_prefix (p, "/run/"))
        p += sizeof ("/run") - 1;
      if (g_str_has_prefix (p, "/media/"))
        { /* TRUE for /media/<name> and /media/$USER/... */ }
     out:
      return ret;
    ```

    `ret` starts as `FALSE`.
    For `/var/mnt/encrypted` no option carries `x-gvfs-show`
    (with no fstab line,
    the options are the mount table's own),
    and the path is neither under the home folder nor under `/media` or `/run/media`,
    so the answer is `FALSE`.

1.  That one answer hides the mount and the volume both.
    Mounts that fail it are skipped
    ([`gvfsudisks2volumemonitor.c:1850-1857`][gvfs-update-mounts]):

    ```c
    // monitor/udisks2/gvfsudisks2volumemonitor.c (gvfs 1.62.0), lines 1850 to 1857
      /* skip mounts we want to ignore - we do it here so we get to reevaluate
       * on the next update whether they should still be ignored
       */
      g_hash_table_iter_init (&iter, mount_entries);
      while (g_hash_table_iter_next (&iter, NULL, &value))
        {
          GUnixMountEntry *mount_entry = value;
          if (should_include_mount (monitor, mount_entry, mount_points_by_path))
    ```

    and a LUKS volume is judged by its unlocked block's mount points
    ([`gvfsudisks2volumemonitor.c:1118-1127`][gvfs-cleartext],
    [`gvfsudisks2volumemonitor.c:1147-1152`][gvfs-volume-mount-points]):

    ```c
    // monitor/udisks2/gvfsudisks2volumemonitor.c (gvfs 1.62.0), lines 1118 to 1126 and 1147 to 1152, shortened
      /* show encrypted volumes... */
      if (g_strcmp0 (udisks_block_get_id_usage (block), "crypto") == 0)
        {
          cleartext_block = udisks_client_get_cleartext_block (monitor->client, block);
          if (cleartext_block != NULL)
            {
              ret = should_include_volume (monitor, cleartext_block, mount_entries, mount_points_by_path, TRUE);
      /* ... */
      /* Check should_include_mount() for all mount points, if any - e.g. if a volume
       * is mounted in a place where the mount is to be ignored, we ignore the volume
       * as well
       */
      if (!should_include_volume_check_mount_points (monitor, block, mount_entries, mount_points_by_path))
        goto out;
    ```

    The drive object is kept regardless of content,
    which is why `gio mount --list` still names the Samsung drive.

1.  Strata 1.2.2 builds Devices from GIO's volumes,
    GIO's mounts that have no listed volume,
    and locked drives that have no volume
    ([`src/ui/window/sidebar_devices.rs:47-57`][strata-append-devices]):

    ```rust
    // src/ui/window/sidebar_devices.rs (strata v1.2.2), lines 47 to 57
        pub(super) fn append_devices(self: &Rc<Self>) {
            let volumes = self.volume_monitor.volumes();
            let mounts = self.mounts_without_volumes(&volumes);
            let password_drives =
                orphaned_password_drives(&volumes, &self.volume_monitor.connected_drives());
            let listed = volumes
                .iter()
                .filter(|volume| !self.hides_volume(volume))
                .count()
                + mounts.len()
                + password_drives.len();
    ```

    A drive with no volume gets a row only when it starts and stops by password
    ([`src/ui/window/devices.rs:798-803`][strata-password-drive]):

    ```rust
    // src/ui/window/devices.rs (strata v1.2.2), lines 798 to 803
    pub(super) fn should_list_orphaned_password_drive(
        start_stop: gio::DriveStartStopType,
        volume_covers_identity: bool,
    ) -> bool {
        start_stop == gio::DriveStartStopType::Password && !volume_covers_identity
    }
    ```

    The Samsung drive's `start_stop_type` is `shutdown`,
    so it gets no row,
    and with no volume and no mount from GIO nothing else stands for it.

    Once GIO offers the drive as a mounted volume,
    nothing in Strata 1.2.2 drops it:
    `hides_volume` first asks `gio_volume_is_system_held`,
    which answers false for any volume that has a mount
    ([`src/ui/window/gio_devices.rs:50-59`][strata-system-held]):

    ```rust
    // src/ui/window/gio_devices.rs (strata v1.2.2), lines 50 to 54
    /// An unmounted volume the system holds cannot be mounted, so it gets no row.
    pub(super) fn gio_volume_is_system_held(volume: &gio::Volume) -> bool {
        if volume.get_mount().is_some() {
            return false;
        }
    ```

1.  Strata chose to follow GIO here.
    Issue [#532][strata-532] asked,
    in its reporter's words under "Expected behavior",
    that "[Devices should reflect exactly what the desktop's volume-monitor backend reports][strata-532]";
    pull request #536 closed it as completed,
    and Strata 1.2.2's `append_devices` has no raw `/proc/self/mountinfo` fallback.
    Issue [#2066][strata-2066] asked for an exception for a VeraCrypt volume mounted under `/mnt`,
    the same shape as this drive,
    and its reporter closed it after mounting under `/run/media`:
    "[Mounting under `/run/media` works as a workaround][strata-2066]".

### Why AppArmor is not the cause

AppArmor was the first guess,
and the machine runs apparmor.d's full policy,
so it was checked before anything else:

- The Strata process is unconfined:
  `/proc/<pid>/attr/current` reads `unconfined`.
- The GVfs and udisks processes are confined:
  `gvfs-udisks2-volume-monitor (enforce)`,
  `gvfsd (enforce)`,
  `udisksd (complain)`.
- Before the probe ran,
  no line in `/var/log/audit/audit.log` through `audit.log.4` named any of those three profiles.
  The oldest kept record is at 2026-12-06T19:48:13-05:00,
  and the log was recording denials at the time of the search:
  the probe's `mke2fs` and `losetup` denials
  (section "What does not work") appeared in it within seconds.
- The logs do not reach back to the monitor's start
  (systemd's `ActiveEnterTimestamp` for `gvfs-udisks2-volume-monitor.service` is 2026-12-02T23:22:23-05:00),
  so a denial at its start is not excluded by the logs.
  It is excluded by the mechanism:
  the monitor's profile
  (`/etc/apparmor.d/gvfs-udisks2-volume-monitor`) allows `/etc/fstab r`,
  `@{run}/mount/utab r`
  and `owner @{PROC}/@{pid}/mountinfo r`,
  and the probe in the section "Verification" shows the same monitor listing and hiding a mount by its path alone.
- The probe then produced the only such lines.
  Each time a mount under `/var/mnt` was shown
  (arm C at 2026-12-08T10:29:01-05:00 and the remount check at 10:39:05),
  the monitor was refused reading the mount's folder,
  in a burst of 26 lines like this one:

  ```text
  apparmor="DENIED" operation="open" class="file" profile="gvfs-udisks2-volume-monitor" name="/var/mnt/gvfs-probe/" pid=2525181 comm="gvfs-udisks2-vo" requested_mask="r" denied_mask="r" fsuid=1000 ouid=0
  ```

  GIO listed the mount both times all the same,
  so the refusal hides nothing.
  The 860 drive is dropped before the monitor reads its folder,
  which is why no such line names `/var/mnt/encrypted`.

## Verification

### Versions

- `strata-bin` 1.2.2-1 (AUR binary package),
  source read at tag `v1.2.2`,
  commit `ed544cf3bbb3968299ed8223148a65823739d48f`.
- `gvfs` 1.62.0-3,
  source read at tag `1.62.0`,
  commit `046d5423ef100255f554eff84388f8ba765a2182`.
- `glib2` 2.90.2-1.1,
  `udisks2` 2.12.0-1.1,
  `apparmor.d-git` v0.4916.0.r38.g4c4fec7-1,
  kernel 7.3.6-3-cachyos.

### Harness

The probe mounts one small `tmpfs` at three places in turn and asks GIO what it lists.
Only the mount path and one option change between the arms.
It needs `sudo`,
makes two empty folders,
and removes them,
the mounts,
and `/run/media/user` when it made that folder.

```bash
# a shell on the machine; prints each arm's mount and what gio lists for it
created=0; [ -d /run/media/user ] || created=1
sudo mkdir --parents /run/media/user/gvfs-probe /var/mnt/gvfs-probe
show() { echo "== $1"; findmnt --noheadings --output TARGET,FSTYPE,OPTIONS --target "$2"; echo "-- gio:"; gio mount --list 2>&1 | rg --fixed-strings 'gvfs-probe' || echo '(gio lists no mount for the probe)'; }
arm() { label=$1; target=$2; shift 2; if sudo mount --types tmpfs --options size=1M "$@" gvfsprobe "$target"; then sleep 3; show "$label" "$target"; sudo umount "$target"; sleep 2; else echo "== $label: mount failed"; fi; }
arm 'ARM A /run/media/user/gvfs-probe' /run/media/user/gvfs-probe
arm 'ARM B /var/mnt/gvfs-probe' /var/mnt/gvfs-probe
arm 'ARM C /var/mnt/gvfs-probe with x-gvfs-show' /var/mnt/gvfs-probe --options x-gvfs-show
sudo rmdir /var/mnt/gvfs-probe /run/media/user/gvfs-probe
[ "$created" = 1 ] && sudo rmdir /run/media/user
```

Its output on 2026-12-08 at 10:28 to 10:29 (-05:00):

```text
== ARM A /run/media/user/gvfs-probe
/run/media/user/gvfs-probe tmpfs rw,relatime,size=1024k,inode64,huge=advise
-- gio:
Mount(0): gvfs-probe -> file:///run/media/user/gvfs-probe
== ARM B /var/mnt/gvfs-probe
/var/mnt/gvfs-probe tmpfs rw,relatime,size=1024k,inode64,huge=advise
-- gio:
(gio lists no mount for the probe)
== ARM C /var/mnt/gvfs-probe with x-gvfs-show
/var/mnt/gvfs-probe tmpfs rw,relatime,size=1024k,inode64,huge=advise
-- gio:
Mount(0): gvfs-probe -> file:///var/mnt/gvfs-probe
```

A second check at 2026-12-08T10:39:05-05:00 mounted the same `tmpfs` at `/var/mnt/gvfs-probe` with no options
(`(gio lists no mount for the probe)`),
then ran `sudo mount --options remount,x-gvfs-show /var/mnt/gvfs-probe` on it
(`Mount(0): gvfs-probe -> file:///var/mnt/gvfs-probe`).

Afterwards `findmnt` listed no `gvfs-probe` mount,
and `/run/media` and `/var/mnt` held only what they held before.
Arm C shows that `x-gvfs-show` given on the `mount` command line,
with no fstab line,
is enough for GVfs:
the option is not in the kernel's options that `findmnt` prints,
yet the monitor saw it.

### Mounts GIO lists

- A `tmpfs` at `/run/media/user/gvfs-probe` (arm A).
- A `tmpfs` at `/var/mnt/gvfs-probe` mounted with `--options x-gvfs-show` (arm C).
- The same `tmpfs` mounted plain and then remounted with `--options remount,x-gvfs-show`.
- Read in `should_include()` but not run here:
  a mount under the home folder,
  a direct child of `/media` or `/run/media`,
  and a path whose fstab line carries `x-gvfs-show`.

### Mounts GIO hides

- A `tmpfs` at `/var/mnt/gvfs-probe` with no options (arm B).
- The 860 drive's Btrfs at `/var/mnt/encrypted`,
  mounted by `mount-860.service` (the symptom).

## Verified workarounds

### Add `x-gvfs-show` to the unit's mount line

The unit that owns the mount gets the option GVfs reads:

```diff
# /etc/systemd/system/mount-860.service
-  if mount -o compress=zstd:3,noatime,user_subvol_rm_allowed,discard=async /dev/mapper/crypt_sda /var/mnt/encrypted; then \
+  if mount -o compress=zstd:3,noatime,user_subvol_rm_allowed,discard=async,x-gvfs-show /dev/mapper/crypt_sda /var/mnt/encrypted; then \
```

then `sudo systemctl daemon-reload`.
It takes effect the next time the unit mounts the drive.
To see the row before that without unmounting,
`sudo mount -o remount,x-gvfs-show /var/mnt/encrypted` gives the live mount the option;
the same remount made GIO list the `tmpfs` probe,
and it has not been run on the drive.

The monitor's AppArmor profile then needs to read the folder,
or it logs a burst of refusals for `/var/mnt/encrypted/` each time the mount list changes,
as it did for the probe:

```text
# /etc/apparmor.d/local/gvfs-udisks2-volume-monitor
/var/mnt/*/ r,
```

then `sudo apparmor_parser --replace /etc/apparmor.d/gvfs-udisks2-volume-monitor`.
The rule lets the monitor list the names in each folder directly under `/var/mnt`,
nothing deeper and no file contents;
it has not been applied.
Once applied,
it belongs in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.

How far it is verified:
arm C and the remount check prove the GIO side on a `tmpfs`,
and Strata 1.2.2 keeps any mounted volume (step four of the root cause).

#### Applied on 2026-12-08T11:11:23-05:00

The owner chose this workaround.
The unit's line was changed with `sed`,
`systemctl daemon-reload` exited 0,
the local AppArmor file was written new
(it did not exist) with the rule and a comment naming the refusal,
`apparmor_parser --replace /etc/apparmor.d/gvfs-udisks2-volume-monitor` exited 0,
`apparmor_parser --preprocess` of the profile shows `/var/mnt/*/ r,`,
and `mount --options remount,x-gvfs-show /var/mnt/encrypted` exited 0 with the kernel's mount options unchanged.
`gio mount --list --detail` then listed,
with the icon lines cut:

```text
Drive(2): Samsung SSD 860 EVO 4TB
  start_stop_type=shutdown
  Volume(0): encrypted_storage
    ids:
     class: 'device'
     unix-device: '/dev/dm-2'
    can_mount=0
    can_eject=0
    Mount(0): encrypted_storage -> file:///var/mnt/encrypted
      can_unmount=1
      can_eject=0
```

The audit log holds no line for the monitor's profile after the change;
its newest such line is the remount check's at 2026-12-08T10:39:05-05:00.
The owner then saw the row in Strata's Devices section.
To undo:
remove `,x-gvfs-show` from the unit's line,
run `sudo systemctl daemon-reload`,
and delete `/etc/apparmor.d/local/gvfs-udisks2-volume-monitor` and reload the profile
(that file was already deleted after the move to `/mnt`);
the live mount keeps the option until the drive is next mounted.

#### Moved to `/mnt` on 2026-12-08

The drive sat at `/var/mnt/encrypted` because it came from Bazzite,
an ostree system where `/mnt` is a link to `/var/mnt`
(ostree's "[Adapting existing mainstream distributions](https://ostreedev.github.io/ostree/adapting-existing/#:~:text=%2Fmnt%20%E2%86%92%20%2Fvar%2Fmnt)" lists `/mnt` → `/var/mnt`),
and `mount-860.service` was copied over on 2026-11-28 with only the drive name changed.
A move to `/mnt` changes nothing for GVfs,
whose `should_include()` has no `/mnt` case,
so `x-gvfs-show` stays.
It changes AppArmor:
apparmor.d's `@{MOUNTS}` holds `/mnt/*/` and not `/var/mnt`,
which is why the gvfs monitor and the session bus each needed a local rule.

At 2026-12-08T12:16:44-05:00,
with no process holding a file or working folder on the drive,
`systemctl stop mount-860.service` unmounted it and closed `crypt_sda`;
`sed` changed all seven `/var/mnt/encrypted` in the unit to `/mnt/encrypted`;
the empty `/var/mnt/encrypted` folder became a link to `/mnt/encrypted`;
and `systemctl start mount-860.service` unlocked the drive and mounted it there with the same options.
GIO then listed `Mount(0): encrypted_storage -> file:///mnt/encrypted`.
The gvfs monitor's local rule was removed
(section "Two `/var/mnt` rules leave and two follow the 860 drive to `/mnt/encrypted`" of
[`cachyos-apparmor-enforcement-workload-tuning.md`](cachyos-apparmor-enforcement-workload-tuning.md)):
a `tmpfs` shown under `/mnt` then logged no refusal,
and the same `tmpfs` under `/var/mnt` logged the 26-line burst again.
At 2026-12-08T12:28:36-05:00 the unit was stopped and started once more with its new text,
so its `ExecStop` unmounted `/mnt/encrypted` and closed `crypt_sda`,
and its `ExecStart` mounted the drive there again;
the audit log gained no refusal for `umount`,
`cryptsetup`,
`mount`,
the gvfs monitor or `dbus-session`.
The owner saw Strata's row before the move and again after it (2026-12-08T12:33-05:00);
no boot has been watched with the new unit.

Tradeoffs:

- The drive then shows in every program that uses GIO
  (GTK file choosers and file managers),
  not only Strata.
- A Devices row can offer actions on the mount.
  GIO reports `can_eject=0` for the drive;
  whether Strata offers Unmount for a mount that root made was not checked.
  An unmount through udisks would leave `crypt_sda` open and the unit still `active`,
  which the unit's own `ExecStop` would not.
- Step `m1a-unit-edit` of [the 860 guided runner](../runbook/repository-on-the-860-drive-guided-runner.md)
  edits this same line and refuses any other change;
  it has already run on this machine,
  but a rerun would meet the new text.
- The AppArmor rule widens the monitor's reach past `@{MOUNTS}`
  (`/etc/apparmor.d/tunables/multiarch.d/system`:
  `/media`,
  `/run/media/$USER` and `/mnt`) to the folders under `/var/mnt`.

### Pin the folder in Strata

Open `/var/mnt/encrypted` in Strata and choose "Pin to sidebar" from a folder's context menu
(or press `p`);
Strata 1.2.2 keeps pins in `~/.config/gtk-3.0/bookmarks`
(`crates/strata-fs/src/adapters/bookmarks.rs`,
`pinned_places_path`).
Not run in this session;
the reporter of #2066 lists it as working.

Tradeoffs:
the row is under Pinned,
not Devices;
it shows no mounted state,
and it stays when the drive is not mounted,
leading to the empty folder underneath.

## What does not work

- Expecting Strata to list the bare drive:
  GIO does list `Drive(2)`,
  but Strata 1.2.2 lists a drive with no volume only when its start-stop type is `Password`
  (step four of the root cause).
- Mounting under `/run/media/user` instead:
  arm A shows GIO would list it,
  but every path on this machine that names `/var/mnt/encrypted`
  (the repository folder and the build folders the runbooks set up there) would stop resolving.
  Not tried on the drive.
- A loop-image probe in place of `tmpfs`:
  apparmor.d's `mke2fs` and `losetup` profiles refuse an image under `~/temp/agent`
  (they allow `@{user_img_dirs}`,
  which is `~/.img`):

  ```text
  apparmor="DENIED" operation="open" class="file" profile="mke2fs" name="/home/user/temp/agent/strata-sata-ssd-missing-from-sidebar-2026-12-08/probe.img" comm="mkfs.ext4" requested_mask="r" denied_mask="r"
  apparmor="DENIED" operation="open" class="file" profile="losetup" name="/home/user/temp/agent/strata-sata-ssd-missing-from-sidebar-2026-12-08/probe.img" comm="losetup" requested_mask="wr" denied_mask="wr"
  ```

  No rule was added for this,
  since a `tmpfs` answers the same question.
- GNOME GitLab permalinks:
  `agent-browser` was served the site's bot check instead of the file,
  so the gvfs links in this page point at GNOME's GitHub mirror at the same commit.

## Upstream filing decision

Decided on 2026-12-08:
nothing is filed,
and nothing is posted to an existing thread.

`.out-of-scope/` holds no entry for Strata or GVfs,
so the checks ran.

1.  Upstream's fault:
    no.
    GVfs does what `should_include()` says and offers `x-gvfs-show` for exactly this case;
    Strata does what #532 asked for.
1.  Can upstream fix it:
    Strata could add a fallback,
    so this would hold,
    but constraint one already fails.
1.  Supported use case:
    a system mount outside GVfs-visible paths is the case #532 asked to hide and #1209 scopes to network shares only.
1.  Contribution welcome:
    not checked,
    as there is nothing to contribute.
1.  Likely to fix:
    no.
    #532's request is what Strata 1.2.2 does,
    and #2066,
    the same request for an encrypted local volume,
    was closed by its reporter with the `/run/media` workaround.
1.  Prototype:
    none;
    there is no upstream defect to prototype.

Duplicate search on 2026-12-08 with `gh search issues --repo lgse/strata`,
terms `mnt`,
`drive not shown sidebar` and `x-gvfs-show`;
these match:

- #2066,
  closed as not planned.
- #1209,
  open,
  for network shares only.
- #532,
  closed as completed.

The finding that `x-gvfs-show` on the `mount` command line is enough would be new to #2066,
but that thread is closed by its own reporter and asks nothing,
so a comment would advance nothing.

[gvfs-should-include]: https://github.com/GNOME/gvfs/blob/046d5423ef100255f554eff84388f8ba765a2182/monitor/udisks2/gvfsudisks2volumemonitor.c#L848-L918
[gvfs-update-mounts]: https://github.com/GNOME/gvfs/blob/046d5423ef100255f554eff84388f8ba765a2182/monitor/udisks2/gvfsudisks2volumemonitor.c#L1850-L1857
[gvfs-cleartext]: https://github.com/GNOME/gvfs/blob/046d5423ef100255f554eff84388f8ba765a2182/monitor/udisks2/gvfsudisks2volumemonitor.c#L1118-L1127
[gvfs-volume-mount-points]: https://github.com/GNOME/gvfs/blob/046d5423ef100255f554eff84388f8ba765a2182/monitor/udisks2/gvfsudisks2volumemonitor.c#L1147-L1152
[strata-append-devices]: https://github.com/lgse/strata/blob/ed544cf3bbb3968299ed8223148a65823739d48f/src/ui/window/sidebar_devices.rs#L47-L57
[strata-system-held]: https://github.com/lgse/strata/blob/ed544cf3bbb3968299ed8223148a65823739d48f/src/ui/window/gio_devices.rs#L50-L59
[strata-password-drive]: https://github.com/lgse/strata/blob/ed544cf3bbb3968299ed8223148a65823739d48f/src/ui/window/devices.rs#L798-L803
[strata-532]: https://github.com/lgse/strata/issues/532#:~:text=Devices%20should%20reflect%20exactly%20what
[strata-2066]: https://github.com/lgse/strata/issues/2066#:~:text=works%20as%20a%20workaround
