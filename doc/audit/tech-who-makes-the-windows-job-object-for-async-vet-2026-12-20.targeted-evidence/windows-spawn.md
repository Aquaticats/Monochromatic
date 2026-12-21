# Targeted evidence: windows-spawn 0.1.0

Status:
agent-written targeted source evidence for the Windows job-object vet;
unapproved and non-final.
No candidate code was built,
tested or run;
no score,
ranking or recommendation is given.
Only the project declares work complete (rule `SGO`).

## What was done and checked, and what is open

This record answers the targeted evidence request for `windows-spawn` only,
as a serious alternative named in `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
It rests on the published crates.io package `windows-spawn` `0.1.0`,
the repository at tag `v0.1.0`,
the repository clone at the vet report's recorded commit `953785ebbfc5`,
GitHub and crates.io metadata read through their APIs,
and the repository catalog and lockfile.
It does not execute candidate code,
does not edit the vet report,
and does not score or recommend.

Checked:

- the published package checksum,
  `.cargo_vcs_info.json`,
  signed tag `v0.1.0`,
  and the difference between that release and commit `953785ebbfc5`;
- manifest,
  licence files,
  dependency surface and transitive runtime entries;
- source lines that create the job,
  set kill-on-close,
  attach or assign processes,
  terminate the job,
  and end children;
- whether the caller itself can join the job,
  and what an integration needs beyond the job object;
- tests,
  CI and release workflows;
- the maintenance sample from issues,
  pull requests,
  commits and releases;
- compatibility with the repository's dependency catalog and the `async-prompt` lockfile.

Open:

- no Windows guest run;
  prompt-end,
  host-exit and host-kill behaviour is source evidence only;
- the published `0.1.0` package and the vet report's commit `953785ebbfc5` are different source states;
  this record distinguishes them and leaves the version choice open;
- the published `0.1.0` API cannot assign the caller itself to a job,
  so using it for the worker needs an extra supervisor or launcher process,
  which is an open preference for the owner;
- upstream tests do not replay the PowerShell host pipe or host kill;
- no job-object fuzz target was found;
- scoring,
  ranking,
  finalist validation and recommendation remain later work.

## Candidate identity, provenance and access

- Candidate and version:
  `windows-spawn` `0.1.0`,
  repository `https://github.com/P4suta/windows-spawn`.
- Published release:
  crates.io `windows-spawn` `0.1.0`,
  published 2026-08-03T23:45:25Z,
  checksum `2de3bd5b666ddb82bdd91c438afbe6a413fc21725d10e3e0b8d1d1c4afdd91c6`.
  The downloaded `.crate` file's SHA-256 is the same value.
  Its `.cargo_vcs_info.json` names `sha1` `ce8acdc5b276483a2f5c1794d4850d23bef98915`.
- Tag and commit for the published release:
  tag `v0.1.0` is annotated tag object `d45398fdbb89c2f612521a29ba0f6cae030dea66`,
  pointing to commit `ce8acdc5b276483a2f5c1794d4850d23bef98915`,
  dated 2026-08-03T23:41:29Z,
  message `docs: verify the README example and finalize the 0.1.0 changelog (#10)`.
  GitHub reports the tag signature verified as valid.
  GitHub release `v0.1.0` was published 2026-08-03T23:45:28Z.
- Vet report's recorded commit:
  commit `953785ebbfc5b9b61fd7dc8e44f6c5a65d326c03`,
  dated 2026-12-06T17:55:54Z,
  author `renovate[bot]`,
  message `build(deps): lock file maintenance (#79)`.
  Its `Cargo.toml:1-6` still declares package version `0.1.0`,
  edition `2021` and `rust-version = "1.84"`,
  while `CHANGELOG.md:6-8` has an `[Unreleased]` section,
  `docs/migration-0.2.md` describes the 0.2 API,
  and release PR `#19` `chore(release): v0.2.0` remains open.
  The vet report's category screening read this commit's manifest;
  a Rust dependency on crates.io `0.1.0` resolves `v0.1.0` at `ce8acdc5b276483a2f5c1794d4850d23bef98915`.
  Both source trees are cited separately below.
- Repository metadata at access time:
  not archived,
  not disabled,
  default branch `main`,
  created 2026-08-02T09:35:52Z,
  pushed 2026-12-20T03:09:06Z,
  0 stars,
  1 fork,
  open issues count 4 (two open issues and two open pull requests).
  GitHub license detection reports `Apache-2.0`;
  the manifest and both licence files declare the dual licence in section `Licence and dependency surface`.
  Only one GitHub release and one crates.io version exist,
  both `0.1.0`.
