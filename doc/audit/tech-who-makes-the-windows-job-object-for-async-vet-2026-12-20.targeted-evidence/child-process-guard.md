# Targeted evidence: ChildProcessGuard 1.5.0 (`iyulab/ChildProcessGuard`)

Status:
agent-written targeted source evidence for the Windows job-object vet.
This run read the candidate's source and project files,
its GitHub metadata,
its issue and pull-request history,
its NuGet package metadata and published archive listing.
The clone was read-only:
nothing was built,
installed,
tested or executed.
This record is not approved by the owner and is not final.
It recommends nothing,
scores nothing,
ranks nothing,
and does not edit the vet report.
The governing vet report is
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md),
whose section `Serious alternatives after category screening` names `child-process-guard`.
Every behavioural claim in this file rests on the cited candidate source,
project files,
Microsoft documentation or observed GitHub and NuGet records;
no claim rests on a runtime invocation.

## Candidate identity, access and provenance

- Candidate:
  `ChildProcessGuard`,
  a C# .NET class library in `iyulab/ChildProcessGuard`,
  version `1.5.0` in `Directory.Build.props:4` and `CHANGELOG.md:6-19`,
  default branch `main`.
- Pinned revision:
  commit `b13b5b6c7fabe0b71dee69800061aa7fba7bfaf4`,
  tagged `v1.5.0`,
  committed `2026-10-30T13:46:59+09:00`,
  subject `Release 1.5.0`.
- Repository metadata from `gh api repos/iyulab/ChildProcessGuard` on 2026-12-20:
  created `2025-04-29T11:27:36Z`,
  updated `2026-10-30T04:47:08Z`,
  pushed `2026-10-30T04:49:10Z`,
  default branch `main`,
  license detector `MIT`,
  archived `false`,
  open issues `0`,
  forks `2`,
  stars `8`,
  topics `cross-platform`,
  `csharp`,
  `dotnet`,
  `nuget`,
  `process-management`,
  `windows-job-objects`.
- Clone command and access:
  `gh repo clone iyulab/ChildProcessGuard <run-scratch-folder>/ChildProcessGuard -- --depth 1`,
  run from the repository root on Linux `x86_64` with access date 2026-12-20.
  The clone lives in the run's scratch folder and is not cited as durable evidence;
  every path below is relative to the clone root and reproducible with that command
  at commit `b13b5b6c7fabe0b71dee69800061aa7fba7bfaf4`.
- Repository tree at the pinned commit:
  `README.md`,
  `LICENSE`,
  `CHANGELOG.md`,
  `Directory.Build.props`,
  `global.json`,
  `.github/workflows/dotnet.yml`,
  `src/ChildProcessGuard.sln`,
  `src/ChildProcessGuard/ChildProcessGuard.csproj`,
  the library source files under `src/ChildProcessGuard/`,
  and the test projects under `tests/ChildProcessGuard.Tests`,
  `tests/ChildProcessGuard.AotSmoke` and `tests/ChildProcessGuard.OwnerHarness`.
- Published package from NuGet on 2026-12-20:
  `https://api.nuget.org/v3-flatcontainer/childprocessguard/index.json` lists `1.5.0` as the latest version.
  `https://api.nuget.org/v3/registration5-gz-semver2/childprocessguard/1.5.0.json`
  records `1.5.0` published `2026-10-30T04:49:09.123+00:00`.
  The downloaded `childprocessguard.1.5.0.nupkg` has SHA-256
  `1f6b506ef0a729d07e3ffa8202de41552c10b5bd8ef8acf9710a9118e901b8f1`
  and SHA-512
  `67bb4385f318ef3b9e2b8ce0b9f8fbd082c0f2677c95643eb67decf98271a58ebfbd2d44650eda4f2804d5763e8cd97b2c49bda0a1d9c319fad0e32ce3b3d6cc`
  by `sha256sum` and `sha512sum`.
  Its nuspec records
  `<repository type="git" url="https://github.com/iyulab/ChildProcessGuard" commit="b13b5b6c7fabe0b71dee69800061aa7fba7bfaf4" />`,
  so the published archive maps to the pinned source commit.
  `unzip -l` lists `lib/netstandard2.0/ChildProcessGuard.dll`,
  `lib/netstandard2.1/ChildProcessGuard.dll`,
  `lib/net10.0/ChildProcessGuard.dll`,
  `LICENSE`,
  `README.md` and a `.signature.p7s` signature file.
- Same-author packages and surfaces:
  `Directory.Build.props:9-10` names authors `iyulab` and company `Iyulab Corporation`.
  The vet report's candidate ledger also names `iyulab/tauri-kit` (`tauri-kit-sidecar`),
  by the same organization.
  `ChildProcessGuard.csproj` declares no dependency on `tauri-kit` or any other `iyulab` package;
  its only package dependency is Microsoft's `Microsoft.Bcl.AsyncInterfaces`.
