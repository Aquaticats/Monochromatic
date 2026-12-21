# Targeted source evidence: `nanosandbox` 0.4.0

Not final and not approved.
This is one candidate's targeted source evidence record for
[vet report](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Written by the run `target-evidence-job-object-nanosandbox-1`;
no second reviewer checked it.
Only the project declares work complete (rule `SGO`).

## Candidate and evidence record

- Candidate and exact version:
  `nanosandbox` `0.4.0`,
  published 2026-11-02T05:01:50.609216Z,
  crates.io version checksum `2c140d74c1e9dcc67285fd20217d1397cbdeeea917459d041bb62a65a2cdfa1f`,
  repository `https://github.com/Erio-Harrison/nanosandbox`,
  release tag `v0.4.0` at commit `043908d53f96cd88394b1b97c2a702491f80a532`,
  commit date 2026-11-02T15:58:42+11:00.
- Clone:
  shallow clone from `https://github.com/Erio-Harrison/nanosandbox` with
  `gh repo clone Erio-Harrison/nanosandbox <scratch>/nanosandbox -- --depth 1`;
  the clone's default-branch HEAD was commit `000b2992efe0c7975cdcf88f9b0b945b821d4b09`,
  dated 2026-11-06T11:36:51+11:00,
  subject `fix(linux): always a fresh scope, whose root takes controllers before this process arrives; ...`.
  The published crate's `.cargo_vcs_info.json` names `043908d53f96cd88394b1b97c2a702491f80a532`;
  `git fetch --depth 1 origin tag v0.4.0` confirmed that tag at that commit.
  `git diff --stat v0.4.0 HEAD` listed no changes under `src/platform/windows`
  and no changes to `Cargo.toml`,
  `Cargo.lock` or `docs/platform-windows.md`,
  so the Windows source citations below hold at both revisions.
- Published artifact:
  downloaded `https://crates.io/api/v1/crates/nanosandbox/0.4.0/download`;
  SHA-256 `2c140d74c1e9dcc67285fd20217d1397cbdeeea917459d041bb62a65a2cdfa1f` matched the crates.io version checksum.
  The archive holds `Cargo.toml`,
  `Cargo.toml.orig`,
  `Cargo.lock`,
  `LICENSE`,
  `README.md`,
  `CHANGELOG.md`,
  `docs/`,
  `examples/`,
  `benches/`,
  `src/` and `tests/`,
  with `.cargo_vcs_info.json` naming the tag commit.
- Discovery source and report context:
  found by the crates.io query `job object` and GitHub topic search,
  recorded in the vet report under `nanosandbox` and listed under `Serious alternatives after category screening`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through `windows-sys`;
  multi-platform claim because the crate has Linux,
  macOS and Windows backends.
- Claim and decision relevance:
  whether a Rust program can depend on this crate as a library
  to put the `async-prompt` worker and every process it starts into one Windows job object
  that ends the tree when closed.
  This decides hard constraints H1 to H5 and criteria C1 to C7,
  and whether the candidate is hard-gate confirmed as a finalist or exits.
  The brief states the candidate is a Rust library crate used by the worker,
  a Rust program that runs no supervisor process of its own.
- Primary URLs and sections:
  `https://github.com/Erio-Harrison/nanosandbox/tree/v0.4.0`,
  `src/platform/windows/job.rs`,
  `src/platform/windows/mod.rs`,
  `src/platform/windows/wait.rs`,
  `src/sandbox.rs`,
  `src/builder.rs`,
  `src/lib.rs`,
  `src/platform/mod.rs`,
  `Cargo.toml`,
  `Cargo.lock`,
  `tests/security/job_limits.rs`,
  `tests/security.rs`,
  `tests/security/process_management.rs`,
  `tests/common/mod.rs`,
  `.github/workflows/ci.yml`,
  `.github/workflows/crates-release.yml`,
  `docs/API.md`,
  `docs/THREAT_MODEL.md`,
  `docs/platform-windows.md`,
  `CHANGELOG.md`;
  crates.io API for `nanosandbox` `0.4.0`,
  dependencies and owners;
  GitHub repository,
  releases,
  tags,
  commits,
  contributors,
  issues,
  issue comments,
  pulls,
  pull request reviews,
  pull request comments,
  actions runs and security advisories APIs;
  accessed 2026-12-20.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [async-prompt design](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Started:
  2026-12-20T21:07:48-05:00.
- Last updated:
  2026-12-20T21:20:00-05:00.
- Evidence environment:
  working directory `/home/user/Monochromatic` for repository reads,
  and the run scratch folder for the clone and published archive;
  Git was called only as `git`;
  host OS `Linux 7.3.9-2-cachyos x86_64`;
  no container or VM image was used.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  the vet report and hard constraints;
  cloned the repository and downloaded,
  checksum-matched and read the published crate;
  fetched the `v0.4.0` tag and compared its Windows source with the clone HEAD;
  read the licence,
  manifest,
  lockfile,
  Windows job,
  platform,
  sandbox,
  builder,
  error and library sources,
  Windows tests,
  CI and release workflows,
  platform and threat-model docs,
  changelog and repository package manifests;
  queried crates.io and GitHub metadata,
  releases,
  tags,
  commits,
  contributors,
  all issues and pull requests with comments and reviews,
  recent actions runs and security advisories;
  read `rust-catalog.toml` and the `package/async-prompt/cli` manifest and lockfile;
  ran no candidate code,
  build,
  test,
  example,
  cargo command,
  script or Windows guest.
- What is open:
  no runtime Windows validation ran;
  the candidate exits on source hard-gate evidence as recorded below;
  no scoring,
  sensitivity,
  ranking or recommendation was produced;
  no second reviewer checked this record.

## Licence and dependency surface

- Licence:
  `Cargo.toml:5` declares `license = "MIT"`;
  the crates.io `0.4.0` version records `license = "MIT"`;
  GitHub repository metadata detects `MIT`;
  `LICENSE:1-21` is the MIT License text with `Copyright (c) 2025 Harrison`.
  MIT is compatible with the repository's `LGPL-3.0-or-later` licence under H4.
- Published package shape:
  `Cargo.toml:1-10` declares package `nanosandbox` `0.4.0`,
  edition 2024,
  no `rust-version`,
  and `exclude = ["crates/", ".claude/", ".github/"]`;
  the default library target is `src/lib.rs`;
  crates.io version metadata records `has_lib: true` and no binary names.
  The package is a library crate a Rust program can depend on.
- Direct runtime dependencies from `Cargo.toml:12-47`:
  `thiserror = "2.0"`,
  `tracing = "0.1"`,
  `serde = "1.0"` with `derive`,
  `serde_json = "1.0"`,
  `tokio = "1.0"` with features `net`,
  `io-util`,
  `rt-multi-thread`,
  `sync`,
  `macros`,
  `time` (commented `Async runtime (for HTTP proxy)`),
  on `cfg(unix)` `nix = "0.31"` with features `sched`,
  `mount`,
  `signal`,
  `user`,
  `fs`,
  `hostname`,
  `process`,
  `net` and `libc = "0.2"`,
  on `cfg(target_os = "linux")` `zbus = "5"` with `default-features = false` and features `blocking-api`,
  `tokio`,
  on `cfg(windows)` `windows-sys = "0.61"` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_IO`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
  Dev-dependencies are `tempfile = "3.10"`,
  `tokio = "1.0"` with `rt-multi-thread`,
  `macros`,
  and `criterion = "0.5"` with `html_reports`;
  one bench target `sandbox_bench` has `harness = false`.
- Published lockfile:
  the `0.4.0` crate carries `Cargo.lock` with 132 package entries resolving all targets and dev-dependencies.
  Windows runtime direct packages are those above,
  with resolved versions including `thiserror` `2.0.18`,
  `tracing` `0.1.44`,
  `serde` `1.0.228`,
  `serde_json` `1.0.149`,
  `tokio` `1.49.0` with `mio` `1.1.1`,
  `socket2` `0.6.2`,
  `bytes` `1.11.0`,
  `signal-hook-registry` `1.4.8` and `tokio-macros` `2.6.0`,
  and `windows-sys` `0.61.2` with `windows-link` `0.2.1`.
  Unix and Linux packages in that lockfile include `nix` `0.31.3`,
  `libc` `0.2.186`,
  `zbus` `5.19.0` and their stack.
  Dev and benchmark packages include `criterion` `0.5.1`,
  `tempfile` `3.24.0`,
  `rustix` `1.1.3` and `regex` `1.12.2`.
  The lockfile serves the crate's own builds;
  a dependent resolves from `Cargo.toml`.
- Build,
  native and generated surface:
  the repository root has no `build.rs`,
  no procedural macro,
  no generated source,
  no prebuilt binary and no lifecycle script.
  The Windows path calls `windows-sys` FFI declarations
  from `src/platform/windows/job.rs` and `src/platform/windows/mod.rs`;
  `Cargo.lock` also resolves `windows-sys` `0.60.2` through `socket2`.
  The package contains hand-written Rust sources and static macOS SBPL policy files under `src/platform/macos/policy/`,
  compiled into the crate.
  Source size by `wc -l` over `src` is 17,268 lines across 44 files,
  including tests and comments;
  the Windows job path is `src/platform/windows/job.rs` (160 lines),
  `src/platform/windows/mod.rs` (229 lines) and `src/platform/windows/wait.rs` (134 lines).
- Same-author packages:
  the same repository holds `crates/nanosandbox-mcp`,
  `crates/nanosandbox-node` and `crates/nanosandbox-python`,
  all version `0.4.0` with `license = "MIT"` in their manifests;
  `nanosandbox-mcp` depends on `nanosandbox`,
  and the Node and Python crates wrap the core crate.
  They are excluded from the published `nanosandbox` package by `Cargo.toml:10`
  and are not dependencies of the core crate.
- Repository dependency policy:
  `rust-catalog.toml` has no `nanosandbox`,
  `windows-sys`,
  `thiserror`,
  `nix` or `criterion` entry.
  It holds floors above the candidate's requirement or published lock for `tracing = ">=0.1.45"` against `0.1.44`,
  `serde = ">=1.0.230"` against `1.0.228`,
  `serde_json = ">=1.0.157"` against `1.0.149`,
  `tokio = ">=1.54.2"` against `1.49.0`,
  `libc = ">=0.2.191"` against `0.2.186`,
  `tempfile = ">=3.27.0"` against `3.24.0`,
  and `zbus = ">=6.7.0"` against the candidate's `zbus = "5"` and lock `5.19.0`.
  `package/async-prompt/cli/Cargo.toml` takes dependencies from that catalog,
  and [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md)
  requires every registry dependency to come from the catalog.
  Choosing `nanosandbox` needs catalog entry work and version alignment in a later adoption,
  not a licence or provenance failure.
  `package/async-prompt/cli/Cargo.lock` already has `serde` and `serde_json`
  and transitively `windows-sys` `0.61.2`;
  it has no `tokio`,
  `thiserror` or `tracing` entry,
  so the candidate would add an async runtime dependency and those packages.

## Production source: job object creation, kill-on-close and assignment

- Primary URL:
  `https://github.com/Erio-Harrison/nanosandbox/tree/v0.4.0`,
  sources cited at tag `v0.4.0`,
  commit `043908d53f96cd88394b1b97c2a702491f80a532`;
  unchanged at clone HEAD `000b2992efe0c7975cdcf88f9b0b945b821d4b09`.
- `create` calls `CreateJobObjectW(null(), null())`,
  creates an I/O completion port,
  associates it as the job completion port,
  and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`:

```rust
// nanosandbox@v0.4.0:src/platform/windows/job.rs:36-59
    pub(super) fn create(limits: &Limits) -> io::Result<Self> {
        let handle = unsafe { CreateJobObjectW(null(), null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let port = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, null_mut(), 0, 1) };
        if port.is_null() {
            let e = io::Error::last_os_error();
            unsafe { CloseHandle(handle) };
            return Err(e);
        }
        let job = Self { handle, port };

        let assoc = JOBOBJECT_ASSOCIATE_COMPLETION_PORT {
            CompletionKey: null_mut(),
            CompletionPort: port,
        };
        job.set(JobObjectAssociateCompletionPortInformation, &assoc)?;

        let mut ext: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        let basic = &mut ext.BasicLimitInformation;
        // A crash ends the process rather than waiting on an error dialog.
        basic.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
```

- Optional limits add `JOB_OBJECT_LIMIT_ACTIVE_PROCESS` with `ActiveProcessLimit`,
  `JOB_OBJECT_LIMIT_JOB_TIME` with `PerJobUserTimeLimit`,
  and `JOB_OBJECT_LIMIT_JOB_MEMORY` with `JobMemoryLimit`,
  then set `JobObjectExtendedLimitInformation` (`job.rs:60-75`).
- Assignment and termination are thin wrappers:

```rust
// nanosandbox@v0.4.0:src/platform/windows/job.rs:108-118
    pub(super) fn assign(&self, process: HANDLE) -> io::Result<()> {
        if unsafe { AssignProcessToJobObject(self.handle, process) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Kills every process in the job.
    pub(super) fn terminate(&self, exit_code: u32) {
        unsafe { TerminateJobObject(self.handle, exit_code) };
    }
```

- Dropping `Job` closes the job handle and the completion port
  (`job.rs:153-159`).
- The Windows executor starts every command suspended and without a console,
  creates a new job for that call,
  spawns the child,
  assigns the child's handle to the job,
  resumes it,
  and waits on it:

```rust
// nanosandbox@v0.4.0:src/platform/windows/mod.rs:92-130
        // Suspended until in the Job, so nothing runs outside it. Own console: host's Ctrl+C isn't the run's.
        command.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW);

        let job = Job::create(&Limits {
            memory: config.memory_limit,
            max_pids: config.max_pids,
            cpu_time: config.cpu_time_limit,
        })
        .map_err(|e| SandboxError::JobObjectCreation(e.to_string()))?;

        let mut child = command.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                SandboxError::CommandNotFound(cmd.to_string())
            } else {
                SandboxError::ExecutionFailed {
                    context: "spawn process".into(),
                    source: Box::new(e),
                }
            }
        })?;

        let started = job
            .assign(child.as_raw_handle() as HANDLE)
            .map_err(|e| {
                SandboxError::JobObjectCreation(format!("assign the process to its Job: {e}"))
            })
            .and_then(|()| {
                resume(child.id()).map_err(|e| SandboxError::ExecutionFailed {
                    context: "resume the process".into(),
                    source: Box::new(e),
                })
            });
        if let Err(e) = started {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }

        wait::wait(&mut child, &job, stdin, config, start)
```

- `resume` walks a system-wide thread snapshot with
  `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)` and resumes the first thread
  whose owner process id matches the child (`mod.rs:186-218`).
- `wait` feeds stdin,
  drains stdout and stderr on threads,
  loops until the child exits or the wall deadline,
  watches the completion port for end-of-job-time,
  memory-limit and active-process-zero messages,
  then calls `job.terminate(KILLED_EXIT_CODE)` and `child.wait()`
  (`wait.rs:19-99`,
  terminate at `wait.rs:73`).
  The wall deadline defaults to one hour when the builder sets no limit
  (`wait.rs:36`).
- No breakaway limit is set:
  a search of `src` for `JOB_OBJECT_LIMIT_BREAKAWAY`,
  `SILENT_BREAKAWAY`,
  `BREAKAWAY_OK`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST` and `STARTUPINFOEX` found none.
  The only flags in `Job::create` are kill-on-close,
  die-on-unhandled-exception and the optional active-process,
  job-time and job-memory limits.
  By the Windows job semantics cited in the vet report,
  descendants created after assignment join the job by default.
