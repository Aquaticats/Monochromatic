# Targeted evidence: prick-exec 2026.1213.0

Status:
agent-written targeted source evidence for the Windows job-object vet;
unapproved and non-final.
No candidate code was built,
tested or run;
no score,
ranking or recommendation is given.
Only the project declares work complete (rule `SGO`).

## What was done and checked, and what is open

This record answers the targeted evidence request for `prick-exec` only,
as a serious alternative named in `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
It rests on the upstream source at the recorded clone commit and published package,
the published crates.io package and metadata,
GitHub metadata,
the repository catalog and lockfile,
and read-only inspection commands.
It does not execute candidate code,
does not edit the vet report,
and does not score or recommend.

Checked:

- the repository clone revision,
  published release tag,
  crates.io checksum,
  and published source match;
- manifest,
  licence files,
  direct and lockfile runtime dependencies;
- source lines that create the job object,
  set kill-on-close,
  assign a process,
  drop and close the job handle,
  and launch a child inside it;
- whether the caller itself can join the job,
  and what an integration adds beyond the job object;
- tests,
  CI,
  fuzz and miri coverage;
- the maintenance sample from issues,
  pull requests,
  commits and releases;
- compatibility with the repository dependency catalog and the `async-prompt` lockfile.

Open:

- no Windows guest or runtime run;
  prompt-end,
  host-exit and host-kill behaviour is source evidence only;
- upstream tests do not exercise `Job::assign`,
  a grandchild under kill-on-close,
  self-assignment,
  or the PowerShell host pipe;
- transitive dependency licences and lifecycle scripts were not unpacked
  and audited from packaged licence texts;
- scoring,
  ranking,
  finalist validation and recommendation remain later work.

## Candidate identity, provenance and access

- Candidate and version:
  `prick-exec` `2026.1213.0`,
  repository `https://github.com/yashau/prick`,
  crates.io package `https://crates.io/crates/prick-exec/2026.1213.0`.
- Clone revision:
  `gh repo clone yashau/prick <scratch>/prick -- --depth 1` produced commit `2711e96d1e3465f2988af6e004608e2f1bb823b5`,
  dated 2026-12-14T22:27:27+05:00,
  the merge of pull request 108.
- Published release:
  crates.io `2026.1213.0` was published 2026-12-13T18:08:38.591417Z,
  checksum `b1e0f909ced5303a8d82fad1e5c26e00645efe499d62edee519585c55f5751fc`,
  crate size 41238 bytes,
  `has_lib` true,
  binary target `prick-exec-child`,
  edition `2024`,
  `rust-version` `1.97`,
  licence `MIT`.
  `trustpub_data` names provider `github`,
  repository `yashau/prick`,
  run id `49142851931`,
  and commit `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d`.
  GitHub tag `v2026.1213.0` also points to `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d`.
- Source mapping:
  the downloaded `.crate` file's SHA-256 is the crates.io checksum
  `b1e0f909ced5303a8d82fad1e5c26e00645efe499d62edee519585c55f5751fc`.
  `.cargo_vcs_info.json` in the published package names
  `sha1` `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d` and `dirty: true`.
  `diff -ru` between the published package's `src` directory and
  `crates/prick-exec/src` in the clone at commit `2711e96d1e34` produced no differences and exited 0.
  GitHub compare from tag commit `6ad1a399` to clone commit `2711e96d1e34`
  reported `ahead_by` 8 and changed no path under `crates/prick-exec`.
  The published package contains only Rust source,
  `Cargo.toml`,
  `Cargo.toml.orig`,
  `Cargo.lock` and `.cargo_vcs_info.json`;
  no build script,
  generated source,
  native artifact,
  or downloaded artifact is present.
- Repository metadata at access time:
  created 2026-08-15T10:41:23Z,
  not archived,
  default branch `main`,
  pushed 2026-12-14T17:27:30Z,
  stars 2,
  forks 0,
  subscribers 0,
  open issues count 0,
  homepage null,
  documentation null,
  description "A tiny,
  self-hosted secrets manager for small teams,
  powered by Cloudflare Workers and D1."
  GitHub license detection reports `MIT`.
- Access date:
  2026-12-20.
