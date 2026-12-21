# Targeted source evidence: `fs-processes` (`williamb1024/fs-processes`)

Unapproved and non-final.
This is one candidate's targeted source evidence record for [the Windows job-object vet report][vet-report].
It recommends nothing,
scores nothing and ranks nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `fs-processes` from [`williamb1024/fs-processes`][repo],
  NuGet package `Fs.Processes` version `0.1.21`,
  default branch `master`,
  commit `43dbf5fc2cd21c463bbc02dfb7654e124085c3b7`,
  authored and committed `2023-03-06T02:09:59Z`
  (shown by shallow clone as `2023-03-05T20:09:59-06:00`),
  subject `updated wrong line of code`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`][skill] at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`][design],
  sections `When a prompt starts and ends`,
  `Each shell` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through P/Invoke;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:17:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  worktree `/home/user/Monochromatic` on Linux `7.3.9-2-cachyos` `x86_64`,
  with the repository's Git wrapper;
  no container or VM image was used.
- What was done and checked:
  cloned the repository with `gh repo clone williamb1024/fs-processes <run-scratch-folder>/fs-processes -- --depth 1`
  (exit status 0);
  read the root files,
  the solution and library project,
  the full `Source/Fs.Processes` tree,
  the samples and documentation sources;
  downloaded NuGet package `0.1.21` and its registration and catalog records,
  listed the package entries and read its `.nuspec`;
  queried GitHub metadata,
  branches,
  tags,
  releases,
  commits,
  contributors,
  issues,
  issue comments,
  pull requests,
  pull-request reviews,
  review comments and Actions workflows;
  read the .NET 11.0.1 source of `System.Diagnostics.Process`
  and `ProcessUtils` in `dotnet/runtime`;
  computed SHA-256 for the cited files and the NuGet package;
  ran no candidate code,
  build,
  test,
  sample,
  script,
  compiler or Windows guest.
  The external execution gate is not passed;
  no execution manifest was needed for read-only inspection.

## Candidate identity, provenance and package

- Repository metadata from `gh api repos/williamb1024/fs-processes` on 2026-12-20:
  created `2018-04-11T22:47:40Z`,
  updated `2025-08-19T06:11:52Z`,
  pushed `2023-03-06T02:10:02Z`,
  default branch `master`,
  licence detector `MIT`,
  archived `false`,
  disabled `false`,
  `10` stars,
  `4` forks,
  `2` open issues,
  homepage `https://williamb1024.github.io/fs-processes/`,
  topics `async-await`,
  `csharp`,
  `jobobject`,
  `process`,
  `windows`.
- Clone and revision:
  the shallow clone at `<run-scratch-folder>/fs-processes` is at `43dbf5fc2cd21c463bbc02dfb7654e124085c3b7`;
  the GitHub API branch list returned only `master` at that commit;
  the tag API returned `[]`;
  the release API returned `[]`;
  the Actions workflows API returned `{"total_count":0,"workflows":[]}`.
  The clone is not cited as durable evidence;
  every source path below is relative to that clone root and reproducible at the recorded commit.
- Commit history from `gh api repos/williamb1024/fs-processes/commits`:
  the API reports 36 commits in total;
  the latest commits are `43dbf5fc2cd2` `updated wrong line of code` on 2023-03-06,
  `1c7aa7ae1cc6` `do not cancel when last process exits` on 2023-03-06,
  `62bb65be34bc` `target 4.8 for samples and remove nullable indicator` on 2023-03-05,
  `206aa7426352` merge of pull request 9 on 2023-02-16,
  `366c73072ffd` merge of pull request 8 on 2020-11-26,
  and earlier commits back to 2018-04-12.
  The contributor API returned `williamb1024` with 34 contributions and `aabizri` with 1;
  pull request 8's commit is authored by Marco Borm.
