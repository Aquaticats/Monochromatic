# Targeted evidence: JobObjectSharp 1.1.0 (`udaken/JobObjectSharp`)

Status:
agent-written targeted source evidence for the Windows job-object vet.
This run read the candidate's source and project files,
its GitHub metadata,
its issue and pull-request history,
and its NuGet search record only.
The clone was read-only:
nothing was built,
installed,
tested or executed.
This record is not approved by the owner and is not final.
It recommends nothing,
scores nothing,
ranks nothing,
and does not edit the vet report.
The governing vet report is [the Windows job-object vet report][vet-report],
whose section `Serious alternatives after category screening` names `jobobject-sharp`.

## Candidate identity, access and provenance

- Candidate:
  `JobObjectSharp`,
  C# .NET class library in `udaken/JobObjectSharp`,
  version `1.1.0` in the manifest,
  default branch `master`.
- Pinned revision:
  commit `88be2f036c2adb8017c69ccde912c69235fc60f9`,
  authored and committed `2019-03-31T16:41:16Z`,
  subject `Add Terminate method.`,
  tree read at that commit.
- Repository metadata from `gh api repos/udaken/JobObjectSharp` on 2026-12-20:
  created `2019-03-31T13:03:24Z`,
  updated `2019-05-04T23:37:11Z`,
  pushed `2019-05-04T23:37:10Z`,
  default branch `master`,
  license detector `MIT`,
  archived `false`,
  open issues `0`,
  forks `0`,
  stars `0`.
- Clone command and access:
  `gh repo clone udaken/JobObjectSharp <run-scratch-folder>/JobObjectSharp -- --depth 1`,
  run from the repository root on Linux `7.3.9-2-cachyos` `x86_64` with access date 2026-12-20.
  The clone lives in the run's scratch folder and is not cited as durable evidence;
  every path below is relative to the clone root and reproducible with that command
  at commit `88be2f036c2adb8017c69ccde912c69235fc60f9`.
- Whole repository tree at that commit,
  read with `gh api repos/udaken/JobObjectSharp/git/trees/master?recursive=1`:
  `JobObjectSharp/JobObject.cs`,
  `JobObjectSharp/JobObjectSharp.csproj`,
  `JobObjectSharp.Sample/JobObjectSharp.Sample.csproj`,
  `JobObjectSharp.Sample/Program.cs`,
  `JobObjectSharp.sln`,
  `LICENSE`,
  and `.gitignore`.
  No README,
  changelog,
  test project,
  workflow directory or other source file exists.
- Source file checksums,
  computed with `sha256sum` in the clone:
  `JobObjectSharp/JobObject.cs` `fb6b1991ab69562d3d2b6b2f7b689c96c29e4734c7e01206d1df1d725698fab3`;
  `JobObjectSharp/JobObjectSharp.csproj` `95880d6c2f330e162b1029123ff0add4f598f04e966e505c5778222c23344203`;
  `LICENSE` `de326c32db69e48b89ee534b5d1133bb4f7cd0f8adf7f5e462ed99338d061c24`.
- Commit history from `gh api repos/udaken/JobObjectSharp/commits?per_page=100`:
  every commit is authored and committed on 2019-03-31 by `udaken`;
  the API returns commit `2859f98776df` `Initial commit`,
  `ae150de97120` `Add sources`,
  `ae8b6b5a7051` `Add Sample Project`,
  and `88be2f036c2a` `Add Terminate method.`.
  The contributor API returns only `udaken`.
  Branch API returns only `master`;
  tag API returns `[]`;
  release API returns `[]`;
  tag and release history is empty.
- Published package search on 2026-12-20:
  `curl https://api.nuget.org/v3-flatcontainer/jobobjectsharp/index.json` returned `BlobNotFound`;
  `curl https://api.nuget.org/v3/registration5-gz-semver2/jobobjectsharp/index.json` returned `BlobNotFound`;
  `curl 'https://azuresearch-usnc.nuget.org/query?q=JobObjectSharp&prerelease=false&take=20'` returned `totalHits` `0`.
  No published NuGet package exists for this candidate despite
  `<GeneratePackageOnBuild>true</GeneratePackageOnBuild>` in the manifest.

## Licence and dependency surface

### Licence

- `LICENSE:1` is `MIT License`;
  `LICENSE:3` is `Copyright (c) 2019 udaken`;
  `LICENSE:5-21` is the standard MIT permission and warranty text.
