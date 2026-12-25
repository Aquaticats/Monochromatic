# KConfig 6.33.0 on Qt 6.12.1: `kwriteconfig6 --notify` can exit with its change signal unsent

**Written by Claude** on 2026-12-25:
the investigation,
the runs and the filing decision.
Not approved and not final:
the owner has not accepted,
rejected or edited it.
Nothing was posted anywhere.

`kwriteconfig6 --notify` writes the file,
exits 0 and sometimes announces nothing.
QtDBus does not give the signal to libdbus when KConfig asks for it to be sent.
It posts the signal to a thread of its own,
and at process exit that thread can be told to stop before it has taken the signal up.
A running program then keeps the old value until something makes it read the file again.
The fault is in QtDBus,
so it is not limited to KConfig:
a Qt program that sends a signal and returns from `main` sometimes loses it the same way.

## Symptom

- The new value is in the file.
  `kwriteconfig6` exits 0 and prints nothing,
  so there is no error string to search for.
- A program that watches the file through KConfig does not react.
- For a channel's pop-up switch:
  `ShowPopups=false` is in `plasmanotifyrc`,
  and the pop-up still appears until `plasmashell` is restarted.
- `dbus-monitor` shows no `member=ConfigChanged` for that write.
- Running the same command again announces nothing.
  See "What does not work".

It was met in a trial on Plasma 6.8.4 in a container on 2026-12-24.
One replay showed a pop-up although the entry was in the file.
Signals were not recorded in that run,
so it fits this loss and is not shown to be it.
A count on a private bus without Plasma then lost 16 of 120 signals:
of 40 writes a round,
36,
34 and 34 arrived,
while `dbus-send`,
taking turns with it,
delivered 40,
40 and 40.
Every write was in the file.

## Root cause

### The tool writes, asks for the signal and returns

`kwriteconfig6` syncs,
deletes its `KConfig` and returns:

```cpp
// src/kreadconfig/kwriteconfig.cpp:98-101 (KConfig v6.33.0)
    konfig->syncNow();
    delete konfig;
    return 0;
}
```

[`kwriteconfig.cpp`][kw-write].
The sync calls `notifyClients` for the groups it wrote:

```cpp
// src/core/kconfig.cpp:542-547 (KConfig v6.33.0)
    if (!notifyGroupsLocal.isEmpty() && !isAbsolutePath) {
        d->notifyClients(notifyGroupsLocal, kconfigDBusSanitizePath(QLatin1Char('/') + name()));
    }
    if (!notifyGroupsGlobal.isEmpty()) {
        d->notifyClients(notifyGroupsGlobal, QStringLiteral("/kdeglobals"));
    }
```

[`kconfig.cpp`, the call][kc-sync].
That function sends through QtDBus and does not look at the result:

```cpp
// src/core/kconfig.cpp:649-651 (KConfig v6.33.0)
    QDBusMessage message = QDBusMessage::createSignal(path, QStringLiteral("org.kde.kconfig.notify"), QStringLiteral("ConfigChanged"));
    message.setArguments({QVariant::fromValue(changes)});
    QDBusConnection::sessionBus().send(message);
```

[`kconfig.cpp`, the send][kc-notify].

### `send()` posts an event to another thread

Qt documents the return value of `QDBusConnection::send()` as a statement about queueing:

```cpp
// src/dbus/qdbusconnection.cpp:302-306 (qtbase v6.12.1)
    Sends the \a message over this connection, without waiting for a
    reply. This is suitable for errors, signals, and return values as
    well as calls whose return values are not necessary.

    Returns \c true if the message was queued successfully, false otherwise.
```

[`qdbusconnection.cpp`][qt-doc].
The private function behind it emits a Qt signal of the connection object and returns `true`:

```cpp
// src/dbus/qdbusintegrator.cpp:1981-1982 (qtbase v6.12.1)
    emit messageNeedsSending(nullptr, msg);
    return true;
```

[`qdbusintegrator.cpp`, the emit][qt-send].
The connection has no explicit type,
so it is an automatic one:

```cpp
// src/dbus/qdbusintegrator.cpp:1058-1059 (qtbase v6.12.1)
    connect(this, &QDBusConnectionPrivate::messageNeedsSending,
            this, &QDBusConnectionPrivate::sendInternal);
```

[`qdbusintegrator.cpp`, the connect][qt-connect].
The connection object belongs to Qt's D-Bus thread.
The manager of that thread is itself the thread object,
and moves itself into the thread it runs:

```cpp
// src/dbus/qdbusconnectionmanager.cpp:105-112 (qtbase v6.12.1)
    moveToThread(this);         // ugly, don't do this in other projects

#ifdef Q_OS_WIN
    // prevent the library from being unloaded on Windows. See comments in the function.
    preventDllUnload();
#endif
    defaultBuses[0] = defaultBuses[1] = nullptr;
    start();
```

[`qdbusconnectionmanager.cpp`, the constructor][qt-self].
Connecting to the bus runs there,
while the caller waits:

```cpp
// src/dbus/qdbusconnectionmanager.cpp:168-170 (qtbase v6.12.1)
    QMetaObject::invokeMethod(this, &QDBusConnectionManager::doConnectToStandardBus,
                              Qt::BlockingQueuedConnection, qReturnArg(result), type, name,
                              suspendedDelivery);
```

[`qdbusconnectionmanager.cpp`, the blocking call][qt-blocking].
And there the object is created:

```cpp
// src/dbus/qdbusconnectionmanager.cpp:209 (qtbase v6.12.1)
    d = new QDBusConnectionPrivate;
```

[`qdbusconnectionmanager.cpp`, the object][qt-new].
An automatic connection to an object of another thread is queued:

