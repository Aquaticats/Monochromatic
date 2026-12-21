# Targeted evidence: warrantor-warrant 1.0.0

Status:
unapproved and non-final.
Agent-written on 2026-12-20 for the vet report
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It records no score,
ranking or recommendation and edits no vet report.
Every behaviour claim here rests on the cited published source,
repository source or registry API response;
no candidate code was built,
tested,
imported or run,
and the external execution gate is not passed.
Read-only source and API evidence was collected and checked;
what is open is listed under `Open items and evidence limits`.

## Candidate identity, provenance and access

- Candidate:
  `warrantor-warrant` `1.0.0`,
  crates.io crate `warrantor-warrant`.
- Repository:
  `MuVeraAI-Corporation/Warrantor`,
  default branch `main`.
- Published archive:
  `https://static.crates.io/crates/warrantor-warrant/warrantor-warrant-1.0.0.crate`,
  downloaded 2026-12-20;
  `sha256sum` matched the crates.io checksum `8aa042ed9031f5ab194cdaf198c0593fa794817c1fe903d493394fe1fc7ee046`.
  The archive unpacks to `warrantor-warrant-1.0.0/`.
- Published metadata:
  crates.io `GET https://crates.io/api/v1/crates/warrantor-warrant`
  and `.../warrantor-warrant/1.0.0/dependencies`,
  accessed 2026-12-20;
  version `1.0.0`,
  licence `Apache-2.0`,
  `has_lib: true`,
  `bin_names: ["warrantor"]`,
  edition `2021`,
  crate size `82127`,
  published `2026-08-12T16:23:37.710732Z` by `invincible-jha`,
  one version,
  not yanked.
- Published VCS mapping:
  `warrantor-warrant-1.0.0/.cargo_vcs_info.json` records `sha1: f463216d057754df4a03d1bffd22038fc2b89075`,
  `path_in_vcs: rust/warrant`.
  GitHub commit `f463216d057754df4a03d1bffd22038fc2b89075` is dated `2026-08-12T16:18:26Z`.
- Repository clone:
  `gh repo clone MuVeraAI-Corporation/Warrantor <scratch>/Warrantor -- --depth 1`
  (scratch path omitted under the run brief),
  HEAD `6f4138483fa9c7801047016229fd01adcba476cf`,
  dated `2026-09-06T20:57:39Z`,
  the commit the vet report recorded.
- Provenance difference:
  the published `1.0.0` archive maps to `f463216d057754df4a03d1bffd22038fc2b89075`,
  while GitHub tag `v1.0.0` points to commit `66d9982c94d88115eba106d08e2c2cfb50a2ce4a`
  (`2026-08-12T22:47:20Z`),
  which is ahead of the published commit;
  the repository `main` HEAD cloned for this task is `6f4138483fa9`.
  The published archive is the artefact a `warrantor-warrant = "1.0.0"` dependency resolves,
  so its `src` and `Cargo.toml` are the primary source here.
  The repository HEAD `rust/warrant/src/supervise.rs` keeps the same job-object code
  and adds tests and different termination code;
  repository HEAD also adds many modules and same-author dependencies absent from published `1.0.0`.
- Licence:
  published `Cargo.toml:24` sets `license = "Apache-2.0"`;
  repository `LICENSE` is the Apache License 2.0 text and `NOTICE` names MuVera AI and contributors.
  Direct dependencies checked through crates.io version metadata are permissive:
  `ed25519-dalek` `2.2.0` `BSD-3-Clause`,
  `hex` `0.4.3`,
  `rand` `0.8.7`,
  `serde` `1.0.229`,
  `serde_json` `1.0.151`,
  `sha2` `0.10.9`,
  `thiserror` `1.0.69` and `ureq` `2.12.1` all `MIT OR Apache-2.0`,
  and same-author `warrantor-authority-spec` `1.0.0` and `warrantor-trust-core` `1.0.0` are `Apache-2.0`.
  A transitive licence closure for all locked packages was not resolved.
- Evidence commands and boundaries:
  read-only `gh repo clone`,
  `curl` to crates.io and static.crates.io,
  `gh api` reads of repository,
  commits,
  releases,
  tags,
  issues and pull requests,
  `rg`,
  `wc`,
  `diff`,
  `sha256sum` and local parsing of `Cargo.lock`.
  Commands ran on the Linux x64 workstation without a container or VM,
  with no credential,
  home-directory mount or network service change;
  no candidate command tree or build was executed.
  Access date for every URL and API query is 2026-12-20.