- Published package:
  NuGet flat-container `fs.processes` returned versions `0.1.9`,
  `0.1.13`,
  `0.1.14`,
  `0.1.16`,
  `0.1.19`,
  `0.1.20`,
  `0.1.21`.
  The published and listed version `0.1.21` was published `2023-03-06T02:10:32.343Z`;
  `0.1.20` is unlisted;
  the latest listed version is `0.1.21`.
  Its catalog entry is [the NuGet catalog record][nuget-catalog],
  package content is `Fs.Processes.0.1.21.nupkg`,
  package size `159168` bytes,
  SHA-512 base64 hash `6xKMvRvoV1CW1IRgBhx6SnqaCE5jDWH8xO7/ihrDgNhJ2ZKKDArR0TBBB/chp44wC/d8NgLgw8UlhUh6V9YPQw==`,
  and downloaded `.nupkg` SHA-256 `f9d30f9f7f6d74a2d8ec1e5f6202731085ed9aa822338c71b6e49b4504a51297`.
  The package entries are `lib/net46/Fs.Processes.dll`,
  `lib/net46/Fs.Processes.xml`,
  `lib/net47/Fs.Processes.dll`,
  `lib/net47/Fs.Processes.xml`,
  `lib/netstandard2.0/Fs.Processes.dll`,
  `lib/netstandard2.0/Fs.Processes.xml`,
  `Fs.Processes.nuspec`,
  metadata files and `.signature.p7s`.
- Provenance assessment:
  `Source/Fs.Processes/Fs.Processes.csproj:5` sets `GeneratePackageOnBuild`;
  `version.json:2-3` uses Nerdbank.GitVersioning with version `0.1` and assembly version `0.0`;
  the repository HEAD commit is dated 33 seconds before the NuGet `0.1.21` publication timestamp,
  and the package contains the three TFMs declared by the project file.
  The package is therefore mapped to this source commit by build configuration,
  versioning and publication timing,
  but the build was not rebuilt here and the package embeds no source archive.
- Cited-file SHA-256 values:
  `Source/Fs.Processes/Fs.Processes.csproj` `408f3dcb002c4b1fdf95f348716c5b4d0369a2acab980764f0767eb849368a45`;
  `Source/Fs.Processes/JobObjects/JobObject.cs` `766fd768ef0cd2e26d1285c1d466aa608b76ed5443b9d7afda3144768c413b2d`;
  `Source/Fs.Processes/JobObjects/JobLimits.cs` `91fab8b9471df8a1041e22c17bc245735d93d321e858891085e40d183b3117c1`;
  `Source/Fs.Processes/JobObjects/JobOptions.cs` `9bd2056d4705c8123d8a16e1b738bc180d00200ed39b0e631bc8b69b1b03a678`;
  `Source/Fs.Processes/JobObjects/JobObjectInfo.cs` `48eb6f824938336eedff7bd7143ba8c8ba4af99781384a065e60cde15147d37c`;
  `Source/Fs.Processes/Interop/Interop.Kernel32.cs` `5763fede8d1170a2ed7becb8eb02cb0930f4bff984be849fe0a9f1206cb49fd1`;
  `Source/Fs.Processes/Microsoft.Win32.SafeHandles/SafeJobObjectHandle.cs`
  `f9bbe8f8b7e4d289df646f224aff588707e2031dd32d65bd4d06fd5e378dd486`;
  `Source/Fs.Processes/Process.cs` `f8907468bf680a5fcfa4036c549b18563263bae0fdf55e19535e2a21370a0850`;
  `Source/Fs.Processes/ProcessOptions.cs` `2c8be9de3de04b21ea965a02623537442976e1c7f943bbcb6b027171409a9f7f`;
  `Samples/SampleApp/Samples/JobLimitSample.cs` `43a384952f675cf315b1c76af73828b58af32352da9e2d6a0dd297cb847a39c3`;
  `LICENSE.txt` `e24ce9052b18b13371932db085cc64414e6519c9054efa8cb8a3720b17725d06`;
  `README.md` `e79d34afc5eba9f732c1557292e04f7e0b6e748fd1634f474aaa63a80a00c33f`.

## Licence and dependency surface

### Licence

- `LICENSE.txt:1` is `MIT License`.
- `LICENSE.txt:3` is `Copyright (c) William Brooks and Contributors`.
- `LICENSE.txt:5-21` is the MIT permission and warranty text.
- GitHub repository metadata reports SPDX `MIT`.
- MIT is permissive and compatible with the repository's `LGPL-3.0-or-later` requirement in hard constraint H4.
- No other licence file or third-party code notice exists in the tracked tree;
  `README.md:18-19` credits the process icon to Laymik from the Noun Project.

### Project manifest and dependencies

- `Source/Fs.Processes/Fs.Processes.csproj:3-5` declares
  `<TargetFrameworks>net46;net47;netstandard2.0</TargetFrameworks>` and
  `<GeneratePackageOnBuild>true</GeneratePackageOnBuild>`.
