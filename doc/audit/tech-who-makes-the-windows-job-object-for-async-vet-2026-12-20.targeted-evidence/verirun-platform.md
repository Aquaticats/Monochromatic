# Targeted source evidence: `verirun-platform` 0.4.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `verirun-platform` `0.4.0`,
  source repository [`david-engelmann/verirun`](https://github.com/david-engelmann/verirun),
  tag `v0.4.0`,
  tag commit `1bdc7b3009628cd7b5819db909ba6798dacb1e93`,
  tag commit date 2026-12-10T12:21:21Z,
  current branch clone commit `68b015c8d5557fd81f2b7eaaa58c788b7b6f5a94`,
  crates.io checksum
  `7be12682f7ed342e89bd3cae21b5a26afc2622cf6817657bf866aa9e2ea3b843`,
  published 2026-12-10T12:22:34Z.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell`,
  `How it is built` and `Not decided`;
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
  2026-12-20T21:15:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository with
  `gh repo clone david-engelmann/verirun <run scratch>/verirun -- --depth 1`;
  confirmed the clone HEAD is commit `68b015c8d5557fd81f2b7eaaa58c788b7b6f5a94`;
  checked GitHub tags and releases for tag `v0.4.0` and commit `1bdc7b3`;
  downloaded the published `.crate` artifact,
  matched its SHA-256 to the crates.io checksum,
  read `.cargo_vcs_info.json`,
  `Cargo.toml.orig` and its `Cargo.lock`,
  and compared the published source files byte for byte with the clone;
  read the crate manifest,
  README,
  `src/lib.rs`,
  `src/unix.rs`,
  `src/windows.rs`,
  tests,
  workspace manifest,
  `docs/ARCHITECTURE.md`,
  `docs/INVARIANTS.md`,
  `SECURITY.md`,
  `CHANGELOG.md`,
  `deny.toml`,
  `rust-toolchain.toml`,
  the consumer `crates/verirun-store/src/runner.rs`,
  and `.github/workflows`;
  queried crates.io and GitHub APIs for version,
  licence,
  owners,
  trust publishing data,
  repository metadata,
  branches,
  tags,
  commits,
  releases,
  issues,
  pull requests,
  workflow runs,
  contributors and security advisories;
  read `rust-catalog.toml`,
  [`rust-dependency-catalog.md`](../../decision/rust-dependency-catalog.md),
  and the `package/async-prompt/cli` manifest and lockfile;
  ran no candidate code,
  build,
  test,
  example,
  script,
  cargo command or Windows guest.
- What is open:
  the supervisor or re-exec process design change is an open preference for the owner;
  every Windows runtime behaviour remains for the Windows guest validation task;
  the spawn-to-assignment escape window,
  the disarm behaviour and the pipe-close lifecycle need guest validation;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Licence and dependency surface

- Licence:
  `crates/verirun-platform/Cargo.toml:5` takes
  `license.workspace = true`;
  `Cargo.toml:7` sets the workspace licence to `MIT OR Apache-2.0`.
  `LICENSE-MIT:1-3` is the MIT text with
  `Copyright (c) 2026 David Engelmann`;
  `LICENSE-APACHE:2-4` is the Apache License 2.0 text.
  The crates.io version record reports `license = "MIT OR Apache-2.0"`.
  GitHub repository metadata reports the detected licence as `Apache-2.0`,
  which reads one of the two files;
  the manifest and both licence files support the dual choice.
  Both licences are permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence for hard constraint H4.
- Library target:
  `crates/verirun-platform/Cargo.toml:1-3` declares package
  `verirun-platform` `0.4.0`;
  the library target is `src/lib.rs`;
  crates.io metadata reports `has_lib: true` and `bin_names: []`.
  A Rust program can depend on it as a Cargo library crate.
  `lib.rs:67-75` re-exports `DirHandle`,
  `ProcessGroup`,
  `rename_replace` and `sync_directory` from `unix` or `windows` according to `cfg`.
  There are no Cargo features (`features: {}` in the crates.io version record),
  no binary target and no procedural macro.
- Direct runtime dependencies from `Cargo.toml:14-18`:
  on `cfg(unix)`,
  `libc = "0.2"`;
  on `cfg(windows)`,
  `windows-sys` `0.61` with features
  `Win32_Foundation`,
  `Win32_Security`,
  `Win32_Storage_FileSystem`,
  `Win32_System_IO`,
  `Win32_System_JobObjects`,
  `Win32_System_Kernel`,
  `Win32_System_Threading`,
  `Wdk_Foundation` and `Wdk_Storage_FileSystem`.
  The `Cargo.toml` has no development dependencies.
- Published crate lockfile:
  the downloaded `.crate` carries `Cargo.lock`.
  Its Windows closure is `windows-sys` `0.61.2` and
  `windows-link` `0.2.1`;
  its Unix closure is `libc` `0.2.191`.
  The repository workspace `Cargo.lock` lists the same versions for
  `verirun-platform` `0.4.0`.
  `package/async-prompt/cli/Cargo.lock` already holds
  `libc` `0.2.191`,
  `windows-sys` `0.61.2`,
  `windows-link` `0.2.1`,
  `windows-sys` `0.101.0` and `windows-link` `0.101.0`.
  That is a lockfile observation;
  no dependency resolution or build was run here for `verirun-platform`.
- Build and artifact surface:
  the repository tree has no `build.rs`,
  no procedure macro,
  no generated source in this crate,
  no prebuilt binary and no lifecycle or download script;
  the source is hand-written Rust in `src/lib.rs`,
  `src/unix.rs` and `src/windows.rs`.
  Native calls come from the `windows-sys` declarations on Windows and
  `libc` on Unix;
  the crate is the workspace's FFI boundary,
  and the other workspace crates forbid unsafe code
  (`README.md:12-14`,
  `docs/ARCHITECTURE.md:51`).
- Repository dependency policy:
  `verirun-platform` is not in `rust-catalog.toml`,
  and `windows-sys` is not in `rust-catalog.toml` either;
  the catalog holds `libc = ">=0.2.191"`
  (`rust-catalog.toml:92`) and `windows = ">=0.101.0"`
  (`rust-catalog.toml:163`),
  and no `verirun-platform` or `windows-sys` entry.
  `package/async-prompt/cli/Cargo.toml` takes dependencies from that catalog,
  and [`rust-dependency-catalog.md`](../../decision/rust-dependency-catalog.md)
  says every registry and git dependency comes from the catalog.
  Choosing `verirun-platform` therefore needs catalog entry work in a later adoption,
  not a source hard-gate failure.
- Same-author packages:
  none identified among the direct dependencies;
  `windows-sys` is Microsoft's and `libc` is the Rust project's.
  The only crates.io owner listed is `david-engelmann`.
- Source quality policy read from the manifests:
  `Cargo.toml:20-21` applies the workspace lints:
  Rust `missing_docs = "deny"`;
  clippy `all`,
  `pedantic` and `nursery` are `deny`,
  with `todo`,
  `unimplemented` and `allow_attributes_without_reason` also `deny`.
  `src/lib.rs:64-65` adds `#![deny(unsafe_op_in_unsafe_fn)]`
  and `#![warn(missing_docs)]`.
  Every `unsafe` block in `src/windows.rs` and `src/unix.rs` carries a
  `SAFETY:` comment and the crate documents its FFI safety boundary.

## Production source: job object creation, kill-on-close and assignment

- Primary URL and section:
  <https://github.com/david-engelmann/verirun/tree/v0.4.0/crates/verirun-platform>;
  source read at clone commit `68b015c8d5557fd81f2b7eaaa58c788b7b6f5a94`,
  whose `crates/verirun-platform` files are byte-identical to the published
  `0.4.0` crate from tag commit `1bdc7b3`.
  The vet report's category screening cited
  `crates/verirun-platform/src/windows.rs:41,100,149,182`;
  those lines are the imports and job calls quoted in this section.
- The crate's module contract states the Windows behaviour:

```rust
// verirun-platform@0.4.0:crates/verirun-platform/src/lib.rs:13-32
//! The contract of [`ProcessGroup`] is the runner's contract.
//! A group is created empty, a freshly spawned child is attached
//! to it, `terminate` ends every process in the group, and
//! dropping the group terminates any member still running,
//! unless the group was disarmed first. A caller that has
//! reaped the leader and sent any termination it intends
//! disarms the group before any wait that could outlast the
//! group itself, because the Unix group is named by a number
//! the system can hand to a new group once this one is empty,
//! while the Windows job is named by its handle and cannot be
//! confused with another job. An abandoned group that was
//! never disarmed keeps the drop termination. On
//! Unix `terminate` signals the negative process-group id directly
//! through `libc::kill` with `SIGKILL`. On Windows the job is
//! created with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, so explicit
//! termination and handle close both end every member of a
//! group that was never disarmed. A process
//! that escapes its group, by creating its own session on Unix, is
//! beyond the group's reach; the runner's drain grace bounds what
//! that costs.
```

- Job creation and kill-on-close:
  `src/windows.rs:179-215` creates an unnamed job with
  `CreateJobObjectW(null, null)`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through
  `SetInformationJobObject` with `JobObjectExtendedLimitInformation`,
  and closes the handle and returns the OS error if configuration fails.
  No breakaway or other job limit is set;
  the zeroed structure has only the kill-on-close flag set.

```rust
// verirun-platform@0.4.0:crates/verirun-platform/src/windows.rs:179-214
fn create_job() -> io::Result<HANDLE> {
    // SAFETY: both pointers are null, which the API accepts as
    // default security attributes and an unnamed job.
    let job = unsafe { CreateJobObjectW(core::ptr::null(), core::ptr::null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: every field of the information structure is plain
    // data with no invalid bit patterns, so the zeroed value is
    // a valid starting point whose only set field is the limit
    // flag below.
    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { core::mem::zeroed() };
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let size = u32::try_from(core::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
        .map_err(|_| io::Error::other("the job information structure exceeds a u32 size"))?;
    // SAFETY: `job` is a live job object handle, `info` points
    // to a valid structure of the stated size, and the API reads
    // it synchronously during the call.
    let configured = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            core::ptr::addr_of!(info).cast::<c_void>(),
            size,
        )
    };
    if configured == 0 {
        let source = io::Error::last_os_error();
        // SAFETY: `job` is a live job object handle owned by
        // this function, and this is its last use.
        unsafe {
            CloseHandle(job);
        }
        return Err(source);
    }
    Ok(job)
}
```

- Assignment:
  `ProcessGroup::attach` takes `&mut self` and `child: &Child`,
  creates the job on the first call and reuses it on later calls,
  then calls `AssignProcessToJobObject(job, child.as_raw_handle())`
  and returns `io::Error::last_os_error()` on failure.
  The job is therefore shared by every child attached to one group;
  the child handle comes from `std::process::Child`.

```rust
// verirun-platform@0.4.0:crates/verirun-platform/src/windows.rs:88-105
    pub fn attach(&mut self, child: &Child) -> io::Result<()> {
        let job = if let Some(job) = self.job {
            job
        } else {
            let created = create_job()?;
            self.job = Some(created);
            created
        };
        // SAFETY: `job` is a live job object handle owned by
        // this group, and the child's handle is valid while the
        // child is alive, which the caller guarantees by keeping
        // the child across this call.
        let assigned = unsafe { AssignProcessToJobObject(job, child.as_raw_handle()) };
        if assigned == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
```

- Termination,
  drop and disarm:
  `ProcessGroup::terminate` calls `TerminateJobObject(job, 1)`
  and ignores the returned `BOOL`;
  it returns `()` and reports no error.
  `Drop` calls `CloseHandle(job)`;
  with kill-on-close still armed,
  closing the last handle terminates every associated process and child job,
  as cited from Microsoft Learn in the vet report.
  `ProcessGroup::disarm` writes limit flags `0` through
  `SetInformationJobObject` and ignores the result;
  after a successful disarm,
  dropping the handle no longer triggers kill-on-close.
  The crate documents that clearing is best effort and a failure leaves the
  armed behaviour in place.

```rust
// verirun-platform@0.4.0:crates/verirun-platform/src/windows.rs:115-152
    pub fn disarm(&mut self) {
        if let Some(job) = self.job {
            // SAFETY: every field of the information structure
            // is plain data with no invalid bit patterns, so the
            // zeroed value is valid, and its zeroed limit flags
            // are exactly the cleared state this call installs.
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { core::mem::zeroed() };
            info.BasicLimitInformation.LimitFlags = 0;
            if let Ok(size) =
                u32::try_from(core::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
            {
                // SAFETY: `job` is a live job object handle owned
                // by this group, `info` points to a valid
                // structure of the stated size, and the API reads
                // it synchronously during the call.
                let _ = unsafe {
                    SetInformationJobObject(
                        job,
                        JobObjectExtendedLimitInformation,
                        core::ptr::addr_of!(info).cast::<c_void>(),
                        size,
                    )
                };
            }
        }
    }

    /// Terminates every process in the job. Does nothing when no
    /// child was ever attached.
    pub fn terminate(&self) {
        if let Some(job) = self.job {
            // SAFETY: `job` is a live job object handle owned by
            // this group.
            unsafe {
                TerminateJobObject(job, 1);
            }
        }
    }
```

```rust
// verirun-platform@0.4.0:crates/verirun-platform/src/windows.rs:161-174
impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            // SAFETY: `job` is a live job object handle owned by
            // this group, and this is its last use. Closing the
            // last handle of a job configured with kill on job
            // close terminates any member still running, unless
            // the group was disarmed first.
            unsafe {
                CloseHandle(job);
            }
        }
    }
}
```

- Can it contain the caller itself:
  no.
  The only process-assignment method is `attach(&mut self, child: &Child)`;
  the crate has no `GetCurrentProcess` call,
  no current-process assignment method,
  no adopt-existing-process method,
  no raw-handle assignment method and no creation-time job enrollment.
  A search of the clone for `GetCurrentProcess`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `STARTUPINFOEX`,
  `CREATE_SUSPENDED`,
  `JOB_OBJECT_LIMIT_BREAKAWAY` and `SILENT_BREAKAWAY` found none of them in
  this crate.
  It does not spawn any child itself either;
  the caller spawns a `std::process::Child` and passes it to `attach`.
  It can therefore contain only child processes the caller has already spawned,
  never the already-running caller.
- The spawn-to-assignment escape window:
  the struct documentation states assignment happens immediately after the
  spawn and that a process the child spawns in the interval before assignment
  inherits no job membership and could escape.
  `attach` accepts an already-spawned `&Child`;
  there is no suspended start and no resume helper in the crate.
  The crate's own runner shows the same order:
  `crates/verirun-store/src/runner.rs:291` calls `command.spawn()`,
  and `crates/verirun-store/src/runner.rs:301` calls `group_child`,
  which at `runner.rs:1037-1038` creates `ProcessGroup::new()` and calls
  `group.attach(child)`.
  The runner treats an attach failure as a spawn failure by killing and reaping
  the child (`runner.rs:1038-1044`).

```rust
// verirun-platform@0.4.0:crates/verirun-platform/src/windows.rs:48-58
/// A Windows job object holding one task's process tree.
///
/// The job is created at the first attach, configured with kill
/// on job close before any process joins it, and closed on drop,
/// which ends any member still running unless the group was
/// disarmed first. Assignment happens
/// immediately after the spawn; a process the child spawns in
/// the interval before assignment inherits no job membership and
/// could escape, the same class of window the Unix group has
/// always had with session creation, and bounded the same way,
/// by the runner's drain grace.
```

- Public API of the job object:
  `ProcessGroup::new()` is `const fn` and creates an empty group with no job;
  `attach(&mut self, &Child) -> io::Result<()>`,
  `disarm(&mut self)` and `terminate(&self)` are the only process methods.
  `Default` is implemented for `ProcessGroup`.
  The type is `Send` with a safety argument at `src/windows.rs:64-69`
  and is not declared `Sync`.
  On Unix `ProcessGroup` has the same method names
  (`src/unix.rs:29-91`),
  recording the child's process id and calling
  `libc::kill(-pid, SIGKILL)` on terminate and drop.
  The crate also exposes `DirHandle` (`open_root`,
  `open_dir`,
  `open_file`),
  `rename_replace`,
  `sync_directory` and `TraversalError`;
  those are filesystem primitives unrelated to the job object.

## Library use and fit to the accepted design

- A program can depend on it as a Rust Cargo library crate.
  `Cargo.toml:1-18` declares package `verirun-platform` `0.4.0`,
  edition 2024 (`Cargo.toml:4`,
  `Cargo.toml:5`),
  Rust 1.88 minimum
  (`Cargo.toml:6`,
  `Cargo.toml:8`),
  with a library target at `src/lib.rs`.
  The public API is safe and documented;
  the caller needs no `unsafe` code and no C compiler or tool beyond Cargo.
  The crate has no async API and no tokio dependency;
  `ProcessGroup` is synchronous and can be used from std code or a worker
  thread.
- The accepted design starts the worker itself as a .NET `Process` from the
  PowerShell hook.
  The worker cannot use `verirun-platform` to put itself in a job,
  because the crate attaches only a `std::process::Child` the caller spawned.
  If the worker used it for each tool child it starts,
  the worker itself would stay outside the job;
  that does not meet H2's one job object containing the worker and every
  process it starts.
- To meet H2 with `verirun-platform`,
  `async-prompt` needs an extra supervisor or re-exec process:
  the hook-started process spawns the worker as a child,
  attaches it to a `ProcessGroup`,
  holds the group armed,
  and watches the design's pipe.
  The worker and its descendants then inherit the job.
  On pipe close at prompt end or PowerShell host exit,
  the supervisor must terminate the job or drop the group and exit.
  If the supervisor is killed abruptly,
  its job handle closes and kill-on-close ends the worker and descendants.
- That extra supervisor process is a design change the accepted design does
  not have.
  Under H5 it is recorded here as an open preference for the owner,
  not added silently.
  The vet report treats the same supervisor requirement for `process-wrap`,
  `command-group` and `processkit` as an open preference and finalist item,
  not as a screening hard-gate failure.
- The start-to-assignment race is wider than a suspended-start crash window:
  `attach` takes an already-running child and the crate has no suspended
  spawn or resume path.
  A child that spawns a descendant in the interval before assignment can
  escape the job;
  this is recorded as a validation and scoring item under H1 and H2,
  matching how the vet report treats the same race for the PowerShell hook
  prototype and `process-wrap` issue 74.
- `disarm` clears kill-on-close:
  the worker or supervisor must keep the group armed until prompt end or host
  exit and must not call `disarm` before the job's work is done.
  When the group is dropped armed,
  the drop also kills the worker child if it
  is still assigned.
- Fit on H3:
  the crate stores no process number in the shell,
  changes no shell job control and keeps no process between prompts;
  a supervisor exists only while its prompt's worker runs if the program
  drops its group and exits at prompt end.
- Fit on H4:
  source is inspectable,
  the licence is compatible,
  and the published artifact maps to the pinned source commit.
- What it adds beyond the job object:
  no supervisor process of its own (it spawns nothing,
  though using it for the
  worker requires the supervisor or re-exec process described above);
  no async runtime (no tokio or executor dependency);
  no sandbox,
  filesystem confinement,
  network restriction or token boundary
  (`SECURITY.md` says verirun is not a kernel-level sandbox);
  no pipe watcher,
  output reader or background thread;
  no shell change beyond the program already needing a job handle and pipe watch.
  It does add the crate's other OS primitives and FFI:
  `DirHandle` handle-relative traversal,
  `rename_replace`,
  `sync_directory`,
  and the `windows-sys` features for Storage_FileSystem,
  System_IO,
  System_Kernel,
  Wdk_Foundation and Wdk_Storage_FileSystem,
  all compiled unconditionally on Windows because the crate has no features.
  The consumer takes the crate's `unsafe` FFI boundary and its whole source
  to get the job object.

## Provenance, tests and CI

- Repository:
  <https://github.com/david-engelmann/verirun>,
  created 2026-11-12T20:43:38Z,
  default branch `main`,
  not archived,
  disabled or a fork,
  pushed 2026-12-20T21:06:16Z,
  2 stars,
  0 forks,
  0 open non-PR issues,
  and GitHub reports one open issue count field that is the open dependabot
  pull request 360.
- Version and tag:
  tag `v0.4.0` points at commit
  `1bdc7b3009628cd7b5819db909ba6798dacb1e93`,
  dated 2026-12-10T12:21:21Z,
  subject `chore(release): bump verirun to v0.4.0 (#364)`.
  GitHub release `v0.4.0` was published 2026-12-10T12:30:41Z.
  The clone used for this record is the default branch at commit
  `68b015c8d5557fd81f2b7eaaa58c788b7b6f5a94`,
  dated 2026-12-20T21:06:16Z,
  subject `Perfection 9, slice 1: the host page renders honestly (#395)`.
  The GitHub compare API reports that commit is ahead of tag commit `1bdc7b3`
  by 16 commits,
  and no file under `crates/verirun-platform` changed in those commits.
- Published artifact and source-to-artifact mapping:
  downloaded
  `https://crates.io/api/v1/crates/verirun-platform/0.4.0/download`
  into the run scratch;
  its SHA-256 is
  `7be12682f7ed342e89bd3cae21b5a26afc2622cf6817657bf866aa9e2ea3b843`,
  matching the crates.io version checksum.
  Its `.cargo_vcs_info.json` names git sha1
  `1bdc7b3009628cd7b5819db909ba6798dacb1e93`
  and path in VCS `crates/verirun-platform`.
  crates.io `trustpub_data` for `0.4.0` records provider `github`,
  repository `david-engelmann/verirun`,
  run id `48544722577`,
  and sha `1bdc7b3009628cd7b5819db909ba6798dacb1e93`.
  The published `Cargo.toml.orig`,
  `README.md`,
  `src/lib.rs`,
  `src/unix.rs`,
  `src/windows.rs`,
  `tests/traversal.rs` and `tests/directory_sync.rs`
  are byte-identical to the files at clone commit `68b015c`.
  The packaged `Cargo.toml` is Cargo's normalized copy and matches
  `Cargo.toml.orig` in package fields.
  Source file SHA-256 values at the clone:
  `src/windows.rs`
  `af9f5d41da709035550415fc51203feb4dc60a0b645fd13ef37919c890f86f78`,
  `src/lib.rs`
  `abacbd4b7d86d06ee641d16ca947f4745591faa20b33474ec10de56eead4cdc3`,
  `Cargo.toml`
  `034c36adb436df4af7d2de8cd849665cebb482dae64a37e5d4b3eed3b0992b3d`,
  `src/unix.rs`
  `1a6486eff0bc3ebe899a2f34739e9c667af89de8049eef1560644bfd31c66045`,
  `README.md`
  `313ac11c6b848b5a5be46adb6b29f009c7f7fb20dc98eaff304b7c1668f8786b`,
  `tests/traversal.rs`
  `b34eed853a958a2248f79d8aeaf28028d3e99bf5597536df031a6302468cdb7b`
  and `tests/directory_sync.rs`
  `b8d0a084bb898f32f6adb5d51fe54c40f3a4901b3ee116ab8c1a2a5ed9b9b5fc`.
- Publish workflow:
  `.github/workflows/publish.yml` triggers on tags `v[0-9]+.[0-9]+.[0-9]+`
  and on workflow dispatch;
  the `package` job verifies crate and Python version parity;
  the `publish` job uses `id-token: write` and
  `rust-lang/crates-io-auth-action` for crates.io OIDC trusted publishing
  when no secret token is set,
  then publishes `verirun-platform`,
  `verirun-core`,
  `verirun-store` and `verirun-cli` with `cargo publish -p <crate> --locked`
  (`publish.yml:120-201`).
  Release `v0.4.0` trust data names the tag commit above.
  The created crate archive contains no build script or prebuilt artifact,
  and the checksum and `.cargo_vcs_info.json` map it to the inspected source.
- Tests read:
  `crates/verirun-platform/tests/traversal.rs` has the Windows process-group
  tests `dropping_process_group_terminates_background_members` at lines 200-240
  and `disarmed_process_group_drop_leaves_background_members` at lines 297-340.
  Both spawn `powershell.exe` with `Start-Process -WindowStyle Hidden
  powershell.exe` to create a background grandchild,
  call `group.attach(&child)`,
  let the leader exit,
  and then drop the group;
  the armed case requires the grandchild's marker file never to appear within
  `MEMBER_MARKER_WINDOW_SECS`,
  which is 15 seconds on native Windows and 240 seconds on aarch64
  (`traversal.rs:242-255`),
  and the disarm case requires the marker to appear after `disarm()` and drop.
  The tests cover kill-on-close on drop and the disarm clearing path.
  No test in `crates/verirun-platform` calls `ProcessGroup::terminate` directly;
  `rg` finds `terminate` only in `src/unix.rs` and `src/windows.rs`.
  The timeout path is covered indirectly by the `verirun-store` runner suite:
  `docs/INVARIANTS.md:399` maps `INV-RUN-4` to
  `traversal::dropping_process_group_terminates_background_members`,
  `runner_timeout::fault_timeout_kills_and_reaps`,
  `runner_timeout::fault_timeout_under_pipe_flood`,
  `runner_timeout::fault_max_safe_integer_timeout_does_not_overflow`
  and `runner_portable::timeout_kills_the_whole_tree`;
  the last has a Windows `start /B ping -n 30 127.0.0.1` grandchild script
  at `crates/verirun-store/tests/runner_portable.rs:525-528`.
  The crate's own tests do not cover abrupt parent kill,
  pipe close,
  a PowerShell host kill or `terminate` return handling.
- CI read:
  `.github/workflows/ci.yml` triggers on push to `main`,
  pull request and merge group (`ci.yml:10-14`);
  jobs run on `ubuntu-latest` for `rust`,
  `macos-latest` for `macos`,
  `ubuntu-latest` at Rust 1.88 for `msrv`,
  `windows-latest` for `windows`,
  `windows-11-arm` for `windows-arm64`,
  and `ubuntu-latest` for `audit`,
  `deny` and `python-floor`.
  On both Windows jobs it runs
  `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`,
  `cargo test --workspace --all-features --locked --no-fail-fast`,
  `cargo doc --workspace --all-features --no-deps --locked`,
  examples and benchmark smoke tests (`ci.yml:346-452`).
  The `audit` job runs `cargo audit`;
  the `deny` job runs `cargo deny check` with `deny.toml` allowing only
  `MIT` and `Apache-2.0`,
  denying yanked crates,
  duplicate versions,
  wildcards and unknown registries or git sources (`deny.toml`).
  The latest workflow runs at clone commit `68b015c` reported
  `ci`,
  `docs` and `Push on main` with conclusion `success`.
  `stress.yml` runs the full suite at 100,000 property cases and repeats the
  store pipe stress test on `ubuntu-latest` on a weekly schedule;
  it does not run Windows.
  The workspace `fuzz/` targets cover `bundle_parse`,
  `canonical_json`,
  `dag_spec` and `manifest_parse`;
  a search for verirun-platform or `ProcessGroup` in `fuzz/` found no target.
  A search across `.github`,
  `Cargo.toml` and `Makefile` found no coverage
  configuration,
  mutation configuration or published coverage report.
- Test execution by this run:
  none.
  No candidate code,
  build,
  test,
  example,
  fuzz target or benchmark was run.

## Maintenance audit

- Tracker:
  `gh api search/issues?q=repo:david-engelmann/verirun+is:issue` returned
  `total_count: 0` and no items;
  the issues API returned only pull-request rows.
  The repository has no non-PR issue history,
  so there are no issue comments,
  labels,
  triage actions or stale unanswered bug reports to classify.
  Zero tracker issues is low-signal evidence,
  not proof of health.
- Pull requests sampled:
  the most recently updated pull requests at access were
  `#395`,
  `#396`,
  `#393`,
  `#394`,
  `#391`,
  `#392`,
  `#389`,
  `#390`,
  `#387` and `#388`;
  human-authored ones are by `david-engelmann`
  (`#395`,
  `#393`,
  `#391`,
  `#389`,
  `#387`),
  and the alternating ones are draft `trunk-merge/pr-N/...` preparation rows
  opened and closed by `trunk-io[bot]` for the same change.
  Every sampled human PR has `review_comments: 0`,
  two issue comments,
  and was merged by `trunk-io[bot]` after the author posted `/trunk merge`;
  the two comments are the bot's merge-queue notice and status line plus the
  author's merge command,
  not a reviewer comment.
  Merge latency from `/trunk merge` to merge is roughly half an hour to an
  hour:
  for example `#395` was created 19:14:40Z,
  submitted 20:32:29Z and merged 21:06:16Z;
  `#393` was created 17:00:30Z,
  submitted 18:27:52Z and merged 19:00:19Z;
  `#389` was created 11:31:42Z,
  submitted 12:20:16Z and merged 12:53:05Z.
  No external human pull request or review appears in that sample.
- Release-related pull requests and Dependabot:
  `#364` (`chore(release): prepare v0.4.0`) was merged by `david-engelmann`
  on 2026-12-10 after 37 minutes;
  `#363` (`feat(p1): ...`) was merged by `david-engelmann` in about 76 minutes.
  Dependabot PR `#356` (`Bump windows-sys from 0.61.2 to 0.101.0`) was closed
  unmerged on 2026-12-08 with the comment
  `Looks like windows-sys is no longer being updated by Dependabot, so this is no longer needed.`
  Dependabot PR `#360` (`Bump taiki-e/install-action from 2.90.14 to 2.90.16`)
  remains open at access.
- Commits and maintainer concentration:
  the GitHub contributors API lists only `david-engelmann` with 204
  contributions;
  the sampled recent commits from 2026-12-03 to 2026-12-20 are all authored by
  `david-engelmann`;
  the only crates.io owner is `david-engelmann`.
  The maintainer concentration is one person,
  with `trunk-io[bot]` operating the merge queue and `dependabot[bot]` opening
  dependency updates.
- Releases and maintenance reaching releases:
  GitHub releases run from `v0.1.0` on 2026-11-17 through `v0.4.0` on
  2026-12-10;
  the changelog records every release,
  including `0.2.1` process-group disarm hardening,
  `0.2.4` Windows durability and platform completeness,
  and `0.4.0` features.
  The last default-branch push is 2026-12-20,
  ten days after `v0.4.0`;
  the commits after `v0.4.0` are documentation,
  playground,
  bundle and test work in other crates.
  The sampled maintenance merges land on `main`,
  and releases are cut from tags with the publish workflow.
- Stale bugs,
  compatibility failures,
  security reports and abandonment:
  no non-PR issue exists to be stale;
  GitHub security advisories API returned none;
  `SECURITY.md` describes the threat model and private reporting,
  and no abandonment comment was found in the sampled pull requests.
  `README.md` and the docs name `verirun` as a deterministic runner,
  not an abandoned project.
- Classification:
  active releases with a very young repository,
  a single maintainer,
  merge-queue-driven self-merges,
  no human review comments in the sample,
  and zero non-PR issues.
  This is low-signal tracker activity evaluated through source,
  published artifact,
  release provenance and CI;
  the review absence and single maintainer are maintenance concerns for later
  scoring,
  not a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for
  the later Windows guest validation task,
  with the supervisor or re-exec process design change recorded as an open
  preference for the owner.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is a Rust Cargo library crate whose Windows backend creates a Windows job
  object with kill-on-close and assigns a caller-spawned child process.
- Licence and repository policy:
  pass at H4.
  The dual MIT or Apache-2.0 licence is compatible with
  `LGPL-3.0-or-later`;
  the published artifact maps to tag commit `1bdc7b3` and the inspected source;
  catalog entries are adoption work,
  not a licence or provenance failure.
- Source and security inspectability:
  pass.
  The whole implementation is readable Rust with documented `unsafe` calls,
  no build script,
  no network or credential boundary and no prebuilt binary.
  `terminate` does not check the API result and `disarm` is best effort;
  an attach failure leaves the created job in the group to be closed on drop;
  the source documents these behaviours.
  No security defect was found in the read source.
- Required platform and reproducible validation path:
  pass at screening and source evidence.
  Windows is an explicit target with `windows-sys` calls;
  CI runs the workspace tests on `windows-latest` and `windows-11-arm`;
  the crate supplies Windows job-object tests for drop and disarm.
  Windows x86-64 runtime behaviour remains unverified until the guest
  validation task.
- Constraints H1 and H2:
  the source provides one job per `ProcessGroup`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` before joining the first child,
  assigns caller-spawned children through `AssignProcessToJobObject`,
  calls `TerminateJobObject` on terminate and closes the job handle on drop,
  and sets no breakaway flags.
  It can contain only children the caller has spawned,
  never the caller itself,
  so meeting H2 for the worker requires the extra supervisor or re-exec process.
  The attach-after-spawn window leaves a running child able to create an
  escaped descendant before assignment;
  the crate documents that window and provides no suspended start or resume.
  Both are validation and scoring items under H1 and H2,
  matching how the vet report treats the same race for the PowerShell hook
  prototype and `process-wrap` issue 74.
- Constraint H3:
  no shell process number is stored,
  no shell job control changes and no process is kept between prompts.
- Constraint H5:
  the extra supervisor or re-exec process is stated here as a design change for
  the owner and remains an open preference;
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
  measure and decide the attach-after-spawn escape window;
  confirm the pipe-close path with a supervisor holding the group armed;
  confirm the disarm and terminate behaviour through the runner tests.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence record

- Candidate and exact version:
  `verirun-platform` `0.4.0` at repository tag `v0.4.0`,
  tag commit `1bdc7b3009628cd7b5819db909ba6798dacb1e93`,
  clone commit `68b015c8d5557fd81f2b7eaaa58c788b7b6f5a94`,
  with crates.io checksum
  `7be12682f7ed342e89bd3cae21b5a26afc2622cf6817657bf866aa9e2ea3b843`.
- Claim and decision relevance:
  targeted source evidence for whether the candidate can own the Windows job
  object for the `async-prompt` worker under H1 to H5;
  confirms hard gates and records the supervisor-process design change,
  the child-only containment and the attach-after-spawn window.
- Gate and status:
  hard-gate confirmed and finalist;
  licence,
  provenance,
  inspectability,
  category fit,
  required platform and
  reproducible validation path pass;
  security boundary is readable and documented;
  H1 and H2 are pending Windows guest validation at the runtime boundary,
  with no source-level hard failure;
  H5 is an open owner preference because a supervisor or re-exec process is
  required;
  not validated,
  scored or recommended.
- Primary URL,
  section and access date:
  <https://github.com/david-engelmann/verirun/tree/v0.4.0/crates/verirun-platform>,
  `crates/verirun-platform/Cargo.toml`,
  `src/lib.rs`,
  `src/unix.rs`,
  `src/windows.rs`,
  `README.md`,
  `tests/traversal.rs`,
  `tests/directory_sync.rs`,
  `Cargo.lock`,
  `docs/ARCHITECTURE.md`,
  `docs/INVARIANTS.md`,
  `SECURITY.md`,
  `CHANGELOG.md`,
  `deny.toml`,
  `rust-toolchain.toml`,
  `.github/workflows/ci.yml`,
  `.github/workflows/publish.yml`,
  `.github/workflows/stress.yml`
  and `crates/verirun-store/src/runner.rs`;
  <https://crates.io/crates/verirun-platform/0.4.0>;
  GitHub repository,
  tags,
  releases,
  compare,
  commits,
  contributors,
  issues,
  pulls,
  issue comments,
  workflow runs and security advisories APIs;
  accessed 2026-12-20.
- Clone path and revision:
  cloned from `david-engelmann/verirun` under the run's scratch folder with
  `gh repo clone david-engelmann/verirun <run scratch>/verirun -- --depth 1`;
  the scratch path is not cited as evidence because it expires;
  the clone resolved to commit
  `68b015c8d5557fd81f2b7eaaa58c788b7b6f5a94`;
  the published crate maps to tag commit
  `1bdc7b3009628cd7b5819db909ba6798dacb1e93`;
  the inspected crate source files are byte-identical between the clone and
  the published `.crate`;
  file checksums are listed in section `Provenance, tests and CI`.
- Source ranges and excerpts:
  `src/lib.rs:13-32` for the `ProcessGroup` contract and `lib.rs:64-75` for
  crate lints and exports;
  `src/windows.rs:40-44` for the `windows-sys` job imports;
  `src/windows.rs:48-58` for the job and escape-window contract;
  `src/windows.rs:88-105` for `attach` and `AssignProcessToJobObject`;
  `src/windows.rs:115-152` for `disarm` and `terminate`;
  `src/windows.rs:161-174` for `Drop` and `CloseHandle`;
  `src/windows.rs:179-215` for `create_job`,
  `CreateJobObjectW` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  `Cargo.toml:1-21` for package,
  licence,
  dependencies and lints.
- Exact commands run:
  `systemd-run --user --scope --slice=agent-work.slice
  --expand-environment=no --property=TasksMax=64
  --property=MemoryMax=1G --property=CPUQuota=50%
  --property=RuntimeMaxSec=60 -- gh repo clone david-engelmann/verirun
  <run scratch>/verirun -- --depth 1`;
  `git -C <run scratch>/verirun log -1 --format='%H%n%cI%n%aI%n%s'`;
  `curl --silent --show-error --user-agent 'monochromatic-vet'
  https://crates.io/api/v1/crates/verirun-platform`;
  `curl --silent --show-error --user-agent 'monochromatic-vet'
  https://crates.io/api/v1/crates/verirun-platform/0.4.0`;
  `curl --silent --show-error --user-agent 'monochromatic-vet'
  https://crates.io/api/v1/crates/verirun-platform/owners`;
  `curl --silent --show-error --location --user-agent 'monochromatic-vet'
  --output <run scratch>/verirun-platform-0.4.0.crate
  https://crates.io/api/v1/crates/verirun-platform/0.4.0/download`;
  `tar -xzf <run scratch>/verirun-platform-0.4.0.crate -C <run scratch>/published-0.4.0`;
  `sha256sum <run scratch>/verirun-platform-0.4.0.crate`;
  `diff -u` on the published files and clone files;
  `gh api repos/david-engelmann/verirun`,
  `gh api repos/david-engelmann/verirun/tags`,
  `gh api repos/david-engelmann/verirun/releases`,
  `gh api repos/david-engelmann/verirun/compare/1bdc7b3...68b015c`,
  `gh api repos/david-engelmann/verirun/commits`,
  `gh api repos/david-engelmann/verirun/contributors`,
  `gh api repos/david-engelmann/verirun/issues?state=all&per_page=100`,
  `gh api search/issues?q=repo:david-engelmann/verirun+is:issue`,
  `gh api repos/david-engelmann/verirun/pulls?state=all&per_page=100`,
  `gh api repos/david-engelmann/verirun/pulls/395` and the other sampled PRs,
  `gh api repos/david-engelmann/verirun/issues/356/comments`,
  `gh api repos/david-engelmann/verirun/actions/runs?head_sha=68b015c`,
  `gh api repos/david-engelmann/verirun/security-advisories`,
  and local `rg`,
  `nl`,
  `read` and `sha256sum` reads inside the clone.
  All commands completed successfully;
  elapsed times were not measured;
  working directory was `/home/user/Monochromatic` for repository reads and the
  clone under the run's scratch folder for clone reads;
  host OS is Linux `x86_64`;
  no container or VM image was used;
  environment boundaries were read-only source and API reads with no candidate
  code executed and no write to any service.
- Outcome and reason:
  hard-gate confirmed and becomes a finalist for the later Windows guest
  validation task.
  The crate creates a kill-on-close job,
  sets no breakaway flags,
  assigns caller-spawned children through `AssignProcessToJobObject`,
  terminates through `TerminateJobObject`,
  closes the job handle on drop,
  and documents its FFI safety boundary.
  Licence,
  provenance,
  inspectability,
  category fit,
  required platform and
  reproducible validation path pass.
  It cannot contain the already-running caller and does not spawn a child
  itself,
  so using it for the worker requires a supervisor or re-exec process
  in front of the worker and a pipe watch in that process;
  H5 records that as an open design change for the owner,
  as with the other candidates that contain only spawned children.
  It adds no async runtime and no sandbox;
  it does bring its unrelated filesystem primitives and Windows FFI features
  into the dependency surface.
  No candidate code was executed,
  no Windows guest was started,
  and no validation,
  scoring or recommendation was performed.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  example,
  script,
  cargo command or Windows guest run of `verirun-platform`.
  The external execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest was started by this run.
  Claims about Win32 job behaviour rest on the crate source and the Microsoft
  documentation cited in the vet report,
  not on a fresh runtime test here.
- The source was read from a shallow clone at commit `68b015c` and matched
  against the published `0.4.0` crate from tag commit `1bdc7b3`;
  the transitive closure was read from the published `Cargo.lock`,
  not freshly resolved or built.
  The clone is the current default branch,
  16 commits after the release tag;
  the crate files are unchanged across those commits,
  while the workspace CI workflow gained two version-parity path entries and
  other workflow changes after the tag.
- The GitHub and crates.io metadata reads reflect 2026-12-20.
  The repository has no non-PR issues,
  so the maintenance record contains absence of issue history and a
  pull-request sample,
  not issue discussions.
  The pull-request sample is the most recently updated rows;
  trunk merge-queue rows alternate with human rows,
  and no external human review was found.
- The test coverage read is source-level:
  no test was run here,
  and no coverage tool or mutation harness was found.
- GitHub licence detection names `Apache-2.0` while the manifest and both
  licence files name `MIT OR Apache-2.0`;
  the earlier statement records both facts and does not pick one from the
  detector alone.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.
