# Targeted source evidence: cocoon-sandbox (cocoon-platform 0.3.0)

Status:
agent-written targeted source evidence for the vet report
`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
This file records no score,
no ranking and no recommendation.
It is not approved by the owner and is not final.
No third-party code was built,
tested,
installed or run.
Every claim rests on read source,
registry metadata or GitHub API responses cited in this file.

## Candidate identity and provenance

- Repository:
  [`sunilksundaram/cocoon-sandbox`](https://github.com/sunilksundaram/cocoon-sandbox),
  default branch `main`,
  not archived,
  created 2026-10-30T00:10:42Z,
  last push 2026-12-06T01:49:50Z.
- Repository HEAD at access:
  commit `0a66ec1266eb2c317bd71646e6e328a800aee52e`,
  dated 2026-12-06T01:49:50Z,
  subject `Change license from MIT to Apache License 2.0`.
- Release tag:
  `v0.3.0` at commit `4cdfcf2544c0cd2703f77739e1f940f9cd61695a`,
  dated 2026-11-01T07:21:52Z.
  The GitHub API commit record for `0a66ec1266eb` shows its only changed file is `LICENSE`,
  so the Rust source at HEAD is the released `0.3.0` source.
- Published crates:
  `cocoon-platform` `0.3.0`,
  published 2026-11-01T07:27:55Z,
  checksum `a743c9fb56d4521b1c697774744eb167a299dcccacd8462c603769eafed2cf6e`,
  and `cocoon-sandbox` `0.3.0`,
  published 2026-11-01T07:28:37Z,
  checksum `599f850b22d37f2cc9a500edbda9c052e648948cbcff01068ad91557321cf4db`.
- Crate archive verification:
  downloaded `cocoon-platform-0.3.0.crate` from `static.crates.io` and recomputed SHA-256;
  the value matched the crates.io checksum of `cocoon-platform` `0.3.0`.
  Its `.cargo_vcs_info.json` names commit `4cdfcf2544c0cd2703f77739e1f940f9cd61695a` at path `crates/cocoon-platform`.
- Clone:
  shallow clone made under the run scratch folder with
  `gh repo clone sunilksundaram/cocoon-sandbox <scratch>/cocoon-sandbox -- --depth 1`.
  The scratch clone expires;
  every citation is given relative to the upstream tree at commit `0a66ec1266eb`
  or the named crate archive.

## Licence and dependency surface

### Licence declarations conflict

- Workspace manifest:
  `Cargo.toml:15` declares `license = "MIT"`.
- Crate manifests:
  `crates/cocoon-platform/Cargo.toml:5` and `crates/cocoon-cli/Cargo.toml:5` inherit `license.workspace = true`.
- Published package:
  `cocoon-platform` `0.3.0` crates.io metadata and the published `Cargo.toml` declare `license = "MIT"`;
  the `.crate` archive contains no `LICENSE` file.
- Repository files at HEAD:
  `README.md:7` and `README.md:242` say MIT,
  `pyproject.toml:13` says `license = { text = "MIT" }`,
  while `LICENSE:1-17` is an Apache License 2.0 notice,
  not the full Apache 2.0 terms.
- Repository files at tag `v0.3.0`:
  the GitHub contents API for `LICENSE?ref=v0.3.0` returns the full MIT License text.
- GitHub repository metadata detects `Other` / `NOASSERTION` for the licence.
- Both MIT and Apache-2.0 are compatible with the project's `LGPL-3.0-or-later`.
  The contradictory file and manifest declarations are a provenance and licence-clarity concern,
  not an incompatible-licence hard-gate exit by themselves.

### Dependency surface

- The crate a Rust program can depend on is `cocoon-platform` `0.3.0`.
  The crates.io package named `cocoon-sandbox` `0.3.0` is binary-only
  (`has_lib` false,
  `bin_names` `["cocoon"]`;
  `crates/cocoon-cli/Cargo.toml:10-12`),
  so a program cannot depend on `cocoon-sandbox` as a library.
- `crates/cocoon-platform/Cargo.toml:10-31` declares direct dependencies:
  internal `cocoon-core` `0.3.0` and `cocoon-fs` `0.3.0`,
  `tracing` `0.1`,
  `thiserror` `2.0`;
  on Windows,
  `windows-sys` `0.61` with features `Win32_Foundation`,
  `Win32_System_JobObjects`,
  `Win32_System_Threading`,
  `Win32_System_SystemInformation`,
  `Win32_Security`,
  `Win32_Security_Isolation` and `Win32_Storage_FileSystem`;
  on Unix,
  `libc` `0.2`;
  dev dependency `tempfile` `3.16`.
- Internal manifests add `cocoon-core` dependencies `serde` `1.0` with `derive`,
  `serde_json` `1.0` and `thiserror` `2.0`
  (`crates/cocoon-core/Cargo.toml:10-13`),
  and `cocoon-fs` dependencies `cocoon-core`,
  `thiserror` `2.0`,
  `tempfile` `3.16` and `tracing` `0.1`
  (`crates/cocoon-fs/Cargo.toml:10-15`).
- Published `cocoon-platform-0.3.0.crate` includes a `Cargo.lock` with 34 package entries,
  including `windows-sys` `0.61.2`,
  `windows-link` `0.2.1`,
  `serde` `1.0.229`,
  `serde_json` `1.0.154`,
  `thiserror` `2.0.21`,
  `tracing` `0.1.44`,
  `tempfile` `3.27.0`,
  `rustix` `1.1.6` and `libc` `0.2.191`.
  No async runtime such as `tokio`,
  `futures` or `async-std` appears in that lockfile.
  No `build.rs` or downloaded artifact appears in the crate archive.
  Individual transitive licence fields were not fetched.
- Repository catalog fit:
  `rust-catalog.toml` holds `serde`,
  `serde_json`,
  `tempfile`,
  `tracing` and `libc`,
  but no `windows-sys` entry and no `thiserror` entry.
  Both would need catalog entries or an exception if this crate entered the repository.
- Source size:
  `wc -l` over the workspace Rust sources reports 4,384 lines total;
  `crates/cocoon-platform/src/windows.rs` is 586 lines,
  `crates/cocoon-platform/src/linux.rs` 393,
  `crates/cocoon-platform/src/macos.rs` 429,
  `crates/cocoon-fs` 682,
  `crates/cocoon-core` 285,
  `crates/cocoon-cli/src` 1,360,
  `crates/cocoon-cli/tests` 190,
  `crates/cocoon-runtimes` 405.
  Line counts include tests and comments.

## Job object source evidence

### Job creation, kill-on-close and process assignment exist

```rust
// cocoon-sandbox@0a66ec12:crates/cocoon-platform/src/windows.rs:60-71
fn setup_job_object(&self, limits: &ResourceLimits) -> Result<HANDLE, CocoonError> {
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return Err(CocoonError::Platform(
                "Failed to create Windows Job Object".into(),
            ));
        }

        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        let mut limit_flags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
