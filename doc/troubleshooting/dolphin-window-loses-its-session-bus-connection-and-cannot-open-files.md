# Dolphin 26.08.3 on KIO 6.32.0: a window off the session bus fails every file open with "Not connected to D-Bus server"

Status:
diagnosis incomplete and unapproved.
What is established:
one Dolphin process had no session-bus connection while its sibling Dolphin processes still had theirs,
and AppArmor did not cause it.
What is open:
why that connection closed.
Investigated on 2026-12-08T07:41:29-05:00 by a Claude Code session;
nobody else has checked this.

## Symptom

Opening any file from one Dolphin window (double-click,
Open With) does nothing visible,
and the window reports "Not connected to D-Bus server".
The user's journal shows the KIO launcher failing for each attempt:

```text
Dec 08 07:37:47 cachyos-pc1 dolphin[1614774]: Failed to launch process as service: "app-mpv@ff70ddd1d9d74e43821a542ccf81cf2c.service" "org.freedesktop.DBus.Error.Disconnected" "Not connected to D-Bus server"
Dec 08 07:38:10 cachyos-pc1 dolphin[1614774]: Failed to launch process as service: "app-vlc@978b8d343f734caf99ff761c0deaba3a.service" "org.freedesktop.DBus.Error.Disconnected" "Not connected to D-Bus server"
```

The same process failed at everything else that needs the session bus,
which tells this apart from a launcher-only fault:

```text
Dec 08 07:33:22 cachyos-pc1 dolphin[1614774]: Some files could not be exported.  QDBusError("org.freedesktop.DBus.Error.Disconnected", "Not connected to D-Bus server")
Dec 08 07:33:26 cachyos-pc1 dolphin[1614774]: Failed to check which JobView API is supported "Not connected to D-Bus server"
Dec 08 07:33:57 cachyos-pc1 dolphin[1614774]: Failed to inhibit suspend for "org.kde.dolphin" with reason "Moving": "Not connected to D-Bus server"
Dec 08 07:38:32 cachyos-pc1 dolphin[1614774]: failed to start transfer QDBusError("org.freedesktop.DBus.Error.Disconnected", "Not connected to D-Bus server")
```

"Some files could not be exported" and "failed to start transfer" are what a drag out of that window logs.
The first of these lines is 2026-12-08T07:33:22-05:00,
and it is also the earliest line in the user journal (searched back 26 hours) containing "Not connected to D-Bus server";
every such line came from that one process.

## Root cause

### What the evidence establishes

1.  The failing process was not on the session bus.
    `busctl --user --list` named six of the seven running `dolphin` processes (pids 462376,
    766668,
    858172,
    1827981,
    2191305, 3903377) and not pid 1614774.
    `ss --unix --processes --all` showed pid 1614774 holding connected sockets to `/run/dbus/system_bus_socket`,
    `/run/user/1000/wayland-1`,
    `/run/user/1000/pulse/native`
    and `/run/systemd/journal/stdout`,
    and none to `/run/user/1000/bus`.
2.  It had been connected earlier in its life.
    KIO picks its launch mode once per process,
    over the session bus,
    and falls back to forking when that query fails
    ([`systemd/systemdprocessrunner.cpp:26-71`][systemdprocessrunner-cpp-26-71]):

    ```cpp
    // src/gui/systemd/systemdprocessrunner.cpp (kio v6.32.0)
    QDBusConnection bus = QDBusConnection::sessionBus();
    // ...
    if (systemdVersion.isNull()) {
        qCWarning(KIO_GUI) << "Failed to determine systemd version, falling back to extremely legacy forking mode.";
        return KProcessRunner::Forking;
    }
    // ...
    static std::once_flag launchModeCalculated;
    static KProcessRunner::LaunchMode launchMode = Forking;
    std::call_once(launchModeCalculated, [] {
        launchMode = calculateLaunchMode();
    ```

    The runner that logs "Failed to launch process as service" is only built when that cached mode is `SystemdAsService`
    ([`kprocessrunner.cpp:67-76`][kprocessrunner-cpp-67-76]):

    ```cpp
    // src/gui/kprocessrunner.cpp (kio v6.32.0)
    switch (SystemdProcessRunner::modeAvailable()) {
    case KProcessRunner::SystemdAsService:
        return new SystemdProcessRunner();
    ```

    So the first launch in this process got an answer from systemd over the session bus,
    and the connection closed some time after that.
    The process's `DBUS_SESSION_BUS_ADDRESS` was `unix:path=/run/user/1000/bus`,
    the same as a healthy sibling's (pid 1827981).
3.  Once the session bus connection is gone,
    Qt never reconnects it.
    Qt's documentation for `QDBusConnection`
    ([`qdbusconnection.cpp:50-51`][qdbusconnection-cpp-50-51]):

    ```cpp
    // src/dbus/qdbusconnection.cpp (qtbase v6.12.1)
        Once disconnected, calling connectToBus() will not reestablish a
        connection, you must create a new QDBusConnection instance.
    ```

    Every later asynchronous call on the dead connection returns at once without touching a socket
    ([`qdbusconnection.cpp:439-443`][qdbusconnection-cpp-439-443]):

    ```cpp
    // src/dbus/qdbusconnection.cpp (qtbase v6.12.1)
    QDBusPendingCall QDBusConnection::asyncCall(const QDBusMessage &message, int timeout) const
    {
        if (!d || !d->connection) {
            return QDBusPendingCall(nullptr); // null pointer -> disconnected
        }
    ```

    The error text is Qt's own constant
    ([`qdbusutil_p.h:143-144`][qdbusutil-p-h-143-144]):

    ```cpp
    // src/dbus/qdbusutil_p.h (qtbase v6.12.1)
        inline QString disconnectedErrorMessage()
        { return QStringLiteral("Not connected to D-Bus server"); }
    ```

4.  KIO does not fall back to forking when the transient-unit call fails.
    The failure path logs and emits the error
    ([`systemdprocessrunner.cpp:165-171`][systemdprocessrunner-cpp-165-171]
    and [`systemdprocessrunner.cpp:255-259`][systemdprocessrunner-cpp-255-259]):

    ```cpp
    // src/gui/systemd/systemdprocessrunner.cpp (kio v6.32.0)
    if (reply.isError()) {
        qCWarning(KIO_GUI) << "Failed to launch process as service:" << m_serviceName << reply.error().name() << reply.error().message();
        return systemdError(reply.error().message());
    }
    // ...
    void SystemdProcessRunner::systemdError(const QString &message)
    {
        Q_EMIT error(message);
        deleteLater();
    }
    ```

    Because the mode was cached as `SystemdAsService`,
    the process keeps building this runner and every open fails the same way until the process exits.

### What is not known

Why the session-bus socket closed,
and when.
Neither side left a record found by the searches in "What does not work".
The process logged nothing to the journal between its start
(the first journal line naming its unit,
`app-org.kde.dolphin@613ff54199f647ff8bf3e8254f696c84.service`,
is at 2026-12-07T16:45:00-05:00)
and the first failure at 2026-12-08T07:33:22-05:00.

## Verification

### Versions under test

- `qt6-base 6.12.1-1` (upstream tag `v6.12.1`,
  commit `5af1a37e31a869cd6eb8a73d82e2c71a450e6634`)
- `kio 6.32.0-1.1` (upstream tag `v6.32.0`,
  commit `4a93c0a703bd132da1628b73c22f4a5a08ae988f`)
- `dolphin 26.08.3-1.1`
- `dbus-broker 37-3.1` (upstream tag `v37`,
  commit `e5b413f573b2c158bff88370944d571379977b7e`)
- `apparmor 4.1.8-2.1`,
  with the `dolphin` profile in complain mode
- Kernel `7.3.6-3-cachyos`,
  Plasma on Wayland

### Harness: is a given Qt process still on the session bus

