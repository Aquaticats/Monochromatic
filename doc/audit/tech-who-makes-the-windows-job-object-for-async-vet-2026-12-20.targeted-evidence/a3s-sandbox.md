# Targeted source evidence: a3s-sandbox 0.3.0

Unapproved and non-final.
Written by the Pi targeted-evidence run `target-evidence-job-object-a3s-sandbox-1` on 2026-12-20.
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
  `a3s-sandbox` `0.3.0`,
  library crate `a3s_sandbox`,
  source repository [`A3S-Lab/Sandbox`](https://github.com/A3S-Lab/Sandbox).
- Published artifact:
  crates.io [`a3s-sandbox` `0.3.0`](https://crates.io/crates/a3s-sandbox/0.3.0),
  checksum `7acab8bc9b99e8c00fc98964304885f843f15298d5f41e7ea419c8f600daafd1`,
  published 2026-10-18T01:53:54Z.
- Source revision:
  release tag `v0.3.0` is annotated tag object `47d41f83a4605447331e68e5bbbd5fb5155baca7`,
  pointing at commit `0f2bb18dc4f16a1ebe12bc282db5c1499ad5fe05`,
  dated 2026-10-18T01:37:43Z.
  The shallow clone's `HEAD` was the later documentation commit `b57773944555e96f91f2072b17b921e2d69608db`,
  dated 2026-10-18T09:58:02+08:00,
  subject `docs(sandbox): Record verified 0.3.0 publication`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Access date:
  2026-12-20,
  host Linux x86_64,
  commands run in the repository checkout or the temporary clone root.
- Run outcome recorded in this file:
  **exit on hard constraints H1 and H2**;
  the candidate is not hard-gate confirmed and does not become a finalist.
- What was done and checked:
  a shallow clone was made with `gh repo clone A3S-Lab/Sandbox <scratch>/a3s-sandbox -- --depth 1`;
  the published crate archive was downloaded read-only and its SHA-256 checked;
  the archive was unpacked and selected files compared byte for byte with the clone;
  the manifest,
  lockfile,
  Windows backend,
  lifecycle and capability code,
  tests,
  CI workflow,
  README,
  threat model,
  release notes and changelog were read;
  GitHub API reads returned repository metadata,
  tags,
  releases,
  issues,
  pull requests,
  reviews,
  commits,
  contributors,
  security advisories and workflow runs;
  no candidate code was built,
  run or tested,
  and no Windows guest was started.
- What is open:
  Windows runtime validation,
  which targeted evidence does not perform;
  scoring and recommendation,
  which this record does not do;
  legal review of the MPL-2.0 transitive dependency in the lockfile;
  whether any dependency would enter this repository's Rust catalog;
  and a second-vendor or second-agent review of this record.
- Evidence basis:
  every behaviour claim rests on the cited upstream source,
  the candidate's checked-in test and CI source,
  or the recorded GitHub API response.
  No behaviour claim rests on a stand-in or on a run of candidate code.

## Candidate access, provenance and evidence fields

The clone and downloaded archive lived in the run's scratch folder;
no scratch path is evidence,
and every upstream path cited in this file is relative to the repository root
at commit `b57773944555e96f91f2072b17b921e2d69608db`.
The published crate `0.3.0` archive matched the crates.io checksum
`7acab8bc9b99e8c00fc98964304885f843f15298d5f41e7ea419c8f600daafd1`.
Inside the archive,
`src/platform/windows.rs`,
`src/lib.rs`,
`LICENSE` and `.github/workflows/ci.yml` were byte-identical to the clone
at `b57773944555e96f91f2072b17b921e2d69608db`;
the archive's `Cargo.toml` is the usual Cargo-normalized manifest beside `Cargo.toml.orig`.
SHA-256 values read from the clone:

- `Cargo.toml`:
  `8cee860c5e7cdb3a538884d9a05533354708b39caf2184247e46057dd5a732e4`
- `LICENSE`:
  `cbe04d3372893878fc8583b58d1c49ffa820773551622a5c655b7a7fb654e0cb`
- `src/lib.rs`:
  `93b013d989c748edd533c188b388c8a1c3e4c8ae7501c27902591b7bcfbc23e0`
- `src/platform/windows.rs`:
  `7ece7a6a858135a3d45b8ac77ae19341e862caaae1ab524388b2e07c117d4031`
- `src/policy/capabilities.rs`:
  `529234cc0f8049ee49efff1220993525831156ad50fb98d53cd79d8415ca7575`
- `src/platform/windows_lifecycle_tests.rs`:
  `f1a565e6301b697f86d678a52a018a6ab007f408a9486934f7edb84d16c655ed`
- `tests/windows_lifetime.rs`:
  `e4c082a3af43bcdb8e23db806ed599a77c0a1cb5ba96e43ff39a22a572176f77`
- `.github/workflows/ci.yml`:
  `91dc0f314a174a145e67d3696ce6f3ba8cd196ef32d9acc5db78fba3a91bd0db`
- `README.md`:
  `fcff71b8d8f429711b8bcb22b7b5d941e24adf300932f7c47bed06119ff7dcf4`
- `THREAT_MODEL.md`:
  `ad68e0238bf229d1931bd196976af2ede4d0ad1d7b96c3b2cdb7a292f30120a7`
- `CHANGELOG.md`:
  `b0cac4a5237940c54be64a3f95f2d672c7ea4ab5ade344a8ba5c38240c27e5d8`

Commands used for source observations,
all read-only,
all exit status 0 unless noted:

- `gh repo clone A3S-Lab/Sandbox <scratch>/a3s-sandbox -- --depth 1` from the temporary clone parent;
- `git rev-parse HEAD`,
  `git log -1 --format='%cI %H %s'`,
  `git ls-files` and `git status --short` in the clone;
- `curl -sS -A 'monochromatic-vet (targeted evidence)'
  https://crates.io/api/v1/crates/a3s-sandbox` and the `0.3.0` download URL;
- `sha256sum a3s-sandbox-0.3.0.crate`,
  `tar -xzf` into the scratch folder,
  and `cmp -s` for the files named in the preceding paragraph;
- `rg`,
  `nl`,
  `sed`,
  `wc -l` and `sha256sum` on the clone;
- `gh api` reads for `repos/A3S-Lab/Sandbox`,
  `releases`,
  `tags`,
  `git/ref/tags/v0.3.0`,
  `git/tags/47d41f83a4605447331e68e5bbbd5fb5155baca7`,
  `commits`,
  `contributors`,
  `issues?state=all`,
  `pulls?state=all` and `pulls/1`,
  `pulls/2`,
  `pulls/3` with their `reviews`,
  `security-advisories`,
  `actions/runs` and the run's `jobs`.
- A Python 3 read of `Cargo.lock` queried the crates.io API once per locked
  dependency version for its `license` field (64 requests,
  exit status 0).
- One `rg` check for `[features]`,
  `[build-dependencies]` and `build` in `Cargo.toml` returned no matches (exit status 1 because there were no matches).

No command built,
linked,
loaded,
tested or executed any part of `a3s-sandbox`,
its binaries,
its scripts or its dependencies.

## Hard constraints and overlay applied to this candidate

From the vet report:

- H1:
  the worker and every descendant,
  `git` and its children included,
  end when the prompt ends and when the PowerShell host exits or is killed.
- H2:
  the worker and every process it starts are one job object that ends its processes when closed,
  on Windows x86-64.
- H3:
  the job does not need a process number stored by the shell,
  does not change `$!`,
  the background-job count or job control,
  and does not keep a process between prompts.
- H4:
  the source is inspectable,
  the licence is compatible with `LGPL-3.0-or-later`,
  and any prebuilt artifact maps to source.
- H5:
  follows the accepted design's prompt cycle:
  one worker per prompt started by the PowerShell hook with asynchronous result output,
  and any extra process or shell change the design does not have is stated for the owner before adoption.

The candidate is an inspectable open-source local technology with high-trust execution,
native Win32 FFI and multi-platform overlays.

## E01 Category fit and use as a library

- Candidate and version:
  `a3s-sandbox` `0.3.0`,
  library name `a3s_sandbox`.
- Claim and decision relevance:
  a Rust program can depend on the crate as a library,
  so category fit passes;
  what it exposes decides H2 and H5.
- Gate or overlay:
  category fit and library dependency boundary.
- Status:
  pass for category fit and library availability.
- Primary URL and section:
  crates.io `a3s-sandbox` `0.3.0`;
  repository `README.md` sections `Quick start` and `What is enforced now`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```toml
# a3s-sandbox@b577739:Cargo.toml:12-14
[lib]
name = "a3s_sandbox"
path = "src/lib.rs"
```

```rust
// a3s-sandbox@b577739:src/lib.rs:379,411,422,435
pub async fn probe(&self) -> Result<CapabilityReport> {
pub async fn exec_command(&self, command: impl Into<String>) -> Result<CommandOutput> {
pub async fn execute(&self, request: CommandRequest) -> Result<CommandOutput> {
pub async fn execute_with_secrets(
```

- Corroboration and counterevidence:
  `README.md:20-27` says the crate is a Rust-native command boundary that can be embedded by a CLI or agent;
  `README.md:34-55` shows the dependency and a `#[tokio::main]` caller.
  The crate also has binary targets besides the library
  (`Cargo.toml:16-26`),
  so it is both a library and a set of command-line tools.
- Outcome:
  the program can depend on `a3s-sandbox = "0.3.0"`.
  The public API is the sandbox API,
  not a free-standing job-object API.

## E02 Licences

- Candidate and version:
  `a3s-sandbox` `0.3.0` and the crates pinned in its `Cargo.lock`.
- Claim and decision relevance:
  H4 asks for an inspectable licence compatible with `LGPL-3.0-or-later`;
  the crate root is MIT;
  the transitive closure is recorded for later licence review.
- Gate or overlay:
  H4 licence.
- Status:
  pass at the crate root;
  transitive MPL-2.0 entry noted for review,
  not treated as a failure of this record.
- Primary URL and section:
  repository `LICENSE` and `Cargo.toml`;
  crates.io version metadata;
  accessed 2026-12-20.
- Source ranges and excerpts:

```text
# a3s-sandbox@b577739:LICENSE:1-3
MIT License

Copyright (c) 2026 A3S Lab
```

```toml
# a3s-sandbox@b577739:Cargo.toml:6
license = "MIT"
```

- Corroboration and counterevidence:
  `Cargo.lock` pins 64 dependency packages beside the candidate.
  Licence fields read from the crates.io version API for those locked versions are:
  43 `MIT OR Apache-2.0`,
  11 `MIT`,
  3 `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`,
  2 `Apache-2.0 OR MIT`,
  1 `MIT/Apache-2.0`,
  1 `Unlicense OR MIT`,
  1 `MPL-2.0` (`option-ext` `0.2.0`),
  1 `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (`r-efi` `6.0.0`),
  and 1 `(MIT OR Apache-2.0) AND Unicode-3.0` (`unicode-ident` `1.0.27`).
  No AGPL-only or GPL-only licence appears in that lockfile list.
  The `MPL-2.0` file-level obligation on `option-ext` was not legally reviewed.
- Outcome:
  the root licence is permissive MIT and the lockfile carries no AGPL-only or GPL-only entry;
  the MPL-2.0 entry is an open licence-review item,
  not a reason for the exit recorded in this file.

## E03 Dependency surface, build scripts and artifacts

- Candidate and version:
  `a3s-sandbox` `0.3.0`,
  `Cargo.toml` and published `Cargo.lock`.
- Claim and decision relevance:
  what the worker and program would add beyond a job object,
  including the async runtime,
  Windows binding crate,
  and whether builds run lifecycle or downloaded artifacts.
- Gate or overlay:
  dependency surface and native/prebuilt provenance overlay.
- Status:
  pass for inspectable source and no prebuilt-artifact requirement;
  dependency weight is part of the exit reasoning under H5.
- Primary URL and section:
  repository `Cargo.toml` and `Cargo.lock`;
  published crate archive `a3s-sandbox-0.3.0.crate`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```toml
# a3s-sandbox@b577739:Cargo.toml:28-45
[dependencies]
anyhow = "1.0"
async-trait = "0.1"
dirs = "5.0"
serde_json = "1.0"
sha2 = "0.10"
tempfile = "3.10"
tokio = { version = "1.35", features = [
    "fs",
    "io-util",
    "io-std",
    "macros",
    "net",
    "process",
    "rt-multi-thread",
    "sync",
    "time",
] }
```

```toml
# a3s-sandbox@b577739:Cargo.toml:50-63
[target.'cfg(windows)'.dependencies]
base64 = "0.21"
tracing = "0.1"
windows-sys = { version = "0.61", features = [
    "Win32_Foundation",
    "Win32_Security",
    "Win32_Security_Authorization",
    "Win32_Security_Isolation",
    "Win32_Storage_FileSystem",
    "Win32_System_JobObjects",
    "Win32_System_Pipes",
    "Win32_System_SystemServices",
    "Win32_System_Threading",
] }
```

- Dependency surface:
  direct runtime dependencies are `anyhow`,
  `async-trait`,
  `dirs`,
  `serde_json`,
  `sha2`,
  `tempfile` and `tokio` with `rt-multi-thread` and process,
  network,
  file and time features;
  Unix adds `libc`;
  Windows adds `base64`,
  `tracing` and `windows-sys` `0.61` with Win32 features including
  `Win32_System_JobObjects` and `Win32_System_Threading`.
  `Cargo.lock` locks 64 dependency packages beside the candidate,
  including `tokio` `1.53.3`,
  `windows-sys` `0.61.2` and `windows-sys` `0.48.0`,
  `windows-targets` `0.48.5` and its architecture crates,
  `serde` and `serde_json`,
  `sha2`,
  `tempfile`,
  `tracing`,
  `async-trait`,
  and their proc-macro dependencies.
  The lockfile is a cross-platform resolution;
  the Windows subset was not resolved by a build here.
- Lifecycle scripts and downloaded artifacts:
  `git ls-files` shows no `build.rs`;
  `Cargo.toml` has no `[build-dependencies]` and no `[features]` section;
  no procedural build script is present in the candidate repository.
  The `scripts/` directory holds release,
  SBOM,
  signing and evidence shell scripts,
  but Cargo does not invoke them at build time.
  The published crate contains source,
  tests,
  docs,
  scripts and `Cargo.lock`;
  it contains no prebuilt executable.
  Release binaries are separate GitHub release assets,
  signed with GPG and Sigstore bundles per the release body,
  and are not needed to depend on the library.
  The `sdk/go` Go module is a separate package,
  not built by the Rust library.
- Corroboration and counterevidence:
  `windows-sys` `0.61.2` also appears in this repository's `package/async-prompt/cli/Cargo.lock` per the vet report,
  but the candidate adds `tokio`,
  `anyhow`,
  `async-trait`,
  `dirs`,
  `serde_json`,
  `sha2`,
  `tempfile`,
  `base64`,
  `tracing` and their transitives on the direct list.
- Outcome:
  source is inspectable and no prebuilt artifact is required;
  the dependency surface is that of a full async sandbox crate,
  not a small job-object wrapper.

## E04 Provenance and published artifact

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  H4 requires inspectable source and artifact-to-source mapping.
- Gate or overlay:
  provenance,
  inspectability and native/prebuilt boundary.
- Status:
  pass.
- Primary URL and section:
  repository metadata,
  tag `v0.3.0`,
  release `v0.3.0`,
  crates.io `0.3.0`;
  accessed 2026-12-20.
- Recorded evidence:
  `gh api repos/A3S-Lab/Sandbox` reports `archived: false`,
  default branch `main`,
  licence detector `MIT`,
  created 2026-09-01T13:59:44Z,
  pushed 2026-10-18T23:29:45Z.
  `gh api repos/A3S-Lab/Sandbox/tags` shows `v0.3.0` at short commit `0f2bb18dc4f1`;
  `gh api repos/A3S-Lab/Sandbox/git/ref/tags/v0.3.0` returns annotated tag
  object `47d41f83a4605447331e68e5bbbd5fb5155baca7`;
  the commit `0f2bb18dc4f16a1ebe12bc282db5c1499ad5fe05` is dated 2026-10-18T01:37:43Z.
  `gh api repos/A3S-Lab/Sandbox/releases/tags/v0.3.0` reports `published_at: 2026-10-18T01:57:13Z`,
  `draft: false`,
  `prerelease: false`,
  and body line `Source: 0f2bb18dc4f16a1ebe12bc282db5c1499ad5fe05`;
  its assets include signed archives for Linux x86_64,
  macOS arm64 and Windows x86_64,
  `a3s-sandbox-0.3.0.crate`,
  `SHA256SUMS`,
  `provenance.json`,
  `sbom.cdx.json`,
  `ci-run.json`,
  `crate-publication.json` and Windows/Linux/macOS CI logs.
  The cloned `HEAD` is one documentation commit after the release commit,
  subject `docs(sandbox): Record verified 0.3.0 publication`,
  dated 2026-10-18T01:58:02Z.
- Corroboration and counterevidence:
  the downloaded crate archive matched the crates.io checksum,
  and its `src/platform/windows.rs`,
  `src/lib.rs`,
  `LICENSE` and CI workflow were byte-identical to the clone.
  Release signatures and attestation bundles were listed by the API but not verified here.
- Outcome:
  source and published crate provenance map to the public repository and release commit;
  no prebuilt artifact is needed for library use.

## E05 Job object creation and kill-on-close

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  whether the crate creates a Windows job object and sets kill-on-close,
  and what other limits it applies.
- Gate or overlay:
  H2 job-object ownership and H1 kill-on-close semantics.
- Status:
  pass for its own per-call job creation;
  the job does not cover the caller,
  see E07 and E08.
- Primary URL and section:
  repository `src/platform/windows.rs`,
  symbol `JobGuard`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:283-315
fn new(budget: &ResolvedResourceBudget) -> Result<Self> {
    let raw = unsafe { CreateJobObjectW(null(), null()) };
    if raw.is_null() {
        return Err(last_windows_error("create native sandbox Job Object"));
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut limits = unsafe { zeroed::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() };
    let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
    limits.BasicLimitInformation.ActiveProcessLimit =
        budget.max_processes.unwrap_or(PROCESS_LIMIT);
    if let Some(max_memory_bytes) = budget.max_memory_bytes {
        flags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        limits.ProcessMemoryLimit = usize::try_from(max_memory_bytes)
            .context("Windows Job Object process memory limit does not fit into usize")?;
    }
    limits.BasicLimitInformation.LimitFlags = flags;
    let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
        .context("Job Object limit structure size overflowed")?;
    if unsafe {
        SetInformationJobObject(
            handle.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
            size,
        )
    } == 0
    {
        return Err(last_windows_error("configure native sandbox Job Object"));
    }
    Ok(Self { handle })
}
```

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:321-326,368-372
fn terminate(&self) -> Result<()> {
    if unsafe { TerminateJobObject(self.raw(), 1) } == 0 {
        return Err(last_windows_error("terminate native sandbox Job Object"));
    }
    Ok(())
}
...
impl Drop for JobGuard {
    fn drop(&mut self) {
        let _ = self.terminate();
    }
}
```

- Corroboration and counterevidence:
  `CreateJobObjectW(null(), null())` creates an anonymous job with no inheritable handle.
  The flags set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION` and `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`;
  `PROCESS_LIMIT` is 256 at `src/platform/windows.rs:50`.
  `JOB_OBJECT_LIMIT_PROCESS_MEMORY` is added only when the resource budget sets a memory limit.
  `stop_and_settle` at `src/platform/windows.rs:328-365` calls `TerminateJobObject`,
  then polls `QueryInformationJobObject` with `JobObjectBasicAccountingInformation` until `ActiveProcesses` is zero,
  bounded by `PIPE_SETTLEMENT_MS` (500 ms at `src/platform/windows.rs:51`).
  `Drop` calls `TerminateJobObject`.
- Outcome:
  the crate creates a kill-on-close job for each command it launches,
  with a default active-process limit of 256 and optional process-memory limit.

## E06 Process assignment and atomic containment of the spawned child

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  whether a process is assigned to the job,
  whether assignment uses `AssignProcessToJobObject` or creation-time enrollment,
  and whether the assigned process is the caller or a child.
- Gate or overlay:
  H1 and H2 process membership.
- Status:
  pass for atomic containment of the child the crate spawns;
  fail for containing the caller,
  see E07.
- Primary URL and section:
  repository `src/platform/windows.rs`,
  `spawn_appcontainer_process`;
  `src/platform/windows_lifecycle_tests.rs`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:558,571-575,600-603,622-626
let jobs = [job.raw()];
...
attributes.update(
    PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,
    jobs.as_ptr().cast::<c_void>(),
    size_of_val(&jobs),
)?;
...
let flags = EXTENDED_STARTUPINFO_PRESENT
    | CREATE_UNICODE_ENVIRONMENT
    | CREATE_SUSPENDED
    | CREATE_NO_WINDOW;
...
let process = unsafe { OwnedHandle::from_raw_handle(information.hProcess) };
let thread = unsafe { OwnedHandle::from_raw_handle(information.hThread) };
#[cfg(test)]
lifecycle_tests::require_atomic_job_membership(&process, &job)?;
if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
```

- Corroboration and counterevidence:
  an `rg` search over the whole clone for `AssignProcessToJobObject`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  `CreateJobObjectW`,
  `SetInformationJobObject`,
  `TerminateJobObject` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  found no `AssignProcessToJobObject` call anywhere in the candidate repository.
  Assignment is through `PROC_THREAD_ATTRIBUTE_JOB_LIST` on the
  `STARTUPINFOEXW` attribute list passed to `CreateProcessW`.
  The process is created suspended,
  the job list is attached at creation,
  and `ResumeThread` runs after creation.
  In test builds only,
  `require_atomic_job_membership` calls `IsProcessInJob` and terminates the
  process if it is not already contained before resume
  (`src/platform/windows_lifecycle_tests.rs:7-22`).
  `CHANGELOG.md:29-31` records this as closing the suspended-process orphan
  window and requiring Windows 10 / Server 2016 or newer.
- Outcome:
  the spawned PowerShell child is atomically in the job at creation and cannot run before joining;
  the caller process is not assigned by this path.

## E07 Containment scope: caller or only children it starts

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  H2 requires the worker and every process it starts to be in one job;
  this record asks whether the crate can contain the caller itself or only children it starts.
- Gate or overlay:
  H1 and H2.
- Status:
  fail for the requirement:
  only the child started by the crate is contained.
- Primary URL and section:
  repository `src/platform/windows.rs`,
  `src/lib.rs` and `src/platform/mod.rs`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:278,374-376,52
struct JobGuard {
struct WindowsChild {
    process: OwnedHandle,
    job: JobGuard,
pub(crate) struct PlatformSandbox {
```

```rust
// a3s-sandbox@b577739:src/lib.rs:422-424
pub async fn execute(&self, request: CommandRequest) -> Result<CommandOutput> {
    self.execute_inner(request, new_command_id(), None).await
}
```

- Corroboration and counterevidence:
  `JobGuard` is a private struct in a private Windows module;
  `WindowsChild` is private;
  `PlatformSandbox` is `pub(crate)`.
  The public exports in `src/lib.rs:22-62` and the public types at `src/lib.rs:79-160` expose `NativeSandbox`,
  `CommandRequest`,
  `CommandOutput`,
  `OutputObserver`,
  `OutputSummary`,
  `CapabilityReport`,
  `ExecutionFailure`,
  `ExecutionUnavailable`,
  policy and observability types and `windows_host_powershell`.
  No public type or function takes a process handle,
  a process id,
  or assigns the current process to a job.
  `NativeSandbox::new` and `with_policy` create the AppContainer profile and
  resolve PowerShell (`src/platform/windows.rs:61-68`);
  each `execute` call enters `execute_inner`,
  which calls `spawn_appcontainer_process` (`src/platform/windows.rs:135-144`),
  and that function executes `Application = pwsh.exe`
  (`src/platform/windows.rs:587-616`).
  The job is a local variable passed in `jobs = [job.raw()]`
  and stored in the returned `WindowsChild` (`src/platform/windows.rs:636-644`).
  The worker process that calls the library is never assigned to it.
  Commands passed to `NativeSandbox::execute` are wrapped in a PowerShell 7 command (`src/platform/windows.rs:582-585`;
  `src/platform/windows_shell.rs:457-462`) and run inside an AppContainer;
  children the worker starts by another route,
  including a direct `git` child,
  are outside this crate's job unless the worker routes them through a separate `execute` call,
  where each call gets a fresh job containing only its PowerShell tree.
- Outcome:
  the crate cannot contain the caller itself.
  It contains only the PowerShell child it starts and that child's descendants.
  It therefore fails H2,
  which requires one job object holding the worker and every process it starts.

## E08 Lifetime when the prompt, shell or worker ends

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  H1 requires the worker and every descendant to end when the prompt ends and
  when the PowerShell host exits or is killed.
- Gate or overlay:
  H1 and host-exit cleanup.
- Status:
  fail for the worker and its tree;
  its own per-call PowerShell tree has kill-on-close and test coverage.
- Primary URL and section:
  repository `src/platform/windows.rs`,
  `src/lib.rs`,
  `src/policy/capabilities.rs`,
  `tests/windows_lifetime.rs`,
  `README.md`,
  `CHANGELOG.md` and `docs/RELEASE_NOTES_0.3.0.md`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:147-157
let (cancel_guard, cancelled) = tokio::sync::oneshot::channel::<()>();
let owner = tokio::spawn(async move {
    let execution = async {
        let mut child = child?;
        let captured = tokio::select! {
            biased;
            _ = cancelled => Err(ExecutionFailure::Cancelled.into()),
            output = capture_process(&child, &request, &budget) => output,
        };
        drop(child.process);
        child.job.stop_and_settle().await?;
```

```rust
// a3s-sandbox@b577739:src/policy/capabilities.rs:55-56
process_tree_cleanup: cfg!(any(target_os = "linux", windows)),
host_exit_cleanup: cfg!(target_os = "linux"),
```

```rust
// a3s-sandbox@b577739:src/lib.rs:161-173
pub fn require_lifetime_containment(&self) -> std::result::Result<(), ExecutionUnavailable> {
    if !self.runtime_probed {
        return Err(ExecutionUnavailable::RuntimeProbeRequired);
    }
    if !self.capabilities.process_tree_cleanup {
        return Err(ExecutionUnavailable::ProcessTreeCleanup);
    }
    if !self.capabilities.host_exit_cleanup {
        return Err(ExecutionUnavailable::HostExitCleanup);
    }
    Ok(())
}
```

- Corroboration and counterevidence:
  the job handle is owned by the process that calls the library
  (`JobGuard` inside `WindowsChild` in the caller's tokio task).
  It is closed and terminated when the call returns,
  times out,
  is cancelled,
  or the caller process dies;
  the checked-in Windows test `killing_the_host_stops_the_root_and_descendant_without_rust_cleanup`
  (`tests/windows_lifetime.rs:146-170`) starts the crate's CLI as a child process,
  kills that host process,
  and asserts its root and descendant processes stop within two seconds without Rust cleanup.
  The other test,
  `job_descendants_stop_on_return_timeout_and_cancellation`
  (`tests/windows_lifetime.rs:107-144`),
  covers return,
  timeout and cancellation.
  Those tests establish kill-on-close for the PowerShell tree the crate spawned when its own host dies.
  They do not put the host or worker process in the job,
  and they do not watch the async-prompt shell pipe or parent shell.
  The crate's own capability declaration sets `host_exit_cleanup: cfg!(target_os = "linux")`,
  so on Windows `require_lifetime_containment()` returns `HostExitCleanup`.
  `README.md:93-94` says "Windows host-exit admission remains unavailable while S4 qualification,
  including cross-host ACL recovery,
  is incomplete."
  `CHANGELOG.md:21-24` says "Cross-host workspace ownership and durable crash recovery remain unqualified;
  Windows host-exit lifetime admission remains unavailable."
  `docs/RELEASE_NOTES_0.3.0.md:41-43` repeats that Windows host-exit admission
  remains unavailable until cross-host workspace ownership and durable ACL/device/profile recovery are qualified.
  There is no pipe-close or parent-shell watcher in the library;
  `CommandRequest` at `src/lib.rs:96-101` carries `command`,
  `timeout_ms`,
  `output_observer` and `env`,
  and end of execution comes from timeout,
  cancellation or return.
- Outcome:
  for async-prompt,
  closing the shell's pipe would not by itself end the worker or close this crate's job handle,
  because the library does not observe that pipe.
  The worker is not in the job,
  so nothing in the job ends the worker when the prompt ends or when the PowerShell host exits or is killed.
  The job only ends its own PowerShell child tree when that child's caller ends or cancels it.
  H1 fails.

## E09 What it adds beyond the job object

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  the vet report asks what a candidate would add beyond the job object,
  including a supervisor process,
  an async runtime or a sandbox.
- Gate or overlay:
  H5 design fit and dependency surface.
- Status:
  fail for H5 fit as a drop-in job-object provider;
  records the added surface.
- Primary URL and section:
  repository `src/lib.rs`,
  `src/platform/windows.rs`,
  `src/platform/windows_security.rs`,
  `src/platform/windows_shell.rs` and `Cargo.toml`;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:61-67,125-144,538-544
pub(crate) fn new(workspace: &Path) -> Result<Self> {
    let powershell = resolve_powershell(workspace)?;
    let profile = AppContainerProfile::create()?;
...
let mut acls = ExecutionAcls::apply(policy, &self.profile.sid)?;
...
spawn_appcontainer_process(
    &self.powershell,
    &self.profile.sid,
    &policy.workspace,
    &policy.scratch,
    &request.command,
...
let workspace_drive = WorkspaceDrive::create(workspace)?;
let job = JobGuard::new(budget)?;
```

```rust
// a3s-sandbox@b577739:src/platform/windows.rs:228-230
let candidate = program_files.join("PowerShell").join("7").join("pwsh.exe");
resolve_executable(candidate, workspace)
    .context("PowerShell 7 is required for the Windows native sandbox")
```

```rust
// a3s-sandbox@b577739:src/platform/windows_security.rs:609
const ACL_MUTATION_MUTEX_NAME: &str = r"Global\A3S.Sandbox.AclMutation.v1";
```

```toml
# a3s-sandbox@b577739:Cargo.toml:35-45
tokio = { version = "1.35", features = [
    "fs",
    "io-util",
    "io-std",
    "macros",
    "net",
    "process",
    "rt-multi-thread",
    "sync",
    "time",
] }
```

- Added surface,
  in detail:
  - It is a full cross-platform sandbox,
    with AppContainer profiles,
    temporary ACL mutations on workspace and ancestor paths,
    a temporary DOS drive mapping to the workspace
    (`src/platform/windows.rs:387-460`),
    a PowerShell 7 compatibility shim
    (`src/platform/windows_shell.rs:5,457-462`),
    a host-global ACL mutation mutex,
    optional network mediation through connected named pipes,
    a policy engine,
    an audit log,
    sanitized child environments and a 100 KiB output cap
    (`src/lib.rs:50`).
  - It is not a supervisor process in front of the worker.
    It instead starts one PowerShell 7 child per `execute` call
    (`src/platform/windows.rs:587-616`),
    runs the command through that shell inside the AppContainer,
    and makes a fresh job for that call.
    The worker cannot give it an arbitrary child process or itself;
    the API only accepts a `CommandRequest` command string.
  - It requires an async runtime.
    The public API is async and the Windows implementation uses `tokio::spawn`,
    `tokio::select`,
    `tokio::time` and a tokio channel
    (`src/platform/windows.rs:147-186,328-365`);
    the README quick start wraps the caller in `#[tokio::main]`
    (`README.md:41-55`).
    `tokio` is a direct dependency with `rt-multi-thread`.
  - It requires PowerShell 7 under `%ProgramFiles%\PowerShell\7\pwsh.exe` on Windows
    (`src/platform/windows.rs:225-230`,
    `README.md:109`,
    `THREAT_MODEL.md:93-107`).
    Windows PowerShell 5.1 is not used
    (`SECURITY.md`,
    section `Boundary`).
  - It needs Windows 10 / Server 2016 or newer for creation-time job enrollment
    (`CHANGELOG.md:29-31`).
  - It changes host state during each execution:
    AppContainer profile creation
    (`src/platform/windows_security.rs:122-160`),
    ACL grants and restoration
    (`src/platform/windows.rs:125`,
    `src/platform/windows_security.rs:280-320,521-532`),
    workspace drive allocation and removal
    (`src/platform/windows.rs:395-467`),
    and a host-global named mutex
    (`src/platform/windows_security.rs:609-671`).
- Source size and quality:
  `wc -l` over the tracked `src` and `tests` Rust files reports 57 files and 19,735 lines in total.
  The Windows backend alone is 1,390 lines
  (`src/platform/windows.rs`),
  beside 1,133 lines of Windows security code
  (`src/platform/windows_security.rs`) and 932 lines of Windows shell rewriting
  (`src/platform/windows_shell.rs`);
  `src/lib.rs` is 753 lines.
  The job-object machinery is a small part of that surface.
  The crate uses Rust edition 2021,
  a pinned toolchain `1.97.1` (`rust-toolchain.toml`),
  `cargo fmt` and `cargo clippy --all-targets --locked -- -D warnings` in CI,
  `anyhow` error contexts on Windows calls,
  and `unsafe` confined to the platform modules.
  Tests cover argument quoting,
  path normalization,
  Windows shell JSON and quoting rewrites,
  and UTF-16 encoding
  (`src/platform/windows.rs:1119-1143`;
  `src/platform/windows_shell.rs:653-705`).
  No generated code or build script is present in the crate;
  `windows-sys` supplies generated FFI bindings.
- Outcome:
  even for a caller that only wants a job object,
  adopting this crate adds an async runtime,
  a PowerShell 7 child per command,
  AppContainer isolation,
  ACL and drive side effects,
  policy and audit machinery,
  and a 100 KiB captured-output ceiling.
  None of that matches a minimal job-object provider for the accepted worker design,
  and the crate cannot narrow its API to a plain current-process job or arbitrary-child wrapper.
  H5 is not met without a much larger change than the design's stated process model.

## E10 Tests, CI and mutation evidence

- Candidate and version:
  `a3s-sandbox` `0.3.0`.
- Claim and decision relevance:
  C7 looks at upstream tests of job creation,
  assignment and kill,
  Windows CI coverage,
  and release maintenance.
- Gate or overlay:
  tests and CI.
- Status:
  pass for Windows job/lifecycle test presence and CI wiring;
  limited to the crate's own PowerShell child,
  and no job-object fuzzing.
- Primary URL and section:
  repository `tests/windows_lifetime.rs`,
  `src/platform/windows_lifecycle_tests.rs`,
  `.github/workflows/ci.yml`,
  `src/policy/gate7_fuzz.rs`;
  GitHub Actions API runs;
  accessed 2026-12-20.
- Source ranges and excerpts:

```rust
// a3s-sandbox@b577739:tests/windows_lifetime.rs:107-109
#[tokio::test]
async fn job_descendants_stop_on_return_timeout_and_cancellation() {
    for mode in ["return", "timeout", "cancel"] {
```

```rust
// a3s-sandbox@b577739:tests/windows_lifetime.rs:146-148,162-169
#[tokio::test]
async fn killing_the_host_stops_the_root_and_descendant_without_rust_cleanup() {
    let mut tree = ProcessTree::new();
...
    assert!(owner.try_wait().unwrap().is_none());
    owner.start_kill().unwrap();
    let status = tokio::time::timeout(Duration::from_secs(2), owner.wait())
        .await
        .unwrap()
        .unwrap();
    assert!(!status.success());
    tree.assert_stopped().await;
```

```yaml
# a3s-sandbox@b577739:.github/workflows/ci.yml:95-108
- name: Verify the Windows host-death oracle
  if: runner.os == 'Windows'
  shell: pwsh
  run: |
    $path = Join-Path $PWD 'src/platform/windows.rs'
    $original = [IO.File]::ReadAllText($path)
    try {
      $mutated = $original.Replace('let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE', 'let mut flags = 0')
      if ($mutated -eq $original) { throw 'kill-on-close mutation did not apply' }
      [IO.File]::WriteAllText($path, $mutated)
      $PSNativeCommandUseErrorActionPreference = $false
      cargo test --test windows_lifetime --locked killing_the_host_stops_the_root_and_descendant_without_rust_cleanup -- --exact --nocapture 2>&1 | Tee-Object mutation.log
      if ($LASTEXITCODE -eq 0) { throw 'host-death oracle accepted missing kill-on-close' }
      if (-not (Select-String -Path mutation.log -SimpleMatch 'a sandbox process survived termination' -Quiet)) { throw 'mutation failed for an unrelated reason' }
```

- Tests inspected:
  `tests/windows_lifetime.rs` is gated to Windows
  (`#![cfg(all(test, windows))]`,
  line 1).
  Its `ProcessTree` starts a root PowerShell process,
  spawns a child PowerShell process,
  records both process ids in the workspace,
  and opens synchronization/termination handles
  (`tests/windows_lifetime.rs:30-77`).
  `assert_stopped` waits for both handles and panics with `a sandbox process survived termination` on timeout
  (`tests/windows_lifetime.rs:79-95`).
  The first test covers normal return,
  30-second timeout and tokio task abort.
  The second kills the CLI process hosting the job and expects both root and descendant to stop within two seconds.
  `src/platform/windows_lifecycle_tests.rs:24-35` adds `create_process_returns_already_contained_before_resume`,
  which calls `native_sandbox.exec_command` and relies on the test-only
  `IsProcessInJob` hook at `src/platform/windows.rs:624-625`.
  Windows unit tests cover command-line quoting,
  path prefix removal,
  per-workspace execution gates
  (`src/platform/windows.rs:1119-1143`),
  PowerShell command preprocessing and UTF-16 round trip
  (`src/platform/windows_shell.rs:653-705`),
  AppContainer named-pipe DACL and execution-alias handling
  (`src/platform/windows_security.rs:1077-1130`),
  and ACL mutation ownership tests
  (`src/platform/windows_acl_tests.rs`).
- CI inspected:
  `.github/workflows/ci.yml:18-20` runs a matrix on `ubuntu-latest`,
  `macos-14` and `windows-latest`.
  It runs `cargo fmt`,
  `cargo clippy --all-targets --locked -- -D warnings`,
  a Windows ACL restoration test,
  the full suite on Windows with `--test-threads=1`
  (lines 72-80),
  and the Windows host-death mutation oracle
  (lines 95-113),
  which replaces `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` with `0` and requires
  the host-death test to fail with the exact `a sandbox process survived termination` message.
  It also builds release binaries and uploads attestation and test logs
  (lines 126 onward).
  `gh api` for the release source commit `0f2bb18dc4f1` run `39087183495` reports every OS job succeeded.
  For the later clone `HEAD` `b57773944555`,
  run `39176750644` reports Linux and Windows jobs succeeded and the macOS job
  failed in the `Test Go SDK protocol` step;
  that failing step is the Go SDK test,
  not the Rust Windows job path.
- Fuzzing and mutation evidence:
  an `rg` search for `fuzz`,
  `mutant`,
  `proptest`,
  `quickcheck` and `mutation` found the CONNECT mediation corpus in `src/policy/gate7_fuzz.rs`
  and the Windows kill-on-close mutation step in CI.
  `src/policy/gate7_fuzz.rs:1-3` says it is a deterministic corpus and does not replace libFuzzer.
  No fuzz target,
  coverage report or mutation framework was found for Windows job creation,
  assignment or kill beyond the CI mutation oracle.
- Outcome:
  the upstream tests exercise the crate's own PowerShell child tree and host-death kill-on-close path on Windows CI,
  with a mutation check on the kill-on-close flag;
  they do not test the worker or caller being inside the job,
  because the API does not provide that.

## E11 Maintenance audit

- Candidate and version:
  `a3s-sandbox` `0.3.0` and repository `A3S-Lab/Sandbox`.
- Claim and decision relevance:
  C7 asks for maintainer responsiveness,
  release recency,
  maintainer concentration and abandonment signals.
- Gate or overlay:
  maintenance.
- Status:
  short single-maintainer history with recent release and no recent activity;
  maintenance concern,
  not a hard-gate failure.
- Primary URL and section:
  GitHub API reads for repository metadata,
  releases,
  tags,
  issues (`state=all`),
  pull requests and reviews,
  commits,
  contributors,
  security advisories and Actions runs;
  accessed 2026-12-20.
- Repository and releases:
  repository created 2026-09-01T13:59:44Z,
  not archived,
  default branch `main`,
  pushed 2026-10-18T23:29:45Z,
  licence detector `MIT`,
  2 stars,
  0 forks,
  0 subscribers,
  `open_issues_count: 0`.
  GitHub releases returned v0.1.3,
  v0.1.4,
  v0.2.0 and v0.3.0,
  published between 2026-09-16 and 2026-10-18.
  crates.io returned versions 0.1.0 through 0.1.4,
  0.2.0 through 0.2.3 and 0.3.0,
  with the latest 0.3.0 published 2026-10-18T01:53:54Z.
  The latest commit in the clone is dated 2026-10-18T01:58:02Z;
  no commit after that date was returned.
- Issues:
  `gh api 'repos/A3S-Lab/Sandbox/issues?state=all&per_page=100'` returned only pull-request records,
  with no issue records,
  and the security advisories endpoint returned an empty list.
  There are no stale unanswered bugs or security reports in the tracker;
  the repository also had no public issue history to inspect.
- Pull requests:
  the API returned three pull requests in total,
  and all were inspected together with their review endpoints.
  Every one was opened by `ZhiXiao-Lin` and merged by `ZhiXiao-Lin`.
  All had no reviews,
  no review comments and no conversation comments.
  PR 3,
  `Export PowerShell 7 for Windows host commands`,
  opened 2026-09-21T13:51:23Z and merged 2026-09-21T14:12:14Z
  (one commit,
  11 additions,
  3 files).
  PR 2,
  `fix(linux): musl-compatible setrlimit resource type (0.1.4)`,
  opened 2026-09-16T13:22:49Z and merged 2026-09-16T14:20:33Z
  (3 commits,
  18 additions,
  3 files).
  PR 1,
  `Gate 7 release candidate: mediation + assurance + evidence package`,
  opened 2026-09-15T15:37:39Z and merged 2026-09-16T00:01:10Z
  (13 commits,
  9,195 additions,
  53 files);
  its body left the Windows CI,
  Linux CI and independent review checkboxes unticked at opening.
  No external contributor pull request or independent reviewer approval was recorded.
- Commits and maintainer concentration:
  the commits API returned 97 commits.
  Grouped by linked login and commit author name:
  46 `ZhiXiao-Lin` / `Roy Lin`,
  32 `hikejs` / `RoyLin`,
  and 19 with no linked login and author `roylin`.
  The contributors endpoint lists `ZhiXiao-Lin` with 46 contributions and `hikejs` with 32.
  All returned commits are by these maintainer identities;
  no external contributor commit appears.
- Release and support classification:
  active release activity from 2026-09-01 to 2026-10-18,
  then no visible commits or releases in the roughly two months before the access date.
  The repository is very young,
  has one maintainer group,
  no public issue history and self-merged pull requests with no recorded review.
  No abandonment statement or deprecation note was found;
  the latest release is 0.3.0 and its checked-in README,
  threat model and release notes describe ongoing qualification work.
  This is a maintenance weakness and a low external-support signal.
- Outcome:
  maintenance is recorded as short,
  single-maintainer and inactive for about two months after 2026-10-18,
  with self-merged pull requests and no issue history.
  Maintenance is not a screening hard gate in the governing skill and is not the reason for this candidate's exit.

## Hard-gate findings and outcome

- Category fit:
  pass.
  It is an inspectable Rust library crate,
  `a3s_sandbox`,
  and a Rust program can depend on it.
- Licence:
  pass at the root,
  MIT;
  the lockfile has an MPL-2.0 file-level dependency (`option-ext` `0.2.0`) noted for review,
  and no AGPL-only or GPL-only package.
- Provenance and inspectability:
  pass.
  Source is public and matches the published crate checksum;
  release artifacts are mapped to source commit `0f2bb18dc4f16a1ebe12bc282db5c1499ad5fe05`
  through the tag and release metadata;
  no prebuilt artifact is needed for library use.
- Required platform:
  pass as a category claim.
  Windows x86-64 is a supported target with Windows CI and a PowerShell 7 requirement.
- Security boundary:
  inspectable and present for its own child sandbox:
  AppContainer plus kill-on-close job with creation-time enrollment.
- H1:
  **fail**.
  The crate does not place the worker or the worker's own descendants in its job;
  it does not watch the prompt pipe,
  and the job handle lives in the worker,
  not in the PowerShell shell host.
  If the worker stays alive after the shell exits or is killed,
  this crate's job remains held by the worker.
  Its own capability declaration marks `host_exit_cleanup` false on Windows,
  and its release notes say Windows host-exit admission remains unavailable.
  The checked-in host-death test proves kill-on-close for the crate's spawned
  PowerShell tree when the crate's own host process dies,
  not containment of the worker or cleanup driven by the shell.
- H2:
  **fail**.
  The worker is never assigned to any job.
  The crate creates a separate job per `execute` call and attaches only the
  PowerShell 7 child to it through `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
  It exposes no current-process assignment or arbitrary-child containment,
  and the worker's direct children such as `git` are outside the job unless
  routed through the crate's PowerShell sandbox.
  The requirement is one job holding the worker and every process it starts.
- H3:
  not the deciding failure.
  The crate itself stores no process id in the shell and does not change shell job control,
  but its per-call child job does not satisfy the worker membership in H2.
- H4:
  pass at the root and provenance level,
  with the transitive MPL-2.0 entry noted for review.
- H5:
  not met.
  It does not implement the accepted prompt cycle where the worker itself is held by a job.
  Using it would add a tokio async runtime,
  a PowerShell 7 child per command,
  AppContainer isolation,
  workspace ACL and temporary drive changes,
  policy and audit machinery,
  and a 100 KiB output cap.
  That is a larger shell and process change than the design's stated prompt worker,
  and it is not a minimal job-object provider.

**Outcome:
exit before finalist validation on hard-constraint failures H1 and H2,
with H5 fit also unmet.**
The category and library-availability gate pass,
and this is not a product-category mismatch;
it is a hard-constraint failure under the governing skill.
It is not hard-gate confirmed,
does not become a finalist,
and receives no score,
ranking or recommendation in this record.

## Evidence limits and what was not done

- No candidate code was built,
  linked,
  loaded,
  tested or executed,
  and no Windows or other guest was started.
  Every behaviour claim rests on cited source or checked-in tests and CI,
  not on a runtime invocation.
- The Windows backend,
  library API,
  lifecycle and capability code,
  tests,
  CI,
  README,
  threat model,
  changelog and release notes were read.
  The other platform backends,
  policy modules,
  network mediators and observability code were not read line by line;
  no decisive claim depends on them.
- Dependency data comes from the committed and published `Cargo.lock`
  and crates.io licence fields;
  no Cargo resolution or build was run,
  so the exact Windows compile graph was not computed and the direct
  dependencies were not compared with this repository's Rust catalog.
- The MPL-2.0 obligation on `option-ext` `0.2.0` was not legally reviewed.
- Release signatures,
  Sigstore attestations,
  SBOM and release logs were listed from the GitHub release API but not downloaded or verified.
- The maintenance sample covers the repository's whole short history:
  the issues endpoint returned none,
  and all pull requests and the returned commit set were inspected.
  No public issue support signal exists to assess beyond that.
- No second-vendor or second-agent review checked this record.
  The record is unapproved and non-final,
  and only the project declares work complete (rule `SGO`).