```cpp
// src/corelib/kernel/qobject.cpp:4392-4394 (qtbase v6.12.1)
            if ((c->connectionType == Qt::AutoConnection && !receiverInSameThread)
                || (c->connectionType == Qt::QueuedConnection)) {
                queued_activate(sender, signal_index, c, argv);
```

[`qobject.cpp`][qt-auto].
So when `send()` returns,
libdbus has not seen the message.
It is an event waiting for the D-Bus thread.

### The process ends while the event still waits

After `main` returns,
the destructor of the static `QDBusConnectionManager` tells that thread to leave its event loop and waits for it:

```cpp
// src/dbus/qdbusconnectionmanager.cpp:115-119 (qtbase v6.12.1)
QDBusConnectionManager::~QDBusConnectionManager()
{
    quit();
    wait();
}
```

[`qdbusconnectionmanager.cpp`, the destructor][qt-dtor].
`quit()` goes to `exit()`,
which sets the loop's exit flag:

```cpp
// src/corelib/thread/qthread.cpp:775-786 (qtbase v6.12.1)
void QThread::exit(int returnCode)
{
    Q_D(QThread);
    QMutexLocker locker(&d->mutex);
    d->exited = true;
    d->returnCode = returnCode;
    d->data->quitNow = true;
    for (int i = 0; i < d->data->eventLoops.size(); ++i) {
        QEventLoop *eventLoop = d->data->eventLoops.at(i);
        eventLoop->exit(returnCode);
    }
}
```

[`qthread.cpp`][qt-exit].
The loop reads the flag between two iterations:

```cpp
// src/corelib/kernel/qeventloop.cpp:197-198 (qtbase v6.12.1)
    while (!d->exit.loadAcquire())
        processEvents(flags | WaitForMoreEvents | EventLoopExec);
```

[`qeventloop.cpp`][qt-loop].
If the flag is set before the D-Bus thread has started the iteration that would take the event up,
the thread leaves,
and the event is never handled.
The thread then closes its connections:

```cpp
// src/dbus/qdbusconnectionmanager.cpp:143-161 (qtbase v6.12.1)
void QDBusConnectionManager::run()
{
    exec();

    // cleanup:
    const auto locker = qt_scoped_lock(mutex);
    for (QDBusConnectionPrivate *d : std::as_const(connectionHash)) {
        if (!d->ref.deref()) {
            delete d;
        } else {
            d->closeConnection();
            d->moveToThread(nullptr);     // allow it to be deleted in another thread
        }
    }
    connectionHash.clear();

    // allow deletion from any thread without warning
    moveToThread(nullptr);
}
```

[`qdbusconnectionmanager.cpp`, the clean-up][qt-run].

```cpp
// src/dbus/qdbusintegrator.cpp:1127-1133 (qtbase v6.12.1)
    if (oldMode == ClientMode || oldMode == PeerMode) {
        if (connection) {
            q_dbus_connection_close(connection);
            // send the "close" message
            while (q_dbus_connection_dispatch(connection) == DBUS_DISPATCH_DATA_REMAINS)
                ;
        }
```

[`qdbusintegrator.cpp`, the close][qt-close].
The function that would have given the message to libdbus is this one,
and in that case it does not run:

```cpp
// src/dbus/qdbusintegrator.cpp:2201-2202 (qtbase v6.12.1)
    if (isNoReply && q_dbus_connection_send(connection, msg, nullptr)) {
        // success
```

[`qdbusintegrator.cpp`, `sendInternal`][qt-sendinternal].

Threading outgoing messages is deliberate:
the [commit that brought the thread in][qt-threads] says QtDBus now uses threads for incoming and outgoing messages,
for thread safety and so that a blocked main thread stops nothing.
It does not say what happens to a send still pending at exit.

### Why only sometimes

It is a race between the main thread reaching `quit()` and the D-Bus thread starting its next loop iteration.
The harness of "Verification" plants a delay on each side:

- D-Bus thread held for 100 ms after each iteration:
  0 of 20 signals reached the bus,
  and libdbus was never asked to send one.
- Main thread's `quit()` delayed by 100 ms:
  20 of 20 reached the bus.

Without any planted delay or preloaded code,
`strace` of 120 writes showed the same split.
107 signals arrived.
In the 13 lost runs no thread passed `ConfigChanged` to a send call.
One of each,
trimmed,
where 3109 and 3073 are main threads and 3110 and 3074 are D-Bus threads:

```text
# strace --follow-forks --trace=sendmsg,sendto,write,writev,exit_group, lost
3110 sendto(5, "BEGIN\r\n", 7, MSG_NOSIGNAL, NULL, 0) = 7
3110 sendmsg(5, ... "Hello" ..., MSG_NOSIGNAL) = 128
3110 write(4, "\1\0\0\0\0\0\0\0", 8) = 8
3109 exit_group(0) = ?
```

```text
# the same trace, delivered
3074 sendmsg(5, ... "Hello" ..., MSG_NOSIGNAL) = 128
3074 sendmsg(5, ... "/plasmanotifyrc" ... "ConfigChanged" ..., MSG_NOSIGNAL) = 170
3073 exit_group(0) = ?
```

### The earlier reading, that the message was not written out in time

The trial inferred that the process ends before the message is written out,
and did not read QtDBus.
The process does end first.
The message is not waiting where "written out" suggests,
in libdbus's outgoing queue,
but one step earlier,
in Qt's event queue.
What disproves the libdbus reading:

- No lost run watched with the shim had passed the message to libdbus,
  and no lost run under `strace` had put it in a send call.
- Calling `dbus_connection_flush` right after `dbus_connection_send` changed nothing:
  0 of 20 with the D-Bus thread held,
  as without the flush.
- A QtDBus patched only to flush before it closes still lost 10 of 200.

