# ReactOS 0.4.17-dev-1443-ga9f9b6b SetupAPI returns success but leaves `ERROR_INVALID_PARAMETER` for `AddService=,2`

Status:
unapproved and non-final.
Written by an automated Pi run on 2026-12-19.
Checked only by its own source reading and guest probe;
no human or second-vendor reviewer has checked it.
The run cites no owner acceptance or rejection;
its brief quotes the owner's request "Make mvm support reactos".
Open work is recorded under "Upstream filing decision".

## Symptom

ReactOS's `SetupInstallServicesFromInfSectionExW` mishandles the Windows
NULL-driver form `AddService=,2` in an INF `.Services` section.
The call returns nonzero success,
but `GetLastError()` remains `ERROR_INVALID_PARAMETER` (87),
where Windows returns success with `ERROR_SUCCESS`.

Adding an explicit empty third field changes the result:
`AddService=,2,` fails the call with `ERROR_BAD_SERVICE_INSTALLSECT`
(0xE0000217).
An INF with no `.Services` section,
or an `.Services` section header with no lines,
makes the call return `FALSE` with `ERROR_SECTION_NOT_FOUND` (0xE0000101),
which `SetupDiInstallDevice` explicitly tolerates and resets to `ERROR_SUCCESS`.

Surface patterns and their observed variants in `[X.Services]`:

- `AddService=,2`,
  `AddService = ,2` and `AddService=,0x2`:
  `SetupInstallServicesFromInfSectionExW` returns 1 while `GetLastError()` is 87.
- `AddService=,2,` with an empty third field:
  returns 0 with `ERROR_BAD_SERVICE_INSTALLSECT` (0xE0000217).
- `AddService=,abc` with a nonnumeric flags field:
  returns 0 with `GetLastError()` 87.
- An empty `.Services` section header or an absent `.Services` section:
  returns 0 with `ERROR_SECTION_NOT_FOUND` (0xE0000101).
- `AddService=Winetest,,Winetest.Service` with a complete install section:
  returns 1 with `ERROR_SUCCESS`.

mvm's first-logon INF at `package/mvm/cli/src/reactos-first-logon-cd.ts:88-117`
avoids the `.Services` section and leaves `[MvmNoDriver]` empty.
Its comment at `package/mvm/cli/src/reactos-first-logon-cd.ts:74-80`
repeats the planning record's reading that ReactOS "fails the usual `AddService=,2`";
the return-value part of that reading is wrong,
as "Root cause" records.

## Root cause

### The call path

`SetupDiInstallDevice` resolves the install section,
saves the end of its name in `pSectionName`,
and later appends `.Services` before calling `SetupInstallServicesFromInfSectionExW`
([`dll/win32/setupapi/devinst.c:5748-5754`][devinst-actual],
[`dll/win32/setupapi/devinst.c:5885-5902`][devinst-services]):

```c
// dll/win32/setupapi/devinst.c:5885-5902
    /* Install .Services section */
    strcpyW(pSectionName, DotServices);
    Result = SetupInstallServicesFromInfSectionExW(
        SelectedDriver->InfFileDetails->hInf,
        SectionName,
        0,
        DeviceInfoSet,
        DeviceInfoData,
        NULL,
        NULL);
    if (!Result)
    {
        if (GetLastError() != ERROR_SECTION_NOT_FOUND)
            goto cleanup;
        SetLastError(ERROR_SUCCESS);
    }
```

A missing `.Services` section therefore ends as a clean success at this caller,
while any other failure return propagates.

Inside `SetupInstallServicesFromInfSectionExW`,
ReactOS finds each `AddService` line and reads fields 1,
2 and 3
([`dll/win32/setupapi/install.c:2215-2232`][install-loop]):

```c
// dll/win32/setupapi/install.c:2215-2232
        ret = SetupFindFirstLineW(InfHandle, SectionName, AddService, &ContextService);
        while (ret)
        {
            if (!GetStringField(&ContextService, 1, &ServiceName))
                goto done;

            ret = SetupGetIntField(
                &ContextService,
                2, /* Field index */
                &ServiceFlags);
            if (!ret)
            {
                /* The field may be empty. Ignore the error */
                ServiceFlags = 0;
            }

            if (!GetStringField(&ContextService, 3, &ServiceSection))
                goto done;
```