- Commit history from `gh api 'repos/iyulab/ChildProcessGuard/commits?per_page=100'`:
  the newest commit is `b13b5b6c7fab` `Release 1.5.0` dated 2026-10-30T04:46:59Z,
  preceded by `6c26e6a096d2` `Tests: judge the remaining started processes by handle as well`,
  `ea53507e1fd3` `Tests: judge started processes by handle, not by process ID`,
  and `cc929bbf7c0d` `Report a failed Job Object assignment through ProcessError`.
  Earlier commits in the sample are from 2026-09-14,
  2026-03-23,
  2026-01-13 and 2025.

## Licence and dependency surface

### Licence

- `LICENSE:1-21` is the MIT License,
  `LICENSE:3` is `Copyright (c) 2025 iyulab`,
  and `LICENSE:5-21` is the standard MIT permission and warranty text.
- `Directory.Build.props:13` sets `<PackageLicenseExpression>MIT</PackageLicenseExpression>`.
- The NuGet nuspec at `https://api.nuget.org/v3-flatcontainer/childprocessguard/1.5.0/childprocessguard.nuspec`
  declares `<license type="expression">MIT</license>`.
- `gh api repos/iyulab/ChildProcessGuard` reports SPDX `MIT`.
- MIT is a permissive licence compatible with the repository's `LGPL-3.0-or-later` requirement in hard constraint H4.
- No other licence file or third-party notice exists in the repository tree.

### Manifest and dependency surface

- `src/ChildProcessGuard/ChildProcessGuard.csproj:1-31` is the library manifest:
  `Microsoft.NET.Sdk` at line 1,
  `TargetFrameworks` at line 4,
  `AllowUnsafeBlocks` at line 8,
  `ImplicitUsings` at line 9,
  `Nullable` at line 10,
  `IsAotCompatible` for `net10.0` at lines 13-15,
  `InternalsVisibleTo` at line 24,
  and one conditional `PackageReference` at line 28:
  `Microsoft.Bcl.AsyncInterfaces` version `8.0.0` for `netstandard2.0`.
- The library project declares no other `PackageReference`,
  no `ProjectReference`,
  no build target,
  no lifecycle or install script,
  no generated source,
  no native binary and no downloaded artifact.
- `Directory.Build.props:23-26` sets `LangVersion` latest,
  `ImplicitUsings` enable,
  `Nullable` enable,
  and `TreatWarningsAsErrors` false.
  `src/ChildProcessGuard/.editorconfig:1-6` sets `root = false`
  and raises `CA2007` to error for library code.
  `global.json:1-5` selects `Microsoft.Testing.Platform` as the test runner.
- Source imports are BCL namespaces only:
  `System.Collections.Concurrent`,
  `System.ComponentModel`,
  `System.Diagnostics`,
  `System.Runtime.InteropServices` and `System.Collections.ObjectModel`.
  No network,
  HTTP,
  credential,
  environment-secret,
  serialization or dynamic-code library is used.
- Native boundaries in `src/ChildProcessGuard/NativeMethods.cs:11-162`:
  P/Invoke declarations for `kernel32.dll` job and process APIs at lines 11-27,
  131-160;
  `libc` `kill` at lines 30-33;
  and macOS `libproc` calls at lines 107-110.
  The job APIs declared are `CreateJobObject`,
  `AssignProcessToJobObject`,
  `SetInformationJobObject`,
  `CloseHandle`,
  `TerminateJobObject` and `QueryInformationJobObject`.
  `TerminateJobObject` and `QueryInformationJobObject` are declared but never called in the source;
  `rg -n 'TerminateJobObject|QueryInformationJobObject' src/ChildProcessGuard` matches only `NativeMethods.cs:24,27`.
  On Windows,
  termination by the library uses `TerminateProcess` through a ToolHelp32 snapshot
  (`CompatibilityExtensions.cs:147-181,248-267`) and job handle closure for kill-on-close.
- No `unsafe` keyword appears in the library source under `src/ChildProcessGuard`;
  the project enables `AllowUnsafeBlocks` but the native boundary is `DllImport` and `Marshal`.
- Transitive dependency tree from NuGet nuspecs on 2026-12-20:
  `netstandard2.0` needs `Microsoft.Bcl.AsyncInterfaces` `8.0.0` (MIT,
  Microsoft),
  which needs `System.Threading.Tasks.Extensions` `4.5.4` (Microsoft;
  licence URL `https://github.com/dotnet/corefx/blob/master/LICENSE.TXT`,
  which is the MIT License),
  which needs `System.Runtime.CompilerServices.Unsafe` `4.5.3` (Microsoft;
  the same MIT licence URL) with no further `netstandard2.0` dependency.
  The `netstandard2.1` and `net10.0` dependency groups are empty.
- Same-author packages:
  no dependency is authored by `iyulab` or `Iyulab Corporation`.

## .NET target and PowerShell 7.7 (.NET 11) loadability

- `src/ChildProcessGuard/ChildProcessGuard.csproj:1,4` declares an SDK-style library project with
  `<TargetFrameworks>netstandard2.0;netstandard2.1;net10.0</TargetFrameworks>`,
  and no `OutputType` override,
  so the SDK defaults to a class library.
