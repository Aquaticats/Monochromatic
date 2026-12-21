# Targeted evidence: win-custody 0.1.7

Status:
agent-written targeted source evidence for the Windows job-object vet;
unapproved and non-final.
No candidate code was built,
tested or run;
no score,
ranking or recommendation is given.
Only the project declares work complete (rule `SGO`).

## What was done and checked, and what is open

This record answers the targeted evidence request for `win-custody` only,
as a serious alternative named in `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
It rests on the upstream source at tag `v0.1.7`,
the published crates.io package,
GitHub and crates.io metadata read through their APIs,
and the repository catalog and lockfile.
It does not execute candidate code,
does not edit the vet report,
and does not score or recommend.

Checked:

- the tag,
  commit and published package checksum agree;
- manifest,
  licence files,
  dependency surface and transitive runtime entries;
- source lines that create the job,
  set kill-on-close,
  assign processes,
  terminate the job,
  and launch children inside it;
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
- upstream tests do not exercise `Job::assign_current_process`,
  a grandchild under kill-on-close,
  or the PowerShell host pipe;
- transitive dependency licences were read from registry metadata,
  not from packaged licence texts;
- scoring,
  ranking,
  finalist validation and recommendation remain later work.

## Candidate identity, provenance and access

- Candidate and version:
  `win-custody` `0.1.7`,
  repository `https://github.com/115dkk/Win-Custody.rs`,
  tag `v0.1.7`,
  commit `2715156d844fa3996ab1d00121f55d87210c7e18`.
- Tag and commit:
  `v0.1.7` is an annotated tag object `d4c468da6158987d094a96d280736526b003f952` pointing to that commit.
  The commit is dated 2026-12-20T00:55:23Z.
- Published package:
  crates.io `win-custody` `0.1.7`,
  published 2026-12-20T00:56:27Z,
  checksum `cfa7047ab48b00da23546f909c4572feb8224775afba7ed14570b0c5503f1b9d`.
  The downloaded `.crate` file's SHA-256 is the same value.
- Source mapping:
  `.cargo_vcs_info.json` in the published package names `sha1` `2715156d844fa3996ab1d00121f55d87210c7e18`;
  published `src` and `Cargo.toml.orig` match the tag clone after ignoring
  CRLF line endings (`diff --strip-trailing-cr`,
  exit status 0).
  The published package has no build script and no generated source;
  its only `include_str!` is the README doctest at `src/lib.rs:108-112`.
  The crate is pure Rust calling Win32 through `windows-sys` declarations;
  no prebuilt binary or native artifact ships.
- Origin:
  `README.md:152-157` says the code was first written for MacType Control Center,
  Open Mobile Emulator and UAC Remote Controller,
  where it was distributed under the GPL,
  and the author as copyright holder publishes it at this repository
  under the licences recorded in section `Licence and dependency surface`.
- Repository metadata at access time:
  not archived,
  default branch `main`,
  created 2026-10-02T15:57:13Z,
  pushed 2026-12-20T00:56:59Z,
  open issues count 0,
  no GitHub releases returned for the repository,
  tag list ends at `v0.1.7`.
  GitHub license detection reports `Apache-2.0`;
  the manifest and both licence files declare the dual licence in section
  `Licence and dependency surface`.
- Access date:
  2026-12-20.
- Clone and access method:
  shallow clone at tag `v0.1.7` under the run scratch folder with
  `gh repo clone 115dkk/Win-Custody.rs <scratch>/win-custody -- --depth 1 --branch v0.1.7`.
  The scratch path is not cited as evidence;
  every source citation in this record uses the upstream-relative path at this tag
  and can be recreated from the repository and commit.
  Metadata came from `gh api` and the crates.io API;
  the `.crate` file came from `static.crates.io`.
  All queries completed with exit status 0;
  elapsed times were not measured,
  and no container or VM was used.

## Licence and dependency surface

- Licence:
  manifest `license = "MIT OR Apache-2.0"` (`Cargo.toml:6`);
  `LICENSE-MIT` (`Copyright (c) 2026 115dkk`) and `LICENSE-APACHE`
  are present and included in the package (`Cargo.toml:13`).
  Both are permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence (`package/async-prompt/cli/Cargo.toml:21`).
- Runtime dependency surface:
  one direct dependency,
  Windows-only:
  `windows-sys = { version = "0.61", features = [...] }`
  (`Cargo.toml:19-36`).
  The manifest enables fifteen features,
  including `Win32_System_JobObjects` and `Win32_System_Threading`.
  On non-Windows targets the dependency table does not apply,
  and the crate compiles to an empty library (`src/lib.rs:74`,
  `README.md:139-140`).
