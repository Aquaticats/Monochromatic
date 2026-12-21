# Targeted evidence: sandboxrs-windows 0.1.1

Status:
agent-written during the targeted source evidence run for
`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`;
read-only against the candidate (nothing was installed,
built,
tested or run);
unapproved and non-final.
The writing run did the source,
registry and issue-tracker reads recorded below;
no second agent reviewed this file.
The project decides completion (rule `SGO`).

This file records targeted evidence on one candidate for the vet report
`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`
and the design `doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`.
It records no score,
no ranking and no recommendation,
and it does not edit the vet report.

## Purpose and scope

The vet report lists hard constraints H1 to H5 and asks each serious alternative
for targeted source evidence before deciding whether it is hard-gate confirmed
and becomes a finalist.
This file answers that for `sandboxrs-windows` `0.1.1` only:
its licence and dependency surface,
the source paths that create and configure a Windows job object,
whether it can contain the caller or only children it starts,
provenance,
tests and CI,
the maintenance sample,
and whether a Rust program can depend on it as a library.
Every claim below cites the upstream path and line,
a crates.io or GitHub API response,
or a command and its output.
No behaviour in this file was measured at runtime.

## Candidate identity and access

Candidate:
`sandboxrs-windows` `0.1.1`.
Repository:
`TarunKurella/sandboxrs-windows` at [candidate-repo][].
Tag:
`v0.1.1`,
an annotated tag object `7b0b27b3c1ab299b768596cb2ecd956220108107`
pointing at commit `81e14e5567fab1b88236e0b89c6741e8aa5f8f58`,
dated `2026-08-11T10:42:40+05:30`
(`2026-08-11T05:12:40Z`),
subject `Correct AppContainer pipe endpoint direction`.
The GitHub tags API returned the same commit for `v0.1.1`
and no other tag.
Access date for every URL and API query below:
2026-12-20.

Published crate:
[sandboxrs-windows 0.1.1 on crates.io][],
published `2026-08-11T05:17:05.325775Z` by `TarunKurella`,
licence `MIT`,
`rust-version = "1.90"`,
checksum `ac9782a67702598bcc4bd89a7fda90598a31096d479e142a57e0a69031f2aaf1`,
crate size `58398`.
Crates.io also lists `0.1.0`,
published `2026-08-08T15:14:02.211393Z` by `TarunKurella`,
not yanked.
Repository metadata from `gh api repos/TarunKurella/sandboxrs-windows`:
created `2026-08-08T10:53:41Z`,
not archived,
default branch `main`,
public,
`4` stars,
`0` forks,
`0` open issues,
pushed `2026-08-11T05:17:29Z`,
licence detector `MIT`.

The shallow clone was made with:

```console
gh repo clone TarunKurella/sandboxrs-windows <scratch>/sandboxrs-windows -- --depth 1
```

The published archive was downloaded read-only with:

```console
curl --fail --silent --show-error --location --user-agent monochromatic-vet \
  --output <scratch>/crate-archive/sandboxrs-windows-0.1.1.crate \
  https://static.crates.io/crates/sandboxrs-windows/sandboxrs-windows-0.1.1.crate
```

`sha256sum` of the downloaded archive was `ac9782a67702598bcc4bd89a7fda90598a31096d479e142a57e0a69031f2aaf1`,
matching the crates.io version checksum.
Extraction and `diff -qr` compared the archive's source tree with the clone:
every file under `src/` and `README.md`,
`LICENSE` and `CHANGELOG.md` matched,
and the archive's `Cargo.toml.orig` was byte-identical to the repository `Cargo.toml`
(SHA-256 `212e2f748a36a851784563b925b3cceb97fe2a06fca41394be93026c68dba309`).
The archive's normalized `Cargo.toml` adds Cargo's `build = false`
and explicit generated binary targets,
and the archive contains a generated `Cargo.lock` that the repository ignores
(`.gitignore:2`).
The archive source files used below carry these SHA-256 values:

- `src/job.rs`:
  `0a6d71a146a269a3116400a8279a61d35116f6a2cd04fb67e128cfe768749439`.
- `src/lib.rs`:
  `9bdb6572546ae4b40f93a569575e35764a7bc2a2e8082430ca91c929503e5a95`.
- `src/backend/appcontainer/spawn.rs`:
  `48ab61ef0d1417f16cd71082dc2d4e3d82d4ee98845e09ae8b67edab7a8e79f5`.
- `src/backend/modern/spawn.rs`:
  `1db9301239ed978a5669eb0e2ba6611aabe485a56dd18dffde4239ab1e885c61`.
- `Cargo.toml`:
  `212e2f748a36a851784563b925b3cceb97fe2a06fca41394be93026c68dba309`.
- `README.md`:
  `64edf74cf2ee921116e63b9a5991fe9af76012a7df7789d8769c89fc83ac129d`.
- `LICENSE`:
  `2d5551afa2f446eeb25364f285cf95b29d73a111e8a0ff3ca1d8037db6ea932e`.

A path written `sandboxrs-windows-0.1.1/Cargo.lock:line` below refers to the lock file inside the published archive,
reproducible from the download command above;
a path written `src/...:line` refers to the repository clone at commit `81e14e5567fab1b88236e0b89c6741e8aa5f8f58`.

## Environment and commands

All commands ran read-only on Linux 7.3.9-2-cachyos x86_64
with working directory `/home/user/Monochromatic` for registry,
GitHub and clone commands
and a scratch folder under `${HOME}/temp/agent` for the clone and archive.
No container or VM was used.
Environment boundaries:
no candidate code,
build,
test,
binary or lifecycle script was executed;
network access was limited to GitHub and crates.io reads;
the crates.io User-Agent was `monochromatic-vet`.
Every command below exited `0`;
elapsed time was not measured or recorded.

The evidence commands were:

- `gh repo clone TarunKurella/sandboxrs-windows <scratch>/sandboxrs-windows -- --depth 1`.
- `git -C <scratch>/sandboxrs-windows log -1 --format=fuller`,
  `git show-ref --tags`,
  `git cat-file -p refs/tags/v0.1.1`,
  `git ls-files`,
  and `nl -ba` and `rg -n` over the clone.
