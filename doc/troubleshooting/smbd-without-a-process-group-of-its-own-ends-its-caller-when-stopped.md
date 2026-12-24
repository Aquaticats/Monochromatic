# Samba 4.19.5 `smbd --foreground --no-process-group` sends `SIGTERM` to its caller's process group as it exits

## Symptom

The music player's bench on imitated storage never gave a result for `smb-distant`.
After about two and a half minutes its guest command failed.
With the exit status written out,
the failure reads:

```text
# smb-distant.failure.txt
Terminated
the guest's program exited with status 143
```

The program had done all its steps on the share and was stopping `smbd` to take the storage away.

## Root cause

`smbd` registers an exit handler that signals its own process group
([`server.c`, `killkids`](https://github.com/samba-team/samba/blob/7bef2f7f1c89bd635e318a2f860fdb7254ba1083/source3/smbd/server.c#L127-L134),
registered [for the parent](https://github.com/samba-team/samba/blob/7bef2f7f1c89bd635e318a2f860fdb7254ba1083/source3/smbd/server.c#L1149-L1151) and [for a child](https://github.com/samba-team/samba/blob/7bef2f7f1c89bd635e318a2f860fdb7254ba1083/source3/smbd/server.c#L2091-L2093)):

```c
// source3/smbd/server.c
static void  killkids(void)
{
	if(am_parent) kill(0,SIGTERM);
}
```

Run with `--foreground`,
it still passes through
[`become_daemon`](https://github.com/samba-team/samba/blob/7bef2f7f1c89bd635e318a2f860fdb7254ba1083/source3/smbd/server.c#L1845-L1849),
which [leaves the caller's group with `setsid`](https://github.com/samba-team/samba/blob/7bef2f7f1c89bd635e318a2f860fdb7254ba1083/lib/util/become_daemon.c#L69-L76) unless `--no-process-group` is given:

```c
// lib/util/become_daemon.c
if (!no_session) {
	int ret = setsid();
	if (ret == -1) {
		exit_daemon("Failed to create session", errno);
	}
}
```

`package/imitated-storage/core/src/mount-network.ts` passed `--no-process-group`,
and `background` in `mounted.ts` started `smbd` in the run's own group.
Stopping `smbd` at the end of the storage therefore ended the program that was to print the result,
and the shell that had started it.

## Verification

Samba `4.19.5-Ubuntu` (package `2:4.19.5+dfsg-4ubuntu9.12`) in an Ubuntu 24.04 guest,
kernel `6.8.0-155-generic`,
2026-12-24.

```bash
# package/music-player/desktop-e2e
node src/imitated-storage/cli.ts smb-distant
```

- Fails:
  `smbd` in the run's process group,
  with `--no-process-group`:
  status 143,
  no result.
- Works:
  `smbd` started `detached` (a session of its own),
  with `--no-process-group`:
  a result.

The same order of events without Samba,
a stand-in server that sends `kill -s TERM 0` as it stops,
is `package/imitated-storage/core/src/mounted.unit.test.ts`.

## Verified workarounds

- Start the program in a session of its own (`spawn` with `detached: true`),
  which `background` now does.
  Tradeoff:
  a signal sent to the run's process group no longer reaches the background programs.
  A run that `timeout` ends therefore leaves them in the guest,
  which the bench destroys at its end.
  The storages tried after it in the same guest would meet them.

## What does not work

- Dropping `--no-process-group` while also starting the program `detached`:
  by the source above,
  a session leader's `setsid` fails and `smbd` exits.
  This was read,
  not run.
- Dropping `--no-process-group` alone was not run.
  By the source it gives `smbd` its own session;
  it was passed over because it mends this one server and not another that signals its group.

## Upstream filing decision

Nothing to file.
`.out-of-scope/` names no Samba exemption.

1. Upstream's fault:
   no.
   `--no-process-group` is documented as "Don't create a new process group",
   and our caller asked for it while sharing its group.
2. Upstream could change it:
   yes.
3. Use case supported:
   foreground running is,
   sharing the caller's group safely is not promised.
4. Contribution welcome:
   not checked,
   as the first constraint fails.
5. Likely to be fixed:
   not checked,
   for the same reason.
6. Prototype:
   none,
   for the same reason.

No duplicate search was made,
and no comment or issue draft is kept.
