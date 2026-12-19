# ReactOS 0.4.17-dev-1443-ga9f9b6b SetupAPI returns success but leaves `ERROR_INVALID_PARAMETER` for `AddService=,2`

Status:
unapproved and non-final.
Written by automated Pi runs on 2026-12-19.
Checked by source reading,
guest probes,
a patched-binary probe,
whole-system guest boot,
winetest runs and clean-runner CI;
no human or second-vendor reviewer has checked it.
The owner's question-tool choice "Prepare the strongest" on 2026-12-19
authorized preparing this report and its public reproduction repository for the owner to post;
On 2026-12-19 the owner answered "I will post it (Recommended)" for this draft in the question tool,
after a summary that quoted its opening text,
its checks before posting and the risk to the poster;
the owner posts it.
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
The TSDoc on `quietDevicesInf` at `package/mvm/cli/src/reactos-first-logon-cd.ts:78-82` now reads:
ReactOS's `SetupDiInstallDevice` accepts an install section with no services section,
and Windows's documented form `AddService=,2` also let these devices install in a probe,
though the services call beneath it returns success with `ERROR_INVALID_PARAMETER` still set.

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
The guest was created on 2026-12-19 through mvm and destroyed through mvm at the end.
The create command was `mise run //package/mvm/cli:run -- --backend libvirt create --image reactos reactos-se-a`.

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

### Patched `setupapi.dll` prototype (2026-12-19)

The minimal fix was built and run in an mvm guest of the same MSVC nightly.
The `reactos` source at commit `a9f9b6b3564265852255ed984eca1db303a785bb`
was copied to a scratch folder and configured with RosBE-Unix 2.2.1 (amd64),
GCC 8.4.0,
`ARCH=amd64`,
`CMAKE_BUILD_TYPE=Debug`,
`ENABLE_CCACHE=0` and Ninja;
only target `setupapi` was built:

```sh
# run in the scratch copy of the source tree
cmake -S reactos -B build -G Ninja \
  -DCMAKE_TOOLCHAIN_FILE:FILEPATH=toolchain-gcc.cmake \
  -DARCH:STRING=amd64 -DCMAKE_BUILD_TYPE=Debug -DENABLE_CCACHE=0
cmake --build build --target setupapi -- -j 8
```

The applied patch is one hunk in `dll/win32/setupapi/install.c`,
also saved as [the patch file](reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.patch).
`git apply --check` accepted it against source commit `a9f9b6b` on 2026-12-19:

```diff
@@ -2229,7 +2229,16 @@ SetupInstallServicesFromInfSectionExW(
             }
 
             if (!GetStringField(&ContextService, 3, &ServiceSection))
+            {
+                if (ServiceName && !*ServiceName)
+                {
+                    HeapFree(GetProcessHeap(), 0, ServiceName);
+                    ServiceName = NULL;
+                    ret = SetupFindNextMatchLineW(&ContextService, AddService, &ContextService);
+                    continue;
+                }
                 goto done;
+            }
 
             ret = InstallOneService(list, InfHandle, ServiceSection, ServiceName, (ServiceFlags & ~SPSVCINST_ASSOCSERVICE) | Flags);
             if (!ret)
```

Patched binary SHA-256:
`d5c91c7c96106eefdf118f390f93d5740a7e986c0aae1dc9fdbe484bca1eaf39`.
Unpatched GCC binary built from the same tree and options SHA-256:
`ac3b5da81ccba0823cb19057f1ce7a5eb9a55b769bd53e21fae6245905b04abe`.