- `Source/Fs.Processes/Fs.Processes.csproj:16-18` sets `<SignAssembly>true</SignAssembly>`,
  `<AssemblyOriginatorKeyFile>SigningKey.snk</AssemblyOriginatorKeyFile>`
  and `<DelaySign>false</DelaySign>`;
  `SigningKey.snk` is committed at the repository root.
- `Source/Fs.Processes/Fs.Processes.csproj:31-36` declares build-time
  `Nerdbank.GitVersioning` `2.1.23` with `<PrivateAssets>all</PrivateAssets>`,
  and `System.ValueTuple` `4.4.0` with condition `'$(TargetFramework)' == 'net46'`.
- The NuGet `.nuspec` dependency groups are:
  `.NETFramework4.6` depends on `System.ValueTuple` `4.4.0`;
  `.NETFramework4.7` has no dependency group;
  `.NETStandard2.0` has no dependency group.
- For the `netstandard2.0` target there is no `ProjectReference`,
  runtime package reference,
  lifecycle script,
  build target,
  downloaded binary,
  generated binding,
  native library or separately downloaded prebuilt binary;
  the NuGet package contains the compiled `Fs.Processes.dll` for each TFM.
- The netstandard2.0 asset has no runtime NuGet dependency;
  the only build-time dependency is `Nerdbank.GitVersioning`,
  marked private.
- Same-author packages:
  none are declared.
- Native boundary:
  P/Invoke into `kernel32.dll`,
  `user32.dll` and `advapi32.dll`.
  The job-object calls are `CreateJobObjectW`,
  `OpenJobObjectW`,
  `SetInformationJobObject`,
  `QueryInformationJobObject`,
  `AssignProcessToJobObject`,
  `TerminateJobObject`,
  `IsProcessInJob` and `CloseHandle`
  (`Source/Fs.Processes/Interop/Interop.Kernel32.cs:206-213,431-450,599-612`),
  with `UserHandleGrantAccess` in `Interop.User32.cs:12-15`
  and process-logon/token calls in `Interop.Advapi32.cs:11-61`.
  `Process.cs` also calls `CreateProcessW` through `Interop.Kernel32.cs:19,33`.
- The build script `Fs.Processes.sln` contains the library project and two sample projects only;
  the samples target .NET Framework 4.8 and add no library dependency.

## .NET target and PowerShell 7.7 (.NET 11) loadability

- `Source/Fs.Processes/Fs.Processes.csproj:1,4` is an SDK-style `Microsoft.NET.Sdk` project targeting `net46`,
  `net47` and `netstandard2.0`;
  it has no `OutputType` override,
  so the SDK produces a class library.
- The NuGet `0.1.21` package contains `lib/net46/Fs.Processes.dll`,
  `lib/net47/Fs.Processes.dll` and `lib/netstandard2.0/Fs.Processes.dll`;
  the managed assembly string data includes `.NETStandard,Version=v2.0`.
- PowerShell `7.7.1` runs on `.NET 11.0.1` in [the prototype record][prototype],
  lines `34-42` and `128-130`.
- Microsoft Learn,
  `.NET Standard`,
  section `.NET Standard versions`,
  lists `11.0` under `.NET Standard 2.0` support and states in section `.NET 5+ and .NET Standard`:
  "For existing code that targets .NET Standard 2.0 or later,
  there's no need to change the TFM just to use a newer .NET release.
  .NET 10 and .NET 11 implement .NET Standard 2.1 and earlier."
  So the `netstandard2.0` assembly is loadable by PowerShell 7.7 on .NET 11
  from the documented target-framework compatibility.
- However,
  the library's `Fs.Processes.Process` class has a source-level .NET 11 incompatibility.
  `Source/Fs.Processes/Process.cs:35` initializes a static field with `GetCreateProcessLock()`;
  `Process.cs:965-982` reflects on `System.Diagnostics.Process` for a
  private static field named `s_createProcessLock` or `s_CreateProcessLock`
  and throws `InvalidOperationException` when neither exists:

```csharp
// fs-processes@43dbf5f:Source/Fs.Processes/Process.cs:971-981
var ProcessType = typeof(System.Diagnostics.Process);

// try a few variations on the lock name, CoreFX differs from the Desktop framework...
var processLockField = ProcessType.GetField("s_createProcessLock", BindingFlags.Static | BindingFlags.NonPublic);
if (processLockField == null)
    processLockField = ProcessType.GetField("s_CreateProcessLock", BindingFlags.Static | BindingFlags.NonPublic);

if (processLockField == null)
    throw new InvalidOperationException("Cannot locate s_CreateProcessLock field in Process type.");

return processLockField.GetValue(null);
```

