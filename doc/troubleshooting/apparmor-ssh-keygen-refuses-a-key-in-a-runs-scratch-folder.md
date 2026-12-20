# AppArmor's `ssh-keygen` profile refuses a key saved under a run's scratch folder

Recorded 2026-12-19T18:42:54-05:00 from the Google Cloud probe.
Unapproved and non-final;
the owner declares completion.

## Symptom

Running `ssh-keygen` as the account writes a new key pair into
`${HOME}/temp/agent/<run>-scratch/probe-key/` and fails with:

```console
# doc/troubleshooting/apparmor-ssh-keygen-refuses-a-key-in-a-runs-scratch-folder.md
$ ssh-keygen -t ed25519 -N '' -C 'mvm-gcloud-probe-round-1' \
    -f "${HOME}/temp/agent/mvm-google-cloud-round-1-setup-and-probe-scratch/probe-key/probe_key"
Saving key "/home/user/temp/agent/mvm-google-cloud-round-1-setup-and-probe-scratch/probe-key/probe_key" failed: Permission denied
Generating public/private ed25519 key pair.
$ echo $?
1
```

The account owns the folder,
its mode is 0700,
and `touch` and `install -m 600` in the same folder succeed.

## Root cause

The `ssh-keygen` AppArmor profile allows writes only to named places:

- `/etc/apparmor.d/ssh-keygen` lines 24 and 25:
  `owner @{user_ssh_dirs}/ rw,` and
  `owner @{user_ssh_dirs}/* rwl -> @{user_ssh_dirs}/*,`
- `/etc/apparmor.d/local/ssh-keygen` lines 2,
  4,
  6,
  7,
  9,
  10,
  14,
  15 and 17:
  named signing buffers,
  fixture paths,
  `/work/**`,
  `~/.cargo/build/**` and the mvm OVH keypair folder.

The run's scratch path matches none of those rules.
`strace` shows the refused open:

```console
# doc/troubleshooting/apparmor-ssh-keygen-refuses-a-key-in-a-runs-scratch-folder.md
openat(AT_FDCWD, "/home/user/temp/agent/mvm-google-cloud-round-1-setup-and-probe-scratch/probe-key/probe_key", O_WRONLY|O_CREAT|O_TRUNC, 0644) = -1 EACCES (Permission denied)
```

## Verification

Version under test:
the installed `ssh-keygen` from the distribution's OpenSSH
(`/usr/bin/ssh-keygen`) under the workstation's enforcing AppArmor profile,
on 2026-12-19.

What fails:

- `ssh-keygen -t ed25519 -N '' -f <scratch>/probe-key/probe_key`
  exits 1 with `Saving key ... failed: Permission denied`.

What works:

- `touch <scratch>/probe-key/test` by the unconfined shell exits 0.
- `install -m 600 /dev/null <scratch>/probe-key/emptykey` exits 0.
- The probe then used the host's existing managed keypair at
  `~/.local/share/mvm/ovh/id_ed25519`,
  which the `ssh` profile grants read access to,
  and SSH through the IAP tunnel succeeded.

The readings are summarized in the probe record
[`what-the-google-cloud-probe-measured.md`](../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md).

## Verified workarounds

- Use an existing host keypair whose private half stays on the host
  and whose public half goes into the instance metadata.
  Tradeoff:
  the machine trusts a key shared with other machines,
  so the key is not dedicated to one probe.
- Widen `/etc/apparmor.d/local/ssh-keygen` for the run's scratch key path
  and reload the profile.
  Tradeoff:
  this is a host change that only the coordinating session may
  make;
  the run did not widen it and did not move key generation elsewhere.
- Widen the profiles for mvm's managed key folder,
  as was done for `~/.local/share/mvm/ovh` on 2026-11-28 and for `~/.local/share/mvm/gcloud` on 2026-12-19:
  `/etc/apparmor.d/local/ssh-keygen` gained
  `owner @{HOME}/.local/share/mvm/gcloud/ rw,` and `owner @{HOME}/.local/share/mvm/gcloud/* rw,`,
  and `/etc/apparmor.d/local/ssh` gained `owner @{HOME}/.local/share/mvm/gcloud/{,*} r,`
  (copies of the earlier files beside them end in `.before-gcloud-20261219`);
  both profiles were reloaded with `apparmor_parser --replace`,
  and `ssh-keygen -t ed25519` then saved a key in that folder and exited 0.
  Tradeoff:
  `ssh-keygen` may write any file in that one folder.

## What does not work

- Saving the key under `${HOME}/temp/agent` with `ssh-keygen`
  while the profile stands.
- Writing the key with another tool to route around the denial:
  project rules forbid moving the work to another path or tool.

## Upstream filing decision

Nothing to file:
this is the workstation's AppArmor profile and the owner's provisioning,
not an OpenSSH defect.
No issue or comment was drafted.