The patch skips only an empty `ServiceName` whose third field is missing.
Reading the flags field and finding field 3 missing happen before the skip:
`BadFlags.Services` (`AddService=,abc`) changes from `0 err=87` to `1 err=0`,
while `Trailing.Services` (`AddService=,2,`) stays a failure.
Windows documents the flags field as a hexadecimal value
([inf-addservice-directive.md:35-36](https://github.com/MicrosoftDocs/windows-driver-docs/blob/6ca3c26f6649bd8af641457580d7f8c1baa79c54/windows-driver-docs-pr/install/inf-addservice-directive.md#L35-L36))
and does not state that an invalid value is rejected;
Wine's current implementation ignores the flags parse failure,
continues past a missing third field,
and then sets `ERROR_SUCCESS`
([install.c:1510-1514](https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/install.c#L1510-L1514),
[install.c:1530](https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/install.c#L1530)),
so `BadFlags.Services` as success with error 0 matches Wine.
For `AddService=,2,`,
the empty third field exists,
so `add_service` runs with an empty section and its mandatory field reads fail with `ERROR_BAD_SERVICE_INSTALLSECT`
([install.c:1343-1365](https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/install.c#L1343-L1365));
Windows's syntax requires a third field `service-install-section`
whose entries must include `ServiceType`,
`StartType`,
`ErrorControl` and `ServiceBinary`
([inf-addservice-directive.md:24-28](https://github.com/MicrosoftDocs/windows-driver-docs/blob/6ca3c26f6649bd8af641457580d7f8c1baa79c54/windows-driver-docs-pr/install/inf-addservice-directive.md#L24-L28),
[inf-addservice-directive.md:91-92](https://github.com/MicrosoftDocs/windows-driver-docs/blob/6ca3c26f6649bd8af641457580d7f8c1baa79c54/windows-driver-docs-pr/install/inf-addservice-directive.md#L91-L92),
[inf-addservice-directive.md:136](https://github.com/MicrosoftDocs/windows-driver-docs/blob/6ca3c26f6649bd8af641457580d7f8c1baa79c54/windows-driver-docs-pr/install/inf-addservice-directive.md#L136)).
The previous draft skipped before reading flags and field 3 and made `Trailing.Services` pass;
the revised patch keeps it failing.

ReactOS registers `setupapi` in `KnownDlls`
([`boot/bootdata/hivesys.inf:1892`](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/boot/bootdata/hivesys.inf#L1892)),
so a copy placed beside a probe that statically imports `setupapi.dll` still loaded `C:\ReactOS\system32\setupapi.dll`
(confirmed by `GetModuleFileNameW` in the probe).
A second probe variant,
`probe_load.exe`,
therefore loaded the copy beside it
explicitly with `LoadLibraryW(L"C:\\mvm\\setupapi.dll")` and called the same exports through that handle;
it reported `setupapi=C:\mvm\setupapi.dll` in every run below.
The system copy in `C:\ReactOS\system32` was left untouched for those runs.

Output before the patch,
record probe against the system MSVC DLL:

```text
setupapi=C:\ReactOS\system32\setupapi.dll
install Test.Services=1 err=87
install Spaced.Services=1 err=87
install Hex.Services=1 err=87
install Empty.Services=0 err=3758096641
install Missing.Services=0 err=3758096641
install Trailing.Services=0 err=3758096919
install BadFlags.Services=0 err=87
install Good.Services=1 err=0
```

Output before the patch,
dynamic probe against the unpatched GCC DLL:

```text
setupapi=C:\mvm\setupapi.dll
install Test.Services=1 err=87
install Spaced.Services=1 err=87
install Hex.Services=1 err=87
install Empty.Services=0 err=3758096641
install Missing.Services=0 err=3758096641
install Trailing.Services=0 err=3758096919
install BadFlags.Services=0 err=87
install Good.Services=1 err=0
```

Output after the patch,
dynamic probe against the patched GCC DLL:

```text
setupapi=C:\mvm\setupapi.dll
install Test.Services=1 err=0
install Spaced.Services=1 err=0
install Hex.Services=1 err=0
install Empty.Services=0 err=3758096641
install Missing.Services=0 err=3758096641
install Trailing.Services=0 err=3758096919
install BadFlags.Services=1 err=0
install Good.Services=1 err=0
```

For the whole-system check,
guest `reactos-setupapi-report-2-a` renamed `C:\ReactOS\system32\setupapi.dll` to `setupapi.dll.orig`,
copied the patched DLL to `C:\ReactOS\system32\setupapi.dll`,
and was restarted with `shutdown /r /f /t 5`.
The guest stopped at a `STOP: 0x0000007E` screen naming `vioser.sys`,
the documented ReactOS restart crash in
[`doc/troubleshooting/virtio-win-xp-vioser-crashes-reactos-at-shutdown-and-after.md`](virtio-win-xp-vioser-crashes-reactos-at-shutdown-and-after.md).
That disk was then used as a template for guest `reactos-setupapi-report-2-b` created through mvm;
mvm's guest agent answered,
the guest showed the 2,981,827-byte `setupapi.dll` with `setupapi.dll.orig` beside it,
and the static record probe reported:

```text
setupapi=C:\ReactOS\system32\setupapi.dll
install Test.Services=1 err=0
install Spaced.Services=1 err=0
install Hex.Services=1 err=0
install Empty.Services=0 err=3758096641
install Missing.Services=0 err=3758096641
install Trailing.Services=0 err=3758096919
install BadFlags.Services=1 err=0
install Good.Services=1 err=0
```

`setupapi_winetest.exe` was built with `ENABLE_ROSTESTS=ON` from the same tree.
Its `install` test ran in an original guest and in the guest with the patched system copy:
both printed `install: 89 tests executed (0 marked as todo, 13 failures), 0 skipped`
with the same failures at `install.c` lines 166,
200,
204,
472,
474,
476,
575,
612,
613,
682,
685 and 693.
ReactOS's copy of the test has no `AddService=,2` check:
`test_install_svc_from` ends at
[`modules/rostests/winetests/setupapi/install.c:357`](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/modules/rostests/winetests/setupapi/install.c#L357)
with `/* TODO: Test the Flags */`,
while Wine's current test adds the check at
[`tests/install.c:618-630`](https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/tests/install.c#L618-L630).
ReactOS's published Testman result for `setupapi:install` on revision `a9f9b6b`
(`Build MSVC_x64 on Test KVM_x64`,
2026-12-12) reports the same 89 tests and 13 failures,
none at the missing check,
in [detail.php?id=94637324](https://reactos.org/testman/detail.php?id=94637324&prev=0).

A second probe called `UpdateDriverForPlugAndPlayDevicesW` on the three devices the quiet INF matches,
using INFs with no `.Services`,
`AddService=,2`,
and `AddService=,2,`.
All three calls returned success with error 0,
and the guest registry showed `oem0.inf`,
`oem1.inf` and `oem2.inf`.
No whole-device installation failure is known.
The verified impact is API contract divergence:
Windows documents the NULL-driver form and Wine's test expects success with `ERROR_SUCCESS`,
while ReactOS leaves `ERROR_INVALID_PARAMETER` set and fails the explicit-empty-third-field form.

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

Prepared for the owner to post on 2026-12-19 after the owner's question-tool choice "Prepare the strongest".
This run posts nothing to Jira,
GitHub issues or anywhere else.
The owner's choice authorizes the public reproduction repository and making it public
after its checks;
the owner still posts the report.

### Out-of-scope check

Checked `.out-of-scope/` on 2026-12-19.
None of its files matches ReactOS,
SetupAPI,
INF `AddService` handling or this defect.

### Duplicate and work-in-progress search

Run on 2026-12-19:

- Jira REST search `project = CORE AND (text ~ "AddService" OR summary ~ "AddService")`
  returned CORE-9406 and CORE-1073,
  neither about `AddService=,2` or this stale error.
- Jira REST search
  `project = CORE AND (text ~ "SetupInstallServicesFromInfSection" OR summary ~ "SetupInstallServicesFromInfSection")`
  returned no issues.
- Jira REST search `project = CORE AND (text ~ "AddService=,2" OR text ~ "ERROR_BAD_SERVICE_INSTALLSECT")`
  returned only CORE-9406.
- GitHub PR search for `SetupInstallServicesFromInfSection` and for `AddService`,
  open and closed,
  returned no results.
- Commits touching `dll/win32/setupapi/install.c`:
  newest is `49a55a099e` (2025-03-22),
  refactoring `SetupInstallServicesFromInfSectionExW`;
  no newer work in the path.
- Prior art read:
  CORE-9398,
  CORE-9406,
  the 2025 refactor,
  Wine's current implementation and test,
  and ReactOS's copy of the test.
  None reports this stale error or the explicit-empty-third-field failure.

### Public reproduction repository

- Link: <https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction>
- Created private on 2026-12-19 (GitHub created timestamp `2026-12-19T06:48:01Z`).
- Latest commit `c0e7625ee9f39bd58e1a25d3d3c83ca5c1b5c6aa`,
  author `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`.
  Every changed file,
  commit message and author was read before each push;
  every commit uses the account's noreply address.
  The repository holds no code from this repository,
  no local path,
  no token and no account name beyond the poster's.
- The x64 nightly workflow boots QEMU with `-machine pc,accel=tcg` and `-cpu Nehalem`,
  with a 900-second QEMU timeout,
  a 45-iteration wait loop and a 40-minute job timeout,
  and no `/dev/kvm` setup,
  because KVM on nested AMD GitHub runners can stop this debug nightly in
  `IoCreateFile`'s `PAGED_CODE` assertion before the desktop,
  as recorded in
  [the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md).
  Both workflows log `lscpu` and the loaded KVM module,
  and the 0.4.16 i386 release workflow stays on KVM
  because that stop is a debug build's assertion and no release run has hit it.
- Two nightly runs on commit `c0e7625ee9f39bd58e1a25d3d3c83ca5c1b5c6aa` failed on the assertion step,
  not setup:
  [run 50496237181](https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction/actions/runs/50496237181)
  and
  [run 50496265573](https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction/actions/runs/50496265573).
  They ran on `AMD EPYC 9V74` and `AMD EPYC 9V45` runners with `kvm_amd` loaded,
  every setup and control step succeeded,
  both printed `setupapi=C:\ReactOS\system32\setupapi.dll` and `install Test.Services=1 err=87`,
  and both failed the step `Assert SetupInstallServicesFromInfSectionExW leaves ERROR_SUCCESS for AddService=,2`.
- The release 0.4.16 workflow was added in commit `40f81b97c8b3ecf1e5fda6c05fb8c3dfa09f1673`,
  with i386 import names fixed in `ab48616acb6c632a189a4540dc2f6e986d38ce32`.
  Release run
  [50463793555](https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction/actions/runs/50463793555)
  booted 0.4.16 i386,
  printed `setupapi=C:\ReactOS\system32\setupapi.dll` and `install Test.Services=1 err=87`,
  and failed the same assertion step.
- Made public on 2026-12-19 after the first two red runs,
  the file,
  commit and author read.

### Six-constraint check

1. **Is it really upstream's fault?**
   Yes,
   narrowly:
   ReactOS reads field 3 unconditionally for `AddService=,2`,
   returns `TRUE` with `ERROR_INVALID_PARAMETER` left set,
   and fails the explicit-empty-third-field form;
   Windows documents the form and Wine expects `ERROR_SUCCESS`.
   No whole-device installation failure is known.
2. **Can upstream fix it?**
   Yes:
   skip `InstallOneService` for an empty service name only when field 3 is missing,
   and let the normal exit set `ERROR_SUCCESS`.
   The rebuilt prototype and patch file below prove it.
3. **Are they supporting this use case?**
   Yes in principle:
   ReactOS ships SetupAPI and a Windows-compatible device installer,
   Microsoft documents `AddService = ,2`,
   and CORE-9398 and CORE-9406 show prior work on `.Services` handling.
4. **Would the repo welcome our contribution?**
   With conditions,
   and ReactOS owns this code.
   `media/doc/WINESYNC.txt:224` lists `dll/win32/setupapi` as forked at Wine-20050524,
   and lines 422-425 list only `dialog.c`,
   `query.c` and `setupcab.c` as synced;
   `install.c` is not listed,
   and Wine's 20050524 `install.c` has no `SetupInstallServicesFromInfSection` code,
   so the services code is ReactOS's own
   and a patch belongs to ReactOS,
   not Wine.
   `CONTRIBUTING.md:20` sends patches to Wine only for Wine-derived code.
   `CONTRIBUTING.md:66-68` requires a real legal name and email on commits that change code;
   `CONTRIBUTING.md:84` forbids AI-written PR descriptions and commit messages;
   `CONTRIBUTING.md:85` requires other AI-generated text to be labelled in a quote block or `<details>`,
   with the message understandable without it.
   A human poster who writes their own message and disclosure satisfies this.
   No trust or blocklist system was found in `.github/` or `CONTRIBUTING.md`;
   the filer should re-check on the day of posting.
   The live Jira create-issue form is behind login,
   so its required fields were not inspected;
   ReactOS's public File Bugs page asks for step-by-step reproduction,
   VM configuration,
   tested version,
   application version if any,
   screenshot for graphical bugs,
   and debug log for crashes.
5. **Will they likely fix it?**
   Plausible:
   no documented won't-fix or non-goal,
   no duplicate issue,
   no open PR in the path,
   and the newest `install.c` commit is the 2025 refactor.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Yes.
   The single-hunk patch,
   saved as [the patch file](reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.patch),
   was compiled with the ReactOS GCC amd64 toolchain,
   passed `git apply --check` against `a9f9b6b`,
   and ran in an mvm guest of the tested nightly and as the system copy;
   the dynamic probe loaded it explicitly with `LoadLibraryW`.
   It changed `install Test.Services` from `1 err=87` to `1 err=0`,
   kept `Trailing.Services` failing,
   and matches Wine on `BadFlags.Services`.
   All six constraints hold.

### Risk to the poster

Filing puts a real person's account in front of strangers.
An agent-written report that a maintainer judges low-effort can expose the poster to trust or blocklist systems,
and a denouncement can follow that person to other projects.
A reproduction repository,
source trace and compiled prototype lower that risk
and do not remove it.
ReactOS's `CONTRIBUTING.md` also forbids AI-written PR descriptions and commit
messages and requires disclosure for Jira issue text.
Filing is the poster's decision;
the prepared report is recommended for posting with this risk next to it.

### Readiness check

Checked on 2026-12-19 against commit `a9f9b6b3564265852255ed984eca1db303a785bb` and the public reproduction repository.

1. **Reproduce on latest release and every other maintained major line**:
   read the release list,
   latest `0.4.16-release` (2026-08-29),
   then `0.4.15-release` and older;
   only the 0.4 line is maintained.
   Ran 0.4.16 i386 in CI:
   run 50463793555 failed the assertion with `install Test.Services=1 err=87`;
   nightly 0.4.17 x64 runs failed the same way.
2. **Read prior art in the code the bug touches**:
   run;
   CORE-9398,
   CORE-9406,
   `49a55a099e`,
   Wine's current implementation and test,
   ReactOS's test copy,
   and 0.4.16 source were read.
3. **Fit the target's intake**:
   run as far as login-free access allows;
   read `CONTRIBUTING.md` lines 20,
   66-68 and 84-86,
   `.github/PULL_REQUEST_TEMPLATE.md`,
   File Bugs wiki and Jira project metadata;
   the live create-issue form requires login and was not inspected.
   No PR description or commit message was written;
   the owner writes both.
   Fields only the poster can answer:
   Jira account,
   real legal name and email,
   and whether to post as Jira issue or also as a pull request.
4. **Read what automation does to a new filing**:
   GitHub `.github/workflows/labeler.yml` labels PRs by path and `stale.yml` closes stale PRs;
   Jira triage automation was not inspected without login.
5. **Re-run duplicate search,
   work-in-progress check and trust-system search**:
   run on 2026-12-19;
   queries and results are under "Duplicate and work-in-progress search",
   the cited code is present at the tested commit,
   and no trust or blocklist file was found.
6. **Run the draft's reproduction exactly as written**:
   run;
   nightly workflow failed the assertion step in two runs on commit `c0e7625`,
   runs 50496237181 and 50496265573,
   with all setup and control steps passing,
   and release 0.4.16 workflow failed the assertion step in run 50463793555.
7. **Make the reproduction runnable by others**:
   run;
   public repository updated and public on 2026-12-19,
   pins both archives by SHA-256,
   boots the x64 nightly under QEMU with TCG,
   avoiding the unrelated `IoCreateFile` assertion on nested AMD KVM runners
   ([the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md)),
   boots the 0.4.16 i386 release under KVM and verifies `/dev/kvm`,
   logs `lscpu` and the loaded KVM module in every job,
   and has two red nightly runs on the assertion step at commit `c0e7625`
   plus the red release run 50463793555.
8. **State the verdict with its evidence**:
   recommended for the poster to post,
   with the risk above and the owner's own short message and checks completed first.

### Final text to post

Jira fields:
project CORE,
issue type Bug,
component Setup,
affects versions 0.4.16 and 0.4.17;
the owner writes the summary in their own words.
The fence below has a marked placeholder for the owner's short message,
followed by one `{quote}` block,
labelled on its first line,
containing all AI-written text.
The text is Jira wiki markup,
because ReactOS Jira renders that and not Markdown:
CORE-20869 and CORE-15767 use `{code}` and `{{...}}`,
and CORE-10495 shows a single line break rendered as a forced break.
So each paragraph is one line,
code is `{{...}}`,
and blocks are `{noformat}`.
`pandoc` 3.11 converted the Markdown draft (`--from=gfm --to=jira --wrap=none`),
and its Jira reader parsed the result back as one quote holding the code blocks;
Jira's own renderer was not run.
Outside the fence,
the facts the owner's message should carry are:
`SetupInstallServicesFromInfSectionExW` returns success for `AddService=,2` while
leaving `ERROR_INVALID_PARAMETER` (87),
where Windows expects `ERROR_SUCCESS`;
`AddService=,2,` fails with `ERROR_BAD_SERVICE_INSTALLSECT`;
tested builds are 0.4.17-dev-1443-ga9f9b6b x64 debug and release 0.4.16 i386;
the public reproduction repository is <https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction>;
no whole-device installation failure is known;
ReactOS's copy of the Wine test lacks the check and published results do not exercise it;
the suggested patch skips an empty service name only when field 3 is missing,
preserves the trailing-comma failure,
and was compiled and run in a guest.

Checks the owner should make before posting:
read the reproduction repository and confirm the two nightly workflow runs and the release run today;
open every source and documentation link;
read the patch file at
[`reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.patch`](reactos-setupapi-fails-an-inf-whose-addservice-names-no-service.patch)
and optionally run `git apply --check` at `a9f9b6b`;
verify the winetest and whole-system results;
re-check CONTRIBUTING and duplicate searches on the day;
keep the AI-written text inside the `{quote}` block;
switch Jira's editor to its preview to see the text rendered before posting.
The owner writes any PR description and commit message themselves,
without AI drafting,
and uses their real legal name and email on any commit that changes code.

~~~text
\[OWNER-WRITTEN SHORT MESSAGE IN YOUR OWN WORDS: state the tested builds, the AddService=,2 success-with-ERROR_INVALID_PARAMETER result, the AddService=,2, failure, the reproduction repository link, that no whole-device install failure is known, and that the patch is verified. This message must make sense without the block below.\]

{quote}
*AI-generated technical details* (written by an AI assistant; checked by CI runs 50496237181, 50496265573 and 50463793555, mvm guest runs and the compiled prototype; not checked by the poster)

*Summary*

On ReactOS 0.4.17-dev-1443-ga9f9b6b x64 debug (commit a9f9b6b3564265852255ed984eca1db303a785bb) and release 0.4.16 i386, an INF {{.Services}} section containing the Windows NULL-driver line {{AddService=,2}} makes {{SetupInstallServicesFromInfSectionExW}} return success while leaving {{GetLastError()}} at {{ERROR_INVALID_PARAMETER}} (87). Windows documents {{AddService = ,2}} for devices with no function driver, and Wine's setupapi test expects success with {{ERROR_SUCCESS}}. An explicit empty third field, {{AddService=,2,}}, fails with {{ERROR_BAD_SERVICE_INSTALLSECT}} (0xE0000217).

*Impact*

No whole-device installation failure is known. A probe calling {{UpdateDriverForPlugAndPlayDevicesW}} on three matched devices returned success with error 0 for all three forms: no {{.Services}}, {{AddService=,2}}, and {{AddService=,2,}}. ReactOS's copy of Wine's setupapi test does not contain the {{AddService=,2}} check; its published {{setupapi:install}} result on {{a9f9b6b}} has 13 unrelated failures, none at that check. The verified impact is API contract divergence from Windows and Wine.

*Reproduction*

[https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction] pins both archives by SHA-256 and boots the x64 nightly under QEMU with TCG and the 0.4.16 i386 release under KVM on a clean runner. The nightly uses TCG to avoid an unrelated ntoskrnl.exe assertion seen on nested AMD KVM runners. Nightly runs [https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction/actions/runs/50496237181] and [https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction/actions/runs/50496265573] and release 0.4.16 run [https://github.com/Aquaticat/setupapi-addservice-stale-error-reproduction/actions/runs/50463793555] fail the assertion step with {{setupapi=C:\ReactOS\system32\setupapi.dll}} and {{install Test.Services=1 err=87}} where {{install Test.Services=1 err=0}} is expected.

To reproduce manually, put this INF at {{C:\mvm\t.inf}} in an installed guest:

{noformat}
[Version]
Signature="$Chicago$"
[Test.Services]
AddService=,2
{noformat}
Run a PE program that calls {{SetupInstallServicesFromInfSectionExW(inf, L"Test.Services", 0, 0, 0, 0, 0)}} after {{SetLastError(0xdeadbeef)}}. Observed: returns 1, {{GetLastError()}} is 87. Expected: returns nonzero success and {{GetLastError()}} is {{ERROR_SUCCESS}}.

*Source trace*

{{SetupDiInstallDevice}} appends {{.Services}} and calls {{SetupInstallServicesFromInfSectionExW}} ([devinst.c:5748-5754|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5748-L5754], [devinst.c:5885-5902|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5885-L5902]). The parser splits {{AddService=,2}} into two value fields, empty and {{2}} ([parser.c:745-751|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L745-L751]). {{get_field}} returns NULL past {{nb_fields}} ([parser.c:262-276|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L262-L276]), and {{SetupGetStringFieldW}} sets {{ERROR_INVALID_PARAMETER}} for the missing third field ([parser.c:1909-1928|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/parser.c#L1909-L1928]). In {{install.c}}, the failed third-field read jumps to {{done}} while {{ret}} still holds {{SetupGetIntField}}'s {{TRUE}}, skipping the block that sets {{ERROR_SUCCESS}} ([install.c:2215-2232|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L2215-L2232], [install.c:2251-2260|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L2251-L2260]). An empty third field makes {{InstallOneService}} fail with {{ERROR_BAD_SERVICE_INSTALLSECT}} ([install.c:1844-1857|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/install.c#L1844-L1857]). Windows documents the NULL driver and the fields at [inf-addservice-directive.md:24-36|https://github.com/MicrosoftDocs/windows-driver-docs/blob/6ca3c26f6649bd8af641457580d7f8c1baa79c54/windows-driver-docs-pr/install/inf-addservice-directive.md#L24-L36] and [inf-addservice-directive.md:46-50|https://github.com/MicrosoftDocs/windows-driver-docs/blob/6ca3c26f6649bd8af641457580d7f8c1baa79c54/windows-driver-docs-pr/install/inf-addservice-directive.md#L46-L50]; Wine's test expects success and {{ERROR_SUCCESS}} ([tests/install.c:618-630|https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/dlls/setupapi/tests/install.c#L618-L630]). ReactOS's copy of the test ends without that check ([install.c:350-357|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/modules/rostests/winetests/setupapi/install.c#L350-L357]), and published {{setupapi:install}} results report the same unrelated failures ([Testman result|https://reactos.org/testman/detail.php?id=94637324&prev=0]). {{media/doc/WINESYNC.txt:224}} and {{:422-425}} show {{setupapi}} forked at Wine-20050524 with {{install.c}} not synced, so the services code is ReactOS's own.

*Suggested fix*

Skip an empty {{ServiceName}} only when field 3 is missing, after reading flags, and let the normal exit set {{ERROR_SUCCESS}}. The patch was compiled with the ReactOS GCC amd64 tree and tested in an mvm guest, where the dynamic probe loaded it explicitly from {{C:\mvm\setupapi.dll}} with {{LoadLibraryW}}; a static probe using the patched DLL as {{C:\ReactOS\system32\setupapi.dll}} in a newly booted guest also reported {{1 err=0}} for {{Test.Services}}. {{Trailing.Services}} stays a failure, matching Windows's required service-install-section and Wine's {{add_service}} result; {{BadFlags.Services}} returns success with error 0, matching Wine's current implementation that ignores the flags parse failure and sets {{ERROR_SUCCESS}}.

{noformat}
--- a/dll/win32/setupapi/install.c
+++ b/dll/win32/setupapi/install.c
@@ -2229,7 +2229,16 @@ SetupInstallServicesFromInfSectionExW(
             }
 
             if (!GetStringField(&ContextService, 3, &ServiceSection))
+            {
+                if (ServiceName && !*ServiceName)
+                {
+                    HeapFree(GetProcessHeap(), 0, ServiceName);
+                    ServiceName = NULL;
+                    ret = SetupFindNextMatchLineW(&ContextService, AddService, &ContextService);
+                    continue;
+                }
                 goto done;
+            }
 
             ret = InstallOneService(list, InfHandle, ServiceSection, ServiceName, (ServiceFlags & ~SPSVCINST_ASSOCSERVICE) | Flags);
             if (!ret)
{noformat}
*Workaround checks*

Omitting the {{.Services}} section altogether was verified: an absent section returns {{ERROR_SECTION_NOT_FOUND}}, which {{SetupDiInstallDevice}} resets to {{ERROR_SUCCESS}} ([devinst.c:5885-5902|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/dll/win32/setupapi/devinst.c#L5885-L5902]). Its tradeoff is that a direct caller of {{SetupInstallServicesFromInfSectionExW}} still receives a failure return and the INF omits the documented Windows association.
{quote}
~~~