The INF parser splits a value on commas and adds a field at each comma,
including an empty field
([`dll/win32/setupapi/parser.c:745-751`][parser-comma]).
Thus the single line `AddService=,2` has two value fields,
field 1 empty and field 2 equal to `2`,
and no field 3.
`get_field` returns `NULL` when the requested index reaches `nb_fields`
([`dll/win32/setupapi/parser.c:262-276`][parser-field]),
and `SetupGetStringFieldW` sets `ERROR_INVALID_PARAMETER` and returns `FALSE`
for that missing field
([`dll/win32/setupapi/parser.c:1909-1928`][parser-string]).

At `install.c:2231-2232`,
that failed third-field read executes `goto done`.
The variable `ret` still holds the `TRUE` assigned by `SetupGetIntField` at line 2221,
so the function returns `TRUE` with `ERROR_INVALID_PARAMETER` left set.
The normal exit block that sets `ERROR_SUCCESS` and forces `ret = TRUE` is skipped by `goto done`
([`dll/win32/setupapi/install.c:2251-2260`][install-exit]):

```c
// dll/win32/setupapi/install.c:2251-2260
        if (bNeedReboot)
            SetLastError(ERROR_SUCCESS_REBOOT_REQUIRED);
        else
            SetLastError(ERROR_SUCCESS);
        ret = TRUE;
    }
done:
    TRACE("Returning %d\n", ret);
    return ret;
}
```

If the line has an explicit empty third field,
`AddService=,2,`,
the third-field read succeeds with an empty section name,
and `InstallOneService` receives an empty service section.
Its required `ServiceType`,
`StartType` and `ErrorControl` reads fail
and set `ERROR_BAD_SERVICE_INSTALLSECT`
([`dll/win32/setupapi/install.c:1844-1857`][install-service]).

### The plan record's reading was wrong

`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md:212-218`
with mvm's comment at `reactos-first-logon-cd.ts:74-80` says ReactOS
`SetupDiInstallDevice` "fails `AddService=,2`" because `install.c` reads a third field from every `AddService` line.
The third-field read does fail,
with `ERROR_INVALID_PARAMETER`,
but the outer function returns `TRUE`,
because `ret` still holds `SetupGetIntField`'s success.
The guest probe's result `install Test.Services=1 err=87` disproves the claim that this return fails the INF.
The reproducible failure is the stale error on the return-`TRUE` path
and the failure of the explicit-empty-third-field form `AddService=,2,`.

### Windows documented behaviour

Microsoft's INF `AddService` documentation says a device with no function
driver can name the NULL driver as its associated service with `AddService = ,2`
([`windows-driver-docs/windows-driver-docs-pr/install/inf-addservice-directive.md:46-49`][ms-docs]).
Wine's setupapi conformance test asserts that `SetupInstallServicesFromInfSectionA(infhandle, "Winetest.Services", 0)`
on an INF containing only `AddService=,2` returns success and leaves `GetLastError() == ERROR_SUCCESS`
([`wine-mirror/wine/dlls/setupapi/tests/install.c:618-628`][wine-test]).
ReactOS instead reads field 3 unconditionally and never clears the error on that path.

## Verification

Version under test:
ReactOS `0.4.17-dev-1443-ga9f9b6b`,
x64 debug build,
commit `a9f9b6b3564265852255ed984eca1db303a785bb`
(resolved with `gh api repos/reactos/reactos/commits/a9f9b6b --jq .sha`).
The guest was created on 2026-12-19 through mvm with `mise run //package/mvm/cli:run -- --backend libvirt create
--image reactos reactos-se-a` and destroyed through mvm at the end.

The harness is a freestanding PE executable built on the host with `clang`,
`lld-link` and `llvm-dlltool`,
pushed to the guest as `C:\mvm\probe.exe`,
and run by `mvm exec`;
it writes `C:\mvm\result.txt`.
The INF used is `C:\mvm\t.inf`.

