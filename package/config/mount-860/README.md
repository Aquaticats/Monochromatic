# config-mount-860

The system unit that unlocks and mounts the owner's 860 drive on `/mnt/encrypted` at login,
`mount-860.service`.
It is installed as `/etc/systemd/system/mount-860.service` and runs as root.

## What it says on the desktop

Only a failure,
on the channel "860 drive" of System Settings:

- "Failed to unlock LUKS volume after 3 attempts"
- "Unlocked but failed to mount"

A mount that worked says nothing there
([the owner's choice](../../../doc/decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md#the-860-drive)).
Each failure also stands in the journal,
always:

```sh
journalctl --unit=mount-860.service
```

The notice is posted as the owner's account
by [`package/desktop-notification/core`](../../desktop-notification/core/README.md#from-a-shell-script-or-a-system-unit),
so it needs `/usr/bin/node` and the built checkout in `/home/user/Monochromatic`.
Without either,
the failure stands in the journal alone.
When no desktop listens yet,
which is likely at login,
the unit tries again for about a minute and then leaves it at the journal.
The unit ends the same way in every case.

## Install a change

From the root of the checkout:

```sh
sudo sh -c 'install --mode=644 package/config/mount-860/mount-860.service /etc/systemd/system/mount-860.service && systemctl daemon-reload'
```

That does not stop or start the unit,
so the mounted drive stays as it is
and the change counts from the next login.
Never stop the unit to try something:
stopping it unmounts the drive that programs use.

## How it was tried

On 2026-12-25,
in a container with systemd,
with stand-ins for `cryptsetup`,
`mount` and `mountpoint` and a notification service that records what it is asked to show:
the results are in the section "The 860 drive" of
[plain `notify-send` is deprecated everywhere](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md).
The unlock and the mount of the real drive were not tried;
their commands are unchanged.

## Status

Written by Claude at the owner's request of 2026-12-25.