## Library usability and what it adds

- A program can depend on it as a library:
  published `Cargo.toml:27-29` declares `[lib] name = "warrantor_warrant" path = "src/lib.rs"`,
  crates.io reports `has_lib: true`,
  and `src/lib.rs:43` exports `pub mod supervise`.
  The published archive also declares a binary `warrantor`
  (`Cargo.toml:31-33`),
  and its seven integration test targets (`Cargo.toml:35-61`).
- The library surface is much broader than a job-object wrapper:
  published `src/lib.rs:35-44` exports `adapters`,
  `daemon`,
  `mcp`,
  `mcp_endpoints`,
  `proxy`,
  `settle`,
  `staging`,
  `store`,
  `supervise` and `worktree`.
  The crate README describes a warrant authority layer with signed warrants,
  capability tokens,
  staged effects,
  settlement,
  an MCP proxy and an isolated git worktree
  (`warrantor-warrant-1.0.0/README.md:1-31`).
  Its README status says "Pre-1.0" despite the crates.io and manifest version `1.0.0`
  (`warrantor-warrant-1.0.0/README.md:89-91`).
- It adds a supervisor process model for the job-object path:
  `Supervisor` owns one job and one `Option<Child>`
  (`src/supervise.rs:80-85`),
  creates the job before spawning
  (`src/supervise.rs:94-100`),
  spawns one child and assigns that child after `spawn` returns
  (`src/supervise.rs:152-165`).
  The CLI's `warrantor run` additionally detaches a supervisor daemon from the terminal
  (`src/bin/warrantor.rs:643-665`),
  and `spawn_detached` sets `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP` on Windows
  (`src/supervise.rs:271-280`),
  which is the opposite of ending a worker with its PowerShell host.
  The library's `supervise::Supervisor` can be used without that CLI daemon.
- It adds no direct async runtime to the `Supervisor` API:
  `Supervisor` uses `std::process::{Child, Command, Stdio}`
  (`src/supervise.rs:35-36`) and polling with `std::thread::sleep`
  (`src/supervise.rs:188-197`).
  Its declared dependency closure still brings `tokio`,
  `tonic`,
  `axum`,
  `prost`,
  `prost-build` and `rustls`/`ring` through the same-author crates and `ureq`;
  see the dependency-surface bullet in `Library usability and what it adds`.
- It adds no OS sandbox module in published `1.0.0`:
  the published module list has worktree isolation and an MCP proxy,
  not a process sandbox.
  Repository HEAD adds modules such as `sandbox`,
  `stop`,
  `egress` and `guard`
  (`rust/warrant/src/lib.rs:35-77`);
  those are not in the published `1.0.0` dependency a program resolves.
- Dependency surface of published `1.0.0`:
  published `Cargo.toml:63-98` declares ten direct dependencies,
  `ed25519-dalek`,
  `hex`,
  `rand`,
  `serde`,
  `serde_json`,
  `sha2`,
  `thiserror`,
  `ureq`,
  `warrantor-authority-spec` and `warrantor-trust-core`.
  The archive's `Cargo.lock` resolves 201 locked packages reachable from `warrantor-warrant`;
  the same-author chain is `warrantor-warrant` to `warrantor-trust-core` and
  `warrantor-authority-spec` to `warrantor-api` `1.0.0`.
  `warrantor-api` `1.0.0` depends on `tonic` `0.12` (which brings `tokio` and `axum`),
  `prost`,
  `prost-types`,
  `serde` and build-dependency `tonic-build`,
  and has a build script that shells out to `protoc`
  (`warrantor-api-1.0.0/Cargo.toml:13,35-56` and `warrantor-api-1.0.0/build.rs:1-78`).
  The repository CI comment at `.github/workflows/ci.yml:109-115` confirms that
  `warrantor-api`'s build script needs `protoc` on both Linux and Windows.
  `ureq` `2.12.1` brings `rustls`,
  `rustls-pki-types` and `webpki-roots` in the lock.
