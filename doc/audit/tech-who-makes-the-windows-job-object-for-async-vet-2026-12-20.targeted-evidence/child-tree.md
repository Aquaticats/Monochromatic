# Targeted source evidence: child-tree

Not final and not approved.
No candidate is recommended and no candidate is scored in this file.
Only the project declares work complete (rule `SGO`).

## Candidate and scope

- Candidate:
  `child-tree` `0.2.5` and `child-tree-windows` `0.2.5`,
  repository `fujimogn/child-tree`,
  tag `v0.2.5`,
  commit `fff5a6a6331894fc4c83de2e632f059d37ed7152`,
  commit date `2026-12-20T20:03:09+09:00`,
  licence `MIT OR Apache-2.0`.
- Version record:
  crates.io `child-tree` `0.2.5`
  checksum `c7185cf67d5a56d3b6f47f80336b5a15ec534077802fe7ef034ff6dbb57f13ba`,
  published `2026-12-20T11:04:56Z`;
  crates.io `child-tree-windows` `0.2.5`
  checksum `a0af511f1d5945c35c58f7df7f27db4eb87b382dbe061fff496062867b9967b5`,
  published `2026-12-20T11:04:55Z`;
  GitHub release `v0.2.5` published `2026-12-20T11:04:59Z`;
  both crates report `has_lib: true` and `bin_names: []`.
- Claim and decision relevance:
  whether `child-tree` can make and hold the Windows job object
  that ends the `async-prompt` worker and every descendant
  when the prompt ends
  and when the PowerShell 7 host exits or is killed.
  This evidence decides hard constraints H1 to H5
  and criteria C1 to C7 for this candidate only.
- Base gate and overlays:
  inspectable open-source local technology;
  high-trust execution in a shell hook and prompt worker;
  native or generated-code boundary through Win32 FFI
  and generated `windows-sys` bindings;
  multi-platform claim because the crate supports Windows,
  Linux and macOS.
- Primary URLs and sections:
  <https://github.com/fujimogn/child-tree>,
  <https://github.com/fujimogn/child-tree/tree/v0.2.5>,
  <https://crates.io/crates/child-tree/0.2.5>,
  <https://crates.io/crates/child-tree-windows/0.2.5>;
  source read at tag `v0.2.5`;
  GitHub repository,
  release,
  issue,
  commit,
  contributor,
  CI-run and security advisory APIs read on 2026-12-20.
- Access date:
  2026-12-20.
- Independent corroboration:
  crates.io metadata confirms the published version,
  licence,
  library target,
  checksums and publisher `fujimogn`;
  GitHub repository metadata confirms the repository,
  tag release,
  default branch,
  commit and CI runs;
  the shallow clone at tag `v0.2.5` matches the cited source.
- Counterevidence:
  the repository was created on 2026-12-19
  and is maintained by one author;
  open issue 23 asks for nested Windows Job validation
  in an interactive session;
  open issue 25 only evaluates opt-in breakaway;
  no fuzzing or mutation evidence was found;
  the crate cannot contain the already-running caller itself.

## Licence and dependency surface

- Licence:
  both manifests declare `license = "MIT OR Apache-2.0"`
  (`Cargo.toml:8`,
  `crates/child-tree-windows/Cargo.toml:6`);
  `LICENSE-MIT` and `LICENSE-APACHE` are present in the repository;
  `LICENSE-MIT` reads `Copyright (c) 2026 fujimogn`.
  GitHub's repository licence detector reports `Apache-2.0`
  because the root metadata field resolves to that file,
  while the crate manifests and both licence files state the dual choice.
  MIT and Apache-2.0 are permissive
  and compatible with the repository's `LGPL-3.0-or-later` licence.
- Library targets:
  `child-tree` has its library at `src/lib.rs`
  and no binary target
  (`Cargo.toml:1-13`);
  `child-tree-windows` has its library at
  `crates/child-tree-windows/src/lib.rs`
  and no binary target
  (`crates/child-tree-windows/Cargo.toml:1-11`).
  A Rust program can depend on either crate.
  `child-tree-windows` is `#![cfg(windows)]`
  at line 11 of its library source.
