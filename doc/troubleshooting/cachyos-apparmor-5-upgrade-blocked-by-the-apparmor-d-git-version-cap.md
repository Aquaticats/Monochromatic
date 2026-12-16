# CachyOS full upgrade to AppArmor 5.0.2 is blocked by the `apparmor.d-git` packages' `apparmor<5.0.0` cap

Status at 2026-12-15T06:52:48-05:00:
agent-written by Claude Code,
not reviewed by the owner.
The owner's request was "Resolve this" with the failed `arch-update` output.
Claude Code rehearsed the repair in containers,
then ran it on this machine.
The owner was not asked before the change from the `-git` packages to the ones without `-git`,
and chose "Keep release packages" when asked at 2026-12-15T06:56-05:00.
The owner rebooted at 2026-12-15T07:01-05:00,
and the boot passed (see "The first boot on AppArmor 5").

## Symptom

`arch-update` (which runs `pacman -Syu`) stops before changing anything:

```text
error: failed to prepare transaction (could not satisfy dependencies)
:: installing apparmor (5.0.2-2) breaks dependency 'apparmor<5.0.0' required by apparmor.d-base-git
:: installing apparmor (5.0.2-2) breaks dependency 'apparmor<5.0.0' required by apparmor.d-tools-git
```

Every other pending package waits behind it.

After the upgrade,
with no local rules,
programs that ran unconfined before can fail:

```text
curl: (23) client returned ERROR on write of 8192 bytes
/usr/bin/tar: setxattrat: Cannot set 'security.capability' extended attribute for file 'c': Operation not permitted
/usr/bin/tar: n: Cannot mknod: Operation not permitted
```

`tar` also drops setgid bits with exit status 0 and no message.

## Root cause

Arch `extra` moved to `apparmor` 5.0.2-2 while the CachyOS `apparmor.d-git` packages still came from a recipe for AppArmor 4.

- The installed `apparmor.d-base-git` and `apparmor.d-tools-git` `v0.4917.0.r0.g7897177-1` (built 2026-12-08)
  depend on `apparmor>=4.1.3` and `apparmor<5.0.0`.
- The AUR recipe changed to `apparmor>=5.0.0` and `apparmor<6.0.0` [on 2026-12-11T00:40:14+01:00][aur-commit].
  The AUR shows automated browsers a challenge page,
  so this was read from the commit's patch with `curl`.
- CachyOS builds its `-git` packages [in batches from the AUR][cachyos-batch],
  and the package database of 2026-12-14 still carries the build of 2026-12-08.
- CachyOS had already rebuilt the same profiles without `-git`:
  `apparmor.d`,
  `apparmor.d-base` and `apparmor.d-tools` `0.4918.0-2` (built 2026-12-14) accept AppArmor 5.
  They declare no `Replaces`,
  so pacman never offers them.

### A second gap behind the first: three profiles end up only as `.pacnew`

AppArmor 5 ships its own `dig`,
`free` and `nslookup` profiles,
so `apparmor.d` [drops its copies when built for AppArmor 5][drop-list]:

```go
// cmd/prebuild/configure.go:102
if p.Version >= 5.0 {
	remove := []string{
		// Direct upstream contributed profiles, similar to ours, so we drop ours
		"profiles-a-f/dig",
		"groups/procps/free",
		"profiles-m-r/nslookup",
```

In one transaction,
two correct steps then leave no active file:

1.  `aa-install` had written `/etc/apparmor.d/dig`,
    `free` and `nslookup`,
    which no package owned.
    pacman finds them in the way of files the `apparmor` package marks as configuration,
    and [saves its own as `.pacnew`][pacman-config-files].
2.  The `aa-install` hook then [deletes the files it installed earlier and no longer ships][stale-removal]:

    ```go
    // cmd/aa-install/tools.go:187
    for old := range previous {
    	target := targetDir.Join(old)
    	if _, err := target.Lstat(); err == nil {
    		if err := target.RemoveAll(); err != nil {
    ```

The old policy stays in the kernel until a reboot,
so the loss shows only after the next boot,
when the three programs would start unconfined.

### A third gap: AppArmor 5 confines programs that ran unconfined

