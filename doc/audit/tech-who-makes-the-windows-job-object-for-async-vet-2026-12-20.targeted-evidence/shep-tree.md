# Targeted source evidence: `shep-tree` 0.25.2

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `shep-tree` `0.25.2`,
  source repository [`shep-pm/shep`](https://github.com/shep-pm/shep),
  tag `shep-tree-v0.25.2`,
  tag commit `645a72362a3b0551cc6bd629e28007a5781c915d`,
  clone default-branch HEAD `f909c16cf80656e6d80e7166b861c9c8f7b37a25`,
  crates.io checksum
  `ec29df741b063dc6ea320baee7a67e3b53da96ff8d32b98f17459ade087820e4`,
  published 2026-11-09T21:41:08Z.
  The clone HEAD is seven commits after the tag;
  the GitHub compare API lists only `web/public/dogs.json` changed between them,
  and every `crates/shep-tree/src` file in the downloaded published crate is
  byte-identical to the clone's copy.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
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
  2026-12-20T21:15:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository with
  `gh repo clone shep-pm/shep <scratch>/shep -- --depth 1`;
  read the crate manifest,
  all eight source files under `crates/shep-tree/src`,
  `README.md`,
  `CHANGELOG.md`,
  both licence files,
  the root workspace manifest,
  `.github/workflows/test.yml`,
  `.config/nextest.toml`,
  `deny.toml`,
  and the workspace consumer's Windows job usage in
  `crates/shep-daemon/src/tokio_runner/runner.rs`;
  downloaded the published `.crate` artifact,
  matched its SHA-256 to the crates.io checksum,
  read its `.cargo_vcs_info.json`,
  `Cargo.toml.orig`,
  `Cargo.lock` and file list,
  and compared its source files against the clone;
  queried crates.io and GitHub APIs for version,
  owners,
  repository metadata,
  tags,
  releases,
  commits,
  contributors,
  branches,
  actions runs,
  security advisories,
  issues,
  issue comments,
  pull requests,
  reviews,
  timelines and commit status;
  read the repository's `rust-catalog.toml`
  and `package/async-prompt/cli/Cargo.toml` and `Cargo.lock`;
  ran no candidate code,
  build,
  test,
  binary,
  script,
  cargo command or Windows guest.
- What is open:
  all Windows runtime behaviour remains for the Windows guest validation task;
  the worker needs a raw process handle for itself to use the public `Job`
  directly,
  because the crate exposes no current-process handle helper;
  disabling the default `sysinfo` feature and adding catalog entries are
  adoption work;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Licence and dependency surface

- Licence:
  `crates/shep-tree/Cargo.toml:8` inherits the workspace licence,
  and the root `Cargo.toml:27` declares `license = "MIT OR Apache-2.0"`.
  `LICENSE-MIT` is the MIT text with
  `Copyright (c) 2026 TurtIeSocks`;
  `LICENSE-APACHE` is the Apache License 2.0 text.
  The crates.io version record reports `license = "MIT OR Apache-2.0"`.
  GitHub repository metadata detects `Apache-2.0`,
  reading one of the two licence files;
  the manifest and both files support the dual choice.
  Both licences are permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence for hard constraint H4.
- Direct runtime dependencies from `crates/shep-tree/Cargo.toml:26-46`
  and the workspace entries at root `Cargo.toml:153,157,197,234`:
  `sysinfo` `0.38.4` with feature `system` and `default-features = false`,
  optional and enabled by the default `sysinfo` feature;
  `nix` `>=0.29, <0.30` with `default-features = false` and union features
  `signal`,
  `process`,
  `user`,
  `time`,
  only on `cfg(unix)`;
  `rustix` `1.1` with `default-features = false` and features `std`,
  `process`,
  only on `cfg(unix)`;
  `windows-sys` `0.61` with features `Win32_Foundation`,
  `Win32_System_JobObjects`,
  `Win32_System_Console`,
  `Win32_System_Threading`,
  `Win32_Security`,
  `Win32_Security_Authorization`,
  `Win32_System_SystemInformation` and `Wdk_System_SystemServices`,
  only on `cfg(windows)`.
  The crate's Windows job code calls only `CloseHandle`,
  `CreateJobObjectW`,
  `AssignProcessToJobObject`,
  `SetInformationJobObject` and `TerminateJobObject`;
  the other `windows-sys` features come from the shared workspace entry.
- Development dependencies:
  none in `crates/shep-tree/Cargo.toml`;
  the crate's tests use the standard library.
- Features:
  `default = ["sysinfo"]` and `sysinfo = ["dep:sysinfo"]`
  (`crates/shep-tree/Cargo.toml:17-24`).
  `README.md:75-76` says the feature is on by default and off pulls no
  process-table dependency;
  `Cargo.toml:32-33` says the crate depends on no other shep crate and on no
  async runtime.
- Published crate lockfile closure:
  the downloaded `.crate` carries `Cargo.lock`
  with SHA-256
  `469a2782f55aa9dcd142fc4104e8d521ca5ed85affd0ec7e3f30378ff6e771ee`.
  Its `shep-tree` entry lists exactly
  `nix` `0.29.0`,
  `rustix` `1.1.6`,
  `sysinfo` `0.38.4` and `windows-sys` `0.61.2`.
  The full lock names:
  `nix` `0.29.0` with `bitflags` `2.13.2`,
  `cfg-if` `1.0.5`,
  `cfg_aliases` `0.2.2` and `libc` `0.2.191`;
  `rustix` `1.1.6` with `bitflags` `2.13.2`,
  `errno` `0.3.14`,
  `libc` `0.2.191`,
  `linux-raw-sys` `0.12.1` and `windows-sys` `0.61.2`;
  `windows-sys` `0.61.2` with `windows-link` `0.2.1`;
  `sysinfo` `0.38.4` with `libc` `0.2.191`,
  `memchr` `2.8.3`,
  `ntapi` `0.4.3`,
  `objc2-core-foundation` `0.3.2`,
  `objc2-io-kit` `0.3.2` and `windows` `0.62.2`;
  `ntapi` `0.4.3` with `winapi` `0.3.9` and its two GNU import crates;
  `windows` `0.62.2` with `windows-collections` `0.3.2`,
  `windows-core` `0.62.2`,
  `windows-future` `0.3.2` and `windows-numerics` `0.3.1`;
  those Windows crates with `windows-implement` `0.60.2`,
  `windows-interface` `0.59.3`,
  `windows-link` `0.2.1`,
  `windows-result` `0.4.1`,
  `windows-strings` `0.5.1` and `windows-threading` `0.2.1`;
  `windows-implement` and `windows-interface` with `proc-macro2` `1.0.107`,
  `quote` `1.0.47`,
  `syn` `2.0.119` and `unicode-ident` `1.0.27`.
  With `default-features = false`,
  the `sysinfo` edge and its Windows
  `ntapi`/`winapi`/`windows` `0.62.2` family are not selected;
  on Windows only `windows-sys` `0.61.2` and `windows-link` `0.2.1` remain.
- Direct dependency licences and versions read from crates.io:
  `sysinfo` `0.38.4` is MIT;
  `windows-sys` `0.61.2` is MIT OR Apache-2.0;
  `nix` `0.29.0` is MIT;
  `rustix` `1.1.6` is Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT.
  The key Windows transitive packages read were
  `windows` `0.62.2` MIT OR Apache-2.0,
  `windows-link` `0.2.1` MIT OR Apache-2.0,
  `ntapi` `0.4.3` Apache-2.0 OR MIT and
  `winapi` `0.3.9` MIT/Apache-2.0.
- Build and artifact surface:
  the published package holds only `Cargo.toml`,
  `Cargo.toml.orig`,
  `.cargo_vcs_info.json`,
  `Cargo.lock`,
  `CHANGELOG.md`,
  `LICENSE-APACHE`,
  `LICENSE-MIT`,
  `README.md` and the eight files under
  `src/`.
  The crate has no `build.rs`,
  no procedural macro,
  no generated source,
  no prebuilt binary or downloaded artifact and no lifecycle script.
  The source is hand-written Rust;
  `lib.rs:21` denies `unsafe_code`,
  and `job.rs:14` is the only module allowing `unsafe`,
  with every unsafe block carrying a comment.
- Repository dependency policy:
  `shep-tree` is not in `rust-catalog.toml`.
  The catalog holds `rustix = ">=1.1.6"` at `rust-catalog.toml:117`,
  `sysinfo = ">=0.40.5"` at line 138 and
  `windows = ">=0.101.0"` at line 163,
  and has no `nix`,
  `windows-sys` or `shep-tree` entry.
  `package/async-prompt/cli/Cargo.toml` takes workspace dependencies from that
  catalog,
  and [`rust-dependency-catalog.md`](../../decision/rust-dependency-catalog.md)
  requires every registry dependency to come from the catalog.
  `shep-tree`'s direct `sysinfo` `^0.38.4` floor does not meet the catalog's
  `>=0.40.5` floor unless the default feature is disabled or the catalog rule
  is changed;
  `nix` `0.29` and `windows-sys` `0.61` are also absent from the catalog.
  `package/async-prompt/cli/Cargo.lock` already holds `windows-sys` `0.61.2`
  and `rustix` `1.1.6`.
  Catalog entries are adoption work and not a source or licence hard-gate
  failure.
- Same-author packages:
  none identified among the dependencies.
  `crates/shep-tree/Cargo.toml:32` states it depends on no other shep crate,
  and its published lock has no shep package beside itself.
  The crates.io owner list contains only `TurtIeSocks`.
- Security boundary:
  the whole Win32 surface is in `crates/shep-tree/src/job.rs`,
  with documented `SAFETY` comments on each call.
  Job handles are anonymous (`CreateJobObjectW` with null name and null
  attributes),
  and neither constructor sets a breakaway flag
  (`job.rs:75-77`).
  The crate opens no network connection and handles no credentials.

## Production source: job object creation, kill-on-close and assignment

- `Job` is public under `#[cfg(windows)]`
  (`lib.rs:25-26`),
  and `lib.rs:15-16` describes it as the job object `Tree` uses,
  public for a caller that spawns by other means.
  Source read at clone commit
  `f909c16cf80656e6d80e7166b861c9c8f7b37a25`;
  URL
  [`https://github.com/shep-pm/shep/tree/f909c16cf80656e6d80e7166b861c9c8f7b37a25/crates/shep-tree`](https://github.com/shep-pm/shep/tree/f909c16cf80656e6d80e7166b861c9c8f7b37a25/crates/shep-tree).
- Two constructors create an anonymous job and set the limit flags:
  `Job::create` passes zero flags,
  and `Job::create_kill_on_close` passes
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`:

```rust
// shep-pm/shep@f909c16cf806:crates/shep-tree/src/job.rs:53-70
    pub fn create() -> io::Result<Self> {
        Self::create_with(0)
    }

    /// Creates an anonymous job object that ends its members when the last
    /// handle to it closes.
    ///
    /// [`Job::create`] with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set: the
    /// kernel terminates every member once no handle to the job is left open,
    /// a handle a member inherited or duplicated included, and a crash of the
    /// creator closes the handle it held.
    ///
    /// # Errors
    ///
    /// Whatever the OS says if the job cannot be created or its limits set.
    pub fn create_kill_on_close() -> io::Result<Self> {
        Self::create_with(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE)
    }
```

- `create_with` calls `CreateJobObjectW` with null attributes and null name,
  writes `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` with only the passed limit
  flags,
  calls `SetInformationJobObject` with
  `JobObjectExtendedLimitInformation`,
  and returns an OS error when either call fails:

```rust
// shep-pm/shep@f909c16cf806:crates/shep-tree/src/job.rs:78-111
    fn create_with(limit_flags: JOB_OBJECT_LIMIT) -> io::Result<Self> {
        // SAFETY: both arguments are the documented "no security attributes,
        // no name" nulls. `CreateJobObjectW` returns a null handle on
        // failure, which is checked immediately below before the value is
        // stored or used.
        let handle = unsafe { CreateJobObjectW(core::ptr::null(), core::ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = Self(handle);

        // SAFETY: `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` is a plain Win32 POD
        // struct holding no reference, no `NonNull` and no range-restricted
        // enum, so all-zeroes is a valid inhabitant; `limit_flags` is a
        // `JOB_OBJECT_LIMIT`, the plain u32 alias the field takes.
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { core::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = limit_flags;
        // SAFETY: `job.0` is a live job handle, checked non-null above.
        // `JobObjectExtendedLimitInformation` is the class that pairs with
        // `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, and the pointer and length
        // describe a stack local that outlives the call.
        let ok = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                core::ptr::from_ref(&info).cast(),
                u32::try_from(core::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                    .expect("the size of a fixed Win32 struct fits in u32"),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }
```

- Assignment is a public method taking any raw process handle,
  and it calls `AssignProcessToJobObject`:

```rust
// shep-pm/shep@f909c16cf806:crates/shep-tree/src/job.rs:114-140
    /// Assigns an already-spawned process to this job.
    ///
    /// Every process the assigned one creates is a member too, and that
    /// inheritance is what makes this the process-group substitute. A child
    /// that forks a grandchild between the spawn and the assignment leaves it
    /// outside the job; closing that window needs `CREATE_SUSPENDED`, which
    /// `std`'s `Command` cannot express.
    ///
    /// `process` is borrowed, not consumed: it must be a live process handle
    /// for the duration of the call, such as
    /// [`AsRawHandle::as_raw_handle`](std::os::windows::io::AsRawHandle::as_raw_handle)
    /// on a [`std::process::Child`].
    ///
    /// # Errors
    ///
    /// Whatever the OS says. `ERROR_ACCESS_DENIED` usually means the calling
    /// process itself runs in a job that does not permit breakaway.
    pub fn assign(&self, process: RawHandle) -> io::Result<()> {
        // SAFETY: `self.0` is a live job handle for as long as `self` lives,
        // and `process` is the caller's live child-process handle, borrowed
        // from a `Child` that outlives this call. Neither handle is consumed.
        let ok = unsafe { AssignProcessToJobObject(self.0, process as HANDLE) };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
```

- Termination and handle close are direct Win32 calls:

```rust
// shep-pm/shep@f909c16cf806:crates/shep-tree/src/job.rs:151-170
    pub fn terminate(&self, exit_code: u32) -> io::Result<()> {
        // SAFETY: `self.0` is a live job handle for as long as `self` lives.
        let ok = unsafe { TerminateJobObject(self.0, exit_code) };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: `self.0` was returned non-null by `CreateJobObjectW` and
        // nothing else in this module closes it; `Job` is neither `Copy` nor
        // `Clone`, so this runs exactly once. A failing `CloseHandle` in a
        // destructor has no caller to report to.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
```

- `Tree` wraps a spawned child in a job.
  `spawn_kill_on_close` picks the kill-on-close constructor;
  `spawn` uses `Job::create`.
  On Windows the child is spawned first and assigned afterwards:

```rust
// shep-pm/shep@f909c16cf806:crates/shep-tree/src/stop.rs:86-101
    #[cfg(windows)]
    fn spawn_with(command: &mut Command, kill_on_close: bool) -> io::Result<(Self, Child)> {
        use std::os::windows::io::AsRawHandle as _;
        let job = if kill_on_close {
            crate::job::Job::create_kill_on_close()?
        } else {
            crate::job::Job::create()?
        };
        let mut child = command.spawn()?;
        if let Err(error) = job.assign(child.as_raw_handle()) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        Ok((Self { job }, child))
    }
```

- On Windows,
  `Tree::stop` has no signal to send to the job:
  `send` returns true for every signal except `Kill`,
  so `stop` waits out the grace and then calls `TerminateJobObject` with exit
  code 1 (`stop.rs:194-197`,
  `:236-239`).
- Searches of `crates/shep-tree/src` for `GetCurrentProcess`,
  `OpenProcess`,
  `CREATE_SUSPENDED`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `STARTUPINFOEX`,
  `JOB_OBJECT_LIMIT_BREAKAWAY` and `SILENT_BREAKAWAY` found none;
  the only job call sites are the five Win32 functions above and its drop
  close.
  The crate likewise has no `QueryInformationJobObject` call.

### Whether it can contain the caller itself

- `Tree` can contain only children it starts:
  `Tree::spawn` and `Tree::spawn_kill_on_close` take a `&mut Command`,
  spawn the child,
  and assign `child.as_raw_handle()` to the new job.
  The worker itself,
  if it called `Tree`,
  would stay outside that job.
- `Job` is public and `Job::assign` accepts any live process `RawHandle`,
  with no check that it is a child.
  A caller that has its own process handle can therefore assign itself to a
  `Job::create_kill_on_close()` job.
  The crate exposes no current-process handle constructor,
  no `GetCurrentProcess` wrapper and no self-assignment test;
  its documented and tested callers pass a spawned child's handle
  (`job.rs:122-125`,
  `:237-287`;
  `shep-daemon` also passes a spawned child handle at
  `crates/shep-daemon/src/tokio_runner/runner.rs:850-868`).
- Using only `shep-tree`'s public API and the standard library,
  the worker has no raw handle for itself to pass to `Job::assign`.
  Getting one needs a Windows API call outside the crate,
  such as `GetCurrentProcess` from a direct Windows binding dependency or
  direct FFI;
  `windows-sys` is already a dependency of `shep-tree` but is not re-exported.
- The spawn-then-assignment window is documented in the source:
  a child that forks a grandchild before `assign` leaves that grandchild
  outside the job (`job.rs:116-120`;
  `stop.rs:47-49`).
  Using `Job` directly and assigning the worker itself before it starts any
  child avoids that child-spawn ordering for the worker's descendants,
  because the worker has not spawned them yet;
  self-assignment itself is unverified in this record.

### What it adds beyond the job object

- No supervisor process is required for the `Job` path:
  the worker can create one job,
  set kill-on-close,
  assign itself through the public `Job`,
  keep the handle,
  and let its children inherit the job.
  No extra process is added by the library.
- No async runtime is used or required.
  The API is synchronous `std` Rust,
  and the crate depends on no async runtime
  (`Cargo.toml:32-33`;
  `README.md:5-6`).
- No sandbox is added:
  `Job` sets only the limit flags passed by its constructors,
  and the crate sets no memory,
  CPU,
  filesystem,
  network or UI restriction.
- Outside the Windows job path,
  the crate provides Unix process-group signalling,
  `Tree` stop ladders,
  and a process-table sweep with `sysinfo`.
  Those are disabled together with the default `sysinfo` feature for the
  process-table part;
  the Unix modules remain compiled on Unix targets.
- Because the worker would be a job member in the kill-on-close job,
  closing the last job handle ends the worker as well as its descendants.
  That matches prompt end,
  but the worker cannot remain alive after its own job handle closes.
- `Tree::stop` on Windows offers no graceful signal;
  it waits the caller's grace and then terminates the job.

## Library use and fit to the accepted design

- A program can depend on it as a Rust Cargo library crate.
  `crates/shep-tree/Cargo.toml:1-12` declares package `shep-tree`,
  version inherited from root `Cargo.toml:20` as `0.25.2`,
  edition 2024,
  `rust-version = "1.88"`;
  the library target is `src/lib.rs`.
  crates.io reports `has_lib = true` and no binary names,
  and the published file list has no `bin` target.
- Public API relevant to the job:
  on Windows `pub mod job` exposes
  `Job::create`,
  `Job::create_kill_on_close`,
  `Job::assign`,
  `Job::terminate` and `Drop`;
  `Tree::spawn`,
  `Tree::spawn_kill_on_close` and `Tree::stop` are re-exported at the crate
  root;
  `sweep` and `instant` are public modules.
- Fit on H3:
  the library stores no process number in the shell,
  changes no shell job control and keeps no process between prompts.
  The worker holds the job handle for its own lifetime.
- Fit on H5:
  the accepted design starts one worker per prompt directly from the
  PowerShell hook and talks to it through its pipe.
  The `Job` path adds no supervisor process,
  no shell change,
  no async runtime and no sandbox,
  so the topology stays one worker per prompt.
  The one integration requirement is a raw handle for the worker itself if it
  assigns itself to the job;
  that requires a Win32 call outside `shep-tree`.
  If the owner used `Tree` instead,
  the worker would have to spawn another child under it or run behind a
  supervisor,
  and the worker itself would not be in the job;
  that path is not the public `Job` path and would not meet H2's one job
  containing the worker without an extra process.
- Open validation items:
  build and test the crate on Windows x86-64 in a disposable guest;
  call `Job::create_kill_on_close`,
  assign the worker's own process handle,
  and confirm worker,
  `git` children and grandchildren end at prompt end and host exit or kill;
  confirm the repeated `Job::assign` or self-assignment behavior in the
  worker's actual job hierarchy,
  including the `ERROR_ACCESS_DENIED` case documented at `job.rs:129-130`
  when the caller already runs in a non-breakaway job;
  confirm closing the last handle while the worker itself is assigned ends the
  worker and all descendants;
  replay complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C,
  new prompt and killed PowerShell host;
  exercise the pipe-close path that makes the worker drop the job or exit;
  check a build with `default-features = false` and only `windows-sys`.

## Provenance, tests and CI

- Provenance:
  the repository [`shep-pm/shep`](https://github.com/shep-pm/shep) was created
  2026-08-08T23:02:33Z,
  is owned by the `shep-pm` organization,
  is not archived,
  has default branch `main`,
  and last pushed 2026-12-17T01:10:20Z.
  Its `main` HEAD is `f909c16cf80656e6d80e7166b861c9c8f7b37a25`
  dated 2026-11-09T23:20:18Z,
  and its most recent push metadata reflects branches and dependabot work
  rather than a newer `main` commit.
  The tag `shep-tree-v0.25.2` points at commit
  `645a72362a3b0551cc6bd629e28007a5781c915d`,
  dated 2026-11-09T19:35:25Z,
  and the GitHub release `shep-tree-v0.25.2` was published
  2026-11-09T21:41:10Z by `TurtIeSocks` with an empty body.
- Published artifact:
  crates.io has 15 `shep-tree` versions from `0.17.0` on 2026-10-25 to
  `0.25.2` on 2026-11-09;
  `0.25.2` is the default and newest version and is not yanked.
  The downloaded `.crate` has SHA-256
  `ec29df741b063dc6ea320baee7a67e3b53da96ff8d32b98f17459ade087820e4`,
  matching the crates.io checksum.
  Its `.cargo_vcs_info.json` names commit
  `645a72362a3b0551cc6bd629e28007a5781c915d`
  with `path_in_vcs = "crates/shep-tree"`.
  Its source files are byte-identical to the clone's
  `crates/shep-tree/src` files;
  the resolved `Cargo.toml` differs only in Cargo normalization and the
  package-only metadata and lock files.
  File SHA-256 values read in the clone include
  `crates/shep-tree/Cargo.toml`
  `ef1a5f132e31b9e067a1c56bc7f231374f413215c930182a5f44afc6e7b20713`,
  `src/lib.rs`
  `79cd8dfcc18b53183f06c4a521ce3317b44ce1304cb351350f9f0057e0dfc158`,
  `src/job.rs`
  `d38118cc3f0d126eb330b88ecf03fd58c19a708517c13e5ac28cd6b2b1243122`,
  `src/stop.rs`
  `de33793fd18f464460efe3540d77226c7dd4f7fe72dbc07d0a22eecdf159a4ab`
  and `README.md`
  `b72a66ceb9e8fe7f48c8948d28407a2f1fd8756e0a076f94254c6b4af1987998`.
- Source quality:
  the crate has eight Rust source files and 2,778 lines by `wc -l`
  including tests;
  `lib.rs` is 35 lines,
  `job.rs` 288,
  `stop.rs` 477,
  `group.rs` 213,
  `sweep.rs` 383,
  `instant.rs` 369,
  `sweep/table.rs` 500 and `sweep/tests.rs` 513.
  crates.io line counts report 1,844 code lines and 91 comment lines
  across the eight files.
  `lib.rs:21` denies `unsafe_code`,
  `job.rs:14` allows it for that file alone,
  and the workspace lints at root `Cargo.toml:368-375` deny `missing_docs`,
  `missing_debug_implementations`,
  `undocumented_unsafe_blocks` and `missing_errors_doc`.
  Searches for `TODO`,
  `FIXME`,
  `XXX` and `HACK` under
  `crates/shep-tree` returned no hits.
- Tests read:
  Windows job tests in `crates/shep-tree/src/job.rs` are
  `an_empty_job_is_created_and_terminated_without_error` (line 228),
  `a_child_assigned_to_a_job_is_killed_by_terminate` (line 236),
  `a_kill_on_close_job_ends_its_child_when_dropped` (line 255) and
  `a_default_job_leaves_its_child_running_when_dropped` (line 271).
  They spawn `cmd /C ping -n 600 127.0.0.1` as a direct child;
  none assigns the caller itself or has a grandchild.
  The Windows `Tree` test in `stop.rs:454` is
  `a_kill_on_close_tree_ends_its_child_when_dropped`,
  also a direct `cmd` child with no grandchild or self-assignment.
  Unix tests cover signal guards,
  `Tree` stop ladders,
  process-table walks and the sysinfo reading helpers.
  No fuzz target,
  mutation configuration,
  property test or integration test for the Windows job path was found in
  the repository;
  the repository's `proptest` use is in `shep-core`,
  `shep-daemon` and `shep-cli`,
  not `shep-tree`.
- CI:
  `.github/workflows/test.yml` triggers on `push` to `main`,
  `pull_request` and `workflow_dispatch`
  (`test.yml:14-18`).
  Its `test` job matrix runs on `ubuntu-latest`,
  `ubuntu-24.04-arm` and `windows-latest` for pull requests,
  adding `macos-latest` for other events,
  with stable and Rust `1.88`
  (macOS runs stable only)
  and runs workspace nextest with `--locked --all-features`
  excluding named slow tests,
  plus workspace doctests
  (`test.yml:176-222`).
  That workflow compiles and runs the `job.rs` and `stop.rs` Windows tests on
  `windows-latest`.
  A `features` job on `ubuntu-latest` and `windows-latest` runs
  `--all-features` workspace nextest again and has explicit
  `--no-default-features` legs for `shep-daemon`,
  `shep-client` and `shep`,
  but no `shep-tree` `--no-default-features` leg
  (`test.yml:336-407`).
  A `windows-gnu` job only runs `cargo check` on
  `x86_64-pc-windows-gnu` (`test.yml:289-335`),
  and a `deny` job runs `cargo deny check` (`test.yml:496-509`).
  Coverage runs on Ubuntu and uploads `lcov.info`
  (`test.yml:455-485`);
  no fuzz or mutation workflow exists.
  No test run was made by this record.
  Recent Actions runs for this workflow on dependabot pull requests show a
  success on 2026-12-17 and failures on 2026-12-01 and 2026-12-11;
  the repository's test workflow was not executed by this record and no
  conclusion is drawn from those other heads.

## Maintenance audit

- Query records:
  GitHub search `GET /search/issues?q=repo:shep-pm/shep+is:issue&sort=updated&order=desc&per_page=10`
  returned `total_count` 657 and the ten most recently updated issues,
  numbers 1638,
  1628,
  1629,
  1627,
  1569,
  1625,
  1616,
  1611,
  1434 and 1104.
  GitHub search `GET /search/issues?q=repo:shep-pm/shep+is:pr&sort=updated&order=desc&per_page=10`
  returned `total_count` 988 and the ten most recently updated pull requests,
  numbers 1647,
  1648,
  1639,
  1100,
  1646,
  1645,
  1644,
  1643,
  1642 and 1641.
  Both totals exceed 20,
  so the sample is the ten most recently updated
  without cherry-picking,
  as the skill directs.
  GitHub repository metadata reports 26 open issues and pull requests at query
  time and 17 stars.
- Issue sample:
  all ten sampled issues were authored by `TurtIeSocks` with association
  `MEMBER`.
  Seven were closed by `TurtIeSocks`
  (1628,
  1629,
  1627,
  1569,
  1625,
  1616 and
  1611) and three are open
  (1638,
  1434 and
  1104).
  The sample's 16 comments contain 2 by `TurtIeSocks`
  (1627 and 1434) and 14 by the `kelpie-shep-pm[bot]` triage bot;
  the remaining eight issues have no maintainer comment.
  Maintainer label and close actions are separate from those comments:
  labels were applied by `TurtIeSocks` and the bot,
  and no issue is assigned to a person.
  Issue 1638 is a docs issue opened by `TurtIeSocks` on 2026-11-10 with no
  comments and remains open.
  Issues 1434 and 1104 are open tracking issues with bot comments.
  Issue 1616 is the request to add kill-on-close to `shep-tree`:
  opened by `TurtIeSocks` on 2026-11-08T22:58:41Z,
  the triage bot commented at 23:01:29Z,
  `TurtIeSocks` cross-referenced commits at 23:06:34Z,
  23:19:11Z and 23:34:38Z and closed the issue at 23:36:46Z.
  Commit `32b81aecd9b59aa964b991ce5a5a091dedf45010`
  (`feat(tree): end a job's members when its last handle closes`)
  is attributed to GitHub user `TurtIeSocks` with commit author name `Rin`,
  dated 2026-11-08T23:18:00Z.
  The `shep-tree` changelog records that change under `0.25.1` on 2026-11-09
  (`CHANGELOG.md:13-17`),
  and `0.25.2` followed the same day
  (`CHANGELOG.md:10-11`).
- Pull-request sample:
  nine of the ten sampled pull requests are dependabot updates
  (1647,
  1648,
  1646,
  1645,
  1644,
  1643,
  1642,
  1641 open;
  1639 closed unmerged by dependabot on 2026-12-11);
  1647 was updated 2026-12-18 and 1648 was created 2026-12-17.
  The one human pull request in the sample is 1100 by `Nitjsefnie`
  (`CONTRIBUTOR`),
  created 2026-10-23T23:18:54Z,
  labeled by `TurtIeSocks` on 2026-10-25T12:27:49Z,
  and merged by `TurtIeSocks` at 2026-10-25T20:52:04Z,
  a merge latency of about 45 hours and 33 minutes.
  The `kelpie-shep-pm[bot]` posted a `COMMENTED` review on 2026-10-25 and
  several comments;
  the maintainer did not post a review or comment text on the sample PRs,
  and the dependabot PRs carry `coderabbitai[bot]` skip-review comments.
  No unreviewed external fix appears in this sample;
  PR 1100 had bot review and maintainer label and merge.
- Release and maintenance record:
  crates.io shows 15 `shep-tree` publishes between 2026-10-25 and
  2026-11-09;
  latest is `0.25.2` on 2026-11-09,
  matching the GitHub release `shep-tree-v0.25.2` published
  2026-11-09T21:41:10Z.
  The kill-on-close issue 1616 closed on 2026-11-08,
  its changelog entry shipped in `0.25.1` on 2026-11-09,
  so that maintenance merge reached a release.
  No release and no `main` commit appeared after 2026-11-09 in the API reads;
  the repository's pushed date of 2026-12-17 belongs to branches and
  dependabot work,
  and open dependabot pull requests were updated to 2026-12-18.
- Maintainer concentration:
  the contributors API lists `TurtIeSocks` with 6,874 contributions,
  followed by `github-actions[bot]` 31,
  `dependabot[bot]` 28 and nine accounts with 1 to 15 contributions each.
  The only crates.io owner is `TurtIeSocks`.
  Releases,
  merges and the `shep-tree` feature commit are under that single
  maintainer identity,
  with commit author name `Rin` on the feature commit.
- Stale bugs,
  compatibility reports,
  security reports and abandonment:
  the ten-issue sample shows one open docs issue with no comments (1638) and
  two open tracking issues with bot comments;
  no stale unanswered bug,
  security report or abandonment comment was found in the sample.
  `GET repos/shep-pm/shep/security-advisories` returned no entries.
- Classification:
  an active,
  rapidly released,
  pre-release project with a single maintainer and low external review
  signal,
  evaluated through source,
  published artifact,
  release history and tracker sample.
  The absence of a release or `main` commit after 2026-11-09 and the open
  dependabot pull requests are maintenance context for later scoring,
  not a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for
  the later Windows guest validation task.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is a Rust Cargo library crate with a Windows job-object module and no
  binary target,
  and a program can depend on it as a library.
- Licence and repository policy:
  pass at H4.
  The dual MIT or Apache-2.0 licence is compatible with
  `LGPL-3.0-or-later`;
  the published artifact's source matches the inspected source;
  catalog entries for `shep-tree`,
  `windows-sys`,
  `nix` and the `sysinfo` requirement are adoption work,
  not a licence or provenance failure.
  Disabling the default `sysinfo` feature removes the `sysinfo` and
  `windows` `0.62.2` edges.
- Source and security inspectability:
  pass.
  The whole Win32 surface is in one readable file with documented `unsafe`
  calls,
  anonymous job handles,
  no breakaway flags,
  no build script,
  no network or credential handling and no prebuilt artifact.
  No security defect was found in the read source.
- Required platform and reproducible validation path:
  pass at source evidence.
  Windows is an explicit target with `windows-sys` job calls,
  and the CI workflow has `windows-latest` nextest legs.
  Windows x86-64 runtime behavior is unverified until the guest validation
  task.
- Constraints H1 and H2:
  the source provides a job constructor with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  a `Job::assign` call to `AssignProcessToJobObject` taking any live process
  handle,
  `Job::terminate` and handle close on drop,
  and no breakaway flag.
  `Tree` contains only a child it spawns and has the documented
  spawn-then-assignment window;
  the public `Job` can contain the worker itself if the worker supplies its
  own raw process handle before spawning children,
  but the crate provides no current-process handle helper and no self-assignment
  test.
  Both the self-assignment integration and any remaining ordering window are
  validation items,
  matching how the vet report treats the start-to-assignment race for the
  PowerShell hook and `process-wrap`;
  no source-level hard failure was found.
- Constraint H3:
  no shell process number is stored,
  no shell job control changes and no process is kept between prompts.
- Constraint H5:
  the `Job` path adds no supervisor process,
  no async runtime and no sandbox,
  and keeps one worker per prompt with the accepted pipe watch.
  The worker needs a raw handle for itself from a Windows API outside the
  crate to assign itself;
  if `Tree` were used instead,
  it would require an extra process and leave the worker outside the job,
  which is recorded as a design limitation of that path.
- Open validation items:
  Windows guest build and test;
  self-assignment of the worker through `GetCurrentProcess` or another handle
  source;
  outer-job nested behavior;
  worker termination when the last job handle closes while it is assigned;
  pipe-close path and host exit or kill;
  prompt cycle including complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C and new prompt;
  worker,
  `git` children and grandchildren ending;
  build with `default-features = false` and only `windows-sys`.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence record

- Candidate and exact version:
  `shep-tree` `0.25.2`,
  crates.io checksum
  `ec29df741b063dc6ea320baee7a67e3b53da96ff8d32b98f17459ade087820e4`,
  tag `shep-tree-v0.25.2` at commit
  `645a72362a3b0551cc6bd629e28007a5781c915d`,
  clone HEAD `f909c16cf80656e6d80e7166b861c9c8f7b37a25`.
- Claim and decision relevance:
  targeted source evidence for whether `shep-tree` can create,
  configure and assign the Windows job object that ends the `async-prompt`
  worker and every descendant under H1 to H5;
  confirms source-level hard gates and records self-assignment and validation
  limits.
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
  H5 passes for the `Job` path with the caller's own raw handle obtained
  outside the crate;
  not validated,
  scored or recommended.
- Primary URL,
  section and access date:
  [`https://github.com/shep-pm/shep/tree/f909c16cf80656e6d80e7166b861c9c8f7b37a25/crates/shep-tree`](https://github.com/shep-pm/shep/tree/f909c16cf80656e6d80e7166b861c9c8f7b37a25/crates/shep-tree),
  `src/job.rs`,
  `src/stop.rs`,
  `src/lib.rs`,
  `Cargo.toml`,
  `README.md`,
  `CHANGELOG.md`,
  root `Cargo.toml`,
  `.github/workflows/test.yml` and `.config/nextest.toml`;
  [`https://crates.io/crates/shep-tree/0.25.2`](https://crates.io/crates/shep-tree/0.25.2);
  GitHub repository,
  tags,
  releases,
  commits,
  branches,
  contributors,
  actions runs,
  security advisories,
  issues,
  issue comments,
  pull requests,
  reviews,
  timelines and compare APIs;
  accessed 2026-12-20.
- Clone path and revision:
  cloned from `shep-pm/shep` under the run's scratch folder with
  `gh repo clone shep-pm/shep <scratch>/shep -- --depth 1`;
  the scratch path is not cited as evidence because it expires;
  the clone resolved to commit
  `f909c16cf80656e6d80e7166b861c9c8f7b37a25`;
  the downloaded `.crate` resolved its `cargo_vcs_info` to tag commit
  `645a72362a3b0551cc6bd629e28007a5781c915d`;
  the compare API listed only `web/public/dogs.json` between the two commits.
- Source ranges and excerpts:
  `crates/shep-tree/src/lib.rs:15-21,25-28` for the public module,
  job availability and unsafe policy;
  `crates/shep-tree/src/job.rs:53-70,78-111` for the two constructors and job
  setup;
  `crates/shep-tree/src/job.rs:114-140` for assignment and its timing note;
  `crates/shep-tree/src/job.rs:151-170` for terminate and drop close;
  `crates/shep-tree/src/stop.rs:86-101` for Windows spawn and assignment;
  `crates/shep-tree/src/stop.rs:194-197,236-239` for Windows stop behavior;
  `crates/shep-tree/src/job.rs:228-287` and
  `crates/shep-tree/src/stop.rs:447-476` for Windows tests;
  `crates/shep-tree/Cargo.toml:17-46` for features and dependencies;
  root `Cargo.toml:19-27,153,157,197,234,368-375` for version,
  licence,
  dependency versions and lints.
- Exact commands run:
  `systemd-run --user --scope --slice=agent-work.slice
  --expand-environment=no --property=CPUQuota=200%
  --property=MemoryMax=4G --property=TasksMax=1024
  --property=RuntimeMaxSec=180 --property=IOWeight=1 -- gh repo clone
  shep-pm/shep <run scratch>/shep -- --depth 1`;
  `git -C <run scratch>/shep log -1 --format='%H %cI %s'`;
  `git -C <run scratch>/shep status --short`;
  `curl --silent --show-error --user-agent 'monochromatic-vet'
  https://crates.io/api/v1/crates/shep-tree`
  and `/0.25.2`,
  `/0.25.2/dependencies` and `/owners`;
  `curl --fail --location --silent --show-error --user-agent
  'monochromatic-vet'
  https://crates.io/api/v1/crates/shep-tree/0.25.2/download`;
  `tar --extract --gzip --file shep-tree-0.25.2.crate --directory extracted`;
  `diff --recursive --brief extracted/shep-tree-0.25.2
  shep/crates/shep-tree`;
  `gh api repos/shep-pm/shep`,
  `.../tags`,
  `.../releases`,
  `.../commits`,
  `.../commits/main`,
  `.../branches`,
  `.../contributors`,
  `.../community/profile`,
  `.../actions/runs`,
  `.../actions/workflows/test.yml/runs`,
  `.../security-advisories`,
  `.../compare/645a72362a3b0551cc6bd629e28007a5781c915d...f909c16cf80656e6d80e7166b861c9c8f7b37a25`,
  `search/issues` issue and pull-request queries,
  per-issue and per-pull-request detail,
  comments,
  reviews and timeline reads,
  plus local `sha256sum`,
  `wc -l`,
  `rg` and `read` calls inside the clone.
  All successful commands completed with exit status 0;
  elapsed times were not measured;
  working directory was `/home/user/Monochromatic` for repository reads and the
  clone under the run's scratch folder for clone reads;
  host OS is Linux x86-64;
  no container or VM image was used;
  environment boundaries were read-only source,
  artifact and API reads with no candidate code executed and no write to any
  service.
- Outcome and reason:
  hard-gate confirmed and becomes a finalist for the later Windows guest
  validation task.
  The crate creates a kill-on-close job through a public `Job`,
  assigns any caller-supplied live process handle,
  terminates through `TerminateJobObject` and closes the handle on drop,
  sets no breakaway flags and uses no async runtime or sandbox.
  Licence,
  provenance,
  inspectability,
  category fit,
  required platform and reproducible validation path pass.
  It can contain the caller itself only when the caller supplies its own
  handle,
  which shep-tree does not provide;
  `Tree` only contains children it spawns and has a spawn-to-assignment
  window.
  These are validation and integration items,
  not source-level hard failures.
  No candidate code was executed,
  no Windows guest was started and no validation,
  scoring or recommendation was performed.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  example,
  script,
  cargo command or Windows guest run of `shep-tree`.
  The external execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest was started by this run.
  Claims about Win32 job behavior rest on the crate source and the Microsoft
  documentation cited in the vet report,
  not on a fresh runtime test here.
- The source was read from a shallow clone at `f909c16cf806` and matched
  against the downloaded published `.crate`;
  the transitive closure was read from the published `Cargo.lock`,
  not freshly resolved or built.
- The GitHub and crates.io metadata reads reflect 2026-12-20.
  The repository totals exceeded 20 for both issues and pull requests,
  so the maintenance record samples the ten most recently updated issues and
  ten most recently updated pull requests by the frozen skill rule;
  it does not inspect every older issue or pull request.
- GitHub licence detection names `Apache-2.0` while the manifest and both
  licence files name `MIT OR Apache-2.0`;
  the earlier statement records both facts and does not pick one from the
  detector alone.
- Self-assignment using the public `Job` was not tested:
  the crate has no current-process handle helper and no test assigns the
  caller itself.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.