- In `dotnet/runtime` tag `v11.0.1`,
  `src/libraries/System.Diagnostics.Process/src/System/Diagnostics/Process.cs:1323`
  uses `ProcessUtils.s_processStartLock`,
  and `ProcessUtils.cs:12` declares
  `internal static readonly ReaderWriterLockSlim s_processStartLock = new ReaderWriterLockSlim();`.
  The partial `Process` files inspected (`Process.cs`,
  `Process.Windows.cs`,
  `Process.NonUap.cs`,
  `Process.Multiplexing.cs`,
  `Process.Multiplexing.Windows.cs`,
  `Process.Scenarios.cs`,
  `ProcessInfo.cs`) contain neither reflected field name.
  Therefore the first access to `Fs.Processes.Process` on .NET 11 is expected to raise `TypeInitializationException`,
  which also blocks `JobObject.CreateProcess` because that method constructs a `Fs.Processes.Process`.
  This is source-based inference,
  not an executed .NET 11 runtime test.
- The `Fs.Processes.JobObjects.JobObject` creation,
  limit,
  assignment,
  kill and dispose paths do not touch the `Process` static initializer:
  they use `SafeJobObjectHandle`,
  `SafeProcessHandle` and the Win32 P/Invoke layer.
  The `CreateProcess` convenience method constructs `Fs.Processes.Process`
  and is the part affected.
  Loading the assembly and calling the other `JobObject` APIs may therefore work on
  .NET 11 even though the `Process` wrapper does not.
  A .NET 11 `JobObject` load and call remains for finalist validation.
- The project itself has no `net11.0` target and no runtime-specific guard,
  test or CI check for the .NET 11 compatibility issue.
  Conditional compilation excludes the .NET Framework `System.Security.AccessControl` files under `NETSTANDARD2_0`
  (`JobObject.cs:4-6`;
  `System.Security.AccessControl/*.cs:1` to `#endif`),
  and includes a local `SafeAccessTokenHandle` shim only under `NETSTANDARD2_0`.

## Production source: job object creation, kill-on-close and assignment

### Job creation and handle lifetime

- `Source/Fs.Processes/JobObjects/JobObject.cs:50-74` is the named constructor;
  the unnamed constructor at lines `81-83` passes a null name.
  The named constructor calls `CreateJobObject` with a null attributes pointer:

```csharp
// fs-processes@43dbf5f:Source/Fs.Processes/JobObjects/JobObject.cs:50-66
public JobObject(string Name, JobLimits? Limits = null, JobNotifications? Notifications = null)
{
    try
    {
        // get the completion port reference..
        _completionPort = JobObjectCompletionPort.GetCompletionPort();

        // create the handle..
        _handle = Interop.Kernel32.CreateJobObject(IntPtr.Zero, Name);
        if ((_handle == null) || (_handle.IsInvalid))
            throw Errors.Win32Error();

        // join the handle to the completion port..
        AssociateWithPort();

        // configure limits..
        if (Limits.HasValue) SetLimits(Limits.Value);
```

- `Source/Fs.Processes/Interop/Interop.Kernel32.cs:206-207` declares
  `CreateJobObjectW` returning `SafeJobObjectHandle` with `lpJobAttributes` as an `IntPtr`;
  `IntPtr.Zero` means no `SECURITY_ATTRIBUTES`,
  so the job handle is not inheritable.
- `JobObject.Open` at `JobObject.cs:89-94` calls `OpenJobObjectW` through `Interop.Kernel32.cs:212-213`.
- `JobObject.Dispose` at `JobObject.cs:96-124` removes the completion-port association and disposes `_handle`;
  `SafeJobObjectHandle.ReleaseHandle` at `Source/Fs.Processes/Microsoft.Win32.SafeHandles/SafeJobObjectHandle.cs:37-40`
  calls `Interop.Kernel32.CloseHandle`.
- `JobObject.Kill` at `JobObject.cs:269-274` calls `TerminateJobObject`;
  the P/Invoke is `Interop.Kernel32.cs:611-612`.