```

```rust
// cocoon-sandbox@0a66ec12:crates/cocoon-platform/src/windows.rs:317-337
// Spawn process
debug!("Spawning sandboxed process {:?}", config.executable);
let mut child = cmd.spawn().map_err(|e| {
    if e.kind() == std::io::ErrorKind::NotFound {
        CocoonError::RuntimeNotFound(config.executable.to_string_lossy().to_string())
    } else {
        CocoonError::Io(e)
    }
})?;

// Assign child process to Job Object
unsafe {
    let child_handle = child.as_raw_handle() as HANDLE;
    let assign_res = AssignProcessToJobObject(job_handle, child_handle);
    if assign_res == 0 {
        let _ = child.kill();
        return Err(CocoonError::Platform(
            "Failed to assign process to Windows Job Object".into(),
        ));
    }
}
```

- Job creation:
  `crates/cocoon-platform/src/windows.rs:62` calls `CreateJobObjectW(null, null)`.
- Kill-on-close:
  `crates/cocoon-platform/src/windows.rs:70-71` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` together with
  `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`.
- Limit application:
  `crates/cocoon-platform/src/windows.rs:69-107` also sets memory limits,
  `JOB_OBJECT_LIMIT_PRIORITY_CLASS` and optional `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`,
  then calls `SetInformationJobObject` with `JobObjectExtendedLimitInformation`.
  Lines 115-159 add CPU rate control and desktop,
  clipboard and handle UI restrictions.
