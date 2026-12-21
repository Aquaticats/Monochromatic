# Targeted evidence: cargo-gamma-process 0.9.3

Unapproved and non-final.
Agent-written targeted source evidence for
[the Windows job-object vet report][vet-report],
requested for the serious alternative `cargo-gamma-process` only.
Written on 2026-12-20 by the run
`target-evidence-job-object-cargo-gamma-process-1`.
No candidate code was built,
tested or run;
no score,
ranking or recommendation is given.
Only the project declares work complete (rule `SGO`).

## What was done and checked, and what is open

This record answers the targeted source-evidence request for
`cargo-gamma-process` `0.9.3` and its companion `cargo-gamma-unsafe` `0.9.3`
from `microsoft/ox-tools`.
Every behaviour claim rests on the cited producer source at the pinned commit
and tag,
or on crates.io and GitHub API metadata;
none rests on an invocation or a stand-in.
Checked:

- the release tag,
  annotated tag object,
  commit and published checksums agree with the inspected source;
- licence texts,
  manifests,
  direct and transitive dependency surface,
  build script,
  and compatibility with the repository catalogue and licence policy;
- the source lines that create the job object,
  install `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assign a process,
  terminate it,
  close its handle,
  and launch a child suspended before assignment;
- whether a caller process can join the job itself or only children it starts;
- whether a program can depend on the crate as a library,
  and what it adds beyond the job object;
- tests,
  CI,
  fuzzing and mutation evidence;
- the maintenance sample from issues,
  pull requests,
  commits and releases.

Open:

- no Windows guest ran,
  so prompt-end,
  host-exit and host-kill behaviour is unverified at runtime;
- the crate is an internal implementation detail with hidden rustdoc and an
  explicit upstream stability warning,
  which is a risk for later validation and scoring;
- containing the accepted worker requires a supervisor or launcher process,
  which is an owner design change under H5 and not settled here;
- transitive licence strings come from crates.io metadata,
  not from packaged licence texts;
- no second reviewer or independent check ran;
- scoring,
  ranking,
  finalist validation and recommendation remain later work.

## Candidate identity, provenance and access

- Candidate and version:
  `cargo-gamma-process` `0.9.3` with `cargo-gamma-unsafe` `0.9.3`,
  repository `https://github.com/microsoft/ox-tools`,
  workspace member crates under `crates/cargo-gamma-process` and
  `crates/cargo-gamma-unsafe`.
- Release tag:
  `cargo-gamma-process-v0.9.3` is an annotated tag object
  `d5a18c2d980c8ef5b7ec3ea6fae7df6086f3f565` pointing at commit
  `4de363c09f0e23dc2aa762b7e3eb1fdb7f019ce3`,
  dated 2026-12-18T08:18:30Z,
  subject `chore(cargo-gamma): release all eight crates at 0.9.3 (#512)`.
- GitHub release:
  `cargo-gamma-process v0.9.3`,
  published 2026-12-18T10:55:57Z,
  target `main`,
  body `release all eight crates at 0.9.3 (#512)`.
- Published packages:
  crates.io `cargo-gamma-process` `0.9.3`,
  published 2026-12-18T10:30:04Z by `microsoft-oss-releases`,
  licence `MIT`,
  edition `2024`,
  `rust_version` `1.97`,
  `has_lib: true`,
  `bin_names: []`,
  checksum `6d578e50c1e32b3d0ff057d0f3c6363b13483d8d42422013c960b993cc45dba7`;
  crates.io `cargo-gamma-unsafe` `0.9.3`,
  published 2026-12-18T10:21:04Z by `microsoft-oss-releases`,
  licence `MIT`,
  edition `2024`,
  `rust_version` `1.97`,
  checksum `77a51d8b30562255bf0845f5ba44e0aaf76d909920a60b4d2c781a8c41192cae`.
- Package checks:
  the downloaded `cargo-gamma-process-0.9.3.crate` and
  `cargo-gamma-unsafe-0.9.3.crate` SHA-256 values equal those checksums.
  Both packages' `.cargo_vcs_info.json` name `sha1`
  `4de363c09f0e23dc2aa762b7e3eb1fdb7f019ce3`.
- Inspected clone revision:
  shallow clone HEAD `9cbffcfbff9f2283f15830f3694e0536e7fe88a1`,
  committed 2026-12-18T19:02:04+01:00,
  subject `test(cargo-each): replace probe-driven scheduler e2e tests with
  deterministic unit tests (#517)`.
  The GitHub compare API from `4de363c` to `9cbffcf` reports that no file under
  `crates/cargo-gamma-process` or `crates/cargo-gamma-unsafe` changed.
  `diff -r --brief` between the extracted published packages and the clone's
  crate folders reported only the normalized `Cargo.toml`,
  plus the generated
  `Cargo.lock`,
  `Cargo.toml.orig` and `.cargo_vcs_info.json` in the packages.
  All `.rs` source files match the published `0.9.3` packages.
- Build script and artifacts:
  `crates/cargo-gamma-process/Cargo.toml:9` sets
  `build = "tests/support/output-helper.rs"`.
  The file is included in the published package.
  At build time it prints `cargo::rerun-if-changed` and
  `cargo::rustc-env=CARGO_GAMMA_PROCESS_HELPER=...` and returns
  (`tests/support/output-helper.rs:12-20`).
  Its test-invocation branch handles `--gamma-step=` directives
  (`tests/support/output-helper.rs:22-139`),
  including spawn,
  network connection to a test listener,
  file writes and memory allocation,
  but that branch runs only when a test invokes the compiled helper with
  arguments.
  No prebuilt binary,
  generated source or downloaded artifact ships in either package.