- Security advisories:
  the repository security-advisories endpoint returned zero entries,
  and the GitHub advisory query for Rust ecosystem `windows-spawn` returned zero entries.
- Access date:
  2026-12-20.
- Clone and access method:
  shallow clone of `P4suta/windows-spawn` under the run scratch folder with
  `gh repo clone P4suta/windows-spawn <scratch>/windows-spawn -- --depth 1`,
  plus the published `.crate` file from the crates.io download endpoint.
  The scratch path is not cited as evidence;
  every source citation in this record uses the upstream-relative path at the named
  tag or commit and can be recreated from the repository and revision.
  Metadata came from `gh api` and the crates.io API.
  All queries completed with exit status 0;
  elapsed times were not measured,
  and no container or VM was used.

## Licence and dependency surface

- Licence:
  manifest `license = "MIT OR Apache-2.0"` (`Cargo.toml.orig:7`);
  `LICENSE-MIT` (`Copyright (c) 2026 Yasunobu Sakashita`),
  `LICENSE-APACHE`,
  and `LICENSES/` with Apache-2.0,
  MIT and CC0-1.0 texts are present and included in the package
  (`Cargo.toml.orig:14-26`).
  `REUSE.toml` assigns `MIT OR Apache-2.0` to source and docs,
  `Apache-2.0` to `LICENSE-APACHE`,
  `MIT` to `LICENSE-MIT`,
  and `CC0-1.0` only to lockfiles and other generated metadata.
  Both runtime licences are permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence (`package/async-prompt/cli/Cargo.toml:18`).
- Published `0.1.0` runtime dependency surface:
  one direct dependency,
  Windows-only:
  `windows-sys = { version = "0.61", features = [...] }`
  (`Cargo.toml.orig:37-51`).
  The manifest enables eleven features,
  including `Win32_System_JobObjects` and `Win32_System_Threading`.
  On non-Windows targets the dependency table does not apply,
  and the crate exports no public API (`src/lib.rs:12-43`,
  `docs/crate.md:8-9`).
- Transitive runtime tree from the published `Cargo.lock`:
  `windows-sys` `0.61.2`,
  checksum `ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc`,
  depends only on `windows-link` `0.2.1`,
  checksum `f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5`.
  Direct runtime dependencies:
  one.
  Transitive runtime dependencies:
  one.
  Same-author direct dependencies:
  none,
  because `windows-sys` and `windows-link` are Microsoft packages
  and the crate author is Yasunobu Sakashita.
- Published `0.1.0` manifest shape:
  library crate,
  `[lib] name = "windows_spawn"`,
  Rust `1.75` MSRV (`Cargo.toml.orig:6`),
  no `build.rs`,
  no build dependencies,
  no procedural macro,
  no optional dependency,
  no lifecycle script,
  no downloaded build artifact,
  and no prebuilt binary.
  The Win32 binding source comes from the `windows-sys` crate,
  mapped by registry checksum;
  the candidate's own source is pure Rust with `sys.rs` as the FFI boundary.
- Repository HEAD `953785ebbfc5` dependency surface:
  `windows-sys` `0.101` with eleven features at `Cargo.toml:42-56`,
  and a Windows dev-dependency `windows-sys` `0.101` with two more features at `Cargo.toml:58-60`.
  Its workspace includes `xtask`,
  whose `Cargo.toml` adds `semver`,
  `serde_json` and `sha2` for repository checks;
  `xtask` is `publish = false` and absent from the published package's file list.
  Its lockfile resolves `windows-sys` `0.101.0` to `windows-link` `0.101.0`.
  The package include list (`Cargo.toml:14-26`) ships only `src`,
  `tests`,
  `examples`,
  ADRs,
  crate docs,
  changelog,
  REUSE metadata and licences.
- Repository lockfile and catalog fit:
  `package/async-prompt/cli/Cargo.lock:650-662` already holds `windows-sys` `0.61.2` and `windows-sys` `0.101.0`.
  `rust-catalog.toml:163` holds `windows = ">=0.101.0"` but has no `windows-sys` or `windows-spawn` entry.
  The repository policy requires registry dependencies to come from that catalog
  (`doc/decision/rust-dependency-catalog.md:53-60`),
  so adding `windows-spawn` as a workspace dependency needs a catalog entry and `file-enforcer` sync.
