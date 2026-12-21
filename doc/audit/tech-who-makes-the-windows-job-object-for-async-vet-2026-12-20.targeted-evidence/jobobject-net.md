# Targeted source evidence: `jobobject-net`

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `JobObject.Net`,
  source repository [`jmderuty/JobObject.Net`](https://github.com/jmderuty/JobObject.Net),
  default branch `master`,
  commit `2463738a0dc16a378389f8d7040945eedb1eb3dc`,
  commit date 2015-05-01T11:44:33+02:00,
  assembly version `1.0.0.0` from
  `JobObject.Net/Properties/AssemblyInfo.cs:35-36`.
  The repository has no tags,
  no GitHub releases and no published NuGet package.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section
  `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through P/Invoke to `kernel32.dll`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:12:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64
  (`Linux 7.3.9-2-cachyos x86_64`).
- What was done and checked:
  cloned the repository at the recorded commit with
  `gh repo clone jmderuty/JobObject.Net <scratch>/JobObject.Net -- --depth 1`
  in a capped `systemd-run --user --scope` cgroup under the run scratch folder;
  verified the clone HEAD is the recorded commit;
  read the full repository tree,
  `README.md`,
  `LICENSE`,
  `JobObject.Net.sln`,
  all three project files,
  the two `App.config` files,
  `JobObject.Net/Interop.cs`,
  `JobObject.Net/Job.cs`,
  `JobObject.Net/Process.cs`,
  both test-project `Program.cs` files and the three `AssemblyInfo.cs` files;
  queried GitHub APIs for repository metadata,
  branches,
  tags,
  releases,
  commits,
  issues,
  pull requests,
  pull-request files,
  comments,
  reviews and forks;
  queried NuGet flat-container and search endpoints for a published package;
  read Microsoft Learn pages on
  `.NET Framework compatibility mode`,
  `.NET Framework technologies unavailable on .NET`,
  PowerShell 7.x differences from Windows PowerShell
  and `Add-Type`;
  ran no candidate code,
  build,
  test,
  binary,
  script or Windows guest.
- What is open:
  Windows runtime behaviour was not executed or measured;
  PowerShell 7.7 assembly loading was not executed;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Candidate and revision

- Candidate identity:
  `jmderuty/JobObject.Net`,
  a C# class library whose README describes creating job objects,
  adding processes to them and managing their limits,
  used by Stormancer for resource limits
  (`README.md:3-5`).
- Repository metadata from
  `GET https://api.github.com/repos/jmderuty/JobObject.Net` on 2026-12-20:
  created 2015-04-24T09:42:41Z,
  not archived,
  disabled false,
  default branch `master`,
  detected licence `Apache-2.0`,
  `pushed_at` 2015-12-10T02:19:16Z,
  `updated_at` 2026-03-08T05:05:21Z.
- Branch and revision:
  `GET https://api.github.com/repos/jmderuty/JobObject.Net/branches` returned
  only `master` at commit `2463738a0dc16a378389f8d7040945eedb1eb3dc`.
  Tags and releases APIs returned no entries.
- Commit history:
  `GET https://api.github.com/repos/jmderuty/JobObject.Net/commits` lists commits
  from `d728a9f22840` on 2015-04-24 to
  `2463738a0dc1` on 2015-05-01T09:44:33Z,
  all authored by Jean-Michel Deruty.
  The default-branch head is the commit recorded in the vet report.
- License file:
  `LICENSE` is the Apache License 2.0 text,
  SHA-256 `c6596eb7be8581c18be736c846fb9173b69eccf6ef94c5135893ec56bd92ba08`.
  No `NOTICE` file and no copyright header in the C# source files was found;
  `AssemblyInfo.cs:13` carries `Copyright © 2015`.
- Source checksums read from the clone:
  - `JobObject.Net/Job.cs` SHA-256
    `dc35c2f91545e6fa7ef93e45b61684935236580c28c494281dd8232cd1cdd861`;
  - `JobObject.Net/Process.cs` SHA-256
    `0cda4491759a09d56947c100b0707a79da56e57a3cc12e83f5f31de971ee11cc`;
  - `JobObject.Net/Interop.cs` SHA-256
    `a9da4520c67d9adaf8ef6bc0c4b87b6bd04d09957e75f9619c0f4123104d3786`;
  - `JobObject.Net/JobObject.Net.csproj` SHA-256
    `c95a9407a54b423eecebac19636155b1b71ee58e835918c23df53ecd303402ad`;
  - `JobObject.Net/Properties/AssemblyInfo.cs` SHA-256
    `55f231e27704c421c787870796551167de82644348a728c7915b47f061f4f3b6`;
  - `README.md` SHA-256
    `e282086554d7bed7549cd8f62618d23750a1fd015042ffb1266a57f322be9f58`.
- Published package:
  NuGet flat-container endpoints for
  `jobobject.net`,
  `jobobject-net`,
  `stormancer.jobobject.net` and `stormancer.jobmanagement`
  returned HTTP 404 on 2026-12-20;
  a NuGet search for `JobObject.Net` returned other packages and no package
  from `jmderuty`.
  The source repository is the only distribution found,
  and it commits no prebuilt binary.
- Provenance assessment:
  the inspected source is the public repository at the recorded commit;
  there is no release artifact or prebuilt binary whose provenance could differ.

## Licence and dependency surface

- Licence:
  Apache-2.0 by the repository `LICENSE` file and GitHub licence detection.
  Apache-2.0 is compatible with the repository's `LGPL-3.0-or-later`
  licence for hard constraint H4.
- Project format:
  `JobObject.Net/JobObject.Net.csproj` is an old-style non-SDK MSBuild project;
  it declares `ToolsVersion="14.0"` and imports
  `Microsoft.CSharp.targets`
  (`JobObject.Net/JobObject.Net.csproj:2,47`).
- Framework references:
  `JobObject.Net/JobObject.Net.csproj:32-40` references only framework assemblies
  `System`,
  `System.Core`,
  `System.Xml.Linq`,
  `System.Data.DataSetExtensions`,
  `Microsoft.CSharp`,
  `System.Data` and `System.Xml`.
  The project has no `PackageReference`,
  no `packages.config`,
  no NuGet dependency and no `project.json`.
- External runtime dependencies:
  none beyond the .NET Framework class library.
- Native boundary:
  P/Invoke to `kernel32.dll` only:
  `CreateJobObject`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject` in `Job.cs:24-31`,
  `CloseHandle` in `Interop.cs:12-14`,
  and `CreateProcess` in `Process.cs:19-31`.
  No other native library,
  generated binding,
  build script or downloaded artifact was found in the tree.
- Build scripts and artifacts:
  no `build.rs`,
  no MSBuild custom target in effect
  (the `<Target Name="BeforeBuild">` and `AfterBuild` blocks are commented out
  in the project files),
  no `packages.config`,
  no `.nupkg` or binary in the repository.
- Same-author packages:
  none;
  there is no package dependency at all.

## Production source: job object creation, kill-on-close and assignment

- Primary URL:
  `https://github.com/jmderuty/JobObject.Net/tree/2463738a0dc16a378389f8d7040945eedb1eb3dc`;
  sources read at commit `2463738a0dc16a378389f8d7040945eedb1eb3dc`.
- Job creation:
  `Job()` calls `CreateJobObject(IntPtr.Zero, null)` and then
  `UpdateMemoryLimit(null, null, null)`
  (`JobObject.Net/Job.cs:36-42`).
  `CreateJobObject` is declared with `CharSet = CharSet.Unicode`
  and no `ExactSpelling`,
  so the default name mangling resolves `CreateJobObjectW`
  (`JobObject.Net/Job.cs:24-25`).
- Kill-on-close intent and the value-type copy defect:
  `UpdateMemoryLimit` creates a local `flags` value starting with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  creates `basicLimits` as a struct,
  copies it into `extendedInfo.BasicLimitInformation` in an object initializer,
  and only later sets `basicLimits.LimitFlags`.
  It then marshals `extendedInfo`,
  not `basicLimits`,
  into `SetInformationJobObject`:

```csharp
// JobObject.Net@2463738a0dc1:JobObject.Net/Job.cs:44-79
        public void UpdateMemoryLimit(uint? minPrcWorkingSet, uint? maxPrcWorkingSet, uint? maxJobVirtualMemory)
        {
            var flags = JOBOBJECT_BASIC_LIMIT_FLAGS.JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            var basicLimits = new JOBOBJECT_BASIC_LIMIT_INFORMATION();
            var extendedInfo = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION
            {
                BasicLimitInformation = basicLimits,

            };
            if (minPrcWorkingSet.HasValue && maxPrcWorkingSet.HasValue)
            {
                flags |= JOBOBJECT_BASIC_LIMIT_FLAGS.JOB_OBJECT_LIMIT_WORKINGSET;
                basicLimits.MinimumWorkingSetSize = (UIntPtr)minPrcWorkingSet.Value;
                basicLimits.MaximumWorkingSetSize = (UIntPtr)maxPrcWorkingSet.Value;

            }

            if(maxJobVirtualMemory.HasValue)
            {
                flags |= JOBOBJECT_BASIC_LIMIT_FLAGS.JOB_OBJECT_LIMIT_JOB_MEMORY;
                extendedInfo.JobMemoryLimit = (UIntPtr)maxJobVirtualMemory.Value;
            }


            basicLimits.LimitFlags = (uint)flags;

            int length = Marshal.SizeOf(typeof(JOBOBJECT_EXTENDED_LIMIT_INFORMATION));
            IntPtr extendedInfoPtr = Marshal.AllocHGlobal(length);
            Marshal.StructureToPtr(extendedInfo, extendedInfoPtr, false);

            if (!SetInformationJobObject(handle, JobObjectInfoType.ExtendedLimitInformation, extendedInfoPtr, (uint)length))
            {
                Marshal.FreeHGlobal(extendedInfoPtr);
                throw new Exception(string.Format("Unable to set extended information.  Error: {0}", Marshal.GetLastWin32Error()));
            }
            Marshal.FreeHGlobal(extendedInfoPtr);

        }
```

- The relevant types are value types:

```csharp
// JobObject.Net@2463738a0dc1:JobObject.Net/Job.cs:170-171
    [StructLayout(LayoutKind.Sequential)]
    struct JOBOBJECT_BASIC_LIMIT_INFORMATION
```

```csharp
// JobObject.Net@2463738a0dc1:JobObject.Net/Job.cs:192-201
    [StructLayout(LayoutKind.Sequential)]
    struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION
    {
        public JOBOBJECT_BASIC_LIMIT_INFORMATION BasicLimitInformation;
        public IO_COUNTERS IoInfo;
        public UIntPtr ProcessMemoryLimit;
        public UIntPtr JobMemoryLimit;
        public UIntPtr PeakProcessMemoryUsed;
        public UIntPtr PeakJobMemoryUsed;
    }
```

- Because `JOBOBJECT_BASIC_LIMIT_INFORMATION` is a struct,
  `BasicLimitInformation = basicLimits` at `Job.cs:50` copies the zeroed struct
  before `basicLimits.LimitFlags` is assigned at `Job.cs:68`.
  The `extendedInfo` passed to `SetInformationJobObject` at `Job.cs:74`
  therefore carries `LimitFlags == 0`,
  and the working-set fields set after the copy are also not copied back.
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is named at `Job.cs:46` and `Job.cs:163`
  but is never set in the structure sent to Win32 by the recorded commit.
- Assignment:
  `AddProcess(IntPtr processHandle)` returns the raw result of
  `AssignProcessToJobObject(handle, processHandle)`.
  Overloads accept a PID or a `System.Diagnostics.Process`
  and pass its handle:

```csharp
// JobObject.Net@2463738a0dc1:JobObject.Net/Job.cs:123-142
        public void Close()
        {
            Interop.CloseHandle(handle);
            handle = IntPtr.Zero;
        }

        public bool AddProcess(IntPtr processHandle)
        {
            return AssignProcessToJobObject(handle, processHandle);
        }

        public bool AddProcess(int processId)
        {
            return AddProcess(System.Diagnostics.Process.GetProcessById(processId));
        }

        public bool AddProcess(System.Diagnostics.Process process)
        {
            return AddProcess(process.Handle);
        }
```

- Closing:
  `Dispose` and `Close` call `Interop.CloseHandle(handle)`
  and set the handle to zero (`Job.cs:106-127`).
  No `TerminateJobObject` call exists anywhere in the repository;
  a search for
  `TerminateJobObject`,
  `GetCurrentProcess`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `STARTUPINFOEX` and `JOB_OBJECT_LIMIT_BREAKAWAY`
  found no match.
  There is also no `GetLastError` check on `CreateJobObject`,
  no `SetLastError = true` on `CreateJobObject` or `SetInformationJobObject`,
  and no check that the created handle is non-zero
  (`Job.cs:24-31,38`).
- Caller containment:
  the public `AddProcess` overloads accept any process handle or PID
  and do not reject the caller.
  A caller can therefore pass `Process.GetCurrentProcess()` or its own handle
  and assign the calling process itself;
  the library exposes no dedicated current-process helper
  and `Interop.cs` declares only `CloseHandle`.
  `ProcessFactory.CreateProcess` does not assign anything itself;
  it starts a child with
  `CREATE_BREAKAWAY_FROM_JOB | CREATE_NO_WINDOW`,
  returns a `Process` by PID and leaves assignment to the caller:

```csharp
// JobObject.Net@2463738a0dc1:JobObject.Net/Process.cs:16,75-98
        private const int CREATE_BREAKAWAY_FROM_JOB = 0x01000000;
```

```csharp
// JobObject.Net@2463738a0dc1:JobObject.Net/Process.cs:75-98
        public static System.Diagnostics.Process CreateProcess(string path, string args, string currentDirectory)
        {
            if (!File.Exists(path))
            {
                throw new ArgumentException("File does not exist");
            }
            ProcessInfo proc = new ProcessInfo();
            try
            {
                var inf = new StartupInfo();

                inf.cb = (uint)Marshal.SizeOf(typeof(StartupInfo));
                var cmd = path;
                if(!string.IsNullOrWhiteSpace(args))
                {
                    cmd += " " + args;
                }
                if (!CreateProcess(null, cmd, IntPtr.Zero, IntPtr.Zero, false, CREATE_BREAKAWAY_FROM_JOB | CREATE_NO_WINDOW, IntPtr.Zero, currentDirectory, ref inf, out proc))
                {
                    throw new InvalidOperationException("Couldn't create process");
                }

                return System.Diagnostics.Process.GetProcessById(proc.ProcessId);
            }
```

- The child is created without `CREATE_SUSPENDED`
  (`CREATE_SUSPENDED` at `Job.cs:10` is declared but unused)
  and runs before the caller calls `AddProcess`,
  so a descendant created in that window is outside the job.
  The factory is aimed at children that must break away from a job the
  caller already runs in (`README.md:5`,
  `Process.cs:11-13`),
  not at assigning the caller.
- Effect at prompt end and host exit:
  because the recorded source never applies
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  closing the job handle at `Job.cs:125` does not terminate processes
  associated with the job,
  and the library has no `TerminateJobObject` path.
  The tree-ending behaviour needed by H2 and H1 is absent from the source.
- Independent corroboration:
  GitHub issue and open pull request `#1`,
  `Fix pass by value issue`,
  opened 2015-12-10 by `gcnagel`,
  states:

```text
// GET https://api.github.com/repos/jmderuty/JobObject.Net/issues/1, body, accessed 2026-12-20
In UpdateMemoryLimit, extendedInfo.BasicLimitInformation was getting set before the fields were assigned, so none of the BasicLimitInformation fields had any effect.
```

- The pull request files API shows the patch moves
  `extendedInfo.BasicLimitInformation = basicLimits;` after
  `basicLimits.LimitFlags = (uint)flags;`
  and also changes the structs to classes.
  Pull request `#1` is still open and unmerged,
  with head commit `ec54170ce5065ea5f9be14211ba5f729a9ec2010`.
  Issue `#2`,
  `Current master fails, gcnagel's master works`,
  opened 2018-10-25 by `fidergo-stephane-gourichon`,
  reports:

```text
// GET https://api.github.com/repos/jmderuty/JobObject.Net/issues/2, body, accessed 2026-12-20
On Windows 7 and Windows 10, this failed to close external process.

But it works with commit  https://github.com/gcnagel/JobObject.Net/commit/ec54170ce5065ea5f9be14211ba5f729a9ec2010

Clearly, this pull request is relevant in my experience: https://github.com/jmderuty/JobObject.Net/pull/1
```

## .NET target and PowerShell 7.7 loadability

- Target framework from the project files:
  all three project files use
  `<TargetFrameworkVersion>v4.5</TargetFrameworkVersion>`:
  `JobObject.Net/JobObject.Net.csproj:12`,
  `JobObject.Test/JobObject.Test.csproj:12` and
  `JobObject.Test.ChildProcess/JobObject.Test.ChildProcess.csproj:12`.
  The library project declares `<OutputType>Library</OutputType>`
  at `JobObject.Net/JobObject.Net.csproj:8`.
- Project excerpt:

```xml
<!-- JobObject.Net@2463738a0dc1:JobObject.Net/JobObject.Net.csproj:1-14 -->
﻿<?xml version="1.0" encoding="utf-8"?>
<Project ToolsVersion="14.0" DefaultTargets="Build" xmlns="http://schemas.microsoft.com/developer/msbuild/2003">
  <Import Project="$(MSBuildExtensionsPath)\$(MSBuildToolsVersion)\Microsoft.Common.props" Condition="Exists('$(MSBuildExtensionsPath)\$(MSBuildToolsVersion)\Microsoft.Common.props')" />
  <PropertyGroup>
    <Configuration Condition=" '$(Configuration)' == '' ">Debug</Configuration>
    <Platform Condition=" '$(Platform)' == '' ">AnyCPU</Platform>
    <ProjectGuid>{6903C348-E0D1-4423-9218-44FD596CF3B1}</ProjectGuid>
    <OutputType>Library</OutputType>
    <AppDesignerFolder>Properties</AppDesignerFolder>
    <RootNamespace>JobObject.Net</RootNamespace>
    <AssemblyName>JobObject.Net</AssemblyName>
    <TargetFrameworkVersion>v4.5</TargetFrameworkVersion>
    <FileAlignment>512</FileAlignment>
  </PropertyGroup>
```

- The test and child-process projects also target `v4.5`,
  and both `App.config` files declare
  `<supportedRuntime version="v4.0" sku=".NETFramework,Version=v4.5" />`.
- The own project files therefore target only .NET Framework 4.5,
  an old-style non-SDK library assembly,
  and declare no `netstandard`,
  `netcoreapp` or `net11` target,
  no `TargetFrameworks` multi-targeting,
  no SDK attribute and no `Directory.Build.props`.
- PowerShell 7.7 runtime:
  Microsoft Learn
  `Differences between Windows PowerShell 5.1 and PowerShell 7.x`
  states "PowerShell 7.7 - Built on .NET 11.0.100-preview.4"
  (<https://learn.microsoft.com/en-us/powershell/scripting/whats-new/differences-from-windows-powershell>).
- .NET Framework compatibility:
  Microsoft Learn
  `Analyze your dependencies to port code from .NET Framework to .NET`
  states that starting with .NET Standard 2.0 the .NET Framework compatibility
  mode was introduced,
  that it "allows .NET Standard and .NET Core projects to reference .NET
  Framework libraries",
  and that "Referencing .NET Framework libraries doesn't work for all
  projects,
  such as if the library uses Windows Presentation Foundation (WPF) APIs"
  (<https://learn.microsoft.com/en-us/dotnet/core/porting/third-party-deps>).
  The same PowerShell article says that with .NET Standard 2.0 PowerShell can
  load many traditional Windows PowerShell modules without modification.
- Unavailable technology check:
  Microsoft Learn
  `.NET Framework technologies unavailable on .NET`
  lists AppDomains,
  remoting,
  code access security,
  security transparency,
  `System.EnterpriseServices`,
  Workflow Foundation,
  some reflection emit APIs,
  multi-module assemblies and XSLT script blocks
  (<https://learn.microsoft.com/en-us/dotnet/core/porting/net-framework-tech-unavailable>).
  The inspected source uses none of those;
  it uses `System.Diagnostics.Process`,
  `Marshal`,
  basic BCL types and `kernel32.dll` P/Invoke calls.
- Loadability assessment:
  PowerShell 7.7 runs on .NET 11 and its `Add-Type -Path` can load an assembly
  from a path;
  under .NET Framework compatibility mode the .NET Framework 4.5 class library
  has an API surface available on .NET 11 and no listed unavailable technology,
  so it is loadable in principle by PowerShell 7.7 on Windows x64.
  This is a source and documentation reading,
  not an executed load;
  the project itself provides no modern target and no compatibility evidence,
  and `Add-Type` and Windows runtime loading were not run by this record.
  The hard-gate outcome does not turn on loadability because H1 and H2 fail in
  the source regardless.

## Tests and CI

- Test project:
  `JobObject.Test/JobObject.Test.csproj` is a console executable
  (`<OutputType>Exe</OutputType>`,
  `TargetFrameworkVersion v4.5`)
  referencing `JobObject.Net`.
- `JobObject.Test/Program.cs:12-22` creates a `Job`,
  starts `JobObject.Test.ChildProcess.exe` through `ProcessFactory.CreateProcess`,
  calls `job.AddProcess(prc)` and then blocks on `Console.Read()`.
  It has no assertions,
  no pass or fail condition,
  no test framework package and no automated runner.
- `JobObject.Test.ChildProcess/Program.cs:11-14` only calls
  `System.Diagnostics.Debugger.Launch()`.
- `JobObject.Net/Properties/AssemblyInfo.cs:37-38` carries
  `InternalsVisibleTo` for assemblies named `JobObject.Net.Tests` and
  `JobObject.Net.Explorables`,
  but no such project exists in the repository tree.
- CI:
  the clone has no `.github` directory or workflow file;
  `GET https://api.github.com/repos/jmderuty/JobObject.Net/contents/.github`
  returned HTTP 404 on 2026-12-20.
  No CI configuration of another hosting system was found in the tree.
- Fuzzing,
  mutation and coverage:
  none found in the repository.
- Read outcome:
  the repository contains a manual console demonstration and a debugger-launch
  child,
  not an automated test suite,
  and no Windows CI gate.

## Maintenance audit

- Tracker sample:
  `GET /repos/jmderuty/JobObject.Net/issues?state=all&per_page=100` returned
  issue records `#1` and `#2`.
  `#1` is the pull request `#1` mirrored as an issue;
  `#2` is the only non-pull-request issue.
  Both are open.
- Last 12 months:
  `GET /repos/jmderuty/JobObject.Net/issues?state=all&since=2025-12-20T00:00:00Z`
  returned no entries;
  there are no issues or pull requests created or updated in the last 12 months.
- Issue sample and maintainer actions:
  issue `#2` (`Current master fails, gcnagel's master works`,
  opened 2018-10-25
  by `fidergo-stephane-gourichon`) has no comments,
  no labels,
  no assignees,
  no milestone and no maintainer action.
- Pull-request sample:
  pull request `#1` (`Fix pass by value issue`,
  opened 2015-12-10 by `gcnagel`,
  head commit `ec54170ce5065ea5f9be14211ba5f729a9ec2010`)
  has no comments,
  no review comments,
  no reviews,
  no labels,
  no assignees,
  no milestone and is unmerged and open.
  It is an unreviewed external fix for the kill-on-close defect.
- Maintainer concentration:
  every commit in the GitHub commit list is authored by Jean-Michel Deruty;
  no second maintainer,
  maintainer review,
  label,
  assignment,
  closure or milestone action appears in the sampled issue and pull request records.
- Releases,
  publish and changelog:
  `GET /repos/jmderuty/JobObject.Net/releases` returned no releases;
  `GET /repos/jmderuty/JobObject.Net/tags` returned no tags;
  no NuGet package was found;
  no changelog file exists in the repository tree.
  There is no maintenance merge that reached a release.
- Abandonment evidence:
  the default-branch head is the 2015-05-01 commit,
  the recorded `pushed_at` is 2015-12-10T02:19:16Z while the only branch head
  remains the 2015-05-01 commit,
  the unmerged fix pull request has remained open since 2015-12-10,
  and the bug report has remained unanswered since 2018-10-25.
- Classification:
  abandoned or effectively unmaintained.
  The repository is not archived,
  but the recorded source has had no default-branch commit since 2015,
  no release,
  no CI,
  no maintainer response to the open fix or bug report,
  and no activity in the last 12 months.
  Maintenance is not the screening hard-gate exit;
  the hard-gate failure is in the source behaviour.

## Hard-gate outcome and reason

- Outcome:
  exits before finalist validation.
  It is not hard-gate confirmed and is not a finalist.
- Deciding evidence:
  hard constraints H1 and H2 fail from the recorded source.
  The constructor creates a job object (`JobObject.Net/Job.cs:38`),
  and the class names `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  (`JobObject.Net/Job.cs:46,163`),
  but `UpdateMemoryLimit` copies the zeroed value-type
  `JOBOBJECT_BASIC_LIMIT_INFORMATION` into `extendedInfo` at
  `JobObject.Net/Job.cs:50` before setting `LimitFlags` at
  `JobObject.Net/Job.cs:68`,
  and passes `extendedInfo` to `SetInformationJobObject` at
  `JobObject.Net/Job.cs:74`.
  The limit flags sent to Win32 are therefore zero,
  so closing the job handle at `JobObject.Net/Job.cs:125` does not terminate
  processes associated with the job.
  The library has no `TerminateJobObject` call,
  so H2 (one job object that ends its processes when closed) is not met,
  and H1 (worker and descendants end when the prompt ends and when the
  PowerShell host exits or is killed) is not met.
  An unmerged 2015 pull request fixes the pass-by-value defect,
  and an open issue reports the master failure and the fix,
  corroborating the source defect.
- Category fit:
  pass.
  The candidate is an inspectable C# .NET class library a PowerShell 7 hook
  could load in principle,
  not a Rust crate for the worker.
- Licence and provenance at H4:
  pass.
  Apache-2.0 is compatible with `LGPL-3.0-or-later`,
  the source is inspectable,
  and no prebuilt artifact exists.
- Required platform:
  the API surface is Windows-only by P/Invoke and .NET Framework 4.5 by project
  file;
  PowerShell 7.7 loadability under .NET 11 compatibility mode is expected from
  the source and Microsoft documentation but was not executed.
- Constraints H3 and H5:
  not reached as deciding gates because H1 and H2 fail.
  The library provides no pipe watcher,
  no prompt lifecycle and no worker or result output handling,
  and its `ProcessFactory` starts an unsuspended breakaway child before the
  caller assigns it.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  binary,
  script,
  compiler or Windows guest run of `JobObject.Net`.
  The external execution gate is not passed;
  no execution manifest was needed for read-only source and API reads.
- No Windows guest was started by this run.
  Claims about job object close behaviour rest on the Win32 semantics cited in
  the vet report and on the source defect,
  and the GitHub issues are independent user reports,
  not runs by this record.
- PowerShell 7.7 loading of the .NET Framework 4.5 assembly was not executed.
  The loadability statement rests on the project files,
  the Microsoft Learn pages cited in section
  `.NET target and PowerShell 7.7 loadability`,
  and the source API surface.
- The clone is shallow and lives under the run scratch folder and expires;
  every citation names the upstream repository path and commit instead of a
  scratch path.
- Source file hashes cover the files cited in this record;
  the rest of the tree was read without recording separate hashes.
- The GitHub API does not expose a NuGet publish record;
  the NuGet flat-container and search reads on 2026-12-20 found no package
  from this repository.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.