```sh
# Every connected peer is listed with its pid; a Qt process missing here has lost its session bus for good.
busctl --user --list --no-pager | rg ' dolphin '
# The process's unix sockets; a live session-bus client holds one whose peer is /run/user/1000/bus.
ss --unix --processes --all | rg 'pid=1614774,'
ss --unix --processes --all | rg ' <peer inode> '
```

### Harness: which window belongs to a pid

KWin's scripting interface maps pids to window titles.
The script prints to the `kwin_wayland` journal:

```js
// list-dolphin-windows.js, loaded with org.kde.kwin.Scripting.loadScript and started with org.kde.kwin.Script.run
const out = [];
for (const w of workspace.windowList()) {
  if (w.resourceClass === 'org.kde.dolphin' || w.resourceClass === 'dolphin') {
    const g = w.frameGeometry;
    out.push({ pid: w.pid, caption: w.caption, output: w.output ? w.output.name : null, x: g.x, y: g.y, minimized: w.minimized });
  }
}
print('DOLPHIN-WINDOWS ' + JSON.stringify(out));
```

```sh
id=$(dbus-send --session --print-reply --dest=org.kde.KWin /Scripting org.kde.kwin.Scripting.loadScript string:"$PWD/list-dolphin-windows.js" string:list-dolphin-windows | awk '/int32/ {print $2}')
dbus-send --session --print-reply --dest=org.kde.KWin "/Scripting/Script$id" org.kde.kwin.Script.run
dbus-send --session --print-reply --dest=org.kde.KWin /Scripting org.kde.kwin.Scripting.unloadScript string:list-dolphin-windows
journalctl --user --since '-1min' | rg 'DOLPHIN-WINDOWS'
```

On 2026-12-08T07:45:25-05:00 pid 1614774 was a minimized window titled `Telegram Desktop — Dolphin` on output `DP-2`;
a second window with the same title (pid 2191305,
output `HDMI-A-2`) was healthy.

### Processes on the bus

- On the bus at 2026-12-08T07:41-05:00:
  `dolphin` pids 462376,
  766668,
  858172,
  1827981,
  2191305, 3903377.
- Not on the bus:
  `dolphin` pid 1614774.

### Calls that fail in the disconnected process

All return `org.freedesktop.DBus.Error.Disconnected` with "Not connected to D-Bus server":

- launching an application for a file (`StartTransientUnit` on the systemd user manager)
- exporting dragged files to the document portal and starting the transfer
- checking the job-progress API
- inhibiting suspend during a move

## Workarounds, not yet verified

### Close the broken window and open a new one

A new Dolphin process opens its own session-bus connection on first use
(`sessionBus()` connections "are opened when first used",
[`qdbusconnection.cpp:53-56`][qdbusconnection-cpp-53-56]).
Tradeoff:
the window's tabs and split views go with it unless Dolphin is set to restore the previous session at startup.
Opening the file from another Dolphin window that is still on the bus works around it without closing anything.
Status:
neither had been run when this was written;
the check is `busctl --user --list` naming the new pid,
then opening a file from it.

## What does not work

### AppArmor as the cause

Excluded.
The six healthy siblings run under the same `dolphin` profile in the same complain mode (`/proc/<pid>/attr/apparmor/current` reads `dolphin (complain)` for all seven),
so the profile cannot tell the broken process apart from them.
Across every file in `/var/log/audit/`
(the oldest begins about 47 hours before the check,
before the process started),
pid 1614774 has 637 AppArmor records,
all `apparmor="ALLOWED"` and all `class="file"`,
from 2026-12-08T07:31:41-05:00 to 07:37:26-05:00.
No AppArmor record names `/run/user/1000/bus`,
and there is no `USER_AVC` record (the D-Bus mediation record) for any process.
The profile's `deny` rules name only file paths
(`@{efi}`,
`/opt`,
`/root`,
hidden entries in `/tmp`,
and through `abstractions/deny-sensitive-home` the keyring under `@{run}/user/@{uid}/keyring`),
none of them the bus socket.
An earlier pass of this investigation searched only for `apparmor="DENIED"`;
that search could never match a complain-mode profile,
which logs `ALLOWED`,
so its empty result proved nothing on its own.