- `JobObjectInfo` has a static constructor at `JobObjectInfo.cs:21-63` that creates and disposes a probe job to test
  supported job-information classes;
  `JobObject.Current` at `JobObject.cs:605-614` calls `IsProcessInJob`
  for the current process.
- The handle is held by the object in the caller process.
  Whether PowerShell exit or kill closes the last handle and triggers kill-on-close is Windows handle-close semantics,
  not executed here.

### Kill-on-close setting and its default-value defect

- `Source/Fs.Processes/JobObjects/JobOptions.cs:33-37` declares
  `TerminateProcessesWhenJobClosed = 8` with the doc comment
  "Terminate all active processes associated with the JobObject when the last handle to the JobObject is closed."
- `Source/Fs.Processes/Interop/Interop.Kernel32.cs:505` defines `KillOnJobClose = 0x2000`.
- `JobLimits.GetLimits` at `JobLimits.cs:58-164` converts the options to
  the Win32 limit flags sent by `JobObject.SetLimits`:

```csharp
// fs-processes@43dbf5f:Source/Fs.Processes/JobObjects/JobLimits.cs:118,128-129
JobOptions jobOptions = Options;
// ...
if ((jobOptions & JobOptions.TerminateProcessesWhenJobClosed) != 0)
    basicLimits.BasicLimitInformation.LimitFlags |= Interop.Kernel32.JobObjectExtendedLimits.KillOnJobClose;
```

- `JobObject.SetLimits` at `JobObject.cs:280-345` calls `SetInformationJobObject` with
  `JobObjectInformationClass.ExtendedLimitInformation` at lines `296-300`,
  so the `KillOnJobClose` flag is placed in `JOBOBJECT_EXTENDED_LIMIT_INFORMATION.BasicLimitInformation.LimitFlags`.
  The call is by `ref` to the local `extendedLimits` out parameter,
  not by a copy of a nested value type.
- `JobLimits.Options` at `JobLimits.cs:246-254` has an unexpected default:

```csharp
// fs-processes@43dbf5f:Source/Fs.Processes/JobObjects/JobLimits.cs:246-254
public JobOptions Options
{
    get { return _jobOptions | (_notifyTimeLimit ? JobOptions.None : JobOptions.TerminateProcessesWhenJobClosed); }
    set
    {
        _jobOptions = value & ~(JobOptions.TerminateProcessesWhenJobClosed);
        _notifyTimeLimit = (value & JobOptions.TerminateProcessesWhenJobClosed) == 0;
    }
}
```

A default `new JobLimits()` has `_notifyTimeLimit == false`,
so its `Options` getter includes `TerminateProcessesWhenJobClosed` even when no option was set.
The sample explicitly sets `jobLimits.Options = JobOptions.TerminateProcessesWhenJobClosed` at
`Samples/SampleApp/Samples/JobLimitSample.cs:24`;
open issue 10 reports that `SetLimits(new JobLimits() { })` killed a launched browser process,
and the maintainer agreed the behavior sounded like the job handle close terminated it.
To omit kill-on-close,
the caller must assign `Options = JobOptions.None`;
to set it,
assign `TerminateProcessesWhenJobClosed`.
`new JobObject()` with no `Limits` argument does not call `SetLimits` and
has no kill-on-close until `SetLimits` is called.
- Breakaway:
  `JobLimits.GetLimits` maps `AllowBreakAway` at lines `119-120` to
  `BreakawayOK` and `AllowSilentBreakAway` at lines `122-123` to `SilentBreakawayOK`.
  Neither is set by the default `JobOptions`;
  setting either permits children to escape the job,
  so a consumer must not set them.
  `ProcessOptions.BreakawayFromJob` at `ProcessOptions.cs:18-21` is a
  `CreateProcess` flag for a child created through the library,
  and the library exposes it to callers.
- No job object is created automatically by `Process` construction;
  only `JobObject` creates a job.
  No `CreateJobObject` or job assignment appears outside the job-object class and its interop declarations.

### Assignment and containment scope

- `JobObject.CreateProcess` at `JobObject.cs:132-180` creates a child process with `ProcessOptions.Suspended`,
  assigns the new process handle,
  and resumes it:

```csharp
// fs-processes@43dbf5f:Source/Fs.Processes/JobObjects/JobObject.cs:158-169
// create the process, forcing it to be suspened..
newProcess = new Process(createProcessInfo, processOptions | ProcessOptions.Suspended);

// assign the process to this job object..
if (!Interop.Kernel32.AssignProcessToJobObject(Handle, newProcess.Handle))
    throw Errors.Win32Error();

// if the process wasn't requested to be started in a suspended state then
// resume the process now..

if ((processOptions & ProcessOptions.Suspended) == 0)
    newProcess.Resume();
```

Failure kills and disposes the new process at `JobObject.cs:171-177`.
- `JobObject.AssignProcess(IntPtr)` at `JobObject.cs:187-195` rejects zero
  and the `-1` pseudo-handle,
  wraps the handle in `SafeProcessHandle` and calls the `SafeProcessHandle` overload:

```csharp
// fs-processes@43dbf5f:Source/Fs.Processes/JobObjects/JobObject.cs:187-195
public void AssignProcess ( IntPtr hProcess )
{
    if ((hProcess == IntPtr.Zero) || (hProcess == (IntPtr)(-1)))
        throw new ArgumentException(Resources.ProcessHandleClosedOrInvalid);

    CheckDisposed();
    using (var processHandle = new SafeProcessHandle(hProcess, false))
        AssignProcess(processHandle);
}
```

- `JobObject.AssignProcess(SafeProcessHandle)` at `JobObject.cs:202-231` validates the handle,
  duplicates it with `ProcessAccess.SetQuota | ProcessAccess.Terminate`,
  calls `AssignProcessToJobObject`,
  and disposes the duplicate.
  The P/Invoke is `Interop.Kernel32.cs:602-603`.
- Containment scope:
  `AssignProcess` accepts any process handle with `PROCESS_SET_QUOTA`
  and `PROCESS_TERMINATE` rights,
  including a real handle for the caller process itself;
  the library has no current-process helper and no `AssignCurrentProcess` method,
  and it rejects the `GetCurrentProcess()` pseudo-handle `-1` in the `IntPtr` overload.
  The caller can assign itself by supplying a real opened or duplicated handle,
  and `CreateProcess` assigns only the new child it starts.
  `JobObject.Current` only queries whether the current process is in a job;
  it does not assign it.
- `JobObject.CreateProcess` is the suspended-start path,
  but it constructs `Fs.Processes.Process` and is therefore expected to
  fail on .NET 11 because of the `Process` static-initializer reflection
  described in section `.NET target and PowerShell 7.7 (.NET 11) loadability`.
  `JobObject.AssignProcess` does not use the `Process` type and is the
  path that can assign an already running worker under .NET 11,
  leaving the start-to-assignment race open for the caller.
- `JobObject` and its `JobLimits` do not implement a pipe watcher,
  prompt lifecycle,
  standard-output async reader or shell integration.
  Those stay in the PowerShell hook and the worker.

## Tests and CI

- No test project,
  test file,
  test framework reference,
  assertion,
  property test,
  fixture,
  coverage configuration or published coverage report exists in the tracked tree.
- `Samples/SampleApp/Samples/JobLimitSample.cs` and the other sample files are manual console demonstrations.
  They have no pass/fail assertions and are not run by any test runner.
- `git ls-files` search for `test`,
  `spec`,
  `xunit`,
  `nunit` and `mstest` found no matching path.
- `gh api repos/williamb1024/fs-processes/actions/workflows` returned `{"total_count":0,"workflows":[]}`;
  no `.github` directory exists in the tracked tree.
- No fuzzing target,
  mutation harness or CI job was found.
- Test and CI status:
  absent.
  Recorded inline as the skill requires;
  this is a soft maintenance concern,
  not a screening hard-gate failure.

## Maintenance audit

- Last 12 months:
  no issue or pull request was created or updated after 2025-12-20.
  Zero tracker activity in the window is low-signal,
  not proof of health;
  all existing issues and pull requests were inspected because the tracker has at most 20.
- Issues:
  the issues API returned issues 1,
  2,
  3,
  4,
  5,
  6,
  7 and 10,
  plus pull request 9 as an issue;
  pull request 8 appears in the pull API.
  None has a label,
  assignee or milestone.
  Issue 10,
  `State and direction of this project`,
  opened 2024-06-22T18:58:09Z by `rasmushalland`,
  remains open with one maintainer comment on 2024-06-22T22:27:04Z:
  the maintainer said "I haven’t worked on the project in some time",
  asked for a repro test or sample,
  and the reporter had said the apparent complete lack of tests made them reconsider contributing.
  The issue reports opening a named job failing and `SetLimits(new JobLimits() { })` killing the browser process.
