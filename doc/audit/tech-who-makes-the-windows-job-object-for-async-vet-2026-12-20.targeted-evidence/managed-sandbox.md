# Targeted source evidence: `ManagedSandbox`

Unapproved and non-final.
This is one candidate's targeted source evidence record for [the Windows job-object vet report][vet-report].
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `ManagedSandbox`,
  source repository [`ificator/ManagedSandbox`][repo],
  default branch `master`,
  commit `7148573d4489160b1310aebc848af4a1eba3ff46`,
  commit date 2019-10-05T15:13:35-07:00 (2019-10-05T22:13:35Z),
  assembly version `1.0.0.0` from `src/Properties/AssemblyInfo.cs:29-30`.
  The repository has no tags,
  no GitHub releases and no published NuGet package.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`][skill] at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`][design],
  sections `When a prompt starts and ends` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through P/Invoke to `kernel32.dll`,
  `advapi32.dll`,
  `user32.dll` and `userenv.dll`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:19:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64
  (`Linux 7.3.9-2-cachyos x86_64`).
- What was done and checked:
  cloned the repository at the recorded commit with
  `gh repo clone ificator/ManagedSandbox <scratch>/ManagedSandbox -- --depth 1`
  in a capped `systemd-run --user --scope` cgroup under the run scratch folder;
  verified the clone HEAD is the recorded commit;
  read the full repository tree,
  `LICENSE`,
  `README.md`,
  `ManagedSandbox.sln`,
  `src/ManagedSandbox.csproj`,
  `src/packages.config`,
  `test/ManagedSandboxTest.csproj`,
  `test/packages.config`,
  `test/Program.cs`,
  `src/JobObject/JobObject.cs`,
  `src/JobObject/JobObjectProtection.cs`,
  `src/SandboxedProcess.cs`,
  `src/IProtection.cs`,
  `src/SandboxException.cs`,
  `src/DisposalEscrow.cs`,
  `src/ManagedSandboxServiceCollectionExtensions.cs`,
  `src/Native/Methods.cs`,
  `src/Native/Enums.cs`,
  `src/Native/Structs.cs`,
  `src/Native/Constants.cs`,
  `src/Native/Classes.cs`,
  the safe-handle wrappers,
  the tracing classes,
  the desktop,
  AppContainer,
  restricted-token and security sources,
  `src/Properties/AssemblyInfo.cs` and the test `AssemblyInfo.cs`;
  queried GitHub APIs for repository metadata,
  branches,
  tags,
  releases,
  commits,
  issues,
  pull requests,
  pull-request comments,
  pull-request reviews,
  pull-request commits and contributors;
  queried NuGet flat-container and search endpoints for a published package;
  read the dependency nuspec and its licence URL;
  read Microsoft Learn pages on `.NET Framework compatibility mode`,
  `.NET Framework technologies unavailable on .NET`,
  portable PowerShell modules,
  choosing a PowerShell NuGet package
  and PowerShell 7.x differences;
  read PowerShell `v7.7.1` `global.json` and `System.Management.Automation.csproj`;
  ran no candidate code,
  build,
  test,
  binary,
  script or Windows guest.
- What is open:
  Windows runtime behaviour and PowerShell 7.7 assembly loading were not executed;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Candidate and revision

- Candidate identity:
  `ificator/ManagedSandbox`,
  a C# class library whose README describes a managed sandbox with
  `SandboxedProcess` and four protection implementations:
  AppContainer,
  desktop,
  job object and restricted token
  (`README.md:1-30`).
- Repository metadata from `gh api repos/ificator/ManagedSandbox` on 2026-12-20:
  created 2019-04-23T21:16:55Z,
  updated 2025-11-27T23:30:04Z,
  pushed 2019-10-05T22:13:39Z,
  default branch `master`,
  detected licence `MIT`,
  not archived,
  not disabled,
  `has_issues` false,
  `has_wiki` false,
  nine stars,
  one fork,
  zero open issues.
- Branch and revision:
  `gh api repos/ificator/ManagedSandbox/branches` returned only `master`
  at commit `7148573d4489160b1310aebc848af4a1eba3ff46`.
  Tags and releases APIs returned no entries.
- Commit history:
  `gh api repos/ificator/ManagedSandbox/commits?per_page=100` returned ten commits dated 2019-04-23 to 2019-10-05,
  all authored by `ificator`;
  the head is the merge of pull request 1,
  `Merge pull request #1 from ificator/user/ificator/initial`.
  A query with `since=2025-12-20T00:00:00Z` returned no commits.
  The contributors API returned only `ificator` with ten contributions.
- Deployment record:
  the repository has no `obj` or `bin` artifact,
  no `packages` directory,
  no release asset and no build script.
  The NuGet flat-container index for `managedsandbox` and `managed-sandbox` both returned HTTP 404 on 2026-12-20;
  a NuGet search for `ManagedSandbox` returned no package by that name.
- Licence:
  `LICENSE` is the MIT License text,
  copyright 2019 ificator,
  SHA-256 `8dbb7ea479ff4c7de512242fe2f827f926c3468eb0262e4d7d9205ec65004d8c`.
  Every inspected C# source file carries the same MIT header.
