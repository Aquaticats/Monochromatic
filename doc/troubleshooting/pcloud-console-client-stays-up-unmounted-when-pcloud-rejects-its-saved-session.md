# pCloud console client 2.0.1 keeps running with nothing mounted when pCloud rejects its saved session

Unapproved and non-final:
written by a Claude Code session on 2026-12-15 from its own run on this workstation.
The owner did the one login by hand and has reviewed nothing here.

## Symptom

`pcloudcc --daemonize`,
started by a systemd user unit of `Type=forking`,
reads as a healthy service while its FUSE drive is absent:

```text
# this workstation, 2026-12-15T15:42:34-05:00 and after
systemctl --user is-active pcloud.service   active
mountpoint /mnt/pcloud                      /mnt/pcloud is not a mountpoint
```

The service's journal says only that the daemon was created.
The reason stands in the client's debug log alone:

```text
# /tmp/psync_err.log
diff NOTICE: pdiff.c:397 (function get_connected_socket): userinfo returned error 2000 Log in failed.
```

Since fork commit `15738a3` (2026-12-19) the same line is written as a `WARNING`,
because the fork's default level no longer writes notices
([why](pcloud-console-client-writes-every-file-lookup-to-a-debug-log-in-tmp.md)).

## Root cause

Two facts meet.

pCloud no longer accepts the session.
The client's database held a session last used on 2026-11-16.
Asked directly on 2026-12-15,
pCloud's API answered `2000 Log in failed.` for it,
`1000 Log in required.` for a request with no credentials,
and `0` for a public call,
so the refusal is pCloud's and not the new build's.
Users report being logged out everywhere on 2026-11-28 in
[upstream's issue 211](https://github.com/pCloud/console-client/issues/211);
why pCloud ended the sessions is not established here.

The client has no answer to that refusal.
The library turns `2000` on a session login into its bad-token status
([`pdiff.c` lines 449 to 469](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/pclsync/pdiff.c#L449-L469)):

```c
// pCloudCC/lib/pclsync/pdiff.c
if (result==2000 || result==2012 || result==2064 || result==2074 || result==2092){
// ... the branches for a code and for a password ...
else {
	psync_set_status(PSTATUS_TYPE_AUTH, PSTATUS_AUTH_BADTOKEN);
```

The console client's status handler acts on a missing login and on a wrong password,
and has no branch for a bad token
([`pclsync_lib.cpp` lines 179 to 186](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/pclsync_lib.cpp#L179-L186)):

```cpp
// pCloudCC/pclsync_lib.cpp
if (status->status==PSTATUS_LOGIN_REQUIRED){
// ...
else if (status->status==PSTATUS_BAD_LOGIN_DATA){
```

So the library waits for credentials nobody will give,
the drive is never mounted,
and the process never ends.

## Verification

Version under test:
upstream commit `980d2cadf670`,
built by [the build record](../research/building-the-pcloud-console-client-from-source-on-cachyos-2026-12-15.md).

Fails:
the daemon started on a database whose `auth` setting pCloud refuses.

Works:
the same machine,
unit and database after one login by hand stored a new session;
`/mnt/pcloud` was mounted two seconds after the start of 2026-12-15T15:56:23-05:00.

## Verified workarounds

The fork `Aquaticat/console-client` merges upstream's open
[pull request 209](https://github.com/pCloud/console-client/pull/209) at `302ff4726851`.
It asks for the password again in a terminal,
asks for a login code,
and makes a daemon exit 1 with `Saved login token rejected by pCloud (BAD_LOGIN_TOKEN)`.
The password prompt was used once here and led to `READY`.
The daemon's exit on a rejected session has not been seen here.

Because that daemon exits 1,
a unit with `Restart=on-failure` and `RestartSec=5` would log in again every few seconds without end:
systemd's default limit of five starts in ten seconds is never reached at that pace.
The unit in [the backup runbook](../runbook/turn-the-workstations-kopia-backup-back-on.md)
sets `RestartPreventExitStatus=1`,
`StartLimitIntervalSec=300` and `StartLimitBurst=3`.
Tradeoff:
any exit with status 1 then needs a person.

Test the mount and never the unit's state.

## What does not work

- Starting the service again:
  the database keeps the refused session.
- Putting the copied-aside database back:
  it holds the same session.

## Upstream filing decision

Nothing is filed.
Issue 211 and pull request 209 already cover the login and the missing branch,
and a comment would add nothing they lack.
Posting there is the owner's decision.
