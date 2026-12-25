# Plasma 6.8.4: saved System Monitor presets are called unsupported widgets and lose their chart options

You saved a chart as a preset in System Monitor or in its desktop widget,
or restored such a preset from an older home folder
(`~/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.<name>/`),
and Plasma greys it out in "Add Widgets",
or a widget made from it has the default chart options.
These are two defects,
in the same code of KDE's `libksysguard`,
and a preset can meet one without the other.

**Written by Claude** (`claude-sonnet-5-6`),
recorded at 2026-12-24T23:51:33-05:00,
from findings another Claude session handed over,
each read or run again.
A second Claude agent (`claude-sonnet-5-6`) rewrote the harness's waits,
ran it again and opened the links,
on 2026-12-25.
A reviewer of another model vendor read it on 2026-12-25;
its findings are worked in.
No owner acceptance,
rejection or edit yet.
Nothing was posted outside this machine.

## Symptom

The menu entry that saves a preset reads "Save Settings as Preset" in System Monitor
and "Save Settings As Preset" in the widget's settings.

### The preset is greyed out in "Add Widgets"

The preset is listed but cannot be added.
Its tooltip is headed "Unsupported Widget" and holds this text:

```text
# "Add Widgets" model, message for a preset saved by Plasma 6.8.4
This widget was written for an unknown older version of Plasma and is not compatible with Plasma 6. Please contact the widget's author for an updated version.
```

`plasmawindowed <preset folder name>` starts the same preset without complaint,
so it does not show this defect.

### A widget made from the preset has default chart options

The title,
chart type and sensors arrive,
and by reading the code [the sensor colours][load-colours] do too.
The options of the chart do not:
stacked lines,
Y axis labels,
a fixed data range and the like keep their defaults.
The preset's `contents/config/faceproperties` file still holds them in its `[FaceConfig]` group,
so loading removes nothing from it.

KDE's own presets meet this defect too:
"Hard Disk Activity" asks for stacked lines ([source][disk-options]),
and "Total CPU Use" asks for a fixed range ([source][cpu-options]).

## Root cause

### A saved preset names no minimum Plasma API version

`SensorFaceController::savePreset` writes the preset's `metadata.json` from a fixed set of members
([`faces/SensorFaceController.cpp`][save-json]),
and `X-Plasma-API-Minimum-Version` is not one of them:

```cpp
// faces/SensorFaceController.cpp:1006-1010, libksysguard v6.8.4
        {"X-Plasma-API", "declarativeappletscript"},
        {"X-Plasma-MainScript", "ui/main.qml"},
        {"X-Plasma-Provides", "org.kde.plasma.systemmonitor"},
        {"X-Plasma-RootPath", "org.kde.plasma.systemmonitor"},
        {"KPackageStructure", "Plasma/Applet"},
```

The model behind "Add Widgets" is in `plasma-workspace`.
It reads that member ([`apiVersion()`][api-version])
and accepts a widget only when the major number is 6 and the minor number is at most 6
([`isSupported()`][is-supported]):

```cpp
// components/shellprivate/plasmaappletitemmodel.cpp:181-190, plasma-workspace v6.8.4
bool PlasmaAppletItem::isSupported() const
{
    QVersionNumber version = QVersionNumber::fromString(apiVersion());
    if (version.majorVersion() != 6 /*PROJECT_VERSION_MAJOR*/) {
        return false;
    } else if (version.minorVersion() > 6 /*PROJECT_VERSION_MINOR*/) {
        return false;
    }
    return true;
}
```

A missing member gives an empty version,
whose major number is 0.
The list's delegate in `plasma-desktop` then disables the entry and shows the tooltip
([`AppletDelegate.qml`][delegate]):

```qml
// desktoppackage/contents/explorer/AppletDelegate.qml:39 and 46-48, plasma-desktop v6.8.4
        enabled: !delegate.pendingUninstall && model.isSupported
        // ...
        visible: !model.isSupported
        mainText: i18nc("@info:tooltip", "Unsupported Widget")
        subText: model.unsupportedMessage
```

KDE's own presets carry `"X-Plasma-API-Minimum-Version": "6.0"` ([for example][cpu-metadata]).

`libplasma` holds a check that looks the same and is not the one that greys the entry out.
It runs when a widget has already failed to load,
to choose the error to show
([`appletquickitem.cpp`][load-failure]):

```cpp
// src/plasmaquick/appletquickitem.cpp:557, libplasma v6.8.4
    if (!item || component.isError() || applet->failedToLaunch()) {
```

A saved preset loads,
so `plasmawindowed` never reaches that check.

### The chart options are read from an empty path

The widget loads its preset when it is first added,
records that it has done so,
and does not load it again ([`systemmonitor.cpp`][widget-init]):

```cpp
// applets/systemmonitor/systemmonitor/systemmonitor.cpp:43-46, plasma-workspace v6.8.4
    const QString preset = config().readEntry("CurrentPreset", pluginMetaData().pluginId());
    // We have initialized our preset, subsequent calls should use the root-plugin id
    config().writeEntry("CurrentPreset", "org.kde.plasma.systemmonitor");
    m_sensorFaceController->loadPreset(preset);
```