- `src/ChildProcessGuard/ChildProcessGuard.csproj:13-15` sets
  `<IsAotCompatible>true</IsAotCompatible>` only for the `net10.0` target.
- `README.md:23-33` states requirements `.NET Standard 2.0+ / .NET Framework 4.6.1+ / .NET Core 2.0+ / .NET 5+`
  and lists `netstandard2.0`,
  `netstandard2.1` and `net10.0` as supported targets.
- The published NuGet archive contains all three library assets:
  `lib/netstandard2.0/ChildProcessGuard.dll`,
  `lib/netstandard2.1/ChildProcessGuard.dll` and `lib/net10.0/ChildProcessGuard.dll`.
  Its nuspec dependency groups match the manifest:
  `net10.0` none,
  `.NETStandard2.1` none,
  and `.NETStandard2.0` one dependency on `Microsoft.Bcl.AsyncInterfaces` `8.0.0`.
- Microsoft Learn,
  `.NET Standard`,
  accessed 2026-12-20 at
  <https://learn.microsoft.com/en-us/dotnet/standard/net-standard?tabs=net-standard-2-1>,
  says in the `.NET Standard versions` section that `.NET and .NET Core`
  supports .NET Standard 2.1 in versions `3.0, 3.1, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0`.
  Its opening text says:
  `.NET 5 and all later versions will continue to support .NET Standard 2.1 and earlier.`
  Its `.NET 5+ and .NET Standard` section says:
  `.NET 10 and .NET 11 implement .NET Standard 2.1 and earlier.`
- Microsoft Learn,
  `Target frameworks in SDK-style projects`,
  accessed 2026-12-20 at
  <https://learn.microsoft.com/en-us/dotnet/standard/frameworks>,
  lists `.NET 11` with TFM `net11.0` as implementing .NET Standard version `2.1`,
  and its compatibility table lists `net11.0` as a subsequent version of `net10.0`.
- The vet report records the PowerShell prototype running `pwsh` 7.7.1 with .NET 11.0.1
  on Windows x64 in its section `Context and hard constraints`.
- Therefore project files and Microsoft support documentation make all three assets
  loadable by PowerShell 7.7 on .NET 11:
  the `netstandard2.0` and `netstandard2.1` assets implement the standard .NET 11 supports,
  and the `net10.0` asset is compatible with the subsequent `net11.0` framework.
  The `netstandard2.1` asset has no package dependency;
  the `netstandard2.0` asset needs `Microsoft.Bcl.AsyncInterfaces` `8.0.0`
  and its two transitive packages,
  while the `net10.0` asset has none.
- Loadability is confirmed from project files and Microsoft documentation,
  not from a runtime load:
  this run started no Windows guest and ran no PowerShell 7.7 process.
  An actual assembly load and call in PowerShell 7.7 on Windows x64 remains for finalist validation.

## Production source: job object creation, kill-on-close and assignment

### Job creation and kill-on-close

`ProcessGuardian.cs:748-800` creates and configures the Windows job object.
The constructor calls it once at `ProcessGuardian.cs:87-90`.

```csharp
// ChildProcessGuard@b13b5b6c7fab:src/ChildProcessGuard/ProcessGuardian.cs:748-798
private void InitializeWindowsJobObject()
{
    if (!_isWindows)
        return;

    try
    {
        _jobHandle = NativeMethods.CreateJobObject(IntPtr.Zero, null);

        if (_jobHandle == IntPtr.Zero)
        {
            var error = Marshal.GetLastWin32Error();
            LogMessage($"Failed to create job object (Error: {error}). Using manual process tracking.", LogLevel.Warning);
            return;
        }

        if (_options.ChildrenOutliveOwner)
        {
            // No limit flags: the job still tracks its processes, but closing it does not end them.
            LogMessage("Windows Job Object initialized without kill-on-close", LogLevel.Debug);
            return;
        }

        var info = new NativeMethods.JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        {
            BasicLimitInformation = new NativeMethods.JOBOBJECT_BASIC_LIMIT_INFORMATION
            {
                LimitFlags = NativeMethods.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            }
        };

        int infoSize = Marshal.SizeOf<NativeMethods.JOBOBJECT_EXTENDED_LIMIT_INFORMATION>();
        IntPtr extendedInfoPtr = Marshal.AllocHGlobal(infoSize);

        try
        {
            Marshal.StructureToPtr(info, extendedInfoPtr, false);
            if (!NativeMethods.SetInformationJobObject(_jobHandle,
                NativeMethods.JobObjectInfoType.ExtendedLimitInformation,
                extendedInfoPtr, (uint)infoSize))
            {
                var error = Marshal.GetLastWin32Error();
                LogMessage($"Failed to set job object information (Error: {error}). Using manual process tracking.", LogLevel.Warning);
                NativeMethods.CloseHandle(_jobHandle);
                _jobHandle = IntPtr.Zero;
                return;
            }
```

