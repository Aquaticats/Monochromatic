# Targeted evidence: agent-supervisor

Not final and not approved.
Written on 2026-12-20 by the run `target-evidence-job-object-agent-supervisor-1`.
Nothing in this file was built,
tested or executed;
all behavioural evidence below is read from source,
manifests,
workflows,
repository metadata and registry metadata.
This file records no score,
no ranking and no recommendation,
and it does not edit the vet report.

## Purpose and scope

This file answers the targeted source-evidence task for the candidate `agent-supervisor` in
`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
That report lists `agent-supervisor` under `Serious alternatives after category screening`
as a Rust Cargo library crate pending targeted source evidence.
This file records its licence and dependency surface,
the source lines that create a job object,
set kill-on-close and assign processes,
whether it can contain the caller itself or only children it starts,
its provenance,
tests and CI,
its maintenance sample,
whether a program can depend on it as a library,
and what it adds beyond the job object.
The vet report's external execution gate and finalist validation remain open.

## Candidate identity and access

Candidate:
`agent-supervisor` in `RooAGI/agent-supervisor`.

Recorded repository revision:
commit `aa12c092217495b968cc3481cd3f9914795d5658`,
dated 2026-12-10T01:05:49Z,
subject `Merge pull request #19 from RooAGI/codex/release-v040-version-bump`.

At that commit,
`Cargo.toml:1-10` declares:

```toml
# agent-supervisor@aa12c092:Cargo.toml:1-10
[package]
name = "agent-supervisor"
version = "0.4.0"
edition = "2021"
license = "Apache-2.0"
description = "Policy-driven process isolation and supervision for RooAGI runtimes"
```

The clone was made under the run scratch folder exactly with:

```console
# working directory: /home/user/temp/agent/target-evidence-job-object-agent-supervisor-1-scratch
gh repo clone RooAGI/agent-supervisor /home/user/temp/agent/target-evidence-job-object-agent-supervisor-1-scratch/agent-supervisor -- --depth 1
```

It is a shallow clone of `main` at the commit above.
Each source path below is relative to that clone root,
and the clone expires with the scratch folder.
The evidence commands ran on CachyOS Linux x86-64.

Access date for the clone,
the published crate and the GitHub API queries:
2026-12-20.

The published crates.io package was fetched as
`https://static.crates.io/crates/agent-supervisor/agent-supervisor-0.3.1.crate`.
Its SHA-256 is `1b1a7e1ae5e4de7b35f3efb5969db9c69055b9863544682be40119e2d1a87e3d`,
matching the crates.io checksum for `0.3.1`.
Its `.cargo_vcs_info.json` names git revision `88783633d12ce95b8818063392d1fdf195043190`,
which is the commit dated 2026-11-09T17:03:54Z.
The published `0.3.1` tarball contains the same Windows job object code,
at `src/process_control.rs:1063`,
`1069`,
`1155`,
`1178`,
`1201`,
`1266` and the self-adoption rejection at line `232`.

Registry and release facts from the crates.io API and GitHub API:

- crates.io reports maximum and newest version `0.3.1`,
  published 2026-11-09T17:11:54Z,
  with `Apache-2.0`,
  `edition = "2021"` and no `rust_version`.
- Earlier crates.io versions are `0.3.0`,
  `0.2.0`,
  `0.1.2` and `0.1.1`.
- GitHub tags run from `v0.1.1` through `v0.3.6`.
- GitHub releases run from `v0.1.1` through `v0.3.6`,
  with the latest release `v0.3.6` published 2026-12-08T23:08:58Z.
- The default branch declares `0.4.0`,
  has release notes at `docs/releases/0.4.0.md`,
  and has no `v0.4.0` tag,
  no `v0.4.0` GitHub release,
  and no `0.4.0` crates.io version at access time.
- `.github/workflows/publish-python.yml` publishes Python wheels to PyPI,
  Node platform packages to npm,
  a GitHub release and the documentation site;
  it has no `cargo publish` step.
- The repository metadata reports creation at 2026-09-08T17:08:11Z,
  not archived,
  default branch `main`,
  pushed at 2026-12-10T01:05:49Z,
  519 stars,
  no open issues,
  and licence `Apache-2.0`.

## Library use and dependency surface