```text
# setupapi.def
LIBRARY setupapi.dll
EXPORTS
SetupOpenInfFileW
SetupInstallServicesFromInfSectionExW
SetupFindFirstLineW
SetupGetStringFieldW
SetupGetIntField
SetupGetFieldCount
SetupDiGetActualSectionToInstallW
SetupCloseInfFile
```

```text
# kernel32.def
LIBRARY kernel32.dll
EXPORTS
CreateFileW
WriteFile
CloseHandle
ExitProcess
GetStdHandle
GetLastError
SetLastError
```

```c
// probe.c
typedef unsigned short WCHAR;
typedef void *HANDLE;
typedef unsigned long DWORD;
typedef int BOOL;
typedef unsigned long long UINT_PTR;

__declspec(dllimport) HANDLE __stdcall SetupOpenInfFileW(
    const WCHAR *name, const WCHAR *cls, DWORD style, DWORD *error);
__declspec(dllimport) BOOL __stdcall SetupInstallServicesFromInfSectionExW(
    HANDLE hinf, const WCHAR *section, DWORD flags,
    void *set, void *data, void *r1, void *r2);
__declspec(dllimport) BOOL __stdcall SetupFindFirstLineW(
    HANDLE hinf, const WCHAR *section, const WCHAR *key, void *context);
__declspec(dllimport) BOOL __stdcall SetupGetStringFieldW(
    void *context, DWORD index, WCHAR *buffer, DWORD size, DWORD *required);
__declspec(dllimport) BOOL __stdcall SetupGetIntField(
    void *context, DWORD index, int *result);
__declspec(dllimport) DWORD __stdcall SetupGetFieldCount(void *context);
__declspec(dllimport) BOOL __stdcall SetupDiGetActualSectionToInstallW(
    HANDLE hinf, const WCHAR *section, WCHAR *out, DWORD size,
    DWORD *required, WCHAR **ext);
__declspec(dllimport) BOOL __stdcall SetupCloseInfFile(HANDLE hinf);
__declspec(dllimport) HANDLE __stdcall CreateFileW(
    const WCHAR *name, DWORD access, DWORD share, void *sa,
    DWORD disp, DWORD attrs, HANDLE templ);
__declspec(dllimport) BOOL __stdcall WriteFile(
    HANDLE h, const void *buf, DWORD len, DWORD *written, void *ov);
__declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE h);
__declspec(dllimport) void __stdcall ExitProcess(DWORD code);
__declspec(dllimport) HANDLE __stdcall GetStdHandle(DWORD which);
__declspec(dllimport) DWORD __stdcall GetLastError(void);
__declspec(dllimport) void __stdcall SetLastError(DWORD err);

static void write_text(HANDLE h, const char *text)
{
    DWORD len = 0;
    DWORD written = 0;
    while (text[len] != 0) len++;
    WriteFile(h, text, len, &written, 0);
}

static void write_num(HANDLE h, unsigned long value)
{
    char buf[16];
    int i = 0;
    if (value == 0) { write_text(h, "0"); return; }
    while (value > 0) { buf[i++] = (char)('0' + value % 10); value /= 10; }
    while (i > 0) {
        char one = buf[--i];
        DWORD written = 0;
        WriteFile(h, &one, 1, &written, 0);
    }
}

static void write_wstr(HANDLE f, const WCHAR *s)
{
    char line[256];
    int n;
    for (n = 0; s[n] != 0 && n < 250; n++) line[n] = (char)(s[n] & 0xff);
    line[n] = 0;
    write_text(f, line);
}

static void try_install(HANDLE f, HANDLE hinf, const WCHAR *section)
{
    BOOL ret;
    DWORD err;
    SetLastError(0xdeadbeef);
    ret = SetupInstallServicesFromInfSectionExW(hinf, section, 0, 0, 0, 0, 0);
    err = GetLastError();
    write_text(f, "install "); write_wstr(f, section);
    write_text(f, "="); write_num(f, ret);
    write_text(f, " err="); write_num(f, err); write_text(f, "\r\n");
}

void main(void)
{
    HANDLE out = GetStdHandle((DWORD)-11);
    HANDLE f;
    HANDLE hinf;
    DWORD err;
    BOOL ret;
    DWORD count;
    unsigned char ctx[128];
    WCHAR wbuf[256];
    DWORD req = 0;
    WCHAR *ext = 0;
    int ival = -1;
    int i;

    f = CreateFileW(L"C:\\mvm\\result.txt", 0x40000000, 0, 0, 2, 0, 0);
    if (f == (HANDLE)-1) f = out;
    (void)out;

    SetLastError(0xdeadbeef);
    hinf = SetupOpenInfFileW(L"C:\\mvm\\t.inf", 0, 2, 0);
    err = GetLastError();
    write_text(f, "open=");
    write_num(f, (unsigned long)(UINT_PTR)hinf);
    write_text(f, " err="); write_num(f, err); write_text(f, "\r\n");
    if (hinf == (HANDLE)-1) goto done;

    ret = SetupFindFirstLineW(hinf, L"Test.Services", L"AddService", ctx);
    err = GetLastError();
    write_text(f, "find="); write_num(f, ret);
    write_text(f, " err="); write_num(f, err); write_text(f, "\r\n");
    if (ret) {
        count = SetupGetFieldCount(ctx);
        write_text(f, "count="); write_num(f, count); write_text(f, "\r\n");
        for (i = 1; i <= 3; i++) {
            SetLastError(0xdeadbeef);
            ret = SetupGetStringFieldW(ctx, i, wbuf, 256, &req);
            err = GetLastError();
            write_text(f, "field "); write_num(f, i);
            write_text(f, " ret="); write_num(f, ret);
            write_text(f, " err="); write_num(f, err);
            write_text(f, " req="); write_num(f, req);
            write_text(f, " text='");
            if (ret) write_wstr(f, wbuf);
            write_text(f, "'\r\n");
        }
        ret = SetupGetIntField(ctx, 2, &ival);
        err = GetLastError();
        write_text(f, "int2 ret="); write_num(f, ret);
        write_text(f, " err="); write_num(f, err);
        write_text(f, " val="); write_num(f, (unsigned long)ival);
        write_text(f, "\r\n");
    }

    try_install(f, hinf, L"Test.Services");
    try_install(f, hinf, L"Spaced.Services");
    try_install(f, hinf, L"Hex.Services");
    try_install(f, hinf, L"Empty.Services");
    try_install(f, hinf, L"Missing.Services");
    try_install(f, hinf, L"Trailing.Services");
    try_install(f, hinf, L"BadFlags.Services");
    try_install(f, hinf, L"Good.Services");

    SetLastError(0xdeadbeef);
    wbuf[0] = 0;
    ret = SetupDiGetActualSectionToInstallW(
        hinf, L"Good", wbuf, 256, &req, &ext);
    err = GetLastError();
    write_text(f, "actual ret="); write_num(f, ret);
    write_text(f, " err="); write_num(f, err);
    write_text(f, " text='");
    if (ret) write_wstr(f, wbuf);
    write_text(f, "'\r\n");

    SetupCloseInfFile(hinf);
done:
    if (f != out) CloseHandle(f);
    ExitProcess(0);
}
```

