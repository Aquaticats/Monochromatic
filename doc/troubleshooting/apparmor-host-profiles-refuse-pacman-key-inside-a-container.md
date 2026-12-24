# apparmor.d's profiles refuse `pacman-key --init` inside a rootless Podman container

The host profiles of apparmor.d attach by path,
so `pacman-key`,
`gpg` and `gpg-agent` of a container are confined by this computer's profiles.
This stops whatever makes a keyring in a container,
the build of mvm's CachyOS Podman dev-tools image among it
(`package/mvm/cli/src/pacman-keyring.ts`).
Seen on 2026-12-23 with pacman 7.1.0 in `localhost/mvm-dev-tools-cachyos`.

## Symptom

Running `rm --recursive --force /etc/pacman.d/gnupg && pacman-key --init`,
at about 20:23 (UTC-05:00):

```text
# container output
/usr/sbin/pacman-key: line 225: /usr/sbin/mkdir: Permission denied
...
==> ERROR: Trust database could not be updated.
```

The command exits 1.

## Root cause

`/etc/apparmor.d/pacman-key` attaches to `/{,usr/}bin/pacman-key`,
the container's own included.
It was written for a keyring folder that already stands on the host,
and it does not list every program and file that making a new one needs.
A program `pacman-key` starts keeps this profile in the container,
so what the profile's `gpg` child may do was missing too.
`gpg-agent` has a profile of its own,
which did not let it write the keyring folder of a container.

## Refusals and widening, in the order they came

Each refusal showed only once the one before it was lifted.
The coordinating session applied each widening,
reloaded the profile with `apparmor_parser --replace`
and ran the keyring creation again.
The run that wrote this page could not read `/var/log/audit/audit.log`.

### `mkdir` of the keyring folder

Refused:
`/usr/sbin/pacman-key: line 225: /usr/sbin/mkdir: Permission denied`.

```text
# /etc/apparmor.d/local/pacman-key
@{bin}/mkdir rix,
```

### The `gpg` part under `pacman-key`'s own profile

In a container `gpg` keeps the `pacman-key` profile instead of its child profile,
so what that part may do is repeated here.
The exact refusal lines of this step were not recorded.

```text
# /etc/apparmor.d/local/pacman-key
include <abstractions/nameservice-strict>
network unix stream,
@{bin}/{gpg-agent,gpgconf,gpgsm,dirmngr,rm} rix,
@{lib}/gnupg/** rix,
owner @{PROC}/@{pid}/fd/ r,
owner @{PROC}/@{pid}/task/@{tid}/{comm,stat} rw,
```

### `gpg-agent` writing the new master key

Refused:
`mknod` of `/etc/pacman.d/gnupg/private-keys-v1.d/*.key.tmp`.
In a container `gpg-agent` runs as the account that owns the container.

```text
# /etc/apparmor.d/local/gpg-agent
owner /etc/pacman.d/gnupg/ rw,
owner /etc/pacman.d/gnupg/** rwlk,
```

## Verification

With the three widenings,
`pacman-key --init` and `pacman-key --populate archlinux cachyos` succeed
in a container and in a `RUN` step of `podman build`.
Making the keyring took 6 to 7 seconds in a container,
against 0.1 to 0.2 seconds for a `podman exec` that does nothing.

## What does not work

Widening `mkdir` alone:
the later steps were still refused.
Starting the script through `bash` would leave the profile unattached;
that moves the work around the confinement and was not used.

## A refusal left as it is

`gpg` of a container refused to open a file on a volume mounted at `/x`:
`gpg: can't open '/x/file': Permission denied` (2026-12-23,
about 20:54,
UTC-05:00).
Its profile limits which files it reads.
Nothing mvm runs needs that,
so it was not widened.

## Upstream filing decision

Not filed and no draft.
The profiles are apparmor.d's (roddhjav/apparmor.d);
its tracker was not searched,
so whether these are already reported is unknown.