- Repository metadata at access time:
  public,
  not archived,
  licence detector `MIT`,
  default branch `main`,
  created 2026-03-10T18:22:33Z,
  pushed 2026-12-20T09:01:13Z,
  stargazers count 37,
  forks count 13,
  open issues count 38.
- Access date:
  2026-12-20.
- Clone and access method:
  shallow clone under the run scratch folder with
  `gh repo clone microsoft/ox-tools <run scratch>/ox-tools -- --depth 1`
  from working folder `~/Monochromatic`.
  The scratch path is not cited as evidence;
  every citation below uses the upstream-relative path at the stated commit
  and can be recreated from the repository and commit.
  Metadata came from `gh api`,
  the crates.io API and `static.crates.io`.
  All reads exited 0 except an optional collaborators request that returned
  HTTP 403 and was not used.

## Licence and dependency surface

- Licence:
  root `LICENSE` is the MIT License,
  `Copyright (c) Microsoft Corporation`.
  Root `Cargo.toml:12` sets workspace `license = "MIT"`;
  both crate manifests inherit it with `license.workspace = true`
  (`crates/cargo-gamma-process/Cargo.toml:16`,
  `crates/cargo-gamma-unsafe/Cargo.toml:15`).
  The published manifests declare `license = "MIT"`.
  MIT is permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence
  (`package/async-prompt/cli/Cargo.toml:21`).
  The repository's `deny.toml:49-62` allows MIT,
  Apache-2.0 and Unicode-3.0 among its licences.
- Direct normal dependencies of `cargo-gamma-process`:
  `cargo-gamma-unsafe = "=0.9.3"` (same publisher),
  `ohno = "0.5.3"` (default features off),
  and on macOS `libc = "0.2.191"`.
  Feature `fault-injection` is a test-only fault vocabulary.
  Dev dependencies are `bolero = "=0.13.4"`,
  `camino = "1.2.6"` and `tempfile = "3.27.0"`.
- Direct normal dependencies of `cargo-gamma-unsafe`:
  on Windows `windows-sys = "0.61.2"` with features
  `Win32_Foundation`,
  `Win32_System_Diagnostics_Debug`,
  `Win32_Security`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_IO`,
  `Win32_System_JobObjects`,
  `Win32_System_SystemServices` and
  `Win32_System_Threading`;
  on Unix `libc = "0.2.191"` with `std`;
  under `cfg(loom)` `loom = "0.7.2"`;
  dev dependencies on Windows are `cargo-gamma-rt = "=0.9.3"` and
  `windows-sys` with `Win32_System_Pipes`;
  on Linux `tempfile`.
  Feature `loom` selects the Loom integration test target.
- Transitive normal closure on a Windows x64 build,
  read from the published `Cargo.lock` and crates.io dependency metadata:
  `ohno 0.5.3` (`MIT`) depends on `ohno_macros 0.5.3` (`MIT`) and
  `typeid 1.0.3` (`MIT OR Apache-2.0`);
  `ohno_macros` depends on `ohno_macros_impl 0.5.3` (`MIT`);
  `ohno_macros_impl` depends on `proc-macro2 1.0.107`,
  `quote 1.0.47` and `syn 3.0.9`
  (all `MIT OR Apache-2.0`),
  which reach `unicode-ident 1.0.27`
  (`(MIT OR Apache-2.0) AND Unicode-3.0`);
  `windows-sys 0.61.2` (`MIT OR Apache-2.0`) depends on
  `windows-link 0.2.1` (`MIT OR Apache-2.0`);
  `cargo-gamma-unsafe 0.9.3` is `MIT`.
  No normal dependency declares a build script or downloaded binary.
- Same-author packages extending the audit surface:
  `cargo-gamma-unsafe` (same workspace and release unit),
  `cargo-gamma-rt` as a Windows dev dependency,
  and the Microsoft `ohno`,
  `ohno_macros`,
  `ohno_macros_impl` and `typeid` family from `microsoft/oxidizer`.
  These are all readable Rust crates with permissive licences,
  but they enlarge the trusted dependency surface beyond the job object.
- Repository catalogue fit:
  neither `cargo-gamma-process`,
  `cargo-gamma-unsafe`,
  `ohno` nor `windows-sys` appears in `rust-catalog.toml`.
  The catalogue holds `windows = ">=0.101.0"` (`rust-catalog.toml:163`)
  and a legacy `windows = "0.58"` catalogue (`rust-catalog.toml:217`).
  `package/async-prompt/cli/Cargo.lock:650-660` already contains
  `windows-sys` `0.61.2` as a transitive package and `windows-sys` `0.101.0`.
  Adding the candidate would need catalogue entries and dependency policy
  work,
  which is adoption work and not a hard-gate failure.

## Production source: job creation, kill-on-close and assignment

All citations refer to commit `9cbffcfbff9f2283f15830f3694e0536e7fe88a1`,
whose candidate source files equal the published `0.9.3` packages.
The Win32 calls are isolated in `cargo-gamma-unsafe`;
`cargo-gamma-process` carries `#![forbid(unsafe_code)]`
(`crates/cargo-gamma-process/src/lib.rs:6-9`).

Job creation and limit installation:

```rust
// cargo-gamma-unsafe@9cbffcf:src/job.rs:121-124
fn create_job(&self) -> HANDLE {
    // SAFETY: null arguments request an unnamed job with default security.
    unsafe { CreateJobObjectW(core::ptr::null(), core::ptr::null()) }
}
```