`loadPreset` finds the preset's file for the sensors and colours ([lines][load-groups]),
then asks the same package for a differently named path to read the chart options ([lines][load-options]):

```cpp
// faces/SensorFaceController.cpp:913 and 934-935, libksysguard v6.8.4
    auto c = KSharedConfig::openConfig(presetPackage.filePath("config", QStringLiteral("faceproperties")), KConfig::SimpleConfig);
    // ...
    if (d->faceConfigLoader) {
        KConfigGroup presetGroup(KSharedConfig::openConfig(presetPackage.filePath("FaceProperties"), KConfig::SimpleConfig), QStringLiteral("FaceConfig"));
```

The name `FaceProperties` is defined by the package structure of sensor faces,
the chart types
([`sensorfacepackage.cpp`][face-package]):

```cpp
// faces/packagestructure/sensorfacepackage.cpp:35-36, libksysguard v6.8.4
        package->addFileDefinition("FaceProperties", QStringLiteral("faceproperties"));
        package->setRequired("FaceProperties", true);
```

A preset is opened as a `Plasma/Applet` package,
and `libplasma`'s structure for those defines no such name
([widget structure][applet-structure],
[its base][generic-structure]).
For a name it does not know,
KPackage asks the package's fallback ([lines][file-path]):

```cpp
// src/kpackage/package.cpp:310-315, KPackage v6.33.0
    if (!fileType.isEmpty()) {
        const auto contents = d->contents.constFind(fileType);
        if (contents == d->contents.constEnd()) {
            // qCDebug(KPACKAGE_LOG) << "package does not contain" << fileType << filename;
            return d->fallbackFilePath(fileType, filename);
        }
```

The fallback is the root System Monitor widget named by `X-Plasma-RootPath` ([lines][root-fallback]).
It is a `Plasma/Applet` package as well,
so the answer is an empty string ([lines][fallback-path]).
KConfig opens an empty name with `SimpleConfig` as an anonymous,
empty configuration ([lines][anonymous]).
The loop over the group's keys therefore has nothing to apply.

The line has asked for `FaceProperties` since the commit that added the library,
[`cc789f3a`][introduced] of 2020-05-11.
No release older than 6.8.4 was run.

The "Load Preset" buttons of the widget's settings ([source][widget-load-button])
and of System Monitor ([source][app-load-button]) call the same function.
By reading the code,
a chart that already exists keeps the options it had;
those buttons were not run.

## Verification

### Versions under test

- Installed CachyOS packages:
  `plasma-workspace`,
  `plasma-desktop`,
  `libplasma` and `libksysguard` 6.8.4,
  `kpackage` and `kconfig` 6.33.0,
  `qt6-base` 6.12.1,
  `kwin` 6.8.4.
- Source read at tag `v6.8.4` (`libksysguard` commit `5339c7dfe2c1`) and,
  for KDE Frameworks,
  `v6.33.0`.
- Read and not run:
  `libksysguard` branches `Plasma/6.6`,
  the [long-term support line][lts] ([save][save-66],
  [load][load-66]),
  `Plasma/6.7` ([save][save-67],
  [load][load-67]),
  `Plasma/6.8` ([save][save-68],
  [load][load-68]) and `master` ([save][save-master],
  [load][load-master]).
  Each still has both defects.

### Harness

Save these files into one folder with a short path,
because D-Bus and Wayland build socket paths from it.
It needs `plasma-workspace`,
`kwin`,
`qt6-declarative`,
`dbus`,
`g++` and the KPackage headers;
the include paths are those of Arch and CachyOS.
It starts with an empty environment,
its own home folders,
its own D-Bus session and a virtual KWin,
to keep it off your desktop and settings.

The harness asks the "Add Widgets" model about each preset,
then adds the widget from a preset twice with `plasmawindowed`:
as installed,
and with a small library (`shim.cpp`) loaded ahead of KPackage
that reports an empty `FaceProperties` path and hands back the preset's own file instead.
The widget writes a chart option that differs from its default into its own settings,
so the lines printed from those settings show what arrived.
The second start is the control:
it shows that the reading finds the options when they do arrive.

No step waits a set time.
The model step ends when the model has answered for every preset the harness wrote,
and a widget start ends when `plasmawindowed` quits by itself,
which its `--smoke-test` option makes it do once it has added the widget.
A step still running after ten minutes is stopped,
and the output says so.
The output also says when a started widget's settings hold no title,
which means it never loaded its preset,
so a missing chart option says nothing then.
Both messages about a widget start were seen,
by running `session.sh` with the model step left out
and the loop changed to ask for a widget that does not exist,
and once more to allow one second.