- Library dependability:
  the published crate has a Cargo library target at `src/lib.rs`
  and is a normal dependency line in a Windows target table.
  It is not a binary-only package.
  On non-Windows targets its API is empty by design,
  so a consumer gates the dependency on Windows or keeps it in a target-specific table.
  The crate's own docs say to use `std::process::Command` for portable children
  (`docs/crate.md:5-9`).

## Job-object source evidence

All behavior in this section rests on upstream source at the named tag or commit;
no invocation of the crate ran.

### Published `0.1.0` job creation, kill-on-close and termination

`Job::create` wraps a private Win32 helper that calls `CreateJobObjectW` with null attributes and no name,
giving an unnamed non-inheritable job handle
(`src/handles.rs:121-137`,
`src/sys.rs:282-285`).
`Job` owns that handle and exposes `AsHandle`
(`src/handles.rs:121-125,188-192`).

```rust
// windows-spawn@v0.1.0:src/sys.rs:282-285
pub(crate) fn create_job() -> io::Result<OwnedHandle> {
    // SAFETY: null arguments request an unnamed Job with default security.
    owned(unsafe { CreateJobObjectW(ptr::null(), ptr::null()) })
}
```

`Job::set_kill_on_close` queries the current extended limits,
sets or clears only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
and calls `SetInformationJobObject` with `JobObjectExtendedLimitInformation`
(`src/handles.rs:178-185`,
`src/sys.rs:291-314`).
The crate sets no `JOB_OBJECT_LIMIT_BREAKAWAY_OK` or `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` flag.

```rust
// windows-spawn@v0.1.0:src/sys.rs:291-313
pub(crate) fn set_job_kill_on_close(handle: BorrowedHandle<'_>, enable: bool) -> io::Result<()> {
    let mut limits = query_job_limits(handle)?;
    if enable {
        limits.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    } else {
        limits.BasicLimitInformation.LimitFlags &= !JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    }
    if unsafe {
        SetInformationJobObject(
            raw(handle),
            JobObjectExtendedLimitInformation,
            ptr::addr_of!(limits).cast(),
            u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                .expect("Job limit structure size fits u32"),
        )
    } == 0
    {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
```

`Job::terminate` calls `TerminateJobObject` with the caller's exit code
(`src/handles.rs:169-176`,
`src/sys.rs:344-347`).
Dropping the last `Job` handle closes the handle,
so with kill-on-close set the kernel ends every process in the job.

### Assigning processes in published `0.1.0`

There are two attachment paths in `0.1.0`.

The default spawn path attaches a child during creation through `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
`SpawnOptions::job` appends a borrowed job in root-to-inner order
(`src/options.rs:158-162`),
the transaction appends the private kill-tree job after caller jobs when `DropPolicy::KillTree` is selected
(`src/transaction.rs:67-82`),
and the attribute list passes the handle values to `UpdateProcThreadAttribute` with `PROC_THREAD_ATTRIBUTE_JOB_LIST`
(`src/transaction.rs:105-127`,
`src/sys.rs:412-418`).
The attribute list is supplied to `CreateProcessW`,
so the child is in the job before it runs any code
(`docs/adr/0004-job-attachment.md:7-18`).

```rust
// windows-spawn@v0.1.0:src/transaction.rs:67-82
let kill_job = if plan.options.drop_policy == DropPolicy::KillTree {
    let job = Job::create()?;
    job.set_kill_on_close(true)?;
    Some(job)
} else {
    None
};
let mut job_values: Vec<isize> = plan
    .options
    .jobs
    .iter()
    .map(|job| job.as_handle().as_raw_handle() as isize)
    .collect();
if let Some(job) = &kill_job {
    job_values.push(job.as_handle().as_raw_handle() as isize);
}
```

```rust
// windows-spawn@v0.1.0:src/sys.rs:412-418
pub(crate) fn set_jobs(&mut self, jobs: &[isize]) -> io::Result<()> {
    self.update(
        PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
        jobs.as_ptr().cast(),
        size_of_val(jobs),
    )
}
```

The second path is `Job::assign(&Child)` for a process that already exists
(`src/handles.rs:160-167`,
`src/sys.rs:339-342`).
Its parameter type is specifically `&Child`,
not a generic process handle:

```rust
// windows-spawn@v0.1.0:src/handles.rs:160-167
/// Assigns an existing child to the Job.
///
/// # Errors
///
/// Returns an error when Windows rejects the Job assignment.
pub fn assign(&self, child: &Child) -> io::Result<()> {
    sys::assign_job(self.handle.as_handle(), child.process_handle())
}
```

```rust
// windows-spawn@v0.1.0:src/sys.rs:339-347
pub(crate) fn assign_job(job: BorrowedHandle<'_>, process: BorrowedHandle<'_>) -> io::Result<()> {
    // SAFETY: both handles remain valid for the call.
    bool_result(unsafe { AssignProcessToJobObject(raw(job), raw(process)) })
}