- Access environment:
  metadata came from the crates.io API and `gh api`;
  the published archive came from `static.crates.io`;
  read-only searches and line counts ran on Linux 7.3.9 x86_64.
  All commands completed with exit status 0;
  elapsed times were not measured,
  and no container or VM was used.
  The scratch clone path is not cited as evidence;
  every source citation uses the upstream-relative path at the clone commit
  and can be recreated from the repository and commit.

## Licence and dependency surface

- Licence:
  workspace manifest sets `license = "MIT"` (`Cargo.toml:16`);
  the published package manifest also declares `license = "MIT"`;
  `LICENSE` is the MIT licence with `Copyright (c) 2026 yashau`.
  MIT is permissive and compatible with the repository's
  `LGPL-3.0-or-later` licence (`package/async-prompt/cli/Cargo.toml:18`).
- Crate shape:
  library target `src/lib.rs` and binary target `prick-exec-child`
  (`crates/prick-exec/Cargo.toml:43-45`);
  crates.io reports `has_lib: true`,
  no features (`features: {}`),
  and 1632 Rust code lines plus 229 comment lines in 9 files.
  `wc -l` on `crates/prick-exec/src` gives 2583 lines,
  excluding `src/bin/child.rs` at 145 lines and tests under `tests/`.
- Direct runtime dependencies from the published package metadata:
  - `prick-core` `^2026.1213.0`,
    same-author workspace crate,
    not optional;
  - `secrecy` `^0.10` with feature `serde`;
  - `thiserror` `^2`;
  - Windows only,
    `which` `^8`;
  - Windows only,
    `windows-sys` `^0.61` with features `Win32_Foundation`,
    `Win32_Security`,
    `Win32_Security_Authorization`,
    `Win32_Storage_FileSystem`,
    `Win32_System_Console`,
    `Win32_System_JobObjects`,
    `Win32_System_Memory` and `Win32_System_Threading`;
  - Unix only,
    `libc` `^0.2`.
- Dev dependency:
  `tempfile` `^3`,
  test-only and absent from a dependent's runtime closure.
- Transitive runtime entries in the repository lockfile at the clone commit:
  - `prick-core` `0.0.0-dev` resolves its direct dependencies to `base64` `0.23.1`,
    `percent-encoding` `2.3.2`,
    `serde` `1.0.230`,
    `sha2` `0.11.3` and `thiserror` `2.0.21`;
    `serde_json` is a `prick-core` dev dependency only.
  - `serde` pulls `serde_core` and `serde_derive`,
    and `serde_derive` pulls `proc-macro2`,
    `quote` and `syn` `3.0.10`.
  - `sha2` pulls `cfg-if`,
    `cpufeatures` and `digest` `0.11.3`;
    `digest` pulls `block-buffer` and `crypto-common`.
  - `secrecy` `0.10.3` pulls `serde` and `zeroize` `1.9.2`.
  - `thiserror` `2.0.21` pulls `thiserror-impl` `2.0.21`,
    which pulls `proc-macro2`,
    `quote` and `syn` `3.0.10`.
  - `which` `8.0.7` lists `libc` in the lockfile;
    `windows-sys` `0.61.2` pulls `windows-link` `0.2.1`;
    `libc` resolves to `0.2.191`.
  The lockfile was read as text;
  no dependency resolution or build ran.
- Lifecycle,
  native and generated surface:
  no `build.rs` in `crates/prick-exec` or `crates/prick-core`;
  no C,
  C++,
  Wasm,
  `.a`,
  `.lib` or `.dll` file in either crate;
  no lifecycle scripts in either manifest;
  the crate performs Win32 calls directly through `windows-sys` declarations.
  The shipped binary target `prick-exec-child` is a test fixture
  (`src/bin/child.rs:1-8`);
  the package's library target is `src/lib.rs`.
- Same-author surface:
  `prick-core` is a workspace crate of the same repository and author.
  Its `crates.io` line count reports 3593 code lines and 144 comment lines in 17 files;
  `wc -l` on `crates/prick-core/src` gives 5401 lines.
  Its modules cover scopes,
  versions,
  encodings,
  output formats,
  key names,
  CalVer,
  dotenv parsing,
  PKCE,
  profile selection,
  redaction,
  slugs and URL paths,
  none required for creating or assigning a job object.