- Assignment:
  `crates/cocoon-platform/src/windows.rs:314-337` spawns a child with `Command::spawn`
  and assigns `child.as_raw_handle()` after the spawn returns.
  The child is not started suspended and no creation-time job attribute is used.
  A child created by the child in the window between spawn and assignment can leave the job.
- Termination:
  `crates/cocoon-platform/src/windows.rs:429-465` calls `TerminateJobObject(job_handle, 1)` on timeout or wait error.
- Close on return:
  `crates/cocoon-platform/src/windows.rs:188-202` wraps the job handle in a private
  `JobGuard` whose `Drop` calls `CloseHandle(job_handle)`;
  the guard lives only for one `execute` call.

### It can contain only children it starts, not the caller

- Public API of `cocoon-platform`:
  `crates/cocoon-platform/src/lib.rs:11-35` exports `WindowsJobObjectDriver`
  and `get_default_driver`;
  `crates/cocoon-core/src/traits.rs:5-14` defines `SandboxDriver` with only `name`,
  `is_available` and `execute`.
  `crates/cocoon-platform/src/windows.rs:39` exports `get_host_physical_memory_mb`
  and lines 52-57 export `WindowsJobObjectDriver::new`.
  `setup_job_object` at `windows.rs:60` is private,
  and no public function returns the job handle or accepts a process handle.
- No current-process assignment:
  searching the clone for `GetCurrentProcess`,
  `AssignProcessToJobObject`,
  `CreateJobObject`,
  `TerminateJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` found only `crates/cocoon-platform/src/windows.rs`.
  `AssignProcessToJobObject` is called once at line 330 with the spawned child handle,
  never with the calling process.
- Consequence:
  a Rust program can call `SandboxDriver::execute` to spawn one executable inside a job,
  but it cannot place itself in the job.
  To have a worker and its descendants inside a job,
  some other process must call `execute` to spawn the worker,
  which adds a supervisor process in front of the worker.
- Prompt-end pipe:
  `execute` blocks in `child.try_wait()` or `child.wait()` (`windows.rs:429-471`)
  until the child exits or the configured timeout expires.
  It does not read or watch the shell's pipe,
  exposes no cancellation or terminate method,
  and gives no access to the job handle.
  Closing the worker's pipe does not end the job unless the worker later exits
  or another process kills the process that holds the job handle.

### What the crate adds beyond a job object

- It is a sandbox driver,
  not a job-object wrapper.
  `windows.rs:176-186` creates a `VirtualView`,
  locks read-only mounts and computes environment redirects before any process starts.
- `windows.rs:208-217` changes the working directory to the supplied directory,
  first mount or ephemeral scratchpad.
- `windows.rs:219-315` clears the environment unless `inherit_env`,
  removes credential and IPC variables,
  sets proxy sink values when `allow_network` is false,
  masks GPU variables when `allow_gpu` is false,
  and injects debugger and VFS environment variables.
- `windows.rs:309-420` pipes standard input,
  standard output and standard error,
  spawns reader threads and buffers output up to `max_output_bytes`.
- Default `ResourceLimits` in `crates/cocoon-core/src/config.rs:75-88` sets `timeout` 30 seconds,
  `cpu_limit_pct` 95,
  `allow_network` false,
  `max_processes` 32,
  `max_output_bytes` 10 MiB,
  `disk_limit_mb` 512 and `allow_gpu` true.
  `windows.rs:73-86` also clamps memory to 95 percent of host physical memory,
  and lines 505-511 verify workspace breakouts and disk quota after execution.
- So using the library from the worker would add a supervisor process
  and a full sandbox behaviour layer (filesystem view,
  working-directory redirect,
  environment filtering,
  network proxy sink,
  resource caps,
  timeouts and output capture) beyond the job object.
  It does not add an async runtime.

## Tests and CI