The `apparmor` package itself brings new enforcing profiles.
Those for programs installed here are `alsamixer`,
`curl`,
`gs`,
`locale`,
`lsof`,
`notify-send`,
`qpdf`,
`ssh-keyscan` and `tar`.
Profiles attach by path,
so they also confine `/usr/bin/curl` and `/usr/bin/tar` inside rootless containers.

- `curl` may write only under home directories and `/tmp`,
  and may connect only to sockets there.
  `curl --output /usr/local/bin/…` in a container build fails.
- `tar` lacks three capabilities:
  `fsetid` (keeps setgid bits),
  `setfcap` (restores file capabilities) and `mknod` (creates device nodes).
- `ssh-keyscan -f` cannot read its host list.

### Readings that were wrong

- "The three files will abort the upgrade with `exists in filesystem`."
  They are configuration files of the `apparmor` package,
  so pacman writes `.pacnew` and goes on.
- "Naming `apparmor.d` does not help,
  because `pacman --print` still fails."
  `--print` never asks the conflict questions,
  so it cannot remove the `-git` packages.
  The real transaction asks,
  and succeeds.
- "Cached policy differs from a fresh compile,
  so the boot cache is stale."
  That compared `apparmor_parser --stdout` with cache files.
  The two differ for some profile files even when nothing is stale.
  Comparing two caches written by the parser showed no difference.

## Verification

Versions:
`pacman` 7.1.0,
`apparmor` 4.1.8-2.1 to 5.0.2-2,
kernel `7.3.8-1-cachyos`,
`apparmor.d` source tag `v0.4918.0`.

### Rehearsal in throwaway containers

The containers ran `docker.io/cachyos/cachyos-v4:latest` with copies of this machine's package database,
`/etc/apparmor` and `/etc/apparmor.d`.

Fails:

- `pacman -Su`:
  the two errors under "Symptom".
- `pacman -Su --print apparmor.d`:
  the same two errors.

Works:

- `pacman -Su apparmor.d`,
  answering yes to each removal of a `-git` package:
  the whole upgrade resolves.
- `pacman -Su --ignore apparmor`:
  the rest of the upgrade resolves and AppArmor stays at 4.1.8.
- All 1,778 enabled profile files compile with parser 5.0.2 against this machine's saved kernel features.
  That is every profile `apparmor.d` ships (`aa-install --all`),
  more than this machine installs,
  with the custom `gh` and `helium` and every `local/` addition included.
  A deliberately broken profile failed in the same run.

A container cannot show policy loading or a boot.

### On this machine

- `pacman` exited 0,
  `pacman -Qu` prints nothing and `pacman -Dk` finds no database error.
- `aa-install --status`:
  mode `enforce`,
  710 profiles,
  0 drifted,
  0 missing.
- `/etc/apparmor/modes`,
  `/etc/apparmor/parser.conf`,
  `/etc/apparmor.d/gh`,
  `/etc/apparmor.d/helium` and `/etc/apparmor.d/local/` equalled an archive made before the upgrade.
  `parser.conf.pacnew` differed only in comments and in the settings this machine changes,
  so it was deleted.
- The kernel lists `dbus-system`,
  `dbus-session`,
  `git`,
  `gh`,
  `helium`,
  `zed`,
  `dig`,
  `free` and `nslookup` as `enforce`.
  `dbus-system` matters most:
  without it the desktop does not start
  (see [the missing-profile boot failure](cachyos-apparmor-missing-dbus-profile-boot-failure.md)).
- All 847 files of the early-boot cache `/etc/apparmor/earlypolicy/` equal those of a cache written afresh by the new parser.

### The first boot on AppArmor 5

Read at 2026-12-15T07:05:15-05:00,
after the owner's reboot:

- `dbus-broker` runs as `dbus-system (enforce)`,
  the Plasma session started and no system or user unit is listed as failed.
- `apparmor.service` took 228 ms.
- The kernel holds 722 enforcing profiles,
  the same number as after the upgrade.
  `dig`,
  `free` and `nslookup` are among them,
  and so are the profiles with the new local rules.
