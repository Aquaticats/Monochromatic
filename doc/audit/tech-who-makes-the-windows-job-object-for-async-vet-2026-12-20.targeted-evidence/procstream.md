# Targeted source evidence: procstream 0.9.0

Not final and not approved.
Gathered on 2026-12-20 by the Pi run `target-evidence-job-object-procstream-1`
for the vet report `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.
No candidate code was executed:
nothing of `procstream` was built,
installed,
tested,
scripted or run,
and no Windows guest was started.
This file records source and metadata evidence only.
It recommends nothing,
scores nothing and ranks nothing.

## Candidate, revision and provenance

- Candidate:
  `procstream` `0.9.0`,
  [crates.io](https://crates.io/crates/procstream/0.9.0).
- Source repository:
  [`mmastrac/crok`](https://github.com/mmastrac/crok).
- Shallow clone:
  `gh repo clone mmastrac/crok <scratch>/procstream -- --depth 1` under the run scratch folder;
  source paths here are relative to that clone root.
- Checked-out commit:
  `959c675ce3eaa88e32ae83fa6a327453efbd5d28`,
  committed `2026-08-09T11:57:56-06:00`,
  author Matt Mastracci `<matthew@mastracci.com>`,
  subject `Allow override of TARGET_* vars, package up env vars with remote scripts (#40)`.
- crates.io version record:
  `0.9.0`,
  checksum `8e99701180a57050a99599511de8ee8b4d1720f4b74f5a13137425dd3269a3bb`,
  published `2026-08-09T17:58:15Z` by `mmastrac`,
  edition `2024`,
  `has_lib: true`,
  no features declared.
- Workspace version:
  root `Cargo.toml:5` sets `version = "0.9.0"`;
  `crates/procstream/Cargo.toml:4` uses `version.workspace = true`.
  The checkout has no git tag for `0.9.0` and the repository has no GitHub releases.
- Provenance:
  the public repository at the recorded commit,
  the workspace version and the crates.io publisher account agree;
  the commit is two seconds before the crates.io publish time.
  No prebuilt binary or archive is involved;
  the crate is source-only.

## Licence and dependency surface

- Declared licence:
  `crates/procstream/Cargo.toml:3` says `license = "MIT/Apache-2.0"`;
  the crates.io version record reports the same string;
  `default.nix:25-27` lists `licenses.mit` and `licenses.asl20`.
  MIT and Apache-2.0 are compatible with `LGPL-3.0-or-later`.
- Licence text:
  the repository has no root or crate `LICENSE` or `COPYING` file;
  `git ls-files` finds only `highlighting/LICENSE.md`,
  and the GitHub repository metadata reports `license: null`.
  The slash-separated form `MIT/Apache-2.0` is the manifest's exact wording.
  The missing licence text is recorded as a concern for owner review.
- Direct dependencies (`crates/procstream/Cargo.toml:11-23`):
  `vt-push-parser = "0.13"` on all targets;
  `libc = "0.2"` on `cfg(unix)`;
  `win32job = "2.0.3"`,
  `tlhelp32 = "1"` and `windows-sys = "0.61.2"` with features `Win32_System_Threading` and `Win32_System_JobObjects`
  on `cfg(windows)`.
  No optional dependencies and no `build.rs` exist in the crate.
- Transitive closure read from the workspace `Cargo.lock`:
  `vt-push-parser 0.13.1` pulls `hex 0.4.3` and `smallvec 1.15.2`;
  `win32job 2.0.3` pulls `thiserror 1.0.69`
  and `windows 0.61.3` with its `windows-collections`,
  `windows-core`,
  `windows-future`,
  `windows-link 0.1.3`,
  `windows-numerics`,
  `windows-result`,
  `windows-strings` and `windows-threading` stack
  and proc-macro build dependencies;
  `tlhelp32 1.0.3` pulls `widestring 0.4.3`
  and `winapi 0.3.9` with the `winapi-i686-pc-windows-gnu` and `winapi-x86_64-pc-windows-gnu` libraries;
  `windows-sys 0.61.2` pulls `windows-link 0.2.1`;
  `libc` is `0.2.186` in the workspace lock.
  No direct dependency is by the candidate author.
- Repository dependency policy:
  `rust-catalog.toml:163` holds `windows = ">=0.101.0"` and `rust-catalog.toml:92` holds `libc = ">=0.2.191"`.
  `procstream`,
  `win32job`,
  `tlhelp32`,
  `vt-push-parser`,
  `windows-sys` and `thiserror` do not appear in `rust-catalog.toml`.
  `win32job 2.0.3` pulls `windows 0.61.3`,
  which is below the catalog floor,
  and pulls an older `windows` family than the catalog's `windows` floor.
  `package/async-prompt/cli/Cargo.lock` already holds `windows-sys 0.61.2`
  and `libc 0.2.191`,
  but does not contain `win32job`,
  `tlhelp32`,
  `vt-push-parser` or `windows`.
  Direct manifest resolution was read;
  the transitive licence text of the dependency closure was not closed here.

## Production source for job creation, kill-on-close and assignment

`procstream` exposes `CommandJobExt::spawn_job` and a `Job` handle
(`crates/procstream/src/lib.rs:7-8`).
Its README states that it extends `std::process::Command` and that
`spawn_job` places a child in a process group on Unix or a job object on Windows
(`crates/procstream/README.md:8-13`).

```rust
// crates/procstream/src/job.rs:59-70
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_SUSPENDED: u32 = 0x00000004;
            self.creation_flags(CREATE_SUSPENDED);
        }

        let mut child = self.spawn().map_err(|e| {
            io::Error::new(e.kind(), format!("failed to spawn command {self:?}: {e}"))
        })?;

        let job = Job::adopt(&mut child)?;
```

```rust
// crates/procstream/src/job.rs:248-274
        // Create a new Job object
        let job = W::create().map_err(map_job_error)?;

        // Configure the job to terminate all child processes when the job is closed
        let mut info = job.query_extended_limit_info().map_err(map_job_error)?;
        info.limit_kill_on_job_close();
        job.set_extended_limit_info(&info).map_err(map_job_error)?;
        job.assign_process(child.as_raw_handle() as _)
            .map_err(map_job_error)?;

        // Resume the main thread for the process
        let id = child.id();
        for thread_entry in tlhelp32::Snapshot::new_thread()? {
            if thread_entry.owner_process_id == id {
                use windows_sys::Win32::Foundation::CloseHandle;
                use windows_sys::Win32::System::Threading::*;

                unsafe {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, thread_entry.thread_id);
                    if thread.is_null() {
                        return Err(io::Error::last_os_error());
                    }
                    ResumeThread(thread);
                    CloseHandle(thread);
                }
            }
        }
```

```rust
// crates/procstream/src/job.rs:161-168
#[cfg(windows)]
struct JobInner {
    /// The Job object. Dropping it terminates the tree via kill-on-close, so it
    /// also serves as the on-demand kill.
    job: std::sync::Mutex<Option<win32job::Job>>,
    /// Set once we terminate the tree.
    terminated: AtomicBool,
}
```

```rust
// crates/procstream/src/job.rs:284-307
    /// Send `sig` to the tree. Only [`Signal::Kill`] does anything on Windows:
    /// it terminates the Job (and with it every process). Graceful signals are
    /// a no-op, so escalate to `Kill`.
    pub fn signal(&self, sig: Signal) -> io::Result<()> {
        if let Signal::Kill = sig {
            self.inner.terminated.store(true, Ordering::Relaxed);
            if let Some(job) = self.inner.job.lock().unwrap().take() {
                // Terminate synchronously with a non-zero code. Kill-on-job-close
                // (via the handle drop) exits the processes with code 0, which
                // reads as clean success and hides the kill.
                use windows_sys::Win32::System::JobObjects::TerminateJobObject;
                unsafe { TerminateJobObject(job.handle() as _, 1) };
            }
        }
        Ok(())
    }

    /// Escalating tree shutdown for contexts that only hold a [`Job`] clone.
    ///
    /// Graceful signals are undeliverable on Windows, so rather than burning a
    /// grace period nothing observed, this terminates the Job immediately.
    pub fn shutdown(&self, _sig: Signal, _grace: Duration) -> io::Result<()> {
        self.signal(Signal::Kill)
    }
```

- Job creation and kill-on-close:
  `Job::adopt` calls `win32job::Job::create`,
  reads and sets the extended limit information with `limit_kill_on_job_close`,
  and then assigns the spawned child handle (`crates/procstream/src/job.rs:248-256`).
  Dropping the last `Arc<Job>` drops `win32job::Job`,
  closing the last job handle and triggering kill-on-close
  (`crates/procstream/src/job.rs:161-168`).
  `Job::signal(Signal::Kill)` takes the job handle out of the `Option`,
  calls `TerminateJobObject(job.handle(), 1)`,
  and drops the handle;
  its return value is ignored
  (`crates/procstream/src/job.rs:287-296`).
  Graceful `Interrupt` and `Terminate` signals do nothing on Windows,
  and `Job::shutdown` immediately routes to `Signal::Kill`
  (`crates/procstream/src/job.rs:284-307`).
- Assignment and child membership:
  `spawn_job` sets `CREATE_SUSPENDED`,
  spawns the child,
  then calls `Job::adopt`,
  which assigns the child handle to the job before the thread is resumed
  (`crates/procstream/src/job.rs:59-70,248-274`).
  No breakaway limits are set by this path,
  so children created by the assigned child inherit the job by default.
  The resume path uses a system-wide `tlhelp32` thread snapshot filtered by
  `owner_process_id` and calls `OpenThread` and `ResumeThread`.
- Can it contain the caller itself:
  no.
  `Job::adopt` is a private function that takes a `std::process::Child` spawned inside `spawn_job`
  (`crates/procstream/src/job.rs:47-70,234-256`);
  the public `Job` type exposes only `terminated`,
  `signal` and `shutdown`
  (`crates/procstream/src/job.rs:145-176,284-307`),
  and there is no public constructor,
  assign-current-process call or adopt-existing-process call.
  `procstream` can contain only a child it starts through `CommandJobExt::spawn_job`.
- What it needs from the shell hook and program:
  the hook still starts the process it reads as a .NET `Process`
  and holds and closes the design's pipe.
  Because `procstream` wraps a spawned `Command`,
  the hook cannot hand the already-running worker to it.
  The program needs a supervisor or re-exec stage:
  that process wraps the worker `Command` with `spawn_job`,
  forwards or reads the worker's captured output,
  and on pipe close terminates or drops the job and exits.
  If it is used inside the worker only to spawn the worker's children,
  the worker itself stays outside the job and H2's "worker and every process it starts are one job object" is not met.
  The accepted design starts the worker directly as a .NET `Process`
  and runs no supervisor of its own,
  so the supervisor requirement is an extra process recorded for the owner under H5.
- When PowerShell exits or is killed:
  the supervisor is outside the job.
  Host exit or kill closes the pipe;
  the supervisor must notice and terminate or drop the job.
  If the supervisor is killed abruptly after assignment,
  the kernel closes its job handle and kill-on-close ends the worker and descendants.
  If the supervisor dies after `self.spawn()` creates the suspended child
  but before `Job::adopt` assigns it,
  the child is a suspended orphan outside the job;
  that create-to-assign window lies between `crates/procstream/src/job.rs:66-70`
  and `crates/procstream/src/job.rs:248-256`.
- Output and threading added beyond the job object:
  `capture.rs` and `transform.rs` add typed stdout and stderr capture,
  reader threads,
  an exit watcher thread,
  ANSI stripping,
  carriage-return collapsing,
  UTF-8 sanitizing and line framing
  (`crates/procstream/src/capture.rs:1-16,264-300`;
  `crates/procstream/src/transform.rs:1-16`).
  The crate uses `std::thread`,
  `std::sync::mpsc`,
  `Mutex` and `Condvar`;
  it adds no async runtime and no Tokio dependency.
  It adds no sandbox:
  no restricted token,
  filesystem,
  registry,
  network or desktop isolation is present in the crate.

## Tests, CI and source quality

- Crate tests:
  `crates/procstream/src/transform.rs` has unit tests for the transform pipeline
  (`crates/procstream/src/transform.rs:598-599`).
  `crates/procstream/src/job.rs` tests are inside `#[cfg(all(test, unix))]`
  and spawn `sh` and `cat`
  (`crates/procstream/src/job.rs:417-554`).
  No Windows-specific job-object unit test was found in the crate.
  `crates/procstream/src/capture.rs` has no test module.
- Workspace tests:
  `crates/crok-lib/src/command.rs:115` calls `command.spawn_job(Capture::lines())`;
  `crates/crok-integration/tests/integration_tests.rs:160-164` has Windows-specific output normalization that notes
  Windows kills the tree via the job object.
  CI runs the workspace `cargo test` on `windows-latest`,
  so those broader CLI tests execute the Windows path,
  but no targeted kill-on-close or descendant test was found for `procstream` on Windows.
- CI:
  `.github/workflows/build.yml:14-35` runs `cargo test` on `ubuntu-latest`,
  `macos-latest` and `windows-latest` with the toolchain from `rust-toolchain.toml` (`1.94`);
  `.github/workflows/build.yml:37-43` runs a Nix build.
  Recent workflow runs show successful pushes to `master`
  and pull-request failures on branches followed by successful runs;
  the latest observed `master` push run succeeded on `2026-08-09`.
  CI does not run clippy or rustfmt,
  and no clippy or rustfmt configuration file was found.
- Fuzzing and mutation:
  a search for `fuzz`,
  `proptest`,
  `quickcheck`,
  `mutant` and `arbitrary` found no target or harness in the repository.
- Source size and quality:
  `crates/procstream/src` holds `capture.rs` (302 lines),
  `job.rs` (555 lines),
  `lib.rs` (20 lines) and `transform.rs` (816 lines);
  the `crate` has no generated code and no build script.
  The `unsafe` blocks cover the Win32 thread resume calls and `TerminateJobObject` call;
  `TerminateJobObject`'s Boolean result is ignored,
  and the resume loop returns an error only when `OpenThread` fails.
  Credential,
  network and filesystem boundaries do not appear in the crate;
  the trust boundary is process creation and Win32 job calls,
  plus parsing of child output through `vt-push-parser`.

## Maintenance sample

- Repository metadata at query time:
  `mmastrac/crok`,
  not archived,
  `master` default branch,
  last push `2026-08-09T17:57:56Z`,
  28 stars,
  3 forks,
  4 open issues,
  no open pull requests,
  GitHub licence detector `null`.
- Releases and changelog:
  no GitHub release and no git tag was returned for the repository.
  crates.io holds six `procstream` versions from `0.7.0` on 2026-07-05 to `0.9.0` on 2026-08-09,
  all published by `mmastrac`.
  `CHANGELOG.md:9-35` records `0.9.0` on 2026-08-09 and the `0.8.1` change
  that migrated process handling to `procstream`.
  The latest publish and the last repository commit share 2026-08-09;
  no activity appears in the sampled metadata after that date.
- Issues:
  the open issues `12`,
  `15`,
  `16` and `17` were created `2025-07-30` to `2025-08-03`,
  have no comments and no labels,
  and remain open and unanswered.
  No non-pull-request issue was created or updated in the last 12 months at access time;
  the last closed issue `5` was closed `2025-06-05`.
- Pull requests:
  the ten most recently updated pull requests `40` to `31` are all authored and merged by `mmastrac`,
  all with zero review comments and zero conversation comments,
  and merged on the same day as opened,
  with merge latency measured in minutes.
  External pull request `28` by `ojeda-e` (documentation)
  was merged by `mmastrac` on `2026-06-17` after five review comments,
  and external pull request `26` by `aljazerzen` (Nix derivation)
  was merged by `mmastrac` on `2026-05-24` after conversation in the issue comments.
  Commits since `2025-12-20`:
  52 total,
  50 by `mmastrac`,
  one by `aljazerzen` and one by `ojeda-e`.
- Maintenance reading:
  active releases and repository work clustered from July to August 2026,
  single-maintainer concentration,
  same-day self-merged changes with no review comments in the recent sample,
  stale open feature issues from 2025 with no maintainer replies,
  and no commit or release after `2026-08-09`.
  The repository is not archived;
  the sample is quiet rather than abandoned.

## Outcome and reason

- Category fit:
  pass.
  `procstream` is a Rust Cargo library crate (`crates/procstream/Cargo.toml:25-27`,
  `has_lib: true`) and can be depended on as a library,
  but its job API wraps only a spawned `Command`.
- Hard constraints:
  H1 and H2 pass on targeted source evidence for a spawned child tree:
  the job is created,
  kill-on-close is set,
  the suspended child is assigned before resume,
  descendants inherit,
  dropping the job handle closes it,
  and `Signal::Kill` calls `TerminateJobObject`.
  The create-to-assign suspended-orphan window remains,
  and the supervisor outside the job must watch the pipe and terminate or drop the job.
  H3 passes subject to the extra per-prompt supervisor process and no process kept between prompts.
  H4 passes on inspectable source and the declared `MIT/Apache-2.0` terms,
  with the missing licence text recorded as a concern.
  H5 is an open preference:
  the candidate needs a supervisor or re-exec process because it cannot contain the caller itself,
  and that design change must be stated to the owner before adoption.
- Provenance and platform:
  source is public at commit `959c675ce3ea`,
  the crates.io checksum and publisher are recorded,
  and Windows x86-64 is a declared target with CI coverage.
  No runtime validation was run here.
- Outcome:
  no screening hard gate failed,
  and targeted source evidence confirms the hard gates subject to the open items.
  It becomes a finalist for the Windows guest validation task,
  with the supervisor requirement,
  the create-to-assign window,
  the missing licence text,
  the dependency and catalog additions,
  and the Windows job-path test gap listed as validation items.
  It is not validated,
  not scored and not recommended.
- Recommendation:
  none.
- Score:
  not applicable.