- CI workflow `.github/workflows/ci.yml` runs on push to `main`,
  pull requests and `workflow_dispatch`:
  `cve-security-audit` runs `rustsec/audit-check` on `ubuntu-latest` (`ci.yml:18-27`);
  `static-analysis` runs `cargo fmt --all -- --check`
  and `cargo clippy --all-targets --all-features -- -D warnings` on `ubuntu-latest` (`ci.yml:32-49`);
  `unit-and-regression-tests` runs on `ubuntu-latest`,
  `windows-latest` and `macos-latest` with `cargo check --all-targets`,
  `cargo test --all --verbose` and `cargo build --release` (`ci.yml:54-78`).
- Release workflow `.github/workflows/release.yml:43-72` repeats the CVE audit and
  cross-platform test matrix before building binaries and publishing crates.
- Windows tests:
  `crates/cocoon-platform/src/windows.rs:577-586` contains one test,
  `test_app_container_profile_creation`,
  which tests the AppContainer profile helper.
  No test creates a job object,
  sets kill-on-close,
  assigns a process or verifies descendant termination.
- Other tests:
  `crates/cocoon-platform/src/macos.rs:366-428` has two SBPL profile tests;
  `crates/cocoon-core/src/config.rs:179-245` has four configuration tests;
  `crates/cocoon-fs/src/scratchpad.rs:252-295` and
  `crates/cocoon-fs/src/virtual_view.rs:376-399` have filesystem tests;
  `crates/cocoon-runtimes/src/preset.rs:301-401` has runtime preset tests;
  `crates/cocoon-cli/tests/regression_tests.rs:1-190` has regression tests for defaults,
  presets,
  scratchpad cleanup and a local memory formula;
  `crates/cocoon-cli/src/mcp.rs:434-493` has MCP protocol tests.
  None tests a Windows job object.
- Fuzzing and mutation:
  searching the clone for `fuzz`,
  `mutant`,
  `proptest`,
  `quickcheck`,
  `arbitrary`,
  `miri`,
  `tarpaulin`,
  `llvm-cov` and `coverage` found no fuzz,
  mutation or coverage configuration in the repository.

## Maintenance sample

- Repository history from `gh api repos/sunilksundaram/cocoon-sandbox/commits?per_page=100`:
  28 commits total,
  all authored by `Sunil K Sundaram`,
  from initial commit on 2026-10-29 to commit `0a66ec1266eb` on 2026-12-06.
  The repository is about five weeks old at access.
- Releases:
  five GitHub releases and tags,
  `v0.1.0` on 2026-10-30 through `v0.3.0` on 2026-11-01,
  all created by `github-actions[bot]` through the release workflow.
  No release exists for the licence-change commit on 2026-12-06;
  crates.io latest version for `cocoon-platform` and `cocoon-sandbox` is still `0.3.0` from 2026-11-01.
- Tracker:
  `gh api repos/sunilksundaram/cocoon-sandbox/issues?state=all&per_page=100` returned an empty list;
  `gh api repos/sunilksundaram/cocoon-sandbox/pulls?state=all&per_page=100` returned an empty list.
  The repository metadata reports zero open issues,
  zero stars and zero forks.
- Maintainer concentration:
  all sampled commits,
  tags and releases come from one person or the repository's own release workflow.
  There is no issue or pull-request sample to judge response time or external review.
  Zero tracker activity is low-signal,
  not proof of health.
- Changelog:
  the repository tree has no `CHANGELOG` file.
  Documentation is in `README.md`,
  `docs/` and two agent skill files.

## Commands run and environment

- Host:
  `Linux 7.3.9-2-cachyos x86_64`,
  time of access 2026-12-20T21:07-05:00 to 2026-12-20T21:11-05:00.
  No container or VM image was used;
  all work was read-only source and API inspection on the host.
- Clone command:
  `gh repo clone sunilksundaram/cocoon-sandbox <scratch>/cocoon-sandbox -- --depth 1`,
  exit 0.
- Revision:
  `git rev-parse HEAD` returned `0a66ec1266eb2c317bd71646e6e328a800aee52e`.
