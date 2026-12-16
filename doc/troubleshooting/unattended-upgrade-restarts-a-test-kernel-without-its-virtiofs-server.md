# A package upgrade restarts the test kernel without the server for its root filesystem

Codex observed this twice in the disposable Ubuntu VM during the Git ZFS replay on 2026-12-12T11:29:49+00:00.
This is an incomplete record.

## Symptoms

The guest agent stopped answering.
On the outer VM,
`qemu-system-x86_64` logged the socket error.
`Failed to connect to '/opt/zed-guest/fs-permission73.sock': Connection refused`.
The kernel service ended with `Failed with result 'exit-code'`.
A different run lost the connection to `fs-replay73.sock`.

## Cause

The outer VM was running `unattended-upgrades` version `2.12ubuntu9` with `needrestart` version `3.11-1ubuntu2`.
It started upgrading packages at 11:25:16 UTC.
The log at `/var/log/unattended-upgrades/unattended-upgrades-dpkg.log` names
`zed-kernel-replay73.service` and `zed-kernel-permission73.service` in separate `systemctl restart` commands.
The service journals show QEMU stopping and starting again at 11:26:11 and 11:29:49 UTC.
Each time the original connection to `virtiofsd` ended and its service exited.
QEMU needed a listening server for the guest's root filesystem before it could start again.

This interruption occurred inside the outer VM.
It explains the missing replies.
It says nothing about the result of the Git command running in the guest at the time.

## Recovery

Check `systemctl show apt-daily-upgrade.service --property=MainPID,ActiveState` in the outer VM.
For an active upgrade,
wait for that process to exit and check the unit again.
Leave package upgrades enabled.
Check both service journals before starting a new pair.
For the disposable replay,
use a verified copy of the saved pool image,
start a new filesystem server,
then start QEMU with the new socket and recheck pool,
checkout and file identities before running any Git operation.

## What does not work

Restarting just the kernel service left it pointing at a dead socket on both attempts.
A permission refusal had reached the diagnostic before the second interruption.
That observation alone could not verify recovery after a grant.