- Transitive runtime tree from the published `Cargo.lock`:
  `windows-sys` `0.61.2` (checksum `ae137229...`) depends only on `windows-link` `0.2.1` (checksum `f0805222...`).
  Both carry `MIT OR Apache-2.0` on crates.io;
  none is a same-author package.
- Repository lockfile fit:
  `package/async-prompt/cli/Cargo.lock:637-656` already holds `windows-link` `0.2.1` and `windows-sys` `0.61.2`,
  the exact versions in the published package's lockfile,
  so adopting it resolves its runtime closure to entries already present.
  `win-custody` itself is absent from `rust-catalog.toml`,
  which has `windows = ">=0.101.0"` at line 163 but no `windows-sys` or `win-custody` entry;
  the repository policy requires registry dependencies to come from that
  catalog (`doc/decision/rust-dependency-catalog.md`,
  section `Crate manifests`),
  so adding `win-custody` as a workspace dependency needs a catalog entry
  and `file-enforcer` sync.
- Dev dependency:
  `tempfile = "3"` under Windows dev-dependencies (`Cargo.toml:38-39`),
  resolved to `3.27.0` in the published lockfile;
  it is test-only and not part of the runtime surface.
- Lifecycle,
  native and generated surface:
  no `build.rs`,
  no procedural macro,
  no generated source in the tree,
  no downloaded artifacts at build time,
  and no lifecycle scripts.
  Build provenance is source-only from the public tag,
  matched to the crates.io checksum.

## Job-object source evidence

All behavior in this section rests on upstream source at tag `v0.1.7`;
no invocation of the crate ran.

### Job creation, limits and handle ownership

`Job::create` creates an anonymous job,
applies the extended limits before returning the job,
and wraps the handle in `OwnedHandle`
(`src/job.rs:263-310`).
The kill-on-close limit is set only when the caller requests
`JobLimits::kill_on_close(true)` (`src/job.rs:66-72,198-203`).

```rust
// win-custody@v0.1.7:src/job.rs:198-203
fn to_raw(self) -> JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
    let mut raw = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    let basic = &mut raw.BasicLimitInformation;
    if self.kill_on_close {
        basic.LimitFlags |= JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    }
```

```rust
// win-custody@v0.1.7:src/job.rs:291-309
// SAFETY: the attribute block, when present, and the descriptor it
// points at outlive the call; no name is passed.
let handle = unsafe { CreateJobObjectW(attributes_pointer, null()) };
let job = Self(owned_from_creation(handle)?);
let raw = limits.to_raw();
let set = unsafe {
    SetInformationJobObject(
        job.raw(),
        JobObjectExtendedLimitInformation,
        (&raw as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
        size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
    )
};
if set == 0 {
    return Err(io::Error::last_os_error());
}
Ok(job)
```

`Job` is `pub struct Job(OwnedHandle)` (`src/job.rs:263-266`);
dropping the last owned handle closes it,
which triggers kill-on-close when that limit is set.
`Job` also converts into `OwnedHandle` (`src/job.rs:392-396`).

### Assigning processes, including the caller itself

The crate supports both children created inside the job and the caller itself joining the job.

`Job::assign` opens the general path,
with a doc warning that a process created first and assigned afterwards is outside the job until assignment returns
(`src/job.rs:312-328`):