- `_jobHandle` is an `IntPtr` field on `ProcessGuardian` at `ProcessGuardian.cs:19`.
- The constructor calls `InitializeWindowsJobObject()` only when the OS is Windows
  (`ProcessGuardian.cs:87-90`),
  so one `ProcessGuardian` owns one Windows job object.
- `InitializeWindowsJobObject` calls `NativeMethods.CreateJobObject(IntPtr.Zero, null)` at `ProcessGuardian.cs:755`,
  with null job attributes and a null name.
  The P/Invoke declaration is at `NativeMethods.cs:11-12`.
- When `ChildrenOutliveOwner` is false,
  the default (`ProcessGuardianOptions.cs:106` sets `ChildrenOutliveOwner` default `false`),
  it sets `LimitFlags = NativeMethods.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` at `ProcessGuardian.cs:773-776`
  and calls `SetInformationJobObject` with `ExtendedLimitInformation` at `ProcessGuardian.cs:785-788`.
  The `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` constant is `0x2000` at `NativeMethods.cs:98`.
  No breakaway limit flag is set in this object initializer;
  the breakaway constants are declared at `NativeMethods.cs:99-100` but unused.
- If `ChildrenOutliveOwner` is true,
  `ProcessGuardian.cs:764-768` returns before setting the limit,
  so the job is created without kill-on-close.
  The vet report's hook integration must keep this option false.
- `ProcessGuardian.DisposeUnmanagedResources` at `ProcessGuardian.cs:531-548`
  closes `_jobHandle` with `NativeMethods.CloseHandle(_jobHandle)` at line 537
  and clears the field at line 545.
  `Dispose` and `DisposeAsync` call `DisposeUnmanagedResources` after unregistering handlers
  and terminating or releasing managed children (`ProcessGuardian.cs:435-515`).
- The object is also registered with `AppDomain.CurrentDomain.ProcessExit`
  and `Console.CancelKeyPress` in the constructor at `ProcessGuardian.cs:77-78`;
  those handlers call `Dispose()` at `ProcessGuardian.cs:928-949`.
  The finalizer calls `Dispose(false)` at `ProcessGuardian.cs:551-556`,
  which reaches `DisposeUnmanagedResources` and closes the handle if not already closed.
- `ProcessGuardian.cs:634-725` is the graceful then forced termination path.
  On Windows,
  `RequestTermination` calls `Process.CloseMainWindow()`
  (`CompatibilityExtensions.cs:132-139`);
  if no close request is delivered or the wait times out,
  `process.KillProcessTree(entireProcessTree: true)` runs.
  `KillProcessTreeWindows` at `CompatibilityExtensions.cs:147-164` enumerates descendants
  from one ToolHelp32 snapshot and calls `TerminateProcess` on the root and descendants.
  `TerminateJobObject` is declared at `NativeMethods.cs:23-24` but is not called by the library.

### Assignment and containment scope

`ProcessGuardian.cs:560-601` assigns a process to the job,
and only processes started by `ProcessGuardian` reach this method.

```csharp
// ChildProcessGuard@b13b5b6c7fab:src/ChildProcessGuard/ProcessGuardian.cs:560-601
internal void SetupPlatformSpecificProcessManagement(ManagedProcessInfo processInfo)
{
    if (_isWindows)
    {
        // ...
        Exception? failure = null;

        if (_jobHandle == IntPtr.Zero)
        {
            failure = new InvalidOperationException(
                "The job object could not be created when the guardian was constructed, so the process is not covered by the kernel guarantee that ends it with its owner.");
        }
        else
        {
            try
            {
                if (NativeMethods.AssignProcessToJobObject(_jobHandle, processInfo.Process.Handle))
                {
                    processInfo.IsJobAssigned = true;
                    OnProcessLifecycleEvent(processInfo, ProcessLifecycleEventType.JobObjectAssigned);
                    LogMessage($"Process {processInfo.Id} assigned to job object", LogLevel.Debug);
                }
                else
                {
                    var error = Marshal.GetLastWin32Error();
                    LogMessage($"Failed to assign process {processInfo.Id} to job object (Error: {error}). Using manual tracking for this process.", LogLevel.Warning);
                    failure = new Win32Exception(error, $"The process could not be assigned to the job object (error {error}), so it is not covered by the kernel guarantee that ends it with its owner.");
                }
            }
            catch (Exception ex)
            {
                LogMessage($"Job Object assignment failed for process {processInfo.Id}: {ex.Message}. Using manual tracking.", LogLevel.Warning);
                failure = ex;
            }
        }

        if (failure != null)
        {
            OnProcessError("AssignProcessToJobObject", failure, processInfo.Id);
        }
    }
    else if (_isUnix)
    {
        LogMessage($"Using manual process tree tracking for Unix process {processInfo.Id}", LogLevel.Debug);
    }
}
```

- `SetupPlatformSpecificProcessManagement` is `internal` and is called at `ProcessGuardian.cs:209`
  from `StartProcessWithStartInfo`.