```rust
// cargo-gamma-unsafe@9cbffcf:src/job.rs:599-620
// Everything in the job dies when the last handle to it closes, which covers the run
// being killed itself: the handle goes with the process, and the subtree with it.
//
// Native faults must terminate rather than open Windows Error Reporting UI. Mutants are
// expected to reach invalid states, especially in unsafe code; a modal crash dialog would
// hold the child open indefinitely and make the mutation run look like the process that
// crashed. Windows implements this job flag by setting SEM_NOGPFAULTERRORBOX on each member.
limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;

if let Some(limit) = limit {
    // The job-wide limit is the one worth having: a per-process limit would let a test
    // that spawns helpers reach any total it liked, which is the shape of runaway
    // allocation this is here to stop.
    install_memory_limit(&mut limits, limit)?;
}

if !configure_job(job.handle, &mut limits) {
    return None;
}

Some(job)
```

`configure_job` calls `SetInformationJobObject` with
`JobObjectExtendedLimitInformation`
(`crates/cargo-gamma-unsafe/src/job.rs:145-156`).
`Job::create` accepts an optional memory limit,
creates a completion port when one is requested,
and refuses the job if creation or configuration fails
(`crates/cargo-gamma-unsafe/src/job.rs:555-620`).

Assignment and termination:

```rust
// cargo-gamma-unsafe@9cbffcf:src/job.rs:158-162
fn assign_process(&self, job: HANDLE, process: HANDLE) -> bool {
    // SAFETY: the kernel validates both handle values; this call passes no caller-owned
    // buffers or pointers.
    win32_succeeded(unsafe { AssignProcessToJobObject(job, process.cast::<c_void>()) })
}
```

```rust
// cargo-gamma-unsafe@9cbffcf:src/job.rs:622-631
/// Puts a child in the job, before it has run.
///
/// The child was created suspended by [`start_suspended`], so this happens between its
/// creation and its first instruction: nothing it or anything it spawns allocates can have
/// happened outside the job, and the ceiling the job carries is therefore in force for the
/// whole of its life rather than for all of it but the beginning.
#[must_use]
pub fn assign(&self, child: &Child) -> bool {
    NATIVE_CALLS.assign_process(self.handle, child.as_raw_handle())
}
```

```rust
// cargo-gamma-unsafe@9cbffcf:src/job.rs:185-194
fn terminate_job(&self, job: HANDLE) -> bool {
    // SAFETY: `job` is a live job handle and the exit code is an arbitrary payload.
    win32_succeeded(unsafe { TerminateJobObject(job, u32::from(true)) })
}

fn close_job(&self, job: HANDLE) {
    // SAFETY: the job owner relinquishes this live handle exactly once and never uses it again.
    let _closed = unsafe { CloseHandle(job) };
}
```

`Job::terminate` calls `terminate_job`
(`crates/cargo-gamma-unsafe/src/job.rs:668-670`),
and `Drop for Job` closes the handle
(`crates/cargo-gamma-unsafe/src/job.rs:706-710`),
which with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` ends associated processes.
No breakaway flag is set anywhere in either crate:
a search of both `src` folders found no `BREAKAWAY` token.

The high-level launch path in `cargo-gamma-process` creates the job before
spawning and marks the command to start suspended:

```rust
// cargo-gamma-process@9cbffcf:src/process_tree.rs:785-820
#[cfg(windows)]
{
    // A job is the whole of Windows containment, so a launch that cannot have one is refused
    // rather than run with its descendants unreachable. Nesting has been permitted since
    // Windows 8, so this is a genuine host failure rather than the ordinary case of a run
    // started inside somebody else's job.
    #[cfg(any(test, feature = "fault-injection"))]
    let job = if faults::fired(faults::Fault::JobCreate) {
        None
    } else {
        Job::create(request.limit)
    };
    #[cfg(not(any(test, feature = "fault-injection")))]
    let job = Job::create(request.limit);
    let Some(job) = job else {
        return Err(PlatformError::new_static(
            Situation::Refused,
            "a Windows job object could not be created, so this test binary's descendants could not be contained",
        ));
    };

    // The child starts suspended so that it is inside the job before it executes an
    // instruction. Assigning an already-running process would leave it a window in which it is
    // bounded by nothing, and a test that allocates immediately — the one shape a ceiling
    // exists for — would spend that window doing exactly that.
    // #[gamma::skip(stmt.delete_call, reason = "without suspended creation the child can allocate or spawn descendants before the job and its limits are assigned")]
    job::start_suspended(&mut command);

    Ok(PreparedCommand {
        command,
        guard: SpawnGuard {
            // #[gamma::skip(option.some_to_none, reason = "dropping the only Windows job handle leaves a suspended child that cannot be resumed or cleaned up")]
            job: Some(job),
            metered: request.wanted(),
        },
    })
}
```

`start_suspended` adds `CREATE_SUSPENDED` through `CommandExt::creation_flags`
(`crates/cargo-gamma-unsafe/src/job.rs:395-399`).
On adoption,
the spawned child is assigned to the job and then released
through a thread snapshot and `ResumeThread`
(`crates/cargo-gamma-process/src/process_tree.rs:50-73,1057-1071`;
`crates/cargo-gamma-unsafe/src/job.rs:409-507`).
If assignment fails,
adoption terminates the job and abandons the child
(`crates/cargo-gamma-process/src/process_tree.rs:1059-1063,1872-1898`).
Observation after the leader exits sweeps the job by calling `Job::terminate`
(`crates/cargo-gamma-process/src/process_tree.rs:1454-1465,1644-1654`),
and `Drop for ProcessTree` kills the child through that same sweep,
closes the job handle and reaps the leader
(`crates/cargo-gamma-process/src/process_tree.rs:2129-2147`).

Job creation installs two flags without a memory limit:
`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and
`JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`
(`crates/cargo-gamma-unsafe/src/job.rs:606`).
The second sets Windows Error Reporting mode on job members,
as the source comment states,
and is not part of the accepted prompt requirement.
The job handle is owned by the `Job` value inside `PreparedCommand` and then
`ProcessTree`;
no public getter exposes the job handle or lets another component hold it.