- Source file checksums from the clone:
  `src/ManagedSandbox.csproj` `0367e23273d1ad6502c294cb0aea4b2c5dcd4f97490658f9f318d4037470c034`;
  `src/packages.config` `c86837bb69988584590bb648d5ee0178093c3fe22b050dee8b75795c859c3ae2`;
  `src/JobObject/JobObject.cs` `c7103ed04532075dfb4a07e63b5c9fc20bff594804720c167dfd73522c6bc685`;
  `src/JobObject/JobObjectProtection.cs` `f5951b7f89163f77136276048249e7946e36d6f71678446b633deb5b7d536083`;
  `src/SandboxedProcess.cs` `08278a68adcb7a5e1400ba6c0ff0d88da94afe95db489e85bacf52c235691d2c`;
  `src/Native/Methods.cs` `4df7ca5e2b6cf2958354e241d1a6af2c121cfbc2eb088427972f01a5803b0be4`;
  `src/Native/Enums.cs` `a07cd4b871d2ad9e067a912acf30c6c73516c83c3fba50a2bd2a01f35e5b6167`;
  `src/Native/Structs.cs` `2493e00f86d0053bcf5644ca7fbd1545febf3d2993d805b1e1114388486e6a36`;
  `test/ManagedSandboxTest.csproj` `785067586b252f437f75f23b7fd2b8b8f77e8c97249402ac13b2083972816eac`;
  `test/Program.cs` `626257081c20bfb75756e4dd6fd8bea25793aa48b23cafdea44dc2c02158b7f4`;
  `README.md` `1680eaf50483f36f90245ad8e75729f7c42a0419cb6f95287e1d29e6ebea0783`.

## Licence and dependency surface

- Licence:
  MIT at `LICENSE:1-21` and in each source-file header.
  MIT is permissive and compatible with the repository's `LGPL-3.0-or-later` output for H4.
- Production package dependencies:
  `src/packages.config:1-4` declares one package,
  `Microsoft.Extensions.DependencyInjection.Abstractions` version `2.2.0`,
  `targetFramework="net472"`.
  `src/ManagedSandbox.csproj:37-39` references that package's
  `lib/netstandard2.0/Microsoft.Extensions.DependencyInjection.Abstractions.dll`.
- Dependency metadata:
  the NuGet nuspec for `Microsoft.Extensions.DependencyInjection.Abstractions`
  `2.2.0` has one empty dependency group for `.NETStandard2.0`,
  so it adds no transitive package on the netstandard2.0 asset;
  its repository metadata names `https://github.com/aspnet/Extensions` branch `release/2.2`
  at commit `9bc79b2f25a3724376d7af19617c33749a30ea3a`;
  its `licenseUrl` points at the AspNetCore 2.0.0 `LICENSE.txt`,
  which is Apache License 2.0 text.
  Apache-2.0 is compatible with `LGPL-3.0-or-later`.
- Test-project package dependencies:
  `test/packages.config:1-5` adds `Microsoft.Extensions.DependencyInjection` version `2.2.0`
  and the same abstractions package.
  The implementation package depends on `Microsoft.Extensions.DependencyInjection.Abstractions` `2.2.0`
  for its net461,
  netcoreapp2.0 and netstandard2.0 groups.
- Framework references:
  `src/ManagedSandbox.csproj:40-47` references `System`,
  `System.Core`,
  `System.Xml.Linq`,
  `System.Data.DataSetExtensions`,
  `Microsoft.CSharp`,
  `System.Data`,
  `System.Net.Http` and `System.Xml`.
- Native and generated artifacts:
  the repository holds no `.dll`,
  `.exe`,
  native library,
  generated source,
  package archive or downloaded artifact.
  Native Win32 declarations are hand-written in `src/Native/Methods.cs`,
  `src/Native/Enums.cs` and `src/Native/Structs.cs`.
  No lifecycle script,
  build script,
  NuGet `.targets` or `.props` file exists.
- Provenance note:
  `README.md:6-12` names MalwareTech's AppContainerSandbox,
  pinvoke.net and three David LeBlanc sandboxing articles as the resources used to write the code.
  No third-party source file or third-party licence file is vendored.
  The repository contains only the project's own MIT source and its
  Apache-2.0 Microsoft dependency declared through NuGet.

## Production source: job creation, kill-on-close and assignment

### Job creation and limits

`src/JobObject/JobObject.cs:52-78` creates a job and configures limits:

```csharp
// ManagedSandbox@7148573d4489:src/JobObject/JobObject.cs:52-77
public static JobObject CreateOrOpenJobObject(ITracer tracer, string jobObjectName)
{
    tracer.Trace(nameof(JobObject), "Creating job object '{0}'", jobObjectName);
    IntPtr unsafeJobObjectHandle = Methods.CreateJobObject(null /* lpJobAttributes */, jobObjectName);
    if (unsafeJobObjectHandle == IntPtr.Zero)
    {
        throw
            new SandboxException(
                $"Unable to create or open job object '{jobObjectName}'",
                new Win32Exception());
    }

    var jobObject = new JobObject(tracer, unsafeJobObjectHandle, true /* ownsHandle */);

    try
    {
        jobObject.SetLimits();
        jobObject.SetUiRestrictions();
    }
    catch
    {
        jobObject.Dispose();
        throw;
    }

    return jobObject;
}
```