- `StartProcessWithStartInfo` at `ProcessGuardian.cs:165-219` is the only path that creates
  and tracks children:
  it constructs `new Process { StartInfo = startInfo }` at line 189,
  calls `process.Start()` at line 190,
  creates `ManagedProcessInfo` at lines 192-198,
  tracks it at line 203,
  and calls `SetupPlatformSpecificProcessManagement` at line 209.
- `StartProcess` at `ProcessGuardian.cs:109-139` and `StartProcessAsync` at lines 151-156
  both delegate to `StartProcessWithStartInfo`.
  The public extension method `StartProcessesBatchAsync` at `Extensions.cs:19-49`
  also delegates to `StartProcessWithStartInfo`.
- The assignment call is `NativeMethods.AssignProcessToJobObject(_jobHandle, processInfo.Process.Handle)`
  at `ProcessGuardian.cs:578`,
  using the handle of the child that the guardian started.
  The P/Invoke declaration is at `NativeMethods.cs:14-15`.
- The public surface has no method that accepts an arbitrary process or the current process
  for assignment:
  `ProcessGuardian.cs:109,151,165,253,299,321,337,355,374,392,402,412,435,447` are the public members,
  and `RemoveProcess` only untracks an entry
  (`ProcessGuardian.cs:321-349`);
  it has no job-assignment overload.
  Therefore this library can contain only children it starts through `StartProcess*`;
  it cannot enroll the PowerShell host (the caller) itself,
  and it cannot adopt an already-running worker started with a plain `Process.Start`.
- The hook must create a `ProcessGuardian` inside the PowerShell host and start the worker
  through `StartProcess` or `StartProcessWithStartInfo`,
  rather than starting the worker separately and handing it over.
- The source starts the child at `ProcessGuardian.cs:190` and assigns it at line 209;
  it uses no `CREATE_SUSPENDED`,
  no `STARTUPINFOEX`,
  no `PROC_THREAD_ATTRIBUTE_JOB_LIST` and no resume step.
  A child process created by the worker between `process.Start()` and
  `AssignProcessToJobObject` can therefore escape the job until assignment.
  The same start-to-assignment race is recorded in the vet report for the PowerShell prototype.
- On assignment failure,
  `ProcessGuardian` raises `ProcessError` with operation
  `AssignProcessToJobObject` at `ProcessGuardian.cs:600` and leaves the process tracked with `IsJobAssigned == false`;
  it does not throw unless the caller configures it.
- Once the worker is assigned,
  Windows' default child inheritance puts its children and
  grandchildren in the same job because no breakaway flag is set.
  The vet report's section `Context and hard constraints` records this documented
  Windows job behaviour from Microsoft Learn.
- The job handle is held in the PowerShell host process that owns the `ProcessGuardian`.
  When the hook disposes the guardian,
  `DisposeUnmanagedResources` closes the handle
  (`ProcessGuardian.cs:531-548`).
  When the host exits or is killed,
  the kernel closes the handle;
  the vet report records that closing the last job handle with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set terminates all associated processes and child jobs.
  The upstream test `OwnerKilled_OnWindows_TerminatesChildAndGrandchild`
  at `tests/ChildProcessGuard.Tests/OwnerDeathTests.cs:72-86` exercises this path with a separate owner process,
  child and grandchild on Windows;
  this run did not execute it.

## Source quality and error handling

- The library source directory `src/ChildProcessGuard` contains the files `ProcessGuardian.cs`,
  `ProcessGuardianOptions.cs`,
  `ManagedProcessInfo.cs`,
  `ProcessEvents.cs`,
  `Extensions.cs`,
  `CompatibilityExtensions.cs`,
  `CoalescingSnapshot.cs` and `NativeMethods.cs`.
  `wc -l` gives 2,776 lines for those C# files;
  `ProcessGuardian.cs` is 1,076 lines,
  `CompatibilityExtensions.cs` 487,
  `Extensions.cs` 369,
  `NativeMethods.cs` 222,
  `ProcessGuardianOptions.cs` 188,
  `ManagedProcessInfo.cs` 177,
  `ProcessEvents.cs` 156 and `CoalescingSnapshot.cs` 101.
- Nullable reference types are enabled (`ChildProcessGuard.csproj:10`),
  `ImplicitUsings` is enabled (`ChildProcessGuard.csproj:9`),
  and `LangVersion` is latest (`Directory.Build.props:23`).
  `AllowUnsafeBlocks` is enabled (`ChildProcessGuard.csproj:8`),
  but no `unsafe` block exists in the source;
  P/Invoke signatures are in `NativeMethods.cs:11-162` and marshalling uses `Marshal`
  at `ProcessGuardian.cs:586,759,779-800` and `CompatibilityExtensions.cs:205,421,442`.
- `TreatWarningsAsErrors` is false for the library (`Directory.Build.props:26`).
  The Native AOT smoke project sets `TreatWarningsAsErrors` true
  (`tests/ChildProcessGuard.AotSmoke/ChildProcessGuard.AotSmoke.csproj:13`).
  `.editorconfig` sets `CA2007` to error for the library.
  No generated-code boundary,
  code generator,
  source generator or checked-in native artifact exists.