pub(crate) fn terminate_job(job: BorrowedHandle<'_>, exit_code: u32) -> io::Result<()> {
    // SAFETY: the Job handle remains valid for the call.
    bool_result(unsafe { TerminateJobObject(raw(job), exit_code) })
}
```

`Child` is constructed only by `Command::spawn`,
`spawn_with`,
`spawn_suspended` and its sync variants,
and it owns the process handle
(`src/child.rs:69-107`).
`ParentProcess::open` exists for the separate `PROC_THREAD_ATTRIBUTE_PARENT_PROCESS` logical-parent capability,
not for job assignment.
The crate's only `GetCurrentProcess` job-adjacent helper `current_process` is private under `#[cfg(test)]`
(`src/sys.rs:839-845`).
There is no `assign_current_process` method and no public constructor for a process handle to the caller.

Consequence for caller containment:
the published `0.1.0` library can contain only children it starts,
or a `Child` it returned from its own spawn.
It cannot put the calling worker itself into a job through its public API.
A caller could create a `Job` through `windows-spawn` and then call Win32
`AssignProcessToJobObject` itself through its own `windows-sys` dependency,
but that would be a separate Win32 call outside this crate's API.

### Child ownership, drop and wait in published `0.1.0`

`DropPolicy::KillTree` creates the private job,
sets kill-on-close on it,
and stores it first in `Child` so Rust's field drop order closes the job
before releasing pipe and process handles
(`src/options.rs:16-24`,
`src/child.rs:69-84`).
Default policy is `Detach`.
`Child::kill` in `0.1.0` terminates only the root through `TerminateProcess` (`src/child.rs:116-123`),
while `wait_with_output` calls `Job::terminate` after the root exits
(`src/child.rs:161-188`).
Dropping a `KillTree` child closes the private job and triggers kill-on-close
for remaining descendants.

### Repository HEAD `953785ebbfc5` changes in the unreleased 0.2 tree

The vet report's commit has the 0.2 API described by its changelog and migration document.
The job object calls and limits are the same,
but the public ownership model differs:

- `Command::own_process_tree` sets a per-command flag
  (`src/command.rs:246-262`);
  the transaction creates the private kill-on-close job and appends it after
  caller jobs (`src/transaction.rs:65-119,139-156`).
- `Job::assign` is generic over `P: AsHandle` and its docs list a `Child`,
  `SuspendedChild`,
  `std::process::Child`,
  or any process handle
  (`src/handles.rs:232-245`).
  It still has no public constructor for the caller's own process handle;
  `ParentProcess::open` requests only `PROCESS_CREATE_PROCESS | PROCESS_DUP_HANDLE`
  (`src/sys.rs:315-321`).
- `Child::kill` calls `Job::terminate` for an owned tree
  (`src/child.rs:245-255`);
  `Child::wait_tree` waits for every process in the job
  (`src/child.rs:325-362`);
  `wait_with_output` still terminates remaining descendants after root exit
  (`src/child.rs:364-397`).
- The crate docs still state that it is not a sandbox,
  a cross-platform facade,
  an async runtime,
  or a supervisor (`docs/crate.md:277-278`),
  and `Command::own_process_tree` states the job allows no breakaway
  (`src/command.rs:256`).
- The HEAD source tree is larger:
  19 files and 9,558 lines by `wc -l` under `src` (including `src/domain` and inline tests),
  against the published `0.1.0` source at 9 files and 4,091 lines by `wc -l` under `src`.
  The extra code covers the expanded 0.2 transaction,
  error type,
  Windows capability wrappers and formal-model rules.

### Fit to the async-prompt lifecycle and what the crate adds

