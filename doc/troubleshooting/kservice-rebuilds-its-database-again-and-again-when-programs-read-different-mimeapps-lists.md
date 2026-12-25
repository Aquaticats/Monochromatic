# KService 6.33.0 rebuilds its database again and again when programs share a cache folder but read different `mimeapps.list` files

Unapproved and non-final.
**Written by Claude** on 2026-12-24:
the source reading,
the runs and this page.
An earlier Claude session the same day found the behavior while timing windows in a hidden KWin.
No verdict from the owner yet,
and nothing has been posted upstream.

## Symptom

KService keeps one database of applications,
MIME types and menus in the cache folder,
named `ksycoca6_…`.
Programs that share the cache folder,
the data folders and the language share that file.
When two of them find different sets of `mimeapps.list` files,
each judges the database the other wrote to be outdated and writes it again.

No error is shown.
What can be seen:

- The database file is replaced although no application was installed or removed.
- With `QT_LOGGING_RULES='kf.service.sycoca.debug=true'`,
  a program logs `Recreating ksycoca file` with no `dir timestamp changed` line before it.
  With standard error redirected,
  the lines appeared here only with `QT_FORCE_STDERR_LOGGING=1`.
- The thread that asked KService for an application does the rebuild before it gets its answer,
  in KWin its main thread.