- `gh api repos/udaken/JobObjectSharp/license` names the file `LICENSE`,
  and `gh api repos/udaken/JobObjectSharp` reports SPDX `MIT`.
- MIT is a permissive licence compatible with the repository's
  `LGPL-3.0-or-later` requirement in the vet report's hard constraint H4.
- No other licence file or third-party notice exists in the repository tree.

### Manifest and dependency surface

- `JobObjectSharp/JobObjectSharp.csproj:1-13` is the whole library manifest:
  `Microsoft.NET.Sdk` at line 1,
  `<TargetFramework>netstandard2.0</TargetFramework>` at line 4,
  `<GeneratePackageOnBuild>true</GeneratePackageOnBuild>` at line 5,
  authors and company `Kenichi Uda` at lines 6-7,
  and version `1.1.0.0` and `1.1.0` at lines 8-10.
- The manifest declares no `PackageReference`,
  no `ProjectReference`,
  no runtime or optional dependency,
  no build target or lifecycle script,
  no downloaded binary,
  and no native or generated artifact.
- `JobObjectSharp/JobObject.cs:1-4` imports only `System`,
  `System.ComponentModel`,
  `System.Runtime.InteropServices`,
  and `Microsoft.Win32.SafeHandles`.
- The only external boundary is the `kernel32.dll` P/Invoke block at `JobObjectSharp/JobObject.cs:222-264`.
  It declares `SetInformationJobObject`,
  `AssignProcessToJobObject`,
  `OpenProcess`,
  `OpenJobObject`,
  `CreateJobObject`,
  `CloseHandle`,
  and `TerminateJobObject`.
- `JobObjectSharp.Sample/JobObjectSharp.Sample.csproj:1-12` is a separate sample
  executable targeting `netcoreapp2.1` at line 5 and referencing the library project at lines 8-10.
  It adds no package dependency to the library.
- `JobObjectSharp.sln:1-31` contains only the library and sample projects.
- No same-author package is declared as a dependency;
  this repository has one library project and one sample project.
- There is no transitive dependency tree to expand because no package reference exists.
  The library relies on the `netstandard2.0` reference assemblies supplied by the .NET SDK.

## .NET target and PowerShell 7.7 (.NET 11) loadability

- `JobObjectSharp/JobObjectSharp.csproj:1,4` declares an SDK-style library project targeting `netstandard2.0`,
  with no `OutputType` override,
  so the SDK defaults to a class library.
- The sample project targets `netcoreapp2.1`
  (`JobObjectSharp.Sample/JobObjectSharp.Sample.csproj:4-5`);
  it does not set the library's target.
- Microsoft Learn,
  `.NET Standard`,
  section `.NET Standard versions`,
  accessed 2026-12-20 at
  <https://learn.microsoft.com/en-us/dotnet/standard/net-standard?tabs=net-standard-2-0>,
  lists under `.NET Standard 2.0` version support:
  `.NET and .NET Core | 2.0, 2.1, 2.2, 3.0, 3.1, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0`.
  The same page,
  section `.NET 5+ and .NET Standard`,
  says:
  `For existing code that targets .NET Standard 2.0 or later, there's no need to change the TFM
  just to use a newer .NET release. .NET 10 and .NET 11 implement .NET Standard 2.1 and earlier.`
- The API used by the library for process handles,
  `System.Diagnostics.Process.SafeHandle`,
  is documented at
  <https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.safehandle?view=netstandard-2.0>
  as applying to `.NET Standard 2.0, 2.1` and `.NET 11`
  (access date 2026-12-20).
- PowerShell 7.7 runs on .NET 11 as recorded in the vet report and its prototype record
  (`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md`).
  Therefore the documented .NET support makes this `netstandard2.0` class library
  loadable by PowerShell 7.7 on .NET 11 on Windows x64.
- `JobObject.cs` P/Invokes `kernel32.dll` only;
  all other referenced types are BCL types available in `netstandard2.0`.
  The library is Windows-only at call time because of that P/Invoke,
  which fits the Windows x64 target.
- Loadability is confirmed from the project manifest and Microsoft support documentation,
  not from a runtime load:
  this run started no Windows guest and ran no third-party code.
  An actual load and call by PowerShell 7.7 remains for finalist validation.

## Production source: job object creation, kill-on-close and assignment

### Job creation

