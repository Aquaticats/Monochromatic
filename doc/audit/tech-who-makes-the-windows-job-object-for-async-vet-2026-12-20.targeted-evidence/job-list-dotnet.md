# Targeted source evidence: job-list-dotnet

Not final and not approved.
This file records targeted source evidence for one serious alternative from
[the vet report](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
It ran no candidate code and no Windows guest.
Only the project declares work complete (rule `SGO`).
Prepared by the Pi targeted-evidence run for `job-list-dotnet` on 2026-12-20;
no second agent checked it.

## Candidate and version

- Candidate:
  `ProcThreadAttributeJobListDotNet` `1.0.0`,
  [NuGet package page][nupkg-page],
  source repository [`taspeotis/ProcThreadAttributeJobListDotNet`][repo],
  clone commit `92eee18105507f6b8ac3e7b198f53fe6a77ee2bf`,
  commit date `2025-05-01T21:50:53+10:00`
  (`2025-05-01T11:50:53Z`),
  published on NuGet `2025-05-01T11:56:01.197+00:00`.
- Licence:
  `MIT`,
  from `LICENSE` lines 1 to 21,
  `ProcThreadAttributeJobListDotNet/ProcThreadAttributeJobListDotNet.csproj:23`
  (`<PackageLicenseExpression>MIT</PackageLicenseExpression>`),
  the NuGet registration entry,
  and GitHub repository metadata.
  The licence names Copyright 2025 Todd Aspeotis.
- NuGet package SHA-256:
  `40d05595af32049a02db9216eceb5680c46accc43fccbdf23fa35f267955002f`.
- Discovery source and screening ledger entry:
  GitHub repository search `PROC_THREAD_ATTRIBUTE_JOB_LIST`;
  recorded in the report's `job-list-dotnet` ledger subsection.
- Source accessed:
  2026-12-20.
  The repository was cloned with
  `gh repo clone taspeotis/ProcThreadAttributeJobListDotNet <scratch>/job-list-dotnet -- --depth 1`
  under the run's scratch folder,
  which expires;
  every citation gives the upstream repository path and commit.
  The published NuGet package was fetched for inspection and its SHA-256 recorded;
  no candidate code was executed.

## Claim and decision relevance

This is a small C# class library that creates a Windows job object from a
caller-supplied extended-limit structure and starts one child process inside
that job at creation time through `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
It decides whether the PowerShell 7 hook can load the library and use it to make one job object per prompt,
set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
start the worker atomically inside that job,
and close the job handle at prompt end and when the PowerShell host exits or is killed,
without an extra supervisor process.

## Target framework and PowerShell 7.7 loadability

- Library manifest:
  `ProcThreadAttributeJobListDotNet/ProcThreadAttributeJobListDotNet.csproj:1-9` declares `Microsoft.NET.Sdk`,
  `<ImplicitUsings>enable</ImplicitUsings>`,
  `<LangVersion>default</LangVersion>`,
  `<Nullable>enable</Nullable>`,
  `<OutputType>Library</OutputType>`,
  and `<TargetFramework>netstandard2.0</TargetFramework>`.
- Published package contents:
  `lib/netstandard2.0/ProcThreadAttributeJobListDotNet.dll`,
  22,016 bytes,
  with no other framework asset.
  The DLL's `TargetFrameworkAttribute` reports `.NETStandard,Version=v2.0`.
- Platform warning:
  `README.md:5-8` says:
  "This class library only works on Windows 10 and newer,
  or Windows Server 2016 and newer."
  The owner's Windows Server 2025 x64 target is inside that range.
- PowerShell 7.7:
  Microsoft's PowerShell 7.7 release announcement says "PowerShell 7.7 is built on .NET 11" ([source][ps77]).
- .NET Standard compatibility:
  Microsoft's .NET Standard page lists `.NET and .NET Core` versions
  `2.0, 2.1, 2.2, 3.0, 3.1, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0` under .NET Standard 2.0,
  and says
  "`For existing code that targets .NET Standard 2.0 or later, there's no need
  to change the TFM just to use a newer .NET release. .NET 10 and .NET 11 implement .NET Standard 2.1 and earlier.`"
  ([source][ns]).
  A `netstandard2.0` class library is therefore loadable by PowerShell 7.7 on
  .NET 11 by documented framework compatibility.
- Load test by this run:
  none.
  No PowerShell 7.7 or .NET runtime executed the assembly.
  The loadability conclusion rests on the project manifest and published
  assembly metadata plus Microsoft's compatibility documentation.
  The repository's test project targets `net9.0-windows`
  (`ProcThreadAttributeJobListDotNet.IntegrationTests/ProcThreadAttributeJobListDotNet.IntegrationTests.csproj:7`),
  and CI installs .NET `9.x` (`.github/workflows/main.yml:13`);
  no repository test exercises `.NET 11` or PowerShell 7.7.

## Licence and dependency surface

- Library direct package dependency:
  `ProcThreadAttributeJobListDotNet.csproj:11-13` declares only
  `<PackageReference Include="JetBrains.Annotations" Version="2024.3.0"/>`.
- Published package dependency group:
  the 1.0.0 nuspec in the package archive,
  fetched from the flat-container endpoint named by the registration entry,
  declares one group,
  `.NETStandard2.0`,
  with one dependency:
  `JetBrains.Annotations` version `2024.3.0`,
  `exclude="Build,Analyzers"`.
  The NuGet registration entry records the same dependency as range `[2024.3.0, )` [registration][reg].
- `JetBrains.Annotations` `2024.3.0`:
  its nuspec declares `MIT`;
  its `.NETStandard2.0` dependency group has no dependencies;
  its description says "All usages of JetBrains.Annotations attributes are erased from metadata by default,
  which means no actual binary reference to 'JetBrains.Annotations.dll' assembly is produced."
  A string scan of the shipped DLL did not contain `JetBrains.Annotations`.
  This is a compile-time annotation package,
  not a runtime dependency.
- Test-only packages:
  `Microsoft.NET.Test.Sdk` `17.13.0`,
  `xunit.v3` `2.0.0`,
  and `xunit.runner.visualstudio` `3.0.2`
  (`ProcThreadAttributeJobListDotNet.IntegrationTests.csproj:19-23`);
  they are not referenced by the library package.
- Build scripts,
  lifecycle scripts,
  native binaries,
  Wasm artifacts,
  downloaded tools,
  or generated files:
  none found.
  The NuGet archive contains the nuspec,
  the managed DLL under `lib/netstandard2.0`,
  `README.md`,
  NuGet metadata files,
  and `.signature.p7s`;
  it contains no `.targets`,
  `.props`,
  build folder,
  or native library.
  The repository has no build script or package lifecycle script.
- Generated-code boundary:
  `README.md:60-66` credits CsWin32 for generating several structures and enums
  and PInvoke.net for the rest;
  the tracked `.cs` files carry no auto-generated marker.
  All Win32 calls are direct `DllImport` declarations in two small source files.
- Same-author dependencies:
  none.
  The only package dependency is authored by JetBrains,
  not by Todd Aspeotis or the candidate repository.

## Source ranges and excerpts

### Job object creation and kill-on-close

The library creates an unnamed job object with null security attributes and
passes a caller-supplied `JobObjectExtendedLimitInformation` to `SetInformationJobObject`.
The helper itself does not force a kill-on-close flag;
the caller sets `LimitFlags = JobObjectLimit.KillOnJobClose`,
as the README example and the integration tests do.

```csharp
// ProcThreadAttributeJobListDotNet/JobObjectBasicLimitInformationExtensions.cs:9-22
    public static SafeJobObjectHandle CreateJobObject(this JobObjectExtendedLimitInformation extendedLimitInformation)
    {
        var handle = CreateJobObject(IntPtr.Zero, null);

        if (handle == IntPtr.Zero)
            Marshal.ThrowExceptionForHR(Marshal.GetHRForLastWin32Error());

        const JobObjectInfoClass jobObjectInfoClass = JobObjectInfoClass.JobObjectExtendedLimitInformation;
        var length = Marshal.SizeOf<JobObjectExtendedLimitInformation>();

        if (!SetInformationJobObject(handle, jobObjectInfoClass, extendedLimitInformation, length))
            Marshal.ThrowExceptionForHR(Marshal.GetHRForLastWin32Error());

        return new SafeJobObjectHandle(handle);
    }
```

The `JobObjectLimit` enum defines the flag used for kill-on-close:

```csharp
// ProcThreadAttributeJobListDotNet/JobObjectLimit.cs:21-23
    BreakawayOk = 0x00000800,
    SilentBreakawayOk = 0x00001000,
    KillOnJobClose = 0x00002000,
```

The README example sets it before calling the helper:

```csharp
// README.md:20-29
var extendedLimitInformation = new JobObjectExtendedLimitInformation
{
    BasicLimitInformation = { LimitFlags = JobObjectLimit.KillOnJobClose }
};

using var safeJobObjectHandle = extendedLimitInformation.CreateJobObject();

using var process = safeJobObjectHandle.CreateAssociatedProcess(
    @"C:\Windows\System32\notepad.exe", @"C:\Windows\System32\drivers\etc\hosts");
```

The helper does not close the created job handle if `SetInformationJobObject` fails:
lines 13 to 20 throw before the handle is wrapped in `SafeJobObjectHandle` at line 22.
This is a small resource-leak path on setup failure,
not a lifetime or containment failure on the success path.
The job handle is created with null security attributes,
so Microsoft documents that the handle cannot be inherited
([`CreateJobObjectW`][cjo],
`lpJobAttributes` NULL).

### Creation-time job assignment

The library's only process-assignment path creates the child through
`CreateProcess` with a `PROC_THREAD_ATTRIBUTE_JOB_LIST` attribute,
so the job is attached when the process is created rather than by a later `AssignProcessToJobObject` call.

```csharp
// ProcThreadAttributeJobListDotNet/SafeJobObjectHandleExtensions.cs:27-55
                var handle = safeHandle.DangerousGetHandle();

                var updateProcThreadAttributeResult = UpdateProcThreadAttribute(
                    attributeList, 0, (nuint)ProcThreadAttribute.JobList,
                    ref handle, (nuint)IntPtr.Size, IntPtr.Zero, IntPtr.Zero);

                if (!updateProcThreadAttributeResult)
                    Marshal.ThrowExceptionForHR(Marshal.GetHRForLastWin32Error());

                const ProcessCreationFlags processCreationFlags = ProcessCreationFlags.ExtendedStartupInfoPresent;
                var startupInfoEx = new StartupInfoEx { AttributeList = attributeList };

                configureStartupInfo?.Invoke(ref startupInfoEx.StartupInfo);

                // https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-startupinfoexa#remarks
                // "Be sure to set the cb member of the STARTUPINFO structure to sizeof(STARTUPINFOEX)."
                startupInfoEx.StartupInfo.cb = (uint)Marshal.SizeOf<StartupInfoEx>();

                var processInformation = new ProcessInformation();

                var createProcessResult = CreateProcess(fileName, argument, IntPtr.Zero, IntPtr.Zero,
                    false, processCreationFlags, IntPtr.Zero, null, startupInfoEx, processInformation);

                if (!createProcessResult)
                    Marshal.ThrowExceptionForHR(Marshal.GetHRForLastWin32Error());

                using (new SafeCloseHandle(processInformation.ProcessHandle))
                using (new SafeCloseHandle(processInformation.ThreadHandle))
                    return Process.GetProcessById((int)processInformation.ProcessId);
```

- The attribute value is `ProcThreadAttribute.JobList = 0x2000DU`
  (`ProcThreadAttribute.cs:19`).
- Microsoft documents `PROC_THREAD_ATTRIBUTE_JOB_LIST` as
  "a pointer to a list of job handles to be assigned to the child process,
  in the order specified",
  supported in Windows 10 and newer and Windows Server 2016 and newer
  ([UpdateProcThreadAttribute][upa]).
- No `CREATE_SUSPENDED` flag is set and no resume call exists,
  because assignment happens at process creation.
- No breakaway creation flag is set by the library's create path;
  the caller supplies only the job limit structure.
  The `JobObjectLimit` enum exposes `BreakawayOk` and `SilentBreakawayOk` for callers that choose them,
  but the README and tests set only `KillOnJobClose`.
- The process is created with `bInheritHandles` fixed to `false` and `ExtendedStartupInfoPresent` set
  (`SafeJobObjectHandleExtensions.cs:36,47-48`).
  The P/Invoke declarations are at `SafeJobObjectHandleExtensions.cs:70-93`.

### Job handle close and kill-on-close

The job handle is a `SafeHandle` whose release call is `CloseHandle`:

```csharp
// ProcThreadAttributeJobListDotNet/SafeCloseHandle.cs:5-20
public class SafeCloseHandle : SafeHandle
{
    internal SafeCloseHandle(IntPtr existingHandle) : base(IntPtr.Zero, true)
    {
        SetHandle(existingHandle);
    }

    public override bool IsInvalid => handle == IntPtr.Zero;

    protected override bool ReleaseHandle()
    {
        return CloseHandle(handle);
    }

    [DllImport(Constants.Kernel32DllName, SetLastError = true)]
    private static extern bool CloseHandle(IntPtr handle);
}
```

`SafeJobObjectHandle` is a sealed subclass
(`SafeJobObjectHandle.cs:5-6`).
There is no `TerminateJobObject` wrapper anywhere in the repository;
a search for `AssignProcessToJobObject|TerminateJobObject|GetCurrentProcess` returned no matches.
A `using` block or `Dispose()` on the returned `SafeJobObjectHandle` closes the job handle.
With `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set,
closing the last handle to the job terminates all associated processes and destroys child jobs,
as Microsoft documents on the `Job Objects` page ([source][jobs]).
When the PowerShell host exits or is killed,
the operating system closes its job handle;
because the handle is non-inheritable and the worker is created with `bInheritHandles = false`,
the worker does not keep the job alive.
This behaviour rests on documented Win32 semantics and source inspection;
it was not run here.

### Caller itself or only children it starts

The public API has two entry points:
`JobObjectExtendedLimitInformation.CreateJobObject` creates the job,
and `SafeJobObjectHandle.CreateAssociatedProcess` creates one child inside it.
There is no `AssignProcessToJobObject` call,
no `GetCurrentProcess` call,
no `OpenProcess` call,
and no method that accepts an existing process or a process handle.
The library cannot put the calling PowerShell process or any already-running process into the job;
it can contain only a child process that the caller starts through `CreateAssociatedProcess`,
plus that child's descendants by default job inheritance.
It can hold one job handle and create multiple associated children through repeated calls,
so one hook job per prompt with one worker child fits its API shape.
For `async-prompt`,
the PowerShell hook is the caller and the Rust worker is the child,
so the library's child-only limitation is the required direction for the hook.

### Standard handles, stdout redirection, and the design pipe

The accepted design's PowerShell section starts each worker as a .NET
`Process` object and reads its standard output with `BeginOutputReadLine()`,
and the design has a shell-held pipe whose closure ends the worker.
This library's only process-creation call has two relevant limits:

- `SafeJobObjectHandleExtensions.cs:47-48` passes `IntPtr.Zero` for both process and thread attributes,
  `false` for `bInheritHandles`,
  `IntPtr.Zero` for the environment,
  and `null` for the current directory.
  Microsoft documents that with `bInheritHandles = FALSE` handles are not inherited,
  and that standard-handle fields in `STARTUPINFO` are copied unchanged to the
  child without validation even when `STARTF_USESTDHANDLES` is set
  ([CreateProcessW][cp]).
  The `configureStartupInfo` callback can set `StartupInfo` fields including
  `StandardOutputHandle` and `StartupInfoFlags.UseStdHandles`,
  but this call does not inherit those handles.
- Lines 53 to 55 close the process and thread handles and return
  `Process.GetProcessById((int)processInformation.ProcessId)`.
  That is a `Process` wrapper around an existing process,
  not a process started with `RedirectStandardOutput = true`;
  it cannot expose a redirected standard output stream for `BeginOutputReadLine()`.
- There is no API to pass a pipe or inheritable handle list to `CreateProcess`.

As a result,
the accepted design's `.NET Process` standard-output path and inherited pipe
handles cannot be used through this library as written.
Using it for the prompt cycle would require a stated shell or program change,
such as a named pipe the worker opens by name,
a wrapper or extra process,
or extending the library to allow handle inheritance or a redirected output path.
That is a design fit issue under H5 to state for the owner,
not a defect in the job-object creation,
kill-on-close,
or child-containment mechanics.

## Provenance

- Repository:
  `taspeotis/ProcThreadAttributeJobListDotNet`,
  created `2025-03-28T12:25:34Z`,
  default branch `main`,
  not archived,
  pushed `2025-05-01T11:50:56Z`,
  0 stars,
  0 forks,
  0 open issues,
  1 subscriber,
  licence metadata `MIT`.
- Full commit history returned by the GitHub API is two commits,
  both authored and committed by Todd Aspeotis:
  `1b701dc7bcfac79c7a55d54c41e80e75c689c95b`
  (`2025-03-28T12:25:35Z`,
  message `Initial commit`),
  and `92eee18105507f6b8ac3e7b198f53fe6a77ee2bf`
  (author date `2025-04-24T12:29:08Z`,
  committer date `2025-05-01T21:50:53+10:00`,
  message `ProcThreadAttributeJobListDotNet`).
- Published package mapping:
  the nuspec `<repository>` element records `type="git"`,
  `url="https://github.com/taspeotis/ProcThreadAttributeJobListDotNet"`,
  `branch="refs/heads/main"`,
  and `commit="92eee18105507f6b8ac3e7b198f53fe6a77ee2bf"`.
  The shipped assembly carries the version string `1.0.0+92eee18105507f6b8ac3e7b198f53fe6a77ee2bf`
  and repository URL metadata,
  and its `TargetFrameworkAttribute` is `.NETStandard,Version=v2.0`.
  The package archive contains `.signature.p7s`.
- No binaries are checked into the repository;
  the library source tree at the recorded commit is the source named by the package metadata.
- Build reproduction:
  not run.
  The GitHub Actions API reported workflow `ProcThreadAttributeJobListDotNet` active,
  created `2025-03-31T09:02:32-04:00`,
  and `total_count: 0` with no workflow runs returned.
  The package file timestamps are `2025-05-01 11:51` to `11:52`,
  and NuGet publication is `2025-05-01T11:56:01Z`,
  minutes after the repository push;
  source-to-artifact mapping rests on that metadata and the matching commit,
  not on a reproduced build or an observed CI run.

## Tests and CI

- Test project:
  `ProcThreadAttributeJobListDotNet.IntegrationTests.csproj:1-29`
  is an executable SDK project targeting `net9.0-windows`,
  with xunit.v3 `2.0.0`,
  `Microsoft.NET.Test.Sdk` `17.13.0`,
  `xunit.runner.visualstudio` `3.0.2`,
  and a project reference to the library.
  The library has no unit-test project of its own.
- Test files:
  two test classes with three test methods in total.
  `JobObjectExtendedLimitInformationExtensionsTests.cs:5-22` `CreateJobObject_Creates_JobObject`
  creates a `KillOnJobClose` job,
  asserts it is not closed and not invalid while held,
  and asserts it is closed after disposal.
  `SafeJobObjectHandleExtensionsTests.cs:8-35` `CreateAssociatedProcess_Configures_StartupInfo`
  starts `notepad.exe` with `UseShowWindow` and `Maximize`,
  waits for a window handle,
  and checks `GetWindowPlacement`.
  `SafeJobObjectHandleExtensionsTests.cs:37-51` `CreateAssociatedProcess_Creates_AssociatedProcess`
  starts `notepad.exe` inside the job and asserts `IsProcessInJob` returns true.
- Test gaps relevant to this decision:
  no test kills or closes the job while the child runs to prove kill-on-close terminates it;
  no test starts a grandchild or checks descendant termination;
  no test exercises PowerShell host exit or kill;
  no test checks standard-output redirection or pipe handling;
  no test runs the library under `.NET 11` or PowerShell 7.7.
- CI workflow:
  `.github/workflows/main.yml:1-23`,
  triggered by `push` and `workflow_dispatch`,
  has one job `test-and-pack` on `windows-latest`.
  Steps install .NET `9.x`,
  run `dotnet test`,
  run `dotnet pack /p:ContinuousIntegrationBuild=true`,
  and upload the `.nupkg` artifact.
  There is no platform matrix,
  no `.NET 11` or PowerShell test,
  no coverage configuration,
  no fuzz target,
  and no mutation workflow or configuration.
- CI history observed through the GitHub API:
  the workflow is active,
  but no workflow runs were returned.
- Test execution by this run:
  none.
  No `dotnet` command,
  build,
  test,
  or candidate process was run.

## Maintenance sample

- Repository metadata read 2026-12-20:
  created `2025-03-28T12:25:34Z`,
  updated `2025-05-01T11:51:00Z`,
  pushed `2025-05-01T11:50:56Z`,
  default branch `main`,
  not archived,
  not disabled,
  0 stars,
  0 forks,
  0 open issues,
  1 subscriber.
- Issues and pull requests:
  GitHub API queries for `issues?state=all&per_page=100` and `pulls?state=all&per_page=100` both returned empty arrays.
  There are no issues,
  no pull requests,
  no maintainer comments,
  no maintainer actions,
  no stale unanswered bugs,
  and no abandonment or security reports in the tracker,
  because the tracker is empty.
  Zero tracker activity is low-signal,
  not proof of health.
- Commits:
  the API sample contains only the two commits on `main`,
  both by Todd Aspeotis,
  with the last commit at `2025-05-01T11:50:53Z`.
  Maintainer concentration is one person.
- Releases and tags:
  GitHub releases and tags queries both returned empty arrays.
  The only published artifact is NuGet `ProcThreadAttributeJobListDotNet` `1.0.0`,
  published `2025-05-01T11:56:01Z`;
  the NuGet version index lists only `1.0.0`.
  There is no changelog and no later release.
- Maintenance assessment from this sample:
  a single-author project with one package publish and no commits,
  releases,
  issues,
  pull requests,
  or recorded CI runs since `2025-05-01`,
  about 19 months before this access.
  On this sample it looks dormant or effectively unmaintained;
  no explicit abandonment statement exists.
  The skill treats sparse issue activity as low-signal rather than a screening hard failure,
  so this is recorded as a concern for later scoring.

## Evidence collection commands and environment

- Environment:
  Linux `7.3.9-2-cachyos` x86_64,
  CachyOS Linux,
  working directory `~/Monochromatic` on branch `main`,
  2026-12-20;
  no container,
  no VM,
  no Windows guest,
  and no candidate code executed.
  Read-only network requests went only to GitHub API,
  NuGet API,
  and Microsoft Learn documentation.
- Clone:
  `gh repo clone taspeotis/ProcThreadAttributeJobListDotNet <scratch>/job-list-dotnet -- --depth 1`,
  run in a `systemd-run --user --scope` with resource caps and `--expand-environment=no`,
  exit status 0,
  HEAD `92eee18105507f6b8ac3e7b198f53fe6a77ee2bf`.
- NuGet reads:
  `curl --fail --silent --show-error` for the version index,
  package 1.0.0 nuspec,
  package 1.0.0 content,
  registration index,
  and `JetBrains.Annotations` 2024.3.0 nuspec,
  all exit status 0.
  Package checksum by `sha256sum`,
  archive listing by `unzip -l`,
  DLL type by `file`,
  and DLL metadata strings by `strings`.
  No package code was loaded or run.
- GitHub API reads:
  `gh api` for the repository,
  releases,
  tags,
  issues,
  pull requests,
  commits,
  actions workflows,
  and actions runs,
  all exit status 0.
- Source inspection:
  `rg -n` over the clone for Win32 call names,
  tests,
  generated markers,
  fuzz,
  mutation,
  and coverage,
  plus `wc -l` on the C# sources.
- Documentation reads:
  Microsoft Learn pages for .NET Standard,
  `CreateProcessW`,
  `UpdateProcThreadAttribute`,
  and the PowerShell 7.7 release announcement,
  accessed 2026-12-20.
- Elapsed time:
  not measured for the read-only metadata requests;
  each completed inside its resource-scoped deadline.

## Screening hard gate outcome

- Category fit:
  pass.
  It is a C# .NET class library targeting `netstandard2.0`,
  which PowerShell 7.7 on .NET 11 can load by documented framework compatibility,
  and it is used by the PowerShell hook rather than by the Rust worker.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass at source level with a caller-configured `KillOnJobClose` job.
  The library creates the job and starts the worker inside it at process
  creation through `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  sets no breakaway limit itself,
  stores the job handle in a `SafeHandle`,
  and closes it through `CloseHandle` when disposed.
  With `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set,
  closing the handle at prompt end or by kernel close on host exit or kill
  ends all associated processes and child jobs by documented Windows behaviour.
  Prompt-end and host-kill behaviour remain for Windows guest validation,
  and the existing tests do not prove kill-on-close termination.
- H2 one job object ending its processes when closed:
  pass at source level.
  One `SafeJobObjectHandle` holds one job created by `CreateJobObject`;
  the worker and its default-inheriting descendants are associated at creation;
  the README and tests configure `JobObjectLimit.KillOnJobClose`.
  The helper does not force the flag itself,
  so the hook must set it,
  and the library has no `TerminateJobObject` wrapper.
- H3 no process number stored,
  no shell job-control change,
  no process between prompts:
  pass.
  The hook holds the job handle,
  not a process number;
  the library does not change PowerShell job state;
  one job handle per prompt is created and disposed.
- H4 inspectable source,
  licence compatible with `LGPL-3.0-or-later`,
  prebuilt artifact maps to source:
  pass at source level.
  The licence is `MIT`;
  the repository is public and inspectable;
  the NuGet package is a managed `netstandard2.0` assembly,
  its nuspec names the clone commit,
  and its assembly version includes that commit.
  The package was not rebuilt or executed here,
  and no CI run was recorded,
  so source-to-artifact mapping rests on embedded metadata and matching source.
- H5 accepted design prompt cycle:
  open preference for the owner.
  One worker per prompt started by the PowerShell hook fits the library's child-starting API,
  and no extra supervisor process is needed for job mechanics.
  But the accepted design's standard-output `BeginOutputReadLine()` path and
  inherited pipe handles are not available through `CreateAssociatedProcess` as written:
  it hardcodes `bInheritHandles = false` and returns `Process.GetProcessById`.
  Using this candidate requires a stated shell or program change,
  such as a worker-opened named pipe or an extended creation path,
  which must be put to the owner before adoption.
- High-trust inspectability and security boundary:
  pass at source level.
  The library is small,
  has no network,
  credential,
  filesystem,
  or serialization code,
  and its only native boundary is direct `kernel32.dll` P/Invoke for job and process creation,
  process attributes,
  and handle closing.
  It has no build scripts,
  lifecycle scripts,
  or downloaded binaries.
- Required platform:
  pass at source and documentation level.
  Windows 10 or Windows Server 2016 and newer is documented in `README.md:7`;
  Windows x86-64 is the target platform;
  the owner's Windows Server 2025 x64 meets it.
- Reproducible validation path:
  pass at screening.
  The source is inspectable,
  tests and a Windows CI workflow exist,
  and a Windows guest can load the library in PowerShell 7.7 and exercise the prompt cycle.
  No runtime validation ran in this task.

## Outcome and reason

`job-list-dotnet` is hard-gate confirmed at source level and becomes a finalist for the Windows guest validation task.
It is not validated,
scored,
or recommended.
The deciding evidence is that it creates a job object,
writes the caller-supplied limit information including
`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through the caller's configuration,
starts a child inside that job atomically with `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
holds the handle in a `SafeHandle` whose release calls `CloseHandle`,
and can be loaded by PowerShell 7.7 from its `netstandard2.0` target.
Its public API can contain only children it starts,
not the calling process,
which fits the PowerShell hook starting the worker.
The main limits recorded for validation and the owner are:

- `CreateAssociatedProcess` cannot redirect standard output or inherit pipe handles as written,
  so the accepted design's stdout and pipe paths need a stated shell or program change under H5.
- The hook must set `JobObjectLimit.KillOnJobClose`;
  the helper does not force it.
- The existing tests do not prove kill-on-close termination,
  grandchild ending,
  host exit or kill,
  or standard output handling.
- The project has had no commit,
  release,
  issue,
  pull request,
  or recorded CI run since its single `1.0.0` publish in May 2025,
  and one maintainer;
  this is a maintenance concern for later scoring.
- No PowerShell 7.7 load,
  Windows guest run,
  build,
  or test was performed by this task.
  Items for the Windows guest validation task are:
  loading the assembly in PowerShell 7.7 on Windows x64,
  creating a `KillOnJobClose` job,
  starting a worker and a child that starts a grandchild through `CreateAssociatedProcess`,
  ending the prompt by disposing the job handle,
  killing PowerShell and observing the job close,
  checking nested job behaviour if the host already runs in a job,
  and testing the chosen output and pipe path.

## Open questions and limits

- No candidate code was executed by this run:
  no build,
  test,
  binary,
  `dotnet` command,
  PowerShell load,
  or Windows guest run.
- No Windows guest or PowerShell 7.7 host loaded the assembly;
  the loadability conclusion rests on the project manifest and Microsoft compatibility documentation.
- The published package was not rebuilt,
  so source-to-binary correspondence rests on the nuspec repository commit,
  the embedded assembly version commit,
  matching source tree,
  and package archive contents,
  not on a reproduced build or signature check.
- The GitHub Actions API returned no workflow runs for the repository,
  so the CI workflow's success is unverified.
- Dependency resolution and transitive licence closure for a NuGet restore were not run;
  the direct manifest and nuspec dependency groups were read.
  `JetBrains.Annotations` `2024.3.0` is the only declared package dependency,
  and its own `.NETStandard2.0` group declares no dependencies.
- The repository was read from a depth-one clone and GitHub API;
  full history and branches were not inspected.
- The empty issue and pull-request tracker is low-signal maintenance evidence,
  not proof of health.
- No second agent or second-vendor reviewer checked this file.
  It is unapproved and non-final.

[cjo]: https://learn.microsoft.com/windows/win32/api/jobapi2/nf-jobapi2-createjobobjectw
[cp]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw
[jobs]: https://learn.microsoft.com/windows/win32/procthread/job-objects
[ns]: https://learn.microsoft.com/dotnet/standard/net-standard
[nupkg-page]: https://www.nuget.org/packages/ProcThreadAttributeJobListDotNet/1.0.0
[ps77]: https://devblogs.microsoft.com/powershell/announcing-powershell-7-7/
[reg]: https://api.nuget.org/v3/registration5-gz-semver2/procthreadattributejoblistdotnet/index.json
[repo]: https://github.com/taspeotis/ProcThreadAttributeJobListDotNet
[upa]: https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute
