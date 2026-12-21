# Targeted source evidence: `WindowsJobAPI` 7.1.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `WindowsJobAPI`,
  GitHub repository [`HMBSbige/WindowsJobAPI`](https://github.com/HMBSbige/WindowsJobAPI),
  commit `54dcc69873b75ee120047d9ee4f18f8fb95fa586`,
  commit date 2026-11-11T01:57:28Z;
  NuGet package `WindowsJobAPI` `7.1.0`,
  published 2026-08-19T06:00:02.41Z,
  tag `7.1.0` at commit `0a37cd07aa572b4bf2cfddda54a0542bef3d8dc0`,
  package hash algorithm SHA-512,
  package hash `aaia5MdtIGI6qucatMOUhocH0eFR8ATPcTtTvYgo9R+9jSTT55LkUbKT07gpRHv35fFjyczdPpJFqRM8U0bemA==`,
  package size 31062 bytes.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the PowerShell 7 hook;
  native boundary through .NET source-generated P/Invoke to `kernel32.dll`;
  multi-platform claim because `async-prompt` targets Linux and Windows,
  while this library is Windows-only.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:14:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository with `gh repo clone HMBSbige/WindowsJobAPI <scratch>/WindowsJobAPI -- --depth 1`,
  confirmed the clone HEAD is commit `54dcc69873b7`;
  read the whole repository tree,
  `LICENSE`,
  `README.md`,
  `Directory.Build.props`,
  `Directory.Packages.props`,
  `WindowsJobAPI.slnx`,
  `global.json`,
  `NuGet.Config`,
  `.github/workflows/ci.yml`,
  `.github/workflows/release.yml`,
  `.github/renovate.json`,
  `src/WindowsJobAPI/WindowsJobAPI.csproj`,
  `src/WindowsJobAPI/JobObject.cs`,
  `src/WindowsJobAPI/WinApi.cs`,
  `src/WindowsJobAPI/SafeJobHandle.cs`,
  `src/WindowsJobAPI/Global.cs`,
  `src/WindowsJobAPI/AssemblyInfo.cs`,
  its five model files,
  and `tests/WindowsJobAPI.Tests/JobObjectTests.cs`;
  queried the GitHub API for repository metadata,
  commits,
  tags,
  releases,
  issues,
  pull requests and check runs at the recorded commit;
  queried the NuGet registration,
  catalog and flat-container endpoints for `7.1.0`,
  read its `.nuspec`,
  and compared the published release commit to the clone HEAD;
  read the Microsoft target-frameworks documentation and the repository's PowerShell prototype record;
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

## Licence and dependency surface

- Licence:
  `LICENSE` is the MIT License,
  copyright `Bruce Wayne`.
  `src/WindowsJobAPI/WindowsJobAPI.csproj:7` declares `<PackageLicenseExpression>MIT</PackageLicenseExpression>`,
  and the NuGet `7.1.0` `.nuspec` declares `<license type="expression">MIT</license>`.
  GitHub repository metadata reports `MIT`.
  MIT is permissive and compatible with the repository's `LGPL-3.0-or-later` licence for hard constraint H4.
- Runtime dependencies:
  none.
  `src/WindowsJobAPI/WindowsJobAPI.csproj` has no `PackageReference`;
  `Directory.Packages.props` names only the test package `TUnit` `1.83.0`,
  and `tests/WindowsJobAPI.Tests/WindowsJobAPI.Tests.csproj:5` references it.
  The NuGet `7.1.0` `.nuspec` carries one empty dependency group for `targetFramework="net10.0"`,
  so consuming the package pulls no runtime package.
- Build and packaging surface:
  `WindowsJobAPI.csproj:1` uses `Microsoft.NET.Sdk`;
  the library builds from source with the .NET SDK declared as `10.0.x`
  in `.github/workflows/ci.yml:18` and `.github/workflows/release.yml:16,30`.
  There is no build script,
  native or Wasm artifact,
  downloaded executable,
  generated code checked in,
  or lifecycle script.
  `WinApi.cs` uses the .NET `LibraryImport` source generator for P/Invoke into the system `kernel32.dll`;
  `Global.cs:7` sets `[assembly: DefaultDllImportSearchPaths(DllImportSearchPath.System32)]`.
- Transitive dependency closure:
  no runtime package dependency exists to close.
  On Windows the only non-.NET code called is the operating system
  `kernel32.dll` job and handle functions listed in `WinApi.cs`.
- Same-author packages:
  none;
  there are no runtime packages at all.

## Production source: job object creation, kill-on-close and assignment

- Primary URL and section:
  `https://github.com/HMBSbige/WindowsJobAPI/tree/54dcc69873b75ee120047d9ee4f18f8fb95fa586`,
  paths `src/WindowsJobAPI/JobObject.cs`,
  `src/WindowsJobAPI/WinApi.cs`,
  `src/WindowsJobAPI/SafeJobHandle.cs` and `src/WindowsJobAPI/Models/JobObjectLimit.cs`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```csharp
// WindowsJobAPI@54dcc69873b7:src/WindowsJobAPI/JobObject.cs:6-31
public sealed class JobObject : IDisposable
{
	private static readonly JobObjectExtendedLimitInformation Info = new() { BasicLimitInformation = new JobObjectBasicLimitInformation { LimitFlags = JobObjectLimit.KillOnJobClose } };

	private static readonly unsafe uint InfoLength = (uint)sizeof(JobObjectExtendedLimitInformation);

	private readonly SafeJobHandle _handle;

	public JobObject()
	{
		nint handle = WinApi.CreateJobObject(default, null);
		if (handle == nint.Zero)
		{
			throw new Win32Exception(Marshal.GetLastPInvokeError(), "Unable to create JobObject.");
		}

		_handle = new SafeJobHandle(handle);
		if (WinApi.SetInformationJobObject(_handle, JobObjectInfoType.ExtendedLimitInformation, in Info, InfoLength) is not 0)
		{
			return;
		}

		int error = Marshal.GetLastPInvokeError();
		_handle.Dispose();
		throw new Win32Exception(error, "Unable to set JobObject information.");
	}
```

```csharp
// WindowsJobAPI@54dcc69873b7:src/WindowsJobAPI/JobObject.cs:33-57
	public bool AddProcess(SafeProcessHandle processHandle)
	{
		ThrowIfDisposed();
		ArgumentNullException.ThrowIfNull(processHandle);
		return WinApi.AssignProcessToJobObject(_handle, processHandle) is not 0;
	}

	public bool AddProcess(Process process)
	{
		ThrowIfDisposed();
		ArgumentNullException.ThrowIfNull(process);
		return AddProcess(process.SafeHandle);
	}

	public bool AddProcess(int processId)
	{
		ThrowIfDisposed();
		using Process process = Process.GetProcessById(processId);
		return AddProcess(process);
	}

	public void Dispose()
	{
		_handle.Dispose();
	}
```

```csharp
// WindowsJobAPI@54dcc69873b7:src/WindowsJobAPI/WinApi.cs:5-20
	private const string Kernel32 = "kernel32.dll";

	[LibraryImport(Kernel32, EntryPoint = "CreateJobObjectW", SetLastError = true, StringMarshalling = StringMarshalling.Utf16)]
	public static partial nint CreateJobObject(nint jobAttributes, string? name);

	[LibraryImport(Kernel32, SetLastError = true)]
	public static partial int SetInformationJobObject(SafeJobHandle job, JobObjectInfoType infoType, in JobObjectExtendedLimitInformation jobObjectInfo, uint jobObjectInfoLength);

	[LibraryImport(Kernel32, SetLastError = true)]
	public static partial int AssignProcessToJobObject(SafeJobHandle job, SafeProcessHandle process);

	[LibraryImport(Kernel32, SetLastError = true)]
	public static partial int CloseHandle(nint handle);

	[LibraryImport(Kernel32, SetLastError = true)]
	public static partial int TerminateJobObject(nint job, uint exitCode);
```

```csharp
// WindowsJobAPI@54dcc69873b7:src/WindowsJobAPI/SafeJobHandle.cs:3-14
public sealed class SafeJobHandle : SafeHandleZeroOrMinusOneIsInvalid
{
	public SafeJobHandle(nint handle) : base(true)
	{
		SetHandle(handle);
	}

	protected override bool ReleaseHandle()
	{
		_ = WinApi.TerminateJobObject(handle, 0);
		return WinApi.CloseHandle(handle) is not 0;
	}
}
```

```csharp
// WindowsJobAPI@54dcc69873b7:src/WindowsJobAPI/Models/JobObjectLimit.cs:16-23
	// Extended limits
	ProcessMemory = 0x00000100,
	JobMemory = 0x00000200,
	DieOnUnhandledException = 0x00000400,
	BreakawayOk = 0x00000800,
	SilentBreakawayOk = 0x00001000,
	KillOnJobClose = 0x00002000,
	SubsetAffinity = 0x00004000,
```

- Job creation:
  `JobObject()` calls `WinApi.CreateJobObject(default, null)`,
  which imports `CreateJobObjectW` with null attributes and null name.
  Microsoft documents a null `lpJobAttributes` as a non-inheritable handle.
  A failed creation throws `Win32Exception` with the last P/Invoke error.
- Kill-on-close:
  the static `Info` sets `LimitFlags` to `JobObjectLimit.KillOnJobClose`,
  whose value is `0x00002000`,
  and the constructor applies it with `SetInformationJobObject` using `ExtendedLimitInformation` (`9`).
  Only `KillOnJobClose` is set;
  the enum names breakaway flags but the constructor does not set either breakaway flag.
  A failed `SetInformationJobObject` throws `Win32Exception` and disposes the handle.
- Assignment:
  `AddProcess` has three overloads.
  It accepts a `SafeProcessHandle`,
  a `Process`,
  or an integer process id,
  calls `AssignProcessToJobObject`,
  and returns the Win32 result as a boolean.
  It does not throw on an assignment failure and does not inspect the last error in that path.
- Ending:
  `Dispose()` disposes the `SafeJobHandle`.
  `SafeJobHandle.ReleaseHandle()` calls `TerminateJobObject(handle, 0)`
  and ignores that result,
  then calls `CloseHandle(handle)` and returns its result.
  There is no public terminate method;
  ending goes through `Dispose()`,
  a using declaration,
  the finalizer,
  or process exit closing the handle.
  `ThrowIfDisposed` makes the `AddProcess` overloads throw `ObjectDisposedException` after disposal.
- Whether it can contain the caller itself or only children it starts:
  it has no spawn method at all.
  Its `AddProcess` overloads accept any process handle,
  `Process` object,
  or process id without a child-only guard,
  so a caller can pass its own process handle or pid,
  for example `Process.GetCurrentProcess()` or its `SafeHandle`,
  as well as a child it started.
  The README usage example starts `cmd.exe` as a child and calls `job.AddProcess(process)`
  (`README.md:15-27`).
  Adding the PowerShell host or hook itself would place that host in the job,
  so disposing the job or `TerminateJobObject` would terminate the host too.
  The intended use in this vet is the hook adding the worker child.
- Process creation and race:
  the library does not create the process,
  does not start it suspended,
  and has no creation-time `PROC_THREAD_ATTRIBUTE_JOB_LIST` path.
  The caller starts the worker with `Process.Start` and then calls `AddProcess(process)`,
  leaving the same start-to-assignment window that the PowerShell hook
  prototype recorded for a child created before assignment.
- Descendants and host exit:
  after the worker is assigned,
  Windows associates children created with `CreateProcess` with the job by default because no breakaway limit is set.
  `git` and its children inherit the job.
  The job handle is held by the PowerShell host process that loaded the library;
  the handle is not inheritable.
  On host exit or host kill the kernel closes the last job handle,
  and with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set the job terminates its associated processes and child jobs.
  These consequences rest on Microsoft's documented job-object and handle behaviour cited in the vet report,
  not on a runtime test here.

## .NET target and PowerShell 7.7 loadability

- Target from project files:
  `Directory.Build.props:3` sets `<TargetFramework>net10.0</TargetFramework>`.
  `WindowsJobAPI.csproj:1` uses `Microsoft.NET.Sdk` with library defaults,
  and the NuGet `7.1.0` `.nuspec` declares one dependency group for `targetFramework="net10.0"`;
  the package contains no `netstandard` or other lower-target asset.
- Other build properties:
  `Directory.Build.props:4-11` sets implicit usings,
  latest language version,
  nullable enabled,
  warnings as errors,
  code-style enforcement in build,
  and `AllowUnsafeBlocks`.
  `Directory.Build.props:15` sets `IsAotCompatible`.
  `WindowsJobAPI.csproj:13` sets `DisableRuntimeMarshalling`.
  `AssemblyInfo.cs:3` marks the assembly `SupportedOSPlatform("windows")`.
- Host runtime:
  the repository's PowerShell prototype record records that the Windows guest ran `pwsh` `7.7.1`,
  `PSReadLine` `2.4.5`,
  and `.NET` `11.0.1`
  (`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:34-40,128-130,3713`).
- Loadability under .NET 11:
  Microsoft's `Target frameworks in SDK-style projects` page lists both `net10.0` and `net11.0`,
  and its compatibility table for .NET 8 and later lists `net11.0` as `(Subsequent version of net10.0)`
  (<https://learn.microsoft.com/en-us/dotnet/standard/frameworks>,
  section `OS-specific TFMs`);
  .NET 11 consumes `net10.0` assets.
  The library is a plain `net10.0` assembly with no Windows desktop TFM,
  no runtime package dependency and no native asset,
  so it can be loaded by the PowerShell 7.7 host running on .NET 11 on Windows.
  Actual loading in `pwsh` 7.7.1 and invocation of `JobObject` remain for the Windows guest validation task;
  no PowerShell run was made by this run.
- Counterevidence in the README:
  `README.md:5-7` notes that starting with .NET 11,
  a caller that only needs a newly started child process to terminate when its
  parent exits can use the built-in `ProcessStartInfo.KillOnParentExit` property instead.
  That note is an upstream statement about a narrower built-in case,
  not a failure of this library's target or loadability.

## Provenance, tests and CI

- Provenance:
  the repository was created on 2020-10-28,
  has 9 stars and 2 forks,
  default branch `master`,
  and is marked `archived: true` by GitHub repository metadata at access time.
  The latest commit on the default branch is `54dcc69873b75ee120047d9ee4f18f8fb95fa586` dated 2026-11-11T01:57:28Z,
  a Renovate update of `TUnit`.
  The latest release is tag `7.1.0` at commit `0a37cd07aa572b4bf2cfddda54a0542bef3d8dc0`,
  published 2026-08-19T06:00:05Z;
  the release commit subject is `feat: support net10.0 callers on Windows`.
  The GitHub compare API from `7.1.0` to the clone HEAD reports 4 commits ahead and only two changed files:
  `README.md` and `Directory.Packages.props`.
  The library source files are identical between the `7.1.0` tag and HEAD.
  The NuGet `7.1.0` `.nuspec` records
  `<repository type="git" url="https://github.com/HMBSbige/WindowsJobAPI" commit="0a37cd07aa572b4bf2cfddda54a0542bef3d8dc0" />`,
  and NuGet reports the package published 2026-08-19T06:00:02.41Z,
  listed,
  with the SHA-512 package hash quoted under `Report metadata`.
  The published package maps to source at the release tag and to the inspected HEAD job code.
- Tests:
  `tests/WindowsJobAPI.Tests/JobObjectTests.cs` is 282 lines and uses `TUnit`.
  Its tests cover disposing a job terminates a started `PING.EXE` process,
  `AddProcess` for `Process`,
  `SafeProcessHandle` and process id,
  independent jobs,
  killing one assigned process without terminating another,
  an explicit manual test that a process may exit on its own,
  `AddProcess` overloads throwing `ObjectDisposedException` after dispose,
  and `Marshal.SizeOf` layout sizes for the three native structures.
  No test assigns a child that starts a grandchild and verifies the grandchild ends on job close;
  no test kills the host process and verifies the tree ends;
  no test loads the assembly through PowerShell.
  No fuzzing or mutation target,
  and no coverage configuration,
  is present in the repository tree.
- CI:
  `.github/workflows/ci.yml` runs on pushes to `master` and `renovate/**`,
  pull requests and manual dispatch.
  Its `dotnet-format` job runs `dotnet format -v diag --verify-no-changes` on `ubuntu-latest` with .NET `10.0.x`;
  its `dotnet-test` job runs `dotnet test -c Release` on `windows-latest` with .NET `10.0.x`
  (`ci.yml:20-37`).
  `.github/workflows/release.yml` runs the tests on `windows-latest`,
  packs on `ubuntu-latest`,
  pushes the package to NuGet and GitHub Packages,
  and creates a GitHub release on a tag
  (`release.yml:7-53`).
  The check-runs API for commit `54dcc69873b7` lists four GitHub Actions checks:
  `dotnet-format` and `dotnet-test` succeeded on 2026-11-11.
  No fuzzing or mutation workflow exists.
- Source quality:
  source is 10 C# files and 195 lines under `src/WindowsJobAPI` by `wc -l`;
  `JobObject.cs` is 63 lines and `WinApi.cs` 21.
  Nullable reference types,
  warnings as errors and build code-style enforcement are enabled.
  `unsafe` appears only for `sizeof(JobObjectExtendedLimitInformation)`;
  unsafe code is not used for pointer packing.
  Errors from job creation and limit setting throw `Win32Exception`;
  `AddProcess` reports Win32 failure as a boolean;
  termination failure in `ReleaseHandle` is ignored.
  The library has no network,
  credential,
  filesystem or parser boundary.

## Maintenance audit

- Issues:
  the GitHub issues API lists one non-pull-request issue in the repository:
  issue 123,
  `Dependency Dashboard`,
  opened by `renovate[bot]` on 2026-07-22,
  updated 2026-12-06,
  open with zero comments.
  Its body is the standard Renovate dashboard listing updates awaiting schedule,
  including a `TUnit` update and a `dotnet-sdk` v11 update.
  No bug report,
  compatibility failure,
  security report or unanswered support question appears in the issue list.
- Pull requests:
  the 12-month sample contains 18 pull requests,
  numbered 105 through 122,
  all authored by `renovate[bot]`,
  all labelled `Automatic`,
  all merged or closed with one commit and one changed file.
  The 10 most recently updated,
  numbered 113 through 122,
  each have zero comments and zero submitted reviews;
  their merge latency is from minutes to about one day,
  and all are dependency or action version updates.
  `merged_by` is `HMBSbige` on pull requests 122 and 117,
  and `renovate[bot]` on the other eight in that sample,
  matching the automerge settings in `.github/renovate.json:6-11`.
  There are no external human code contributions or unreviewed external fixes in the sample.
- Commits and maintainer concentration:
  in the last 12 months the default branch history is dominated by `renovate[bot]` dependency updates.
  Human commits by `HMBSbige` (author name `Bruce Wayne`,
  verified commits) are the .NET 10 refactor on 2026-07-22,
  the Renovate configuration update on 2026-07-23,
  the `net10.0` caller support commit on 2026-08-19,
  and the README update on 2026-08-19.
  No other human maintainer appears in the recent sample.
  The repository is effectively maintained by one owner plus Renovate automation,
  and GitHub marks it archived.
- Releases and publish:
  GitHub releases are `7.1.0` on 2026-08-19,
  `7.0.0` on 2026-07-22,
  `6.1.0` on 2023-06-10,
  and `6.0.0` on 2021-11-21.
  NuGet lists nine published versions from `0.9.0` to `7.1.0`;
  `7.1.0` is the latest,
  published 2026-08-19,
  with 2303 recorded downloads at query time.
  There is no changelog file in the repository tree;
  release notes were not found in the read files.
  The four commits after tag `7.1.0` only update `TUnit` in `Directory.Packages.props` and the README,
  and no release after `7.1.0` contains them;
  maintenance merges have not reached a new release.
- Classification:
  archived and low-activity,
  with automated dependency maintenance through November 2026 and no human feature work after August 2026.
  The tracker is low-signal because its only open issue is the Renovate
  dashboard and its pull requests are automated bumps.
  There is no stale unanswered bug,
  compatibility complaint,
  security report or abandonment comment in the sampled records;
  the archived state and README note about the .NET 11 built-in property are
  the evidence of reduced or frozen maintenance.
  This is a maintenance concern for later scoring,
  not a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for the later Windows guest validation task.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is a C# .NET class-library assembly targeting `net10.0` that the PowerShell 7 hook can load,
  and it creates and owns a Windows job object with kill-on-close.
- Licence and repository policy:
  pass at H4.
  MIT is compatible with `LGPL-3.0-or-later`,
  the source is public and inspectable,
  and the NuGet `7.1.0` package records its source repository commit.
  No new runtime dependency is added;
  the library is installed as a source project or a NuGet assembly for the PowerShell hook,
  not as a Rust dependency in `rust-catalog.toml`.
- Source and security inspectability:
  pass.
  The whole implementation is small readable C# with explicit P/Invoke declarations,
  no network or credential boundary,
  no build script and no prebuilt native artifact.
  The only native calls are to `kernel32.dll` from System32.
  No security defect was found in the read source.
- Required platform and reproducible validation path:
  pass at targeted source evidence.
  Windows x86-64 is the target platform,
  the assembly marks `SupportedOSPlatform("windows")`,
  tests and CI run on `windows-latest` with .NET 10,
  and the .NET 11 PowerShell 7.7 runtime consumes `net10.0` assets.
  Windows x86-64 runtime behaviour and PowerShell loading remain unverified
  until the guest validation task.
- Constraints H1 and H2:
  the source creates a job with `CreateJobObjectW`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  and assigns a process handle through `AssignProcessToJobObject`.
  It sets no breakaway flag and assigns the worker as a child of the hook;
  descendants inherit the job,
  and disposing the job calls `TerminateJobObject` then `CloseHandle`.
  The hook starts the worker before assignment,
  so a child created in that window can escape;
  the library has no creation-time enrollment or suspended-start path.
  This is the same start-to-assignment window recorded for the PowerShell hook candidate,
  and it is a validation item rather than a proven hard-constraint failure.
- Constraint H3:
  the library stores no process number for ending a prompt,
  changes no shell job control and keeps no process between prompts.
  The caller passes a process handle or pid only for assignment.
  It can also be given the caller's own process,
  so the hook must pass the worker rather than itself.
- Constraint H5:
  the library fits the hook-owned job design:
  the PowerShell hook starts one worker per prompt as a .NET `Process`,
  creates one `JobObject` per prompt,
  adds the worker,
  and disposes the job at prompt end.
  It adds no process and no shell feature.
  The hook still needs the per-prompt job lifecycle,
  the pipe closed at prompt end and shell exit,
  and the prompt-ending paths for complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C and new prompt.
- Open validation items:
  load `WindowsJobAPI.dll` in `pwsh` 7.7.1 on Windows x86-64;
  create and dispose one job per prompt;
  verify worker,
  `git` children and grandchildren end on prompt end;
  verify the tree ends when the PowerShell host exits or is killed;
  measure and decide the start-to-assignment escape window;
  confirm the pipe-close path and all prompt-ending key paths;
  confirm nested job behaviour in the owner's terminal process tree.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  NuGet install,
  PowerShell load or Windows guest run of `WindowsJobAPI`.
  The external execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest was started by this run.
  Claims about Win32 job behaviour rest on the source and the Microsoft documentation cited in the vet report,
  not on a fresh runtime test here.
- The source was read from a shallow clone at commit `54dcc69873b7`;
  the published NuGet `7.1.0` metadata and `.nuspec` were read,
  but the package archive was not extracted,
  and no transitive package closure exists to resolve.
- The GitHub and NuGet metadata reads reflect 2026-12-20.
  The repository maintenance sample covers issues and pull requests updated in
  the last 12 months and the 10 most recently updated pull requests,
  not every historical issue or pull request.
- The PowerShell 7.7 runtime version comes from the repository's prototype record,
  not from a PowerShell invocation by this run.
  Loadability under .NET 11 comes from the project target file and Microsoft's
  target-framework compatibility documentation,
  pending the Windows guest check.
- No second agent or reviewer checked this record;
  it is unapproved and non-final.