```inf
; t.inf
[Version]
Signature="$Chicago$"
[Test.Services]
AddService=,2
[Spaced.Services]
AddService = ,2
[Empty.Services]
[Missing.Services]
[Trailing.Services]
AddService=,2,
[BadFlags.Services]
AddService=,abc
[Hex.Services]
AddService=,0x2
[Good.Services]
AddService=Winetest,,Winetest.Service
[Winetest.Service]
ServiceType=1
StartType=4
ErrorControl=1
ServiceBinary=%12%\winetest.sys
```

Build commands on the host:

```sh
# build probe.exe for the ReactOS guest
llvm-dlltool -m i386:x86-64 -k -d setupapi.def -l setupapi.lib
llvm-dlltool -m i386:x86-64 -k -d kernel32.def -l kernel32.lib
clang --target=x86_64-pc-windows-msvc -ffreestanding -fno-stack-protector \
  -c probe.c -o probe.obj
lld-link /entry:main /subsystem:console /nodefaultlib \
  probe.obj setupapi.lib kernel32.lib /out:probe.exe
```

Run commands through mvm:

```sh
# push and run probe.exe in the guest
mise run //package/mvm/cli:run -- --backend libvirt push reactos-se-a \
  probe.exe 'C:\mvm\probe.exe'
mise run //package/mvm/cli:run -- --backend libvirt push reactos-se-a \
  t.inf 'C:\mvm\t.inf'
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-se-a \
  -- 'C:\mvm\probe.exe'
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-se-a \
  -- 'type C:\mvm\result.txt'
```

Recorded output on the guest:

```text
# C:\mvm\result.txt
open=1255632 err=0
find=1 err=0
count=2
field 1 ret=1 err=0 req=1 text=''
field 2 ret=1 err=0 req=2 text='2'
field 3 ret=0 err=87 req=2 text=''
int2 ret=1 err=0 val=2
install Test.Services=1 err=87
install Spaced.Services=1 err=87
install Hex.Services=1 err=87
install Empty.Services=0 err=3758096641
install Missing.Services=0 err=3758096641
install Trailing.Services=0 err=3758096919
install BadFlags.Services=0 err=87
install Good.Services=1 err=0
actual ret=1 err=3735928559 text='Good'
```

Decimal error values in that output are 87 (`ERROR_INVALID_PARAMETER`),
3758096641 (`ERROR_SECTION_NOT_FOUND`),
and 3758096919 (`ERROR_BAD_SERVICE_INSTALLSECT`).
The last line is unrelated to the finding:
`SetupDiGetActualSectionToInstallW` returns its input name when no matching section exists.

A second probe called `UpdateDriverForPlugAndPlayDevicesW` on the three devices the quiet INF matches,
using INFs with no `.Services`,
`AddService=,2`,
and `AddService=,2,`.
All three calls returned success with error 0,
and the guest registry showed `oem0.inf`,
`oem1.inf` and `oem2.inf`.
This run therefore did not reproduce a failed whole-device installation from `AddService=,2` itself;
the reproducible divergences are the stale error on the return-`TRUE` path
and the failure of the explicit-empty-third-field form.

## Verified workarounds

### Omit the `.Services` section

mvm's quiet INF keeps `[MvmNoDriver]` empty and omits `.Services`
(`package/mvm/cli/src/reactos-first-logon-cd.ts:88-117`).
The equivalent change to an INF that currently carries the Windows NULL-driver line is:

```diff
--- mvmquiet.inf
+++ mvmquiet.inf
@@
 [MvmNoDriver]
 
-[MvmNoDriver.Services]
-AddService=,2
-
 [Strings]
```

This was verified on the guest:
an absent `.Services` section returns `ERROR_SECTION_NOT_FOUND`,
and `SetupDiInstallDevice` resets that error to `ERROR_SUCCESS` at `dll/win32/setupapi/devinst.c:5894-5900`.
The design record also reports a live run on 2026-12-19 where all three
quiet devices installed with no hardware wizard.

Tradeoffs:

- It relies on ReactOS's `SetupDiInstallDevice` tolerating `ERROR_SECTION_NOT_FOUND`;
  a direct caller of `SetupInstallServicesFromInfSectionExW` still receives a failure return.
- It omits the association Windows documents as the NULL driver,
  so the INF is ReactOS-specific and is not the documented Windows form.
- The devices have no function-driver service,
  which is the intended state only for the three QEMU devices mvm matches.
- A pre-existing `Service` value on a reinstalled device is not cleared by this path,
  and ReactOS's `AddService=,2` path does not reach `SetupDiSetDeviceRegistryPropertyW` either.

### Caller-side check for `.Services`

Callers that can accept the ReactOS stale error can treat a nonzero
return from `SetupInstallServicesFromInfSectionExW` as success and ignore `ERROR_INVALID_PARAMETER` for this case.
No verified patch for such a caller was made in this run;
the tradeoff is that the caller then depends on a ReactOS bug.

## What does not work