- The job handle lives inside the `WindowsExecutor::execute` call,
  not in the worker it spawns.
  `Job` is `pub(super)` and `mod job;` is private to `src/platform/windows/mod.rs`
  (`mod.rs:5`,
  `job.rs:26`);
  no public type or function returns the job handle,
  exposes a termination or cancellation method,
  or accepts an existing process handle.

## Whether it can contain the caller itself or only children it starts

- It can contain only a child it starts.
  The sole implementation call to `AssignProcessToJobObject` is `src/platform/windows/job.rs:109`,
  called once from `src/platform/windows/mod.rs:113-114`
  with `child.as_raw_handle() as HANDLE` of the `Command::spawn` child.
  A search of `src` found no `GetCurrentProcess` call;
  `GetCurrentProcess` appears only in a conceptual Restricted Token sketch in `docs/platform-windows.md:116`,
  not in compiled code.
- Each `execute` call creates its own job (`mod.rs:95-100`) and drops it when the call returns (`job.rs:153-159`).
  Two commands run at the same time get two job objects,
  and the calling process is outside both.
- A Rust program can depend on the crate as a library and call
  `Sandbox::builder()...build()?.run(...)` or `run_with_input(...)`.
  It cannot enroll the calling process in a job,
  cannot adopt an existing child,
  and cannot share one job across several commands.