There is a second,
separate drop behind the first one.
QtDBus does not call `dbus_connection_flush`:
no file under `src/dbus` names it at `v6.12.1`,
neither do `qdbusintegrator.cpp`,
`qdbusconnectionmanager.cpp` and `qdbus_symbols_p.h` on `dev`,
and the installed `libQt6DBus.so.6` imports no such symbol.
libdbus's own documentation says to flush
[if the application is expected to exit before running its main loop][dbus-doc].
With the first drop fixed and no flush,
processes that sent 100 signals of 64 KiB each lost part of them.
`kwriteconfig6`'s one small signal did not meet this:
in every one of its runs where that was recorded,
libdbus's queue was empty at close.

## Verification

### Versions

- Container from the CachyOS image:
  `kconfig` 6.33.0 (tag `v6.33.0`),
  `qt6-base` 6.12.1 (tag `v6.12.1`),
  `dbus` 1.16.6,
  `glib2` 2.90.3.
  The workstation has the same `kconfig` and `qt6-base` releases.
- Other releases are listed under "What fails".

### Harness

Everything runs in a container on a bus and a `HOME` of its own,
so nothing reaches the desktop's session bus or the account's settings.

```dockerfile
# Containerfile
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest
FROM ${CACHYOS_IMAGE}
RUN sed --in-place 's/^\[options\]/[options]\nDisableSandbox/' /etc/pacman.conf \
 && pacman --sync --refresh --sysupgrade --noconfirm \
 && pacman --sync --noconfirm --needed kconfig qt6-base dbus glib2 gcc pkgconf
COPY send-and-exit.cpp hold-the-dbus-thread.c count.sh /harness/
WORKDIR /harness
RUN flags="$(pkg-config --cflags --libs Qt6DBus)" \
 && g++ -O2 -fPIC -o send-and-exit send-and-exit.cpp $flags \
 && g++ -O2 -fPIC -DROUND_TRIP -o send-then-call send-and-exit.cpp $flags \
 && gcc -O2 -shared -fPIC -o shim.so hold-the-dbus-thread.c $(pkg-config --cflags --libs dbus-1 glib-2.0) -ldl
CMD ["dbus-run-session", "--", "sh", "/harness/count.sh"]
```

```cpp
// send-and-exit.cpp
// Sends through QtDBus and returns from main. Arguments: an id, then optionally how many signals and how many bytes each.
// Built with -DROUND_TRIP it makes one blocking call to the bus before returning.
#include <QCoreApplication>
#include <QDBusConnection>
#include <QDBusMessage>

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    const QStringList arguments = app.arguments();
    const QString id = arguments.value(1, QStringLiteral("id"));
    const int count = arguments.value(2, QStringLiteral("1")).toInt();
    const int padding = arguments.value(3, QStringLiteral("0")).toInt();
    bool queued = true;
    for (int index = 0; index < count; ++index) {
        QDBusMessage signal = QDBusMessage::createSignal(QStringLiteral("/probe"), QStringLiteral("org.example.probe"),
                                                         QStringLiteral("Changed"));
        signal << id << QString(padding, QLatin1Char('x'));
        queued = QDBusConnection::sessionBus().send(signal) && queued;
    }
#ifdef ROUND_TRIP
    QDBusConnection::sessionBus().call(QDBusMessage::createMethodCall(
        QStringLiteral("org.freedesktop.DBus"), QStringLiteral("/org/freedesktop/DBus"),
        QStringLiteral("org.freedesktop.DBus.Peer"), QStringLiteral("Ping")));
#endif
    return queued ? 0 : 1;
}
```

```c
// hold-the-dbus-thread.c
// LD_PRELOAD shim: reports when libdbus is handed the signal, and can plant a delay on either side of the race.
#define _GNU_SOURCE
#include <dbus/dbus.h>
#include <dlfcn.h>
#include <glib.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>

static void pause_ms(const char *variable) {
  const char *value = getenv(variable);
  if (value) usleep(atoi(value) * 1000);
}

dbus_bool_t dbus_connection_send(DBusConnection *connection, DBusMessage *message, dbus_uint32_t *serial) {
  dbus_bool_t (*real)(DBusConnection *, DBusMessage *, dbus_uint32_t *) = dlsym(RTLD_NEXT, "dbus_connection_send");
  dbus_bool_t result = real(connection, message, serial);
  const char *member = dbus_message_get_member(message);
  if (member && strcmp(member, "ConfigChanged") == 0) {
    fprintf(stderr, "dbus_connection_send(ConfigChanged)\n");
    if (getenv("FLUSH_AFTER_SEND")) dbus_connection_flush(connection);
  }
  return result;
}

// QThread::quit(), which the main thread calls on Qt's D-Bus thread while the process exits
void _ZN7QThread4quitEv(void *thread) {
  void (*real)(void *) = dlsym(RTLD_NEXT, "_ZN7QThread4quitEv");
  pause_ms("DELAY_QUIT_MS");
  real(thread);
}

// Qt runs one iteration of a thread's event loop through this GLib call
gboolean g_main_context_iteration(GMainContext *context, gboolean may_block) {
  gboolean (*real)(GMainContext *, gboolean) = dlsym(RTLD_NEXT, "g_main_context_iteration");
  gboolean result = real(context, may_block);
  if (syscall(SYS_gettid) != getpid()) pause_ms("HOLD_DBUS_THREAD_MS");
  return result;
}
```