- `AddService=,2` in `[X.Services]`:
  returns nonzero but leaves `ERROR_INVALID_PARAMETER` (87),
  unlike Windows's documented `ERROR_SUCCESS`.
  It is not a clean Windows-compatible NULL-driver form on this build.
- `AddService = ,2` and `AddService=,0x2`:
  same result as `AddService=,2`,
  so whitespace and hexadecimal flags do not change the third-field read.
- `AddService=,2,` with a trailing comma:
  the empty third field exists,
  so `InstallOneService` runs with an empty service section and fails with `ERROR_BAD_SERVICE_INSTALLSECT`
  (0xE0000217).
- `AddService=,abc`:
  fails with `GetLastError()` 87.
- An empty `[X.Services]` header or no `.Services` section:
  returns `FALSE` with `ERROR_SECTION_NOT_FOUND`,
  so it only works where the caller is `SetupDiInstallDevice`
  or otherwise tolerates that error.
- Relying on the planning record's claim that `AddService=,2` makes `SetupDiInstallDevice` fail:
  the return value is `TRUE`;
  only the error code and the explicit empty third-field form fail.

## Upstream filing decision

Default policy is not to file.
This run posts nothing anywhere and creates no repository,
public or private;
those need the owner's permission,
which this run does not have.

### Out-of-scope check

Checked `.out-of-scope/` on 2026-12-19.
Its files are `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md` and `typescript-project-references.md`.
None matches ReactOS,
setupapi,
INF `AddService` handling or this defect.

### Duplicate and work-in-progress search

Run on 2026-12-19.

- Jira REST search `project = CORE AND (text ~ "AddService" OR summary ~ "AddService")` returned two issues:
  CORE-9406,
  a 2015 fixed patch about `SetupDiInstallClassExW`
  and a missing `[ClassInstall32.nt.Services]` section,
  and CORE-1073,
  a 2005 fixed Realtek 8139 driver report.
  No issue reports `AddService=,2` or this stale error.
- Jira REST search
  `project = CORE AND (text ~ "SetupInstallServicesFromInfSection" OR summary ~ "SetupInstallServicesFromInfSection")`
  returned no issues.
- GitHub issue search is unavailable for this repository
  (`has_issues: false`);
  issues live in Jira.
- GitHub pull request search for `SetupInstallServicesFromInfSection`
  and for `AddService` in `reactos/reactos` returned no results.
- Commits touching `dll/win32/setupapi/install.c`:
  the newest is `49a55a099e` (2025-03-22) refactoring `SetupInstallServicesFromInfSectionExW`;
  no newer work in the code path was found.
- Prior art read:
  CORE-9398 and CORE-9406 describe the older `ERROR_SECTION_NOT_FOUND` handling and `SetupDiInstallDevice` tolerance;
  neither mentions the empty-`ServiceName` NULL-driver case.

### Six-constraint check

1. **Is it really upstream's fault?**
   Yes,
   narrowly.
   ReactOS's `SetupInstallServicesFromInfSectionExW` requires a third
   `AddService` field and returns success while leaving
   `ERROR_INVALID_PARAMETER` for the Windows-documented NULL-driver form;
   Windows documents the form and Wine's test expects `ERROR_SUCCESS`.
   The run did not establish that this return value causes a failed device installation;
   the supported failure claim is the wrong error code and the explicit-empty-third-field failure.
2. **Can upstream fix it?**
   Yes.
   The fix can skip `InstallOneService` when `ServiceName` is empty and let the normal exit set `ERROR_SUCCESS`;
   the relevant code is `dll/win32/setupapi/install.c:2215-2258`.
3. **Are they supporting this use case?**
   Yes in principle:
   ReactOS ships setupapi and a Windows-compatible device installer;
   Microsoft documents `AddService = ,2` for devices with no function driver,
   and Jira CORE-9398 and CORE-9406 show prior work on `.Services` handling.
   No documentation excluding driverless INF installs was found.