- The public API on Windows is blocking `run` and `run_with_input`;
  `Sandbox::spawn` and `Sandbox::spawn_pty` are `#[cfg(unix)]`
  (`src/sandbox.rs:178-188`,
  `:208-218`),
  and the `child` module and re-exports are `#[cfg(unix)]`
  (`src/lib.rs:35-36`,
  `:46-47`).
  `docs/API.md:77` labels `spawn` and `spawn_pty` as `(Linux, macOS)`.
  `WindowsExecutor::execute` pipes stdin,
  stdout and stderr
  (`mod.rs:85-91`),
  drains them on threads (`wait.rs:27-34`,
  `:112-124`),
  and returns output only in `ExecutionResult` after the run ends.
  A process running the worker through this API on Windows cannot stream the worker's stdout while the worker runs.

## What it adds beyond the job object

- It is a full cross-platform sandbox crate,
  not a job-object wrapper.
  On Windows the backend enforces resource limits and run lifetime through the job,
  with no filesystem or network isolation;
  `docs/THREAT_MODEL.md:292-305` says Windows is a resource-limit and process-lifecycle tool,
  not a security sandbox,
  and that a process run through it can read,
  write and use the network as the calling user.
- `WindowsExecutor::check_support` refuses every network mode except `host_network()`
  (`src/platform/windows/mod.rs:133-142`),
  so the default `NetworkMode::None` (`src/builder.rs:226`) fails on Windows;
  it also refuses `cpu_limit`,
  `max_file_size`,
  `max_open_files`,
  mounts,
  `private_tmp`,
  `deny_read` and `hide_home` on Windows (`mod.rs:143-172`).
