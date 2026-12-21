# Targeted source evidence: weavatrix-lsp-client

Not final and not approved.
This file records targeted source evidence for one serious alternative from
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
It ran no candidate code and no Windows guest.
Only the project declares work complete (rule `SGO`).
Prepared by the Pi targeted-evidence run for `weavatrix-lsp-client` on 2026-12-20;
no second agent checked it.

## Report metadata

- Candidate:
  `weavatrix-lsp-client` `0.1.0`,
  [crates.io](https://crates.io/crates/weavatrix-lsp-client/0.1.0),
  source repository [`sergii-ziborov/weavatrix-lsp`](https://github.com/sergii-ziborov/weavatrix-lsp),
  commit `d5dc2ad6f00083795ac8f5c12fdd98bc15725f68`,
  commit date 2026-12-15T02:19:39+02:00,
  crates.io checksum
  `7580045e73e389289dad9cbedaff316b75fa294b207c1a51e9224c478f0403c1`,
  published 2026-08-10T07:40:09.819503Z.
- Published package revision:
  the downloaded `.crate` archive has that checksum and
  `.cargo_vcs_info.json` names commit
  `2947c3c33cf7ec7aec4dce3685febd6e5d3c750b` at path `crates/weavatrix-lsp-client`.
  Its `src`,
  `tests`,
  `README.md` and `LICENSE` match the clone at
  `d5dc2ad6f00083795ac8f5c12fdd98bc15725f68`;
  only the normalized `Cargo.toml`,
  `Cargo.lock` and `.cargo_vcs_info.json` differ.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section
  `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through `windows-sys`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:05:00-05:00.
- Last updated:
  2026-12-20T21:12:20-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository with
  `gh repo clone sergii-ziborov/weavatrix-lsp <scratch>/weavatrix-lsp -- --depth 1`;
  read the workspace manifest and lockfile,
  the client and wire crate manifests and licences,
  the client source under `src/`,
  its integration tests under `tests/`,
  the fake server,
  both READMEs and `docs/architecture.md`,
  `.github/workflows/ci.yml` and `.github/workflows/publish.yml`;
  fetched the published `.crate`,
  matched its SHA-256 to the crates.io checksum,
  read `.cargo_vcs_info.json` and compared it with the clone;
  fetched every dependency crate tarball pinned in the workspace lockfile
  and listed build scripts and native artifacts,
  then read the build scripts that were present;
  queried crates.io and GitHub APIs for crate metadata,
  dependency records,
  repository metadata,
  branches,
  tags,
  commits,
  releases,
  issues,
  pull requests,
  issue comments,
  pull request reviews,
  security advisories and workflow runs and jobs;
  read `rust-catalog.toml`,
  the Rust dependency catalog decision,
  and `package/async-prompt/cli`'s manifest and lockfile;
  ran no candidate code,
  build,
  test,
  binary,
  script,
  cargo command or Windows guest.
- What is open:
  the supervisor-process and LSP-protocol change is an open preference for the owner;
  every Windows runtime behaviour remains for Windows guest validation;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Licence and dependency surface

- Licence:
  root `Cargo.toml:8` declares workspace `license = "MIT"`,
  and the client manifest inherits it at `crates/weavatrix-lsp-client/Cargo.toml:7`.
  `crates/weavatrix-lsp-client/LICENSE` is the MIT text with
  `Copyright (c) 2026 Sergii Ziborov`.
  The crates.io version record reports `MIT`,
  and GitHub repository metadata reports the MIT licence.
  MIT is compatible with the repository's `LGPL-3.0-or-later` licence for H4.
- Published package shape:
  the normalized published `Cargo.toml` declares a library target
  `name = "weavatrix_lsp_client"`,
  `path = "src/lib.rs"`,
  and `build = false`.
  It also packages one binary,
  `weavatrix-lsp-fake-server`,
  for the subprocess conformance suite.
  A Rust program can depend on the crate as a library;
  the job object itself is not a public API,
  as the public-API section records.
- Direct runtime dependencies at `crates/weavatrix-lsp-client/Cargo.toml:17-29`:
  `weavatrix-lsp-wire` `0.2.0`,
  same author and same repository,
  `MIT`,
  no build script;
  `windows-sys` `0.61.2` on `cfg(windows)` with features
  `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading`,
  `MIT OR Apache-2.0`,
  no build script;
  `libc` `0.2.189` on `cfg(unix)`,
  `MIT OR Apache-2.0`,
  build script present.
- Transitive closure in the published package `Cargo.lock`:
  `weavatrix-lsp-wire` pulls `blazingly-json` `=0.1.0`,
  `serde` `1.0.229` and `serde_json` `1.0.151`;
  `blazingly-json` `0.1.0` pulls `itoa` `1.0.18`,
  `lexical-core` `1.0.6`,
  `lexical-parse-float` `1.0.6`,
  `lexical-parse-integer` `1.0.6`,
  `lexical-util` `1.0.7`,
  `lexical-write-float` `1.0.6`,
  `lexical-write-integer` `1.0.6`,
  `memchr` `2.8.3`,
  `serde` with `derive`,
  and `zmij` `1.0.23`;
  `serde` and `serde_json` bring `serde_core`,
  `serde_derive`,
  `proc-macro2`,
  `quote`,
  `syn` and `unicode-ident`;
  `windows-sys` brings `windows-link` `0.2.1`.
  All resolved packages are MIT,
  Apache-2.0,
  Unlicense or Unicode-3.0 licensed
  and permissive for H4.
- Same-author packages that extend the audit surface:
  `weavatrix-lsp-wire` is in the same repository and release train;
  `blazingly-json` `0.1.0` is by the same author at
  `https://github.com/sergii-ziborov/blazingly-json`.
  `weavatrix-lsp-wire` pins `blazingly-json` to exactly `=0.1.0`.
- Lifecycle and native artifacts:
  the client,
  `weavatrix-lsp-wire`,
  `blazingly-json`,
  `windows-sys` and `windows-link` packages have no build script and no native,
  Wasm or prebuilt
  artifact in their archives.
  Build scripts exist in `serde`,
  `serde_core`,
  `serde_json`,
  `libc`,
  `zmij`,
  `proc-macro2` and `quote`.
  Reading those build scripts shows they emit `cargo:rustc-cfg` values,
  write small generated Rust source text into `OUT_DIR`,
  or run `rustc --version` and small `rustc` compile probes;
  none downloads a network artifact or links a prebuilt native binary.
  No lifecycle script exists beyond Cargo build scripts.
  The repository's own `benchmarks/lsp-wire-competitors/build.rs` is outside
  the library dependency graph and is not packaged in the client crate.
- Repository policy notes for later adoption:
  `weavatrix-lsp-client`,
  `weavatrix-lsp-wire`,
  `blazingly-json` and `windows-sys` are absent from `rust-catalog.toml`;
  the catalog has `windows = ">=0.101.0"` and no `windows-sys` entry.
  The published lock pins `serde` `1.0.229`,
  `serde_json` `1.0.151` and
  `libc` `0.2.189`;
  the repository catalog floors are `serde >= 1.0.230`,
  `serde_json >= 1.0.157` and `libc >= 0.2.191`.
  At query time crates.io marked the pinned `serde`,
  `serde_core` and `serde_derive` `1.0.229` versions yanked.
  These are catalog and resolution notes,
  not licence or provenance failures.

## Claim and decision relevance

The crate is a Rust LSP subprocess client that creates a fresh Win32 job
object for each spawned child,
sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
assigns that child to the job after `CreateProcess`,
terminates the job explicitly on tree kill,
and closes the job handle on `Drop`.
It decides whether the Rust `async-prompt` worker can depend on it directly
as the job owner for the worker and every process the worker starts,
and what extra process or design change that would require.

## Primary URL and section

- Repository tree:
  `https://github.com/sergii-ziborov/weavatrix-lsp/tree/d5dc2ad6f00083795ac8f5c12fdd98bc15725f68`.
- Files read at that commit:
  `Cargo.toml`,
  `Cargo.lock`,
  `crates/weavatrix-lsp-client/Cargo.toml`,
  `crates/weavatrix-lsp-client/LICENSE`,
  `crates/weavatrix-lsp-client/README.md`,
  all `crates/weavatrix-lsp-client/src/**/*.rs`,
  `crates/weavatrix-lsp-client/tests/**/*.rs`,
  `crates/weavatrix-lsp-wire/Cargo.toml` and source,
  `.github/workflows/ci.yml`,
  `.github/workflows/publish.yml`,
  `README.md` and `docs/architecture.md`.
- Crates.io endpoints read:
  `https://crates.io/api/v1/crates/weavatrix-lsp-client`,
  `https://crates.io/api/v1/crates/weavatrix-lsp-client/0.1.0`,
  `https://crates.io/api/v1/crates/weavatrix-lsp-client/0.1.0/dependencies`,
  the version endpoints of each resolved dependency crate,
  and the crate download endpoint for each resolved package.
- GitHub API reads:
  repository metadata,
  branches,
  tags,
  commits,
  releases,
  issues and pull requests,
  comments and reviews,
  security advisories,
  actions runs and jobs.

## Source ranges and excerpts: job creation, kill-on-close and assignment

The job implementation is
`crates/weavatrix-lsp-client/src/process/windows.rs`,
Windows-only by `#[cfg(windows)]` in `src/process/mod.rs:29-30`.

```rust
// weavatrix-lsp@d5dc2ad6:crates/weavatrix-lsp-client/src/process/windows.rs:34-64
impl Job {
    /// Creates the job and applies `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
    pub(crate) fn create() -> Result<Self, SessionError> {
        let handle = create_job_object();
        if handle.is_null() {
            return Err(SessionError::ProcessControl {
                operation: "CreateJobObjectW",
                source: io::Error::last_os_error(),
            });
        }
        let job = Self {
            handle: handle as isize,
        };
        if set_kill_on_close(handle) == 0 {
            return Err(SessionError::ProcessControl {
                operation: "SetInformationJobObject",
                source: io::Error::last_os_error(),
            });
        }
        Ok(job)
    }

    /// Adds the spawned child, and therefore its future descendants, to the job.
    pub(crate) fn assign(&self, child: &Child) -> Result<(), SessionError> {
        if assign_process(self.raw(), child.as_raw_handle()) == 0 {
            return Err(SessionError::ProcessControl {
                operation: "AssignProcessToJobObject",
                source: io::Error::last_os_error(),
            });
        }
        Ok(())
    }
```

```rust
// weavatrix-lsp@d5dc2ad6:crates/weavatrix-lsp-client/src/process/windows.rs:86-103,105-128
impl Drop for Job {
    fn drop(&mut self) {
        // Closing the last handle to a job with the kill-on-close limit
        // terminates every remaining member, which is what keeps the tree from
        // outliving a panicking or aborting client process.
        close(self.raw());
    }
}

#[allow(unsafe_code)]
fn create_job_object() -> HANDLE {
    unsafe { CreateJobObjectW(ptr::null(), ptr::null()) }
}

#[allow(unsafe_code)]
fn set_kill_on_close(job: HANDLE) -> i32 {
    let info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
        BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
            LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            ..JOBOBJECT_BASIC_LIMIT_INFORMATION::default()
        },
        ..JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default()
    };
    let length =
        u32::try_from(mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()).unwrap_or(u32::MAX);
    unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&info).cast(),
            length,
        )
    }
}
```

```rust
// weavatrix-lsp@d5dc2ad6:crates/weavatrix-lsp-client/src/process/windows.rs:131-153
#[allow(unsafe_code)]
fn assign_process(job: HANDLE, process: HANDLE) -> i32 {
    unsafe { AssignProcessToJobObject(job, process) }
}

