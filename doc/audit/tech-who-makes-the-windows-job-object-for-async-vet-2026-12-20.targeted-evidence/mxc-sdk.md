# Targeted source evidence: mxc-sdk 1.3.0

Unapproved and non-final.
Written by the Pi targeted-evidence run `target-evidence-job-object-mxc-sdk-1` on 2026-12-20.
No second reviewer checked this record.
Only the project declares work complete (rule `SGO`).

This file records evidence about one candidate for the vet report
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
The design it serves is
[`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md).
It records no score,
no ranking and no recommendation,
and it does not edit the vet report.

## Report metadata

- Candidate:
  `mxc-sdk` `1.3.0`,
  library crate `mxc_sdk`,
  source repository [`microsoft/mxc`](https://github.com/microsoft/mxc),
  the `mxc-sdk process container` row of the vet report.
- Published artifact:
  crates.io [`mxc-sdk` `1.3.0`](https://crates.io/crates/mxc-sdk/1.3.0),
  published 2026-12-19T00:54:47.12446Z,
  checksum `1b9508c18a318faae087d16f71a58136308078dd9ea6a381236958b72fd5fba4`.
- Source revision:
  commit `6ed7dd96129b1acce9abcf612a353e5ef93cf20c`,
  dated 2026-12-18T14:21:59-08:00,
  subject `Allow official Rust tests to download missing dependencies (#2035)`,
  tagged `v1.3.0`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Access date:
  2026-12-20,
  read-only commands in the checkout or the run scratch folder,
  on the Linux x86_64 host,
  no container or VM used.
- Run outcome recorded in this file:
  **exits on hard constraints H2 and H4**;
  it is not hard-gate confirmed and does not become a finalist.
- What was done and checked:
  a shallow clone was made with `gh repo clone microsoft/mxc <scratch>/mxc -- --depth 1`;
  the published `.crate` archive was downloaded read-only,
  its SHA-256 checked,
  and its files compared with the clone;
  the manifest,
  workspace manifest,
  lockfile,
  licence,
  build scripts,
  job-object source,
  process-container runner,
  guest-binary job helper,
  sandbox/telemetry documentation,
  tests and CI workflows were read;
  GitHub and crates.io API queries returned repository metadata,
  releases,
  issues,
  pull requests,
  reviews,
  timelines,
  commits,
  contributors,
  labels and security advisories;
  the dependency closure was computed from the committed `src/Cargo.lock` by a local read-only script;
  no candidate code was built,
  tested or run,
  and no Windows host or guest was started.
- What is open:
  Windows runtime validation of the job object and PSEC backend,
  which this evidence pass does not do;
  whether Windows Server 2025 exposes PSEC on the prototype's guest;
  transitive licence texts of the 307 dependency names in the lockfile closure;
  scoring and recommendation,
  which this record does not perform;
  and a second-vendor or second-agent review of this record.
- Evidence basis:
  every behaviour claim rests on the cited upstream source,
  the candidate's checked-in documentation and tests,
  a crates.io or GitHub API response,
  or a read-only local file comparison.
  No behaviour claim rests on a stand-in or on an execution of candidate code.

## Candidate access, provenance and evidence fields

The clone and downloaded `.crate` archive lived in the run's scratch folder;
no scratch path is evidence.
Every upstream path cited in this file is relative to the repository root
at commit `6ed7dd96129b1acce9abcf612a353e5ef93cf20c`.

- Clone:
  `gh repo clone microsoft/mxc <scratch>/mxc -- --depth 1` from the checkout,
  exit status 0,
  HEAD `6ed7dd96129b1acce9abcf612a353e5ef93cf20c`.
- Tag:
  `git ls-remote --tags origin` returned `v1.3.0` at the same commit.
- Release:
  GitHub release `v1.3.0` was created 2026-12-19T02:51:40Z and published 2026-12-19T03:02:38Z.
- Package mapping:
  the downloaded `mxc-sdk-1.3.0.crate` SHA-256 is `1b9508c18a318faae087d16f71a58136308078dd9ea6a381236958b72fd5fba4`,
  identical to the crates.io checksum.
  The archive's `.cargo_vcs_info.json` names `sha1` `6ed7dd96129b1acce9abcf612a353e5ef93cf20c` and path `src/mxc-sdk`.
  `diff -rq` between the clone's `src/mxc-sdk` and the unpacked archive reported
  only the archive's Cargo-normalized `Cargo.toml`,
  plus archive-only `Cargo.lock`,
  `Cargo.toml.orig` and `.cargo_vcs_info.json`;
  the source trees are identical.
- Repository metadata at access time:
  created 2026-02-06T20:13:08Z,
  not archived,
  default branch `main`,
  pushed 2026-12-19T07:29:00Z,
  GitHub licence detection `MIT`,
  `open_issues_count` 258
  (GitHub's combined issue and pull-request count),
  3276 stars,
  205 forks,
  no discussions.
- Access method:
  `gh api` for GitHub repository,
  releases,
  issues,
  pull requests,
  reviews,
  timelines,
  commits,
  contributors,
  labels and security advisories;
  `curl` with a `monochromatic-vet` user agent for crates.io metadata and the `.crate` archive;
  local file reads and `sha256sum`.
  The JSON evidence reads are repeatable from those endpoints;
  elapsed times were not measured.

## Licence and dependency surface

- Licence:
  the repository `LICENSE.md:1-21` is the MIT licence with `Copyright (c) Microsoft Corporation`.
  The workspace manifest declares `version = "1.3.0"` and `license = "MIT"`
  (`src/Cargo.toml:40-43`),
  and crates.io metadata for all five published versions records `MIT`.
  MIT is compatible with the repository's `LGPL-3.0-or-later` licence.
  The published crate has no `LICENSE.md` at its root;
  the licence is declared in the normalized manifest only.
- Library and binary targets:
  `src/mxc-sdk/Cargo.toml:1-14` declares package `mxc-sdk`,
  `license.workspace = true`,
  library target `mxc_sdk` at `src/lib.rs`;
  lines 30-41 declare three binaries,
  `wxc-windows-sandbox-daemon`,
  `wxc-windows-sandbox-guest` and `wxc-wslc-daemon`
  (the last requires the `wslc` feature).
  The library is published as a normal crates.io library crate;
  a Rust program can depend on it.
- Direct runtime dependencies:
  `src/mxc-sdk/Cargo.toml:60-85` lists required dependencies including `anyhow`,
  `base64`,
  `chrono`,
  `cidr`,
  `flatbuffers`,
  `getrandom`,
  `libc`,
  `nix`,
  `native-tls = "0.2"`,
  `same-file`,
  `serde`,
  `serde_json`,
  `serde_path_to_error`,
  `sha2`,
  `tempfile`,
  `thiserror`,
  `tokio` (workspace `features = ["full"]` at `src/Cargo.toml:66`),
  `unicode-general-category`,
  `url`,
  `ureq = { version = "3", ... features = ["native-tls"] }`,
  `uuid` and `widestring`.
  Windows targets add `tracelogging`,
  `windows = "0.62"` with 27 Win32 features including `Win32_System_JobObjects`,
  `windows-core` and `winreg` (`src/mxc-sdk/Cargo.toml:116-131`;
  workspace versions at `src/Cargo.toml:75-105`).
- Optional and feature-gated dependencies:
  `wslc` adds `link-wslcsdk`,
  `libloading` and `tar`;
  `link-wslcsdk` adds `zip`;
  `isolation_session` adds `windows-collections` and `windows-future`;
  `microvm` adds `aci_edge_sandboxes = "=0.1.2"` and `libloading`;
  `hyperlight` adds `hyperlight-unikraft = "=0.21.0"`,
  `ureq`,
  `flate2` and `tar`;
  `schema-gen` adds `schemars`
  (`src/mxc-sdk/Cargo.toml:43-58,68,72,80,93,108-114`).
  Default features are empty (`src/mxc-sdk/Cargo.toml:43-44`).
- Lockfile closure:
  `src/Cargo.lock` at the commit has 357 package entries.
  A local script walked the lock's `dependencies` edges from `mxc-sdk`:
  322 package entries and 307 unique crate names are reachable across the lockfile's all-feature,
  all-target and dev graph,
  including `windows` `0.62.2`,
  `windows-core` `0.62.2`,
  `windows-sys` `0.59.0` and `0.61.2`,
  `tokio` `1.52.3`,
  `tokio` with `features = ["full"]` in the manifest,
  and `native-tls`/`ureq`.
  This is a lock-graph count,
  not a minimal-build count;
  no cargo resolution or build ran.
- Repository policy fit:
  `mxc-sdk` is absent from `rust-catalog.toml`;
  the catalog holds `windows = ">=0.101.0"` at line 163,
  while this crate requires `windows` `0.62.2`.
  `package/async-prompt/cli/Cargo.lock` currently holds `windows-sys` `0.61.2`
  and `0.101.0` but no `windows` `0.62.2` and no `tokio` entry.
  Adding this crate would need catalog changes and a large lockfile change.
- Build scripts and build-time behavior:
  `src/mxc-sdk/build.rs:21-44` runs binding-version checks,
  telemetry metadata generation,
  NVX signature verification,
  the optional WSLC SDK acquisition,
  WSLC gateway-image staging,
  consent-resource generation,
  and Windows version-resource embedding.
  The WSLC SDK download only runs with feature `link-wslcsdk`
  (`src/mxc-sdk/build/build_wslc_common.rs:42-99,143-180`);
  it downloads `Microsoft.WSL.Containers.3.0.5.nupkg` from the MxcDependencies
  Azure Artifacts feed and falls back to the vendored copy in the crate.
  The WSLC gateway image staging only runs with feature `wslc`
  (`src/mxc-sdk/build/build_wslc_gateway_image.rs:18-50`).
  The NVX signature build gate only runs with feature `microvm`
  (`src/mxc-sdk/build/verify_nvx_runtime_signatures.rs:11-38`).
  The Windows version-resource helper looks up `rc.exe` via `cc` on a Windows
  host (`src/mxc-sdk/build/build_mxc_build_common.rs:100-140`);
  no lifecycle script or default-feature download was found.
- Prebuilt artifacts shipped in the published crate:
  - `resources/telemetry-component/x64/mxc_telemetry.dll`
    (113,984 bytes,
    SHA-256 `4c47d2333c04bfb765f28f7636b2928ad2239077a518f1f60c6e3c12d50654f0`)
    and `resources/telemetry-component/arm64/mxc_telemetry.dll`
    (113,512 bytes,
    SHA-256 `6377f564a9e063676bfbd05a9bd6f831c6a8ab8b7dd2805885426b635b0a626a`).
    `docs/development/architecture/telemetry.md:869-880,897-899,944-945`
    says the DLLs are built and signed in a private repository,
    committed so source builds are routed,
    and their source and pipeline are not public.
    `src/mxc-sdk/build/build_mxc_telemetry.rs:33-64` selects the bundled DLL
    for Windows release builds when `MXC_TELEMETRY_COMPONENT_PATH` is unset;
    `src/mxc-sdk/build/build_mxc_telemetry_component.rs:16-17,126-176`
    verifies the Authenticode signer `Microsoft Corporation`,
    loads the DLL with `LoadLibraryW`,
    and calls its `mxc_telemetry_metadata_v1` export.
    Setting `MXC_TELEMETRY_COMPONENT_PATH` to empty forces an unrouted release build (`docs/telemetry.md:34`).
  - `assets/mxc-wslc-gateway-x86_64.tar` (788,480 bytes) and `assets/mxc-wslc-gateway-aarch64.tar` (706,560 bytes).
    `docs/development/build-and-test/wslc-gateway-image.md:20-36,68-85`
    maps them to repository source `src/tools/wslc_gateway/` and a committed regeneration script,
    with image digest/layer checks and a CI rebuild check.
  - `build/wslc_common/Microsoft.WSL.Containers.3.0.5.nupkg` (4,650,274 bytes),
    a vendored closed Microsoft WSL SDK package used only when feature
    `wslc` is enabled (`src/mxc-sdk/build/wslc_common/README.md:7-40`).
  The telemetry DLL and the optional WSLC SDK package have no public source-to-artifact mapping;
  the gateway tars do map to repository source.

## Job-object source evidence

All behaviour in this section rests on upstream source at
`microsoft/mxc` commit `6ed7dd96129b1acce9abcf612a353e5ef93cf20c`;
no invocation of the crate ran.

### Creating the job object and setting kill-on-close

The Windows-only module `job_object` is declared under
`#[cfg(target_os = "windows")]` (`src/mxc-sdk/src/backends/process_container/common/mod.rs:11-20`).
Its documentation says it is an RAII wrapper used to apply UI restrictions to a
child and descendants and that jobs are configured with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
(`src/mxc-sdk/src/backends/process_container/common/job_object.rs:4-11`).

`UiJobObject::new` creates an unnamed job with `CreateJobObjectW(None, null)`,
sets `JOBOBJECT_EXTENDED_LIMIT_INFORMATION.BasicLimitInformation.LimitFlags` to `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
and closes the handle if `SetInformationJobObject` fails:

```rust
// microsoft/mxc@6ed7dd96129b:src/mxc-sdk/src/backends/process_container/common/job_object.rs:235-258
pub fn new() -> Result<Self, WxcError> {
    let handle = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
        .map_err(|e| WxcError::Process(format!("CreateJobObjectW: {e}")))?;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if let Err(error) = unsafe {
        SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const c_void,
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return Err(WxcError::Process(format!(
            "SetInformationJobObject(KILL_ON_JOB_CLOSE): {error}"
        )));
    }
    Ok(Self { handle })
}
```

`assign_process` passes a caller-supplied process handle to `AssignProcessToJobObject`;
`terminate` calls `TerminateJobObject`;
`wait_for_empty` polls `QueryInformationJobObject` until the active process
count is zero or a 5-second timeout expires;
`Drop` closes the handle
(`job_object.rs:289-310,312-359,408-418`).
`UiJobObject` has no accessor for its handle and no current-process helper.

### Assignment by the ProcessContainer runner

The ProcessContainer runner launches a child with `CREATE_SUSPENDED`
(`base_container_runner.rs:937-945`),
creates a `UiJobObject`,
and assigns the newly created child's `pi.hProcess` before resuming it:

```rust
// microsoft/mxc@6ed7dd96129b:src/mxc-sdk/src/backends/process_container/common/base_container_runner.rs:1159-1168
// The child was created suspended (CREATE_SUSPENDED) and is resumed only
// after this assignment, so no descendant it spawns can escape the job.
let job = match UiJobObject::new().and_then(|job| {
    job.assign_process(pi.hProcess)?;
    Ok(job)
}) {
```

If job creation or assignment fails,
the runner terminates the root with `TerminateProcess`,
waits,
closes handles and rejects the launch,
failing closed (`base_container_runner.rs:1171-1208`).
It resumes the child only after assignment
(`base_container_runner.rs:1211-1215`).
The job is stored in `BaseChild.job`
(`base_container_runner.rs:1259-1268`);
`kill()` calls `TerminateJobObject` and polls for drain
(`base_container_runner.rs:1696-1715`);
`wait()` and `Drop` call `terminate_and_reap`
(`base_container_runner.rs:2038-2053,2057-2067`).
The documentation records the same contract:
`TerminateJobObject` runs on timeout,
kill,
wait and drop,
the root is created suspended and resumed only after assignment,
and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` ends processes when the owning process
stops (`docs/backends/process-container/process-termination.md:29-46,56-62`).

That documentation also states the limit that matters for the worker:

```text
// microsoft/mxc@6ed7dd96129b:docs/backends/process-container/process-termination.md:56-62
## No separate custodian

MXC does not give the caller a second process, a job handle, or an API that bounds settlement or counts descendants. The job stays inside the runner.

The job is created with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Stopping the MXC host process closes that handle even while the runner is blocked in the root wait, and the kernel then ends processes still in the job. That is not a confirmation that those processes have exited.

On the normal path, the job handle is released when the run handle is dropped or freed. `wait` returning does not by itself close the job.
```

### Second job helper in the Windows Sandbox guest binary

A separate helper exists at `src/mxc-sdk/src/bin/windows_sandbox_guest/job.rs:19-89`.
`Job::new` calls `CreateJobObjectW(None, None)` and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
(`job.rs:30-57`);
`Job::assign(pid)` opens the process with `OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, false, pid)` and calls
`AssignProcessToJobObject` (`job.rs:59-71`);
`Job::terminate` calls `TerminateJobObject` (`job.rs:73-79`);
`Drop` closes the handle (`job.rs:82-88`).
The Windows Sandbox guest executor creates this job after spawning `cmd.exe`,
assigns the child PID on a best-effort basis,
and logs and continues if creation or assignment fails
(`src/mxc-sdk/src/bin/windows_sandbox_guest/executor.rs:213-230`).
That is the guest agent for the Windows Sandbox backend,
not the ProcessContainer backend,
and the child is already running before assignment.

### Caller containment or only children it starts

Through the supported public API,
`mxc-sdk` can contain only children it starts.
`mxc_sdk::v1::run`,
`spawn` and `spawn_with_extended_options`
take a `ContainerRequest` with a command line and return an execution result or an `MxcProcess` handle
(`src/mxc-sdk/src/lib.rs:330-375`).
Dispatch for `ContainmentBackend::ProcessContainer` constructs `BaseContainerRunner` and calls its `spawn`
(`src/mxc-sdk/src/core/mxc_engine/dispatch.rs:84,343-354`),
which launches a new child and assigns `pi.hProcess` as cited in section `Assignment by the ProcessContainer runner`.
No public API takes a process handle or assigns the current process.
There are two `AssignProcessToJobObject` call sites in `src/mxc-sdk/src`:
`job_object.rs:294` called by the runner with the child handle,
and `windows_sandbox_guest/job.rs:65` called by the guest with a spawned PID.
`GetCurrentProcess` in `base_container_runner.rs:811,813` is used to duplicate stdio handles with `DuplicateHandle`,
not for job assignment.

The lower-level `UiJobObject` type is technically public under a `#[doc(hidden)]` re-export:
`src/mxc-sdk/src/lib.rs:141-145` calls backend exports
"doc-hidden compatibility exports for workspace consumers rather than supported SDK entry points",
and `src/mxc-sdk/src/lib.rs:168-170` re-exports `process_container_common` on Windows.
`process_container_common::job_object::UiJobObject::assign_process`
(`job_object.rs:289-296`) accepts any `windows::Win32::Foundation::HANDLE`,
so a consumer that supplies its own process handle in the matching
`windows` `0.62.2` type could technically hand that handle to this hidden function.
The crate does not re-export `windows`,
does not provide a helper that opens or returns the current process handle,
does not return the job handle,
and marks this path outside the supported SDK entry points.
No supported path enrolls the caller or gives the caller one job containing itself and every process it starts.

### ProcessContainer lifecycle, what an integration adds, and H1 to H5

- ProcessContainer path:
  `BaseContainerRunner` creates the child directly through `CreateProcessW`
  with a Process Security Environment (`PROCESS_THREAD_ATTRIBUTE_SECURITY_ENVIRONMENT`)
  created through `processmodel.dll` (`src/mxc-sdk/src/backends/process_container/common/secenv.rs:1-40,70-120`;
  `base_container_runner.rs:952-1045`).
  In-process dispatch and `mxc-sdk` README:45-54 say the Rust SDK and its
  engine run in process and launch no MXC executor binary.
  `docs/backends/process-container/process-termination.md:56-58` says there is no separate custodian.
  This path therefore adds no supervisor process around the child.
- What it adds beyond the job object:
  a full sandbox and policy stack.
  ProcessContainer is documented as available on Windows 11 24H2 and later
  (`docs/backends/process-container/networking.md:13-18`;
  `docs/backends/process-container/os-version-support.md:3-16`;
  `README.md:53-57` lists Windows 11 x64 and ARM64 as the minimum host OS),
  requires native PSEC from `processmodel.dll`,
  and rejects a request when PSEC is unavailable or cannot enforce it
  (`docs/backends/process-container/networking.md:281-290`;
  `src/mxc-sdk/README.md:13-18`).
  The backend applies filesystem,
  network egress/ingress/proxy and UI restrictions
  (`src/mxc-sdk/src/configs/process_container.rs:42-138`;
  `README.md:17-22`).
  The crate README warns that applications will hit access issues in the
  sandbox until containment rules are tuned (`README.md:104-107`).
  Running the worker's `git` and tool children through this API means running them under PSEC/AppContainer policy,
  not under a bare job object.
- Async runtime and daemons:
  `tokio` with workspace features `full` is an unconditional dependency
  (`src/Cargo.toml:66`;
  `src/mxc-sdk/Cargo.toml:79`).
  The Windows Sandbox one-shot lifecycle builds a current-thread Tokio runtime
  and calls `block_on`
  (`src/mxc-sdk/src/backends/windows_sandbox/lifecycle/one_shot.rs:108-119`),
  and its state-aware cleanup does the same
  (`state_aware.rs:68-73`).
  The ProcessContainer path itself does not construct a Tokio runtime in the source read,
  but the dependency and the Windows Sandbox lifecycle code remain in the library.
  The package also declares three binaries:
  a Windows Sandbox daemon and guest agent and a WSLC daemon
  (`src/mxc-sdk/Cargo.toml:30-41`);
  those are not launched by the ProcessContainer path
  (`dispatch.rs:343-354` uses `BaseContainerRunner` directly),
  but they are part of the crate's build and maintenance surface.
- Required telemetry:
  `README.md:138-157` and `docs/telemetry.md:5-38` say eligible Windows
  release builds send Required diagnostic data to Microsoft for supported contracts,
  with four events,
  no user consent or per-request opt-in,
  and no administrative-policy block.
  The event payload fields are `backend`,
  `sandbox_kind`,
  `exit_code`,
  `outcome`,
  `duration_ms`,
  `failure_reason`,
  `phase` and `correlation_vector`
  (`src/mxc-sdk/src/core/mxc_common/telemetry/events.rs:116-135`);
  no command line or file path field appears there.
  The source emits events to the local ETW subsystem
  (`src/mxc-sdk/src/core/mxc_common/telemetry/mod.rs:4-12`);
  the bundled signed DLL supplies the private routing metadata,
  as cited in section `Licence and dependency surface`.
  Setting `MXC_TELEMETRY_COMPONENT_PATH` to empty disables routing for a release build (`docs/telemetry.md:34`).
  This is extra runtime behavior not present in the accepted design and needs an owner statement under H5.
- H1,
  worker and every descendant end at prompt end and host exit or kill:
  the kill-on-close job assigned to a ProcessContainer child ends that child
  tree when the owning process exits or the job handle closes,
  and the runner kills the tree on wait timeout,
  explicit kill and drop.
  It does not enroll the worker itself in a job.
  Ending the worker when the PowerShell host exits or is killed still depends on the worker's own pipe watcher,
  which this crate does not provide.
  Source supports the child-tree half only.
- H2,
  worker and every process are one job object ending its processes when closed:
  fails through the supported API.
  Each `v1::spawn` or `v1::run` call runs a separate `BaseContainerRunner`
  that owns one `UiJobObject` for the child it launches
  (`base_container_runner.rs:1159-1168,1259-1268`);
  the worker is never assigned,
  the job handle is not exposed,
  and children started outside `mxc-sdk` are outside every job.
  The doc explicitly says the job stays inside the runner and no job handle is given to the caller
  (`docs/backends/process-container/process-termination.md:56-62`).
- H3,
  no stored process number,
  no shell job-control change,
  no process kept between prompts:
  source passes at the crate level:
  the job is internal,
  no shell process number is required,
  and the job handle closes with the run handle or owning process.
- H4,
  inspectable source,
  compatible licence,
  and prebuilt artifacts mapped to source:
  licence and published source map pass;
  prebuilt artifact provenance fails for the signed telemetry DLL,
  whose source and pipeline are private
  (`docs/development/architecture/telemetry.md:869-880,897-899,944-945`),
  and for the vendored closed `Microsoft.WSL.Containers` package included in the crate.
- H5,
  accepted prompt cycle and no unstated extra process or shell change:
  ProcessContainer adds no supervisor process,
  but adds a mandatory PSEC sandbox for every spawned child,
  a Tokio dependency and optional Sandbox/WSLC daemons,
  and required Windows telemetry without consent in release builds.
  These are design changes the accepted design does not have and are not stated for the owner there;
  the worker itself still needs its own pipe watcher.

## Tests and CI

- Inline job-object unit tests:
  `job_object.rs:420-686` contains Windows tests `create_set_limits_drop`,
  `dropping_job_terminates_assigned_process`,
  `terminate_and_wait_observes_job_accounting_reach_zero`,
  `terminate_best_effort_reports_clean_drain`,
  `wait_for_empty_within_zero_timeout_reports_active_processes`,
  and UI-limit encoder tests.
  The drop test spawns `cmd.exe /C ping -n 999 127.0.0.1 >nul`,
  assigns it,
  drops the job,
  and asserts the child exits within a deadline
  (`job_object.rs:442-461`).
  `windows_sandbox_guest/job.rs:91-133` has two tests for the guest helper,
  including `job_terminates_assigned_process_tree` and `assign_dead_pid_errors_not_panics`.
- Windows CI wiring:
  `.github/workflows/Test.Windows.Job.yml:11-27,88-91` defines a
  `windows-2025` x64 runner and a `windows-11-arm` arm64 runner and runs
  `cargo test --locked --release --target <target> --no-default-features --features ...`.
  The x64 matrix enables `hyperlight isolation_session microvm wslc`;
  the arm64 matrix enables `isolation_session wslc`.
  The standard PULL_REQUEST build fans into this workflow through `.github/workflows/Build.yml:35-74`.
- ProcessContainer integration tests:
  `src/mxc-sdk/tests/streaming_processcontainer.rs` is Windows-only and its PSEC-requiring tests are marked
  `#[ignore = "requires a PSEC-capable Windows host"]`
  (lines 8,105,158,258,351,394,647;
  the proxy test at line 678 requires proxy fixture variables).
  `src/mxc-sdk/tests/wxc_e2e_tests_e2e_windows.rs` marks its ProcessContainer
  cases `#[ignore]` with comments requiring an enabled native PSEC contract
  (lines 445-531).
  `docs/development/build-and-test/ci-validation-infrastructure.md:147-160`
  places ProcessContainer backend matrix runs in the scheduled/nightly validation job,
  not the PR workspace suite.
  The inline `job_object.rs` tests are not ignored and run in the workspace test job,
  but they cover job-object primitives and a simple child,
  not PSEC policy,
  grandchild containment,
  caller self-assignment or the PowerShell host kill paths.
- Fuzzing and mutation:
  `src/testing/fuzz/` has cargo-fuzz targets `base64_decode`,
  `config_parser` and `validator`
  (`src/testing/fuzz/Cargo.toml`;
  `src/testing/fuzz/README.md:1-17`).
  `.azure-pipelines/Fuzz.Build.yml` and `.azure-pipelines/templates/Fuzz.Build.Job.yml:67-80` build them with
  ASAN on nightly for Windows x64 OneFuzz;
  the job-object code has no fuzz target.
  A search of `.github`,
  `.azure-pipelines`,
  `docs/development/build-and-test` and `src/mxc-sdk` found no mutation
  harness and no coverage configuration or published coverage report.
- Source quality and size:
  `find src/mxc-sdk/src -name '*.rs'` returns 439 files and `wc -l` over them totals 248,441 lines,
  including inline tests and generated bindings;
  this is a large source surface relative to the job-object path,
  and no logical-line or test-excluded count was computed.
  `windows` bindings are generated by the `windows` crate;
  `isolation_session` bindings are checked in with a generation provenance
  file (`src/mxc-sdk/build/isolation_session_bindings/GENERATION_INFO.toml`);
  the crate has `#![forbid]`/lint status not audited here.
- CI provenance checks:
  `.github/workflows/Build.Windows.Job.yml:230-274` has a telemetry-component job on x64 and arm64 that runs
  `scripts/ci/check-telemetry-component.ps1` and release-mode consent/policy tests;
  `docs/development/build-and-test/pull-requests.md:67-75` says it checks bundled signed-DLL loading,
  empty-path builds and tampered-DLL rejection.
  Actions references are pinned to commit SHAs in the workflows read.
  The repository also carries Azure Pipelines 1ES build and release templates.

## Maintenance sample

- Repository state from `gh api repos/microsoft/mxc` on 2026-12-20:
  created 2026-02-06,
  not archived,
  pushed 2026-12-19,
  `open_issues_count` 258 (issues and pull requests combined).
  GitHub search returned 586 issues in total,
  586 issues updated since 2025-12-20
  (the repository is younger than 12 months),
  1282 pull requests in total,
  97 open issues labelled `Issue-Bug`,
  9 open issues labelled `Needs-Attention`,
  and 17 open issues labelled `Needs-Triage`.
- Releases and publishes:
  crates.io has five versions,
  all `MIT` and unyanked:
  `1.0.0` 2026-10-06,
  `1.0.1` 2026-10-17,
  `1.1.0` 2026-11-14,
  `1.2.0` 2026-12-04,
  `1.3.0` 2026-12-19.
  GitHub releases include `v0.6.1` 2026-06-02,
  `v0.7.0-rc1` 2026-06-13,
  `v0.8.0` 2026-08-22,
  `v0.9.0` 2026-09-29,
  `v1.0.0` 2026-10-07,
  `v1.0.1` 2026-10-17,
  `v1.1.0` 2026-11-15,
  `v1.2.0` 2026-12-05 and `v1.3.0` 2026-12-19.
  The latest release tag `v1.3.0` is commit `6ed7dd96129b`,
  which is the merge commit for merged PR `#2035` from 2026-12-18,
  so the latest maintenance merges reach the published release and crates.io version.
  `docs/repository-management.md:109-120` says the project aims to release
  twice each month with milestones one month ahead and no backports to older release lines.
  No root or Rust changelog file was found;
  `sdk/dotnet/CHANGELOG.md` and `sdk/node/CHANGELOG.md` exist.
- Ten most recently updated issues (all inspected):
  `#1623` (ProcessContainer PSEC docs clarification,
  opened 2026-10-30,
  updated 2026-12-20,
  one non-maintainer comment,
  labels `Issue-Docs` and `Backend-ProcessContainer` via `bbonaby`),
  `#2045` (Bubblewrap mountpoint bug,
  closed by author in 11 minutes),
  `#2044` (Bubblewrap mounts feature,
  one author comment),
  `#2042` (Bubblewrap empty env bug),
  `#2017` (IsolationSession task,
  labelled by contributor `daamenik`),
  `#2039` (Bubblewrap readonly root bug),
  `#1806`,
  `#1813`,
  `#1940`,
  `#1825` (Bubblewrap/schema bugs with labels
  and in some cases assignee `theelliotm`).
  Across these ten issues,
  maintainer comments were zero,
  and maintainer actions were label,
  issue-type and assignment changes by `bbonaby` and `theelliotm`.
  Most items in this sample were one or two days old at access time,
  so the sparse comment count is partly sample freshness.
- Ten most recently updated pull requests (all inspected):
  `#2043`,
  `#2038`,
  `#2018`,
  `#2040`,
  `#2019`,
  `#2036`,
  `#2037`,
  `#2008`,
  `#1964` and `#2028`.
  Eight were open and two closed unmerged.
  Reviews were dominated by Copilot automated reviews;
  human maintainer activity appeared on `#2019` (MGudgin,
  changes requested,
  143 reviews across the iteration),
  `#2008` (MGudgin,
  changes requested;
  author closed saying it needed too many edits and would open another PR),
  `#2036` (MGudgin,
  author,
  self-review comments and tests),
  `#2028` (caarlos0 collaborator,
  huzaifa-d review),
  `#1964` (theelliotm comment,
  caarlos0 review dismissed) and `#2038`/`#2043` (external author `Gucixdev`,
  only CLA bot and Copilot reviews in the sample at access time).
  No external merge went unreviewed in this sample.
- Ten most recently merged pull requests (all inspected):
  `#2035`,
  `#2034`,
  `#2033`,
  `#1924`,
  `#2029`,
  `#2030`,
  `#1922`,
  `#1988`,
  `#1976` and `#1908`.
  Every one had at least one human `APPROVED` review from `theelliotm`,
  `bbonaby`,
  `huzaifa-d`,
  `MGudgin` or `adpa-ms`.
  Merge delay ranged from about 45 minutes to about 15 days:
  maintainer-authored small PRs (`#2035`,
  `#2034`,
  `#2033`,
  `#2029`,
  `#2030`) merged within the same day or next day,
  while larger external or contributor PRs took roughly one to two weeks
  (`#1924`,
  `#1922`,
  `#1988`,
  `#1976`,
  `#1908`).
  `#1908` (external author `SebTardif`) was merged by MGudgin after human review;
  no merged external fix without human approval was observed.
- Older open work and stale items:
  the oldest open `Needs-Attention` issues include `#1172`
  (feature,
  opened 2026-09-15,
  updated 2026-11-02,
  one comment),
  `#1466` (build bug,
  opened 2026-10-11,
  updated 2026-10-27,
  zero comments),
  `#1477` (feature,
  opened 2026-10-13,
  updated 2026-10-26,
  zero comments),
  `#1486` and `#1487` (ProcessContainer leaks,
  opened 2026-10-13,
  three comments each,
  updated 2026-11-27 and 2026-12-05),
  and `#1265` (Node SDK Windows bug,
  opened 2026-09-24,
  updated 2026-12-14,
  three comments).
  Some unanswered items sit for weeks;
  the project is still visibly active with releases and merges each week.
- Maintainer concentration:
  the paginated commits API returned 700 commits dated 2026-06-02 through 2026-12-18.
  Top authors were MGudgin (134,
  19.1%),
  SohamDas2021 (102,
  14.6%),
  theelliotm (77,
  11.0%),
  bbonaby (77,
  11.0%),
  adpa-ms (43,
  6.1%),
  richiemsft (40,
  5.7%),
  dependabot[bot] (35,
  5.0%),
  caarlos0 (30,
  4.3%),
  huzaifa-d (28,
  4.0%) and jsidewhite (24,
  3.4%).
  The top four accounted for 55.7% of that sample and the top ten for 84.3%;
  the contributors API listed the same people at the top.
  `docs/repository-management.md:9-77` documents a daily triage rotation,
  area owners and maintainer labels;
  `CODEOWNERS` requests `@microsoft/tessera-code-reviewers` on every PR and
  `docs/repository-management.md:94-107` requires at least one team approval.
- Security reporting:
  `SECURITY.md:1-16` routes vulnerabilities to Microsoft's security process
  and the bug template warns not to attach memory dumps or logs to issues.
  `gh api repos/microsoft/mxc/security-advisories` returned an empty list,
  so no published GitHub security advisory was observed;
  the reporting channel is private email,
  so that empty list is not proof of no security reports.
  No abandonment or succession notice was found.
- Maintenance view:
  active releases,
  responsive review on merged PRs,
  multiple active maintainers and a documented triage process;
  some older `Needs-Attention` bugs and docs questions remain unanswered for weeks,
  and the project is young (created 2026-02-06).
  These are maintenance concerns,
  not screening hard-gate failures.

## Hard-gate outcome and reason

- Outcome:
  **exits before finalist validation**.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored and not recommended.
- Deciding evidence:
  H2 fails through the supported library API.
  `mxc-sdk` creates and owns a `UiJobObject` inside its ProcessContainer runner
  for each child it launches suspended,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  assigns only that child's `pi.hProcess`,
  and resumes it after assignment
  (`job_object.rs:235-258,289-296`;
  `base_container_runner.rs:937-945,1159-1215`).
  That part correctly contains the child and its later descendants.
  But the job stays inside the runner:
  `docs/backends/process-container/process-termination.md:56-62` states "MXC does not give the caller a second process,
  a job handle,
  or an API that bounds settlement or counts descendants.
  The job stays inside the runner."
  The supported `v1` API takes a command-line request and returns `MxcProcess`,
  never a job handle or a current-process assignment
  (`src/mxc-sdk/src/lib.rs:330-375`;
  `src/mxc-sdk/src/core/mxc_engine/dispatch.rs:84,343-354`).
  Each `v1::spawn` or `v1::run` call makes a separate runner and job,
  and the worker itself is never assigned.
  A worker that depends on `mxc-sdk` can therefore put each child it launches
  through `v1::spawn` in its own separate job,
  but cannot put itself and every process it starts in one job object.
  That fails hard constraint H2.
  The only alternatives are a separate supervisor program that spawns the worker,
  which adds a process the accepted design does not have and is a design change under H5,
  or reaching into the doc-hidden `process_container_common::job_object::UiJobObject`
  with a self-supplied `windows` `0.62.2` HANDLE,
  which the crate marks as not a supported SDK entry point
  (`src/mxc-sdk/src/lib.rs:141-145,168-170`) and which still carries the provenance failure below.
  H4 also fails as shipped:
  the crate includes signed x64 and arm64 `mxc_telemetry.dll` binaries built
  and signed in a private repository with no public source or pipeline
  (`docs/development/architecture/telemetry.md:869-880,897-899,944-945`),
  and the Windows release build script loads the bundled DLL unless `MXC_TELEMETRY_COMPONENT_PATH` is set to empty
  (`build_mxc_telemetry.rs:33-64`;
  `build_mxc_telemetry_component.rs:16-17,126-176`).
  It also ships the closed `Microsoft.WSL.Containers.3.0.5.nupkg` for the optional `wslc` feature.
  H4 requires any prebuilt artifact to map to source;
  these do not map to public source.
- Supporting evidence and limits:
  ProcessContainer needs native PSEC and its documentation names Windows 11 24H2 and later as the supported host OS
  (`docs/backends/process-container/networking.md:13-18,281-290`;
  `README.md:53-57`),
  while the prototype host in the vet report is Windows Server 2025,
  whose PSEC availability is not established by this source read.
  Every child run through the crate would be placed in a PSEC/AppContainer sandbox with filesystem,
  network and UI policy,
  not merely a job object;
  the crate also carries an unconditional `tokio` with `features = ["full"]` dependency,
  three optional daemon/guest binaries,
  and required Windows diagnostic telemetry without consent in eligible release builds
  (`README.md:138-157`;
  `docs/telemetry.md:5-38`),
  none of which the accepted design has.
  These are design changes and H5 owner questions beyond the job object.
  The dependency closure is much larger than the job-object code:
  322 lock entries and 307 names across all features and targets,
  including `windows` `0.62.2` which does not meet the repository catalog's
  `windows = ">=0.101.0"` (`rust-catalog.toml:163`) and `tokio` which is absent from the `async-prompt` lockfile.
  These are C5 and C6 concerns,
  not the deciding exit reason.
- Gates that pass:
  category fit is a Rust library crate the worker can depend on;
  repository and tag are public and inspectable;
  the crates.io `1.3.0` package checksum and `.cargo_vcs_info.json` map to
  commit `6ed7dd96129b1acce9abcf612a353e5ef93cf20c`;
  the MIT licence is compatible with `LGPL-3.0-or-later`;
  job-object code has Windows unit tests and Windows CI runs it;
  and the project has active releases,
  reviews and multiple maintainers.
  These do not rescue the H2 and H4 hard-gate failures.
- Recommendation and score:
  none in this file;
  the vet report owns the candidate outcome and later scoring.
  No candidate code ran,
  no Windows guest validation ran,
  transitive licence texts were not read,
  and no second reviewer checked this record.

## Recorded commands and evidence limits

- Commands run and exit statuses:
  - `gh repo clone microsoft/mxc <scratch>/mxc -- --depth 1`:
    exit 0,
    HEAD `6ed7dd96129b1acce9abcf612a353e5ef93cf20c`.
  - `git ls-remote --tags origin`:
    exit 0,
    `refs/tags/v1.3.0` at the same commit.
  - `curl -sSL -o mxc-sdk-1.3.0.crate https://static.crates.io/crates/mxc-sdk/mxc-sdk-1.3.0.crate`,
    `sha256sum`,
    `tar -xzf`:
    exit 0,
    archive checksum `1b9508...` matching crates.io,
    source diff only normalized manifest and archive metadata.
  - `curl -sS -A 'monochromatic-vet'` on crates.io crate and versions endpoints:
    exit 0,
    version,
    date,
    licence,
    checksum and yank fields read.
  - `gh api` on `repos/microsoft/mxc`,
    its releases,
    search issues and pull requests,
    the selected issue and pull request details,
    comments,
    reviews,
    timelines,
    commits,
    contributors,
    labels and security advisories:
    all exited 0;
    the returned counts and samples are recorded in section `Maintenance sample`.
  - local `diff -rq` between `src/mxc-sdk` and the unpacked crate:
    exit 0,
    only expected archive-only and Cargo-normalized differences.
  - local Python script over `src/Cargo.lock` and `wc -l`/`find` over `src/mxc-sdk/src`:
    exit 0,
    closure and size values recorded in sections `Licence and dependency surface` and `Tests and CI`.
  - `sha256sum` over the bundled DLLs and tars:
    exit 0,
    hashes recorded in section `Licence and dependency surface`.
- Environment:
  Linux x86_64 host,
  no container or VM,
  no candidate build,
  test,
  binary,
  script or cargo command,
  no repository mounted into a candidate,
  no credential used,
  no network request sent to any service other than read-only GitHub and crates.io API and `static.crates.io`.
- Limits:
  - No candidate code was executed:
    no build,
    test,
    binary,
    benchmark or Windows guest run.
    All behaviour claims rest on the cited source,
    documentation and test source.
  - The clone and `.crate` archive were read-only and are not cited by scratch path;
    the upstream repository,
    commit and crates.io checksum recreate every citation.
  - The dependency closure is a lockfile graph walk,
    not a resolved build;
    transitive licences were not read and no minimal build was attempted.
  - The maintenance sample is the ten most recently updated issues and ten most recently updated pull requests,
    plus the ten most recently merged pull requests and an API commit sample;
    it is not every issue or pull request.
  - The repository is young (created 2026-02-06),
    so maintenance history is shorter than the twelve-month issue window and
    lack of older history is not evidence of health or abandonment.
  - No Windows host or guest was started;
    prompt-end pipe behavior,
    PowerShell host exit and kill,
    nested job behavior and PSEC availability on the prototype's Windows
    Server 2025 guest remain unverified at runtime.
  - This record is unapproved and non-final,
    and no second session or vendor reviewed it.