- The crate always compiles a mandatory `tokio` dependency with `net`,
  `io-util`,
  `rt-multi-thread`,
  `sync`,
  `macros` and `time` features.
  On Unix that powers the HTTP and SOCKS5 proxy in `src/network/`;
  on Windows the support check forbids proxied and no-network modes,
  so `Sandbox::from_builder` starts no proxy (`src/sandbox.rs:91-101`),
  and the Windows executor uses standard threads.
  The dependency and its graph still enter a consumer's build.
- It also carries tracing,
  serde,
  serde_json and thiserror on every target,
  Unix syscall code with nix and libc,
  Linux cgroup and systemd D-Bus code with zbus,
  a Linux and macOS sandbox implementation,
  an audit sink,
  output caps,
  environment filtering,
  presets,
  and repository sibling packages for Python,
  Node and an MCP server.
- Used by the worker,
  it adds a sandbox abstraction and API around every command,
  not merely a job object,
  and its Windows path cannot put the worker itself in that abstraction's job.
  Containing the worker would require a separate supervisor process that calls `Sandbox::run` on the worker,
  which the brief's worker does not run,
  and the Windows API would still capture the worker's output until exit.

## Tests, CI and source quality

- Windows tests:
  `tests/security.rs:54-56` includes `tests/security/job_limits.rs` only on Windows.
  That file tests memory limits,
  a child plus a second helper process counted against the job memory limit,
  `max_pids`,
  CPU time,
  wall-time termination of a background descendant,
  background leftovers ending with the run,
  large stdin and output,
  output truncation,
  `clear_env`,
  accounting and refused unsupported settings
  (`tests/security/job_limits.rs:57-258`).
  `src/platform/windows/mod.rs:221-228` has a `test_windows_is_supported` unit test.
  The tests exercise a background descendant that must not outlive a run
  (`job_limits.rs:133-192`),
  and memory counting across two processes of one run (`job_limits.rs:69-79`).
  They do not test grandchild depth beyond the helper child,
  abrupt kill of the process holding the job handle,
  a PowerShell host,
  or a prompt pipe;
  the host-kill test in `tests/security/process_management.rs:320-363` is gated `#[cfg(unix)]`.
  No Windows test covers a streaming spawn because `spawn` does not exist there.