- `aa-install --status`:
  710 profiles,
  0 drifted,
  0 missing.
- `profile-sync-daemon` stopped at login because the `fusermount` profile refused its Vivaldi overlay.
  It stopped the same way at both logins of 2026-12-09 under AppArmor 4.1.8,
  so the upgrade did not cause it.
  [The workload log](cachyos-apparmor-enforcement-workload-tuning.md) has the rule that repairs it.

### The newly confined programs

Each program ran beside a copy of itself at another path,
which no profile confines.
The "before" results are with the profiles as shipped,
the "after" results with the local rules under "Verified workarounds".

- `curl --output` to `/mnt/encrypted` on the host and to `/usr/local/bin` in a rootless container:
  exit 23 before,
  0 after,
  0 for the unconfined copy.
- `curl --unix-socket` to a socket in `/run/user/1000`:
  exit 7 before,
  0 after.
- `curl` reading a key in `~/.ssh`:
  still refused after,
  while the unconfined copy reads it.
- `tar` extracting as root on the host and in a rootless container:
  mode `2755` became `755` and the file capability was lost before;
  both equal the unconfined copy after.
  On the host the device node was missing before and is created after.
- `ssh-keyscan -f`:
  0 lines before,
  9 after.
- Worked as shipped:
  `tar` with `gzip`,
  `zstd`,
  `xz` and `bzip2`,
  `tar`,
  `curl` and `lsof` started from Node,
  `gs` and `qpdf` on files under home,
  `locale`,
  and `notify-send` as `arch-update` uses it.
- Not run:
  `alsamixer`,
  and `gs` or `qpdf` on files outside home,
  which their profiles refuse with an error.

## Verified workarounds

### Move to the packages without `-git` (used here)

```bash
sudo zfs snapshot zpcachyos/ROOT/cos/root@before-apparmor-5-system-update-2026-12-15
sudo pacman -Syu apparmor.d
# answer y to each "Remove apparmor.d-…-git?" question; the default is no
sudo mv --update=none-fail --no-target-directory /etc/apparmor.d/dig.pacnew /etc/apparmor.d/dig
sudo mv --update=none-fail --no-target-directory /etc/apparmor.d/free.pacnew /etc/apparmor.d/free
sudo mv --update=none-fail --no-target-directory /etc/apparmor.d/nslookup.pacnew /etc/apparmor.d/nslookup
sudo apparmor_parser --replace --skip-read-cache --write-cache \
    /etc/apparmor.d/dig /etc/apparmor.d/free /etc/apparmor.d/nslookup
```

A later `aa-install --install` leaves the three files alone,
because its manifest no longer lists them.

Tradeoffs:

- AppArmor 5 needs the local rules of section `Let the newly confined programs do their usual work`.
- Profiles now follow `apparmor.d` releases,
  not the batch builds of its development branch.
  The two builds compared here differ in a handful of profiles,
  besides the three dropped ones.
- An [upstream report][slow-start] describes `apparmor.service` taking about 12 seconds at each boot after the same upgrade.
  This machine is not affected:
  its first boot took 228 ms there.

To go back,
install `apparmor` 4.1.8-2.1 from `/var/cache/pacman/pkg` with `pacman -U`
together with the three `-git` packages from the `cachyos` repository.
This lasts only while CachyOS still carries the build for AppArmor 4:
the next `arch-update` run removed the `-git` packages from the cache,
because they were no longer installed.
It was not run.
The snapshot was deleted on the owner's "Delete it now" after the first boot passed.
While it existed it did not cover `/boot`,
a separate partition where the upgrade rebuilt both initramfs images.

### Let the newly confined programs do their usual work

```apparmor
# /etc/apparmor.d/local/tar
  capability fsetid,
  capability setfcap,
  capability mknod,
```

```apparmor
# /etc/apparmor.d/local/curl
  file rw /**,
  capability dac_override,
```

```apparmor
# /etc/apparmor.d/local/ssh-keyscan
  owner @{HOME}/** r,
  owner /tmp/** r,
```

```bash
sudo apparmor_parser --replace --skip-read-cache --write-cache \
    /etc/apparmor.d/tar /etc/apparmor.d/curl /etc/apparmor.d/ssh-keyscan
```

