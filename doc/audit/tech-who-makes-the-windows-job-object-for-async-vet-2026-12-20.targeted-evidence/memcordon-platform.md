# Targeted source evidence: memcordon-platform 0.5.8-rc.31

Not final and not approved.
This file records targeted source evidence for one candidate in
[the vet report](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
This run recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Status and ownership

- Status:
  targeted source evidence written on 2026-12-20T21:18:13-05:00 by the run
  `pi-target-evidence-job-object-memcordon-platform-1`;
  unapproved and non-final.
- Checked by:
  no second reviewer checked this file,
  and the owner has given no acceptance or rejection.
- What was done and checked:
  cloned the upstream repository and checked out release tag `0.5.8-rc.31`,
  downloaded both published crate tarballs and verified their checksums and source match,
  read the Windows job-object and public API source at the tag,
  read the manifests and `Cargo.lock`,
  read the tests and CI workflow definitions,
  and sampled the repository issue and pull-request history.
  No candidate code was executed.
- What is open:
  no targeted source step for this candidate is left;
  finalist validation was not attempted because the candidate exits on hard constraints.
- Outcome:
  exit before finalist validation;
  not hard-gate confirmed;
  not validated,
  not scored and not recommended.

## Candidate identity and provenance

- Candidate:
  `memcordon-platform` `0.5.8-rc.31`,
  with its published companion crate `memcordon-windows-launch-core` `0.5.8-rc.31`,
  both from `Portfoligno/memcordon`.
- Repository URL: <https://github.com/Portfoligno/memcordon>.
- Release tag:
  `0.5.8-rc.31`,
  commit `1893f733be246400127c8ed4697069a57a17a0b7`,
  commit date `2026-12-02T04:51:58Z`,
  subject `Release 0.5.8-rc.31`.
- The discovery report recorded commit `582e8f35d9a8b0b36b983ba511f64da176067423`,
  which is the next commit on `main`,
  subject `Bump version to 0.5.9-dev`,
  dated `2026-12-02T08:04:45Z`.
  This file cites source at the release tag commit.
- GitHub release:
  `0.5.8-rc.31`,
  `prerelease: true`,
  published `2026-12-02T07:48:50Z`,
  target commit `1893f733be246400127c8ed4697069a57a17a0b7`,
  with `.crate`,
  `SHA256SUMS`,
  `release-manifest.json` and Windows x64 and arm64 archives.
- crates.io publication:
  `memcordon-platform` `0.5.8-rc.31` was created `2026-12-02T07:48:45Z`,
  with checksum `ed76c2065627c7fd5eaa4d15e52435a79385784c3ef8d2e05174ba35adf06296`;
  `memcordon-windows-launch-core` `0.5.8-rc.31` was created `2026-12-02T07:48:43Z`,
  with checksum `4f5708d52a927a6c4b02d7b277fc6a9e0aa368f855b92a59b1db48d90515344b`.
- Registry provenance:
  both crates record `trustpub_data.provider = "github"`,
  `repository = "Portfoligno/memcordon"`,
  and `sha = "1893f733be246400127c8ed4697069a57a17a0b7"`.
- Published source match:
  `sha256sum` on the downloaded tarballs matched the crates.io checksums above;
  `diff -qr` between each extracted `src` directory and the tag's `src` directory reported no difference,
  and the platform package readme matched `docs/package-readme-platform.md`.
  Source hashes at the tag include:
  `crates/memcordon-platform/src/windows_job.rs` `9f112f65fbee81b549fdd7ecdac682d1d93a7b79c8198273db70c90b2d511c07`;
  `crates/memcordon-windows-launch-core/src/native.rs`
  `5777dee029e64424f7550a0d70da4235502430bdfdc1b94ddd9b4247d6845245`;
  `crates/memcordon-platform/src/backend.rs` `9d658f4861305b5511e45ebdb1bd4440e6bc0e07bf3b8494b7919e9dbee1394c`.
- Release workflow:
  `.github/workflows/release.yml` and `RELEASING.md` describe tagged preparation,
  pinned toolchain `1.97.1` in `ci/toolchains.toml`,
  pinned action revisions in `.github/action-pins.toml`,
  OIDC crates.io publication and checksum files.
  This run did not rebuild the crate or verify the native archives;
  the library source and published crate bytes are enough for a source dependency.
- Access date:
  2026-12-20.
- Commands used for this record:
  `gh repo clone Portfoligno/memcordon <scratch>/memcordon -- --depth 1`,
  `git fetch --depth 1 origin refs/tags/0.5.8-rc.31:refs/tags/0.5.8-rc.31`,
  `git switch --detach 0.5.8-rc.31`,
  `curl` to the crates.io API and static crate files,
  `gh api` for repository,
  release,
  issue,
  pull-request and commit metadata,
  and read-only file inspection.
  The scratch path is not cited as evidence.

## Licence and dependency surface

- Licence:
  MIT.
  The repository `LICENSE` is the MIT licence,
  and root `Cargo.toml:15-20` sets `license = "MIT"`.
  The published crate manifest also declares `license = "MIT"`,
  though the published `.crate` tarball itself contains no `LICENSE` file.
- Compatibility:
  MIT is compatible with the repository's `LGPL-3.0-or-later` licence.
- Library form:
  `memcordon-platform` is a library crate (`publish = ["crates-io"]`,
  published `[lib]` target at `Cargo.toml:46-48` in the `.crate`,
  `has_lib = true`,
  `bin_names = []`),
  edition 2024,
  `rust-version = "1.85"`,
  and `build = false`.
  The published manifest declares no build script and no lifecycle script,
  and the package has no build script in its source tree.
  The only target native code is generated Win32 FFI through `windows-sys` and `windows-link`.
- Direct platform dependencies from `crates/memcordon-platform/Cargo.toml:17-61`:
  `libc` `0.2.178` (workspace requirement,
  lock `0.2.189`),
  `memcordon-core = "=0.5.8-rc.31"`,
  `serde` `1.0.228` with `derive` and `rc`,
  `serde_json` `1.0.145`,
  `sha2` `0.11.0`,
  optional `tempfile` `3.20.0` behind `test-support`,
  and on Windows `windows-sys` `0.61.2` with features including `Win32_System_JobObjects`,
  `Win32_System_Threading`,
  `Win32_Security`,
  `Win32_System_IO`,
  `Win32_System_Pipes`,
  `Win32_System_Registry`,
  `Win32_System_Diagnostics_Etw` and `Win32_System_Diagnostics_ToolHelp`.
  `memcordon-windows-launch-core` is an optional Windows dependency enabled only by
  `test-support` (`crates/memcordon-platform/Cargo.toml:14-15,31-32`).
- Core dependency:
  `memcordon-core` `0.5.8-rc.31` depends on `base64`,
  `serde`,
  `serde_json`,
  `semver`,
  `sha2`,
  `tempfile` and `thiserror`
  (`crates/memcordon-core/Cargo.toml:17-24`).
  `tempfile` is unconditional there,
  so it enters the Windows standard build even though the platform manifest makes its own `tempfile` optional.
- Transitive surface:
  walking `Cargo.lock` from the Windows normal direct set without the optional
  `test-support` edge gives 37 packages including the six direct entries.
  This lock closure is platform-blind and includes Unix-only edges such as `rustix` and `linux-raw-sys`,
  so it is not a target-filtered Cargo resolution.
  No async runtime such as `tokio` or `futures` is in that closure.
  The crate uses synchronous blocking Win32 loops,
  `std::thread::sleep` and completion-port waits.
- Companion `memcordon-windows-launch-core`:
  direct dependencies `hex`,
  `memcordon-core`,
  `serde`,
  `serde_json`,
  `sha2`,
  `thiserror`,
  and Windows `windows-sys` with job-object,
  security,
  IO,
  system-services and threading features (`crates/memcordon-windows-launch-core/Cargo.toml:17-34`).
  It also has no async runtime dependency.
- Repository dependency policy:
  the repository catalog holds `base64`,
  `libc`,
  `semver`,
  `serde`,
  `serde_json`,
  `sha2`,
  `tempfile` and `windows`,
  but it has no entry for `windows-sys`,
  `thiserror`,
  `hex`,
  `memcordon-core` or `memcordon-platform`.
  Its floors are also above this candidate's resolved versions for `libc` (`0.2.189` against `>=0.2.191`),
  `serde` (`1.0.229` against `>=1.0.230`),
  `serde_json` (`1.0.151` against `>=1.0.157`) and `sha2` (`0.11.0` against `>=0.11.3`).
  This is a dependency-policy cost for later scoring,
  not a hard-gate licence failure.
- Workspace deny policy:
  `ci/deny.toml` allows a permissive licence set and denies unknown registries and yanked releases.
  This run did not resolve or audit every transitive crate licence individually.

## Job-object source evidence

All paths below are relative to the `Portfoligno/memcordon` tag `0.5.8-rc.31`
at commit `1893f733be246400127c8ed4697069a57a17a0b7`.
The Windows standard backend is private module `windows_job`,
declared at `crates/memcordon-platform/src/lib.rs:139-140`.

The job is created,
configured with kill-on-close and dropped in `crates/memcordon-platform/src/windows_job.rs`:

```rust
// memcordon@0.5.8-rc.31:crates/memcordon-platform/src/windows_job.rs:617-664
fn create() -> io::Result<Self> {
    let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    // ... completion port association ...
}

fn configure(&self, limit: Option<u64>) -> io::Result<()> {
    let mut information =
        unsafe { MaybeUninit::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>::zeroed().assume_init() };
    information.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if let Some(limit) = limit {
        information.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_JOB_MEMORY;
        information.JobMemoryLimit = usize::try_from(limit)...
    }
    // SetInformationJobObject(..., JobObjectExtendedLimitInformation, ...)
}
```

The child is created suspended and assigned after creation,
before resume:

```rust
// memcordon@0.5.8-rc.31:crates/memcordon-platform/src/windows_job.rs:250-255,597-608,717-724
let job = Job::create().map_err(setup_error)?;
job.configure(policy.memory.map(|memory| memory.bytes()))
    .map_err(setup_error)?;
let mut process =
    SuspendedProcess::create(command).map_err(|error| spawn_error(error, command))?;
let authorized = assign_then_resume(&job, &mut process).map_err(setup_error)?;

fn assign_then_resume(job: &Job, process: &mut SuspendedProcess) -> io::Result<Instant> {
    if let Err(error) = job.assign(process.process) {
        process.terminate();
        return Err(error);
    }
    let authorized = Instant::now();
    if let Err(error) = process.resume() {
        process.terminate();
        Err(error)
    } else {
        Ok(authorized)
    }
}

fn assign(&self, process: HANDLE) -> io::Result<()> {
    if unsafe { AssignProcessToJobObject(self.handle, process) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
```

The spawn call passes no inherited handles and only the `cb` field in `STARTUPINFO`:

```rust
// memcordon@0.5.8-rc.31:crates/memcordon-platform/src/windows_job.rs:888-905
let mut startup = unsafe { MaybeUninit::<STARTUPINFOW>::zeroed().assume_init() };
startup.cb = u32::try_from(size_of::<STARTUPINFOW>()).unwrap_or(u32::MAX);
let mut process = unsafe { MaybeUninit::<PROCESS_INFORMATION>::zeroed().assume_init() };
let result = unsafe {
    CreateProcessW(
        ptr::null(),
        command_line.as_mut_ptr(),
        ptr::null(),
        ptr::null(),
        0,
        CREATE_SUSPENDED | CREATE_NEW_PROCESS_GROUP | additional_flags,
        ptr::null(),
        ptr::null(),
        &raw const startup,
        &raw mut process,
    )
};
```

`Drop` closes the job handle;
kill-on-close is the fail-closed cleanup path:

```rust
// memcordon@0.5.8-rc.31:crates/memcordon-platform/src/windows_job.rs:850-858
impl Drop for Job {
    fn drop(&mut self) {
        // KILL_ON_JOB_CLOSE makes this a final fail-closed cleanup path.
        unsafe {
            CloseHandle(self.completion_port);
            if !self.handle.is_null() {
                CloseHandle(self.handle);
            }
        }
    }
}
```

The crate also calls `TerminateJobObject` from `Job::terminate`
(`crates/memcordon-platform/src/windows_job.rs:811-818`) and from `force_cleanup` at lines 820-847.
It sets no breakaway flag in `configure`.
The source comment at line 852 records the kill-on-close cleanup contract.

The companion launch crate has public `ProductionJobV1` and creation-time job-list support:

```rust
// memcordon@0.5.8-rc.31:crates/memcordon-windows-launch-core/src/native.rs:410-440
let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
// SetInformationJobObject(..., JobObjectExtendedLimitInformation, ...)
let configured = job.query_limits()?;
let flags = configured.BasicLimitInformation.LimitFlags;
if flags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE == 0
    || flags & (JOB_OBJECT_LIMIT_BREAKAWAY_OK | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK) != 0
{
    return Err(contract_error(
        "job-limit-readback",
        "Job limit readback did not prove kill-on-close and breakaway denial",
    ));
}
```

Its `create_suspended_in_job` places the newly created process in the supplied job
at process creation through `PROC_THREAD_ATTRIBUTE_JOB_LIST`
(`crates/memcordon-windows-launch-core/src/native.rs:878-883,1130-1139`) and verifies membership with `IsProcessInJob`
(`crates/memcordon-windows-launch-core/src/native.rs:966-980`).
The breakaway flag names at lines 25-26 are read-back checks that reject
`JOB_OBJECT_LIMIT_BREAKAWAY_OK` and `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`;
they are not set by `ProductionJobV1::create`.
The platform manifest keeps this companion crate optional under `test-support` on Windows.

## Containment scope, public API, and what it adds

- Caller containment:
  neither the platform job path nor the launch crate can contain the caller itself.
  `Job` is a private type inside private module `windows_job`
  (`crates/memcordon-platform/src/lib.rs:139-140` and `crates/memcordon-platform/src/windows_job.rs:611-614`).
  The only public job-related surface is `probe`,
  `run`,
  `supervise` and their report types
  (`crates/memcordon-platform/src/lib.rs:149-159`).
  `run` and `supervise` create a child and assign that child handle;
  no code path assigns `GetCurrentProcess` or returns a job handle.
  `Execution` reports `child_pid` and outcomes,
  not a handle,
  output stream or job controller
  (`crates/memcordon-platform/src/backend.rs:61-71`).
- Public entry points:
  `run(policy, command)` on Windows spawns the command with `windows_job::run_attempt`
  or the sealed provider (`crates/memcordon-platform/src/backend.rs:369-397`);
  `supervise(SupervisorRequest)` uses the same path
  (`crates/memcordon-platform/src/supervisor.rs:417-428`).
  Both are synchronous blocking calls that return after the supervised child finishes,
  hits a policy limit or deadline,
  or receives a console control event.
- No async runtime:
  the crate has no async runtime dependency and no async public API.
  It runs a blocking loop around `GetQueuedCompletionStatus`,
  `WaitForSingleObject` and `std::thread::sleep`.
- No standard output or pipe route:
  `windows_job.rs` creates no pipe for the child,
  sets `bInheritHandles` to `0`,
  leaves `STARTUPINFO` zeroed except `cb`,
  and never sets `STARTF_USESTDHANDLES` (`windows_job.rs:888-905`).
  The execution result has no standard-output or standard-error field
  (`backend.rs:61-71`).
  The only Windows cancellation inputs in `supervise` are console control events,
  policy deadline or memory limits,
  and child termination;
  `CancellationHandle` is exported only on macOS
  (`lib.rs:153-154`).
- What using it in `async-prompt` would add:
  a supervisor process in front of the worker
  (the hook starts the supervisor,
  the supervisor calls `run` or `supervise` and spawns the worker as its child),
  or a worker re-exec stage;
  the worker itself is outside the job object.
  It would also add the whole MemCordon policy,
  limit,
  restart,
  console-control,
  outcome-report and cleanup framework,
  plus the optional sealed provider service and installed
  `memcordon-sealed-agent.exe` prerequisites when the sealed boundary is selected.
  Standard Windows mode does not require the sealed service,
  but the crate still compiles and exposes that large surface.
- Fit to the accepted prompt cycle:
  the accepted design starts one worker per prompt directly from the PowerShell hook,
  reads the worker's standard output,
  has the worker hold the prompt pipe,
  and expects the worker and every process it starts to be one job object.
  This library starts only a child it spawns,
  gives that child no inherited standard handles or pipe route,
  offers no Windows cancel or job handle for a pipe watcher to use,
  and returns only after the child ends.
  Achieving the accepted cycle would need an extra process,
  a new output relay and a new cancellation path beyond this API.

## Tests and CI

- Unit tests in `crates/memcordon-platform/src/windows_job.rs` cover job and process helpers,
  including `exited_process_releases_handles_before_job_accounting` (lines 1187-1216).
- Windows integration tests at `crates/memcordon-platform/tests/windows_job.rs`
  are gated by `#![cfg(all(windows, feature = "test-support"))]`
  (line 1) and cover:
  Windows argument encoding,
  `target_remains_suspended_until_successful_job_assignment`,
  `kill_on_job_close_terminates_a_running_member`,
  `nested_assignment_is_accounted_by_the_memcordon_job`,
  `assignment_failure_terminates_suspended_target_before_execution`,
  completion-port accounting transitions,
  and Windows token parsing.
- Hard backend contract tests in `crates/memcordon-cli/tests/backend_contract.rs`
  are guarded as `ignored = "requires protected Windows Job Object runner"`
  and include:
  `windows_job_object_contains_aggregate_tree` (line 418),
  `windows_target_is_suspended_until_job_assignment` (line 894),
  `windows_descendants_remain_in_job_and_are_cleaned` (line 901),
  `windows_breakaway_descendant_is_not_left_alive` (line 908),
  `windows_job_notification_produces_limit_evidence` (line 922),
  `windows_kill_on_close_cleans_workload` (line 937),
  `windows_wrapper_crash_closes_job_and_reaps_descendants` (line 944),
  and `windows_job_object_handles_rapid_process_churn` (line 951).
  `tools/memcordon-ci/src/standard_contract.rs:98-132` selects these scenarios
  and the `windows_job` platform tests for the Windows hard backend suite.
- Native CI:
  `.github/workflows/backend-certification.yml` has `standard-windows` named `Windows standard Job Object / x64`
  on `windows-2025` at lines 4917-4921,
  and `standard-windows-arm64` named `Windows standard Job Object / arm64` on `windows-11-arm` at lines 5340-5344;
  both run `memcordon-ci.exe ci segment backend-windows-job`
  (lines 5297 and 5720 in the workflow).
  `.github/workflows/ci.yml:1567-1586` also has `native` matrix entries
  `windows-x64` on `windows-2025` and `windows-arm64` on `windows-11-arm`,
  running `ci segment native-execute`.
- Other CI:
  `.github/workflows/deep-ci.yml` has Miri and fuzz jobs;
  Miri targets only `memcordon-core`
  (`tools/memcordon-ci/src/suites.rs:878-880`),
  not `memcordon-platform`.
  `fuzz/Cargo.toml` declares 48 fuzz targets,
  including Windows argv,
  environment,
  security-descriptor,
  handle-manifest,
  token and provider-protocol targets;
  no fuzz target exercises the Windows job-object lifecycle.
  No Windows job-object mutation harness was found.
- This run ran no tests,
  builds or candidate binaries;
  the repository's CI claims rest on the committed workflow and test source only.

## Maintenance audit

- Repository metadata at access time:
  created `2026-08-01T05:53:37Z`,
  default branch `main`,
  not archived,
  `pushed_at` `2026-12-02T08:11:53Z`,
  0 stars,
  0 forks,
  11 open issues reported by GitHub,
  those 11 being open bot pull requests.
- Releases:
  14 releases returned by the GitHub API,
  latest `0.5.8-rc.31` published `2026-12-02T07:48:50Z` as a prerelease;
  the latest non-prerelease is `0.4.1` published `2026-08-07T14:33:52Z`.
  The repository has frequent release-candidate churn since August 2026.
- Issue tracker:
  GitHub returned no non-pull-request issues in either open or closed state.
  Every one of the 39 issue-list entries is a pull request.
- Pull requests:
  all 39 pull requests are bot-authored
  (`dependabot[bot]` and one `blacksmith-sh[bot]` workflow migration);
  none is human-authored.
  All 11 open pull requests are dependabot bumps;
  the 10 most recently updated returned by the API are numbered 39,
  38,
  37,
  36,
  35,
  34,
  33,
  32,
  31 and 30,
  created between `2026-09-26T17:53:30Z` and `2026-10-24T17:53:48Z`,
  updated `2026-12-02T08:12:58Z` to `2026-12-02T08:13:08Z`.
  All 10 have zero issue comments and zero reviews.
  22 merged pull requests were inspected,
  including #6 and the merged dependabot pull requests up to #29;
  each had zero reviews,
  and the inspected merge API records show `sd-yip` as merger where present.
  Merge latency for dependabot bumps ranged from minutes to five days.
- Commit concentration:
  the GitHub commit API returned 287 commits from `2026-07-29T23:13:30Z` to `2026-12-02T08:04:45Z`.
  Authors were 193 commits by Nicholas Yip (`sd-yip`),
  70 by unlinked `Orrin`,
  2 by unlinked `Vireo`,
  21 by `dependabot[bot]` and one by `blacksmith-sh[bot]`.
  Recent release commits are authored under unlinked names and one says
  `Generated with Perplexity Computer` with a `Co-Authored-By` AI attribution.
- Maintenance signal:
  commits and releases are active through 2026-12-02,
  but the public issue and pull-request tracker has no human reports,
  no reviews and no human-authored fixes,
  and maintenance is concentrated in one GitHub account plus unlinked author names.
  No `SECURITY.md` or security disclosure policy was found,
  and no security reports or abandonment comments exist in the tracker sample.
  This is active development with a low-signal public tracker,
  not an abandoned project.

## Hard-gate findings

- Category fit:
  pass.
  The candidate is an inspectable open-source Rust library crate published on crates.io.
- H1 worker and descendants end at prompt end and host exit or kill:
  fail for the library use this brief asks for.
  The job's kill-on-close path can end the child tree it owns when its handle closes,
  and a killed supervisor closes the handle by kernel cleanup,
  but the public API has no prompt pipe watcher,
  no public job handle and no Windows cancellation handle,
  and its child cannot inherit the shell's pipe or standard handles
  (`windows_job.rs:888-905`,
  `backend.rs:369-397`,
  `lib.rs:153-154`).
  Prompt-end tree cleanup therefore needs custom code and process termination outside the library.
- H2 worker and every process it starts are one job object:
  fail.
  The job contains only the child process created and assigned by `windows_job`,
  not the caller worker.
  The private `Job` type and the public `run`/`supervise` signatures expose no assign-current-process path,
  and the companion launch crate likewise creates only a child from a loader plan.
  The worker runs no supervisor process of its own,
  so using this library would add an extra process and leave the worker outside the job.
- H3 no process number stored by shell,
  no job-control change,
  no inter-prompt process:
  pass at source level.
  The library owns its job handle internally and reports `child_pid` only as evidence;
  it does not require the shell to store or signal a process number.
  The required extra supervisor process is a H5 design change,
  not a shell job-control change.
- H4 licence,
  inspectability and provenance:
  pass.
  MIT licence,
  public source at tag,
  crates.io checksums match the tag,
  and the release workflow maps published bytes to the release commit.
  The published `.crate` omits the repository `LICENSE` file,
  but the manifest and repository both declare MIT.
- H5 accepted prompt cycle and asynchronous result output:
  fail.
  The accepted design starts the worker directly from the PowerShell hook,
  reads its standard output and ends it through the prompt pipe.
  This library only exposes a blocking supervisor that spawns its own child,
  does not set up or inherit standard handles or pipes,
  does not capture or relay output,
  has no Windows cancel API or job handle for the pipe watcher,
  and returns only outcome metadata after the child ends.
  It also adds the MemCordon policy,
  limit,
  restart,
  report and sealed-service sandbox framework,
  and would need an extra supervisor process plus new output and cancellation mechanisms not present in this API.
- High-trust inspectability:
  pass for source inspection.
  The code is public Rust with explicit `unsafe` Win32 calls and workspace lints denying `unsafe_op_in_unsafe_fn`;
  the source surface is large and includes unrelated sealed-provider code.
- Required platform:
  pass at source and CI level.
  Windows x86-64 is supported and has dedicated CI jobs on `windows-2025`.
- Reproducible validation path:
  present upstream in tests and CI,
  but not used by this run because the hard constraints above already fail.

## Outcome and reason

- Outcome:
  **exits before finalist validation.**
- Hard-gate confirmed:
  no.
- Deciding evidence:
  `memcordon-platform` is a sound child-tree job-object supervisor,
  with kill-on-close,
  suspended spawn,
  assignment before resume,
  breakaway denial and Windows CI tests,
  and its licence and provenance pass.
  It cannot put the caller worker itself in the job;
  its public API is a blocking supervisor that spawns only a child it starts,
  with no public job handle,
  no standard-output capture or inheritance setup,
  no Windows cancellation path and no prompt-pipe support.
  Using it would add an extra supervisor process and a full MemCordon sandbox and policy framework,
  while failing H1,
  H2 and H5 for the accepted single-worker prompt cycle.
- Recommendation and score:
  not applicable;
  this run recommends nothing and scores nothing.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  binary,
  cargo command or Windows guest run.
  No execution manifest is needed because no third-party command ran.
- No Windows guest was created or started.
- The clone was shallow at the release tag;
  maintenance history was read through the GitHub commit,
  issue,
  pull request and release APIs rather than a full clone.
- The maintenance sample covers the 10 most recently updated pull requests,
  all 22 merged bot pull requests from the API summary,
  zero non-pull-request issues,
  and 287 commits from the commit API;
  it does not inspect human review discussions that do not exist in the sample.
- The dependency closure was read from `Cargo.lock` and manifests,
  not resolved by Cargo for the Windows target;
  transitive crate licences were not individually fetched.
- The source line counts and per-file hashes are from the tagged clone and published crate files on 2026-12-20.
- The source excerpt at `windows_job.rs:617-664` elides completion-port setup lines marked with `...`;
  full lines are at the cited range.
  All other excerpt lines are copied from the tagged source.