```sh
#!/bin/sh
# count.sh
# Run it under dbus-run-session, so the bus is this run's own. HOME is a new folder.
# Prints, for each way of sending, how many of its signals reached the bus.
HOME=$(mktemp -d)
export HOME
log=$HOME/bus.log
dbus-monitor --session "type='signal',interface='org.kde.kconfig.notify'" \
  "type='signal',interface='org.example.probe'" > "$log" &
monitor=$!
sleep 1

# notify NAME [VARIABLE=VALUE...]: kwriteconfig6 --notify writes the new group NAME-NUMBER-end
notify() {
  name=$1
  shift
  env "$@" kwriteconfig6 --notify --file plasmanotifyrc --group Services --group "$name-$number-end" \
    --key ShowPopups --type bool false 2>> "$HOME/trace-$name"
}

number=0
while [ "$number" -lt 1000 ]; do
  number=$((number + 1))
  notify kwriteconfig6
  /harness/send-and-exit "qtdbus-$number-end"
  /harness/send-then-call "qtdbus-then-call-$number-end"
  dbus-send --session --type=signal /probe org.example.probe.Changed "string:dbus-send-$number-end"
done
number=0
while [ "$number" -lt 20 ]; do
  number=$((number + 1))
  notify held LD_PRELOAD=/harness/shim.so HOLD_DBUS_THREAD_MS=100
  notify held-and-flushed LD_PRELOAD=/harness/shim.so HOLD_DBUS_THREAD_MS=100 FLUSH_AFTER_SEND=1
  notify quit-delayed LD_PRELOAD=/harness/shim.so DELAY_QUIT_MS=100
done
sleep 2
kill "$monitor"

# report NAME SENT
report() {
  echo "$1: $(grep -c "$1-[0-9]*-end\"" "$log") of $2 on the bus"
}
for name in kwriteconfig6 qtdbus qtdbus-then-call dbus-send; do
  report "$name" 1000
done
for name in held held-and-flushed quit-delayed; do
  report "$name" 20
  echo "  dbus_connection_send was called for $(grep -c dbus_connection_send "$HOME/trace-$name") of them"
done
```

```sh
# in the folder that holds the harness files
podman build --tag localhost/kconfig-notify-signal .
podman run --rm --cpus 4 --memory 2g --pids-limit 512 --blkio-weight 10 localhost/kconfig-notify-signal
```

One run of it,
on 2026-12-25:

```text
# output of the container, without dbus-daemon's lines about the monitor
kwriteconfig6: 953 of 1000 on the bus
qtdbus: 938 of 1000 on the bus
qtdbus-then-call: 1000 of 1000 on the bus
dbus-send: 1000 of 1000 on the bus
held: 0 of 20 on the bus
  dbus_connection_send was called for 0 of them
held-and-flushed: 0 of 20 on the bus
  dbus_connection_send was called for 0 of them
quit-delayed: 20 of 20 on the bus
  dbus_connection_send was called for 20 of them
```

The planted arms are the dependable ones.
How often the natural arms lose varies a lot:
a run with 200 writes an arm lost one `kwriteconfig6` signal and none of the small program's.
Do not read a zero from a few writes as a fix.

### What fails

- `kwriteconfig6 --notify`.
- A Qt program with no KConfig in it that calls `send()` and returns:
  `qtdbus` in the harness.
- Both,
  on every release tried.
  Signals that reached the bus on 2026-12-25,
  `kwriteconfig6` of 200 writes and the small program of 400,
  with `dbus-send` delivering all 200 in each:
    - Qt 6.8.2,
      KConfig 6.13.0 (Debian trixie):
      178 and 356.
    - Qt 6.10.2,
      KConfig 6.24.0 (Ubuntu 26.04):
      187 and 394.
    - Qt 6.11.1,
      KConfig 6.26.0 (Alpine 3.24):
      173 and 344.
    - Qt 6.11.2,
      KConfig 6.29.0 (Ubuntu 26.10):
      195 and 373.
    - Qt 6.12.1,
      KConfig 6.32.0 (Alpine edge):
      194 and 378.

The rates are from different setups and say nothing about which release is worse.

### What works

- A sender that writes the message out before it exits:
  `dbus-send`,
  `gdbus emit`,
  `busctl emit`.
- The small Qt program with one blocking call after `send()`.
- A process that stays in its event loop after `send()`.
  System Settings is one,
  and the trial's Plasma took its changes each time.

## Verified workarounds

### Write without `--notify`, then send with a tool that writes the signal out

```sh
# in the session whose programs should hear it; NAME is the channel
kwriteconfig6 --file plasmanotifyrc --group Services --group NAME --key ShowPopups --type bool false
busctl --address="$DBUS_SESSION_BUS_ADDRESS" emit /plasmanotifyrc org.kde.kconfig.notify ConfigChanged 'a{saay}' \
  1 "Services$(printf '\035')NAME" 1 10 83 104 111 119 80 111 112 117 112 115
```

Or with GLib's tool in place of the second command:

```sh
# the bytes spell ShowPopups
gdbus emit --session --object-path /plasmanotifyrc --signal org.kde.kconfig.notify.ConfigChanged \
  "@a{saay} {'Services\u001dNAME': [[byte 0x53, 0x68, 0x6f, 0x77, 0x50, 0x6f, 0x70, 0x75, 0x70, 0x73]]}"
```

A `KConfigWatcher` listener reported 30 of 30 writes for each of these.

Tradeoffs:

- You build KConfig's message yourself:
  the interface,
  the path,
  the group path joined by the byte 0x1D,
  and the key names.
  A change in KConfig to any of them breaks this without an error.
- The path is `/` and the file name with some characters replaced,
  and keys written to the global file go to `/kdeglobals`:

```cpp
// src/core/dbussanitizer_p.h:10-19 (KConfig v6.33.0)
inline QString kconfigDBusSanitizePath(QString path)
{
    for (auto &c : path) {
        // Quote DBus spec: 'Each element must only contain the ASCII characters "[A-Z][a-z][0-9]_"'
        // (and '/' is the element separator)
        const bool isAscii = c.unicode() < 128; // note: char16_t is always unsigned
        if (!isAscii || (!c.isLetterOrNumber() && c != QLatin1Char('_') && c != QLatin1Char('/'))) {
            c = QLatin1Char('_');
        }
    }
```