### dbus-broker disconnecting the peer for quota or protocol reasons

No record found,
and the emitter is unverified.
dbus-broker 37 has catalog entries for disconnecting a peer that violated the protocol
or could not receive a message it requested
([`dbus-broker.catalog:34-49`][dbus-broker-catalog-34-49]).
Neither message ID (`b209c0d9d1764ab38d13b8e00d1784d6`,
`6fa70fa776044fa28be7a21daf42a108`) appears in the user or system journal at any time.
But the user broker process (pid 4981) has no journal line of its own at all,
only its launcher (`dbus-broker-launch`) does,
so this absence does not prove the broker stayed silent.
The user broker runs with very large quotas (`--max-bytes 100000000000000`),
which makes a quota kick unlikely but not impossible.

### Descriptor exhaustion

Excluded for now:
the process held 37 descriptors against a soft limit of 1024 at the time of the check.
That shows the state at the check,
not at the moment of the disconnect.

### A wrong bus address, or a process that never connected

Excluded by the identical `DBUS_SESSION_BUS_ADDRESS` and by the cached `SystemdAsService` launch mode,
both under "Root cause".

## What to capture next time

The evidence goes away when the window closes,
so before closing a window that shows this:

- `busctl --user --list --no-pager` and `ss --unix --processes --all` for the pid
- `journalctl --user _PID=<pid>` in full,
  and the broker's unit around the same time
- `ls /proc/<pid>/fd | wc --lines` and `/proc/<pid>/limits`
- what the window was doing when it last worked (a drag to another application,
  a large copy,
  a suspend and resume)

## Upstream filing decision

Decided 2026-12-08T07:41:29-05:00:
nothing to file,
because the cause has not been found.
`.out-of-scope/` has no entry for Qt,
KDE or dbus-broker.

1.  Is it really upstream's fault?
    Not shown.
    Qt's no-reconnect behaviour is documented
    ([`qdbusconnection.cpp:50-51`][qdbusconnection-cpp-50-51]),
    and why the socket closed is unknown,
    so no component is known to be at fault.
    A narrower candidate exists:
    KIO could fall back to forking when its cached systemd mode meets a disconnected bus,
    but that only softens the symptom.
2.  Can upstream fix it?
    Unknown until the cause is known.
    The KIO fallback is within KIO's reach.
3.  Do they support this use case?
    Yes:
    opening files from Dolphin is the core use.
4.  Would the repository welcome our contribution?
    Not checked;
    KIO and Dolphin take reports on `bugs.kde.org`,
    not GitHub issues.
5.  Will they likely fix it?
    Not checked.
6.  Prototype?
    None,
    since constraint 1 does not hold.

Duplicate search:
one web search on 2026-12-08 for the launcher error text together with "Not connected to D-Bus server"
found only a 2019 Debian report about running Dolphin as root without a session bus,
which is a different cause.
`bugs.kde.org` was not searched.
No draft is kept,
because there is nothing to report until the cause is found.

[systemdprocessrunner-cpp-26-71]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/systemd/systemdprocessrunner.cpp#L26-L71
[kprocessrunner-cpp-67-76]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/kprocessrunner.cpp#L67-L76
[qdbusconnection-cpp-50-51]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L50-L51
[qdbusconnection-cpp-439-443]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L439-L443
[qdbusutil-p-h-143-144]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusutil_p.h#L143-L144
[systemdprocessrunner-cpp-165-171]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/systemd/systemdprocessrunner.cpp#L165-L171
[systemdprocessrunner-cpp-255-259]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/systemd/systemdprocessrunner.cpp#L255-L259
[qdbusconnection-cpp-53-56]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L53-L56
[dbus-broker-catalog-34-49]: https://github.com/bus1/dbus-broker/blob/e5b413f573b2c158bff88370944d571379977b7e/src/catalog/dbus-broker.catalog#L34-L49