- `gh api repos/TarunKurella/sandboxrs-windows` and its `/commits`,
  `/branches`,
  `/tags`,
  `/releases`,
  `/issues?state=all&per_page=100`,
  `/pulls?state=all&per_page=100`,
  `/actions/workflows` and `/actions/runs` endpoints.
- `curl -sS -A 'monochromatic-vet' https://crates.io/api/v1/crates/sandboxrs-windows`
  and its `/0.1.1/dependencies` endpoint,
  plus crate and version metadata queries for its dependencies.
- `curl --fail --silent --show-error --location --user-agent monochromatic-vet`
  for the `.crate` archive,
  followed by `sha256sum`,
  `tar --extract --gzip`,
  `diff -qr` and `sha256sum`.
- `rg -n` searches for job API calls,
  tests,
  fuzz or mutation harnesses,
  and build scripts in the clone.

## How to read a record

Each record gives the fields the governing skill's
[evidence records section](../../../.agents/skills/choosing-technology/SKILL.md) asks for:
candidate and exact version,
claim and decision relevance,
gate or overlay,
status,
primary evidence with excerpt and access date,
corroboration or counterevidence when material,
and outcome.
Status words are `pass`,
`fail`,
`open`,
`recorded` or `not applicable`.
`Open` means this read-only run could not settle it.
No criterion weight,
rating,
score effect or sensitivity range applies because this file records no score.

## Source and gate records

### E01 Licence and required source

Candidate and version:
`sandboxrs-windows` `0.1.1` at commit `81e14e5567fab1b88236e0b89c6741e8aa5f8f58`.
Claim:
the crate is MIT licensed,
its source is public and inspectable,
and its repository and published crate are available.
Decision relevance:
hard constraint H4 and the skill's licence and inspectable-source gates.
Gate:
licence,
source availability,
inspectability.
Status:
pass.

Primary URL and access date:
[candidate-repo][],
`https://crates.io/crates/sandboxrs-windows/0.1.1`,
accessed 2026-12-20.

Source excerpt:

```toml
# sandboxrs-windows@81e14e5567fab1b88236e0b89c6741e8aa5f8f58:Cargo.toml:1-10
[package]
name = "sandboxrs-windows"
version = "0.1.1"
edition = "2021"
rust-version = "1.90"
description = "No-admin Windows process sandbox library with a std::process::Command-like API"
license = "MIT"
documentation = "https://docs.rs/sandboxrs-windows"
```

`LICENSE:1-5` is the MIT licence with `Copyright (c) 2026 sandboxrs-windows contributors`.
The crates.io version metadata also reports `license: "MIT"` for both published versions,
and GitHub repository metadata reports `license.spdx_id = "MIT"`.

Outcome:
pass.
The source is inspectable at the recorded commit,
and the archive checksum and source comparison in the next record map the published artifact to that source.

### E02 Published artifact provenance and source mapping

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the published crate archive maps to the recorded tag and commit,
and its source is byte-identical to the repository at that commit.
Decision relevance:
hard constraint H4 and the skill's native,
prebuilt and build-provenance gates.
Gate:
provenance and inspectability.
Status:
pass,
with the release-metadata observations in E09.

Primary URL and access date:
`https://static.crates.io/crates/sandboxrs-windows/sandboxrs-windows-0.1.1.crate`
and [candidate-repo][],
accessed 2026-12-20.

The downloaded archive SHA-256 is `ac9782a67702598bcc4bd89a7fda90598a31096d479e142a57e0a69031f2aaf1`,
equal to the crates.io `0.1.1` version checksum.
`tar --extract --gzip` produced `sandboxrs-windows-0.1.1/` with `Cargo.toml`,
`Cargo.toml.orig`,
`Cargo.lock`,
the same `src/` tree,
`README.md`,
`LICENSE`,
`CHANGELOG.md` and documentation assets.
`diff -qr` between the clone `src/` and archive `src/` printed no differences;
`diff -q` matched `README.md`,
`LICENSE` and `CHANGELOG.md`;
`sha256sum` matched `Cargo.toml` with archive `Cargo.toml.orig`.
The archive's normalized `Cargo.toml` sets `build = false`,
`autolib = false` and `autobins = false`,
and lists `sandboxrs`,
`sandboxrs-eval` and `sandboxrs-test-attacker` as explicit binaries;
Cargo discovered the same `src/bin/` targets in the repository.
No precompiled binary,
DLL or generated Rust source appears in the repository tracked tree;
the only committed non-Rust assets are SVG diagrams,
JSON eval reports and the FlatBuffers schema `schemas/SandboxSpec.fbs`.

Outcome:
pass.
The published source corresponds to the recorded commit,
and no unknown prebuilt artifact is involved.

### E03 Direct dependency surface and build-time inputs

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the library has a small direct dependency list,
with no optional dependencies and no build script in the candidate itself,
but it brings Windows binding crates and serialization crates
and two crate binaries.
Decision relevance:
hard constraint H4,
criterion C5 dependency surface,
and the native and high-trust overlays.
Gate:
license,
dependency surface,
native boundary.
Status:
recorded,
with a dependency-surface concern.

Primary URL and access date:
`https://crates.io/api/v1/crates/sandboxrs-windows/0.1.1/dependencies`
and `Cargo.toml`,
accessed 2026-12-20.

Source excerpt:

```toml
# sandboxrs-windows@81e14e5567fab1b88236e0b89c6741e8aa5f8f58:Cargo.toml:30-61
[lib]
name = "sandboxrs_windows"
path = "src/lib.rs"

[[bin]]
name = "sandboxrs"
path = "src/bin/sandboxrs.rs"

[[bin]]
name = "sandboxrs-test-attacker"
path = "src/bin/sandboxrs-test-attacker.rs"

[dependencies]
flatbuffers = "24"
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[target.'cfg(windows)'.dependencies]
rappct = "0.13.3"
windows-sys = { version = "0.59", features = [
  "Win32_Foundation",
  "Win32_Security",
  "Win32_Security_Authorization",
  "Win32_Storage_FileSystem",
  "Win32_System_Console",
  "Win32_System_Environment",
  "Win32_System_IO",
  "Win32_System_JobObjects",
  "Win32_System_LibraryLoader",
  "Win32_System_Pipes",
  "Win32_System_Threading",
] }
```

