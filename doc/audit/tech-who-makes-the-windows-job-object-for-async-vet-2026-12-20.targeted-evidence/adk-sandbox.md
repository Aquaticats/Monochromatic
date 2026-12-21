# Targeted source evidence: `adk-sandbox` 3.0.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `adk-sandbox` `3.0.0`,
  source repository [`zavora-ai/adk-rust`](https://github.com/zavora-ai/adk-rust),
  commit `8682dabb43c73e4f1d8ea88d8767e7614b4f0302`,
  crates.io checksum `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell` and `How it is built`.
- Started:
  2026-12-20T21:06:15-05:00.
- Last updated:
  2026-12-20T21:12:00-05:00.
- Active audit owner:
  the Pi targeted-evidence run `target-evidence-job-object-adk-sandbox-1`
  in the main checkout `~/Monochromatic` on branch `main`.
  No second reviewer checked this record.
- What was done and checked:
  read the vet report and governing skill whole,
  cloned `zavora-ai/adk-rust` at the recorded commit with `gh repo clone ... -- --depth 1`,
  downloaded the published `adk-sandbox` `3.0.0` crate archive from crates.io and compared
  its checksum and key source files with the clone,
  read the manifest,
  licence,
  `process_tree` source,
  Windows enforcer spawn path,
  tests and CI workflows,
  queried crates.io metadata and the GitHub API for repository metadata,
  releases,
  recent issues,
  recent pull requests and commit authors,
  and wrote only this file.
  No candidate code was built,
  tested or executed.
- What is open:
  Windows guest validation,
  including the worker's self-containment path or a supervisor process decision,
  host exit and host kill,
  the pipe watcher,
  nested-job behaviour in the owner's terminal tree,
  scoring and recommendation.
- Outcome:
  hard-gate confirmed;
  becomes a finalist for the Windows guest validation task.
  It is not validated,
  scored or recommended.

## Candidate identity and provenance

- Candidate and version:
  `adk-sandbox` `3.0.0`,
  a Rust Cargo library crate in the ADK-Rust workspace
  (`adk-sandbox/Cargo.toml:1-15`,
  workspace `Cargo.toml:141-148`).
- Discovery source in the vet report:
  crates.io query `JobObject`,
  entry `adk-sandbox` in section `New discovery candidates and screening ledger`,
  listed under `Serious alternatives after category screening`.
- Repository:
  `https://github.com/zavora-ai/adk-rust`,
  default branch `main`,
  not archived,
  licence reported as `Apache-2.0`,
  created 2025-11-23T09:24:22Z,
  pushed 2026-12-20T08:50:16Z.
  Source:
  `gh api repos/zavora-ai/adk-rust` at 2026-12-21T02:09Z.
- Cloned commit:
  `8682dabb43c73e4f1d8ea88d8767e7614b4f0302`,
  dated 2026-12-20T11:50:13+03:00,
  subject `test(core): move the end-user identity tests out of src (#1676)`.
  The clone is shallow at `main` HEAD,
  which matched the commit recorded by the vet report's category screening.
  Clone command,
  working directory `/home/user/temp/agent/target-evidence-job-object-adk-sandbox-1-scratch`:

```console
# command run under the run's own systemd scope
gh repo clone zavora-ai/adk-rust \
  /home/user/temp/agent/target-evidence-job-object-adk-sandbox-1-scratch/adk-rust \
  -- --depth 1
```

Exit status 0.
Clone path is scratch and expires;
every citation uses repository-relative paths.
- Published crate:
  crates.io `adk-sandbox` `3.0.0`,
  published 2026-11-30T23:22:32Z by crates.io user `jkmaina`
  (James Karanja Maina),
  checksum `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`,
  rust-version `1.95`,
  edition `2024`,
  licence `Apache-2.0`.
  Source:
  crates.io API `https://crates.io/api/v1/crates/adk-sandbox`
  and `.../adk-sandbox/3.0.0`,
  accessed 2026-12-21T02:09Z.
- Published archive checks:
  downloaded `https://crates.io/api/v1/crates/adk-sandbox/3.0.0/download`
  to the run scratch folder and ran `sha256sum`;
  the archive hash equals the crates.io checksum above.
  Its `.cargo_vcs_info.json` names git sha1 `e0a25a476ece00df131e3cd40362f66fa64ed06b`,
  which is older than the cloned commit `8682dabb43c73e4f1d8ea88d8767e7614b4f0302`.
  The published archive's `src/process_tree.rs`,
  `src/lib.rs` and `src/sandbox/windows.rs` have the same SHA-256 as the clone:
  `4031ca2e0621edcb10e2a18f1c499508c504cb58d46a777a2395f3d9bcad4feb`,
  `e5b907c185315c728e650b4a83f44a48784bbd14ed8d78bdc5a6edebc5695546`,
  `549bd418454c14ed03e83a9dc40ac206276e9f212ca964900e8ff48e12e43e3c`.
  The clone's `adk-sandbox/Cargo.toml` differs from the published
  `Cargo.toml.orig` in the optional `wasmtime` and `wasmtime-wasi` requirement
  (`48.0.12` in the clone,
  `48.0.10` in the published archive) and adds the `Win32_System_LibraryLoader` feature to `windows-sys`.
  The published crate excludes `tests/` (`adk-sandbox/Cargo.toml:13`).
- Licence:
  workspace `Cargo.toml:145` declares `license = "Apache-2.0"`;
  `adk-sandbox/LICENSE` is a symlink to the repository `LICENSE`,
  an Apache License 2.0 text.
  crates.io metadata reports `Apache-2.0`.
  The vet report's screening recorded H4 pass;
  this evidence confirms the same licence and public source.
- Key source checksums read from the clone:
  - `adk-sandbox/Cargo.toml`:
    `dc9171866a0a2cb495b1986dbef60db68cfe35b4834063b38ae006d190edacf6`;
  - `adk-sandbox/src/process_tree.rs`:
    `4031ca2e0621edcb10e2a18f1c499508c504cb58d46a777a2395f3d9bcad4feb`;
  - `adk-sandbox/src/lib.rs`:
    `e5b907c185315c728e650b4a83f44a48784bbd14ed8d78bdc5a6edebc5695546`;
  - `adk-sandbox/src/process.rs`:
    `25181afe81d9cad5e68144aec4b9aac4f5808b73332ad295be3f08daae625671`;
  - `adk-sandbox/src/sandbox/windows.rs`:
    `549bd418454c14ed03e83a9dc40ac206276e9f212ca964900e8ff48e12e43e3c`;
  - `adk-sandbox/tests/process_tree_tests.rs`:
    `44fc7f55aa726a699c11df50337f0b217a3e89d2cd1bc03d4c0e7f7d96c965b3`;
  - `Cargo.toml`:
    `6e1808e4b92b60aaa722101f893391fc7e8ed72f4530b621192ba7d00cca5b5c`;
  - `LICENSE`:
    `75c91d4587134adaa466af42d736b92aaae1ad52dcb1ddd6dd14fe79a8516c5f`;
  - `.github/workflows/ci.yml`:
    `d70ebe413161b913314f4d29cac6d028e27d0caa537e3d3837593d101ecfcc8c`;
  - `.github/workflows/ci-merge.yml`:
    `60d7cc62751cca8bd67153177a9ff57feda566ab1af1c4b6273855d6198372ce`.
- No tags point at the cloned commit (`git tag --points-at HEAD` was empty);
  repository tag `v3.0.0` exists and GitHub release `v3.0.0` was published 2026-11-30T23:54:16Z.
  Source:
  `gh api repos/zavora-ai/adk-rust/tags`
  and `gh api repos/zavora-ai/adk-rust/releases`.
  Releases `v2.3.0` (2026-10-09),
  `v2.2.0` (2026-09-01),
  `v2.1.0` (2026-08-25) and `v2.0.0` (2026-08-17) precede it.
  The repository-wide stability table marks `adk-sandbox` Stable,
  with `sandbox-windows` and remote backends Beta
  (`STABILITY.md:50`,
  `STABILITY.md:121-122`).
  `process-tree` is listed separately as an opt-in feature
  (`adk-sandbox/src/lib.rs:46`,
  `adk-sandbox/README.md:41`);
  the README places `process-tree` at feature level,
  not in the Beta label.

## Licence and dependency surface

- Manifest and features:
  `adk-sandbox/Cargo.toml:68-99`.
  Default feature is `["process"]`.
  `process-tree = ["dep:windows-sys"]`
  (`adk-sandbox/Cargo.toml:95`),
  and `sandbox-windows = ["process-tree"]`
  (`adk-sandbox/Cargo.toml:91`).
  `process_tree` is compiled only with `all(windows, feature = "process-tree")`
  (`adk-sandbox/src/lib.rs:79-80`);
  on Unix the same feature selects `process_tree_unix.rs`
  (`adk-sandbox/src/lib.rs:82-84`).
- Unconditional runtime dependencies on every target
  (`adk-sandbox/Cargo.toml:17-25`):
  `adk-core` (workspace crate,
  same repository and author),
  `async-trait`,
  `serde` with `derive`,
  `serde_json`,
  `tokio` `1.53.3` with features `process`,
  `time`,
  `io-util`,
  `fs`,
  `rt`,
  `sync` and `macros`,
  `thiserror` `2`,
  `tracing`,
  `tempfile` `3.10`.
  On Unix also `libc`.
  On Windows also `find-msvc-tools` `0.1.9`
  (`adk-sandbox/Cargo.toml:53-54`),
  used only by `ProcessBackend` to discover `link.exe` (`adk-sandbox/src/process.rs:468-471`).
  These unconditional dependencies are present even with `default-features = false, features = ["process-tree"]`.
- Optional `windows-sys` dependency:
  `windows-sys = "0.61"` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_Security_Authorization`,
  `Win32_Storage_FileSystem`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_JobObjects`,
  `Win32_System_LibraryLoader`,
  `Win32_System_Pipes`,
  `Win32_System_SystemInformation` and `Win32_System_Threading`
  (`adk-sandbox/Cargo.toml:55-66`).
  Enabling `process-tree` pulls this optional dependency on Windows.
  `windows-sys` is not re-exported.
- Other optional dependencies,
  not enabled by `process-tree`
  (`adk-sandbox/Cargo.toml:27-46`):
  `wasmtime` and `wasmtime-wasi` (feature `wasm`),
  `chrono` (`egress-proxy`),
  `tar` and `uuid` (`workspace`),
  `bollard` and `futures` (`workspace-docker`),
  `reqwest` and `base64` (`remote-e2b`),
  `reqwest` (`remote-daytona`),
  and `tonic`,
  `tonic-prost` and `prost` (`remote-modal`).
- Same-author and transitive surface:
  `adk-core` is a same-organisation,
  same-author workspace crate at version `3.0.0`.
  Its unconditional dependencies read from `adk-core/Cargo.toml:16-30` are `async-trait`,
  `futures`,
  `serde`,
  `serde_json`,
  `thiserror`,
  `tokio` with `macros`,
  `rt`,
  `sync` and `time`,
  `tracing`,
  `uuid`,
  `chrono`,
  `url` `2.5` with `serde`,
  and `sha2`.
  Its optional dependencies (`rustls`,
  `cron`,
  `chrono-tz`,
  `hmac`,
  `base64`,
  `reqwest`,
  `http`,
  `ort`) are behind features that `adk-sandbox`'s `process-tree` feature does not enable.
  The workspace lock at the clone records the resolved dependency list for
  `adk-sandbox` and `adk-core` in `Cargo.lock`,
  including the workspace's optional features;
  this record does not claim a minimal resolved closure because no build or dependency resolution of the candidate ran.
  The direct minimal surface already includes an async runtime,
  the ADK core framework crate,
  serialization and error crates,
  and a Windows binding crate.
- Build scripts and prepared artifacts:
  `find adk-sandbox` found no `build.rs`,
  no C or C++ source,
  no prebuilt `.exe`,
  `.dll`,
  `.wasm` or binary file under `adk-sandbox`.
  The crate ships committed generated Rust for the optional Modal gRPC
  backend under `adk-sandbox/src/workspace/remote/modal/proto/`,
  with `.proto` sources in `adk-sandbox/proto/modal/`;
  that code is not compiled or reachable under `process-tree`.
  No lifecycle scripts exist in a Rust Cargo crate without `build.rs`.
  The repository's supply-chain CI runs `cargo deny check` and `cargo audit`
  in `.github/workflows/ci-nightly.yml:229-264`,
  with `deny.toml` allowing permissive licences plus `MPL-2.0`.
- What it adds beyond the job object:
  using the public `JobObject` does not require a separate supervisor process;
  the library is called in-process.
  It does require the whole `adk-sandbox` crate with its unconditional `tokio` runtime and `adk-core` dependency graph,
  and the `process-tree` feature's `windows-sys` dependency.
  The optional sandbox enforcer (`sandbox-windows`),
  WASM backend and workspace or remote backends are not needed for `JobObject`,
  but the crate's source and feature table carry that surface.
  The default `process` feature's `ProcessBackend` does not use `JobObject` on Windows:
  it sets `kill_on_drop(true)` and only sets a Unix process group under
  `cfg(unix)` (`adk-sandbox/src/process.rs:566-577`);
  no `process_tree` reference appears in `process.rs`.
  An application that depends on `adk-sandbox` with the default feature alone does not get the Windows job object.

## Production source: job creation, kill-on-close and assignment

All citations in this section are from the clone at commit `8682dabb43c73e4f1d8ea88d8767e7614b4f0302`,
which has the same `process_tree.rs` SHA-256 as the published `3.0.0` archive.

- Imports and constants:
  `adk-sandbox/src/process_tree.rs:29-35` imports `AssignProcessToJobObject`,
  `CreateJobObjectW`,
  `IsProcessInJob`,
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `QueryInformationJobObject`,
  `SetInformationJobObject` and `TerminateJobObject`.
  `CREATE_SUSPENDED` is re-exported at `adk-sandbox/src/process_tree.rs:63`.
- Job creation and default kill-on-close:

```rust
// adk-sandbox/src/process_tree.rs:130-140
pub fn new() -> io::Result<Self> {
    // SAFETY: both arguments may be null: no security attributes and no name.
    let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `handle` was just created and nothing else owns it.
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    let job = Self { handle, companions: Companions::default() };
    job.kill_on_close(true)?;
    Ok(job)
}
```

The handle is wrapped in `std::os::windows::io::OwnedHandle`
(`adk-sandbox/src/process_tree.rs:137`),
so its drop closes the job handle.
`JobObject` has an `AsHandle` implementation exposing a borrowed handle
(`adk-sandbox/src/process_tree.rs:386-389`).
- Kill-on-close limit:

```rust
// adk-sandbox/src/process_tree.rs:366-382
pub fn kill_on_close(&self, kill: bool) -> io::Result<()> {
    self.companions.released.store(!kill, std::sync::atomic::Ordering::SeqCst);
    // SAFETY: the structure is plain data for which all zeroes is valid: no limits.
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    if kill {
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    }
    // SAFETY: `limits` is readable and the size passed is its own; the handle is open.
    let set = unsafe {
        SetInformationJobObject(
            self.handle.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if set == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}
```

`new()` sets the limit to `true`;
`kill_on_close(false)` clears the limit to no flags.
No breakaway flag is set anywhere in `adk-sandbox/src` or `adk-sandbox/tests`;
a search for `breakaway`,
`BREAKAWAY` and `SILENT_BREAKAWAY` found no match.
- Assignment:
  `JobObject::assign` calls `AssignProcessToJobObject` at `adk-sandbox/src/process_tree.rs:174-182`:

```rust
// adk-sandbox/src/process_tree.rs:174-182
pub fn assign(&self, process: BorrowedHandle<'_>) -> io::Result<()> {
    // SAFETY: both handles are open for the call.
    if unsafe { AssignProcessToJobObject(self.handle.as_raw_handle(), process.as_raw_handle()) }
        == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

`contain_suspended` opens the suspended process by pid with `PROCESS_SET_QUOTA | PROCESS_TERMINATE`,
creates a new job,
calls `assign` and then resumes the process threads
(`adk-sandbox/src/process_tree.rs:154-166`).
- Termination and waiting:
  `terminate` calls `TerminateJobObject` at `adk-sandbox/src/process_tree.rs:216-222`.
  `terminate_and_wait` and `terminate_and_wait_async`
  (`adk-sandbox/src/process_tree.rs:287-325`) list the job's processes with
  `QueryInformationJobObject(JobObjectBasicProcessIdList)`,
  open each process handle before termination,
  terminate the job,
  and poll `WaitForSingleObject` on the held handles until every process has exited or the deadline expires
  (`adk-sandbox/src/process_tree.rs:392-450`).
  `terminate_and_wait_async` uses `tokio::time::sleep`.
- Resumption of a suspended child:
  `resume_threads` creates a system-wide thread snapshot with `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)`,
  walks entries with `Thread32First` and `Thread32Next`,
  opens threads of the target pid with `OpenThread(THREAD_SUSPEND_RESUME, ...)`
  and calls `ResumeThread`
  (`adk-sandbox/src/process_tree.rs:560-599`).
  This is the same system-wide snapshot pattern the vet report records in `command-group` `5.0.1`
  (`src/winres.rs:117-143` in that candidate).
  The candidate does not use `NtResumeProcess`.
- Windows enforcer spawn path:
  `WindowsEnforcer::spawn_contained` and `run_confined` use
  `JobObject::new()` (`adk-sandbox/src/sandbox/windows.rs:1563-1564`),
  then `create_suspended` starts the child with `CREATE_SUSPENDED`,
  checks `job.contains(...)` and calls `job.assign(...)` while the child is suspended,
  and terminates it on assignment failure
  (`adk-sandbox/src/sandbox/windows.rs:1190-1267`).
  `create_suspended` starts a suspended `cmd.exe` broker process when standard streams are requested,
  assigns that broker to the job,
  and duplicates handles into it
  (`adk-sandbox/src/sandbox/windows.rs:1342-1424`;
  `adk-sandbox/src/sandbox/windows.rs:1397-1398`).
  The enforcer resumes the child after assignment
  (`adk-sandbox/src/sandbox/windows.rs:1578-1582`) and terminates the job on timeout or after the main process exits
  (`adk-sandbox/src/sandbox/windows.rs:1661-1697`).
  The restricted-token enforcer also applies ACL grants and Low labels to policy paths,
  which persist after the call
  (`adk-sandbox/src/sandbox/windows.rs:31-55`).
  This path is optional and is not required to use `JobObject` directly.

## Can it contain the caller itself or only children it starts?

- The crate exposes no `GetCurrentProcess` wrapper,
  no `assign_current_process` method,
  no `CurrentProcess` type,
  and no re-export of `windows-sys`
  (public API read in `adk-sandbox/src/lib.rs:57-95` and `adk-sandbox/src/process_tree.rs:124-390`).
  Its own consumers use `JobObject` to hold children:
  the devtools `bash` tool,
  `McpServerManager`,
  and `WindowsEnforcer::run_confined` and `spawn_contained`
  (`adk-sandbox/src/process_tree.rs:10-14`;
  `CHANGELOG.md:6364-6369`).
- `contain_suspended(pid)` requires a process created with `CREATE_SUSPENDED` and still held by its creator
  (`adk-sandbox/src/process_tree.rs:143-147`),
  so it cannot contain the running caller itself.
- `JobObject::assign(&self, process: BorrowedHandle<'_>)` is public and accepts
  any borrowed process handle the caller already has
  (`adk-sandbox/src/process_tree.rs:168-182`).
  A caller could therefore pass a handle to its own process if it obtains that
  handle from another dependency or unsafe Win32 call;
  the crate itself provides no way to obtain it.
  The crate's examples and internal paths pass child handles or suspended child processes only.
- For this candidate,
  the worker can contain its own children with `JobObject::new()` and
  `contain_suspended(child.id())` or `assign(child.as_handle())`.
  To put the worker itself in the job it would need either:
  - a direct Windows binding call such as `GetCurrentProcess` outside `adk-sandbox`,
    with an unsafe `BorrowedHandle` or `OwnedHandle`,
    then `JobObject::assign`;
  - or an outer supervisor or re-exec process that spawns the worker suspended
    and calls `contain_suspended(worker_pid)`,
    which adds a process the accepted design does not have and is an H5 design change for the owner.
  This is the same class of gap the vet report records for `process-wrap`,
  `command-group` and `processkit` (no current-process assignment),
    except that `adk-sandbox` does expose a public `assign` taking an arbitrary handle.
  The open preference in the vet report for a supervisor or launcher process also covers this candidate;
    a finalist validation task must state which path it tests.
- No runtime test or guest test for self-assignment or a worker in a job that
  is the caller itself exists in the repository's `process_tree_tests.rs`.
  That test file tests suspended child shells and their descendants.

## Tests and CI

- `adk-sandbox/tests/process_tree_tests.rs` is gated by `#![cfg(all(windows, feature = "process-tree"))]`
  (`adk-sandbox/tests/process_tree_tests.rs:1-6`).
  It starts `cmd.exe` suspended with `CREATE_SUSPENDED` and `kill_on_drop(true)`,
  contains it with `JobObject::contain_suspended(child.id())`,
  and lets it start background `ping` processes
  (`adk-sandbox/tests/process_tree_tests.rs:20-35`).
  Named tests read at lines 100 to 209:
  - `terminate_ends_every_process_the_shell_started`
    asserts at least the shell and two `ping` processes are in the job,
    calls `job.terminate()`,
    and asserts every listed pid ends within ten seconds
    (`adk-sandbox/tests/process_tree_tests.rs:100-113`);
  - `closing_the_job_ends_the_whole_tree` drops the job and asserts every listed pid ends
    (`adk-sandbox/tests/process_tree_tests.rs:115-129`);
  - `a_released_job_leaves_its_processes_running` calls `kill_on_close(false)`,
    duplicates the handle,
    drops the job,
    asserts no listed process ended,
    then terminates through the duplicate handle
    (`adk-sandbox/tests/process_tree_tests.rs:131-151`);
  - `terminate_and_wait_returns_once_no_process_is_left` starts a background file writer and a `ping`,
    asserts the job holds at least two processes,
    calls `terminate_and_wait`,
    asserts the active count is zero,
    asserts held process handles are signalled,
    and asserts the file size does not grow after the call
    (`adk-sandbox/tests/process_tree_tests.rs:153-209`).
- Related Windows enforcer tests in `adk-sandbox/tests/windows_enforcer_tests.rs` include
  `no_descendant_outlives_the_call` around lines 478-489,
  `a_timeout_terminates_the_job` around lines 498-504,
  and `dropping_a_contained_child_ends_every_process_it_started` around lines 569-589.
  These cover the enforcer's `spawn_contained` path.
- No test in the named job-object file assigns the current process or exercises a caller running inside the job;
  no nested-job test was found.
- CI:
  `.github/workflows/ci.yml:727-786` defines the `windows` job on `windows-latest`.
  It runs when the scope classifies the change as touching the `windows` job
  (`scripts/ci-job-crates.txt:23` lists `windows adk-sandbox adk-harness adk-site adk-tool adk-kernel adk-cli`).
  Relevant steps:
  - `cargo test -p adk-sandbox --features process-tree --test process_tree_tests`
    is a named step `Run the Windows process-tree tests`
    (`ci.yml:779-786`),
    together with `adk-tool` and `adk-kernel` process-tree tests;
  - `cargo test -p adk-sandbox --features sandbox-windows --lib sandbox::windows`
    and `cargo test -p adk-sandbox --features sandbox-windows --test windows_enforcer_tests`
    are in the restricted-token enforcer step
    (`ci.yml:762-768`);
  - the workflow also runs `cargo build --workspace`,
    an output-cap smoke test,
    a process-enforcement smoke test,
    and an `adk-harness` shell sandbox integration slice
    (`ci.yml:750-770`).
  `.github/workflows/ci-merge.yml:35-74` runs the full workspace suite on `windows-latest` with
  `cargo nextest run --workspace --profile ci --no-fail-fast`
  after changes land on `main`.
  No fuzz or mutation target was found for `adk-sandbox` or `process_tree`;
  a search for `mutant`,
    `fuzz`,
    `cargo-mutants` in workflows and `adk-sandbox` found only property tests using `proptest` for other modules
  (`adk-sandbox/tests/property_tests.rs`,
  `adk-sandbox/tests/seatbelt_profile_property_tests.rs`,
  `adk-sandbox/tests/bwrap_args_property_tests.rs`,
  `adk-sandbox/tests/policy_*_property_tests.rs`).
- Source quality:
  `adk-sandbox/src` has 36 Rust files and 21,941 lines by `wc -l`;
  `adk-sandbox/src/process_tree.rs` is 599 lines.
  The job path is one small module with `io::Result` errors,
  checked Win32 return values,
  `SAFETY` comments on unsafe blocks,
  no `unwrap` or `expect` outside doc examples,
  and no `panic!` or `todo!` in `process_tree.rs`
  (search at `adk-sandbox/src/process_tree.rs`).
  The crate overall has 102 `unsafe` occurrences in `src`,
  most outside the job module (Windows restricted-token enforcer and Unix code).
  The rest of the crate is a large sandbox framework with Windows restricted-token code,
  Unix enforcers,
  WASM runtime,
  workspace clients and remote provider clients,
  far larger than the job-object responsibility.
  The repository uses `deny.toml` supply-chain policy and has no workspace
  `[workspace.lints]` section read in the root manifest.

## Maintenance audit

Access date for GitHub queries:
2026-12-21T02:09Z to 2026-12-21T02:12Z.
Queries used `gh api` search and repository endpoints;
issue and pull-request search results were sorted by `updated` descending,
filtered to `updated:>=2025-12-21`.

- Maintenance sample size:
  169 issues were updated in the last 12 months
  and 1,492 pull requests were updated in the last 12 months.
  The skill's rule for more than 20 items was applied:
  the 10 most recently updated issues and the 10 most recently updated pull
  requests were inspected without cherry-picking.
- Repository activity:
  default branch `main`,
  pushed 2026-12-20T08:50:16Z,
  not archived,
  808 stars,
  127 forks,
  open issues count 2 at query time
  (`gh api repos/zavora-ai/adk-rust`).
  Recent commit sample of the last 100 commits by author login:
  95 by `jkmaina`,
  4 by `dependabot[bot]`,
  1 by `mengjunwei`.
  Contributors endpoint:
  `jkmaina` 1,146 contributions,
  next `joseph-wortmann` 50,
  `dependabot[bot]` 43,
  `dux-web` 35,
  `mikefaille` 32.
  Maintainer concentration is high around `jkmaina`.
  `crates.io` publisher is `jkmaina` (James Karanja Maina),
  matching the workspace author and Cargo.toml author.
- Recent issues in the sample of 10:
  9 closed and 1 open.
  The open issue is 1677,
  created and updated 2026-12-20T15:45:18Z by `Suresh-cqu`,
  with no comments.
  The closed issues include 1623 and 1622 by `mikefaille`,
  1594 by `Suresh-cqu`,
  1583 and 1573 by `juusirantala`,
  1571 by `mengjunwei`,
  726 by `georgeatparallel`,
  902 by `dux-web`,
  and 1260 by `kharkevich`.
  Maintainer `jkmaina` (association `COLLABORATOR`) replied on:
  - 1623 with an implementation summary in PR 1674,
    followed by a contributor reply raising a collaboration concern;
  - 1622 with an implementation summary in PR 1673;
  - 1594 with the three test names and the issue-first workflow;
  - 726 accepting the documentation shape and later closing for inactivity;
  - 1260 closing with a design and the PR shape that reopens it;
  - 902 with a review comment and later a closing design answer.
  Maintainer actions beyond comments include closing issues,
  linking to pull requests and merging implementations
  (for example PR 1673,
    PR 1674 and PR 1667).
  Issues 1583,
    1573 and 1571 were closed without comments,
  with the fix landed in the repository;
  the sample shows active triage and closing,
  though external contributors also raised collaboration and review-depth concerns in issue 1623.
- Recent pull requests in the sample of 10:
  8 merged by `jkmaina` and 2 closed without merge,
  all with zero review submissions returned by the API.
  Authors:
  5 by `jkmaina`,
  5 by `dependabot[bot]`.
  All were updated on 2026-12-20.
  Maintainer merge latency in this sample is same day:
  for example PR 1676 created 2026-12-20T08:49:57Z and merged 2026-12-20T08:50:14Z;
  PR 1674 created 06:36:38Z and merged 06:41:07Z;
  PR 1654 by dependabot merged by `jkmaina` 2026-12-20T06:03:34Z.
  The two unmerged PRs in the sample are dependabot updates 1657 and 1658,
  closed without merge,
  with one dependabot comment on 1657.
  No external human pull request appeared in the top 10 by update time.
  The absence of API review records on the merged PRs means the sample shows
  self-merges for the maintainer's own PRs and dependabot PRs;
  it does not show review latency for external human PRs.
- Releases and changelog:
  `adk-sandbox` has 17 versions on crates.io from 2026-03-16 to 2026-11-30;
  latest is `3.0.0` published 2026-11-30T23:22:32Z.
  GitHub release `v3.0.0` published 2026-11-30T23:54:16Z;
  earlier release `v2.3.0` 2026-10-09T16:28:25Z.
  `CHANGELOG.md` has a `[3.0.0] - 2026-11-30` section and an empty `[Unreleased]` section at the clone commit;
  `CHANGELOG.md:6357-6369` records `process_tree::ProcessGroup` and `process_tree::JobObject`,
  including `contain_suspended(pid)` and the consumers that share it.
  Commits touching `adk-sandbox` continue to 2026-12-20
  (`3a38d77d6` 2026-12-20,
  `06c63c3e8` 2026-12-19,
  `2bb6012bc` 2026-12-19),
  after the last release;
  maintenance merges reach `main` continuously and the published crate is about three weeks behind the clone.
- Abandonment and issue health:
  no abandonment notice was found;
  repository is active and releases are recent.
  The single open issue in the top 10 has no maintainer response yet and is less than a day old at query time.
  No security advisory or stale unanswered bug appeared in the sampled top 10.
  The repository has a nightly supply-chain and advisory job
  (`.github/workflows/ci-nightly.yml:229-264`).

## Hard-gate assessment

The vet report's hard constraints are H1 to H5 in section `Context and hard constraints`.
Basis for each assessment is the source and API evidence above;
no runtime measurement was made.

- Category fit:
  pass.
  It is a Rust Cargo library crate (`adk-sandbox/Cargo.toml:1-15`,
  `adk-sandbox/src/lib.rs:57-95`),
  and the program can depend on it as a library.
  The `process_tree::JobObject` API is public under the `process-tree` feature on Windows
  (`adk-sandbox/src/lib.rs:79-80`).
- H1,
  worker and descendants end at prompt end and host exit or kill:
  pass on source mechanics with open runtime validation.
  `JobObject::new()` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `assign` assigns a process handle,
  `TerminateJobObject` and `terminate_and_wait` terminate the tree,
  and dropping the `OwnedHandle` closes the job handle
  (`adk-sandbox/src/process_tree.rs:130-140`,
  `:174-182`,
  `:216-222`,
  `:386-389`).
  The upstream Windows test `closing_the_job_ends_the_whole_tree` drops the job
  and asserts the shell and background processes end
  (`adk-sandbox/tests/process_tree_tests.rs:115-129`).
  Host exit or kill behaviour still needs the Windows guest validation,
  including whether the worker itself is in the job and how the shell pipe is watched.
- H2,
  one job object that ends its processes when closed on Windows x86-64:
  pass on source.
  The crate creates an unnamed job with null security attributes,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assigns processes while suspended or by handle,
  sets no breakaway flags,
  and uses `OwnedHandle` for close on drop.
  Its tests exercise the tree ending on close and termination on Windows CI.
  Nested-job behaviour when the terminal or host already puts the worker in a
  job is not tested here and remains a validation item;
  it relies on the documented Windows 8+ nested job behaviour as other candidates do.
- H3,
  no process number stored by the shell,
  no job-control change,
  no process kept between prompts:
  pass on source shape.
  The library is called by the worker or a process of the worker's design;
  it stores a job handle,
  not a shell-stored pid,
  and uses `child.id()` only transiently inside the worker to open the suspended child.
  The candidate itself changes no shell job control.
  The accepted design's pipe closure still has to end the worker;
  this library provides the job-object half.
- H4,
  inspectable source,
  compatible licence and mapped artifacts:
  pass.
  Apache-2.0 is the workspace and published crate licence;
  source is public at the cloned commit and in the published crate;
  `process_tree.rs` matches the published crate;
  no prebuilt or generated artifact is used on the job path;
  no `build.rs` or lifecycle script was found.
- H5,
  accepted design prompt cycle and any extra process or shell change stated for the owner:
  pass as a library candidate with an open design choice.
  `JobObject` runs in the worker without a supervisor process when the worker calls it directly.
  To contain the worker itself it needs either a direct external current
  process handle call (outside `adk-sandbox`) or an outer supervisor or
  re-exec process that starts the worker suspended and calls `contain_suspended`;
  that supervisor or launcher process would be a design change to state for the owner before adoption.
  The candidate does not add a shell change by itself and does not store a process between prompts.
  The dependency addition includes an async runtime and the ADK sandbox crate,
  which is a scoring and audit-surface concern,
  not an H5 failure.
- Screening hard gates from the skill:
  category fit passes;
  licence passes;
  source available and inspectable;
  provenance maps the published checksum to a source commit and the key job source matches the clone;
  the native Win32 boundary is explicit in inspected source with no unknown build artifact;
  reproducible validation has an inspectable path through the crate's Windows test and CI;
  Windows x86-64 is a supported target and its CI runs on `windows-latest`.
- High-trust inspectability:
  pass on source.
  The job object file is small,
  readable,
  error-checked and commented,
  though the whole crate is large and the Windows enforcer adds substantial native code and optional sandbox features.
- Maintenance:
  active,
  same maintainer concentration and daily activity;
  not a screening hard-gate failure.
  The latest published `3.0.0` predates some clone commits,
  but the job-object source matches the published archive.

## Outcome and reason

Hard-gate confirmed;
it becomes a finalist for the Windows guest validation task.

Reason:
the candidate supplies the required Windows job object in inspectable
Apache-2.0 source with kill-on-close enabled by default,
explicit process assignment,
termination and close on drop,
no breakaway flags,
Windows CI tests that assert descendant trees end,
an active repository and a mapped published crate checksum.
No hard gate failed.
The missing self-containment helper and the extra async runtime and sandbox
crate surface are integration and scoring concerns recorded for finalist validation and later scoring.
This record does not validate runtime behaviour,
does not score and does not recommend.

Open validation items for the finalist task:

- whether the worker will use `JobObject::assign` with its own process handle obtained outside `adk-sandbox`,
  or an outer supervisor or re-exec process with `contain_suspended`,
  and whether the owner accepts that extra process;
- whether the worker can see shell pipe closure and end the job,
  including when the PowerShell host is killed;
- behaviour when the worker is already in a Windows job from the terminal or host;
- the cost of the `resume_threads` system-wide thread snapshot path if the
  worker starts `git` or other children suspended;
- the minimal build and transitive licence closure with `default-features = false, features = ["process-tree"]`;
- the dependency addition against the repository Rust catalog
  (`windows-sys` `0.61` and `adk-core` and its transitive crates are not in the catalog read by the vet report).

## Evidence limits and what was not done

- No candidate code was built,
  tested or executed;
  no Cargo build,
  test,
  binary,
  script or Windows guest ran.
  All findings come from source,
  local file hashes,
  crates.io API responses and GitHub API responses.
- The clone is shallow at `main` HEAD commit `8682dabb43c7`,
  not at the published `3.0.0` commit `e0a25a476ece00df131e3cd40362f66fa64ed06b`.
  The three files relevant to the job object
  (`src/process_tree.rs`,
  `src/lib.rs`,
  `src/sandbox/windows.rs`) have identical SHA-256 in both,
  and the manifest difference is limited to optional wasmtime pins and one `windows-sys` feature.
- The exact minimal transitive dependency closure and transitive licence list were not resolved by a build.
  Direct manifest dependencies and `adk-core`'s unconditional manifest dependencies were read;
  the workspace lock includes optional features and was not treated as the minimal closure.
- Maintenance evidence is a sample of the 10 most recently updated issues and 10 most recently updated pull requests,
  not every issue or pull request.
  Review latency for external human pull requests is not measured because none
  appeared in the top 10 pull-request sample.
- No Windows guest,
  host kill or nested-job runtime check was performed,
  and no second-vendor or second-agent review ran.
  This record is unapproved and non-final.

## Commands run

Host:
Linux `x86_64`,
CachyOS,
working directory `/home/user/temp/agent/target-evidence-job-object-adk-sandbox-1-scratch`.
All network commands ran in transient `systemd-run --user --scope` scopes under `agent-work.slice` with task,
memory,
CPU and runtime caps;
no container or VM image was used.
Exit statuses were zero unless stated below.

- `gh repo clone zavora-ai/adk-rust <scratch>/adk-rust -- --depth 1`:
  exit 0.
- `git -C <scratch>/adk-rust rev-parse HEAD` and `git -C <scratch>/adk-rust log -1 --format='%H %cI %s'`:
  returned `8682dabb43c73e4f1d8ea88d8767e7614b4f0302`
  and `2026-12-20T11:50:13+03:00`.
- `curl -sS -L -A 'monochromatic-vet' -o adk-sandbox-3.0.0.crate
  https://crates.io/api/v1/crates/adk-sandbox/3.0.0/download` then `sha256sum adk-sandbox-3.0.0.crate`:
  returned `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`;
  archive listing and file hash comparisons read with `tar -tzf` and `tar -xOzf`.
- `sha256sum` on the named source and workflow files in the clone:
  values recorded above.
- `gh api repos/zavora-ai/adk-rust`,
  `gh api 'repos/zavora-ai/adk-rust/releases?per_page=10'`,
  `gh api 'repos/zavora-ai/adk-rust/tags?per_page=20'`:
  repository metadata and releases recorded above.
- `gh api --method GET search/issues` with `q=repo:zavora-ai/adk-rust is:issue updated:>=2025-12-21`
  and the same query with `is:pr`,
  `per_page=1` and `per_page=10`,
  `sort=updated`,
  `order=desc`:
  counts 169 issues and 1,492 pull requests;
  the 10 most recent items each were inspected.
- `gh api repos/zavora-ai/adk-rust/issues/<n>/comments` for sampled issues,
  `gh api repos/zavora-ai/adk-rust/pulls/<n>/reviews` and
  `gh api repos/zavora-ai/adk-rust/pulls/<n>` for sampled pull requests:
  comments,
  review counts and merge fields recorded above.
- `gh api 'repos/zavora-ai/adk-rust/commits?per_page=100'`,
  `gh api 'repos/zavora-ai/adk-rust/commits?path=adk-sandbox&per_page=10'`
  and `gh api 'repos/zavora-ai/adk-rust/contributors?per_page=20'`:
  author sample and contributor counts recorded above.
- `rg`,
  `find`,
  `wc`,
  `sha256sum`,
  `git`,
  `python3` and `tar` local reads against the clone:
  read-only;
  no candidate command ran.
- `curl` and `gh` used the network only for public reads;
  no GitHub comment,
  issue,
  release or other service mutation was posted.