- `CreateJobObject` is declared at `src/Native/Methods.cs:257-260` with `lpJobAttributes` and `lpName`;
  `CreateOrOpenJobObject` passes null attributes and the supplied name,
  so an unnamed job receives a non-inheritable handle by the documented
  `CreateJobObject` behaviour already cited in the vet report.
- `SetLimits` at `src/JobObject/JobObject.cs:103-154` defaults
  `limitFlags` to `JOB_OBJECT_LIMIT_FLAGS.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`:

```csharp
// ManagedSandbox@7148573d4489:src/JobObject/JobObject.cs:103-117,142-152
public void SetLimits(
    uint? activeProcessLimit = null,
    ulong? jobMemoryLimitInBytes = null,
    JOB_OBJECT_LIMIT_FLAGS limitFlags = JOB_OBJECT_LIMIT_FLAGS.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    ulong? processMemoryLimitInBytes = null)
{
    this.tracer.Trace(nameof(JobObject), "Setting limits");

    var extendedLimitInformation = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION
    {
        BasicLimitInformation =
        {
            LimitFlags = limitFlags,
        },
    };
    // ...
    if (!Methods.SetInformationJobObject(
            this.handle,
            JOB_OBJECT_INFO_CLASS.JobObjectExtendedLimitInformation,
            nativeExtendedLimitInformation.DangerousGetHandle(),
            nativeExtendedLimitInformation.Size))
    {
        throw
            new SandboxException(
                "Unable to set job object limit information",
                new Win32Exception());
    }
}
```

- The flag value is defined at `src/Native/Enums.cs:472` as `0x00002000`,
  and the information class `JobObjectExtendedLimitInformation` is `9` at `src/Native/Enums.cs:318`.
- The structure layouts used by `SetInformationJobObject` are
  `JOBOBJECT_BASIC_LIMIT_INFORMATION` at `src/Native/Structs.cs:73-151`,
  `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` at `src/Native/Structs.cs:169-203` and
  `JOBOBJECT_BASIC_UI_RESTRICTIONS` at `src/Native/Structs.cs:157-163`.
  `SetLimits` writes `LimitFlags` into the basic-limit field of the
  extended structure before `Marshal.StructureToPtr` at lines 138-140,
  so the flags sent to Win32 are not zero.
- `CreateOrOpenJobObject` also calls `SetUiRestrictions()` with no argument.
  `SetUiRestrictions` at `src/JobObject/JobObject.cs:160-188` defaults to `JOB_OBJECT_UILIMIT_FLAGS.ALL`,
  which `src/Native/Enums.cs:484` defines
  as `0x000000FF`.
  The created job therefore carries UI restrictions not requested by the `async-prompt` design.
- No breakaway flag is set by the default `SetLimits` call.
  `JOB_OBJECT_LIMIT_BREAKAWAY_OK` and `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` exist in the enum at
  `src/Native/Enums.cs:454,465` but the default flag is only kill-on-close.
- The job handle is held by `JobObject`,
  a `SafeHandleZeroOrMinusOneIsInvalid` subclass at `src/JobObject/JobObject.cs:35-44`.
  `ReleaseHandle` at `src/JobObject/JobObject.cs:190-204` calls `Methods.CloseHandle(this.handle)`.
  No source file calls `TerminateJobObject`;
  a text search for `TerminateJobObject` found no match.
  Termination relies on closing the last job handle with kill-on-close set.

### Process assignment and containment scope

- `JobObjectProtection` at `src/JobObject/JobObjectProtection.cs:33-51` creates the job in its
  constructor and assigns the process passed to `ModifyProcess`:

```csharp
// ManagedSandbox@7148573d4489:src/JobObject/JobObjectProtection.cs:33-51
public JobObjectProtection(ITracer tracer)
{
    this.JobObject = JobObject.CreateOrOpenJobObject(tracer, jobObjectName: null);
}

public JobObject JobObject { get; }

public void Dispose()
{
    this.JobObject.Dispose();
}

public void ModifyProcess(Process process)
{
    this.JobObject.AssignProcess(process);
}
```

- `JobObject.AssignProcess` at `src/JobObject/JobObject.cs:84-94` calls
  `Methods.AssignProcessToJobObject(this.handle, process.Handle)` at line 87;
  the P/Invoke declaration is at `src/Native/Methods.cs:107-109`.
- `JobObjectProtection.ModifyStartup` at `src/JobObject/JobObjectProtection.cs:53-55` is empty.
  None of the other protection implementations adds `CREATE_SUSPENDED`:
  `DesktopProtection.ModifyStartup` only sets the desktop name,
  `AppContainerProtection.ModifyStartup` sets the attribute list,
  and `RestrictedProcessProtection.ModifyStartup` is empty.
- `SandboxedProcess.Start` at `src/SandboxedProcess.cs:68-169` starts a child with `CreateProcessAsUser`:

```csharp
// ManagedSandbox@7148573d4489:src/SandboxedProcess.cs:96-108,122-154
CREATE_PROCESS_FLAGS createProcessFlags = CREATE_PROCESS_FLAGS.NONE;

foreach (IProtection protection in this.protections)
{
    protection.ModifyStartup(ref startupInfo, ref createProcessFlags);
}

// Make sure extended startupinfo flag is set.
createProcessFlags |= CREATE_PROCESS_FLAGS.EXTENDED_STARTUPINFO_PRESENT;
// ...
if (!Methods.CreateProcessAsUser(
        processToken,
        applicationName: null,
        commandLine: quotedFileName + " " + processStartInfo.Arguments,
        pProcessAttributes: null,
        pThreadAttributes: null,
        bInheritHandles: false,
        dwCreationFlags: createProcessFlags,
        pEnvironment: IntPtr.Zero,
        currentDirectory: null,
        ref startupInfo,
        out processInfo))
// ...
this.process = Process.GetProcessById(processInfo.dwProcessId);
// ...
foreach (IProtection protection in this.protections)
{
    protection.ModifyProcess(this.process);
}
// ...
Methods.ResumeThread(processInfo.hThread);
```

- `CREATE_SUSPENDED` is defined at `src/Native/Enums.cs:57` but is never added to `createProcessFlags`.
  The child therefore runs from `CreateProcessAsUser` return until `ModifyProcess` calls `AssignProcessToJobObject`.
  A descendant created in that interval is not enrolled in the job.
  The unconditional `ResumeThread` at `src/SandboxedProcess.cs:154` runs on a thread that was not created suspended.
- `PROC_THREAD_ATTRIBUTES` at `src/Native/Enums.cs:529-534` defines only `PARENT_PROCESS`,
  `HANDLE_LIST` and `SECURITY_CAPABILITIES`.
  No creation-time job-list attribute is declared or used.
- Containment scope:
  the library contains only processes passed to `JobObject.AssignProcess(Process)` or started by `SandboxedProcess`.
  `SandboxedProcess` assigns only the child it starts at line 149.
  `JobObject` has no current-process helper and no self-assignment method;
  `AssignProcess` takes a `Process` object,
  so a caller could pass `Process.GetCurrentProcess()` itself,
  but the library never does that and its documented `SandboxedProcess` path never enrolls the caller.
- `SandboxedProcess.Start` uses only `ProcessStartInfo.FileName` and
  `ProcessStartInfo.Arguments` at `src/SandboxedProcess.cs:110-125`.
  It passes `bInheritHandles: false` and leaves the `STARTUPINFOEX` standard handles unset,
  so it cannot redirect the child's standard output
  or standard error for `BeginOutputReadLine()`.
  `ProcessStartInfo` output,
  input,
  working-directory,
  environment,
  window and shell-execute properties are ignored.

### Prompt end, host exit and host kill

- At prompt end the caller can dispose `SandboxedProcess` or the `JobObjectProtection` or `JobObject`.
  `SandboxedProcess.Dispose` at `src/SandboxedProcess.cs:177-217` first calls
  `this.process.Kill()` and `WaitForExit(1000)` at lines 194-195,
  then closes the process at line 202,
  then disposes every protection at lines 208-211.
  `JobObjectProtection.Dispose` disposes the job,
  which closes the handle.
- With kill-on-close set,
  closing the last job handle ends the job's
  associated processes by the documented Win32 behaviour already cited in the vet report.
  The library itself has no pipe watcher,
  no prompt lifecycle handler and no `TerminateJobObject` call;
  the PowerShell hook must own the per-prompt job lifetime,
  the design's pipe,
  and the close or dispose at prompt end.
- When the PowerShell host exits or is killed,
  the job handle held by the host or hook process is closed by the kernel.
  With kill-on-close set,
  that closes the job and ends processes already associated with it.
  Processes spawned in the start-to-assignment interval before
  `AssignProcessToJobObject` are outside the job and are not ended by that close.
- The library's documented `SandboxedProcess` entry point starts a child
  itself and cannot provide the design's redirected asynchronous output.
  A hook that needs the design's `.NET Process` plus `BeginOutputReadLine`
  route can instead use the public `JobObject.CreateOrOpenJobObject` with `NullTracer`,
  start the worker itself,
  and call `AssignProcess` on it.
  That route still has the start-to-assignment interval and the default UI restrictions.

### Error handling and source quality

- Win32 calls check return values and throw `SandboxException` with `Win32Exception`;
  `CreateOrOpenJobObject` disposes the job on a failed
  limit or UI-restriction call at `src/JobObject/JobObject.cs:71-75`.
  `SandboxException` maps four Win32 errors to HResult values at `src/SandboxException.cs:54-64`.
- `SandboxedProcess.Dispose` has an empty catch around process kill and wait at `src/SandboxedProcess.cs:197-199`,
  with a comment saying the job handle release will terminate the process anyway.
- The source is old-style C# with `LangVersion` 7.1 in Release at `src/ManagedSandbox.csproj:34`,
  no nullable reference types,
  no analyzers and no lint configuration.
  The largest files are hand-written Win32 declarations:
  `src/Native/Enums.cs` is 822 lines,
  `src/Native/Methods.cs` is 753 lines and `src/Native/Structs.cs` is 491 lines.
  `src/Native/Methods.cs:724` carries a `TODO: Hint of lifetime` comment,
  and `src/Native/SafeSecurityIdentifier.cs:45` carries a `BUGBUG` comment.
- `README.md:17-24` shows a static `SandboxedProcess.Start(path, params IProtection[])` call.
  The actual source at `src/SandboxedProcess.cs:47-51,68` has an instance
  constructor taking `IEnumerable<IProtection>` and `ITracer` and an instance `Start(ProcessStartInfo)` method.
  The README usage example does not match the compiled API.

## .NET target and PowerShell 7.7 loadability