The published crate is a synchronous Rust library:
its public API uses `std::io` and `std::process` types,
its only runtime dependency is `windows-sys`,
and it requires no async runtime
(`Cargo.toml.orig:37-51`,
`docs/crate.md:105-108`).
It adds no sandbox and no supervisor implementation;
its own docs state:

```text
// windows-spawn@v0.1.0:docs/crate.md:105-108
This crate is not a sandbox, cross-platform process facade, async runtime, or
process supervisor. Tokens, ACLs, `AppContainer`, LPAC, capability SIDs, and
async supervision are outside its scope. Callers building an isolation boundary
must supply and audit those controls separately.
```

What it would add beyond the job object:

- a complete Windows process-creation facade:
  `Command`,
  pipes and standard handles,
  handle-transfer protocols,
  alternate parent,
  suspended children,
  mitigation policies and ConPTY,
  plus the job APIs;
- the published `0.1.0` package is 9 source files and 4,091 lines by `wc -l` under `src` (including inline tests),
  so the audited surface is much larger than the job-object calls themselves;
- because the published API cannot enroll the caller itself,
  using it for the worker requires an extra supervisor or launcher process
  that spawns the worker through `windows-spawn` `Command`,
  or a re-exec stage that does the same.
  That process is not in the accepted design's one-process worker cycle,
  and H5 requires it to be stated for the owner rather than added silently.
  The vet report already records this same supervisor-process preference for `process-wrap`,
  `command-group` and `processkit`.
- the library supplies no pipe watching,
  no PowerShell host integration and no host-exit handling;
  the caller or supervisor must still implement those paths.

## Tests and CI

- Published `0.1.0` tests:
  `tests/windows_spawn.rs` covers explicit job attachment with two jobs
  (`tests/windows_spawn.rs:340-365`),
  job creation,
  kill-on-close enable and disable,
  duplication,
  assignment and termination (`tests/windows_spawn.rs:931-978`),
  a background grandchild holding stdout under `DropPolicy::KillTree`
  (`tests/windows_spawn.rs:348-364`),
  dropping a kill-tree child (`tests/windows_spawn.rs:1038-1058`),
  and killing an assigned child when a kill-on-close job is dropped
  (`tests/windows_spawn.rs:1060-1081`).
  The fail-after-acquisition leak test uses `DropPolicy::KillTree`
  (`tests/windows_spawn.rs:393-417`).
  Inline unit tests cover Job creation,
  kill-on-close flag round-trip and handle adoption
  (`src/sys.rs:892-937`,
  `src/handles.rs:223-252`).
  The second test target `tests/argv_roundtrip.rs` is a no-harness round-trip test (`Cargo.toml.orig:32-35`).
  Upstream tests do not replay the PowerShell host pipe,
  PowerShell host exit or host kill,
  and cannot test caller self-assignment because no such API exists.
- CI at tag `v0.1.0`:
  `.github/workflows/ci.yml` runs a Windows hygiene job with Rust `1.75`,
  nightly and stable (`ci.yml:16-46`);
  a Windows test matrix on `windows-2022` and `windows-latest`
  with Rust stable and `1.75` running `just test` (`ci.yml:48-66`);
  a 32-bit ConPTY smoke test (`ci.yml:68-82`);
  a Linux empty-API check (`ci.yml:84-92`);
  coverage (`ci.yml:94-107`);
  and a release-candidate package check (`ci.yml:109-121`).
  `.github/workflows/mutation.yml` runs four `cargo-mutants` shards weekly on `windows-latest` at that tag,
  and `.github/workflows/release.yml` validates release tags and runs the approved release.
- CI at commit `953785ebbfc5`:
  `.github/workflows/ci.yml` runs `just check` on `ubuntu-26.04`
  and `just windows-smoke` on `windows-2025` for pull requests and merge groups
  (`ci.yml:19-50`);
  `docs/ci.md` says the Windows smoke check runs one existing Windows test
  and the full native suite runs at release qualification.
  `.github/workflows/release.yml` runs full qualification on a signed tag:
  Windows x64 `xtask test` on Rust `1.99.1` and `1.84.1`
  (`release.yml:164-213`),
  i686 smoke (`release.yml:215-240`),
  Windows 11 ARM64 (`release.yml:242-270`),
  Application Verifier (`release.yml:272-295`),
  public API (`release.yml:297-328`) and seven proof layers (`release.yml:330-390`).
  `docs/ci.md` says coverage,
  broad stress,
  fuzzing and mutation have no recurring hosted campaign at HEAD.
  `fuzz/` has command-line and environment-block targets only
  (`fuzz/Cargo.toml`),
  and `.rust-mutants.toml` configures mutation testing for the crate.
  No job-object fuzz target was found.