`JobObjectSharp/JobObject.cs:10-37` creates and configures the job.
The public factory is lines 10-28,
and the private constructors are lines 30-37.

```csharp
// JobObjectSharp/JobObject.cs:32-37
private JobObject(string name = null)
{
    SafeHandle = Native.CreateJobObject(IntPtr.Zero, name);
    if (SafeHandle.IsInvalid)
        throw new Win32Exception();
}
```

- `CreateAsKillOnJobClose()` at `JobObjectSharp/JobObject.cs:10` calls `new JobObject()` at line 12,
  which uses the default `name = null`
  and passes `IntPtr.Zero` attributes and a null name to `CreateJobObject` at line 34.
- The P/Invoke declaration at `JobObjectSharp/JobObject.cs:254-255` is
  `[DllImport("kernel32.dll", SetLastError = true)]` `CreateJobObject(IntPtr lpJobAttributes, string lpName)`,
  returning `SafeJobHandle`.
- An invalid handle throws `Win32Exception` at line 36.
- The public API has no overload that creates a named job or a job without kill-on-close;
  the only public creation entry is `CreateAsKillOnJobClose()`,
  and the named handle constructor and `Open(string name)` helper are private at lines 32 and 39.

### Kill-on-close

`JobObjectSharp/JobObject.cs:10-28` sets kill-on-close on the new job.

```csharp
// JobObjectSharp/JobObject.cs:14-25
var jobInfo = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
{
    BasicLimitInformation = new JOBOBJECT_BASIC_LIMIT_INFORMATION()
    {
        LimitFlags = JobObjectLimit.KillOnJobClose
    },
};
var size = Marshal.SizeOf(typeof(JOBOBJECT_EXTENDED_LIMIT_INFORMATION));
if (!Native.SetInformationJobObject(
        job.SafeHandle,
        JobObjectInfoClass.ExtendedLimitInformation,
        ref jobInfo,
        size))
{
    throw new Win32Exception();
}
```

- `JobObjectLimit.KillOnJobClose` is declared as `0x00002000` at `JobObjectSharp/JobObject.cs:181`.
- `CreateAsKillOnJobClose()` calls the `SetInformationJobObject` overload for `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`
  at `JobObjectSharp/JobObject.cs:231-236`,
  which is the Win32 `JobObjectExtendedLimitInformation` class value `9` declared at `JobObjectSharp/JobObject.cs:157`.
- A failed `SetInformationJobObject` call throws `Win32Exception` at line 24.
- The job limit flags set only `KillOnJobClose`.
  The `BreakawayOk` and `SilentBreakawayOk` flags are declared at
  `JobObjectSharp/JobObject.cs:179-180` but are not set by the factory,
  so no breakaway permission is enabled by this library.
- `JobObject.Dispose` at `JobObjectSharp/JobObject.cs:82-98` disposes `SafeHandle`,
  and `SafeJobHandle.ReleaseHandle` at line 113 calls `Native.CloseHandle(base.handle)`.
  Closing the last handle is the Win32 trigger for `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  recorded in the vet report's primary Windows API evidence.
- `Terminate(int exitCode = 0)` at `JobObjectSharp/JobObject.cs:69-75` calls
  `Native.TerminateJobObject` (`JobObjectSharp/JobObject.cs:261-263`) and throws `Win32Exception` on failure.

### Assignment and containment scope

`JobObjectSharp/JobObject.cs:47-67` assigns an existing process to the job.

```csharp
// JobObjectSharp/JobObject.cs:47-67
public void AssignProcess(int processId)
{
    using (var hProcess = Native.OpenProcess(
        ProcessAccessFlags.SetQuota | ProcessAccessFlags.Terminate, false, processId))
    {
        AssignProcess(hProcess);
    }
}

public void AssignProcess(System.Diagnostics.Process process)
    => AssignProcess(process.SafeHandle);