- Target framework from the project files:
  `src/ManagedSandbox.csproj:8,12` declares `<OutputType>Library</OutputType>` and
  `<TargetFrameworkVersion>v4.7.2</TargetFrameworkVersion>`.
  The project is an old-style MSBuild project with `ToolsVersion="15.0"` and `Microsoft.CSharp.targets` at line 87,
  not an SDK-style project.
- Test project target:
  `test/ManagedSandboxTest.csproj:8,11` declares `<OutputType>Exe</OutputType>` and
  `<TargetFrameworkVersion>v4.7.2</TargetFrameworkVersion>`.
- No modern target exists:
  no `TargetFramework` or `TargetFrameworks` property,
  no `netstandard`,
  `netcoreapp` or `net11` target,
  no `Microsoft.NET.Sdk`,
  and no `Directory.Build.props`.
  `src/packages.config` uses the old `packages.config` format.
- Project excerpt:

```xml
<!-- ManagedSandbox@7148573d4489:src/ManagedSandbox.csproj:1-15,36-39,87 -->
<Project ToolsVersion="15.0" xmlns="http://schemas.microsoft.com/developer/msbuild/2003">
  <Import Project="$(MSBuildExtensionsPath)\$(MSBuildToolsVersion)\Microsoft.Common.props" Condition="Exists('$(MSBuildExtensionsPath)\$(MSBuildToolsVersion)\Microsoft.Common.props')" />
  <PropertyGroup>
    <Configuration Condition=" '$(Configuration)' == '' ">Debug</Configuration>
    <Platform Condition=" '$(Platform)' == '' ">AnyCPU</Platform>
    <ProjectGuid>{368645D3-609D-4519-98B9-67392A28C6E7}</ProjectGuid>
    <OutputType>Library</OutputType>
    <AppDesignerFolder>Properties</AppDesignerFolder>
    <RootNamespace>ManagedSandbox</RootNamespace>
    <AssemblyName>ManagedSandbox</AssemblyName>
    <TargetFrameworkVersion>v4.7.2</TargetFrameworkVersion>
    <FileAlignment>512</FileAlignment>
    <Deterministic>true</Deterministic>
  </PropertyGroup>
  <ItemGroup>
    <Reference Include="Microsoft.Extensions.DependencyInjection.Abstractions, Version=2.2.0.0, Culture=neutral, PublicKeyToken=adb9793829ddae60, processorArchitecture=MSIL">
      <HintPath>..\packages\Microsoft.Extensions.DependencyInjection.Abstractions.2.2.0\lib\netstandard2.0\Microsoft.Extensions.DependencyInjection.Abstractions.dll</HintPath>
    </Reference>
    <Reference Include="System" />
  <Import Project="$(MSBuildToolsPath)\Microsoft.CSharp.targets" />
```

- Host runtime:
  Microsoft Learn `Differences between Windows PowerShell 5.1 and PowerShell 7.x`
  states `PowerShell 7.7 - Built on .NET 11.0.100-preview.4`
  ([differences][differences],
  section `.NET Framework vs .NET Core`).
  PowerShell repository tag `v7.7.1` has `global.json` setting the SDK to `11.0.100` ([global.json][pwsh-global]);
  the repository's prototype record records `pwsh` 7.7.1 and `.NET` 11.0.1 in the Windows guest
  (`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:34-40,128-130,3713`).
- Compatibility mode:
  Microsoft Learn `Analyze your dependencies to port code from .NET Framework to .NET`
  states that the .NET Framework compatibility mode introduced with .NET Standard 2.0
  "allows .NET Standard and .NET Core projects to reference .NET Framework libraries",
  and that referencing .NET Framework libraries "doesn't work for all projects",
  depends on which .NET Framework APIs were used and whether they are supported by the target framework,
  and that projects should be tested at runtime
  ([compatibility mode][compat-mode],
  section `.NET Framework compatibility mode`).
- PowerShell loading path:
  Microsoft Learn `Portable Modules`,
  section `.NET Standard Library`,
  states that it is not required to target .NET Standard for a module to
  work with both Windows PowerShell and PowerShell Core
  "as long as you use compatible APIs",
  and that targeting .NET Framework 4.6.1 works with PowerShell Core 6
  without recompilation when the module does not use APIs outside .NET Standard 2.0
  ([portable modules][portable]).
  Microsoft Learn `Choosing the right PowerShell NuGet package for your .NET project`
  states that PowerShell 6 and higher provides its own shim assemblies for
  type forwarding from .NET Framework 4.6.1 and higher to .NET Core,
  and that a module built for `net461` can load and run when it uses only APIs that exist in .NET Core
  ([PowerShell NuGet packages][choose-nuget],
  section `PowerShellStandard.Library`).
- Unavailable technologies:
  Microsoft Learn `.NET Framework technologies unavailable on .NET` lists AppDomains,
  remoting,
  code access security,
  security transparency,
  `System.EnterpriseServices`,
  Workflow Foundation,
  some reflection emit APIs,
  multi-module assemblies and XSLT script blocks
  ([unavailable technologies][unavailable]).
  The inspected source uses none of those.
