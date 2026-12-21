# Targeted source evidence: `job-limits` 0.1.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `job-limits` `0.1.0`,
  source repository [`lovelygenerator/job-limits`](https://github.com/lovelygenerator/job-limits),
  tag `v0.1.0`,
  commit `6d17b65cd51daabdd8d2861f470c2f72f36e2661`,
  commit date 2026-11-19T22:04:09+09:00,
  crates.io checksum
  `8fc300030cd4885a4c095dfc35f188455f081029985a0cda9b302f83bf9fe9b9`,
  published 2026-11-19T13:19:07Z.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section
  `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through `windows-sys`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:11:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository at the recorded commit with
  `gh repo clone lovelygenerator/job-limits <scratch>/job-limits -- --depth 1`;
  read the full repository tree,
  `Cargo.toml`,
  `src/lib.rs`,
  `src/windows.rs`,
  `src/unix.rs`,
  `tests/spawn.rs`,
  both examples,
  both READMEs,
  `.github/workflows/ci.yml`,
  `check.sh`,
  `LICENSE-MIT` and `LICENSE-APACHE`;
  downloaded the published `.crate` artifact,
  matched its SHA-256 to the crates.io checksum,
  read `.cargo_vcs_info.json` and its `Cargo.lock`,
  and compared source file hashes against the clone;
  queried crates.io and GitHub APIs for version,
  licence,
  owners,
  repository metadata,
  branches,
  tags,
  commits,
  releases,
  issues,
  pull requests and workflow runs;
  read `rust-catalog.toml`,
  [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md),
  and the `package/async-prompt/cli` manifest and lockfile;
  ran no candidate code,
  build,
  test,
  example,
  script,
  cargo command or Windows guest.
- What is open:
  the supervisor-process design change is an open preference for the owner;
  every Windows runtime behaviour remains for the Windows guest validation task;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Licence and dependency surface

- Licence:
  `Cargo.toml:7` declares `license = "MIT OR Apache-2.0"`.
  `LICENSE-MIT` is the MIT text with copyright
  `Copyright (c) 2026 lovelygenerator`.
  `LICENSE-APACHE` is the Apache License 2.0 text.
  The crates.io version record reports `license = "MIT OR Apache-2.0"`.
  GitHub repository metadata reports the detected licence as `Apache-2.0`,
  which reads one of the two licence files;
  the crate manifest and both files support the dual choice.
  Both licences are permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence for hard constraint H4.
- Direct runtime dependencies from `Cargo.toml:17-24`:
  `tokio` `1` with feature `process`,
  optional and gated behind the default-off `tokio` feature;
  `rustix` `1` with feature `process`,
  only on `cfg(unix)`;
  `windows-sys` `0.61` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading`,
  only on `cfg(windows)`.
- Development dependency:
  `tokio` `1` with features `macros`,
  `rt`,
  `process`,
  `time` and `io-util`,
  used by tests and the `tokio_timeout` example.
- Published crate lockfile:
  the downloaded `.crate` carries `Cargo.lock`.
  Its Windows runtime closure is `windows-sys` `0.61.2` and `windows-link` `0.2.1`.
  Its unix closure is `rustix` `1.1.6`,
  `bitflags` `2.13.2`,
  `errno` `0.3.15`,
  `libc` `0.2.191` and `linux-raw-sys` `0.12.1`.
  Its optional and test closure includes `tokio` `1.54.1`,
  `tokio-macros` `2.7.2`,
  `mio` `1.2.5`,
  `bytes` `1.12.2`,
  `pin-project-lite` `0.2.17`,
  `signal-hook-registry` `1.4.8`,
  `proc-macro2` `1.0.107`,
  `quote` `1.0.47`,
  `syn` `3.0.10`,
  `unicode-ident` `1.0.27` and
  `wasi` `0.11.1+wasi-snapshot-preview1`.
  That lockfile serves the crate's own builds;
  a dependent resolves from `Cargo.toml`.
- Build and artifact surface:
  the repository tree has no `build.rs`,
  no procedural macro,
  no generated source,
  no prebuilt binary and no lifecycle script;
  the source is hand-written Rust in `src/lib.rs`,
  `src/windows.rs` and `src/unix.rs`.
  `Cargo.toml:29-33` sets `unsafe_code = "deny"`,
  `missing_docs = "warn"` and clippy `all = "warn"`;
  `src/windows.rs:1` and `src/unix.rs:1` are the only modules allowing `unsafe`.
- Repository dependency policy:
  `job-limits` is not in `rust-catalog.toml`,
  and `windows-sys` is not in `rust-catalog.toml` either;
  the catalog holds `rustix = ">=1.1.6"`
  and `tokio = ">=1.54.2"` and `windows = ">=0.101.0"`.
  `package/async-prompt/cli/Cargo.toml` takes dependencies from that catalog,
  and [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md)
  requires every registry dependency to come from the catalog.
  Choosing `job-limits` therefore needs catalog entry work in a later adoption,
  not a source hard-gate failure.
  `windows-sys` `0.61.2` and `rustix` `1.1.6` already appear in
  `package/async-prompt/cli/Cargo.lock` as transitive packages.
- Same-author packages:
  none identified among the direct dependencies;
  `windows-sys` is Microsoft's and `rustix` and `tokio` are other projects.
  The only crates.io owner listed is `lovelygenerator`.

## Production source: job object creation, kill-on-close and assignment

- The crate has one public type,
  `Limits`,
  with a memory-limit setter,
  `spawn` and an optional `spawn_tokio`,
  and one public guard type,
  `Guard`,
  whose drop closes the Windows job handle.
  Primary URL:
  `https://github.com/lovelygenerator/job-limits/tree/v0.1.0`;
  sources read at commit `6d17b65cd51daabdd8d2861f470c2f72f36e2661`.
- `spawn` runs the child first and attaches the returned child handle afterwards:

```rust
// job-limits@v0.1.0:src/lib.rs:84-95
pub fn spawn(&self, command: &mut Command) -> io::Result<(Child, Guard)> {
    self.check()?;
    sys::prepare(self, command);
    let mut child = command.spawn()?;
    match sys::attach(self, child.id(), sys::raw(&child)) {
        Ok(inner) => Ok((child, Guard(inner))),
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(e)
        }
    }
}
```

- On Windows,
  `prepare` does nothing before the child starts,
  and `attach` creates the job,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  optionally adds `JOB_OBJECT_LIMIT_PROCESS_MEMORY`,
  writes the extended limit information,
  and assigns the spawned child's process handle:

```rust
// job-limits@v0.1.0:src/windows.rs:30-31
/// Nothing to do before the child starts on Windows (it is put into the Job after it starts).
pub(crate) fn prepare(_: &Limits, _: &mut Command) {}
```

```rust
// job-limits@v0.1.0:src/windows.rs:58-63
pub(crate) fn attach(limits: &Limits, _pid: u32, process: Raw) -> io::Result<Guard> {
    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if let Some(bytes) = limits.process_memory {
        info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        info.ProcessMemoryLimit = usize::try_from(bytes).map_err(|_| {
```

```rust
// job-limits@v0.1.0:src/windows.rs:71-90
    // SAFETY: all arguments are valid (null for the attributes and the name).
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    // From here on, `Drop` closes the Job if a later step fails
    let guard = Guard(job);

    // SAFETY: `info` is the structure for `JobObjectExtendedLimitInformation`, with the right size.
    check(unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const info).cast::<c_void>(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    })?;
    // SAFETY: `process` is the handle of a live child process, owned by the caller.
    check(unsafe { AssignProcessToJobObject(job, process as HANDLE) })?;
    Ok(guard)
}
```

- Cleanup is by closing the job handle in `Guard::drop`;
  there is no `TerminateJobObject` call anywhere in the repository:

```rust
// job-limits@v0.1.0:src/windows.rs:41-48
impl Drop for Guard {
    fn drop(&mut self) {
        // SAFETY: `self.0` is a handle that `attach` created and only this `Drop` closes.
        unsafe {
            CloseHandle(self.0);
        }
    }
}
```

- The public documentation says dropping `Guard` ends the child and its
  descendants (`src/lib.rs:81`,
  `:123-127`) and that a child whose limits cannot be applied is killed
  (`src/lib.rs:83`,
  `:90-93`).
  On Windows the job contains the child assigned by `AssignProcessToJobObject`;
  by the Windows job semantics cited in the vet report,
  descendants created after assignment inherit the job and no breakaway flag is set
  (`src/windows.rs:58-69` sets only kill-on-close and optional process memory).
- A search of the clone for `TerminateJobObject`,
  `GetCurrentProcess`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `STARTUPINFOEX`,
  `CREATE_SUSPENDED`,
  `JOB_OBJECT_LIMIT_BREAKAWAY`,
  `SILENT_BREAKAWAY` and `CreateProcess` found none of those calls.
  The Windows path uses `windows-sys` for `CreateJobObjectW`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject` and `CloseHandle`;
  tests additionally call `QueryInformationJobObject`.
- The crate cannot contain the caller itself:
  it has no current-process assignment function,
  no adopt-existing-process function and no way to enroll the new child at creation.
  `Limits::spawn` only takes a `std::process::Command` or a
  `tokio::process::Command` and returns the spawned `Child` plus a `Guard`;
  `spawn_tokio` at `src/lib.rs:101-119` follows the same spawn-then-attach order.
- The attach step happens after `command.spawn()` returns.
  On Windows the child therefore runs before it joins the job,
  and any descendant it creates in that window escapes the job.
  The crate documents this window for the memory limit:
  `src/lib.rs:29-30` says the limit is not in effect for the short time
  between starting the child and putting it into the job,
  and `README.md:83` repeats it.
  The same ordering places the child outside the job during that window;
  the source does not create the child suspended before assignment.
- Beyond the job object,
  the crate adds a per-child memory-limit API and guard
  (`Limits::process_memory`,
  setting `JOB_OBJECT_LIMIT_PROCESS_MEMORY` on Windows and `RLIMIT_AS` on unix),
  a Unix process-group cleanup path
  (`src/unix.rs:24-35` sets `process_group(0)` and `setrlimit`;
  `src/unix.rs:54-58` calls `kill_process_group` on drop),
  and an optional `tokio` feature for `spawn_tokio`.
  It adds no sandbox beyond those resource limits and cleanup,
  no filesystem or network restriction,
  no supervisor loop,
  no pipe watcher,
  no async runtime unless the optional `tokio` feature is enabled,
  and no service or extra process of its own.
- Each `spawn`/`spawn_tokio` creates its own job through `attach`.
  It does not reuse one job across multiple children or expose a job handle.
  `Guard` has no public method to terminate explicitly or query members;
  ending the tree is by dropping the `Guard`,
  which closes the job handle.

## Library use and fit to the accepted design

- A program can depend on it as a Rust Cargo library crate.
  `Cargo.toml:1-12` declares package `job-limits` `0.1.0`,
  edition 2024,
  `rust-version = "1.88"`;
  the library target is `src/lib.rs`.
  The public API is safe and documented,
  with `Limits::new`,
  `process_memory`,
  `spawn`,
  optional `spawn_tokio`,
  and `Guard`.
  The manifest requires no C compiler or external tool beyond Cargo;
  the single CI run built and tested it on `windows-latest` with `windows-sys`.
- The accepted design starts the worker itself as a .NET `Process` from the
  PowerShell hook.
  The worker cannot call `job-limits` to place itself in a job because the API
  only assigns children it spawns.
  If the worker used `job-limits` for each child it starts,
  each child and its descendants would be in a separate job,
  not one job containing the worker and every process it starts;
  that does not meet hard constraint H2's one job object containing the worker.
- To meet H2 with `job-limits`,
  `async-prompt` needs an extra supervisor or re-exec process that calls
  `Limits::spawn` for the worker child and holds the returned `Guard`.
  The supervisor is the process the PowerShell hook starts;
  the worker is its child under the job.
  The supervisor must watch the design's pipe and drop the guard or exit when
  the pipe closes.
  If the supervisor is killed abruptly,
  its job handle closes and kill-on-close ends the worker and descendants.
- That extra supervisor process is a design change the accepted design does not
  have.
  Under hard constraint H5 it is recorded as an open preference for the owner,
  not added silently.
  The vet report treats the same supervisor requirement for `process-wrap`,
  `command-group` and `processkit` as an open preference and finalist item,
  not as a screening hard-gate failure.
- The start-to-assignment race is the same class the vet report lists for the
  PowerShell hook prototype and `process-wrap` issue 74,
  and for the hook prototype it is a validation item rather than a screening
  exit.
  With `job-limits` the child is not even suspended during the gap,
  so a descendant created in that interval can run outside the job.
  This is a validation and scoring item under H1 and H2,
  and dropping `Guard` also ends the worker child when the job closes.
- Fit on H3:
  the crate stores no process number in the shell,
  changes no shell job control and keeps no process between prompts;
  the supervisor exists only while its prompt's worker runs
  if the program drops its guard and exits at prompt end.
- Fit on H4:
  source is inspectable,
  licences are compatible,
  and the published artifact maps to the pinned source commit.

## Provenance, tests and CI

- Provenance:
  GitHub repository `lovelygenerator/job-limits` was created 2026-11-19T12:53:07Z,
  is not archived,
  has default branch `main`,
  tag `v0.1.0` and branch `main` at commit
  `6d17b65cd51daabdd8d2861f470c2f72f36e2661`,
  and last push 2026-11-19T13:26:52Z.
  The repository has one commit,
  `Initial commit`,
  authored 2026-11-19T22:04:09+09:00.
  The only crates.io owner is `lovelygenerator`.
  There are no GitHub releases;
  the tag `v0.1.0` points at the same commit.
- Published artifact:
  `job-limits` `0.1.0` is the only crates.io version,
  published 2026-11-19T13:19:07Z.
  Downloaded `https://static.crates.io/crates/job-limits/job-limits-0.1.0.crate`
  has SHA-256
  `8fc300030cd4885a4c095dfc35f188455f081029985a0cda9b302f83bf9fe9b9`,
  matching the crates.io version checksum.
  Its `.cargo_vcs_info.json` names commit
  `6d17b65cd51daabdd8d2861f470c2f72f36e2661`.
  Its `Cargo.toml.orig`,
  `src/lib.rs`,
  `src/windows.rs`,
  `src/unix.rs` and `tests/spawn.rs`
  have SHA-256 values identical to the clone's files,
  so the published artifact maps to the inspected source.
  No build script or downloaded artifact appears in the package.
- Tests read:
  `tests/spawn.rs` has
  `spawns_and_returns_the_exit_code`,
  `rejects_a_memory_limit_of_zero`,
  feature-gated `spawns_and_returns_the_exit_code_with_tokio`,
  Linux `the_memory_limit_shows_up_in_the_childs_ulimit`,
  and Linux `dropping_the_guard_ends_grandchildren_too`.
  `src/windows.rs:93-146` has Windows unit tests
  `limit_and_kill_on_close_are_set_in_the_job`
  (queries the job flags and `ProcessMemoryLimit`,
  then drops the guard)
  and `dropping_the_guard_ends_the_child`
  (spawns `ping -n 30`,
  drops the guard and waits with a ten-second bound).
  The repository tree has no fuzz target,
  no mutation configuration and no other test suite.
  No Windows test of grandchildren under the job,
  abrupt parent kill,
  PowerShell host exit or pipe close was found in the repository.
- CI:
  `.github/workflows/ci.yml` runs only on `workflow_dispatch`;
  it has no push or pull_request trigger.
  Its `check` job matrix is `ubuntu-latest`,
  `macos-latest` and `windows-latest`,
  and runs
  `cargo fmt --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features`,
  and `cargo doc --no-deps --all-features` with `RUSTDOCFLAGS: -D warnings`.
  The workflow history has one run,
  dispatched 2026-11-19T13:04:47Z at the recorded commit;
  all three matrix jobs completed successfully,
  including `check (windows-latest)`.
  `check.sh` repeats those checks locally with additional
  clippy/test invocations without all features.
  No push-triggered CI covers later commits because there are no later commits.

## Maintenance audit

- Issues:
  a GitHub API query for all states returned no issues.
  There is no tracker history to classify as stale or answered.
- Pull requests:
  a GitHub API query for all states returned no pull requests.
  There are no merge latency,
  review or unreviewed-fix samples.
- Releases and publish:
  crates.io has one publish,
  `0.1.0` on 2026-11-19,
  matching the repository's only tag and only commit.
  There is no changelog,
  no later release and no later default-branch commit.
  No maintenance merge has had to reach a later release.
- Maintainer concentration:
  the repository has one commit author and crates.io owner,
  `lovelygenerator`;
  no second maintainer or contributor appears.
- Stale bugs,
  compatibility reports,
  security reports,
  and abandonment comments:
  none exist because the repository has no issue or pull request records.
  No external discussion was found in the repository metadata read.
- Classification:
  a young single-release project with low-signal tracker activity,
  evaluated through its source,
  published artifact,
  ownership and one successful CI run.
  There is no recorded evidence of abandonment,
  and the sparse tracker is not a screening hard-gate failure.
  The absent review history,
  single maintainer,
  manual-only CI and lack of later releases are maintenance concerns for
  later scoring.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for
  the later Windows guest validation task,
  with the supervisor-process design change recorded as an open preference
  for the owner.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is a Rust Cargo library crate whose Windows backend creates a Windows job
  object with kill-on-close and assigns a child process.
- Licence and repository policy:
  pass at H4.
  The dual MIT or Apache-2.0 licence is compatible with
  `LGPL-3.0-or-later`;
  the published artifact maps to the inspected source;
  catalog entries for `job-limits` and `windows-sys` are adoption work,
  not a licence or provenance failure.
- Source and security inspectability:
  pass.
  The whole implementation is readable Rust with documented `unsafe` calls,
  no build script,
  no network or credential boundary and no prebuilt binary.
  No security defect was found in the read source.
- Required platform and reproducible validation path:
  pass at screening and source evidence.
  Windows is an explicit target with `windows-sys` calls,
  and the repository supplies integration and Windows unit tests and a CI workflow.
  Windows x86-64 runtime behaviour is unverified until the guest validation task.
- Constraints H1 and H2:
  the source provides one job per spawned child with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assigns the spawned child's handle and closes the job handle on guard drop,
  and sets no breakaway flag.
  It can contain only children it starts,
  never the caller itself,
  so meeting H2 for the worker requires the extra supervisor process.
  The spawn-then-attach race leaves a window where a descendant can escape;
  the guard close also closes the job on the worker child.
  Both are validation items,
  matching how the vet report treats the same race
  for the PowerShell hook and `process-wrap`.
- Constraint H3:
  no shell process number is stored,
  no shell job control changes and no process is kept between prompts.
- Constraint H5:
  the extra supervisor process is stated here as a design change for the owner
  and remains an open preference;
  the program's prompt cycle otherwise keeps one worker per prompt with
  asynchronous result output.
- Open validation items:
  build and test on Windows x86-64 in a disposable guest;
  replay prompt end by complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C and new prompt;
  kill the PowerShell host and the supervisor abruptly;
  confirm worker,
  `git` children and grandchildren end;
  measure and decide the start-to-assignment escape window;
  confirm the pipe-close path with a supervisor holding the guard.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  example,
  script,
  cargo command or Windows guest run of `job-limits`.
  The external execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest was started by this run.
  Claims about Win32 job behaviour rest on the crate source and the Microsoft
  documentation cited in the vet report,
  not on a fresh runtime test here.
- The source was read from a shallow clone at the recorded commit and matched
  against the published `.crate`;
  the transitive closure was read from the published `Cargo.lock`,
  not freshly resolved or built.
- The GitHub and crates.io metadata reads reflect 2026-12-20.
  The repository has no issues or pull requests to sample,
  so the maintenance record contains absence of tracker history,
  not sampled discussions.
- GitHub licence detection names `Apache-2.0` while the manifest and both
  licence files name `MIT OR Apache-2.0`;
  the earlier statement records both facts and does not pick one from the
  detector alone.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.