- Error propagation:
  job creation failure and `SetInformationJobObject` failure log a warning and fall back
  to manual tracking (`ProcessGuardian.cs:757-761,785-793,803-816`),
  raising `ProcessError` through `OnProcessError` at `ProcessGuardian.cs:806,600`.
  `StartProcessWithStartInfo` catches start failures,
  untracks any started child,
  tries to kill and dispose it,
  raises `ProcessError` with operation `StartProcess`,
  and rethrows (`ProcessGuardian.cs:221-249`).
  `Dispose` catches exceptions from termination and reports them through `ProcessError`
  (`ProcessGuardian.cs:471-488,502-514`).
  On Unix the force-kill path has explicit checks for a running child and creation time
  (`CompatibilityExtensions.cs:70-130,220-246`),
  which are not used on Windows.
- No network access,
  credential handling,
  serialization,
  escaping boundary,
  Wasm,
  generated binding or native source boundary appears in the library.
  Windows uses `kernel32.dll` P/Invoke and a ToolHelp32 snapshot;
  Unix reads `/proc` and macOS calls `libproc`,
  as listed at `NativeMethods.cs:30-33,107-110`
  and `CompatibilityExtensions.cs:365-487`.

## Tests and CI

- Test projects in the repository:
  `tests/ChildProcessGuard.Tests/ChildProcessGuard.Tests.csproj`,
  `tests/ChildProcessGuard.AotSmoke/ChildProcessGuard.AotSmoke.csproj` and
  `tests/ChildProcessGuard.OwnerHarness/ChildProcessGuard.OwnerHarness.csproj`.
- `ChildProcessGuard.Tests.csproj:4,6` targets `net9.0;net10.0`,
  and on Windows adds `net48` (`net48;net9.0;net10.0`).
  It references `xunit.v3` `4.0.2` and `AwesomeAssertions` `9.6.0` at lines 15-16,
  the library project at line 20,
  and the `OwnerHarness` executable at line 22.
  `global.json` selects `Microsoft.Testing.Platform` as the runner.
- Test files under `tests/ChildProcessGuard.Tests` cover:
  Windows job initialization,
  assignment event and disposal termination
  (`WindowsSpecificTests.cs:20-74`);
  job assignment failure reporting and missing job reporting
  (`WindowsSpecificTests.cs:109-153`);
  Windows tree kill of root and descendants (`WindowsSpecificTests.cs:155-175`);
  owner exit and owner killed with child and grandchild
  (`OwnerDeathTests.cs:57-86`);
  children outliving the owner (`ChildrenOutliveOwnerTests.cs:48-139`);
  disposal and asynchronous disposal (`DisposalTests.cs:14-269`);
  process lifecycle and tracking (`ProcessLifecycleTests.cs:46-310`);
  process guardian operations (`ProcessGuardianTests.cs:22-292`);
  concurrency and limits (`ConcurrencyTests.cs:22-281`);
  close requests (`CloseRequestTests.cs:42-201`);
  coalescing snapshots (`CoalescingSnapshotTests.cs:10-78`);
  Unix-specific behaviour (`UnixSpecificTests.cs:24-228`);
  and shutdown on SIGTERM (`CleanupOnSigtermTests.cs:15-50`).
- Fixtures and harnesses:
  `TestProcesses.cs` and `TestPlatform.cs` provide OS-specific commands and waits.
  `OwnerHarness/Program.cs:1-49` is a separate executable that owns a guardian,
  starts a child tree,
  and exits or waits to be killed.
  `AotSmoke/Program.cs:1-234` is a Native AOT smoke executable that starts a child and grandchild,
  terminates the tree,
  and checks that the child does not outlive a default owner.
- Platform and feature matrix in `.github/workflows/dotnet.yml`:
  the `build-test` job runs on `ubuntu-latest`,
  `windows-latest` and `macos-latest`
  (lines 23-29),
  sets up .NET `9.0.x` and `10.0.x` (lines 34-38),
  builds every library target (line 45),
  builds the tests (line 48),
  and runs `dotnet test --project ... --configuration Release --no-build --output Detailed --long-running 60`
  with a 15 minute step timeout (lines 51-58).
  The `aot-smoke` job publishes Native AOT on `linux-x64`,
  `linux-arm64` and `win-x64`
  (lines 62-88) and runs the smoke executable.
  The `publish` job depends on both,
  runs only on pushes to `main`,
  packs the package,
  pushes to NuGet with `secrets.NUGET_API_KEY`,
  tags the release and creates a GitHub release
  (lines 90-159).
- Search for fuzzing,
  mutation,
  property-based testing and coverage configuration across the repository (`rg -n -i` for `fuzz`,
  `mutation`,
  `coverlet`,
  `codecov`,
  `coverage`,
  `FsCheck`) found no match.
  No coverage configuration,
  published coverage report,
  fuzz target or mutation harness exists.
  Required CI jobs are `build-test` and `aot-smoke`;
  `publish` is gated on both and on `main`.
