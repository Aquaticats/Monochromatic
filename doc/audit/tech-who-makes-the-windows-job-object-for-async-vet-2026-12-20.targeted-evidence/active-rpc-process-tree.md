# Targeted source evidence: active-rpc-process-tree

Not final and not approved.
This file records targeted source evidence for one serious alternative from
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
It ran no candidate code and no Windows guest.
Only the project declares work complete (rule `SGO`).
Prepared by the Pi targeted-evidence run for `active-rpc-process-tree` on 2026-12-20;
no second agent checked it.

## Candidate and version

- Candidate:
  `active-rpc-process-tree` `0.1.0`,
  [crates.io](https://crates.io/crates/active-rpc-process-tree/0.1.0),
  source repository [`Active-Official/active-rpc`](https://github.com/Active-Official/active-rpc),
  commit `b474c74a4a9d76745ccf959ecead29eeb1d25872`,
  commit date 2026-12-20T05:01:17-06:00,
  published 2026-11-12T12:50:01Z.
- Crates.io checksum:
  `09e4524348bc753ec1a55537658ebd2357a229fef2fae43d5a911c1e56d225b5`.
- Licence:
  `MIT OR Apache-2.0`,
  from `process-tree/Cargo.toml:7`,
  crates.io metadata,
  and the repository's
  [`LICENSE-MIT`](https://github.com/Active-Official/active-rpc/blob/b474c74a4a9d76745ccf959ecead29eeb1d25872/LICENSE-MIT)
  and
  [`LICENSE-APACHE`](https://github.com/Active-Official/active-rpc/blob/b474c74a4a9d76745ccf959ecead29eeb1d25872/LICENSE-APACHE).
  `LICENSE-MIT` names Copyright 2026 Active Language Team;
  `LICENSE-APACHE` names Copyright 2026 Active Language Team.
- Discovery source and screening ledger entry:
  crates.io query `process tree kill windows`;
  recorded in the report's `active-rpc-process-tree` ledger subsection.
- Source accessed:
  2026-12-20.
  The repository was cloned with `gh repo clone Active-Official/active-rpc <scratch>/active-rpc -- --depth 1`
  under the run's scratch folder,
  which expires;
  every citation gives the upstream repository path and commit.
  The publisher's `.crate` archive was fetched from `static.crates.io`
  and its SHA-256 matched the crates.io checksum.

## Claim and decision relevance

This crate is a Rust library that puts one spawned child and its descendants
in a Windows job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
starts the child suspended,
assigns it before it runs,
resumes it,
and terminates the job explicitly or by closing the handle on drop.
It decides whether the Rust `async-prompt` worker can depend on it directly
as the job owner for the worker and every process the worker starts,
and what extra process or design change that would require.

## Primary URL and section

- Repository tree:
  `https://github.com/Active-Official/active-rpc/tree/b474c74a4a9d76745ccf959ecead29eeb1d25872/process-tree`.
- Files read at that commit:
  `process-tree/Cargo.toml`,
  `process-tree/src/lib.rs`,
  `Cargo.toml`,
  `Cargo.lock`,
  `src/tool.rs`,
  `tests/unit_tests.rs`,
  `.github/workflows/ci.yml`,
  `.github/workflows/release.yml`,
  `STATUS.md`,
  `LICENSE-MIT`,
  `LICENSE-APACHE`.
- Crates.io endpoints read:
  `https://crates.io/api/v1/crates/active-rpc-process-tree`,
  `https://crates.io/api/v1/crates/active-rpc-process-tree/0.1.0`,
  and `https://crates.io/api/v1/crates/active-rpc-process-tree/0.1.0/dependencies`.
- GitHub API reads:
  repository metadata,
  tags,
  releases,
  issues,
  pull requests,
  workflow runs and jobs,
  and the commit named by `.cargo_vcs_info.json`.

## Licence and dependency surface

- Manifest:
  `process-tree/Cargo.toml:1-15` declares `name = "active-rpc-process-tree"`,
  `version = "0.1.0"`,
  `edition = "2021"`,
  `rust-version = "1.88"`,
  `license = "MIT OR Apache-2.0"`,
  `publish = true`,
  and `[lib] name = "active_rpc_process_tree"`,
  `path = "src/lib.rs"`.
- Direct runtime dependencies:

```toml
# Active-Official/active-rpc@b474c74a4a9d:process-tree/Cargo.toml:17-24,26-43
[target.'cfg(unix)'.dependencies]
libc = "0.2"

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.61", features = ["Win32_Foundation", "Win32_Security", "Win32_System_JobObjects", "Win32_System_Threading", "Win32_System_Diagnostics_ToolHelp", "Win32_System_LibraryLoader"] }
```

- On Windows:
  one direct dependency,
  `windows-sys` `^0.61` with the six features listed in the manifest.
  The repository lockfile resolves `windows-sys` `0.61.2`
  (`Cargo.lock:1926-1934`),
  which depends on `windows-link` `0.2.1` (`Cargo.lock:1911-1915`).
- On Unix:
  one direct dependency,
  `libc` `^0.2`.
  The repository lockfile resolves `libc` `0.2.191` (`Cargo.lock:804-807`).
- Optional dependencies:
  none declared.
  Dev dependencies:
  none declared.
- Build scripts,
  proc macros,
  generated code,
  native or prebuilt artifacts,
  or downloaded artifacts:
  none in the crate.
  The crate has no `build.rs` and no generated source.
  All Win32 calls go through `windows-sys` FFI declarations.
- Same-author dependencies:
  none of the direct dependencies is authored by Active-Official or the candidate's authors.
- Published crate contents:
  `active-rpc-process-tree-0.1.0.crate` contains only `Cargo.toml`,
  `Cargo.toml.orig`,
  `Cargo.lock`,
  `.cargo_vcs_info.json`,
  and `src/lib.rs`.
  It ships no README and no licence text file inside the crate archive;
  the licence is declared in the manifest and the repository carries the two licence files.
- Repository catalog facts checked in `~/Monochromatic/rust-catalog.toml`:
  `libc = ">=0.2.191"` at line 92 and `windows = ">=0.101.0"` at line 163.
  No `windows-sys` entry and no `active-rpc-process-tree` entry were found by `rg`.
  `package/async-prompt/cli/Cargo.lock` already contains `libc` `0.2.191` at lines 289-292,
  `windows-sys` `0.61.2` at lines 650-656,
  and `windows-sys` `0.101.0` at lines 659-665.
  Adding the crate to `async-prompt` therefore needs its own catalog entry
  and a `windows-sys` catalog entry under the repository's dependency policy.

## Source ranges and excerpts

### Job creation, kill-on-close and assignment

`prepare_command` sets `CREATE_SUSPENDED` on Windows so the child has not run
before assignment:

```rust
// Active-Official/active-rpc@b474c74a4a9d:process-tree/src/lib.rs:65-80
pub fn prepare_command(command: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // `CREATE_SUSPENDED` (0x00000004): the primary thread starts
        // suspended. Only [`Job::assign_and_resume`] resumes it, after the
        // assignment — a child that never runs cannot have started a
        // grandchild outside the job.
        const CREATE_SUSPENDED: u32 = 0x0000_0004;
        command.creation_flags(CREATE_SUSPENDED);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}
```

`Job::assign_and_resume` is the only job constructor.
It creates an unnamed job with null attributes,
sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
assigns the passed child,
resumes it,
and closes the job handle on setup failure:

```rust
// Active-Official/active-rpc@b474c74a4a9d:process-tree/src/lib.rs:190-244
    pub fn assign_and_resume(child: &std::process::Child) -> std::io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let setup = (|| {
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let set = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION
                        as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if set == 0 {
                    return Err(std::io::Error::last_os_error());
                }
                let assigned = AssignProcessToJobObject(
                    job,
                    child.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE,
                );
                if assigned == 0 {
                    return Err(std::io::Error::last_os_error());
                }
                resume_child_process(child)?;
                Ok(())
            })();
            if let Err(error) = setup {
                let _ = CloseHandle(job);
                return Err(error);
            }
            Ok(Self { handle: job })
        }
    }
```

The excerpt omits only the safety comment at lines 199-209.
The job is created with no breakaway flag:
`info` is zeroed and only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is set
(`process-tree/src/lib.rs:216-217`),
matching the module comment at lines 25-29.
The crate contains no `JOB_OBJECT_LIMIT_BREAKAWAY_OK`,
`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`,
or `PROC_THREAD_ATTRIBUTE_JOB_LIST` use.

Explicit termination calls `TerminateJobObject`:

```rust
// Active-Official/active-rpc@b474c74a4a9d:process-tree/src/lib.rs:255-263
    pub fn terminate(&self) {
        unsafe {
            let _ = windows_sys::Win32::System::JobObjects::TerminateJobObject(self.handle, 1);
        }
    }
```

Drop closes the job handle,
which triggers kill-on-close for members still alive:

```rust
// Active-Official/active-rpc@b474c74a4a9d:process-tree/src/lib.rs:448-459
#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            let _ = windows_sys::Win32::Foundation::CloseHandle(self.handle);
        }
    }
}
```

The resume path resolves `NtResumeProcess` from `ntdll.dll` at runtime with `GetModuleHandleA` and `GetProcAddress`,
caches the function pointer in a `OnceLock`,
and falls back to a system-wide `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD)` thread walk only if the export is absent
(`process-tree/src/lib.rs:289-446`).
A failed `NtResumeProcess` status is returned as an `io::Error`
and is not retried through the fallback
(`process-tree/src/lib.rs:289-307`).

### What it contains: caller itself or only children

- Public API on Windows:
  `prepare_command(&mut Command)` at line 65,
  `Job::assign_and_resume(&Child)` at line 190,
  and `Job::terminate(&self)` at line 255.
  Outside Windows `Job` is a zero-sized stub
  (`process-tree/src/lib.rs:461-472`).
- Unix-only public functions:
  `kill_process_group(pgid)` at line 100 and `kill_pid(pid)` at line 128,
  with stubs outside Unix at lines 144 and 151.
- The crate has no function to assign the caller's own process,
  no `GetCurrentProcess` call,
  no `assign_current_process`,
  no `OpenProcess`,
  and no way to add a second process to an existing job.
  An `rg` for `GetCurrentProcess|assign_current|OpenProcess|PROC_THREAD_ATTRIBUTE_JOB_LIST|CreateProcess`
  in `process-tree/src/lib.rs` matched only the breakaway comments at lines 26-27.
- `Job::assign_and_resume` takes `&std::process::Child`
  and always creates a new job for that one child.
  It can therefore contain a child the caller started,
  and that child's descendants by default inheritance,
  but it cannot contain the calling worker itself.
  The module documentation says the same at lines 1 and 155-164:
  "A Windows job object for a tool child" and "A job object holding one tool child and every descendant it starts."
- The repository's own consumer uses it that way:
  `active-rpc` calls `prepare_command(&mut command)`
  and `Job::assign_and_resume(&child)` around a tool child and around an MCP server child
  (`src/tool.rs:1271,1312` and `src/tool.rs:5486,5509`),
  and kills the tree through the job
  (`src/tool.rs:4826-4848`).
  It does not put the `active-rpc` host process into a job.
- Consequence for `async-prompt`:
  if the worker itself uses this crate as written,
  each child it starts can get its own job,
  but the worker is outside every job and the arrangement is not one job
  containing the worker and every process it starts.
  To place the worker and all its descendants in one job,
  another process must spawn the worker as its child,
  call `prepare_command`,
  spawn it suspended,
  call `Job::assign_and_resume`,
  hold the `Job`,
  and terminate or drop it at prompt end and watch the design's pipe.
  That adds a supervisor or launcher process in front of the worker,
  which the accepted design does not have.
  It is a design change for the owner under H5,
  not something the worker can do with this crate alone.
- Create-to-assignment window:
  the worker child is spawned before `AssignProcessToJobObject`.
  The child is suspended,
  so it cannot start a grandchild before assignment,
  but if the parent process dies between `spawn` and assignment,
  the suspended child is outside the job and remains suspended
  unless some other process finds and kills it.
  The source documents closing the job handle and killing the suspended
  child on an assignment error (`process-tree/src/lib.rs:183-186,238-241`),
  but has no creation-time job-list enrollment
  (`PROC_THREAD_ATTRIBUTE_JOB_LIST`) that closes a parent-crash gap.
  This is the same class of window recorded for `process-wrap` and `processkit`.

## Tests and CI

- Unit tests in `process-tree/src/lib.rs:474-693`:
  seven test functions.
  Non-Windows:
  `the_stub_assigns_and_terminates_without_effect` at line 482,
  `the_signal_stubs_report_false` at line 589.
  Unix:
  `kill_pid_kills_one_process` at line 498,
  `kill_process_group_kills_the_group` at line 529,
  `killing_a_dead_group_or_pid_reports_false` at line 567.
  Windows:
  `a_suspended_child_is_assigned_and_resumed` at line 601 spawns `cmd.exe /C exit 0`,
  assigns and resumes,
  and waits with a bound;
  `assign_and_resume_costs_no_snapshot_tax` at line 636
  runs assign and resume five times and asserts each is under 50 ms;
  `terminate_kills_the_whole_tree` at line 661 starts a batch file that launches a grandchild writing a marker after
  about two seconds,
  waits for the leader,
  calls `job.terminate()`,
  sleeps 2.5 s,
  and asserts the marker does not exist.
- No test in the crate exercises host or supervisor process kill,
  abrupt parent exit between spawn and assignment,
  `Drop` killing the tree,
  or a shell pipe close.
- Repository CI at `.github/workflows/ci.yml`:
  the `gates-windows` job runs on `windows-latest` and runs format,
  clippy with `--all-targets --all-features` and `--no-default-features`,
  `cargo test --locked --all-features`,
  `cargo test --locked --no-default-features`,
  documentation,
  and benchmarks compile.
  `gates-macos` and the Linux `gates` job mirror the same steps.
  The workflow runs root-package Cargo commands.
  The root manifest has no `[workspace]` section and no workflow step names `process-tree` or runs
  `cargo test --manifest-path process-tree/Cargo.toml`,
  so CI compiles and links the path dependency through `active-rpc`
  but does not run the crate's own seven unit tests,
  including its Windows job-object tests.
- The root package has one Windows test that exercises the path indirectly:
  `local_process_timeout_kills_a_hung_child` at `tests/unit_tests.rs:1052-1086`
  creates a `LocalProcess` with a 150 ms timeout and asserts a hung `ping` child times out;
  `src/tool.rs` wraps that child with `prepare_command` and `Job::assign_and_resume`.
- Latest observed CI run on the recorded commit `b474c74a4a9d`:
  run `50616592137` on 2026-12-20,
  conclusion `success`,
  all listed jobs including `gates-windows` completed with conclusion `success`
  (`gates-windows` ran 11:01:27Z to 11:31:35Z).
  Earlier push runs on 2026-12-20 failed before `b474c74a4a9d`;
  two scheduled fuzz runs on `2d2ba3a379b6` also concluded `failure`.
- Fuzzing and mutation:
  the repository has `fuzz/` targets for protocol,
  tools,
  transport and other parsers,
  including `fuzz_tool_process`;
  no fuzz target or `cargo-mutants` configuration targets `active-rpc-process-tree`,
  and no mutation workflow was found.
  The crate's own tests use fixed inputs and one timing assertion;
  no property test covers the job object.
- Test execution by this run:
  none.
  No candidate code,
  Cargo command,
  build,
  test or binary was run.

## Maintenance sample

- Repository metadata read 2026-12-20:
  `Active-Official/active-rpc`,
  created 2026-10-27T10:05:30Z,
  default branch `main`,
  not archived,
  not disabled,
  0 stars,
  0 forks,
  0 open issues,
  pushed 2026-12-20T11:01:22Z.
- Issues and pull requests:
  `GET repos/Active-Official/active-rpc/issues?state=all&sort=updated&direction=desc&per_page=30`
  and the matching pulls query both returned empty arrays,
  so zero issues and zero pull requests exist in the last 12 months and in the repository's history.
  Maintainer comments and actions in the sample:
  none.
  This is zero tracker activity,
  which is low-signal,
  not proof of health.
- Commits:
  the 100 most recent commits returned by the API span 2026-11-12T10:20:23Z to 2026-12-20T11:01:17Z
  and all 100 are authored and committed by `CryptoProperties`.
  The recorded HEAD is `b474c74a4a9d` dated 2026-12-20,
  message `fix(ci): close review findings and stabilize two timing-sensitive tests`.
  Maintainer concentration in the sample is one person.
- Releases and tags:
  the latest GitHub release is `v2.2.0`,
  published 2026-10-31T13:36:33Z;
  tags run from `v1.0.0` to `v2.2.0`.
  No GitHub release exists for `active-rpc-process-tree` `0.1.0`
  or for the root manifest's `2.3.0` version.
- Crates.io:
  the crate has one published version,
  `0.1.0`,
  published 2026-11-12T12:50:01Z,
  not yanked,
  80 downloads at query time.
  `.cargo_vcs_info.json` in the published `.crate` names commit `db128d596ea4ed69e0d9fed2de00bb251962e2fb`,
  dated 2026-11-12T12:49:15Z,
  message
  `Publish-prep: set publish=true on the four RPC helper crates (dir-sync, process-tree, liveness, file-identity) at 0.1.0 - Dave-approved freeze exception 2026-11-12 to unblock the RPC package job`.
  The published `src/lib.rs` is identical to the recorded HEAD `src/lib.rs`
  after stripping CRLF line endings
  (`diff --strip-trailing-cr` produced no difference);
  `process-tree/src/lib.rs` SHA-256 is `5d32426cbb9c95cbf212da2ebecd1566a555bcb99544508cfd189c8d311feed8`,
  and `process-tree/Cargo.toml` SHA-256 is `b4b3c4e47eb9f7da007bf47c5cfd7bfbd2061dc33ed64831be1c1d0be7bb3880`.
- Documentation mismatch observed:
  `STATUS.md:85-89` still lists as a limit that Windows process trees are
  killed leader-first and that a job object is the complete fix needing unsafe FFI,
  although the tracked tree contains this job-object crate and `src/tool.rs` uses it.
- Maintenance assessment from this sample:
  very active commits and green push CI on HEAD,
  single maintainer,
  empty issue tracker and no external pull requests,
  one crate publish,
  no crate-specific release or README,
  and a repository created about two months before this query.
  This is a young,
  single-maintainer project with active commits and low-signal public support activity,
  not an abandoned project.

## What it adds beyond the job object

- Job object only:
  no async runtime,
  no tokio or async dependency,
  no thread runtime beyond what the caller already uses,
  no sandbox or capability restriction,
  no filesystem or network policy,
  no supervisor binary.
- Supervisor process:
  needed if the worker and every process it starts are to be one job.
  The crate cannot enroll the caller,
  so an extra process must spawn the worker as its child and hold the job.
  The worker alone can only put each child it spawns into a separate job,
  leaving the worker outside the job.
- Extra Unix scope:
  the crate also carries Unix `kill_process_group` and `kill_pid` syscalls,
  compile-gated with `cfg(unix)`,
  which are not part of the Windows job-object task.
  On non-Windows `Job` and `prepare_command` are stubs.
- Dependency and repository policy additions:
  `windows-sys` `0.61` on Windows and `libc` `0.2` on Unix;
  both resolved versions already exist in the `async-prompt` lockfile,
  but neither `active-rpc-process-tree` nor `windows-sys` is in `rust-catalog.toml`.
- Native safety boundary:
  one 693-line source file holds all unsafe FFI behind three public safe items;
  every unsafe block carries a safety comment;
  the crate enforces `#![deny(missing_docs)]`.
  It does not forbid unsafe in the crate itself because it is the boundary crate for those calls.

## Screening hard gate outcome

- Category fit:
  pass.
  It is a Rust Cargo library crate with a `[lib]` target,
  published on crates.io,
  so a Rust program can depend on it.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass with a supervisor process holding the job.
  With a supervisor that spawns the worker as its job child,
  the worker and descendants end on `Job::terminate` or on job-handle close through kill-on-close.
  Direct worker-only use leaves the worker outside the job and does not make
  one job for the worker and its descendants.
- H2 one job object containing the worker and every process it starts,
  ending its processes when closed:
  pass only in the supervisor arrangement.
  The job sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  sets no breakaway flag,
  assigns the worker before resume,
  and descendants inherit the job.
  The caller itself cannot be assigned;
  `Job::assign_and_resume` always creates a new job for one child.
- H3 no process number stored by the shell,
  no shell job-control change,
  no inter-prompt process:
  pass with the supervisor holding the per-prompt job.
  The shell starts the supervisor or worker as before;
  no process number is stored for ending;
  no shell job-control state is touched.
- H4 inspectable source,
  licence compatible with `LGPL-3.0-or-later`,
  prebuilt artifact maps to source:
  pass.
  Source is public at the recorded commit;
  licence is `MIT OR Apache-2.0`;
  the published `.crate` checksum matches and its `src/lib.rs` matches the recorded source modulo CRLF;
  no prebuilt artifact is needed.
- H5 accepted design prompt cycle:
  open preference for the owner.
  Using the crate to contain the worker and its descendants requires an extra
  supervisor or launcher process in front of the worker,
  which the accepted design does not have.
  This must be stated to the owner before adoption as a design change,
  not added as a liberty.
  Direct use by the worker for each child avoids a supervisor but fails the
  accepted design's one-job requirement and leaves the worker outside the job.
- High-trust inspectability and security boundary:
  pass at source level.
  The crate touches only Win32 job and process-resume calls on Windows and Unix process-signal syscalls on Unix;
  it opens no network connection,
  reads no credential,
  writes no file,
  and has no build script or lifecycle script.
  The unsafe surface is one source file with documented safety arguments.
- Required platform:
  pass at source level.
  Windows x86-64 uses `windows-sys` `0.61` and its Win32 job APIs;
  CI's `gates-windows` job passed on the recorded commit,
  though the crate's own tests are not invoked by CI.
- Reproducible validation path:
  pass at screening.
  The crate is inspectable source that builds with Cargo,
  has crate unit tests for assignment,
  resume,
  and whole-tree terminate,
  and has a Windows CI job that compiles and exercises a root timeout path.
  The crate's own tests,
  host-kill case,
  supervisor requirement and create-to-assignment window remain for Windows guest validation.

## Outcome and reason

No screening hard gate failed in targeted source evidence.
`active-rpc-process-tree` is hard-gate confirmed at source level and becomes a
finalist for the Windows guest validation task,
not validated,
scored or recommended.
The deciding evidence is that it creates a job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
sets no breakaway flag,
spawns the child suspended and assigns the child before resume,
and terminates the job or closes the handle on drop.
The limit that shapes the design is that its public API takes
`&std::process::Child` and creates a new job for one child:
it cannot contain the caller itself,
so containing the worker and all its descendants in one job requires an extra supervisor or launcher process,
which is recorded as an owner design change under H5.
Items for the Windows guest validation task:
the supervisor arrangement and its pipe-close path,
prompt end and PowerShell host exit or kill,
host kill timing,
the create-to-assignment suspended-orphan window,
and the crate's own Windows tests,
which CI does not run.
Maintenance concerns for later scoring:
single maintainer,
no issue or pull request history,
one publish and no crate-specific release,
and missing catalog entries in this repository.

## Open questions and limits

- No candidate code was executed by this run:
  no build,
  test,
  binary,
  Cargo command or Windows guest run.
  The observed CI result is GitHub's report on the recorded commit,
  not a run performed here.
- No Windows guest validated the supervisor path,
  shell pipe behaviour,
  prompt-end ending,
  PowerShell host kill,
  or nested job behaviour.
- The crate's unit tests exist in source but no CI step runs them;
  whether they pass on Windows x86-64 is unverified.
- The published `.crate` source matches HEAD after CRLF normalization,
  but the `.cargo_vcs_info.json` commit `db128d596ea4` is not the recorded HEAD `b474c74a4a9d`;
  intermediate commits were not inspected for source changes.
- Dependency resolution and transitive licence closure for a minimal build of the crate were not run;
  direct manifest dependencies and the recorded repository lockfile entries were read.
- The repository's default branch and commit history were read through the GitHub API and a depth-one clone;
  full history and branches were not inspected.
- The empty issue and pull-request list is low-signal tracker evidence,
  not proof of maintenance health.
- No second agent or second-vendor reviewer checked this file.
  It is unapproved and non-final.