```bash
#!/usr/bin/env bash
# probe.sh
# Run from a folder holding this file, add-widgets-model.qml, shim.cpp and session.sh.
# Keep the folder's path short: the D-Bus and Wayland socket paths are built from it.
# Writes only below the folder it creates there.
set -eu
D=$(mktemp --directory "$PWD/p.XXXX")
mkdir --mode=700 "$D/r"
cp add-widgets-model.qml session.sh "$D/"
chmod +x "$D/session.sh"

# A preset folder as "Save Settings as Preset" writes it: id, name, extra metadata member.
# Every step starts from a copy of "fixture", which no program writes to
preset() {
  p="$D/fixture/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.$1"
  mkdir --parents "$p/contents/config"
  printf '{"KPackageStructure": "Plasma/Applet",
 "KPlugin": {"Category": "System Information", "EnabledByDefault": true, "Icon": "ksysguardd",
   "Id": "org.kde.plasma.systemmonitor.%s", "License": "LGPL 2.1+", "Name": "%s", "Version": "0.1"},
 "X-Plasma-API": "declarativeappletscript", "X-Plasma-MainScript": "ui/main.qml",
 "X-Plasma-Provides": "org.kde.plasma.systemmonitor", "X-Plasma-RootPath": "org.kde.plasma.systemmonitor"%s}\n' \
    "$1" "$2" "$3" > "$p/metadata.json"
  printf '%s\n' '[Config]' 'chartFace=org.kde.ksysguard.linechart' \
    'highPrioritySensorIds=["cpu/all/usage","cpu/all/system"]' '' \
    '[FaceConfig]' 'lineChartStacked=true' 'showYAxisLabels=false' > "$p/contents/config/faceproperties"
}
preset saved 'As saved' ''
preset with60 'With 6.0' ', "X-Plasma-API-Minimum-Version": "6.0"'
preset with68 'With 6.8' ', "X-Plasma-API-Minimum-Version": "6.8"'
# The same options once more in contents/faceproperties, to see whether a file there is read
preset copied 'Copied' ''
p="$D/fixture/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.copied/contents"
cp "$p/config/faceproperties" "$p/faceproperties"

g++ -std=c++20 -shared -fPIC shim.cpp -o "$D/shim.so" $(pkg-config --cflags Qt6Core) \
  -I/usr/include/KF6/KPackage -I/usr/include/KF6/KCoreAddons -lKF6Package

# A private session bus that can start no service, and no system bus
printf '%s\n' "<busconfig><type>session</type><listen>unix:tmpdir=$D</listen><auth>EXTERNAL</auth>" \
  '<policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>' \
  > "$D/bus.conf"
# KWin's own home folder; the outer limit only ends a session that never ends by itself
mkdir "$D/home"
timeout --kill-after=10 6000 \
  env --ignore-environment HOME="$D/home" XDG_RUNTIME_DIR="$D/r" PATH=/usr/bin LANG=C.UTF-8 PROBE="$D" \
  QT_FORCE_STDERR_LOGGING=1 DBUS_SYSTEM_BUS_ADDRESS="unix:path=$D/no-system-bus" \
  dbus-run-session --config-file="$D/bus.conf" -- \
  kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --exit-with-session="$D/session.sh" ||
  echo "probe.sh: the session ended with status $? (124: stopped after 6000 s)"
```

```qml
// add-widgets-model.qml
// Asks the model behind "Add Widgets" about each System Monitor widget,
// and quits once it has answered for every preset the harness wrote
import QtQuick
import org.kde.plasma.private.shell as Shell

Item {
    id: probe
    property var awaited: ["saved", "with60", "with68", "copied"].map(n => "org.kde.plasma.systemmonitor." + n)
    Shell.WidgetExplorer { id: explorer }
    Instantiator {
        model: explorer.widgetsModel
        delegate: QtObject {
            required property string pluginName
            required property bool isSupported
            required property string unsupportedMessage
            Component.onCompleted: {
                if (!pluginName.startsWith("org.kde.plasma.systemmonitor"))
                    return
                console.warn(pluginName, "isSupported=" + isSupported, unsupportedMessage)
                probe.awaited = probe.awaited.filter(n => n !== pluginName)
                // callLater, so that rows arriving together with this one are printed too
                if (probe.awaited.length === 0)
                    Qt.callLater(Qt.quit)
            }
        }
    }
}
```

```cpp
// shim.cpp
// Stands in for the candidate fix: reports an empty "FaceProperties" path
// and hands back the preset's own contents/config/faceproperties instead
#include <KPackage/Package>
#include <cstdio>
#include <dlfcn.h>

QString KPackage::Package::filePath(const QByteArray &type, const QString &name) const
{
    using Original = QString (*)(const Package *, const QByteArray &, const QString &);
    static const auto original = reinterpret_cast<Original>(
        dlsym(RTLD_NEXT, "_ZNK8KPackage7Package8filePathERK10QByteArrayRK7QString"));
    QString found = original(this, type, name);
    if (type == "FaceProperties" && found.isEmpty()) {
        std::fprintf(stderr, "shim: FaceProperties is an empty path\n");
        found = original(this, "config", QStringLiteral("faceproperties"));
    }
    return found;
}
```