Sets that differ,
each shown by a run under [Verification](#verification):

- Two settings folders (`XDG_CONFIG_HOME`) of which one holds a `mimeapps.list` and the other none.
  A test session with a fresh settings folder beside a desktop with default applications set is this case.
- Two settings folders that each hold a `mimeapps.list`,
  also when the two files are equal:
  the paths are compared,
  not the content.
- One settings folder and two values of `XDG_CURRENT_DESKTOP`,
  where a file such as `/usr/share/applications/kde-mimeapps.list` exists.

Two settings folders that both hold no `mimeapps.list` did not cause it in the run.

### What was seen first

On 2026-12-24 a hidden KWin (`kwin_wayland --virtual` on a private bus) ran with its own `XDG_CONFIG_HOME`
and the desktop's cache folder,
while windows were opened in it.
The session that ran it recorded two such runs:

- In one,
  the main thread of the hidden KWin used a median of 25 ms,
  and up to 151 ms,
  of processor time per window opening.
- In another,
  with a profiler on a copy of KWin without its real-time privilege,
  the main thread was rebuilding the database at 36 of 40 openings.
  A program with the desktop's settings wrote the shared database during this run too.

In a run of the second kind with an `XDG_CACHE_HOME` of its own,
no opening of 39 had a rebuild,
and the median was 9 ms.

Checked again from what those runs left:
the median with a folder of its own comes out as 8.8 ms over 40 openings,
with no rebuild inside any of them,
and the profile of the shared-folder run holds 38 separate bursts of database saving in 24 s.
The per-opening logs of both shared-folder runs were overwritten by later runs,
so their figures could not be computed again,
and neither run recorded what started each rebuild.

## Root cause

First how KService 6.33.0 comes to write the file again,
then why that goes on without anybody doing anything.

The file name comes from the data folders and the language,
not from the settings folders
([`src/sycoca/ksycoca.cpp:693-711`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.cpp#L693-L711)):

```cpp
// src/sycoca/ksycoca.cpp
const QStringList paths = QStandardPaths::standardLocations(QStandardPaths::GenericDataLocation);
QString suffix = QLatin1Char('_') + QLocale().bcp47Name();

const QByteArray ksycoca_env = qgetenv("KDESYCOCA");
if (ksycoca_env.isEmpty()) {
    const QByteArray pathHash = QCryptographicHash::hash(paths.join(QLatin1Char(':')).toUtf8(), QCryptographicHash::Sha1);
```

A build stores in the database the paths of the `mimeapps.list` files it read
([`src/sycoca/kbuildsycoca.cpp:555-563`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/kbuildsycoca.cpp#L555-L563)).
Which files those are depends on the settings folders,
the data folders and `XDG_CURRENT_DESKTOP`
([`src/sycoca/kmimeassociations.cpp:43-72`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/kmimeassociations.cpp#L43-L72)):

```cpp
// src/sycoca/kmimeassociations.cpp
return QStandardPaths::standardLocations(QStandardPaths::GenericConfigLocation) + QStandardPaths::standardLocations(QStandardPaths::ApplicationsLocation);
```

A program compares the stored paths with the ones it finds itself,
and logs nothing when they differ
([`src/sycoca/ksycoca.cpp:663-667`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.cpp#L663-L667)):

```cpp
// src/sycoca/ksycoca.cpp
auto files = KBuildSycoca::factoryExtraFiles();
// ensure files are ordered so next comparison works
files.sort();
// to cover cases when extra files were added
return extraFiles.keys() != files; // clazy:exclude=container-anti-pattern
```

The comparison runs when a program opens the database
([`ksycoca.cpp:458-488`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.cpp#L458-L488))
and on lookups afterwards,
at most once in 1.5 s
([`ksycoca.cpp:773-802`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.cpp#L773-L802)).
The rebuild is an ordinary call on the thread that asked
([`ksycoca.cpp:670-675`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.cpp#L670-L675)):

```cpp
// src/sycoca/ksycoca.cpp
bool KSycocaPrivate::buildSycoca()
{
    KBuildSycoca builder;
    if (!builder.recreate()) {
```

### Why it goes on with nobody asking

Every KService program that listens for `databaseChanged` watches the file.
When another program replaces it,
the listener closes its copy and emits the signal
([`ksycoca.cpp:310-330`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.cpp#L310-L330)),
after KDirWatch's delay,
500 ms unless configured
([`kdirwatch.cpp:233`](https://github.com/KDE/kcoreaddons/blob/c3e18bda3bbb7a67f06963183019bf182f9039e1/src/lib/io/kdirwatch.cpp#L233)).

KWin contains such a listener.
It creates KGlobalAccelD inside its own process
([`src/globalshortcuts.cpp:94-103`](https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/globalshortcuts.cpp#L94-L103)),
which refreshes its applications on every change of the database
([`globalshortcutsregistry.cpp:231-237`](https://github.com/KDE/kglobalacceld/blob/51250d65fa68722545333ab7257a3411aa423969/src/globalshortcutsregistry.cpp#L231-L237),
[`875-907`](https://github.com/KDE/kglobalacceld/blob/51250d65fa68722545333ab7257a3411aa423969/src/globalshortcutsregistry.cpp#L875-L907)).
The refresh looks applications up with KService,
so a listener that finds the other program's database outdated writes its own,
which tells the other program,
and so on.
A backtrace of the rebuilds in such a loop between two KWins,
on the main thread of each:

```text
# QT_MESSAGE_PATTERN with %{backtrace}, frames of Qt and libc left out
KBuildSycoca::recreate
KSycocaPrivate::buildSycoca
KSycocaPrivate::checkDatabase
KSycoca::ensureCacheValid
KService::serviceByStorageId
GlobalShortcutsRegistry::refreshServices
```

### What one rebuild costs the asking thread

Traced on this machine with `strace`,
one rebuild over an existing database made 364 `openat` calls
and two `fdatasync` calls (lock file and database),
all on the thread that asked.
The number of opens depends on what is installed.

## After an application is installed

**A rebuild runs on KWin's main thread when KWin is the first to look something up after the install.**

On a run,
script `lookup-after-install.sh`:

- A lookup with nothing installed wrote nothing.
- Installing an application,
  then opening a window whose application id was `org.qt-project.qml`,
  wrote nothing.
- The next lookup,
  asked over D-Bus as a shortcut registration,
  made KWin write the database,
  with the thread number equal to the process number,
  which on Linux is the main thread.
- After a second install,
  when `kde-open` looked first,
  `kde-open` wrote the database
  and KWin's lookup after it wrote nothing.

From source:

- The shortcut registration reaches KService through
  [`kglobalacceld.cpp:360-373`](https://github.com/KDE/kglobalacceld/blob/51250d65fa68722545333ab7257a3411aa423969/src/kglobalacceld.cpp#L360-L373)
  and [`globalshortcutsregistry.cpp:622-646`](https://github.com/KDE/kglobalacceld/blob/51250d65fa68722545333ab7257a3411aa423969/src/globalshortcutsregistry.cpp#L622-L646).
- A Wayland window's application file is found by its path,
  without the database
  ([`src/window.cpp:3065-3098`](https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/window.cpp#L3065-L3098)),
  which is consistent with the window causing no rebuild.
  An X11 window without an application file name does ask KService
  ([`src/x11window.cpp:418-426`](https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/x11window.cpp#L418-L426));
  that was not run.

Not measured:
which program looks first on a full desktop session,
where several programs use KService.

## Verification

### Version under test

- KService 6.33.0:
  package `kservice` 6.33.0-1.1,
  source tag `v6.33.0`,
  commit `b6380e85`.
- KWin 6.8.4 (commit `0fc37802`),
  KGlobalAccelD 6.8.4 (commit `51250d65`),
  KCoreAddons 6.33.0 (commit `c3e18bda`),
  Qt 6.12.1.
- `kde-cli-tools` 6.8.4,
  Linux 7.3.9.

Each script gives every process a cleared environment,
a `HOME`,
a settings folder,
a cache folder and a runtime folder under its own scratch folder,
and a private D-Bus session bus.
A `strace` of the first and the third script found no path under the real `~/.cache` or `~/.config`.
The data folder is shared on purpose:
it names the database file.

### Runs that share a cache folder

No window system and no KWin.
Each arm is four runs of `kde-open` in turn,
with two settings folders (one in the control).

```bash
# runs-that-share-a-cache-folder.sh
# Run with bash. Needs kde-open (package kde-cli-tools) and dbus-run-session. No window system and no KWin.
# The arm 'one folder, two desktop names' needs /usr/share/applications/kde-mimeapps.list (package plasma-desktop).
set -eu
work=$(mktemp --directory --tmpdir ksycoca.XXXXXX)
mkdir --parents "$work/data/applications" "$work/with-list" "$work/bare" "$work/other-bare" "$work/copy"
printf '%s\n' '[Desktop Entry]' 'Type=Application' 'Name=Probe' 'Exec=/usr/bin/true %f' 'MimeType=text/plain;' \
  > "$work/data/applications/probe.desktop"
# The default application for the file that is opened, for every run alike: in the data folder, not in a settings folder.
printf '%s\n' '[Default Applications]' 'text/plain=probe.desktop' > "$work/data/applications/mimeapps.list"
printf 'text\n' > "$work/file.txt"
printf '%s\n' '[Default Applications]' 'text/plain=probe.desktop' > "$work/with-list/mimeapps.list"
cp "$work/with-list/mimeapps.list" "$work/copy/mimeapps.list"

# One run of a KService program with a HOME, a settings folder, a cache folder and a private bus of its own.
# Further NAME=value words reach the program. Prints whether the program wrote the database anew.
run() {
  local settings=$1 cache=$2 home
  shift 2
  home=$(mktemp --directory "$work/home.XXXXXX")
  mkdir --mode=700 "$home/runtime"
  env --ignore-environment PATH=/usr/bin LANG=C.UTF-8 \
    HOME="$home" XDG_RUNTIME_DIR="$home/runtime" \
    XDG_CONFIG_HOME="$work/$settings" XDG_CACHE_HOME="$work/$cache" XDG_DATA_HOME="$work/data" \
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 QT_LOGGING_RULES='kf.service.sycoca.debug=true' "$@" \
    timeout 120 dbus-run-session -- kde-open "$work/file.txt" > "$home/log" 2>&1 ||
    { echo " failed, see $home/log"; return 1; }
  if grep --quiet 'Recreating ksycoca file' "$home/log"; then printf ' rebuilt'; else printf ' reused'; fi
}

printf 'one settings folder:                      '
run with-list cache-1; run with-list cache-1; run with-list cache-1; run with-list cache-1; echo
printf 'a mimeapps.list in one of two folders:    '
run with-list cache-2; run bare cache-2; run with-list cache-2; run bare cache-2; echo
printf 'equal mimeapps.list files in two folders: '
run with-list cache-3; run copy cache-3; run with-list cache-3; run copy cache-3; echo
printf 'two folders without any mimeapps.list:    '
run bare cache-4; run other-bare cache-4; run bare cache-4; run other-bare cache-4; echo
printf 'one folder, two desktop names:            '
run with-list cache-5; run with-list cache-5 XDG_CURRENT_DESKTOP=KDE
run with-list cache-5; run with-list cache-5 XDG_CURRENT_DESKTOP=KDE; echo
printf 'workaround, a cache folder each:          '
run with-list cache-6a; run bare cache-6b; run with-list cache-6a; run bare cache-6b; echo
printf 'workaround, KDESYCOCA for one side:       '
run with-list cache-7; run bare cache-7 KDESYCOCA="$work/second-database"
run with-list cache-7; run bare cache-7 KDESYCOCA="$work/second-database"; echo
echo "scratch folder: $work"
```

Output:

```text
# output of runs-that-share-a-cache-folder.sh
one settings folder:                       rebuilt reused reused reused
a mimeapps.list in one of two folders:     rebuilt rebuilt rebuilt rebuilt
equal mimeapps.list files in two folders:  rebuilt rebuilt rebuilt rebuilt
two folders without any mimeapps.list:     rebuilt reused reused reused
one folder, two desktop names:             rebuilt rebuilt rebuilt rebuilt
workaround, a cache folder each:           rebuilt rebuilt reused reused
workaround, KDESYCOCA for one side:        rebuilt rebuilt reused reused
scratch folder: <path>
```

Works cleanly:
one settings folder,
two folders without a list,
and both workarounds.
Fails on every run:
a list in one of two folders,
equal lists in two folders,
two desktop names.

### Two hidden compositors that share a cache folder

This one shows the loop.
Nothing opens a window and nothing is installed.

```bash
# two-hidden-compositors-that-share-a-cache-folder.sh
# Run with bash. Needs kwin_wayland and dbus-run-session. Both compositors are --virtual: nothing is shown.
# Takes about a minute and a half.
set -eu
# The socket of a compositor lies under this folder, and a socket path holds at most 108 bytes: keep TMPDIR short.
work=$(mktemp --directory --tmpdir kc.XXXXXX)

# compositor <folder of the pair> <a or b> <seconds its session lasts>
compositor() {
  local pair=$1 name=$2 seconds=$3 home=$1/home-$2 runtime=$1/run-$2
  mkdir --mode=700 "$home" "$runtime"
  env --ignore-environment PATH=/usr/bin LANG=C.UTF-8 \
    HOME="$home" XDG_RUNTIME_DIR="$runtime" \
    XDG_CONFIG_HOME="$pair/settings-$name" XDG_CACHE_HOME="$pair/cache" XDG_DATA_HOME="$pair/data" \
    QT_FORCE_STDERR_LOGGING=1 QT_LOGGING_RULES='kf.service.sycoca.debug=true' \
    timeout $((seconds + 60)) dbus-run-session -- sh -c \
    'DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" exec kwin_wayland --virtual --no-lockscreen \
      --no-global-shortcuts --socket probe --exit-with-session="/usr/bin/sleep $1"' sh "$seconds" \
    > "$home/log" 2>&1
}

# pair <folder> <label>: compositor a runs 60 s, compositor b joins it for the last 57 s.
pair() {
  compositor "$1" a 60 &
  sleep 3
  compositor "$1" b 57 &
  wait
  printf '%s: database written %s times by a, %s times by b\n' "$2" \
    "$(grep --count 'Recreating ksycoca file' "$1/home-a/log" || true)" \
    "$(grep --count 'Recreating ksycoca file' "$1/home-b/log" || true)"
}

mkdir --parents "$work/same/settings-a" "$work/same/settings-b" "$work/same/cache" "$work/same/data"
pair "$work/same" 'no mimeapps.list in either settings folder'
mkdir --parents "$work/differ/settings-a" "$work/differ/settings-b" "$work/differ/cache" "$work/differ/data"
printf '[Default Applications]\n' > "$work/differ/settings-a/mimeapps.list"
pair "$work/differ" 'a mimeapps.list in one of the two'
echo "scratch folder: $work"
```

Output:

```text
# output of two-hidden-compositors-that-share-a-cache-folder.sh
no mimeapps.list in either settings folder: database written 1 times by a, 0 times by b
a mimeapps.list in one of the two: database written 156 times by a, 155 times by b
scratch folder: <path>
```

Another run of the same script counted 26 and 25 in place of 156 and 155,
with the same control.
Both stood beside other work,
with load averages above 100 on 30 threads when read around them,
so the counts say that the loop goes on,
not how fast it turns.

### A lookup after an install

Save these files in one folder.

```qml
// window.qml
import QtQuick

Window {
    visible: true
    width: 200
    height: 100
    Timer { interval: 700; running: true; onTriggered: Qt.quit() }
}
```

```bash
# session.sh
# What happens inside the compositor's session. Not run by hand.
set -u
work=$1
# Three seconds pass before every step: a program that just looked does not look again within 1.5 seconds.
mark() { sleep 3; echo "MARK $1" >&2; }
install() {
  printf '%s\n' '[Desktop Entry]' 'Type=Application' 'Name=Probe' 'Exec=/usr/bin/true %f' 'MimeType=text/plain;' \
    > "$work/data/applications/$1"
}
# Ask the compositor to register a shortcut for an application: it looks that application up with KService.
ask() {
  dbus-send --session --print-reply --reply-timeout=120000 --dest=org.kde.kglobalaccel /kglobalaccel \
    org.kde.KGlobalAccel.doRegister array:string:"$1",_launch,Probe,Probe > /dev/null
}

mark 'lookup, nothing installed'
ask absent.desktop
mark 'install an application'
install first.desktop
mark 'open a window'
env XDG_CACHE_HOME="$work/window-cache" QT_LOGGING_RULES= QT_QPA_PLATFORM=wayland WAYLAND_DEBUG=1 \
  timeout 60 qml6 "$work/window.qml" 2> "$work/window.log"
mark 'lookup after the install'
ask first.desktop
mark 'install a second application'
install second.desktop
mark 'another KService program looks first'
env QT_QPA_PLATFORM=offscreen timeout 60 kde-open "$work/file.txt"
mark 'lookup after that'
ask second.desktop
mark 'end'
```

```bash
# lookup-after-install.sh
# Run with bash, with window.qml and session.sh beside it.
# Needs kwin_wayland, qml6, kde-open, dbus-run-session and dbus-send. The compositor is --virtual: nothing is shown.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
# The socket of the compositor lies under this folder, and a socket path holds at most 108 bytes: keep TMPDIR short.
work=$(mktemp --directory --tmpdir ki.XXXXXX)
mkdir --parents "$work/home" "$work/settings" "$work/cache" "$work/window-cache" "$work/data/applications"
mkdir --mode=700 "$work/run"
cp "$here/window.qml" "$here/session.sh" "$work/"
# The default application for the file that kde-open opens.
printf '%s\n' '[Default Applications]' 'text/plain=first.desktop' > "$work/data/applications/mimeapps.list"
printf 'text\n' > "$work/file.txt"

env --ignore-environment PATH=/usr/bin LANG=C.UTF-8 \
  HOME="$work/home" XDG_RUNTIME_DIR="$work/run" \
  XDG_CONFIG_HOME="$work/settings" XDG_CACHE_HOME="$work/cache" XDG_DATA_HOME="$work/data" \
  QT_FORCE_STDERR_LOGGING=1 QT_LOGGING_RULES='kf.service.sycoca.debug=true' \
  QT_MESSAGE_PATTERN='%{appname} process=%{pid} thread=%{threadid}: %{message}' \
  timeout 600 dbus-run-session -- sh -c \
  'DBUS_SYSTEM_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" exec kwin_wayland --virtual --no-lockscreen \
    --no-global-shortcuts --socket probe --exit-with-session="/usr/bin/bash $1/session.sh $1"' sh "$work" \
  > "$work/log" 2>&1

grep --extended-regexp '^MARK|Recreating ksycoca file' "$work/log" | sed "s|$work|<work>|"
grep --only-matching 'set_app_id("[^"]*")' "$work/window.log"
echo "scratch folder: $work"
```

Output:

```text
# output of lookup-after-install.sh
kwin process=3827203 thread=3827203: Recreating ksycoca file ("<work>/cache/ksycoca6_en-POSIX_<hash>", version 308)
MARK lookup, nothing installed
MARK install an application
MARK open a window
MARK lookup after the install
kwin process=3827203 thread=3827203: Recreating ksycoca file ("<work>/cache/ksycoca6_en-POSIX_<hash>", version 308)
MARK install a second application
MARK another KService program looks first
kde-open process=3852864 thread=3852864: Recreating ksycoca file ("<work>/cache/ksycoca6_en-POSIX_<hash>", version 308)
MARK lookup after that
MARK end
set_app_id("org.qt-project.qml")
set_app_id("org.qt-project.qml")
scratch folder: <path>
```

## Verified workarounds

### A cache folder of its own for every hidden KDE session

```bash
# start-a-hidden-session.sh, shape only
XDG_CONFIG_HOME="$session/settings" XDG_CACHE_HOME="$session/cache" dbus-run-session -- kwin_wayland --virtual
```

The hidden session then writes its own database and leaves the shared one alone.
Tradeoffs:

- The session starts with an empty cache.
  KService builds its database at the first start,
  and every other cache that follows `XDG_CACHE_HOME` starts empty too;
  the run that found the problem got GPU shader caches in its private folder.
  A timing taken in such a session includes those cold caches.
- Two hidden sessions that share that folder and read different lists are in the same loop again,
  so the folder is one per session and settings.
- The folder has to be removed with the session.
- On a machine with the [`apparmor.d`](https://github.com/roddhjav/apparmor.d) profiles enforced,
  as this one,
  the `kbuildsycoca6` command cannot write a database outside `~/.cache`
  ([`abstractions/kde-base:51`](https://github.com/roddhjav/apparmor.d/blob/5c86da22a0b40270c1cb5b3ae8174acc21ef8b18/apparmor.d/abstractions/kde-base#L51)).
  With `XDG_CACHE_HOME` under another folder it ended with `Couldn't lock`,
  and `strace` showed the lock file refused with `EACCES`.
  The audit log was not readable to the run,
  so the profile as the cause rests on its text.
  Rebuilds inside KWin and `kde-open` wrote there as usual.

### A database of its own, the rest of the cache shared

```bash
# start-a-hidden-session.sh, shape only
XDG_CONFIG_HOME="$session/settings" KDESYCOCA="$session/ksycoca" dbus-run-session -- kwin_wayland --virtual
```

`KDESYCOCA` is documented as the path of the database when set
([`src/sycoca/ksycoca.h:84-98`](https://github.com/KDE/kservice/blob/b6380e8512a86daa182fea58f3240f703a48f211/src/sycoca/ksycoca.h#L84-L98)).
The last arm of the first script shows that the two sides then leave each other's file alone.
Tradeoffs:

- Every KService program started inside the session inherits it.
  The name no longer carries the language or the data folders,
  so programs inside with different ones would share one file (from source,
  not run).
- Everything else in the cache folder is still shared with the desktop,
  including whatever a test session writes there.
- By the profile text the `kbuildsycoca6` refusal applies to this path too when it is outside `~/.cache` (not run).

## What does not work

- Copying the desktop's `mimeapps.list` into the session's settings folder:
  the paths differ,
  so both sides still write (arm `equal mimeapps.list files in two folders`).
- Giving the session the desktop's settings folder while it runs with another `XDG_CURRENT_DESKTOP`:
  still different sets (arm `one folder, two desktop names`).
  It also lets the test session change the desktop's settings.
- Reading the timings of a hidden KWin that shares the cache folder as KWin's own speed:
  [the browser selector plan](../planning/browser-selector.md) withdraws three such runs.

## Upstream filing decision

**Do not post anything written by an agent.
Whether to post at all is the owner's decision.**

`.out-of-scope/` has no entry for KDE,
KService or KWin.

### What upstream already has

Checked on 2026-12-24.

- [KDE bug 525030](https://bugs.kde.org/show_bug.cgi?id=525030#:~:text=plasmashell%20continuously%20rebuilds%20ksycoca6%20cache),
  confirmed,
  is the same loop.
  A commenter there
  [traced it to this comparison](https://bugs.kde.org/show_bug.cgi?id=525030#:~:text=it%20is%20not%20the%20directory%20mtimes),
  with `XDG_CURRENT_DESKTOP` as the difference.
  [Bug 429593](https://bugs.kde.org/show_bug.cgi?id=429593#:~:text=KBuildSycoca%20loop%20causes%20hangs) was marked as its duplicate.
- [Merge request 259](https://invent.kde.org/frameworks/kservice/-/merge_requests/259#:~:text=key%20the%20database%20by%20the%20environment%20it%20depends%20on)
  put the settings folders,
  `XDG_CURRENT_DESKTOP` and `XDG_MENU_PREFIX` into the file name.
  Its author closed it unmerged after a KDE developer asked
  [under which circumstances the variable would differ](https://invent.kde.org/frameworks/kservice/-/merge_requests/259#:~:text=Under%20which%20circumstances%20would%20that%20happen).
- [Merge request 262](https://invent.kde.org/frameworks/kservice/-/merge_requests/262#:~:text=ignore%20irrelevant%20and%20duplicate%20XDG_DATA_DIRS),
  open,
  changes which data folders enter the name,
  not this comparison.

Searches:
`bugs.kde.org` quick search for `ksycoca rebuild loop`,
`ksycoca constantly rebuilt`,
`kbuildsycoca6 loop mimeapps`,
`ksycoca XDG_CONFIG_HOME`,
`ksycoca mimeapps.list rebuild`
and `kbuildsycoca constantly running CPU`;
the KService merge requests on `invent.kde.org` by last update;
branches and commit history of the GitHub mirror.
`v6.33.0` was the newest release tag,
and `master` differed from it under `src/` in `vfolder_menu.cpp` only.

### The known fix against these runs

The one source hunk of merge request 259,
applied to `v6.33.0` in a throwaway clone:

```diff
diff --git a/src/sycoca/ksycoca.cpp b/src/sycoca/ksycoca.cpp
--- a/src/sycoca/ksycoca.cpp
+++ b/src/sycoca/ksycoca.cpp
@@ -697,7 +697,15 @@ QString KSycoca::absoluteFilePath()
 
     const QByteArray ksycoca_env = qgetenv("KDESYCOCA");
     if (ksycoca_env.isEmpty()) {
-        const QByteArray pathHash = QCryptographicHash::hash(paths.join(QLatin1Char(':')).toUtf8(), QCryptographicHash::Sha1);
+        // The database content also depends on XDG_CONFIG_DIRS and XDG_CURRENT_DESKTOP
+        // (which mimeapps.list files are read) and on XDG_MENU_PREFIX (which menu
+        // files are read). Clients that disagree on any of these must not share one
+        // database: each would keep rebuilding it for the other, or be served the
+        // other's defaults.
+        const QStringList configPaths = QStandardPaths::standardLocations(QStandardPaths::GenericConfigLocation);
+        const QString key = paths.join(QLatin1Char(':')) + QLatin1Char('\n') + configPaths.join(QLatin1Char(':')) + QLatin1Char('\n')
+            + QString::fromLocal8Bit(qgetenv("XDG_CURRENT_DESKTOP")) + QLatin1Char('\n') + QString::fromLocal8Bit(qgetenv("XDG_MENU_PREFIX"));
+        const QByteArray pathHash = QCryptographicHash::hash(key.toUtf8(), QCryptographicHash::Sha1);
         suffix += QLatin1Char('_') + QString::fromLatin1(pathHash.toBase64());
         suffix.replace(QLatin1Char('/'), QLatin1Char('_'));
 #ifdef Q_OS_WIN
```

Built with `extra-cmake-modules` 6.33.0 installed into a scratch prefix:

```bash
# build-the-patched-library.sh
cmake -S kservice -B build -G Ninja -DCMAKE_PREFIX_PATH="$prefix_of_extra_cmake_modules" -DBUILD_TESTING=OFF
ninja -C build KF6Service
```

The first script was then run with `LD_LIBRARY_PATH="$PWD/build/bin"` added to the words of its `env` line:

```text
# output of runs-that-share-a-cache-folder.sh with the patched library
one settings folder:                       rebuilt reused reused reused
a mimeapps.list in one of two folders:     rebuilt rebuilt reused reused
equal mimeapps.list files in two folders:  rebuilt rebuilt reused reused
two folders without any mimeapps.list:     rebuilt rebuilt reused reused
one folder, two desktop names:             rebuilt rebuilt reused reused
workaround, a cache folder each:           rebuilt rebuilt reused reused
workaround, KDESYCOCA for one side:        rebuilt rebuilt reused reused
```

Each side now keeps a database of its own,
also the two folders without any list.
The second script was not run against it,
since `kwin_wayland` carries a file capability and ignores `LD_LIBRARY_PATH`.
The change's autotests were not run here.

### The filing constraints

1. Upstream's fault:
   yes in kind,
   the bug is confirmed.
   The file is shared more widely than its content is valid.
2. Can upstream fix it:
   yes,
   merge request 259 separates the cases here.
3. Supported use:
   not stated.
   The documentation of the file name speaks of data folders and languages only.
4. Would a contribution be welcome:
   not from this text.
   KDE's page on reporting issues says under
   [Don't paste LLM output](https://community.kde.org/Get_Involved/Issue_Reporting#:~:text=Don%27t%20paste%20LLM%20output)
   to write in your own words,
   and a reply on this very report says
   [please don't copy and paste from LLMs](https://bugs.kde.org/show_bug.cgi?id=525030#:~:text=please%20don%27t%20copy%20and%20paste%20from%20LLMs).
   For code,
   KDE's guidelines put the responsibility on the contributor,
   [whatever wrote it](https://community.kde.org/Guidelines_and_HOWTOs/Maintainers_and_Contributions#:~:text=even%20if%20it%20originates%20from%20the%20internet%2C%20an%20LLM).
5. Likely to be fixed:
   open question.
   The report is confirmed,
   and the merge request for it was closed by its own author.
6. Prototype:
   the hunk of merge request 259,
   verified as described;
   no change of our own.

### Readiness

- Latest release reproduced:
  `v6.33.0`,
  2026-12-24.
  Older release lines:
  not run.
- Prior art read:
  the items in [What upstream already has](#what-upstream-already-has).
- Intake:
  a comment on a Bugzilla report has no template;
  KDE asks that it be in the writer's own words.
- Automation:
  the report's history shows a bot closing `NEEDSINFO` reports after 30 days.
- Duplicate,
  work-in-progress and trust-list search:
  queries listed;
  no `VOUCHED` or `CONTRIBUTING` file in the KService tree at `b6380e85`.
- A reproduction repository with a CI run:
  not made.
  It would be a new public repository,
  which this task did not ask for.

### Risk to the poster

A comment goes out under the poster's name.
One that a maintainer takes for pasted model output can cost them standing with the project,
and this report already holds such a reply.

### Facts a person could use

Nothing here is a finished comment.
Write it in your own words,
say which tool helped,
and check each fact yourself first.

~~~text
do not file as-is
- A circumstance in which the values differ: a test or nested KDE session with its own XDG_CONFIG_HOME
  and the desktop's XDG_CACHE_HOME. XDG_CURRENT_DESKTOP need not differ.
- Two kwin_wayland --virtual instances set up that way rewrite the database in turn with no window open:
  GlobalShortcutsRegistry::refreshServices reaches KSycocaPrivate::buildSycoca on each main thread.
- Also with two equal mimeapps.list files in two settings folders: the paths are compared.
- The ksycoca.cpp hunk of !259 on v6.33.0 stops the sequential case for XDG_CONFIG_HOME
  and XDG_CURRENT_DESKTOP (autotests not run).
~~~