#[allow(unsafe_code)]
fn terminate_job(job: HANDLE) -> i32 {
    unsafe { TerminateJobObject(job, 1) }
}

#[allow(unsafe_code)]
fn close(job: HANDLE) {
    unsafe {
        let _unused = CloseHandle(job);
    }
}
```

```rust
// weavatrix-lsp@d5dc2ad6:crates/weavatrix-lsp-client/src/process/mod.rs:57-78
impl ChildProcess {
    /// Spawns `command` inside a fresh job object or process group.
    ///
    /// On Windows the job is created first and the child is assigned to it
    /// immediately after `CreateProcess` returns. Windows places any process a
    /// job member creates into the same job, so every descendant is covered
    /// from that point on. The residual window is the interval between spawn
    /// and assignment, which cannot be closed without re-implementing
    /// `CreateProcessW` because the standard library does not expose the
    /// child's primary thread handle for a suspended start.
    pub(crate) fn spawn(command: &mut Command) -> Result<Self, SessionError> {
        #[cfg(windows)]
        {
            let job = windows::Job::create()?;
            let child = command.spawn().map_err(SessionError::Spawn)?;
            let child = assign_or_reap(&job, child)?;
            Ok(Self {
                child,
                job,
                sealed: false,
            })
        }
```

```rust
// weavatrix-lsp@d5dc2ad6:crates/weavatrix-lsp-client/src/process/mod.rs:181-199
#[cfg(windows)]
fn assign_or_reap(job: &windows::Job, mut child: Child) -> Result<Child, SessionError> {
    match job.assign(&child) {
        Ok(()) => Ok(child),
        Err(error) => {
            let _unused = child.kill();
            let _unused = child.wait();
            Err(error)
        }
    }
}

impl Drop for ChildProcess {
    fn drop(&mut self) {
        let _unused = self.kill_tree();
    }
}
```

- Job creation:
  `Job::create` calls `CreateJobObjectW` with null attributes and null name
  (`windows.rs:37,96-102`).
  The source safety comment records that null attributes give a non-inheritable
  handle and null name gives an unnamed job.
- Kill-on-close:
  `SetInformationJobObject` receives `JobObjectExtendedLimitInformation` with
  `LimitFlags` set to `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  (`windows.rs:47,106-128`).
  No breakaway flag is set in that structure.
- Assignment:
  `Job::assign` calls `AssignProcessToJobObject` with the child's raw handle
  from `std::process::Child` (`windows.rs:57-64,132-137`).
  `ChildProcess::spawn` creates the job first,
  then calls `command.spawn()`,
  then calls `assign_or_reap(&job, child)`
  (`process/mod.rs:67-78`).
  If assignment fails,
  `assign_or_reap` kills and waits for the direct child
  (`process/mod.rs:182-190`).
- Termination and close:
  `kill_tree` calls `seal`,
  which calls `job.terminate()` on Windows
  (`process/mod.rs:147-168`),
  and `Job::terminate` calls `TerminateJobObject`
  with exit code 1 (`windows.rs:68-73,141-145`).
  `ChildProcess::drop` calls `kill_tree`,
  and `Job::drop` calls `CloseHandle`
  (`process/mod.rs:193-199`;
  `windows.rs:86-92,148-154`).
  `Session::shutdown`,
  `Session::kill` and `Session::drop` reach the same drop
  path (`session.rs:185-225`;
  `lifecycle/mod.rs:39-90`).

## What it contains: caller itself or only children it starts

- Only children it starts.
  The `Job` type is `pub(crate)` inside the private `process` module
  (`lib.rs:14`;
  `process/windows.rs:24`).
  `lib.rs:26-42` exports no job type,
  no process-tree handle and no current-process assignment function.
  The public entry point `Session::spawn` builds a `Command` from `ChildConfig`
  and calls `ChildProcess::spawn` on that new child
  (`session.rs:38-66`;
  `config.rs:139-166`).
  There is no `GetCurrentProcess`,
  no `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  no `STARTUPINFOEX` and no `CREATE_SUSPENDED` in the client source.
- The child is not started suspended.
  `ChildProcess::spawn` calls the standard-library `Command::spawn`
  and assigns after it returns.
  The source comment at `process/mod.rs:60-66` records the residual interval
  between spawn and assignment and says the standard library does not expose
  the child's primary thread handle for a suspended start.
  In that interval the child is already running,
  so a child that starts a grandchild before assignment creates that grandchild
  outside the job;
  descendants created after assignment join the job.
  This is a larger window than a suspended start and assign-before-resume path.
- The parent process holding `Session` is outside the job.
  Only the spawned language-server child and its descendants join.
- Public API coupling:
  `Session::spawn` pipes the child's `stdin`,
  `stdout` and `stderr`
  and starts four engine threads:
  reader,
  writer,
  stderr and supervisor
  (`session.rs:38-56`;
  `lifecycle/startup.rs:39-58`).
  The reader treats child stdout as LSP `Content-Length` framing and the writer
  sends JSON-RPC messages on stdin.
  A child that writes non-LSP output causes a framing termination and tree kill.
  Using this crate to hold a job for the `async-prompt` worker therefore
  requires not only a parent process hosting `Session`
  but also a worker or adapter that speaks LSP framing on the piped stdio.

## What it adds beyond the job object

- Supervisor process:
  a parent process hosting `Session` is required,
  because the worker cannot assign itself to the private job.
  The accepted design starts the worker directly from the PowerShell hook and
  the worker runs no supervisor process of its own.
- Threads:
  `lifecycle/startup.rs:39-58` starts four standard-library threads per
  `Session` named `lsp-writer`,
  `lsp-reader`,
  `lsp-stderr` and `lsp-supervisor`.
- Async runtime:
  none.
  `README.md` and the crate manifest describe a standard-library threaded
  engine with no Tokio,
  no `futures` and no async runtime.
  The dependency closure confirms no runtime crate.
- Sandbox:
  none.
  The crate performs no filesystem,
  network,
  credential or privilege isolation
  and advertises none;
  its confinement is the job object on Windows and a POSIX process group on
  Unix,
  both for process lifetime only.
- Protocol engine and dependency surface:
  the LSP framing layer `weavatrix-lsp-wire`,
  its `blazingly-json` parser and `serde`/`serde_json` dependencies,
  bounded queues,
  deadlines,
  cancellation and request tracking,
  plus the packaged `weavatrix-lsp-fake-server` binary.
  The job object is one responsibility inside this larger LSP client.

## Provenance

- crates.io metadata:
  one version `0.1.0`,
  published 2026-08-10T07:40:09.819503Z by
  `sergii-ziborov`,
  whose GitHub account matches,
  not yanked,
  checksum
  `7580045e73e389289dad9cbedaff316b75fa294b207c1a51e9224c478f0403c1`.
- Artifact verification:
  the downloaded `.crate` SHA-256 equals the crates.io checksum.
  Its `.cargo_vcs_info.json` names commit
  `2947c3c33cf7ec7aec4dce3685febd6e5d3c750b` at `crates/weavatrix-lsp-client`.
  The archive source,
  tests,
  README and LICENSE match the clone at
  `d5dc2ad6f00083795ac8f5c12fdd98bc15725f68`.
- Repository:
  created 2026-08-02T02:17:55Z,
  default branch `main`,
  not archived,
  owner `sergii-ziborov`,
  MIT licence,
  `stargazers_count` 0,
  `forks_count` 0,
  open issues 0 at query time,
  last push 2026-12-15T00:19:40Z.
  The clone HEAD is
  `d5dc2ad6f00083795ac8f5c12fdd98bc15725f68`,
  dated 2026-12-15T02:19:39+02:00,
  a two-line README change after the full CI success at `f87c002bf3fba2ac674e85d62576d0a0573277aa`.
- URL note:
  root `Cargo.toml:11` names `https://github.com/Weavatrix/weavatrix-lsp`,
  while the crates.io repository field,
  GitHub API and clone URL are
  `https://github.com/sergii-ziborov/weavatrix-lsp`,
  and the published normalized `Cargo.toml` names `sergii-ziborov`.
  The `Weavatrix/weavatrix-lsp` path was not probed.
- Publish workflow:
  `.github/workflows/publish.yml` is manual `workflow_dispatch` on `main`,
  runs `cargo test --locked --workspace --all-targets`,
  then `cargo package --locked -p <crate>` and `cargo publish --locked -p <crate>`
  in dependency order using `secrets.CARGO_REGISTRY_TOKEN`.
  It publishes source crates,
  not prebuilt artifacts.
- Source provenance of the job code:
  `crates/weavatrix-lsp-client/src/process/windows.rs` and
  `src/process/mod.rs` are public repository source under MIT;
  file SHA-256 values in the clone are
  `2ba1318c95a2d0c36269a7c31a42d5334701043ee6efdec9e77f126787e2a1f6` for
  `process/windows.rs` and
  `230dfbcd70f00653e6d5351e3ed754cb1c6df1e782088f54597436fb4e40c181` for
  `process/mod.rs`.
  The workspace forbids `unsafe`;
  this crate denies it and confines the Win32 FFI blocks to
  `src/process/windows.rs` and the POSIX `kill` block to `src/process/unix.rs`,
  each with a safety comment.

## Tests and CI

- Unit tests:
  modules carry `#[cfg(test)]` tests across config,
  limits,
  queue,
  pending,
  reader,
  shared,
  termination,
  lifecycle startup,
  supervisor and process.
  Windows-only unit test in `process/mod.rs:225-272`:
  `a_child_that_cannot_be_owned_is_killed_instead_of_orphaned`,
  which starts `ping`,
  assigns it to an unassignable job and proves its death
  through pipe EOF.
  A portable spawn-failure unit test is at `process/mod.rs:202-219`.
- Integration tests in `crates/weavatrix-lsp-client/tests/`:
  `backpressure.rs`,
  `cancellation.rs`,
  `deadlines.rs`,
  `diagnostics.rs`,
  `limits.rs`,
  `request_response.rs`,
  `session_api.rs` and `subprocess.rs`.
  `subprocess.rs` tests early exit,
  oversized and malformed framing,
  graceful shutdown,
  ignored-shutdown escalation to forced tree kill,
  whole-tree kill,
  graceful shutdown terminating a grandchild that holds stdio pipes,
  a child that exits on its own taking its grandchild with it,
  kill not blocked by the supervisor grace,
  and a supervisor-forced kill not reported as graceful.
  The fake server's `grandchild` modes spawn a heartbeat grandchild with
  inherited stdout and stderr and are driven on every platform in the CI matrix.
- Missing test coverage found in source:
  no fuzz target or mutation workflow or directory in the repository;
  no test of abrupt client process death or `abort` with kill-on-close,
  and no PowerShell host or design pipe integration test.
  The Windows test suite does exercise real child and grandchild processes.
- CI workflow `.github/workflows/ci.yml`:
  jobs `quality` (rustfmt and clippy on Ubuntu),
  `test` matrix `ubuntu-24.04`,
  `windows-2025` and `macos-15`
  running `cargo test --locked --workspace --all-targets`,
  `msrv` on Rust 1.88,
  `architecture` (installs `weavatrix-rust` 2.0.2 and verifies
  `.weavatrix/architecture.json`),
  `docs-and-package` (rustdoc,
  doctests,
  `cargo package`),
  `coverage` (line coverage floor 95 with `cargo-llvm-cov`,
  excluding `src/fake_server/`),
  and `competitor-harness`.
- Recorded CI results from GitHub Actions API:
  at source commit `2947c3c33cf7ec7aec4dce3685febd6e5d3c750b`
  run `31366733311`,
  `Test (windows-2025)`,
  `Test (ubuntu-24.04)`,
  `Test (macos-15)`,
  `Coverage (95% lines)`,
  `Format and Clippy`,
  `Rust 1.88`,
  `Architecture contract` and `Documentation and package` succeeded;
  `Competitor harness correctness` failed.
  Run `31367127865` at `f4f7de2a0807a8459fd77af0245b9561549c0bcf` still had
  only `Competitor harness correctness` failing.
  Run `31367388097` at `85bc77dfa8f44a8c9b0a2b5180d4ce437864a7f2` had all jobs
  successful,
  and run `32719523792` at `f87c002bf3fba2ac674e85d62576d0a0573277aa`
  had all jobs successful,
  including `Test (windows-2025)`.
  The Actions API query by `head_sha=d5dc2ad6f00083795ac8f5c12fdd98bc15725f68`
  returned `total_count` 0;
  that commit changes only `README.md`,
  and the latest full CI success preceded
  it with the same library source.

## Maintenance sample

- Issues:
  a GitHub API query for all issue and pull request states returned three
  records,
  all pull requests and no issues.
  There is no issue tracker history,
  no stale unanswered bug,
  no compatibility report and no abandonment comment.
  The repository security advisories endpoint returned an empty list.
  No dependabot configuration was found.
- Pull requests:
  all three pull requests were authored by `sergii-ziborov` and merged by him
  the same day.
  PR 1 was created and merged 2026-08-02;
  PR 2 was created and merged 2026-08-03;
  PR 3 (`Add weavatrix-lsp-client`) was created 2026-08-05T10:34:10Z
  and merged 2026-08-05T11:27:20Z,
  with six commits,
  `+7707` and `-11` across 50 files,
  zero review comments and one comment from `cursor[bot]` saying Bugbot
  reviewed nothing.
  Maintainer comments on other people's work:
  none exist.
  Maintainer actions:
  self-merges of his own pull requests.
  No external contributor,
  reviewer or unreviewed external fix appears.
- Releases and publish:
  GitHub releases and tags are empty.
  crates.io has one version `0.1.0` published 2026-08-10,
  with no later publish.
  Commits after that publish are CI,
  benchmark lockfile,
  test,
  documentation and README updates through 2026-12-15;
  no maintenance merge has reached a later release.
- Maintainer concentration:
  repository metadata names one owner `sergii-ziborov`,
  crates.io publish names the same account,
  and all twelve commits in the GitHub commit list are by
  `Sergii Ziborov`.
  No second maintainer appears.
- Classification:
  a young single-release project with low-signal tracker activity,
  one maintainer,
  active CI with a Windows job test matrix at the recorded source,
  and no later release.
  The sparse issue and review history is a maintenance concern for later
  scoring,
  not a screening hard-gate failure and not proof of abandonment.

## Screening hard gate outcome

- Category fit:
  pass.
  It is a published Rust Cargo library crate with a `[lib]` target,
  so the Rust worker can depend on it.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass with a parent supervisor process.
  With a supervisor hosting `Session` and spawning the worker as its child,
  the job ends the worker and descendants on tree kill or job-handle close
  through kill-on-close.
  Direct worker-only use is impossible because the job is private and there is
  no current-process assignment;
  the worker stays outside any job of its own.
- H2 one job object containing the worker and every process it starts,
  ending its processes when closed:
  pass only in that supervisor arrangement.
  The job sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  sets no breakaway flag,
  assigns the spawned child and covers later descendants by default inheritance,
  terminates with `TerminateJobObject` and closes with `CloseHandle` on drop.
  The spawn-then-assign path has no suspended start,
  so the create-to-assignment window is a validation item;
  the earlier `job-limits` and `active-rpc-process-tree` records treat the same
  window class as validation evidence rather than a screening gate failure.
- H3 no process number stored by the shell,
  no shell job-control change,
  no inter-prompt process:
  pass with a supervisor holding the per-prompt session.
  No process number is stored for ending,
  and no shell job-control state is touched.
- H4 inspectable source,
  licence compatible with `LGPL-3.0-or-later`,
  prebuilt artifact maps to source:
  pass.
  Source is public at the recorded commit and matches the published `.crate`;
  the licence is MIT;
  no prebuilt artifact is used;
  all resolved dependency licences are permissive.
- H5 accepted design prompt cycle:
  open preference for the owner and a recorded design change.
  The crate adds a parent supervisor process in front of the worker,
  which the accepted design does not have,
  and its public `Session` API requires LSP-framed child stdio and consumes the
  child's stdout and stderr with its engine threads.
  Using it as the job owner would also require the worker or an adapter to
  speak LSP framing or a larger `async-prompt` protocol change,
  not just a process wrapper.
  This is stated as a design change for the owner before adoption,
  not added as a liberty.
- High-trust inspectability and security boundary:
  pass at source level.
  The client touches Win32 job and process handles on Windows and process
  signals on Unix,
  opens no network connection,
  reads no credential and writes no files;
  `Session` exposes no arbitrary filesystem or network operation.
  The unsafe surface is confined to two process modules with safety comments.
  Build scripts are in third-party dependencies only and were inspected.
- Required platform:
  pass at source level.
  Windows x86-64 uses `windows-sys` `0.61.2` with the job and threading
  features,
  and the CI workflow runs the full workspace test suite on `windows-2025`.
  Recorded CI at the source revision and its successor passed Windows tests.
- Reproducible validation path:
  pass at screening and source evidence.
  Source is inspectable and builds with the repository toolchain;
  the published artifact maps to source;
  unit and integration tests include Windows job and grandchild tests;
  no candidate code was run by this record.

## Outcome and reason

No screening hard gate failed in targeted source evidence.
`weavatrix-lsp-client` is hard-gate confirmed at source level and becomes a
finalist for the Windows guest validation task,
with the supervisor-process and LSP-protocol design change recorded as an open
preference for the owner.
It is not hard-gate confirmed by runtime evidence,
not validated,
not scored and not recommended.
The deciding evidence is that its Windows process module creates a job with
`CreateJobObjectW`,
sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
assigns the spawned child with `AssignProcessToJobObject`,
terminates the job with `TerminateJobObject`,
and closes the handle on drop with `CloseHandle`.
The limits that shape the design are that its public API exposes only an
LSP `Session` over a spawned child,
never the job object or the caller itself,
so the worker cannot use it directly and a parent process plus LSP-framed
stdio is required,
and that the child is spawned before assignment rather than suspended.
Items for the Windows guest validation task:
the supervisor arrangement and its pipe-close path,
prompt end and PowerShell host exit or kill,
host kill timing,
the create-to-assignment window and pre-assignment grandchildren,
the LSP stdio requirement and an adapter or protocol change if the worker does
not speak LSP framing,
and the crate's Windows job and grandchild tests.
Maintenance concerns for later scoring:
single maintainer,
no issue history,
no external review,
one publish and no later release,
and missing catalog entries and dependency version alignment in this repository.

## Open questions and limits

- No candidate code was executed by this run:
  no build,
  test,
  binary,
  script,
  cargo command or Windows guest run of `weavatrix-lsp-client`.
  The execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest validated the supervisor path,
  the LSP stdio adapter requirement,
  shell pipe-close behaviour,
  prompt-end ending,
  PowerShell host kill,
  or nested job behaviour.
- The published `.crate` source matches clone HEAD after excluding normalized
  package metadata and lockfile,
  but its `.cargo_vcs_info.json` names commit `2947c3c3` rather than clone HEAD
  `d5dc2ad6`;
  intermediate commits were inspected through the GitHub API,
  not a full local history.
- The transitive closure and licences were read from the published
  `Cargo.lock` and crates.io version records,
  not from a fresh dependency resolution or build.
  Dependency build scripts were read from downloaded tarballs,
  never executed.
- The CI results are GitHub's recorded job outcomes,
  not a run performed here;
  the Actions API query for HEAD returned no run because HEAD changes only
  `README.md`,
  and the source revision's first CI run failed only the competitor harness
  check,
  which later runs fixed.
- The root workspace URL names `Weavatrix/weavatrix-lsp`,
  while the published
  crate and GitHub API name `sergii-ziborov/weavatrix-lsp`;
  the first path was not probed.
- The empty issue list and self-merged pull requests are low-signal tracker
  evidence,
  not proof of maintenance health.
- No second agent or second-vendor reviewer checked this file.
  It is unapproved and non-final.