```sh
#!/bin/sh
# session.sh, started by probe.sh inside the virtual KWin
cd "$PROBE"
# Seconds. No step waits a set time: this only ends a step that never gets where it should
limit=600
echo '== the model behind Add Widgets'
cp --recursive fixture model
HOME="$PROBE/model" timeout --kill-after=10 "$limit" /usr/lib/qt6/bin/qml add-widgets-model.qml 2>&1
status=$?
if [ "$status" -ne 0 ]; then echo "model not finished: status $status (124: stopped after $limit s)"; fi
for preset in saved copied diskactivity cpu; do
  for arm in installed shimmed; do
    echo "== $preset, $arm"
    home="$PROBE/$preset-$arm"
    cp --recursive fixture "$home"
    shim=
    if [ "$arm" = shimmed ]; then shim="$PROBE/shim.so"; fi
    # --smoke-test: plasmawindowed adds the widget, starts running and quits by itself
    HOME="$home" LD_PRELOAD="$shim" timeout --kill-after=10 "$limit" \
      plasmawindowed --smoke-test "org.kde.plasma.systemmonitor.$preset" >"$home.log" 2>&1
    status=$?
    grep --text '^shim:' "$home.log" | sort --unique
    # It answers 1 when QML warned; from 124 on it did not quit by itself
    if [ "$status" -ge 124 ]; then
      echo "widget stopped: status $status (124: after $limit s); nothing follows from this start"
      continue
    fi
    settings="$home/.config/plasmawindowedrc"
    if ! grep --quiet '^title=' "$settings"; then
      echo "no title in the settings: the widget never loaded its preset (status $status)"
      continue
    fi
    grep --text --extended-regexp '^(\[.*ksysguard|title=|lineChartStacked=|showYAxisLabels=|rangeAuto=)' "$settings"
  done
done
echo '== done'
```

The `systemd-run` line caps what the run may use.

```bash
# from the folder that holds the files
systemd-run --user --scope --expand-environment=no --slice=agent-work.slice \
  --property=CPUQuota=300% --property=MemoryMax=3G --property=TasksMax=300 --property=IOWeight=1 \
  bash probe.sh
```

A widget start can end by itself because `plasmawindowed` adds the widget before it runs its event loop,
and `--smoke-test` quits from that loop
([`main.cpp`][smoke-test]).
Adding the widget loads its preset,
by the lines quoted under "The chart options are read from an empty path":
in each shimmed start's log,
the shim's line comes before the `qml: 0` that `plasmawindowed` prints when its window takes the widget.
This is KDE's code,
not a file of the harness:

```cpp
// plasma-windowed/main.cpp:97 and 109-119, plasma-workspace v6.8.4
    corona->loadApplet(arguments.first(), args);
    // ...
    if (parser.isSet(u"smoke-test"_s)) {
        QTimer::singleShot(250ms, &app, [&app, hasWarning, &corona] {
            if (corona->hasAppletError() || hasWarning) {
                app.exit(1);
            } else {
                app.quit();
            }
        });
    }

    return app.exec();
```

### Recorded output

From these files,
taken out of this page into a new folder,
and that command,
in a run started at 2026-12-25T00:21:35-05:00,
with lines of the unit,
KWin and the bus left out:

```text
# output of probe.sh
== the model behind Add Widgets
qml: org.kde.plasma.systemmonitor.saved isSupported=false This widget was written for an unknown older version of Plasma and is not compatible with Plasma 6. Please contact the widget's author for an updated version.
qml: org.kde.plasma.systemmonitor.copied isSupported=false This widget was written for an unknown older version of Plasma and is not compatible with Plasma 6. Please contact the widget's author for an updated version.
qml: org.kde.plasma.systemmonitor.with60 isSupported=true
qml: org.kde.plasma.systemmonitor.with68 isSupported=false
qml: org.kde.plasma.systemmonitor.cpu isSupported=true
qml: org.kde.plasma.systemmonitor.memory isSupported=true
qml: org.kde.plasma.systemmonitor.diskactivity isSupported=true
qml: org.kde.plasma.systemmonitor isSupported=true
qml: org.kde.plasma.systemmonitor.net isSupported=true
qml: org.kde.plasma.systemmonitor.diskusage isSupported=true
qml: org.kde.plasma.systemmonitor.cpucore isSupported=true
== saved, installed
title=As saved
== saved, shimmed
shim: FaceProperties is an empty path
title=As saved
[Applets][4][Configuration][org.kde.ksysguard.linechart][General]
lineChartStacked=true
showYAxisLabels=false
== copied, installed
title=Copied
== copied, shimmed
shim: FaceProperties is an empty path
title=Copied
[Applets][4][Configuration][org.kde.ksysguard.linechart][General]
lineChartStacked=true
showYAxisLabels=false
== diskactivity, installed
title=Hard Disk Activity
== diskactivity, shimmed
shim: FaceProperties is an empty path
title=Hard Disk Activity
[Applets][4][Configuration][org.kde.ksysguard.linechart][General]
lineChartStacked=true
== cpu, installed
title=Total CPU Use
== cpu, shimmed
shim: FaceProperties is an empty path
title=Total CPU Use
[Applets][4][Configuration][org.kde.ksysguard.piechart][General]
rangeAuto=false
== done
```