The crates.io dependency endpoint confirms all five are normal,
non-optional dependencies;
`windows-sys` and `rappct` target `cfg(windows)`,
and `serde` enables `derive`.
The direct dependency metadata read on 2026-12-20 was:

- `flatbuffers` `24.12.23`,
  licence `Apache-2.0`,
  published by `dbaileychess`,
  repository `google/flatbuffers`.
- `serde` `1.0.229` in the published lock,
  licence `MIT OR Apache-2.0`,
  published by `dtolnay`,
  repository `serde-rs/serde`.
- `serde_json` `1.0.151` in the published lock,
  licence `MIT OR Apache-2.0`,
  published by `dtolnay`,
  repository `serde-rs/json`.
- `rappct` `0.13.3`,
  licence `MIT`,
  published by `cpjet64`,
  repository `cpjet64/rappct`.
- `windows-sys` `0.59.0`,
  licence `MIT OR Apache-2.0`,
  published by `kennykerr`,
  repository `microsoft/windows-rs`.

No direct dependency shares the candidate's publisher or repository owner in the registry metadata read.
The repository tracks no `build.rs`
(`git ls-files` shows none),
and the published normalized manifest sets `build = false`.
The candidate itself declares no proc-macro crate;
`serde` with `derive` brings `serde_derive` into the lock,
and `rappct` brings `thiserror` and its derive crate.
The published package includes three binary targets,
including `sandboxrs-eval`,
while a library consumer links the `[lib]` target.

Outcome:
recorded.
The licence surface of the direct dependencies is permissive,
while the dependency surface is larger than the job-object code:
it includes a sandbox library,
a FlatBuffers runtime,
serde,
serde_json and Windows bindings,
plus two crate binaries.

### E04 Transitive dependency closure from the published lock

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the published lock resolves a transitive tree of 34 packages,
all with permissive licences,
including Windows bindings through two generations,
proc-macro crates and a build dependency for `flatbuffers`.
Decision relevance:
hard constraints H4,
criterion C5,
and the native and generated-code overlays.
Gate:
dependency surface,
licence,
build provenance.
Status:
recorded,
with a surface and stale-binding concern.

Primary URL and access date:
the `Cargo.lock` inside the published `sandboxrs-windows-0.1.1.crate`
and crates.io version metadata,
accessed 2026-12-20.
The repository `.gitignore:2` ignores `Cargo.lock`,
so this lock is the publish-time dependency resolution shipped with the crate,
not a tracked repository lock.
The lock records:

- `flatbuffers` `24.12.23`
  (`sandboxrs-windows-0.1.1/Cargo.lock:12-20`) with `bitflags` `1.3.2` and build dependency `rustc_version` `0.4.1`,
  which depends on `semver` `1.0.28`.
- `serde` `1.0.229`
  (`sandboxrs-windows-0.1.1/Cargo.lock:88-116`) with `serde_core` `1.0.229` and `serde_derive` `1.0.229`;
  the proc-macro chain uses `proc-macro2` `1.0.107`,
  `quote` `1.0.47`,
  `syn` `3.0.3` and `unicode-ident` `1.0.24`.
- `serde_json` `1.0.151`
  (`sandboxrs-windows-0.1.1/Cargo.lock:118-129`) with `itoa` `1.0.18`,
  `memchr` `2.8.3`,
  `serde`,
  `serde_core` and `zmij` `1.0.23`.
- `rappct` `0.13.3`
  (`sandboxrs-windows-0.1.1/Cargo.lock:52-60`) with `thiserror` `2.0.20`
  (`thiserror-impl` uses `proc-macro2`,
  `quote` and `syn` `2.0.119`) and `windows` `0.62.2`;
  `windows` pulls `windows-collections` `0.3.2`,
  `windows-core` `0.62.2`,
  `windows-future` `0.3.2` and `windows-numerics` `0.3.1`;
  `windows-core` also pulls `windows-implement` `0.60.2`,
  `windows-interface` `0.59.3`,
  `windows-link` `0.2.1`,
  `windows-result` `0.4.1` and `windows-strings` `0.5.1`.
- `windows-sys` `0.59.0`
  (`sandboxrs-windows-0.1.1/Cargo.lock:280-287`) with `windows-targets` `0.52.6`,
  which pulls the architecture target crates `windows_aarch64_gnullvm`,
  `windows_aarch64_msvc`,
  `windows_i686_gnu`,
  `windows_i686_gnullvm`,
  `windows_i686_msvc`,
  `windows_x86_64_gnu`,
  `windows_x86_64_gnullvm` and `windows_x86_64_msvc`,
  all `0.52.6`.

The licence fields returned by crates.io for those locked packages were MIT,
Apache-2.0,
MIT OR Apache-2.0,
Unlicense OR MIT for `memchr`,
and `(MIT OR Apache-2.0) AND Unicode-3.0` for `unicode-ident`;
no copyleft licence appears in the lock.
The repository Rust catalog has `serde = ">=1.0.230"` and `serde_json = ">=1.0.157"` at `rust-catalog.toml:129-130`,
`windows = ">=0.101.0"` at `rust-catalog.toml:163`
and no `windows-sys` entry;
`package/async-prompt/cli/Cargo.lock` holds `windows-sys` `0.101.0`
and `0.61.2`,
not `0.59.0`.
The crates.io dependency record for `flatbuffers` `24.12.23` lists `rustc_version` as a build dependency,
so the dependency tree has a build-time dependency even though the candidate itself has no build script.

Outcome:
recorded.
All locked licences are permissive.
The transitive surface adds a second Windows binding generation
(`windows` `0.62.2` through `rappct` and `windows-sys` `0.59.0`),
proc-macro crates and a FlatBuffers build dependency,
which are concerns for C5 and build provenance
but not a licence failure.
This closure was read from the published lock,
not recomputed by Cargo;
a fresh resolution under the manifest's semver ranges could pick newer versions within those ranges.

### E05 Job creation, kill-on-close, assignment and shutdown

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the crate creates an unnamed Windows job object,
always sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
assigns a supplied process handle to it,
can terminate the job,
and closes the handle on drop.
Decision relevance:
hard constraints H1 and H2,
criterion C1,
and the job-object requirement.
Gate:
hard constraint H2,
job mechanics.
Status:
pass for job mechanics;
the containment boundary is decided in E07.