- API surface check:
  the managed APIs used by the library are `System.Diagnostics.Process`,
  `System.Security.Principal.WindowsIdentity`,
  `System.Security.Principal.SecurityIdentifier`,
  `System.Security.AccessControl.NativeObjectSecurity`,
  `System.Security.AccessControl.RawSecurityDescriptor`,
  `System.Runtime.InteropServices.Marshal`,
  `Microsoft.Win32.SafeHandles` and `Microsoft.Extensions.DependencyInjection.Abstractions`.
  `Process.Close` applies to .NET 11
  ([Process.Close][process-close]).
  `NativeObjectSecurity` constructors apply to .NET 11
  ([NativeObjectSecurity][native-security]).
  PowerShell 7.7's own source uses `System.Security.AccessControl` and
  `WindowsIdentity` (`src/System.Management.Automation/namespaces/RegistrySecurity.cs`,
  `src/System.Management.Automation/engine/Utils.cs`,
  `src/System.Management.Automation/engine/remoting/fanin/PSPrincipal.cs`),
  and its `System.Management.Automation.csproj` at tag `v7.7.1` references
  Windows security packages for Windows builds.
  The `Microsoft.Extensions.DependencyInjection.Abstractions` 2.2.0 asset targets `netstandard2.0`,
  which .NET 11 implements.
- Loadability assessment:
  PowerShell 7.7 runs on .NET 11 and `Add-Type -Path` can load an assembly from a path.
  The project files target only .NET Framework 4.7.2,
  which is higher than the `net461` floor named in the PowerShell loading
  guidance and is compatible with .NET Standard 2.0,
  and the inspected APIs are available on .NET 11 on Windows.
  The library is therefore loadable in principle by PowerShell 7.7 on Windows x64,
  subject to the compatibility-mode caveat that Microsoft says to test at runtime.
  The actual `ManagedSandbox.dll` load in `pwsh` 7.7.1 and resolution of its
  `Microsoft.Extensions.DependencyInjection.Abstractions` 2.2.0 reference were not executed by this record.
  The hook would need that dependency DLL deployed if it touches the dependency-injection extension type.
  The project itself provides no modern target and no compatibility test.

## Tests and CI

- Test project:
  `test/ManagedSandboxTest.csproj:8,11` builds a .NET Framework 4.7.2
  console executable that references `src/ManagedSandbox.csproj` at
  lines 63-66 and `Microsoft.Extensions.DependencyInjection` at lines 39-44.
- Test harness:
  `test/Program.cs:35-94` is an interactive manual program.
  It parses command-line switches for AppContainer,
  desktop,
  job object and restricted token at lines 141-181.
  In the host branch it builds a service collection,
  registers the selected protection,
  starts itself with `-insandbox` and waits for exit at lines 78-85.
  In the sandbox branch it prints a message asking the user to inspect the
  process in Process Explorer and press a key at lines 41-45.
  There are no assertions,
  no test framework package,
  no automated runner,
  no job-object termination assertion and no descendant-process check.
  The AppContainer path calls `icacls.exe` at lines 114-118 and 132-136.
- CI:
  no `.github` directory,
  no workflow file,
  no `appveyor.yml`,
  `azure-pipelines.yml`,
  `.travis.yml` or other CI configuration exists in the repository tree.
  No build badge,
  coverage configuration or published coverage report exists.
  Fuzzing and mutation:
  no fuzzing target,
  mutation configuration or related script exists.

## Maintenance sample and provenance

- Maintenance sample scope:
  the tracker has issues disabled (`has_issues` false);
  `gh api repos/ificator/ManagedSandbox/issues?state=all&per_page=100` returned only pull request 1.
  A `since=2025-12-20T00:00:00Z` query returned no issues or commits.
- Pull-request sample:
  `gh api repos/ificator/ManagedSandbox/pulls?state=all&per_page=100&sort=updated&direction=desc`
  returned pull request 1,
  `User/ificator/initial`,
  opened by `ificator` at 2019-10-05T22:13:30Z,
  merged by `ificator` at 2019-10-05T22:13:36Z,
  covering eight commits from 2019-04-24 to 2019-10-05.
  The review and review-comment endpoints returned no entries,
  and the issue-comment endpoint returned no entries.
  The pull request is self-authored,
  self-merged and unreviewed.
- Maintainer concentration:
  the contributors API returns only `ificator`,
  with ten contributions.
  There is no second maintainer or external reviewer in the sample.
- Releases and publishing:
  the releases API returned no entries;
  the tags API returned no entries;
  no NuGet package is published under the candidate name.
  There is no changelog.
- Assessment:
  the repository has had no commits,
  releases,
  tags,
  pull requests or issues since 2019-10-05,
  and its tracker is disabled.
  That is an abandoned or effectively unmaintained project by the skill's maintenance distinctions,
  with low signal rather than health.
  Maintenance is not a screening hard-gate failure;
  it remains a soft-evidence concern for finalist evaluation.

## Commands run and results

Every command ran from `/home/user/Monochromatic` or the named clone directory on Linux x86-64 unless stated.
Non-trivial commands ran in capped `systemd-run --user --scope` cgroups
with `--slice=agent-work.slice` and `--expand-environment=no`;
the read-only source and API commands below exited with status zero unless noted.
Elapsed times were not recorded for the read-only commands.

- Scratch folder:
  `mkdir --parents /home/user/temp/agent/target-evidence-job-object-managed-sandbox-1-scratch/keep`
  and `chmod 700` on that scratch folder;
  exit status zero.