- `child-tree` root package:
  edition 2024 and `rust-version = "1.88"` (`Cargo.toml:4,12`);
  its default features are empty;
  the optional `tokio` feature enables `dep:tokio`
  and `child-tree-windows/tokio`
  (`Cargo.toml:18-30`);
  `unsafe_code = "forbid"` (`Cargo.toml:32-33`);
  on Unix it depends on `rustix` `1`
  with `std`,
  `process`,
  `fs`,
  `system` and `event` features
  (`Cargo.toml:39-42`);
  on macOS it depends on same-author path crate
  `child-tree-macos` `0.2.5`
  (`Cargo.toml:44-46`);
  on Windows it depends on same-author path crate
  `child-tree-windows` `0.2.5`
  (`Cargo.toml:48-50`);
  workspace members are `crates/child-tree-windows`
  and `crates/child-tree-macos`
  (`Cargo.toml:52-54`).
- `child-tree-windows` package:
  its `tokio` feature is optional and off by default,
  and its `tokio` dependency is gated to Windows
  (`crates/child-tree-windows/Cargo.toml:17-27`);
  its default runtime dependency on Windows is `windows-sys`
  `>=0.61.2, <0.102`
  with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_Console`,
  `Win32_System_JobObjects` and
  `Win32_System_Threading`
  (`crates/child-tree-windows/Cargo.toml:29-31`);
  `unsafe_code = "deny"` at
  `crates/child-tree-windows/Cargo.toml:20-21`.
- Resolved dependency surface in the repository `Cargo.lock`:
  `child-tree` resolves to `child-tree-windows`
  and `child-tree-macos` on their target platforms,
  `rustix` `1.1.6` on Unix,
  and optional `tokio` `1.54.2` when the feature is enabled;
  `child-tree-windows` resolves to `windows-sys` `0.101.0`,
  which resolves to `windows-link` `0.101.0`;
  the lockfile also carries `windows-sys` `0.61.2`
  for other dependencies.
  On a Windows build with default features and no `tokio`,
  the runtime chain is `child-tree` to `child-tree-windows`
  to `windows-sys` `0.101.0` to `windows-link` `0.101.0`.
  The optional `tokio` feature adds the tokio runtime
  and its dependencies.
- Lifecycle,
  build and artifact surface:
  no `build.rs` exists in either crate;
  no lifecycle or download script exists in the manifests;
  no prebuilt native artifact is shipped;
  the only non-Rust script found is `.github/scripts/mono-watch.sh`,
  used by CI reporting.
  Native calls come from `windows-sys` declarations
  and one `raw-dylib` extern declaration for `NtGetNextThread`
  in `crates/child-tree-windows/src/lib.rs:37-59`.
- Repository dependency policy context:
  `rust-catalog.toml` does not contain a `child-tree` entry
  or a `windows-sys` entry at the time read,
  while the repository decision requires every registry dependency
  to come from the catalog
  (`doc/decision/rust-dependency-catalog.md:53-60`).
  This is recorded as a dependency-policy fact for later steps,
  not as a recommendation.

## Production source that owns the job object

- Creation and kill-on-close:
  `crates/child-tree-windows/src/lib.rs:156-174`
  creates an unnamed,
  non-inheritable job with
  `CreateJobObjectW(ptr::null(), ptr::null())`,
  wraps the returned handle in `OwnedHandle`,
  then calls `set_kill_on_close(true)`.
  `crates/child-tree-windows/src/lib.rs:180-199` sets
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through
  `SetInformationJobObject` with
  `JobObjectExtendedLimitInformation`.
  No other job limit or breakaway flag is set.

```rust
// fujimogn/child-tree@v0.2.5:crates/child-tree-windows/src/lib.rs:159-173,180-195
pub fn new_kill_on_close() -> io::Result<Self> {
    let job = unsafe {
        let raw = CreateJobObjectW(ptr::null(), ptr::null());
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        Self {
            handle: OwnedHandle::from_raw_handle(raw),
        }
    };
    job.set_kill_on_close(true)?;
    Ok(job)
}

pub fn set_kill_on_close(&self, kill: bool) -> io::Result<()> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    if kill {
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    }
    let size = u32::try_from(mem::size_of_val(&limits)).map_err(io::Error::other)?;
    let ok = unsafe {
        SetInformationJobObject(
            self.handle.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size,
        )
    };