A run started at 2026-12-25T00:06:22-05:00 from the same files printed the same lines,
with the model's first four in another order.
Each run took between nine and fifteen minutes on a heavily loaded computer.

### What works and what fails

Works:

- A preset whose `metadata.json` names `"6.0"` is supported.
- KDE's own presets and the plain System Monitor Sensor widget are supported.
- Each started widget took its preset's title.
  Separate starts showed its sensors and chart type in the widget's settings.

Fails,
"greyed out":

- A preset as saved,
  with no version member:
  unsupported,
  with the message quoted under "Symptom".
- A preset naming `"6.8"`:
  unsupported,
  with an empty message.

Fails,
"options not applied":

- A saved preset:
  `lineChartStacked` and `showYAxisLabels`.
- A saved preset with a second copy of the file at `contents/faceproperties`:
  the same.
- "Hard Disk Activity":
  `lineChartStacked`.
- "Total CPU Use":
  `rangeAuto`.

A separate start showed the same on screen:
a line chart of application and cache memory,
from a preset with `lineChartStacked=true` and `showYAxisLabels=false`,
was drawn unstacked and with Y axis labels.

### What the runs did not cover

- The "Add Widgets" panel itself:
  `plasmashell` in the nested session showed a desktop,
  and the panel did not appear.
  The runs asked the model the panel reads.
- The "Save Settings as Preset" buttons were not clicked.
  The harness writes the preset folder with the members `savePreset` writes,
  and two presets restored from an older installation had the same members and no version.
- The "Load Preset" buttons,
  a widget on a real desktop or panel,
  and releases other than 6.8.4.
- A widget that stays open:
  the harness's starts quit as soon as the widget is added,
  so its output says nothing of what a widget does later.

## Verified workarounds

### Add the version to the preset

Add `"X-Plasma-API-Minimum-Version": "6.0"` to the preset's `metadata.json`:

```bash
# put the preset folder's last part in place of <name>
f=~/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.<name>/metadata.json
jq '. + {"X-Plasma-API-Minimum-Version": "6.0"}' "$f" > "$f.new" && mv "$f.new" "$f"
```

The command was run on a copy of a restored preset and added that member alone.
The "Add Widgets" model accepts such a preset (the `with60` line of the recorded output).

Tradeoffs:

- Write `"6.0"` and not the version you run.
  The check compares the minor number with a fixed 6,
  so `"6.8"` stays greyed out on 6.8.4.
- The member states a compatibility that nothing tests;
  the model compares the numbers and no more.
- By reading the code,
  each new save makes a new preset folder that needs the same edit.
- Whether a running `plasmashell` notices the edit without a restart was not checked.

### Set the chart options again on each widget

Read the values from the `[FaceConfig]` group of the preset's `contents/config/faceproperties`,
and set them in the settings of the widget you made from it.
The line,
bar,
horizontal bar and pie chart settings pages hold a control for the options they show.
The line chart also stores a range for its X axis
(`rangeAutoX`,
`rangeFromX`,
`rangeToX`),
and [its page has no control for that][x-range].

What was verified is where those settings go:
with `lineChartStacked=true` and `showYAxisLabels=false`
written into the widget's own `[...][org.kde.ksysguard.linechart][General]` group,
its next start drew stacked lines without Y axis labels,
while a start without them did not.
The settings page itself was not clicked.

Tradeoffs:

- It is done again for every widget made from the preset.
- The preset stays as it was,
  and a widget added from it starts with the defaults again.

## What does not work

- A copy of the file at `contents/faceproperties`,
  the name the chart types use and where presets saved before a 2022 fix kept it ([bug 450745][bug-450745]):
  the options still did not arrive.
- Naming the version you run,
  `"6.8"`:
  still greyed out.
- Testing for the greyed state with `plasmawindowed`:
  it loads the preset.
- Loading the preset again with "Load Preset":
  by reading the code,
  it is the same function.
- Saving the freshly added widget as a preset once more,
  to repair it:
  by reading the code,
  the new preset records the widget's current,
  default options.
  Keep the old folder,
  which still has yours.

## Upstream filing decision

Nothing was posted.
Both defects are written up as drafts and **neither is ready to file**,
because no fix was built.

### Out of scope list

`.out-of-scope/` has no entry for KDE or Plasma.

### Existing reports and work in progress

Searched on 2026-12-24.

The greyed-out preset is [bug 506222][bug-506222],
confirmed,
assigned to the default KSysGuard list,
last commented on 2026-06-24 about Plasma 6.6.5.
Its comments name no cause,
workaround or fix.

No report of the unread chart options was found.
Queries on `bugs.kde.org`:
"preset system monitor";
"preset" in the summaries of `plasmashell`;
"preset" in the comments of `plasma-systemmonitor` and of `plasmashell`'s "System Monitor widgets";
"preset stacked" and "preset data range" in comments.
Near misses,
each another symptom:
bugs 450745,
429155,
485164,
455446 and 438654.

