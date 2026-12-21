# Targeted source evidence: `RestrictedProcess.NET` 2.0.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for [the Windows job-object vet report][vet-report].
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `RestrictedProcess.NET`,
  source repository [`NikolayIT/RestrictedProcess.NET`](https://github.com/NikolayIT/RestrictedProcess.NET),
  default branch `master`,
  commit `bc67ea01ff0ab00a53b535a02ea61316e90bf473`,
  commit date 2026-08-25T18:47:16+03:00,
  project version `2.0.0`,
  NuGet package `RestrictedProcess.NET` `2.0.0`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [the async-prompt design][async-prompt-design],
  sections `When a prompt starts and ends`,
  `PowerShell on Windows` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the PowerShell 7 hook and prompt worker;
  native Win32 FFI boundary through P/Invoke to `kernel32.dll`;
  multi-platform claim because `async-prompt` targets Linux and Windows,
  while this library is Windows-only.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:15:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64
  (`Linux 7.3.9-2-cachyos x86_64`).
- What was done and checked:
  cloned the repository at the recorded commit with
  `gh repo clone NikolayIT/RestrictedProcess.NET <scratch>/restricted-process-net -- --depth 1`
  in a capped `systemd-run --user --scope` cgroup under the run scratch folder;
  verified the clone HEAD is commit `bc67ea01ff0a`;
  read the whole repository tree,
  `LICENSE`,
  `README.md`,
  `CLAUDE.md`,
  `global.json`,
  `src/RestrictedProcess.sln`,
  the library and test project files,
  the job-object files,
  `RestrictedProcess.cs`,
  `RestrictedTokenBuilder.cs`,
  `ProcThreadAttributeList.cs`,
  `RestrictedProcessOptions.cs` and the public API source,
  the test source and `xunit.runner.json`,
  `.github/workflows/ci.yml`,
  `.github/workflows/publish.yml`,
  `src/Rules.ruleset` and `src/stylecop.json`;
  queried the GitHub API for repository metadata,
  tags,
  releases,
  commits,
  issues,
  pull requests,
  pull-request details,
  reviews and workflow runs;
  downloaded the published NuGet `2.0.0` package to read its `.nuspec` and file list,
  and read the `.nuspec` dependency groups of its NuGet dependencies;
  read Microsoft Learn target-framework compatibility documentation and the repository PowerShell prototype record;
  ran no candidate code,
  build,
  test,
  NuGet install or Windows guest.
- What is open:
  every Windows runtime behaviour remains for the Windows guest validation task;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Candidate, revision and provenance

- Candidate identity:
  `RestrictedProcess.NET`,
  a C# .NET class library and executor that creates a sandboxed child process
  under a restricted token and a Windows job object.
  The package description calls it a restricted process executor for running
  untrusted Windows executables with time and memory limits
  (`src/RestrictedProcess/RestrictedProcess.csproj:26`,
  `README.md:7-9`).
- Repository metadata from `GET https://api.github.com/repos/NikolayIT/RestrictedProcess.NET` on 2026-12-20:
  created 2015-12-02T11:26:18Z,
  pushed 2026-08-25T15:47:19Z,
  updated 2026-08-25T15:56:08Z,
  default branch `master`,
  licence detector `MIT`,
  archived false,
  open issues 0,
  35 stars,
  10 forks.
- Revision read:
  clone HEAD is commit `bc67ea01ff0ab00a53b535a02ea61316e90bf473`,
  dated 2026-08-25T18:47:16+03:00,
  subject `Delete the settings file for the StyleCop we do not use`.
  This is the commit recorded by the vet report.
- Tags and releases:
  the GitHub tags API returns tag `2.0` at commit `9942c1aa55cb1a02fc9acabe84dbde0e22ec7427`
  (`Correct the licence headers and prepare the 2.0.0 package`,
  2026-08-25T14:54:09Z) and tag `1.0` at commit `5cd86ec877e496f48e344fbf75fb7bb2a9b9ff7c`.
  GitHub releases are `Version 2.0` published 2026-08-25T14:57:17Z
  and `Version 1.0` published 2020-11-15T11:00:26Z.
  No changelog file exists in the repository tree.
- Published package:
  the NuGet flat-container index returns versions `1.0.0` and `2.0.0`.
  `RestrictedProcess.NET` `2.0.0` is listed and was published 2026-08-25T15:14:55.517+00:00;
  the downloaded `.nupkg` SHA-256 is `2ae40069dbd2ab4a7c81ab83b17d74912867a28049bdc6fff1b07481696744cf`.
  Its `.nuspec` records repository commit `91edee1865fc240f5c208b07762f3f357ec16455` for the upstream repository.
  The package contains only `lib/net10.0-windows7.0/RestrictedProcess.dll`,
  `lib/net8.0-windows7.0/RestrictedProcess.dll`,
  `README.md` and NuGet metadata and signature files;
  no native or prebuilt executable artifact is included.
- Production source mapping:
  commits after tag `2.0` are `efb2549760d4` (workflow changes only),
  `91edee1865fc` (publish workflow path resolution only),
  `8212f16928e5` (README,
  CLAUDE.md and test changes only) and `bc67ea01ff0a` (deletes an unused `src/Settings.StyleCop` file).
  No production source under `src/RestrictedProcess` changed after tag `2.0`;
  the published package commit `91edee1865fc` and clone HEAD carry the same library source,
  with the later changes limited to documentation,
  test coverage and an unused settings file.
- CI provenance:
  `.github/workflows/ci.yml` runs on `windows-latest` with .NET SDK `10.0.x`,
  builds `src/RestrictedProcess.sln` in Release and runs its tests,
  then uploads the `.nupkg`.
  `.github/workflows/publish.yml` runs on a published GitHub release or a manual dispatch,
  builds and tests the solution,
  and pushes the package to NuGet using Trusted Publishing.
  The latest CI run for commit `bc67ea01ff0a` succeeded on 2026-08-25
  (workflow run 32867963999,
  check run `build` completed successfully at 2026-08-25T15:48:46Z).
  The `Publish` run for commit `91edee1865fc` succeeded on 2026-08-25
  (run 32864436428);
  an earlier `Publish` dispatch at `efb2549760d4` failed
  (run 32863526991) before the path-resolution change in `91edee1865fc`.
- Source checksums read from the clone:
  - `LICENSE` SHA-256 `48d69efa591d378eb5d4708ba387a711f17388ddc511d930a67e295376d54803`;
  - `README.md` SHA-256 `a9c748b5e350cce4989681bcf2fe254c4c879fd0296260ff845dfd759b611fbb`;
  - `src/RestrictedProcess/RestrictedProcess.csproj` SHA-256
    `2d8f0db814899ad1d51683878f608ff7b51440f66cc6671b00dcbfa33a63f52f`;
  - `src/RestrictedProcess/JobObjects/JobObject.cs` SHA-256
    `cd7a4a2498f4a720faee98b38cf8f27136b5544142299253e8b8a030df424215`;
  - `src/RestrictedProcess/JobObjects/PrepareJobObject.cs` SHA-256
    `8829df2b27407727734ed6e8aee3ef5c66cc99a45e2f52c74024ad32e8ee8c9f`;
  - `src/RestrictedProcess/JobObjects/NativeMethods.cs` SHA-256
    `a175a7153ca2b395b81856f51f900fa3a2ed4c1458675f166f7ca5b73eadc81c`;
  - `src/RestrictedProcess/Process/RestrictedProcess.cs` SHA-256
    `fbdd76a18b35d09122b82af76ea26d58ececcc80f6a87a87eb64c115fe6fd857`;
  - `src/RestrictedProcess/Process/ProcThreadAttributeList.cs` SHA-256
    `236064dc6ba750e4b3f3f05961ffd2171191cf8bdf7fb9f6f3a24f4d2c9a72de`;
  - `src/RestrictedProcess/RestrictedProcessOptions.cs` SHA-256
    `829d639926dc43bfc13ff6b4298a609997e52d69d52388a1cbc52da4ab172278`;
  - `src/RestrictedProcess.Tests/JobAndTokenUnitTests.cs` SHA-256
    `9c12a1be7a7737ef4bfaa37a4448503bfae177b21f4ab51914febe39c24967ac`;
  - `src/RestrictedProcess.Tests/ExecutorContractTests.cs` SHA-256
    `5fd4359ceee5472568d513fe01e12ed600b4195f0d58e29b9ef9917d69993672`;
  - `.github/workflows/ci.yml` SHA-256 `d15f50730277b2c7e42a0eceadedca5ff8c07dd1769c4c5fd998622a6185684b`.

## Licence and dependency surface

- Licence:
  `LICENSE:1-21` is the MIT License,
  `Copyright (c) 2012-2026 Nikolay Kostov`.
  `src/RestrictedProcess/RestrictedProcess.csproj:29` declares
  `<PackageLicenseExpression>MIT</PackageLicenseExpression>`,
  and the NuGet `2.0.0` `.nuspec` declares `<license type="expression">MIT</license>`.
  GitHub repository metadata reports `MIT`.
  MIT is compatible with the repository's `LGPL-3.0-or-later` licence for H4.
- Project format and target:
  `src/RestrictedProcess/RestrictedProcess.csproj:1,4` is an SDK-style library project with
  `<TargetFrameworks>net8.0-windows;net10.0-windows</TargetFrameworks>`,
  `LangVersion` `latest` and `Nullable` enabled.
  No `OutputType` overrides the SDK library default.
- Package manifest:
  the library project declares `Microsoft.Extensions.Logging.Abstractions` `10.0.11`
  and `System.Text.Encoding.CodePages` `10.0.11`
  as `PackageReference`s,
  plus `StyleCop.Analyzers` `1.2.0-beta.556` with
  `PrivateAssets="all"` and `IncludeAssets` limited to build and analyzer assets
  (`RestrictedProcess.csproj:9-16`).
  The NuGet `2.0.0` `.nuspec` dependency groups show:
  for `net10.0-windows7.0`,
  only `Microsoft.Extensions.Logging.Abstractions` `10.0.11`;
  for `net8.0-windows7.0`,
  that package plus `System.Text.Encoding.CodePages` `10.0.11`.
  Both are runtime dependencies for the corresponding asset;
  `StyleCop.Analyzers` is build-time only.
- Dependency closure read from those packages' `.nuspec` files:
  `Microsoft.Extensions.Logging.Abstractions` `10.0.11` targets `net10.0` with dependency
  `Microsoft.Extensions.DependencyInjection.Abstractions` `10.0.11`;
  for `net8.0` it adds `System.Diagnostics.DiagnosticSource` `10.0.11`.
  `Microsoft.Extensions.DependencyInjection.Abstractions` `10.0.11`
  has an empty dependency group for `net10.0` and is MIT.
  `System.Text.Encoding.CodePages` `10.0.11` has an empty dependency group for `net10.0`.
  The published `2.0.0` package declares MIT for itself;
  the direct runtime packages are Microsoft .NET packages under MIT.
  No same-author package dependency exists;
  no life-cycle script,
  downloaded binary,
  generated source artifact or native asset exists in the library project.
- Native boundary:
  P/Invoke into the system `kernel32.dll` for job objects,
  process creation and handles,
  plus `userenv` or other Win32 imports in the process/security files.
  The job path declares `CreateJobObject`,
  `SetInformationJobObject`,
  `QueryInformationJobObject`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and `CloseHandle`
  (`src/RestrictedProcess/JobObjects/NativeMethods.cs:17-43`).
  The library uses no network,
  credential or serialization API.
- Build inputs:
  `global.json:1-6` sets only the test runner `Microsoft.Testing.Platform`;
  `src/RestrictedProcess.Tests/RestrictedProcess.Tests.csproj:12-24` adds test-only packages
  `Microsoft.CodeAnalysis.CSharp` `5.9.0`,
  `xunit.v3` `4.0.0`,
  `Xunit.StaFact` `4.0.23`,
  `StyleCop.Analyzers` `1.2.0-beta.556` and a project reference to the library.
  These test packages are not library runtime dependencies.

## Production source: job creation, kill-on-close, assignment and ending

- Primary URL:
  `https://github.com/NikolayIT/RestrictedProcess.NET/tree/bc67ea01ff0ab00a53b535a02ea61316e90bf473`;
  paths under `src/RestrictedProcess/`;
  accessed 2026-12-20.
- Job creation:
  internal `JobObject` creates the job in its constructor with `NativeMethods.CreateJobObject(IntPtr.Zero, null)`
  (`JobObject.cs:16-27`).
  The P/Invoke uses `CharSet = CharSet.Unicode` without `ExactSpelling`,
  resolving `CreateJobObjectW`,
  with `SetLastError = true`
  and a `SafeJobObjectHandle` return
  (`NativeMethods.cs:17-18`).
  `SafeJobObjectHandle` is a `SafeHandleZeroOrMinusOneIsInvalid`
  whose `ReleaseHandle` calls `CloseHandle`
  (`SafeJobObjectHandle.cs:10-21`).
  The job has no name and receives null job attributes.
- Kill-on-close:
  `PrepareJobObject.GetExtendedLimitInformation` always includes `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` in `limitFlags`
  (`PrepareJobObject.cs:29-31`),
  and `ConfigureJob` applies it through `SetExtendedLimitInformation` -> `SetInformationJobObject`
  with `InfoClass.ExtendedLimitInformation`
  (`RestrictedProcess.cs:549-558`,
  `JobObject.cs:31-34,112-129`).
  The other hard flags are `JOB_OBJECT_LIMIT_ACTIVE_PROCESS` and `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`,
  with optional `JOB_OBJECT_LIMIT_JOB_MEMORY` and `JOB_OBJECT_LIMIT_AFFINITY`.
  Neither breakaway flag is set anywhere in the source:
  the flag names `JOB_OBJECT_LIMIT_BREAKAWAY_OK` and `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` appear only in
  `LimitFlags.cs` definitions.
  `ActiveProcessLimit` is always set to `Math.Max(1, options.ActiveProcessLimit)`
  (`PrepareJobObject.cs:41-44`),
  so it is a real job-wide cap on the whole worker tree.
- Source excerpt:

```csharp
// RestrictedProcess.NET@bc67ea01ff0a:src/RestrictedProcess/JobObjects/PrepareJobObject.cs:29-31,41-50
var limitFlags = LimitFlags.JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                 | LimitFlags.JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
                 | LimitFlags.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
// ...
var info = new BasicLimitInformation
{
    ActiveProcessLimit = Math.Max(1, options.ActiveProcessLimit),
};

if (options.ProcessorAffinityMask.HasValue)
{
    limitFlags |= LimitFlags.JOB_OBJECT_LIMIT_AFFINITY;
    info.Affinity = options.ProcessorAffinityMask.Value;
}
```

```csharp
// RestrictedProcess.NET@bc67ea01ff0a:src/RestrictedProcess/JobObjects/JobObject.cs:20-34,90-107
public JobObject()
{
    this.handle = NativeMethods.CreateJobObject(IntPtr.Zero, null);
    if (this.handle.IsInvalid)
    {
        throw SandboxException.FromLastWin32Error(SandboxStep.CreateJobObject);
    }
}
// ...
public void SetExtendedLimitInformation(ExtendedLimitInformation extendedInfo)
{
    this.SetInformation(InfoClass.ExtendedLimitInformation, extendedInfo, SandboxStep.SetJobLimits);
}
// ...
public bool AddProcess(IntPtr processHandle)
{
    return NativeMethods.AssignProcessToJobObject(this.handle, processHandle);
}

public bool Terminate(uint exitCode)
{
    return !this.handle.IsInvalid
           && !this.handle.IsClosed
           && NativeMethods.TerminateJobObject(this.handle, exitCode);
}

public void Dispose()
{
    // The job carries JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, so releasing the last handle also kills
    // anything still running inside it.
    this.handle.Dispose();
}
```

- Job creation order and assignment:
  the `RestrictedProcess` constructor creates the job before the process
  (`RestrictedProcess.cs:99-103`),
  configures its limits,
  builds a `PROC_THREAD_ATTRIBUTE_LIST` that attaches the job at creation
  through `PROC_THREAD_ATTRIBUTE_JOB_LIST` (`0x2000D`) (`ProcThreadAttributeList.cs:26,65-77`,
  `RestrictedProcess.cs:603-606`),
  then calls `CreateProcessAsUser` with `CREATE_SUSPENDED`
  and `EXTENDED_STARTUPINFO_PRESENT`
  (`RestrictedProcess.cs:110-129`).
  If `UpdateProcThreadAttribute` rejects the job-list attribute on an older Windows build,
  the catch at `RestrictedProcess.cs:607-612` sets `assignToJobAfterCreation`;
  after `CreateProcessAsUser` returns it calls `this.jobObject.AddProcess(this.processInformation.Process)`
  on the still-suspended process before returning
  (`RestrictedProcess.cs:173-177`).
  `Start()` resumes the primary thread with `ResumeThread`
  (`RestrictedProcess.cs:383-391`).
  This closes the start-to-assignment race for the root child on both paths,
  unlike a caller that calls `Process.Start` and then assigns.
- Assignment API and containment scope:
  `JobObject` is `internal sealed`
  (`JobObject.cs:16`);
  `AddProcess` is an internal method on that internal class,
  and no public type exposes `JobObject`,
  `AddProcess` or a way to assign an existing process or the caller.
  The public types are the executor and request/result types,
  `RestrictedProcess`,
  `RestrictedProcessStartInfo`,
  `RestrictedProcessOptions`,
  enums and `SandboxException`/`SandboxCapabilities`;
  `RestrictedProcess` has only the constructor taking a `RestrictedProcessStartInfo` with a file name and arguments,
  then creates a new child with `CreateProcessAsUser`
  (`RestrictedProcess.cs:52-129`).
  Therefore the library can contain only children it starts itself;
  it cannot contain the calling PowerShell host,
  cannot adopt an existing `System.Diagnostics.Process` or process handle,
  and cannot be given a worker the hook already started with `System.Diagnostics.Process.Start`.
  The `Id` property returns the created child's process id
  (`RestrictedProcess.cs:196-201`),
  but ending uses the held job handle,
  not the id.
- Default option interaction with children:
  `RestrictedProcessOptions` defaults to `DisallowChildProcesses = true`,
  `ActiveProcessLimit = 1`,
  `RestrictInheritedHandles = true`,
  `UseAlternateDesktop = true`,
  `ScrubEnvironment = true`,
  `TokenLevel.Restricted`,
  `IntegrityLevel.Low`,
  `PriorityClass.High`,
  `LockdownTokenDefaultDacl = true` and `HardenTokenIntegrityPolicy = true`
  (`RestrictedProcessOptions.cs:22-57,75,117-122,221`).
  With defaults the root child cannot create child processes at the kernel
  level and the job allows only one active process;
  `RestrictedProcess.cs:585,620-624` adds `PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY` and the desktop-app
  breakaway block only when `DisallowChildProcesses` is true.
  The tests configure `DisallowChildProcesses = false` and `ActiveProcessLimit = 4` to let a child run inside the job
  (`ExecutorContractTests.cs:397-407`).
  When `DisallowChildProcesses` is false,
  the desktop-app breakaway block is also omitted because both calls are in
  the same conditional at `RestrictedProcess.cs:620-624`.
  Normal `CreateProcess` children inherit the job and no breakaway flag is set;
  a shell-brokered packaged-app alias could still be launched outside the job
  when that block is omitted.
  The default token and low integrity level also deny reads of the user profile
  and almost all writes (`README.md:87-98`),
  so running the worker and `git` from the owner's profile needs explicit options such as relaxed token/integrity,
  `WritableDirectories`,
  `ScrubEnvironment = false` or `AdditionalEnvironmentVariables`,
  and a suitable `ActiveProcessLimit`.
  Those options exist and are public;
  no option can remove the job object or its kill-on-close flag.
- Ending,
  kill and host exit:
  `RestrictedProcess.Kill` calls `this.jobObject.Terminate(-1)` and then
  `TerminateProcess` as a fallback when the root was never assigned
  (`RestrictedProcess.cs:397-415`);
  `RestrictedProcess.Dispose` disposes the job handle
  (`RestrictedProcess.cs:418-444`).
  The job handle is created with null attributes in the PowerShell host process and is not inheritable;
  if the host exits or is killed,
  the kernel closes the last handle and the kill-on-close flag terminates the associated process tree.
  Those consequences rest on the Win32 job-object semantics cited in the
  vet report and on the source that sets the flag and owns the handle;
  no runtime test of host exit or host kill ran here.
- Output and pipes:
  the library creates its own standard input,
  output and error pipes in the constructor
  (`RestrictedProcess.cs:645-666`),
  and exposes public `StandardInput`,
  `StandardOutput` and `StandardError` streams plus `ExitedHandle`,
  `AllProcessesExited` and `NotificationLimitReached`
  (`RestrictedProcess.cs:184-190,252-269`).
  It does not create a `System.Diagnostics.Process` object and has no
  `OutputDataReceived` or `BeginOutputReadLine` API;
  the hook reads the `StreamReader` asynchronously itself.
  With the default `RestrictInheritedHandles = true`,
  only the three standard IO pipe handles are inherited
  (`RestrictedProcess.cs:592-601`);
  a separate prompt pipe would require turning that option off or using the
  library's `StandardInput` pipe as the prompt-end pipe.
  The executor API `RestrictedProcessExecutor.ExecuteAsync` returns one
  `ProcessExecutionResult` after the child ends and is not a streaming output
  API (`RestrictedProcessExecutor.cs:70-160`).

## .NET target and PowerShell 7.7 loadability

- Project target:
  `src/RestrictedProcess/RestrictedProcess.csproj:1,4` declares `Microsoft.NET.Sdk` and
  `<TargetFrameworks>net8.0-windows;net10.0-windows</TargetFrameworks>`,
  with no `OutputType`,
  so it builds class-library assets for both targets.
  The published `2.0.0` `.nuspec` and package entries carry `lib/net8.0-windows7.0/RestrictedProcess.dll` and
  `lib/net10.0-windows7.0/RestrictedProcess.dll`.
  `README.md:11-12` states the library targets .NET 8 and .NET 10 on Windows.
  CI builds and tests the solution with .NET SDK `10.0.x`
  (`.github/workflows/ci.yml:18-35`);
  there is no `net11.0` target and no PowerShell test in CI.
- Host runtime:
  the repository prototype record records that the Windows guest ran `pwsh` 7.7.1 on .NET 11.0.1
  (`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:34-40,128-130`);
  Microsoft Learn `What's new in PowerShell 7.7` says PowerShell 7.7 is built on .NET 11,
  and the 7.7.1 release notes the .NET SDK 11.0.101 update
  (<https://learn.microsoft.com/en-us/powershell/scripting/whats-new/what-s-new-in-powershell-77>,
  <https://github.com/PowerShell/PowerShell/releases/tag/v7.7.1>,
  accessed 2026-12-20).
- Compatibility:
  Microsoft Learn `Target frameworks in SDK-style projects`,
  section `OS-specific TFMs`,
  lists `net10.0-windows` and `net11.0-windows` with the compatibility note that
  `net11.0-windows` is the subsequent version of `net10.0-windows`
  (<https://learn.microsoft.com/en-us/dotnet/standard/frameworks>,
  accessed 2026-12-20).
  Microsoft Learn `NuGet package compatibility rules` states that newer or more
  specific frameworks are compatible with older ones and gives `net9.0 is compatible with net8.0` as an example
  (<https://learn.microsoft.com/en-us/dotnet/standard/library-guidance/nuget-package-compatibility-rules>,
  accessed 2026-12-20).
  .NET 11 therefore consumes the package's `net10.0-windows7.0` asset,
  and the assembly is a plain managed Windows class library with only P/Invoke calls to system DLLs.
  PowerShell 7.7 on .NET 11 on Windows x64 can load it in principle.
- Dependency condition:
  the `net10.0-windows7.0` asset depends on `Microsoft.Extensions.Logging.Abstractions` `10.0.11`,
  which is not bundled in the `RestrictedProcess.NET` package;
  the NuGet package resolution supplies it and its
  `Microsoft.Extensions.DependencyInjection.Abstractions` `10.0.11` dependency.
  Whether the PowerShell 7.7 host already carries those assemblies was not verified;
  the hook must deploy or resolve them beside the library.
  The `net8.0-windows7.0` asset also declares `System.Text.Encoding.CodePages` `10.0.11`.
  Actual loading in `pwsh` 7.7.1 and a call to `RestrictedProcess` remain for the Windows guest validation task;
  no PowerShell load was run by this record.

## Tests and CI

- Test project:
  `src/RestrictedProcess.Tests/RestrictedProcess.Tests.csproj:1-24` is an
  executable test project targeting `net10.0-windows` with `UseWindowsForms` true,
  `Microsoft.CodeAnalysis.CSharp` `5.9.0`,
  `xunit.v3` `4.0.0`,
  `Xunit.StaFact` `4.0.23` and a project reference to the library.
  `xunit.runner.json` sets `parallelizeTestCollections` false and
  `maxParallelThreads` 1 because tests compile and start real processes and measure time and memory
  (`RestrictedProcess.Tests.csproj:34-40`).
- Job and containment tests:
  `JobAndTokenUnitTests.cs:49-62` checks that the hard limit flags always include
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`,
  and exclude job time,
  process time and per-process memory limits.
  `ExecutorContractTests.cs:338-360`
  (`NothingSurvivesAKilledRun`) runs a sleeping program under a one-second
  wall-clock limit and asserts no process with its name survives after the executor returns;
  this exercises the executor's kill path,
  not host exit or a child with grandchildren.
  `ExecutorContractTests.cs:391-411`
  (`ProcessorTimeCoversChildrenAsWellAsTheRootProcess`)
  sets `DisallowChildProcesses = false` and `ActiveProcessLimit = 4`,
  starts a launcher that starts a child burner,
  and asserts the child ran and its processor time appears in the job accounting.
  `RestrictedProcessSecurityTests.cs:86-108` asserts that by default a sandboxed program cannot start another process.
  No test starts a grandchild and verifies it ends when the host or job handle closes,
  no test kills the PowerShell host process,
  no test loads the assembly through PowerShell,
  and no test exercises the library under .NET 11.
- Other test files:
  `SandboxIsolationTests.cs`,
  `RestrictedProcessTests.cs`,
  `RestrictedProcessSecurityTests.cs`,
  `ClassificationTests.cs`,
  `CommandLineTests.cs`,
  `StandardProcessExecutorTests.cs` and `BaseExecutorsTestClass.cs` cover token,
  desktop,
  ACL,
  isolation,
  limits,
  output,
  encoding,
  classification,
  command-line quoting and non-sandboxed executor behaviour.
  `RestrictedProcess.Tests` holds 9 C# files and 2,839 lines by `wc -l`.
- CI:
  `.github/workflows/ci.yml` runs on pushes to `master` and pull requests to `master` on `windows-latest`;
  `setup-dotnet` installs `10.0.x`,
  `dotnet build src/RestrictedProcess.sln --configuration Release` runs,
  `dotnet test --solution src/RestrictedProcess.sln --configuration Release` runs,
  and the NuGet package artifact is uploaded
  (`ci.yml:1-41`).
  `.github/workflows/publish.yml` runs on a published release or manual dispatch with `dotnet-version: 10.0.x`,
  builds and tests,
  logs in to NuGet and pushes the package.
  The latest CI run at clone HEAD succeeded on 2026-08-25;
  no CI run on .NET 11 or PowerShell was found.
- Fuzzing,
  mutation and coverage:
  no fuzz target,
  mutation harness or coverage configuration was found in the repository tree
  or workflows.
- Source quality:
  the library source has 69 C# files and 6,904 lines by `wc -l` under `src/RestrictedProcess`.
  Nullable reference types are enabled and `LangVersion` is `latest`;
  `src/Rules.ruleset` and `src/stylecop.json` configure analyzers,
  and `StyleCop.Analyzers` is a private build-time reference.
  The job-object files are small and readable:
  `JobObject.cs` is 135 lines and `PrepareJobObject.cs` is 142 lines.
  Win32 failures during setup throw `SandboxException` naming the step
  and Win32 error;
  `Kill` and `Dispose` are idempotent and safe to call from threads.
  The library has a large sandbox surface beyond the job object,
  including restricted tokens,
  ACLs,
  desktops,
  AppContainer,
  mitigations and process accounting.

## Maintenance audit

- Issues created or updated in the last 12 months:
  the GitHub search for issues created since 2025-12-20 returned zero items;
  `GET /repos/NikolayIT/RestrictedProcess.NET/issues?state=all&per_page=100`
  returns only pull requests 1 through 6 and no standalone issue.
  With at most 20 items,
  all existing issue records were inspected;
  none exist.
  There is no stale unanswered bug,
  compatibility report or security report in the issue tracker.
- Pull-request sample:
  all six pull requests in the repository were inspected.
  PR 6 (`Bump log4net from 2.0.10 to 3.3.0`,
  dependabot[bot],
  opened 2026-04-14,
  closed 2026-08-25,
  unmerged) has one comment,
  the dependabot notification;
  no maintainer comment or review.
  PR 5 (dependabot,
  log4net bump) was merged by `NikolayIT` on 2021-01-30.
  PR 4 (`No more skipped unit tests`,
  `vladislav-karamfilov`,
  2019-12-25) and PR 3 (`Migrated to .NET Standard 2.0`,
  same author,
  2019-12-24) were merged by `NikolayIT` with no comments and no submitted reviews.
  PR 2 (`ported to .net core 3.0`,
  `smfabrar`,
  opened 2019-11-05,
  closed 2019-12-24,
  unmerged) has two comments and no review.
  PR 1 (`Improvements of StandardProcessExecutor`,
  `vladislav-karamfilov`,
  2015-12-07/08) was merged by `NikolayIT` with no comments and no submitted reviews.
  All pulls report zero submitted reviews.
- Maintainer concentration and commits:
  the commits API sample of 100 returns 46 commits:
  `NikolayIT` 41,
  `vladislav-karamfilov` 4 and `dependabot[bot]` 1.
  The current work is concentrated in one maintainer;
  the only external human contributions are the 2015 and 2019 pull requests.
- Releases,
  publish and maintenance merges:
  the latest GitHub release is `Version 2.0` on 2026-08-25T14:57:17Z;
  NuGet `2.0.0` was published on 2026-08-25T15:14:55Z;
  the previous release is `1.0` from 2020-11-15.
  The repository has no changelog file.
  Commits after the `2.0` tag are workflow fixes and documentation/test cleanup;
  the production library source is the same at tag `2.0`,
  package commit `91edee1865fc` and clone HEAD.
  No maintenance merge after the 2.0 release has reached a newer release.
- Classification:
  one maintainer with an active 2.0 release and NuGet publish in August 2026,
  no issue tracker activity,
  no submitted reviews,
  and low-signal tracker activity.
  It is not abandoned;
  the last release and test/CI activity are recent,
  and the repository is not archived.
  The zero issue count and absence of external issue support are soft evidence
  for C7,
  not a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for the later Windows guest validation task.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is an inspectable C# .NET class-library assembly with `net8.0-windows` and `net10.0-windows` assets;
  PowerShell 7.7 on .NET 11 can load the `net10.0-windows7.0` asset in principle,
  subject to resolving its MIT NuGet dependencies.
- Licence,
  provenance and repository policy:
  pass at H4.
  MIT is compatible with `LGPL-3.0-or-later`;
  the source is public and inspectable;
  the published NuGet `2.0.0` package records source commit
  `91edee1865fc240f5c208b07762f3f357ec16455` and maps to tag `2.0` production source;
  its only runtime dependencies are MIT Microsoft packages;
  no prebuilt native artifact exists.
  This is a hook-loaded .NET library,
  not a Rust dependency for `rust-catalog.toml`.
- Source and security inspectability:
  pass for the targeted read.
  The job-object implementation is small readable C# over `kernel32.dll` P/Invoke;
  the sandbox surface is larger than the job-only responsibility but is public,
  documented and tested;
  no network,
  credential or parser boundary is in the library.
  No security defect was found in the read source.
  The candidate's larger sandbox feature set remains to be weighed in C4/C5
  after validation,
  and its defaults must be relaxed for a worker that runs `git`.
- Required platform and reproducible validation path:
  pass at targeted source evidence.
  Windows x86-64 is the target platform,
  the library targets Windows TFMs,
  CI builds and tests on `windows-latest` with .NET 10,
  and the .NET 11 PowerShell 7.7 runtime consumes `net10.0-windows` assets.
  Windows runtime behaviour and PowerShell loading remain unverified until the guest validation task.
- Constraints H1 and H2:
  pass at targeted source evidence.
  The job is created before the child,
  always sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  attaches the child at creation through `PROC_THREAD_ATTRIBUTE_JOB_LIST`
  with a suspended-process `AssignProcessToJobObject` fallback,
  sets no breakaway flag,
  and closes or terminates the job through `Dispose` and `Kill`.
  The job handle lives in the PowerShell hook process that constructs `RestrictedProcess`;
  host exit or kill closes its last handle and terminates the tree under the documented Win32 close semantics.
  The worker is a child started by the library under the hook.
  With default options the child cannot start its own children because
  `DisallowChildProcesses = true` and `ActiveProcessLimit = 1`;
  the hook must set those options for the worker to run `git`,
  and the tests show the options permit a child inside the job.
  The coupling that omits the desktop-app breakaway block when
  `DisallowChildProcesses = false` is a set of worker-launch details to validate.
- Constraint H3:
  pass at library level.
  The library stores no process number for ending and changes no shell job control;
  it holds the job handle and ends through `Kill` or `Dispose`.
  The hook must dispose each prompt's `RestrictedProcess` to keep no process between prompts.
- Constraint H5:
  the library starts the worker itself as a child and can serve one worker per prompt without an extra process,
  but it changes the shell integration:
  the hook must use `RestrictedProcess` or `RestrictedProcessExecutor` instead of `System.Diagnostics.Process`,
  must read the exposed `StandardOutput`/`StandardError` streams asynchronously
  because there is no `OutputDataReceived` event,
  must choose options that allow child processes and the worker's file and environment access,
  and must decide how the prompt-end pipe is carried through `StandardInput` or inherited handles.
  It also cannot adopt the caller or an already-started worker:
  it contains only children it starts.
  These are shell changes the owner must be told about before adoption and items for the Windows guest validation;
  they are not an extra supervisor process and do not prove a hard-gate failure.
- Validation items for the Windows guest:
  load the `net10.0-windows7.0` assembly in `pwsh` 7.7.1 on Windows x86-64 with its dependencies resolved;
  start one worker per prompt through `RestrictedProcess`;
  choose and verify options for `DisallowChildProcesses`,
  `ActiveProcessLimit`,
  `TokenLevel`,
  `IntegrityLevel`,
  `ScrubEnvironment`,
  `UseAlternateDesktop`,
  `WritableDirectories` and priority so `git` and its children run;
  exercise complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C and new prompt;
  verify worker,
  `git` children and grandchildren end on prompt end;
  verify the tree ends when the PowerShell host exits or is killed;
  verify the prompt-end pipe route and asynchronous output reading;
  confirm the coupled desktop-app breakaway setting and the effect of the `ActiveProcessLimit` cap;
  confirm nested job behaviour in the owner's terminal process tree.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  NuGet install,
  PowerShell load or Windows guest run of `RestrictedProcess.NET`.
  The external execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest was started by this run.
  Claims about job-object close behaviour rest on the source and the Microsoft documentation cited in the vet report,
  not on a fresh runtime test here.
- The clone is shallow and lives under the run scratch folder and expires;
  every citation names the upstream repository path and commit instead of a scratch path.
- PowerShell 7.7 loading of the `net10.0-windows7.0` assembly was not executed;
  the loadability conclusion rests on the project target,
  the published package entries,
  the repository prototype runtime record and Microsoft compatibility documentation.
  Whether PowerShell 7.7 already carries `Microsoft.Extensions.Logging.Abstractions` `10.0.11` was not verified.
- The source file hashes cover the files cited in this record;
  the rest of the tree was read without recording separate hashes.
- The maintenance sample covers all existing issues and pull requests
  (six pull requests,
  zero issues) and the API's recent commit sample,
  not every commit in history individually.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.

[vet-report]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
[async-prompt-design]: ../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