```

- Assignment:
  `crates/child-tree-windows/src/lib.rs:202-222`
  documents the contract to spawn with `SPAWN_FLAGS`,
  call `adopt`,
  then complete any handshake;
  `SPAWN_FLAGS` is only `CREATE_SUSPENDED`
  (`crates/child-tree-windows/src/lib.rs:63-69`).
  `adopt_process` at lines 251-255 calls `assign_process`
  and then `only_thread` and `resume_thread`.
  `assign_process` at lines 258-266 calls
  `AssignProcessToJobObject`.
  `only_thread` at lines 354-370 fails unless the process
  has exactly one thread;
  `resume_thread` at lines 404-412 requires the primary thread's
  previous suspend count to be one.
  `adopt_handle` and `adopt_tokio_child` at lines 224-249
  use the same `adopt_process` path.

```rust
// fujimogn/child-tree@v0.2.5:crates/child-tree-windows/src/lib.rs:251-266,354-369
fn adopt_process(&self, process: BorrowedHandle<'_>) -> Result<(), AdoptError> {
    self.assign_process(process)?;
    let thread = only_thread(process)?;
    resume_thread(thread.as_handle())
}

fn assign_process(&self, process: BorrowedHandle<'_>) -> Result<(), AdoptError> {
    if unsafe { AssignProcessToJobObject(self.handle.as_raw_handle(), process.as_raw_handle()) }
        == 0
    {
        return Err(AdoptError::Assign(io::Error::last_os_error()));
    }
    Ok(())
}