- Repository catalog fit:
  `rust-catalog.toml` has `libc = ">=0.2.191"` at line 92 and `windows = ">=0.101.0"` at line 163,
  but no entry for `prick-exec`,
  `prick-core`,
  `secrecy`,
  `thiserror`,
  `which` or `windows-sys`.
  `package/async-prompt/cli/Cargo.lock` already holds `windows-sys` `0.61.2`,
  `windows-link` `0.2.1` and `windows-sys` `0.101.0`,
  and has no `prick-exec`,
  `prick-core`,
  `secrecy`,
  `thiserror` or `which` entry.
  The repository policy requires registry dependencies to come from
  `rust-catalog.toml` (`doc/decision/rust-dependency-catalog.md`),
  so adoption needs catalog entries and `file-enforcer` sync;
  this is a dependency-policy concern,
  not a screening hard-gate failure.

## Job-object source evidence

All behaviour in this section rests on upstream source at clone commit `2711e96d1e3465f2988af6e004608e2f1bb823b5`;
no invocation of the crate ran.

### Job creation, kill-on-close and handle ownership

`winjob` is a public module on Windows
(`crates/prick-exec/src/lib.rs:62-63`):
`#[cfg(windows)] pub mod winjob;`.
`Job` is `pub struct Job` with a private `HANDLE` field and no `Clone`
(`crates/prick-exec/src/winjob.rs:44-49`).
`Job::create_kill_on_close` creates an anonymous job with `CreateJobObjectW(null, null)`,
sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` in `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`,
and applies it with `SetInformationJobObject` using `JobObjectExtendedLimitInformation`
(`crates/prick-exec/src/winjob.rs:66-102`):

```rust
// prick@2711e96:crates/prick-exec/src/winjob.rs:66-102
pub fn create_kill_on_close() -> io::Result<Self> {
    let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = Self { handle };

    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

    let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
        .map_err(|_| io::Error::other("job object limit structure is implausibly large"))?;

    let ok = unsafe {
        SetInformationJobObject(
            job.handle,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size,
        )
    };
    if ok == FALSE {
        return Err(io::Error::last_os_error());
    }

    Ok(job)
}
```

The limit struct is zeroed and only `LimitFlags` is set to `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
no breakaway flag is set.
`Job` does not expose its raw handle or a `TerminateJobObject` wrapper;
`rg -n 'TerminateJobObject'` under `crates/prick-exec/src` found no match.
`Drop` calls `CloseHandle` once
(`crates/prick-exec/src/winjob.rs:131-143`):

```rust
// prick@2711e96:crates/prick-exec/src/winjob.rs:131-143
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
        }
    }
}
```

The module documentation states the intended mechanism:
the last handle closing terminates the whole tree when the supervisor exits
for any reason,
including being killed
(`crates/prick-exec/src/winjob.rs:10-20`).

### Assigning processes and containing the caller or a child

`Job::assign` is public and takes a raw `HANDLE`
(`crates/prick-exec/src/winjob.rs:105-128`):

```rust
// prick@2711e96:crates/prick-exec/src/winjob.rs:105-128
/// Adds a process to the job.
///
/// # Safety
///
/// `process` must be a live process handle with `PROCESS_SET_QUOTA` and
/// `PROCESS_TERMINATE` access, and must stay live for the duration of the
/// call. In practice it comes from `Child::as_raw_handle`, whose `Child`
/// outlives the call.
///
/// # Errors
///
/// Whatever `AssignProcessToJobObject` reported. The common failure is a
/// process that already belongs to a job that forbids nesting, which only
/// happens on Windows 7 and earlier.
pub unsafe fn assign(&self, process: HANDLE) -> io::Result<()> {
    let ok = unsafe { AssignProcessToJobObject(self.handle, process) };
    if ok == FALSE {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

The crate's own launch path `run` on Windows creates the job,
spawns a child,
assigns that child's handle,
waits for it,
then drops the job and exits with the child status
(`crates/prick-exec/src/launch.rs:224-264`):

```rust
// prick@2711e96:crates/prick-exec/src/launch.rs:224-248
let job = crate::winjob::Job::create_kill_on_close()
    .map_err(|source| LaunchError::Io { program: "prk".to_owned(), source })?;

let mut child =
    command.spawn().map_err(|source| LaunchError::from_io(resolved.as_os_str(), source))?;

