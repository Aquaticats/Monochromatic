# `auditd` 4.2.2 stays silent after a full drive until someone tells it to resume

## Symptom

Observed 2026-12-23 with audit `4.2.2-1.1`.
AppArmor refused files to `ffmpeg` at 15:05 and 15:11,
and `/var/log/audit/audit.log` held no line about it.
Its last change was at 13:25,
while `systemctl is-active auditd` said `active`.
The journal of the service ended with:

```text
# journalctl --unit=auditd
Dec 23 13:25:24 auditd[2005]: Audit daemon has no space left on logging partition
Dec 23 13:25:24 auditd[2005]: Audit daemon is suspending logging due to no space left on logging partition.
```

The kernel log held none of the refusals either.
A search of the audit log for refusals after 13:25 therefore finds nothing,
which reads like "AppArmor refused nothing".

## Root cause

The drive was full at 13:25
([the owner's answers of that day](../decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md)).
`/etc/audit/auditd.conf` says what happens then:

```text
# /etc/audit/auditd.conf
admin_space_left_action = SUSPEND
disk_full_action = SUSPEND
```

`man auditd.conf` on `disk_full_action`:
"Suspend will cause the audit daemon to stop writing records to the disk.
The daemon will still be alive."
Nothing in the service looks for free space afterwards.
`man auditd` on `SIGUSR2`:
"causes auditd to attempt to resume logging and passing events to plugins.
This is usually needed after logging has been suspended".

## Verification

```sh
# any shell; three signs of the state
systemctl is-active auditd
sudo ls -l /var/log/audit/audit.log
journalctl --unit=auditd --lines=3
```

- Logs:
  the file's time is recent.
- Silent:
  the service is active,
  the file's time is old,
  and the journal's last line says "suspending logging".
  `df /var/log/audit` showed 900 GB free in that state.

## Workaround

```sh
# any shell
sudo auditctl --signal resume
```

`man auditctl` lists `resume` among the signals.
The session that found this on 2026-12-23 did not run it,
because it changes a system service and the owner had not been asked.
Another session ran it that day,
between 15:14:46 and 15:15:22 (-05:00),
while widening the `git` profile on the owner's request;
the owner had not been asked about this command in particular.
Refusals made after it were in the log at once
([the container test home record](apparmor-git-profile-denies-a-container-test-users-home-and-tmp-fixtures.md)).
Tradeoff:
none known;
what was refused between the stop and the resume stays unrecorded.

Setting `disk_full_action = ROTATE` keeps the log going by dropping the oldest file.
Not tried.

## What does not work

Waiting:
hours after space was free again the log was still silent.

## Upstream filing decision

Nothing to file.
`.out-of-scope/` has no entry for it.
The manual describes the behavior and the setting chooses it,
so constraint 1 fails and the others were not checked.
The readiness check was not run,
since nothing is to be filed.
