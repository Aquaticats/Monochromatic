# CachyOS full upgrade to AppArmor 5.0.2 is blocked by the `apparmor.d-git` packages' `apparmor<5.0.0` cap

Status at 2026-12-15T06:40:00-05:00:
agent-written by Claude Code,
not reviewed by the owner.
The owner's request was "Resolve this" with the failed `arch-update` output.
Claude Code rehearsed the repair in containers,
then ran it on this machine.
Open:
the machine has not been rebooted on the new packages.

## Symptom

`arch-update` (which runs `pacman -Syu`) stops before changing anything:

```text
error: failed to prepare transaction (could not satisfy dependencies)
:: installing apparmor (5.0.2-2) breaks dependency 'apparmor<5.0.0' required by apparmor.d-base-git
:: installing apparmor (5.0.2-2) breaks dependency 'apparmor<5.0.0' required by apparmor.d-tools-git
```

Every other pending package waits behind it.

## Root cause

Arch `extra` moved to `apparmor` 5.0.2-2 while the CachyOS `apparmor.d-git` packages still came from a recipe for AppArmor 4.

- The installed `apparmor.d-base-git` and `apparmor.d-tools-git` `v0.4917.0.r0.g7897177-1` (built 2026-12-08)
  depend on `apparmor>=4.1.3` and `apparmor<5.0.0`.
- The AUR recipe changed to `apparmor>=5.0.0` and `apparmor<6.0.0` [on 2026-12-11T00:40:14+01:00][aur-commit].
  The AUR shows automated browsers a challenge page,
  so this was read from the commit's patch with `curl`.
- CachyOS builds its `-git` packages [in batches from the AUR][cachyos-batch],
  and no batch had run since that change.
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
pacman 7.1.0,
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
- All 1,778 enabled profiles compile with parser 5.0.2 against this machine's saved kernel features,
  the custom `gh` and `helium` and every `local/` addition included.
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
  `/etc/apparmor/parser.conf` and `/etc/apparmor.d/local/` are unchanged.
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

- Profiles now follow `apparmor.d` releases,
  not the batch builds of its development branch.
  The two builds compared here differ in a handful of profiles,
  besides the three dropped ones.
- An [upstream report][slow-start] describes `apparmor.service` taking about 12 seconds at each boot after the same upgrade.
  This machine has not booted since,
  so whether it is affected is unknown.

To go back,
install `apparmor` 4.1.8-2.1 and the three `-git` packages from `/var/cache/pacman/pkg` with `pacman -U`,
or roll the root dataset back to the snapshot.
Neither was run.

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
- `--overwrite` for the three profiles:
  pacman reports no file conflict,
  so there is nothing to overwrite.

## Upstream filing decision

Nothing is filed.
No `.out-of-scope/` entry covers this.

[CachyOS/distribution#668][cachyos-issue] reports the same failure for the packages without `-git`,
and was closed on 2026-12-14.
The thread has nothing on the `-git` packages or the three `.pacnew` files.
Searches of `roddhjav/apparmor.d` for `pacnew`,
`nslookup` and `apparmor 5` on 2026-12-15 found no report of the `.pacnew` gap.

1.  Is it upstream's fault?
    No.
    The cap goes away with the next batch build.
    In the `.pacnew` gap,
    pacman and `aa-install` each do what they document.
2.  Can upstream fix it?
    Yes,
    for example by having `aa-install` move such a `.pacnew` into place.
3.  Is the use case supported?
    Yes,
    `apparmor.d` is packaged for Arch.
4.  Would the repository welcome it?
    Not checked,
    since the first answer is no.
5.  Will they likely fix it?
    Not checked,
    for the same reason.
6.  Is there a prototype?
    No.
    The gap occurs once,
    at the move from AppArmor 4 to 5,
    and three renames close it.

[aur-commit]: https://aur.archlinux.org/cgit/aur.git/commit/?h=apparmor.d-git&id=3fdf547f467d62beadd8c34cea3acf1ef59679f9
[cachyos-batch]: https://github.com/CachyOS/PKGBUILDS-git/blob/051b5b5fea50cf3656fa8d3475cf9142e475d90a/script.sh#L7-L16
[cachyos-issue]: https://github.com/CachyOS/distribution/issues/668
[drop-list]: https://github.com/roddhjav/apparmor.d/blob/0721da462136d57fe62fc72a4d128d13e84c8274/cmd/prebuild/configure.go#L102-L108
[pacman-config-files]: https://man.archlinux.org/man/pacman.8.en#HANDLING_CONFIG_FILES
[slow-start]: https://github.com/roddhjav/apparmor.d/issues/967
[stale-removal]: https://github.com/roddhjav/apparmor.d/blob/0721da462136d57fe62fc72a4d128d13e84c8274/cmd/aa-install/tools.go#L187-L195