- Other platform tests:
  `tests/integration/spawn.rs:3` is `#![cfg(unix)]`;
  `tests/security/process_management.rs` and much of `tests/integration` are Unix or Linux gated.
  The crate has seeded randomized tests in `src/network/proxy_fuzz.rs`
  and `tests/robustness.rs`,
  and a `NANOSANDBOX_FUZZ_ITERS` knob,
  but no `cargo-fuzz` target,
  no mutation configuration and no coverage configuration was found in the repository or CI.
- CI:
  `.github/workflows/ci.yml:8-22` runs a `rust` job on `macos-latest`,
  `ubuntu-latest` and `windows-latest`,
  with stable Rust,
  `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` and `cargo test`.
  The Python,
  Node and MCP jobs in the same workflow run only on macOS and Ubuntu
  (`ci.yml:24-81`).
  There is no feature matrix,
  no pinned toolchain job,
  no coverage job and no fuzz job.
  `.github/workflows/crates-release.yml:14-41` publishes the crate on a `v*` tag
  after checking that the tag matches the version in `Cargo.toml`,
  and skips when crates.io already has that version.
  GitHub Actions metadata read on 2026-12-20 reports 168 workflow runs;
  the latest CI run at clone HEAD `000b2992efe0` completed with conclusion `success` on 2026-11-06.
  No CI run was executed by this task.
