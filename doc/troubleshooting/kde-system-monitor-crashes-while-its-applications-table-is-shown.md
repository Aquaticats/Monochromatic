# KDE System Monitor 6.8.4 crashes with its applications table shown: libksysguard uses a freed control group

**Written by Claude** (a Claude agent,
2026-12-24).
No owner has accepted,
rejected or edited this record yet.
A reviewer of another model vendor read it on 2026-12-25 and ran the harness;
its findings are worked in.

A page with the applications table (**Applications**,
or the stock **Overview**) keeps a list of control groups,
the kernel's groups that hold the processes of one service or one started program.
libksysguard 6.8.4 can use such a group,
or a helper object of it,
after freeing it,
when the group ends while the list is being brought up to date.
The window then disappears.
Your computer and your pages are not at fault.
[Stay on pages without that table](#stay-on-pages-without-an-applications-table) until a fixed libksysguard arrives.

## Symptom

System Monitor vanishes while such a page is open,
on a computer where programs start and end often.
All runs here used an isolated session,
so what a normal desktop shows at that moment (a crash dialog,
a notification) was not observed.

The core dump list tells whether it was a crash:

```sh
# check-for-this-crash.sh
coredumpctl list /usr/bin/plasma-systemmonitor
coredumpctl info /usr/bin/plasma-systemmonitor | grep --extended-regexp 'Signal:|Command Line:|#0 '
```

Shapes seen in test runs:

- `SIGSEGV` with frame `#0` in `KSysGuard::CGroup::setPids(QList<int> const&)` of `libprocesscore.so.11`.
  This is the common one.
- `SIGABRT`,
  once with glibc's `free(): invalid size`,
  in code unrelated to control groups.

A write into freed memory can surface anywhere,
so another top frame does not rule this defect out,
and does not prove it.
Other test runs on the same day left dumps with top frames in Qt Core and Qt Quick;
they were not analysed and are not claimed here.

## Root cause

Source is libksysguard at [`v6.8.4`][ksg-tag],
commit `5339c7dfe2c1`.

The table's model is `ApplicationDataModel`,
which [lists every control group under your user's service][app-model].
System Monitor [creates it in the applications table][table-view] and enables it while the table is visible.
Stock [Overview][overview-table] and [Applications][applications-table] both hold that table,
and [Overview is the default start page][start-page].

Each round,
`update()` walks the tree.
For every group it asks a pool thread to read `cgroup.procs`,
and the answer is a callback that [holds the bare `CGroup *`][model-callback]:

```cpp
// processcore/cgroup_data_model.cpp:446
node->requestPids(this, [this, node](QList<pid_t> pids) {
    node->setPids(pids);
```

At the end of the round,
[every group the walk did not find is deleted][model-delete]:

```cpp
// processcore/cgroup_data_model.cpp:413
for (auto c : std::as_const(d->m_oldGroups)) {
    // ...
    delete c;
}
```

Releases 6.8.3 and 6.8.4 carry [a fix for an earlier report of this crash][fix-commit].
The destructor [cancels the read it remembers][cgroup-destroy],
[the reader checks that flag once, before posting the answer][cgroup-run],
and [the remembered pointer is cleared only when an answer arrives][cgroup-request]:

```cpp
// processcore/cgroup.cpp:74, :86, :122, :149
if (!pidFile.open(QFile::ReadOnly | QIODevice::Text)) {
    return;                                  // no answer is ever posted
}
// ...
if (m_context && !m_cancelled) {
    QMetaObject::invokeMethod(m_context, std::bind(m_callback, pids));
}

CGroup::~CGroup()
{
    if (d->runnable) {
        d->runnable->cancel();               // writes into the reader object
    }
}

void CGroup::setPids(const QList<pid_t> &pids)
{
    d->pids = pids;
    d->runnable = nullptr;
}
```

Qt's thread pool [deletes a reader after its `run()` returns][qt-delete].
That leaves two uses of freed memory that the harness shows,
and a third that only the code shows.

### An answer already posted runs on a deleted group

`cancel()` stops only a reader that has not posted yet.
A posted callback is not checked again,
so if the group is deleted before delivery,
`setPids` runs on freed memory.
The group also remembers only its newest request:
`requestPids` overwrites `d->runnable`,
so an older reader that is still pending is not cancelled at all.

This needs two rounds with no answer delivered between them.
The model produces exactly that when it starts:
[constructing it queues one `update()`][model-root],
[enabling it queues another][model-enable],
and Qt [processes events of equal priority in the order posted][qt-order],
so the second round runs before any answer the first one asked for.
In each of the three traced launches of System Monitor the first two rounds ran that way.
A group that ends between them is deleted with its answer still waiting.
In one of them a trace of the installed program caught exactly that:
it deleted a group,
then ran that group's answer on it,
and happened not to crash.

The recorded dumps agree:
frame `#0` is an instruction of `setPids` that goes through the group's private pointer `d`
(`objdump --disassemble --demangle /usr/lib/libprocesscore.so.11`,
at the frame's offset).

### The remembered reader is cancelled after the pool deleted it

If a group ends after the walk listed it and before the pool thread opens its `cgroup.procs`,
no answer is posted and `d->runnable` keeps pointing at a deleted reader.
When a later round deletes the group,
`cancel()` writes one byte into freed memory.
The same write happens when the reader has posted and the answer is still waiting.
This needs no special timing of rounds.

A group is also destroyed outside a round:
the root group when the model goes away or [gets another root][model-root],
and on `master` [every remaining group when the model goes away][master-teardown].
Their destructors cancel the remembered reader in the same way,
so closing the page can make the same write.
This was read and not run:
the harness ends with `_exit`,
which skips those destructors.

The write came in with the fix:
the same program built from 6.7.6 sources,
which lack it,
shows no such write.

### A reader can post to a model that is being destroyed

`run()` tests `m_context` on the pool thread and then hands the bare pointer to `invokeMethod`.
If the thread that owns the model destroys it between those two,
the call uses a freed object.
This was read and not run,
no recorded crash points at it,
and the proposed patch leaves it as it is.

### Earlier readings that are wrong

- "Every crash has `setPids` as its top frame."
  The same day's dumps hold `SIGABRT` entries from the applications page:
  the first launch of the timing runs,
  and one traced launch.
- "One crash in six launches of the applications page."
  The timing script recorded one,
  while `coredumpctl` holds two dumps for those six launches.
  The script had recorded the aborted launch as still running at its deadline.
- "The fix for bug 502879 covers this."
  `git` history puts that fix in 6.8.3,
  and both uses of freed memory reproduce on 6.8.4.

## Verification

Versions:
libksysguard `6.8.4-1`,
plasma-systemmonitor `6.8.4-1.1` ([commit `66033bd02853`][psm-commit]),
Qt `6.12.1`,
glibc `2.44`,
GCC `16.2.1`,
kernel `7.3.9-2-cachyos`,
CachyOS.

### Harness that shows both uses

The program compiles the model's two source files with AddressSanitizer
and drives them as System Monitor does at start:
construct,
enable.
It adds one thing,
the moment at which a control group of its own ends.
It needs the installed libksysguard with headers,
Qt with QML headers,
KF6 Service,
CoreAddons,
Config and I18n,
GCC and a systemd user session.

```cpp
// uaf.cpp
// Drives libksysguard's own CGroupDataModel into its two uses of freed memory.
// The model's two source files are compiled into this program with AddressSanitizer.
// The program adds one thing only: the moment at which a control group of its own ends.
#include "cgroup_data_model.h"

#include <QCoreApplication>
#include <QElapsedTimer>
#include <QSemaphore>
#include <QThread>
#include <QThreadPool>
#include <QTimer>

#include <sanitizer/asan_interface.h>

#include <csignal>
#include <cstdio>
#include <filesystem>
#include <unistd.h>

static int reports = 0;

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    if (argc != 5) {
        std::fprintf(stderr, "usage: uaf group-lives|pending-callback|ended-before-read SLICE-CGROUP SCOPE PID\n");
        return 2;
    }
    const QString mode = QString::fromLocal8Bit(argv[1]);
    const QString root = QString::fromLocal8Bit(argv[2]);
    const std::string directory = std::string("/sys/fs/cgroup") + argv[2] + "/" + argv[3];
    const pid_t member = std::atoi(argv[4]); // the only process of the scope, started by run.sh
    __asan_set_error_report_callback([](const char *) {
        ++reports;
    });

    const auto endGroup = [&] {
        kill(member, SIGKILL);
        QElapsedTimer waited;
        waited.start();
        while (std::filesystem::exists(directory)) {
            if (waited.elapsed() > 10000) {
                std::fprintf(stderr, "the control group did not end\n");
                _exit(2);
            }
            QThread::msleep(10);
        }
    };

    QSemaphore hold;
    if (mode == QLatin1String("ended-before-read")) {
        // One pool thread, and it is busy: requests for process lists wait their turn.
        QThreadPool::globalInstance()->setMaxThreadCount(1);
        QThreadPool::globalInstance()->start([&hold] {
            hold.acquire();
        });
    }

    KSysGuard::CGroupDataModel model(root); // queues the first update()
    model.setEnabledAttributes({QStringLiteral("appName")});
    // The scope is the model's only row; a process list arriving for it changes that row.
    int delivered = 0;
    QObject::connect(&model, &QAbstractItemModel::dataChanged, &app, [&delivered] {
        ++delivered;
    });
    if (!model.isAvailable()) {
        std::fprintf(stderr, "no control group at %s\n", argv[2]);
        return 2;
    }
    QMetaObject::invokeMethod(
        &app,
        [&] { // runs after the first update() and before the second, on the thread that runs both
            if (mode == QLatin1String("ended-before-read")) {
                endGroup(); // ends between being listed and having its process list read
                hold.release();
            }
            QThreadPool::globalInstance()->waitForDone(); // every callback that will be queued is queued
            if (mode == QLatin1String("pending-callback")) {
                endGroup(); // ends while its callback waits in the queue
            }
        },
        Qt::QueuedConnection);
    model.setEnabled(true); // queues the second update()

    QTimer::singleShot(1000, &app, &QCoreApplication::quit);
    app.exec();
    std::printf("process lists delivered for the scope: %d, AddressSanitizer reports: %d\n", delivered, reports);
    std::fflush(stdout);
    _exit(reports == 0 ? 0 : 1);
}
```

```sh
#!/bin/sh
# run.sh SOURCE-FOLDER   (a checkout of libksysguard; uaf.cpp lies beside this script)
set -eu
here=$(cd -- "$(dirname -- "$0")" && pwd)
source=$(cd -- "$1" && pwd)
work=$(mktemp -d "$here/build.XXXXXXXX")
mkdir "$work/home"
cd "$work"
/usr/lib/qt6/moc "$source/processcore/cgroup_data_model.h" -o moc_cgroup_data_model.cpp
g++ -std=c++20 -g -fPIC -fsanitize=address -fsanitize-recover=address \
    -I"$source" -I"$source/processcore" -I"$source/formatter" \
    -I/usr/include/ksysguard/processcore -I/usr/include/ksysguard/formatter \
    -I/usr/include/KF6/KService -I/usr/include/KF6/KCoreAddons -I/usr/include/KF6/KConfigCore \
    -I/usr/include/KF6/KConfig -I/usr/include/KF6/KI18n $(pkg-config --cflags Qt6Core Qt6Qml) \
    "$here/uaf.cpp" "$source/processcore/cgroup.cpp" "$source/processcore/cgroup_data_model.cpp" moc_cgroup_data_model.cpp \
    -o uaf $(pkg-config --libs Qt6Core) -lKF6Service -lKF6CoreAddons -lKF6I18n -lprocesscore -lKSysGuardFormatter

for mode in group-lives pending-callback ended-before-read; do
    # One scope of our own, holding one process that ends by itself after a minute.
    systemd-run --user --scope --quiet --collect --expand-environment=no \
        --slice="${SLICE:-crashdemo.slice}" --unit="crashdemo-$mode-$$" -- sleep 60 &
    member=$!
    sleep 1
    group=$(sed -n 's/^0:://p' "/proc/$member/cgroup")
    status=0
    env -i HOME="$work/home" PATH=/usr/bin LANG=C.UTF-8 ASAN_OPTIONS=halt_on_error=0:detect_leaks=0 \
        ./uaf "$mode" "${group%/*}" "${group##*/}" "$member" >"$work/$mode.log" 2>&1 || status=$?
    kill "$member" 2>/dev/null || true
    wait "$member" 2>/dev/null || true
    echo "== $mode: exit $status, $(grep 'AddressSanitizer reports' "$work/$mode.log" || echo 'no summary line')"
    # Of the first two reports: the access, the library frames that made it, and the one that freed the memory.
    awk '/^(READ|WRITE) of size/ { seen++; if (seen <= 2) { print "  " $1, $2, $3, $4; left = 2 } next }
         /^freed by/ { if (seen <= 2) { print "  freed by:"; left = 1 } next }
         /^previously allocated/ { left = 0 }
         left > 0 && / in KSysGuard::/ { sub(/^ *#[0-9]+ 0x[0-9a-f]+ in /, ""); sub(/ \/.*\/processcore\//, " processcore/"); print "    " $0; left-- }' "$work/$mode.log"
done
echo "logs in $work"
```

```sh
# reproduce.sh   (with uaf.cpp and run.sh in the current folder)
git clone --depth 1 --branch v6.8.4 https://github.com/KDE/libksysguard.git
sh run.sh libksysguard
```

`run.sh` starts three transient scopes named `crashdemo-*` under `crashdemo.slice` (set `SLICE` for another),
each holding one `sleep` that ends by itself after a minute.
The slice must hold no other control group:
the count of delivered process lists covers the whole slice,
and a run in a shared slice printed 90,
88 and 88 in place of the recorded 2,
0 and 0,
with the same AddressSanitizer reports.

Output on 6.8.4 as released:

```text
# run.sh libksysguard, v6.8.4
== group-lives: exit 0, process lists delivered for the scope: 2, AddressSanitizer reports: 0
== pending-callback: exit 1, process lists delivered for the scope: 0, AddressSanitizer reports: 7
  WRITE of size 1
    KSysGuard::CGroupPrivate::ReadPidsRunnable::cancel() processcore/cgroup.cpp:64
    KSysGuard::CGroup::~CGroup() processcore/cgroup.cpp:125
  freed by:
    KSysGuard::CGroupPrivate::ReadPidsRunnable::~ReadPidsRunnable() processcore/cgroup.cpp:52
  READ of size 8
    KSysGuard::CGroup::setPids(QList<int> const&) processcore/cgroup.cpp:151
  freed by:
    KSysGuard::CGroup::~CGroup() processcore/cgroup.cpp:127
== ended-before-read: exit 1, process lists delivered for the scope: 0, AddressSanitizer reports: 1
  WRITE of size 1
    KSysGuard::CGroupPrivate::ReadPidsRunnable::cancel() processcore/cgroup.cpp:64
    KSysGuard::CGroup::~CGroup() processcore/cgroup.cpp:125
  freed by:
    KSysGuard::CGroupPrivate::ReadPidsRunnable::~ReadPidsRunnable() processcore/cgroup.cpp:52
```

The catalog of what works and what fails:

- Works:
  `group-lives`,
  the control.
  The scope outlives both rounds,
  both answers arrive,
  no report.
- Fails:
  `pending-callback`,
  the group ends while its answer waits.
  A write into the deleted reader,
  then reads in `setPids` of the deleted group.
- Fails:
  `ended-before-read`,
  the group ends before its process list is read.
  A write into the deleted reader and nothing else.
  This mode also keeps the pool's only thread busy until the group has ended,
  so the order is certain.

The same harness on other sources,
built against the installed 6.8.4 library:

```text
# run.sh on master 8960db911d and on v6.7.6, summary lines
# master 8960db911d
== group-lives: exit 0, process lists delivered for the scope: 2, AddressSanitizer reports: 0
== pending-callback: exit 1, process lists delivered for the scope: 0, AddressSanitizer reports: 7
== ended-before-read: exit 1, process lists delivered for the scope: 0, AddressSanitizer reports: 1
# v6.7.6
== group-lives: exit 0, process lists delivered for the scope: 2, AddressSanitizer reports: 0
== pending-callback: exit 1, process lists delivered for the scope: 0, AddressSanitizer reports: 5
== ended-before-read: exit 0, process lists delivered for the scope: 0, AddressSanitizer reports: 0
```

### The installed program

Launches of the installed System Monitor,
each with its own home folder,
D-Bus session and nested `kwin_wayland --virtual`,
on 2026-12-24 between 22:45 and 23:50 (UTC-05:00):

- Applications page,
  40 s,
  six launches:
  two core dumps,
  one `SIGABRT` and one `SIGSEGV` in `setPids`.
- Applications page,
  a personal copy of it,
  29 s,
  five launches:
  none.
- Overview with its table,
  stock and saved copies,
  about 22 s,
  five launches:
  four `SIGSEGV` in `setPids`.
- Overview without the table,
  three launches:
  none.
- Applications page with the trace library of this section preloaded:
  two launches of 45 s,
  one `SIGABRT`;
  one launch of 30 s,
  no crash.

These counts say nothing about a difference between pages:
load and the number of control groups ending were not held equal.
One 20 s sample on this computer saw 42 control groups removed under the user's service,
of about 200.

The trace library prints one line for each step in the life of a group,
and no names of groups:

```cpp
// trace.cpp
// LD_PRELOAD trace of the life of every KSysGuard::CGroup in an unchanged plasma-systemmonitor.
// One line per call: <monotonic ns> <thread> <event> <object> [<extra>]. No names of control groups are written.
#include <QList>
#include <QString>
#include <dlfcn.h>
#include <fcntl.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <unistd.h>
#include <cstdio>
#include <cstdlib>
#include <ctime>

static const char *logPath()
{
    static const char *path = std::getenv("SHIM_LOG");
    return path;
}

static void line(const char *event, const void *object, long extra = -1)
{
    timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    char buffer[160];
    const int n = std::snprintf(buffer, sizeof buffer, "%lld %ld %s %p %ld\n", ts.tv_sec * 1000000000LL + ts.tv_nsec, (long)syscall(SYS_gettid), event, object, extra);
    if (logPath() && n > 0) {
        // Opened per line, so a program that closes descriptors it did not open cannot silence the trace.
        const int fd = ::open(logPath(), O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0600);
        if (fd >= 0) {
            [[maybe_unused]] auto w = ::write(fd, buffer, n);
            ::close(fd);
        }
    }
}
__attribute__((constructor)) static void announce()
{
    line("loaded", nullptr, getpid());
}

// libprocesscore arrives by dlopen as part of a QML plugin, which RTLD_NEXT does not search: ask it by name.
static void *inLibrary(const char *name)
{
    void *library = dlopen("libprocesscore.so.11", RTLD_LAZY | RTLD_NOLOAD);
    void *symbol = library ? dlsym(library, name) : nullptr;
    if (!symbol) {
        line("unresolved", nullptr);
        std::abort();
    }
    return symbol;
}
#define NEXT(name, type) static auto real = reinterpret_cast<type>(inLibrary(name))
#define EXPORT extern "C" __attribute__((visibility("default")))

EXPORT void shim_ctor(void *self, const QString &id) asm("_ZN9KSysGuard6CGroupC1ERK7QString");
void shim_ctor(void *self, const QString &id)
{
    NEXT("_ZN9KSysGuard6CGroupC1ERK7QString", void (*)(void *, const QString &));
    real(self, id);
    line("new", self, id.endsWith(QLatin1String(".service")) && id.contains(QLatin1String("/user@")) && id.count(QLatin1Char('/')) == 3 ? 1 : 0);
}

EXPORT void shim_deleting_dtor(void *self) asm("_ZN9KSysGuard6CGroupD0Ev");
void shim_deleting_dtor(void *self)
{
    NEXT("_ZN9KSysGuard6CGroupD0Ev", void (*)(void *));
    line("delete", self);
    real(self);
}

// The second argument is a std::function passed by value, which the C++ ABI passes as a pointer to a temporary.
EXPORT void shim_requestPids(void *self, void *context, void *callback) asm("_ZN9KSysGuard6CGroup11requestPidsEP7QObjectSt8functionIFv5QListIiEEE");
void shim_requestPids(void *self, void *context, void *callback)
{
    NEXT("_ZN9KSysGuard6CGroup11requestPidsEP7QObjectSt8functionIFv5QListIiEEE", void (*)(void *, void *, void *));
    line("request", self);
    real(self, context, callback);
}

EXPORT void shim_setPids(void *self, const QList<pid_t> &pids) asm("_ZN9KSysGuard6CGroup7setPidsERK5QListIiE");
void shim_setPids(void *self, const QList<pid_t> &pids)
{
    NEXT("_ZN9KSysGuard6CGroup7setPidsERK5QListIiE", void (*)(void *, const QList<pid_t> &));
    line("callback", self, pids.size());
    real(self, pids);
}

EXPORT void shim_setEnabled(void *self, bool enabled) asm("_ZN9KSysGuard15CGroupDataModel10setEnabledEb");
void shim_setEnabled(void *self, bool enabled)
{
    NEXT("_ZN9KSysGuard15CGroupDataModel10setEnabledEb", void (*)(void *, bool));
    line("setEnabled", self, enabled);
    real(self, enabled);
}
```

```awk
# read.awk
NR == 1          { start = $1 }
                 { at = ($1 - start) / 1e9 }
$3 == "new"      { waiting[$4] = 0; delete gone[$4]; if ($5 == 1) root[$4] = 1 }
$3 == "request"  { waiting[$4]++; if (root[$4]) printf "%8.3f a round starts\n", at }
$3 == "callback" { if ($4 in gone) printf "%8.3f ANSWER RUN ON A DELETED GROUP: %s\n", at, $4
                   else { waiting[$4]--; if (previous != "callback") printf "%8.3f answers start to arrive\n", at } }
$3 == "delete"   { gone[$4] = 1; if (waiting[$4] > 0) printf "%8.3f deleted with %d request(s) unanswered: %s\n", at, waiting[$4], $4 }
                 { previous = $3 }
```

```sh
# trace-system-monitor.sh   (with trace.cpp and read.awk in the current folder)
g++ -shared -fPIC -std=c++20 -O1 $(pkg-config --cflags Qt6Core) trace.cpp -o trace.so $(pkg-config --libs Qt6Core) -ldl
LD_PRELOAD="$PWD/trace.so" SHIM_LOG="$PWD/trace.log" plasma-systemmonitor --page-id applications.page
awk -f read.awk trace.log
```

Two of the traced launches show the two shapes.
In one,
the answer to a deleted group ran,
and the program went on to its time limit:

```text
# awk -f read.awk, launched by trace-system-monitor.sh, 2026-12-24T23:48 (UTC-05:00), first lines
   5.443 a round starts
   7.996 a round starts
   8.316 deleted with 1 request(s) unanswered: 0x5649566cf950
   8.368 answers start to arrive
   8.377 ANSWER RUN ON A DELETED GROUP: 0x5649566cf950
```

The other aborted with `free(): invalid size`,
and its trace holds no answer at all:

```text
# awk -f read.awk, the aborted launch, 2026-12-24T23:11 (UTC-05:00)
  16.496 a round starts
  19.955 a round starts
  19.998 deleted with 1 request(s) unanswered: 0x5613c67b8830
```

That one of the two uses of freed memory damaged the heap there is an inference;
the trace does not say which.

### What these runs did not cover

- No dump from a normal desktop session is on record;
  every one came from a test session.
- Every launch of the trace and of the rebuilt classes ran in a scope limited to three processor cores,
  and the nested sessions were slow:
  in the traced launches the second round started between 2.5 and 3.5 s after the first.
  How often a group ends between those rounds,
  or before its list is read,
  on a desktop was not measured.
- The harness runs the model without System Monitor's window,
  and chooses the moment a group ends.
- Only System Monitor's applications table was run;
  widgets and other users of the model were not.

### Proposed fix

[The patch][patch] removes the two uses the harness shows.
It drops the stored reader pointer.
Each group owns a flag shared with every request it started;
the destructor sets it,
and the queued answer reads it again on the model's thread,
where groups are deleted.
No class layout that other code can see changes,
since `CGroup` keeps its members behind `d`.

- The harness on 6.8.4 and on master `8960db911d` with the patch:

  ```text
  # run.sh with the patch applied, 6.8.4 and master
  # v6.8.4 with the patch
  == group-lives: exit 0, process lists delivered for the scope: 2, AddressSanitizer reports: 0
  == pending-callback: exit 0, process lists delivered for the scope: 0, AddressSanitizer reports: 0
  == ended-before-read: exit 0, process lists delivered for the scope: 0, AddressSanitizer reports: 0
  # master 8960db911d with the patch
  == group-lives: exit 0, process lists delivered for the scope: 2, AddressSanitizer reports: 0
  == pending-callback: exit 0, process lists delivered for the scope: 0, AddressSanitizer reports: 0
  == ended-before-read: exit 0, process lists delivered for the scope: 0, AddressSanitizer reports: 0
  ```

- The control still receives both answers,
  so the patch does not simply drop every callback.
- Upstream's `autotests/cgrouptest.cpp`,
  compiled with `g++` against the released and the patched `cgroup.cpp`:
  11 passed,
  0 failed,
  both times.
- Not run:
  the library's own CMake build and whole test suite,
  which need `extra-cmake-modules`,
  not installed here.
- Not shown:
  that the patch stops the crash of the real program.
  `CGroup` rebuilt from released and from patched `cgroup.cpp`,
  preloaded into the Overview for 30 s,
  four launches each in turns,
  crashed in neither case.

## Verified workarounds

### Stay on pages without an applications table

- Start on such a page:
  `plasma-systemmonitor --page-id processes.page`.
- Or make it lasting:
  **Tools**,
  then **Edit or Remove Pages…**,
  then **Start with:**,
  and pick **Processes** or **History** ([the menu entry][pages-menu],
  [the setting][start-with]).
- Keep off **Applications**.
  Show **Overview** only with its applications table removed.

The trace library counted the control group objects each launch made in 20 s:

- Applications page: 240.
  No page argument,
  default settings: 239.
- Processes page,
  History page:
  none.
- An Overview page file without the table,
  in `~/.local/share/plasma-systemmonitor/`:
  none.
  A screenshot of another such launch showed the page.
- `startPage=processes.page` in `~/.config/systemmonitorrc`,
  no page argument:
  none.

The dialog and the **Edit Page** button were not clicked;
both files were written by hand.

What this costs:
no rows that group processes by application,
with their CPU,
memory,
network and disk rates,
and no details or quit actions of an application.
**Processes** still lists every process.
The default start page holds the table,
so a plain start needs the setting.
If a table page was already shown,
close System Monitor rather than only switching pages:
memory damaged by then stays damaged (inference).
Widgets and other programs that use the same model were not checked.

## What does not work

- Updating to 6.8.4:
  it holds the fix for bug 502879 and still does this.
  6.8.3 has the same `processcore` source files (the tags differ only in translations and actions there);
  it was not run.
- Going back to 6.7.6:
  its sources show no write into a deleted reader,
  but the answer still runs on a deleted group.
- A preload library that finds the real function with `dlsym(RTLD_NEXT, ...)`.
  `libprocesscore` is loaded as part of a QML plugin,
  which that search does not see,
  so the library calls a null pointer and crashes System Monitor itself,
  with frame `#0` at address zero.
  Such dumps are not this defect.
- Counting launches that survive,
  to judge a fix.
  The installed program,
  and each of the released and patched `CGroup` classes preloaded into it,
  has gone through a series without a crash.

## Upstream filing decision

Checked on 2026-12-24.
`.out-of-scope/` has no entry for KDE or Plasma.

### Duplicate, work in progress and trust search

- `bugs.kde.org` REST search:
  `CGroup::setPids`,
  `ReadPidsRunnable`,
  `setPids`,
  product `libksysguard`,
  and crash summaries of `plasma-systemmonitor` reported since 2026-10-01.
  [Bug 502879][bug],
  same top frame,
  is resolved as fixed in 6.8.3.
  Bug 430615 is an older crash,
  fixed in 5.21.3.
  No newer report of this signature was found.
- `invent.kde.org` merge requests of libksysguard:
  `cgroup`,
  `setPids`,
  `ReadPids`,
  `runnable`,
  `use after free`,
  `use-after-free`,
  `502879`,
  `crash`,
  and the changed files of every open one.
  [Merge request 493][mr493] and its 6.8 backport 499 are the fix.
  No open one touches the control group files.
  Their review comments could not be read without an account.
- Commits on `processcore/cgroup.cpp`:
  none after that fix on `master`,
  `Plasma/6.8` or `Plasma/6.7`.
  [`master` still has the code][master-destroy].
- Maintainers have worked on this code lately:
  besides the fix,
  [a change of 2026-11-02 on `master`][master-teardown] deletes the remaining groups when the model is destroyed.
  It is not in 6.8.4.
- Trust lists and contribution rules in libksysguard at `8960db911d`:
  no `VOUCHED` list,
  `.github` folder,
  contribution file or template.
  Look again on the day of posting.

The duplicate is bug 502879,
so a report would be a comment there,
not a new bug.
Whether to post it is the poster's decision and risk;
see "Recommendation".

### The six constraints

- Upstream's fault:
  yes.
  Both uses are in libksysguard's own code and reproduce with it.
- Can upstream fix it:
  yes.
- Supported use:
  yes.
  The table is on two stock pages,
  one of them the default start page.
- Contributions welcome:
  yes,
  with care.
  Nothing in the repository forbids outside or assisted reports.
  A [draft of KDE guidelines on language models][kde-llm] asks that a human write what others read
  and says "Contributions in violation of the above guidelines are subject to being ignored or closed."
  No adopted rule was found in web searches and in KDE's policy index.
- Likely to be fixed:
  yes.
  The earlier report was fixed and backported two weeks after its merge request opened.
- Prototype:
  yes,
  [the patch][patch],
  with the limits listed under **Proposed fix**.

### Readiness

- Latest release and other lines:
  6.8.4 and `master` fail both ways,
  6.7.6 one way.
- Prior work read:
  merge requests 70,
  122,
  493 and 499,
  bugs 430615 and 502879.
- Intake:
  a bug comment is plain text;
  libksysguard has no merge request template;
  [KDE's commit keyword `CCBUG`][kde-keywords] refers to a bug without closing it.
- Automation:
  a merge request runs KDE's CI,
  which requires passing tests.
- Duplicate,
  work and trust search:
  as listed,
  same day.
- Reproduction run as written:
  yes,
  from the code blocks of this record.
- A public reproduction repository:
  not run.
  This task forbids posting anything outside the computer.

### Recommendation

None yet.
The six constraints hold,
but the evidence lacks what a recommendation needs:

- The library's own build and whole test run,
  which need `extra-cmake-modules` here,
  or a container that has it.
- A public reproduction repository whose CI run fails on the asserting step.
  Nothing may be posted from this work.
- A run in which the patch stops the crash of the real program,
  against an unpatched run that crashes.
  Without it,
  say in any report that this was not shown.

Filing is the poster's decision,
and it puts the poster's own account in front of maintainers:
a report judged careless or machine-written can be closed and remembered.
Both drafts are therefore marked do not file as-is.
They give the facts,
to be written again in the poster's own words.
Only the poster can do these:
say whether to set the bug to reopened,
and sign in to `invent.kde.org`.

### Draft comment for bug 502879, do not file as-is

Attach `uaf.cpp` and `run.sh`.

~~~text
This still happens in 6.8.4, which contains the fix for this report.
I see two uses of freed memory left in processcore/cgroup.cpp.

1. An answer already posted is not stopped. run() checks m_cancelled once, before invokeMethod:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L85-L88
If update() deletes the group before the answer is delivered, setPids() runs on freed memory:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L413-L423
Constructing the model queues one update():
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L372-L377
and enabling it queues another:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L348-L354
and Qt processes events of equal priority in the order posted:
https://doc.qt.io/qt-6/qcoreapplication.html#:~:text=Events%20with%20equal%20priority%20will%20be%20processed%20in%20the%20order%20posted
so two rounds run before any answer arrives.

2. d->runnable can outlive the runnable. The pool deletes it after run() returns:
https://doc.qt.io/qt-6/qthreadpool.html#:~:text=the%20runnable%20will%20be%20deleted%20automatically%20by%20the%20thread%20pool
but only setPids() clears the pointer:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L149-L160
If run() returns early because cgroup.procs cannot be opened any more:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L73-L76
then ~CGroup() calls cancel() on freed memory:
https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L122-L127

The attached uaf.cpp and run.sh show both with AddressSanitizer: "sh run.sh <libksysguard checkout>".
On v6.8.4 they report, among other lines:
  WRITE of size 1
    KSysGuard::CGroupPrivate::ReadPidsRunnable::cancel() processcore/cgroup.cpp:64
    KSysGuard::CGroup::~CGroup() processcore/cgroup.cpp:125
  READ of size 8
    KSysGuard::CGroup::setPids(QList<int> const&) processcore/cgroup.cpp:151
  freed by:
    KSysGuard::CGroup::~CGroup() processcore/cgroup.cpp:127
They fail on v6.8.4 and on master 8960db911d (both built against the installed 6.8.4 library),
and pass with the change in my merge request.
~~~

### Draft merge request description, do not file as-is

Target `master`,
then backport to `Plasma/6.8`.

~~~markdown
processcore: Do not use a CGroup or its ReadPids runnable after they are freed

[The fix for bug 502879](https://github.com/KDE/libksysguard/commit/ba778c3ee87f31c4db427c6bcf1cc06843525670) keeps a pointer to the runnable and cancels it from ~CGroup. Two cases remain:

- An answer that is already queued still calls setPids() on the deleted group
  ([run() checks the flag only before posting](https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L85-L88)).
- [The pool deletes the runnable after run()](https://doc.qt.io/qt-6/qthreadpool.html#:~:text=the%20runnable%20will%20be%20deleted%20automatically%20by%20the%20thread%20pool), but
  [only setPids() clears the pointer](https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L149-L160),
  so ~CGroup can write into freed memory.

Instead of the pointer, each CGroup owns a flag shared with its requests.
The destructor sets it and the queued answer checks it on the thread that deletes groups.

Checked with AddressSanitizer on 6.8.4 and master, and on 6.8.4 with cgrouptest built directly with g++.

CCBUG: 502879
~~~

[ksg-tag]: https://github.com/KDE/libksysguard/tree/5339c7dfe2c12f2975510c36bcda90200d28ca30
[app-model]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/application_data_model.cpp#L19-L22
[model-callback]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L446-L454
[model-delete]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L413-L423
[model-root]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L372-L377
[model-enable]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup_data_model.cpp#L345-L358
[cgroup-run]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L67-L89
[cgroup-destroy]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L122-L127
[cgroup-request]: https://github.com/KDE/libksysguard/blob/5339c7dfe2c12f2975510c36bcda90200d28ca30/processcore/cgroup.cpp#L149-L160
[master-destroy]: https://github.com/KDE/libksysguard/blob/8960db911db466ceb78529ce46c4fc5d61242038/processcore/cgroup.cpp#L122-L127
[psm-commit]: https://github.com/KDE/plasma-systemmonitor/commit/66033bd02853b24f0c67054c07e923bdb467772a
[table-view]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/faces/applicationstable/contents/ui/ApplicationsTableView.qml#L150-L169
[overview-table]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/pages/overview.page#L295
[applications-table]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/pages/applications.page#L5
[start-page]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/systemmonitor.kcfg#L23-L25
[pages-menu]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/Main.qml#L97-L103
[start-with]: https://github.com/KDE/plasma-systemmonitor/blob/66033bd02853b24f0c67054c07e923bdb467772a/src/page/PageSortDialog.qml#L194-L201
[fix-commit]: https://github.com/KDE/libksysguard/commit/ba778c3ee87f31c4db427c6bcf1cc06843525670
[qt-delete]: https://doc.qt.io/qt-6/qthreadpool.html#:~:text=the%20runnable%20will%20be%20deleted%20automatically%20by%20the%20thread%20pool
[qt-order]: https://doc.qt.io/qt-6/qcoreapplication.html#:~:text=Events%20with%20equal%20priority%20will%20be%20processed%20in%20the%20order%20posted
[bug]: https://bugs.kde.org/show_bug.cgi?id=502879
[master-teardown]: https://github.com/KDE/libksysguard/commit/d32f394c3d0e4d01625114dc8df206b4847facff
[mr493]: https://invent.kde.org/plasma/libksysguard/-/merge_requests/493
[kde-llm]: https://mail.kde.org/pipermail/plasma-devel/2026-September/124129.html#:~:text=a%20human%20must%20be%20making%20decisions%20beyond%20mere%20prompting
[kde-keywords]: https://community.kde.org/Infrastructure/Git/Hooks#:~:text=CCBUG
[patch]: kde-system-monitor-crashes-while-its-applications-table-is-shown.patch