[`dbussanitizer_p.h`][kc-path].

- The signal goes out also when the value did not change.
  That makes it a usable retry,
  and listeners reread for nothing.
- It needs `busctl` (systemd) or `gdbus` (GLib).
- `[b'ShowPopups']` in place of the byte list is shorter and also arrives,
  but GVariant's byte string ends in a NUL,
  so the listener gets a key name of 11 bytes,
  not 10.
  `doc/runbook/claude-cpu-cap.md` uses that form.
  It works there because Plasma 6.8.4's notification settings
  [do not read the names][plasma-names];
  a listener that compares them would miss the change.
  A running Plasma took this form three times out of three in the trial.

### Send from your own program and do not leave before the message is out

A program that keeps running after `KConfig::Notify` needs nothing more.
A short-lived Qt program makes one blocking call on the same connection after `send()`,
as `send-and-exit.cpp` does under `ROUND_TRIP`:
1000 of 1000 arrived.

Tradeoffs:

- It is for code of our own.
  It does nothing for `kwriteconfig6`.
- It costs a round trip,
  and a bus that stops answering holds the process until the call times out,
  [generally after 25 seconds][qt-timeout].
- Tried with one small signal,
  not with a burst.

## What does not work

- **Running the same `kwriteconfig6 --notify` again.**
  An entry equal to the stored one is not stored again:

```cpp
// src/core/kconfigdata.cpp:88-89 (KConfig v6.33.0)
        } else if (it->second == e) {
            return false;
```

  [`kconfigdata.cpp`][kc-equal].
  Only changed entries are announced:

```cpp
// src/core/kconfig.cpp:525-535 (KConfig v6.33.0)
    if (d->bDirty) {
        for (const auto &[key, e] : d->entryMap) {
            if (e.bDirty && e.bNotify) {
                if (e.bGlobal) {
                    notifyGroupsGlobal[key.mGroup] << key.mKey;
                } else {
                    notifyGroupsLocal[key.mGroup] << key.mKey;
                }
            }
        }
```

  [`kconfig.cpp`][kc-dirty].
  After a signal lost on purpose with the shim,
  20 more identical writes announced nothing.
- **Flushing libdbus.**
  There is nothing to flush while the message is still a Qt event.
- **`QT_NO_GLIB=1`**,
  Qt's other event dispatcher:
  19 of 200 signals lost,
  against 3 of 200 without it in the same run.

## Prototype fix

[The patch](kwriteconfig6-notify-sometimes-loses-its-change-signal.patch) is against qtbase `v6.12.1`.
It also applies to the branches `6.8`,
`6.11`,
`6.12` and `dev` as they stood on 2026-12-25 (dry run).
It queues `quit()` behind the events already posted to the D-Bus thread,
and flushes libdbus before closing a connection.
Events posted to one thread are handled in the order posted,
so every send made before the destructor runs is handled before the loop is left.
The flush covers what libdbus could not write at once.
It was built and tried in a container and is not installed on any machine.

```sh
# in a container with cmake, ninja and the headers; /build/qtbase-src is a copy of qtbase at v6.12.1
cmake -S /build/qtbase-src -B /build/qtbase -G Ninja -DCMAKE_BUILD_TYPE=Release -DQT_BUILD_EXAMPLES=OFF \
  -DQT_BUILD_TESTS=ON -DFEATURE_gui=OFF -DFEATURE_widgets=OFF -DFEATURE_network=ON -DFEATURE_sql=OFF \
  -DFEATURE_concurrent=ON -DFEATURE_dbus=ON -DINPUT_dbus=linked
ninja -C /build/qtbase DBus
mkdir --parents /build/lib-base
cp /build/qtbase/lib/libQt6DBus.so.6.12.1 /build/lib-base/libQt6DBus.so.6
patch -p1 -d /build/qtbase-src < kwriteconfig6-notify-sometimes-loses-its-change-signal.patch
ninja -C /build/qtbase DBus
mkdir --parents /build/lib-both
cp /build/qtbase/lib/libQt6DBus.so.6.12.1 /build/lib-both/libQt6DBus.so.6
# then LD_LIBRARY_PATH=/build/lib-base or /build/lib-both in front of the sending program
# the tests: configure again with a session bus, or CMake leaves the D-Bus tests out
dbus-run-session -- cmake /build/qtbase
ninja -C /build/qtbase tests/auto/dbus/all
LANG=C.UTF-8 LD_LIBRARY_PATH=/build/lib-both dbus-run-session -- ctest --test-dir /build/qtbase/tests/auto/dbus
```

Results,
the builds taking turns,
with each half of the patch also built alone:

- `kwriteconfig6 --notify`,
  as it comes:
  unpatched 195 of 200,
  queued `quit()` only 200 of 200,
  flush only 190 of 200,
  both 200 of 200.
- With the D-Bus thread held by the shim:
  unpatched 0 of 30,
  queued `quit()` only 30 of 30,
  flush only 0 of 30,
  both 30 of 30.
- The small Qt program:
  unpatched 387 of 400,
  both 400 of 400.
- Five processes per build,
  100 signals of 64 KiB each:
    - Unpatched:
      58,
      25,
      80,
      60 and 42 arrived.
    - Queued `quit()` only:
      46,
      21,
      34,
      32 and 63 arrived.
    - Both:
      100 in each.