- Issue 4,
  `CreateProcess call on Windows 7 x86 is crashing.`,
  opened 2019-07-10 by maintainer `williamb1024`,
  has zero comments and remains open.
  Issue 7,
  `ObjectDisposedException`,
  opened 2020-11-20 and closed 2020-11-28,
  was answered by the maintainer with the workaround `await jobObject.Idle`;
  no code fix is recorded in the issue.
  Issue 5 was fixed through pull request 8 and published as version 0.1.16.
  Issue 6 was answered and closed after strong-name signing and a NuGet update.
- Comment counts:
  the issues-comments API returned 16 comments in total;
  10 are from maintainer `williamb1024` and 6 are from other users.
  Maintainer actions visible in the sample are comments,
  merges of pull requests 8 and 9,
  and NuGet publications;
  no label,
  assignment,
  milestone or project action is recorded.
- Pull requests:
  pull request 9,
  `Added Job Object naming & opening`,
  opened 2023-02-13T16:04:37Z by `aabizri`,
  merged 2023-02-16T05:52:31Z by `williamb1024`,
  with 46 additions and 3 deletions in 2 files.
  Merge latency is about 2 days 14 hours.
  The review API and review-comments API returned no records;
  the maintainer wrote on the issue thread "The code looks fine to me.
  I'll merge it and update the nuget package."
  and merged.
  Pull request 8,
  `Now quotes are added if they do NOT exist not as before if they already exist`,
  opened 2020-11-26T15:23:08Z by `bormm`,
  merged 2020-11-26T15:53:21Z by `williamb1024`,
  with 2 additions and 2 deletions in 1 file.
  Merge latency is about 30 minutes;
  no formal review records exist and no review comment is recorded.
  Both external fixes were merged by the maintainer without a formal review object;
  both merges reached NuGet releases
  (pull request 8 in 0.1.16,
  pull request 9 before 0.1.19 and 0.1.21).
- Releases and version history:
  GitHub tags and releases are empty;
  NuGet is the release channel.
  NuGet versions and publication times are 0.1.9 on 2018-04-16,
  0.1.13 on 2018-10-11,
  0.1.14 on 2020-01-04,
  0.1.16 on 2020-11-26,
  0.1.19 on 2023-03-05,
  0.1.20 unlisted,
  and 0.1.21 on 2023-03-06.
  No changelog file exists in the tree.
- Maintainer concentration:
  the commit API returns 36 commits;
  the sampled history is almost entirely authored and merged by `williamb1024`;
  contributor counts returned by GitHub are 34 for `williamb1024` and 1 for `aabizri`;
  only two external pull requests were merged across the project history.
- Activity window and classification:
  the last commit and last NuGet publication are from 2023-03-06;
  the repository metadata says `pushed_at` 2023-03-06T02:10:02Z;
  the last issue was updated in 2024-06-22;
  the maintainer said in 2024 that they had not worked on the project in some time;
  issue 4 has been open unanswered since 2019.
  Combined with absent tests and CI and a single maintainer,
  the project is effectively dormant or unmaintained on the evidence read,
  though not archived.
  Zero tracker activity in the last 12 months is low-signal;
  the maintenance conclusion rests on the last commit and release date,
  the abandonment comment,
  and the stale open bugs.
  This bears on soft criterion C7,
  not on a hard gate.

## Hard-gate outcome and reason

Outcome:
hard-gate confirmed;
the candidate becomes a finalist,
with significant compatibility and validation limits recorded below.
No screening or targeted hard-gate failure is proven by the evidence read.

Deciding evidence by gate:

- Category fit:
  pass.
  `Source/Fs.Processes/Fs.Processes.csproj:1,4` is an SDK-style C#
  class library targeting `netstandard2.0` among others;
  the PowerShell 7 hook can load the assembly on Windows x64.
- Licence:
  pass.
  `LICENSE.txt:1-21` is MIT,
  compatible with `LGPL-3.0-or-later` (H4).
- Source inspectability and provenance:
  pass.
  The full source is readable at commit `43dbf5fc2cd21c463bbc02dfb7654e124085c3b7`;
  the NuGet 0.1.21 package is mapped to that commit by the package configuration,
  versioning,
  TFM assets and publication timestamp,
  with package content SHA-256 recorded.
  No hidden prebuilt or downloaded artifact is needed;
  the source tree is the build input and the package is reproducible from it in principle,
  though it was not rebuilt here.