Primary URL and access date:
[candidate-repo][],
`src/job.rs`,
accessed 2026-12-20.

Source excerpt:

```rust
// sandboxrs-windows@81e14e5567fab1b88236e0b89c6741e8aa5f8f58:src/job.rs:22-44
    pub(crate) fn new(limits: ResourceLimits) -> Result<Self, SandboxError> {
        // SAFETY: A null name creates an unnamed job in the caller's job
        // hierarchy; no name, object security, or NT path is involved.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(SandboxError::Io(io::Error::last_os_error()));
        }

        let job = Self { handle };
        job.apply_limits(limits)?;
        Ok(job)
    }

    pub(crate) fn assign_raw(&self, process_handle: HANDLE) -> Result<(), SandboxError> {
        // SAFETY: `process_handle` must be a live process handle supplied by
        // the caller, and the job handle remains valid for the lifetime of
        // `self`.
        let ok = unsafe { AssignProcessToJobObject(self.handle, process_handle) };
        if ok == 0 {
            return Err(SandboxError::Io(io::Error::last_os_error()));
        }
        Ok(())
    }
```

```rust
// sandboxrs-windows@81e14e5567fab1b88236e0b89c6741e8aa5f8f58:src/job.rs:57-96
    fn apply_limits(&self, limits: ResourceLimits) -> Result<(), SandboxError> {
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

        if let Some(count) = limits.max_processes {
            info.BasicLimitInformation.ActiveProcessLimit = count;
            info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
        }

        if let Some(bytes) = limits.max_memory {
            #[cfg(target_pointer_width = "64")]
            {
                info.ProcessMemoryLimit = bytes as usize;
                info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
            }
            #[cfg(target_pointer_width = "32")]
            {
                let _ = bytes;
                // 32-bit jobs cannot represent 64-bit memory limits faithfully.
                return Err(SandboxError::UnsupportedPolicy {
                    backend: crate::BackendKind::WindowsSandboxApi,
                    feature: "max_memory on 32-bit Windows",
                });
            }
        }

        // SAFETY: `info` is fully initialized and the length matches the
        // `JobObjectExtendedLimitInformation` structure.
        let ok = unsafe {
            SetInformationJobObject(
                self.handle,
                JobObjectExtendedLimitInformation,
                (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<core::ffi::c_void>(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            return Err(SandboxError::Io(io::Error::last_os_error()));
        }
        Ok(())
    }
```

`src/job.rs:47-54` calls `TerminateJobObject(self.handle, 1)`,
and `src/job.rs:100-108` closes the job handle with `CloseHandle` in `Drop`.
`src/child.rs:247-265` calls `job.terminate()` in `Drop for SandboxChild`
before closing the process and thread handles;
the job handle itself closes when its `Job` field drops.
The optional process-count and process-memory limits
are only added when the builder sets `max_processes` or `max_memory`;
kill-on-close is unconditional.

Outcome:
pass for creating a kill-on-close job,
assigning a child process handle,
terminating it and closing it.

### E06 Where the job is attached and when the child resumes

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
in both backends the crate creates the child suspended,
creates a new job,
assigns that child's process handle before resuming the child's main thread,
and cancels and reaps the child if job assignment fails.
Decision relevance:
hard constraints H1 and H2,
criterion C1,
and the spawn-to-assignment race for a spawned child.
Gate:
H1 and H2 child containment.
Status:
pass for children it spawns;
the caller boundary is decided in E07.

Primary URL and access date:
[candidate-repo][],
`src/backend/appcontainer/spawn.rs` and `src/backend/modern/spawn.rs`,
accessed 2026-12-20.

Source excerpt:

```rust
// sandboxrs-windows@81e14e5567fab1b88236e0b89c6741e8aa5f8f58:src/backend/appcontainer/spawn.rs:353-419
    let mut process_information: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    let creation_flags = EXTENDED_STARTUPINFO_PRESENT
        | CREATE_SUSPENDED
        | CREATE_NO_WINDOW
        | if env_block.is_some() {
            CREATE_UNICODE_ENVIRONMENT
        } else {
            0
        };
    // ...
    let job = Job::new(limits).map_err(|err| {
        terminate_and_reap(process_information.hProcess, process_information.hThread);
        err
    })?;
    if let Err(err) = job.assign_raw(process_information.hProcess) {
        let error = unsafe { GetLastError() };
        terminate_and_reap(process_information.hProcess, process_information.hThread);
        return Err(SandboxError::ProcessCreationFailed {
            backend: BackendKind::AppContainer,
            win32_code: Some(error),
            message: format!("job assignment failed: {err}"),
        });
    }
    // SAFETY: `hThread` is the just-created main thread handle; ResumeThread
    // only adjusts its suspend count.
    let resumed = unsafe { ResumeThread(process_information.hThread) };
```

The same sequence appears in the experimental backend:

```rust
// sandboxrs-windows@81e14e5567fab1b88236e0b89c6741e8aa5f8f58:src/backend/modern/spawn.rs:127-134,186-209
    let mut creation_flags = CREATE_SUSPENDED
        | CREATE_NO_WINDOW
        | if environment.is_some() {
            CREATE_UNICODE_ENVIRONMENT
        } else {
            0
        };
    // ...
    let job = Job::new(limits).map_err(|err| {
        terminate_and_reap(process_information.hProcess, process_information.hThread);
        err
    })?;

    // SAFETY: `process_information.hProcess` is a live process handle owned by
    // this function until ownership transfers to `SpawnedProcess`; the job
    // handle remains valid for the lifetime of `job`.
    if let Err(_) = job.assign_raw(process_information.hProcess) {
        let error = unsafe { GetLastError() };
        terminate_and_reap(process_information.hProcess, process_information.hThread);
        return Err(SandboxError::ProcessCreationFailed {
            backend: BackendKind::WindowsSandboxApi,
            win32_code: Some(error),
            message: format!(
                "process could not be assigned to the lifecycle job: {}",
                describe_win32_error(error)
            ),
        });
    }

    // SAFETY: `hThread` is the just-created main thread handle; ResumeThread
    // only adjusts its suspend count.
    let resumed = unsafe { ResumeThread(process_information.hThread) };
```

