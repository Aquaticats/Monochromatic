# QEMU guest agent 110.2.3 in current virtio-win.iso fails to start on ReactOS

Status:
unapproved and non-final.

Written 2026-12-18T22:40:15-05:00 for the main checkout on `main`.
The failure was reproduced on ReactOS,
the import tables of the relevant Windows agent packages were measured,
and every external source link here was opened in `agent-browser` on 2026-12-18.
Open:
the upstream filing decision recommends no filing and keeps an unvalidated draft;
no filing,
comment,
repository or public post was made.

## Symptom

Starting the 64-bit `qemu-ga.exe` from the current `virtio-win.iso` on 64-bit ReactOS fails during PE loading,
before `main` or `-V` runs.
The test guest was ReactOS build `0.4.17-dev-1443-ga9f9b6b`,
whose `ver` output includes:

```text
# mvm --backend libvirt exec qemu-ga-ne-a -- ver
ReactOS Command Line Interpreter
Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b
Running on: ReactOS [Version 5.2.3790] Service Pack 2
```

With Windows error mode 2,
which the ReactOS template writes through `package/mvm/cli/src/reactos-first-logon-cd.ts:182`,
no window appears,
`cmd.exe` returns exit status 128,
and stdout and stderr are empty:

```text
# mvm --backend libvirt exec qemu-ga-ne-a -- 'C:\qa-current\qemu-ga.exe -V'
STATUS=128
--- stdout ---
--- stderr ---
[//package/mvm/cli:run] ERROR task failed
```

With error mode 0,
the default hard-error dialog appears.
Its title and message,
read from a real screenshot of guest `qemu-ga-ne-a`,
are:

```text
# screenshot of guest qemu-ga-ne-a after starting C:\qa-current\qemu-ga.exe -V
qemu-ga.exe - Entry Point Not Found
The procedure entry point CM_Get_DevNode_PropertyW could not be located in the dynamic link library CFGMGR32.dll.
```

The working 7.6.2 agent carried by the ReactOS template prints its version and exits 0:

```text
# mvm --backend libvirt exec qemu-ga-ne-a -- 'C:\mvm\qemu-ga.exe -V'
QEMU Guest Agent 7.6.2
STATUS=0
```

The same guest lacks the API set DLLs the current agent imports:

```text
# mvm --backend libvirt exec qemu-ga-ne-a -- 'dir /b C:\ReactOS\system32\api-ms*'
File not found
# mvm --backend libvirt exec qemu-ga-ne-a -- 'dir /b C:\ReactOS\system32\pathcch*'
File not found
```

The surface trigger is any launch of the current agent executable,
including `-V`.
If the current agent is installed as the logon agent,
it never answers `guest-exec`,
so every libvirt command through the agent fails;
the ReactOS template avoids that by installing the 7.6.2 package instead
(`package/mvm/cli/src/reactos-guest-files.ts:36-41`).

## Root cause

### Which binary the current virtio-win.iso carries

`virtio-win.iso` carries `guest-agent/qemu-ga-x86_64.msi`.
The copy extracted from the cached `virtio-win.iso` has the SHA-256
`19dcf8abc30f70c2eb6e87282601fd0476e4e0b19936f63d9c80be30db0796ed`,
which is byte-identical to `qemu-ga-x86_64.msi` of Fedora's archive directory `qemu-ga-win-110.2.3-2.el10`.

Its `qemu_ga.exe` has `FileVersion` 110.2.3,
embeds `/builddir/build/BUILD/qemu-v10.2.0` in debug strings,
and reports `QEMU Guest Agent 110.2.3`.
Its GCC strings identify Fedora MinGW 15.1.1.
The source tree is therefore QEMU 10.2.0,
tagged at commit `698104725efad4b29079d857dfdebbd804e34c99`.

Its executable imports these Windows libraries,
among others:

```text
# objdump -p qemu_ga.exe | awk on the three relevant DLLs (110.2.3 x64)
DLL Name: CFGMGR32.dll
  CM_Get_DevNode_PropertyW
DLL Name: api-ms-win-core-path-l1-1-0.dll
  PathCchSkipRoot
DLL Name: api-ms-win-core-synch-l1-2-0.dll
  InitializeConditionVariable
  Sleep
  SleepConditionVariableSRW
  WaitOnAddress
  WakeAllConditionVariable
  WakeByAddressAll
  WakeByAddressSingle
  WakeConditionVariable
```

In the PE import directory,
`CFGMGR32.dll` is second,
`api-ms-win-core-path-l1-1-0.dll` is before `api-ms-win-core-synch-l1-2-0.dll`,
and ReactOS stops at the first missing export,
the one shown in the dialog in `Symptom`.

### Which QEMU change brought the api-ms-win-core-synch-l1-2-0 import