## Whether it can contain the caller itself or only children it starts

It can contain only children it starts through its own launch path;
it cannot contain its caller or adopt an already-running process.

- `Job::assign` takes `&std::process::Child`,
  not a raw handle or the current
  process (`crates/cargo-gamma-unsafe/src/job.rs:629-631`).
- `in_any_job` is a query and also takes `&Child`
  (`crates/cargo-gamma-unsafe/src/job.rs:773-786`).
- `Job`'s `handle` field is private
  (`crates/cargo-gamma-unsafe/src/job.rs:516-531`).
  The public job API in `job.rs` is `suppress_error_dialogs`,
  `start_suspended`,
  `release`,
  `Job::create`,
  `Job::assign`,
  `Job::usage`,
  `Job::terminate` and `in_any_job`;
  no function accepts a process handle or a current-process handle.
  A search of `src` found `GetCurrentProcess` only inside the `#[cfg(test)]`
  module (`crates/cargo-gamma-unsafe/src/job.rs:814,1637`)
  and no `OpenProcess`.
- At the `cargo-gamma-process` layer,
  `prepare` takes a `Command` by value and returns `PreparedCommand`
  (`crates/cargo-gamma-process/src/process_tree.rs:712`);
  `PreparedCommand::spawn` is the only producer of `SpawnedCommand`
  (`process_tree.rs:333`);
  `ProcessTree::adopt` is the only consumer of `SpawnedCommand`
  (`process_tree.rs:964`);
  `ProcessTree`'s fields are private.
  A caller cannot hand an existing process,
  a process id or itself to this API.
- `cargo-gamma-process` does not re-export `cargo_gamma_unsafe::job` or `Job`;
  its `lib.rs:85-92` exports `MemoryRequest`,
  `MemoryUsage`,
  `OutputError`,
  `PreparedCommand`,
  `ProcessTree`,
  `SpawnFailure`,
  `SpawnedCommand`,
  `capacity`,
  `containment`,
  `output`,
  `output_bounded` and `prepare`.
  The job module is reachable only by depending on `cargo-gamma-unsafe`
  directly.

Consequence for the accepted worker:
the worker is started directly by the PowerShell hook and its descendants
must share one job object with it under H2.
Used directly by that worker,
this crate creates one job per child spawned through `prepare`,
so the worker stays outside every job and each child gets a separate job.
The only way to put the worker and its descendants in one job is to make the
process the hook starts a supervisor or launcher that calls `prepare` on a
`Command` for the worker,
spawns it,
and holds the resulting `ProcessTree`.
That adds a supervisor or re-exec process in front of the worker.
This is a design change to record for the owner under H5,
not a liberty to add silently;
it matches the open supervisor preference the vet report records for
`process-wrap`,
`command-group` and `processkit`.

## What a program can depend on and what it adds beyond the job object

- Library dependency:
  `cargo-gamma-process` is a publishable Rust library crate
  (`has_lib: true`,
  `autolib = false`,
  `[lib] name = "cargo_gamma_process"
  path = "src/lib.rs"` in the published manifest),
  and `cargo-gamma-unsafe` is the same kind of library crate.
  A Rust program can technically add either as a dependency,
  and `cargo-gamma-process` depends on `cargo-gamma-unsafe` by exact version.
- Stability warning:
  both crates mark their rustdoc `#![doc(hidden)]`
  (`crates/cargo-gamma-process/src/lib.rs:5`,
  `crates/cargo-gamma-unsafe/src/lib.rs:4`).
  The `cargo-gamma-process` README says
  "This crate is an internal implementation detail of cargo-gamma...
  Do not depend on it directly.
  Its API may change incompatibly without
  notice;
  it is published only so that cargo-gamma can be installed through
  crates.io."
  (`crates/cargo-gamma-process/README.md:16-21`).
  Its design guide repeats the no-stability promise
  (`crates/cargo-gamma-process/docs/DESIGN.md:160-164`).
  The `cargo-gamma-unsafe` README says it is an implementation detail and
  "you should never need to depend on it directly"
  (`crates/cargo-gamma-unsafe/README.md:16-19`).
  The manifest descriptions call them internal crates of `cargo-gamma`
  (`crates/cargo-gamma-process/Cargo.toml:6`,
  `crates/cargo-gamma-unsafe/Cargo.toml:6`).
  This is an explicit API-stability risk for repository adoption,
  not a hard-gate failure on inspectability.
- What it adds beyond a bare job object:
  a state-machine lifecycle that owns the spawned child
  (`PreparedCommand`,
  `SpawnedCommand`,
  `ProcessTree`),
  a suspended-start and thread-enumeration resume path,
  job memory limits through a completion port and `MemoryRequest`/`MemoryUsage`,
  bounded stdout/stderr capture with drain threads,
  Unix process-group and cgroup containment and signal handling,
  macOS sampled footprint accounting,
  an error vocabulary from `ohno` and `PlatformError`/`Situation`,
  and a test-only `fault-injection` feature.
