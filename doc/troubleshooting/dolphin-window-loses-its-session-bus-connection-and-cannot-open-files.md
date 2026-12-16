# apparmor.d's dbus-session profile refuses a file descriptor from /var/mnt, so dbus-broker 37 drops the Dolphin window that sent it

Status:
cause found and a local rule applied,
unapproved and non-final.
Investigated and fixed on 2026-12-08 by a Claude Code session;
the owner reported at 2026-12-08T10:19-05:00 that Dolphin works again,
and nobody else has checked the diagnosis.
The local rule was removed at 2026-12-08T12:18:06-05:00,
after the 860 drive moved to `/mnt/encrypted`,
which the profile's own `owner @{MOUNTS}/** r,` covers;
the probe in the section "Harness" then kept its connection for `/mnt/encrypted/Archive.sqfs`
(section "Two `/var/mnt` rules leave and two follow the 860 drive to `/mnt/encrypted`" of
[`cachyos-apparmor-enforcement-workload-tuning.md`](cachyos-apparmor-enforcement-workload-tuning.md)).

## Symptom

Opening any file from one Dolphin window (double-click,
Open With) does nothing visible,
and the window reports "Not connected to D-Bus server".
The user's journal shows the KIO launcher failing for each attempt:

```text
Dec 08 07:37:47 cachyos-pc1 dolphin[1614774]: Failed to launch process as service: "app-mpv@ff70ddd1d9d74e43821a542ccf81cf2c.service" "org.freedesktop.DBus.Error.Disconnected" "Not connected to D-Bus server"
Dec 08 07:38:10 cachyos-pc1 dolphin[1614774]: Failed to launch process as service: "app-vlc@978b8d343f734caf99ff761c0deaba3a.service" "org.freedesktop.DBus.Error.Disconnected" "Not connected to D-Bus server"
```

The same process failed at everything else that needs the session bus:

```text
Dec 08 07:33:22 cachyos-pc1 dolphin[1614774]: Some files could not be exported.  QDBusError("org.freedesktop.DBus.Error.Disconnected", "Not connected to D-Bus server")
Dec 08 07:33:26 cachyos-pc1 dolphin[1614774]: Failed to check which JobView API is supported "Not connected to D-Bus server"
Dec 08 07:33:57 cachyos-pc1 dolphin[1614774]: Failed to inhibit suspend for "org.kde.dolphin" with reason "Moving": "Not connected to D-Bus server"
Dec 08 07:38:32 cachyos-pc1 dolphin[1614774]: failed to start transfer QDBusError("org.freedesktop.DBus.Error.Disconnected", "Not connected to D-Bus server")
```

The first of these lines,
at 2026-12-08T07:33:22-05:00,
is the earliest line containing "Not connected to D-Bus server" in the user journal (searched back 26 hours),
and every such line came from that one process.
The other six Dolphin processes stayed on the bus.

## Root cause

The chain,
from the drag to the dead window:

1.  A drag out of Dolphin exports the dragged files to the document portal
    by sending an open descriptor for each file over the session bus
    ([`kurlmimedata.cpp:353-370`][kurlmimedata-cpp-353-370]):

    ```cpp
    // src/lib/io/kurlmimedata.cpp (kcoreaddons v6.32.0)
    auto reply = iface->AddFiles(transferId, pendingFds, {});
    reply.waitForFinished();
    if (reply.isError()) {
        qCWarning(KCOREADDONS_DEBUG) << "Some files could not be exported. " << reply.error();
    // ...
    const int fd = open(QFile::encodeName(path).constData(), O_RDONLY | O_CLOEXEC | O_NONBLOCK);
    // ...
    pendingFds << QDBusUnixFileDescriptor(fd);
    ```