// There is a window between spawn and assignment in which the child could
// create a grandchild outside the job. Closing it needs CREATE_SUSPENDED
// and a handle to the initial thread, which std does not expose. The
// exposure is microseconds at process start, before the child's own `main`
// has run.
// SAFETY: `child` owns the process handle and is alive across the call, so
// the handle is live and carries the access rights a `spawn` produces.
let assigned = unsafe { job.assign(child.as_raw_handle()) };
if let Err(source) = assigned {
    let _ = child.kill();
    return Err(LaunchError::Io { program: "prk".to_owned(), source });
}

let status =
    child.wait().map_err(|source| LaunchError::from_io(resolved.as_os_str(), source))?;

// Dropping `job` closes the last handle, which terminates anything the
// child left behind. That is the whole point of KILL_ON_JOB_CLOSE.
drop(job);
```

Consequences from this source:

- `run()` contains only the child it starts and that child's descendants.
  The calling process stays outside the job and acts as the supervisor,
  holding the job handle while it waits.
  If the calling process is killed abruptly,
  its job handle closes and kill-on-close ends the child tree.
  If the worker called `run()` to launch the worker work,
  it would become a supervisor with a child process or a re-exec stage,
  which is an extra process the accepted design does not have.
- The crate has no current-process assignment helper:
  `rg -n 'GetCurrentProcess'` under `crates/prick-exec/src` finds only
  `winsec.rs:65,145,149` where it opens the current process token for a SID,
  not in `winjob` or `launch`.
  A program that depends on `prick-exec` as a library can use the public
  `winjob::Job::create_kill_on_close` and `Job::assign` directly,
  and can pass its own process handle obtained with its own Win32 call
  through its own `windows-sys` or `windows` dependency.
  That path can contain the caller itself before it starts children,
  with no extra supervisor process,
  but it is caller-written unsafe code with no upstream helper or test.
- The launch path assigns after `spawn`:
  it does not use `CREATE_SUSPENDED`,
  `ResumeThread`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  or current-process assignment.
  The source comment at `launch.rs:230-234` records a window in which
  a child could create a grandchild outside the job before assignment;
  the comment claims the exposure is microseconds before the child's `main` runs.
- The job has no `TerminateJobObject` call or safe terminate method.
  The only end path is dropping `Job`,
  which closes its only handle.
  If the worker has assigned itself to that job,
  dropping `Job` kills the worker and its descendants together;
  if the worker exits after seeing its pipe close,
  the kernel closes the handle and ends descendants by kill-on-close.

### Fit to the async-prompt lifecycle and additions beyond the job object

- Library dependency:
  the program can depend on `prick-exec` as a Rust library crate;
  crates.io reports `has_lib: true`,
  `src/lib.rs` exports `LaunchSpec`,
  `run`,
  `cmdline`,
  `error`,
  `guard` and `signal`,
  and exposes `winjob` and `winsec` on Windows
  (`crates/prick-exec/src/lib.rs:58-66`).
  It is synchronous `std` code;
  no async runtime is required or pulled by the manifest,
  and the job path adds no sandbox.
- No extra process for the direct `Job` path:
  a worker can create `Job::create_kill_on_close`,
  assign its own process handle,
  keep the `Job` value alive,
  and let its exit or drop close the handle.
  This avoids a supervisor process but needs the caller's own `GetCurrentProcess` call and a direct Win32 dependency.
- Extra process for the crate's `run` path:
  `run` is the crate's main exported launch API;
  on Windows it supervises a spawned child and never returns on success
  (`launch.rs:147-169,224-264`).
  Using it as the worker's launch path puts a supervisor process in front of the actual worker child,
  which is a design change for the owner under H5,
  not an unstated liberty.
- What it adds beyond the job object:
  secret environment injection through `secrecy`
  (`LaunchSpec::with_secrets`,
  `launch.rs:78-110`),
  a loader-control environment guard (`guard.rs`),
  PATHEXT-aware program resolution through `which`,
  Windows `.cmd` and `.bat` command-line escaping (`cmdline.rs`,
  449 lines),
  Unix signal disposition and mask restoration (`signal.rs`,
  `libc`),
  a Windows console control handler installed once per process
  (`winjob.rs:145-185`),
  and Windows owner-only file and ACL helpers in the public `winsec` module
  (`winsec.rs`,
  829 lines).
  Those make the dependency's audited source surface much larger than the 218-line `winjob.rs` and its job calls.
- PowerShell pipe:
  the crate contains no pipe polling,
  no prompt lifecycle,
  and no awareness of the PowerShell host;
  the worker still watches the design's pipe and exits or drops the job.
  No process number is stored by the shell and no shell job-control state changes.

## Tests and CI

- CI workflow `.github/workflows/ci.yml`:
  `rust-test` runs on `ubuntu-24.04`,
  `macos-15` and `windows-2025`
  (`ci.yml:299-310`) with `mise run test:rust`,
  which is `cargo nextest run --workspace --all-features --locked`
  (`mise.toml:380-382`).
  The Windows job also runs `mise run lint:rust` for the `cfg(windows)` halves of `prick-exec`,
  `prick-auth` and `prk` and for Windows-only test files
  (`ci.yml:328-340`),
  and runs `test:rust:system-proxy` for `prick-api`.
  Doc tests run on `ubuntu-24.04` only.
  CI has a `rust-deny` job (`ci.yml:350-361`).
  `rust-miri` is gated on `prick-core` changes only
  (`ci.yml:366-376`),
  and `crates/prick-core` is `#![forbid(unsafe_code)]`;
  `docs/contributing/testing.mdx:137-145` states miri cannot reach the `unsafe` in `prick-exec`,
  so the Win32 job FFI has no miri coverage.
  The fuzz workflow covers `prick-core`,
  `prick-api`,
  `prick-auth` and `fuzz/` only;
  `ci.yml:171-174` states `prick-exec` and `prk` are never fuzzed.
