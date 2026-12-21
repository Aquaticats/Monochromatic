# Targeted source evidence: `sysprims-timeout` 0.7.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `sysprims-timeout` `0.7.0`,
  source repository [`3leaps/sysprims`](https://github.com/3leaps/sysprims),
  tag `v0.7.0`,
  tag commit `b0a47a906a99e54e6225c953c33c8f294b476541`,
  tag commit date 2026-12-15T19:23:36-05:00,
  clone head `d5581e0172581e1f98cf8d5526df48fff288b991`,
  clone head date 2026-12-20T16:55:05-05:00,
  crates.io checksum `29db750b08ecd22e8615ae906f1d412f81fa1edeb623d0f192efa2aaa5d5b94f`,
  published 2026-12-16T13:21:57Z.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through `windows-sys`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:15:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository with `gh repo clone 3leaps/sysprims <run scratch>/sysprims -- --depth 1`;
  fetched tag `v0.7.0` into the clone;
  read the workspace manifest,
  `Cargo.lock`,
  `crates/sysprims-timeout/Cargo.toml`,
  `README.md`,
  `src/lib.rs`,
  `src/windows.rs`,
  `src/managed.rs`,
  `src/unix.rs`,
  `src/windows_cmd.rs`,
  the crate's example and tests,
  the workspace sibling manifests,
  `deny.toml`,
  `MAINTAINERS.md`,
  `CHANGELOG.md`,
  `docs/design/sysprims-timeout/` spec,
  provenance and compliance pages,
  `docs/releases/v0.7.0.md`,
  `.github/workflows/ci.yml`,
  `.github/workflows/release.yml`,
  `scripts/release-crates.py`,
  `RELEASE_CHECKLIST.md`,
  both licence files,
  and `rust-catalog.toml`;
  downloaded the published `.crate` artifact,
  matched its SHA-256 to the crates.io checksum,
  and compared its `windows.rs` and `lib.rs` hashes with the clone;
  queried crates.io and GitHub APIs for versions,
  licence,
  repository metadata,
  releases,
  tags,
  commits,
  contributors,
  issues,
  pull requests,
  reviews,
  check runs and advisories;
  ran no candidate code,
  build,
  test,
  example,
  script,
  cargo command or Windows guest.
- What is open:
  the supervisor or launcher process design change is an open preference
  for the owner;
  every Windows runtime behaviour remains for the Windows guest validation task;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Licence and dependency surface

- Licence:
  the workspace manifest sets `license = "MIT OR Apache-2.0"`
  (`Cargo.toml:17`),
  and the crate inherits it with `license.workspace = true`
  (`crates/sysprims-timeout/Cargo.toml:5`).
  `LICENSE-MIT` is the MIT text with copyright `Copyright (c) 2025 3 Leaps, LLC`;
  `LICENSE-APACHE` is the Apache License 2.0 text.
  The crates.io version record reports `license = "MIT OR Apache-2.0"`.
  GitHub repository metadata detects `Apache-2.0`,
  which reads one of the two licence files;
  the manifest and both files support the dual choice.
  Both licences are permissive and compatible with the repository's `LGPL-3.0-or-later` licence for hard constraint H4.
- Direct runtime dependencies from `crates/sysprims-timeout/Cargo.toml:19-32`:
  `sysprims-core` `0.7.0`,
  `sysprims-proc` `0.7.0`,
  `sysprims-signal` `0.7.0`,
  `serde` `1.0` with `derive`,
  `libc` `0.2` and `sysprims-session` `0.7.0` on `cfg(unix)`,
  and `windows-sys` `0.61` on `cfg(windows)`.
  The `windows-sys` feature list is `Win32_Foundation`,
  `Win32_Storage_FileSystem`,
  `Win32_System_Console`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_Threading`,
  `Win32_System_JobObjects`,
  `Win32_System_ProcessStatus`,
  `Win32_System_SystemInformation`,
  `Win32_Security`,
  `Win32_NetworkManagement_IpHelper` and `Win32_Networking_WinSock`
  (`Cargo.toml:45-58`);
  the crate source read uses the job,
  threading,
  file,
  system-directory and foundation bindings,
  not the network bindings.
- Development dependencies from `crates/sysprims-timeout/Cargo.toml:34-38`:
  `canonprims-core` `=0.1.5`,
  `canonprims-json` `=0.1.5`,
  `serde_json` `1.0` and `sysprims-session` `0.7.0`.
- Features:
  `default = []`;
  `privileged-tests` and `cross-user-tests` enable only tests
  (`crates/sysprims-timeout/Cargo.toml:14-18`).
  There is no optional runtime dependency and no optional async runtime.
- Workspace sibling surfaces pulled by the direct dependencies:
  `sysprims-core` depends on `sysprims-catalog`,
  `thiserror` and `time`;
  `sysprims-proc` depends on `sysprims-core`,
  `sysprims-evidence`,
  `sysprims-signal`,
  `serde`,
  `serde_json`,
  `sha2`,
  `thiserror`,
  `time` and `windows-sys`;
  `sysprims-signal` depends on `sysprims-core`,
  `sysprims-catalog`,
  `thiserror` and `windows-sys`;
  `sysprims-evidence` depends on `canonprims-core`,
  `canonprims-json`,
  `serde`,
  `serde_json`,
  `thiserror` and `time`;
  `sysprims-catalog` depends on `serde_json`.
- Resolved dependency surface in the repository `Cargo.lock`:
  the closure from `sysprims-timeout` has 41 packages,
  including dev-dependencies and Unix-only crates such as `libc`,
  `sysprims-session` and `sysprims-evidence`.
  On a Windows build the direct runtime edges are `sysprims-core`,
  `sysprims-proc`,
  `sysprims-signal`,
  `serde` and `windows-sys` `0.61.2`;
  those resolve through `sysprims-catalog`,
  `sysprims-evidence`,
  `canonprims-core` `0.1.5`,
  `canonprims-json` `0.1.5`,
  `serde_core`,
  `serde_derive`,
  `serde_json`,
  `sha2` `0.10.9`,
  `thiserror` `2.0.21`,
  `time` `0.3.55`,
  `windows-sys` `0.61.2` and `windows-link` `0.2.1`,
  with their proc-macro and digest dependencies.
  The crate's own builds resolve 41 packages;
  a dependent resolves from `Cargo.toml`.
- Transitive licence facts from the crates.io version records:
  all 41 closure packages declare permissive terms
  (`MIT OR Apache-2.0`,
  `MIT`,
  `Apache-2.0 OR BSL-1.0`,
  `Unlicense OR MIT`,
  or `(MIT OR Apache-2.0) AND Unicode-3.0`);
  none declares GPL,
  LGPL or AGPL.
- Build and artifact surface:
  no `build.rs` exists in `crates/sysprims-timeout`;
  the published package manifest has `build = false`;
  no procedural macro is defined in the crate;
  no generated source,
  prebuilt binary or lifecycle script is in the crate;
  the source is hand-written Rust in `src/lib.rs`,
  `src/windows.rs`,
  `src/managed.rs`,
  `src/unix.rs`,
  `src/windows_cmd.rs`,
  `tests/privileged.rs`,
  `tests/tree_escape.rs` and `examples/timeout-diff.rs`.
  Native calls come from the generated `windows-sys` dependency
  and the Unix `libc` dependency.
- Same-author packages:
  `sysprims-core`,
  `sysprims-proc`,
  `sysprims-signal`,
  `sysprims-session`,
  `sysprims-catalog` and `sysprims-evidence` are workspace siblings published by the same 3leaps project at `0.7.0`;
  `canonprims-core` and `canonprims-json` are external dependencies named in the workspace manifest.
  All are part of the audited closure or its direct workspace edge.
- Repository dependency policy context:
  `rust-catalog.toml` has `serde = ">=1.0.230"`,
  `serde_json = ">=1.0.157"`,
  `libc = ">=0.2.191"`,
  `sha2 = ">=0.11.3"` and `windows = ">=0.101.0"` at the time read;
  it has no `windows-sys` entry,
  no `thiserror` or `time` entry,
  and no `sysprims-*` or `canonprims-*` entries.
  The lockfile resolves `sha2` `0.10.9`,
  below the catalog's `>=0.11.3` floor.
  [`rust-dependency-catalog.md`](../../decision/rust-dependency-catalog.md)
  requires every registry dependency to come from that catalog,
  so choosing `sysprims-timeout` requires catalog decisions and entries in a later adoption;
  this is a dependency-policy fact,
  not a source hard-gate failure.

## Production source: job object creation, kill-on-close and assignment

- Job creation and kill-on-close:
  `crates/sysprims-timeout/src/windows.rs:1260-1286` creates an unnamed,
  non-inheritable job with `CreateJobObjectW(ptr::null(), ptr::null())`
  and sets only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `SetInformationJobObject` with
  `JobObjectExtendedLimitInformation`.
  The code closes the handle on a failed `SetInformationJobObject`
  and returns the handle on success.
  No breakaway flag is set,
  and the crate's own test at lines 1339 to 1356 asserts kill-on-close set and both breakaway flags clear.

```rust
// sysprims@v0.7.0:crates/sysprims-timeout/src/windows.rs:1260-1286
fn create_job_object() -> SysprimsResult<HANDLE> {
    unsafe {
        let job = CreateJobObjectW(ptr::null(), ptr::null());
        if job.is_null() || job == INVALID_HANDLE_VALUE {
            return Err(last_group_error("CreateJobObjectW failed"));
        }

        // Configure job to kill all processes when handle is closed
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

        let result = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );

        if result == 0 {
            let err = last_group_error("SetInformationJobObject failed");
            CloseHandle(job);
            return Err(err);
        }

        Ok(job)
    }
}
```

- Prepared job and exact suspended-child assignment:
  `PreparedWindowsJob::new` at `crates/sysprims-timeout/src/windows.rs:79-83`
  calls `create_job_object()` and wraps the handle in `OwnedHandle`.
  `PreparedWindowsJob::assign_process` at lines 96 to 133 takes the live process handle,
  reads its id with `GetProcessId`,
  calls `AssignProcessToJobObject`,
  verifies membership with `IsProcessInJob`,
  and returns an opaque `WindowsJobReceipt`.
  Its documentation says the job is single-use and the process must be
  a still-suspended child from one `CreateProcessW` call.

```rust
// sysprims@v0.7.0:crates/sysprims-timeout/src/windows.rs:100-133
pub unsafe fn assign_process(self, process: RawHandle) -> SysprimsResult<WindowsJobReceipt> {
    let process = process as HANDLE;
    if process.is_null() || process == INVALID_HANDLE_VALUE {
        return Err(SysprimsError::invalid_argument(
            "suspended child process handle is invalid",
        ));
    }
    let process_id = GetProcessId(process);
    if process_id == 0 {
        return Err(last_system_error("GetProcessId failed"));
    }
    let job = self.job.as_raw_handle() as HANDLE;
    if AssignProcessToJobObject(job, process) == 0 {
        return Err(last_group_error("AssignProcessToJobObject failed"));
    }
    let mut member = 0;
    if IsProcessInJob(process, job, &mut member) == 0 {
        return Err(last_group_error("IsProcessInJob failed"));
    }
    if member == 0 {
        return Err(SysprimsError::group_creation_failed(
            "exact suspended child is not a member of the prepared Job",
        ));
    }

    Ok(WindowsJobReceipt {
        job: self.job,
        process_handle: process as usize,
        process_id,
    })
}
```

- Creation-owned spawn with job assignment:
  `spawn_contained_spec_impl` at `crates/sysprims-timeout/src/windows.rs:510-790`
  prepares the job at line 595 before creating the process,
  sets `CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT` at lines 664 to 665,
  restricts inherited handles to stdin,
  stdout and stderr with `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` at lines 638 to 643,
  calls `PreparedWindowsJob::assign_process` at line 719,
  consumes the receipt with `contain_acquired_windows_job_impl` at line 737,
  and calls `ResumeThread` only at line 755 after membership verification.
  On a failed assignment or containment adoption it terminates and reaps the still-suspended child at lines 724 to 751.
  Descendants created after assignment inherit the job by documented Windows job behaviour,
  and no breakaway flag is set.

```rust
// sysprims@v0.7.0:crates/sysprims-timeout/src/windows.rs:594-600,664-665,718-755
    // Prepare the non-breakaway KILL_ON_JOB_CLOSE Job BEFORE creating the process.
    let prepared = PreparedWindowsJob::new().map_err(|error| ContainedSpawnError::NotStarted {
        os_error: extract_os_error(&error),
        error,
    })?;
        let creation_flags =
            CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT;
    // Assign and verify the still-suspended child in the prepared Job.
    let receipt = match unsafe { prepared.assign_process(process_handle.as_raw_handle()) } {
        Ok(receipt) => receipt,
        Err(error) => {
            // ... terminate_and_reap_suspended ...
        }
    };
    let mut guard = match contain_acquired_windows_job_impl(child, receipt) {
        Ok(guard) => guard,
        Err(adoption) => {
            // ... terminate_and_reap_suspended ...
        }
    };

    // Resume the primary thread exactly once now that containment is verified.
    let prev_suspend = unsafe { ResumeThread(thread_handle.as_raw_handle() as HANDLE) };
