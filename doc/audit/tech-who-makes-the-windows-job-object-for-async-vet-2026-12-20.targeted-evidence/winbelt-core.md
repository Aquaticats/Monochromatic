# Targeted evidence: winbelt-core 0.4.0

Status:
agent-written on 2026-12-20 by the targeted-evidence run
`pi-target-evidence-job-object-winbelt-core-1`;
read-only against the candidate;
incomplete,
not approved by the owner,
not final.
No third-party code was built,
tested,
installed or run.
This file records evidence for one candidate named in
`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`,
under `Serious alternatives after category screening`.
It records no score,
no ranking and no recommendation,
and it does not edit the vet report.
All claims below rest on repository source,
the published crate archive,
or GitHub and crates.io API responses read on 2026-12-20
from a Linux x86-64 host.
No runtime Windows behaviour was measured.

## Candidate identity and provenance

- Candidate:
  `winbelt-core` `0.4.0`,
  [crates.io](https://crates.io/crates/winbelt-core/0.4.0),
  source repository [`LexianLix/WinBelt`](https://github.com/LexianLix/WinBelt),
  workspace version `0.4.0`.
- Clone:
  made with `gh repo clone LexianLix/WinBelt <scratch>/winbelt-core -- --depth 1`
  into the run's scratch folder;
  this document cites no scratch path.
  Clone HEAD:
  commit `a6d42a71b9577446c22da7bdbaccac6d4f6a40e0`,
  dated 2026-12-20T14:12:57Z,
  subject `docs: lead both READMEs with a reproducible Windows pipeline demo and quick start`.
  Access date:
  2026-12-20.
- Release tag:
  `v0.4.0` is a lightweight tag pointing at commit
  `7f37175f7e6b77919ded7342727c003956134391`,
  dated 2026-12-20T13:57:06Z;
  GitHub release `v0.4.0` was published 2026-12-20T14:00:35Z.
- crates.io publish:
  version `0.4.0` was published 2026-12-20T14:03:02Z by `LexianLix`,
  checksum `7c708616795cf0a3f3ca339ba4fa5d41a18ef7ebe846286ff853ff73aaf5c86f`,
  crate size 15,909 bytes.
  The same crate has versions `0.3.1` and `0.3.0`,
  both also published on 2026-12-20.
- Published archive check:
  `https://static.crates.io/crates/winbelt-core/winbelt-core-0.4.0.crate`
  was downloaded and its SHA-256 recomputed as
  `7c708616795cf0a3f3ca339ba4fa5d41a18ef7ebe846286ff853ff73aaf5c86f`,
  matching the crates.io checksum.
  The archive's `.cargo_vcs_info.json` records
  `git.sha1 = "ab2dbb99233461b416256b50141ddfda308d38b8"`
  and `path_in_vcs = "crates/winbelt-core"`.
- Source mapping:
  commit `ab2dbb992334` is one commit after tag `v0.4.0`,
  and the GitHub compare between tag `v0.4.0` and `ab2dbb992334`
  changes only `packaging/scoop/winbelt.json` and `packaging/winget/WinBelt.yaml`.
  The compare from tag `v0.4.0` to clone HEAD `a6d42a71b957`
  changes those two packaging files,
  plus `README.md`,
  `README.zh-CN.md` and `assets/winbelt-demo.gif`.
  No path under `crates/winbelt-core` changed.
  `diff -rq` between the clone's `crates/winbelt-core/src`
  and the extracted published archive's `src` reported no difference.
  The published archive is source,
  not a prebuilt artifact.
- Repository creation:
  GitHub reports the repository created 2026-12-20T12:59:04Z,
  with default branch `main`,
  not archived,
  not disabled,
  one star,
  no forks and no subscribers.
- Workspace layout:
  `Cargo.toml:3-9` lists five members:
  `crates/winbelt-core`,
  `crates/winbelt-shell`,
  `crates/winbelt-sandbox`,
  `crates/winbelt-desktop` and
  `crates/winbelt-cli`.
  The candidate crate is the workspace library crate `crates/winbelt-core`,
  whose manifest is `crates/winbelt-core/Cargo.toml:1-17`.

## Licence and dependency surface

### Licence

- Repository licence file:
  `LICENSE:1-3` reads `MIT License`,
  `Copyright (c) 2026 WinBelt Contributors`.
  The file is the standard MIT text.
- Manifest declaration:
  `Cargo.toml:14` sets `license = "MIT"`,
  and `crates/winbelt-core/Cargo.toml:5` inherits `license.workspace = true`.
- Published crate:
  crates.io version `0.4.0` reports `license = "MIT"`,
  and the normalized published `Cargo.toml` inside the archive has `license = "MIT"`.
  GitHub repository metadata also reports `MIT`.
- Compatibility:
  MIT is a permissive licence compatible with this repository's
  `LGPL-3.0-or-later` code when combined as a dependency.
- Packaging observation:
  the published `winbelt-core-0.4.0.crate` contains
  `Cargo.lock`,
  `Cargo.toml`,
  `Cargo.toml.orig`,
  `.cargo_vcs_info.json` and the eight files under `src/`;
  it contains no `LICENSE` or `README.md` copy.
  The manifest declares MIT and the repository carries the licence text.
  This is recorded as a packaging observation,
  not as an incompatible licence.

### Direct and transitive dependencies

- Direct runtime dependencies in `crates/winbelt-core/Cargo.toml:12-17`:
  `encoding_rs.workspace = true`,
  `serde.workspace = true`,
  `thiserror.workspace = true`,
  `toml.workspace = true` and
  `windows.workspace = true`.
  Versions and features come from the workspace manifest `Cargo.toml:20-70`:
  `encoding_rs` `0.8`,
  `serde` `1.0` with `derive`,
  `thiserror` `2.0`,
  `toml` `0.8`,
  and `windows` `0.61` with 28 Win32 feature flags
  (`Cargo.toml:39-70`).
- The published archive's normalized `Cargo.toml` keeps the full workspace
  `windows` feature list,
  including UI,
  graphics,
  COM,
  registry,
  security and storage features beyond the job-object path.
- Published `Cargo.lock` pins the direct dependencies as
  `encoding_rs` `0.8.44`,
  `serde` `1.0.230`,
  `thiserror` `2.0.21`,
  `toml` `0.8.23` and
  `windows` `0.61.3`,
  and resolves 39 packages in total.
  The Windows stack includes `windows-collections` `0.2.0`,
  `windows-core` `0.61.2`,
  `windows-future` `0.2.1`,
  `windows-implement` `0.60.2`,
  `windows-interface` `0.59.3`,
  `windows-link` `0.1.3`,
  `windows-numerics` `0.2.0`,
  `windows-result` `0.3.4`,
  `windows-strings` `0.4.2` and
  `windows-threading` `0.1.0`.
  The `toml` and `serde` stack adds parser and proc-macro crates such as
  `toml_edit`,
  `toml_datetime`,
  `toml_write`,
  `winnow`,
  `indexmap`,
  `serde_derive`,
  `proc-macro2`,
  `quote`,
  `syn` `2.0.119` and
  `syn` `3.0.10`.
- Same-author dependencies:
  none identified in the published manifest or lockfile.
  The candidate author is `LexianLix` and the workspace author list is
  `LexianLix` and `WinBelt Contributors`.
- Build and lifecycle surface:
  the crate has no `build.rs`,
  no proc-macro target,
  no downloaded native or Wasm artifact,
  and no lifecycle script in its manifest or archive.
  The `windows` crate supplies generated Win32 bindings as source.
- Repository catalog:
  `rust-catalog.toml:163` sets the `windows` floor to `>=0.101.0`;
  `rust-catalog.toml:142` sets the `toml` floor to `>=1.2.3`;
  `rust-catalog.toml:129` sets the `serde` floor to `>=1.0.230`.
  `rg -n 'encoding_rs|thiserror|winbelt|encoding' rust-catalog.toml`
  returned no match.
  Taking `winbelt-core` would therefore need catalog entries for
  `encoding_rs` and `thiserror`,
  would put `windows` `0.61` below the catalog floor,
  would put `toml` `0.8` below the catalog floor,
  and would add a crate absent from the catalog.
  That is a dependency-policy cost for scoring,
  not a hard-gate failure.

## Production source: job object creation, kill-on-close and assignment

The entire job-object implementation is `crates/winbelt-core/src/job.rs`
(149 lines).
Imports at `crates/winbelt-core/src/job.rs:4-14` bring in
`CreateJobObjectW`,
`SetInformationJobObject`,
`AssignProcessToJobObject`,
`TerminateJobObject`,
`CloseHandle`,
`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
`JobObjectExtendedLimitInformation` and
`OpenProcess` with `PROCESS_SET_QUOTA` and `PROCESS_TERMINATE`.

### Creation and kill-on-close

```rust
// LexianLix/WinBelt@a6d42a71b957:crates/winbelt-core/src/job.rs:40-66
    pub fn new(limits: &JobLimits) -> Result<Self> {
        unsafe {
            let handle = CreateJobObjectW(None, None).map_err(|e| WinBeltError::Win32 {
                op: "CreateJobObjectW",
                message: e.to_string(),
            })?;

            let mut ext = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

            if let Some(bytes) = limits.memory_limit_bytes {
                flags |= JOB_OBJECT_LIMIT_JOB_MEMORY | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                ext.JobMemoryLimit = bytes;
                ext.ProcessMemoryLimit = bytes;
            }
            if let Some(max_procs) = limits.max_processes {
                flags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
                ext.BasicLimitInformation.ActiveProcessLimit = max_procs;
            }
            ext.BasicLimitInformation.LimitFlags = flags;

            if let Err(e) = SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &ext as *const _ as *const c_void,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ) {
```

- `ProcessJob::new` creates an anonymous job with
  `CreateJobObjectW(None, None)` at `crates/winbelt-core/src/job.rs:42-45`.
- `flags` starts as `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` at
  `crates/winbelt-core/src/job.rs:48`.
  That flag is always set;
  `JobLimits` only adds optional memory,
  active-process and CPU caps
  (`crates/winbelt-core/src/job.rs:50-95`).
- `SetInformationJobObject` with `JobObjectExtendedLimitInformation`
  writes the extended limits and flags at
  `crates/winbelt-core/src/job.rs:61-66`.
  On failure it closes the job handle at line 67 before returning the error.
- Optional CPU rate control uses `JobObjectCpuRateControlInformation`
  at `crates/winbelt-core/src/job.rs:74-95`,
  likewise closing the handle on failure.
- No breakaway flag is set.
  A search of `crates/winbelt-core` for `BREAKAWAY`,
  `CREATE_SUSPENDED`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `STARTUPINFOEX`,
  `CreateProcess` and
  `GetCurrentProcess` returned no match.

### Assignment, termination and close

```rust
// LexianLix/WinBelt@a6d42a71b957:crates/winbelt-core/src/job.rs:101-148
    /// Assign an existing process handle (`HANDLE` as raw pointer) to this Job Object.
    pub fn assign_raw_handle(&self, raw_handle: *mut c_void) -> Result<()> {
        unsafe {
            AssignProcessToJobObject(self.handle, HANDLE(raw_handle)).map_err(|e| {
                WinBeltError::Win32 {
                    op: "AssignProcessToJobObject",
                    message: e.to_string(),
                }
            })
        }
    }

    /// Assign a process by PID to this Job Object.
    pub fn assign_pid(&self, pid: u32) -> Result<()> {
        unsafe {
            let proc_handle = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, false, pid)
                .map_err(|e| WinBeltError::ProcessAccess {
                    pid,
                    reason: e.to_string(),
                })?;
            let res = AssignProcessToJobObject(self.handle, proc_handle).map_err(|e| {
                WinBeltError::Win32 {
                    op: "AssignProcessToJobObject",
                    message: e.to_string(),
                }
            });
            let _ = CloseHandle(proc_handle);
            res
        }
    }

    /// Immediately terminate every process in this Job Object tree.
    pub fn terminate(&self, exit_code: u32) -> Result<()> {
        unsafe {
            TerminateJobObject(self.handle, exit_code).map_err(|e| WinBeltError::Win32 {
                op: "TerminateJobObject",
                message: e.to_string(),
            })
        }
    }
}

impl Drop for ProcessJob {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
```

- `assign_raw_handle` calls `AssignProcessToJobObject` with a raw process handle
  (`crates/winbelt-core/src/job.rs:101-111`).
- `assign_pid` opens the target process with
  `PROCESS_SET_QUOTA | PROCESS_TERMINATE`,
  calls `AssignProcessToJobObject`,
  and closes the opened process handle
  (`crates/winbelt-core/src/job.rs:113-130`).
- `terminate` calls `TerminateJobObject`
  (`crates/winbelt-core/src/job.rs:132-140`).
- `Drop` calls `CloseHandle` on the job handle
  (`crates/winbelt-core/src/job.rs:143-148`).
  With `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set at creation,
  closing the last job handle ends the processes in the job.
- Children of an assigned process join the job by default on Windows when no
  breakaway limit is set.
  The crate sets no breakaway flag and exposes no flag to set one.

### Whether the caller itself can be contained

- The crate starts no process and has no supervisor or launcher API.
  It exposes `ProcessJob::new`,
  `assign_raw_handle`,
  `assign_pid`,
  `terminate` and
  a `Drop` implementation.
- The caller can assign itself through `assign_pid(std::process::id())`
  (`crates/winbelt-core/src/job.rs:113-130`) or through
  `assign_raw_handle` with its own process handle
  (`crates/winbelt-core/src/job.rs:101-111`).
  There is no `assign_current_process` helper and no call to
  `GetCurrentProcess` in the crate.
  On Windows an assigned process's future children inherit the job by default,
  so a worker that creates `ProcessJob`,
  assigns itself before spawning children,
  and keeps the `ProcessJob` alive can contain its own child tree.
  This is a source-level capability;
  no Windows runtime test was run.
- The crate also does not close the start-to-assignment race for a child it did
  not start:
  the API accepts an already-running process by handle or PID,
  and does not offer `CREATE_SUSPENDED` or creation-time job enrollment.
  The workspace's own consumers show the pattern:
  `crates/winbelt-shell/src/executor.rs:429-447` creates `ProcessJob`,
  spawns the command,
  then calls `job.assign_raw_handle(child.as_raw_handle())` after spawn.
  The same spawn-then-assign order appears in
  `crates/winbelt-sandbox/src/mcp_wrap.rs:70-72`,
  `crates/winbelt-sandbox/src/sandbox.rs:376-420`,
  `crates/winbelt-sandbox/src/appcontainer.rs:516-563` and
  `crates/winbelt-sandbox/src/pty_bg.rs:511-551`.
  A worker that assigns itself before spawning any child avoids that window
  for itself,
  at the cost of the process running briefly before assignment.
  No runtime test of assignment,
  drop-kill or grandchild termination exists in the repository.

## What the crate adds beyond the job object

- `crates/winbelt-core/src/lib.rs:1-7` declares seven public modules:
  `capture`,
  `config`,
  `encoding`,
  `job`,
  `lock`,
  `path` and
  `process`.
- Beyond `job`,
  the crate ships:
  `capture.rs` bounded concurrent capture with UTF-8 boundary handling;
  `config.rs` loading of `winbelt.toml` from the working directory and
  `%USERPROFILE%\.winbelt\config.toml`;
  `encoding.rs` console codepage switching and UTF-8,
  UTF-16LE,
  GB18030 and Windows-1252 decoding;
  `lock.rs` Restart Manager file-lock lookup;
  `path.rs` POSIX to Windows path translation;
  and `process.rs` Toolhelp process snapshots,
  IP Helper port enumeration,
  executable path queries and a `kill_process_tree` that walks the process table,
  opens processes and calls `TerminateProcess`.
- Source size by `wc -l`:
  eight Rust files under `crates/winbelt-core/src` total 1,349 lines;
  `crates/winbelt-core/src/job.rs` is 149 lines.
  The remaining modules are unrelated to the job object.
- Process topology:
  no supervisor process and no extra process are introduced.
  The crate is an in-process library.
- Runtime:
  no async runtime and no tokio dependency;
  all code is synchronous and uses `std`,
  `serde`,
  `encoding_rs`,
  `toml` and `windows`.
- Sandbox:
  depending on `winbelt-core` does not pull the sibling `winbelt-sandbox` crate,
  its AppContainer,
  restricted-token or ConPTY code,
  or the `winbelt-desktop` and `winbelt-cli` crates.
  `crates/winbelt-core/Cargo.toml:12-17` names none of them.
- Platform gating:
  the crate's `windows` dependency is unconditional,
  and code uses Windows APIs and `std::os::windows` directly
  (`crates/winbelt-core/src/lock.rs:7`;
  `crates/winbelt-core/src/job.rs:4-14`).
  The manifest has no `cfg(windows)` target gate.
  A cross-platform consumer would need to place `winbelt-core` under a Windows
  target dependency and gate its use in code,
  as it would for `windows` and `windows-sys`.
- Security and filesystem surface:
  the crate contains no credential handling and no network client.
  `config.rs:40-65` reads configuration files from the working directory and
  the user profile only when `WinBeltConfig::load` is called;
  `lock.rs:32-78` walks a target directory up to a caller-supplied file cap
  only when its lock API is called;
  `process.rs:330-393` terminates processes only when its kill function is
  called.
  None of those modules is called by the job module.
  The `job` module itself performs only Win32 job and process-handle calls.

## Tests, CI and source quality

- Unit tests in `winbelt-core`:
  `path.rs:181-207` has two tests,
  `lock.rs:242-275` has one,
  `encoding.rs:82-103` has three,
  and `process.rs:395-407` has one.
  `job.rs` has no `#[cfg(test)]` module and no unit test.
- `rg -n -i 'grandchild|detached|kill.on.close|job.object|processjob|kill_tree|zombie' crates --glob '*.rs'`
  found no test asserting job-object creation,
  assignment,
  kill-on-close,
  grandchild termination,
  drop-kill or limit behaviour.
  It found only source comments and the timeout paths.
- CLI integration tests in `crates/winbelt-cli/tests/e2e.rs:487-502`
  and `crates/winbelt-cli/tests/streaming.rs:112-128`
  exercise `winbelt exec --timeout` returning code 124,
  which passes through the `ProcessJob` timeout path in the workspace shell.
  They do not assert that descendants were ended by the job,
  nor do they test host exit or host kill.
- CI:
  `.github/workflows/ci.yml:13-31` defines one `windows-latest` job that runs
  `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `./scripts/test-installer.ps1`,
  and `cargo test --workspace -- --nocapture`.
  The workflow is Windows x64 only;
  there is no Linux or macOS job.
  `.github/workflows/ci.yml:33-66` builds and publishes a release binary ZIP
  for tags.
  A searched repository tree has no fuzz,
  mutation or coverage configuration;
  `rg --files`
  found no path matching `fuzz`,
  `mutant`,
  `mutation` or `coverage`.
- CI run sample:
  the GitHub workflow-runs API returned fifteen runs on 2026-12-20,
  with twelve successes and three failures early in the day
  on commits `f3c8afc85da1` and `02b0c7b9afad`.
  The run for clone HEAD `a6d42a71b957` and the run for published commit
  `ab2dbb992334` both concluded `success`.
- Source quality:
  `job.rs` checks the Win32 results,
  closes the job handle on `SetInformationJobObject` failure,
  and closes the temporary process handle in `assign_pid`.
  It exposes raw-pointer assignment and implements `Send` and `Sync` for
  `ProcessJob` with `unsafe impl` at `crates/winbelt-core/src/job.rs:36-37`,
  so handle lifetime and ownership correctness rest on the caller.
  The API has no accessor for the raw job handle and no clone or duplicate path.

## Maintenance sample

- Repository age and activity:
  the GitHub repository was created 2026-12-20T12:59:04Z and last pushed
  2026-12-20T14:13:03Z.
  All thirteen commits in the sampled history are dated 2026-12-20.
  The only contributor returned by the contributors API is `LexianLix`,
  with thirteen contributions.
  Maintainer concentration is complete in this sample.
- Issues:
  `gh api "repos/LexianLix/WinBelt/issues?state=all&per_page=100"`
  returned an empty list.
  There are no issues created or updated in the last 12 months,
  no open bugs,
  no security reports and no unanswered reports to inspect.
- Pull requests:
  `gh api "repos/LexianLix/WinBelt/pulls?state=all&per_page=100"`
  returned an empty list.
  There are no pull requests to inspect,
  no external fixes,
  no review history and no merge-latency sample.
- Maintainer comments versus maintainer actions:
  neither exists in the tracked items because both trackers are empty.
- Releases and publishes:
  GitHub releases `v0.3.0`,
  `v0.3.1`,
  `v0.3.2` and
  `v0.4.0` were all published on 2026-12-20.
  crates.io has `0.3.0`,
  `0.3.1` and
  `0.4.0` for `winbelt-core`,
  all published on 2026-12-20.
  `CHANGELOG.md` records `0.4.0` on 2026-12-20.
  The latest crates.io publish came from commit `ab2dbb992334`,
  two commits behind clone HEAD and one commit after tag `v0.4.0`,
  with no `crates/winbelt-core` source change between them.
- Classification under the skill's maintenance audit:
  releases are active on a single day with a single maintainer,
  the issue and pull-request trackers are empty,
  and the project has no longer-term history.
  Zero tracker activity is low-signal,
  not proof of health.
  No stale unanswered bug,
  abandonment comment or compatibility failure exists in the sampled data.
  The long-term maintenance record is unknown because the repository is one day old.

## Hard-gate outcome and decision

- Hard-gate outcome:
  **hard-gate confirmed at targeted source level and becomes a finalist**.
  No screening hard-gate failure was found in targeted source evidence.
  It remains unvalidated,
  unscored and unrecommended.
  Windows guest validation is the next lifecycle step.
- Library use:
  yes.
  `crates/winbelt-core/Cargo.toml:1-17` is a library package,
  `crates/winbelt-core/src/lib.rs:1-32` exports the crate,
  the published crate contains `[lib] name = "winbelt_core" path = "src/lib.rs"`,
  and a Rust program can depend on it from crates.io or a git revision.
  It adds no supervisor process,
  no async runtime and no sandbox,
  and can be target-gated to Windows.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass at targeted source level.
  `ProcessJob` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` on every job,
  calls `CloseHandle` on drop,
  and can terminate the job.
  A worker that creates the job,
  assigns itself before starting children,
  and exits or drops the job on pipe close ends `git` and its inheriting children.
  Pipe watching and host-exit handling remain consumer code in the worker.
  Runtime proof on Windows is open.
- H2 one job object with kill-on-close on Windows x86-64:
  pass at targeted source level.
  `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and close-on-drop are present
  (`crates/winbelt-core/src/job.rs:40-148`),
  with no breakaway flag.
  Runtime proof on Windows x86-64 is open.
- H3 no stored process number,
  no shell job-control change,
  no process kept between prompts:
  pass at targeted source level.
  The library exposes an in-process handle,
  starts no process and does not touch shell jobs or `$!`.
  The worker holds the job handle for its own lifetime.
- H4 inspectable source,
  compatible licence and mapped provenance:
  pass.
  Source is public in the repository and the published archive matches its
  commit and crates.io checksum;
  the licence is MIT,
  compatible with `LGPL-3.0-or-later`;
  no prebuilt artifact is needed for the library.
  The published archive omits a `LICENSE` copy;
  the manifest and repository carry MIT.
- H5 fit to the accepted design:
  pass at targeted source level.
  The crate adds no supervisor process,
  no async runtime and no sandbox.
  The worker can create the job and assign itself,
  so one worker per prompt started by the PowerShell hook fits.
  As with the program-made `windows-sys` and `win32job` candidates,
  the PowerShell hook still has to hold and close the design's pipe,
  and the worker must watch it.
- High-trust inspectability and security boundary:
  pass at targeted source level.
  The job path is small and readable,
  uses documented Win32 calls,
  and has no credential or network code.
  The broader crate adds unrelated file,
  config and process-enumeration modules,
  and `unsafe impl Send` and `unsafe impl Sync`,
  which weigh on source size and review cost but do not fail a hard gate.
- Required platform:
  pass.
  The code targets Windows with Win32 APIs;
  a cross-platform consumer must gate the dependency to Windows.
- Reproducible validation path:
  pass at screening and targeted source level.
  The crate is source with a committed `Cargo.lock` in the published archive,
  and CI runs on `windows-latest`.
  No runtime validation ran in this task.
- Soft concerns carried to later validation and scoring:
  the crate pulls five direct dependencies and 39 resolved packages,
  uses `windows` `0.61` and `toml` `0.8` below repository catalog floors,
  and requires catalog entries for `encoding_rs` and `thiserror`;
  most of its source and dependency surface is unrelated to the job object;
  it has no job-object test in `job.rs`,
  its own consumers spawn before assignment,
  its repository is one day old with a single maintainer and empty trackers,
  and its published archive omits the licence file.
- Recommendation:
  none.
- Score:
  not applicable.
  No rating,
  weight,
  sensitivity or ranking was produced.
- What was done and checked:
  cloned the repository at the recorded commit,
  read the manifest,
  licence,
  job and sibling core source,
  read the workspace usage of `ProcessJob`,
  verified the published crate checksum and source mapping,
  read the CI workflow and test names,
  and sampled issues,
  pull requests,
  releases,
  commits,
  contributors and workflow runs through the GitHub API.
  No candidate code was executed.
- What is open:
  Windows guest validation of job creation,
  self-assignment,
  descendant inheritance,
  drop-kill,
  timeout termination,
  host exit and host kill,
  and the consumer's pipe watcher;
  finalist validation,
  scoring,
  sensitivity,
  ranking and the owner's choice.
