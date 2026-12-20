# OpenSSH 10.6p2 on this machine refuses its system SSH config with `Bad owner or permissions`

Recorded 2026-12-19T18:54:36-05:00 from the Google Cloud probe.
Unapproved and non-final;
the owner declares completion.

## Symptom

Every `ssh` invocation on this workstation reads
`/etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf`,
a symlink in a tree owned by `nobody:nobody`,
and exits 255 before connecting:

```console
# doc/troubleshooting/openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md
$ ssh -G localhost
Bad owner or permissions on /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf
$ echo $?
255
```

`gcloud compute ssh` calls the same client and reports the same line
inside its own error,
so every SSH command failed during the first probe
attempt until the client was told to ignore the system config.

The file and its parents are:

```console
# doc/troubleshooting/openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md
$ ls -ld /etc/ssh /etc/ssh/ssh_config.d /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf
drwxr-xr-x 4 nobody nobody ... /etc/ssh
drwxr-xr-x 2 nobody nobody ... /etc/ssh/ssh_config.d
lrwxrwxrwx 1 nobody nobody ... /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf -> ../../../usr/lib/systemd/ssh_config.d/20-systemd-ssh-proxy.conf
```

## Root cause

OpenSSH requires configuration files and symlink targets it reads
to be owned by root or the invoking account
and not writable by other accounts.
This workstation's `/etc/ssh` tree and the systemd-provided symlink
are owned by `nobody:nobody`,
so the ownership check refuses the file before SSH parses options
or opens a connection.
The check runs regardless of the connection target,
so `ssh -G localhost` fails the same way as a real connection.

The refusal is not an AppArmor denial:
the account's shell is `unconfined`
and the error is OpenSSH's own permission check on file ownership.

## Verification

Version under test:
`OpenSSH_10.6p2, OpenSSL 4.1.1 1 Dec 2026`,
the installed `/usr/bin/ssh`,
on 2026-12-19.

What fails:

- `ssh -G localhost` exits 255 with the line quoted in section `Symptom`.
- `gcloud compute ssh --plain --command=true ...` failed every attempt
  during probe attempt 1 with exit 255 and the same line in stderr.

What works:

- `ssh -G -F /dev/null localhost` exits 0.
- `gcloud compute ssh --plain --tunnel-through-iap --ssh-flag=-F /dev/null ...`
  answered through the IAP tunnel on probe attempts 2 and 3.

The readings are summarized in the probe record
[`what-the-google-cloud-probe-measured.md`](../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md).

## Verified workarounds

- Pass `-F /dev/null` to OpenSSH.
  Through `gcloud compute ssh`,
  pass `--plain --ssh-flag=-F /dev/null`
  together with the explicit `-i`,
  `UserKnownHostsFile`,
  `StrictHostKeyChecking` and `IdentitiesOnly` options.
  Tradeoff:
  both `/etc/ssh/ssh_config` and the account's `~/.ssh/config`
  are ignored,
  so every option the backend needs must be passed explicitly.
- Fix the ownership of `/etc/ssh` and its symlink to root
  as a workstation change.
  Tradeoff:
  this is a host change;
  an agent run must name it for the coordinating session and must not
  make it itself.

## What does not work

- Any `ssh` or `gcloud compute ssh` invocation without `-F /dev/null`
  while the ownership stands;
  `--strict-host-key-checking`,
  `--ssh-key-file` and tunnel flags
  do not help because the config is refused before option handling.
- Editing or deleting the symlink from a run:
  the file belongs to the host's systemd package,
  not to the run.

## Upstream filing decision

Nothing to file:
the file ownership is a property of this workstation's installation,
not a defect of OpenSSH or systemd.
No issue or comment was drafted.