public void AssignProcess(SafeProcessHandle hProcess)
{
    if (hProcess.IsInvalid)
        throw new ArgumentException(nameof(hProcess));

    if (!Native.AssignProcessToJobObject(SafeHandle, hProcess))
    {
        throw new Win32Exception();
    }
}
```

- `AssignProcess(int)` opens the target with `PROCESS_SET_QUOTA` and
  `PROCESS_TERMINATE` at `JobObjectSharp/JobObject.cs:49, 127, 120`,
  and the P/Invoke `OpenProcess` is declared at lines 242-246.
- `AssignProcess(Process)` uses `Process.SafeHandle` at line 56.
- `AssignProcess(SafeProcessHandle)` checks `IsInvalid` and throws `ArgumentException` at lines 60-61,
  then calls `AssignProcessToJobObject` (`JobObjectSharp/JobObject.cs:238-240`)
  and throws `Win32Exception` at lines 63-66 on failure.
- The library never starts or creates a process:
  `JobObject.cs` has no `Process.Start`,
  no `CreateProcess`,
  no `STARTUPINFOEX`,
  no `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  no suspended-start path,
  and no resume call.
  The only `Process.Start` in the repository is the sample at `JobObjectSharp.Sample/Program.cs:12`,
  which starts `notepad.exe`,
  waits for input idle at line 13,
  assigns it at line 17,
  and lets the `using` block dispose the job at line 19.
- The library can therefore contain any process the caller passes to it,
  including the caller itself:
  the caller can pass its own process identifier to `AssignProcess(int)`
  or its own handle to `AssignProcess(SafeProcessHandle)`.
  It is not restricted to children it starts,
  because it starts none.
  It also does not automatically include the caller or any child:
  the caller chooses the process,
  and Windows inheritance applies after a parent
  is already in the job because the factory leaves breakaway flags unset.
- `AssignProcess(Process)` relies on `Process.SafeHandle`.
  Microsoft Learn documents that property's handle as `only available if the calling component started the process`
  (<https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.safehandle?view=netstandard-2.0>,
  access date 2026-12-20),
  so self-assignment through the integer or handle overload is the path the source provides for the caller itself.
- Assignment happens after process creation.
  The library exposes no atomic create-and-assign operation and no suspended start,
  so a child created between the caller's `Start` and its `AssignProcess` call can escape the job until assignment.
  This is the same narrow start-to-assignment race the vet report records
  for the PowerShell prototype,
  and the library leaves closing it to the caller.

## Source quality and error handling

- The implementation is one source file,
  `JobObjectSharp/JobObject.cs`,
  with a small public surface:
  `CreateAsKillOnJobClose`,
  `AssignProcess` overloads,
  `Terminate`,
  `Dispose`,
  and the exposed `SafeJobHandle`.
- It uses no nullable reference annotations,
  no analyzer settings,
  no lint configuration,
  no generated code,
  and no XML documentation.