A program can depend on `agent-supervisor` as a Rust library crate.
`src/lib.rs:1-62` is the crate root,
and `Cargo.toml:1-66` has no `[lib]` override,
so Cargo uses `src/lib.rs` as the library target.
It exports `ProcessGroup`,
`AdoptedProcess`,
`Supervisor`,
`ExecutionRequest`,
`SandboxPolicy` and the other public items through `src/lib.rs:41-66`.
The published `0.3.1` Cargo manifest normalizes the library target as
`[lib] name = "agent_supervisor" path = "src/lib.rs"`,
with separate `[[bin]]` targets for `agent-supervisor-service` and `mcp-stdio-fixture`.
The published `0.3.1` package is therefore usable from crates.io;
the `0.4.0` revision cloned here exists only on the repository default branch
and must be depended on through that revision,
a path or a future publish.

Direct runtime dependencies from `Cargo.toml:12-50`:

- General dependencies:
  `futures = "0.3"`,
  `serde = "1"` with `derive`,
  `thiserror = "1"`,
  `tokio = "1"` with `fs`,
  `io-std`,
  `io-util`,
  `macros`,
  `net`,
  `process`,
  `rt`,
  `rt-multi-thread`,
  `sync` and `time`,
  `tokio-util = "0.7"`,
  `portable-pty = "0.9"`,
  optional `wasmi = "2"`,
  `serde_json = "1"`,
  `sha2 = "0.10"`,
  and `uuid = "1"` with `v4` and `serde`.
- Unix target dependency:
  `libc = "0.2"`.
- Linux target dependencies:
  `landlock = "0.4.7"` and `seccompiler = "0.5"`.