- GitHub Actions runs observed on 2026-12-20 via `gh api 'repos/iyulab/ChildProcessGuard/actions/runs?per_page=15'`:
  the latest run on commit `b13b5b6c7fab` at 2026-10-30T04:47:06Z concluded `success`;
  the preceding run on `6c26e6a096d2` also concluded `success`;
  several 2026-09-14 runs concluded `failure` during CI diagnosis commits,
  followed by a successful 2026-09-14 run on `2934e6a9c81d`.
- The upstream test suite exercises job assignment,
  job disposal and owner kill on Windows in a console test process;
  it does not test loading the library inside PowerShell 7.7,
  the prompt cycle,
  the start-to-assignment race or the shell pipe.

## Maintenance audit

- Issues:
  `gh api 'repos/iyulab/ChildProcessGuard/issues?state=all&per_page=100'` returned two rows,
  and both rows are pull requests (`pull_request` non-null).
  No issue exists in the repository.
  Under the at-most-20 rule,
  all existing issues were inspected;
  none exist,
  so there are no issues created or updated in the last 12 months,
  no stale unanswered bugs,
  no compatibility failure reports,
  no security reports
  and no abandonment comments.
  Maintainer issue comments and actions are therefore not applicable.
- Pull requests:
  `gh api 'repos/iyulab/ChildProcessGuard/pulls?state=all&per_page=100'` returned two rows,
  both external contributions,
  both merged:
  - PR 1 by `klym1`,
    title `Do not write to Console if EnableDetailedLogging=false`,
    opened 2026-01-12T13:02:18Z,
    merged 2026-01-13T00:40:13Z,
    updated 2026-01-14T20:57:00Z.
    It has no review and no review comment.
    Its issue comments are one from `klym1` asking about PR acceptance
    (2026-01-12T20:00:10Z) and one from maintainer `birdnamoo` announcing release
    as v1.0.4 (2026-01-13T00:44:08Z).
    The NuGet version list contains `1.0.4`;
    the GitHub release API list does not contain a `v1.0.4` release.
  - PR 2 by `michaelkollmann`,
    title `Added support for netstandard2.0`,
    opened 2026-03-23T10:15:40Z,
    merged 2026-03-23T14:07:08Z.
    Maintainer `birdnamoo` submitted a `COMMENTED` review at 2026-03-23T14:05:02Z
    stating build and tests passed and noting changes made after merge
    (downgraded `Microsoft.Bcl.AsyncInterfaces` to `8.0.0` and restored the README runtime list),
    then merged the PR.
    Its issue comment is from `michaelkollmann` thanking the maintainer (2026-03-23T14:36:29Z).
    `CHANGELOG.md:96-105` records `1.1.0` on 2026-03-23 for the netstandard2.0 target.
  - Merge latency:
    PR 1 merged in under twelve hours and PR 2 in under four hours after opening.
    Both are external fixes;
    PR 1 was merged without a review record,
    while PR 2 had a maintainer review comment.
- Commits and maintainer concentration:
  `gh api 'repos/iyulab/ChildProcessGuard/contributors?per_page=100'` returned `birdnamoo` with 75 contributions,
  `mikosinc` with 2,
  and `klym1` with 1.
  The commit sample shows recent commits and releases authored by `birdnamoo`,
  with two external merge commits from `mikosinc` and `klym1`.
  Maintainer concentration is high.
- Releases,
  publishing and changelog:
  latest NuGet version is `1.5.0`,
  published `2026-10-30T04:49:09Z`;
  latest GitHub release is `v1.5.0`,
  published `2026-10-30T04:49:17Z`.
  Earlier GitHub releases returned by the API are `v1.4.0` (2026-10-03),
  `v1.3.1` (2026-10-03),
  `v1.3.0` (2026-10-03),
  `v1.2.1` (2026-10-03),
  `v1.2.0` (2026-09-14),
  `v1.1.1` (2026-03-23),
  `v1.1.0` (2026-03-23) and `v1.0.3` (2025-11-17).
  `CHANGELOG.md:6-106` records `1.5.0` on 2026-10-30,
  `1.4.0` on 2026-10-04,
  and entries back to `1.1.0` on 2026-03-23.
  The publish workflow is the release path;
  merged changes reach NuGet and GitHub releases.
  The latest release matches the pinned commit and tag.
- Activity window and classification:
  repository metadata reports creation `2025-04-29T11:27:36Z`,
  last push `2026-10-30T04:49:10Z`,
  and `archived: false`.
  The project has active releases and commits through 2026-10-30,
  zero public issues and two external pull requests merged promptly by the maintainer.
  This is active releases with low public issue activity and high maintainer concentration;
  zero tracker issue activity is low-signal and not proof of health.
  No stale unanswered bug,
  compatibility failure,
  security report or abandonment comment was found.
  This affects soft criterion C7,
  not a hard gate.

## Hard-gate outcome

Outcome:
hard-gate confirmed at targeted source evidence;
the candidate becomes a finalist for the Windows guest validation task,
with limits recorded for finalist validation.
No screening or targeted hard-gate failure is proven by the evidence read.
This file recommends nothing,
scores nothing and ranks nothing.

Deciding evidence by gate:

- Category fit:
  pass.
  The repository is an inspectable open-source C# .NET class library
  (`src/ChildProcessGuard/ChildProcessGuard.csproj:1,4`),
  matching the PowerShell 7 hook maker category in the vet report.
- Licence:
  pass.
  `LICENSE:1-21` is MIT,
  compatible with the repository's `LGPL-3.0-or-later` requirement in H4.
- Source inspectability and provenance:
  pass.
  The complete source is readable at commit `b13b5b6c7fabe0b71dee69800061aa7fba7bfaf4`.
  The NuGet nuspec records that exact commit,
  and the archive contains the three library assets,
  LICENSE and README.
  The GitHub Actions workflow builds,
  tests and publishes from the repository.
  No unknown prebuilt artifact requires source mapping;
  the published archive checksums were computed from the downloaded package.
  Build reproducibility and signature verification were not run here.
- Security boundary:
  pass for the targeted read.
  The Windows path exposes only job creation,
  limit setting,
  process assignment,
  process-tree termination and handle disposal over `kernel32.dll` P/Invoke.
  It has no network,
  credential or dynamic-code path;
  the Unix and macOS code reads `/proc` or `libproc` only on those platforms.
  The library is inspectable and its binaries map to the pinned source.
- Platform and loadability:
  pass from project files and Microsoft documentation.
  The library targets `netstandard2.0`,
  `netstandard2.1` and `net10.0`;
  Microsoft documents that .NET 11 supports .NET Standard 2.1 and earlier
  and that `net11.0` is a subsequent version of `net10.0`.
  PowerShell 7.7 runs on .NET 11 per the vet report,
  so the three assets are documented
  as loadable on Windows x64.
  Runtime load and call in PowerShell 7.7 were not exercised here.
- H1 and H2 capability:
  pass at targeted source evidence.
  `ProcessGuardian.cs:748-800` creates one job per guardian and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` by default;
  `ProcessGuardian.cs:560-601` assigns each started child with
  `AssignProcessToJobObject(_jobHandle, processInfo.Process.Handle)`;
  `ProcessGuardian.cs:531-548` closes the job handle on disposal;
  the constructor's process-exit and Ctrl+C handlers call `Dispose`
  (`ProcessGuardian.cs:77-78,928-949`).
  No breakaway flag is set,
  so Windows default child inheritance applies after assignment.
  The upstream `OwnerKilled_OnWindows_TerminatesChildAndGrandchild` test exists
  (`OwnerDeathTests.cs:72-86`) and this run did not execute it.
- H3:
  pass at targeted source evidence.
  The library stores no process number for the shell to end the worker;
  the shell holds a `ProcessGuardian` with its job handle and starts the worker as a child `Process`.
  It changes no shell job state and needs no extra process.
- H4:
  pass.
  MIT licence;
  source inspectable;
  published package maps to the pinned commit;
  no unverifiable prebuilt artifact.
- H5:
  pass at targeted source evidence with integration limits.
  The library runs inside the PowerShell hook process and starts the worker as its child;
  no supervisor or extra process is required.
  The hook must load the .NET assembly,
  start the worker through `ProcessGuardian.StartProcessWithStartInfo` (not a plain `Process.Start`),
  keep one guardian per prompt because each guardian owns one job object,
  and close or dispose the guardian at prompt end.
  The library does not implement the accepted design's shell pipe or watch it;
  the design's pipe and asynchronous output route remain hook and program work.
  The hook's load method,
  per-prompt job lifetime and prompt cycle remain
  for finalist validation.

Limits and open items for finalist validation:

- No runtime load by PowerShell 7.7 on Windows x64 was run in this evidence task.
- No Windows guest check of job creation,
  assignment,
  child inheritance,
  kill-on-close,
  owner kill or host kill was run.
- No build,
  test or CI command was run,
  because this task runs no third-party code.
- The library assigns a child only after `Process.Start()`
  (`ProcessGuardian.cs:189-209`) and offers no suspended start or creation-time job enrollment,
  so the start-to-assignment race remains open as a validation item.
- The library can only contain children it starts;
  the hook cannot assign the PowerShell host itself and cannot adopt an already-running worker.
- One job object belongs to one `ProcessGuardian`;
  the hook must create one guardian per prompt
  and dispose it at prompt end,
  and must leave `ChildrenOutliveOwner` false
  (`ProcessGuardianOptions.cs:106`).
- The library does not create or watch the shell pipe;
  the hook and worker must implement the design's pipe and result route.
- The `netstandard2.0` asset depends on `Microsoft.Bcl.AsyncInterfaces` `8.0.0`
  and its two transitive packages;
  the `netstandard2.1` and `net10.0` assets have no package dependency.
  Assembly loading in PowerShell 7.7 and dependency resolution were not exercised.
- No upstream test covers loading in PowerShell 7.7,
  the prompt cycle
  or the start-to-assignment race.

No score,
sensitivity,
ranking or recommendation is recorded in this file.