- Failures from `CreateJobObject`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject` and `TerminateJobObject` throw `Win32Exception` with the last Win32 error;
  an invalid process handle throws `ArgumentException`.
- `AssignProcess(int)` does not check the opened handle for invalidity before calling
  `AssignProcess(SafeProcessHandle)`,
  so an `OpenProcess` failure reaches the `ArgumentException` at line 61 rather than a `Win32Exception`.
- The Win32 struct layouts,
  enum values and P/Invoke signatures are in `JobObjectSharp/JobObject.cs:115-264`.
- No native or Wasm code,
  network access,
  filesystem access,
  credential handling,
  or serialization boundary appears in the library source.

## Tests and CI

- The repository tree contains no test project,
  no test framework reference,
  no test file,
  no assertion,
  no property test,
  no fuzz target and no mutation harness.
- `JobObjectSharp.Sample/Program.cs:10-20` is a manual console example only:
  it starts `notepad.exe`,
  assigns it,
  and disposes the job.
  It contains no pass/fail check and is not run from any test runner.
- `gh api repos/udaken/JobObjectSharp/actions/workflows` returns `{"total_count":0,"workflows":[]}`;
  no `.github` directory exists in the tree.
- There is no coverage configuration or published coverage report,
  and no CI job of any kind.
- Test and CI status:
  absent.
  This is recorded inline as the skill requires and is a soft maintenance concern,
  not one of the screening hard-gate failure conditions.

## Maintenance audit

- Issues:
  `gh api 'repos/udaken/JobObjectSharp/issues?state=all&per_page=100'` returned no rows.
  No issue exists,
  so there are no issues created or updated in the last 12 months,
  no stale unanswered bugs,
  no security reports and no abandonment comments.
  The at-most-20 rule means all existing issues were inspected;
  none exist.
  Maintainer comments and maintainer actions are therefore zero,
  with no backlog to triage.
- Pull requests:
  `gh api 'repos/udaken/JobObjectSharp/pulls?state=all&per_page=100'` returned no rows.
  No pull request exists,
  so there is no merge latency,
  no review history,
  and no unreviewed external fix to measure.
- Commits and ownership:
  all commits returned by the commit API are from 2019-03-31 and authored by `udaken`;
  the contributor API returns only `udaken` with all contributions.
  Maintainer concentration is total:
  one author owns every commit.
- Releases and publishing:
  the release API returned `[]`,
  the tag API returned `[]`,
  the tree has no changelog,
  and NuGet searches return no package.
  There is no published artifact or release for a maintenance merge to reach.
- Activity window:
  repository metadata reports last push `2019-05-04T23:37:10Z`
  and last update `2019-05-04T23:37:11Z`,
  while every returned commit is dated 2019-03-31.
  The repository is not archived,
  but no commit,
  release or tracker activity exists after 2019.
- Classification:
  zero tracker activity is low-signal,
  not proof of health;
  combining it with the empty release history,
  absent tests and CI,
  and single-author history gives evidence of a dormant project with no observed maintenance activity.
  This bears on soft criterion C7,
  not on a hard gate.

## Hard-gate outcome

Outcome:
hard-gate confirmed;
the candidate becomes a finalist,
with limits recorded for finalist validation.
No screening or targeted hard-gate failure is proven by the evidence read.

Deciding evidence by gate:

- Category fit:
  pass.
  The repository is an inspectable open-source .NET class library
  (`JobObjectSharp/JobObjectSharp.csproj:1,4`),
  matching the PowerShell 7 hook maker category in the vet report.
- Licence:
  pass.
  `LICENSE:1-21` is MIT,
  compatible with `LGPL-3.0-or-later` (H4).
- Source inspectability and provenance:
  pass.
  The complete source is readable at commit `88be2f036c2adb8017c69ccde912c69235fc60f9`;
  the manifest and source have no external package or generated artifact dependency;
  no prebuilt binary exists to require mapping,
  and no NuGet package is published.
  The source itself is the build input at the pinned commit.
- Security boundary:
  pass for the targeted read.
  The library exposes only job creation,
  limit setting,
  process assignment,
  termination and handle disposal over `kernel32.dll` P/Invoke;
  it has no network,
  filesystem,
  credential or dynamic-code path.
- Platform and loadability:
  pass from project files and Microsoft documentation.
  `netstandard2.0` is supported by .NET 11 per the `.NET Standard` support table,
  so the PowerShell 7.7 hook on .NET 11 can load it on Windows x64;
  the `kernel32.dll` P/Invoke is Windows-only and matches the target.
  Runtime load and call were not exercised here.
- H1 and H2 capability:
  pass at targeted source evidence.
  `JobObject.cs:10-28,32-37` creates a job and sets `KillOnJobClose`;
  `JobObject.cs:47-67` assigns an existing process;
  `JobObject.cs:69-75,95-98,113` terminate the job and close the handle.
  The factory sets no breakaway flag,
  so Windows default child inheritance applies
  after a process is assigned.
  The source does not close the start-to-assignment race and does not start processes,
  which is recorded as a caller-controlled integration limit rather than a missing primitive.
- H3:
  pass at library level.
  The library stores no process number and changes no shell job state;
  it holds only the job handle and operates on the target passed to `AssignProcess`.
- H4:
  pass.
  MIT licence;
  source inspectable;
  no prebuilt artifact to map to source.
- H5:
  pass at library level.
  No extra process is required;
  the library runs in the PowerShell hook process.
  The hook's load method,
  job lifetime and prompt-cycle integration remain for finalist validation.

Limits and open items for finalist validation:

- No runtime load by PowerShell 7.7 on Windows x64 was run in this evidence task.
- No Windows guest behavior check of job creation,
  assignment,
  child inheritance,
  kill-on-close or host-kill was run.
- No build,
  test or CI command was run,
  because this task runs no third-party code
  and the project has no test or CI suite.
- The consumer must supply a process-start and assignment order that closes the start-to-assignment race;
  the library provides no suspended start or atomic create-and-assign.
- The library has no release or NuGet package;
  the consumer must build it from the pinned source or take its own source snapshot.
- The project shows no maintenance activity after 2019 and no tests or CI,
  which remains a soft-evidence concern for finalist evaluation.

No score,
sensitivity,
ranking or recommendation is recorded in this file.

[vet-report]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
