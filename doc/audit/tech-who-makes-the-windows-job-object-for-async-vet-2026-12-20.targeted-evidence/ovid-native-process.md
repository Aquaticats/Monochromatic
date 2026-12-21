# Targeted evidence: ovid-native-process

Status:
agent-drafted 2026-12-20T21:10:56-05:00;
incomplete,
not reviewed by anyone else,
not approved by the owner,
and not final.
It records targeted source evidence for one candidate named under `Serious alternatives after category screening` in
`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
It does not score,
rank or recommend,
and it changes nothing in the vet report.
Everything below was read or queried;
nothing from the candidate was built,
installed,
tested,
scripted or run,
and no Windows guest was started,
so no record here is a measured runtime result.
Only the project declares work complete (rule `SGO`).

## Candidate, revision and provenance

- Candidate:
  `ovid-native-process` `0.3.0`,
  repository `https://github.com/EzyGang/ovid-native`,
  published at `https://crates.io/crates/ovid-native-process/0.3.0`.
- Discovery source in the vet report:
  crates.io keyword query `job-object`.
- Base category:
  inspectable open-source local technology,
  a Rust Cargo library crate with native Win32 FFI.
- Overlays:
  high-trust execution in the shell hook and prompt worker;
  native boundary through `windows-sys` and a raw-dylib `ntdll.dll` import;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Published release:
  crates.io `0.3.0` published 2026-12-17T20:15:52Z by `Galtozzy`
  (Igor Potapkin),
  checksum `4340241212771d26061ca7add6828cb5ba392290c86c4d3851b09120df2a461a`,
  crate size 14,563 bytes,
  `license` `MIT`,
  `has_lib` true,
  edition `2024`,
  `rust_version` `1.97`,
  `linecounts` 1,022 Rust code lines and 56 comment lines across 12 files.
- Repository release:
  `v0.3.0` published 2026-12-17T20:13:53Z,
  tag `v0.3.0` at commit `e8067c588d782e5f1cf4cbfe40c43f0248db9e67`,
  commit date 2026-12-17T01:36:00+01:00,
  subject `🔖 release: ovid-native 0.3.0 and the ovid-native crates 0.3.0`.
- Clone and tag check:
  `gh repo clone EzyGang/ovid-native <run scratch>/ovid-native -- --depth 1` exited 0 and gave `main` at commit
  `381c85d48a2aa73b2bf1fb400d0470a85255bbb9`,
  commit date 2026-12-20T21:38:00+01:00,
  subject `Merge pull request #64 from EzyGang/feat/native-32-edit-sections`.
  `git fetch --depth 1 origin tag v0.3.0` exited 0.
  `git diff v0.3.0..HEAD -- crates/ovid-native-process Cargo.toml .github`
  showed only `crates/ovid-native-process/src/unix.rs` changed,
  so every cited Windows file,
  `lib.rs`,
  the crate manifest and the CI workflow are identical between tag `v0.3.0` and the clone.
  The clone path is under the run scratch and expires;
  the upstream URL,
  tag and commit identify every citation.
- Repository metadata at access date 2026-12-20:
  MIT in `license.spdx_id`,
  created 2026-08-11T13:53:03Z,
  `pushed_at` 2026-12-20T20:38:02Z,
  default branch `main`,
  not archived,
  not disabled,
  0 stars,
  0 forks,
  0 open issues.
- Provenance:
  source is pure Rust in the public repository at tag `v0.3.0`,
  matching crates.io `0.3.0` checksum;
  the tracked tree contains no `build.rs`,
  no lifecycle script,
  no generated binding,
  no native or Wasm binary artifact and no downloaded artifact;
  release workflow `.github/workflows/release-crates.yml`
  publishes the crate with `cargo publish --locked` on `ovid-crates-v*` tags
  after checking the tag equals every workspace package version.
  `SECURITY.md` directs reports to GitHub private vulnerability reporting.
