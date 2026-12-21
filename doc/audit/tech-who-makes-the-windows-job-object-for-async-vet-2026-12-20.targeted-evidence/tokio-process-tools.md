# Targeted source evidence: tokio-process-tools

Not final and not approved.
This file records targeted source evidence for `tokio-process-tools` only;
no candidate is scored or recommended here.
Only the project declares work complete (rule `SGO`).

- Written by:
  the Pi targeted-evidence run `target-evidence-job-object-tokio-process-tools-1`
  on `main` in the main checkout `~/Monochromatic`,
  accessed 2026-12-20.
- Checked by:
  no second agent or reviewer.
- What was done and checked:
  read the governed vet report,
  the governing skill,
  the Pi brief rules,
  cloned the repository at commit `d5195c768f70`,
  downloaded and checksum-verified the published `0.11.3` crate,
  read its manifest,
  licence files,
  job-object source,
  process-group source,
  spawn and public API source,
  drop and termination source,
  tests,
  CI workflow,
  changelog and README,
  and sampled GitHub repository metadata,
  releases,
  tags,
  issues,
  pull requests,
  CI runs and security advisories.
- What is open:
  no candidate code was executed,
  so no runtime behaviour on Windows x86-64 was measured by this report;
  finalist validation is not reached because the candidate exits on hard constraints.

## Candidate, version and provenance

