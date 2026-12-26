# Plasma 6.8.4 sends the progress of an app's job to its taskbar button, where it alternates with the app's own

Found on 2026-12-26 with Music Player 0.2.1-alpha.2 and mended the same day.
**Written by Claude.**

## Symptom

The owner:
"The progress bar on taskbar icon+text jumps around as I listen to a song?"

The bar on the player's button in the Icons-and-Text Task Manager changed every few seconds between two values:
where the song is,
and how many of the library's songs are measured.
It happens while the player measures songs,
which it does for the whole library after an update that changes the measuring.

No error is shown anywhere.
What triggers it is an app that does both:

- it asks `org.kde.kuiserver` for a job view and names its desktop entry,
- and it sends `com.canonical.Unity.LauncherEntry` `Update` signals with a `progress` of its own.

## Root cause

Plasma turns the job's progress into the same signal that the app sends for its button,
and the button keeps the last value it got from anybody.

1.  The player asked for its job with `requestView("monochromatic.music-player", …)`.
    Plasma keeps that name with the job
    ([`libnotificationmanager/jobsmodel_p.cpp:256`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/jobsmodel_p.cpp#L256)):

    ```cpp
    // libnotificationmanager/jobsmodel_p.cpp
        job->setDesktopEntry(desktopEntry);
    ```

2.  When the job appears,
    changes its percent or ends,
    Plasma sends the average percent of that entry's jobs.
    It sends nothing for a job without an entry
    ([`jobsmodel_p.cpp:426-462`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/jobsmodel_p.cpp#L426-L462)):

    ```cpp
    // libnotificationmanager/jobsmodel_p.cpp
    void JobsModelPrivate::updateApplicationPercentage(const QString &desktopEntry)
    {
        if (desktopEntry.isEmpty()) {
            return;
        }
    ...
        const QVariantMap properties = {{QStringLiteral("count-visible"), jobsCount > 0},
                                        {QStringLiteral("count"), jobsCount},
                                        {QStringLiteral("progress-visible"), jobsCount > 0},
                                        {QStringLiteral("progress"), percentage / 100.0},
    ```

3.  The task manager holds one progress for each app and overwrites it with each signal,
    whoever sent it
    ([`applets/taskmanager/smartlauncherbackend.cpp:207-224`](https://github.com/KDE/plasma-desktop/blob/01c1dbab35ac4c89d0235ef0420924f2c8b0f6ad/applets/taskmanager/smartlauncherbackend.cpp#L207-L224)):

    ```cpp
    // applets/taskmanager/smartlauncherbackend.cpp
        foundEntry->progress = qRound(progressValue * 100);
    ```

So the player's own signal every two to three seconds and Plasma's for the job took turns on one bar.

## Verification

Versions:
`plasma-workspace` 6.8.4 and `plasma-desktop` 6.8.4 (tags `v6.8.4`,
Arch packages `6.8.4-1.1`).

### In the desktop session

The session bus was read for 45 seconds while the player played and measured,
keeping only who sent what and no names of songs.
Two senders signalled for the same button:

- `/org/monochromatic/MusicPlayer`,
  the player,
  every two to three seconds;
- `/org/kde/notificationmanager/jobs`,
  Plasma,
  every two to six seconds between them.

### Plasma's job server alone

These files run the job server of the installed Plasma on a private bus,
without a window,
and ask it for a job in three ways.
Put them into one empty folder and run `sh run.sh` there:

```qml
// jobs.qml
import QtQml
import org.kde.notificationmanager as NotificationManager

QtObject {
    id: root
    property var jobs: NotificationManager.Notifications {
        showJobs: true
        showNotifications: false
    }
    property var list: Instantiator {
        model: root.jobs
        delegate: QtObject {
            required property var model
            Component.onCompleted: console.log("SHOWN name=" + model.applicationName + " icon=" + model.applicationIconName + " title=" + model.summary)
        }
    }
}
```

```python
# request_jobs.py
"""Asks Plasma's job server for jobs in several ways and prints what it sends to the taskbar for each."""
import sys
from gi.repository import Gio, GLib

SERVER = "org.kde.kuiserver"
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
loop = GLib.MainContext.default()
seen = []


def on_update(_bus, _sender, path, _interface, _member, body):
    app, values = body.unpack()
    seen.append(f"{app} progress={values.get('progress')} visible={values.get('progress-visible')} jobs={values.get('count')} from {path}")


def wait(milliseconds):
    done = []
    GLib.timeout_add(milliseconds, lambda: done.append(1))
    while not done:
        loop.iteration(True)


def call(path, interface, method, arguments, reply=None):
    return bus.call_sync(SERVER, path, interface, method, arguments, reply and GLib.VariantType(reply), 0, 5000, None)


bus.signal_subscribe(None, "com.canonical.Unity.LauncherEntry", "Update", None, None, 0, on_update)
for _ in range(100):
    owned = bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameHasOwner",
                          GLib.Variant("(s)", (SERVER,)), GLib.VariantType("(b)"), 0, 5000, None).unpack()[0]
    if owned:
        break
    wait(100)
else:
    sys.exit("no job server appeared")

hints = {"application-display-name": GLib.Variant("s", "Example Player"),
         "application-icon-name": GLib.Variant("s", "multimedia-player"),
         "transient": GLib.Variant("b", True)}
for title, entry, with_percent in (("names a desktop entry", "org.example.player", True),
                                   ("names none", "", True),
                                   ("names one and sends no percent", "org.example.player", False)):
    seen.clear()
    path = call("/JobViewServer", "org.kde.JobViewServerV2", "requestView", GLib.Variant("(sia{sv})", (entry, 0, hints)), "(o)").unpack()[0]
    for percent in (10, 20, 30):
        values = {"title": GLib.Variant("s", title), "infoMessage": GLib.Variant("s", "working")}
        if with_percent:
            values["percent"] = GLib.Variant("u", percent)
        call(path, "org.kde.JobViewV3", "update", GLib.Variant("(a{sv})", (values,)))
        wait(1000)
    while_running = list(seen)
    call(path, "org.kde.JobViewV3", "terminate", GLib.Variant("(usa{sv})", (0, "", {})))
    wait(1000)
    print(f"JOB {title}: {len(while_running)} signals while it ran", flush=True)
    for line in while_running:
        print(f"    {line}", flush=True)
```

```xml
<!-- bus.conf -->
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=/tmp</listen>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
```

```sh
# run.sh
mkdir -p home run && chmod 700 run
env -i PATH=/usr/bin HOME="$PWD/home" XDG_RUNTIME_DIR="$PWD/run" LANG=C.UTF-8 \
  QT_QPA_PLATFORM=offscreen QT_ASSUME_STDERR_HAS_CONSOLE=1 \
  timeout 60 dbus-run-session --config-file=bus.conf -- \
  sh -c 'qml6 jobs.qml > shown.txt 2>&1 & server=$!; python3 request_jobs.py; kill $server'
grep SHOWN shown.txt
```

It needs `qml6`,
`dbus-run-session` and Python with PyGObject.

What reaches the button:

- A job that names a desktop entry:
  one signal for each change,
  with `progress` 0.1,
  0.2 and 0.3 and one running job.
- A job that names one and sends no percent:
  one signal,
  with `progress` 0.0 and the bar visible.

What does not:

- A job that names no desktop entry:
  no signal.

All three jobs are shown with the same name and icon,
because those come from the hints.

## Verified workarounds

- Ask for the job with an empty desktop entry,
  and give the app's name and icon in the hints `application-display-name` and `application-icon-name`,
  which Plasma reads first
  ([`jobsmodel_p.cpp:242-271`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/jobsmodel_p.cpp#L242-L271)).
  `package/desktop-notification/core-rust` does this since 2026-12-26
  (`src/linux/progress_calls.rs`),
  and its test `a_job_names_the_app_in_its_hints_and_no_desktop_entry` holds it to that.
  The cost:
  the button shows nothing of the job,
  neither its progress nor the number of running jobs.
  An app without a progress of its own there loses the bar Plasma gave it for nothing.

## What does not work

- Leaving out the job's percent.
  Plasma starts it at 0
  ([`job_p.h:141`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/job_p.h#L141))
  and sends that,
  as the trial shows,
  and the job's own bar stays empty.
- Turning it off in the settings.
  Beside the signal Plasma writes that the task manager
  "can ignore it if disabled in settings",
  and marks it with `proxied-for`.
  An earlier version of this record believed that.
  The task manager of 6.8.4 does not read the mark (`smartlauncherbackend.cpp` and `smartlauncheritem.cpp`),
  and a code search over KDE's repositories at GitHub on 2026-12-26 found it only where it is sent.
- Sending the app's own value again after each of Plasma's.
  Not tried:
  step 3 of "Root cause" keeps the last value,
  so the two would still take turns.

## Upstream filing decision

Nothing to file:
showing a job on the button of the app it names is what Plasma means to do,
and the player named itself while it sent a progress of its own.