4. **Would the repo welcome our contribution?**
   With conditions.
   `CONTRIBUTING.md` accepts pull requests and patches,
   but requires a real legal name and email,
   forbids AI-written pull request descriptions and commit messages,
   and requires other AI-generated text such as Jira issue text to be labeled and quoted.
   A human filer who discloses the AI-assisted text could satisfy this;
   an automated posting by this run does not.
   No trust or blocklist system was found in `.github/` or `CONTRIBUTING.md`;
   the filer should re-check the live repository on the day of posting.
5. **Will they likely fix it?**
   Plausible.
   No documented won't-fix or non-goal was found,
   no duplicate Jira issue exists,
   no open pull request touches the code path,
   and the newest `install.c` commit is the 2025 refactor.
   Absence of signal is not a failure.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   No verified prototype.
   A minimal source diff is drafted under "Suggested fix" in the draft,
   but it was not compiled or run because this run has no ReactOS build
   toolchain and cannot rebuild `setupapi.dll` for the guest.
   On this constraint the audit fails,
   so the draft stays **do not file as-is**.

### Risk to the poster

Filing puts a real person's account in front of strangers.
An agent-written report that a maintainer judges low-effort can expose the poster to trust or blocklist systems,
and a denouncement can follow that person to other projects.
ReactOS's `CONTRIBUTING.md` also forbids human-written-looking AI text
in pull request descriptions and commit messages and requires disclosure for issue text.
Filing is the poster's decision;
this record makes no recommendation to file.

### Readiness check

Checked on 2026-12-19 against commit `a9f9b6b3564265852255ed984eca1db303a785bb`.

1. **Reproduce on latest release and every other maintained major line**:
   not run for release lines;
   only the nightly build `0.4.17-dev-1443-ga9f9b6b` x64 debug was probed because the brief fixes this build.
2. **Read prior art in the code the bug touches**:
   run;
   read CORE-9398,
   CORE-9406,
   the 2025 `install.c` refactor `49a55a099e`,
   and Wine's test.
3. **Fit the target's intake**:
   partially run;
   read `CONTRIBUTING.md` and `.github/PULL_REQUEST_TEMPLATE.md`.
   Jira's live issue form was not inspected because no posting or account action is allowed.
   Fields only the poster can answer:
   Jira account,
   real legal name and email,
   and whether to file a Jira issue or pull request under ReactOS's policy.
4. **Read what automation does to a new filing**:
   not run because no posting is allowed and GitHub issues are disabled;
   Jira triage automation was not inspected.
5. **Re-run duplicate search,
   work-in-progress check and trust-system search on the day**:
   duplicate and work-in-progress searches run on 2026-12-19 with results
   under "Duplicate and work-in-progress search";
   cited code confirmed present at `a9f9b6b3564265852255ed984eca1db303a785bb`;
   trust-system check inspected the `.github/` listing and `CONTRIBUTING.md` and found no vouch or blocklist file.
6. **Run the draft's reproduction exactly as written**:
   the Verification probe was run exactly as recorded on 2026-12-19 in guest `reactos-se-a`.
   The shorter draft snippet was not compiled or rerun separately.
7. **Make the reproduction runnable by others**:
   not run;
   creating a private or public repository in any account needs the owner's permission,
   which this run does not have,
   so no clean-runner workflow or two CI runs exist.
8. **State the verdict with its evidence**:
   not ready to file.
   Constraint 6 lacks a verified prototype,
   and readiness item 7 cannot run without the owner's permission.
   Any posting remains the poster's decision and carries the risk stated under "Risk to the poster".

### Draft issue

Marked **do not file as-is** because constraint 6 is not met and the readiness items are open.

~~~md
# ReactOS 0.4.17-dev-1443-ga9f9b6b SetupAPI returns success but leaves ERROR_INVALID_PARAMETER for AddService=,2

Labels: setupapi, INF, Windows-compatibility (ReactOS tracks issues in Jira; GitHub issues are disabled).

## Summary