The AppContainer path launches with `CreateProcessW` at `src/backend/appcontainer/spawn.rs:365-382`
and passes `CREATE_SUSPENDED` at lines 354 to 361.
The modern path calls `Experimental_CreateProcessInSandbox` at `src/backend/modern/spawn.rs:143-161`
with the same suspended flag.
`AssignProcessToJobObject` appears only in `src/job.rs:39`,
called through `assign_raw` at those two spawn sites.
A search of the library source for `BREAKAWAY`,
`PROC_THREAD_ATTRIBUTE_JOB_LIST`,
`CreateJobObject`,
`AssignProcessToJobObject` and `KILL_ON_JOB_CLOSE` found no other job path.
No breakaway limit is set,
so descendants join the child's job by default.
`docs/API.md:74-79` states that each child is placed in a job before its main thread resumes and that kill,
drop and timeout terminate the descendant tree.

Outcome:
pass for containing a spawned child and its descendants,
including closing the child's own create-to-assignment race.
It does not address the caller process,
as E07 records.

### E07 Containment boundary: children only and one job per spawn

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the crate cannot put the calling process into its job.
It only assigns child processes it creates,
and it creates a separate private job for each spawned child.
Decision relevance:
hard constraint H2,
the decisive constraint for this task,
and H1 as a job-owned worker guarantee.
Gate:
H2 and worker containment.
Status:
fail for H2 under the stated worker use.

Primary URL and access date:
[candidate-repo][],
`src/lib.rs`,
`src/child.rs`,
`src/command.rs`,
`src/job.rs`,
`src/backend/appcontainer/spawn.rs`,
`src/backend/modern/spawn.rs`,
accessed 2026-12-20.

Evidence:

- `src/lib.rs:28-29` declares `#[cfg(windows)] mod job;` privately,
  and `src/lib.rs:33-38` exports only `SandboxBuilder`,
  `SandboxChild`,
  `SandboxCommand`,
  `SandboxError`,
  `SandboxOutput`,
  `Sandbox`,
  `BackendProbe` and `BackendProbeEntry`.
  No public type,
  function or handle exposes `Job` or an assign operation.
- `src/job.rs:17` declares `pub(crate) struct Job`,
  `src/job.rs:35` declares `pub(crate) fn assign_raw`,
  and `src/child.rs:26-27` keeps `job: Option<crate::job::Job>`
  as a private field of `SandboxChild`.
  The only job-creation calls are `src/backend/appcontainer/spawn.rs:404` and `src/backend/modern/spawn.rs:186`,
  both immediately after creating a new child.
- The only assignment calls are `src/backend/appcontainer/spawn.rs:408` and `src/backend/modern/spawn.rs:194`,
  both passing `process_information.hProcess`,
  the just-created child handle,
  not the caller.
- `GetCurrentProcess` appears only at `src/backend/appcontainer/spawn.rs:656`,
  inside `current_user_sid`,
  passed to `OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)`.
  It is not passed to `AssignProcessToJobObject`.
- `src/command.rs:103-110` spawns a new command through `backend::spawn`;
  each `SandboxCommand::spawn` call reaches a new `Job::new`
  and a new `SandboxChild`.
  Consequently,
  multiple child commands started by one worker own separate jobs,
  not one shared job.

The job handle is held by the worker through its `SandboxChild` values.
It is not held by the PowerShell hook,
and closing or killing the PowerShell host closes the shell's pipe,
not the job handle directly.
The worker's end,
and the eventual closure of its child job handles,
still depend on the design's pipe watcher and the worker exiting or dying.
The library does not put the worker into any job,
so closing the job object does not end the worker,
and the worker and every process it starts are not one job object.

Using this crate to contain the worker itself would require another process
to spawn the worker as a `SandboxCommand` child under a `Sandbox`,
which is a supervisor or re-exec process.
The brief states that the worker is a Rust program that runs no supervisor process of its own,
and the accepted design starts one worker per prompt directly from the PowerShell hook.
The crate has no assign-current-process call and no public job handle.

Outcome:
fail.
This is the decisive hard-gate failure:
H2 requires the worker and every process it starts to be one job object
that ends its processes when closed,
and `sandboxrs-windows` cannot contain the caller and creates one private job per spawned child instead.

### E08 What it adds beyond the job object

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
using the job object requires adopting the crate's full sandbox stack:
AppContainer profile and ACL setup via `rappct` or the experimental
Windows Sandbox API via `processmodel.dll` and FlatBuffers,
filesystem policy compilation,
live backend probes that launch child processes,
and a `Command`-like API.
It adds no async runtime,
and the library itself starts no supervisor process,
but containing the worker would require one.
Decision relevance:
hard constraint H5,
criterion C3 and C5,
and the high-trust,
native and multi-platform overlays.
Gate:
H5 and design fit.
Status:
recorded,
with a design-change and compatibility concern.

Primary URL and access date:
[candidate-repo][],
`src/sandbox.rs`,
`src/builder.rs`,
`src/backend/appcontainer/mod.rs`,
`src/backend/appcontainer/compile.rs`,
`src/backend/appcontainer/probe.rs`,
`src/backend/modern/ffi.rs`,
`src/backend/modern/spec.rs`,
`src/backend/modern/probe.rs`,
`README.md`,
accessed 2026-12-20.

The source shows these extra pieces beyond a job object:

- `Sandbox::builder` takes a workspace,
  read-only roots and read-write roots;
  `SandboxBuilder::build` compiles a `FilesystemPlan`,
  selects a backend with live probes,
  validates policy and generates a unique identity
  (`src/builder.rs:87-117`,
  `src/filesystem.rs:51-89`).
  The workspace is always read-write,
  and other paths are hidden unless granted.
- On the AppContainer backend,
  `build_state` creates an AppContainer profile through `rappct::AppContainerProfile::ensure`
  and applies ACL grants recursively through `rappct::acl::grant_to_package`
  (`src/backend/appcontainer/mod.rs:69-84`,
  `src/backend/appcontainer/compile.rs:27-45,65-93`).
  The profile is deleted best-effort on drop
  (`src/backend/appcontainer/mod.rs:28-34`).