- Registry reads:
  `curl -sS -A 'monochromatic-vet' https://crates.io/api/v1/crates/cocoon-platform/0.3.0`
  and the matching endpoints for `cocoon-sandbox`,
  `cocoon-core` and `cocoon-fs`,
  plus the dependency endpoints,
  exited 0.
- Archive reads:
  `curl -sSL -A 'monochromatic-vet' -o keep/crate-audit/cocoon-platform-0.3.0.crate
  https://static.crates.io/crates/cocoon-platform/cocoon-platform-0.3.0.crate`
  and the matching `cocoon-sandbox` archive fetch exited 0;
  `sha256sum` matched the crates.io checksums of `cocoon-platform` and `cocoon-sandbox`;
  `tar -tzf` and `tar -xOzf` read the archive without executing it.
- GitHub reads:
  `gh api` calls for the repository,
  releases,
  tags,
  commits,
  commit `0a66ec1266eb`,
  issues with `state=all`,
  pulls with `state=all`,
  and contents at `ref=v0.3.0` exited 0.
- Source reads:
  `rg -n`,
  `nl -ba`,
  `wc -l` and `cat` on files inside the clone exited 0.
  No candidate build,
  test,
  binary,
  script or cargo command was run.
  No elapsed time was measured for these short read-only commands.

## Hard-gate assessment

- Base category:
  inspectable open-source local technology,
  Rust library crate `cocoon-platform` (the repository and CLI package are `cocoon-sandbox`).
- Overlays:
  high-trust execution in a shell prompt worker,
  native Win32 FFI boundary,
  multi-platform claim.
- Category fit:
  pass.
  `cocoon-platform` is a Rust Cargo library crate and can be listed as a dependency.
- H1 worker and descendants end at prompt end and host exit or kill:
  fail.
  The job exists only inside `SandboxDriver::execute` and is closed when that call returns.
  `execute` waits for one spawned child or a timeout and has no prompt-pipe watch,
  no cancellation method and no exposed job handle.
  An abrupt kill of the process holding the job handle would trigger kill-on-close,
  but prompt-end close of the worker's pipe does not reach the job through this API.
- H2 worker and started processes are one job object:
  fail for the required use by the worker.
  `execute` assigns only a child it spawns after the spawn returns;
  there is no API to assign the calling worker itself.
  Putting the worker in the job would require an extra supervisor process.
  The spawn-then-assign order also leaves a child-spawn window before assignment.
- H3 no stored process number and no job-control change:
  pass in mechanism,
  because the shell stores no process number and the job handle is internal.
  The missing prompt-end close path is recorded under H1.
- H4 licence,
  inspectability and provenance:
  pass on compatibility and inspectability,
  with a licence-declaration defect.
  Source is public and matches the crates.io checksum and tag commit,
  and both declared licences are LGPL-3.0-or-later compatible.
  The repository's LICENSE file conflicts with `Cargo.toml`,
  `README.md` and `pyproject.toml`,
  the published crate declares MIT but contains no LICENSE file,
  and the HEAD LICENSE file is an Apache notice without the full Apache terms.
- H5 accepted design fit:
  fail.
  The brief states the worker is a Rust program that runs no supervisor process of its own.
  This library only wraps a spawned child and requires a supervisor process,
  so it cannot be used by the worker to contain the worker itself.
  It also adds the full sandbox layer and defaults listed in section `What the crate adds beyond a job object`.
- Security boundary and reproducible path:
  no runtime validation ran and no execution manifest exists.
  This evidence stop does not assert a security failure beyond hard constraints H1,
  H2 and H5.

## Outcome

Exits before finalist validation on hard constraints H1,
H2 and H5.
It is not hard-gate confirmed,
not a finalist,
not validated,
not scored and not recommended.

Deciding evidence:
`cocoon-platform` can create a Windows job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
and assign a child it spawns through `SandboxDriver::execute`,
but it cannot assign the calling worker,
exposes no job handle or prompt-end cancellation,
and requires both an extra supervisor process and a full sandbox layer beyond the job object.
Its licence files also contradict its manifests,
which would need correction before any later use.