- No async runtime:
  normal dependencies contain no Tokio,
  no `futures` and no async executor;
  output capture uses `std` threads
  (`crates/cargo-gamma-process/src/process_tree.rs:9-15,1121`).
  The crate is synchronous and blocking.
- No sandbox:
  Windows containment is a job object with kill-on-close,
  optional memory ceiling and the unhandled-exception dialog flag;
  there is no filesystem,
  network,
  token,
  AppContainer or credential isolation.
  The design guide says Linux cgroups cover accidental escape but are not a
  hostile same-credential sandbox
  (`crates/cargo-gamma-process/docs/DESIGN.md:89-92`,
  `crates/cargo-gamma-process/src/lib.rs:47-48`).
- Extra process:
  as recorded in section
  `Whether it can contain the caller itself or only children it starts`,
  integrating it with the accepted worker requires a supervisor or launcher
  process that spawns the worker under the job.
  The crate itself is a library and launches no separate supervisor on its own.
- Source shape and quality:
  `crates/cargo-gamma-process/src` has eight Rust files;
  `process_tree.rs` is 5,233 lines and `lib.rs` is 123 lines.
  `crates/cargo-gamma-unsafe/src` includes `job.rs` at 2,039 lines,
  `cgroup.rs` at 2,837 lines and `interrupt.rs` at 1,876 lines.
  The process crate forbids unsafe code
  (`crates/cargo-gamma-process/src/lib.rs:6-9`),
  the unsafe crate confines raw Win32 calls behind traits with scripted test
  backends and comments,
  and the workspace enables clippy pedantic,
  correctness,
  suspicious,
  complexity,
  perf and style lints with warnings denied in CI.
  The job API is small and readable;
  the surrounding process-tree lifecycle and platform surface are large
  relative to a job-object wrapper.

## Tests and CI

- Job-object unit tests in `cargo-gamma-unsafe`:
  `crates/cargo-gamma-unsafe/src/job.rs:805-2039` holds Windows tests that call
  the real Win32 path where possible:
  flag installation and querying (`a_job_suppresses_unhandled_exception_dialogs`),
  suspended start and resume,
  peak accounting,
  memory-limit event handling,
  terminating a child through the job
  (`terminating_a_job_kills_the_child_in_it`),
  `in_any_job` membership,
  creation,
  configuration and assignment refusals with scripted or injected failures,
  handle-count leak checks,
  and an isolated error-mode child.
  The scripted creation test asserts that configuration receives
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and
  `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`
  (`crates/cargo-gamma-unsafe/src/job.rs:915-925`).
- Native smoke tests:
  the integration test that drops a live job handle and expects the child to
  die is marked
  `#[ignore = "manual native job smoke uses a wall-clock watchdog"]`
  (`crates/cargo-gamma-unsafe/tests/job.rs:55-88`),
  and the actual job-memory-limit violation test is also ignored
  (`crates/cargo-gamma-unsafe/src/job.rs:1551-1580`).
  The crate's implementation guide says the native job-close and memory
  regressions are opt-in diagnostics rather than required CI gates
  (`crates/cargo-gamma-unsafe/docs/IMPLEMENTATION.md:84-88`).
  Kill-on-close is therefore covered in ordinary CI by scripted flag
  assertions and flag querying,
  not by a native child-death test.
- Process-tree tests in `cargo-gamma-process`:
  `crates/cargo-gamma-process/src/process_tree.rs` contains Windows-specific
  tests that place a contained child inside a job
  (`a_contained_child_is_placed_inside_a_job`,
  lines 3512-3526),
  exercise jobless fallback cleanup paths,
  and check job creation,
  assignment and resume failure messages
  (lines 4396-4500).
  `crates/cargo-gamma-process/tests/capture.rs:13-24` terminates a native tree
  and checks the leader is reaped.
  One output-reader property test uses `bolero::check!`
  (`process_tree.rs:2471-2476`).
  `crates/cargo-gamma-process/tests/fault_injection.rs` checks the fault
  vocabulary,
  including Windows job faults.
  No test assigns the caller,
  runs a PowerShell host,
  exercises pipe-close prompt end,
  or checks a grandchild under kill-on-close.
- CI workflows:
  `.github/workflows/anvil-pr-impl.yml` runs the test,
  coverage,
  MSRV,
  Miri and mutation groups across
  `linux`,
  `windows` (`windows-latest` by default),
  `linux-arm` and `windows-arm` (`windows-11-arm` by default)
  (matrix lines 127,
  190,
  264,
  338 and 389).
  `pr-test` runs the coverage gate on all four legs
  (lines 186-231;
  `.anvil/checks.just:129-130` runs
  `cargo-coverage-gate` for `all-features` and `no-default-features`);
  `pr-msrv` runs tests with the workspace MSRV
  (`.anvil/checks.just:153-155`);
  `pr-mutants` runs `cargo gamma run` on Windows x64 with
  `--min-score 100 --max-flaky 0`
  (`.anvil/checks.just:158-170`,
  workflow lines 323-366);
  `pr-miri` runs when changed Rust files contain `unsafe`
  (workflow lines 376-409);
  `pr-fuzzing` runs Bolero on Linux legs only
  (workflow lines 291-320);
  the scheduled workflow runs the exhaustive mutation group
  (`.github/workflows/anvil-scheduled-impl.yml:162`).
  The workspace also runs formatting,
  clippy,
  cargo-deny,
  unused dependencies,
  docs,
  license headers and spelling checks in `pr-fast`
  (`.anvil/groups.just:24-38`).