- Clone:
  `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
  `--property=CPUQuota=200% --property=MemoryMax=2G --property=TasksMax=256`
  `--property=IOWeight=1 --property=RuntimeMaxSec=150 --`
  `gh repo clone ificator/ManagedSandbox <scratch>/ManagedSandbox -- --depth 1`;
  exit status zero.
- Revision check:
  `git rev-parse HEAD` in `<scratch>/ManagedSandbox` printed `7148573d4489160b1310aebc848af4a1eba3ff46`;
  `git log -1 --format='%H%n%cI%n%an%n%s'` printed the commit date,
  author `Brad` and the merge subject.
  `git branch -a`,
  `git tag -l` and `git log --format='%H %cI %an %s' --all`
  in the shallow clone showed only commit `7148573` on `master` and `remotes/origin/master`.
- File reads:
  `rg --files . --hidden --glob '!.git/**'` listed the tree;
  `nl -ba` and `sha256sum` read the project,
  licence,
  README and source files;
  `rg -n` searched for job APIs,
  `CREATE_SUSPENDED`,
  `TerminateJobObject`,
  `ModifyStartup` and `using` namespaces.
- GitHub API reads:
  `gh api repos/ificator/ManagedSandbox`,
  `repos/ificator/ManagedSandbox/branches`,
  `repos/ificator/ManagedSandbox/tags?per_page=100`,
  `repos/ificator/ManagedSandbox/releases?per_page=100`,
  `repos/ificator/ManagedSandbox/commits?per_page=100`,
  `repos/ificator/ManagedSandbox/commits?per_page=100&since=2025-12-20T00:00:00Z`,
  `repos/ificator/ManagedSandbox/issues?state=all&per_page=100`,
  `repos/ificator/ManagedSandbox/issues?state=all&per_page=100&since=2025-12-20T00:00:00Z`,
  `repos/ificator/ManagedSandbox/pulls?state=all&per_page=100&sort=updated&direction=desc`,
  `repos/ificator/ManagedSandbox/issues/1/comments`,
  `repos/ificator/ManagedSandbox/pulls/1/comments`,
  `repos/ificator/ManagedSandbox/pulls/1/reviews`,
  `repos/ificator/ManagedSandbox/pulls/1/commits` and `repos/ificator/ManagedSandbox/contributors`;
  all returned valid JSON and exited zero.
- NuGet reads:
  `curl -sS -A 'monochromatic-vet'` on the NuGet flat-container nuspec URLs for
  `microsoft.extensions.dependencyinjection.abstractions` `2.2.0` and
  `microsoft.extensions.dependencyinjection` `2.2.0`,
  the flat-container index URLs for `managedsandbox` and `managed-sandbox`
  (both HTTP 404) and the AspNetCore 2.0.0 `LICENSE.txt` URL;
  exited zero,
  with the two 404 responses recorded above.
- PowerShell source reads:
  `gh api -H 'Accept: application/vnd.github.raw'` on `repos/PowerShell/PowerShell/contents/global.json?ref=v7.7.1` and
  `repos/PowerShell/PowerShell/contents/src/System.Management.Automation/System.Management.Automation.csproj?ref=v7.7.1`,
  plus `gh search code` for `System.Security.AccessControl` and `WindowsIdentity` in that repository;
  exited zero.
- No candidate build,
  test,
  executable,
  compiler,
  script or Windows guest was run.
  The external execution gate is not passed;
  only read-only source,
  metadata and documentation reads were made.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist
  for the later Windows guest validation task.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is an inspectable C# .NET class library that a PowerShell 7 hook can
  load in principle and whose `JobObject` class creates a Windows job object with kill-on-close.
- Licence and repository policy:
  pass at H4.
  MIT is compatible with `LGPL-3.0-or-later`.
  The only production package dependency is `Microsoft.Extensions.DependencyInjection.Abstractions` `2.2.0`,
  whose nuspec records Apache-2.0 licensing and a source repository commit.
  The library is a PowerShell hook-side assembly,
  not a Rust dependency for `rust-catalog.toml`.
- Source and security inspectability:
  pass.
  The complete source is readable at the recorded commit;
  the job path is small readable C# with explicit P/Invoke declarations.
  The job path has no network,
  credential,
  dynamic-code or filesystem path,
  and the only Win32 calls in that path are to `kernel32.dll`.
  The wider library also contains desktop,
  AppContainer and restricted-token code that is not needed for the job path and increases the audit surface.
- Required platform and reproducible validation path:
  pass at targeted source evidence.
  The target is Windows x86-64;
  the project targets .NET Framework 4.7.2 only,
  and PowerShell 7.7 runs on .NET 11.
  The .NET Framework compatibility mode and PowerShell's .NET Framework
  shim support make it loadable in principle when the used APIs exist in .NET 11,
  and the inspected APIs are available there.
  The project has no modern target,
  no CI and no automated tests;
  building it requires MSBuild and the .NET Framework 4.7.2 targeting pack
  plus NuGet restore of the pinned packages.
  Actual load in `pwsh` 7.7.1 and runtime job behaviour remain for finalist validation.
- Constraints H1 and H2:
  pass at targeted source evidence.
  `JobObject.CreateOrOpenJobObject` calls `CreateJobObject` with null attributes (`src/JobObject/JobObject.cs:52-55`),
  `SetLimits` writes `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` into
  `JOBOBJECT_EXTENDED_LIMIT_INFORMATION.BasicLimitInformation.LimitFlags`
  before `SetInformationJobObject`
  (`src/JobObject/JobObject.cs:106-146`),
  and `AssignProcess` calls `AssignProcessToJobObject`
  (`src/JobObject/JobObject.cs:84-94`).
  `ReleaseHandle` closes the job handle
  (`src/JobObject/JobObject.cs:190-204`);
  with kill-on-close set,
  closing the last handle ends the associated processes and child jobs.
  No breakaway flag is set by default.
  The library has no suspended start and no creation-time job enrollment,
  so the worker runs before assignment and a child spawned in that window can escape;
  this is the same start-to-assignment window recorded for the PowerShell
  hook candidate and is a validation item rather than a proven hard-constraint failure.
  The library also has no `TerminateJobObject` call;
  termination relies on closing the handle.
- Constraint H3:
  pass at library level.
  The library stores no process number for ending a prompt,
  changes no shell job control and runs no process between prompts.
  Callers can create one job per prompt and dispose it at prompt end.
- Constraint H4:
  pass.
  MIT licence;
  source inspectable;
  no prebuilt artifact to map to source;
  the single NuGet dependency has a recorded source commit and Apache-2.0 licence.
- Constraint H5:
  pass at library level with recorded limits.
  The public `JobObject` class can be used by the hook directly with its own
  `.NET Process` and `BeginOutputReadLine()`,
  so the hook can keep the design's one worker per prompt and asynchronous result output.
  The documented `SandboxedProcess` entry point instead starts the child
  itself through `CreateProcessAsUser` without standard-handle redirection,
  so it cannot provide the design's asynchronous output route and starts the child before job assignment.
  `CreateOrOpenJobObject` also applies UI restrictions `ALL` by default at `src/JobObject/JobObject.cs:69,160-188`;
  that is an extra shell-side restriction the design does not call for and must be stated to the owner before adoption.
  The hook must still implement the per-prompt job lifecycle,
  the pipe closed at prompt end and shell exit,
  and the prompt-ending paths for complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C at the prompt and a new prompt.
- Open validation items:
  load `ManagedSandbox.dll` in `pwsh` 7.7.1 on Windows x86-64 and resolve
  or deploy `Microsoft.Extensions.DependencyInjection.Abstractions` `2.2.0`;
  confirm whether the hook uses the public `JobObject` class directly or the `SandboxedProcess` entry point;
  verify one job per prompt,
  worker,
  `git` children and grandchildren end on prompt end,
  and the tree ends when the PowerShell host exits or is killed;
  measure and decide the start-to-assignment escape window;
  confirm the extra UI restrictions and whether they can be reset or must be accepted;
  confirm nested job behaviour in the owner's terminal process tree;
  confirm the pipe-close path and all prompt-ending key paths.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  NuGet install,
  compiler,
  PowerShell load or Windows guest run of `ManagedSandbox`.
  The external execution gate is not passed;
  no execution manifest was needed for read-only source and API reads.
- No Windows guest was started by this run.
  Claims about job close behaviour rest on the Win32 semantics cited in the vet report and on the recorded source.
- PowerShell 7.7 loading of the .NET Framework 4.7.2 assembly was not executed.
  The loadability statement rests on the project files,
  the Microsoft Learn pages cited in section `.NET target and PowerShell 7.7 loadability`,
  the PowerShell `v7.7.1` manifest and source,
  and the source API surface.
  The project itself provides no modern target and no compatibility test.
- The shallow clone lives under the run scratch folder and expires;
  every citation names the upstream repository path and commit instead of a scratch path.
- Source checksums cover the cited files;
  the remaining source files were read without separate checksum records.
- The repository tracker had issues disabled and only one self-merged pull request from 2019;
  the maintenance sample is therefore small and low-signal.
- No second-vendor or second-agent reviewer checked this record.
  The record is unapproved and non-final.
- Anything depending on runtime Windows behaviour not documented in the primary pages,
  such as whether `pwsh` 7.7.1 accepts the net472 assembly and its dependency in the default load context,
  whether `CreateProcessAsUser` with the current token succeeds in the owner's session,
  and the actual start-to-assignment escape window,
  remains for the Windows guest finalist validation.

[compat-mode]: https://learn.microsoft.com/en-us/dotnet/core/porting/third-party-deps
[choose-nuget]: https://learn.microsoft.com/en-us/powershell/scripting/dev-cross-plat/choosing-the-right-nuget-package
[design]: ../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[differences]: https://learn.microsoft.com/en-us/powershell/scripting/whats-new/differences-from-windows-powershell
[native-security]: https://learn.microsoft.com/en-us/dotnet/api/system.security.accesscontrol.nativeobjectsecurity.-ctor
[portable]: https://learn.microsoft.com/en-us/powershell/scripting/dev-cross-plat/writing-portable-modules
[process-close]: https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.close
[pwsh-global]: https://github.com/PowerShell/PowerShell/blob/v7.7.1/global.json
[repo]: https://github.com/ificator/ManagedSandbox
[skill]: ../../../.agents/skills/choosing-technology/SKILL.md
[unavailable]: https://learn.microsoft.com/en-us/dotnet/core/porting/net-framework-tech-unavailable
[vet-report]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