- Source quality:
  `src/lib.rs:2` denies unsafe code at crate level;
  `src/sys.rs` is the single Win32 FFI boundary with `SAFETY` comments
  (`Cargo.toml.orig:69-77` denies `clippy::undocumented_unsafe_blocks`);
  the crate denies `missing_docs`,
  `unreachable_pub`,
  `unsafe_op_in_unsafe_fn`,
  all/pedantic Clippy and additional restriction lints
  (`Cargo.toml.orig:58-77`).
  No generated code or prebuilt artifact was found.

## Maintenance sample

- Sample scope:
  the repository was created 2026-08-02T09:35:52Z,
  so every issue and pull request is within the last 12 months.
  All 19 non-pull-request issues were inspected,
  and the 10 most recently updated pull requests were inspected without cherry-picking,
  plus all 60 pull requests for author concentration.
- Issues:
  19 non-pull-request issues total.
  18 were authored by maintainer `P4suta`
  and one by `renovate[bot]` (`#26` Dependency Dashboard,
  open).
  17 are closed,
  all closed by `P4suta`.
  Open issues are `#26` (bot dependency dashboard,
  updated 2026-12-20) and `#56` `chore: track repository maintenance`
  (maintainer authored,
  updated 2026-10-26).
  The only issue comment is `P4suta`'s own reply on `#44`
  (`2026-10-13T23:46:29Z`) saying the maintainer keeps Rust 1.84 as the MSRV.
  No external bug reports,
  compatibility failures,
  security reports,
  stale unanswered user issues or abandonment comments were found in the 19 issues.
  This is low-signal tracker activity because the project is young and uses issues mostly as maintainer work items.
- Pull requests:
  60 total;
  authors are `P4suta` (33),
  `renovate[bot]` (19),
  `dependabot[bot]` (7) and `p4suta-release-plz[bot]` (1).
  There are no external human contributor pull requests,
  so there are no unreviewed external fixes in this sample.
  The 10 most recently updated are:
  - `#80` `build(deps): update all non-major dependencies`,
    open,
    renovate bot,
    created 2026-12-13,
    updated 2026-12-20;
  - `#19` `chore(release): v0.2.0`,
    open,
    release-plz bot,
    created 2026-09-24,
    updated 2026-12-06,
    with breaking API changes from `0.1.0` to `0.2.0`;
  - `#79`,
    `#78`,
    `#77`,
    `#76`,
    `#75`,
    `#74` are closed renovate changes merged the same day they were updated,
    mostly within minutes,
    mostly with `merged_by` the renovate bot;
  - `#73` is a closed renovate update,
    created 2026-11-15,
    merged 2026-11-23 by `P4suta` after a renovate artifact-update warning;
  - `#68` is a closed renovate Node update,
    created 2026-11-01,
    merged 2026-11-23 by `P4suta`.
  All 10 sampled pull requests have zero reviews;
  their only comments are from `coderabbitai[bot]`,
  plus the renovate artifact warning on `#73`.
  No maintainer review comments appear in the sampled pull requests.
- Commits and concentration:
  the repository commit sample returned 52 commits in its history;
  authors are `Yasunobu` (33),
  `renovate[bot]` (18) and `dependabot[bot]` (1).
  The latest default-branch commit is `953785ebbfc5` from 2026-12-06 by renovate;
  the latest human commit in the sample is `0d9d0ec3f75a` from 2026-11-08 by `Yasunobu`.
  Maintainer concentration is total:
  `P4suta` is the only human author,
  merger,
  reviewer of maintained work,
  and release tagger in the sample.
- Releases and maintenance reachability:
  crates.io has only `0.1.0`,
  published 2026-08-03;
  GitHub has only `v0.1.0`,
  published 2026-08-03;
  `CHANGELOG.md:6-8` has an empty-dated `[Unreleased]` section,
  and the `0.2.0` release pull request `#19` has been open since 2026-09-24.
  Maintenance merges from October through December have not reached a release.
  The `0.2` API on `main` is not published.
- Security handling:
  `SECURITY.md` directs reports through GitHub private vulnerability reporting,
  targets the latest published minor release,
  and says the maintainer acknowledges and investigates reports with no fixed response time.
  No repository or GitHub advisory entry for this crate was found.