On `invent.kde.org`,
the titles of open merge requests of `libksysguard`,
of searches of its merge requests in every state for "preset",
"FaceConfig",
"faceproperties",
"unsupported" and "X-Plasma-API-Minimum-Version",
and of the same searches of `plasma-workspace` for "preset",
"unsupported" and the version member,
show no work on either defect.
No branch name of `libksysguard` points at presets;
forks were not searched.
By their subjects,
recent commits to `SensorFaceController.cpp` on `master` concern sensor resolving and build compatibility.

### Trust lists and contribution policy

The `libksysguard` tree at `v6.8.4` has no contribution guide and no `.gitlab` folder of templates,
and a search of its Markdown and dot files for a vouch or block list found nothing.
`bugs.kde.org` closes a report left in `NEEDSINFO` for 30 days without an answer,
as bug 438654 shows.

No adopted KDE rule on AI-assisted reports was found.
A draft guideline of September 2026 ([quoted on plasma-devel][llm-draft])
would have forbidden pasting an LLM's text into chats and merge requests,
and its author wrote on 2026-09-23 that the [draft was removed][llm-withdrawn].

### The six constraints for the missing version

1.  Upstream's fault:
    yes.
    `libksysguard` writes a preset that `plasma-workspace` refuses.
2.  Fixable upstream:
    yes,
    one member in `savePreset`.
3.  Supported use:
    yes,
    saving a preset is a button and the preset is listed in "Add Widgets".
4.  Contribution welcome:
    yes,
    with doubt:
    no rule against it was found,
    and KDE's stance on LLM help is unsettled.
5.  Likely to be fixed:
    yes,
    with doubt:
    the report is confirmed and no maintainer declined it.
6.  Prototype:
    **no**.
    Not built.

### The six constraints for the unread chart options

1.  Upstream's fault:
    yes.
    The code asks its package for a name that package does not define.
2.  Fixable upstream:
    yes,
    one line.
3.  Supported use:
    yes,
    `savePreset` writes the options and KDE's presets set them.
4.  Contribution welcome:
    as for the missing version.
5.  Likely to be fixed:
    yes,
    with doubt:
    no report and no refusal exist.
6.  Prototype:
    **no**.
    Not built.
    The shim shows that the preset's own file holds what is wanted and that the installed library applies it;
    it is not a build of the change.

### Prototype: blocked

A fresh clone at `v6.8.4` with pushing disabled was configured in a capped scope:

```text
# cmake -S . -B <build folder> -G Ninja, libksysguard v6.8.4
CMake Error at CMakeLists.txt:12 (find_package):
  Could not find a package configuration file provided by "ECM" (requested
  version 6.30.0) with any of the following names:
```

`extra-cmake-modules` is not installed here,
and the session stopped at that point.
Installing it,
or building in a container or throwaway VM that has it,
clears the blocker.

This candidate change was **not compiled or tested**:

```diff
# candidate for libksysguard v6.8.4
diff --git a/faces/SensorFaceController.cpp b/faces/SensorFaceController.cpp
index aaf2124..9b6feb5 100644
--- a/faces/SensorFaceController.cpp
+++ b/faces/SensorFaceController.cpp
@@ -932,7 +932,7 @@ void SensorFaceController::loadPreset(const QString &preset)
     Q_EMIT sensorColorsChanged();
 
     if (d->faceConfigLoader) {
-        KConfigGroup presetGroup(KSharedConfig::openConfig(presetPackage.filePath("FaceProperties"), KConfig::SimpleConfig), QStringLiteral("FaceConfig"));
+        const KConfigGroup presetGroup(c, QStringLiteral("FaceConfig"));
 
         for (const QString &key : presetGroup.keyList()) {
             KConfigSkeletonItem *item = d->faceConfigLoader->findItemByName(key);
@@ -1007,5 +1007,6 @@ void KSysGuard::SensorFaceController::savePreset(const std::filesystem::path &pa
         {"X-Plasma-MainScript", "ui/main.qml"},
         {"X-Plasma-Provides", "org.kde.plasma.systemmonitor"},
         {"X-Plasma-RootPath", "org.kde.plasma.systemmonitor"},
+        {"X-Plasma-API-Minimum-Version", "6.0"},
         {"KPackageStructure", "Plasma/Applet"},
     });
```

### Readiness check

Run on 2026-12-24.

1.  Releases:
    reproduced on 6.8.4;
    the 6.6,
    6.7 and 6.8 branches and `master` read,
    not run.
2.  Prior art:
    the history,
    merge requests and reports under "Existing reports and work in progress".
3.  Intake:
    reports on `bugs.kde.org` use the headings the draft report uses,
    as bug 506222 does.
    `plasma-workspace` has a merge request template;
    `libksysguard`'s tree has none.
4.  Automation:
    the `NEEDSINFO` closing named under "Trust lists and contribution policy".
5.  Duplicate,
    work-in-progress and trust searches:
    run the same day;
    the code is still on `master`.
6.  The draft report's steps were run as written,
    with a scratch home folder:
    the lines were not stacked and the Y axis labels were shown.
7.  A reproduction repository with a CI workflow:
    **not run**,
    since this session could publish nothing.