- Unit tests in `winjob.rs` (`crates/prick-exec/src/winjob.rs:189-217`):
  `a_job_can_be_created_and_dropped` only creates and drops a job,
  `the_handler_claims_interrupts_and_declines_shutdown` checks the console handler constants,
  and `installing_the_handler_is_idempotent` checks handler installation.
- Integration tests:
  `tests/launch.rs` drives the `prick-exec-child` fixture through `run`,
  asserting exit codes,
  missing program 127,
  argv preservation,
  empty arguments,
  secret passing,
  guard refusal and opt-in,
  no value leak,
  and no leak to an unrelated variable;
  on Windows these tests execute the job creation and assignment path
  implicitly but assert nothing about job membership or kill-on-close.
  `tests/windows_batch.rs` (Windows only) exercises `cmd.exe` escaping against a real `cmd.exe`,
  also through `run`.
  `tests/windows_owner_only.rs` (Windows only) tests the `winsec` file ACL helpers.
  `tests/unix_exec.rs` is Unix only.
  `docs/contributing/testing.mdx:242-247` lists the `prick-exec` integration tests as the launch path.
- Test gaps found in the tagged tree:
  no test calls `Job::assign` directly or assigns the current process;
  no test creates a child and grandchild under kill-on-close and asserts they end on drop or abrupt kill;
  no test exercises the PowerShell host pipe.
- Source quality:
  workspace lints make `unsafe_code` a warning and deny `panic`,
  `unwrap_used`,
  `exit`,
  `print_stdout`,
  `print_stderr`,
  `dbg_macro`,
  `todo` and `unimplemented` (`Cargo.toml:140-170`);
  `prick-exec` lifts `unsafe_code` with `#![allow(unsafe_code)]`
  and the crate documentation says every `unsafe` block carries a `SAFETY`
  comment (`crates/prick-exec/src/lib.rs:27-66`);
  the job calls carry those comments.
  Also no fuzz target,
  mutation configuration or coverage configuration
  for `prick-exec` was found.

## Maintenance sample

- Releases and versions:
  crates.io has 10 non-yanked versions of `prick-exec`,
  from `2026.819.0` on 2026-08-19T16:27:26Z through `2026.1213.0` on 2026-12-13T18:08:38Z;
  the repository has matching CLI releases and docs releases,
  with `v2026.1213.0` published 2026-12-13T18:07:05Z
  and tag at commit `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d`.
  The latest main commit `2711e96d1e34` on 2026-12-14 is pull request 108
  after the latest release;
  no `CHANGELOG` or release-notes file was found in the repository.
- Issues:
  the public issue tracker has one actual issue in any state:
  issue 34,
  authored by `yashau`,
  created 2026-08-20T22:05:10Z,
  closed 2026-08-20T22:18:58Z,
  zero comments.
  No open,
  stale,
  unanswered,
  compatibility or security issue is present.
  This is low-signal tracker activity,
  not a health claim.