- Source quality:
  the Windows paths use explicit `unsafe` FFI calls with error checks and
  `io::Error::last_os_error` mapping into `SandboxError`;
  `Job::set` and `Job::query` return results or `Option`,
  and `wait` propagates errors through `?`.
  `resume` iterates the system thread snapshot until it finds the child's first thread,
  and `SandboxError` is a non-exhaustive `thiserror` enum.
  The crate has no `[lints]` table or `rust-version`;
  CI enforces `rustfmt` and clippy warnings as errors.
  The Windows job file is readable,
  while the whole crate carries a large amount of non-Windows sandbox code
  and the mandatory tokio stack.

## Maintenance audit

- Repository metadata:
  `Erio-Harrison/nanosandbox` created 2026-05-13T08:55:43Z,
  not archived,
  default branch `master`,
  last push 2026-11-06T00:36:56Z,
  8 stars,
  2 forks,
  0 open issues at access.
- Releases and publish:
  crates.io has `nanosandbox` `0.4.0` as its latest version,
  published 2026-11-02T05:01:50Z;
  earlier versions are `0.3.3` and earlier.
  GitHub releases are tags `v0.4.0` (2026-11-02),
  `v0.3.3`,
  `v0.3.2`,
  `v0.3.1`,
  `v0.3.0` (2026-10-11 to 2026-10-13) and `v0.2.2` (2026-10-04).
  The repository's commits after `v0.4.0`,
  including PRs 7 and 8,
  are on `master` but not in a newer crate or GitHub release at access;
  `nanosandbox` `0.4.0` remains the latest publish.
  `CHANGELOG.md` is present and covers `0.4.0`,
  `0.3.0`,
  `0.2.0` and earlier;
  no changelog link problem was found.
- Issues in the last 12 months:
  the repository was created 2026-05-13,
  so every issue and pull request falls inside the window.
  The issues endpoint returned two issues and six pull requests in total;
  all were inspected.
  Issue 1 (by `simplexforce`,
  2026-05-13):
  `nanosandbox fails to compile due to nix crate API incompatibility`,
  closed by maintainer `Erio-Harrison` on 2026-05-14 with no comments,
  through PR 2.
  Issue 4 (by `simplexforce`,
  2026-06-24):
  `Cgroup resource limits require root: a security tool that demands a privilege upgrade`,
  answered by maintainer `Erio-Harrison` on 2026-09-30 with one explanatory comment,
  and closed by maintainer action the same day through PR 5.
  No other issue exists.
- Pull requests in the last 12 months:
  all six were inspected.
  PR 2 (`fix: resolve broken nix crate usage on linux platform`,
  by `simplexforce`,
  opened 2026-05-13,
  merged 2026-05-14):
  maintainer left two comments,
  one approval and merged it;
  the external author pushed a revision before merge.
  PR 3 (`Restore original Cargo.toml and fix clippy warnings`,
  by `simplexforce`,
  opened 2026-05-14,
  merged 2026-05-15):
  maintainer left one comment,
  one approval and merged it.
  PR 5 (`Fix rootless cgroup resource limits (fixes #4)`,
  by `Erio-Harrison`,
  opened and merged 2026-09-30):
  self-authored and self-merged,
  no review,
  no comments.
  PR 6 (`ci diagnostics: curl error text (do not merge)`,
  by `Erio-Harrison`,
  opened and closed 2026-11-04,
  not merged):
  one self-comment after diagnostics,
  closed unmerged.
  PR 7 (`fix(macos): allow_trustd() reaches the trust evaluation agent`,
  by `Erio-Harrison`,
  opened and merged 2026-11-04):
  self-authored and self-merged,
  no review,
  no comments.
  PR 8 (`fix(linux): hangs and EBUSY on Ubuntu 26.04`,
  by `Erio-Harrison`,
  opened and merged 2026-11-06):
  self-authored and self-merged,
  no review,
  no comments.
  No labels,
  assignees or milestones appear on any issue or pull request.
  No open issue or pull request remains at access.