The change arrived in QEMU 10.1.0 through two commits.
Commit `69e10db83ea69cae74b59d27d87cfc61d9dd2b51` (`qemu-thread: Use futex for QemuEvent on Windows`)
moved `QemuEvent` into `util/event.c` and made its Windows path call the futex wrappers.

[util/event.c:53-74](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L53-L74)
sets an event with `qemu_futex_wake_all`:

```c
// util/event.c at 69e10db83ea6
#ifdef HAVE_FUTEX
        if (old == EV_BUSY) {
            /* There were waiters, wake them up.  */
            qemu_futex_wake_all(ev);
        }
#else
```

[util/event.c:124-163](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L124-L163)
waits with `qemu_futex_wait`:

```c
// util/event.c at 69e10db83ea6
#ifdef HAVE_FUTEX
        qemu_futex_wait(ev, EV_BUSY);
#else
```

Commit `1bc2c495395bfad526b50d84f4db5687ce1d3963` (`futex: Support Windows`)
added the Windows implementations of those functions in
[include/qemu/futex.h:58-74](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/include/qemu/futex.h#L58-L74):

```c
// include/qemu/futex.h at 1bc2c495395b
#elif defined(CONFIG_WIN32)
#include <synchapi.h>

static inline void qemu_futex_wake_all(void *f)
{
    WakeByAddressAll(f);
}

static inline void qemu_futex_wake_single(void *f)
{
    WakeByAddressSingle(f);
}

static inline void qemu_futex_wait(void *f, unsigned val)
{
    WaitOnAddress(f, &val, sizeof(val), INFINITE);
}
```

That commit also made Windows builds link the `synchronization` library,
in [meson.build:840-851](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/meson.build#L840-L851)
and [util/meson.build:25-31](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/util/meson.build#L25-L31):

```meson
# meson.build at 1bc2c495395b
  synchronization = cc.find_library('Synchronization', required: false)
  if not synchronization.found()
    # The library name is lowercase on mingw
    synchronization = cc.find_library('synchronization', required: true)
  endif
```

```meson
# util/meson.build at 1bc2c495395b
  util_ss.add(files('qemu-thread-win32.c'))
  util_ss.add(winmm, pathcch, synchronization)
```

In mingw-w64,
`libsynchronization.a` is an archive over the Windows API-set import library
for `api-ms-win-core-synch-l1-2-0`.
See [synchronization.mri:1-4](https://github.com/mingw-w64/mingw-w64/blob/d3ebccee8801867aaeb0fe8c0e813945392718e1/mingw-w64-crt/lib-common/synchronization.mri#L1-L4):

```text
# mingw-w64-crt/lib-common/synchronization.mri at d3ebccee8801
CREATE libsynchronization.a
ADDLIB libapi-ms-win-core-synch-l1-2-0.a
SAVE
END
```

The matching definition file exports the new futex functions and also `Sleep`
and the condition-variable functions
([api-ms-win-core-synch-l1-2-0.def:1-21](https://github.com/mingw-w64/mingw-w64/blob/d3ebccee8801867aaeb0fe8c0e813945392718e1/mingw-w64-crt/lib-common/api-ms-win-core-synch-l1-2-0.def#L1-L21)):

```text
# mingw-w64-crt/lib-common/api-ms-win-core-synch-l1-2-0.def at d3ebccee8801
LIBRARY api-ms-win-core-synch-l1-2-0

EXPORTS

DeleteSynchronizationBarrier
EnterSynchronizationBarrier
InitializeConditionVariable
InitializeSynchronizationBarrier
InitOnceBeginInitialize
InitOnceComplete
InitOnceExecuteOnce
InitOnceInitialize
SignalObjectAndWait
Sleep
SleepConditionVariableCS
SleepConditionVariableSRW
WaitOnAddress
WakeAllConditionVariable
WakeByAddressAll
WakeByAddressSingle
WakeConditionVariable
```

Linking `synchronization` changed the DLL named for functions that already existed in the executable too.
In 110.0.2,
built from QEMU 10.0.0,
`objdump -p` lists `Sleep`,
`InitializeConditionVariable`,
`SleepConditionVariableSRW`,
`WakeConditionVariable` and `WakeAllConditionVariable` under `KERNEL32.dll`.
In 110.1.0,
built from QEMU 10.1.0,
all eight functions in the import block are under `api-ms-win-core-synch-l1-2-0.dll`.
The first release with this import is therefore QEMU 10.1.0,
shipped as `qemu-ga-win` 110.1.0 (the measured package is `mingw-qemu-ga-win-110.1.0-1.el10.noarch.rpm`);
110.2.3 still carries it.

### Which functions need the import

The api-ms-win-core-synch-l1-2-0 functions have these callers in the QEMU source tree:

- `WaitOnAddress` is called by `qemu_futex_wait`
  ([include/qemu/futex.h:71-74](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/include/qemu/futex.h#L58-L74)),
  which `qemu_event_wait` calls
  ([util/event.c:124-163](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L124-L163)).
- `WakeByAddressAll` is called by `qemu_futex_wake_all`
  ([include/qemu/futex.h:61-64](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/include/qemu/futex.h#L58-L74)),
  which `qemu_event_set` calls
  ([util/event.c:53-74](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L53-L74)).
- `WakeByAddressSingle` is called by `qemu_futex_wake_single`
  ([include/qemu/futex.h:66-69](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/include/qemu/futex.h#L58-L74)),
  which `lockcnt_wake` calls
  ([util/lockcnt.c:107-111](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/util/lockcnt.c#L107-L111)).
- `InitializeConditionVariable` is called by `qemu_cond_init` and `qemu_cond_destroy`.
- `WakeConditionVariable` is called by `qemu_cond_signal`.
- `WakeAllConditionVariable` is called by `qemu_cond_broadcast`.
- `SleepConditionVariableSRW` is called by `qemu_cond_wait_impl` and `qemu_cond_timedwait_impl`.
  These condition-variable calls are in
  [util/qemu-thread-win32.c:140-188](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/util/qemu-thread-win32.c#L140-L188):

```c
// util/qemu-thread-win32.c at 698104725efa
void qemu_cond_init(QemuCond *cond)
{
    memset(cond, 0, sizeof(*cond));
    InitializeConditionVariable(&cond->var);
    cond->initialized = true;
}

void qemu_cond_destroy(QemuCond *cond)
{
    assert(cond->initialized);
    cond->initialized = false;
    InitializeConditionVariable(&cond->var);
}

void qemu_cond_signal(QemuCond *cond)
{
    assert(cond->initialized);
    WakeConditionVariable(&cond->var);
}

void qemu_cond_broadcast(QemuCond *cond)
{
    assert(cond->initialized);
    WakeAllConditionVariable(&cond->var);
}

void qemu_cond_wait_impl(QemuCond *cond, QemuMutex *mutex, const char *file, const int line)
{
    assert(cond->initialized);
    qemu_mutex_pre_unlock(mutex, file, line);
    SleepConditionVariableSRW(&cond->var, &mutex->lock, INFINITE, 0);
    qemu_mutex_post_lock(mutex, file, line);
}
```

- `Sleep` is not called by QEMU source in this executable.
  `objdump -d` of the 32-bit current executable shows its only call sites in the linked MinGW runtime:
  `___tmainCRTStartup` at `0x40119f` and `_dtoa_lock` at `0x492d27`.
  It resolves from the newly linked synchronization import library.

### Other missing imports in the same executable

The api-ms-win-core-synch-l1-2-0 import is not the first or only missing piece.

`PathCchSkipRoot` is imported from `api-ms-win-core-path-l1-1-0.dll`.
It appears in
[util/cutils.c:1159-1176](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/util/cutils.c#L1159-L1176):

```c
// util/cutils.c at 698104725efa
#ifdef G_OS_WIN32
        const char *src = dir;
        size_t size = mbsrtowcs(NULL, &src, 0, &(mbstate_t){0}) + 1;
        PWSTR wdir = g_new(WCHAR, size);
        mbsrtowcs(wdir, &src, size, &(mbstate_t){0});

        PCWSTR wdir_skipped_root;
        if (PathCchSkipRoot(wdir, &wdir_skipped_root) == S_OK) {
```

That call was introduced by QEMU commit
[cf60ccc3306ca4726cbd286a156863863b00ff4f](https://github.com/qemu/qemu/commit/cf60ccc3306ca4726cbd286a156863863b00ff4f)
(`cutils: Introduce bundle mechanism`),
whose message says `abandons compatibility with Windows older than 8`.
The file at [commit cf60ccc3306ca](https://github.com/qemu/qemu/blob/cf60ccc3306ca4726cbd286a156863863b00ff4f/util/cutils.c#L1084-L1095)
already contains the call.
The function is absent in QEMU tag `v7.0.0` and present in tag `v7.1.0`,
so this import dates from QEMU 7.1.0.

`CM_Get_DevNode_PropertyW` is imported from `CFGMGR32.dll`.
QEMU declares it in
[qga/commands-win32.c:59-73](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/qga/commands-win32.c#L59-L73)
and calls it in
[qga/commands-win32.c:2306-2316](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/qga/commands-win32.c#L2306-L2316):

```c
// qga/commands-win32.c at 698104725efa
    /* First query for needed space */
    cr = CM_Get_DevNode_PropertyW(devInst, propName, propType,
        buffer, &buffer_len, 0);
    if (cr != CR_SUCCESS && cr != CR_BUFFER_SMALL) {
```

The function is absent in QEMU tag `v5.1.0` and present in tag `v5.2.0`,
so this import dates from QEMU 5.2.
The ReactOS `CFGMGR32.dll` does not export it,
which is the dialog quoted in `Symptom`.

The reading in `doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md:255-266`
named only the api-ms-win-core-synch-l1-2-0 import and checked 7.5.0,
7.6.2 and 100.0.0.
That reading was incomplete for 110.2.3:
the live dialog shows the loader stops earlier at `CM_Get_DevNode_PropertyW`,
and the import table also requires `api-ms-win-core-path-l1-1-0.dll`.
Fixing the synchronization import alone would still leave the current agent unable to start.

## Verification

### Versions measured

- ReactOS guest under test:
  build `0.4.17-dev-1443-ga9f9b6b`,
  commit `a9f9b6b3564265852255ed984eca1db303a785bb` of `reactos/reactos`
  (resolved with `gh api repos/reactos/reactos/commits/a9f9b6b --jq .sha`),
  created with mvm on 2026-12-19T03:26Z and destroyed through mvm afterwards.
- Failing agent:
  `qemu-ga.exe` x64 from the cached `virtio-win.iso` (`guest-agent/qemu-ga-x86_64.msi`,
  SHA-256 `19dcf8abc30f70c2eb6e87282601fd0476e4e0b19936f63d9c80be30db0796ed`),
  `FileVersion` 110.2.3,
  QEMU 10.2.0 source.
- Working agent:
  `qemu-ga-x64.msi` of `qemu-ga-win-7.6.2-2.el7ev`
  (SHA-256 `5b511e99353771a98209a965d829d72a6a12ff67766be740133ba996073111b0`,
  the value pinned in `package/mvm/cli/src/reactos-guest-files.ts:36-41`),
  unpacked `qemu_ga.exe` `FileVersion` 7.6.2.
- Comparison packages from Fedora's archive and CentOS Stream:
  `qemu-ga-win-109.1.0-7.el10` x64,
  `qemu-ga-win-110.0.2-1.el10` x64,
  `mingw-qemu-ga-win-110.1.0-1.el10` x64,
  and the el7ev x64 and x86 packages 7.6.2,
  100.0.0 and 101.1.0.

### Import measurements

The tool was `objdump` from binutils on this machine.
For the failing x64 current executable:

```text
# objdump -p qemu-ga-win-110.2.3-2.el10-x64/qemu_ga.exe
DLL Name: CFGMGR32.dll
  CM_Get_DevNode_PropertyW
DLL Name: api-ms-win-core-path-l1-1-0.dll
  PathCchSkipRoot
DLL Name: api-ms-win-core-synch-l1-2-0.dll
  InitializeConditionVariable
  Sleep
  SleepConditionVariableSRW
  WaitOnAddress
  WakeAllConditionVariable
  WakeByAddressAll
  WakeByAddressSingle
  WakeConditionVariable
```

For the working x64 7.6.2 executable,
the full imported DLL list contains no API set and no `CFGMGR32.dll`:

```text
# objdump -p ga64/x/qemu_ga.exe | grep 'DLL Name:' | sort -u
DLL Name: ADVAPI32.dll
DLL Name: IPHLPAPI.DLL
DLL Name: KERNEL32.dll
DLL Name: libgcc_s_seh-1.dll
DLL Name: libglib-2.0-0.dll
DLL Name: libssp-0.dll
DLL Name: msvcrt.dll
DLL Name: NETAPI32.dll
DLL Name: POWRPROF.dll
DLL Name: SHELL32.dll
DLL Name: USER32.dll
DLL Name: WININET.dll
DLL Name: WS2_32.dll
```

`KERNEL32.dll` in 7.6.2 provides `Sleep` and `SleepEx`.
The release-by-release import differences measured with `objdump -p` are:

- 7.6.2 (the el7ev build,
  QEMU 2.9-era source):
  no `CFGMGR32`,
  no API sets.
- 100.0.0 (el7ev build):
  no `CFGMGR32`,
  no API sets.
- 101.1.0 (el7ev build):
  `CFGMGR32` `CM_Get_DevNode_PropertyW`,
  no API sets.
- 109.1.0 (built from QEMU 9.1.0):
  `CFGMGR32` and `api-ms-win-core-path-l1-1-0`,
  while `Sleep` and condition variables remain in `KERNEL32.dll` and there is no `api-ms-win-core-synch-l1-2-0`.
- 110.0.2 (built from QEMU 10.0.0):
  `CFGMGR32` and `api-ms-win-core-path-l1-1-0`,
  no `api-ms-win-core-synch-l1-2-0`.
- 110.1.0 (built from QEMU 10.1.0):
  `CFGMGR32`,
  `api-ms-win-core-path-l1-1-0`,
  and `api-ms-win-core-synch-l1-2-0` with the eight functions listed in `Root cause`.
- 110.2.3 (built from QEMU 10.2.0):
  the same three missing libraries and functions as 110.1.0.

### ReactOS run harness

The real run created one guest through mvm and destroyed it through mvm:

```sh
# /home/user/Monochromatic
mise run //package/mvm/cli:run -- --backend libvirt create --image reactos qemu-ga-ne-a
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'ver'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'mkdir C:\qa-current'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/qemu_ga.exe 'C:\qa-current\qemu-ga.exe'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libglib_2.0_0.dll 'C:\qa-current\libglib-2.0-0.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libwinpthread_1.dll 'C:\qa-current\libwinpthread-1.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libintl_8.dll 'C:\qa-current\libintl-8.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libpcre2_8_0.dll 'C:\qa-current\libpcre2-8-0.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/iconv.dll 'C:\qa-current\iconv.dll'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'C:\qa-current\qemu-ga.exe -V'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'C:\mvm\qemu-ga.exe -V'
```

Each command in the ReactOS run harness was wrapped in `systemd-run --user --scope --slice=agent-work.slice` with CPU,
memory and task limits during this session,
per the host rules.
The failing command exited 128 with no output under the template's error mode 2.
After setting `HKLM\SYSTEM\CurrentControlSet\Control\Windows` `ErrorMode` to 0 with `reg add` in the guest,
running the same executable produced the dialog quoted in `Symptom`.
The working command printed `QEMU Guest Agent 7.6.2` and exited 0.
`mise run //package/mvm/cli:run -- --backend libvirt destroy qemu-ga-ne-a` reported `VM qemu-ga-ne-a destroyed`.

### Catalogs of patterns

Working cleanly:

- The ReactOS guest boots and its installed 7.6.2 agent answers `guest-exec`.
- `C:\mvm\qemu-ga.exe -V` prints `QEMU Guest Agent 7.6.2` and exits 0.
- The 7.6.2 executable's import table has no `CFGMGR32.dll` and no `api-ms-win-*` DLL.

Failing:

- `C:\qa-current\qemu-ga.exe -V` with all its own DLLs beside it,
  under ReactOS error mode 2,
  exits 128 silently and never starts.
- Under ReactOS error mode 0,
  the same launch shows the hard-error dialog
  `The procedure entry point CM_Get_DevNode_PropertyW could not be located in the dynamic link library CFGMGR32.dll.`
- Even with that export present,
  the executable's import directory still names
  `api-ms-win-core-path-l1-1-0.dll` and `api-ms-win-core-synch-l1-2-0.dll`,
  and ReactOS's `system32` contains neither API set.

## Verified workarounds

### Install Fedora's archived 7.6.2 x64 agent with its hash pinned

mvm does this in `package/mvm/cli/src/reactos-guest-files.ts:36-41`
and `package/mvm/cli/src/reactos-guest-files.ts:48-58`.
It downloads `qemu-ga-x64-7.6.2.msi` from Fedora's agent archive,
checks its SHA-256 `5b511e99353771a98209a965d829d72a6a12ff67766be740133ba996073111b0`,
unpacks its cabinet with `bsdtar`,
renames `libgcc_arch_lib` to `libgcc_s_seh-1.dll`,
and installs the agent with the Server 2003 amd64 VirtIO serial driver from `virtio-win.iso`.
The verified result on ReactOS build `0.4.17-dev-1443-ga9f9b6b` is the
`QEMU Guest Agent 7.6.2` output and exit status 0 in `Verification`.

Tradeoffs:

- The agent is the 7.6.2 package built from an old QEMU source line,
  so it lacks fixes and behavior added to QEMU agents since then.
- Only the 64-bit package is carried,
  which matches 64-bit ReactOS.
- The pin refuses a changed package rather than accepting an update;
  moving to a newer working agent requires measuring its imports and changing the pin.
- The workaround depends on Fedora's archive staying available,
  and it does not make the current virtio-win agent start.

## What does not work

- Starting the current `virtio-win.iso` agent 110.2.3 on ReactOS:
  it fails at PE load with the dialog in `Symptom` or silently with exit status 128.
- Setting `ErrorMode` to 2:
  it prevents a dialog from blocking commands,
  as `package/mvm/cli/src/reactos-first-logon-cd.ts:158-182` explains,
  but does not make the agent start.
- Stepping back to the last release before the synchronization import,
  110.0.2:
  its import table still requires `CM_Get_DevNode_PropertyW` from `CFGMGR32.dll`
  and `PathCchSkipRoot` from `api-ms-win-core-path-l1-1-0.dll`.
  No live ReactOS run was made for this package;
  the import table measurement shows the same missing libraries would be hit.
- Older el10 builds such as 109.1.0 similarly require `CFGMGR32` and `api-ms-win-core-path-l1-1-0`,
  so moving just before QEMU 10.1.0 is not enough.
- Replacing only the api-ms-win-core-synch-l1-2-0 dependency was not tried:
  it would still leave the loader blocked on `CM_Get_DevNode_PropertyW`
  and the path API set.
- Providing stub API set DLLs was not tried:
  ReactOS also lacks the `CFGMGR32` export,
  and stubbing wait-on-address semantics would not be a verified fix.

## Upstream filing decision

### Out-of-scope check

The `.out-of-scope/` folder was read on 2026-12-18.
Its files cover bun,
cargo workspace,
claude-code,
codeberg,
codex,
JSR,
lightningcss,
TypeScript formatting and project references,
module-es-monolith,
pi-gpt55,
terminal-title and pnpm;
none names QEMU,
virtio,
ReactOS,
Windows API sets or this bug class.
No exemption applies.

### Duplicate and work-in-progress search

Searches run on 2026-12-18:

- ReactOS Jira REST search (`https://jira.reactos.org/rest/api/2/search`) with `text ~ "WaitOnAddress"`,
  `text ~ "PathCchSkipRoot"` and `text ~ "api-ms-win-core-synch"`:
  0 results each.
  `text ~ "qemu-ga"` returned 3 unrelated results
  (CORE-16680,
  CORE-18709,
  CORE-17449);
  `text ~ "qemu guest agent"` returned 1 unrelated result (CORE-17909);
  `text ~ "virtio-win"` returned 5 unrelated results.
  GitHub issues search for `qemu-ga` in `reactos/reactos` returned none.
- QEMU GitLab issue API searches for `WaitOnAddress` and `api-ms-win-core`:
  0 results.
  `ReactOS` returned unrelated issue 3210 (epoll_pwait2);
  `qemu-ga` returned unrelated issue 4866 (Windows 32-bit cross-compile);
  `Windows 8` and `api set` returned unrelated results.
  QEMU GitLab merge-request searches for `WaitOnAddress`,
  `api-ms-win-core`,
  `ReactOS`,
  `Windows 7` and `Windows 8`:
  0 results.
  QEMU GitHub mirror issue and pull-request searches for `WaitOnAddress`,
  `api-ms-win-core-synch`,
  `ReactOS` and `qemu-ga`:
  0 results.
- Work-in-progress check on QEMU paths:
  commits since 2026-01-01 touching `include/qemu/futex.h` and `util/event.c`:
  none;
  `util/qemu-thread-win32.c` had thread-naming work and the 2026-03-30 SRWLOCK replacement;
  `util/cutils.c` had unrelated string and path changes;
  `qga/commands-win32.c` had unrelated Windows command fixes.
  None claims to fix pre-Windows-8 compatibility or this failure.

### Six-constraint check

1. **Is it really upstream's fault?**
   No for QEMU.
   QEMU's
   [build-platforms.rst:151-168](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/docs/about/build-platforms.rst#L151-L168)
   states `The minimum Windows API that is currently targeted is "Windows 8"`
   and `Only 64-bit Windows is supported.`
   ReactOS reports `ReactOS [Version 5.2.3790] Service Pack 2` and lacks the Windows 8
   API sets and the newer `CFGMGR32` export.
   The mismatch is ReactOS's Windows 8 API surface,
   not a QEMU defect for a supported target.
2. **Can upstream fix it?**
   Technically yes for both projects:
   QEMU could build the agent against older Windows APIs or add fallbacks,
   and ReactOS could implement API-set redirection plus the missing functions and exports.
   There is no architectural limit,
   although the ReactOS change is large.
3. **Are they supporting this use case?**
   No for QEMU:
   the build-platforms page targets Windows 8 and newer and only 64-bit Windows,
   and QEMU's own bug template says it supports the last two releases and sends
   distro-packaged older versions to the distribution
   ([.gitlab/issue_templates/bug.md:9-11](https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/.gitlab/issue_templates/bug.md?plain=1#L9-L11)).
   ReactOS reports Server 2003 and has no API-set files in `system32`.
4. **Would the repo welcome our contribution?**
   QEMU's bug template requires disclosure of LLM-assisted findings and says
   the steps and findings must be fully validated by the tool's user
   ([bug.md:53-58](https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/.gitlab/issue_templates/bug.md?plain=1#L53-L58)).
   ReactOS's `CONTRIBUTING.md` says AI-generated issue text must be clearly labeled
   and PR descriptions and commit messages must be written by a human
   ([CONTRIBUTING.md:80-88](https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/CONTRIBUTING.md#L80-L88)).
   There is no blanket ban,
   but this run has no human validation and cannot truthfully provide the required human-authored text or validation,
   so it cannot file.
5. **Will they likely fix it?**
   No for QEMU:
   besides the stated Windows 8 minimum,
   commit `cf60ccc3306ca` explicitly says the bundle change abandons compatibility with Windows older than 8.
   ReactOS's Jira has no matching request or fix signal.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Not run:
   the auto-prototype trigger does not hold because constraints 1,
   3,
   4 and 5 fail.
   No candidate upstream fix was found by the searches in `Duplicate and work-in-progress search`.
   The draft names concrete code locations instead of claiming a verified patch.

### Candidate-fix applicability gate

No matching upstream report,
fix or candidate patch exists in the searched trackers.
The gate is not triggered and no patch is kept.

### Risk to the poster

Any post would expose the poster's account to QEMU and ReactOS maintainers.
QEMU requires human validation and disclosure of LLM assistance;
ReactOS says contributions ignoring its AI-labeling rules may be closed without review.
A report that is only an AI draft or lacks the poster's own validation could be judged low effort and closed.
Filing is the poster's decision;
this record makes no recommendation to file.

### Readiness check

Recorded 2026-12-18:

1. Latest release and every maintained major line:
   Partially run.
   QEMU tags read with `gh api` include `v11.2.0`,
   `v11.1.4`,
   `v11.0.5`,
   `v10.2.4` and `v10.1.5`;
   source at `v11.2.0` still contains the `WaitOnAddress` and `PathCchSkipRoot` calls.
   ReactOS runs covered 7.6.2 and 110.2.3;
   packages 100.0.0,
   101.1.0,
   109.1.0,
   110.0.2 and 110.1.0 were import-inspected only.
   No 11.x agent binary was built or run on ReactOS.
2. Prior art:
   Run;
   the searches and results are in `Duplicate and work-in-progress search`.
3. Fit target intake:
   Read QEMU's `bug.md` and `feature_request.md` and ReactOS's `CONTRIBUTING.md`.
   Template fields only the poster can answer are the QEMU human-validation confirmation
   and the ReactOS poster's own real name,
   email and AI disclosure.
4. Automation on a new filing:
   Not run.
   No issue or repository was created,
   so triage bots and auto-close workflows were not exercised;
   QEMU's bug template footer adds `/label ~"kind::Bug"`.
5. Re-run duplicate,
   work-in-progress and trust-system searches on the filing day:
   Not run because no filing is permitted in this run.
   The searches in this record were run on 2026-12-18.
6. Run the draft's reproduction exactly as written:
   Run on 2026-12-18.
   The mvm commands in `ReactOS run harness` were run with the arguments shown,
   with this session's unpacked 110.2.3 paths in place of the draft placeholder,
   wrapped only by the host session's `systemd-run` scope,
   and produced the outputs quoted in `Symptom` and `Verification`.
7. A runnable reproduction repository with a CI workflow:
   Not run.
   Creating any repository,
   public or private,
   needs the owner's permission,
   which this run does not have;
   the brief also forbids creating one.
8. Verdict:
   Not ready and not fileable as-is.
   Constraints 3,
   4 and 5 fail for QEMU,
   and ReactOS has no supporting signal.
   The blocker is the support mismatch plus missing owner permission and human validation,
   not an unclosed evidence item for this record.

### Draft (do not file as-is)

This draft is kept for audit and future re-evaluation when upstream signal changes.
It has no human validation,
no tagged author,
and fails constraints 3 to 5.

~~~md
# qga-win: QEMU guest agent 110.2.3 does not start on ReactOS 0.4.17

## Host environment
- Operating system: Linux host with libvirt
- Architecture: x86_64 host, x86-64 guest
- QEMU flavor: qemu-ga (Windows x64 MSI from virtio-win.iso)
- QEMU version: guest agent 110.2.3, built from QEMU 10.2.0 source
- QEMU command line: not applicable; qemu-ga runs inside the guest

## Emulated/Virtualized environment
- Operating system: ReactOS 0.4.17-dev-1443-ga9f9b6b
- OS version: ReactOS [Version 5.2.3790] Service Pack 2
- Architecture: x86-64

## Description of problem

The 64-bit `qemu-ga.exe` in `virtio-win.iso` does not start on 64-bit ReactOS 0.4.17.
With ReactOS error mode 2, `cmd.exe` returns exit status 128 with empty output.
With error mode 0, a dialog appears:

```text
qemu-ga.exe - Entry Point Not Found
The procedure entry point CM_Get_DevNode_PropertyW could not be located in the dynamic link library CFGMGR32.dll.
```

The import table also names `api-ms-win-core-path-l1-1-0.dll` (`PathCchSkipRoot`)
and `api-ms-win-core-synch-l1-2-0.dll` (`InitializeConditionVariable`, `Sleep`,
`SleepConditionVariableSRW`, `WaitOnAddress`, `WakeAllConditionVariable`,
`WakeByAddressAll`, `WakeByAddressSingle`, `WakeConditionVariable`).
ReactOS's `system32` contains no `api-ms*` DLLs and its `CFGMGR32.dll` lacks this export.

### Root cause

The agent package is FileVersion 110.2.3 from QEMU 10.2.0 source.
QEMU commit `69e10db83ea69cae74b59d27d87cfc61d9dd2b51` moved Windows `QemuEvent`
to futex operations in [util/event.c:53-74](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L53-L74)
and [util/event.c:124-163](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L124-L163).
QEMU commit `1bc2c495395bfad526b50d84f4db5687ce1d3963` added the Windows futex
wrappers in [include/qemu/futex.h:58-74](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/include/qemu/futex.h#L58-L74)
using `WaitOnAddress`, `WakeByAddressAll` and `WakeByAddressSingle`,
and linked `synchronization` in
[meson.build:840-851](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/meson.build#L840-L851)
and [util/meson.build:25-31](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/util/meson.build#L25-L31).
mingw-w64's `synchronization` library maps to `api-ms-win-core-synch-l1-2-0`
and exports those functions plus `Sleep` and the condition-variable functions.

`PathCchSkipRoot` comes from
[util/cutils.c:1159-1176](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/util/cutils.c#L1159-L1176)
and was introduced by QEMU commit
[cf60ccc3306ca4726cbd286a156863863b00ff4f](https://github.com/qemu/qemu/commit/cf60ccc3306ca4726cbd286a156863863b00ff4f),
which states that it abandons compatibility with Windows older than 8.
`CM_Get_DevNode_PropertyW` comes from
[qga/commands-win32.c:59-73](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/qga/commands-win32.c#L59-L73)
and [qga/commands-win32.c:2306-2316](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/qga/commands-win32.c#L2306-L2316),
and appears from QEMU 5.2.

QEMU's [build-platforms.rst:151-168](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/docs/about/build-platforms.rst#L151-L168)
states that the minimum Windows API is Windows 8 and only 64-bit Windows is supported.
ReactOS reports Windows Server 2003 (5.2.3790).

## Steps to reproduce

```sh
# host shell, in the mvm repository
mise run //package/mvm/cli:run -- --backend libvirt create --image reactos qemu-ga-ne-a
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'ver'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'mkdir C:\qa-current'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/qemu_ga.exe 'C:\qa-current\qemu-ga.exe'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libglib_2.0_0.dll 'C:\qa-current\libglib-2.0-0.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libwinpthread_1.dll 'C:\qa-current\libwinpthread-1.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libintl_8.dll 'C:\qa-current\libintl-8.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/libpcre2_8_0.dll 'C:\qa-current\libpcre2-8-0.dll'
mise run //package/mvm/cli:run -- --backend libvirt push qemu-ga-ne-a <unpacked-110.2.3>/iconv.dll 'C:\qa-current\iconv.dll'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'C:\qa-current\qemu-ga.exe -V'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'reg add HKLM\SYSTEM\CurrentControlSet\Control\Windows /v ErrorMode /t REG_DWORD /d 0 /f'
mise run //package/mvm/cli:run -- --backend libvirt exec qemu-ga-ne-a -- 'C:\qa-current\qemu-ga.exe -V'
mise run //package/mvm/cli:run -- --backend libvirt destroy qemu-ga-ne-a
```

The failing launch exits 128 silently under error mode 2.
With `ErrorMode` 0, the dialog above appears.

## Additional information

### Suggested fix

The smallest QEMU change would keep the Windows agent working without Windows 8 APIs:
- Avoid `qemu_futex_*` on Windows in [util/event.c:53-74](https://github.com/qemu/qemu/blob/69e10db83ea69cae74b59d27d87cfc61d9dd2b51/util/event.c#L53-L74)
  and [include/qemu/futex.h:58-74](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/include/qemu/futex.h#L58-L74),
  using the previous `QemuEvent` implementation with Win32 events.
- Stop linking `synchronization` in [meson.build:840-851](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/meson.build#L840-L851)
  and [util/meson.build:25-31](https://github.com/qemu/qemu/blob/1bc2c495395bfad526b50d84f4db5687ce1d3963/util/meson.build#L25-L31)
  unless the Windows 8 path is selected,
  so `Sleep` and condition variables resolve from `KERNEL32.dll` on older Windows.
- Replace `PathCchSkipRoot` in [util/cutils.c:1159-1176](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/util/cutils.c#L1159-L1176)
  with a pre-Windows-8 path parser.
- Avoid `CM_Get_DevNode_PropertyW` in [qga/commands-win32.c:2306-2316](https://github.com/qemu/qemu/blob/698104725efad4b29079d857dfdebbd804e34c99/qga/commands-win32.c#L2306-L2316),
  or guard the device-property path for systems without that export.

No patched build was tested by this record.

### Workaround

Pin Fedora's archived 7.6.2 x64 agent (SHA-256
`5b511e99353771a98209a965d829d72a6a12ff67766be740133ba996073111b0`),
whose executable imports no `api-ms-win-*` DLL and no `CFGMGR32.dll`.
It prints `QEMU Guest Agent 7.6.2` and exits 0 on ReactOS 0.4.17.
Tradeoff: it is an old agent build and lacks later QEMU fixes.

### Disclosure

Disclosure for filing: this draft was written with an AI assistant.
The reproduction and source trace are recorded in this troubleshooting record,
and a human poster must validate them before submission.
No upstream commit fixed this in the searched branches on 2026-12-18.

/label ~"kind::Bug"
~~~