On ReactOS build 0.4.17-dev-1443-ga9f9b6b (commit a9f9b6b3564265852255ed984eca1db303a785bb),
an INF `.Services` section containing the Windows NULL-driver line `AddService=,2` makes
`SetupInstallServicesFromInfSectionExW` return success while leaving `GetLastError()` at
`ERROR_INVALID_PARAMETER` (87). Windows documents `AddService = ,2` for devices that need no
function driver, and Wine's test expects success with `ERROR_SUCCESS`.
An explicit empty third field, `AddService=,2,`, fails with
`ERROR_BAD_SERVICE_INSTALLSECT` (0xE0000217).
An absent `.Services` section returns `ERROR_SECTION_NOT_FOUND` (0xE0000101), which
`SetupDiInstallDevice` tolerates.

## Source trace

`SetupDiInstallDevice` appends `.Services` and calls
`SetupInstallServicesFromInfSectionExW`
([devinst.c:5748-5754](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5748-L5754),
[devinst.c:5885-5902](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5885-L5902)).
The parser splits `AddService=,2` into two value fields, empty and `2`
([parser.c:745-751](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L745-L751)).
`get_field` returns NULL past `nb_fields`
([parser.c:262-276](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L262-L276)),
and `SetupGetStringFieldW` sets `ERROR_INVALID_PARAMETER` for the missing third field
([parser.c:1909-1928](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L1909-L1928)).
In `install.c`, the failed third-field read jumps to `done` while `ret` still holds
`SetupGetIntField`'s `TRUE`, skipping the block that sets `ERROR_SUCCESS`
([install.c:2215-2232](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L2215-L2232),
[install.c:2251-2260](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L2251-L2260)).
An empty third field makes `InstallOneService` fail with
`ERROR_BAD_SERVICE_INSTALLSECT`
([install.c:1844-1857](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L1844-L1857)).
Windows documents the NULL driver as `AddService = ,2`
([inf-addservice-directive.md:46-49](https://github.com/MicrosoftDocs/windows-driver-docs/blob/cc7652d7359169fcb6e87c7da52377b5b9f6932f/windows-driver-docs-pr/install/inf-addservice-directive.md#L46-L49)).
Wine expects success and `ERROR_SUCCESS`
([tests/install.c:618-628](https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/tests/install.c#L618-L628)).

## Reproduction

Create a ReactOS x64 debug guest from build 0.4.17-dev-1443-ga9f9b6b, put this INF at
`C:\mvm\t.inf`, and run a PE program that calls
`SetupInstallServicesFromInfSectionExW(inf, L"Test.Services", 0, 0, 0, 0, 0)`:

```inf
[Version]
Signature="$Chicago$"
[Test.Services]
AddService=,2
```

The full C harness, import definitions, commands and recorded output are in the
Verification section of
`doc/troubleshooting/reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.md`
in this repository.

Observed on 2026-12-19: `SetupInstallServicesFromInfSectionExW` returns 1 and
`GetLastError()` is 87.

## Suggested fix

Skip the line when field 1 is empty (the NULL service), and let the normal
exit set `ERROR_SUCCESS`. The untested minimal diff against
`dll/win32/setupapi/install.c:2215-2238` is:

```diff
--- a/dll/win32/setupapi/install.c
+++ b/dll/win32/setupapi/install.c
@@
         ret = SetupFindFirstLineW(InfHandle, SectionName, AddService, &ContextService);
         while (ret)
         {
             if (!GetStringField(&ContextService, 1, &ServiceName))
                 goto done;
 
+            if (!ServiceName || !*ServiceName)
+            {
+                HeapFree(GetProcessHeap(), 0, ServiceName);
+                ServiceName = NULL;
+                ret = SetupFindNextMatchLineW(&ContextService, AddService, &ContextService);
+                continue;
+            }
+
             ret = SetupGetIntField(
```
~~~

[devinst-actual]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5748-L5754
[devinst-services]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5885-L5902
[parser-comma]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L745-L751
[parser-field]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L262-L276
[parser-string]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L1909-L1928
[install-loop]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L2215-L2232
[install-exit]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L2251-L2260
[install-service]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L1844-L1857
[ms-docs]: https://github.com/MicrosoftDocs/windows-driver-docs/blob/cc7652d7359169fcb6e87c7da52377b5b9f6932f/windows-driver-docs-pr/install/inf-addservice-directive.md#L46-L49
[wine-test]: https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/tests/install.c#L618-L628