- On the experimental backend,
  `ffi.rs` loads `processmodel.dll` from System32 and resolves `Experimental_CreateProcessInSandbox`
  (`src/backend/modern/ffi.rs:68-101`),
  and `spec.rs` serializes a FlatBuffer `SandboxSpec` with the `SBOX` identifier
  (`src/backend/modern/spec.rs:15-58`).
- `SandboxBuilder::build` probes backends by launching real child processes
  and checking outside-write denial:
  `src/backend/appcontainer/probe.rs:31-118` copies a helper and runs a sandboxed launch,
  and `src/backend/modern/probe.rs:32-96` launches `cmd /c exit 0` and a denied write.
  Probe results are cached for the process lifetime.
- There is no async runtime:
  the manifest and published lock contain no `tokio` or `futures` crate,
  `wait` sleeps in a `std::thread` loop of 25 ms
  (`src/child.rs:135-144`),
  and stream draining uses `std::thread::spawn`
  (`src/child.rs:177-184`).
- The library starts no supervisor process.
  Its public surface is a sandbox that spawns commands;
  to put the worker in a job,
  the caller would need a supervisor or re-exec process that spawns the worker
  as a `SandboxCommand` child,
  which adds a process the accepted design does not have.
- The crate's own README reports compatibility gaps and limits:
  `cmd.exe` and `python` need additional runtime grants and fail at process initialization on the evaluated VMs
  (`README.md:228-239`),
  and the eval is `an experimental benchmark, not a security certification`
  (`README.md:199-200`).
  The modern backend is described as experimental and feature-disabled on the
  public runners tested (`README.md:336-343`).

Outcome:
recorded.
The crate adds a sandbox and its filesystem authority boundary beyond the job object,
not an async runtime.
It cannot be used as a drop-in job object in the worker without also adopting
that sandbox,
and containing the worker itself would add a supervisor or re-exec process.
This is a design change under H5,
recorded for the owner,
not a silent fit;
the decisive exit remains H2 in E07.

### E09 Provenance and release metadata

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
source and crate provenance are publicly inspectable and match the recorded commit,
with shallow release metadata on GitHub.
Decision relevance:
hard constraint H4,
criterion C5,
and the maintenance audit.
Gate:
provenance.
Status:
pass for source mapping,
with release-metadata observations.

Primary URL and access date:
[candidate-repo][],
`https://crates.io/crates/sandboxrs-windows/0.1.1`,
accessed 2026-12-20.

Evidence:

- The clone at commit `81e14e5567fab1b88236e0b89c6741e8aa5f8f58` has tag `v0.1.1` as annotated tag object
  `7b0b27b3c1ab299b768596cb2ecd956220108107`,
  tagger `Codex <codex@localhost>`,
  pointing at the commit.
  The commit author and committer are both `Codex <codex@localhost>`,
  dated `2026-08-11T10:42:40+05:30`.
  The GitHub commit API reports author name `Codex`,
  with no linked GitHub user.
- GitHub commits API returned `40` commits from `2026-08-08T09:40:43Z` (`Scaffold sandboxrs-windows crate`)
  to `2026-08-11T05:12:40Z`
  (`Correct AppContainer pipe endpoint direction`),
  all authored by `Codex`.
- GitHub releases API returned no releases;
  tags API returned only `v0.1.1`.
  `CHANGELOG.md:37-39` links release tags `v0.1.0` and `v0.1.1`,
  but neither a GitHub release nor a `v0.1.0` tag was returned by the API.
- Crates.io has `0.1.0` and `0.1.1`,
  both published by `TarunKurella` and neither yanked;
  the `0.1.1` archive checksum matches the repository source comparison in E02.
- Repository metadata reports not archived,
  public,
  default branch `main`,
  `4` stars,
  `0` forks and `0` open issues.

Outcome:
pass for public source and artifact mapping.
The release history is a short automated burst:
two crates.io publishes in four days,
no GitHub release,
and only one tag.

### E10 Tests, fuzzing and mutation evidence

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
upstream has unit,
integration and eval coverage for child-tree containment and sandbox properties,
with several Windows backend tests ignored by default and run under `continue-on-error`;
no fuzz or mutation harness was found.
Decision relevance:
criterion C7,
and the tests and CI section of the skill.
Gate:
tests and CI.
Status:
recorded,
with limits.

Primary URL and access date:
[candidate-repo][],
`tests/`,
`src/bin/sandboxrs-eval.rs`,
`.github/workflows/windows.yml` and `.github/workflows/security-evals.yml`,
accessed 2026-12-20.

Test files and names read at the commit:

- `tests/children.rs:7-25`:
  `explicit_kill_terminates_descendants`,
  marked `#[ignore = "requires a working Windows backend (M0/M1)"]`.
  It spawns five descendant processes and calls `child.kill()`.
- `tests/timeout.rs:11-37`:
  `timeout_terminates_tree`,
  also ignored and requiring a working backend.
  It sets a 500 ms timeout and spawns three descendants.
- `tests/backend_contract.rs:9-73`:
  `workspace_read_write_and_reuse` and `outside_write_is_denied_for_root_child_grandchild`,
  both ignored and requiring a working backend.
  The second tests root,
  child and grandchild writes outside the workspace.
- `tests/reparse_points.rs:9-29`:
  `junction_escape_is_denied`,
  ignored and requiring a working backend.
- `tests/smoke.rs:7-16`:
  `cmd_echo_works`,
  ignored and requiring a working backend.
- `tests/filesystem.rs:5-29`:
  three non-ignored tests for backend names and relative or parent workspace rejection.
- Unit tests:
  `src/builder.rs:134-141` tests identity uniqueness;
  `src/filesystem.rs:228-259` tests path normalization,
  overlap and conflicting rules;
  `src/backend/modern/spec.rs:80-105` has two `cfg(windows)` tests for the
  FlatBuffers `SBOX` identifier and probe policy.
- `src/bin/sandboxrs-eval.rs:1216-1373` defines `job_breakaway_suite`,
  which tests detached,
  breakaway and suspended-resume children cannot outlive sandbox teardown;
  `resource_suite` at lines 1376 onward tests process-count and memory boundaries.
  The committed eval results JSON files are upstream artifacts,
  not runs made by this file.

A search for `fuzz`,
`mutant`,
`mutation`,
`proptest` and `quickcheck` across `src`,
`tests` and `.github/workflows` found no harness.
No test assigns the caller or current process to a job;
the tests exercise spawned child processes only.