- Key source file SHA-256 values at the cloned revision,
  which equals tag `v0.3.0` for these files:
  - `crates/ovid-native-process/Cargo.toml`:
    `94769cf0c0a40924b375b129041820857098cc9624ca2758f6fdbc0e5dcb1bba`.
  - `crates/ovid-native-process/src/lib.rs`:
    `475b8c935e2c5221fd30e86411c709900d3321ca63a990dd56ab917099786467`.
  - `crates/ovid-native-process/src/windows.rs`:
    `e89685581758b9c53a5b25c2a81a41e4cf42d12f30505f6fce7c342cc722bc6d`.
  - `crates/ovid-native-process/src/windows_process.rs`:
    `7f79a5c995eb2e05c46c035b14d9d9c4a66eab35870b0c02a7ebe9f243c34c3e`.
  - `crates/ovid-native-process/src/windows_terminal.rs`:
    `7c0e9230162a78413c7c9ec8e194552e4a7c015b857c50ce3d108d85bf721f1b`.
  - `crates/ovid-native-process/src/windows_orphans.rs`:
    `c1c820b200d3133750459257f1696d147a82a0b7fb26f4177d7ffa271af3fef5`.
  - `crates/ovid-native-process/src/tests/mod.rs`:
    `c1d6be09be1c3677ae4474d9e4936dbe864ab3842dd94bbd1a20f0289f1aa217`.
  - `crates/ovid-native-process/src/tests/unix.rs`:
    `f3d662bf3a4504ac05734c4aaed6e6bda5b6392b91153de098d3b1383736d3d7`.
  - `Cargo.toml`:
    `5fd0841328b11ef9ced941534d9fcdc6aa3b4e689d6cb908e97673e83c594e7c`.
  - `LICENSE`:
    `6cc5c295f063e3d60ae00d5538a625855f377b2f543438bf563a497ebe9e4148`.
  - `.github/workflows/ci.yml`:
    `d30392661cabf471eeeda0459eae7a4a480eba10029740d2269a28d9461cb3cb`.

## License and dependency surface

- License:
  `MIT`,
  `LICENSE:1-3` says `MIT License` and `Copyright (c) 2026 Galtozzy`;
  workspace `Cargo.toml:8` sets `license = "MIT"`,
  inherited by the crate at `Cargo.toml:7`.
  It is permissive and compatible with the repository's `LGPL-3.0-or-later`.
- Crate manifest at `crates/ovid-native-process/Cargo.toml:13-26`:
  no features,
  no optional dependencies,
  no build dependency.
  Published crates.io dependencies for `0.3.0`:
  - `tokio =1.54.2`,
    normal,
    not optional,
    all targets,
    features `["process"]`;
  - `libc =0.2.191`,
    normal,
    not optional,
    target `cfg(unix)`;
  - `windows-sys =0.101.0`,
    normal,
    not optional,
    target `cfg(windows)`,
    features `Win32_Foundation`,
    `Win32_Security`,
    `Win32_System_Console`,
    `Win32_System_JobObjects` and `Win32_System_Threading`.
- Dependency fit with this repository:
  `tokio` is in `rust-catalog.toml:141` as `>=1.54.2`,
  and `libc` is in `rust-catalog.toml:92` as `>=0.2.191`;
  `windows-sys` has no entry in `rust-catalog.toml`,
  while `windows = ">=0.101.0"` is at `rust-catalog.toml:163`.
  `package/async-prompt/cli/Cargo.toml` currently names no `tokio`,
  no `libc` and no `windows-sys`.
  `package/async-prompt/cli/Cargo.lock:289-290` already holds `libc` `0.2.191`,
  and `package/async-prompt/cli/Cargo.lock:659-660` already holds `windows-sys` `0.101.0`;
  no `tokio` entry is in that lockfile.
- Transitive dependency closure and transitive licenses were not resolved,
  because no dependency resolution or build ran.
- Same-author dependencies:
  none of the direct dependencies is authored by `EzyGang` or `Galtozzy`.

## Production source

### Job creation, kill-on-close and process assignment

- Job creation and limit:
  `crates/ovid-native-process/src/windows.rs:119-144` creates one unnamed job
  with `CreateJobObjectW(ptr::null(), ptr::null())`,
  wraps the handle in `OwnedHandle`,
  sets `limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  and calls `SetInformationJobObject` with `JobObjectExtendedLimitInformation`.
- Process assignment:
  `crates/ovid-native-process/src/windows.rs:26-43` obtains or creates the job through `ensure_job`,
  sets `CREATE_SUSPENDED` on the command,
  spawns the child through `tokio::process::Command`,
  then calls `adopt(job, &child)`.
  `adopt` at `windows.rs:146-162` checks the child handle,
  calls `AssignProcessToJobObject`
  and resumes the suspended child with `NtResumeProcess`
  imported from `ntdll.dll` using `#[link(name = "ntdll.dll", kind = "raw-dylib", modifiers = "+verbatim")]`
  at `windows.rs:114-117`.
  If `adopt` fails,
  `spawn` calls `child.start_kill()` and returns the error (`windows.rs:38-41`).