- Windows target dependencies:
  `anyhow = "1"`,
  and `windows-sys = "0.61"` with `Win32_Foundation`,
  `Win32_Security`,
  `Win32_Security_Authorization`,
  `Win32_Storage_FileSystem`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_JobObjects`,
  `Win32_System_Memory`,
  `Win32_NetworkManagement_WindowsFirewall`,
  `Win32_System_Pipes`,
  `Win32_System_SystemServices` and `Win32_System_Threading`.
- Dev dependencies:
  `loom = "0.7"`,
  `proptest = "1"`,
  `serde_json = "1"`,
  `tempfile = "3"` and `wat = "1"`.
- Optional feature:
  `default = []`;
  `wasm = ["dep:wasmi"]`.

The clone's `Cargo.lock` records `agent-supervisor 0.4.0` and
resolves the root's listed dependency closure including dev-dependencies,
the optional `wasmi` tree and Unix target crates.
That closure includes the tokio stack,
`futures`,
`portable-pty` and its `nix`,
`winreg`,
`serial2` and `filedescriptor` dependencies,
`serde` and `serde_json`,
`sha2`,
`uuid`,
`thiserror` in both 1 and 2,
`windows-sys 0.61.2`,
`anyhow 1.0.104`,
`winapi 0.3.9` through `portable-pty`,
and `wasmi 2.0.0` when the feature is enabled.
The crates.io metadata reports the direct dependencies as MIT,
Apache-2.0,
MIT OR Apache-2.0,
Apache-2.0 OR BSD-3-Clause or MIT/Apache-2.0,
all compatible with this repository's LGPL-3.0-or-later use.
No same-author dependency appears among the direct dependencies.

There is no `build.rs` in the root `agent-supervisor` crate;
the only `build.rs` found is `clients/node/native/build.rs` outside the root Rust crate.
The published `0.3.1` tarball contains no `.so`,
`.node`,
`.dll`,
`.exe`,
`.a` or `.wasm` file.
The repository does commit `python/agent_supervisor/_native.abi3.so`
and Python bytecode,
but `Cargo.toml:10` excludes `dev/**` and `python/**` from the crate package;
the published tarball has no `python` directory.
The published package does include repository files under `clients`,
`.claude`,
`.codex`,
`.flowboard`,
`.DS_Store` and `.github` because only those two paths are excluded.
`src/codex_windows_sandbox/mod.rs:1-4` records copied OpenAI Codex Windows
sandbox code under Apache-2.0 at a named commit,
and `docs/windows-sandbox.md:112-115` records the same origin.

## Windows job-object source

The working tree contains one Windows job object implementation in `src/process_control.rs`,
inside `mod windows_job`.
`ProcessContainer` owns one job object on Windows at `src/process_control.rs:26-35`,
and `ProcessContainer::new` creates it at `src/process_control.rs:47-54`.

Creation and kill-on-close,
with a NULL name and NULL security attributes,
are at `src/process_control.rs:1080-1103`:

```rust
// agent-supervisor@aa12c092:src/process_control.rs:1080-1103
pub(super) fn new() -> io::Result<Self> {
    let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }

    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let ok = unsafe {
        SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION)
                .cast::<std::ffi::c_void>(),
            std::mem::size_of_val(&limits) as u32,
        )
    };
    if ok == 0 {
        let error = io::Error::last_os_error();
        unsafe { CloseHandle(handle) };
        return Err(error);
    }
    Ok(Self { handle })
}
```

The job handle is closed in `Drop` at `src/process_control.rs:1455-1461`:

```rust
// agent-supervisor@aa12c092:src/process_control.rs:1455-1461
impl Drop for JobObject {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
```

`terminate` calls `TerminateJobObject` at `src/process_control.rs:1285-1291`.
`ProcessGroup` exposes `terminate` at `src/group.rs:234-236`,
and `ProcessGroup::drop` calls `terminate` at `src/group.rs:285-289`.

Children are created suspended and then assigned to the job.
`prepare_command` sets `CREATE_SUSPENDED | CREATE_NO_WINDOW` at `src/process_control.rs:1105-1109`.
`attach` assigns the spawned child handle with `AssignProcessToJobObject` and resumes the child's threads at
`src/process_control.rs:1170-1189`:

```rust
// agent-supervisor@aa12c092:src/process_control.rs:1170-1189
pub(super) fn attach(&self, child: &mut Child) -> io::Result<()> {
    let raw_handle = child
        .raw_handle()
        .ok_or_else(|| io::Error::other("child handle unavailable"))?;
    let process = raw_handle as HANDLE;
    let ok = unsafe { AssignProcessToJobObject(self.handle, process) };
    if ok == 0 {
        let error = io::Error::last_os_error();
        let _ = child.start_kill();
        return Err(error);
    }
    if let Err(error) = resume_process_threads(
        child
            .id()
            .ok_or_else(|| io::Error::other("child exited before containment completed"))?,
    ) {
        let _ = unsafe { TerminateJobObject(self.handle, 1) };
        return Err(error);
    }
    Ok(())
}
```

The spawn paths call `prepare_command_in_group`,
`command.spawn()`,
then `container.attach(&mut child)`.
One such path is `src/supervisor.rs:1723-1753`;
the same sequence appears at `src/supervisor.rs:1921-1939` and `src/supervisor.rs:2131-2150`.
`spawn_group_child` uses the same container attach path at `src/supervisor.rs:1939`.

Two other assignment paths exist:

- `attach_native_process` at `src/process_control.rs:1192-1213`
  calls `AssignProcessToJobObject` on a `CreateProcessW` process handle
  and then `ResumeThread` on the primary thread handle.
  `src/windows_filesystem.rs:213-221` calls it for sandboxed Windows children.
- `attach_process_id` at `src/process_control.rs:1215-1232`
  opens a process by PID with `PROCESS_SET_QUOTA | PROCESS_TERMINATE`,
  calls `AssignProcessToJobObject`,
  and closes the opened handle.
  `src/process_control.rs:1234-1283` uses it for `adopt_process`,
  and `src/pty.rs:148` uses it for PTY children on Windows.

`resume_process_threads` at `src/process_control.rs:1463-1513` walks every thread in the system with
`CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)` and calls `ResumeThread`
for threads owned by the child PID.
No `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
`JOB_OBJECT_LIMIT_BREAKAWAY_OK`,
`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` or other breakaway flag appears in `src`.
Assignment happens after child creation and before resume,
so an abrupt death between creation and assignment leaves a suspended child outside the job,
as with the other spawn-only wrappers in the vet report.
`supervisor.rs` sets `command.kill_on_drop(true)` in some spawn paths,
but that is an in-process drop guard,
not a creation-time job enrollment attribute.

## Whether it can contain the caller itself

It cannot contain the caller itself.
The public `ProcessGroup::adopt` takes a process ID at
`src/group.rs:204-232` and calls `ProcessContainer::adopt_process`.
`ProcessContainer::adopt_process` rejects both zero and the current process ID at `src/process_control.rs:229-244`:

```rust
// agent-supervisor@aa12c092:src/process_control.rs:229-244
pub(crate) fn adopt_process(
    &self,
    process_id: u32,
    expected_executable: Option<&Path>,
) -> io::Result<()> {
    if process_id == 0 || process_id == std::process::id() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid process identifier for adoption",
        ));
    }
    #[cfg(windows)]
    {
        self.job.adopt_process(process_id, expected_executable)?;
        self.set_process_id(Some(process_id))?;
        return Ok(());
    }
```

`ProcessGroup::start` at `src/group.rs:170-196` only starts a new child through `spawn_group_child`.
`attach_process_id` and `attach_native_process` are crate-private `pub(crate)` methods,
not part of the public API.
There is no public assign-current-process,
`GetCurrentProcess` or handle-based self-assignment method.
Therefore `ProcessGroup` can contain children it starts,
or another already-running process it adopts by PID,
but never the caller itself.
To put the `async-prompt` worker into an `agent-supervisor` job,
another process must start the worker under `ProcessGroup`
(a supervisor or launcher process),
or the worker would need a new upstream API that does not exist here.

## Tests and CI

`.github/workflows/ci.yml` defines these jobs:

- `python` on `ubuntu-24.04`,
  `macos-latest` and `windows-latest`:
  formatting check,
  maturin wheel build,
  wheel install and Python API unittest discovery.
- `mcp-integration` and `openai-adapter` on `ubuntu-latest`.
- `openshell-adapter` on `ubuntu-latest`.
- `rust` on `ubuntu-latest`,
  `macos-latest` and `windows-latest`:
  `cargo fmt --check`,
  `cargo test --all-targets -- --test-threads=1`,
  `cargo test --features wasm --all-targets -- --test-threads=1`,
  the platform integration test for that OS
  (`windows_filesystem` on Windows),
  `cargo check --all-targets` and `cargo clippy --all-targets -- -D warnings`.
- `.github/workflows/publish-python.yml` publishes Python,
  Node and GitHub releases on tags;
  `.github/workflows/docs.yml` builds documentation.

Windows-specific tests in `tests/windows_smoke.rs`:

- `job_object_tracks_and_reaps_a_real_process` at lines 32-53 starts `cmd /C exit 0` through `ProcessGroup::start`,
  checks that the job lists the child in `members()`,
  and checks the exit receipt.
- `conpty_session_is_contained_and_reaped` at lines 55-70 starts a ConPTY `cmd.exe` session,
  waits 500 ms and checks the timeout termination path.
- `job_object_applies_cpu_quota` at lines 72-83 sets `cpu_quota_micros` and starts a short child.
- `job_object_adopts_an_external_process_with_identity_check` at lines 85-105 spawns an external `cmd /C ping`,
  adopts it by PID with an expected executable,
  terminates the job and checks that the external process exits unsuccessfully.

The tests cover job membership enumeration,
CPU quota,
ConPTY timeout reaping and external adoption.
No test in `tests/windows_smoke.rs` kills the PowerShell host or kills the
process that owns the job object and then checks worker descendants.
`tests/windows_filesystem.rs` covers AppContainer and low-integrity filesystem isolation,
not kill-on-close lifetime.
`tests/resource_limits_properties.rs` uses proptest for resource-limit serialization,
and `tests/loom_supervisor.rs` uses loom for supervisor registration state.
No fuzzing target,
fuzz directory,
mutation configuration or mutation workflow was found in the repository,
and no coverage configuration was found.

## Maintenance audit

The repository metadata and history were read through `gh api` on 2026-12-20:

- The repository was created 2026-09-08T17:08:11Z and last pushed 2026-12-10T01:05:49Z.
  Its observable history is its whole lifetime.
- GitHub issues excluding pull requests returned no items in any state through the paginated issues query.
  There are zero open and zero closed non-pull-request issues in the sample.
- All 19 pull requests from 2026-10-29 through 2026-12-10 are closed and merged,
  authored by `rooagidev` or `rooagi-lw`.
  Every one has zero reviews and zero issue comments.
  Merge lag is same-day for the listed PRs,
  from minutes to a few hours.
  The latest sample includes PR 17 `Run the service on Windows, and sandbox Windows children that work`
  merged 2026-12-08,
  PR 18 `Prepare 0.4.0 release notes and fix Windows release smoke test` merged 2026-12-08,
  and PR 19 `Prepare package versions for 0.4.0` merged 2026-12-10.
- Recent commits are authored by `Luyi Wang` and merged by `rooagi-lw`,
  with the same project accounts,
  so the sample is maintainer-authored and maintainer-merged only.
  No external contributor issue or pull request appears in the sample.
- Latest GitHub release is `v0.3.6` at 2026-12-08T23:08:58Z,
  with release notes under `docs/releases/0.3.6.md`.
  The release notes directory also holds `0.4.0.md`.
  There is no `v0.4.0` tag or GitHub release.
- crates.io has no version newer than `0.3.1`,
  published 2026-11-09T17:11:54Z,
  while the repository has releases through `0.3.6` and a `0.4.0` bump.
  The release workflow does not publish the Rust crate to crates.io.
- No stale unanswered bug,
  compatibility failure,
  security report or abandonment comment is present in the empty issue tracker.
  The tracker activity is low-signal;
  source,
  tests,
  CI and frequent releases are the positive maintenance evidence.

## What it adds beyond the job object

The job object itself is a small part of a much larger supervision framework:

- **Async runtime and process API**:
  `Cargo.toml:16` requires `tokio` with `rt-multi-thread`,
  `macros`,
  `process`,
  `net`,
  `fs`,
  `io-std`,
  `io-util`,
  `sync` and `time`.
  The README tells Rust users to add `tokio --features macros,rt-multi-thread`,
  and `src/supervisor.rs:3181-3192` has a test named `background_start_requires_a_tokio_runtime`.
  `ProcessGroup::start` is synchronous,
  but the crate's process,
  supervisor,
  event-stream,
  MCP and service APIs are built on tokio and tokio-util.
- **A process supervisor layer**:
  `src/lib.rs:41-66` exports `AgentRun`,
  `Supervisor`,
  `SupervisedChild`,
  `ProcessEventStream`,
  `EventStream`,
  `Pipeline`,
  `PtySession`,
  `execute`,
  `run`,
  `spawn`,
  `wait_all` and `wait_any`.
  `src/supervisor.rs` implements managed background jobs,
  cancellation,
  output limits,
  event logs and shutdown,
  and `src/service.rs` plus `src/bin/agent-supervisor-service.rs`
  implement a persistent service with client authentication.
- **Sandboxing and policy**:
  `SandboxPolicy` carries environment,
  filesystem,
  network and resource limits.
  On Windows it has AppContainer and low-integrity confinement in `src/windows_filesystem.rs`,
  plus the copied Codex sandbox helper;
  on Linux it has Landlock,
  seccompiler and loopback network namespaces in `src/network.rs` and `src/filesystem.rs`;
  on Unix it uses `libc` and macOS code exists in the tree.
  A caller that only wants a job object still compiles this code and its dependency tree,
  though the sandbox is only applied when policy requests it.
- **Optional Wasm backend**:
  the `wasm` feature depends on `wasmi` and adds `src/wasm.rs`.
- **Bundled clients**:
  the repository carries Python bindings under `python/`,
  Node bindings under `clients/node/`,
  a TUI crate under `tui/`,
  examples and documentation,
  though the Rust crate itself is the root Cargo package.
- **Source size**:
  `src` has 32 Rust files and 23,251 lines by `wc -l`;
  `tests` has 1,429 lines by `wc -l`;
  the lock resolves the full dependency graph described above.

For this design,
using `agent-supervisor` in-process from a launcher would avoid a separate `agent-supervisor-service` process,
but it still requires that launcher or supervisor process in front of the
worker because the crate rejects adopting its own PID.
That is the extra process the accepted design does not have,
and it must be recorded for the owner before adoption.
It does not itself watch the PowerShell pipe or the shell process,
so the pipe-close and host-exit path remains application code.

## Hard-gate outcome

No screening hard gate failed at targeted source evidence.

- Category fit passes:
  it is a Rust library crate and a program can link it.
- Licence passes:
  `Apache-2.0` is compatible with the repository's LGPL-3.0-or-later use,
  and the direct dependency licences are compatible.
- Source and provenance pass at source level:
  the public commit `aa12c0922174` is inspectable,
  the published `0.3.1` checksum maps to its recorded git revision,
  the same job-object code exists there,
  and no prebuilt artifact is needed by the Rust crate.
- Platform and reproducibility path pass at source level:
  Windows x86-64 is supported through `windows-sys`,
  CI runs a Windows Rust test job including the Windows smoke and filesystem tests,
  and the crate builds from source.
  No build,
  test or runtime validation was run by this task.
- The job object creates,
  configures `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assigns suspended children,
  resumes them,
  terminates with `TerminateJobObject`,
  and closes the handle on drop.
  Children inherit the job by default,
  with no breakaway flags.
  The kill-on-close and host-kill paths rest on documented Windows handle close behaviour and were not run here.
- It cannot contain the caller itself:
  self-adoption is rejected by explicit source code,
  and only spawned children or other adopted processes can be contained.
  This requires a supervisor or launcher process,
  which is a recorded design change and open preference,
  not a hidden addition.

Outcome:
hard-gate confirmed at targeted-source level and becomes a finalist
for the later Windows guest validation task,
with the supervisor-process design change,
the create-to-assignment suspended-child window,
the tokio runtime and large dependency surface,
the Windows job tests not covering host-kill descendants,
and the unpublished `0.4.0` version recorded for validation and later scoring.
It is not validated by runtime evidence,
not scored and not recommended.
The project declares completion (rule `SGO`).