- Security boundary:
  pass for the targeted read.
  The library contains only Windows process and job management over Win32 P/Invoke;
  no network,
  credential store,
  filesystem write path,
  plugin or dynamic code loading appears in the job-object code.
  It includes process-logon interop (`CreateProcessWithLogonW`,
  `CreateProcessWithTokenW`) and uses reflection on `System.Diagnostics.Process` for a process-start lock;
  neither is required by the job-object path and the reflection is a compatibility defect recorded above,
  not a hidden network or credential path.
- Platform and loadability:
  pass at the assembly and job-object level.
  `netstandard2.0` is supported by .NET 11 per Microsoft Learn,
  and `JobObject` itself does not use the failing `Process` static initializer.
  The `Fs.Processes.Process` type and `JobObject.CreateProcess` are
  expected to fail on .NET 11 because the reflected private field is
  absent from `System.Diagnostics.Process` in `dotnet/runtime` v11.0.1;
  this is source-based evidence,
  not a runtime run.
- H1 and H2 capability:
  pass at targeted source evidence,
  with limits.
  `JobObject.cs:50-66` creates a job object,
  `JobLimits.cs:128-129` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` when the option is configured,
  `JobObject.cs:158-169` creates,
  assigns and resumes a child,
  `JobObject.cs:202-231` assigns an existing process,
  `JobObject.cs:269-274` terminates the job,
  and `SafeJobObjectHandle.cs:37-40` closes the handle on dispose.
  The job handle is created with null attributes and is not inheritable;
  Windows default child inheritance applies with no breakaway flags set by default.
  The `Process` incompatibility removes the library's suspended-start `CreateProcess` path on .NET 11,
  so the hook must use `JobObject.AssignProcess` after starting a worker with `System.Diagnostics.Process`,
  leaving the same start-to-assignment race as the prototype unless the hook adds another suspended-start path.
- H3:
  pass at library level.
  The library stores no process number,
  changes no shell job control and runs inside the hook process with no extra process.
  It can contain the caller itself only if the caller supplies its own real process handle to `AssignProcess`;
  it does not automatically include the caller.
- H4:
  pass.
  MIT licence;
  source inspectable;
  package maps to the recorded commit;
  no native binary is required.
- H5:
  pass at library level with a change caveat.
  No extra process is needed;
  the hook loads the library and uses the job object,
  while the worker can still be the design's `System.Diagnostics.Process` with asynchronous result output.
  Using `Fs.Processes.Process` and `JobObject.CreateProcess` would be a
  shell change and is blocked by the .NET 11 reflection defect,
  so the practical hook path is `JobObject` plus `AssignProcess` after `Process.Start`,
  or a hook-owned suspended-start P/Invoke.
  The pipe,
  per-prompt job lifecycle and output routing remain shell work
  and must be validated in the Windows guest.

Limits and open items for finalist validation:

- No runtime load by PowerShell 7.7 on .NET 11 was run.
  The `Process` type failure is inferred from the library source and the .NET 11 `System.Diagnostics.Process` source;
  the `JobObject`-only path also needs an actual load and call.
- No Windows guest check of job creation,
  kill-on-close,
  assignment,
  child and grandchild inheritance,
  git children,
  prompt-end pipe closure,
  host exit or host kill was run.
- The default `JobLimits.Options` behavior sets kill-on-close even with `new JobLimits()`;
  the hook must set `Options` explicitly and validate the resulting flags.
- The start-to-assignment race remains if the hook uses `System.Diagnostics.Process.Start` followed by `AssignProcess`;
  the library's suspended-start `CreateProcess` path is unavailable on .NET 11 as read.
- No upstream test,
  CI,
  fuzz or mutation suite exists;
  maintenance is effectively dormant and issue 4 has been open since 2019;
  these remain soft concerns for later criteria.
- The NuGet package was not rebuilt or compared byte-for-byte to a build from the recorded source.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.

No score,
sensitivity,
ranking or recommendation is recorded in this file.

[vet-report]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
[skill]: ../../../.agents/skills/choosing-technology/SKILL.md
[design]: ../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[repo]: https://github.com/williamb1024/fs-processes
[nuget-catalog]: https://api.nuget.org/v3/catalog0/data/2023.03.06.02.12.39/fs.processes.0.1.21.json
[prototype]:
  ../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md