fn only_thread(process: BorrowedHandle<'_>) -> Result<OwnedHandle, AdoptError> {
    let mut threads = 0;
    match (threads, first) {
        (1, Some(thread)) => Ok(thread),
        _ => Err(AdoptError::ThreadCount(threads)),
    }
}
```

- Termination and closing:
  `crates/child-tree-windows/src/lib.rs:268-276` calls
  `TerminateJobObject`.
  `Job` owns `OwnedHandle` at lines 81-83,
  so dropping the job closes its last handle
  and kill-on-close terminates every associated process.
  `src/windows.rs:123-140` reports `Backend::JobObject`,
  `Escapes::All` and `stops_on_owner_crash: true`;
  `kill` calls `Job::terminate` with exit code 1.
  `src/windows.rs:132-136` clears kill-on-close on `detach`.

```rust
// fujimogn/child-tree@v0.2.5:crates/child-tree-windows/src/lib.rs:268-276
pub fn terminate(&self, exit_code: u32) -> io::Result<()> {
    if unsafe { TerminateJobObject(self.handle.as_raw_handle(), exit_code) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

- Spawn path and process-tree boundary:
  `src/lib.rs:388-405` exposes `spawn(&mut Command)`
  and `spawn_with(&mut Command, &Options)`,
  both returning `(Child, Tree)`
  and creating a new child process.
  `src/windows.rs:21-24` builds flags from `SPAWN_FLAGS`,
  `NEW_PROCESS_GROUP` and optional caller flags.
  `src/windows.rs:38-66` creates the job,
  starts the `Command` suspended,
  calls `job.adopt(&child)`,
  kills and reaps the child if adoption fails,
  and returns a `Tree` holding the job
  and a duplicated leader handle.
  On Windows the tree therefore has no spawn-to-assignment race
  for that child;
  descendants inherit the job by documented Windows job inheritance
  and no breakaway flag is set.

```rust
// fujimogn/child-tree@v0.2.5:src/windows.rs:21-24,38-47
fn creation_flags(options: &Options) -> u32 {
    SPAWN_FLAGS | NEW_PROCESS_GROUP | options.windows_creation_flags
}

pub(crate) fn spawn(command: &mut Command, options: &Options) -> io::Result<(Child, Tree)> {
    let job = Job::new_kill_on_close()?;
    let child = command.creation_flags(creation_flags(options)).spawn();
    command.creation_flags(0);
    let mut child = child?;
    if let Err(error) = job.adopt(&child) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error.into());
    }
```

- Can it contain the caller itself:
  no.
  The root API only spawns a new child through `Command`
  (`src/lib.rs:388-405`,
  `src/windows.rs:38-66`);
  it offers no constructor for a `Tree`
  from an existing process.
  `child-tree-windows` exposes `Job` creation,
  `adopt`,
  `adopt_handle`,
  `adopt_tokio_child`,
  `terminate`,
  `counts`,
  `contains`,
  `set_kill_on_close`,
  `wait_exit` and `send_ctrl_break`
  (`crates/child-tree-windows/src/lib.rs:156-320,414-464`);
  none assigns the current process.
  The only `GetCurrentProcess` call in the repository is in the test
  helper `crates/child-tree-windows/src/adoption_tests.rs:14,56`,
  not production code.
  Even calling `Job::adopt` on one's own process handle
  would require the process to have exactly one thread
  suspended once;
  a running caller does not.
  The crate therefore contains only a child supplied by the caller,
  usually a single-threaded suspended child it just spawned.

## What it adds beyond the job object

- A Rust library dependency plus the `child-tree` process-tree API:
  `Tree`,
  `Options`,
  `Backend`,
  `Containment`,
  `TreeState`,
  stop,
  kill,
  wait and detach operations,
  and the lower-level `child-tree-windows` `Job` API.
- Cross-platform code:
  Windows Job Object backend,
  Linux cgroup v2 or process-group backend,
  and macOS process-group observation in the same published package.
  On a Windows build the Unix-only dependencies are target-gated.
- Async runtime:
  no async runtime by default.
  The optional `tokio` feature adds `tokio`
  and `child-tree::tokio` wrappers;
  a default std build has no runtime requirement.
- Supervisor process:
  the library does not create a supervisor by itself,
  but to satisfy H2 for the `async-prompt` worker
  the worker must be a child of a process that calls
  `child-tree::spawn` or `child-tree-windows::Job::adopt`.
  Because the worker cannot put its already-running self into the job,
  a supervisor or launcher process in front of the worker is required.
  That supervisor would hold the job handle,
  spawn the worker suspended,
  adopt it and resume it;
  the supervisor itself is outside the job.
  If the supervisor is killed,
  its job handle closes
  and kill-on-close ends the worker tree.
  The supervisor must also watch the design's pipe
  and close or terminate the job at prompt end and on pipe close.
  This is an extra process beyond the accepted design's
  one worker per prompt,
  which H5 records as a design change for the owner.
- Sandbox:
  none.
  The crate creates only a kill-on-close job object on Windows
  and process containment mechanisms on Unix;
  it offers no filesystem,
  network,
  registry,
  token,
  UI or desktop sandbox.
- Shell and program changes:
  the PowerShell hook still starts a process as a .NET `Process`
  and reads its standard output,
  but with this candidate that process is the supervisor or launcher
  rather than the worker;
  the worker or launcher owns the job and pipe watch.
  No process number stored by the shell is required for job ownership;
  the shell's pipe closure path still has to be designed
  for the supervisor.

## Provenance and source quality

- Repository:
  `https://github.com/fujimogn/child-tree`,
  created `2026-12-19T04:14:53Z`,
  default branch `main`,
  not archived,
  disabled or a fork,
  pushed `2026-12-20T11:04:49Z`.
- Commit and release:
  tag `v0.2.5` resolves to commit
  `fff5a6a6331894fc4c83de2e632f059d37ed7152`,
  dated `2026-12-20T20:03:09+09:00`,
  subject `📝 Date the child-tree 0.2.5 release`;
  GitHub release `v0.2.5` published `2026-12-20T11:04:59Z`;
  crates.io published `child-tree` and `child-tree-windows` `0.2.5`
  at `2026-12-20T11:04:56Z` and `2026-12-20T11:04:55Z`;
  publisher is `fujimogn`.
- Release history:
  GitHub releases run from `v0.1.0` on 2026-12-19
  to `v0.2.5` on 2026-12-20;
  `CHANGELOG.md` records all three crates released together
  at the same version,
  and the `0.2.5` release note describes a macOS cleanup race fix.
- Source-to-artifact mapping:
  source is public at tag `v0.2.5`;
  crates.io checksums are recorded above;
  no prebuilt artifact or build script is present;
  the repository has `.github/workflows/ci.yml`
  and `Cargo.lock` at the tag.
- Source quality:
  `child-tree` forbids `unsafe` in its manifest
  and crate root
  (`Cargo.toml:32-33`,
  `src/lib.rs:31`);
  `child-tree-windows` denies unsafe
  and uses explicitly allowed blocks with `SAFETY` comments
  around Win32 calls
  (`crates/child-tree-windows/src/lib.rs` throughout);
  `tests/unsafe_scope.rs` asserts the exact unsafe sites
  and forbids others;
  `AdoptError` is a typed error with `Display`,
  `Error` and conversion to `io::Error`
  (`crates/child-tree-windows/src/lib.rs:95-154`);
  job and process handles use `OwnedHandle` and `BorrowedHandle` types;
  the documentation states that the crate reads no environment variables
  or configuration files
  (`docs/reference.md`,
  section `Configure it in code, not the environment`).
  No generated source beyond generated `windows-sys` dependency was found.

## Tests and CI

- CI workflow `.github/workflows/ci.yml`:
  the `test` job matrix runs on `ubuntu-24.04`,
  `ubuntu-24.04-arm`,
  `macos-latest` and `windows-latest`;
  for each it runs
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace` and
  `cargo test --workspace --all-features`;
  on `windows-latest` it also updates `windows-sys` to `0.61.2`
  and runs `cargo check --workspace --locked --all-features --all-targets`;
  the `windows-gnu` job runs on `windows-2025`
  with `x86_64-pc-windows-gnu` and MinGW-w64,
  runs the workspace tests with all features,
  then checks `windows-sys` `0.61.2`;
  the `cgroup` job runs the cgroup scenarios
  in a delegated systemd service on Ubuntu;
  the `msrv` job checks
  `cargo +1.88 check --workspace --all-features`
  on Linux,
  macOS and Windows;
  the `package` job runs formatting
  and `cargo publish --dry-run --workspace`.
- Latest CI runs:
  GitHub Actions runs on commit
  `fff5a6a6331894fc4c83de2e632f059d37ed7152`
  reported conclusion `success`
  (run IDs `50616932520` and `50616792260`),
  read 2026-12-20.
- Windows Job tests in
  `crates/child-tree-windows/tests/process.rs`:
  kill reaches grandchild,
  owner death reaches grandchild,
  no gap before adoption,
  child exit leaves grandchild until terminate,
  drop alone reaches grandchild,
  count detects grandchild without pipe,
  nested job scenario,
  adoption failures typed,
  adoption refuses more than one thread,
  adoption resumes the only thread,
  tokio child adoption and reaped-child error,
  spawn flags leave process group to caller,
  and `wait_exit` with a limit;
  `crates/child-tree-windows/src/adoption_tests.rs`
  tests thread-enumeration and resume failures after assignment.
- Root tests:
  `tests/tree.rs` exercises cross-platform spawn,
  kill,
  stop,
  wait,
  detach,
  containment backend and Windows Ctrl+Break cases;
  `tests/linux.rs`,
  `tests/subreaper.rs`,
  `tests/readme.rs` and
  `tests/unsafe_scope.rs` cover Unix paths,
  documentation versions and unsafe scope;
  no test of the PowerShell 7 hook,
  pipe closure or host kill exists upstream.
- Fuzzing and mutation:
  a search across the clone for fuzz,
  mutation,
  mutant,
  proptest,
  quickcheck and coverage tooling found no harness,
  corpus,
  target or CI wiring.
  No coverage configuration or published coverage report was found.
- Test execution by this run:
  none.
  No candidate code,
  build,
  test,
  example or benchmark was executed.

## Maintenance audit

- Tracker sample method:
  the repository had more than twenty issues at access,
  so the ten most recently updated issues were inspected,
  not cherry-picked by outcome.
  `gh api --method GET repos/fujimogn/child-tree/pulls?state=all&per_page=100`
  returned no pull requests.
- Issues:
  the ten most recently updated issues are numbered 32,
  30,
  31,
  29,
  21,
  24,
  22,
  33,
  28 and 27;
  all are authored by `fujimogn`;
  the same ten have no labels,
  assignees or milestones;
  issue 32,
  30,
  31,
  24 and 22 are closed
  with maintainer comments about the fix,
  test or release;
  issues 29,
  21,
  33,
  28 and 27 remain open;
  those open items are maintainer-authored measurement,
  cleanup,
  fixture,
  entry-point and CI-budget tasks,
  not unanswered external bug reports.
  Across all issue comments returned by the API,
  the commenter is `fujimogn`
  and comments are fix or release notes such as
  `Released in v0.2.0.`,
  `Done in v0.2.1`,
  `Fixed in v0.2.2` and
  `Fixed in 0.2.4`.
- Pull requests and reviews:
  no pull requests exist in the repository;
  there are therefore no reviewed merges,
  unreviewed external fixes or pull-request review latencies to sample.
- Commits and maintainer concentration:
  the GitHub contributors API returns only `fujimogn`;
  every commit in the sampled recent history is authored
  and committed by `fujimogn`;
  the maintainer concentration is one person.
- Releases and issue closure:
  eight GitHub releases were published between 2026-12-19
  and 2026-12-20,
  ending with `v0.2.5` at commit `fff5a6a`;
  issue closures point at the releases that carry the fixes;
  changelog links and release notes exist for the releases;
  maintenance work reaches published releases in the sampled window.
- Platform validation items still open:
  issue 23 asks to validate nested Windows Jobs
  in an interactive session,
  including enclosing job restrictions
  and Ctrl+C versus Ctrl+Break;
  issue 25 evaluates opt-in breakaway for Windows descendants
  and states that existing jobs stay kill-on-close by default;
  issue 19 tracks retiring the Tokio-specific Windows Job adapters later.
- Security and abandonment:
  GitHub security advisories API returned none;
  `SECURITY.md` says only the latest release receives security fixes
  and points to GitHub private vulnerability reporting;
  no abandonment comment was found in the issue sample;
  no stale unanswered external bug was found in the sample.
- Maintenance assessment:
  active releases and prompt maintainer response,
  with low external review signal and a single maintainer;
  the repository is newly created,
  so its history is about one day old at the read time;
  this is a maintenance concern for later scoring,
  not a screening hard-gate failure.

## Evidence record

- Candidate and exact version:
  `child-tree` `0.2.5` and `child-tree-windows` `0.2.5`
  at repository tag `v0.2.5`,
  commit `fff5a6a6331894fc4c83de2e632f059d37ed7152`,
  with the crates.io checksums above.
- Claim and decision relevance:
  targeted source evidence for whether the candidate can own
  the Windows job object for the `async-prompt` worker under H1 to H5;
  confirms hard gates and records the supervisor-process design change.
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
  H5 is an open owner preference
  because a supervisor or launcher process is required;
  not validated,
  scored or recommended.
- Primary URL,
  section and access date:
  <https://github.com/fujimogn/child-tree/tree/v0.2.5>,
  `crates/child-tree-windows/src/lib.rs`,
  `src/windows.rs`,
  `src/lib.rs`,
  `Cargo.toml`,
  `crates/child-tree-windows/Cargo.toml`,
  `Cargo.lock`,
  `.github/workflows/ci.yml`,
  `README.md`,
  `docs/reference.md`,
  `CHANGELOG.md`,
  `SECURITY.md` and tests;
  <https://crates.io/crates/child-tree/0.2.5> and
  <https://crates.io/crates/child-tree-windows/0.2.5>;
  GitHub repository,
  releases,
  issues,
  issue comments,
  pulls,
  commits,
  contributors,
  actions runs and security advisories APIs;
  accessed 2026-12-20.
- Clone path and revision:
  cloned from `fujimogn/child-tree` under the run's scratch folder with
  `gh repo clone fujimogn/child-tree <run scratch>/child-tree -- --depth 1`;
  the scratch path is not cited as evidence because it expires;
  the clone resolved to commit
  `fff5a6a6331894fc4c83de2e632f059d37ed7152`
  and tag `v0.2.5`;
  `git status --short` in the clone was empty;
  checksums of inspected files included
  `crates/child-tree-windows/src/lib.rs`
  `f63f25d4415ba9a801295a0cfc5704db82686e46729d1d31143e951da4324c37`,
  `src/windows.rs`
  `1faa078ec4471b7dd2a1a9412e84cc66b480a9c8d25e1bb76e4e61a88b27f42f`,
  `Cargo.toml`
  `7960c100647fa728ae04fa7b54382e714564118e7922632560ed757a0f50dee4`,
  `crates/child-tree-windows/Cargo.toml`
  `3b8ad4666d65e1517a7658699a5fdf2a764b41467835358addcafa17f24ee22e`
  and `Cargo.lock`
  `58edb4c73b5f2de3a51b6118a79988e4a72707c860c9e8322be37078737117a5`.
- Source ranges and excerpts:
  `crates/child-tree-windows/src/lib.rs:156-174,180-199`
  for job creation and kill-on-close;
  `crates/child-tree-windows/src/lib.rs:202-266,354-412`
  for adoption and assignment;
  `crates/child-tree-windows/src/lib.rs:268-276`
  for `TerminateJobObject`;
  `crates/child-tree-windows/src/lib.rs:81-83`
  for `Job` owning `OwnedHandle`;
  `src/lib.rs:388-405` for spawn entry points;
  `src/windows.rs:21-24,38-66,123-140`
  for Windows spawn,
  containment and kill;
  `Cargo.toml:8,18-33,39-54` and
  `crates/child-tree-windows/Cargo.toml:6,17-31`
  for licence,
  features,
  dependencies and unsafe policy.
- Exact commands run:
  `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no --property=CPUQuota=100% --property=MemoryMax=1G --property=TasksMax=64 --property=RuntimeMaxSec=60 --property=IOWeight=1 -- gh repo clone fujimogn/child-tree <run scratch>/child-tree -- --depth 1`;
  `git -C <run scratch>/child-tree log -1 --format='%H%n%cI%n%aI%n%s'`;
  `gh api --method GET repos/fujimogn/child-tree`;
  `gh api --method GET repos/fujimogn/child-tree/releases --paginate`;
  `gh api --method GET repos/fujimogn/child-tree/issues?state=all&per_page=100`;
  `gh api --method GET repos/fujimogn/child-tree/issues?state=all&per_page=10&sort=updated&direction=desc`;
  `gh api --method GET repos/fujimogn/child-tree/issues/comments?per_page=100`;
  `gh api --method GET repos/fujimogn/child-tree/pulls?state=all&per_page=100`;
  `gh api --method GET repos/fujimogn/child-tree/commits?per_page=100`;
  `gh api --method GET repos/fujimogn/child-tree/contributors?per_page=100`;
  `gh api --method GET repos/fujimogn/child-tree/actions/runs?per_page=10`;
  `gh api --method GET repos/fujimogn/child-tree/security-advisories`;
  `curl --silent --show-error --user-agent 'monochromatic-vet' https://crates.io/api/v1/crates/child-tree/0.2.5`;
  `curl --silent --show-error --user-agent 'monochromatic-vet' https://crates.io/api/v1/crates/child-tree-windows/0.2.5`;
  and local `rg`,
  `read`,
  `git log`,
  `git status` and `sha256sum` reads inside the clone.
  All commands completed successfully;
  elapsed times were not measured;
  working directory was `/home/user/Monochromatic` for repository reads
  and the clone under the run's scratch folder for clone reads;
  host OS is Linux `x86_64`;
  no container or VM image was used;
  environment boundaries were read-only source and API reads
  with no candidate code executed
  and no write to any service.
- Outcome and reason:
  hard-gate confirmed and becomes a finalist
  for the later Windows guest validation task.
  The crate creates a kill-on-close job,
  sets no breakaway flags,
  assigns suspended children before resume,
  terminates through `TerminateJobObject` or handle close,
  provides typed errors and Windows CI tests.
  Licence,
  provenance,
  inspectability,
  category fit,
  required platform and reproducible validation path pass.
  It cannot contain the already-running caller,
  so using it for the worker requires a supervisor or launcher process
  in front of the worker
  and the supervisor must own the pipe watch;
  H5 records that as an open design change for the owner,
  as with the other candidates that spawn a wrapped child.
  If the owner rejects an extra supervisor process,
  this candidate would not fit the accepted design.
  It adds no mandatory async runtime and no sandbox;
  the optional `tokio` feature is off by default.
  No candidate code was executed,
  no Windows guest was started,
  and no validation,
  scoring or recommendation was performed.