- Candidate:
  `tokio-process-tools`,
  crates.io version `0.11.3`,
  published 2026-10-06T09:24:56Z,
  [crates.io](https://crates.io/crates/tokio-process-tools/0.11.3),
  source repository [`lpotthast/tokio-process-tools`](https://github.com/lpotthast/tokio-process-tools).
- Published version and checksum:
  `0.11.3` crates.io checksum `525a22a4c2b878347c184b08db73c74bee55778c9aca6be67a02b2c59a51eb59`.
  The crate tarball downloaded from crates.io was unpacked and its `sha256sum` matched that checksum.
  Its `Cargo.toml.orig:3` declares version `0.11.3` in the published tarball,
  as does the repository tag `v0.11.3` manifest.
- Source revision inspected for citations:
  repository tag `v0.11.3` at commit `f272f8f7225f5407d25fd2e266fad590cc3cba54`,
  and shallow-clone default-branch HEAD at commit `d5195c768f70dac1c275b51972d65a498922b27c`,
  committed 2026-10-20T17:11:10+02:00,
  whose `Cargo.toml:3` and `CHANGELOG.md:8` declare unpublished version `0.11.4`.
  The HEAD `job_object.rs` differs from the published `0.11.3` file only in comment punctuation at two lines;
  the public API,
  Win32 calls and absence of kill-on-close are the same in both.
- Licence files and manifest:
  `Cargo.toml:10` declares `license = "MIT OR Apache-2.0"`;
  `LICENSE-MIT` and `LICENSE-APACHE` are present in the repository and the published crate.
  GitHub repository metadata reports the detector result `Apache-2.0`,
  while the manifest and both licence texts declare the dual licence.
- Provenance:
  crates.io version metadata records `published_by` login `lpotthast` with `github_username_matches: true`;
  the crate has 30 versions and 23 GitHub releases.
  The latest GitHub release is `v0.11.3`,
  published 2026-10-06T11:25:04Z,
  targeting `main`.
  Repository metadata:
  not archived,
  default branch `main`,
  created 2025-01-05T17:27:01Z,
  last pushed 2026-10-20T15:16:01Z.
  No `build.rs`,
  native build script,
  generated binding artifact or downloaded binary was found in the crate;
  the only native boundary is `windows-sys` FFI calls from Rust source.
  No lifecycle script or post-install command is declared.
- Primary URLs and sections:
  <https://github.com/lpotthast/tokio-process-tools/tree/v0.11.3>,
  <https://github.com/lpotthast/tokio-process-tools/tree/d5195c768f70>,
  <https://crates.io/crates/tokio-process-tools/0.11.3>;
  accessed 2026-12-20.

## Claim and decision relevance

`tokio-process-tools` is an async subprocess orchestration library for Tokio.
Its README describes explicit output consumption,
bounded buffering,
process termination and cleanup controls.
On Windows it wraps each spawned child in a console process group and an anonymous
Job Object so its forceful termination path can call `TerminateJobObject`.
The question for this decision is whether it can provide the owner's job object
that contains the worker and every process it starts and ends them when the job closes.
That question decides hard constraints H1 and H2,
and the accepted design fit decides H5;
it is relevant to criteria C1 to C7 if it had survived.

## Licence and dependency surface

- Licence:
  `MIT OR Apache-2.0`.
  Both MIT and Apache-2.0 are permissive licences treated as compatible with the
  repository's `LGPL-3.0-or-later` in this vet report's screening.
  The dual licence passes H4 on licence terms.
- Direct runtime dependencies from `Cargo.toml:21-34` and the `0.11.3` crates.io dependency record:
  `bytes` `1.11.1` with `std`,
  `memchr` `2.7.6`,
  `thiserror` `2.0.17` with `std`,
  `tokio` `1.48.0` with features `process`,
  `sync`,
  `io-util`,
  `macros`,
  `rt-multi-thread` and `time`,
  `tracing` `0.1.41` with `std`,
  `typed-builder` `0.23.2`,
  `unwrap-infallible` `1.0.0`,
  and on `cfg(windows)` only `windows-sys` `0.61.2` with features `Win32_Foundation`,
  `Win32_System_Console`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
  On `cfg(unix)` only,
  `nix` `0.31.2` with `signal` and `process` is added and is absent from a Windows graph.
  Dev-only dependencies are `assertr`,
  `criterion`,
  `jiff`,
  `proptest`,
  `tempfile`,
  `tokio` with `fs`,
  `tokio-test`,
  `tracing-test` and the crate itself for its test helper binary;
  they are not runtime dependencies.
- Transitive runtime closure:
  following the `dependencies` entries in the repository `Cargo.lock` from the normal
  runtime direct dependencies gives 25 packages for the Windows path,
  including `tokio` `1.52.3`,
  `windows-sys` `0.61.2`,
  `windows-link` `0.2.1`,
  `thiserror-impl` `2.0.18`,
  `tokio-macros` `2.7.0`,
  `typed-builder-macro` `0.23.2`,
  `proc-macro2`,
  `quote`,
  `syn`,
  `mio`,
  `signal-hook-registry`,
  `once_cell`,
  `pin-project-lite`,
  `tracing-core`,
  `valuable`,
  `libc`,
  `errno`,
  `wasi` and `unicode-ident`.
  The lock file is from the `0.11.4` HEAD and resolves newer versions than the manifest floors;
  it was read as a resolved graph,
  not built.
  The 29-package Unix path adds `nix` and its platform crates and is not the target graph.
- Repository catalog fit:
  `rust-catalog.toml` has floors for `bytes` `>=1.12.2`,
  `memchr` `>=2.8.4`,
  `tokio` `>=1.54.2` and `tracing` `>=0.1.45`,
  which are higher than this crate's declared floors,
  and has no entry for `tokio-process-tools`,
  `windows-sys`,
  `thiserror`,
  `typed-builder` or `unwrap-infallible`.
  Adopting it would need catalog entries and floor alignment;
  this is dependency-policy evidence,
  not the deciding hard-gate failure.
- Same-author dependencies:
  none of the direct dependencies is published by `lpotthast`.
- Native,
  generated and downloaded artifacts:
  none in the source or published crate;
  the Win32 declarations come from the public `windows-sys` crate.

## Production source: job object creation, kill-on-close and assignment

The Windows job wrapper is `src/process_handle/group/job_object.rs` at the recorded commit.
It creates a new anonymous job for a spawned child,
opens that child's process by PID,
assigns it to the job,
and provides explicit `TerminateJobObject` and `CloseHandle`.

```rust
// tokio-process-tools@d5195c768f70:src/process_handle/group/job_object.rs:53-77
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }

        // SAFETY: `PROCESS_SET_QUOTA | PROCESS_TERMINATE` are the access rights required by
        // `AssignProcessToJobObject`. `bInheritHandle = 0` keeps the handle non-inheritable.
        let proc_handle = unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid) };
        if proc_handle.is_null() {
            let err = io::Error::last_os_error();
            // SAFETY: `job` is a valid handle returned by `CreateJobObjectW` above.
            unsafe {
                CloseHandle(job);
            }
            return Err(err);
        }

        // SAFETY: Both handles are valid and `proc_handle` was opened with the rights
        // `AssignProcessToJobObject` documents as required.
        let assigned = unsafe { AssignProcessToJobObject(job, proc_handle) } != 0;
        // SAFETY: `proc_handle` is a valid handle returned by `OpenProcess` above. We no longer
        // need it; the assignment outlives the handle.
        unsafe {
            CloseHandle(proc_handle);
        }
```

The crate does **not** set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
No `SetInformationJobObject` call exists anywhere in `src`;
the only job limits it could set are never set.
The source states the omission is deliberate:

```rust
// tokio-process-tools@d5195c768f70:src/process_handle/group/job_object.rs:9-13
//! This deliberately does **not** set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Closing the handle
//! must not kill the assigned processes. Otherwise dropping a `ProcessHandle` after
//! [`crate::ProcessHandle::into_inner`] or
//! [`crate::ProcessHandle::must_not_be_terminated`] would kill a child the caller intentionally
//! chose to detach.
```

The same fact is recorded in `CHANGELOG.md:94-96` and in
`src/process_handle/mod.rs:296-298` and `src/process_handle/group/mod.rs:275-277`.
The `Drop` implementation only calls `CloseHandle`:

```rust
// tokio-process-tools@d5195c768f70:src/process_handle/group/job_object.rs:96-116
    pub(super) fn terminate(&self, exit_code: u32) -> io::Result<()> {
        use windows_sys::Win32::System::JobObjects::TerminateJobObject;
        // SAFETY: `self.handle` is a valid Job Object handle owned by this struct.
        let ok = unsafe { TerminateJobObject(self.handle, exit_code) } != 0;
        if !ok {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for JobObject {
    fn drop(&mut self) {
        use windows_sys::Win32::Foundation::CloseHandle;
        // SAFETY: `self.handle` is a valid Job Object handle owned by this struct and is not used
        // after this call.
        unsafe {
            CloseHandle(self.handle);
        }
    }
}
```

`TerminateJobObject` is called only by the library's explicit kill or drop-cleanup paths:
`src/process_handle/group/mod.rs:238-270` routes `send_kill` to `job.terminate(1)`,
`ProcessHandle::kill`,
`start_kill` and `terminate` call it,
and an armed `ProcessHandle` dropped in Rust calls `send_kill_signal` in `src/process_handle/drop_guard.rs:24-48`.
No code path calls `TerminateJobObject` when the owning process dies abruptly,
when the job handle is closed by process exit,
or when `JobObject::drop` runs.

Assignment happens after `Command::spawn` through the child's PID,
and the crate states that `tokio::process::Command` does not expose `CREATE_SUSPENDED`:

```rust
// tokio-process-tools@d5195c768f70:src/process_handle/group/job_object.rs:35-38
    /// There is a small race window between `Command::spawn` and this assignment in which the
    /// child could already have spawned a grandchild. Tokio's `Command` does not expose
    /// `CREATE_SUSPENDED`, so we cannot eliminate that window here. The assignment is performed
    /// as soon as the child handle is available, which keeps the window microscopic.
```

`prepare_command` sets only `CREATE_NEW_PROCESS_GROUP` on Windows
(`src/process_handle/group/mod.rs:43-50`),
and `ProcessGroup::from_spawned_child` calls `JobObject::new_with_child(&child)`
once per spawned child (`src/process_handle/group/mod.rs:98-122`).
Each `ProcessHandle` therefore owns its own separate job object for its own child;
there is no shared job object for the worker and all its children.
README lines 397-402 repeat the same post-spawn assignment limitation:
"grandchildren forked in the small window before assignment are not captured by the job".

## Whether it can contain the caller itself or only children it starts

It can contain only children it starts,
not the caller itself.

- `Process::new` accepts a `tokio::process::Command` and is the only public way to
  create a `Process` (`src/process/builder.rs:63-65`),
  and `Process::spawn` is the only public path to a `ProcessHandle`
  (`src/process/builder.rs:208-224`).
- `ProcessHandle::spawn_with_stream_configs` creates a `ProcessGroup` from a freshly
  spawned `tokio::process::Child` (`src/process_handle/spawn.rs:14-49`),
  and `ProcessGroup::from_spawned_child` is `pub(crate)`
  (`src/process_handle/group/mod.rs:98`).
- `JobObject` is `pub(super)` (`src/process_handle/group/job_object.rs:18`),
  not a public type.
- The crate source contains no `GetCurrentProcess`,
  `assign_current_process`,
  post-spawn assignment,
  adopt-existing-process or raw-child API;
  a search of `src` for these names and for `GetCurrentProcess` found none.
- The job handle is created with null attributes and assigned by opening the child's PID,
  not the current process.
  The public exports in `src/lib.rs:18-71` expose `Process`,
  `ProcessHandle`,
  output stream types and termination types,
  with no job-object type and no existing-process adoption function.

Consequently the alive worker started by the PowerShell hook cannot be placed in a job by this crate.
To contain the worker itself with this crate the worker would have to run under a Rust
supervisor that spawns it as a child through `Process::new`,
such as a re-exec stage.
That adds a supervisor or parent process the accepted design does not have,
and still leaves the child's job without kill-on-close.

## What it adds beyond the job object

- An async runtime requirement:
  the crate depends on `tokio` with `process`,
  `sync`,
  `io-util`,
  `macros`,
  `rt-multi-thread` and `time`.
  `Process::new` takes a `tokio::process::Command`;
  asynchronous waiting and termination need a Tokio runtime,
  and `TerminateOnDrop` graceful shutdown requires a multithreaded runtime
  (`src/terminate_on_drop.rs:52-70`).
- A subprocess orchestration and output-stream stack:
  bounded output buffers,
  single-subscriber and broadcast stream backends,
  replay policies,
  line parsing and visitors,
  process naming,
  graceful shutdown escalation and drop guards.
  The crate's `src` has 74 Rust files and 17,413 lines by `wc -l`;
  the job-object wrapper is 116 lines,
  the process-group module is 307 lines,
  and the termination module is 584 lines.
- A panic-on-drop contract:
  an armed `ProcessHandle` that is dropped without a terminal call attempts a kill and
  then panics (`src/process_handle/drop_guard.rs:24-48`,
  `src/panic_on_drop.rs:48-70`).
  `into_inner` and `must_not_be_terminated` opt out,
  and behind them the job handle closes without killing anything because kill-on-close is not set.
- No sandbox:
  it adds no filesystem,
  network,
  credential or privilege restriction.
  It only wraps child spawning,
  output capture,
  termination and cleanup.
  It does not create a supervisor process on its own,
  but containing the worker requires a supervisor or re-exec child process as stated.

## Tests and CI

- Workflow:
  `.github/workflows/ci.yml` runs on push to `main` and pull requests.
  Jobs are `fmt`,
  `check`,
  `clippy`,
  `test`,
  `build`,
  `doc` and `msrv`.
  The `test` matrix runs `cargo test --all-targets --locked` on `ubuntu-latest`,
  `macos-latest` and `windows-latest`.
  The `clippy` job runs on `ubuntu-latest` with `-D warnings`;
  `fmt`,
  `check`,
  `build`,
  `doc` and `msrv` also run on `ubuntu-latest`.
  CI does not run the `Justfile` audit or semver-checks recipes.
- Windows job-object test coverage:
  `tests/kill.rs:49-135` `kill_propagates_to_grandchildren` spawns a parent that starts a grandchild,
  then calls `process.kill().await` and polls the grandchild PID until gone.
  That exercises explicit `TerminateJobObject` while the parent handle is alive.
  No test was found for `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  abrupt death of the owning process,
  drop of a disarmed handle leaving a child alive on Windows,
  or one job containing the caller and all its children.
  The drop-guard tests for `must_not_be_terminated` letting a child outlive a dropped
  handle are gated `#[cfg(unix)]` (`tests/drop_guard.rs:31-75`).
  Windows-specific tests cover `terminate` signal fallback,
  canceled terminate drop guards,
  `CTRL_BREAK_EVENT` signal handling and preflight reaping,
  not job close lifetime.
- Property-based tests and fuzzing:
  `proptest` is used only for `LineParser` property tests at `src/output_stream/line/parser.rs:457-531`.
  No fuzz target,
  mutation workflow or coverage report configuration was found.
- CI evidence:
  the `v0.11.3` tag run at commit `f272f8f7225f` completed successfully on 2026-10-06,
  including `test (windows-latest)`.
  The `main` run at inspected HEAD `d5195c768f70` on 2026-10-20 failed:
  `fmt`,
  `build`,
  `doc`,
  `msrv`,
  `clippy`,
  `test (ubuntu-latest)` and `test (macos-latest)` succeeded,
  while `test (windows-latest)` failed compiling the `output_collection` test target with `-D warnings`:
  `error: unused imports: GracefulShutdown, UnixGracefulShutdown, and WindowsGracefulShutdown`
  at `tests/output_collection.rs:10`,
  and `error: function assert_eof_timeout is never used` at `tests/output_collection.rs:31`.
  Thus the published release CI passed on Windows,
  while the unreleased `0.11.4` HEAD CI is red on Windows at test compile time.
  No test was executed by this report.

## Maintenance audit

- Repository metadata at access:
  not archived,
  open issues count zero,
  last push 2026-10-20,
  created 2025-01-05,
  30 crates.io versions and 23 GitHub releases.
  Latest release `v0.11.3` published 2026-10-06.
  GitHub security advisories endpoint returned an empty list;
  no security report exists in the issue tracker because there are no issues.
- Issues:
  the issues endpoint returned 13 items,
  all pull requests and zero true issues.
  The tracker has no open or closed issues,
  which is low-signal rather than evidence of health.
- Pull requests:
  all 13 pull requests were inspected (the whole tracker,
  not a cherry-picked sample).
  Twelve were authored and merged by owner `lpotthast`;
  one external PR 13 by `tunafysh` changed Windows constants imports,
  opened 2026-04-09,
  merged by the owner 2026-04-11 without a recorded review,
  and the owner replied after merge that it would ship in `0.8.1`.
  No review records were returned for the sampled PRs.
  Merge latency for owner-authored PRs was mostly same day;
  PR 4 opened 2025-05-17 and merged 2025-10-14,
  while PR 13 took two days.
  There are no open pull requests at access.
  Maintainer concentration is high:
  one owner authored almost all commits and PRs,
  published all 30 crate versions,
  and merged all PRs.
- Releases and maintenance reaching releases:
  three commits landed after `v0.11.3`:
  `7a02bc06a9b3` and `5e212b0272da` on 2026-10-14 and 2026-10-20,
  and `d5195c768f70` on 2026-10-20.
  The manifest and changelog declare `0.11.4` dated 2026-10-20,
  but crates.io still reports `0.11.3` as newest at access on 2026-12-20.
  So recent maintenance merges have not reached a published release for about two months,
  and the release-candidate HEAD CI is red on Windows.
- Abandonment and compatibility:
  the project is active in 2026 with frequent releases through October 2026 and a responding owner,
  so it is not abandoned.
  The single-maintainer concentration,
  empty public issue tracker,
  two-month-unreleased HEAD changes,
  red Windows HEAD CI and lack of job-lifetime tests are maintenance concerns.
  They are not the screening hard-gate failure,
  but they would matter for later scoring
  if the crate were otherwise eligible.

## Hard-gate outcomes

- Category fit:
  pass.
  `tokio-process-tools` is a Rust library crate with `src/lib.rs`,
  and the crates.io version metadata records `has_lib: true`.
  A Rust program can depend on it as a library crate.
  The PowerShell hook cannot link it directly;
  only the Rust worker or another Rust program can use it.
- H1 worker and every descendant end at prompt end and host exit or kill:
  fail.
  The crate cannot put the worker itself in its job;
  it creates one job per spawned child and assigns only that child after spawn.
  It also never sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  so closing the job handle on parent exit or crash does not end the associated processes.
  Only an explicit live-code call to `TerminateJobObject` ends them.
  A worker using it for `git` and other children would leave those children outside the
  worker's own lifetime guarantee,
  and an abrupt worker death would leave each child job's processes running.
- H2 worker and every process it starts are one job that ends its processes when closed:
  fail.
  Each spawned child gets its own anonymous job (`JobObject::new_with_child` per spawn),
  the worker is in no job,
  and the job has no kill-on-close limit so closing it does not end its processes.
  The source states the deliberate omission of `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
- H3 no stored process number,
  no shell job-control change,
  no inter-prompt process:
  pass at source for the crate's own behaviour,
  since it spawns children without touching shell job control and can be used per prompt;
  it does not rescue the H1 and H2 failures.
  Using it to contain the worker would still need a supervisor or re-exec process.
- H4 source inspectable,
  licence compatible and prebuilt artifact mapped to source:
  pass.
  Source is public at tag `v0.11.3` and commit `d5195c768f70`,
  the published crate checksum matches,
  licence is `MIT OR Apache-2.0` with both texts present,
  and there is no prebuilt or native artifact.
  The dual licence is compatible with `LGPL-3.0-or-later` for this vet report's treatment.
- H5 fits the accepted design's prompt cycle:
  fail as the accepted design stands.
  The accepted design starts the worker directly from the PowerShell hook with no supervisor or launcher process.
  This crate only controls children spawned through its `Process::new` builder,
  so containing the worker requires a supervisor or re-exec process in front of the
  worker and a Tokio runtime in the Rust program,
  both changes the design does not have.
  A designed extra process would need the owner's authorization.
- High-trust inspectability:
  pass.
  The Win32 job wrapper is small and readable,
  unsafe blocks are explicit with safety comments,
  and no hidden native code or generated artifact is present.
  The larger orchestration surface and unsafe FFI still add audit weight.
- Required platform:
  Windows x86-64 is supported by the `windows-sys` target dependency and the `windows-latest` CI matrix;
  the published release tag CI passed Windows,
  but HEAD CI currently fails Windows test compilation.
  No runtime validation occurred here.
- Reproducible validation path and security boundary:
  not reached because the candidate exits on H1 and H2.
  It adds no sandbox or credential boundary;
  its security-relevant surface is process creation,
  kill-on-close absence and FFI.

## Outcome and reason

Outcome:
**exit before finalist validation**,
not hard-gate confirmed and not a finalist.
The deciding evidence is at `src/process_handle/group/job_object.rs:9-13`,
`src/process_handle/group/job_object.rs:53-72`,
`src/process_handle/group/job_object.rs:96-115`,
`src/process_handle/group/mod.rs:98-122` and `src/process/builder.rs:63-65,208-224`:
the crate explicitly refuses to set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
only assigns a child it just spawned,
creates a separate job per spawned child,
and offers no way to enroll the caller worker.
It therefore fails hard constraints H1 and H2,
and fails H5 as the accepted design stands because containing the worker needs a
supervisor or re-exec process that the design does not have.
Its dual licence and published source provenance pass,
but software points cannot rescue a hard-gate failure.
This report scores nothing and recommends nothing.

## Evidence records and commands

- Clone:
  `gh repo clone lpotthast/tokio-process-tools <run scratch>/tokio-process-tools -- --depth 1`
  from working folder `~/Monochromatic`,
  exit status 0,
  result HEAD `d5195c768f70dac1c275b51972d65a498922b27c`,
  committed 2026-10-20T17:11:10+02:00.
  The clone is shallow and ephemeral under the run scratch folder;
  the upstream URL and commit identify every citation,
  and no scratch path is cited as evidence.
  The tag `v0.11.3` commit is `f272f8f7225f5407d25fd2e266fad590cc3cba54`.
- Published crate check:
  command from `~/Monochromatic`:

  ```sh
  # crates.io/tokio-process-tools/0.11.3 tarball
  curl -sS -L -A 'monochromatic-vet' \
    -o <run scratch>/tokio-process-tools-0.11.3.crate \
    https://crates.io/api/v1/crates/tokio-process-tools/0.11.3/download
  ```

  then `sha256sum`,
  exit status 0,
  resulting SHA-256 `525a22a4c2b878347c184b08db73c74bee55778c9aca6be67a02b2c59a51eb59`,
  matching the crates.io version checksum.
- Metadata reads:
  `curl -sS -A 'monochromatic-vet' https://crates.io/api/v1/crates/tokio-process-tools`
  and the `0.11.3` version and dependencies endpoints,
  plus `gh api` repository,
  releases,
  tags,
  issues,
  pull requests,
  pull request reviews,
  pull request comments,
  compare,
  actions runs and jobs,
  and security advisories endpoints,
  all exited 0.
  GitHub API logs for the failed Windows job were read from the run record;
  exit status of that run was failure.
- Environment:
  Linux x86_64 host,
  no container or VM,
  no candidate code executed,
  no credential or repository mounted into a candidate,
  no third-party build,
  test,
  binary or script run.
  Elapsed time was not measured because every operation was a read-only API call or file read.
- Access date for all URLs and API reads:
  2026-12-20.
- Primary URL sections:
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/src/process_handle/group/job_object.rs>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/src/process_handle/group/mod.rs>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/src/process/builder.rs>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/src/process_handle/drop_guard.rs>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/tests/kill.rs>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/.github/workflows/ci.yml>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/README.md>,
  <https://github.com/lpotthast/tokio-process-tools/blob/d5195c768f70/CHANGELOG.md>,
  and <https://crates.io/crates/tokio-process-tools/0.11.3>.

## Evidence limits and what was not done

- No candidate code was executed by this report:
  no cargo check,
  build,
  test,
  benchmark,
  binary,
  script or Windows guest ran.
  All behaviour claims rest on the cited producer source,
  crate manifests,
  crates.io metadata,
  GitHub API records and CI logs.
- No Windows host or guest was started;
  runtime Windows job lifetime behaviour is not measured here.
- The source citations quote HEAD `d5195c768f70` (`0.11.4`) paths and lines;
  the published `0.11.3` tarball was also read and its job-object source matches HEAD except comment punctuation,
  with checksum verified.
- The transitive graph was read from `Cargo.lock` and crates.io dependency records,
  not resolved by a build;
  transitive licences were not closed crate by crate.
- The maintenance sample covers zero issues (none exist) and all 13 pull requests,
  plus releases,
  tags and CI runs through access;
  it is not a continuous monitoring window.
- No independent vulnerability scan was run;
  the GitHub security advisories endpoint returned an empty list.
- No second reviewer checked this file.
  It is unapproved and non-final.
