# apparmor.d's `pacman-key` profile denies `pacman-key --init` its `mkdir`, inside a rootless Podman container too

## Symptom

Seen on this workstation on 2026-12-23 at about 20:23 (UTC-05:00),
in a container of `localhost/mvm-dev-tools-cachyos` under rootless Podman,
running `rm --recursive --force /etc/pacman.d/gnupg && pacman-key --init`:

```text
# container output
/usr/sbin/pacman-key: line 225: /usr/sbin/mkdir: Permission denied
...
==> ERROR: Trust database could not be updated.
```

The command exits 1.

## Root cause

The host profile `/etc/apparmor.d/pacman-key` attaches by path,
`/{,usr/}bin/pacman-key`,
so it also takes hold of the `pacman-key` of a container.
It lists the programs `pacman-key` may start,
and `mkdir` is not one of them,
while line 225 of `pacman-key` (pacman 7.1.0) runs `mkdir -p -m 755` on a missing keyring folder.
`/var/log/audit/audit.log` could not be read by the run (`Permission denied`),
so the denial is inferred from the profile and the error,
not quoted from the log.

## Verification

The same container runs `pacman --sync --refresh --noconfirm tree` with the keyring the image holds,
and installs the package.

## What it blocks

`mvm --backend podman create --image cachyos` makes each container's keyring with `pacman-key`,
so on this computer it fails and removes the container until the profile is widened.

## Workaround

Add to `/etc/apparmor.d/local/pacman-key` and reload the profile:

```text
# /etc/apparmor.d/local/pacman-key
@{bin}/mkdir rix,
```

Not applied and not tried:
a change to this host needs the coordinating session.
`pacman-key --init` and `--populate` may meet further denials after this one,
so run both again after the reload.
Starting the script through `bash` would leave the profile unattached;
that moves the work around the confinement and is not used.

## What does not work

Nothing else was tried.

## Upstream filing decision

Not filed and no draft.
The profile is apparmor.d's (roddhjav/apparmor.d);
its tracker was not searched,
so whether `mkdir` is already reported or added is unknown.