- Pseudoterminal spawn path:
  `windows.rs:45-51` passes the same job to `windows_terminal::spawn`,
  which calls `windows_process::create_process` (`windows_terminal.rs:27-65`);
  `windows_process.rs:20-44` creates the process suspended with `CREATE_SUSPENDED` at line 64,
  assigns it in `start_in_job` at lines 85-95 with `AssignProcessToJobObject`
  and resumes it with `ResumeThread`,
  and terminates it on assignment failure at lines 38-41.
- Breakaway:
  no breakaway flag is set anywhere in the crate;
  `windows.rs:127-128` assigns only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
  The crate documentation at `lib.rs:50-55` says each descendant stays in the
  scope except a process started by another Windows service such as WMI or the Task Scheduler,
  and that the job does not allow breakaway.
- Scope termination and close:
  `windows.rs:61-70` calls `TerminateJobObject(job.as_raw_handle(), 1)` when `ProcessScope::terminate` is called.
  `Members` holds `job: Option<OwnedHandle>` (`windows.rs:21-24`),
  and `ProcessScope` has no custom `Drop`;
  dropping the last `ProcessScope` drops the `OwnedHandle` and closes the job handle.
  `lib.rs:44-48` documents that the scope closes the job when it drops and the job then stops every process in it.
  `ensure_job` at `windows.rs:53-59` reuses one job per `ProcessScope` for every spawn in that scope.
- `kill_on_drop` meaning:
  the `kill_on_drop` parameter at `lib.rs:79` and `windows.rs:29` is passed to
  `tokio::process::Command::kill_on_drop` at `windows.rs:35`;
  it does not control the job limit.
  The job always has `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` once created.

```rust
// ovid-native@v0.3.0:crates/ovid-native-process/src/windows.rs:26-43
pub(crate) fn spawn(
    members: &mut Members,
    mut command: Command,
    kill_on_drop: bool,
) -> io::Result<(Child, Option<i32>)> {
    let job = ensure_job(members)?;
    // A suspended child cannot start a grandchild before the job contains it.
    command.creation_flags(CREATE_SUSPENDED);
    let mut command = tokio::process::Command::from(command);
    command.kill_on_drop(kill_on_drop);
    let mut child = command.spawn()?;

    if let Err(error) = adopt(job, &child) {
        let _ = child.start_kill();
        return Err(error);
    }
    Ok((child, None))
}
```

```rust
// ovid-native@v0.3.0:crates/ovid-native-process/src/windows.rs:119-144
fn create_job() -> io::Result<OwnedHandle> {
    // SAFETY: Null attributes and a null name create an unnamed job with default security.
    let raw = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreateJobObjectW returned a new handle that nothing else owns.
    let job = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
        .map_err(io::Error::other)?;
    // SAFETY: The pointer and size describe `limits`, which lives for the whole call.
    let applied = unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size,
        )
    };
    if applied == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(job)
}
```

### Whether it can contain the caller or only children it starts

- It contains only children it starts.
  The only public process-entry points are `ProcessScope::spawn(&self, command: Command, kill_on_drop: bool)`
  (`lib.rs:79-81`) and `ProcessScope::spawn_terminal(&self, command: Command, size: TerminalSize)`
  (`lib.rs:90-96`).
  Both take a `Command` and spawn a child.
- The crate has no public or private `assign_current_process`,
  `GetCurrentProcess`,
  or raw-handle adoption API for the calling process.
  A search of `crates/ovid-native-process/src` found `AssignProcessToJobObject` only in `adopt` for a spawned child
  (`windows.rs:151`) and in `start_in_job` for a `CreateProcessW` child
  (`windows_process.rs:87`).
- Consequence for `async-prompt`:
  the worker cannot put itself in a `ProcessScope`.
  Using this crate would require a supervisor or re-exec launcher in front of
  the worker that creates and owns the `ProcessScope`,
  spawns the worker with `ProcessScope::spawn`,
  forwards or reads its output,
  and drops or terminates the scope when the pipe closes.
  The hook would start that supervisor,
  not the worker directly.
  This is the same process-topology requirement recorded in the vet report for `process-wrap`,
  `command-group` and `processkit`,
  and it is an open preference for the owner because the accepted design starts
  the worker directly as a .NET `Process`.