- QtDBus's own test programs under `LANG=C.UTF-8`:
  22 of 22 passed unpatched and 22 of 22 patched.
  Under the `C` locale,
  one function of `tst_qdbusconnection` fails with either build,
  because its helper prints a locale warning.

`tst_qdbusthreading` also hangs now and then,
with either build:
in 40 runs of the whole program per build,
taking turns,
each build hung twice.
The unpatched hangs were in `callbackInAnotherAuxThread`,
and the patched ones there and in `registerObjectInOtherThread`.
The cause of the first was not looked into;
it shows without the patch.
For the second the cause is a race in the test.
An object's destructor posts `quit()` to a `QThread` object,
whose events the main thread handles:

```cpp
// tests/auto/dbus/qdbusthreading/tst_qdbusthreading.cpp:122-125 (qtbase v6.12.1)
    ~Object()
    {
        QMetaObject::invokeMethod(QThread::currentThread(), "quit", Qt::QueuedConnection);
    }
```

[`tst_qdbusthreading.cpp`, the destructor][qt-test-quit].
The main thread then blocks without handling events:

```cpp
// tests/auto/dbus/qdbusthreading/tst_qdbusthreading.cpp:400 (qtbase v6.12.1)
    sem2.acquire();             // the object is gone
```

[`tst_qdbusthreading.cpp`, the wait][qt-test-wait].
With a planted delay in the test's own threads and none in the D-Bus thread,
`registerObjectInOtherThread` hung in 5 of 5 runs unpatched and 5 of 5 patched.
Without a delay,
running that function alone,
it hung in 0 of 400 runs unpatched and 1 of 400 patched.

The patch adds no test.
A test would need a helper process that sends and exits,
many times over,
since one run shows the loss only sometimes.

## Upstream filing decision

File against QtDBus,
not against KDE:
the signal is dropped inside Qt,
and one change there serves other short-lived Qt senders too.
Posting is not recommended yet,
for the reasons under "Readiness check".
Nothing was posted.
No KConfig change was prototyped and no KDE draft is kept.

### Out-of-scope check

`.out-of-scope/` was read on 2026-12-25.
No file there exempts Qt,
KDE,
KConfig or D-Bus.

### Existing reports

Searched on 2026-12-25,
and no upstream report of this was found.

- Qt's tracker,
  through its REST search:
    - `text ~ "kwriteconfig"` in `QTBUG`:
      no hit.
    - `text ~ "dbus_connection_flush"`:
      two hits,
      about other things.
    - Component `D-Bus`,
      summaries with `exit`,
      `quit`,
      `flush`,
      `lost`,
      `terminate` or `shutdown`;
      summaries with `signal`;
      summaries with `send`,
      `sent`,
      `deliver`,
      `queued` or `drop`.
    - Component `D-Bus`,
      text with `messageNeedsSending`,
      or with `QDBusConnectionManager` and `exit` or `quit`.
    - `text ~ "QDBusConnection::send"` with `exit` or `quit`.
    - The nearest reports are about other faults:
      [QTBUG-51648][qtbug-51648],
      a deadlock after the D-Bus thread has left;
      [QTBUG-88684][qtbug-88684],
      a blocking call that never returns;
      [QTBUG-58377][qtbug-58377],
      closed as invalid,
      signals arriving before the program was ready for them.
- KDE Bugzilla:
  summaries with `kwriteconfig` or `ConfigChanged`,
  and the comments of the reports matching `kwriteconfig6 --notify`,
  read for words such as `sometimes`,
  `race` and `lost`.
- `invent.kde.org/frameworks/kconfig`,
  merge requests and issues:
  `kwriteconfig`,
  `flush`,
  `notify signal`,
  `ConfigChanged`.
  [Merge request 357][kc-mr] is the one that added `--notify`.
- GitHub:
  projects that use Plasma have met it.
  [plasma-fusion issue 291][pf-issue] and [its pull request 289][pf-pr] traced the same drop on 2026-12-10,
  and work around it with another sender.
  That is a downstream tracker.

### Work already under way

- On `dev` as of 2026-12-24,
  `qdbusconnectionmanager.cpp`,
  `qdbusintegrator.cpp` and `qdbusconnection.cpp` equal `v6.12.1`.
  Their recent commits name no flush or delivery at exit;
  the latest on the two files that send and close are of 2026-09-25 and 2025-07-15.
  Forks of qtbase and their branches were not searched.
- KConfig's `master` has the same `kconfig.cpp` and `kwriteconfig.cpp` as `v6.33.0`.
- Qt's open changes on Gerrit were **not** searched:
  its search page answered "Forbidden" without an account.

### Contribution policy and trust lists

Checked on 2026-12-25.

- qtbase takes changes [through Gerrit only][qt-contributing].
- No vouch or block list was found in qtbase's root and `.github` on `dev`,
  or in KConfig's root on `master`.
- Qt has no finished rule on AI help that was found:
  the [QUIP index][quips] lists none,
  and a [draft was announced in July 2026][qt-ai].
  No ban was found.
- KDE has a [proposed rule of September 2026][kde-ai] that would forbid pasting text written by a model
  into a merge request description.
  No adopted page was found.
  It matters only if something is ever filed with KDE.

### Constraint check

1.  Upstream's fault:
    yes,
    with a reservation.
    `send()` returns `true` for a message that an ordinary exit then drops,
    and QtDBus offers no flush call.
    Qt documents the value as "queued",
    so a maintainer could call this documented.
2.  Upstream can fix it:
    yes.
    The patch does.
3.  Supported use:
    yes.
    `send()` is documented as suitable for signals,
    and KDE ships a short-lived command that relies on it.
4.  Contributions welcome:
    yes.
    Gerrit is open to accounts,
    and no ban was found.
5.  Likely to be fixed:
    nothing speaks against it.
    No report,
    refusal or stated non-goal was found.