- Pull requests:
  search reports 107 pull requests;
  the 10 most recently updated are 108,
  107,
  106,
  105,
  104,
  103,
  102,
  101,
  99 and 100.
  All ten were authored and merged by `yashau`,
  all merged on the same day they opened,
  and none has a human review;
  pull request 102 has one `COMMENTED` review from `github-advanced-security[bot]`,
  and pull request 105 has one comment by `yashau` with CI timings.
  Older sampled pull requests include four `dependabot[bot]` pull requests
  closed without merge and several `yashau` pull requests merged same day.
- Maintainer concentration:
  issue,
  pull request,
  release and merge activity in the sample is concentrated in `yashau` (commit author also appears as Ibrahim Yashau);
  no second maintainer or organisation appears.
- Maintenance view:
  active repository with frequent releases and same-day self-merges,
  a single maintainer,
  a young project created 2026-08-15,
  almost no public issue tracker activity,
  and no external human review in the recent pull-request sample.
  No abandonment or succession notice was found.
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
  with a Windows job-object module.
  Licence passes:
  `MIT` is compatible with `LGPL-3.0-or-later`.
  Source is inspectable and maps to the published package by release tag,
  commit,
  `.cargo_vcs_info.json`,
  matching checksum and identical `src` content;
  there is no build script,
  prebuilt artifact,
  native artifact or generated code in the candidate or `prick-core`.
  Platform support passes:
  Windows x64 is served by `windows-sys` `0.61` declarations and CI runs native tests on `windows-2025`.
  Security boundary is establishable from source:
  `Job` has a private handle and is not `Clone`,
  `Drop` closes it once,
  every unsafe block has a `SAFETY` comment,
  and the job path performs no network or credential operation.
  Reproducible validation has an inspectable path through the published crates.io package and upstream Windows CI.
  H1,
  H2,
  H3,
  H4 and H5 are supported by source:
  `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject`,
  default child inheritance with no breakaway flags,
  and public `Job` API calls that a worker can drive directly without an extra supervisor process,
  no async runtime,
  no mandatory sandbox,
  no stored process number and no shell job-control change.
  Using `run` instead would add a supervisor process,
  recorded as an H5 design change for the owner.
- Counterevidence and limits to carry into validation and scoring:
  - no candidate code ran here;
    prompt-end,
    host-exit and host-kill behavior are unverified at runtime;
  - upstream has no test of `Job::assign`,
    kill-on-close over a descendant tree,
    self-assignment,
    or the PowerShell host pipe;
  - the crate's own launch path contains only its spawned child,
    leaves the caller outside the job,
    and runs with a recorded spawn-to-assignment window before child `main`;
  - no current-process assignment helper or safe terminate method exists;
    self-assignment needs caller-side raw Win32 handle code and unsafe `Job::assign`,
    and dropping a self-assigned job kills the worker too;
  - the dependency adds the whole `prick-core` secrets-manager core,
    `secrecy`,
    `thiserror`,
    `which`,
    Windows ACL code,
    cmdline escaping and environment/launch machinery beyond the job object;
  - none of `prick-exec`,
    `prick-core`,
    `secrecy`,
    `thiserror`,
    `which` or `windows-sys` is in `rust-catalog.toml`,
    so repository adoption needs catalog entries and `file-enforcer` sync;
  - `.cargo_vcs_info.json` marks the published build `dirty: true`,
    though the published `src` matches the tagged clone source;
  - single maintainer,
    young project,
    one issue total,
    no human review in the recent pull-request sample,
    and no changelog file.
- Validation items for the Windows x64 guest task:
  replay the prompt cycle with the worker depending on `prick-exec` at this revision and checksum;
  verify whether the worker uses public `winjob::Job` with self-assignment
  before spawning children,
  or `run` with a supervisor child,
  and record which topology the owner accepts;
  verify the worker and descendants,
  including `git` and a child that starts a grandchild,
  end on prompt end by pipe close,
  on PowerShell host exit and on PowerShell host kill;
  verify abrupt worker kill closes the job handle and ends descendants;
  verify normal worker exit and `Job` drop behavior;
  confirm nested job behavior when the PowerShell host or terminal already holds a job.
- Recommendation and score:
  none;
  scoring and ranking wait on finalist validation.
