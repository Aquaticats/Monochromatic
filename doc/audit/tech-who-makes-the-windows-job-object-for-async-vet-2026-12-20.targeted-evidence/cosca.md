# Targeted source evidence: cosca (2026-12-20)

Not final and not approved.
Targeted source evidence only for `cosca`,
gathered for the parent report
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
No candidate code was executed,
no recommendation is made,
and nothing is scored.

## Candidate and version

- Candidate:
  `cosca` `0.11.0`,
  [crates.io](https://crates.io/crates/cosca/0.11.0),
  source repository [`bindreams/cosca`](https://github.com/bindreams/cosca),
  tag `v0.11.0`,
  commit `4dee60accc7b1b5ecc7df9148f3d723156f8f62d`,
  crates.io checksum `e5f5b37f655385bbff165108404faf75936ac02ef2c9753995bec70687927f3e`,
  published 2026-12-11T05:02:43Z.
- Clone and package:
  cloned with `gh repo clone bindreams/cosca cosca -- --depth 1` under the run scratch folder;
  the shallow default branch `main` was at commit `2f170588fecaf682f594aff8c1831d89479af0d2`,
  dated 2026-12-11T15:31:10Z.
  The published `.crate` archive was also fetched from `static.crates.io`;
  its SHA-256 matched the crates.io checksum,
  and its `.cargo_vcs_info.json` names git sha `4dee60accc7b1b5ecc7df9148f3d723156f8f62d`.
  The cited source files under `src/containment/`,
  `src/command.rs` and `src/lib.rs` were compared with `diff -q` and are identical
  between the clone and the published package.
- Claim and decision relevance:
  this is a Rust library crate that can create a Windows job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assign a process to it and close it on drop.
  It decides whether `cosca` confirms H1 to H5 and C1 to C7 as a hard-gate-confirmed finalist
  or exits before guest validation.
- Primary URL and section:
  `https://github.com/bindreams/cosca/tree/v0.11.0`,
  `src/containment/windows.rs`,
  `src/containment/job.rs`,
  `src/command.rs`,
  `README.md`;
  accessed 2026-12-20.

## Can the program depend on it as a library

- Yes.
  The published manifest declares package `cosca` `0.11.0`,
  edition `2021`,
  `license = "Apache-2.0"` and a library target at `src/lib.rs`
  (`published Cargo.toml:12-43`;
  `[lib]` at `cosca/Cargo.toml:206-208`).
  crates.io reports `has_lib: true` and bin name `cosca-ctrl-proxy`.
- The job type is public:
  `pub mod containment`
  (`src/lib.rs:238`),
  `pub use containment::Job`
  (`src/lib.rs:247`),
  and `pub use job::Job`
  (`src/containment.rs:358`).
  The crate also exports `Command`,
  `Child`,
  `Process`,
  `Containment`,
  `ContainMode` and the optional `tokio` module.
- A dependent's library build does not build the shipped binary,
  but the crate ships `src/bin/cosca-ctrl-proxy.rs` as a binary target
  (`published Cargo.toml:63-66`).

## Production source for the job object

- Creation,
  kill-on-close and assignment share one Windows implementation:

```rust
// cosca@0.11.0:src/containment/windows.rs:1109-1120
pub(crate) fn assign_to_kill_on_close_job(
    proc_handle: std::os::windows::io::RawHandle,
    kernel: SpawnKernel,
) -> io::Result<JobHandle> {
    // A Windows `RawHandle` is a `*mut c_void`.
    let raw_handle = HANDLE(proc_handle.cast());
    // SAFETY: a standard Win32 call; its handle is closed on every error path below.
    let job = owned_job(unsafe { CreateJobObjectW(None, windows::core::PCWSTR::null()) })?;
    set_kill_on_close_or_close(job)?;
    assign_or_close(job, raw_handle)?;
    Ok(JobHandle::new(job, kernel))
}
```

```rust
// cosca@0.11.0:src/containment/windows.rs:1129-1157
fn set_kill_on_close_or_close(job: HANDLE) -> io::Result<()> {
    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `info` is a live local of exactly the size passed.
    let set = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            std::ptr::addr_of!(info).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if let Err(e) = set {
        // SAFETY: the caller hands `job` over; nothing else closes it.
        _ = unsafe { CloseHandle(job) };
        return Err(win32_io_error(e));
    }
    Ok(())
}

/// Assign `process` to `job`. On failure `job` is closed and the error has the plain Win32 code.
fn assign_or_close(job: HANDLE, process: HANDLE) -> io::Result<()> {
    // SAFETY: a standard Win32 call on handles the caller keeps open across it.
    if let Err(e) = unsafe { AssignProcessToJobObject(job, process) } {
        // SAFETY: the caller hands `job` over; nothing else closes it.
        _ = unsafe { CloseHandle(job) };
        return Err(win32_io_error(e));
    }
    Ok(())
}
```

- `JobHandle` owns the handle and `Drop` closes it:

```rust
// cosca@0.11.0:src/containment/windows.rs:180-200
impl Drop for JobHandle {
    fn drop(&mut self) {
        // If `disarm` did not clear the flag, KILL_ON_JOB_CLOSE fires here when we close the
        // handle, tearing down the tree — the drop backstop for `kill_on_drop=true` semantics.
        // `hard_kill` terminates every member, including a child created during it, so this close
        // only reaps what an explicit post-kill assignment added. Whether a killed job accepts one
        // varies by Windows build (accepted on 10.0.26100, ACCESS_DENIED on the CI's Windows arm64
        // runner); cosca makes none.
        // SAFETY: `self.raw` is a valid handle we own, closed only here.
        unsafe {
            if let Err(e) = CloseHandle(self.raw) {
                // The close IS the teardown here: with KILL_ON_JOB_CLOSE still set, a
                // failed close means the tree was never reaped and the handle leaked.
                // Drop cannot report that, so it must at least be visible.
                log::warn!(
                    "closing the job handle failed ({report}); the tree may still be running",
                    report = crate::error::Report(&e)
                );
            }
        }
    }
}
```

- `terminate` and `disarm` are explicit operations on the same handle:
  `TerminateJobObject(self.raw, 1)` at `src/containment/windows.rs:95-103`;
  clearing the limit flags through `SetInformationJobObject` at `src/containment/windows.rs:105-125`.
- The documented child path spawns the child suspended,
  assigns it,
  then resumes it:
  module documentation at `src/containment/windows.rs:1-11`;
  creation flags add `CREATE_SUSPENDED` for a contained spawn at `src/command/flags.rs:227-229`;
  `attach_job` assigns and then calls `resume_initial_threads` at `src/containment/windows.rs:2518-2606`.
  The spawn flow constructs the job after `CreateProcessW` returns
  (`src/containment/dispatch.rs:2031-2063`,
  `src/child/spawn.rs:690-698`).
- The public `Job` primitive is the path for a caller that constructs the child itself:

```rust
// cosca@0.11.0:src/containment/job.rs:19-30,47-66
/// An owned Windows Job Object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set, holding exactly
/// one assigned process tree.
///
/// # The mandatory sequence
///
/// A member must be inside the job before it executes any instruction of its own, or a
/// fast-forking grandchild can spawn and escape before assignment completes. There is exactly
/// one way to close that race, and it is on the caller:
///
/// 1. Create the process **suspended** (`CREATE_SUSPENDED` on `CreateProcessW`).
/// 2. Call [`Job::assign`] with its process handle.
/// 3. Only now resume the process's main thread (e.g. `ResumeThread`).
// ...
    /// Assign `process` to a freshly created `KILL_ON_JOB_CLOSE` job.
    ///
    /// `process` is **borrowed**, not owned: `Job` does not close it, wait on it, or resume it.
    /// It must have been created suspended and must not yet have been resumed — see the
    /// [type-level sequence](Job#the-mandatory-sequence). The handle must carry the
    /// `PROCESS_SET_QUOTA` and `PROCESS_TERMINATE` access rights (a handle fresh out of
    /// `CreateProcessW` always does).
    // ...
    pub fn assign(process: BorrowedHandle<'_>) -> Result<Job, Error> {
        // A `Job` has no spawn to take a kernel from.
        let kernel = crate::identity::spawn_kernel(crate::identity::HostKernel);
        Ok(Job(assign_to_kill_on_close_job(process.as_raw_handle(), kernel)?))
    }
```

- `disarm()` clears `KILL_ON_JOB_CLOSE`;
  `kill_tree()`,
  `send_kill_tree()`,
  `wait_tree()` and `wait_tree_timeout()` are public on `Job`
  (`src/containment/job.rs:68-149`).
- There is no creation-time job-list attribute path in the source:
  a search for `PROC_THREAD_ATTRIBUTE_JOB_LIST` in `src/` found none,
  and the raw Windows spawn uses `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` for stdio handles only
  (`src/child/spawn/windows_raw.rs:5,18,585-605`).

## Can it contain the caller itself or only children it starts

- Through its documented API,
  only a child process:
  `Command::contain()` wraps a child spawned by `cosca::Command::spawn`
  (`src/command.rs:785-794`,
  `src/containment/dispatch.rs:2031-2063`),
  and `Job::assign` is documented for a caller that constructs the child process itself,
  with create-suspended,
  assign,
  then resume as the mandatory sequence
  (`src/containment/job.rs:1-10,19-36,47-66`).
- `Job::assign` takes any borrowed process handle and its source does not reject the current process handle,
  but the crate provides no current-process helper,
  no `GetCurrentProcess` call in production code,
  no documentation for self-assignment and no test for it.
  Production code calls `AssignProcessToJobObject` only in `assign_or_close`
  (`src/containment/windows.rs:1152`);
  `GetCurrentProcess` appears only in test-only code
  (`src/containment/windows.rs:160,709`).
- Therefore,
  containing the already-running `async-prompt` worker is not a documented or tested library path.
  The program would either:
  - run a supervisor or re-exec process that uses `Command::contain().spawn()` to start the worker under a job,
    which adds a process beyond the accepted design,
    or
  - call `Job::assign` with its own process handle obtained through separate Win32 access,
    which is outside the documented sequence and unverified.
- The `Process` type opens a process by identity for kill,
  wait and tree operations;
  it has no job-assignment path (`src/lib.rs:40-47`,
  `src/process.rs`).

## What it needs from the shell hook and the program

- Shell hook:
  `cosca` creates no job in the PowerShell hook.
  The hook still starts the process as a .NET `Process`,
  reads its standard output and holds and closes the design's pipe.
  `cosca` provides no pipe watcher,
  so the program or supervisor must watch the pipe and drop the `Child` or `Job`,
  or call `kill_tree`,
  when the pipe closes.
- Program,
  documented child path:
  use `Command::contain()` and `spawn`,
  keep the `Child` (and its job handle) alive,
  watch the pipe,
  and on pipe close kill or drop the child.
  With the accepted design's worker started directly by the hook,
  this path requires a supervisor or re-exec launcher process to spawn the worker as its child.
- Program,
  `Job::assign` path:
  construct the child process suspended,
  call `Job::assign` with its handle,
  then resume it,
  watch the pipe,
  and drop or kill the `Job` on pipe close.
- How worker and descendants join:
  the root is created `CREATE_SUSPENDED`,
  assigned to the job before it executes,
  and then resumed;
  descendants created by the root inherit the job by Windows job inheritance.
  No breakaway flags are set by the job setup.
  `Command::breakaway_from_job` exists as an explicit opt-out and is refused together with
  `contain()` (`src/command/flags.rs:197-207`,
  `src/command.rs:913-941`).

## When the PowerShell host exits or is killed

- The job handle lives in the process using `cosca` (the supervisor for `Command::contain`,
  or the worker if it used `Job::assign`).
  If the PowerShell host exits or is killed,
  the design's pipe closes;
  that process must notice
  and drop the `Child`/`Job` or call `kill_tree`/`send_kill_tree`.
- If that owning process is killed abruptly,
  the kernel closes its job handle;
  with `KILL_ON_JOB_CLOSE` set,
  closing the last job handle terminates every process in the job
  and its child jobs.
- If the owning process is killed between `CreateProcessW` and the assignment call,
  the child is still suspended because the spawn adds `CREATE_SUSPENDED`,
  but it is outside the job.
  `cosca` has no `PROC_THREAD_ATTRIBUTE_JOB_LIST` creation-time enrollment path;
  the window follows from the source order at `src/child/spawn.rs:690-698` and `src/containment/dispatch.rs:2031-2063`.
- No runtime test of host kill or prompt-end pipe close ran in this report;
  this section rests on the source and on documented Windows job-object behaviour.

## What it would add beyond the job object

- `cosca` is a large cross-platform subprocess management library:
  spawning,
  stdio,
  process trees,
  stable process identity,
  elevation and stopping,
  with a `tokio` mirror behind a feature flag and serializable identities behind `serde`
  (`README.md:3-9`,
  `src/lib.rs:1-160`).
- It is not a security sandbox:
  `src/containment.rs:13-20` says "This is NOT a security sandbox:
  a determined child escapes every mechanism".
- It adds cross-platform implementation surface:
  Linux cgroup v2 leaves,
  Unix process groups and sessions,
  macOS inherited-fd markers,
  tree walks,
  ptrace-based tests,
  elevation through `sudo`/`doas`/`pkexec`/`osascript`/Windows `ShellExecuteEx`/`runas`,
  identity persistence and Windows console/WM_CLOSE stopping.
  Relevant source files:
  `src/containment/cgroup.rs`,
  `src/containment/unix/group.rs`,
  `src/containment/fdmarker.rs`,
  `src/containment/windows.rs`,
  `src/elevation.rs`,
  `src/identity.rs`,
  `src/stop.rs`.
- On Windows,
  Ctrl+C stop through `cosca` can start the shipped `cosca-ctrl-proxy` helper
  process and requires `cosca::init_helpers()` at program start
  (`README.md:26`,
  `src/stop.rs:123-145`).
  This is separate from the job-object path and only applies if the program uses the stop APIs.
- Async runtime:
  optional only.
  The default build is synchronous;
  `tokio` is an optional dependency behind the `tokio` feature
  (`Cargo.toml:44-48,56-61`).
- Supervisor process:
  required for the documented `Command::contain()` path when the hook starts the worker directly,
  as recorded under `Can it contain the caller itself or only children it starts`.
- Source size:
  `src` has 576 files and 223,146 lines by `wc -l`,
  including many in-tree test modules and the `cosca-path` test helper module;
  the Windows job implementation alone is 2,675 lines in
  `src/containment/windows.rs` plus 150 lines in `src/containment/job.rs`.
  crates.io reports 152,287 code lines and 6,448 comment lines in 532 files.
- Direct runtime dependencies of the published package
  (`published Cargo.toml:68-97,125-247`;
  `cosca Cargo.toml:44-63,143-196`):
  - always:
    `thiserror` 2,
    `log` 0.4,
    `zeroize` 1,
    `backon` `=1.6.0` with default features disabled;
  - optional:
    `serde` 1 with `derive` behind `serde`,
    `tokio` 1 with `process`,
    `rt`,
    `io-util`,
    `macros`,
    `net`,
    `sync` and `time` behind `tokio`;
  - Windows target:
    `libc` 0.2 and `windows` 0.62 with a broad feature list including `Win32_System_JobObjects`,
    `Win32_System_Threading`,
    `Win32_Security`,
    `Win32_System_IO`,
    `Win32_System_Console`,
    `Win32_System_Diagnostics_ToolHelp`,
    `Win32_System_Registry`,
    `Win32_UI_Shell` and `Win32_UI_WindowsAndMessaging`;
  - Unix target:
    `libc` 0.2.191,
    `nix` 0.31,
    `rustix` 1,
    `getrandom` 0.4;
  - Linux target adds `event-listener` 5 and extra `rustix` features;
  - macOS target adds `mach2` 0.7 and `exacl` 0.13.
- Dev-only dependencies `tempfile`,
  `dotenvy`,
  `serde_json`,
  `tokio`,
  `skuld`,
  `shared_child`,
  `static_assertions`,
  and extra Windows features are not runtime dependencies.
  `skuld` is the same-author test harness;
  `cosca-path` is a workspace member,
  not a runtime dependency of `cosca`.
- Published package has no build script:
  `build = false` and `include = ["/src", "/README.md", "/LICENSE"]`
  (`published Cargo.toml:17-22`);
  the repository `build.rs` is excluded and only passes MSVC link arguments for the test binary `cosca_testbin_cwd`.
  No lifecycle script,
  prebuilt artifact,
  Wasm module or downloaded binary was found.
- Repository catalog fit:
  `rust-catalog.toml` has entries for `getrandom`,
  `libc`,
  `rustix`,
  `serde`,
  `tokio` and `windows = ">=0.101.0"`,
  but no entries for `thiserror`,
  `log`,
  `zeroize`,
  `backon`,
  `nix`,
  `event-listener`,
  `mach2`,
  `exacl` or `cosca`.
  `cosca` requires `windows` 0.62,
  below the catalog floor `>=0.101.0`,
  so a dependency would add packages outside the catalog and a second `windows` version.
  `cosca` is not in `package/async-prompt/cli/Cargo.lock`.

## License, provenance, maintenance, tests and CI

- License:
  `Apache-2.0` in the workspace manifest (`Cargo.toml:20-25`),
  the published manifest (`published Cargo.toml:42`) and the crates.io version metadata;
  `LICENSE` is the 202-line Apache License 2.0 text and is included in the published package.
  This passes H4 license compatibility with `LGPL-3.0-or-later`.
- Provenance:
  crates.io `cosca` `0.11.0` was published 2026-12-11T05:02:43Z with trusted publishing data provider `github`,
  repository `bindreams/cosca`,
  run id `48717640985` and commit `4dee60accc7b1b5ecc7df9148f3d723156f8f62d`;
  tag `v0.11.0` points to that commit and GitHub release `v0.11.0` was published 2026-12-11T05:02:47Z.
  `.github/workflows/publish-release.yaml:1-165` publishes with `id-token: write`,
  `rust-lang/crates-io-auth-action` and `cargo publish --locked`.
- Repository metadata at access:
  created 2026-06-20,
  not archived,
  default branch `main`,
  last push 2026-12-19T16:59:12Z,
  0 stars,
  0 forks,
  provider open-issues count 132,
  repository description `Unified cross-platform subprocess management for Rust: ...`.
- Branch and release state:
  `main` head is `2f170588feca` dated 2026-12-11T15:31:10Z;
  the `azhukova/dev` branch head is `f2bd54458df5` dated 2026-12-18T23:14:31Z,
  and the sampled merged pull requests target `azhukova/dev`.
  Latest GitHub release is `v0.11.0` (2026-12-11);
  crates.io shows 11 versions from 2026-07-31 to `0.11.0`,
  with versions `0.7.0`,
  `0.8.0`,
  `0.9.0`,
  `0.10.0` and `0.11.0` between November 9 and December 11.
  No `CHANGELOG` file was found in the repository;
  releases are GitHub releases and commit messages.
  Merges after December 11 are on the development branch and not yet on `main` or in a release.
- Maintenance sample:
  the 10 most recently updated issues and the 10 most recently updated pull requests were
  inspected through the GitHub API on 2026-12-20;
  the repository has 369 issues and 756 pull requests in its history by search counts.
  - Issues by most recent update:
    `632` (renovate Dependency Dashboard,
    open),
    `1124` (macOS stdio pipe heredity bug,
    open),
    `1052` (Windows trailing-separator path report,
    closed),
    `1102` (Linux fork page-table performance,
    open),
    `1125` (public spawn lock,
    open),
    `94` (Windows executed-image pinning,
    open),
    `1094` (public `Env` type,
    open),
    `15` (system-wide process enumeration,
    open),
    `20` (file-holder query,
    open),
    `1092` (work-done-twice audit,
    open).
    Every sampled issue was created by `bindreams` except `632` by `renovate[bot]`;
    every sampled issue comment was by `bindreams`,
    including 37 comments on `1092`.
    No external reporter or external commenter appeared in the sample.
  - Pull requests by most recent update:
    `702`,
    `630`,
    `645` and `1039` are open renovate bot dependency updates;
    `1123`,
    `1122`,
    `1120`,
    `1121`,
    `1117` and `1116` are merged pull requests authored by `bindreams`,
    all targeting `azhukova/dev`,
    with zero review comments and zero issue comments in the API data.
    Their merge delays range from under an hour to about six days
    (`1117` opened 2026-12-12T02:27Z and merged 2026-12-18T04:43Z;
    `1123`,
    `1122`,
    `1120`,
    `1121` and `1116` merged within hours).
  - Maintainer concentration:
    one maintainer account `bindreams` supplies the commits,
    the sampled issues and the sampled merged pull requests;
    `renovate[bot]` supplies dependency pull requests.
- Tests:
  `tests/windows_job_object.rs` exercises the public `cosca::Job` end to end on Windows with a real root,
  a child spawned by that root after resume and a grandchild:
  `kill_tree_reaps_every_descendant`,
  `send_kill_tree_terminates_every_descendant`,
  `disarm_leaves_every_descendant_running`,
  and `dropping_a_live_job_reaps_every_descendant`
  (`tests/windows_job_object.rs:1-13,142-231`).
  `tests/windows_suspended.rs` exercises suspended contained children,
  parent death,
  breakaway rules,
  nesting and detached children on Windows;
  `tests/windows_breakaway.rs` and `tests/windows_creation_flags.rs` cover creation flags and breakaway;
  `src/containment/windows_tests.rs` covers create,
  set-limit,
  assign,
  disarm,
  kill and query failures.
  The lib and integration targets use the custom `skuld` harness,
  not libtest (`README.md:37-50`,
  `Cargo.toml:206-208`).
- CI:
  `.github/workflows/ci.yaml` has a lint job and a `test` matrix with Linux amd64 and arm64,
  macOS arm64 and amd64,
  Windows amd64 on `windows-latest` and Windows arm64 on `windows-11-arm` (`ci.yaml:95-150`);
  the matrix runs `cargo build --locked`,
  builds and runs `cargo nextest` with `--locked`,
  runs `pty`,
  `tokio` and `serde` feature builds and tests,
  release library tests,
  doctests,
  clippy and doc platform hooks,
  and `cosca-path` tests.
  `windows_job_object` is not in the off-by-default test groups list
  (`.github/test-group-defaults.env`),
  so the default Windows test run contains it.
  `test-path-old-windows` also runs `cosca-path` tests on `windows-2022`.
  `.github/workflows/windows-probes.yaml` runs path-resolution and ShellExecuteEx probes weekly
  and on dispatch on `windows-latest` and `windows-11-arm`.
  No fuzz or mutation target,
  and no `proptest` or `quickcheck` dependency,
  was found in `.github/`,
  `prek.toml`,
  `Cargo.toml` or `Cargo.lock`;
  the crate does have a mutation-oriented test discipline in its test comments but no separate
  fuzzing or mutation workflow.
- Source quality:
  `Cargo.toml` enables `unsafe_op_in_unsafe_fn = "warn"`,
  clippy `all = warn` and `allow_attributes_without_reason = "deny"`,
  and requires a reason on every `#[allow]`
  (`Cargo.toml:30-38`);
  the Windows job module uses explicit `SAFETY` comments and checks every Win32 error path.
  The crate is large and contains many cross-platform,
  privilege and console subsystems beyond the single job-object responsibility.

## Outcome and reason

- Hard-gate outcome:
  no screening hard gate failed;
  `cosca` is hard-gate confirmed and becomes a finalist for the Windows guest validation task.
- Deciding evidence:
  it is a Rust library crate the program can depend on;
  its Windows production source creates a job with `CreateJobObjectW`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` with `SetInformationJobObject`,
  assigns a process with `AssignProcessToJobObject`,
  and closes the job handle on `Drop`,
  which is the kernel-enforced tree termination required by H1 and H2 on Windows x86-64;
  the child is spawned suspended and assigned before resume,
  closing the child-run-before-assignment race on its documented path;
  the license is Apache-2.0,
  the published checksum and `.cargo_vcs_info` map to the public tag commit,
  the published package has no build script or prebuilt artifact,
  and Windows x64 tests and CI cover job creation,
  assignment,
  kill and drop.
- Recorded for validation and scoring,
  not as a hard-gate failure:
  the crate cannot adopt the already-running worker through a documented API;
  its documented `Command::contain()` path needs a supervisor or re-exec process,
  which is an extra process and a design change for the owner under H5,
  while self-assignment through `Job::assign` with the current process handle is undocumented
  and untested;
  the crate offers no pipe watcher;
  no creation-time job-list enrollment exists,
  leaving the create-to-assignment suspended-orphan window if the owning process is killed in that interval;
  the direct dependency surface is broad,
  requires `windows` 0.62 below the repository catalog floor `>=0.101.0`,
  and several direct dependencies are absent from `rust-catalog.toml`;
  the source and test surface is very large for one job-object responsibility;
  the maintenance sample has a single maintainer account,
  self-authored issues and self-merged pull requests with no external review in the sample,
  and current development merges land on `azhukova/dev` after the last release rather than on
  `main` or in a published release.
- No candidate code was run:
  no build,
  test,
  binary,
  script,
  cargo command or Windows guest run of `cosca`;
  the external execution gate is not passed for this candidate.
  Finalist validation must pin the revision and checksum above,
  write its own execution manifest,
  and exercise the prompt cycle and host kill on Windows x86-64 in a disposable guest.
- No recommendation or score is made by this file.