- Fuzzing and mutation evidence:
  Bolero is a dev dependency used for the output-capture partition property;
  there is no fuzz target for job creation,
  assignment or kill.
  The repository runs its own mutation tool `cargo-gamma` against changed code
  on Windows x64,
  and `gamma-hints.yaml` records many skips with reasons for native-boundary
  and timeout paths,
  including job-object paths
  (`gamma-hints.yaml:236731`).
  The implementation guide says Windows preparation and observation are not
  removed by Unix block exclusions
  (`crates/cargo-gamma-process/docs/IMPLEMENTATION.md:50-51`).

## Maintenance sample

- Repository state at access:
  `microsoft/ox-tools` was created 2026-03-10T18:22:33Z and pushed last at
  2026-12-20T09:01:13Z;
  it is public,
  not archived and has a `MIT` licence.
  GitHub issue search reports 46 issues in total for the repository,
  all within the last twelve months;
  because that exceeds twenty,
  the sample below is the most recently updated issues returned by GitHub
  search sorted by update date,
  without cherry-picking.
- Releases and changelog:
  crate releases for `cargo-gamma-process` are `0.9.3` on 2026-12-18,
  `0.9.2` on 2026-12-14,
  `0.9.1` on 2026-12-11,
  `0.9.0` on 2026-12-04 and `0.8.0` on 2026-11-25.
  Latest crates.io publish is 2026-12-18T10:30:04Z,
  after the `0.9.3` release commit.
  The crate `CHANGELOG.md` ends at `0.9.1` and does not list `0.9.2` or
  `0.9.3`;
  the GitHub release body for `0.9.3` records the release commit.
  Recent commits touching the candidate crates are `4de363c` (release),
  `23052d2` (gate fix),
  `43d6475` (test isolation),
  `a171adf` (release and changelog),
  `0bdb342` (test harness refactor),
  `89b84f0` (coverage tests),
  `297afee` (runtime analysis and Loom),
  and earlier fixes back to November,
  showing maintenance reaches the candidate crates and releases.
- Most recently updated issues at access:
  - `#525` (opened 2026-12-20T20:18Z,
    open,
    non-member reporter,
    one reporter comment,
    no maintainer comment yet):
    `cargo-gamma` unused `gamma_rt` dependency build failure.
  - `#523` (opened 2026-12-19,
    open,
    contributor `Vaiz` cross-referenced,
    no comments):
    publish pipeline test issue.
  - `#518` (opened 2026-12-18,
    open,
    contributor `Vaiz` cross-referenced and referenced a commit,
    no comments):
    `cargo-gamma` `0.9.3` mutating external test modules,
    with fix PR `#519` open.
  - `#514` (opened 2026-12-18,
    closed 2026-12-18 by contributor `Vaiz`,
    no comments):
    skipped mutant identification report.
  - `#368` (opened 2026-11-18,
    open,
    automated `github-actions[bot]` scheduled failure issue,
    32 bot comments up to 2026-12-18,
    no maintainer comment):
    long-running bot tracking issue.
  - `#513` (opened 2026-12-18,
    open,
    external reporter cross-referenced PR `#520`,
    no comments):
    multi-line error display bug.
  - `#509` (opened 2026-12-17,
    closed 2026-12-17 by member `geeknoid`,
    assigned by member `sandersaares`,
    two member comments):
    review findings follow-up.
  - `#499` (opened 2026-12-15,
    closed 2026-12-17 by member `geeknoid`,
    no comments,
    referenced by member commits):
    PR feedback follow-up.
  - `#504` (opened 2026-12-16,
    closed 2026-12-17 by contributor `Vaiz`,
    no comments,
    referenced by a contributor commit):
    nextest profile bug.
  - `#481` (opened 2026-12-12,
    open,
    two reporter comments,
    cross-referenced to PR `#495`):
    timed-out mutant test processes remaining after a run.
    PR `#495` is open and approved by member `geeknoid` on
    2026-12-16.
  Maintainer comments in this issue sample were on `#509`;
  maintainer actions were the assignment and closure on `#509`,
  the closure on `#499`,
  and closures by contributor `Vaiz` on `#514` and `#504`.
  Fresh issues `#525`,
  `#523`,
  `#518` and `#513` had no maintainer reply at query time;
  the oldest bot issue `#368` has repeated bot comments and no maintainer
  comment.
