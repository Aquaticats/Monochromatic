# Targeted source evidence: `aster_forge_process` makes the Windows job object

Status:
agent-written on 2026-12-20 by the targeted-evidence run `pi-target-evidence-job-object-aster-forge-process-1`;
read-only against the candidate;
incomplete,
not approved by the owner,
not final.
No third-party code was built,
tested,
installed or run.
This file records evidence for one candidate named in
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md),
under `Serious alternatives after category screening`.
It records no score,
no ranking and no recommendation,
and it does not edit the vet report.
All claims below rest on repository source,
the published crate archive,
or GitHub and crates.io API responses read on 2026-12-20 from a Linux x86-64 host.
No runtime Windows behaviour was measured.

## Report metadata

- Candidate:
  `aster_forge_process` `0.1.0-alpha.4` on crates.io,
  source repository [`AsterCommunity/AsterForge`](https://github.com/AsterCommunity/AsterForge),
  repository clone HEAD commit `fc41999abd8f995cb6fcf653bd70ba13e81125a4`,
  published package VCS commit `da09ee6b6ae57baba3a423438305e927ea51e475`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell`,
  `How it is built` and `Not decided`.
- Started:
  2026-12-20T21:06:15-05:00.
- Last updated:
  2026-12-20T21:13:00-05:00.
- What was done and checked:
  cloned the repository at the recorded commit,
  downloaded the published `0.1.0-alpha.4` crate archive and verified its checksum,
  read the manifests,
  licence files,
  production source,
  tests,
  workspace lints,
  CI workflows,
  release tooling and changelog,
  and sampled GitHub issues,
  pull requests,
  commits,
  contributors and releases through the `gh` API.
  No candidate code was executed,
  and no Windows guest was started.
- What is open:
  Windows guest validation of job creation,
  suspended-child assignment,
  descendant inheritance,
  kill-on-close,
  host exit and host kill;
  the owner's decision on the extra supervisor or spawned-worker process
  and the Tokio async runtime the crate requires;
  resolution of the `0.1.0-alpha.4` published version against the unpublished `0.1.0-beta.1` repository manifest;
  finalist validation,
  scoring,
  sensitivity,
  ranking and the owner's choice.

## Candidate identity and provenance

- Published crate:
  `aster_forge_process` `0.1.0-alpha.4`,
  [crates.io](https://crates.io/crates/aster_forge_process/0.1.0-alpha.4),
  published 2026-11-21T10:04:54.493317Z,
  licence `MIT OR Apache-2.0`,
  `rust_version` `1.95.0`,
  checksum `9f9dad14962b4e7d802a0bdb246d7f35b9f8c484f1f2536e8be537113c154348`.
- Published archive check:
  `https://static.crates.io/crates/aster_forge_process/aster_forge_process-0.1.0-alpha.4.crate`
  was downloaded and its SHA-256 recomputed as `9f9dad14962b4e7d802a0bdb246d7f35b9f8c484f1f2536e8be537113c154348`,
  matching the crates.io checksum.
  The archive's `.cargo_vcs_info.json` records `git.sha1 = "da09ee6b6ae57baba3a423438305e927ea51e475"`
  and `path_in_vcs = "crates/aster_forge_process"`.
- Repository clone:
  made with `gh repo clone AsterCommunity/AsterForge <scratch>/aster-forge-repo -- --depth 1`
  into the run's scratch folder;
  this document cites no scratch path.
  Clone HEAD:
  commit `fc41999abd8f995cb6fcf653bd70ba13e81125a4`,
  dated 2026-12-21T08:25:19+08:00,
  subject `refactor!: settle the R7 non_exhaustive keep-or-drop calls (#915) (#942)`,
  the same commit the vet report records for category screening.
  Access date:
  2026-12-20 local time.
- Version discrepancy:
  the repository manifest at clone HEAD declares `version = "0.1.0-beta.1"`
  (`crates/aster_forge_process/Cargo.toml:3`),
  while crates.io has no `0.1.0-beta.1` and reports `max_version = "0.1.0-alpha.4"`
  with only `alpha.1` to `alpha.4` published.
  The repository commit subject for PR 363 says
  `chore(release): unify all published crates at 0.1.0-beta.1 and upgrade dependencies`,
  and open release PR 374 lists `aster_forge_process 0.1.0-beta.1`.
  The published `0.1.0-alpha.4` archive and the cloned repository HEAD both contain the job-object creation,
  kill-on-close and assignment sequence cited in this file;
  the surrounding error,
  lint and Unix code differs.
  A crates.io consumer today gets `0.1.0-alpha.4`,
  with `process-wrap` `10.0.1` and `windows` `0.62.2`;
  the repository HEAD manifest uses `process-wrap` `11.1.0` and `windows` `0.101.0`.
- Repository metadata:
  created 2026-06-24T03:31:32Z,
  not archived,
  not disabled,
  default branch `master`,
  pushed 2026-12-21T01:16:42Z,
  nine stars,
  six forks,
  `open_issues_count` 37 as returned by GitHub,
  which counts issues and pull requests together.
  GitHub API returned no releases and no tags for the repository.
- Repository layout:
  workspace root `Cargo.toml:3-40` lists 36 members including `crates/aster_forge_process`;
  the candidate is the workspace library crate `crates/aster_forge_process/Cargo.toml:1-62`,
  `publish = true`,
  with public types in `src/lib.rs` and a private `platform` module.
- Licence files:
  `LICENSE-MIT` and `LICENSE-APACHE` are present at the repository root;
  workspace `Cargo.toml:44-48` declares `license = "MIT OR Apache-2.0"`.

## Licence and dependency surface

### Licence

- Workspace manifest:
  `Cargo.toml:44-48` sets `license = "MIT OR Apache-2.0"`,
  and the crate inherits it with `license.workspace = true`
  (`crates/aster_forge_process/Cargo.toml:6`).
- Published crate:
  crates.io reports `MIT OR Apache-2.0`
  for every published version,
  and the normalized archive `Cargo.toml:32` also declares `license = "MIT OR Apache-2.0"`.
- Repository licence files:
  `LICENSE-MIT` and `LICENSE-APACHE` are both present.
- Compatibility:
  MIT and Apache-2.0 are permissive licences compatible with a consumer
  under `LGPL-3.0-or-later` when used as a dependency.
- Repository policy observation:
  AsterForge's own `deny.toml:34-50` allows MIT and Apache-2.0
  and rejects GPL-family licences for its own distribution;
  this is the candidate's policy,
  not a restriction on the consumer.
  The repository `SECURITY.md:7` says no tagged release has been published yet,
  while crates.io carries `0.1.0-alpha.*` prereleases.

### Direct dependencies

Published `0.1.0-alpha.4` normalized manifest `Cargo.toml:44-93`:

- `process-wrap` `10.0.1`,
  `default-features = false`,
  features `tokio1`,
  `process-group`,
  `job-object`,
  `kill-on-drop`.
- `tokio` `1`,
  features `macros`,
  `rt-multi-thread`,
  `time`,
  `io-util`,
  `process`,
  `sync`.
- `tokio-util` `0.7`.
- target `cfg(unix)`:
  `libc` `0.2`.
- target `cfg(windows)`:
  `windows` `0.62.2`,
  `default-features = false`,
  features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
- dev dependencies:
  `libc` `0.2` and `tokio` `1` with `macros`,
  `rt-multi-thread`,
  `time`.

Repository HEAD `0.1.0-beta.1` manifest `crates/aster_forge_process/Cargo.toml:32-54`:

- `process-wrap.workspace = true`,
  resolved to `11.1.0` in `Cargo.lock`,
  `default-features = false`,
  features `tokio1`,
  `process-group`,
  `job-object`,
  `kill-on-drop` (`Cargo.toml:31-33` in the workspace manifest).
- `thiserror.workspace = true`,
  resolved to `2.0.21`.
- `tokio` workspace dependency with features `io-util`,
  `process`,
  `sync`,
  `time`,
  resolved to `1.54.2` with workspace features `macros`,
  `rt-multi-thread`,
  `time`.
- `tokio-util.workspace = true`,
  resolved to `0.7.20`.
- target `cfg(unix)`:
  `rustix` `1.1.6` with `fs` and `process`.
- target `cfg(windows)`:
  `windows` `0.101.0`,
  `default-features = false`,
  features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
- dev dependencies:
  `libc` `0.2` and `tokio` with `rt-multi-thread` and `test-util`.
- Workspace lints are applied with `[lints] workspace = true`.

### Transitive dependency tree and build artifacts

- Published archive `Cargo.lock` resolves 47 version-qualified packages across all targets and dev edges,
  including `futures` and its sub-crates,
  `indexmap`,
  `nix`,
  `tokio`,
  `tokio-macros`,
  `tokio-util`,
  `windows` `0.62.2` and its `windows-*` crates,
  `windows-sys` `0.61.2`,
  `libc`,
  `mio`,
  `signal-hook-registry`,
  `bytes`,
  `pin-project-lite`,
  `proc-macro2`,
  `quote`,
  `syn`,
  `hashbrown`,
  `equivalent`,
  `slab`,
  `wasi` and `errno`.
  The resolved list is kept in `keep/alpha4-transitive.txt`.
- Repository workspace `Cargo.lock` resolves 69 version-qualified packages reachable from `aster_forge_process`,
  adding `thiserror` and `thiserror-impl`,
  `rustix`,
  `linux-raw-sys`,
  `parking_lot`,
  `lock_api`,
  `parking_lot_core`,
  `redox_syscall`,
  `smallvec`,
  `serde`,
  `serde_core`,
  `serde_derive`,
  `allocator-api2`,
  `foldhash`,
  `autocfg`,
  `memoffset`,
  `socket2`,
  `log` and `bitflags` alongside the `process-wrap` and `windows` trees.
  The workspace lock includes edges for all workspace features and platform targets,
  so it is an upper bound for this crate alone.
  The resolved list is kept in `keep/beta1-transitive.txt`.
- Same-author dependencies:
  none found in either resolved tree;
  every package named besides `aster_forge_process` is an upstream crate,
  not an AsterCommunity package.
- Lifecycle and generated artifacts:
  the crate has no `build.rs`;
  the manifests have no `build =` setting;
  no lifecycle script,
  Wasm target,
  generated source or downloaded binary artifact was found in the crate.
- Native boundary:
  the crate compiles Rust source with Win32 FFI through `windows` on Windows and `rustix` plus `process-wrap` on Unix;
  no prebuilt native binary is shipped.
- Repository catalog fit:
  `rust-catalog.toml` already holds `tokio = ">=1.54.2"`,
  `windows = ">=0.101.0"` and `libc = ">=0.2.191"`,
  and `package/async-prompt/cli/Cargo.toml`'s standalone catalog holds `rustix = ">=1.1.6"`.
  `rust-catalog.toml` has no entry for `process-wrap`,
  `thiserror` or `tokio-util`,
  and neither `aster_forge_process` nor `process-wrap` is in it.
  Adding the crate would require catalog entries and `file-enforcer` sync.
  The published `0.1.0-alpha.4` would pull `windows` `0.62.2`,
  below the repository catalog floor `0.101.0`;
  the reproduced HEAD `0.1.0-beta.1` would use `windows` `0.101.0`.

## Production source

### Windows job creation, kill-on-close and assignment

The job-object path is `crates/aster_forge_process/src/platform/windows.rs`.
The crate writes its own `JobObject` wrapper around the child process handle;
it depends on `process-wrap`'s `CommandWrap`,
`ChildWrapper` and `KillOnDrop`,
but does not delegate job creation to `process-wrap`'s `JobObject`.

```rust
// aster-forge-repo@fc41999abd8f:crates/aster_forge_process/src/platform/windows.rs:66-104
impl CommandWrapper for JobObject {
    fn pre_spawn(&mut self, command: &mut Command, _core: &CommandWrap) -> io::Result<()> {
        command.creation_flags(CREATE_SUSPENDED.0);
        Ok(())
    }

    fn wrap_child(
        &mut self,
        child: Box<dyn ChildWrapper>,
        _core: &CommandWrap,
    ) -> io::Result<Box<dyn ChildWrapper>> {
        let process = child
            .process_handle()
            .map(|h| HANDLE(h.as_raw_handle()))
            .ok_or_else(|| io::Error::other("child process handle unavailable"))?;
        // SAFETY: no name or security attributes are supplied; ownership is transferred to OwnedHandle.
        let job = OwnedHandle(unsafe { CreateJobObjectW(None, None) }.map_err(io::Error::other)?);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let limits_size =
            u32::try_from(std::mem::size_of_val(&limits)).map_err(io::Error::other)?;
        // SAFETY: limits is initialized and passed with its exact size.
        unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                limits_size,
            )
        }
        .map_err(io::Error::other)?;
        // SAFETY: both process and job handles are live for this synchronous call.
        unsafe { AssignProcessToJobObject(job.0, process) }.map_err(io::Error::other)?;
        let pid = child
            .id()
            .ok_or_else(|| io::Error::other("child process ID unavailable"))?;
        resume_process(pid)?;
        Ok(Box::new(JobChild { child, job }))
    }
}
```

- Creates the job with `CreateJobObjectW(None, None)` at `windows.rs:82`,
  a non-inheritable anonymous handle.
- Sets only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` at `windows.rs:83-96`
  through `SetInformationJobObject` with `JobObjectExtendedLimitInformation`.
  No breakaway,
  UI,
  CPU,
  memory or other job limit flag is set.
- Assigns the spawned child's process handle with `AssignProcessToJobObject(job.0, process)` at `windows.rs:98`
  before resuming it.
- Suspends the child in `pre_spawn` with `CREATE_SUSPENDED` at `windows.rs:67-69`,
  then resumes the child's thread after assignment through `resume_process(pid)` at `windows.rs:99-102`.
- `resume_process` at `windows.rs:216-253` takes a system-wide `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)`,
  enumerates every thread with `Thread32First` and `Thread32Next`,
  opens the thread when `th32OwnerProcessID == pid`,
  and calls `ResumeThread`;
  all snapshot and thread handles close through `OwnedHandle` on every exit path.
- The published `0.1.0-alpha.4` archive has the same sequence at
  `src/platform/windows.rs:56-94` and the same `resume_process` at lines 210-247.
- `spawn` at `windows.rs:143-165` builds `CommandWrap::with_new(&spec.program, ...)`,
  wraps `KillOnDrop`,
  then wraps this `JobObject`,
  and spawns through `wrapped.spawn()`.
  `pre_spawn` and `wrap_child` therefore run around a newly spawned `tokio::process::Command`.

### Process joining, termination and cleanup

- Descendants join the job by default through Windows child inheritance
  because no breakaway limit flag is set;
  `git` and its children inherit the job when they are created with `CreateProcess`.
- `JobChild` holds `OwnedHandle(HANDLE)` for the job
  (`windows.rs:107-112`),
  so the handle stays open until `JobChild` drops.
- `Drop for OwnedHandle` at `windows.rs:49-59` calls `CloseHandle` exactly once;
  a close failure is ignored because drop has no caller to report to.
- `JobChild::start_kill` at `windows.rs:127-130` calls `TerminateJobObject(self.job.0, 1)`.
- `JobChild::wait` at `windows.rs:131-139` waits for the direct child,
  then calls `wait_job_empty`.
- `wait_job_empty` at `windows.rs:190-212` polls `QueryInformationJobObject` with `JobObjectBasicAccountingInformation`
  until `accounting.ActiveProcesses == 0`,
  sleeping 10 ms between polls.
- `ProcessTree` at `src/platform.rs:20-45` wraps the spawned child and calls the backend's `spawn`,
  `start_kill`,
  `wait_direct` and `wait_tree`.
  `Drop for ProcessTree` at `src/platform.rs:49-57` calls `start_kill`,
  so dropping the tree requests job termination.
- `run` at `src/lib.rs:156-255` spawns through `ProcessTree::spawn(&spec)` at line 176,
  waits for the direct child and captures pipes under `spec.timeout`,
  then calls `child.start_kill()` at line 245
  and `cleanup(&mut child, direct_child)` at line 246.
- `cleanup` and `bounded_cleanup` at `src/lib.rs:268-291` bound direct-child reaping and the tree barrier with one
  `CLEANUP_BUDGET` of 2 seconds (`src/lib.rs:146-149`).
  When the budget expires,
  `run` returns with `cleanup_error` set to an `io::ErrorKind::TimedOut` error.

### Whether it can contain the caller itself or only children it starts

It can contain only children it starts itself.
The public API exposes `ProcessStream`,
`ProcessSpec`,
`CapturedOutput`,
`ProcessFailure`,
`ProcessOutcome` and `run` (`src/lib.rs:40,49,95,109,130,156`).
`ProcessSpec` holds a program path,
arguments,
stdin bytes,
timeout,
output limits,
clear-environment flag and environment additions
(`src/lib.rs:49-66`);
`run` calls `ProcessTree::spawn(&spec)` at `src/lib.rs:176`,
and the Windows `spawn` calls `CommandWrap::with_new(&spec.program, ...)`
at `windows.rs:144` and `wrapped.spawn()` at `windows.rs:160`.
The `platform` module is private (`src/lib.rs:33-34`),
so no job handle,
`AssignProcessToJobObject` call or `ProcessTree` construction is public,
and there is no API that accepts a current-process handle,
a process ID or an existing child.
A caller therefore cannot put itself,
the PowerShell-started worker,
or an already-spawned child into the job.
Using the crate from the worker means the worker must become a supervisor
that spawns another process,
or re-exec itself with a hidden worker role,
through `aster_forge_process::run`.
The hook-started worker process remains outside the job.

### What it adds beyond the job object

- **An extra spawned process**:
  the job contains the child passed to `run`,
  not the caller.
  The accepted design starts one worker directly from the PowerShell hook
  and has no supervisor process,
  so this is an H5 design change for the owner.
- **A Tokio async runtime**:
  `run` is an `async fn` at `src/lib.rs:156`,
  the Windows backend uses `tokio::process::Command` at `windows.rs:17`,
  `tokio::time::timeout` at `src/lib.rs:196,284`,
  `tokio::time::sleep` at `windows.rs:210`,
  and `tokio_util::sync::CancellationToken` at `src/lib.rs:155,158`.
  `package/async-prompt/cli/Cargo.toml` currently depends on `rustix` and no async runtime or Tokio crate,
  so this adds a runtime and its dependency stack,
  including `process-wrap`,
  `tokio-util`,
  `windows` and,
  in the repository HEAD manifest,
  `thiserror`.
- **A process-lifecycle framework**:
  deadline,
  stdin writing,
  bounded stdout/stderr capture,
  per-chunk callback,
  cancellation token,
  direct-child status and a 2-second cleanup budget.
  The prompt worker would need an async runtime and a cancellation path;
  the crate does not watch the PowerShell pipe itself.
- **Not a sandbox**:
  no filesystem,
  network,
  credential,
  privilege,
  CPU or memory isolation is implemented.
  The job only sets kill-on-close and reports active-process count.
- **No PowerShell-host ownership**:
  the job handle lives in the Rust process that calls `run`,
  not in the PowerShell host.
  Closing the job and ending the tree on prompt end or PowerShell host exit
  depends on the caller watching the shell pipe and cancelling or exiting,
  as with the other program-made candidates.
  If the caller process is killed abruptly,
  its job handle closes and kill-on-close ends the job's processes.

### Host exit, kill and edge cases

- The job handle is owned by the Rust process that calls `run`;
  the PowerShell host does not hold it.
  When the PowerShell host exits or is killed,
  the design's pipe closes;
  the Rust supervisor must notice that and cancel or drop its `CancellationToken` or return from `run`.
  No source in this crate watches the shell pipe.
- If the supervisor process itself is killed abruptly,
  the kernel closes its job handle;
  with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set,
  closing the last handle terminates the assigned processes and child jobs.
  This rests on documented Windows close behaviour and was not run here.
- Create-to-assignment window:
  the child is spawned with `CREATE_SUSPENDED` before `wrap_child` creates the job and assigns the child
  (`windows.rs:67-98`).
  If the supervisor dies or exits between `wrapped.spawn()` returning
  and `AssignProcessToJobObject` completing,
  the suspended child is outside the job and is not ended by kill-on-close.
  The child cannot run while suspended,
  but it can remain as an orphaned suspended process.
  This is the same create-to-assignment class the vet report records for `process-wrap` issue 74.
- `run` calls `start_kill` again after normal completion at `src/lib.rs:245`,
  then runs the cleanup barrier;
  descendants still holding output pipes after the direct child exits
  are terminated and waited for under the 2-second budget.
- No source test covers killing the supervisor itself and observing kill-on-close of the child tree,
  or a host-kill path through the PowerShell pipe.

## Tests and CI

### Upstream tests

- `src/tests.rs` (277 lines):
  in-memory tests shared with Miri,
  covering capture draining past limits and callback retention,
  partial output and read failure,
  missing or empty output,
  stdin short writes and shutdown failures,
  preflight cancellation and zero deadline without spawning,
  and fixed `ProcessFailure` text with the I/O error kept as `source()`.
- `src/tests/cleanup.rs` (94 lines):
  paused-clock tests of the shared cleanup budget,
  plus Unix real-child tests that the direct wait and live process group are bounded by the budget.
- `src/platform/tests.rs` (56 lines):
  exercises the unsafe wrapper traversal with terminal and nested non-native `ChildWrapper` implementations.
- `src/platform/unix/tests.rs` (189 lines):
  PID range validation,
  ESRCH kill mapping,
  and native Unix process-group reaping tests.
- `tests/process.rs` (483 lines):
  a `harness = false` integration binary using a real child process.
  It covers stdin/stdio echo,
  output limits and truncation,
  environment clearing and inheritance,
  debug-output redaction,
  cancellation before start,
  zero deadline,
  missing program,
  cancellation and timeout tree shutdown,
  orphan exit with pipe-holding descendants,
  and a dropped `run` future.
  On Windows its liveness probe invokes `tasklist`
  (`tests/process.rs:475-483`).
- Not found in the crate:
  a unit test of the Windows job-object limit flags or assignment call,
  a test that kills the supervisor process and checks kill-on-close,
  a test of nested jobs,
  a test of the PowerShell host/pipe boundary,
  fuzz targets,
  mutation targets,
  proptest targets,
  or a property-test harness.
  The repository has Miri for this crate and an XML fuzz harness elsewhere,
  but no fuzz or mutation target for `aster_forge_process`.
- The crate's declared test sets in `crates/aster_forge_process/Cargo.toml:19-30`:
  - `platform`:
    `os = ["linux", "macos", "windows"]`,
    `toolchain = "msrv"`,
    `checks = ["test", "clippy"]`;
  - `miri`:
    `script = "scripts/test-process-miri.sh"`,
    `toolchain = "nightly"`.

### CI

- `.github/workflows/rust.yml` is the push and pull-request entry point.
  It runs change detection,
  a quality job
  (`cargo fmt --all -- --check`,
  workspace policy scripts),
  `rust-crate-tests.yml` with a matrix from the crate test plans,
  a service-template job,
  and required `Rust CI` gate.
- `.github/workflows/rust-crate-tests.yml:24-75` runs each matrix row on `${{ matrix.runner }}`
  with `uv run --locked scripts/ci/crate-test-plan.py --run "$PACKAGE" "$SET"`.
- `scripts/ci/crate-test-plan.py:57` maps `windows` to `windows-latest`;
  the crate's `platform` set therefore triggers a Windows x64 test and clippy job on the MSRV toolchain `1.95.0`.
- `scripts/test-process-miri.sh:11-12` runs `cargo +"$toolchain" miri test --locked -p aster_forge_process --lib`
  and fails on a zero-test result.
- `.github/workflows/rust-full.yml:24,52-93` is the weekly and manual full validation workflow.
  It runs workspace coverage with `cargo llvm-cov`,
  generates an HTML report,
  summarizes and uploads coverage to Codecov and as a workflow artifact.
  That coverage run is not the per-pull-request quality job.
- No published coverage report URL was found in the repository or metadata;
  only the workflow upload step was read.

## Source quality

- Production source:
  four files and 765 lines by `wc -l`:
  `src/lib.rs` 350,
  `src/platform.rs` 58,
  `src/platform/windows.rs` 253,
  `src/platform/unix.rs` 104.
  Test source:
  five files and 1,099 lines by `wc -l`
  (`src/tests.rs` 277,
  `src/tests/cleanup.rs` 94,
  `src/platform/tests.rs` 56,
  `src/platform/unix/tests.rs` 189,
  `tests/process.rs` 483).
- Public surface:
  the `platform` module is private;
  the public API is the small set of types and one `run` function in `src/lib.rs`,
  with TSDoc-style doc comments and `missing_docs = "warn"`.
- Lint policy:
  workspace `Cargo.toml:56-91` denies `unsafe_code`,
  `unsafe_op_in_unsafe_fn`,
  `allow_attributes`,
  `allow_attributes_without_reason`,
  `cast_possible_truncation`,
  `cast_sign_loss`,
  `dbg_macro`,
  `error_impl_error`,
  `multiple_unsafe_ops_per_block`,
  `print_stderr`,
  `print_stdout`,
  `undocumented_unsafe_blocks`,
  `arithmetic_side_effects`,
  `indexing_slicing`,
  `string_slice`,
  `exit`,
  `future_not_send`,
  `iter_over_hash_type`,
  `let_underscore_future`,
  `let_underscore_must_use`,
  `map_err_ignore`,
  `significant_drop_in_scrutinee`,
  `unused_result_ok` and `wildcard_enum_match_arm`,
  with Clippy pedantic at warn.
  `src/lib.rs:10-20` also denies `unwrap_used`,
  `unreachable`,
  `expect_used`,
  `panic`,
  `unimplemented` and `todo` outside tests.
- Unsafe boundaries:
  `src/lib.rs` has no `unsafe` block.
  `src/platform/windows.rs:2-5` has a file-level `expect(unsafe_code)` with a reason naming Win32 FFI,
  manual `Send`/`Sync` for `OwnedHandle`,
  and `process-wrap`'s `try_inner_child_mut`.
  Every `unsafe` call in `windows.rs` has a SAFETY comment.
  `src/platform/unix.rs:2-5` has a file-level `expect(unsafe_code)`
  for `try_inner_child_mut`.
  `OwnedHandle` is the only handle wrapper and closes on every exit path.
- Error propagation:
  `ProcessFailure` uses `thiserror` with fixed display text and keeps `io::Error` as `source()`;
  handle creation,
  limit setting,
  assignment,
  resume,
  thread enumeration and job queries map to `io::Error`.
  `resume_process` closes snapshot and thread handles through `OwnedHandle` on failures.
  `run` reports kill and cleanup failures in `cleanup_error`.
- Generated code and parser boundaries:
  no generated source,
  no parser,
  no escaping or serialization boundary and no Wasm in this crate.
- Unreachable-state handling:
  terminal or nested non-native wrapper chains return an error
  (`src/platform/tests.rs`);
  missing process handle,
  missing PID and missing suspended thread return `io::Error`.
  `OwnedHandle` drop ignores a close error by design with a reason.

## Maintenance audit

### Repository, releases and publication

- Repository:
  created 2026-06-24T03:31:32Z,
  not archived,
  default branch `master`,
  last push 2026-12-21T01:16:42Z,
  nine stars,
  six forks,
  `open_issues_count` 37.
  GitHub API returned no releases and no tags.
  The repository's `SECURITY.md:7` says it has not published a tagged release
  and consumers track `master`;
  no security advisory text was found in repository metadata.
- crates.io:
  `aster_forge_process` first published 2026-11-16T12:59:57Z,
  four versions total,
  `alpha.1` and `alpha.2` yanked,
  `alpha.3` published 2026-11-16T17:49:31Z,
  `alpha.4` published 2026-11-21T10:04:54Z and still latest at access,
  downloads field 817,
  recent downloads 817.
- Repository version and release path:
  PR 363 `chore(release): unify all published crates at 0.1.0-beta.1 and upgrade dependencies`
  merged 2026-12-07 and commit `ea08353b17b3` set crate versions to `0.1.0-beta.1`.
  Open PR 374 `chore(release): publish versioned Forge crates` was created 2026-12-07T18:56:56Z,
  updated 2026-12-21T01:49:02Z,
  has 64 changed files,
  lists `aster_forge_process 0.1.0-beta.1`,
  has no reviews,
  and its readiness comment says `BLOCK: Current head requires a human approval`.
  No `0.1.0-beta.1` was published to crates.io at access.
  The repository changelog records crate changes after `alpha.4`,
  including the 2026-12-20 fix for #906 sharing the cleanup budget on Unix and Windows (`CHANGELOG.md` entry for
  `Process cleanup shares one deadline with the direct-child re-wait`).
  Maintenance merges therefore have not reached a published release after `alpha.4`;
  the release PR has waited since 2026-12-07.
- Crate commit history from GitHub API:
  15 commits touched `crates/aster_forge_process` between 2026-11-16 and 2026-12-20,
  all by `AptS-1547` or `AptS:1547`.
  The first commit is `feat(process): add bounded process lifecycle crate (#67)`,
  followed by `fix(process): guarantee owned tree cleanup before return (#68)`,
  Miri tests,
  dependency refresh,
  workspace lint and layout changes,
  the release-version commit,
  and `fix(process,metrics): bound cleanup re-wait and skip overflowing OTLP points (#905, #906) (#939)` on 2026-12-20.
- Contributors API:
  `AptS-1547` 732 contributions,
  `astercommunity-release-bot[bot]` 5,
  `AptS-0152` 3,
  `yuanshi233` 2.
  Maintenance concentration is one human maintainer plus release and automation bots.

### Issue sample

GitHub search for issues in `AsterCommunity/AsterForge` updated since 2025-12-20 returned `total_count` 414.
Because this exceeds 20,
the 10 most recently updated issues were inspected in order,
without cherry-picking:

- `#915` closed,
  authored by member `AptS-1547`,
  two comments (one CodeRabbit bot,
  one maintainer decision comment),
  labels and close by `AptS-1547`.
- `#937` closed,
  authored by `AptS-1547`,
  one CodeRabbit comment,
  labels and close by `AptS-1547`.
- `#914` closed,
  authored by `AptS-1547`,
  zero comments,
  labels and close by `AptS-1547`.
- `#913` closed,
  authored by `AptS-1547`,
  one CodeRabbit comment,
  labels and close by `AptS-1547`.
- `#925` closed,
  authored by `astercommunity-automation-bot`,
  five bot comments,
  labels and close by the automation bot.
- `#929` closed,
  authored by `astercommunity-automation-bot`,
  four bot comments,
  labels and close by the automation bot.
- `#871` closed,
  authored by `astercommunity-automation-bot`,
  twelve bot comments,
  labels and close by the automation bot.
- `#906` closed,
  authored by `AptS-1547`,
  one CodeRabbit comment,
  labels and close by `AptS-1547`.
  Its title is
  `process: the post-cancel cleanup re-wait has no deadline; an unkillable child can block run() forever after the caller already cancelled`.
  It was created 2026-12-20T07:17:12Z and closed 2026-12-20T19:51:29Z by PR 939.
- `#905` closed,
  authored by `AptS-1547`,
  zero comments,
  labels and close by `AptS-1547`.
- `#116` closed,
  authored by `astercommunity-automation-bot`,
  seventy-four bot comments,
  labels and close by the automation bot.

In this ten-issue sample,
the human member posted one visible comment (`#915`) and performed label and close actions on six issues;
the other four issues are automation-bot CI incident records with bot comments
and bot closures.
CodeRabbit labels and comments appear as automated review activity.
No independent human non-author comment was found in the sample.

### Pull request sample

GitHub search for pull requests in `AsterCommunity/AsterForge` updated since 2025-12-20 returned `total_count` 525.
Because this exceeds 20,
the 10 most recently updated pull requests were inspected in order:

- `#374` open,
  release bot author,
  three bot comments,
  zero reviews,
  blocked waiting for a human approval.
- `#942` merged by `AptS-1547` 2026-12-21T00:25:19Z,
  created 2026-12-21T00:16:18Z,
  three bot comments,
  zero reviews.
- `#941` merged by `AptS-1547` 2026-12-20T23:14:08Z,
  created 2026-12-20T23:13:59Z,
  one CodeRabbit comment,
  zero reviews.
- `#938` merged by `AptS-1547` 2026-12-20T23:06:38Z,
  created 2026-12-20T19:35:00Z,
  three bot comments,
  two reviews (CodeRabbit and author `AptS-1547`).
- `#940` merged by `AptS-1547` 2026-12-20T23:05:33Z,
  created 2026-12-20T19:44:58Z,
  three bot comments,
  zero reviews.
- `#939` merged by `AptS-1547` 2026-12-20T19:51:28Z,
  created 2026-12-20T19:36:35Z,
  two bot comments,
  zero reviews.
  This PR fixed the `aster_forge_process` cleanup deadline issue `#906`.
- `#936` merged by `AptS-1547` 2026-12-20T19:19:01Z,
  created 2026-12-20T19:07:29Z,
  three bot comments,
  zero reviews.
- `#931` merged by `AptS-1547` 2026-12-20T18:02:25Z,
  created 2026-12-20T16:09:05Z,
  five comments (three bot,
  two maintainer),
  ten reviews (three CodeRabbit,
  seven author self-comments).
- `#934` merged by `AptS-1547` 2026-12-20T18:01:07Z,
  created 2026-12-20T17:40:01Z,
  three bot comments,
  zero reviews.
- `#935` merged by `AptS-1547` 2026-12-20T17:52:50Z,
  created 2026-12-20T17:41:36Z,
  three bot comments,
  zero reviews.

In this ten-pull-request sample,
all nine merged pull requests were authored and merged by `AptS-1547` on the same day,
with merge latency from about nine seconds to about three and a half hours.
No independent human review appears:
reviews are CodeRabbit bot reviews and author self-comments.
No external human contributor pull request appears in the sample,
so no unreviewed external fix was observed.
The release PR `#374` is bot-authored and has no reviews.
Maintainer concentration in the sample is total for merges and close actions.

## Evidence records

- Candidate and exact version:
  `aster_forge_process` `0.1.0-alpha.4`,
  crates.io checksum `9f9dad14962b4e7d802a0bdb246d7f35b9f8c484f1f2536e8be537113c154348`,
  published package VCS commit `da09ee6b6ae57baba3a423438305e927ea51e475`;
  repository clone HEAD `fc41999abd8f995cb6fcf653bd70ba13e81125a4`,
  manifest version `0.1.0-beta.1`.
- Primary URLs and access date:
  <https://crates.io/crates/aster_forge_process/0.1.0-alpha.4>,
  <https://github.com/AsterCommunity/AsterForge/tree/fc41999abd8f995cb6fcf653bd70ba13e81125a4/crates/aster_forge_process>,
  <https://static.crates.io/crates/aster_forge_process/aster_forge_process-0.1.0-alpha.4.crate>;
  accessed 2026-12-20 local time.
- Clone and archive commands:
  - `gh repo clone AsterCommunity/AsterForge <scratch>/aster-forge-repo -- --depth 1` from the run scratch folder,
    exit 0,
    resulting HEAD `fc41999abd8f995cb6fcf653bd70ba13e81125a4`.
  - `curl -sSL -A 'monochromatic-vet-targeted-evidence' -o <scratch>/keep/aster_forge_process-0.1.0-alpha.4.crate https://static.crates.io/crates/aster_forge_process/aster_forge_process-0.1.0-alpha.4.crate`
    exit 0,
    SHA-256 matches the crates.io checksum.
  - `curl -sS -A 'monochromatic-vet-targeted-evidence' ... https://crates.io/api/v1/crates/aster_forge_process`
    and `/0.1.0-alpha.4/dependencies`,
    each exit 0;
    JSON kept in `keep/crates-aster_forge_process.json`
    and `keep/crate-deps-alpha4.json`.
  - `gh api` repository metadata,
    releases,
    tags,
    commits for `crates/aster_forge_process`,
    contributors,
    issue and pull-request search,
    and GraphQL issue/pull-request detail queries,
    each exit 0;
    kept records are in `keep/`.
  - `tar -xzf`,
    `diff -ru`,
    `sha256sum`,
    `wc -l`,
    `rg`,
    `nl` and Python read-only lockfile parsing were run on the clone,
    archive and API responses,
    with exit 0.
  - Two initial `systemd-run` calls were refused by the run guard
    because `RuntimeMaxSec` was missing,
    exit 77,
    before any clone or fetch ran;
    they were rerun with `RuntimeMaxSec` and succeeded.
- Environment boundaries:
  Linux `7.3.9-2-cachyos` x86-64 host,
  no container or VM,
  no Windows guest,
  no credential-bearing service or real home-directory mount was used
  for candidate inspection,
  and the clone and HTTP reads were read-only.
  No candidate code was built,
  tested,
  run or installed;
  no cargo command ran.
  Elapsed time was not recorded for these read-only commands;
  the systemd-run scopes carried `RuntimeMaxSec` deadlines of 60 to 120 seconds and exited 0.
- Outcome and reason:
  see section `Hard-gate outcome`.

## Hard-gate outcome

No screening hard gate failed at targeted source evidence.

- Category fit:
  pass.
  It is a Rust library crate with `src/lib.rs`,
  `publish = true`,
  and a crates.io package,
  and a Rust program can depend on it as a library.
- H1 worker and descendants end at prompt end and PowerShell host exit or kill:
  pass at source-mechanism level for the spawned child tree,
  pending Windows guest validation.
  The job sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assigns a suspended child before resuming it,
  sets no breakaway flags,
  terminates with `TerminateJobObject`,
  and closes the handle on drop.
  The caller supervises the spawned child and must watch the design pipe;
  if the supervisor is killed abruptly,
  its job handle closes and kill-on-close ends the job tree.
  The suspended-child create-to-assignment window is unclosed.
- H2 one job object ending its processes when closed:
  pass at source-mechanism level for the child passed to `run`
  and its descendants,
  not for the calling worker itself.
  The job is created per `run`,
  kill-on-close is set,
  and the child is assigned before it can execute;
  descendants inherit by default.
  The calling worker remains outside the job,
  so the accepted design's worker can be inside the job only by adding a supervisor or re-exec child process.
- H3 no process number stored,
  no job-control change,
  no inter-prompt process:
  pass at targeted source level.
  The library keeps the job handle in its own process only for the
  `run` lifetime and uses the child PID only to resume its thread;
  it does not store a process number in the shell or change shell job control.
  A per-prompt supervisor or child process is still an added process.
- H4 inspectable source,
  compatible licence and mapped provenance:
  pass.
  The source is public,
  the licence is `MIT OR Apache-2.0`,
  compatible with `LGPL-3.0-or-later`,
  both licence files are present,
  the published archive checksum matches crates.io,
  and `.cargo_vcs_info.json` maps the archive to commit `da09ee6b6ae57baba3a423438305e927ea51e475`.
  No prebuilt artifact is needed.
  The published `alpha.4` and repository HEAD `beta.1` versions differ in surrounding code and dependency versions,
  but both contain the same job-object creation,
  limit and assignment calls.
- H5 fit to the accepted design:
  recorded design change for the owner,
  not a hidden fit.
  The crate cannot assign the caller's own process and cannot adopt an existing child;
  it spawns a child through `run`.
  The worker would therefore need an extra supervisor or re-exec process,
  and it would adopt a Tokio runtime and `process-wrap` stack.
  This is the same supervisor-process class the vet report records as an open preference for `process-wrap`,
  `command-group` and `processkit`.
  The PowerShell hook still starts one process per prompt and holds the pipe.
- High-trust inspectability and security boundary:
  pass at targeted source level.
  The job path is 253 lines in one Windows file with documented unsafe blocks,
  no network or credential code,
  and a small public API.
  `unsafe_code` is denied workspace-wide with a justified file-level expectation,
  and the Windows path has no unrelated sandbox or credential surface.
- Required platform:
  pass at source level.
  Windows x86-64 is supported through `windows` and the crate declares
  a Windows test and clippy set in its crate test plan;
  the Unix backend compiles only on Unix.
- Reproducible validation path:
  pass at source level.
  The crate builds from source,
  the published archive carries a `Cargo.lock`,
  CI maps the declared Windows set to `windows-latest`,
  and the crate test plan includes tests and clippy on MSRV.
  No runtime validation ran in this task;
  Windows guest validation remains the next step.

Outcome:
hard-gate confirmed at targeted-source level and becomes a finalist
for the later Windows guest validation task,
with the supervisor or re-exec process design change,
the Tokio async runtime and `process-wrap` dependency stack,
the create-to-assignment suspended-child window,
the unpublished `0.1.0-beta.1` version against published `0.1.0-alpha.4`,
the missing Windows host-kill and kill-on-close supervisor tests,
and the single-maintainer maintenance sample recorded for validation and later scoring.
It is not validated by runtime evidence,
not scored,
not ranked and not recommended.
The project declares completion (rule `SGO`).