```

- Standard `Command` spawn and PID-returning spawn on Windows:
  `spawn_contained_impl` at `crates/sysprims-timeout/src/windows.rs:792-800`
  returns `NotSupported` for `spawn_contained(Command)` on Windows;
  the message points to `adopt_contained` for unproven post-spawn adoption.
  `spawn_in_group_impl` at lines 1288 to 1294 also fails closed on Windows.
- Post-spawn adoption:
  `adopt_contained_impl` at `crates/sysprims-timeout/src/windows.rs:802-846`
  validates the child identity and process handle,
  creates a job at line 827,
  calls `AssignProcessToJobObject` at line 831,
  and returns a guard with `TreeKillReliability::Unproven` and
  `ContainmentBoundaryStrength::Unknown` at lines 841 to 842.
  A caller must supply a `ContainmentChild` adapter holding an owned child handle.
- Legacy `run_with_timeout_impl`:
  `crates/sysprims-timeout/src/windows.rs:1167-1257` creates a kill-on-close job when
  `config.grouping == GroupingMode::GroupByDefault` at line 1173,
  spawns the child with `Command::new(command).args(args).spawn()` at line 1196,
  then assigns the returned child handle at line 1215.
  If job creation or assignment fails it falls back to best-effort
  and closes the job handle at lines 1180 to 1184 or 1216 to 1221.
  This path has a post-spawn assignment window unlike `spawn_contained_spec`.
- Termination and closing:
  `terminate_contained_impl` at `crates/sysprims-timeout/src/windows.rs:913-967`
  calls `TerminateJobObject(job, 1)` at line 932,
  observes job completion and reaps the child.
  `drop_contained_impl` at lines 997 to 1009 calls `TerminateJobObject` at line 1006 and makes a bounded wait.
  `kill_tree` at lines 1300 to 1326 calls `TerminateJobObject(job, 1)` and `CloseHandle(job)` at lines 1310 to 1311
  on timeout,
  or kills only the direct child if no job exists.
  `ContainmentGuard` owns the job handle under `cfg(windows)`
  (`src/lib.rs:626-629`),
  so dropping an active guard also closes the last handle,
  which triggers kill-on-close on every assigned process.

## Can it contain the caller itself

- No public API puts the caller's own process into the job.
  The only `GetCurrentProcess` call in the crate is at `crates/sysprims-timeout/src/windows.rs:471`,
  inside `prepare_stdio_handle` for `DuplicateHandle` of a stdio pipe;
  it is not passed to `AssignProcessToJobObject`.
  All assignment sites use a child process handle:
  `windows.rs:112` for a supplied suspended child handle,
  `windows.rs:831` for an adopted child adapter,
  and `windows.rs:1215` for a spawned child.
- The `ContainmentChild` trait at `crates/sysprims-timeout/src/lib.rs:278-289`
  is documented as a minimal owned-child contract:
  the adapter must retain exclusive reap ownership and `process_id` must name that unreaped child for its lifetime.
  Implementing it for the caller itself would not supply an owned,
  reapable child and would contradict the guard's drop and wait contract.
  It therefore contains only children it starts or adopts,
  never the already-running caller.
- Consequence for this worker:
  the worker cannot call `sysprims-timeout` to place itself in the job.
  If the worker used `spawn_contained_spec` or `run_with_timeout`
  for each child it starts,
  each child would get its own job and the worker would stay outside every job;
  that does not meet hard constraint H2's one job object containing the worker
  and every process it starts.
  Meeting H1 and H2 needs a supervisor or launcher process that is the process the PowerShell hook starts,
  and that calls `spawn_contained_spec` for the worker child and holds the returned `ContainmentGuard`.
  The supervisor must hold and watch the design's shell pipe,
  because `ContainedSpawnSpec` accepts only `ContainedStdio::Null` or
  `ContainedStdio::Pipe(PipeWriter)` for each stdio stream
  (`src/lib.rs:362-373`) and the spawn path restricts inherited handles to those three stdio handles
  (`windows.rs:638-643`),
  so the shell's extra pipe handle cannot be inherited by the worker;
  the supervisor can watch the shell pipe itself and close or terminate the job
  when it closes.
  The supervisor must also forward the worker's standard output to the
  PowerShell hook if the hook reads the supervisor's standard output,
  since the worker's stdout would be a pipe to the supervisor rather than inherited.
- If the supervisor is killed abruptly,
  its job handle closes and kill-on-close ends the worker and every descendant.
  If the worker or a descendant ignores a signal,
  `TerminateJobObject` ends the job.
  If the PowerShell host exits or is killed,
  the shell pipe closes;
  the supervisor must observe that close and terminate or drop the job,
  as the worker would in the design's own pipe path.

## What it adds beyond the job object

- No supervisor process is created by the library itself.
  The extra supervisor or launcher process is a design change in `async-prompt`,
  required because the worker cannot contain itself.
  Under hard constraint H5 it is recorded as an open preference for the owner,
  not added silently.
  The vet report treats the same supervisor requirement for `process-wrap`,
  `command-group` and `processkit` as an open preference
  and finalist item,
  not as a screening hard-gate failure.
- No async runtime:
  the crate is synchronous standard-library Rust.
  `run_with_timeout` polls with `std::thread::sleep`,
  `spawn_contained_spec` uses a process-wide `Mutex<()>` to serialize the
  stdio-inheritance window (`windows.rs:315-318`),
  and `managed.rs` provides a native-owned registry with a global slot table,
  condition variables and deadline monitor threads for language bindings.
  None of those is a tokio,
  async-std or other async runtime.
- No sandbox beyond process containment:
  the crate restricts no filesystem,
  network,
  registry,
  token,
  UI or desktop access;
  it only creates a Windows job with kill-on-close and assigns processes,
  or on Unix creates and signals a process group or session.
- Extra library API surface:
  a timeout primitive (`run_with_timeout`,
  `TimeoutConfig`,
  `TimeoutOutcome`),
  a process-group implementation for Unix,
  a creation-owned containment guard and managed registry,
  cloneable receipts and completion evidence,
  and process identity checks through `sysprims-proc`.
  The crate has about 7,843 lines of Rust source across its six main source files by `wc -l`,
  including about 960 lines of unit tests;
  `windows.rs` is 1,595 lines,
  `lib.rs` 2,011,
  `managed.rs` 1,488,
  `unix.rs` 2,336 and `windows_cmd.rs` 413.
  This is a larger source and dependency surface than a minimal job-object wrapper,
  and it pulls in the workspace `sysprims-core`,
  `sysprims-proc`,
  `sysprims-signal`,
  `sysprims-catalog` and `sysprims-evidence` crates plus serde,
  time and sha2.

## Library use and fit to the accepted design

- A program can depend on it as a Rust Cargo library crate.
  `crates/sysprims-timeout/Cargo.toml:1-11` declares package `sysprims-timeout` with workspace version `0.7.0`,
  edition 2021 and `rust-version = "1.88.0"`;
  the library target is `src/lib.rs`;
  there is no binary target in the crate.
  The crate is `publish = true`;
  crates.io has version `0.7.0` with the recorded checksum.
  Its public API is safe apart from the explicit `unsafe` admission on `PreparedWindowsJob::assign_process` and
  `contain_acquired_windows_job`,
  both documented with safety contracts.
- The accepted design starts the worker itself as a .NET `Process` from the
  PowerShell hook and reads its standard output asynchronously.
  With `sysprims-timeout` the process the hook starts must be a supervisor or launcher rather than the worker;
  the supervisor spawns the worker with `spawn_contained_spec`
  (suspended,
  assigned,
  verified,
  then resumed),
  holds the job guard,
  relays or exposes the worker's output,
  and watches the design's pipe.
  That is an extra process beyond the accepted design's one worker per prompt,
  and it changes the pipe ownership and stdout forwarding path.
- On Windows the std `Command` wrapper `spawn_contained(command)` always fails closed with `NotSupported`;
  `run_with_timeout` has a post-spawn assignment window and best-effort fallback;
  `adopt_contained` reports `Unproven` reliability because the child ran
  before adoption.
  Only `spawn_contained_spec` gives the exact suspended-child contract with
  membership verification before first execution.
  A program wanting the strongest containment must build a
  `ContainedSpawnSpec` with explicit stdio and handle the guard itself;
  it cannot simply wrap an arbitrary `Command`.
- Fit on H3:
  the crate stores no process number in the shell,
  changes no shell job control and keeps no process between prompts
  when the supervisor is started per prompt and exits at prompt end.
- Fit on H4:
  source is inspectable,
  licences are compatible,
  and the published artifact maps to the pinned source commit;
  no prebuilt artifact,
  generated source in the crate,
  build script or network or credential boundary was found.
- Fit on H5:
  the supervisor or launcher process is stated here as a design change for the owner and remains an open preference;
  if the owner rejects an extra process,
  this candidate does not fit the accepted design.
  The library adds no mandatory async runtime and no sandbox.

## Provenance, tests and CI

- Repository metadata:
  `3leaps/sysprims` was created 2026-01-14T12:29:48Z,
  is not archived,
  disabled or a fork,
  has default branch `main`,
  was pushed 2026-12-20T21:55:07Z,
  has 34 GitHub releases and 70 tags,
  and has 1 star,
  0 forks and 1 open issue at access.
  The repository describes itself as `Reliable process control without license toxicity`.
- Commits and tag:
  the clone at `d5581e0172581e1f98cf8d5526df48fff288b991` has subject
  `feat(bindings): add SignalManager and policy reducer for Python and TypeScript (#134)`
  dated 2026-12-20T16:55:05-05:00.
  Tag `v0.7.0` resolves to commit `b0a47a906a99e54e6225c953c33c8f294b476541` dated 2026-12-15T19:23:36-05:00,
  subject `chore(release): prepare v0.7.0 release pack (#129)`.
  `git diff v0.7.0..HEAD -- crates/sysprims-timeout` changes only `src/unix.rs`;
  `src/windows.rs` and `src/lib.rs` are identical at the tag and clone head.
- Releases and publish:
  GitHub release `v0.7.0` was published 2026-12-16T13:17:47Z;
  crates.io `sysprims-timeout` `0.7.0` was published 2026-12-16T13:21:57Z;
  earlier crates.io versions run from `0.2.3` on 2026-09-01 to `0.6.1` on 2026-12-14,
  with 11 versions in the API response.
  `docs/releases/v0.7.0.md` lists the Rust crates published at `0.7.0`
  and records hosted CI passing 47 checks.
  `CHANGELOG.md` keeps the latest 10 releases in reverse chronological order
  and links older releases under `docs/releases/`.
- Published artifact mapping:
  downloaded `https://static.crates.io/crates/sysprims-timeout/sysprims-timeout-0.7.0.crate` has SHA-256
  `29db750b08ecd22e8615ae906f1d412f81fa1edeb623d0f192efa2aaa5d5b94f`,
  matching the crates.io version checksum.
  Its `src/windows.rs` SHA-256 `7c99d405a4b719b74391948717a68f609ef93e2bc34d0480287dd87b7a43d66d`
  and `src/lib.rs` SHA-256 `e64a31f03182c5b72ba0e390cf0f85eefeed891667483491773941c8d7a36cd8` match the clone's files,
  and its normalized `Cargo.toml` carries `version = "0.7.0"`,
  `license = "MIT OR Apache-2.0"`,
  `build = false`,
  the library target and the same feature list;
  no prebuilt binary or build script is present.
- Release workflow:
  `scripts/release-crates.py` validates the ordered crates.io publication plan,
  checks crates.io checksums and refuses yanked versions;
  `.github/workflows/release.yml` runs a package dependency-root check,
  and `RELEASE_CHECKLIST.md` records crates.io publication as a local maintainer step with a token,
  not a CI publish;
  `docs/releases/v0.7.0.md` records the release coordinates.
  No release artifact beyond the crates.io `.crate` was needed to map the Rust library source.
- Tests read:
  Windows unit tests in `src/windows.rs:1338-1594` cover `prepared_job_disables_breakaway_modes`,
  `prepared_job_seals_exact_suspended_child`,
  `contained_job_terminates_owned_child`,
  `contained_job_completes_normally_before_releasing_child`,
  `active_guard_drop_terminates_owned_child`,
  `pid_only_spawn_fails_closed`,
  `owned_spawn_fails_before_starting_on_windows`
  and job-observation buffer and error paths.
  Windows tests in `src/lib.rs:1573-1972` cover `terminate_tree_kills_spawned_child`,
  `spawn_contained_spec_windows_pipes_env_cwd_and_fast_exit_loop`,
  `spawn_contained_spec_windows_bat_injection_and_escaping`
  and `spawn_contained_spec_windows_unicode_env_and_concurrency_and_path_fail_closed`.
  The integration tests `tests/tree_escape.rs` and `tests/privileged.rs`
  are gated `#[cfg(unix)]` and cover Unix process groups,
  not Windows jobs;
  no test of the PowerShell 7 hook,
  the shell pipe close,
  killing the PowerShell host or an adversarial Windows breakaway fixture was found in the repository.
  Open issue 88 records that adversarial tree-kill fixtures
  (`setsid`,
  double-fork,
  TERM-ignoring children and Windows Job Objects/breakaway) are still untested and gated for a future PATH shim.
- Fuzzing,
  mutation and coverage:
  a repository search for fuzz,
  libfuzzer,
  fuzz_target,
  mutant,
  cargo-mutants,
  proptest,
  quickcheck,
  tarpaulin,
  llvm-cov and coverage found no harness,
  corpus,
  target,
  configuration or CI wiring for this crate;
  no published coverage report was found.
- CI:
  `.github/workflows/ci.yml` runs on push and pull request to `main` with `RUSTFLAGS: "-Dwarnings"`.
  The `lint` job runs `cargo clippy --workspace --all-targets --all-features -- -D warnings` at line 35.
  `windows-cross-check` runs `cargo check --workspace`
  for `x86_64-pc-windows-msvc`,
  `x86_64-pc-windows-gnu` and `aarch64-pc-windows-msvc` at lines 116 to 121.
  The `test` matrix runs `cargo test --workspace --all-features` on `ubuntu-24.04`,
  `macos-15`,
  `windows-2025` x64 and `windows-latest-arm64-s` at lines 123 to 145.
  `license-check` runs `cargo deny check licenses`,
  `cargo deny check advisories` and a goneat dependency assessment at lines 413 to 436;
  `security-audit` runs `cargo audit` at lines 437 to 451;
  `container-tests` runs privileged Unix container tests after `format`,
  `lint` and `test` at lines 512 to 528.
  GitHub check runs for commit `d5581e017258` reported `success`
  for `Test (windows-2025)`,
  `Test (windows-latest-arm64-s)`,
  `Windows Cross-Target Check (no SDK)`,
  `Clippy`,
  `License & Dependency Check`,
  `Security Audit` and `Container Tests (Privileged)`,
  read 2026-12-20;
  those are upstream CI reports,
  not a run by this evaluation.
- Documentation discrepancy:
  `docs/design/sysprims-timeout/timeout-compliance.md` is dated 2026-08-29
  and names implementation version 0.2.2;
  its table says `Windows runtime evidence: Pending CI` and `Windows adapter runtime: See CI | Pending`,
  which predates the current 0.7.0 Windows CI matrix and tests.
  The stale compliance page is counterevidence on documentation freshness,
  while the current source and CI workflow govern the recorded evidence.

## Maintenance audit

- Tracker sample method:
  a GitHub issue search for `repo:3leaps/sysprims is:issue` returned `total_count` 1,
  so the one issue was inspected;
  the repository had more than twenty pull requests (133 in the search),
  so the ten most recently updated pull requests 134,
  133,
  132,
  131,
  130,
  129,
  128,
  127,
  126 and 125 were inspected without cherry-picking.
- Issues:
  issue 88 is open,
  created 2026-11-01T18:58:18Z by `3leapsdave`,
  has no comments,
  no labels,
  no assignee and no milestone.
  Its body asks for adversarial tree-kill fixtures covering `setsid` session escape,
  double-fork orphaning,
  TERM-ignoring children and Linux,
  macOS and Windows Job Objects/breakaway;
  it says the fixtures are the gate for an optional unprefixed `timeout` PATH shim and that the path is untested.
  No stale external bug report,
  compatibility failure or unanswered external security report was found.
- Pull requests and reviews:
  all ten sampled pull requests are authored and merged by `3leapsdave`;
  each has zero reviews,
  zero review comments and zero issue comments from the GitHub API;
  created-to-merged times are under four hours,
  with PR 134 at about 46 minutes,
  PR 133 at about 9 minutes and PR 128 at about three hours.
  The API returned no `merged_by` populated in the list payload,
  and the individual PR records name `3leapsdave` as `merged_by` where read.
  No external contributor review or unreviewed external fix appears in this sample.
- Commits and maintainer concentration:
  the latest 100 commits on the default branch show 90 authored by
  `3leapsdave` (`Dave Thompson`) and 10 by `github-actions[bot]`;
  the contributors API lists `3leapsdave` with 305 contributions and `github-actions[bot]` with 17.
  `MAINTAINERS.md` lists one human maintainer,
  Dave Thompson (`@3leapsdave`),
  as lead maintainer under 3 Leaps,
  LLC,
  and says all commits require human review and approval;
  the sampled PRs show self-merges with no GitHub review records.
  Maintainer concentration is one person plus automation.
- Releases and maintenance reaching them:
  crates.io versions run from `0.2.3` on 2026-09-01 to `0.7.0` on 2026-12-16,
  with 11 versions in the API response;
  GitHub releases run from `v0.1.20` on 2026-08-21 to `v0.7.0` on 2026-12-16,
  with 34 releases;
  default branch HEAD `d5581e017258` is dated 2026-12-20,
  after the `v0.7.0` release;
  recent merged PRs include timeout-specific fixes and features
  (PR 133 Unix grace period,
  PR 128 timeout adoption error accessor,
  PR 112 creation-owned spawn_contained_spec and PR 59 prepared Windows job containment).
- Security:
  the GitHub security advisories API returned none;
  CI runs `cargo deny check licenses`,
  `cargo deny check advisories` and `cargo audit`;
  `MAINTAINERS.md` classifies the repository as security-sensitive because
  of process control and FFI boundaries and requires maintainer review
  for FFI changes.
- Abandonment and classification:
  no abandonment comment was found;
  the repository is actively released and has daily commits,
  but has one maintainer,
  no external review signal in the sampled PRs,
  one open self-authored testing issue for adversarial tree-kill fixtures,
  a stale compliance page,
  and low public adoption signal.
  This is an active project with low external review signal,
  not an abandoned one;
  the maintenance sample is recorded for later scoring,
  not as a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for the later Windows guest validation task,
  with the supervisor or launcher process design change recorded as an open preference for the owner.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is a Rust Cargo library crate whose Windows backend creates a Windows job object with kill-on-close,
  assigns a suspended child before resume and exposes a containment guard.
- Licence and provenance:
  pass at H4.
  The dual MIT or Apache-2.0 licence is compatible with `LGPL-3.0-or-later`;
  the published `.crate` checksum matches crates.io and its inspected source
  hashes match the clone and the `v0.7.0` tag;
  no build script or prebuilt artifact is present.
- Source and security inspectability:
  pass.
  The implementation is readable Rust;
  the Win32 work is in explicit `unsafe` blocks with safety comments;
  no network or credential handling was found in the crate source;
  there is no hidden build step or generated source in the crate.
  The dependency surface is larger than a minimal wrapper and includes workspace process-inspection crates.
- Required platform and reproducible validation path:
  pass at screening and source evidence.
  Windows x86-64 is an explicit target,
  `windows-sys` `0.61` is the Windows dependency,
  the crate has Windows unit tests in `windows.rs` and `lib.rs`,
  and CI has a `windows-2025` x64 test job with a successful check run
  for the clone head.
  Windows x86-64 runtime behaviour is unverified until the guest validation task.
- Constraints H1 and H2:
  the source provides a job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  sets no breakaway flag,
  assigns the exact suspended child before `ResumeThread`,
  verifies membership and terminates with `TerminateJobObject` or handle close.
  `spawn_contained_spec` closes the spawn-to-assignment race for a child it starts;
  `run_with_timeout` retains a post-spawn assignment window and best-effort fallback;
  `adopt_contained` reports unproven reliability.
  It cannot contain the caller itself,
  so meeting H2 for the worker requires the extra supervisor or launcher process;
  the worker cannot use it alone to put itself in the job.
- Constraint H3:
  no shell process number is stored,
  no shell job control changes and no process is kept between prompts
  if the supervisor is started per prompt and exits at prompt end.
- Constraint H5:
  the extra supervisor or launcher process is stated here as a design change
  for the owner and remains an open preference;
  the program's prompt cycle otherwise keeps one worker per prompt with
  asynchronous result output if the supervisor forwards it.
  If the owner rejects an extra process,
  this candidate would not fit the accepted design.
- Open validation items:
  build and test on Windows x86-64 in a disposable guest;
  replay prompt end by complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C and new prompt;
  kill the PowerShell host and the supervisor abruptly;
  confirm worker,
  `git` children and grandchildren end;
  confirm the supervisor pipe watch and stdout relay path;
  confirm the job contains the worker and descendants with no breakaway;
  exercise adversarial tree-kill fixtures tracked by issue 88;
  measure the `run_with_timeout` post-spawn window if used.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence record

- Candidate and exact version:
  `sysprims-timeout` `0.7.0` at repository tag `v0.7.0`,
  commit `b0a47a906a99e54e6225c953c33c8f294b476541`,
  clone head `d5581e0172581e1f98cf8d5526df48fff288b991`,
  crates.io checksum `29db750b08ecd22e8615ae906f1d412f81fa1edeb623d0f192efa2aaa5d5b94f`.
- Claim and decision relevance:
  targeted source evidence for whether `sysprims-timeout` can own the Windows
  job object for the `async-prompt` worker under H1 to H5;
  confirms the source hard gates and records the supervisor-process design change and the no-self-containment limit.
- Gate and status:
  hard-gate confirmed and finalist;
  licence,
  provenance,
  inspectability,
  category fit,
  required platform and reproducible validation path pass;
  security boundary is readable and documented;
  H1 and H2 are pending Windows guest validation at the runtime boundary,
  with no source-level hard failure;
  H5 is an open owner preference because a supervisor or launcher process is required;
  not validated,
  scored or recommended.
- Primary URL,
  section and access date:
  <https://github.com/3leaps/sysprims/tree/v0.7.0>,
  `crates/sysprims-timeout/src/windows.rs`,
  `crates/sysprims-timeout/src/lib.rs`,
  `crates/sysprims-timeout/src/managed.rs`,
  `crates/sysprims-timeout/Cargo.toml`,
  `crates/sysprims-timeout/tests/tree_escape.rs`,
  `crates/sysprims-timeout/tests/privileged.rs`,
  `Cargo.toml`,
  `Cargo.lock`,
  `deny.toml`,
  `MAINTAINERS.md`,
  `CHANGELOG.md`,
  `docs/design/sysprims-timeout/timeout-compliance.md`,
  `docs/design/sysprims-timeout/timeout-spec.md`,
  `docs/design/sysprims-timeout/timeout-provenance.md`,
  `docs/releases/v0.7.0.md`,
  `docs/guides/supervisor-integration.md`,
  `.github/workflows/ci.yml` and `.github/workflows/release.yml`;
  <https://crates.io/crates/sysprims-timeout/0.7.0> and
  `https://static.crates.io/crates/sysprims-timeout/sysprims-timeout-0.7.0.crate`;
  GitHub repository,
  releases,
  tags,
  commits,
  contributors,
  issues,
  pulls,
  pull reviews,
  issue comments,
  check runs and security advisories APIs;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  crates.io confirms the published version,
  licence,
  checksum,
  release date and library version;
  GitHub confirms the repository,
  tag,
  release,
  commit head,
  Windows CI job names and successful check runs;
  the downloaded `.crate` matches the crates.io checksum and its `windows.rs` and `lib.rs` hashes match the clone.
  Counterevidence:
  the crate cannot contain the caller itself;
  Windows `spawn_contained(Command)` fails closed;
  `run_with_timeout` has a post-spawn assignment window;
  open issue 88 says adversarial Windows job and breakaway fixtures are untested;
  the compliance page is stale;
  the project has one maintainer,
  no GitHub review records in the sampled PRs,
  low public adoption signal and a dependency surface larger than a minimal job-object wrapper.
- Clone path and revision:
  cloned from `3leaps/sysprims` under the run's scratch folder with
  `gh repo clone 3leaps/sysprims <run scratch>/sysprims -- --depth 1`;
  the scratch path is not cited as evidence because it expires;
  the clone resolved to commit `d5581e0172581e1f98cf8d5526df48fff288b991`;
  tag `v0.7.0` resolves to commit `b0a47a906a99e54e6225c953c33c8f294b476541`;
  inspected file SHA-256 values include `crates/sysprims-timeout/src/windows.rs`
  `7c99d405a4b719b74391948717a68f609ef93e2bc34d0480287dd87b7a43d66d`
  and `crates/sysprims-timeout/src/lib.rs` `e64a31f03182c5b72ba0e390cf0f85eefeed891667483491773941c8d7a36cd8`.
- Source ranges and excerpts:
  `crates/sysprims-timeout/src/windows.rs:59-133`
  for the prepared job and exact suspended-child assignment;
  `windows.rs:510-790` for `spawn_contained_spec_impl`,
  including job preparation at 595,
  suspended creation at 664 to 665,
  assignment at 719,
  receipt consumption at 737 and resume at 755;
  `windows.rs:792-800` for `spawn_contained_impl` failing closed;
  `windows.rs:802-846` for `adopt_contained_impl`;
  `windows.rs:913-967` and `997-1009` for termination and drop;
  `windows.rs:1167-1257` for `run_with_timeout_impl`;
  `windows.rs:1260-1286` for `create_job_object`;
  `windows.rs:1300-1326` for `kill_tree`;
  `windows.rs:471` for the only `GetCurrentProcess` use;
  `windows.rs:638-643` for the inherited stdio handle list;
  `lib.rs:278-289` for the `ContainmentChild` contract;
  `lib.rs:612-707` for the containment guard and drop;
  `lib.rs:797-840` for `spawn_contained` and `spawn_contained_spec`;
  `crates/sysprims-timeout/Cargo.toml:1-38` and workspace `Cargo.toml:1-58` for licence,
  dependencies and features;
  `.github/workflows/ci.yml:105-147,413-451,512-528` for Windows,
  test,
  licence,
  audit and container CI.
- Exact commands run:
  every non-trivial command ran through `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
  with sized `TasksMax`,
  `MemoryMax`,
  `CPUQuota` and `RuntimeMaxSec`;
  the main inner commands were `gh repo clone 3leaps/sysprims <run scratch>/sysprims -- --depth 1`;
  `git -C <run scratch>/sysprims fetch --depth 1 origin refs/tags/v0.7.0:refs/tags/v0.7.0`;
  `git -C <run scratch>/sysprims log -1 --format="%H %cI %s" v0.7.0^{commit}`;
  `git -C <run scratch>/sysprims diff --stat v0.7.0..HEAD -- crates/sysprims-timeout`;
  `curl -sS -L -A "monochromatic-vet (targeted evidence)" -o <run scratch>/sysprims-timeout-0.7.0.crate https://static.crates.io/crates/sysprims-timeout/sysprims-timeout-0.7.0.crate`;
  `sha256sum <run scratch>/sysprims-timeout-0.7.0.crate`;
  `tar -xzf <run scratch>/sysprims-timeout-0.7.0.crate -C <run scratch>/crate-0.7.0`;
  `curl -sS -A "monochromatic-vet (targeted evidence)" https://crates.io/api/v1/crates/sysprims-timeout`;
  `gh api repos/3leaps/sysprims`;
  `gh api "repos/3leaps/sysprims/releases?per_page=100"`;
  `gh api "repos/3leaps/sysprims/tags?per_page=100"`;
  `gh api "repos/3leaps/sysprims/issues?state=all&sort=updated&direction=desc&per_page=100"`;
  `gh api "repos/3leaps/sysprims/pulls?state=all&sort=updated&direction=desc&per_page=100"`;
  `gh api "repos/3leaps/sysprims/commits?per_page=100"`;
  `gh api repos/3leaps/sysprims/contributors`;
  `gh api repos/3leaps/sysprims/security-advisories`;
  `gh api repos/3leaps/sysprims/pulls/<number>` and `reviews` and `issues/<number>/comments` for PRs 125 to 134;
  `gh api repos/3leaps/sysprims/commits/d5581e0172581e1f98cf8d5526df48fff288b991/check-runs`;
  `gh api --method GET search/issues -f q="repo:3leaps/sysprims is:issue" -f per_page=100`;
  `gh api --method GET search/issues -f q="repo:3leaps/sysprims is:pr" -f per_page=1`;
  local `rg`,
  `read`,
  `find`,
  `wc`,
  `git log`,
  `git diff`,
  `diff` and `sha256sum` reads inside the clone;
  all completed successfully;
  elapsed times were not measured;
  working directory was `/home/user/Monochromatic` for repository reads
  and the clone under the run's scratch folder for clone reads;
  host OS is Linux x86-64;
  no container or VM image was used;
  environment boundaries were read-only source and API reads with no
  candidate code executed and no write to any service.
- Outcome and reason:
  hard-gate confirmed and becomes a finalist for the later Windows guest validation task.
  The crate creates a kill-on-close job,
  sets no breakaway flags,
  assigns the exact suspended child before resume through `spawn_contained_spec`,
  verifies membership,
  terminates through `TerminateJobObject` or guard drop,
  and publishes a source-mapped Rust library under MIT or Apache-2.0.
  Licence,
  provenance,
  inspectability,
  category fit,
  required platform and reproducible validation path pass.
  It cannot contain the already-running caller,
  so using it for the worker requires a supervisor or launcher process
  in front of the worker and the supervisor must own the pipe watch and stdout relay;
  H5 records that as an open design change for the owner,
  as with the other candidates that spawn a wrapped child.
  It adds no mandatory async runtime and no sandbox,
  but a substantially larger source and dependency surface than a minimal job-object wrapper.
  No candidate code was executed,
  no Windows guest was started,
  and no validation,
  scoring or recommendation was performed.