- Maintainer comments and actions:
  maintainer comments occur on issue 4 (one),
  PR 2 (two),
  PR 3 (one) and PR 6 (one);
  maintainer approvals occur on PR 2 and PR 3;
  maintainer merges are PR 2,
  3,
  5,
  7 and 8,
  and maintainer closes include all closed items.
  External PRs 2 and 3 were reviewed and merged promptly;
  later PRs 5,
  7 and 8 were self-authored with no public review.
- Maintainer concentration:
  GitHub contributors report `Erio-Harrison` with 236 contributions and `simplexforce` with 4;
  the sampled 100 recent commits are authored by `Erio-Harrison`;
  the only crates.io owner is `Erio-Harrison`.
  No other maintainer or organisation appears in the sampled data.
- Stale bugs,
  compatibility failures,
  security reports and abandonment:
  the two recorded issues were a compile failure and a cgroup privilege problem,
  both closed;
  no open bug,
  compatibility report or abandonment comment remains.
  The GitHub security advisories endpoint returned an empty list.
  No security issue or CVE report was found.
- Classification:
  an active-in-November 2026,
  single-maintainer project with recent releases,
  low tracker volume and all tracker items closed.
  The latest push preceded access by about six weeks,
  and merges after `0.4.0` had not reached a release by 2026-12-20.
  The sparse tracker and single maintainer are maintenance concerns for later scoring,
  not a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  **exits before finalist validation**.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored and not recommended.
- Category fit:
  pass for package shape.
  `nanosandbox` is a Rust Cargo library crate with `src/lib.rs`,
  crates.io `has_lib: true` and no binary names,
  and its Windows backend creates a Windows job object through `windows-sys`.
- H1,
  worker and descendants end at prompt end and host exit or kill:
  fail for the required worker use.
  `WindowsExecutor::execute` creates a job local to one `run` call,
  assigns only the child it spawns,
  and holds the job handle until that run returns (`mod.rs:95-130`;
  `job.rs:153-159`).
  The library has no prompt-pipe watch,
  no exposed job handle and no cancellation method on Windows,
  and its `wait` loop blocks until the child exits,
  the wall deadline (one hour by default) or a limit notification
  (`wait.rs:36-74`).
  Closing the shell pipe therefore does not reach a job through this library;
  abrupt death of the process holding the handle would close that run's job by `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  but the worker is never in that job and each run has its own job.
- H2,
  the worker and every process it starts are one job object that ends its processes when closed:
  fail.
  The crate cannot assign the calling worker or adopt an existing process;
  its only assignment uses the handle of a child it spawned
  (`mod.rs:113-114`;
  `job.rs:108-113`).
  The worker stays outside every job,
  and each `run` creates a separate job for one child and its descendants.
  Used by the worker as the brief states,
  the worker and all processes it starts are not one job object.
- H3,
  no stored process number,
  no shell job-control change,
  no inter-prompt process:
  pass at source for the library's own behaviour,
  since the shell stores no process number and the crate does not change shell job control
  or keep a process between prompts;
  this does not rescue the H1 and H2 failures.
- H4,
  inspectable source,
  compatible licence and mapped prebuilt artifact:
  pass.
  Source is public at tag `v0.4.0` and commit `043908d53f96cd88394b1b97c2a702491f80a532`;
  the published crate checksum matches the tag's `.cargo_vcs_info.json`;
  the licence is MIT,
  compatible with `LGPL-3.0-or-later`;
  there is no build script,
  prebuilt artifact or downloaded binary in the crate.
- H5,
  fit to the accepted design's prompt cycle:
  fail.
  The accepted worker is started by the PowerShell hook and runs no supervisor process of its own.
  Nanosandbox only wraps a child that a caller spawns;
  containing the worker requires a separate supervisor process,
  and the brief excludes such a process for this candidate.
  On Windows the crate exposes only blocking `run` and `run_with_input`,
  not the streaming `spawn` API available on Unix,
  and its Windows executor captures stdout and stderr until the run returns,
  so even a supervisor arrangement cannot stream the worker's results asynchronously through this library.
  The crate also adds a mandatory tokio dependency and a full sandbox abstraction
  with Windows refusing isolation settings and requiring `host_network()`.
- Security boundary and reproducible validation path:
  no candidate code executed and no Windows guest ran;
  this is not reached because the candidate exits on H1,
  H2 and H5.
  The source is readable and the documented Windows boundary is a resource and process-lifetime limit,
  not filesystem or network isolation;
  no runtime security failure is asserted here.