### Behavior when the owning process exits or is killed

- The job handle lives in the process that owns the `ProcessScope`.
  Because the limit includes `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  dropping the scope or abrupt termination of its owning process closes the last
  job handle and ends the job and its processes.
  `README.md:183-190` records that a host that dies without cleanup can leave command processes,
  that on Windows the Job Object stops processes when the host dies,
  and that jobs do not survive a restart of the host process.
- For the accepted design the owner would be the supervisor process,
  not the PowerShell host.
  On prompt end or PowerShell exit or kill,
  the hook's pipe closes and the supervisor must notice,
  call `ProcessScope::terminate` or drop the scope,
  and exit.
  If the supervisor is killed abruptly,
  its scope handle closes and kill-on-close ends the worker and descendants.
- Create-to-assignment window:
  `windows.rs:31-41` creates the job,
  spawns the child suspended and only then assigns it in `adopt`;
  `windows_process.rs:37-42` does the same for terminal children.
  If the supervisor dies after `command.spawn()` returns and before `AssignProcessToJobObject` completes,
  the suspended child is outside the job and is not ended by the job.
  The source at `windows.rs:32` notes the suspended start prevents the child
  from starting a grandchild before assignment,
  but no creation-time `PROC_THREAD_ATTRIBUTE_JOB_LIST` enrollment is used.
  This is the same class of gap as `process-wrap` issue 74.
- The crate has no separate host-alive check or pipe watch;
  prompt-end detection and calling `terminate` or dropping the scope remain the supervisor program's work.

### What it would add beyond the job object

- Supervisor process:
  required because the caller cannot assign itself,
  as recorded in `Whether it can contain the caller or only children it starts`.
  That is an extra process the accepted design does not have,
  and it needs its own standard-output forwarding and pipe-close handling.
- Async runtime:
  the public API returns `tokio::process::Child` and imports `tokio::process::Command`
  (`lib.rs:12`,
  `windows.rs:8,34`);
  the crate depends on `tokio =1.54.2` with the `process` feature.
  `async-prompt` currently has no `tokio` dependency in `package/async-prompt/cli/Cargo.toml`,
  so adopting this crate adds a tokio runtime and its dependency closure.
- Windows binding:
  it adds `windows-sys =0.101.0` with the five features listed above,
  plus the raw-dylib `ntdll.dll` `NtResumeProcess` declaration.
  That `windows-sys` version is already in the `async-prompt` lockfile through other packages,
  but `windows-sys` would become a direct dependency and needs a catalog decision;
  the repository catalog has `windows` and no `windows-sys` entry.
- Unix dependency:
  `libc =0.2.191` on `cfg(unix)`,
  already in the lockfile and catalog.
- Extra API surface:
  the crate also contains pseudoterminal support (`windows_terminal.rs`,
  `windows_process.rs`,
  `terminal.rs`),
  job member sampling and orphan termination (`windows_orphans.rs`,
  `orphans.rs`) and Unix process-group handling.
  The Windows job path is a subset of a 12-file,
  1,307-line source tree at HEAD (`wc -l` over `crates/ovid-native-process/src/*.rs`).
- No sandbox:
  the crate is not a sandbox.
  It creates a job object or Unix process group and stops its processes;
  it applies no filesystem,
  network,
  user or credential restriction.
  `README.md:156` says the command itself is trusted host execution and is not a sandbox.
  A Windows process started by another service such as WMI or the Task Scheduler also leaves the job (`lib.rs:53-55`,
  `README.md:165-166`).

## Source quality

- Layout:
  `crates/ovid-native-process/src` has 12 Rust files and 1,307 lines by `wc -l`.
  Windows job files:
  `windows.rs` 162 lines,
  `windows_process.rs` 176 lines,
  `windows_orphans.rs` 91 lines and `windows_terminal.rs` 108 lines.
- API and error handling:
  public items have rustdoc;
  errors are returned as `io::Result` with `std::io::Error::last_os_error()`
  for Win32 failures,
  and spawn paths terminate the child if assignment or terminal setup fails.
- Lints and unsafe boundary:
  `crates/ovid-native-process/Cargo.toml:28-33` sets `missing_docs = "deny"`,
  `unsafe_op_in_unsafe_fn = "deny"` and clippy `undocumented_unsafe_blocks = "deny"`.
  Raw Win32 calls are explicit `unsafe` blocks with `// SAFETY:` comments,
  and `NtResumeProcess` is a direct `unsafe extern "system"` declaration at `windows.rs:114-117`.
  The workspace root `Cargo.toml:19-20` sets `unsafe_code = "forbid"`,
  but the crate manifest does not inherit workspace lints,
  so that forbid does not govern this crate.
- Generated code and syntax boundaries:
  no generated code,
  parser,
  escaping,
  serialization or network path exists in the crate.
  The boundary is Win32 FFI and process/terminal handles.
- Fuzzing and mutation:
  a search for `fuzz`,
  `mutant`,
  `proptest`,
  `quickcheck` and coverage tools in `.github`,
  `Cargo.toml` and the crate found no fuzz or mutation harness for this crate.

## Tests and CI

- Crate-local tests:
  `crates/ovid-native-process/src/tests/mod.rs` contains only `#[cfg(unix)] mod unix;`,
  and `src/tests/unix.rs` tests Unix process-group and error mapping helpers.
  There is no crate-local Windows job-object unit test.
- Workspace Rust tests:
  `src/command/tests/scope.rs` exercises `ProcessScope` inside the root `ovid-native` crate;
  `scope_terminate_stops_children_and_refuses_later_spawns` and `scope_drop_stops_children` are not Unix-gated,
  and the test at lines 54-57 checks `pgid` is `Some` on Unix and `None` on Windows.
  The process-group test at lines 111-139 is `#[cfg(unix)]`.
- Python integration tests:
  `tests/test_command_scope.py` covers concurrent sessions,
  a host process surviving command completion,
  timeout and cancellation stopping descendants and background jobs,
  and pipeline output;
  it runs against the built extension.
- CI workflow:
  `.github/workflows/ci.yml` has a `tests` job with matrix `ubuntu-latest`,
  `windows-latest` and `macos-latest`.
  It runs `uv run --no-sync task rust-tests`,
  where `pyproject.toml:88` defines `cargo test --workspace --all-targets --all-features`,
  then builds the extension with `maturin develop` and runs `uv run --no-sync task tests`
  (`pytest ./tests -v`).
  The `crates` job runs `cargo publish --dry-run --locked` for the three published crates,
  and `quality` runs Rust formatting,
  clippy and Python checks on `ubuntu-latest`.
- Coverage:
  `pyproject.toml:141-160` enforces 100 percent pytest coverage of the Python
  package `ovid_native` with `_native.pyi` omitted;
  no Rust coverage configuration exists.
- Gaps for this use:
  no test kills the owning process or supervisor and checks the job handle close,
  no test kills the process in the create-to-assignment window,
  and no test drives the PowerShell hook or pipe-close path.
  These remain Windows guest validation items.

## Maintenance sample

- Issue tracker over the last 12 months:
  `gh api "repos/EzyGang/ovid-native/issues?state=all&sort=updated&direction=desc&per_page=100"` returned 65 records,
  and every record has the `pull_request` field;
  there are no issue records,
  open or closed.
  `open_issues_count` is 0.
  There are no unanswered bugs,
  compatibility reports,
  security reports or abandonment comments in the tracker.
  This is zero issue activity,
  low-signal and not proof of health.
- Pull-request sample:
  the same query shape on `/pulls` returned 65 pull requests.
  The ten most recently updated are 64,
  65,
  63,
  62,
  61,
  60,
  59,
  46,
  44 and 48;
  all are authored by `Galtozzy`,
  none has a review from `pulls/<number>/reviews`
  (each returned `[]`),
  and all are closed.
  Pull requests 64,
  65,
  63,
  62,
  61,
  60 and 59 were merged within minutes to about two hours of creation;
  pull requests 46,
  44 and 48 were closed without a merge.
  Across the whole returned list,
  every non-bot pull request is authored by `Galtozzy`
  and every bot pull request by `dependabot[bot]`,
  with several bot pull requests closed without a merge,
  including recent items 12 and 9.
  The sampled merge commits in the commits query name `Igor Potapkin`
  as author.
  No external contributor pull request appears in the sample,
  and no unreviewed external fix appears.
- Releases and publish:
  GitHub releases are `v0.1.0` on 2026-12-03,
  `v0.2.0` on 2026-12-13 and `v0.3.0` on 2026-12-17;
  crates.io `ovid-native-process` publishes are `0.1.0` on 2026-12-01,
  `0.2.0` on 2026-12-13 and `0.3.0` on 2026-12-17,
  with 25 crate downloads at query time.
  The latest tag and crates.io publish are `0.3.0`.
  Merges after 2026-12-17,
  including PRs 59 through 65,
  are not yet in a new crate release;
  for `ovid-native-process` the only file changed between `v0.3.0` and HEAD is `src/unix.rs`.
  The tree has no changelog file.
- Ownership and concentration:
  the repository was created 2026-08-11 and belongs to `EzyGang`;
  commits and crates.io publishes name `Galtozzy` (Igor Potapkin),
  and merges name `Igor Potapkin`.
  The project is young,
  the tracker has no user-reported issues,
  and maintenance is concentrated in a small project team.
  `SECURITY.md:5` still names the latest `0.1.x` release while releases are at `0.3.0`,
  a stale policy line.
- Overall maintenance state:
  active development with frequent merges and releases over December 2026,
  no external user issue support,
  no reviewer other than the project,
  and a young single-project history.

## Hard-gate outcome

Outcome:
hard-gate confirmed at targeted source-evidence level;
it becomes a finalist for the later Windows guest validation task,
with runtime validation still required.
It is not validated,
scored,
ranked or recommended by this file.

Reasons:

- Category fit:
  pass.
  It is a normal Rust Cargo library crate with `src/lib.rs` and `has_lib` true on crates.io,
  so a Rust `async-prompt` program can depend on it.
- License:
  pass.
  MIT is compatible with `LGPL-3.0-or-later`.
- Source inspectability and provenance:
  pass.
  Public source at tag `v0.3.0` matches the crates.io `0.3.0` checksum;
  no build script,
  no generated or prebuilt artifact and no downloaded artifact.
- Security boundary:
  pass at source level for this use.
  The Win32 FFI surface is small and explicit,
  with error handling and no credential,
  network or filesystem access in the crate.
- Reproducible validation path:
  pass at screening.
  The crate builds from source with the repository toolchain,
  and Windows CI exists;
  no build or guest validation ran here.
- Hard constraints:
  H1 and H2 are supported by source:
  a `ProcessScope` creates a job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  spawns children suspended,
  assigns them before resuming and sets no breakaway flag;
  dropping or terminating the scope ends the job.
  H3 is supported:
  the scope stores no shell process number and does not touch shell job control.
  H4 passes.
  H5 is an open owner preference,
  not a hidden fit:
  the crate cannot contain the caller itself,
  only children it starts,
  so it needs a supervisor or re-exec process in front of the worker,
  which the accepted design does not have.
  The same preference is already recorded in the vet report for the supervisor-based candidates `process-wrap`,
  `command-group` and `processkit`.
- Cautions for finalist validation and later scoring:
  the supervisor or re-exec process design change;
  the added `tokio` runtime and `windows-sys` direct dependency;
  the crate-local Windows job test gap and absence of a host-kill test;
  the create-to-assignment suspended-orphan window;
  the young project and issue tracker with no external user support;
  the stale `SECURITY.md` version line and no changelog.
- Not an exit reason:
  none of the screening hard gates failed.
  The supervisor requirement,
  async runtime and maintenance observations are concerns for validation and later scoring,
  not hard-gate failures under the skill's lifecycle.

## Evidence records and commands

- Candidate and version:
  `ovid-native-process` `0.3.0`,
  tag `v0.3.0` at `e8067c588d782e5f1cf4cbfe40c43f0248db9e67`,
  clone HEAD `381c85d48a2aa73b2bf1fb400d0470a85255bbb9`,
  crates.io checksum `4340241212771d26061ca7add6828cb5ba392290c86c4d3851b09120df2a461a`.
- Access date and environment:
  2026-12-20,
  working directory `/home/user/Monochromatic` for repository reads,
  and the run scratch clone for upstream reads;
  OS `Linux 7.3.9-2-cachyos`,
  architecture `x86_64`;
  no container or VM image was used;
  no environment credentials or network boundary changes were made;
  read-only HTTP API calls used `curl` and `gh`;
  no candidate code ran.
- Primary URLs and sections:
  `https://crates.io/api/v1/crates/ovid-native-process` and
  `https://crates.io/api/v1/crates/ovid-native-process/0.3.0/dependencies`,
  sections `crate`,
  `versions` and dependency list,
  accessed 2026-12-20;
  `https://github.com/EzyGang/ovid-native/tree/v0.3.0`,
  files `crates/ovid-native-process/Cargo.toml`,
  `crates/ovid-native-process/src/lib.rs`,
  `windows.rs`,
  `windows_process.rs`,
  `windows_terminal.rs`,
  `windows_orphans.rs`,
  `src/tests/mod.rs`,
  `src/tests/unix.rs`,
  `src/command/tests/scope.rs`,
  `tests/test_command_scope.py`,
  `Cargo.toml`,
  `LICENSE`,
  `README.md`,
  `SECURITY.md`,
  `.github/workflows/ci.yml`,
  `.github/workflows/release-crates.yml`,
  access date 2026-12-20.
- Commands and outcomes:
  - `gh repo clone EzyGang/ovid-native <run scratch>/ovid-native -- --depth 1` exited 0.
  - `git fetch --depth 1 origin tag v0.3.0` exited 0.
  - `git diff v0.3.0..HEAD -- crates/ovid-native-process Cargo.toml .github`
    printed only `crates/ovid-native-process/src/unix.rs` changed.
  - `curl -sS -A monochromatic-vet https://crates.io/api/v1/crates/ovid-native-process`
    exited 0 and returned versions and metadata recorded above.
  - `curl -sS -A monochromatic-vet https://crates.io/api/v1/crates/ovid-native-process/0.3.0/dependencies`
    exited 0 and returned the three dependencies recorded above.
  - `gh api repos/EzyGang/ovid-native` exited 0 and returned metadata.
  - `gh api "repos/EzyGang/ovid-native/issues?state=all&sort=updated&direction=desc&per_page=100"`
    and `/pulls` with the same flags exited 0 and returned the tracker records above;
    `/releases` and `/tags` returned the release and tag records above.
  - `gh api "repos/EzyGang/ovid-native/pulls/<number>/reviews"`
    for 64,
    65,
    63,
    62,
    61,
    60,
    59,
    46,
    44 and 48 each exited 0 and returned `[]`.
  - `rg` and `wc -l` read source files in the upstream clone;
    `sha256sum` produced the file hashes recorded above.
  - No elapsed time was measured for these read-only commands.
- Claim and status records:
  - License MIT:
    pass;
    `LICENSE:1-3`,
    `Cargo.toml:8`,
    crates.io `license` field.
  - Dependency surface:
    pass at direct-dependency level;
    crates.io dependencies endpoint,
    `crates/ovid-native-process/Cargo.toml:13-26`,
    `rust-catalog.toml:92,141,163`,
    `package/async-prompt/cli/Cargo.toml`,
    `package/async-prompt/cli/Cargo.lock:289-290,659-660`.
  - Job creation and kill-on-close:
    pass;
    `crates/ovid-native-process/src/windows.rs:119-144`,
    `windows.rs:61-70`,
    `lib.rs:44-48`.
  - Child assignment before resume:
    pass;
    `windows.rs:26-43`,
    `windows.rs:146-162`,
    `windows_process.rs:20-44`,
    `windows_process.rs:85-95`.
  - Caller containment:
    fail to contain caller and only children by source;
    `lib.rs:70-96`,
    `windows.rs:146-152`,
    `windows_process.rs:85-94`.
  - Tests and CI:
    source evidence only;
    `.github/workflows/ci.yml:103-176`,
    `pyproject.toml:78-95`,
    `crates/ovid-native-process/src/tests/mod.rs:1-2`,
    `src/command/tests/scope.rs:64-139`,
    `tests/test_command_scope.py:1-158`;
    no CI run status was queried and no test ran.
  - Maintenance:
    source and API evidence only;
    the issue,
    pull-request,
    release and tag queries recorded above.

## What was not done and what remains open

- No candidate code was built,
  tested,
  installed or run;
  no Windows guest was started.
- Transitive dependency closure and transitive license list were not resolved.
- Windows host,
  pipe,
  prompt-end and PowerShell kill behavior were not measured;
  they remain for the finalist's Windows guest validation task.
- The finalist validation must write its own execution manifest before running candidate code,
  use a disposable Windows guest created and destroyed through `mvm`,
  and exercise the accepted prompt cycle:
  complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C at the prompt,
  a new prompt,
  and killing the PowerShell host,
  plus the supervisor or re-exec topology this crate requires.
- The owner's preference on a supervisor process for this candidate is open.
- No second-vendor or second-agent reviewer checked this file.
- This file is unapproved and non-final;
  the project declares completion (rule `SGO`).