- Most recently updated pull requests at access:
  - `#500` (open,
    member `sandersaares`,
    Copilot review comment,
    Codecov comment);
  - `#524` (open,
    contributor `Vaiz`,
    Copilot review absent from returned reviews,
    Codecov comment);
  - `#521` (open,
    contributor `Vaiz`,
    Copilot review comment);
  - `#482` (open,
    external contributor `dimitrios-apostolakis`,
    member `geeknoid` review comment,
    Copilot reviews,
    author follow-up comments,
    waiting on workflow approval);
  - `#522` (open,
    contributor `Vaiz`,
    Copilot review comment);
  - `#519` (open,
    contributor `Vaiz`,
    Copilot reviews,
    no human review returned);
  - `#495` (open,
    contributor `st-dev-gh`,
    approved by member `geeknoid` on 2026-12-16,
    external reproducer comment,
    member `sandersaares` comment);
  - `#520` (open,
    external contributor `stevenk05`,
    Copilot reviews,
    no human review returned);
  - `#517` (merged by contributor `Vaiz` on 2026-12-18,
    about four hours after opening,
    Copilot reviews);
  - `#461` (open,
    contributor `wukchung`,
    Copilot and advanced-security review entries,
    author responses).
  Recent merged pull requests show same-day to few-day merge latency:
  `#517` about four hours,
  `#515` about six hours,
  `#516` about one hour,
  `#511` about sixteen hours,
  `#512` about eleven hours,
  `#510` about six hours,
  `#507` about eight hours,
  `#508` about two hours,
  `#496` about two days,
  `#505` about ten hours,
  `#476` about six days,
  `#497` about one day and
  `#487` about two days.
  Copilot review comments are frequent;
  human maintainer review is present on some PRs
  (`#482`,
    `#495`,
    `#461`,
    `#500`) and absent on others in this sample
  (`#524`,
    `#519`,
    `#520`).
- Maintainer concentration:
  the most recent 100 commits returned by the commits API have author names
  `martin-kolinek` (29),
  `st-dev-gh` (17),
  `Evgenii` (15),
  `Martin Taillefer` (14),
  `dependabot[bot]` (11),
  `Sander Saares` (10),
  `Pato Sandaña` (2) and
  `martinhavelka` (2).
  Repository contributors are led by `martin-kolinek` (94 contributions),
  `Vaiz` (65),
  `geeknoid` (41),
  `dependabot[bot]` (39),
  `st-dev-gh` (32),
  `wukchung` (16),
  `psandana` (15),
  `sandersaares` (14),
  `sgalkin` (14) and
  `chinayangxiaowei` (8).
  The work is spread across several maintainers and accounts rather than one
  individual,
  with bot accounts making a visible share of commits and reviews.
- Security reports and abandonment:
  the repository returns no published GitHub security advisories;
  `SECURITY.md` directs reports to Microsoft MSRC.
  Issue search for security terms returned closed dependency,
  CI and policy items,
  including temporary advisory exceptions in `deny.toml` for other crates.
  Issue and pull-request search for abandon,
  unmaintained or deprecated terms returned closed dependency or platform
  cleanup items and no abandonment notice for the candidate crates.
  The crate `README.md` and `DESIGN.md` carry an internal-API warning,
  not an abandonment notice.
- Maintenance reading:
  active releases,
  responsive maintainers with some fresh unanswered reports,
  a busy tracker with bot noise in `#368`,
  and settled merges reaching releases.
  The internal-only API warning and missing changelog entries for the latest
  releases are maintenance and adoption concerns,
  not screening hard-gate
  failures.
  A sparse or busy tracker alone is not used as a maintenance verdict.

## Hard-gate outcome and reason

- Outcome:
  **hard-gate confirmed at targeted source evidence and becomes a finalist**
  for the later Windows guest validation task,
  with the supervisor or launcher process design change recorded as an open
  owner preference under H5.
  It is not validated by runtime evidence,
  not scored and not recommended.
- Reason:
  every screening hard gate passes on targeted evidence.
  Category fit passes:
  it is an inspectable Rust library crate with a Windows job-object path,
  `has_lib: true` and a library target a Rust program can depend on.
  Licence passes:
  MIT is compatible with `LGPL-3.0-or-later`,
  and the dependency closure is permissive under the repository licence policy.
  Provenance passes:
  the annotated release tag points at commit `4de363c`,
  the published `.cargo_vcs_info.json` names the same commit,
  the package SHA-256 values equal crates.io checksums,
  and the published `.rs` files equal the inspected clone source.
  Inspection passes:
  the source is readable and the Win32 calls are confined to
  `cargo-gamma-unsafe` behind documented interfaces;
  no prebuilt native or generated artifact ships,
  and the build script is included source.
  Required platform passes:
  Windows x86-64 is targeted through `windows-sys` job-object bindings,
  and CI runs on `windows-latest` and `windows-11-arm`,
  including the coverage test matrix.
  A reproducible validation path exists through the published packages,
  the pinned tag and the upstream test suite.
  H1,
  H2,
  H3 and H4 are supported by source in a supervisor arrangement:
  the job is created before spawn with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  the child is created suspended and assigned before its first instruction,
  descendants inherit the job by default,
  termination and drop sweep through `TerminateJobObject` or handle close,
  and no shell process number or shell job control is involved.
  H5 is the open design point:
  because the crate can contain only children it starts,
  the accepted worker running without a supervisor cannot put itself in the job.
  A supervisor or launcher process in front of the worker is required to place
  the worker and all descendants in one job,
  and that extra process is recorded for the owner as a design change.
- Counterevidence and limits to carry into validation and scoring:
  - upstream marks both crates as internal implementation details,
    hides rustdoc,
    warns against direct dependency and promises no stable API;
  - using it changes the process shape by adding a supervisor or launcher
    process in front of the worker,
    and the crate's error messages name a "test binary";
  - the create-to-assignment window leaves a suspended orphan outside any job
    if the supervisor is killed between `spawn` and `adopt`,
    though that orphan never runs;
  - only one job is created per prepared `Command`;
    using the crate directly in the worker for individual children would leave
    the worker outside and make separate jobs,
    which fails H2 without the supervisor arrangement;
  - the native job-close and memory-limit violation tests are ignored in
    ordinary CI,
    so prompt-end and host-kill behaviour need the Windows guest task;
  - the crate adds a dependency on the Microsoft `ohno` macro family,
    `windows-sys 0.61.2` and a Windows entry not yet in `rust-catalog.toml`;
  - the source surface is large for a job-object wrapper,
    including Unix cgroups,
    interrupts,
    macOS sampling,
    output capture and memory accounting;
  - no candidate code ran in this task,
    and the Windows job lifetime claims remain source-level until the guest
    validation task.