- Deciding evidence:
  the source creates a kill-on-close job with `CreateJobObjectW` and
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (`src/platform/windows/job.rs:36-59`),
  assigns only a child it spawned (`src/platform/windows/mod.rs:92-130`),
  keeps the job and handle private to the executor (`mod.rs:5`;
  `job.rs:26`),
  exposes no current-process assignment or job handle,
  creates one job per run,
  and on Windows has only a blocking `run` API whose output is captured until
  the run ends (`src/sandbox.rs:123-157,178-218`;
  `src/lib.rs:35-47`).
  It cannot contain the worker itself and cannot serve the accepted prompt cycle under the brief's worker-only use;
  software points and maintenance cannot rescue those hard-gate failures.

## Evidence records, commands and limits

- Exact commands and working folders:
  - Clone,
    run from the run scratch folder inside a bounded `systemd-run --user --scope --slice=agent-work.slice` scope:
    `gh repo clone Erio-Harrison/nanosandbox nanosandbox -- --depth 1`;
    exit status 0;
    HEAD `000b2992efe0c7975cdcf88f9b0b945b821d4b09`.
  - Tag fetch and diff,
    run in the clone:
    `git fetch --depth 1 origin tag v0.4.0`,
    `git rev-parse v0.4.0`,
    `git log -1 --format='%H%n%cI%n%s' v0.4.0`,
    `git diff --stat v0.4.0 HEAD -- src/platform/windows`,
    `git diff --stat v0.4.0 HEAD`;
    exit status 0.
  - Published artifact download,
    run in the scratch `keep/` folder:
    `curl -fsS -A 'monochromatic-vet (targeted evidence)'`
    `-L https://crates.io/api/v1/crates/nanosandbox/0.4.0/download` `-o nanosandbox-0.4.0.crate`,
    `sha256sum nanosandbox-0.4.0.crate`,
    `tar -xzf keep/nanosandbox-0.4.0.crate`;
    exit status 0;
    SHA-256 matched the crates.io checksum.
  - Registry and GitHub reads,
    run in the scratch `keep/` folder under bounded scopes:
    `curl` for the crate,
    version,
    dependencies and owners endpoints;
    `gh api` for repository,
    releases,
    tags,
    commits,
    contributors,
    issues with `state=all&per_page=100`,
    pulls with `state=all&per_page=100`,
    issue details and comments for 1 through 8,
    PR details,
    reviews and review comments,
    actions runs and security advisories;
    exit status 0 for the reads used.
    One `gh api ... -o` invocation failed with `unknown shorthand flag: 'o' in -o`
    and was rerun with shell redirection;
    no candidate code ran.
  - Source reads,
    run in the clone and extracted crate:
    `nl -ba`,
    `sed -n`,
    `rg -n`,
    `wc -l`,
    `find`,
    `sha256sum` and `diff`;
    exit status 0.
- Environment boundaries and timing:
  working folder `/home/user/Monochromatic` for repository reads;
  clone and archive under the run scratch folder;
  host OS `Linux 7.3.9-2-cachyos x86_64`;
  no container,
  VM,
  Windows host or Windows guest was used;
  no candidate build,
  test,
  binary,
  script,
  cargo command or fixture ran;
  elapsed times were not measured for the short read-only commands,
  and each network command was bounded by its scope's `RuntimeMaxSec`.
- Evidence limits:
  no candidate code was executed,
  so the external execution gate is not passed and no execution manifest exists;
  every behaviour claim rests on the producer's source,
  the published crate and API metadata,
  or Microsoft Windows job semantics cited in the vet report,
  not on a fresh run.
  No Windows guest validation ran and no runtime kill-on-close,
  PowerShell host kill,
  prompt pipe or nested-job observation was made here.
  The clone was at default-branch HEAD after `v0.4.0`,
  while the published artifact maps to tag `v0.4.0`;
  Windows sources,
  `Cargo.toml`,
  `Cargo.lock` and Windows docs matched between them,
  but other branches or later commits were not audited.
  The transitive closure was read from the published `Cargo.lock`,
  not freshly resolved or built,
  and individual transitive licence fields were not fetched.
  Source line and file counts include comments and tests.
  The maintenance sample covers all tracker items existing at access
  and the most recent 100 commits returned by GitHub;
  it is a snapshot at 2026-12-20,
  not continuous monitoring.
  No second-vendor or second-agent reviewer checked this record;
  it is unapproved and non-final.
