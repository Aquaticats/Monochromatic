# Targeted source evidence: `cageforge` 0.15.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for [the job-object vet report][vet].
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

[vet]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
[design]: ../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md

## Report metadata

- Candidate:
  `cageforge` repository [`m62624/cageforge`](https://github.com/m62624/cageforge),
  crate `cageforge-windows` `0.15.0` and facade `cageforge` `0.15.0`,
  clone HEAD commit `6428eac514e14941f922508180bc97475b1c0fb6` dated `2026-12-20T23:19:27+05:00`,
  tag `v0.15.0` commit `15614579c6a2f8b7d1d0febde143659fe82d59ad` dated `2026-12-20T13:56:18Z`,
  crates.io `cageforge-windows` `0.15.0` checksum `e6a6949da53673e6637cae2e64efdfa1b41061794f7b20a79daf4ec81df96e92`,
  crates.io `cageforge` `0.15.0` checksum `3d544f9e622979ec1dfadfc13f549006c286615ab0d3fbae5abd23cdee09947f`,
  published `2026-12-20T15:00:25Z` and `2026-12-20T15:00:26Z`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated `2026-12-15T09:50:59-05:00`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [the accepted async-prompt design][design],
  sections `When a prompt starts and ends`,
  `Each shell`,
  `How it is built` and `Not decided`;
  hard constraints H1 to H5 are copied from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI and prebuilt helper binary boundary;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  `2026-12-20T21:06:00-05:00`.
- Last updated:
  `2026-12-20T21:16:00-05:00`.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64,
  with the clone and extracted packages under the run scratch folder;
  no container or VM was used.
- Who did and checked this work:
  the Pi targeted-evidence run for `cageforge` wrote this record.
  No second agent or vendor reviewed it.
- What was done and checked:
  cloned `m62624/cageforge` with `gh repo clone m62624/cageforge <scratch>/cageforge -- --depth 1`;
  downloaded the published `cageforge-windows-0.15.0.crate` and `cageforge-0.15.0.crate` archives with `curl`,
  matched both SHA-256 digests to the crates.io checksums,
  extracted them under the run scratch folder,
  and compared source files against the clone;
  read the workspace manifest,
  crate manifest,
  `README.md`,
  `LICENSE`,
  `NOTICE`,
  `UPSTREAM.md`,
  `THIRD_PARTY_NOTICES.md`,
  `build.rs`,
  the runner,
  parent,
  launch,
  bootstrap,
  process,
  backend,
  setup,
  helper,
  network and configuration source paths relevant to job creation,
  assignment,
  containment and setup,
  the Windows backend tests and fixtures,
  CI workflows,
  coverage configuration and release and helper packaging scripts;
  queried crates.io version metadata,
  GitHub repository,
  tag,
  release,
  commit,
  contributor,
  issue,
  pull request,
  review,
  comment and security-advisory endpoints;
  read the repository Rust dependency catalog decision and `rust-catalog.toml`;
  ran no candidate code,
  build,
  test,
  example,
  script,
  cargo command or Windows guest.
- What is open:
  no Windows host or guest validation ran;
  prebuilt helper signatures and independent reproduction of the helper binaries were not checked;
  the exact Windows compile graph and transitive licence closure were not produced by Cargo resolution;
  the owner decisions that this candidate would force are described under
  `What it adds beyond the job object` and `Hard-gate findings and outcome`;
  scoring and recommendation are out of scope here.

## Method and evidence status

Every behavior claim in this record rests on cited upstream source,
upstream documentation,
upstream test source,
upstream CI configuration or upstream metadata read on 2026-12-20.
No candidate binary,
build,
test,
script or probe was executed.
No third-party code ran.

Commands and working directories:

- Clone command as stated in `Report metadata`,
  run from `/home/user/Monochromatic`.
  It exited zero;
  `git rev-parse HEAD` in the clone gave `6428eac514e14941f922508180bc97475b1c0fb6`,
  and `git log -1` gave
  `2026-12-20T23:19:27+05:00 fix(linux): deduplicate Bubblewrap and show the selected executable in doctor (#98)`.
- Package fetch and checks:
  `curl -sS -A 'monochromatic-vet (targeted-evidence)'` against the crates.io version endpoints and
  `https://static.crates.io/crates/cageforge-windows/cageforge-windows-0.15.0.crate`
  and `https://static.crates.io/crates/cageforge/cageforge-0.15.0.crate`;
  `sha256sum` gave the two checksums in `Report metadata`;
  `tar -xzf` extracted both under the scratch folder.
  `diff -q` found `crates/cageforge-windows/src/runner/parent.rs`,
  `crates/cageforge-windows/src/bin/windows_runner/process.rs` and
  `crates/cageforge-windows/src/lib.rs` identical between the clone HEAD
  and the published `cageforge-windows` package.
  The published `Cargo.toml` differs only by Cargo's publish normalization,
  including explicit `[[bin]]` and `[[test]]` entries.
- Source reads and searches:
  `rg -n` and file reads in the clone,
  including searches for `CreateJobObject`,
  `AssignProcessToJobObject`,
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `TerminateJobObject`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `BREAKAWAY`,
  `WindowsBackend`,
  `ParentJob`,
  `BoundaryTerminator`,
  `cargo test`,
  `fuzz`,
  `mutant` and `proptest`.
- GitHub API reads:
  `gh api repos/m62624/cageforge`,
  its tags,
  releases,
  recent commits,
  contributors,
  `issues?state=all`,
  `pulls?state=all&sort=updated&direction=desc`,
  the ten most recently updated pull requests with their reviews and conversation comments,
  `search/issues?q=repo:m62624/cageforge+is:issue`,
  and `security-advisories`.
- Published-package mapping:
  the published `cageforge-windows-0.15.0` `.cargo_vcs_info.json` records
  git sha1 `15614579c6a2f8b7d1d0febde143659fe82d59ad` with `dirty: true`.
  The root `.gitignore:11` ignores `/crates/cageforge-*/native-assets/`,
  and `ci/dist/check-helper-packages.py:25-31` force-adds those verified native assets for packaging,
  which is consistent with that dirty flag.
  The clone HEAD is later than the release tag;
  the three files above that implement and expose the job path match the published crate byte for byte.

## Licence and dependency surface

- Licence:
  the workspace manifest `Cargo.toml:27` declares `license = "Apache-2.0"`.
  `crates/cageforge-windows/Cargo.toml:6` inherits that workspace licence.
  `LICENSE` in the repository and in the crate package is the Apache License 2.0 text.
  Both crates.io version records report `license = "Apache-2.0"`,
  and GitHub repository metadata detects `Apache-2.0`.
  Apache-2.0 is compatible with the repository's `LGPL-3.0-or-later` licence
  for hard constraint H4.
- Workspace content not linked by the Windows crate:
  `UPSTREAM.md` and `NOTICE` record that Cageforge is independently authored
  and that the Linux crate family bundles Bubblewrap `v0.13.1` under
  `LGPL-2.1-or-later` in `crates/cageforge-bwrap/vendor/bubblewrap/`.
  `crates/cageforge-windows/Cargo.toml:35-103` does not depend on `cageforge-bwrap`;
  the Bubblewrap source and binary are Linux-only.
- Direct Windows runtime dependencies,
  from `crates/cageforge-windows/Cargo.toml:35-103` and the normalized published manifest:
  six same-repository workspace crates,
  `cageforge-backend-api` `0.15.0`,
  `cageforge-command` `0.15.0`,
  `cageforge-network-proxy` `0.15.0` with feature `runtime`,
  `cageforge-path` `0.15.0`,
  `cageforge-policy` `0.15.0` and `cageforge-policy-compose` `0.15.0`;
  and eleven external crates,
  `flatbuffers` `=25.12.19`,
  `getrandom` `0.4.3` with feature `std`,
  `serde` `1.0.229` with feature `derive`,
  `serde_json` `1.0.151`,
  `sha2` `0.11.0`,
  `tempfile` `3.27.0`,
  `thiserror` `2.0.20`,
  `tokio` `1.53.1` with features `io-util`,
  `macros`,
  `net`,
  `rt`,
  `sync` and `time`,
  `zeroize` `1.8.2`,
  `windows-sys` `0.61.2` with thirty-six Win32 features including `Win32_System_JobObjects`,
  `Win32_System_Threading`,
  `Win32_Security`,
  `Win32_System_Services`,
  `Win32_NetworkManagement_WindowsFirewall` and `Win32_Networking_WinSock`,
  and `windows` `0.62.2` with `Win32_Foundation`,
  `Win32_NetworkManagement_WindowsFirewall`,
  `Win32_System_Com` and `Win32_System_Variant`.
- Licence fields of those external direct dependencies from crates.io:
  `flatbuffers` `Apache-2.0`,
  `tokio` `MIT`,
  and `getrandom`,
  `serde`,
  `serde_json`,
  `sha2`,
  `tempfile`,
  `thiserror`,
  `zeroize`,
  `windows-sys` and `windows` are `MIT OR Apache-2.0` or `Apache-2.0 OR MIT`.
  All are permissive and compatible with `LGPL-3.0-or-later`.
  The six workspace crates inherit Apache-2.0.
- Same-author packages:
  the six workspace crates are by the same repository author;
  no external direct dependency is authored by `m62624`.
- Transitive surface and lockfile:
  the repository `Cargo.lock` package graph reachable from `cageforge-windows` `0.15.0` includes optional,
  development and other-target edges in addition to Windows runtime edges.
  No Cargo resolution or build ran here,
  so that lockfile traversal is not the exact Windows compile graph.
  The runtime-relevant families present in the graph are `tokio`,
  `mio`,
  `socket2`,
  `bytes`,
  `hyper`,
  `hyper-util`,
  `http-body-util`,
  `hickory-resolver`,
  `thiserror`,
  `sha2`,
  `serde`,
  `serde_json`,
  `tempfile`,
  `rustix`,
  `getrandom`,
  `zeroize`,
  `flatbuffers`,
  `windows-sys` `0.61.2`,
  `windows` `0.62.2` and shared workspace crates.
  The optional `download-helpers` feature pulls `ureq`,
  `rustls`,
  `aws-lc-rs`,
  `tar`,
  `lzma-rust2` and `zip`.
  Development dependencies of `cageforge-windows` are `cageforge-config`,
  `cageforge-permissions` and `pretty_assertions`;
  the wider lockfile also holds test crates such as `proptest` and `jsonschema` for other workspace packages.
  The facade `cageforge` `0.15.0` additionally depends on `cageforge-permissions`,
  optional `cageforge-config`,
  `serde`,
  `serde_json`,
  `sha2`,
  `thiserror` and `tokio`,
  and selects `cageforge-windows` on Windows.
- Dependency policy fit:
  `cageforge-windows` and `windows-sys` do not appear in `rust-catalog.toml`.
  The catalog holds `windows = ">=0.101.0"`,
  while this crate asks for `windows` `0.62.2`;
  it also asks for versions below several catalog floors,
  including `getrandom` `0.4.3` against `>=0.4.4`,
  `serde` `1.0.229` against `>=1.0.230`,
  `serde_json` `1.0.151` against `>=1.0.157`,
  `sha2` `0.11.0` against `>=0.11.3` and `tokio` `1.53.1` against `>=1.54.2`;
  `flatbuffers`,
  `thiserror` and `zeroize` are also absent from the catalog.
  This requires catalog and version alignment work in any later adoption;
  it is not a source hard-gate failure.
- Build and artifact surface:
  `crates/cageforge-windows/build.rs:1-23` only emits a target
  environment variable and a cfg when `native-assets/<target>/manifest.json` exists;
  it compiles nothing and downloads nothing.
  There is no procedural macro and no lifecycle install script in the crate.
  The published `cageforge-windows` package carries prebuilt helper binaries
  for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`:
  `cageforge-windows-setup.exe` and `cageforge-windows-command-runner.exe`,
  each with a `manifest.json`.
  For x86-64 the manifest SHA-256 values are `fe25a410e8f9f90f84fcf78f96c96cb6cbb246cd003c21c021d5c6fdf6bc101a`
  for the setup helper and `f02a452f5840bb7fcb0373a65bdbe609c5823602231e47a901b077ebc5bddacb`
  for the command runner;
  the manifest also records archive SHA-256 `e11974561a5c9ce42633d9d0edd0511efe281e7041c3215c7c379e090eb00d81`.
  The SHA-256 values of the files in the published crate match that manifest.
  `crates/cageforge-windows/src/helpers.rs:5-35` pins the manifest and,
  under `embedded-helpers`,
  embeds both executables as bytes;
  the default `bundled-helpers` feature instead looks for sibling or packaged helper files.
  `ci/dist/prepare-native-helpers.py:31-84` builds them with
  `cargo build --locked --release --target <target> --no-default-features`
  and `RUSTFLAGS` containing `-Ctarget-feature=+crt-static`;
  `ci/dist/check-helper-packages.py:21-90` builds the publication candidate and
  compares the packaged crate bytes with the tested native bundle.

## Production source: job object creation, kill-on-close and assignment

`cageforge-windows` is a Windows-native sandbox backend.
Its public entry point is `WindowsBackend`,
constructed only after `WindowsSetup::verify()` reads back a completed
elevated installation (`crates/cageforge-windows/src/backend.rs:61-78`).
`prepare` binds a command and effective sandbox policy;
`spawn` creates one launch boundary per command
(`backend.rs:97-137`).

### Creation, kill-on-close and read-back

The job object is created in `ParentJob::new`:

```rust
// m62624/cageforge@6428eac514e1:crates/cageforge-windows/src/runner/parent.rs:398-421
    pub(crate) fn new() -> Result<Self, ParentJobError> {
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(ParentJobError::Create {
                code: unsafe { GetLastError() },
            });
        }
        let job = Self {
            handle: unsafe { OwnedHandle::from_raw_handle(handle as RawHandle) },
        };
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if unsafe {
            SetInformationJobObject(
                job.handle.as_raw_handle() as _,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        } == 0
        {
            return Err(ParentJobError::Configure {
                code: unsafe { GetLastError() },
            });
        }
```

`parent.rs:423-439` also sets `JOB_OBJECT_UILIMIT_ALL` through
`SetInformationJobObject(..., JobObjectBasicUIRestrictions, ...)`,
then calls `verify_limits()`.
`parent.rs:487-530` queries the limits back with `QueryInformationJobObject` and rejects the job unless
`LimitFlags` equals exactly `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
(`parent.rs:504-507`) and the UI restriction class equals `JOB_OBJECT_UILIMIT_ALL` (`parent.rs:525-528`).
No `JOB_OBJECT_LIMIT_BREAKAWAY_OK` or `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK` flag was found in the crate source.
The README protection matrix also states that the boundary
`assigns the child atomically at creation, enables kill-on-close and all
configured UI restrictions, and disallows breakaway`
(`crates/cageforge-windows/README.md:382`).

`RunnerLaunch::start` calls `ParentJob::new()` for every launch
(`crates/cageforge-windows/src/runner/launch.rs:165`),
duplicates an assign-only job handle into the runner process
(`launch.rs:217`;
the duplicate is `JOB_OBJECT_ASSIGN_PROCESS` only at `parent.rs:444-466`),
and stores the parent job in `BoundaryTerminator`
(`launch.rs:228`;
type at `parent.rs:31-33`).
`BoundaryTerminator::drop` calls `job.terminate(125)` and then terminates
and waits for the runner (`parent.rs:378-392`).
`ParentJob::terminate_handle` calls `TerminateJobObject` and then polls
`ActiveProcesses` until zero or a five-second deadline
(`parent.rs:477-483` and `parent.rs:534-570`).

### Process assignment and resume handshake

The job handle is sent to the runner in the spawn request
(`crates/cageforge-windows/src/runner/session.rs:208`).
The runner wraps that handle in a local `OwnedHandle`
(`crates/cageforge-windows/src/bin/windows_runner/process.rs:146-152`)
and installs it as a creation-time job list attribute before creating the sandboxed process:

```rust
// m62624/cageforge@6428eac514e1:crates/cageforge-windows/src/bin/windows_runner/process.rs:211-246
            let mut attributes =
                ProcessAttributeList::new(if environment.is_some() { 4 } else { 3 })?;
            if let Some(environment) = &environment {
                environment.attach(attributes.as_mut_ptr())?;
            }
            if unsafe {
                UpdateProcThreadAttribute(attributes.as_mut_ptr(), 0,
                windows_sys::Win32::System::Threading::PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
                (&raw mut package).cast(), size_of_val(&package), std::ptr::null_mut(), std::ptr::null())
            } == 0
            {
                return Err(ProcessStartError::Package {
                    operation: WindowsRunnerFailureCode::PackageAttribute,
                    code: unsafe { GetLastError() },
                });
            }
            attributes.apply_job(job.as_raw_handle())?;
            attributes.apply_handles(child_handles)?;
            startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = child_handles[0];
            startup.StartupInfo.hStdOutput = child_handles[1];
            startup.StartupInfo.hStdError = child_handles[2];
            startup.lpAttributeList = attributes.as_mut_ptr();
            if unsafe {
                CreateProcessAsUserW(
                    token.raw(),
                    application.as_ptr(),
                    command_line.as_mut_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    1,
                    CREATE_NO_WINDOW
                        | CREATE_UNICODE_ENVIRONMENT
                        | EXTENDED_STARTUPINFO_PRESENT
                        | windows_sys::Win32::System::Threading::CREATE_SUSPENDED,
```

`ProcessAttributeList::apply_job` at `crates/cageforge-windows/src/bin/windows_runner/process.rs:517-534`
uses `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
so the suspended child is enrolled in the job at creation.
In the network or PSEC branch the runner also calls
`AssignProcessToJobObject` directly after verifying the client package and token (`process.rs:299-319`).
The runner reports `RunnerMessage::Suspended { process_id }`
(`crates/cageforge-windows/src/bin/windows_runner/mod.rs:288-291`).
The parent opens and verifies the suspended process handle and checks
`IsProcessInJob` through `BoundaryTerminator::verify_held_process`
(`crates/cageforge-windows/src/runner/parent.rs:300-333`;
call at `session.rs:245-246`).
Only after that check does the parent send `ResumeVerified`
(`session.rs:253-256`),
and the runner resumes the thread with `ResumeThread` (`process.rs:333-346`;
`mod.rs:299-303`).
The runner's local job handle is not stored in `SpawnedProcess`;
it drops when `start_suspended` returns,
while the parent retains the only job handle in `BoundaryTerminator`.
`session.rs:458-460` calls `terminate_job` after the runner reports the root command exit;
`session.rs:397-408` kills the boundary on explicit `kill`;
`process.rs:290-334` implements `WindowsChild` drop recovery.

### Containment scope: caller or children it starts

- The crate can contain only a command it starts through `WindowsBackend::spawn`.
  The public API exposes `WindowsBackend::prepare` and `WindowsBackend::spawn` (`backend.rs:97-137`),
  returning a `WindowsChild` (`crates/cageforge-windows/src/process.rs:24-45`)
  with stream and lifecycle methods but no job handle accessor
  (`process.rs:67-205`).
- The job types and handles are crate-private:
  `ParentJob` and `BoundaryTerminator` are `pub(crate)`
  (`crates/cageforge-windows/src/runner/parent.rs:31-33,66-68`),
  and `RunnerLaunch` is `pub(crate)`
  (`crates/cageforge-windows/src/runner/launch.rs:48-54`).
  No `AssignProcessToJobObject` call was found on the caller's process;
  the only call on an arbitrary process is the runner's
  `AssignProcessToJobObject` at `process.rs:310` for the child it just created,
  and the creation-time job-list path at `process.rs:227`.
- Each `spawn` creates a new job object:
  `backend.rs:193` calls `RunnerLaunch::start`,
  and `launch.rs:165` calls `ParentJob::new()`.
  The crate README says one `spawn` protects the command and all of its descendants as one process tree,
  and separate `spawn` calls are separate sandbox instances
  (`crates/cageforge-windows/README.md:251-254`).
- Therefore the calling worker itself is never in any job,
  and the worker's direct children such as `git` are outside the job unless
  the worker routes every child launch through `WindowsBackend::prepare` and `spawn` with a complete sandbox policy.
  That route would still place each spawned command in its own job,
  not in one job holding the worker and every process it starts.
- To put the worker itself in a Cageforge job,
  another process must call the library and spawn the worker as its sandboxed command.
  That is an added supervisor or relaunch process outside the worker,
  not containment of the caller by the library.

### Prompt end, shell exit and kill

- The crate does not hold or watch the async-prompt shell pipe and does not know the PowerShell host process.
  Its job handle lives in the calling worker through `RunnerLaunch` and `WindowsChild`.
  If the worker remains alive after the PowerShell host exits or is killed,
  the worker-held job handle keeps the job alive.
  If the worker exits or is killed abruptly,
  the kernel closes its job handles and the tested kill-on-close path ends the spawned command tree.
- The checked-in `parent_death_child_harness` spawns a child,
  writes its process id,
  and calls `std::process::exit(0)` without running Rust destructors
  (`crates/cageforge-windows/tests/windows_backend.rs:1613-1655`);
  `run_parent_process_death_probe` then waits for the frozen fixture to exit (`tests/windows_backend.rs:1657-1675`).
  Its comment states that `KILL_ON_JOB_CLOSE` must terminate the complete
  sandbox boundary (`tests/windows_backend.rs:1651-1654`).
  That test proves parent-death kill-on-close for the crate's spawned command tree,
  not containment of the caller worker or cleanup driven by the shell pipe.
- The descendant fixture test proves that when a spawned root exits,
  `WindowsChild::wait` terminates its remaining descendants
  (`tests/windows_backend.rs:1561-1607,2702-2753`).
  `WindowsChild` drop,
  kill and timeout also end the complete job boundary
  (`tests/windows_backend.rs:2795-2799,2822-2833,2859-2867`).
  Those paths are driven by the Rust caller,
  not by the PowerShell host or the prompt pipe.

## What it adds beyond the job object

Using `cageforge-windows` in `async-prompt` is not a job-object wrapper substitution;
it introduces the following components and host changes.

- Supervisor and runner process per spawn:
  `crates/cageforge-windows/README.md:5` states that the crate runs commands with dedicated accounts,
  restricted tokens,
  ACLs and a Job Object.
  `crates/cageforge-windows/src/runner/bootstrap.rs:3,159,182` starts a clean current-user bootstrap process that runs
  `cageforge-windows-command-runner.exe`.
  `crates/cageforge-windows/src/bin/windows_runner/bootstrap.rs:3,367`
  uses `CreateProcessWithLogonW` to create the runner under a dedicated local account.
  `runner/launch.rs:165-228` starts that runner,
  creates the job and wires the pipes;
  `bin/windows_runner/mod.rs:274-326` runs one sandboxed command and waits.
  Network modes add a proxy receiver peer process
  (`crates/cageforge-windows/src/bin/windows_runner/peer.rs:190-330`).
  For every `spawn` there is therefore a runner process outside the job,
  plus a transient bootstrap process and any network peer,
  beside the sandboxed command tree.
- Full sandbox layer:
  the launch path creates a restricted primary token
  (`crates/cageforge-windows/src/bin/windows_runner/mod.rs:263-273`),
  a private desktop (`process.rs:133` and `bin/windows_runner/desktop.rs`),
  an AppContainer or PSEC package for network modes
  (`process.rs:174-227` and `src/psec.rs`),
  a filesystem ACL plan and deny authorities
  (`backend.rs:143-157`,
  `src/filesystem/`),
  and network firewall and WFP enforcement
  (`README.md:87-91,388-391`).
  Every command must be described through `cageforge-command` and `cageforge-policy-compose`,
  with at least a readable runtime root and a permitted working directory
  (`README.md:246-254` and the policy examples in the crate README).
  The worker cannot keep spawning `git` and tool commands through ordinary
  `std::process::Command` calls and still have them inside this boundary.
- Persistent elevated host setup:
  `WindowsSetup::install` runs an elevated helper through the Windows
  `runas` shell verb and returns `ElevationCanceled` if the UAC prompt is
  cancelled (`crates/cageforge-windows/src/setup/mod.rs:306-323` and `:312-313`);
  `README.md:17-18` documents that Windows can ask for administrator
  approval and `:65` notes repeat calls can request UAC again.
  Setup creates two persistent ordinary local accounts,
  a managed local group,
  DPAPI-protected credentials,
  protected state and lock files,
  owner-scoped ACLs,
  offline firewall rules and mandatory WFP filters
  (`README.md:81-94`).
  It installs protected copies of the two helper executables
  (`README.md:37-40`) and verifies the complete installation on every `WindowsBackend::new()` (`backend.rs:61-78`).
  Strict Windows named-pipe mode refuses launch before any process starts
  (`README.md:387` and `src/local_ipc.rs`),
  and network access needs PSEC-capable Windows 11 builds
  (`README.md:45-63`).
  These are persistent host configuration changes and a UAC installation
  step that the accepted async-prompt design does not have.
- Async runtime dependency:
  `tokio` is a direct Windows dependency with runtime,
  macros,
  network,
  sync and time features
  (`crates/cageforge-windows/Cargo.toml:49`);
  the crate creates internal current-thread tokio runtimes in the network
  gateway (`crates/cageforge-windows/src/network/mod.rs:741-753`) and proxy peer (`src/network/peer.rs:135-141`).
  The public facade is synchronous and states that it does not impose an async runtime on the caller
  (`crates/cageforge/src/lib.rs:12-14`),
  but the dependency and internal runtime code are still added to the build.
- Prebuilt helper artifacts:
  the crate embeds or loads two freshly versioned executable helpers for each Windows target,
  as listed under `Licence and dependency surface`.
  A build using default features needs those files on disk or the `embedded-helpers` feature to embed them.
- Policy and setup state persistence:
  setup state and accounts remain installed between prompts,
  and each launch acquires a capability lease and rewrites or verifies filesystem ACLs and cleanup state
  (`backend.rs:141-180`,
  `src/capability/` and `src/filesystem/plan.rs`).
  That is much larger than the accepted prompt worker's job-object duty.

## Provenance, prebuilt helpers and published artifact

- Repository metadata read on 2026-12-20:
  `m62624/cageforge`,
  created `2026-08-17T09:05:40Z`,
  not archived,
  default branch `main`,
  licence `Apache-2.0`,
  pushed `2026-12-20T18:19:29Z`,
  `open_issues_count` `0`,
  contributors `m62624` with 667 contributions and `github-actions[bot]` with 18.
- Releases:
  `v0.15.0` published `2026-12-20T15:00:53Z` is the latest of 19 releases
  from `v0.1.0` on `2026-09-08` through `v0.15.0`;
  the December 2026 releases include `v0.8.0`,
  `v0.9.0`,
  `v0.10.0`,
  `v0.11.0`,
  `v0.11.1`,
  `v0.12.0`,
  `v0.13.0`,
  `v0.14.0`,
  `v0.14.1` and `v0.15.0`.
- Source provenance:
  `UPSTREAM.md:1-16` records that the current Rust implementation is
  independently authored and tracks review against an OpenAI Codex baseline
  commit `8aedba0c4f5e0f52abb8e49388d9cc8b1f84ec1e` dated 2026-12-19;
  it states that MXC,
  the Windows sandbox service,
  transparent TCP routing and TLS interception remain outside the adaptation.
  `NOTICE` states the current crates contain no copied Codex source and that
  Bubblewrap `v0.13.1` source is retained under `crates/cageforge-bwrap/vendor/bubblewrap/` under `LGPL-2.1-or-later`.
  `UPSTREAM.md` lists the Bubblewrap commit `362936aea0d5c6e70f7af75d2d44b5a914cb4ba2`.
- Published artifact provenance:
  crates.io reports trusted publishing from GitHub repository `m62624/cageforge`,
  workflow run `50634009838`,
  sha `df7de59b3c6acb28f9a7fa58c0ef66743232a106`.
  Tag `v0.15.0` points at `15614579c6a2f8b7d1d0febde143659fe82d59ad`,
  and the published crate records that sha1 with `dirty: true`.
  The release workflow `.github/workflows/release.yml:293-335` downloads the tested helper artifacts,
  runs `prepare-native-helpers.py --stage-all`,
  runs `check-helper-packages.py --compare target/verified-registry`,
  dry-runs `cargo publish` and publishes workspace crates using crates.io trusted publishing.
  The workflow `.github/workflows/release.yml:1-120` prepares an RC branch,
  runs full CI on the release candidate and tags the tested commit.
- Prebuilt helper mapping:
  the published `cageforge-windows-0.15.0` archive contains `native-assets/x86_64-pc-windows-msvc` and
  `native-assets/aarch64-pc-windows-msvc` with both helper EXEs and `manifest.json`.
  The x86-64 manifest hashes match the files in the published crate.
  `ci/dist/native.py:69-119` verifies PE architecture,
  records per-file SHA-256 and the archive SHA-256,
  and stages the assets;
  `ci/dist/check-helper-packages.py:21-90` compares the packaged crate bytes with the tested native bundle.
  No Authenticode signature,
  Sigstore attestation or independent reproducible rebuild verification of
  the two helper EXEs was found in the workflow or scripts read.
- Security history:
  GitHub security advisory `GHSA-2m4x-73f2-97fv` published `2026-12-12T20:33:05Z` reports a medium-severity issue:
  concurrent Windows sandboxes could read files granted to another command.
  Its vulnerable range is `cageforge-windows < 0.10.0`,
  confirmed on `0.9.0`,
  patched in `0.10.0`;
  PR 56 and release `v0.10.0` are linked.
  The candidate version `0.15.0` is outside the vulnerable range.
  No other repository security advisory was returned.

## Tests, CI and mutation evidence

- Tests:
  `crates/cageforge-windows/tests/windows_backend.rs` is a Windows integration
  suite with fixture helpers under `tests/support/`.
  Relevant job coverage includes:
  - `sandbox_process_fixture` modes that spawn a descendant,
    signal readiness and sleep before writing a marker
    (`tests/windows_backend.rs:1561-1607`);
  - an end-to-end descendant probe that waits for the root and complete Job
    Object and asserts no escape marker is written
    (`tests/windows_backend.rs:2702-2753`);
  - `parent_death_child_harness` and `run_parent_process_death_probe` for parent death with skipped destructors
    and kill-on-close cleanup
    (`tests/windows_backend.rs:1613-1675`,
    called at `:2859-2860`);
  - explicit kill,
    timeout,
    drop and active-child lifecycle checks
    (`tests/windows_backend.rs:2795-2799,2822-2833,2859-2867`);
  - named-pipe,
    ACL,
    filesystem,
    workspace and setup lifecycle tests,
    plus network and PSEC tests in `tests/support/psec.rs`.
  No test covers putting the calling worker itself in a job,
  because no such API exists;
  no test covers a prompt pipe or a PowerShell host kill.
- CI:
  `.github/workflows/ci.yml:976-1130` defines `native-windows`
  with matrix suites `server` on `windows-2025` (Windows Server 2025 x64)
  and `psec` on `windows-11-arm` (Windows 11 ARM64 PSEC),
  across feature modes `no-default-features`,
  `bundled-helpers` and `all-features`.
  `ci/native/test-windows-backend.ps1:1-57` enumerates the test list,
  separates the `psec::` suite and one ignored negative case,
  runs the server suite on the server host,
  and asserts the exact passed count summary.
  `.github/workflows/ci.yml:1017-1114` also builds the Windows binaries,
  installs setup,
  runs profile launch and service startup checks,
  checks ARM64 target compilation,
  runs rustfmt,
  clippy in all feature modes,
  rustdoc and facade and CLI tests.
  The CI routing job can select Windows checks by changed paths
  (`.github/workflows/ci.yml:49-140`),
  and the release workflow runs CI with `full: true`
  (`release.yml:92-100`).
- Fuzzing and mutation:
  no fuzz target,
  cargo-fuzz directory,
  mutation configuration or proptest usage was found in the `cageforge-windows` crate;
  `proptest` is a workspace dependency used by other packages' tests.
  `tarpaulin.toml` sets a workspace coverage threshold,
  but `coverage-portable` in `.github/workflows/ci.yml:1132-1175` lists only
  portable packages and excludes `cageforge-windows`;
  its comment marks the mandatory metric as a TODO to re-enable.
  No Windows coverage report was found.
- Source quality:
  `crates/cageforge-windows/src/lib.rs:8-13` applies `#![cfg(target_os = "windows")]`,
  `#![deny(missing_docs)]` and denies `clippy::expect_used` and `clippy::unwrap_used` outside tests;
  the workspace manifest `Cargo.toml:53-59` denies `unsafe_code` with
  scoped `#[allow(unsafe_code)]` on individual FFI functions and enables clippy `all = "warn"`.
  Errors are typed with `thiserror` and read-back checks fail closed.
  The crate is large:
  source modules include `src/filesystem/acl.rs` at 2,113 lines,
  `src/network/mod.rs` at 1,424 lines,
  `src/capability/state_runtime.rs` at 1,330 lines,
  `src/filesystem/plan.rs` at 1,165 lines,
  `src/bin/windows_setup/security.rs` at 1,147 lines,
  `src/bin/windows_runner/process.rs` at 953 lines and `src/runner/parent.rs` at 570 lines.
  That breadth is the sandbox,
  not the job-object responsibility.
  No JS or script syntax boundary is involved in the job path;
  FFI calls are guarded by the crate's unsafe policy and read-back checks.

## Maintenance audit

- Sample method:
  queried repository metadata,
  all issues through the issues and search endpoints,
  the ten most recently updated pull requests with their review and comment endpoints,
  recent commits and releases on 2026-12-20.
- Issues:
  the repository has `has_issues: true` and zero open or closed issues
  (`search/issues` for `is:issue` returned `total_count` `0`;
  the issues endpoint returned no non-pull-request entries).
  There are no open bug reports,
  feature requests or unanswered issue comments to inspect.
  The tracker is low-signal,
  not evidence of health or abandonment.
- Pull requests:
  the ten most recently updated are PR 98,
  99,
  97,
  96,
  95,
  94,
  93,
  92,
  91 and 90,
  all created and closed on 2026-12-19 or 2026-12-20.
  Seven were authored by `m62624` and three release-sync PRs by `github-actions[bot]`;
  all were merged by `m62624`.
  None has an issue comment and none has a review.
  Merge latency ranges from under one minute for PR 91 and PR 96 to about six hours fifty minutes for PR 95;
  PR 98 took about two hours,
  PR 99 about one hour fifteen minutes,
  PR 97 about thirty-nine minutes,
  PR 93 about thirty-six minutes,
  PR 92 about twenty-five minutes,
  PR 94 about five hours forty minutes and PR 90 about fifty-four minutes.
  No external contributor pull request appears in this sample,
  so there is no unreviewed external fix signal in it.
- Releases and activity:
  19 releases from `v0.1.0` on 2026-09-08 to `v0.15.0` on 2026-12-20,
  with ten releases in December 2026 and the latest pushed the same day as the query.
  Recent commits are by `m62624` and the release bot.
  The repository is not archived and its default branch is active.
- Maintainer concentration:
  the contributors endpoint lists only `m62624` and `github-actions[bot]`.
  Releases,
  reviews and merges in the sample come from the single human maintainer.
  There is no second maintainer or external review trail in the sample.
- Security and compatibility:
  the repository had one medium advisory
  (`GHSA-2m4x-73f2-97fv`) with a patched `0.10.0`,
  and current `0.15.0` is outside the range.
  No open issue reports a compatibility failure or abandonment;
  the tracker has no issues at all.
- Maintenance reading:
  active releases with a low-signal empty issue tracker,
  same-day single-maintainer merges with no review comments,
  one published security fix,
  and high maintainer concentration.
  It is not abandoned,
  and it does not show independent public review or issue support.

## Hard-gate findings and outcome

- Category fit:
  pass.
  `cageforge-windows` `0.15.0` is an inspectable Rust Cargo library crate
  (`crates/cageforge-windows/Cargo.toml:24-26`,
  `has_lib: true`) and the facade `cageforge` is also a library.
  A Rust program can depend on it as a library,
  subject to the setup and policy requirements above.
- Licence:
  pass.
  Apache-2.0 is compatible with `LGPL-3.0-or-later`;
  direct dependency licence fields are permissive.
  The Linux-only Bubblewrap LGPL component is not a dependency of the Windows crate.
  Transitive license closure was not computed by Cargo.
- Provenance and inspectability:
  pass on source and artifact mapping,
  with limitations recorded:
  the repository and published crate are inspectable and match at the job source files;
  tag,
  commit,
  crates.io checksums,
  trusted publishing metadata,
  helper hashes and CI packaging verification exist.
  Prebuilt helper EXEs have source-to-artifact mapping through the CI build
  and manifest hashes,
  but no independent signature or reproducible-build verification was found.
- Required platform:
  pass as a target claim.
  Windows x86-64 is the primary CI Windows Server 2025 target,
  and Windows ARM64 is also checked and tested for PSEC.
  No Windows runtime validation ran here.
- Security boundary:
  inspectable and wide,
  with one patched medium advisory in an older version.
  No runtime security validation ran here.
- H1:
  fail.
  The crate does not watch the async-prompt shell pipe and does not contain
  the worker or hold a job handle in the PowerShell host.
  Its job handle lives in the calling worker;
  if the worker stays alive after the PowerShell host exits or is killed,
  the job remains held by the worker.
  Its checked-in parent-death test proves kill-on-close for the spawned
  command tree when the calling process exits without destructors,
  not containment of the worker tree or cleanup driven by the shell.
- H2:
  **fail**.
  The worker is never assigned to any job.
  The crate creates a separate job per `spawn` and enrolls only the
  command it spawns at creation through `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  with an additional `AssignProcessToJobObject` for the network client path.
  It exposes no current-process assignment or arbitrary-child containment API;
  the worker's direct children such as `git` are outside the job unless
  every launch is rewritten through its sandbox API,
  and separate spawns still get separate jobs.
  The requirement is one job holding the worker and every process it starts.
- H3:
  not the deciding failure.
  The crate stores no process number in the shell and does not change shell job control,
  and its runner does not stay alive between prompts.
  Its per-spawn helper process and persistent host setup are still extra design changes recorded under H5.
- H4:
  pass at the source,
  licence and artifact-mapping level,
  with the prebuilt helper limitations and the uncomputed transitive licence closure recorded.
- H5:
  **fail**.
  The accepted design has one Rust worker per prompt started directly by the PowerShell hook,
  with no supervisor process and with `git` and tool children under the worker's job.
  This library only wraps a spawned child and requires an external supervisor or relaunch to contain the worker itself.
  Using it would also add a full sandbox,
  a per-spawn runner process and transient bootstrap process,
  persistent local accounts and elevated UAC setup,
  firewall and WFP rules,
  filesystem ACL rewriting,
  a tokio runtime dependency,
  prebuilt helper executables and a complete per-command policy layer.
  That is not a job-object substitution;
  it is a larger process,
  shell and host change the design does not have.

**Outcome:
exits before finalist validation on hard-constraint failures H1,
H2 and H5.**
The category,
library availability,
licence and artifact-mapping gates pass,
and this is not a product-category mismatch.
It is a hard-constraint failure under the governing skill.
It is not hard-gate confirmed,
does not become a finalist,
and receives no score,
ranking or recommendation in this record.

Deciding evidence:
`crates/cageforge-windows/src/runner/parent.rs:398-439` creates kill-on-close jobs,
`crates/cageforge-windows/src/bin/windows_runner/process.rs:227-246,299-319`
assigns only the spawned child at creation and in the network path,
`crates/cageforge-windows/src/runner/launch.rs:165` creates a new job per launch,
the public API at `crates/cageforge-windows/src/backend.rs:97-137` exposes
only `prepare` and `spawn` for a child command,
and `crates/cageforge-windows/README.md:5,81-94,251-254,382` describes the dedicated-account runner,
persistent elevated setup,
separate job per spawn and full sandbox boundary.
The worker itself is not contained by any of those job objects.

## Evidence limits and what was not done

- No candidate code was built,
  linked,
  tested or executed,
  and no Windows or other guest was started.
  Every behavior claim rests on cited upstream source,
  upstream documentation,
  upstream tests and CI,
  or GitHub and crates.io metadata as written,
  not on a runtime invocation.
- The relevant Windows job,
  runner,
  bootstrap,
  process,
  backend,
  setup and helper paths,
  tests,
  CI and release scripts were read.
  The large filesystem ACL,
  network,
  setup verification and capability state internals were not read line by line;
  no decisive claim depends on their detailed implementation beyond the summaries cited.
- Dependency data comes from manifests,
  the repository `Cargo.lock` and crates.io licence fields;
  no Cargo resolution or build ran,
  so the exact Windows feature compile graph and transitive licence closure were not computed.
- The two embedded helper EXEs were hashed and matched to the published manifest,
  but were not executed,
  signature-checked or rebuilt independently.
  No Authenticode signature,
  Sigstore attestation or reproducible-build result was found.
- The maintenance sample covers the whole existing issue tracker
  (which has no issues) and the ten most recently updated pull requests;
  older pull requests were not inspected.
  The security advisory read is the repository advisory endpoint only;
  no separate ecosystem advisory database query ran.
- No second-vendor or second-agent review checked this record.
  The record is unapproved and non-final,
  and only the project declares work complete (rule `SGO`).
  No background process or systemd unit was started by this run.