2.  The user's bus daemon runs confined by the `dbus-session` profile in enforce mode
    (`/proc/4981/attr/apparmor/current` reads `dbus-session (enforce)`).
    That profile lets it read the files it is handed only under the home folder and `@{MOUNTS}`
    (`/etc/apparmor.d/dbus-session:98-100`):

    ```text
    # /etc/apparmor.d/dbus-session
      owner @{HOME}/** r,
      owner @{att}/@{HOME}/** rk,
      owner @{MOUNTS}/** r,
    ```

    and `@{MOUNTS}` does not include `/var/mnt`
    (`/etc/apparmor.d/tunables/multiarch.d/system:13-16`,
    the same as upstream's [`system:13-16`][apparmord-system-13-16]):

    ```text
    # /etc/apparmor.d/tunables/multiarch.d/system
    @{MOUNTDIRS}=/media/ @{run}/media/@{user}/ /mnt/
    @{MOUNTS}=@{MOUNTDIRS}/*/ @{run}/user/@{uid}/gvfs/
    ```

    So when Dolphin sent a descriptor for a folder under `/var/mnt/encrypted`,
    AppArmor refused it to the bus daemon,
    in the same second as Dolphin's first error:

    ```text
    type=AVC msg=audit(1796733202.526:1246903): apparmor="DENIED" operation="file_receive" class="file" profile="dbus-session" name="/var/mnt/encrypted/old-nvme-live-files-2026-11-28/home/user/low/" pid=4981 comm="dbus-broker" requested_mask="r" denied_mask="r"
    ```

    AppArmor checks a passed descriptor only when the sender was confined;
    a descriptor opened by an unconfined process counts as delegated and passes
    ([`file.c:652-659`][apparmor-file-c-652-659]).
    Dolphin runs under its own `dolphin` profile (complain mode),
    so its descriptors are checked:

    ```c
    // security/apparmor/file.c (linux v7.3)
    	 * Note: the test for !unconfined(flabel) is to handle file
    	 *       delegation from unconfined tasks
    	 */
    	denied = request & ~fctx->allow;
    	if (unconfined(label) || __file_is_delegated(flabel) ||
    ```

3.  The kernel drops a refused descriptor and marks the message's control data as truncated
    ([`scm.c:396-420`][scm-c-396-420]):

    ```c
    // net/core/scm.c (linux v7.3)
    	for (i = 0; i < fdmax; i++) {
    		err = scm_recv_one_fd(scm->fp->fp[i], cmsg_data + i, o_flags, notrunc);
    		if (err < 0)
    			break;
    	}
    // ...
    	if (i < scm->fp->count || (scm->fp->count && fdmax <= 0))
    		msg->msg_flags |= MSG_CTRUNC;
    ```

4.  dbus-broker disconnects any client whose message arrives with `MSG_CTRUNC`,
    by design ([`socket.c:598-634`][socket-c-598-634]):

    ```c
    // src/dbus/socket.c (dbus-broker v37)
                     * However, FDs are also dropped if the security layer refused
                     * the transmission of the FD in question. This means, if an
                     * LSM refuses the D-Bus client to send us an FD, the FD is
                     * just dropped and MSG_CTRUNC will be set. This can be
                     * triggered by clients.
    // ...
                     * Our only possible way to deal with this is
                     * to disconnect the client.
                     */
                    socket_close(socket);
    ```

    No journal line from the broker records the disconnect.

5.  Qt never reconnects a lost bus connection
    ([`qdbusconnection.cpp:50-51`][qdbusconnection-cpp-50-51]),
    and every later call on it fails at once with Qt's constant text
    ([`qdbusconnection.cpp:439-443`][qdbusconnection-cpp-439-443],
    [`qdbusutil_p.h:143-144`][qdbusutil-p-h-143-144]):

    ```cpp
    // src/dbus/qdbusconnection.cpp (qtbase v6.12.1)
        Once disconnected, calling connectToBus() will not reestablish a
        connection, you must create a new QDBusConnection instance.
    // ...
        if (!d || !d->connection) {
            return QDBusPendingCall(nullptr); // null pointer -> disconnected
        }
    // src/dbus/qdbusutil_p.h (qtbase v6.12.1)
        { return QStringLiteral("Not connected to D-Bus server"); }
    ```

6.  KIO picked its launch mode once,
    over the session bus,
    while the connection was alive,
    and keeps it for the life of the process
    ([`systemdprocessrunner.cpp:26-71`][systemdprocessrunner-cpp-26-71],
    [`kprocessrunner.cpp:67-76`][kprocessrunner-cpp-67-76]).
    In that mode a failed transient-unit call only reports the error;
    it does not fall back to starting the program directly
    ([`systemdprocessrunner.cpp:165-171`][systemdprocessrunner-cpp-165-171],
    [`systemdprocessrunner.cpp:255-259`][systemdprocessrunner-cpp-255-259]):

    ```cpp
    // src/gui/systemd/systemdprocessrunner.cpp (kio v6.32.0)
    static std::once_flag launchModeCalculated;
    // ...
    if (reply.isError()) {
        qCWarning(KIO_GUI) << "Failed to launch process as service:" << m_serviceName << reply.error().name() << reply.error().message();
        return systemdError(reply.error().message());
    }
    ```

    So every file open from that window fails until the process exits.
    The process had no `_KDE_APPLICATIONS_AS_*` override in its environment,
    so the mode came from the bus query.

### The earlier reading was wrong

A first pass,
committed as `8de0c2fe3d`,
concluded that AppArmor was not the cause and that the cause was unknown.
Every AppArmor search in that pass looked at the `dolphin` profile,
at pid 1614774,
or at records naming the bus socket's path.
The refusal was recorded against the bus daemon's profile and pid (4981) and named the dragged folder,
so none of those searches could match it.
The six healthy Dolphin windows under the same profile ruled out Dolphin's profile,
not AppArmor.

## Verification

### Versions under test

- `qt6-base 6.12.1-1` (upstream tag `v6.12.1`,
  commit `5af1a37e31a869cd6eb8a73d82e2c71a450e6634`)
- `kio 6.32.0-1.1` (tag `v6.32.0`,
  commit `4a93c0a703bd132da1628b73c22f4a5a08ae988f`)
- `kcoreaddons 6.32.0-1.1` (tag `v6.32.0`,
  commit `19b95cd96ca7d81e392661b463dbf55b3c7a9e79`)
- `dolphin 26.08.3-1.1`
- `dbus-broker 37-3.1` (tag `v37`,
  commit `e5b413f573b2c158bff88370944d571379977b7e`)
- `apparmor 4.1.8-2.1`;
  the apparmor.d profiles under `/etc/apparmor.d` belong to no package
- Kernel `7.3.6-3-cachyos` (source cited at tag `v7.3`,
  commit `c03c1a14507dfaf8b856c2608f9ac216021fc222`)

### Harness

The probe sends one descriptor over the session bus to a name nobody owns,
so nothing receives it and nothing changes;
the bus daemon still has to receive the descriptor first:

```py
# send-one-fd-over-the-session-bus.py
# Sends one file descriptor over the session bus to a name nobody owns, then reports whether the bus kept the connection.
import os, sys
from gi.repository import Gio, GLib
path = sys.argv[1]
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
fd = os.open(path, os.O_RDONLY)
fds = Gio.UnixFDList.new()
fds.append(fd)
os.close(fd)
try:
    bus.call_with_unix_fd_list_sync('org.example.FdProbeThatDoesNotExist', '/', 'org.example.FdProbe', 'Take',
        GLib.Variant('(h)', (0,)), None, Gio.DBusCallFlags.NONE, 5000, fds, None)
    print('reply: success')
except GLib.Error as error:
    print('reply error:', error.message)
print('connection closed afterwards:', bus.is_closed())
```

Run it confined like Dolphin;
an unconfined run never reproduces,
because of the delegation rule in step 2:

```sh
aa-exec --profile=dolphin -- python3 -I send-one-fd-over-the-session-bus.py /var/mnt/encrypted/Archive.sqfs
sudo tail -n 2000 /var/log/audit/audit.log | grep --fixed-strings 'operation="file_receive"'
```

### Before the rule, 2026-12-08T08:00:26-05:00

- Sender confined as `dolphin`,
  file `/home/user/.bashrc`:
  `ServiceUnknown: The name is not activatable`,
  connection kept,
  no denial.
- Sender confined as `dolphin`,
  file `/var/mnt/encrypted/Archive.sqfs`:
  `The connection is closed`,
  connection closed,
  and `apparmor="DENIED" operation="file_receive" class="file" profile="dbus-session" name="/var/mnt/encrypted/Archive.sqfs" pid=4981`.
- Sender unconfined,
  either file:
  `ServiceUnknown`,
  connection kept,
  no denial.

### After the rule, 2026-12-08T08:00:47-05:00

- Sender confined as `dolphin`,
  both files:
  `ServiceUnknown`,
  connection kept,
  no denial.

## Verified workarounds

### Widen the dbus-session profile for /var/mnt

Applied at 2026-12-08T08:00:47-05:00 in a new `/etc/apparmor.d/local/dbus-session`,
then `apparmor_parser --replace /etc/apparmor.d/dbus-session`:

```text
# /etc/apparmor.d/local/dbus-session (new; the file did not exist)
owner /var/mnt/*/** r,
```

The rule mirrors the profile's own `owner @{MOUNTS}/** r,` for drives mounted under `/var/mnt/<name>/`.
Tradeoffs:
the bus daemon may now read the user's own files on every drive mounted there,
not only `encrypted`;
a file owned by another user under `/var/mnt` is still refused,
and a drag of one still disconnects the window,
just as it would under the home folder;
a drive mounted anywhere else outside `@{MOUNTS}` still has this failure.
The rule and its proof are also logged in
[`cachyos-apparmor-enforcement-workload-tuning.md`](cachyos-apparmor-enforcement-workload-tuning.md).

### Restart the window that lost its connection

The rule prevents new disconnects but cannot reconnect a window already cut off.
Close that window and open a new one;
a new process opens its own connection on first use
([`qdbusconnection.cpp:53-56`][qdbusconnection-cpp-53-56]).
Tradeoff:
its tabs and split views go with it,
unless Dolphin is set to restore the previous session.

Two windows had the same title,
`Telegram Desktop — Dolphin`,
and on 2026-12-08 the owner closed three healthy windows while the broken one stayed open.
It failed again at 08:14:56,
08:36:15 and 09:05:22 (journal,
pid 1614774).
Close it by pid instead,
after mapping pids to windows as shown in section `Restart the window that lost its connection`:
at 2026-12-08T10:23:19-05:00,
with the owner's go-ahead,
`kill -TERM 1614774` ended it within a second,
and `busctl --user --list` then named every remaining `dolphin` process (pids 462376,
766668,
2191305).

To find which window a pid belongs to,
ask KWin through its scripting interface:

```js
// list-dolphin-windows.js, loaded with org.kde.kwin.Scripting.loadScript and started with org.kde.kwin.Script.run
const out = [];
for (const w of workspace.windowList()) {
  if (w.resourceClass === 'org.kde.dolphin' || w.resourceClass === 'dolphin') {
    out.push({ pid: w.pid, caption: w.caption, output: w.output ? w.output.name : null, minimized: w.minimized });
  }
}
print('DOLPHIN-WINDOWS ' + JSON.stringify(out));
```

The script prints to the `kwin_wayland` journal.

## What does not work

### Looking for the refusal under Dolphin's profile

Dolphin's `dolphin` profile is in complain mode,
and its 637 AppArmor records for pid 1614774 are all `apparmor="ALLOWED"`.
The refusal is on the receiving side,
so search every profile's `operation="file_receive"` records,
or every `DENIED` record in the minute of the first error.

### Reproducing from an unconfined shell

A descriptor opened by an unconfined process passes the bus daemon's profile whatever its path,
so the probe must run under a confining profile (`aa-exec --profile=dolphin`).

### Bus quotas, descriptor exhaustion, a wrong bus address

Each was checked in the first pass and gave no sign:
dbus-broker's quota and protocol-violation catalog messages
([`dbus-broker.catalog:34-49`][dbus-broker-catalog-34-49]) appear nowhere in the journal,
the process held 37 descriptors against a limit of 1024,
and its `DBUS_SESSION_BUS_ADDRESS` matched a healthy window's.

## Upstream filing decision

Decided 2026-12-08:
nothing to file.
`.out-of-scope/` has no entry for apparmor.d,
dbus-broker,
Qt or KDE.

1.  Is it really upstream's fault?
    No.
    dbus-broker disconnects on `MSG_CTRUNC` by design,
    as its own comment explains.
    apparmor.d's `@{MOUNTS}` lists the common mount folders,
    and the profile includes `local/dbus-session` for site paths such as this machine's `/var/mnt`.
    Qt's no-reconnect behaviour is documented.
    The one candidate change is in KIO,
    which could start the program directly when its cached systemd mode meets a closed bus,
    but that would only hide this window's state.
2.  Can upstream fix it?
    Not needed,
    by constraint 1.
3.  Do they support this use case?
    Dolphin drags and opens files,
    yes;
    a mount folder outside `@{MOUNTS}` is a local layout.
4.  Would the repository welcome our contribution?
    Not checked,
    since constraint 1 fails.
5.  Will they likely fix it?
    Not checked.
6.  Prototype?
    None,
    since constraint 1 fails.

Duplicate search,
2026-12-08:
`gh search issues --repo roddhjav/apparmor.d 'file_receive dbus-session'` returned nothing,
and `gh search issues --repo roddhjav/apparmor.d 'var/mnt'` returned only issues about other profiles.
No draft is kept.

[apparmor-file-c-652-659]: https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/security/apparmor/file.c#L652-L659
[apparmord-system-13-16]: https://github.com/roddhjav/apparmor.d/blob/4d09f60e830a2c8a0ed4a56a7a804e8a679db460/apparmor.d/tunables/multiarch.d/system#L13-L16
[dbus-broker-catalog-34-49]: https://github.com/bus1/dbus-broker/blob/e5b413f573b2c158bff88370944d571379977b7e/src/catalog/dbus-broker.catalog#L34-L49
[kprocessrunner-cpp-67-76]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/kprocessrunner.cpp#L67-L76
[kurlmimedata-cpp-353-370]: https://github.com/KDE/kcoreaddons/blob/19b95cd96ca7d81e392661b463dbf55b3c7a9e79/src/lib/io/kurlmimedata.cpp#L353-L370
[qdbusconnection-cpp-439-443]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L439-L443
[qdbusconnection-cpp-50-51]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L50-L51
[qdbusconnection-cpp-53-56]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L53-L56
[qdbusutil-p-h-143-144]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusutil_p.h#L143-L144
[scm-c-396-420]: https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/net/core/scm.c#L396-L420
[socket-c-598-634]: https://github.com/bus1/dbus-broker/blob/e5b413f573b2c158bff88370944d571379977b7e/src/dbus/socket.c#L598-L634
[systemdprocessrunner-cpp-165-171]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/systemd/systemdprocessrunner.cpp#L165-L171
[systemdprocessrunner-cpp-255-259]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/systemd/systemdprocessrunner.cpp#L255-L259
[systemdprocessrunner-cpp-26-71]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/gui/systemd/systemdprocessrunner.cpp#L26-L71
