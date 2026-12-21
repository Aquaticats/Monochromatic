# Targeted source evidence: `bonsai-windows-process` 0.1.12

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `bonsai-windows-process` `0.1.12`,
  source repository [`symbiogenesis/SnapdragonBonsaiRunner`](https://github.com/symbiogenesis/SnapdragonBonsaiRunner),
  commit `f91bd40cc40b5c186b9d84df4fefc3b32377301a`,
  commit date 2026-12-04T04:11:27Z,
  crates.io checksum `adc638749ee0695dda3bc6e1d69954d19b4fe8997211ea86fa1844c1b481c621`,
  published 2026-12-04T04:14:02.221195Z.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `How it is built`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI boundary through `windows-sys` and hand-audited native code;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:07:00-05:00.
- Last updated:
  2026-12-20T21:14:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository with
  `gh repo clone symbiogenesis/SnapdragonBonsaiRunner <scratch>/SnapdragonBonsaiRunner -- --depth 1`
  at commit `61ddeceb97a1946286ee31a1c5a9f4278ccf1a9b`,
  then fetched commit `f91bd40cc40b5c186b9d84df4fefc3b32377301a`
  and read the crate source at that commit;
  downloaded the published `.crate` from
  `https://static.crates.io/crates/bonsai-windows-process/bonsai-windows-process-0.1.12.crate`,
  matched its SHA-256 to the crates.io checksum,
  read `.cargo_vcs_info.json`,
  `Cargo.toml`,
  `Cargo.toml.orig`,
  `Cargo.lock`,
  `LICENSE`,
  `NOTICE`,
  the job-object path and public API in `src/`,
  the ownership tests and probe under `tests/`,
  and module headers across the crate,
  the repository root `Cargo.toml`,
  `rust-toolchain.toml`,
  `.cargo/config.toml`,
  `README.md`,
  `docs/sandboxing.md`,
  `docs/licensing.md`,
  `docs/validation.md`,
  `tools/bonsai/src/sandbox_qualification.rs`,
  `tools/bonsai/src/sandbox_qualification/windows.rs`,
  `tools/ci/src/prebuilt_test.rs`,
  and searched every file under `.github/workflows/`;
  compared the published source hashes against commit `f91bd40`;
  queried crates.io and GitHub APIs for versions,
  licence,
  dependencies,
  owners,
  trusted publishing data,
  repository metadata,
  releases,
  tags,
  commits,
  contributors,
  issues and pull requests;
  read `rust-catalog.toml` and [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md);
  ran no candidate code,
  build,
  test,
  binary,
  script,
  Cargo command or Windows guest.
- What is open:
  the supervisor or re-exec process design change and the output route are open preferences for the owner;
  x86-64 Windows support is not built or tested by upstream CI;
  every Windows runtime behaviour remains for the Windows guest validation task;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Candidate and version

- Published package:
  `bonsai-windows-process` `0.1.12`,
  crates.io `created_at` 2026-10-25T07:09:53.722772Z for the crate,
  latest version published 2026-12-04T04:14:02.221195Z,
  `has_lib = true`,
  `rust_version = "1.101"`,
  `edition = "2024"`,
  `license = "Apache-2.0"`,
  `trustpub_only = true`,
  repository `https://github.com/symbiogenesis/SnapdragonBonsaiRunner`,
  keywords `windows`,
  `process`,
  `job-object`,
  `supervision`,
  categories `os::windows-apis`,
  description "Windows Job ownership and bounded native process lifecycle for Bonsai".
- Source pin:
  `.cargo_vcs_info.json` records `sha1 = "f91bd40cc40b5c186b9d84df4fefc3b32377301a"` and
  `path_in_vcs = "src/windows-process"`.
  The commit subject is
  `Bump bonsai-windows-credentials 0.1.14 and bonsai-windows-process 0.1.12 for release-2026-12-03-prism50-runner31-v2`.
  The published package hashes for `src/native.rs`,
  `src/lib.rs` and `tests/ownership.rs`,
  after newline normalization,
  match the files at that commit.
  The repository default-branch head at access time was `61ddeceb97a1946286ee31a1c5a9f4278ccf1a9b`,
  dated 2026-12-15T21:11:27-06:00,
  which differs from the published `0.1.12` source in several files.
- Crate root declaration:
  `src/lib.rs:1-7` says "Windows 10+ process ownership using an unnamed,
  noninheritable Job object.
  A suspended root must enter its Job before its first instruction;
  dropping its owner kills the complete tree."
  and line 7 is `#![cfg(windows)]`.
- Package targets:
  the manifest declares `[lib] name = "bonsai_windows_process"`,
  a second binary `bonsai-push-recovery` at `src/bin/bonsai-push-recovery.rs`,
  and a test probe binary `bonsai-process-test-probe` at `tests/support/probe.rs` requiring the `test-probe` feature.
  The crate package has no README and no changelog file.

## Licence and dependency surface

- Licence:
  `Cargo.toml.orig:6` declares workspace-inherited licence;
  the root `Cargo.toml:24` sets `license = "Apache-2.0"`,
  the crates.io version record reports `Apache-2.0`,
  and `LICENSE` in the published package is the Apache License 2.0 text.
  `NOTICE` says original code is Apache-2.0 and preserves MIT terms for
  Prism/ggml and Camelid portions of other repository paths;
  those named paths (`tools/ternary`,
  `tools/codec-probe`,
  `tools/prism`,
  `src/prism-runtime`) are outside this crate package.
  Apache-2.0 is permissive and compatible with the repository's `LGPL-3.0-or-later` licence for hard constraint H4.
  The repository's `docs/licensing.md` lists the optional dependencies
  `mxc-sdk` as MIT and `flatbuffers` as Apache-2.0;
  this run did not independently fetch every transitive dependency licence.
- Direct dependencies from `Cargo.toml.orig:14-19` and the normalized published `Cargo.toml`,
  all under `[target.'cfg(windows)'.dependencies]`:
  `hex = "=0.4.3"`,
  `tracelogging = "=1.2.4"` and `windows-sys = "=0.61.2"` are non-optional;
  the `windows-sys` feature list includes `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects`,
  `Win32_System_Threading`,
  `Win32_System_ProcessStatus`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_Pipes`,
  `Win32_System_Threading`,
  `Win32_System_SystemInformation` and many graphics,
  registry,
  power,
  COM and networking features;
  optional dependencies are `ash = "=0.38.0"` for `vulkan`,
  `bonsai-neon-dot = "0.1.21"` and `bonsai-ternary = "0.1.17"` for `quant-kernels`,
  `flatbuffers = "=25.12.19"` and `mxc-sdk = "=1.1.0"` for `containment`.
- Features:
  `default = []`;
  `containment`,
  `vulkan`,
  `quant-kernels`,
  `test-probe` and `crash-dump`.
  Both `test-probe` and `crash-dump` add a `windows-sys` debug capability;
  `test-probe` also gates the job-membership probe module and the `bonsai-process-test-probe` binary.
- Closure from the published `Cargo.lock`:
  the non-optional Windows closure is `hex` `0.4.3`,
  `tracelogging` `1.2.4`,
  `tracelogging_macros` `1.2.4`,
  `windows-sys` `0.61.2` and `windows-link` `0.2.1`;
  the lock closure of every declared direct dependency and all optional features names 157 packages,
  including `tokio` `1.54.1`,
  `ureq` `3.5.2`,
  `native-tls`,
  `openssl-sys`,
  `windows` bindings and many target-independent packages.
  Those optional and target-independent packages are in the lockfile,
  not proven present in a default-features Windows build.
- Same-author packages:
  `bonsai-neon-dot` and `bonsai-ternary` are optional dependencies under the
  same organization's `prism-inference` repository in the workspace manifest;
  they are not needed for the default job-object path.
- Build and artifact surface:
  the published manifest sets `build = false`,
  the package has no `build.rs`,
  no procedural macro source and no downloaded artifact;
  the source is hand-written Rust with an audited native boundary.
  The published package contains one library,
  two binary targets and test sources;
  the plain library dependency does not build the binaries.
- Repository dependency policy:
  `bonsai-windows-process` is not in `rust-catalog.toml`,
  and neither are `windows-sys`,
  `hex`,
  `tracelogging`,
  `mxc-sdk`,
  `flatbuffers`,
  `ash`,
  `bonsai-neon-dot` or `bonsai-ternary`.
  The catalog holds `windows = ">=0.101.0"` only for Windows bindings.
  Adopting this crate needs catalog entries and a lockfile update in a later adoption,
  which is adoption work rather than a source hard-gate failure.
  `windows-sys` `0.61.2` already appears in the `package/async-prompt/cli`
  lockfile as a transitive package per the vet report.

## Source evidence: job object creation and assignment

The job-object path is in `src/native.rs` and is wrapped by the safe public `OwnedProcess` API in `src/lib.rs`.

- Job creation and kill-on-close:
  `src/native.rs:1953-1986` creates an unnamed noninheritable job with `CreateJobObjectW(null(), null())`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`,
  optionally adds `JOB_OBJECT_LIMIT_JOB_MEMORY`,
  `JOB_OBJECT_LIMIT_ACTIVE_PROCESS` and `JOB_OBJECT_LIMIT_PRIORITY_CLASS`,
  and applies the limits with `SetInformationJobObject`.
  No breakaway limit is set anywhere in the source.

```rust
// SnapdragonBonsaiRunner@f91bd40:src/windows-process/src/native.rs:1953-1985
fn launch_job(spec: &LaunchSpec<'_>) -> io::Result<OwnedHandle> {
    // SAFETY: Null attributes/name request a new noninheritable unnamed Job.
    let job = owned(unsafe { CreateJobObjectW(null(), null()) })?;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        // A headless engine must terminate on an unhandled exception rather
        // than waiting for a Windows Error Reporting dialog. The Job applies
        // this policy to descendants without changing the owner's error mode.
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    if let Some((memory, processes)) = spec.limits {
        limits.BasicLimitInformation.LimitFlags |=
            JOB_OBJECT_LIMIT_JOB_MEMORY | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
        limits.BasicLimitInformation.ActiveProcessLimit = processes;
        limits.JobMemoryLimit = memory;
    }
    if let Some(priority) = spec.priority_class {
        // A Job limit applies before the first root instruction and to
        // descendants, including compilers that create their own nested
        // Jobs. No process-wide setting is changed on the UI/launcher.
        limits.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PRIORITY_CLASS;
        limits.BasicLimitInformation.PriorityClass = priority;
    }
    // SAFETY: The handle is owned/live, class matches the initialized structure,
    // and the exact readable structure size is passed synchronously.
    check_win32_bool(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            win_size::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
        )
    })?;
    Ok(job)
}
```

- Assignment at process creation:
  `src/native.rs:819-857` passes the job handle into `CreationAttributes`
  and creates the root with `CREATE_SUSPENDED | EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW`
  and `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
  The source comment at lines 834-838 states that `JOB_LIST` "assigns the Job
  atomically before child code can run" and "no breakaway is enabled".
  This is creation-time enrollment,
  not a post-spawn assignment,
  so ordinary launches have no child-spawn window between `CreateProcessW` and job entry.

```rust
// SnapdragonBonsaiRunner@f91bd40:src/windows-process/src/native.rs:819-857
        let attributes = CreationAttributes::new(
            job.as_raw_handle(),
            inherited_handles,
            spec.mitigation_profile.flags(),
            containment_raw,
        )?;
        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = win_size::<STARTUPINFOEXW>();
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW;
        startup.StartupInfo.hStdInput = input.as_raw_handle();
        startup.StartupInfo.hStdOutput = output.as_raw_handle();
        startup.StartupInfo.hStdError = error_output.as_raw_handle();
        startup.lpAttributeList = attributes.address();
        let mut info = PROCESS_INFORMATION::default();
        // SAFETY: All strings are terminated and mutable command storage is live.
        // Attributes hold stable buffers and live handles. HANDLE_LIST restricts
        // inheritance to the standard streams and validated read-only sections;
        // JOB_LIST assigns the Job atomically before child code can run. An optional
        // complete double-NUL-terminated UTF-16 environment block stays allocated;
        // null inherits unchanged. Both process/thread handles are noninheritable,
        // and no breakaway is enabled.
        check_win32_bool(unsafe {
            CreateProcessW(
                executable.as_ptr(),
                command.as_mut_ptr(),
                null(),
                null(),
                1,
                CREATE_SUSPENDED
                    | EXTENDED_STARTUPINFO_PRESENT
                    | CREATE_NO_WINDOW
                    | CREATE_UNICODE_ENVIRONMENT
                    | spec.extra_creation_flags,
                environment.map_or(null(), |block| block.as_ptr().cast()),
                directory.as_ptr(),
                &raw const startup.StartupInfo,
                &raw mut info,
            )
        })?;
```

```rust
// SnapdragonBonsaiRunner@f91bd40:src/windows-process/src/native.rs:2087-2110
        let mut value = Self {
            storage: vec![0; bytes.div_ceil(size_of::<usize>())],
            handles: handles.into_boxed_slice(),
            jobs: Box::new([job]),
            mitigations: mitigations.map(Box::new),
            security_environment: security_environment.map(Box::new),
            initialized: false,
        };
        // SAFETY: Pointer-aligned buffer is writable for at least the requested
        // bytes. No other references alias its native attribute-list contents.
        check_win32_bool(unsafe {
            InitializeProcThreadAttributeList(value.address(), count, 0, &raw mut bytes)
        })?;
        value.initialized = true;
        value.update(
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            value.handles.as_ptr().cast(),
            size_of_val(value.handles.as_ref()),
        )?;
        value.update(
            PROC_THREAD_ATTRIBUTE_JOB_LIST,
            value.jobs.as_ptr().cast(),
            size_of_val(value.jobs.as_ref()),
        )?;
```

- Assignment repair and resume:
  `resume_owned` at `src/native.rs:1429-1486` checks `IsProcessInJob(process, job)`;
  when the root is not yet in the job,
  it calls `AssignProcessToJobObject` at line 1441,
  verifies membership again,
  requires mitigation policies for worker launches,
  and calls `ResumeThread` only after confirming job membership.
  The comments at lines 1459-1461 explain that the native PSEC creation broker can omit `JOB_LIST`,
  so suspended-root assignment is repaired explicitly.
  Failure during launch calls `terminate_failed_start` at `src/native.rs:1502-1539`,
  which calls `TerminateJobObject` on the job and `TerminateProcess` on the root before waiting for the root.

```rust
// SnapdragonBonsaiRunner@f91bd40:src/windows-process/src/native.rs:1436-1446
    let assigned = !process_in_job(process, job)?;
    if assigned {
        // SAFETY: The retained root was requested suspended and has not been
        // resumed by this owner. The live Job already has its complete limits.
        check_win32_bool(unsafe {
            AssignProcessToJobObject(job.as_raw_handle(), process.as_raw_handle())
        })?;
        if !process_in_job(process, job)? {
            return Err(io::Error::other("worker did not enter its required Job"));
        }
    }
```

- Termination and ownership lifetime:
  `NativeProcess` holds the job handle in `job: OwnedHandle` and the root in `process: OwnedHandle`,
  with the comment at `src/native.rs:556-560` that drop order closes the Job before the root handle.
  `stop_within` at `src/native.rs:1050-1060` calls `TerminateJobObject(self.job.as_raw_handle(), 1)`,
  waits for root and member handles,
  and checks that the job reports zero active processes.
  On guard drop with `containment` disabled,
  the `Drop` implementation has no additional action,
  so the owned job handle closes and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` terminates the job tree.

- What the crate can contain:
  it contains only children it starts itself.
  `src/lib.rs:1342-1343` declares `pub struct OwnedProcess(native::NativeProcess);` with the doc
  "Owns a complete native process tree;
  dropping it kills remaining processes."
  Every `OwnedProcess::start`,
  `start_inspection`,
  `start_graphics_probe`,
  `start_tool` or sandboxed start calls `NativeProcess::launch`,
  creates a new job for that launch,
  and enrolls the root created by `CreateProcessW`.
  The crate exposes no current-process assignment method,
  no arbitrary-process adoption method and no raw job handle.
  `AssignProcessToJobObject` appears once,
  on the freshly created root handle at line 1441;
  `ParentProcess` at `src/lib.rs:1379-1411` only opens a query and
  synchronize handle to observe another process's exit and never assigns it to a job.
  Consequently,
  a worker that depends on this crate directly runs outside the job,
  and each `OwnedProcess::start` launch gets its own job for its own root
  and descendants.
  It cannot satisfy H2's one job holding the worker itself and every process it
  starts unless an additional supervisor or re-exec stage calls
  `OwnedProcess::start` to launch the worker as the job root.
  With that supervisor or re-exec,
  the worker root and every descendant that inherits the job would be one job.

- Non-sandbox standard streams:
  `src/native.rs:478-490` defines `PipeMode` with only `None` in the default
  feature set and the two pipe variants under `#[cfg(feature = "containment")]`.
  `standard_streams` at `src/native.rs:1919-1951` gives the child `NUL` as
  standard input and creates new `CREATE_NEW` files for standard output and
  standard error for every non-containment launch.
  `ProcessSpec` and `ToolProcessSpec` require those absolute output paths,
  and `start` and `start_tool` pass `PipeMode::None`.
  Piped standard streams exist only with the `containment` feature,
  and `validate_sandboxed` at `src/lib.rs:1584-1594` rejects any `active_process_limit != 1` with
  "native sandbox requires a single-process worker policy".
  That constrains a piped child to a one-process job,
  so a child such as `git`
  that starts its own children cannot use the piped sandbox API under that check.
  The default non-containment route therefore changes an asynchronous pipe-based
  result route to new files unless the worker tails or forwards them.

- Job limits required for a worker launch:
  `validate_process_spec` at `src/lib.rs:2066-2083` rejects zero `memory_limit_bytes` or `active_process_limit`;
  `start` uses the headless mitigation profile and sets the job memory and active-process limits.
  `start_tool` at `src/lib.rs:1598-1637` uses `ToolProcessSpec` with no job memory or active-process limits,
  only the kill-on-close job,
  the child-only environment overlay and optional priority;
  `start_tool_with_removed` also removes named environment variables.

## Library use and what it adds beyond the job object

- Library dependence:
  yes,
  a Rust program can depend on it as a library.
  The published package has `[lib] name = "bonsai_windows_process"` at `src/lib.rs` (`has_lib = true`,
  `publish = ["crates-io"]`),
  and the safe public API starts with `OwnedProcess`,
  `ProcessSpec`,
  `ToolProcessSpec` and `ParentProcess`.
  Because `src/lib.rs:7` is `#![cfg(windows)]`,
  the crate is empty on non-Windows targets and must be target-gated in `async-prompt`'s manifest.
- What it adds beyond a job object:
  the crate is a general Windows native process platform library rather than a narrow job-object wrapper.
  Its public API includes process launching with bounded process and commit limits,
  handle-list inheritance,
  mitigation policies,
  memory and active process accounting,
  private storage budget checks,
  and stop waits.
  It also exports unrelated platform functions:
  memory-mapped files,
  a row worker pool,
  Authenticode signature and catalog verification,
  device inventory,
  Vulkan and OpenCL inventory and kernels,
  ARM64 ISA observations,
  power policy and awake guards,
  host identity and reboot-pending checks,
  memory status,
  TCP listener identity and exclusive loopback sockets,
  open-file replacement,
  native presentation dialogs,
  ETW tracing,
  quantized convolution and quantization kernels behind features,
  and a `push_recovery` module and binary.
  The published package sources total 34,821 lines of Rust by `wc -l`,
  with 32,067 under `src/` and 2,754 under `tests/`;
  its `src/native.rs` alone is 2,355 lines and `src/lib.rs` is 3,187 lines.
  Most of that surface has nothing to do with the job object.
- Runtime and extra processes:
  default features add no async runtime;
  the crate uses synchronous std calls and OS threads.
  The `containment` feature adds `mxc-sdk` and `flatbuffers` and requires
  native Windows PSEC v1.1 AppContainer support;
  its lock closure brings `tokio` and network/TLS crates into the dependency graph for the sandbox feature.
  Using this crate to put the worker itself in the job requires an extra
  supervisor or re-exec process in front of the worker,
  because there is no current-process assignment path.
  The PowerShell hook does not load a Rust library,
  so that extra stage must be a Rust process started by the hook.
  That is a process the accepted design does not have and is stated here as a design change for the owner under H5.

## Provenance

- crates.io package record:
  created 2026-10-25T07:09:53.722772Z,
  latest version `0.1.12` published 2026-12-04T04:14:02.221195Z,
  all versions unyanked in the versions response,
  checksum `adc638749ee0695dda3bc6e1d69954d19b4fe8997211ea86fa1844c1b481c621`,
  `trustpub_only = true`,
  `trustpub_data` names provider `github`,
  repository `symbiogenesis/SnapdragonBonsaiRunner`,
  run id `47264935989`,
  and sha `f91bd40cc40b5c186b9d84df4fefc3b32377301a`.
- Publisher and ownership:
  crates.io owners list one user,
  `symbiogenesis` (`Edward Miller`,
  GitHub login `symbiogenesis`);
  the `NOTICE` names copyright 2026 Edward Miller and contributors.
- Repository metadata:
  public,
  not archived,
  created 2026-10-23T04:34:27Z,
  default branch `main`,
  pushed 2026-12-16T03:25:32Z,
  licence detected `Apache-2.0`.
- Release workflow:
  `.github/workflows/publish-crates.yml` is manually dispatched on `refs/heads/main` on `windows-11-arm` with
  `nightly-2026-12-12-aarch64-pc-windows-msvc`.
  It uses `rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9`
  (v1.0.6,
  pinned in `actions.lock`) for crates.io Trusted Publishing,
  checks the package is `publish`-enabled,
  runs `cargo publish --dry-run --locked -p $env:PACKAGE_NAME`,
  then `cargo publish --locked -p $env:PACKAGE_NAME`.
  The recorded trusted-publishing data matches the source commit.
- Artifact mapping:
  the downloaded `.crate` checksum matches crates.io;
  `.cargo_vcs_info.json` maps it to commit `f91bd40` and path `src/windows-process`;
  the source hashes match that commit;
  no build script or prebuilt binary is involved.
  The transaction path is therefore mapped from source commit to published package.

## Tests and CI

- Ownership integration tests:
  `tests/ownership.rs:1-2` is gated by `#![cfg(all(windows, feature = "test-probe"))]` and uses the
  `bonsai-process-test-probe` binary compiled from `tests/support/probe.rs`.
  The probe has modes for owner processes,
  trees,
  sleep,
  report,
  limits and sandbox cases.
  Test `stop_and_drop_kill_descendants_and_observe_memory` at `tests/ownership.rs:735-807` starts a probe tree,
  checks two active job members,
  checks explicit `stop` and drop both end the descendant,
  and checks memory and peak job memory reporting.
  Test `active_process_limit_blocks_descendants` checks a one-process limit denies child creation.
  Test `committed_memory_limit_denies_allocations` checks job commit limits.
  Test `abrupt_owner_death_kills_entire_tree` at
  `tests/ownership.rs:1139-1157` kills the owner probe process and waits for its listener descendant to disappear,
  exercising kill-on-close when the process holding the job handle dies.
  Tests also cover priority limits,
  mitigation policies,
  argument and environment handling,
  tool cleanup,
  output file sharing,
  and sandbox grants and authority.
  The sandbox tests are marked `#[ignore]` with notes requiring native PSEC v1.1.
- Unit tests:
  `src/lib.rs` and `src/native.rs` contain unit tests for argument quoting,
  path and environment policy,
  failure cleanup markers,
  parent identity retention,
  anonymous pipe ownership,
  and socket options;
  feature-gated native modules have further tests for CPU,
  power,
  row pool,
  devices,
  presentation,
  replacement and containment logic.
- Gaps in the ownership tests:
  no test puts the calling process itself in a job because there is no such API;
  no test runs under PowerShell 7,
  `.NET Process`,
  a shell-held pipe or a host process kill;
  the abrupt owner death test kills a probe owner,
  not a PowerShell host;
  no fuzzing,
  mutation harness or coverage configuration file was found in the repository tree.
- CI workflows:
  every Windows workflow runner observed uses `windows-11-arm` and the
  `nightly-2026-12-12-aarch64-pc-windows-msvc` toolchain;
  no workflow runs `bonsai-windows-process` on `x86_64-pc-windows-msvc`.
  `.github/workflows/source-checks.yml:199-207` cross-checks `x86_64-pc-windows-msvc` only for `bonsai-audio`,
  `bonsai-cpu-policy`,
  `bonsai-markdown`,
  `bonsai-windows-credentials` and `bonsai-artifacts` lib,
  not for `bonsai-windows-process`.
- Ownership test execution:
  `.github/workflows/sandbox-qualification.yml` is a manual `workflow_dispatch` workflow.
  Its prepare job runs on `windows-11-arm`,
  and `tools/bonsai/src/sandbox_qualification/windows.rs:236-247` compiles the
  `ownership` test with features `test-probe` (or `test-probe,containment,vulkan` for the Vulkan workload),
  then packages `sandbox-ownership.exe` and `bonsai-process-test-probe.exe`.
  The qualify job runs only the selected ignored `native_sandbox_*` cases with `--exact --ignored`,
  not the non-ignored job and tree tests.
  This run found no workflow that runs the non-ignored ownership cases or builds the package for Windows x86-64.
- Release workflow:
  `publish-crates.yml` runs only `cargo publish --dry-run --locked` and `cargo publish --locked` on `windows-11-arm`;
  it is not an x86-64 test.
- Required platform:
  the crate declares `#![cfg(windows)]` and `Windows 10+` in its crate docs,
  its job path has no `target_arch` gate,
  and non-ARM64 modules return `Unsupported` for ARM-only features.
  However the repository README describes the application as a Windows ARM64 application,
  the release and publish workflows build and publish from `aarch64-pc-windows-msvc`,
  and upstream CI does not compile or test this package for Windows x86-64.
  x86-64 support is therefore unverified until the Windows guest validation task,
  not proven unsupported by a source compile error.

## Maintenance audit

- Tracker sample as of access date:
  the repository issues API returned one open issue,
  number 16,
  `How fast is the decode throughput on the x Elite machine?`,
  created 2026-11-28 by external user `GitZhaoo`,
  updated 2026-12-05,
  with one maintainer comment from `symbiogenesis` saying "try it and see.
  I think it is pretty decent.
  But,
  I haven't done a lot of comparative benchmarks."
  The only closed issue,
  number 1,
  was created and closed by `symbiogenesis` on 2026-10-26 with one self-comment about a benchmark change.
  No labels,
  assignments,
  milestones or linked pull requests appear.
  The repository has no pull requests:
  GitHub search with `type:pr` returned `total_count` 0,
  and the pulls list endpoint returned HTTP 404.
- Maintainer-authored work and concentration:
  the contributors endpoint lists only `symbiogenesis` with 6106 contributions;
  the most recent 30 commits sampled are all authored by `symbiogenesis`;
  crates.io has one owner,
  `symbiogenesis`.
  There is no second maintainer,
  reviewer or external contributor in the evidence read.
- Releases and publish cadence:
  crates.io lists releases from `0.1.0` on 2026-10-25 through `0.1.12` on 2026-12-04,
  all Apache-2.0 and unyanked.
  GitHub releases returned prerelease Runner releases `v0.3.x`,
  latest `v0.3.50` published 2026-12-16 targeting `61ddeceb97a1946286ee31a1c5a9f4278ccf1a9b`;
  no crate-specific release name or tag was observed.
  Default-branch commits continue through 2026-12-16,
  and the published `0.1.12` source was prepared at commit `f91bd40` on 2026-12-04,
  so later maintenance merges have not reached a newer crate publish.
- Changelog and support records:
  the crate package has no README or changelog;
  repository docs include `PLAN.md`,
  `docs/completion-log.md`,
  `docs/sandboxing.md`,
  `docs/validation.md` and `docs/licensing.md`.
  No security disclosure or abandonment issue was found.
- Classification:
  a young,
  rapidly changing project with a responsive single maintainer,
  pervasive single-person concentration and a sparse tracker that carries little maintenance signal.
  Active commits and repeated publishes are evidence of activity,
  not evidence of external review or long-lived maintenance.
  The sparse tracker is not a screening hard-gate failure;
  single-maintainer concentration,
  age and unreleased changes are concerns
  for later scoring.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist for the later Windows guest validation task,
  with the supervisor or re-exec process design change and the output route recorded as open preferences for the owner.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is a Rust Cargo library crate whose Windows native module creates a
  Windows job object with kill-on-close and enrolls a suspended child process.
- Licence and repository policy:
  pass at H4.
  Apache-2.0 is compatible with `LGPL-3.0-or-later`,
  the licence text and notice are in the package,
  and the published artifact maps to the inspected commit by checksum and `.cargo_vcs_info.json`.
  Adding its dependencies to `rust-catalog.toml` is adoption work,
  not a licence or provenance failure.
- Source and security inspectability:
  pass at source level.
  The package is public Rust source with no build script and no prebuilt binary;
  `unsafe` is confined to the audited `native` module with documented safety
  comments and workspace lints denying unsafe code and unsafe blocks elsewhere.
  No security defect was found in the read source;
  the transitive dependency closure and optional sandbox code were not independently audited line by line.
- Required platform and reproducible validation path:
  pass at source level with an open platform validation item.
  The crate is Windows-only and its job path is generic Win32;
  non-ARM64 fallbacks exist for ARM-specific modules.
  Upstream CI and publish run only on Windows ARM64,
  so Windows x86-64 build
  and runtime validation must run in the later guest task.
- Constraints H1 and H2:
  the job created for each `OwnedProcess` launch is unnamed and noninheritable,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  enrolls the suspended root at creation with `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  repairs missing enrollment with `AssignProcessToJobObject` before resume,
  and sets no breakaway.
  Tests cover stop,
  drop and abrupt owner death ending descendants,
  plus memory and process limits.
  The crate contains only children it starts and never the caller itself;
  every launch is a separate job.
  Used directly by the worker with no supervisor,
  the worker is outside its job and children get separate jobs.
  H2 for the worker and all its descendants therefore requires the extra supervisor or re-exec process stated under H5.
  The host exit or kill path still depends on the supervisor watching the shell pipe and stopping or dropping the job,
  as with the other program-made candidates.
- Constraint H3:
  the crate stores no shell process number,
  changes no shell job control and keeps no process between prompts.
  The job and its handle live in the owning process for one launch.
- Constraint H5:
  the extra supervisor or re-exec process is a design change for the owner,
  not part of the accepted one-worker design;
  the default non-containment launch redirects standard output and standard error to new files,
  and piped standard streams require the optional `containment` feature and its single-process policy.
  Either file forwarding or a changed output route must be decided before adoption if this candidate is chosen.
- Open validation items:
  build and test on Windows x86-64 in a disposable guest;
  verify default-feature compilation and the ownership test suite there;
  replay the prompt cycle and pipe close with a supervisor or re-exec stage;
  kill the PowerShell host and the supervisor abruptly;
  confirm worker,
  `git` children and grandchildren end;
  confirm whether `git` or tool descendants work under the chosen output route;
  check the job handle ownership and stop behavior under a real shell.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Open questions and limits

- No candidate code was executed by this run:
  no build,
  test,
  binary,
  script,
  Cargo command or Windows guest run of `bonsai-windows-process`.
  The external execution gate is not passed;
  the later finalist validation task must write its own execution manifest
  before running candidate code.
- No Windows guest was started by this run.
  Claims about Win32 job behaviour rest on the crate source and the Microsoft documentation cited in the vet report,
  not on a fresh runtime test here.
- The source was read from the commit and matched against the published `.crate`;
  the transitive closure was read from the published `Cargo.lock`,
  not freshly resolved or built.
- The repository default-branch head at access time differs from published `0.1.12` in several source files;
  the evidence here is pinned to the published `0.1.12` commit `f91bd40`.
- The maintenance and repository API reads reflect 2026-12-20;
  GitHub pulls list returned 404 and issue search reported no pull requests.
- The 157-package lock closure is from the published lockfile and includes optional feature and non-Windows packages;
  it is not a claim that all are built on Windows.
- No second-vendor or second-agent reviewer checked this record.
  It is unapproved and non-final.