Outcome:
recorded.
The upstream tests cover spawned child trees,
timeouts,
explicit kill and sandbox boundaries,
but many are ignored by default and the job-object tests do not cover caller containment,
which the API cannot express.

### E11 CI workflows and observed runs

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
upstream CI runs Windows builds,
tests and a standard-user sandbox eval,
with some jobs and steps marked `continue-on-error`;
the latest commit has successful `windows` and `security-evals` runs.
Decision relevance:
criterion C7,
and the CI and platform sections of the skill.
Gate:
CI and required platform.
Status:
pass for CI existence and Windows runner labels;
open for consumer-boundary validation.

Primary URL and access date:
[candidate-repo][],
`.github/workflows/windows.yml:1-34`,
`.github/workflows/security-evals.yml:1-65`,
and GitHub Actions API,
accessed 2026-12-20.

`windows.yml` defines:

- `build-test` on `windows-latest`:
  checkout,
  stable Rust,
  `cargo build --all-targets`,
  `cargo test --all-targets`,
  then `cargo test --all-targets -- --ignored --nocapture` with `continue-on-error: true`
  (`windows.yml:8-18`).
- `windows-11-arm` on `windows-11-arm`,
  with the whole job `continue-on-error: true`,
  the same build/test and ignored tests,
  plus a backend doctor step
  (`windows.yml:20-34`).

`security-evals.yml` runs on push to `main`,
pull requests and dispatch.
Its `appcontainer-standard-user` job uses a matrix of `windows-2025` and `windows-11-arm`,
creates a temporary standard user,
runs `sandboxrs-eval --backend appcontainer --require-standard-user`,
and exits with the eval code
(`security-evals.yml:7-50`).
Its `modern-api` job runs on `windows-11-arm` with `continue-on-error: true`
(`security-evals.yml:52-65`).

GitHub Actions API returned the latest runs created for commit `81e14e5567fa`:
`windows` push run `31461156439` is recorded `completed` `success`,
created `2026-08-11T05:17:30Z`,
with API `updated_at` `2026-12-13T18:31:54Z`;
`security-evals` push run `31460899369` is recorded `completed` `success`,
created `2026-08-11T05:12:44Z`,
with API `updated_at` `2026-12-13T18:31:25Z`.
Earlier `security-evals` runs on commits `43db2e2dbea6` and `971c9ce79a4e` completed `failure`,
with later commits correcting them.
No workflow run was created after `2026-08-11`.

Outcome:
recorded.
CI covers Windows x64 and Windows 11 ARM runner labels,
including a standard-user AppContainer eval,
but the ignored contract tests and modern backend job are allowed to fail,
and no CI run exercises `async-prompt` or caller containment.

### E12 Maintenance audit sample

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the project shows one short automated release burst and no public issue or pull-request activity;
its tracker is zero-activity and low-signal,
and it has no maintenance evidence after the last push.
Decision relevance:
criterion C7 and the skill's maintenance audit.
Gate:
maintenance.
Status:
recorded,
as a maintenance concern,
not a screening hard-gate failure.

Primary URL and access date:
GitHub repository,
issues,
pulls,
releases,
tags,
commits and Actions APIs under `https://api.github.com/repos/TarunKurella/sandboxrs-windows`,
accessed 2026-12-20.

The sample read:

- Issues created or updated in the last 12 months:
  the issues API with `state=all&per_page=100` returned `0` items.
  Since at most 20 exist,
  all were inspected:
  none.
- Pull requests:
  the pulls API with `state=all&per_page=100` returned `0` items.
  There are no maintainer comments,
  labels,
  assignments,
  closures,
  reviews or merge latencies to measure.
- Commits:
  `40` commits from `2026-08-08T09:40:43Z` to `2026-08-11T05:12:40Z`,
  all authored by `Codex`.
  The latest push is `2026-08-11T05:17:29Z`.
- Releases and tags:
  releases API returned `0` items;
  tags API returned only `v0.1.1`.
  Crates.io has `0.1.0` and `0.1.1`,
  the latest publish at `2026-08-11T05:17:05Z`.
- Repository metadata:
  created `2026-08-08T10:53:41Z`,
  `4` stars,
  `0` forks,
  `0` open issues,
  `0` subscribers,
  not archived,
  default branch `main`.
  The metadata `updated_at` is `2026-12-20T14:52:02Z`,
  while the last push remains `2026-08-11T05:17:29Z`.
- Stale unanswered bugs,
  compatibility failures,
  security reports and abandonment comments:
  no issues exist to sample.
  The README itself records compatibility gaps for `cmd.exe` and `python`
  (`README.md:228-239`) and calls its eval an experimental benchmark,
  not a security certification (`README.md:199-200`).
- Maintainer concentration:
  all `40` commits share the single author identity `Codex <codex@localhost>`;
  both crates.io versions were published by `TarunKurella`.
  There is no independent review or external contributor evidence in the public tracker sample.

Classification:
zero tracker activity is low-signal,
not proof of health.
The repository has one four-day commit burst,
two crates.io releases five days apart,
no GitHub releases,
no issues,
no pull requests and no pushes since 2026-08-11.
As of 2026-12-20 there is no demonstrated post-release maintenance activity,
although the silence is short enough that abandonment is not proven.
Maintenance remains a concern for C7 and is not a screening hard-gate failure.

Outcome:
recorded.

### E13 Source quality, security boundary and inspectability

Candidate and version:
`sandboxrs-windows` `0.1.1`.
Claim:
the source is small enough to inspect,
with explicit unsafe FFI boundaries and no generated Rust code,
while the crate's sandbox security claims are self-run eval artifacts and
the experimental backend is not validated on public runners.
Decision relevance:
high-trust and native overlays,
hard constraint H4,
and criterion C5.
Gate:
inspectability,
security boundary,
source quality.
Status:
pass for inspectable source;
the sandbox security boundary is recorded as an upstream claim,
not as validation for this use.

Primary URL and access date:
[candidate-repo][],
`src/`,
`docs/API.md`,
`README.md`,
accessed 2026-12-20.

Measured at the commit with `wc -l`:

- Library source under `src/*.rs`,
  `src/backend/*.rs`,
  `src/backend/appcontainer/*.rs` and `src/backend/modern/*.rs`:
  `19` files and `3,758` lines.
  The job implementation `src/job.rs` is `114` lines.
- Binary sources under `src/bin/`:
  `3` files and `2,788` lines.
- Tests under `tests/`:
  `7` files and `296` lines.

`src/job.rs` and both spawn paths use explicit `unsafe` blocks with `SAFETY` comments,
`SandboxError` enumerates backend,
policy,
process-creation,
timeout and I/O failures
(`src/error.rs:6-51`),
and there are no generated Rust files or vendored binaries in the tracked tree.
`README.md:189-200` reports an upstream eval of `43 pass`,
`0 escapes` and `0 invalid tests` on two runners,
and states the result is an experimental benchmark,
not a security certification.
The modern backend is loaded dynamically from `processmodel.dll`
with an experimental API and is disabled on the public runners tested.
The eval matrix in `README.md:183` reports developer compatibility `1 / 5` and `2 / 5` on the two runners,
and lines `230-234` say `cmd.exe` and `python` fail at process initialization.
No independent security review or external audit was found in the repository.

Outcome:
recorded.
Source inspectability and native FFI boundaries are adequate for the evidence record.
The sandbox's security and compatibility claims are not independent validation
and do not remove the H2 failure.

## Hard-gate outcome

Hard constraint H1:
worker and descendants end at prompt end and host exit or kill.
The job ends each spawned child tree when its handle closes or the child is terminated,
but the worker is outside every job.
The job handle lives in the worker's `SandboxChild`,
not in the PowerShell host;
host exit or kill closes the shell pipe,
not the job handle.
The worker's end still depends on the design's pipe watcher and the worker exiting or dying,
and this crate supplies no worker job ownership.
Status:
not met by this crate as job owner.

Hard constraint H2:
the worker and every process it starts are one job object that ends its processes when closed.
The crate cannot assign the caller,
exposes no public job or assignment API,
assigns only the just-created child handle,
and creates one private job per `SandboxCommand::spawn`.
Used by the worker as the brief states,
the worker is in no job and its child commands have separate jobs.
Status:
fail,
the decisive hard-gate failure.

Hard constraint H3:
no process number stored by the shell,
no change to `$!`,
background-job count or job control,
and no process kept between prompts.
The library operates inside the Rust worker,
stores no shell process number and changes no shell job,
and creates no supervisor process.
It does build and tear down sandbox profiles and policy state,
and per-spawn jobs are held by worker objects until dropped,
which are design costs rather than a shell job-control change.
Status:
pass for the stated shell-job conditions,
with the sandbox lifecycle costs noted in E08.

Hard constraint H4:
inspectable source,
licence compatible with `LGPL-3.0-or-later`,
and any prebuilt artifact maps to source.
The licence is MIT,
the repository source is inspectable at the recorded commit,
the published archive checksum matches the crates.io version,
and its source files match the commit.
The locked transitive licences are permissive,
and no prebuilt binary or unknown native artifact is involved.
Status:
pass.

Hard constraint H5:
follows the accepted design's prompt cycle:
one worker per prompt started by the PowerShell hook with asynchronous result output,
with any extra process or shell change stated for the owner.
The crate adds a sandbox authority boundary and filesystem policy beyond the job object,
and containing the worker itself would need a supervisor or re-exec process not present in the design.
The library itself does not add an async runtime.
Status:
open as a design change for the owner,
not silently met;
it is not the deciding exit because H2 already fails under the stated worker use.

Other skill screening gates:

- Category fit:
  pass.
  The manifest has `[lib]` and the crate is published as a Rust library
  (E01 and E02).
- Licence and terms:
  pass,
  MIT and permissive locked dependencies (E01 and E04).
- Required source available:
  pass (E01 and E02).
- High-trust inspectability:
  pass for public source and FFI boundaries;
  upstream sandbox eval is not an independent certification (E13).
- Native or prebuilt provenance:
  pass,
  no precompiled artifact and source maps to commit (E02 and E03).
- Build provenance:
  pass,
  published checksum,
  source comparison and lock file recorded (E02 and E04).
- Required platform Windows x86-64:
  source is Windows-gated and CI uses Windows x64 and ARM runner labels;
  no runtime validation ran here (E11).
- Reproducible validation path:
  source and published crate are inspectable and build inputs are recorded;
  no finalist validation ran (E10 and E11).

Outcome:
not hard-gate confirmed;
exits before finalist validation on the hard-constraint failure H2.
No score,
sensitivity,
ranking or recommendation is produced.
The crate does create a Windows job object with kill-on-close and assigns a suspended spawned child before resuming it,
but that job cannot contain the caller or the worker,
and one job per spawned child is not the one job object H2 requires.

## Evidence limits and open items

- No third-party code was executed:
  no build,
  test,
  cargo command,
  binary,
  script or Windows guest run of the candidate.
  All conclusions rest on source,
  crates.io metadata,
  the published archive,
  GitHub API data and upstream committed test and CI files.
- The transitive dependency closure comes from the `Cargo.lock` shipped in the published `0.1.1` archive.
  The repository ignores `Cargo.lock`,
  and this run did not resolve dependencies with Cargo;
  a fresh resolution under the manifest semver ranges could select newer versions.
- The upstream CI runs and committed eval results were read as artifacts,
  not replayed.
  No Windows x64 guest was started,
  and no consumer-boundary run of `async-prompt` was done.
- The maintenance sample is the GitHub API state on 2026-12-20.
  With zero issues and pull requests there are no issue or review contents to inspect,
  and deleted or private tracker history is not visible.
- No second agent or independent reviewer checked this file.
  It is unapproved and non-final,
  and the project decides completion (rule `SGO`).
- Open question for the owner,
  not a recommendation:
  whether the project would accept an extra supervisor or re-exec process and
  the crate's sandbox authority boundary to place the worker itself inside a job.
  The stated worker use and H2 already fail without that design change.

[candidate-repo]: https://github.com/TarunKurella/sandboxrs-windows/tree/81e14e5567fab1b88236e0b89c6741e8aa5f8f58
[sandboxrs-windows 0.1.1 on crates.io]: https://crates.io/crates/sandboxrs-windows/0.1.1