- Validation items for the Windows x64 guest task:
  build a supervisor or launcher arrangement that prepares and spawns the
  worker under one kill-on-close job;
  verify the worker and descendants,
  including `git` and a grandchild,
  end on prompt end through the pipe close path,
  on PowerShell host exit and on PowerShell host kill;
  verify the supervisor kill window before assignment leaves no running
  process;
  verify normal worker exit sweeps descendants and closes the job;
  verify nested job behaviour inside the PowerShell host job and failure
  propagation when job creation or assignment is refused;
  exercise the upstream test suite and CI-equivalent checks on Windows x86-64.

## Evidence records and commands

- Clone:
  working folder `~/Monochromatic`,
  command
  `gh repo clone microsoft/ox-tools <run scratch>/ox-tools -- --depth 1`,
  exit status 0,
  result HEAD `9cbffcfbff9f2283f15830f3694e0536e7fe88a1`.
  The clone is shallow and ephemeral under the run scratch folder;
  the upstream URL and commit identify every citation,
  and no scratch path is cited as evidence.
- Published package checks:
  working folder is the run scratch folder;
  `curl -sS -L -A 'monochromatic-vet' -o cargo-gamma-process-0.9.3.crate
  https://static.crates.io/crates/cargo-gamma-process/cargo-gamma-process-0.9.3.crate`
  and the same for `cargo-gamma-unsafe-0.9.3.crate`,
  then `sha256sum`,
  then `tar -xzf` into separate folders,
  then `diff -r --brief` against the clone crate folders.
  All exit statuses 0;
  resulting `.crate` hashes match the crates.io checksums recorded in section
  `Candidate identity, provenance and access`.
- Metadata reads:
  `gh api` repository,
  releases,
  tag ref,
  tag object,
  commit,
  compare,
  path-filtered commits,
  issue search,
  issue comments,
  issue timeline,
  pull requests,
  pull request reviews,
  pull request comments,
  contributors,
  and security advisories endpoints;
  `curl -sS -A 'monochromatic-vet'` against the crates.io crate,
  version and dependency endpoints for
  `cargo-gamma-process`,
  `cargo-gamma-unsafe`,
  `ohno`,
  `ohno_macros`,
  `ohno_macros_impl`,
  `typeid`,
  `windows-sys`,
  `windows-link`,
  `proc-macro2`,
  `quote`,
  `syn`,
  `unicode-ident` and `libc`.
  All reads used for evidence exited 0;
  the collaborators endpoint returned 403 and was not used;
  security advisories returned an empty list.
  No API write and no GitHub post ran.
- Environment:
  Linux x86_64 host,
  no container or VM started,
  no candidate code built,
  tested,
  benchmarked,
  imported or executed,
  no third-party script run,
  no credential or repository mounted into a candidate.
  Elapsed times were not measured because every operation was a read-only
  call or file read.
- Access date for all URLs and API reads:
  2026-12-20.
- Primary URLs and sections:
  <https://github.com/microsoft/ox-tools/tree/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/crates/cargo-gamma-unsafe/src/job.rs>,
  <https://github.com/microsoft/ox-tools/tree/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/crates/cargo-gamma-unsafe/tests/job.rs>,
  <https://github.com/microsoft/ox-tools/tree/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/crates/cargo-gamma-process/src/process_tree.rs>,
  <https://github.com/microsoft/ox-tools/tree/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/crates/cargo-gamma-process/src/lib.rs>,
  <https://github.com/microsoft/ox-tools/tree/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/crates/cargo-gamma-process/tests/support/output-helper.rs>,
  <https://github.com/microsoft/ox-tools/blob/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/.github/workflows/anvil-pr-impl.yml>,
  <https://github.com/microsoft/ox-tools/blob/9cbffcfbff9f2283f15830f3694e0536e7fe88a1/.anvil/checks.just>,
  <https://github.com/microsoft/ox-tools/releases/tag/cargo-gamma-process-v0.9.3>,
  and <https://crates.io/crates/cargo-gamma-process/0.9.3>.

## Evidence limits and what was not done

- No candidate code was executed by this report:
  no `cargo check`,
  build,
  test,
  benchmark,
  binary,
  build script or Windows guest ran.
  All behaviour claims rest on the cited producer source,
  crate manifests,
  crates.io metadata and GitHub API records.
  No stand-in fixture or synthetic program was used.
- No Windows host or guest was started;
  job close,
  kill-on-close,
  assignment,
  resume and host-kill lifetime behaviour is not measured here.
- The clone was shallow and the history sample came from GitHub API
  commit,
  issue and pull request endpoints;
  branches and worktrees outside the default branch were not inspected.
- Transitive licence strings were read from crates.io metadata and the
  published `Cargo.lock`,
  not from packaged licence files.
- Maintainer identity was inferred from GitHub author associations,
  commit author names and contributor counts;
  collaborator membership was not available to this token.
- The build script was read,
  not executed;
  its build-time path and test-invocation branch are source claims.
- No second reviewer or independent check read this file;
  it is unapproved and non-final,
  and later finalist validation must write its own execution manifest before
  running candidate code.

[vet-report]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