8.  Verdict:
    **no recommendation to file**.
    Missing:
    a built and tested fix (blocked on `extra-cmake-modules`) and a reproduction repository.

### Risk to the poster

A report or merge request goes under your own name in front of KDE maintainers.
One judged to be careless LLM output may be ignored or closed,
and the subject is contested in KDE now.
Projects also keep trust and block lists,
some outside their source trees,
and a listing in one can follow a person to others.
Look at the live repository and its rules again on the day of posting.
These drafts were written by an agent:
check each claim and write it again in your own words.
Whether to file at all is your decision.

### Draft comment for bug 506222

**Do not file as-is.**

```text
# comment on https://bugs.kde.org/show_bug.cgi?id=506222
Still present in 6.8.4, and by reading the code also on the Plasma/6.6, 6.7 and 6.8 branches and on master.

Cause: SensorFaceController::savePreset writes the preset's metadata.json without X-Plasma-API-Minimum-Version:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L995-L1011
The model behind Add Widgets reads that value and treats a widget without it as unsupported:
https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/components/shellprivate/plasmaappletitemmodel.cpp#L146-L149
https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/components/shellprivate/plasmaappletitemmodel.cpp#L181-L190
KDE's own presets carry "6.0":
https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/applets/systemmonitor/cpu/metadata.json#L187

Workaround: add "X-Plasma-API-Minimum-Version": "6.0" to ~/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.<name>/metadata.json. Use "6.0": the check compares the minor version with a fixed 6, so "6.8" stays greyed out on 6.8.4:
https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/components/shellprivate/plasmaappletitemmodel.cpp#L181-L190

Possible fix, not compiled or tested: add {"X-Plasma-API-Minimum-Version", "6.0"} to the object savePreset builds. Presets already saved would still need the edit.
```

### Draft report for the unread chart options

**Do not file as-is.**
Product `plasma-systemmonitor`,
component `general`,
version 6.8.4.
Title:
Presets lose their chart options ([FaceConfig]) when a System Monitor widget is added from them

```text
# new report on bugs.kde.org
SUMMARY
Adding a System Monitor widget from a preset does not apply the preset's chart options (the [FaceConfig] group: stacked lines, Y axis labels, data range). Title, sensors and chart type do load.
KDE's own "Hard Disk Activity" preset (lineChartStacked=true) and "Total CPU Use" preset (rangeAuto=false) lose theirs too.

STEPS TO REPRODUCE
1. Create the folder ~/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.repro/contents/config

2. Save this as ~/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.repro/metadata.json

{"KPackageStructure": "Plasma/Applet",
 "KPlugin": {"Id": "org.kde.plasma.systemmonitor.repro", "Name": "Repro", "Category": "System Information"},
 "X-Plasma-Provides": "org.kde.plasma.systemmonitor",
 "X-Plasma-RootPath": "org.kde.plasma.systemmonitor"}

3. Save this as ~/.local/share/plasma/plasmoids/org.kde.plasma.systemmonitor.repro/contents/config/faceproperties

[Config]
chartFace=org.kde.ksysguard.linechart
highPrioritySensorIds=["memory/physical/application","memory/physical/cache"]

[FaceConfig]
lineChartStacked=true
showYAxisLabels=false

4. Run: plasmawindowed org.kde.plasma.systemmonitor.repro
5. Wait about a minute, until the lines have some history.

OBSERVED RESULT
The two lines are not stacked, and the Y axis labels are shown.

EXPECTED RESULT
Stacked lines and no Y axis labels.

SOFTWARE/OS VERSIONS
Operating System: CachyOS
KDE Plasma Version: 6.8.4
KDE Frameworks Version: 6.33.0
Qt Version: 6.12.1
Graphics Platform: Wayland

ADDITIONAL INFORMATION
SensorFaceController::loadPreset reads these options from presetPackage.filePath("FaceProperties"):
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L934-L949
That name is defined by the package structure for sensor faces:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/packagestructure/sensorfacepackage.cpp#L35-L36
A preset is opened as Plasma/Applet, whose structure has no such name, so KPackage asks the fallback package, the root System Monitor widget, which has none either, and the path comes back empty:
https://github.com/KDE/libplasma/blob/3e0d12038f6e78a8f5f7cefeb1b1a7e5bd969f0c/src/plasma/packagestructure/plasma_applet_packagestructure.cpp#L21-L31
https://github.com/KDE/kpackage/blob/78dabc5ce7dd20940454b1dd3ac2bc2e95851d1c/src/kpackage/package.cpp#L310-L315
The same line is on master:
https://github.com/KDE/libksysguard/blob/8960db911db466ceb78529ce46c4fc5d61242038/faces/SensorFaceController.cpp#L953

Possible fix, not compiled or tested: read the FaceConfig group from the config that loadPreset already opened from contents/config/faceproperties:
const KConfigGroup presetGroup(c, QStringLiteral("FaceConfig"));
```

