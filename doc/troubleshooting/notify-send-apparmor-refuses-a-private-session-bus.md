# notify-send 0.8.9 under AppArmor 5.0.2 refuses a private session bus socket with `Could not connect: Permission denied`

## Symptom

Running the installed `notify-send` 0.8.9 with `DBUS_SESSION_BUS_ADDRESS` pointing at a disposable private `dbus-daemon`
exits 1 and prints:

```text
Failed to show notification: Could not connect: Permission denied
```

A `strace` of the same invocation shows the Unix socket connect failing:

```text
connect(5, {sa_family=AF_UNIX, sun_path="<the private bus socket>"}, 110) = -1 EACCES (Permission denied)
```

`dbus-send` and `gdbus` connect to the same socket and reach the recording `org.freedesktop.Notifications`
service with exit status 0.

## Root cause

`/etc/apparmor.d/notify-send` (owned by `apparmor` 5.0.2-2) attaches the `notify-send` profile to `/usr/bin/notify-send`
and includes `abstractions/dbus-session-strict`:

```text
     5	profile notify-send /usr/bin/notify-send {
     6	    include <abstractions/base>
     7	    include <abstractions/dbus-session-strict>
...
    20	    include if exists <local/notify-send>
```

`/etc/apparmor.d/abstractions/dbus-session-strict` allows the host session bus socket and abstract or `/tmp` sockets,
but no private bus path under an agent runtime directory:

```text
    18	  unix (connect, receive, send, accept) type=stream peer=(addr="@/tmp/dbus-*"),
...
    24	  owner @{run}/user/[0-9]*/bus rw,
...
    36	  owner /tmp/dbus-[0-9a-zA-Z]* rw,
```

`abstractions/bus-session` (included through `abstractions/dbus-session-strict.d/complete`) repeats the exact host bus path:

```text
    21	  owner @{run}/user/@{uid}/bus rw,
```

The private bus of `package/nested-wayland-session/cli` lives in a subdirectory of the runtime directory,
for example `<the run\'s runtime directory>/monochromatic-nested-wayland-session-<pid>-0/bus`,
so the profile's file rule for the socket does not match.
The `notify-send` process is confined by the path-attached profile,
while `dbus-send` and `gdbus` are unconfined.
The same profile also denies `/proc/self/cgroup`,
which `notify-send` ignores.

## Verification

Checked at 2026-12-16T10:00:00-05:00 on this workstation with `notify-send 0.8.9` (`libnotify` 0.8.9-1.1)
and `apparmor` 5.0.2-2.

The test bus was started by the repository's recorder binary:

```sh
monochromatic-nested-wayland-session-notification-recorder \
  --log <a disposable log file> \
  --notifications freedesktop -- /bin/sleep 30
```

With `DBUS_SESSION_BUS_ADDRESS=unix:path=<that bus>`,
the failing and working catalogs were:

- Fails:
  `notify-send --app-name=file-enforcer --urgency=critical 'file-enforcer: write protected' body`
  exits 1 with `Failed to show notification: Could not connect: Permission denied`.
- Works:
  `dbus-send --session --print-reply --dest=org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications.Notify ...`
  exits 0 and the recorder's service records the notification.
- Works:
  `gdbus call --session --dest org.freedesktop.Notifications --object-path /org/freedesktop/Notifications --method org.freedesktop.Notifications.GetServerInformation`
  answers `('monochromatic-nested-wayland-session', 'Monochromatic', '0.6.3', '1.2')`.

The audit log was not readable by this account (`/var/log/audit/audit.log`:
Permission denied);
the denial is shown by the `strace` `EACCES` and the profile text above.

## Verified workarounds

- For tests that must not reach the desktop,
  place a stand-in `notify-send` first on `PATH` that records its arguments
  and forwards one `dbus-send` `Notify` call to the private bus.
  Tradeoff:
  the test exercises the watcher's invocation and the recipient service,
  not the `libnotify` binary itself.
  `package/file-enforcer/cli/tests/binary/watch.rs` used this shape until 2026-12-25,
  when its watcher stopped starting `notify-send` and began posting on the bus itself.
- For the production program,
  no host workaround was applied in this run because the run may not use `sudo`.
  A local profile addition that allows the shared private-bus socket paths would be:

  ```apparmor
  # /etc/apparmor.d/local/notify-send
  owner @{run}/user/@{uid}/monochromatic-nested-wayland-session-*/bus rw,
  owner @{HOME}/temp/agent/**/monochromatic-nested-wayland-session-*/bus rw,
  ```

  Tradeoff:
  it grants access only to sockets named by the repository's private-bus directory pattern,
  not to arbitrary private buses;
  the host session bus rule is unchanged.
  It was not loaded or tested here.

## What does not work

- Moving the private bus socket to `/run/user/1000/bus` would collide with the live desktop session bus.
- Putting the socket under `/tmp/dbus-*` would match the profile,
  but repository rule `ATH` forbids `/tmp`
  for scratch,
  fixtures and caches,
  and the socket would be outside the agent scratch tree.
- Using `gdbus` or `dbus-send` as the production notifier was rejected:
  the repository's desktop notifiers used `notify-send` then,
  and the test stand-in is a test fixture,
  not a production replacement.
  Since 2026-12-25 no program of the repository starts `notify-send`:
  they post through `package/desktop-notification`
  ([the decision](../decision/plain-notify-send-is-deprecated-everywhere.md)),
  whose tests use a private bus without meeting this profile.

## Upstream filing decision

Nothing to file upstream.
The confinement is the workstation's local AppArmor policy attached by path to `/usr/bin/notify-send`;
the package profile intentionally permits only the host session bus.
The fix belongs in `/etc/apparmor.d/local/notify-send` on this machine,
per `AGENTS.md` rule `AAW`.
No GitHub issue or comment is drafted or posted.
