# Targeted source evidence: tauri-kit-sidecar

Not final and not approved.
No candidate is recommended and no candidate is scored in this file.
Only the project declares work complete (rule `SGO`).

## Status and scope

- Status:
  targeted source evidence for `tauri-kit-sidecar` only,
  for the report
  [`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md)
  and the governing skill
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md).
- What was done:
  read the Pi brief rules,
  the governing skill,
  the parent vet report,
  and the candidate's licence,
  manifests,
  job-object source,
  tests,
  CI workflows,
  tags,
  releases,
  changelog,
  commit sample,
  contributors,
  and tracker records;
  cloned `iyulab/tauri-kit` with `gh repo clone iyulab/tauri-kit <scratch>/tauri-kit -- --depth 1`
  under the run scratch folder;
  downloaded the published crate archive to verify its crates.io checksum and `.cargo_vcs_info.json`;
  ran no candidate code.
- What is open:
  all runtime Windows guest validation,
  the exact prompt-cycle behavior when the worker is spawned as a sidecar child,
  the spawn-to-assignment race recorded in the source,
  the owner's choice on adding a supervisor or re-exec process,
  scoring,
  sensitivity,
  ranking,
  and recommendation.

## Candidate and evidence record

- Candidate:
  `tauri-kit-sidecar` `0.36.1`,
  crates.io package `tauri-kit-sidecar` `0.36.1`,
  [`iyulab/tauri-kit`](https://github.com/iyulab/tauri-kit) at tag `v0.36.1`,
  commit `9daf3be7527b31ccbcf4ae062e1d5382285dc64b`,
  commit date `2026-12-12T10:55:33+09:00`,
  crates.io published `2026-12-12T01:56:01Z`,
  crates.io checksum `144411b832d50cbbc54d81ba05c6c1d9d0a933dcf91c7d240cb515b47b55cc1d`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 boundary through `windows-sys`;
  multi-platform claim because the crate also has Unix process-group code.
- Claim and decision relevance:
  whether the Rust worker can depend on this crate as its Windows job-object
  owner and satisfy hard constraints H1 to H5,
  including whether it can contain the worker itself or only children it starts,
  and what it adds beyond the job object.
- Primary URL and sections:
  `https://github.com/iyulab/tauri-kit/tree/v0.36.1/crates/sidecar`,
  `crates/sidecar/src/lib.rs`,
  `crates/sidecar/src/supervise.rs`,
  `crates/sidecar/Cargo.toml`,
  `.github/workflows/ci.yml`,
  `README.md`,
  `CHANGELOG.md`,
  `LICENSE`;
  accessed 2026-12-20.
- Artifact and source mapping:
  the downloaded crate archive `tauri-kit-sidecar-0.36.1.crate` has SHA-256
  `144411b832d50cbbc54d81ba05c6c1d9d0a933dcf91c7d240cb515b47b55cc1d`,
  equal to the crates.io version checksum;
  `.cargo_vcs_info.json` inside the archive records `sha1` `9daf3be7527b31ccbcf4ae062e1d5382285dc64b`
  and `path_in_vcs` `crates/sidecar`;
  the clone at `v0.36.1` resolves to the same commit;
  `crates/sidecar/src/lib.rs` SHA-256 matches the archive copy
  (`ffe95259430f5c4e2da1d64a8d91db88609c1781ddfd53d3b877bf1e94ae4d8e`);
  `crates/sidecar/Cargo.toml` SHA-256 matches the archive copy
  (`a4b0327bd9b9d233ae39fa13ab61258661638bbd3685f6b02745864a0733e3cc`).
- Commands and environment:
  commands ran from `/home/user/Monochromatic` or the run scratch clone on Linux x86_64 (`uname -srm`:
  `Linux 7.3.9-2-cachyos x86_64`);
  no container or VM was used;
  no candidate build,
  test,
  binary,
  script,
  or Windows guest ran;
  `gh repo clone` exited 0,
  the crates.io metadata query exited 0,
  the crate archive download exited 0,
  the `sha256sum` comparison matched;
  elapsed times were not measured and no command output log was retained beyond the findings recorded in this file.

## License and dependency surface

- License:
  workspace and crate both declare MIT
  (`Cargo.toml:8`;
  `crates/sidecar/Cargo.toml:6`);
  `LICENSE` and `crates/sidecar/LICENSE` are the MIT text,
  copyright `2026 iyulab`.
  MIT is compatible with the repository's `LGPL-3.0-or-later` license.
- Default runtime dependencies:
  features are off by default,
  so on Windows the only runtime dependency is `windows-sys = "0.61"` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects`,
  and `Win32_System_Threading`
  (`crates/sidecar/Cargo.toml:12-41`);
  on Unix the only runtime dependency is `libc = "0.2"`
  (`crates/sidecar/Cargo.toml:57-58`).
  The workspace lock resolves `windows-sys` `0.61.2`,
  which depends on `windows-link` `0.2.1`
  (`Cargo.lock:2024-2030,2079-2085`).
  `package/async-prompt/cli/Cargo.lock:650-651` already contains `windows-sys` `0.61.2`.
- Optional features and dependencies:
  `loopback` adds `getrandom`,
  `serde` and `serde_json`;
  `loopback-client` adds `ureq`;
  `relay` adds `http`;
  `pipe` adds `serde_json`
  (`crates/sidecar/Cargo.toml:12-33`).
  None is needed for job-object ownership.
- Dev dependencies:
  `serde_json` for test case tables and `windows-sys` with pipe and file features
  for in-process Windows pipe tests
  (`crates/sidecar/Cargo.toml:43-55`).
- Native,
  Wasm,
  generated and downloaded artifacts:
  no `build.rs`,
  generated bindings,
  prebuilt binary,
  or checked-in native artifact was found in the crate tree;
  the Win32 calls come from the `windows-sys` dependency.
- Lifecycle scripts:
  none found in the crate or workspace manifest.
- Same-author packages and surfaces:
  the `iyulab` organization also owns `iyulab/ChildProcessGuard`,
  the C# job-object library already in the parent ledger at `iyulab/ChildProcessGuard` commit `b13b5b6c7fab`;
  CI invokes the same organization's npm package `npx --yes @iyulab/tauri-kit-dev@0.12.0 public-text ...`
  (`.github/workflows/ci.yml:73-74`);
  `publish-nuget.yml` calls the reusable workflow
  `iyulab/nuget-publish/.github/workflows/request.yml@2166748abf716fb58855228f65fc6b8f78c2780f`
  (`.github/workflows/publish-nuget.yml:79-83`).
  No same-author package is a runtime dependency of `tauri-kit-sidecar`.
- Catalog and policy fact:
  `rust-catalog.toml:163` holds `windows = ">=0.101.0"`;
  it has no `windows-sys` entry,
  and `tauri-kit-sidecar` is not in the catalog.
  Any later adoption needs the repository dependency catalog updated by its normal process;
  this file makes no catalog change.

## Job object source and process containment

### Lines that create the job, set kill-on-close and assign the child

```rust
// tauri-kit@9daf3be7:crates/sidecar/src/lib.rs:540-615
#[cfg(windows)]
mod tree {
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use std::process::{Child, Command, ExitStatus};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// A job object holding the sidecar and everything it starts. Closing the handle — including
    /// when the app exits or crashes — terminates them all.
    pub struct Tree(HANDLE);

    // The handle is an owned kernel object usable from any thread.
    unsafe impl Send for Tree {}
    unsafe impl Sync for Tree {}

    pub fn prepare(_cmd: &mut Command) {}

    /// Assigns the running child to a new job. Anything it starts afterwards joins the job too; a
    /// process it starts in the few microseconds before the assignment would not — closing that
    /// gap needs the child created suspended, which `std::process::Command` does not offer.
    pub fn adopt(child: &Child) -> io::Result<Tree> {
        // SAFETY: plain Win32 calls on handles owned here; every failure path closes the job.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Err(io::Error::last_os_error());
            }
            let tree = Tree(job);
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &limits as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            if AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(tree)
        }
    }

    /// Windows has no signal to ask a process to exit; the app asks through its own channel.
    pub fn request_stop(_child: &Child) {}

    /// The child's handle stays open until it is waited on, so its id cannot be reused meanwhile.
    pub fn exit_status(child: &mut Child) -> io::Result<Option<ExitStatus>> {
        child.try_wait()
    }

    impl Tree {
        pub fn kill(&self, _child: &mut Child) -> io::Result<()> {
            // SAFETY: the job handle is valid for the lifetime of `self`.
            if unsafe { TerminateJobObject(self.0, 1) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            // SAFETY: closing the handle this value owns, once.
            unsafe { CloseHandle(self.0) };
        }
    }
}
```

- What the code does:
  `CreateJobObjectW(NULL, NULL)` creates an anonymous job;
  `SetInformationJobObject` with `JobObjectExtendedLimitInformation` sets only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  `AssignProcessToJobObject` assigns the already-running child handle;
  `Tree::kill` calls `TerminateJobObject`;
  `Drop for Tree` closes the job handle with `CloseHandle`.
  No breakaway limit flag is set.
  No other limit flag or job attribute is set.
  No `PROC_THREAD_ATTRIBUTE_JOB_LIST` or creation-time enrollment path exists.

### When the job is attached and which process it can contain

```rust
// tauri-kit@9daf3be7:crates/sidecar/src/lib.rs:203-235
    pub fn spawn(mut cmd: Command, output: Output) -> io::Result<Self> {
        hide_console(&mut cmd);
        // ...
        tree::prepare(&mut cmd);
        let mut child = cmd.spawn()?;
        let tree = match tree::adopt(&child) {
            Ok(tree) => tree,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
```

- It cannot contain the caller itself.
  The Windows `tree` module is private,
  `tree::adopt` takes `&Child`,
  and the only call sites are `Sidecar::spawn` and `run`
  (`crates/sidecar/src/lib.rs:228,437`).
  No public API accepts the current process or assigns an already-running external process.
  The caller is the app or supervisor outside the job;
  the job contains only the child started by `Sidecar::spawn` or `run` and that child's descendants.
- It spawns the child before assigning it.
  `cmd.spawn()` runs first;
  `tree::adopt(&child)` runs after it returns;
  the source comment at `crates/sidecar/src/lib.rs:562-564` says a process the
  child starts in the few microseconds before assignment would not be in the job,
  and that closing the gap needs a suspended child,
  which `std::process::Command` does not offer.
  The crate does not set `CREATE_SUSPENDED`.
- One job per sidecar child.
  Each `Sidecar` or `run` creates a new job for its one child.
  Spawning several commands through several `Sidecar` values creates several separate jobs,
  not one job containing the caller and all of its descendants.
- How descendants join and the job ends:
  descendants of the assigned child join the job by default because no breakaway limit is set.
  Dropping `Sidecar` or calling `shutdown` calls `TerminateJobObject`;
  `Tree::drop` closes the job handle;
  closing the last handle with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` ends the processes in the job.
  If the caller process exits or crashes while holding the `Tree`,
  the kernel closes the handle and kill-on-close ends the sidecar tree.
  The caller process itself is not ended by this job.
- Prompt-end and host-exit behavior depend on the caller:
  the shell pipe is not part of this crate.
  The caller or a supervisor in front of the sidecar must watch the design's pipe
  and drop or shut down the `Sidecar`,
  or be killed so its job handle closes.
  If no process holding the job watches the pipe and the worker's own process is not the caller holding the handle,
  the prompt-end path is not provided by this crate.

## Library dependability and what it adds beyond the job object

- Can a program depend on it as a library:
  yes.
  The package declares a normal library target at `crates/sidecar/src/lib.rs`
  (`crates/sidecar/Cargo.toml:1-10`;
  crates.io metadata has `has_lib: true` and no binary names),
  is published on crates.io as `tauri-kit-sidecar` `0.36.1`,
  and uses the workspace's `rust-version = "1.91"`
  (`Cargo.toml:6-10`).
  It is a synchronous `std` library with no async runtime dependency.
- Supervisor process requirement:
  the crate itself provides an in-process watcher type,
  `supervise::Supervisor`,
  which runs `thread::spawn` in the caller process
  (`crates/sidecar/src/supervise.rs:252-289,361-363`),
  not a separate supervisor process.
  However,
  because it can only assign a spawned child and cannot assign the caller,
  using it to put the async-prompt worker itself in a job requires an extra
  supervisor or re-exec process that spawns the worker as a sidecar child.
  Using it only for the worker's `git` children would create separate jobs and leave the worker outside every job,
  which does not meet the one job for the worker and its descendants requirement.
  The extra supervisor or re-exec process is a design change for the owner and is recorded here as such,
  not assumed.
- Async runtime:
  none required;
  the crate uses `std::thread` and `std::sync::mpsc`
  (`crates/sidecar/src/lib.rs:61-70`,
  `crates/sidecar/src/supervise.rs:51-59`).
- Sandbox:
  none.
  The crate provides job-object or process-group containment and process lifecycle helpers only.
  It does not restrict filesystem,
  network,
  registry,
  privileges,
  tokens,
  or desktop access.
- Features beyond the job object that come with the default module:
  spawning a command with `CREATE_NO_WINDOW`;
  stdout/stderr discard,
  file draining,
  line readiness waits,
  or piped stdio;
  readiness polling and deadline `run`;
  sidecar status and shutdown;
  background drain threads;
  the in-process restarting `Supervisor`.
  Optional `loopback`,
  `loopback-client`,
  `relay`,
  and `pipe` features add HTTP loopback tokens,
  relay,
  and named-pipe client code and their optional dependencies;
  none is needed for job ownership.
  The source surface of the crate includes `crates/sidecar/src/lib.rs` (764 lines),
  `supervise.rs` (554),
  `loopback.rs` (570),
  `loopback/client.rs` (787),
  `loopback/discovery.rs` (257),
  `loopback/relay.rs` (641),
  and `pipe.rs` (263),
  counted with `wc -l`.

## Provenance, tests, CI and maintenance

- Repository metadata at query time:
  `iyulab/tauri-kit`,
  MIT,
  not archived,
  default branch `main`,
  created `2026-09-01T12:43:27Z`,
  pushed `2026-12-12T02:02:08Z`,
  no stars,
  no forks,
  no open issues,
  `has_issues: true`,
  `has_pull_requests: true`.
- Release provenance:
  tag `v0.36.1` points to commit `9daf3be7527b31ccbcf4ae062e1d5382285dc64b`,
  the clone's `HEAD`;
  the commit subject is `Release 0.36.1`,
  commit date `2026-12-12T10:55:33+09:00`;
  crates.io published `0.36.1` at `2026-12-12T01:56:01Z` by user `birdnamoo` (`uj`);
  crate size reported by crates.io is 61,616 bytes;
  `CHANGELOG.md` has a `0.36.1 - 2026-12-12` entry.
  GitHub Releases list is empty;
  release tags run from `v0.1.0` through `v0.36.1`.
  `CONTRIBUTING.md` says a release is tagged,
  then each crate is published with `cargo publish` from a checkout of the tag,
  and the `.NET` NuGet package is packed by the manually dispatched `publish-nuget.yml` workflow.
- Same commit verification:
  the crate archive's `.cargo_vcs_info.json` names the same commit and `crates/sidecar` path;
  `src/lib.rs` and `Cargo.toml` in the clone and the archive have matching SHA-256 sums.
  The commit API reports the author and committer display name `naroo`
  and `verified: false`.
- Tests:
  `crates/sidecar/tests/process_tree.rs` has real-process tests on the platform shell:
  `shutdown_stops_what_the_sidecar_started` at line 112,
  `dropping_the_sidecar_stops_what_it_started` at line 126,
  the premise control `killing_only_the_child_leaves_its_grandchild_running` at line 142,
  `a_run_past_its_deadline_stops_what_the_process_started_and_returns_at_once` at line 481,
  and `a_piped_sidecar_still_stops_with_everything_it_started` at line 552.
  Those tests exercise child,
  grandchild,
  shutdown,
  drop and deadline paths on Windows and Unix.
  Other suites cover loopback HTTP,
  relay,
  pipe clients and supervisor policy:
  `tests/loopback.rs` (473 lines),
  `tests/relay.rs` (481),
  `tests/pipe.rs` (205),
  `tests/supervise.rs` (337),
  and `tests/cases/supervision.json`.
  No test was found that kills the parent app process to prove job-handle close ends the tree,
  and no test was found for the spawn-to-assignment window.
- CI:
  `.github/workflows/ci.yml` runs a `check` matrix on `ubuntu-latest`,
  `windows-latest` and `macos-latest`:
  license-file compare on Linux,
  `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  and `cargo test --workspace --all-features`
  (`.github/workflows/ci.yml:11-55`).
  It also runs an MSRV check with Rust `1.91` on the same three platforms
  (`.github/workflows/ci.yml:78-91`),
  a public-text Node check using `@iyulab/tauri-kit-dev@0.12.0`
  (`.github/workflows/ci.yml:60-74`),
  `dotnet test` on Linux (`.github/workflows/ci.yml:95-107`),
  and credential tests on Windows and macOS (`.github/workflows/ci.yml:111-119`).
  Windows tests therefore run in CI for this crate and the workspace.
  No fuzz target,
  mutation workflow,
  property-test crate,
  `miri` workflow,
  or coverage report was found in the repository or workflows.
- Maintenance sample:
  `gh api repos/iyulab/tauri-kit/issues?state=all&per_page=100` returned no issues;
  `gh api repos/iyulab/tauri-kit/pulls?state=all&per_page=100` returned no pull requests;
  `gh api repos/iyulab/tauri-kit/releases?per_page=100` returned no releases;
  there are no maintainer comment or action histories to sample.
  A 100-commit API sample shows ongoing commits from 2026-10 through 2026-12-12 across the workspace,
  including the `0.36.1` release commit;
  contributors API lists `zizixmas` and `birdnamoo`,
  with the recent commit sample showing authors `naroo` and `birdnamoo`.
  crates.io reports seven downloads for `0.36.1` at query time.
  Assessment:
  active release cadence in a repository created 2026-09-01,
  many version tags in three months,
  latest release reaches crates.io on the release date;
  tracker activity is zero and low-signal,
  external user base is tiny,
  and maintainer responsiveness cannot be measured from an empty tracker.
  This is not evidence of abandonment,
  but it is weak public support evidence.
- Issue and PR absence:
  zero issue and pull-request records is low-signal,
  not proof of health,
  per the skill.

## Hard-gate outcome

- Category fit:
  pass.
  It is a published Rust Cargo library crate with a library target,
  and on Windows its job code calls the Win32 job-object API through `windows-sys`.
- H1,
  worker and descendants end at prompt end and host exit or kill:
  pass for the job-object mechanism at source level,
  with validation limits recorded.
  The job is created with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  terminated with `TerminateJobObject`,
  and closed on `Drop`;
  closing the handle ends associated processes.
  The caller must hold the handle and see the prompt-end pipe,
  or the caller's own death must close the handle.
  The unsuspended spawn-to-assignment window is a known gap where a child spawned before assignment can escape;
  the job contains only children it spawns,
  not the caller process.
  These are validation items and a limitation on the job's guarantee,
  not an absence of job creation.
- H2,
  one job object for worker and descendants:
  pass with the supervisor or re-exec design change.
  A single `Sidecar` child and its descendants are one kill-on-close job.
  The worker cannot be assigned to the job as the caller;
  the worker must be the child spawned by an extra supervisor or re-exec process.
  Spawning individual commands instead of the worker creates one job per command
  and leaves the worker outside the job.
- H3,
  no stored process number and no shell job changes:
  pass.
  The job holds its own child handle;
  no PowerShell process number,
  `$!`,
  background-job count,
  or job-control change is part of the crate.
  The extra supervisor process is the design question under H5.
- H4,
  inspectable source,
  compatible license,
  artifact mapped to source:
  pass.
  MIT is compatible with `LGPL-3.0-or-later`;
  source and tests are public;
  the crate archive checksum matches crates.io and maps to tag `v0.36.1`
  and commit `9daf3be7527b31ccbcf4ae062e1d5382285dc64b`;
  no prebuilt binary or unknown build artifact is shipped.
- H5,
  accepted design and extra process:
  open preference for the owner.
  Using it to contain the worker itself requires a supervisor or re-exec process,
  which the accepted design does not have.
  The crate also brings sidecar management,
  threads and optional HTTP/pipe features,
  although the default feature set needs only `windows-sys` on Windows.
  This is recorded as a design change for the owner before adoption,
  not assumed.
- Security boundary:
  pass for the required use at source level.
  No network,
  credential,
  or filesystem privilege surface is needed for the default job-object path;
  the optional loopback and pipe features introduce local HTTP tokens and pipes
  but are off by default.
  No third-party code was executed to test the boundary.
- Required platform:
  pass at source and CI level.
  Windows x64 is covered by the Windows `windows-sys` code path and the `windows-latest` CI matrix.
  Runtime behavior on a Windows guest was not exercised by this file.
- Reproducible validation path:
  pass.
  The crate builds from source with Rust `1.91` or current stable,
  has tests and a Windows CI path,
  and maps its published archive to the recorded commit.
  No build or test ran here.
- Outcome:
  hard-gate confirmed,
  becomes a finalist for the later Windows guest validation task,
  with the supervisor or re-exec process as an open owner preference,
  and with the unsuspended spawn-to-assignment window,
  the lack of caller containment,
  the single-job scope per sidecar child,
  and the zero-tracker maintenance sample recorded as validation and later scoring concerns.
  No recommendation and no score are made in this file.