6.  Minimal fix prototyped:
    yes.
    See "Prototype fix".

### Readiness check

All items are of 2026-12-25.

1.  Releases:
    reproduced on Qt 6.8.2,
    6.10.2,
    6.11.1,
    6.11.2 and 6.12.1.
    `6.13` and `dev` were **not** run;
    on both,
    the destructor,
    the queued send and the missing flush read the same.
    Building QtDBus from each in a container and running the harness against it would run this.
2.  Prior art:
    the searches of "Existing reports",
    the reports named there read,
    and the commit that brought the thread in.
    It gives the reason for the thread and none for dropping a send at exit,
    so the draft keeps the thread.
3.  Intake:
    Qt asks for [self-contained reports][qt-reporting],
    and changes go to `dev` with a [`Pick-to` footer][qt-pickto].
    Only the filer can answer:
    a Qt account,
    the priority,
    and what they ran themselves.
4.  Automation:
    Qt's Gerrit bot comments on a report and closes it when a change merges,
    as on [QTBUG-149316][qtbug-149316].
    What acts on a new report was **not** checked;
    reading the histories of recently filed reports would show it.
5.  Re-run on the day of filing:
    the searches are of 2026-12-25 and are due again if filing is later.
    The cited code was still on `dev`.
    Open Gerrit changes were **not** searched,
    which a signed-in search with a Qt account would do,
    nor were forks of qtbase,
    which listing their branches that change `src/dbus` would do.
6.  The draft's reproduction,
    run as written on a new Arch Linux container
    (`qt6-base` 6.12.1,
    `dbus` 1.16.6):
    977 of 1000 signals arrived,
    exit status 1.
7.  A public repository with a workflow that reproduces it:
    **not** run.
    It is a post,
    and this work was not allowed to post anything.
    Permission to create it,
    and a workflow that runs the draft's files on a pinned Arch Linux image,
    would run this.
8.  Verdict:
    **no recommendation to post yet.**
    Missing are item 7 and the search of open Gerrit changes.
    The first needs permission to create the repository,
    the second a Qt account.

### Risk to the poster

A report and a change carry the poster's name in public and stay.
One that a maintainer judges careless,
above all from a text an agent wrote,
can cost the poster standing that deleting does not win back.
No list that would block a poster was found.
Whether to file is the poster's decision.

### Draft bug report

Not to be filed as it is:
items under "Readiness check" are open,
and the line about what the filer checked is theirs to write.
Summary,
component and versions:

- Summary:
  QtDBus:
  a signal sent just before the application exits is sometimes never put on the bus
- Component:
  D-Bus.
  Affects:
  6.8.2,
  6.10.2,
  6.11.1,
  6.11.2,
  6.12.1.
  Platform:
  Linux,
  the one tried.

~~~text
h2. What happens

A process that calls {{QDBusConnection::send()}} and then returns from {{main()}} sometimes puts nothing on the bus,
although {{send()}} returned {{true}} and the exit status is 0.
KDE's {{kwriteconfig6 --notify}} is such a process: the setting is written and running programs are never told.

h2. Steps to reproduce

{code:title=send-and-exit.cpp|language=cpp}
#include <QCoreApplication>
#include <QDBusConnection>
#include <QDBusMessage>

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    const bool queued = QDBusConnection::sessionBus().send(QDBusMessage::createSignal(
        QStringLiteral("/probe"), QStringLiteral("org.example.probe"), QStringLiteral("Changed")));
    return queued ? 0 : 1;
}
{code}
{code:title=reproduce.sh|language=bash}
#!/bin/sh
# Run as: dbus-run-session -- sh reproduce.sh
# Starts 1000 processes that send one signal each and counts the signals on the bus. Exit status 1 if any is missing.
log=$(mktemp)
dbus-monitor --session "type='signal',interface='org.example.probe'" > "$log" &
monitor=$!
sleep 1
failed=0
i=0
while [ "$i" -lt 1000 ]; do
  i=$((i + 1))
  ./send-and-exit || failed=$((failed + 1))
done
sleep 2
kill "$monitor"
seen=$(grep -c 'member=Changed' "$log")
echo "processes=1000 nonzero_exits=$failed signals_on_bus=$seen"
[ "$seen" -eq 1000 ]
{code}
{noformat}
g++ -O2 -fPIC -o send-and-exit send-and-exit.cpp $(pkg-config --cflags --libs Qt6DBus)
dbus-run-session -- sh reproduce.sh
{noformat}

h2. Expected and actual

Expected: {{processes=1000 nonzero_exits=0 signals_on_bus=1000}}, exit status 0.
Actual, Arch Linux, qt6-base 6.12.1: {{processes=1000 nonzero_exits=0 signals_on_bus=977}}, exit status 1.
The number varies from run to run.

h2. Cause