Tradeoff:
`curl` may again write wherever its user may.
The profile still keeps it from credentials such as `~/.ssh`,
which nothing did before AppArmor 5.

### Hold AppArmor for one upgrade

```bash
sudo pacman -Syu --ignore apparmor
```

This resolved in the rehearsal and was not run on this machine.
AppArmor gets no fixes while held,
and the hold is needed at each upgrade until CachyOS rebuilds the `-git` packages.

## What does not work

- Waiting for pacman to offer the replacement:
  the packages without `-git` declare no `Replaces`.
- `--overwrite` for the three profiles is not needed,
  because pacman reports no file conflict.
  Its effect during the swap itself was not tested.

### Seen on the way: the reboot notice of CachyOS never appeared

The pacman hook `cachyos-reboot-required` runs `busctl --machine=…@.host --user` to show a desktop notice.
The enforcing `busctl` profile denies it `/usr/bin/systemd-run`,
so only the line in pacman's output remains.
The profile is the same before and after this upgrade,
so the upgrade did not cause it.

The owner chose "Allow the popup" at 2026-12-15T06:56-05:00.
`/etc/apparmor.d/local/busctl` now holds two rules:

```apparmor
# /etc/apparmor.d/local/busctl
  @{bin}/systemd-run Px,
  signal send set=(cont term) peer=systemd-run,
```

The first rule alone is worse than none:
`busctl` reaches the desktop but may not end `systemd-run`,
so it waits without end,
and pacman would wait with it.
With both rules the desktop accepted a test notification,
and the hook itself finished in 93 ms with no denial.
Tradeoff:
root's `busctl` may start `systemd-run`,
which runs under its own enforcing profile and may start other programs.

## Upstream filing decision

Nothing is filed.
No `.out-of-scope/` entry covers this.

[CachyOS/distribution#668][cachyos-issue] reports the same failure for the packages without `-git`,
and was closed on 2026-12-14.
The thread has nothing on the `-git` packages or the three `.pacnew` files.
Searches of `roddhjav/apparmor.d` for `pacnew`,
`nslookup` and `apparmor 5` on 2026-12-15 found no report of the `.pacnew` gap.

1.  Is it upstream's fault?
    For the cap,
    no:
    it goes away with the next batch build.
    For the `.pacnew` gap,
    arguably:
    pacman and `aa-install` each do what they document,
    yet anyone who makes this move has three programs unconfined after the next boot.
    For the `tar` and `curl` profiles,
    probably yes,
    and AppArmor's tracker was not searched.
2.  Can upstream fix it?
    Yes,
    for example by having `aa-install` move such a `.pacnew` into place.
3.  Is the use case supported?
    Yes,
    `apparmor.d` is packaged for Arch.
4.  Would the repository welcome it?
    Not checked.
5.  Will they likely fix it?
    Not checked.
6.  Is there a prototype?
    For the profiles,
    the local rules under "Verified workarounds" are one.
    For the `.pacnew` gap,
    no.

With constraints 4 and 5 unchecked,
this record makes no recommendation to file.

[aur-commit]: https://aur.archlinux.org/cgit/aur.git/commit/?h=apparmor.d-git&id=3fdf547f467d62beadd8c34cea3acf1ef59679f9
[cachyos-batch]: https://github.com/CachyOS/PKGBUILDS-git/blob/051b5b5fea50cf3656fa8d3475cf9142e475d90a/script.sh#L7-L16
[cachyos-issue]: https://github.com/CachyOS/distribution/issues/668
[drop-list]: https://github.com/roddhjav/apparmor.d/blob/0721da462136d57fe62fc72a4d128d13e84c8274/cmd/prebuild/configure.go#L102-L108
[pacman-config-files]: https://man.archlinux.org/man/pacman.8.en#HANDLING_CONFIG_FILES
[slow-start]: https://github.com/roddhjav/apparmor.d/issues/967
[stale-removal]: https://github.com/roddhjav/apparmor.d/blob/0721da462136d57fe62fc72a4d128d13e84c8274/cmd/aa-install/tools.go#L187-L195