- Maintenance view:
  active main-branch dependency upkeep and maintainer code work through October and November,
  with no new published release since the initial `0.1.0`,
  a young repository and one human maintainer.
  These are maintenance concerns,
  not screening hard-gate failures.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed,
  becomes a finalist for the Windows guest validation task,
  with the supervisor or launcher process design change recorded as an open preference for the owner.
- Reason:
  every screening hard gate passes on targeted evidence.
  Category fit passes:
  a Rust library crate a Rust program can depend on,
  with a working Windows job-object implementation.
  Licence passes:
  `MIT OR Apache-2.0` is compatible with `LGPL-3.0-or-later`.
  Source is inspectable and maps the published package to signed tag `v0.1.0`,
  commit `ce8acdc5b276483a2f5c1794d4850d23bef98915`,
  `.cargo_vcs_info.json` and a matching SHA-256;
  there is no build script,
  generated source,
  lifecycle script or prebuilt artifact.
  Platform support passes:
  Windows x64 is the default docs.rs target,
  the crate's CI runs native Windows tests and a Windows x64 smoke check,
  and the job calls are in the `windows-sys` `Win32_System_JobObjects` surface.
  Security boundary is inspectable:
  the crate denies unsafe code outside its single `sys` module,
  cites safety justifications,
  and no advisory entry was found.
  Reproducible validation has an inspectable path through the published crate,
  signed tag and upstream CI.
  H1 and H2 are supported by source:
  `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  creation-time `PROC_THREAD_ATTRIBUTE_JOB_LIST` attachment for spawned children,
  `AssignProcessToJobObject` for an existing `Child`,
  `TerminateJobObject`,
  default child job inheritance and no breakaway limit flags.
  H3 passes at source level:
  the job handle is owned in memory,
  no process number is stored by a shell,
  no shell job-control state changes and no inter-prompt process is kept by the crate.
  H4 passes as above.
  H5 is met only with an explicit design change:
  published `0.1.0` cannot contain the caller itself,
  so a worker-level use needs an extra supervisor or launcher process,
  or a re-exec stage,
  to spawn the worker inside the job.
  That is recorded as an open preference for the owner,
  not treated as a silent fit.
- Counterevidence and limits to carry into validation and scoring:
  - no candidate code ran here;
    host exit and prompt-end kill paths are unverified at runtime;
  - published `0.1.0` cannot assign the caller itself;
    its `Job::assign` takes only `&Child`,
    and it has no current-process handle API;
  - the vet report's commit `953785ebbfc5` is an unreleased 0.2 development tree,
    not the published `0.1.0` package;
    the two differ in MSRV,
    `windows-sys` major version,
    API names and source size;
  - published `0.1.0` `Child::kill` terminates only the root,
    so tree termination depends on terminating the job,
    dropping a `KillTree` child,
    or `wait_with_output` after the root exits;
  - the post-creation `Job::assign(&Child)` path leaves the child outside the
    job until assignment (`docs/adr/0004-job-attachment.md:7-9`);
    the creation-time job-list path avoids that for children the crate spawns;
  - the library supplies no PowerShell pipe watcher,
    host-exit handler or supervisor process;
  - upstream tests do not replay the PowerShell host pipe or host kill,
    and no job-object fuzz target was found;
  - maintenance is thin:
    one initial release,
    one human maintainer,
    a young repository and an unreleased 0.2 API;
  - the commit `953785ebbfc5` PR CI runs only a Windows smoke test;
    the full native suite runs only at release qualification;
  - `windows-spawn` is not in `rust-catalog.toml`,
    so repository adoption needs a catalog entry and `file-enforcer` sync.
- Validation items for the Windows x64 guest task:
  pin either the published `0.1.0` package checksum or the chosen repository revision,
  not the ambiguous current manifest;
  replay the prompt cycle with a kill-on-close job that contains the worker and its descendants,
  including `git` and a child that starts a grandchild;
  verify prompt end by pipe close,
  complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C at the prompt,
  new prompt,
  PowerShell host exit and PowerShell host kill;
  verify the supervisor or re-exec process hypothesis if the owner permits it;
  verify the chosen `Child::kill` or `Job::terminate` path ends the whole tree;
  compare the published `0.1.0` behavior with the `0.2` tree if the owner selects a newer revision.
- Recommendation and score:
  none;
  scoring and ranking wait on finalist validation.