[disk-options]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/applets/systemmonitor/diskactivity/contents/config/faceproperties#L5-L7
[cpu-options]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/applets/systemmonitor/cpu/contents/config/faceproperties#L7-L10
[save-json]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L995-L1011
[api-version]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/components/shellprivate/plasmaappletitemmodel.cpp#L146-L149
[is-supported]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/components/shellprivate/plasmaappletitemmodel.cpp#L181-L190
[delegate]: https://github.com/KDE/plasma-desktop/blob/01c1dbab35ac4c89d0235ef0420924f2c8b0f6ad/desktoppackage/contents/explorer/AppletDelegate.qml#L39-L49
[cpu-metadata]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/applets/systemmonitor/cpu/metadata.json#L187
[load-failure]: https://github.com/KDE/libplasma/blob/3e0d12038f6e78a8f5f7cefeb1b1a7e5bd969f0c/src/plasmaquick/appletquickitem.cpp#L557-L592
[smoke-test]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/plasma-windowed/main.cpp#L97-L119
[widget-init]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/applets/systemmonitor/systemmonitor/systemmonitor.cpp#L35-L47
[load-groups]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L913-L915
[load-colours]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L931-L932
[x-range]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/facepackages/linechart/contents/ui/Config.qml#L36-L39
[load-options]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/SensorFaceController.cpp#L934-L949
[face-package]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/packagestructure/sensorfacepackage.cpp#L35-L36
[applet-structure]: https://github.com/KDE/libplasma/blob/3e0d12038f6e78a8f5f7cefeb1b1a7e5bd969f0c/src/plasma/packagestructure/plasma_applet_packagestructure.cpp#L21-L31
[generic-structure]: https://github.com/KDE/libplasma/blob/3e0d12038f6e78a8f5f7cefeb1b1a7e5bd969f0c/src/plasma/packagestructure/packages.cpp#L21-L54
[file-path]: https://github.com/KDE/kpackage/blob/78dabc5ce7dd20940454b1dd3ac2bc2e95851d1c/src/kpackage/package.cpp#L310-L315
[root-fallback]: https://github.com/KDE/kpackage/blob/78dabc5ce7dd20940454b1dd3ac2bc2e95851d1c/src/kpackage/package.cpp#L521-L525
[fallback-path]: https://github.com/KDE/kpackage/blob/78dabc5ce7dd20940454b1dd3ac2bc2e95851d1c/src/kpackage/package.cpp#L867-L875
[anonymous]: https://github.com/KDE/kconfig/blob/085a778bd4d29d1d9b059bef3c99b865e48475b3/src/core/kconfig.cpp#L783-L795
[introduced]: https://github.com/KDE/libksysguard/blob/cc789f3ac12b45e59cc34ebb0b5c310653aba21f/faces/SensorFaceController.cpp#L604
[widget-load-button]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/faces/ConfigAppearance.qml#L36
[app-load-button]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/FaceConfigurationPage.qml#L103
[lts]: https://community.kde.org/Schedules/Plasma_6#:~:text=Plasma%206.6%20is%20the%20current%20LTS%20release
[save-66]: https://github.com/KDE/libksysguard/blob/a2a9c492c4cac58b710973730b3a54b03984ee60/faces/SensorFaceController.cpp#L995-L1011
[load-66]: https://github.com/KDE/libksysguard/blob/a2a9c492c4cac58b710973730b3a54b03984ee60/faces/SensorFaceController.cpp#L935
[save-67]: https://github.com/KDE/libksysguard/blob/9f002d56005fca23f6e256111bdc471c6773c4f0/faces/SensorFaceController.cpp#L995-L1011
[load-67]: https://github.com/KDE/libksysguard/blob/9f002d56005fca23f6e256111bdc471c6773c4f0/faces/SensorFaceController.cpp#L935
[save-68]: https://github.com/KDE/libksysguard/blob/ef9893eb770524a9b4bf1fb622faec4135717581/faces/SensorFaceController.cpp#L995-L1011
[load-68]: https://github.com/KDE/libksysguard/blob/ef9893eb770524a9b4bf1fb622faec4135717581/faces/SensorFaceController.cpp#L935
[save-master]: https://github.com/KDE/libksysguard/blob/8960db911db466ceb78529ce46c4fc5d61242038/faces/SensorFaceController.cpp#L1013-L1029
[load-master]: https://github.com/KDE/libksysguard/blob/8960db911db466ceb78529ce46c4fc5d61242038/faces/SensorFaceController.cpp#L953
[bug-450745]: https://bugs.kde.org/show_bug.cgi?id=450745#:~:text=This%20needs%20to%20be%20moved%20to%20a%20%22config%22%20subdirectory
[bug-506222]: https://bugs.kde.org/show_bug.cgi?id=506222#:~:text=Custom%20widget%20(example%20entitled%20CUSTOM)%20is%20greyed%20out
[llm-draft]: https://mail.kde.org/pipermail/plasma-devel/2026-September/124129.html#:~:text=Don%27t%20ask%20an%20LLM%20to%20write%20some%20English%20text,merge%20request%20description
[llm-withdrawn]: https://pointieststick.com/2026/09/23/kde-and-ai-and-you-and-me/#:~:text=The%20draft%20proposal%20was%20removed
