# AppArmor's `ssh-keygen` profile refuses mvm's AWS key folder

Recorded 2026-12-25T04:13-05:00 from the first real `mvm --backend aws create`.
Unapproved and non-final;
a Claude subagent wrote this page and the coordinating session widened the profiles.

## Symptom

`mvm --backend aws create` ended after 31 s with nothing rented:

```console
# the first real run of the AWS backend
mvm: Command exited with status 1: ssh-keygen -t ed25519 -f /home/user/.local/share/mvm/aws/id_ed25519 -N  -C mvm -q
Saving key "/home/user/.local/share/mvm/aws/id_ed25519" failed: Permission denied
```

The record stands in `/var/log/audit/audit.log`,
not in the journal
(`sudo --non-interactive grep -a DENIED /var/log/audit/audit.log`):

```text
# /var/log/audit/audit.log, 2026-12-25T04:11:06-05:00
apparmor="DENIED" operation="mknod" class="file" profile="ssh-keygen" name="/home/user/.local/share/mvm/aws/id_ed25519" comm="ssh-keygen" requested_mask="c" denied_mask="c"
```

## Root cause

The `ssh-keygen` and `ssh` profiles grant mvm's managed keypair folders one by one
(`~/.local/share/mvm/gcloud/` and `~/.local/share/mvm/ovh/`),
so a new backend's folder is refused until it is added.
`ssh` would have been refused the same key after a machine existed,
and its `known_hosts` file,
as
[the Google Cloud known-hosts record](ssh-apparmor-profile-refuses-writing-mvm-gcloud-known-hosts.md)
found for that backend.

## Workaround

The coordinating session widened both profiles,
loaded 2026-12-25T04:13:17-05:00:

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/.local/share/mvm/aws/ rw,
owner @{HOME}/.local/share/mvm/aws/* rw,

# /etc/apparmor.d/local/ssh
owner @{HOME}/.local/share/mvm/aws/{,*} r,
owner @{HOME}/.local/share/mvm/aws/known_hosts{,.*} rwl,
```

A backend that keeps a key of its own needs the same lines before its first real run.
