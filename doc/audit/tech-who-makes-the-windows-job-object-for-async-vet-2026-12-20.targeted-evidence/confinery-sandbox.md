# Targeted source evidence: confinery-sandbox 0.1.1

Unapproved and non-final.
This Pi run wrote and checked this record;
no second reviewer or independent check ran.
This record recommends nothing and scores nothing.
It ran no candidate code and no Windows guest.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `confinery-sandbox` `0.1.1`,
  source repository [`confinery/confinery`](https://github.com/confinery/confinery),
  repository commit `471910d816adc80d3baf987430cf406c3e4a2590`
  (the revision recorded in the vet report's ledger),
  published tag `v0.1.1` commit `e8e432c3eb724fd37df8e84d2cbe869ef65dd4bc`,
  crates.io checksum `923dfe6178629b0a7b9623603b0499b83538d94ce005c06b679a917068cba0d6`.
- Ledger entry:
  [`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md),
  section `Candidate ledger`,
  subsection `confinery-sandbox`,
  and list `Serious alternatives after category screening`.
  The vet report lists it as a Rust Cargo library crate and a serious alternative pending targeted source evidence.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`,
  sections `Screening hard gates`,
  `Open-source technology gates`,
  `Maintenance audit` and `Evidence records`;
  checked on 2026-12-20.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `Each shell`.
- Access date:
  2026-12-20,
  in the main checkout `/home/user/Monochromatic` on branch `main`,
  with source reads from the run scratch folder.
  The clone is shallow and expires;
  the upstream repository and commit identify every citation,
  and this record cites no scratch path as evidence.
- Started and last updated:
  2026-12-20T21:16:01-05:00.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  and the vet report whole;
  cloned `confinery/confinery` with `gh repo clone confinery/confinery <run scratch>/confinery -- --depth 1`
  and checked that `HEAD` is the ledger commit `471910d816ad`;
  read the workspace and crate manifests,
  licence,
  Windows backend source,
  public library surface,
  `confinery-core` policy defaults,
  tests,
  CI workflows,
  release workflow and documentation;
  downloaded the published `confinery-sandbox-0.1.1.crate`,
  checked its SHA-256 against crates.io metadata,
  read its `Cargo.lock` and `Cargo.toml`,
  and compared its Windows source with the clone;
  queried GitHub API for repository metadata,
  branches,
  tags,
  releases,
  commits,
  contributors,
  issues and pull requests and their timelines;
  queried crates.io metadata for `confinery-sandbox` and `confinery-core`;
  checked this repository's records and Rust dependency catalog for `confinery`
  and its dependencies;
  wrote this file only.
- What is open:
  the owner's decision on the extra supervisor process this crate requires in front of the worker;
  how prompt end closes the job object when the crate exposes no public job handle,
  terminate call or pipe watcher;
  this candidate's Windows guest finalist validation;
  scoring,
  sensitivity,
  ranking and recommendation.
- Evidence basis:
  every claim below rests on the candidate's producer source at the cited `path:line`
  or on a GitHub or crates.io API response at the date above;
  no runtime probe and no stand-in was used for any behaviour claim.

## Candidate identity, provenance and access

- Candidate and version:
  `confinery-sandbox` `0.1.1`,
  a published Rust library crate.
  crates.io metadata reports `license` `Apache-2.0`,
  `has_lib` true,
  `bin_names` empty,
  `rust_version` `1.82`,
  `edition` `2021`,
  crate size 52958 bytes,
  code-line count 3220 across 19 files,
  and publication at 2026-07-04T01:52:40Z by user `confinery`.
- Repository and revision:
  `https://github.com/confinery/confinery`,
  created 2026-07-03T19:04:29Z,
  default branch `main`.
  The clone was made with `gh repo clone confinery/confinery <run scratch>/confinery -- --depth 1`;
  its `HEAD` is `471910d816adc80d3baf987430cf406c3e4a2590`,
  dated 2026-07-04T08:19:51+01:00,
  authored by `confinery`,
  subject `fix(wslc): detect via real invocation instead of a guessed install path`.
  That is the commit named in the vet report's ledger entry.
  The GitHub branches API reported `main` at the same SHA;
  the other branches are dependabot branches.
- Published artifact mapping:
  crates.io version `0.1.1` has checksum `923dfe6178629b0a7b9623603b0499b83538d94ce005c06b679a917068cba0d6`.
  The downloaded `confinery-sandbox-0.1.1.crate` has the same SHA-256.
  Its `.cargo_vcs_info.json` names `sha1` `e8e432c3eb724fd37df8e84d2cbe869ef65dd4bc`,
  the `v0.1.1` tag commit (GitHub tag `v0.1.1` at that commit,
  release published 2026-07-04T01:51:25Z),
  one commit before the repository `main` head `471910d816ad`.
  The rendered crate `Cargo.toml` declares `name = "confinery-sandbox"`,
  `version = "0.1.1"`,
  `license = "Apache-2.0"`,
  `[lib] name = "confinery_sandbox"` and `path = "src/lib.rs"`.
- Source difference between release and head:
  `diff -u` of published `src/windows/mod.rs` against the clone's
  `crates/confinery-sandbox/src/windows/mod.rs` has one hunk in the
  `wslc::is_available()` error message at `windows/mod.rs:61-68`;
  the `JobObject` code at lines 207-277 is identical in both.
  Published `src/windows/mod.rs` SHA-256 is `57d4052cbdabc61dcaa76f00a018f66d66bd30d13d6ad42e68cbb9f25e4dc2b2`;
  clone `src/windows/mod.rs` SHA-256 at `471910d816ad` is
  `eb2a88b3820c625cd09c9af94ac60a0c2ca3b6d492a5b255313e7dcf87c4e51f`.
  `src/lib.rs` SHA-256 is the same in both:
  `cb61f2df03b250e2fcdb4df37be4310f5d6ea6fa8853a626cd04f5f9bd5b6772`.
  Published `Cargo.toml` SHA-256 is `b51310eb9ca03dc653c56ece87315f021292244def65a603092e012aaa1ee54d`;
  clone `crates/confinery-sandbox/Cargo.toml` SHA-256 is
  `152dcf65c89c0a091d09e5f05c5b12167f6097c784ad043a9ff3496388a273e3`.
- Provenance and artifacts:
  the crate is source-only;
  the tree contains no `build.rs`,
  no checked-in generated source in `confinery-sandbox`,
  and no prebuilt binary.
  The `windows` dependency supplies generated Microsoft bindings.
  The workspace release workflow
  (`.github/workflows/release.yml:33-57`) builds the `confinery` CLI for
  `x86_64-unknown-linux-musl` and `x86_64-pc-windows-msvc`,
  generates a CycloneDX SBOM,
  and signs artifacts with cosign;
  it does not publish crates.
  crates.io publication is attributed to the `confinery` account,
  created 2026-07-04T00:06:16Z;
  `trustpub_only` is false and `trustpub_data` is null.
- Repository-record check:
  `rg -n -i --fixed-strings 'confinery' doc package --glob '!**/node_modules/**' --glob '!**/Cargo.lock'`
  from `/home/user/Monochromatic` matched only the vet report's own discovery records,
  ledger subsection and evidence-limits lines
  (`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md:705,808-809,818,919-920,2817-2841,3929,4080`);
  no earlier verdict or repository precedent exists.

## Licence and dependency surface

- Licence:
  the workspace manifest sets `license = "Apache-2.0"` (`Cargo.toml:9`);
  the repository's `LICENSE` file is the Apache License,
  Version 2.0.
  crates.io metadata for `confinery-sandbox` `0.1.1` reports `Apache-2.0`.
  The published `.crate` tarball carries the manifest's `license = "Apache-2.0"` but does not include a `LICENSE` file;
  the licence text is in the repository.
  Apache-2.0 passes the vet report's H4 licence check,
  as the report already records for other Apache-2.0 candidates.
- Direct dependencies of `confinery-sandbox`
  (`crates/confinery-sandbox/Cargo.toml:14-38`):
  - all targets:
    `confinery-core` (path dependency,
    same repository and author),
    `thiserror = "2"`,
    `tracing = "0.1"`,
    `serde = "1"` with `derive`.
  - Windows target (`cfg(windows)`):
    `windows = "0.58"` with features `Win32_Foundation`,
    `Win32_System_JobObjects`,
    `Win32_System_Threading`,
    `Win32_Security`,
    `Win32_System_Diagnostics_Debug`.
  - Linux target (`cfg(target_os = "linux")`,
    not compiled on Windows):
    `nix = "0.29"`,
    `libc = "0.2"`,
    `seccompiler = "0.4"`,
    `landlock = "0.4"`,
    `caps = "0.5"`,
    `syscalls = "0.6"`.
  - dev only:
    `tempfile = "3"`.
- Same-author dependency:
  `confinery-core` `0.1.1` is a required runtime dependency from the same
  repository and publisher (`crates.io` checksum `6f9fb02ecde3d40b78608f7399d9ccf6ec1b8aeb420a22f34100fc5e3510ad20`,
  licence `Apache-2.0`).
  It extends the audit surface with the profile,
  policy and audit model
  (`crates/confinery-core/Cargo.toml:14-21`):
  `serde`,
  `serde_json`,
  `toml = "0.8"`,
  `thiserror = "2"`,
  `tracing = "0.1"`,
  `tracing-subscriber = "0.3"` and `time = "0.3"`.
- Transitive closure:
  the published crate's `Cargo.lock` resolves 86 packages,
  covering both target-specific sets.
  On a Windows build the compiled set starts from `confinery-sandbox`,
  `confinery-core`,
  `thiserror` (with `thiserror-impl`),
  `tracing`,
  `serde` (with `serde_core` and `serde_derive`),
  and `windows` `0.58.0`
  (with `windows-core`,
  `windows-implement`,
  `windows-interface`,
  `windows-result`,
  `windows-strings` and `windows-targets` import libraries),
  plus the `confinery-core` closure:
  `serde_json`,
  `toml` `0.8.23` (`toml_datetime`,
  `toml_edit`,
  `toml_write`,
  `winnow`,
  `indexmap`,
  `equivalent`,
  `hashbrown`),
  `time` `0.3.53` (`deranged`,
  `num-conv`,
  `powerfmt`,
  `time-core`,
  `time-macros`),
  `tracing-subscriber` `0.3.23`
  (`nu-ansi-term`,
  `matchers`,
  `regex-automata`,
  `regex-syntax`,
  `aho-corasick`,
  `memchr`,
  `sharded-slab`,
  `thread_local`,
  `lazy_static`,
  `smallvec`,
  `once_cell`,
  `tracing-log`,
  `tracing-serde`,
  `log`,
  `valuable`,
  `pin-project-lite`),
  and the proc-macro stack `proc-macro2`,
  `quote`,
  `syn`,
  `unicode-ident`.
  Also present in the lock through Windows-target crates are `windows-sys` `0.61.2` and `windows-link` `0.2.1`.
  The Linux-only stack (`nix`,
  `libc`,
  `seccompiler`,
  `landlock`,
  `caps`,
  `syscalls`) is not compiled on Windows but remains in Cargo's lock resolution.
- Repository catalog fit:
  `crates/confinery-sandbox/Cargo.toml:29` requires `windows = "0.58"`.
  The repository catalog holds `windows = ">=0.101.0"` (`rust-catalog.toml:163`)
  and a named legacy catalog `[catalogs.windows-legacy] windows = "0.58"`
  (`rust-catalog.toml:215-217`,
  used by `package/file-manager/app`).
  `thiserror` and `time` have no catalog entry in `rust-catalog.toml`.
  The catalog holds `toml = ">=1.2.3"` (`rust-catalog.toml:142`),
  while `confinery-core` requires `toml = "0.8"`.
  The published lock also resolves `serde 1.0.228` against catalog floor `>=1.0.230`,
  `tracing 0.1.44` against `>=0.1.45`,
  and `tracing-subscriber 0.3.23` against `>=0.3.24`
  (`rust-catalog.toml:129,145,148`).
  Neither `confinery-sandbox` nor `confinery-core` is in the catalog.

## Windows job-object source

The Windows backend is `crates/confinery-sandbox/src/windows/mod.rs`.
It is the only file in the repository that calls `CreateJobObjectW`,
`AssignProcessToJobObject`,
`SetInformationJobObject` for a job,
`TerminateJobObject` or `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
(`rg -n` over `crates/confinery-sandbox/src`,
`crates/confinery/src` and `crates/confinery-core/src` found those symbols only there).
The backend's own doc comment says it uses a Job Object for memory and process
limits and whole-tree termination with `KILL_ON_JOB_CLOSE`,
and that filesystem and network confinement are not enforced on this backend
(`crates/confinery-sandbox/src/windows/mod.rs:1-10`).

The job is created and configured in `JobObject::create`:

```rust
// confinery/confinery@471910d816ad:crates/confinery-sandbox/src/windows/mod.rs:212-239
impl JobObject {
    fn create(memory: Option<u64>, pids: Option<u32>) -> Result<Self> {
        let handle = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
            .map_err(|e| SandboxError::layer("job_object", format!("create failed: {e}")))?;
        let job = JobObject { handle };

        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        let mut flags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        if let Some(mem) = memory {
            flags |= JOB_OBJECT_LIMIT_JOB_MEMORY;
            limits.JobMemoryLimit = mem as usize;
        }
        if let Some(pids) = pids {
            flags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
            limits.BasicLimitInformation.ActiveProcessLimit = pids;
        }
        limits.BasicLimitInformation.LimitFlags = flags;

        unsafe {
            SetInformationJobObject(
                job.handle,
                JobObjectExtendedLimitInformation,
                &limits as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        }
        .map_err(|e| SandboxError::layer("job_object", format!("set limits failed: {e}")))?;
```

- Job creation:
  `CreateJobObjectW(None, PCWSTR::null())` at `windows/mod.rs:214` passes NULL attributes,
  so the handle is not inheritable.
- Kill-on-close:
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is set at `windows/mod.rs:219-220`
  together with `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`.
  No breakaway limit flag is set.
  Optional `JOB_OBJECT_LIMIT_JOB_MEMORY` and `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`
  limits are added from the profile's `memory` and `pids`
  (`windows/mod.rs:221-229`;
  `JobObject::create` is called at `windows/mod.rs:86-89` with
  `profile.resources.memory` and `profile.resources.pids`).
  `SetInformationJobObject` with `JobObjectExtendedLimitInformation` is called at `windows/mod.rs:232-237`;
  UI restrictions are set with a second `SetInformationJobObject` call at `windows/mod.rs:241-258`.
- Process spawning and assignment:
  the command is started with `Command::spawn()` at `windows/mod.rs:151`,
  with no `CREATE_SUSPENDED` creation flag and no creation-time job list;
  the child handle is passed to `job.assign(process)` at `windows/mod.rs:156-157`.
  `JobObject::assign` calls `AssignProcessToJobObject(self.handle, process)` at `windows/mod.rs:263-266`.

```rust
// confinery/confinery@471910d816ad:crates/confinery-sandbox/src/windows/mod.rs:263-277
    fn assign(&self, process: HANDLE) -> Result<()> {
        unsafe { AssignProcessToJobObject(self.handle, process) }
            .map_err(|e| SandboxError::layer("job_object", format!("assign failed: {e}")))
    }

    fn terminate(&self, code: u32) {
        let _ = unsafe { TerminateJobObject(self.handle, code) };
    }
}

impl Drop for JobObject {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.handle) };
    }
}
```

- Termination and close:
  `run` waits on the child handle with `WaitForSingleObject`
  and,
  only when the profile's timeout expires,
  calls `job.terminate(137)` (`windows/mod.rs:159-167`).
  `TerminateJobObject` is the only termination call (`windows/mod.rs:268-270`).
  After `child.wait()` (`windows/mod.rs:169`),
  `run` returns and `JobObject` drops,
  calling `CloseHandle` (`windows/mod.rs:273-277`);
  with kill-on-close set,
  closing the last handle ends the processes in the job.
- Descendants:
  the worker assigned at `windows/mod.rs:156-157` is the process spawned at line 151;
  descendants it creates inherit the job by Windows' documented default because no breakaway flag is set.
  The crate does not itself call `GetCurrentProcess` or assign the caller;
  it assigns only the child handle from `child.as_raw_handle()`.
- Container backend branch:
  if the profile sets `windows.container_image`,
  `run` dispatches to `wslc::WslcSandbox::run` instead of the Job Object path
  (`windows/mod.rs:54-71`).
  The `wslc` backend spawns `wslc` with `Command::new("wslc")` and no Job Object
  (`windows/wslc.rs:87-94` for availability and `windows/wslc.rs:175-184` for run).
- Spawn-to-assignment window:
  because `cmd.spawn()` at `windows/mod.rs:151` returns before
  `job.assign` at line 157 and the child is not created suspended,
  a child that creates a grandchild in that interval runs that grandchild outside the job;
  a child that exits before assignment makes the assignment fail.
  The crate's own code contains no suspended start and no creation-time `PROC_THREAD_ATTRIBUTE_JOB_LIST` path.

## Caller containment and public library surface

- Public API of `confinery-sandbox` (`crates/confinery-sandbox/src/lib.rs:8-52`):
  public modules `detect`,
  `error`,
  `report` and `spec`;
  re-exported `detect`,
  `HostCapabilities`,
  `Result`,
  `SandboxError`,
  `LayerOutcome`,
  `LayerStatus`,
  `SandboxReport` and `SandboxSpec`;
  trait `Sandbox` with `fn run(&self, spec: &SandboxSpec, auditor: &mut Auditor) -> Result<SandboxReport>`
  and `fn backend(&self) -> &'static str`;
  function `platform_sandbox() -> Box<dyn Sandbox>`.
  The `windows` module is private (`mod windows;` at `lib.rs:19-20`),
  and `WindowsSandbox` and `JobObject` are not re-exported.
  There is no public function,
  method or type that creates a job object,
  returns a job handle,
  assigns a process,
  terminates a job,
  closes a job,
  or watches the PowerShell pipe.
- The only job assignment in the crate is `job.assign(HANDLE(child.as_raw_handle()))` at `windows/mod.rs:156-157`,
  on the child just spawned at line 151.
  There is no `GetCurrentProcess` assignment path.
- Answer to "can a program depend on it as a library":
  yes,
  it is a published Rust library crate with a `[lib]` target and
  a program can add it as a Cargo dependency and call `platform_sandbox().run(&spec, &mut auditor)`.
  But it cannot contain the calling process itself:
  it contains only children it starts itself through `Command::spawn`.
  A worker that is itself the process started by the PowerShell hook
  cannot use this crate to put itself and its descendants into the job.
  To use the job object the worker would have to be spawned by a separate
  Rust supervisor process that calls `platform_sandbox().run(...)`;
  the worker could instead call `run` for each child it starts,
  but those would be separate jobs per child and would not put the worker in the job,
  failing the accepted design's one-job-for-worker-and-descendants structure.
- Consequence for prompt end:
  `run` blocks in `WaitForSingleObject` (`windows/mod.rs:163`) and
  `child.wait()` (`windows/mod.rs:169`) until the child exits or the profile timeout fires.
  The job handle is a local variable inside `run` and is not returned.
  On prompt end the shell's pipe close is not observed by this crate;
  the only in-crate job termination is the timeout call at `windows/mod.rs:165-167`
  and the handle close in `Drop` at `windows/mod.rs:273-277`.
  A supervisor using this crate would have to exit or be killed on pipe close
  so that the process exit closes the job handle and triggers kill-on-close,
  or the crate would need changing to expose termination or pipe handling.
  No such supervisor code exists in this crate.

## What it would add beyond the job object

- A supervisor process:
  as described in `Caller containment and public library surface`,
  the crate requires a separate Rust process that spawns the worker under `Sandbox::run`.
  The accepted design starts the worker directly from the PowerShell hook
  and has no supervisor process;
  this is an extra process in front of the worker,
  recorded here as an H5 design change for the owner,
  not as a reason to add one silently.
- The Confinery sandbox and profile model:
  `SandboxSpec` holds a `confinery_core::Profile` plus command,
  working directory,
  home,
  namespace option and dry-run flag
  (`crates/confinery-sandbox/src/spec.rs:10-41`);
  `SandboxSpec::new` takes a `Profile` from the separate same-author `confinery-core` crate.
  `run` requires a `&mut Auditor` from `confinery-core`,
  checks `spec.program()` and `spec.check_tool_allowed()`
  (`windows/mod.rs:73-74`),
  records `AuditEvent::SandboxStart`/`SandboxExit` events
  (`windows/mod.rs:76-80,180-185`),
  and returns a `SandboxReport` with applied and skipped layers.
- Default policy effects beyond the job object:
  `common::apply_env(&mut cmd, &profile.env)` at `windows/mod.rs:148`
  clears the child's environment and applies the profile's environment policy
  (`common.rs:22-47`).
  The default profile uses `EnvMode::Allowlist` (`crates/confinery-core/src/env.rs:44-51`) with only `PATH`,
  `HOME`,
  `USER`,
  `LOGNAME`,
  `LANG`,
  `LC_ALL`,
  `TERM`,
  `TZ` and `TMPDIR`
  (`env.rs:35-42`),
  and on Windows injects `PATH=C:\Windows\System32;C:\Windows` when absent
  (`common.rs:43-46,144-147`).
  The default `ResourceLimits` apply 2 GiB job memory and 512 active processes
  (`crates/confinery-core/src/resources.rs:35-57`),
  which become `JOB_OBJECT_LIMIT_JOB_MEMORY` and `JOB_OBJECT_LIMIT_ACTIVE_PROCESS` flags in the job
  (`windows/mod.rs:221-229`).
  The backend also sets UI restrictions on the job
  (`windows/mod.rs:241-258`).
  A consumer that only wants the job object would therefore also carry
  Confinery's profile defaults and policy model and would need a `Profile`
  configured for the worker's environment and limits.
- No async runtime:
  the crate uses `std` only,
  with `std::process::Command` and synchronous waits
  (`windows/mod.rs:13,151,163,169`);
  no tokio or async runtime dependency is present in its manifest.
  The only `std::thread` use is the `wslc` backend's timeout watcher
  (`common.rs:96-127`),
  not the Job Object backend.
- Source size:
  `crates/confinery-sandbox/src` has 19 Rust source files and 4339 lines by `wc -l`;
  `crates/confinery-sandbox/src/windows/mod.rs` is 303 lines,
  with `struct JobObject` and its `impl` at lines 207-277,
  and `crates/confinery-sandbox/src/windows/wslc.rs` is 396 lines.
  crates.io metadata reports 3220 code lines across 19 files for `0.1.1`.
  The relevant Windows job-object portion is the `JobObject` type and its
  three methods plus the call sequence in `run`.

## Tests and CI

- Pull-request CI (`.github/workflows/ci.yml`):
  - `lint` on `ubuntu-latest` runs `cargo fmt --all --check` and
    `cargo clippy --all-targets --all-features -- -D warnings`
    (`ci.yml:16-28`).
  - `test` runs `cargo test --workspace --all-features` on a matrix of `ubuntu-latest` and `windows-latest`
    (`ci.yml:30-42`).
  - `build-static` builds the Linux musl CLI and smoke-tests `confinery doctor`
    (`ci.yml:44-58`);
    `supply-chain` runs `cargo-deny` check bans,
    licenses,
    sources and advisories
    (`ci.yml:60-67`);
    `fuzz-smoke` runs the three `cargo-fuzz` targets for 30 seconds each
    (`ci.yml:69-85`).
- Windows Job Object test coverage:
  `crates/confinery-sandbox/src/windows/mod.rs` has no `#[cfg(test)]` module
  and no `#[test]` function
  (`rg -n '#\[test\]' crates/confinery-sandbox/src/windows/mod.rs` found none).
  There is no test that asserts job creation,
  limit flags,
  assignment success,
  child or grandchild membership,
  timeout termination,
  or kill-on-close behaviour.
  The only tests under `src/windows` are in `windows/wslc.rs:296-396`:
  they test `build_wslc_args` and `is_available`,
  not the Job Object backend.
  `common.rs:154-168` has one `apply_env` test;
  the remaining unit tests are under `src/linux` and `confinery-core`.
- What Windows CI does exercise in the CLI tests:
  `crates/confinery/tests/cli.rs:185-212` has `dry_run_prints_plan`,
  `tool_allowlist_denies_other_tools` and `invalid_profile_blocks_run`.
  `dry_run_prints_plan` calls `confinery run --dry-run`,
  which reaches `JobObject::create` before the `if spec.dry_run` return
  (`windows/mod.rs:86-89,131`),
  so it indirectly calls `CreateJobObjectW` and `SetInformationJobObject`
  and drops the handle on return;
  it does not spawn a child,
  assign a process or exercise termination.
  The tests that launch a real command under isolation
  (`runs_a_command_in_the_sandbox` and the denial/mount tests at `crates/confinery/tests/cli.rs:234-452`)
  are `#[cfg(target_os = "linux")]`
  (`cli.rs:234,252,297,350,414`),
  so Windows CI does not launch a command through the Job Object backend in the integration suite.
- Fuzz and mutation evidence:
  the fuzz targets (`crates/confinery-core/fuzz/Cargo.toml:23-37`) cover `Profile::from_toml_str`,
  `Profile::from_json_str` and `ByteSize`/`HumanDuration` parser inputs in `confinery-core`;
  no fuzz target covers `confinery-sandbox` or the Windows job code.
  A search for mutation configuration or workflow found none
  (`rg -n -i 'mutat|fuzz' .github Cargo.toml crates --glob '!Cargo.lock'`
  returned only the fuzz references listed here).
- Coverage:
  the tracked files contain no coverage configuration and no published coverage report.

## Maintenance audit

- Repository metadata from `gh api repos/confinery/confinery`:
  created 2026-07-03T19:04:29Z,
  default branch `main`,
  not archived,
  licence detector `Apache-2.0`,
  stars 1,
  forks 0,
  watchers 0,
  open issues count 6,
  `pushed_at` 2026-08-14T13:34:40Z,
  `updated_at` 2026-07-06T11:35:05Z.
- Releases and tags:
  releases API returned `v0.1.0`
  (published 2026-07-04T00:51:41Z,
  tag commit `63223b1d31c3bc28010fb7490724932ba135230a`) and `v0.1.1`
  (published 2026-07-04T01:51:25Z,
  tag commit `e8e432c3eb724fd37df8e84d2cbe869ef65dd4bc`);
  no later release exists at access time.
  crates.io shows `confinery-sandbox` `0.1.1` published 2026-07-04T01:52:40Z and `confinery-core` `0.1.1` published
  2026-07-04T01:52:07Z;
  crates.io download counts at access time are 214 for `confinery-sandbox`
  (191 for `0.1.1`) and 275 for `confinery-core`.
- Commits:
  the commits API returns commits authored by `confinery` from 2026-07-03T19:00:14Z to 2026-07-04T07:19:51Z,
  ending at `471910d816adc80d3baf987430cf406c3e4a2590`
  (`fix(wslc): detect via real invocation instead of a guessed install path`);
  the contributors API returns only user `confinery` with 37 contributions.
  No human commit exists on `main` after 2026-07-04;
  the repository `pushed_at` in 2026-08-14 is from dependabot branches.
  The `471910d816ad` commit after `v0.1.1` has not reached a release.
- Issue and pull-request sample:
  `gh api 'repos/confinery/confinery/issues?state=all&per_page=100&sort=updated&direction=desc'`
  and the pulls API returned 10 items in the last 12 months,
  all pull requests opened by `dependabot[bot]`,
  with no human-authored issue and no human-authored pull request.
  Six pull requests are open:
  `#3`,
  `#4`,
  `#5`,
  `#7`,
  `#9` and `#10`,
  created between 2026-07-10 and 2026-08-14,
  last updated through 2026-09-25;
  `#9` is a cargo dependency bump group opened 2026-07-31 and updated 2026-09-25.
  Four pull requests are closed:
  `#1`,
  `#2`,
  `#6` and `#8`,
  all with `merged: false` and `merged_at: null`,
  closed by `dependabot[bot]` itself
  (timeline actor `dependabot[bot]`),
  with the bot comment `Looks like these dependencies are updatable in another way, so this is no longer needed.`
  for `#2`,
  `#6` and `#8`,
  and `Superseded by #3.` for `#1`.
  The only non-bot timeline event is actor `confinery` doing `base_ref_force_pushed` on `#2` at 2026-07-03T21:55:32Z.
  There are no maintainer review comments,
  no maintainer actions on the dependabot pull requests,
  and no merges in the sample.
- Maintainer concentration and responsiveness:
  one account,
  `confinery`,
  owns all commits,
  releases,
  and crates.io publication;
  maintainer comments on issues and pull requests are absent from the sample.
  Open dependabot pull requests have not been merged or closed since 2026-07-31
  or earlier,
  and the latest main commit is 2026-07-04.
- Stale bugs,
  compatibility failures and security reports:
  no human issue,
  bug report,
  compatibility report or security advisory appears in the public tracker sample.
  `SECURITY.md` asks for private vulnerability reporting through GitHub;
  private advisories were not inspected.
- Assessment:
  maintenance is effectively dormant after a two-day initial development and
  release burst on 2026-07-03 and 2026-07-04.
  The tracked project has no human issue activity,
  no merged pull request and no release since 2026-07-04,
  and unattended dependabot pull requests remain open.
  This is a weak maintenance signal for criterion C7,
  not a screening hard-gate failure under the skill.

## Hard-gate decision

- Hard-gate status:
  confirmed at source.
  The candidate becomes a finalist for the later Windows guest validation task,
  with the open owner preference and validation items recorded below.
- Deciding evidence for the job object:
  `crates/confinery-sandbox/src/windows/mod.rs:213-239` calls
  `CreateJobObjectW` and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `SetInformationJobObject`;
  `windows/mod.rs:263-266` calls `AssignProcessToJobObject` for the spawned child;
  `windows/mod.rs:268-270` calls `TerminateJobObject` on timeout;
  `windows/mod.rs:273-277` closes the job handle on drop.
  The published `0.1.1` artifact checksum matches crates.io,
  its `.cargo_vcs_info.json` names tag `v0.1.1`,
  and the job-object code is identical between the release and the ledger commit.
  The licence is Apache-2.0 and the source is inspectable with no prebuilt artifact.
- Category fit:
  pass.
  It is a Rust Cargo library crate (`[lib]` at `crates/confinery-sandbox/src/lib.rs`;
  crates.io `has_lib` true),
  so a Rust program can depend on it.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass at source with validation items.
  The job has kill-on-close set and is closed on drop,
  and a supervisor that exits or is killed closes its job handle.
  The crate itself supplies no pipe watch and no public terminate or job handle,
  assigns the child after an unsuspended spawn,
  and was not run on Windows.
  Windows guest validation must test prompt end and host exit or kill,
  including the start-to-assignment race.
- H2 one job object ending its processes when closed on Windows x86-64:
  pass at source.
  One `CreateJobObjectW` job is created per `run`,
  kill-on-close is set,
  the spawned child is assigned,
  descendants inherit,
  and the handle closes on drop.
  `windows` `0.58` enables the JobObjects and Threading APIs,
  CI runs `cargo test --workspace --all-features` on `windows-latest`,
  and the release workflow builds `x86_64-pc-windows-msvc`
  (`.github/workflows/release.yml:42-43`).
  No runtime test ran in this record.
- H3 no process number stored by shell and no shell job-control change:
  pass at source.
  The job handle is held in the supervisor process,
  not named by the shell;
  the crate exposes no process-number API to the shell.
  A supervisor per prompt is not a process kept between prompts,
  but it is an extra process recorded under H5.
- H4 inspectable source,
  compatible licence and mapped prebuilt artifacts:
  pass.
  Source is public and inspectable,
  licence is Apache-2.0,
  the crates.io artifact checksum matches the downloaded crate,
  its VCS metadata names the tag commit,
  no prebuilt artifact is used,
  and no build script or generated source exists in this crate.
  The published crate tarball omits a `LICENSE` file;
  the repository has the Apache-2.0 text and the manifest declares it.
- H5 accepted design's prompt cycle and extra process:
  open owner preference,
  recorded as a design change.
  The crate contains only a child it spawns,
  so the hook cannot start the worker directly and have the worker put itself into this job;
  a separate Rust supervisor process must call `platform_sandbox().run(...)`
  and spawn the worker as its child.
  The vet report's H5 says any extra process the design does not have is stated for the owner before adoption,
  not treated as a liberty;
  its unresolved-preferences section already holds the same supervisor question for `process-wrap`,
  `command-group` and `processkit`.
  This preference does not fail a screening hard gate at this stage,
  and the candidate stays eligible for validation with the design change stated.
- Security boundary:
  pass at source for the job-object responsibility.
  The Windows backend explicitly reports filesystem and network layers as not enforced
  (`windows/mod.rs:8-10,118-128`);
  the job object path has no credential,
  network or shell parsing boundary,
  and the only extra subprocess path is the opt-in `wslc` backend
  (`windows/mod.rs:60-71`).
- Reproducible validation path:
  pass at source,
  not run.
  The repository has a Cargo workspace lock,
  `rust-toolchain.toml` pins toolchain `1.94.0`,
  and CI has a Windows test job.
  No build,
  test,
  binary or guest run occurred in this record.
- Maintenance:
  weak and effectively dormant,
  as recorded in `Maintenance audit`.
  This affects later scoring under C7,
  not a hard-gate exit.
- Outcome and reason:
  no screening or targeted hard gate failed,
  so the candidate is hard-gate confirmed and becomes a finalist for the later Windows guest validation task.
  The deciding evidence is the source path that creates the job object,
  sets kill-on-close,
  assigns the spawned child,
  terminates it on timeout and closes it on drop,
  together with the matched published artifact and Apache-2.0 licence.
  The costs and open items are:
  it cannot contain the caller itself;
  it adds a supervisor process and the Confinery profile and audit model
  with the same-author `confinery-core` dependency tree;
  it has no public job handle,
  terminate call or pipe watcher;
  it assigns after an unsuspended spawn;
  it has no test of assignment or kill-on-close;
  and its maintenance is dormant.
  Those are recorded for validation and scoring,
  not scored here.
  It is not validated,
  scored or recommended by this record.

## Commands run and results

All commands were read-only against the candidate and public APIs;
no candidate build,
test,
binary,
script or guest was run.
Working directory for repository and API commands was `/home/user/Monochromatic`;
source reads and artifact inspection ran under the run scratch folder.
Host:
CachyOS Linux,
`x86_64` (`uname -s -m` printed `Linux x86_64`);
no container or VM was used;
elapsed time was not measured;
all commands exited 0 except the `diff -u` calls noted below;
no failure output exists to keep.

- `gh repo clone confinery/confinery <run scratch>/confinery -- --depth 1`:
  exit 0;
  `HEAD` `471910d816adc80d3baf987430cf406c3e4a2590`.
- `git rev-parse HEAD` and `git log -1 --format=fuller` in the clone:
  exit 0;
  commit date 2026-07-04T08:19:51+01:00,
  author `confinery`,
  subject `fix(wslc): detect via real invocation instead of a guessed install path`.
- `curl -sS -A 'monochromatic-vet (targeted-evidence)' https://crates.io/api/v1/crates/confinery-sandbox`:
  exit 0;
  version `0.1.1` license `Apache-2.0`,
  checksum `923dfe6178629b0a7b9623603b0499b83538d94ce005c06b679a917068cba0d6`,
  `has_lib` true,
  `bin_names` empty,
  `rust_version` `1.82`,
  crate size 52958,
  linecounts 3220 code lines across 19 files.
- `curl -sS -A 'monochromatic-vet (targeted-evidence)' https://crates.io/api/v1/crates/confinery-core`:
  exit 0;
  version `0.1.1`,
  license `Apache-2.0`,
  checksum `6f9fb02ecde3d40b78608f7399d9ccf6ec1b8aeb420a22f34100fc5e3510ad20`.
- `curl -sS -L -A 'monochromatic-vet (targeted-evidence)' -o confinery-sandbox-0.1.1.crate https://static.crates.io/crates/confinery-sandbox/confinery-sandbox-0.1.1.crate`:
  exit 0;
  `sha256sum confinery-sandbox-0.1.1.crate` printed `923dfe6178629b0a7b9623603b0499b83538d94ce005c06b679a917068cba0d6`.
- `tar -xzf confinery-sandbox-0.1.1.crate -C crate-0.1.1`:
  exit 0;
  extracted tree has `Cargo.lock`,
  `Cargo.toml`,
  `Cargo.toml.orig`,
  `README.md`,
  `src/` and no `LICENSE`;
  `.cargo_vcs_info.json` names `e8e432c3eb724fd37df8e84d2cbe869ef65dd4bc`.
- `diff -u crate-0.1.1/confinery-sandbox-0.1.1/src/windows/mod.rs confinery/crates/confinery-sandbox/src/windows/mod.rs`:
  exit 1 because one hunk differs,
  the `wslc` availability error string at lines 61-68;
  the `JobObject` code is identical.
- `diff -u crate-0.1.1/confinery-sandbox-0.1.1/src/windows/wslc.rs confinery/crates/confinery-sandbox/src/windows/wslc.rs`:
  exit 1 because the release lacks the later `wslc` detection fix.
- `sha256sum` over the clone source and manifests:
  exit 0;
  `src/windows/mod.rs` `eb2a88b3820c625cd09c9af94ac60a0c2ca3b6d492a5b255313e7dcf87c4e51f`,
  `src/lib.rs` `cb61f2df03b250e2fcdb4df37be4310f5d6ea6fa8853a626cd04f5f9bd5b6772`,
  `Cargo.toml` `152dcf65c89c0a091d09e5f05c5b12167f6097c784ad043a9ff3496388a273e3`.
- `gh api repos/confinery/confinery --jq ...`:
  exit 0;
  created 2026-07-03T19:04:29Z,
  default branch `main`,
  archived false,
  licence `Apache-2.0`,
  stars 1,
  forks 0,
  `open_issues_count` 6,
  `pushed_at` 2026-08-14T13:34:40Z,
  `updated_at` 2026-07-06T11:35:05Z.
- `gh api 'repos/confinery/confinery/releases?per_page=100'` and
  `gh api 'repos/confinery/confinery/tags?per_page=100'`:
  exit 0;
  releases `v0.1.0` 2026-07-04T00:51:41Z and `v0.1.1` 2026-07-04T01:51:25Z;
  tags `v0.1.0` `63223b1d31c3bc28010fb7490724932ba135230a` and `v0.1.1` `e8e432c3eb724fd37df8e84d2cbe869ef65dd4bc`.
- `gh api 'repos/confinery/confinery/commits?per_page=100'`,
  `gh api repos/confinery/confinery/contributors` and `gh api 'repos/confinery/confinery/branches?per_page=100'`:
  exit 0;
  commits by `confinery` from 2026-07-03T19:00:14Z to 2026-07-04T07:19:51Z,
  contributors only `confinery` with 37 contributions,
  `main` at `471910d816adc80d3baf987430cf406c3e4a2590`
  and other branches dependabot.
- `gh api 'repos/confinery/confinery/issues?state=all&per_page=100&sort=updated&direction=desc'`,
  `gh api 'repos/confinery/confinery/pulls?state=all&per_page=100&sort=updated&direction=desc'`,
  `gh api repos/confinery/confinery/pulls/8`,
  `gh api repos/confinery/confinery/pulls/1`,
  `gh api repos/confinery/confinery/pulls/9`,
  and comments and timelines for issues `#1`,
  `#2`,
  `#6` and `#8`:
  exit 0;
  all returned items are dependabot pull requests,
  none merged,
  comments and closings by `dependabot[bot]`,
  no maintainer comment or review in the sample.
- `python3 -c` reading the published `Cargo.lock` with `tomllib`:
  exit 0;
  package list and dependency edges recorded under `Licence and dependency surface`.
- `rg -n` searches of the clone and of `/home/user/Monochromatic`:
  exit 0;
  `CreateJobObjectW`,
  `AssignProcessToJobObject`,
  `SetInformationJobObject`,
  `TerminateJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  occur only in `crates/confinery-sandbox/src/windows/mod.rs`;
  no `#[test]` in that file;
  no mutation configuration found;
  repository `confinery` matches only the vet report;
  `rust-catalog.toml` has `windows` entries at lines 163 and 216-217,
  `toml` at line 142,
  `serde`,
  `serde_json`,
  `tracing` and `tracing-subscriber` floors at lines 129,
  130,
  145 and 148,
  and no `thiserror` or `time` entry.
- `wc -l` over `crates/confinery-sandbox/src`:
  exit 0;
  19 files,
  4339 lines total,
  `windows/mod.rs` 303 lines,
  `windows/wslc.rs` 396 lines.

## Evidence limits and open items

- No candidate code was built,
  tested or run;
  no Windows guest or container was started.
  All behaviour statements come from source reading and public API metadata,
  not from runtime probes.
- The source clone is shallow at `471910d816ad` and expires;
  upstream repository paths and commit identify every citation.
- The published `0.1.1` crate omits `LICENSE` from the tarball;
  licence evidence is the manifest field and repository `LICENSE`.
- Private security advisories and dependabot alert state were not inspected.
- The transitive dependency list is read from the published `Cargo.lock`
  and manifests;
  no `cargo tree` or dependency resolution ran,
  and transitive licence files were not collected.
- Windows guest validation of this finalist still has to cover:
  worker and descendant tree membership,
  prompt end through complete Enter,
  empty Enter,
  Ctrl+C at the prompt and a new prompt,
  PowerShell host normal exit and kill,
  the unsuspended spawn-to-assignment window,
  the supervisor-process design change,
  and the absence of a public job handle or terminate call for prompt-end handling.
- Scoring,
  sensitivity,
  ranking and recommendation are not done here.
  Only the project declares work complete (rule `SGO`).
