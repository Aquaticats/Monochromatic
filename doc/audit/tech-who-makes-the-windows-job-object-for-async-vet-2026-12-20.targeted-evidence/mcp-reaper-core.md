# Targeted source evidence: mcp-reaper-core

Not final and not approved.
No candidate is scored or recommended in this file.
Written by the run `target-evidence-job-object-mcp-reaper-core-1`;
no second reviewer checked it.
Only the project declares work complete (rule `SGO`).

## Candidate and evidence record

- Candidate and version:
  `mcp-reaper-core` `0.2.0`,
  crates.io version checksum `42536007e1ca485854db47c4e1f20aaf0d57797a6e38283b494d4170a5c9a2ea`,
  published 2026-12-12T17:29:45Z,
  repository `https://github.com/thanhtrieunguyen/mcp-reaper`,
  tag `v0.2.0`,
  commit `7f4251880b7e4d5b94d6b256ef99ba987bfaf6c3`,
  commit date 2026-12-12T17:40:47Z.
- Discovery source and report context:
  found by the crates.io query `AssignProcessToJobObject`,
  recorded in the vet report
  [`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md)
  under section `mcp-reaper-core` and listed under `Serious alternatives after category screening`.
- Base category and overlays:
  inspectable open-source local technology;
  high-trust execution in a shell hook and prompt worker,
  native Win32 FFI boundary,
  multi-platform claim because the crate has Linux,
  macOS and Windows backends.
- Claim and decision relevance:
  whether a Rust program can depend on this crate as a library
  to put the async-prompt worker and every process it starts into one Windows job object
  that ends the tree when closed.
  This decides hard constraints H1 to H5 and criteria C1 to C7,
  and whether the candidate is hard-gate confirmed as a finalist or exits.
- Primary URL and sections:
  `https://github.com/thanhtrieunguyen/mcp-reaper/tree/v0.2.0`,
  `crates/mcp-reaper-core/src/os/windows.rs`,
  `crates/mcp-reaper-core/src/os/mod.rs`,
  `crates/mcp-reaper-core/Cargo.toml`,
  workspace `Cargo.toml`,
  `.github/workflows/ci.yml`,
  `crates/mcp-reaper-core/tests/chaos_orphans.rs`;
  crates.io API for `mcp-reaper-core`;
  GitHub repository,
  issue,
  pull-request,
  release and contributor APIs;
  accessed 2026-12-20.
- Commands and environment:
  `gh repo clone thanhtrieunguyen/mcp-reaper <scratch>/mcp-reaper -- --depth 1`
  and
  `curl -sS -L -A 'monochromatic-vet' -o mcp-reaper-core-0.2.0.crate https://crates.io/api/v1/crates/mcp-reaper-core/0.2.0/download`
  ran from the run's scratch folder on Linux x86-64;
  `gh api` and `curl -sS -A 'monochromatic-vet' https://crates.io/api/v1/crates/mcp-reaper-core`
  ran from `/home/user/Monochromatic`.
  The scratch path is not cited here as evidence.
  No candidate code was executed:
  no build,
  test,
  cargo command,
  binary,
  script,
  binding,
  benchmark or Windows guest run.
  All behaviour claims rest on the producer's source or on GitHub and crates.io metadata.

## License and dependency surface

- License:
  workspace `Cargo.toml:13-19` declares `license = "MIT OR Apache-2.0"`;
  `crates/mcp-reaper-core/Cargo.toml:5` inherits it with `license.workspace = true`.
  The repository has `LICENSE-MIT` (MIT,
  copyright 2026 thanhtrieunguyen) and `LICENSE-APACHE` (Apache License 2.0).
  crates.io version `0.2.0` reports `MIT OR Apache-2.0`.
  GitHub repository metadata reports the detected license as Apache-2.0.
  This passes H4 license compatibility with `LGPL-3.0-or-later`.
- Package targets:
  `crates/mcp-reaper-core/Cargo.toml:1-19` declares package `mcp-reaper-core`,
  workspace version,
  edition 2024,
  `rust-version = "1.85"`,
  and one test harness binary `reaper-sigkill-harness` at `tests/helpers/sigkill_harness.rs`.
  The library target is the default `crates/mcp-reaper-core/src/lib.rs`.
  The published crate tarball contains `src/lib.rs` and all `src/os/*.rs` files.
- Direct runtime dependencies on Windows,
  from `crates/mcp-reaper-core/Cargo.toml:21-35`
  and workspace `Cargo.toml:21-39`:
  `bytes = "1.9"`,
  `rand = "0.8"`,
  `serde = "1.0"` with `derive`,
  `serde_json = "1.0"`,
  `sha2 = "0.10"`,
  `thiserror = "2.0"`,
  `tokio = "1.43"` with `features = ["full"]`,
  `tracing = "0.1"`,
  and `windows-sys = "0.59"` with `Win32_Foundation`,
  `Win32_Security`,
  `Win32_Storage_FileSystem`,
  `Win32_System_IO`,
  `Win32_System_JobObjects`,
  `Win32_System_Pipes` and `Win32_System_Threading`.
  `libc = "0.2"` is gated to `cfg(unix)`.
  There are no optional features,
  no feature table,
  no `build.rs`,
  no lifecycle script and no downloaded artifact in the crate.
- Transitive resolution in the published crate:
  the crates.io `0.2.0` tarball includes a generated `Cargo.lock` whose packages include `tokio 1.54.2`,
  `mio 1.2.6`,
  `parking_lot 0.12.5`,
  `bytes 1.12.2`,
  `serde 1.0.230`,
  `serde_json 1.0.157`,
  `sha2 0.10.9`,
  `rand 0.8.8`,
  `thiserror 2.0.21`,
  `tracing 0.1.44`,
  `windows-sys 0.59.0`,
  `windows-sys 0.61.2`,
  `windows-targets 0.52.6` and the `windows_* 0.52.6` target crates.
  That lock is generated for the published package,
  not a repository lockfile:
  the repository `.gitignore` ignores `Cargo.lock`.
- Catalog comparison from `/home/user/Monochromatic/rust-catalog.toml`:
  the catalog holds `bytes = ">=1.12.2"`,
  `serde = ">=1.0.230"`,
  `serde_json = ">=1.0.157"`,
  `sha2 = ">=0.11.3"`,
  `tokio = ">=1.54.2"`,
  `tracing = ">=0.1.45"`,
  `windows = ">=0.101.0"` and `libc = ">=0.2.191"`.
  It has no `rand`,
  `thiserror` or `windows-sys` entry.
  The published resolution carries `sha2 0.10.9`,
  below the catalog's `sha2` floor,
  and `tracing 0.1.44`,
  below the catalog's `tracing` floor,
  and `windows-sys 0.59.0`.
  `package/async-prompt/cli/Cargo.lock` already holds `windows-sys 0.61.2` and `windows-sys 0.101.0`,
  so this crate would add a further `windows-sys` line,
  an older `sha2` major and non-catalog direct crates.
  That is a dependency-surface and catalog-fit concern under C5 and C6,
  not a screening hard-gate failure on its own.
- Prebuilt artifacts and bindings:
  the repository also carries Node.js and Python binding packages under `bindings/`,
  excluded from the Cargo workspace (`Cargo.toml:8-11`),
  and a Unix watchdog binary crate (`crates/mcp-reaper-watchdog`).
  The Rust crate `mcp-reaper-core` needs none of the bindings for Windows job containment.

## Production source

### Public library shape

`crates/mcp-reaper-core/src/lib.rs:6-33` makes the OS,
pool and supervisor modules public
and re-exports the backend traits and process types:

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/lib.rs:6-33
pub mod config;
pub mod error;
pub mod framing;
pub mod fsm;
pub mod mcp_config;
pub mod os;
pub mod pool;
pub mod supervisor;
pub use os::{
    ChildStdio, ExitReport, ExitStatusInfo, OsProcessBackend, OsProcessHandle, SpawnedProcess,
    default_backend, pid_exists, teardown_tree,
};
pub use pool::{
    PoolMetricsSnapshot, PrewarmReport, ProcessLease, ProcessPool, SharedProcessLease,
    ShutdownSummary,
};
pub use supervisor::{CircuitBreaker, ManagedProcess};
```

`crates/mcp-reaper-core/src/os/mod.rs:98-105` defines the only spawn entry point on the OS backend trait,
and `os/mod.rs:107-122` selects `windows::WindowsBackend` on `cfg(target_os = "windows")`:

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/mod.rs:97-105
/// Cross-platform backend interface for race-free process spawning and containment.
pub trait OsProcessBackend: Send + Sync {
    /// Spawns the process specified by `spec` inside an OS-enforced containment boundary.
    fn spawn_contained(
        &self,
        spec: &ServerSpec,
        policy: ShutdownPolicy,
    ) -> Pin<Box<dyn Future<Output = Result<SpawnedProcess>> + Send + '_>>;
}
```

### Job object creation and kill-on-close

`crates/mcp-reaper-core/src/os/windows.rs:182-206` creates an unnamed job object with null security attributes,
sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`,
and closes the job if the call fails:

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/windows.rs:182-200
fn spawn_windows_contained(spec: &ServerSpec) -> Result<SpawnedProcess> {
    // SAFETY: Creating an unnamed Job Object with default security attributes is safe.
    let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if job.is_null() {
        return Err(ReaperError::Io(io::Error::last_os_error()));
    }

    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

    // SAFETY: `job` is a valid Job Object handle and `info` is a properly sized struct.
    let set_ok = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
```

No breakaway flag is set.
The only job-object limit requested in this file is `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.

### Spawn, assignment and resume

`crates/mcp-reaper-core/src/os/windows.rs:243-265` starts a child with
`CREATE_SUSPENDED | CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT`.
`windows.rs:290-312` assigns that spawned `proc_info.hProcess` to the job while suspended,
then calls `ResumeThread`:

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/windows.rs:243-246
    let creation_flags = CREATE_SUSPENDED
        | CREATE_NO_WINDOW
        | CREATE_UNICODE_ENVIRONMENT
        | EXTENDED_STARTUPINFO_PRESENT;
```

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/windows.rs:290-293
    // Assign suspended process to Job Object before resuming so no grandchild can escape.
    // SAFETY: Both `job` and `proc_info.hProcess` are valid handles.
    let assigned = unsafe { AssignProcessToJobObject(job, proc_info.hProcess) };
    if assigned == 0 {
```

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/windows.rs:311-312
    // SAFETY: `proc_info.hThread` is a valid suspended thread handle.
    let resume_rc = unsafe { ResumeThread(proc_info.hThread) };
```

The child's standard handles come from pipes created in `create_pipe_pair`
(`windows.rs:426-455`),
with `HANDLE_FLAG_INHERIT` cleared on the parent end.
Inheritance is limited to stdin,
stdout and stderr through `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` (`windows.rs:212-236`,
`windows.rs:371-410`).
This closes the spawn-to-assignment child-spawn race for the child this function starts.
The job handle is stored in `WindowsProcessHandle` in the caller process
(`windows.rs:68-82`,
`windows.rs:348-355`),
and the child exits with the job.

### Teardown and abrupt caller exit

`crates/mcp-reaper-core/src/os/windows.rs:139-145` terminates and closes the job in `force_kill_and_reap`,
and `windows.rs:176-180` calls that from `Drop`:

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/windows.rs:139-145
        if let Some(h_job) = guard.job.take() {
            // SAFETY: `h_job` is an owned Job Object handle; terminating it kills all processes in the tree.
            unsafe {
                TerminateJobObject(h_job, 1);
                CloseHandle(h_job);
            }
        }
```

```rust
// mcp-reaper@7f4251880b7e:crates/mcp-reaper-core/src/os/windows.rs:176-180
impl Drop for WindowsProcessHandle {
    fn drop(&mut self) {
        let _ = self.force_kill_and_reap();
    }
}
```

`crates/mcp-reaper-core/src/supervisor.rs:258-263` calls `force_kill_and_reap`
from `ManagedProcess::drop` when the process is not already dead.
If the caller process is killed abruptly,
the kernel closes its owned job handle,
and kill-on-close terminates the contained child tree.
The tests exercise this by killing the harness that owns the job handle
and checking the child and grandchild die.

### What can be contained: children only

`rg -n 'GetCurrentProcess|AssignProcessToJobObject|CreateJobObject' crates/mcp-reaper-core/src`
finds one `CreateJobObjectW` call at `windows.rs:184` and one `AssignProcessToJobObject` call at `windows.rs:292`.
The assigned handle is `proc_info.hProcess` returned by `CreateProcessW` immediately before (`windows.rs:250-265`).
There is no `GetCurrentProcess` import or call,
no API taking an existing process handle or PID,
and no self-assignment path in the crate.
`crates/mcp-reaper-core/src/os/mod.rs:98-105` only exposes `spawn_contained`,
which takes a `ServerSpec` describing a command to start.
`crates/mcp-reaper-core/src/supervisor.rs:37-68` calls that backend to spawn a child,
and `crates/mcp-reaper-core/src/pool.rs:330-335` calls `ManagedProcess::spawn_with_backend` to spawn a pooled child.

Therefore the crate can contain only children it starts itself through `CreateProcessW`.
The process that calls the library is outside every job this crate creates.
Each `spawn_contained` call creates a new,
separate job object for that one child.

## Library dependence and what it adds

- Can a program depend on it as a library:
  yes.
  `mcp-reaper-core` is a published Rust library crate with `src/lib.rs`,
  a manifest that is a library package with one extra test-harness binary,
  and public modules including `os`,
  `windows::WindowsBackend`,
  `ManagedProcess` and `ProcessPool`.
  On Windows a caller can depend on `mcp-reaper-core` and call `default_backend().spawn_contained(&spec, policy)`,
  `WindowsBackend::new().spawn_contained(...)`,
  `ManagedProcess::spawn(...)` or `ProcessPool::new(...)`.
- What it adds beyond the job object:
  an async runtime,
  a parent or supervisor process,
  and the MCP supervision stack that surrounds the job object.
  The direct `tokio` dependency is unconditional with features `full`
  (`Cargo.toml:29`,
  `crates/mcp-reaper-core/Cargo.toml:28`),
  and `WindowsBackend::spawn_contained` uses `tokio::task::spawn_blocking`
  and returns `tokio::fs::File` async stdio (`windows.rs:60-63`,
  `windows.rs:335-346`),
  so a caller needs a Tokio runtime context.
  `ManagedProcess` adds JSON-RPC NDJSON framing,
  stdout and stderr pump tasks,
  a bounded stderr ring buffer,
  a process lifecycle state machine,
  idempotent shutdown and a circuit breaker
  (`crates/mcp-reaper-core/src/lib.rs:6-33`,
  `supervisor.rs:21-100`).
  `ProcessPool` adds SHA-256 keyed pooling,
  semaphore caps,
  idle TTL eviction,
  prewarm and MCP configuration parsing
  (`crates/mcp-reaper-core/src/pool.rs:1-170`,
  `pool.rs:198-335`).
  Using only the public low-level `WindowsBackend` avoids the pool and framing logic,
  but still compiles the crate's unconditional dependencies and still starts a child;
  it does not gain a way to put the caller itself into a job.
- No sandbox:
  the crate has process containment by Windows job object on Windows,
  and process groups,
  forked watchdogs or `setpgid` on Unix.
  It has no filesystem,
  network or credential sandbox,
  and no memory or CPU job limits in this version:
  a current open issue asks for resource limits through `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` (issue 4,
  created 2026-12-12).
- Consequence for the accepted worker:
  the worker is the Rust program started by the PowerShell hook,
  and the accepted design has one worker per prompt with no supervisor process of its own.
  If the worker depends on `mcp-reaper-core` and uses `spawn_contained` for its children,
  the worker itself is not in any job object,
  and each child gets its own job rather than one job holding the worker and all descendants.
  Putting the worker inside a job requires a different program to call the crate to spawn the worker as a child.
  That adds a supervisor process in front of the worker,
  plus a Tokio runtime and the crate's supervision surface,
  which the accepted design does not have and H5 requires be stated as an owner design change.

## Tests and CI

- CI workflow `.github/workflows/ci.yml:23-52` runs the Rust core and chaos suite on `ubuntu-latest`,
  `macos-latest` and `windows-latest`:
  `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace -- --nocapture`,
  and a benchmarks check.
  `RUSTFLAGS = "-D warnings"` is set at workflow level (`ci.yml:19-21`).
  Node.js and Python binding jobs also have Windows entries (`ci.yml:54-130`).
- Windows job behaviour tests are in the integration tests,
  not in `windows.rs` unit tests:
  `crates/mcp-reaper-core/tests/chaos_orphans.rs:24-76`
  `test_grandchild_tree_cleanup` spawns a PowerShell child with two PowerShell grandchildren,
  then calls `shutdown()` and asserts the child and both grandchildren are dead within 500 ms.
  `chaos_orphans.rs:78-119` `test_parent_sigkill_zero_orphans` spawns the `reaper-sigkill-harness` binary,
  which starts a `ManagedProcess`
  (`tests/helpers/sigkill_harness.rs:19-40`),
  kills that harness with `TerminateProcess` on Windows,
  and asserts the child and grandchild are dead within 2000 ms
  (`chaos_orphans.rs:110-118`).
  This shows the kernel job handle belonging to the killed caller ends the contained child tree,
  and also shows the killed caller is the supervisor outside the job.
  `chaos_orphans.rs:121-180` repeats the abrupt kill test without the watchdog binary.
- Other tests:
  `chaos_io.rs:14-163` covers stderr flood,
  stdout noise dropping and oversized frames;
  `pool_stress.rs` covers circuit breaker,
  pool concurrency,
  idle eviction and prewarm;
  unit tests sit in `framing.rs`,
  `fsm.rs`,
  `mcp_config.rs`,
  `config.rs`,
  `supervisor.rs` and the watchdog crate.
  No test assigns the test runner or caller itself to a job,
  because the library exposes no such operation.
- Fuzzing and mutation:
  a search for `fuzz`,
  `mutant`,
  `mutation`,
  `proptest` and `quickcheck` across the repository found no fuzz target,
  mutation configuration,
  property-test harness or CI job for them.
  No coverage configuration or published coverage report was found.
  This absence is reported inline as the skill requires.
- Source quality:
  `crates/mcp-reaper-core/src/lib.rs:4` carries `#![deny(clippy::unwrap_used, clippy::expect_used)]`;
  clippy runs with `-D warnings` in CI.
  The Windows backend is `windows.rs` (522 lines),
  with explicit safety comments on its `unsafe` FFI blocks;
  related source files are `linux.rs` (875 lines),
  `macos.rs` (708),
  `pool.rs` (775),
  `supervisor.rs` (371),
  `framing.rs` (336),
  `fsm.rs` (307),
  `config.rs` (312),
  `os/mod.rs` (237),
  `mcp_config.rs` (132),
  `error.rs` (94) and `lib.rs` (33),
  counted with `wc -l`.
  No generated source and no `build.rs` sit in `mcp-reaper-core`.
  The source has no `TODO`,
  `FIXME`,
  `XXX` or `workaround` hit in the core or watchdog crates.

## Maintenance audit

- Repository metadata at 2026-12-20:
  created 2026-12-12T10:52:49Z,
  last push 2026-12-12T17:40:49Z,
  not archived,
  default branch `main`,
  1 star,
  1 fork,
  0 subscribers,
  2 open issues at query time,
  topics `mcp`,
  `model-context-protocol`,
  `napi-rs`,
  `process-manager`,
  `pyo3`,
  `rust`,
  `stdio`.
- Releases and publishes:
  GitHub releases `v0.1.0` and `v0.2.0`,
  both published 2026-12-12;
  crates.io versions `0.1.0` and `0.2.0`,
  both published 2026-12-12;
  latest crates.io publish 2026-12-12T17:29:45Z;
  crates.io downloads 7 at query time.
  No changelog or history file exists in the repository.
  `.github/workflows/release.yml:262-282` publishes the crate with `cargo publish -p mcp-reaper-core`
  on a `v*.*.*` tag.
- Commits and contributors:
  the GitHub commit list has 18 commits,
  all dated 2026-12-12,
  authored by Dylan and committed by GitHub or thanhtrieunguyen;
  GitHub contributors reports one login,
  `thanhtrieunguyen`,
  with 18 contributions.
  One human maintainer accounts for every release,
  merge and commit.
- Issues:
  all 4 issues were created 2026-12-12 by `thanhtrieunguyen`,
  each with open or closed state changed the same day and 0 comments.
  Issues 1 and 3 are feature requests closed by PR 6;
  issues 2 and 4 remain open feature requests.
  No external bug report,
  compatibility failure,
  security report or user question exists.
- Pull requests:
  PR 5 by external contributor `flaviomartil`,
  opened 2026-12-12T12:07:22Z and closed unmerged 2026-12-12T12:37:38Z
  with one maintainer comment saying the examples did not integrate the named SDKs;
  PR 6 was the maintainer's replacement version of that work,
  opened 13:25:11Z and merged 13:34:38Z.
  PRs 6,
  7,
  8 and 9 are authored by `thanhtrieunguyen` and merged the same day:
  PR 7 took about 2 h 41 min from open to merge,
  PR 8 about 4 min 31 s,
  PR 9 about 2 min 31 s,
  PR 6 about 9 min 27 s.
  PR 7 carries CodeRabbit bot review comments and maintainer COMMENTED review entries with empty bodies;
  its review findings concern Unix watchdog PID identity,
  Node EOF teardown and pool eviction paths,
  not the Windows job-object path.
  No human reviewer other than the author appears in the pull-request sample.
- Assessment:
  this is a single-day,
  single-maintainer project published 8 days before this query,
  with no post-release activity,
  no changelog and a tracker made only of self-filed feature requests.
  It is too new to show sustained maintenance or abandonment,
  and its maintenance sample is low-signal:
  releases exist and CI is configured,
  but there is no history of responding to external bug reports,
  no second maintainer and no merged external contribution.
  This is a maintenance concern under C7,
  not a screening hard-gate failure by itself.

## Provenance

- Repository:
  `https://github.com/thanhtrieunguyen/mcp-reaper`,
  created 2026-12-12,
  tags `v0.2.0` and `v0.1.0`,
  commit `7f4251880b7e4d5b94d6b256ef99ba987bfaf6c3`.
- Published artifact:
  crates.io `mcp-reaper-core 0.2.0` download checksum matches the crates.io API checksum
  `42536007e1ca485854db47c4e1f20aaf0d57797a6e38283b494d4170a5c9a2ea`.
  The tarball's `.cargo_vcs_info.json` records git SHA-1 `e3d59925a1d9d2294119d4ed6989490689993ebd`,
  the v0.2.0 release-bump commit before HEAD.
  HEAD `7f4251880b7e` changes only `bindings/node/package-lock.json`
  (GitHub commit API files list,
  one modified file,
  12 changes),
  and `src/os/windows.rs` in the published tarball has the same contents as
  `crates/mcp-reaper-core/src/os/windows.rs` at HEAD
  (matching `sha256sum` output for both files).
- Build provenance:
  Cargo package source on crates.io,
  built by the release workflow's `cargo publish -p mcp-reaper-core` step from the tag version;
  no prebuilt binary is required for Rust library use.
  The repository also releases prebuilt Node.js and Python bindings,
  but those are outside the Rust crate and not used by this candidate.

## Hard-gate outcome and reason

- Outcome:
  **exits before finalist validation**.
- Deciding evidence:
  mcp-reaper-core makes a kill-on-close Windows job object correctly for a child it spawns:
  `CreateJobObjectW`,
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `CREATE_SUSPENDED`,
  `AssignProcessToJobObject` on the spawned child before `ResumeThread`,
  and `TerminateJobObject` plus handle close on teardown
  (`windows.rs:139-145,176-180,184-200,243-265,290-312`).
  It also has MIT OR Apache-2.0 licensing,
  inspectable source,
  plausible provenance,
  Windows tests and Windows CI.
  However it cannot contain its caller:
  its only assignment call takes the `proc_info.hProcess` of a `CreateProcessW` call it made,
  and it has no current-process assignment API (`windows.rs:250-292`;
  no `GetCurrentProcess` anywhere in `crates/mcp-reaper-core/src`).
  The accepted worker is the Rust program started by the PowerShell hook
  and runs no supervisor process of its own.
  Used by that worker,
  the worker stays outside every job object
  and each spawned child gets a separate job,
  so the worker and every process it starts are not one job object.
  That fails hard constraint H2.
  The only way to put the worker in a job is to make a separate supervisor program
  call this crate and spawn the worker as its child.
  That adds a supervisor process and an unconditional Tokio `full` runtime,
  plus the crate's MCP supervisor,
  pool and framing surface,
  and is a design change the accepted prompt cycle does not have:
  H5 requires it to be stated for the owner rather than added silently.
  The crate also adds non-catalog dependencies and an older `windows-sys 0.59.0`,
  `sha2 0.10.9` and `tracing 0.1.44` to the repository graph (C5 and C6 concerns).
- Hard-gate status:
  not hard-gate confirmed;
  fails H2 for the accepted worker,
  and does not meet H5's accepted prompt cycle without an owner-approved supervisor process.
  It therefore does not become a finalist.
- Recommendation and score:
  none in this file;
  the vet report owns the candidate outcome and later scoring.
- What is open:
  no candidate code ran in this task,
  no Windows guest validation ran,
  and no second reviewer checked this file.
  If the owner later permits a supervisor process in front of the worker,
  the Windows job path would still need guest validation of prompt end by pipe close,
  host exit or kill,
  and containment of `git` and its grandchildren.