- Source size:
  published `src` has 13 Rust files and 4,546 lines by `wc -l`;
  `tests` has 7 Rust files and 2,397 lines;
  the whole archive has 25 files.
  The job-object path itself is the 124-line private `windows_job` module
  (`src/supervise.rs:315-443`) plus `Supervisor` in `src/supervise.rs:80-214`.
- Repository HEAD,
  not the published `1.0.0` tarball,
  has a much larger `rust/warrant` manifest:
  it adds same-author path dependencies on `warrantor-evidence`,
  `warrantor-notary`,
  `warrantor-egress`,
  `warrantor-egress-filter`,
  `warrantor-containment-conformance`,
  `warrantor-kill-switch-core`,
  `warrantor-spend` and `warrantor-credential-vault`
  (`rust/warrant/Cargo.toml:34-96`),
  and its `src/supervise.rs` delegates `terminate_group` to `warrantor_kill_switch_core::TreeKiller`
  (`rust/warrant/src/supervise.rs:218-224`).
  A program depending on crates.io `1.0.0` gets the published surface,
  not HEAD's.

## Source ranges and excerpts

The excerpts in this section are from the published `warrantor-warrant-1.0.0` archive
(`warrantor-warrant-1.0.0/src/...`),
which matches the crates.io checksum.
The repository HEAD line numbers are quoted separately where they differ.

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:357-381
    #[repr(C)]
    #[derive(Default)]
    struct ExtendedLimitInformation {
        basic_limit_information: BasicLimitInformation,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: u32 = 9;

    extern "system" {
        fn CreateJobObjectW(attributes: *mut core::ffi::c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(
            job: Handle,
            class: u32,
            info: *const core::ffi::c_void,
            length: u32,
        ) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }
```

`BasicLimitInformation` is declared at `src/supervise.rs:330-344` with `per_process_user_time_limit`,
`per_job_user_time_limit`,
`limit_flags`,
working-set sizes,
`active_process_limit`,
`affinity`,
`priority_class` and `scheduling_class`.

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:388-420
    impl Job {
        pub fn create() -> Result<Self, String> {
            // SAFETY: null attributes and name are the documented "unnamed default job" form.
            let handle = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
            if handle.is_null() {
                return Err(format!(
                    "CreateJobObject failed: {}",
                    std::io::Error::last_os_error()
                ));
            }

            let mut info = ExtendedLimitInformation::default();
            info.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            // SAFETY: `info` matches the layout the class expects, and its size is passed exactly.
            let ok = unsafe {
                SetInformationJobObject(
                    handle,
                    JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                    std::ptr::addr_of!(info).cast(),
                    u32::try_from(std::mem::size_of::<ExtendedLimitInformation>())
                        .map_err(|_| "job info struct is impossibly large".to_string())?,
                )
            };
            if ok == 0 {
                let e = std::io::Error::last_os_error();
                // SAFETY: the handle came from CreateJobObject and has not been closed.
                unsafe { CloseHandle(handle) };
                // Failing here means the kill-on-close flag is NOT set. Returning a job without it
                // would look supervised while orphaning on every crash.
                return Err(format!("SetInformationJobObject failed: {e}"));
            }
            Ok(Self { handle })
        }
```

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:422-432
        pub fn assign(&self, process: RawHandle) -> Result<(), String> {
            // SAFETY: both handles are live; `process` comes from a Child we still own.
            let ok = unsafe { AssignProcessToJobObject(self.handle, process.cast()) };
            if ok == 0 {
                return Err(format!(
                    "AssignProcessToJobObject failed: {}",
                    std::io::Error::last_os_error()
                ));
            }
            Ok(())
        }
```

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:435-442
    impl Drop for Job {
        fn drop(&mut self) {
            // This close is the kill. Everything still in the job dies here, which is the whole
            // point: it happens on a crash and on a panic, not only on a tidy exit.
            // SAFETY: the handle came from CreateJobObject and is closed exactly once.
            unsafe { CloseHandle(self.handle) };
        }
    }
```

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:152-168
        let child = command.spawn().map_err(|e| format!("spawn {program}: {e}"))?;
        let pid = child.id();

        #[cfg(windows)]
        {
            // Assign before returning. A child that started but is not in the job is precisely the
            // orphan this module exists to prevent, so a failure here kills it immediately.
            use std::os::windows::io::AsRawHandle;
            if let Err(e) = self.job.assign(child.as_raw_handle()) {
                let mut child = child;
                let _ = child.kill();
                return Err(e);
            }
        }

        self.child = Some(child);
        Ok(pid)
    }
```

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:203-214
    pub fn terminate(&mut self) -> Result<(), String> {
        let Some(child) = self.child.as_mut() else {
            return Ok(());
        };
        let pid = child.id();
        // Group kill first, so children the agent spawned go too. Killing only the direct child
        // would leave exactly the descendants this is meant to catch.
        terminate_group(pid);
        let _ = child.kill();
        let _ = child.wait();
        Ok(())
    }
```

```rust
// warrantor-warrant-1.0.0:src/supervise.rs:218-238
pub fn terminate_group(pid: u32) {
    #[cfg(windows)]
    {
        let root = std::env::var("SYSTEMROOT").unwrap_or_else(|_| r"C:\Windows".to_string());
        let taskkill = Path::new(&root).join("System32").join("taskkill.exe");
        let _ = Command::new(taskkill)
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        // Negative pid addresses the group, which setsid made equal to the agent's pid.
        let _ = Command::new("kill")
            .args(["-KILL", &format!("-{pid}")])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
```

The job module is private:
`mod windows_job` at `src/supervise.rs:319-320` has no `pub`,
and `Job` is public only inside that private module.
`Supervisor` exposes `new`,
`describe`,
`spawn`,
`wait`,
`wait_until` and `terminate`
(`src/supervise.rs:87-215`),
and its fields are private `job` and `child` (`src/supervise.rs:80-85`).
No public function assigns the current process or an arbitrary handle to the job;
`assign` is callable only from `Supervisor::spawn` with the child it just spawned.
There is no `TerminateJobObject` call in the published source.

The crate denies unsafe code globally and allows it only in `supervise`:
`#![deny(unsafe_code)]` is at `src/lib.rs:32`,
and `#[allow(unsafe_code)]` appears at `src/supervise.rs:118,248,319`.
`rg -n 'unsafe' src` on the published archive matched only `src/lib.rs:28-32`
and `src/supervise.rs` lines `118,133,248,282,299,316-319,391,402,414,424,440`.

## Hard-constraint records

### H1 worker and descendants end at prompt end and on host exit or kill

Status:
pass on the job mechanism at source evidence;
conditional on caller integration and on the supervisor-process design change recorded under H5.
Rest on published source only;
no runtime test ran.

Evidence:

- `Job::create` creates an unnamed job with null attributes and name,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `SetInformationJobObject`
  with class `JOB_OBJECT_EXTENDED_LIMIT_INFORMATION`,
  and closes the handle if `SetInformationJobObject` fails
  (`src/supervise.rs:388-420`).
- No breakaway limit flag is set anywhere in the module;
  only `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is written
  (`src/supervise.rs:399-400`).
  By the Microsoft Learn `Job Objects` behaviour already recorded in the vet report,
  descendants created by an assigned process join the job by default.
- `Job::drop` calls `CloseHandle` on the job handle
  (`src/supervise.rs:435-442`);
  with kill-on-close set,
  closing the last handle ends all processes in the job.
  `Supervisor` declares `job` before `child` (`src/supervise.rs:81-85`),
  so dropping a `Supervisor` drops the job before the child handle.
- The job handle lives in the process that holds `Supervisor`,
  not in the PowerShell host.
  When the PowerShell host exits or is killed,
  its pipe handle closes;
  the crate provides no pipe watcher,
  so the caller must notice that close,
  drop the `Supervisor` or exit,
  and then kill-on-close ends the child tree.
  If the holder process is killed abruptly,
  the kernel closes its job handle and kill-on-close ends the tree.
- The crate also exposes `terminate`,
  which on Windows in published `1.0.0` runs `taskkill.exe /PID <pid> /T /F`
  through a child process and then calls `child.kill()` and `child.wait()`
  (`src/supervise.rs:203-238`).
  That is an extra spawned `taskkill.exe` beyond the job object,
  and `terminate` does not close the job handle by itself;
  the handle closes when the `Supervisor` is dropped.
- Counterevidence and risk:
  `Supervisor::spawn` runs `command.spawn()` before `AssignProcessToJobObject`
  (`src/supervise.rs:152-165`).
  It does not start the child suspended,
  so a child can create descendants between `spawn()` returning and the assignment call;
  those descendants would not be in the job.
  If assignment fails,
  the code kills the direct child but does not enumerate or kill any descendant created in that window.
  The module docs also state that if the spawning process is already inside an outer job,
  the new job is nested and an outer job close still ends the inner job
  (`src/supervise.rs:26-33`).
  Migration from the PowerShell prototype or a job-holding parent therefore inherits the
  nested-job behaviour and the spawn-to-assign race as validation items.

### H2 one job object for the worker and every process it starts

Status:
conditional at source evidence.
The crate creates one kill-on-close job and can put a child it starts and that child's descendants in that job,
but it cannot put the calling process itself in the job.
Rest on published source only.

Evidence:

- `Supervisor::new` creates one `windows_job::Job`
  (`src/supervise.rs:94-100`);
  `Supervisor::spawn` starts a child command and calls `job.assign(child.as_raw_handle())`
  after spawn (`src/supervise.rs:152-165`).
- `windows_job` is a private module (`src/supervise.rs:319-320`),
  `Job` is not re-exported,
  and `Supervisor`'s `job` field is private (`src/supervise.rs:80-85`).
  There is no `assign_current_process` or public `assign` API.
  `rg -n 'AssignProcessToJobObject|assign_current|GetCurrentProcess'` on the published archive
  found only `src/supervise.rs:379` and `424` (the extern declaration and the child assignment).
- Consequence for the accepted design:
  a worker that calls `Supervisor` is outside the job and only its spawned child is inside;
  to have the worker itself inside the job,
  another process must create the `Supervisor` and spawn the worker as its child.
  The `Supervisor` struct also holds one `Option<Child>`
  (`src/supervise.rs:84`),
  so its model is one agent child with descendants,
  not a general multi-child worker.
  This is the same supervisor or re-exec design change the vet report records as an open preference for `process-wrap`,
  `command-group` and `processkit`.
  If the owner rules out a supervisor or re-exec process,
  this candidate fails H2 and H5 for direct use by the worker.

### H3 no stored process number, shell job changes or inter-prompt process

Status:
pass on source evidence for the library API.
The library does not ask the shell to store a process number or change shell jobs;
it holds a job handle and spawns one child.

Evidence:

- `Supervisor` receives `program`,
  `args` and `cwd` and starts the child itself
  (`src/supervise.rs:119-168`);
  no shell process number is passed in.
- On Windows,
  `terminate_group` computes a taskkill invocation from the child pid
  (`src/supervise.rs:218-228`);
  the pid comes from the `Child` the crate holds,
  not from shell state.
- The crate does not create a process that persists between prompts by itself;
  per-prompt creation and dropping must be done by the caller.
  The repository CLI's daemon does outlive the terminal (`src/bin/warrantor.rs:643-665`),
  so a caller must not use `warrantor run` or `spawn_detached` for the prompt cycle.
- There is no shell integration,
  `$!` handling or background-job count change in the crate.

### H4 licence, inspectability and provenance

Status:
pass.
The crate is Apache-2.0 and inspectable from crates.io and the public repository;
the archive checksum maps the fetched tarball to the crates.io version.

Evidence:

- Published `Cargo.toml:24` sets `license = "Apache-2.0"`;
  repository `LICENSE` and `NOTICE` are Apache 2.0 with copyright 2026 MuVera AI Corporation.
- Direct external dependencies are permissive:
  `ed25519-dalek` `2.2.0` is `BSD-3-Clause`;
  the other seven external direct dependencies are `MIT OR Apache-2.0`;
  the two same-author direct dependencies are `Apache-2.0`
  (crates.io version metadata,
  accessed 2026-12-20).
  Apache-2.0 and those permissive licences are compatible with the repository's `LGPL-3.0-or-later`;
  the transitive licence closure is not resolved in this record.
- Source is plain Rust in the published `.crate` archive,
  no prebuilt artifact is shipped,
  the candidate manifest has `build = false` (`Cargo.toml:16`),
  and no lifecycle script or generated binary is in the published package.
- Build provenance wrinkle:
  the archive checksum matches crates.io;
  `.cargo_vcs_info.json` names commit `f463216d057754df4a03d1bffd22038fc2b89075`,
  while tag `v1.0.0` points to `66d9982c94d88115eba106d08e2c2cfb50a2ce4a`
  and main HEAD is `6f4138483fa9c7801047016229fd01adcba476cf`.
  The published source itself is inspectable and maps to the archive checksum;
  the tag and HEAD are later states,
  so a citation to the repository HEAD is not a citation to the published tarball.
- Counterevidence:
  a transitive same-author dependency,
  `warrantor-api` `1.0.0`,
  has a build script that runs `tonic_build` and needs `protoc` in the build environment
  (`warrantor-api-1.0.0/build.rs:1-78`;
  repository `.github/workflows/ci.yml:109-115`).
  That is inspectable build machinery but an extra build tool and network-free reproducibility item.

### H5 fit to the accepted design and extra process

Status:
open preference;
no screening hard gate failed on source evidence.
The library's job path requires an extra supervisor or re-exec process in front of the worker,
which the accepted design does not have.
It also brings the whole warrant authority library and its dependency closure.

Evidence:

- The job-object API is `supervise::Supervisor`,
  which creates a job and spawns one child (`src/supervise.rs:80-168`).
  It has no way to assign the calling worker to the job,
  so the accepted design's "one worker per prompt started by the PowerShell hook"
  does not get a job around the worker itself without a supervisor or re-exec stage.
  This is the supervisor-process preference already open in the vet report for `process-wrap`,
  `command-group` and `processkit`.
- The library adds the warrant framework in the same crate:
  `adapters`,
  `daemon`,
  `mcp`,
  `mcp_endpoints`,
  `proxy`,
  `settle`,
  `staging`,
  `store` and `worktree` are all public modules in published `src/lib.rs:35-44`,
  and the published manifest has a `warrantor` binary target (`Cargo.toml:31-33`).
  The crate README describes staged effects,
  settlement,
  an MCP proxy,
  capability tokens and an isolated git worktree (`README.md:1-31`).
  None of those is needed for the job object.
- The published dependency closure is 201 locked packages in `Cargo.lock`,
  including `tokio`,
  `tonic`,
  `axum`,
  `prost`,
  `prost-build`,
  `rustls`,
  `ring` and `warrantor-api` with its `protoc` build script,
  although `Supervisor` itself uses only `std::process` and `std::thread`.
  The archive's `Cargo.toml` declares no direct async runtime dependency.
- There is no OS sandbox in published `1.0.0`;
  worktree isolation and the MCP proxy are present in the same library,
  and HEAD adds a `sandbox` module and more same-author crates not in published `1.0.0`.
- What the shell hook and program would need:
  the hook still starts the worker as the design says and holds/closes the design's pipe;
  the program needs a supervisor or re-exec stage that creates `Supervisor`
  and spawns the actual worker child,
  watches the pipe or hosting process,
  and drops or exits so the job handle closes.
  The crate supplies neither the pipe watch nor the per-prompt lifecycle.

## Tests and CI

- Published `1.0.0` tests:
  seven integration test targets in `Cargo.toml:35-61`,
  `tests/daemon.rs`,
  `tests/github_adapter.rs`,
  `tests/mcp.rs`,
  `tests/proxy.rs`,
  `tests/settle.rs`,
  `tests/staging.rs` and `tests/warrant.rs`,
  totaling 2,397 lines by `wc -l`.
  No test of the Windows job object or `Supervisor` exists in the published archive:
  `rg -n 'Supervisor|CreateJobObject|AssignProcessToJobObject|KILL_ON_JOB_CLOSE|job_object' tests src`
  on the published archive found `Supervisor` only in `src/supervise.rs` and `src/daemon.rs`,
  and no job-object assertion in `tests`.
- Published CI:
  the workflow at the published commit `f463216d057754df4a03d1bffd22038fc2b89075`
  (`.github/workflows/ci.yml` at that commit,
  read through the GitHub contents API) has a Rust job on `ubuntu-latest` only
  (`ci-at-published-commit.yml:65-90`):
  `cargo test --workspace --all-targets` on Linux,
  with no Windows runner.
- Repository HEAD CI:
  `.github/workflows/ci.yml:89-200` adds a matrix of `ubuntu-latest` and `windows-latest`,
  runs `warrantor-warrant` tests on Windows,
  and asserts that named platform-conditional tests appear as executed.
  This Windows leg came from repository pull request 75,
  titled `ci: Windows runner for the platform-conditional Rust paths`,
  merged `2026-09-05T12:38:52Z`,
  after the `1.0.0` publish.
- Repository HEAD adds job-object tests absent from published `1.0.0`:
  `job_object_kills_the_child_tree_when_the_supervisor_drops` and `terminate_group_kills_the_grandchild_too` in
  `rust/warrant/src/supervise.rs:516-566`,
  and `rust/warrant/tests/stop_kills_tree.rs:87-130`.
  Those tests rest on repository HEAD source,
  not on the published `1.0.0` tarball.
- Fuzzing and mutation:
  the repository `.github/workflows/fuzz.yml` is a nightly `cargo-fuzz` workflow for
  `trust-core` parsers and crypto paths (`fuzz.yml:1-65`);
  no fuzz or mutation target for the job-object path was found in the published crate or in the repository search.
- Source quality notes:
  the job module is small,
  has justified unsafe blocks and inline safety comments,
  and the crate denies unsafe globally except in `supervise`;
  `BaseLimitInformation` and `ExtendedLimitInformation` are hand-declared `#[repr(C)]` structures
  with no layout test in published `1.0.0`.
  The published `Cargo.toml` has no build script and `src` is 4,546 lines of Rust;
  the repository HEAD has a much larger surface.

## Maintenance audit

- Repository metadata read with `gh api repos/MuVeraAI-Corporation/Warrantor` on 2026-12-20:
  created `2026-08-11T03:00:35Z`,
  default branch `main`,
  not archived,
  licence detector `apache-2.0`,
  stars and forks and watchers all zero,
  `open_issues_count` 3,
  `pushed_at` `2026-12-14T07:47:44Z`,
  language Rust.
- Releases and tags:
  one GitHub release `v1.0.0` published `2026-08-12T23:00:02Z`;
  one tag `v1.0.0` pointing to commit `66d9982c94d88115eba106d08e2c2cfb50a2ce4a`;
  crates.io latest and only version is `1.0.0`,
  published `2026-08-12T16:23:37Z`.
  Repository `CHANGELOG.md` has an `Unreleased` link and `1.0.0` sections (`CHANGELOG.md:767-768`);
  no later release or tag was found.
- Commit sample:
  `gh api 'repos/MuVeraAI-Corporation/Warrantor/commits?since=2025-12-20T00:00:00Z&per_page=100'` returned 100 commits;
  the newest is `6f4138483fa9` dated `2026-09-06T20:57:39Z`,
  and the sample ends at `2026-09-05T21:34:46Z` on the sixtieth commit of that day cluster.
  Commit author names in the sample are `Claude Code (Opus 5)` (60),
  `Claude Code (Fable 5.1)` (38),
  `Claude Code (Opus 4.8)` (1) and `AumOS Wave-1` (1);
  no sampled commit author is a named human maintainer.
  The repository `pushed_at` field is `2026-12-14T07:47:44Z`,
  later than the newest commit returned on `main`.
- Issues and pull requests:
  `gh api 'repos/MuVeraAI-Corporation/Warrantor/issues?state=all&per_page=100&sort=updated&direction=desc'`
  returned 78 items,
  all pull requests and zero non-pull-request issues.
  `gh api 'repos/MuVeraAI-Corporation/Warrantor/pulls?state=all&per_page=100&sort=updated&direction=desc'`
  returned 78 pull requests:
  56 by `invincible-jha` (member) and 22 by `dependabot[bot]`;
  all 56 maintainer-authored PRs have a `merged_at`,
  and 22 dependabot PRs are a mix of open and closed unmerged.
- Ten most recently updated pull requests by API order:
  49,
  38,
  45,
  68,
  39,
  50,
  40,
  46,
  48 and 41,
  all authored and merged by `invincible-jha`,
  with zero reviews,
  zero review comments and zero issue comments on each,
  and merge latencies from about four hours to eleven minutes on the sampled dates
  (`gh api repos/.../pulls/<n>`,
  `.../reviews`,
  `.../issues/<n>/comments`).
  The sample of recent dependabot PRs 78,
  77,
  72,
  76 and 71 has no reviews,
  only bot comments about missing labels and one bot comment closing two as superseded;
  PR 78 is open from `2026-10-26`,
  PR 76 open from `2026-10-01`,
  and PR 71 open from `2026-08-24`.
- Maintainer concentration:
  repository `MAINTAINERS.md` names one maintainer,
  `@invincible-jha`,
  for overall direction,
  authority semantics and release;
  all maintainer PRs and releases in this sample are by that account,
  with no reviewer comments or approvals on the sampled pull requests.
  Commits are attributed to automated agent names rather than a human author name;
  the API shows no second maintainer in the sample.
- Maintenance reading:
  active burst in August to early September 2026 with many same-day self-merged PRs,
  one release in August 2026,
  repository HEAD after the release has Windows CI and job-object tests that were never released in `1.0.0`,
  open dependabot PRs left unanswered for months,
  zero non-pull-request issues.
  This is low-signal external review and a single-maintainer project,
  not evidence of a second maintainer or a responsive public issue tracker.
  It is a maintenance concern for later scoring,
  not a screening hard-gate failure.

## Open items and evidence limits

- No runtime execution:
  no cargo build,
  test,
  example,
  binary,
  script or Windows guest of `warrantor-warrant` ran.
  The job-object source was read;
  kill-on-close,
  assignment,
  drop and taskkill behaviour are from source and documented Windows API behaviour,
  not from an invocation.
  The external execution gate remains open for later finalist validation.
- No Windows host or guest was started by this run.
- The published `1.0.0` archive and the repository HEAD differ:
  published `1.0.0` has no job-object tests and no Windows CI leg;
  HEAD has the tests,
  the Windows CI leg and a different `terminate_group`,
  and its `rust/warrant` manifest and module list are larger.
  Only the published archive is the `1.0.0` dependency;
  HEAD is cited only where the vet report recorded that commit.
- Transitive dependency licence closure was not resolved;
  direct dependency licences,
  locked package names and the same-author chain were read.
  The published `Cargo.lock` has 201 locked packages reachable from `warrantor-warrant`,
  including build-dependency `tonic-build` and `protoc` via `warrantor-api`.
- The published `1.0.0` crate's test suite was not executed;
  no claim is made that the tests pass or fail.
- The maintenance sample reads repository metadata,
  the releases and tags endpoints,
  commits since `2025-12-20` (first page of 100),
  all 78 pull requests' list metadata,
  and individual details,
  reviews and comments for the ten most recently updated pull requests
  plus five recent dependabot PRs;
  it did not read every commit or every PR review.
- The repository `pushed_at` field (`2026-12-14`) and the newest commit on the sampled main
  page (`2026-09-06`) disagree in time;
  this record does not resolve which ref or operation updated `pushed_at`.
- No second-agent or second-vendor review checked this record.
  The record is unapproved and non-final.

## Outcome and reason

- Hard-gate outcome:
  no screening hard gate failed at targeted source evidence.
  Category fit passes:
  it is a Rust library crate with a `[lib]` target and public `supervise::Supervisor`.
  H1 passes on the job mechanism:
  it creates a job,
  sets kill-on-close with no breakaway flags,
  assigns a spawned child and closes the handle on drop;
  the spawn-to-assign race and the shell-pipe/host-kill path remain validation items.
  H2 is conditional on the open supervisor-process preference:
  the crate cannot assign the calling worker to the job and can contain only a child it starts,
  so it needs a supervisor or re-exec process in front of the worker,
  the same design change already open for `process-wrap`,
  `command-group` and `processkit`.
  H3 passes for the library API:
  no shell process number or shell job change.
  H4 passes on licence,
  inspectability and archive checksum,
  with a provenance note that tag `v1.0.0` and HEAD are later than the published commit,
  and a build-tool note that transitive `warrantor-api` runs `protoc`.
  H5 is the open supervisor-process preference plus the extra warrant framework and dependency closure;
  if the owner rules out a supervisor or re-exec process,
  this candidate exits on H2 and H5.
- Finalist decision:
  hard-gate confirmed at source level and becomes a finalist for the later Windows guest validation task,
  conditional on the owner's unresolved supervisor-process preference.
  It is not validated,
  scored or recommended.
  Validation items are the supervisor or re-exec topology,
  the spawn-to-assign race,
  the pipe-close path at prompt end and host exit or kill,
  the nested-job case,
  the large dependency closure including the `warrantor-api` build script and `protoc`,
  the unreleased job-object tests and Windows CI,
  and the single-maintainer maintenance sample.
