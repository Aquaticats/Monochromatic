# AppArmor's `ssh` profile refuses writing mvm's gcloud `known_hosts` file

Recorded 2026-12-20T16:10:46Z from a real Google Cloud `run-commit`.
Unapproved and non-final;
a Pi run wrote this page and its report cites no owner acceptance.

## Symptom

Every `gcloud compute ssh` connection mvm makes for the Google Cloud backend
prints on standard error while the guest command still runs:

```console
# package/mvm/cli/README.md; captured in the 2026-12-20 real run
Failed to add the host to the list of known hosts (/home/user/.local/share/mvm/gcloud/known_hosts).
```

The file does not exist after the run,
and a first connection therefore records no host key in the backend's own known-hosts policy file.

## Root cause

The backend passes OpenSSH `-o UserKnownHostsFile=${knownHostsPath}` through `gcloud compute ssh --plain --ssh-flag`:

- `package/mvm/cli/src/backend/gcloud/ssh-arguments.ts:53-61` builds `UserKnownHostsFile=${knownHostsPath}` and
  `StrictHostKeyChecking=accept-new`;
- `package/mvm/cli/src/backend/gcloud/ssh-key.ts:123-128` places that file at `~/.local/share/mvm/gcloud/known_hosts`;
- `package/mvm/cli/src/backend/gcloud/target.ts:108-116` passes those arguments to `gcloud compute ssh`.

The `ssh` AppArmor profile allows `known_hosts` writes only under the account `.ssh` directories:

```text
/etc/apparmor.d/ssh:49-50
  owner @{user_ssh_dirs}/{,*} r,
  owner @{user_ssh_dirs}/known_hosts{,.*} rwl,
```

Its local additions allow only read access under the gcloud backend's folder:

```text
/etc/apparmor.d/local/ssh:15-16
# 2026-12-19: gcloud compute ssh and scp pass mvm's gcloud backend key with -i; owner, 2026-11-25: "Always widen apparmor."
owner @{HOME}/.local/share/mvm/gcloud/{,*} r,
```

So `ssh` can read the private key in that folder and connect,
but its attempt to create or write `known_hosts` there is refused.
The folder itself is mode 0755 and owned by the account,
and `ssh-keygen` can write its keypair there because `/etc/apparmor.d/local/ssh-keygen:20-21` grants `rw`;
`ssh` has only `r`.

## Verification

Version under test:
OpenSSH_10.6p2,
OpenSSL 4.1.1,
1 Dec 2026,
with Google Cloud SDK 596.0.1 and the enforcing AppArmor profile read on 2026-12-20.

What fails:

- Any `gcloud compute ssh` call using mvm's managed known-hosts path emits
  `Failed to add the host to the list of known hosts (/home/user/.local/share/mvm/gcloud/known_hosts).`
  while the SSH command itself succeeds;
  the file stays absent.

What works:

- `ssh` reads the managed private key under `~/.local/share/mvm/gcloud/id_ed25519` because the profile grants `r`.
- `ssh-keygen` writes the keypair in the same folder because its separate profile grants `rw`.
- IAP SSH reaches the guest and runs its command despite the warning.

## Verified workarounds

Applied on this host at 2026-12-20T16:06-05:00 by the coordinating session,
and logged in the tuning record:

```text
# /etc/apparmor.d/local/ssh
owner @{HOME}/.local/share/mvm/gcloud/known_hosts{,.*} rwl,
```

Reloading the `ssh` profile after adding that line lets the backend's own policy file record a machine's host key;
the rule is logged in
[`cachyos-apparmor-enforcement-workload-tuning.md`](cachyos-apparmor-enforcement-workload-tuning.md).
The default run of 2026-12-20T16:48:42-05:00 ended before ssh reached the host-key step,
because Google Cloud's IAP answered `4047: 'Failed to lookup instance'` for the new machine;
mvm now tries again while IAP answers that.
The rule is seen working since 2026-12-20T17:01-05:00:
real default runs at 17:00 and 17:22 printed `Permanently added ... to the list of known hosts`,
wrote mvm's own `known_hosts`,
and left no `DENIED` line for the `ssh` profile in the audit log.

## What does not work

- Changing `MVM_GCLOUD_DATA_DIR` to another path moves the work away from the
  profile's rule instead of widening the profile,
  which the project's AppArmor rule forbids.
- Passing `UserKnownHostsFile=/dev/null` removes the host-key policy file and its changed-key refusal,
  so it drops the documented behaviour rather than repairing it.

## Upstream filing decision

Nothing to add upstream.
This is this workstation's local AppArmor profile,
not a defect in OpenSSH or the Google Cloud SDK:
the installed tools behave as their command options ask,
and the profile simply omits write access for this backend's policy file.