{{QDBusConnectionPrivate::send()}} [emits messageNeedsSending|https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L1981-L1982] and returns true.
The receiver [is created in the manager thread|https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L209], so the call to {{sendInternal()}} is a queued event.
At exit [~QDBusConnectionManager()|https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L115-L119] calls {{quit()}}.
The event loop [tests its exit flag between iterations|https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/kernel/qeventloop.cpp#L197-L198],
so a thread that has not yet started the iteration that would take the event up leaves without handling it,
and [the connection is closed|https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L1127-L1133].
libdbus never sees the message: tracing shows no {{dbus_connection_send}} for it.

A second loss sits behind this one.
QtDBus [closes the connection without a flush|https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L1127-L1133], so what libdbus could not write at once is dropped.
libdbus documents [that an application about to exit should flush|https://dbus.freedesktop.org/doc/api/html/group__DBusConnection.html#:~:text=dbus_connection_flush()%20should%20only%20be%20used].

The [move to a manager thread|https://github.com/qt/qtbase/commit/1f6fa1f37a14742ddf53c753ce52d9dc048cd1dc#:~:text=QtDBus%20now%20uses%20threads]
is not in question; only what happens to sends still pending at exit.

h2. Suggested change

Queue {{quit()}} behind the posted events in the manager's destructor,
and flush before {{dbus_connection_close()}}. A patch against v6.12.1 is attached.

h2. What was run

Qt 6.12.1, both builds taking turns:
* kwriteconfig6 --notify: unpatched 195 of 200, patched 200 of 200.
* Manager thread delayed between iterations: unpatched 0 of 30, patched 30 of 30.
* 100 signals of 64 KiB per process: unpatched 25 to 80 of 100 arrived, patched 100 of 100.
* With only the queued quit(), the 64 KiB case still lost signals (21 to 63 of 100 arrived).
* QtDBus autotests: 22 of 22 pass with and without the patch (LANG=C.UTF-8).
  tst_qdbusthreading hangs now and then with and without it, twice in 40 runs each.
  In registerObjectInOtherThread the aux thread's QThread object is told to quit by an event
  that the main thread no longer handles while it waits on a semaphore;
  with a delay in the test's own threads it hangs 5 of 5 with either build.

No autotest is included yet.

h2. Workaround

Make one blocking call on the same connection after {{send()}}, for example org.freedesktop.DBus.Peer.Ping.

This report, the reproduction, the patch and the runs were prepared with an AI agent (Claude).
[Filer: say here what you ran and checked yourself.]
~~~

### Draft change for Gerrit

The diff is [the patch](kwriteconfig6-notify-sometimes-loses-its-change-signal.patch).
The commit message:

~~~text
QtDBus: don't drop queued messages when the application exits

QDBusConnection::send() posts the message to the connection manager's
thread. At exit the manager's destructor called quit(), so the thread
could leave its event loop without ever handling that event. Queue the
quit() call behind the events already posted, and flush libdbus's
outgoing queue before closing a connection.

Pick-to: 6.12 6.11 6.8
Fixes: QTBUG-XXXXXX
~~~

The flush blocks exit while a connected bus daemon does not read.
A reviewer may want that bounded.

[kw-write]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/kreadconfig/kwriteconfig.cpp#L98-L101
[kc-sync]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfig.cpp#L542-L547
[kc-notify]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfig.cpp#L649-L651
[qt-doc]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L302-L306
[qt-send]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L1981-L1982
[qt-connect]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L1058-L1059
[qt-self]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L105-L112
[qt-blocking]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L168-L170
[qt-new]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L209
[qt-auto]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/kernel/qobject.cpp#L4392-L4394
[qt-dtor]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L115-L119
[qt-exit]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/thread/qthread.cpp#L775-L786
[qt-loop]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/corelib/kernel/qeventloop.cpp#L197-L198
[qt-run]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnectionmanager.cpp#L143-L161
[qt-close]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L1127-L1133
[qt-sendinternal]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusintegrator.cpp#L2201-L2202
[kc-path]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/dbussanitizer_p.h#L10-L19
[kc-equal]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfigdata.cpp#L88-L89
[kc-dirty]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfig.cpp#L525-L535
[plasma-names]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/settings.cpp#L293-L294
[qt-timeout]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/src/dbus/qdbusconnection.cpp#L328-L330
[qt-test-quit]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/tests/auto/dbus/qdbusthreading/tst_qdbusthreading.cpp#L122-L125
[qt-test-wait]: https://github.com/qt/qtbase/blob/5af1a37e31a869cd6eb8a73d82e2c71a450e6634/tests/auto/dbus/qdbusthreading/tst_qdbusthreading.cpp#L400
[dbus-doc]: https://dbus.freedesktop.org/doc/api/html/group__DBusConnection.html#:~:text=dbus_connection_flush()%20should%20only%20be%20used
[qt-threads]: https://github.com/qt/qtbase/commit/1f6fa1f37a14742ddf53c753ce52d9dc048cd1dc#:~:text=QtDBus%20now%20uses%20threads
[kc-mr]: https://invent.kde.org/frameworks/kconfig/-/merge_requests/357
[pf-issue]: https://github.com/archledger/plasma-fusion/issues/291#:~:text=That%20notification%20is%20not%20reliable%20from%20a%20short-lived%20process
[pf-pr]: https://github.com/archledger/plasma-fusion/pull/289#:~:text=If%20that%20thread%20hasn%27t%20run%20before%20the%20process%20ends%2C%20the%20signal%20is%20dropped
[qt-contributing]: https://github.com/qt/qtbase/blob/9e6872a93ff9ae83e0dafeb0da16ea0b67dbb7ba/CONTRIBUTING.md?plain=1#L5
[quips]: https://contribute.qt-project.org/quips
[qt-ai]: https://lists.qt-project.org/pipermail/development/2026-July/047337.html#:~:text=I%20started%20a%20QUIP
[kde-ai]: https://mail.kde.org/pipermail/plasma-devel/2026-September/124129.html#:~:text=Don%27t%20ask%20an%20LLM%20to%20write%20some%20English%20text
[qt-reporting]: https://wiki.qt.io/Reporting_Bugs#:~:text=should%20always%20be%20self-contained
[qt-pickto]: https://wiki.qt.io/Commit_Policy#:~:text=include%20a%20Pick-to%20footer
[qtbug-51648]: https://bugreports.qt.io/browse/QTBUG-51648
[qtbug-88684]: https://bugreports.qt.io/browse/QTBUG-88684
[qtbug-58377]: https://bugreports.qt.io/browse/QTBUG-58377
[qtbug-149316]: https://bugreports.qt.io/browse/QTBUG-149316