```rust
// win-custody@v0.1.7:src/job.rs:321-328
pub fn assign(&self, process: &impl AsHandle) -> io::Result<()> {
    let process = process.as_handle().as_raw_handle();
    // SAFETY: both handles are live for the call.
    if unsafe { AssignProcessToJobObject(self.raw(), process) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

`Job::assign_current_process` assigns the calling process itself and keeps
the job handle open for the rest of the process's life by forgetting the `Job` value (`src/job.rs:330-343`).
The current-process handle comes from `GetCurrentProcess`
(`src/handle.rs:56-62`):

```rust
// win-custody@v0.1.7:src/job.rs:330-343
/// Puts the calling process in the job and keeps the job handle open for
/// the rest of its life. With [`JobLimits::kill_on_close`], every
/// descendant then dies with this process, however it ends.
pub fn assign_current_process(self) -> io::Result<()> {
    // SAFETY: the job handle is live; GetCurrentProcess returns a valid
    // pseudo-handle that does not need to be closed.
    if unsafe { AssignProcessToJobObject(self.raw(), current_process()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // The handle must outlive every process in the job, and this process
    // is one of them, so it is deliberately never closed.
    std::mem::forget(self);
    Ok(())
}
```

`Job::terminate` calls `TerminateJobObject` when the caller still holds the `Job` (`src/job.rs:345-352`):

```rust
// win-custody@v0.1.7:src/job.rs:345-352
/// Terminates every process in the job with `exit_code`.
pub fn terminate(&self, exit_code: u32) -> io::Result<()> {
    // SAFETY: the handle is live; the call takes no pointers.
    if unsafe { TerminateJobObject(self.raw(), exit_code) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

Consequence recorded for H1 and H5:
`assign_current_process` consumes the `Job`,
so a self-assigned worker cannot call `Job::terminate` afterwards;
the job handle is deliberately leaked until the worker process exits.
At prompt end the worker can exit after seeing its pipe close,
which closes the kernel job handle and triggers kill-on-close for descendants.
If the worker is killed abruptly,
the kernel closes the handle the same way.
The crate also exposes `AsRawHandle` (`src/job.rs:386-390`),
so a caller could save the raw handle before self-assignment and call Win32 directly,
but that needs its own `windows-sys` dependency and unsafe block.

### Creating children inside the job

`Launch::spawn_in_job` and `Launch::spawn_suspended_in_job`
create the child inside the job through `PROC_THREAD_ATTRIBUTE_JOB_LIST`
(`src/launch.rs:260-280,717-736`),
so the child never exists outside the job:

```rust
// win-custody@v0.1.7:src/launch.rs:271-280
pub fn spawn_suspended_in_job(&mut self, job: &Job) -> io::Result<SuspendedChild> {
    self.create_suspended(Some(job))
}

/// Creates the child inside `job` and lets it run. What that guarantees,
/// and when it fails, is described at
/// [`spawn_suspended_in_job`](Self::spawn_suspended_in_job).
pub fn spawn_in_job(&mut self, job: &Job) -> io::Result<Process> {
    self.spawn_suspended_in_job(job)?.resume()
}
```

```rust
// win-custody@v0.1.7:src/launch.rs:717-736
let job = list._job.as_deref().map(|handle| handle as *const HANDLE);
if let Some(job) = job {
    // SAFETY: the list is initialized; it points to the boxed job
    // handle owned by `list`, and the job borrow keeps that handle
    // open until after CreateProcess and attribute-list deletion.
    let updated = unsafe {
        UpdateProcThreadAttribute(
            list.as_mut_ptr(),
            0,
            PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
            job.cast(),
            size_of::<HANDLE>(),
            null_mut(),
            null(),
        )
    };
    if updated == 0 {
        return Err(io::Error::last_os_error());
    }
}
```

`Launch::spawn` and `Launch::spawn_suspended` do not themselves put a child in a job (`src/launch.rs:248-258`).
Descendants of an already self-assigned process join by default through Windows job inheritance:
the crate sets no breakaway limit flags,
and `JobLimits` only sets kill-on-close,
die-on-unhandled-exception,
active-process,
memory and CPU-time flags (`src/job.rs:198-228`).
The vet report's Microsoft Learn citations confirm default child inheritance
and kill-on-close semantics.

The crate records a create-then-assign window that `0.1.4` fixed:
GHSA-4cxw-9fpf-wwmp,
published 2026-11-16,
low severity,
vulnerable versions `< 0.1.4`,
patched in `0.1.4`;
the changelog entry for `0.1.4` says `spawn_in_job` now uses `PROC_THREAD_ATTRIBUTE_JOB_LIST` (`CHANGELOG.md:63-87`).
Tag `v0.1.7` contains that code.

### Fit to the async-prompt lifecycle

The worker can depend on the crate directly as a Rust library:
it is a Cargo library crate,
`edition = "2021"`,
`rust-version = "1.77"`,
published on crates.io with docs.rs metadata
(`Cargo.toml:1-17`).
No extra supervisor process is required,
and no async runtime is required:
the crate uses only `std` and `windows-sys` on Windows,
and all APIs are synchronous `std::io::Result` calls.
No sandbox is applied unless the caller opts in with `Launch::app_container`
(`src/lib.rs:25-41`,
`README.md:87-100`).

What the program needs for the design's job-object path:

- the worker creates the job with `JobLimits::new().kill_on_close(true)`
  and calls `assign_current_process` before starting any child,
  so the worker and all descendants are in the job;
- the worker watches the prompt pipe the PowerShell hook holds;
  closing the pipe ends the worker,
  and the kernel closing the job handle ends descendants by kill-on-close;
- if the worker is killed abruptly,
  the kernel closes the job handle and kill-on-close ends descendants;
- the worker can use `std::process::Command` for `git` and tool children
  and rely on Windows default job inheritance,
  or use `Launch` for explicit handle lists and creation-time job membership
  where it keeps a `Job` value;
- the PowerShell hook still holds and closes the design's pipe,
  as for the other program-made candidates;
  no extra process,
  no stored process number and no shell job-control change are required (`H3`).

What the crate adds beyond the job object:
a wider Windows custody surface in the same dependency,
namely explicit inherited-handle lists and process launch,
primary tokens and session moves,
SDDL security descriptors and ACL validation,
named pipes and mutexes,
process queries,
and AppContainer profiles.
None of those is required by the job-object path,
and the crate is not confined by default.
The relevant job code is concentrated in `src/job.rs` (471 lines)
and the launch job path in `src/launch.rs` (1,698 lines);
the whole `src` tree is 15 files and 6,300 lines by `wc --lines`,
so the dependency's audited surface is much larger than the job object alone.

## Tests and CI

- CI workflow `.github/workflows/ci.yml`:
  matrix `windows-2022` and `windows-2025` runs `cargo fmt --all -- --check`,
  `cargo clippy --all-targets -- -D warnings`,
  `cargo test --all-targets`,
  `cargo test --doc`
  and `cargo doc --no-deps` (`ci.yml:15-34`);
  MSRV job runs `cargo check --lib` on Rust `1.77` on `windows-2022`
  (`ci.yml:36-42`);
  cross-target job runs clippy for `aarch64-pc-windows-msvc`,
  `i686-pc-windows-msvc`
  and `x86_64-pc-windows-gnu` on `ubuntu-latest` (`ci.yml:44-57`);
  non-Windows job runs `cargo test` and `cargo package --allow-dirty` on `ubuntu-latest` (`ci.yml:59-65`).
  Native tests therefore run on Windows x64 only;
  other targets check compilation or clippy.
- Release workflow `.github/workflows/release.yml`:
  checks manifest and changelog agree,
  runs `cargo test --all-targets` on `windows-2025`,
  publishes through crates.io trusted publishing,
  and tags the commit (`release.yml:38-112`).
- Unit and integration tests:
  `src/job.rs` tests limit round-trip,
  tick conversion
  and zero-limit refusal (`src/job.rs:404-470`);
  `src/launch.rs` tests a kill-on-close child exit code
  (`src/launch.rs:1066-1078`),
  closing the job kills the child (`src/launch.rs:1472-1488`),
  a child created in the job is a member while suspended
  (`src/launch.rs:1540-1553`),
  a full job refuses the child instead of letting it exist outside
  (`src/launch.rs:1555-1567`),
  standard output still arrives in a job child
  (`src/launch.rs:1569-1585`),
  and a child created in a job dies when its parent is killed by `TerminateProcess`
  (`src/launch.rs:1587-1629`).
  CPU-time limit tests also run.
- Test gaps found in the upstream tree:
  no test invokes `Job::assign_current_process`
  (`rg -n 'assign_current_process'` found only the definition and doc at `src/job.rs:330-343`);
  no test launches a grandchild process tree under kill-on-close,
  and no test replays the PowerShell host pipe.
- Fuzzing,
  mutation and coverage:
  no fuzz target,
  mutation configuration,
  property test
  or coverage configuration was found in the tagged tree.
- Source quality:
  crate-level lints deny `unsafe_code`,
  `unsafe_op_in_unsafe_fn`,
  clippy `undocumented_unsafe_blocks`,
  `multiple_unsafe_ops_per_block`
  and `missing_safety_doc`
  (`Cargo.toml:41-50`);
  modules calling Win32 opt back in with `#![allow(unsafe_code)]` beside `SAFETY` comments,
  as recorded in `src/lib.rs:63-72` and the module headers.

## Maintenance sample

- Releases and changelog:
  crates.io has eight non-yanked releases from `0.1.0` on 2026-10-02 through `0.1.7` on 2026-12-20:
  `0.1.1` 2026-10-05,
  `0.1.2` 2026-10-29,
  `0.1.3` 2026-11-12,
  `0.1.4` and `0.1.5` 2026-11-16,
  `0.1.6` 2026-11-20,
  and `0.1.7` 2026-12-20.
  `CHANGELOG.md` carries a dated entry for each version;
  the GitHub releases endpoint returned none,
  while tags exist through `v0.1.7`.
  Last repository push is 2026-12-20T00:56:59Z.
- Issues:
  zero issues exist in any state at access time,
  so there are no open,
  closed,
  stale,
  unanswered,
  compatibility or security issues in the public issue tracker.
  This is low-signal tracker activity,
  not a health claim.
- Security handling:
  `SECURITY.md:3-5` names `@115dkk` as the sole maintainer and security contact for this personal project;
  reports go through GitHub private vulnerability reporting.
  The repository has one published advisory,
  GHSA-4cxw-9fpf-wwmp,
  low severity,
  published 2026-11-16,
  fixed in `0.1.4`;
  no other advisory was returned.
- Pull requests:
  all nineteen pull requests from 2026-10-02 through 2026-12-20 are closed and merged.
  Nearly all were authored by the maintainer `115dkk`,
  many through branches carrying commits authored as `Claude`
  (`#18`/`#19`,
  `#9`/`#10`,
  `#6`/`#7` and others).
  One external contributor,
  `senamakel`,
  opened PR `#5` with two commits on 2026-10-22 for AppContainer launch.
  The maintainer reviewed it requesting changes on 2026-10-25,
  added a second review on 2026-11-05,
  and left a check-in comment the same day;
  the maintainer merged the two commits and finished the fixes in PR `#8` on 2026-11-12.
  Other sampled PRs have zero comments and same-day merge times.
- Maintainer concentration:
  releases,
  merges,
  reviews and security contact are concentrated in `115dkk`;
  no other maintainer organisation or release owner appears in the sample.
- Maintenance view:
  active releases with a very small,
  young project (created 2026-10-02);
  the single external PR received maintainer review and follow-up;
  tracker activity is zero,
  so issue responsiveness cannot be measured;
  no abandonment or succession notice was found.
  These are maintenance concerns,
  not screening hard-gate failures.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed,
  becomes a finalist for the Windows guest validation task.
- Reason:
  every screening hard gate passes on targeted evidence.
  Category fit passes:
  a Rust library crate the Rust worker can depend on,
  with a Windows job-object path.
  Licence passes:
  `MIT OR Apache-2.0` is compatible with `LGPL-3.0-or-later`.
  Source is inspectable and maps to the published package by tag,
  commit,
  `.cargo_vcs_info.json` and matching SHA-256;
  there is no prebuilt artifact,
  build script or generated code.
  Category and platform support pass:
  Windows x64 is the default docs.rs target and CI runs native tests on Windows x64;
  creation-time job enrollment needs Windows 10 or Windows Server 2016,
  and the prototype host in the vet report is Windows Server 2025.
  Security boundary is establishable from source:
  the only published advisory is fixed in this tag,
  and the job,
  assignment and handle paths are small and cited.
  Reproducible validation has an inspectable path through the published crates.io package and upstream CI.
  H1,
  H2,
  H3,
  H4 and H5 are supported by source:
  `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject`,
  `TerminateJobObject`,
  `Job::assign_current_process`,
  creation-time `PROC_THREAD_ATTRIBUTE_JOB_LIST` children,
  default child inheritance,
  no extra supervisor process,
  no async runtime,
  no mandatory sandbox,
  no stored process number and no shell job-control change.
- Counterevidence and limits to carry into validation and scoring:
  - no candidate code ran here;
    host exit and prompt-end kill paths are unverified at runtime;
  - upstream has no test for `assign_current_process`,
    a grandchild tree,
    or the PowerShell host pipe;
  - `assign_current_process` consumes `Job`,
    so explicit `terminate` after self-assignment is unavailable without raw-handle access;
  - solo maintainer,
    young project,
    zero public issues and low review activity on most PRs;
  - one fixed low-severity advisory for `spawn_in_job` before `0.1.4`;
  - the crate carries a much larger Windows API surface than the job object,
    including tokens,
    SDDL,
    pipes,
    mutexes and opt-in AppContainer profiles;
  - `win-custody` is not yet in `rust-catalog.toml`,
    so repository adoption needs a catalog entry and `file-enforcer` sync.
- Validation items for the Windows x64 guest task:
  replay the prompt cycle with the worker self-assigned to a kill-on-close job before spawning children;
  verify the worker and descendants,
  including `git` and a child that starts a grandchild,
  end on prompt end via pipe close,
  on PowerShell host exit,
  and on PowerShell host kill;
  verify normal worker exit closes the job handle and ends descendants;
  verify `Job::assign_current_process` on Windows x64 with the crate's
  published source pinned to this revision and checksum.
- Recommendation and score:
  none;
  scoring and ranking wait on finalist validation.
