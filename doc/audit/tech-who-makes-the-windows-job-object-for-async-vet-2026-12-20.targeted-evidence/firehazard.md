# Targeted source evidence: `firehazard`

Unapproved and non-final.
Targeted source evidence for one candidate of
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `firehazard` `0.0.0-2022-09-10`,
  a Rust Cargo library crate for Windows x86-64,
  repository `MaulingMonkey/firehazard`.
- Published artifact:
  crates.io `0.0.0-2022-09-10`,
  checksum `a01f8c1e1290ea4badd56d72f940f177674ed0bbd4cecaa9e23a6af2da3aceb0`,
  published 2022-09-11T05:49:16Z by `MaulingMonkey`.
- Published source revision:
  repository tag `2022-09-10`,
  commit `88b446507298a1b8857ef5ce6acc58c4929a89c3`,
  matching `.cargo_vcs_info.json` in the published crate.
- Cloned source revision:
  default branch `master`,
  commit `1b5818d8fa6c489addb8cbb133a62ab917cc1715`,
  committed 2025-05-24T04:41:36-07:00,
  with manifest version still `0.0.0-2022-09-10`.
- Access date:
  2026-12-20.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md),
  commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Written by:
  Pi run `target-evidence-job-object-firehazard-1`;
  no second reviewer checked it.
- What was done and checked:
  read the vet report and the skill;
  cloned the repository with `gh repo clone MaulingMonkey/firehazard ... -- --depth 1`;
  downloaded the published crate and checked its SHA-256;
  read the manifests,
  licence files,
  build script,
  job source,
  tests and CI scripts;
  queried crates.io and GitHub metadata,
  issues and pull requests;
  ran no candidate code,
  no build,
  no test,
  and no Windows guest.
- What is open:
  Windows guest validation,
  the choice between the published crate and the git commit as the validation pin,
  dependency licences of the transitive tree,
  and scoring,
  ranking and recommendation,
  which this record does not produce.

## Release identity and provenance

- The published crate `firehazard-0.0.0-2022-09-10.crate` has the crates.io
  checksum `a01f8c1e1290ea4badd56d72f940f177674ed0bbd4cecaa9e23a6af2da3aceb0`.
  Its `.cargo_vcs_info.json` names commit
  `88b446507298a1b8857ef5ce6acc58c4929a89c3`,
  which is repository tag `2022-09-10`.
  GitHub repository tags are `2022-09-02`,
  `2022-09-03`,
  `2022-09-09` and `2022-09-10`;
  no GitHub releases exist.
- The vet report records the same version with repository commit
  `1b5818d8fa6c489addb8cbb133a62ab917cc1715`.
  That commit is the current `master` head,
  dated 2025-05-24T04:41:36-07:00,
  and its manifest still declares version `0.0.0-2022-09-10`.
  The published artifact and the recorded clone are therefore different source
  trees under one version string:
  the published crate has 142 Rust source files and 9,198 lines,
  while the clone has 269 Rust source files and 22,447 lines
  (`find src -name '*.rs'` and `wc -l`).
- The source of the published artifact is inspectable at tag `2022-09-10`,
  and the clone is inspectable at commit `1b5818d8`.
  Both are public.
  No prebuilt binary or generated source is shipped by `firehazard` itself;
  the published crate is Rust source,
  a build script,
  examples and licences.
  Its README quickstart at `Readme.md:31-36` recommends a git dependency,
  `firehazard.git = "https://github.com/MaulingMonkey/firehazard"`,
  not the crates.io release.
  A consumer must therefore pin either the crate checksum or a git revision,
  because the version string alone names different trees.
- Both trees contain a `build.rs` build script.
  Published `build.rs:8` runs
  `Command::new("rustc").arg("--version")` and reads its output,
  and `build.rs:32-48` prints MSVC linker arguments
  including `cargo:rustc-link-arg=/WX`,
  `/APPCONTAINER`,
  and for VS2019 or later `/CETCOMPAT` and `cargo:rustc-cfg=cet`.
  The script contains no C compilation,
  no code generation,
  no download and no file write.
  The clone's `build.rs:8` does the same `rustc --version` spawn,
  but checks `CARGO_CFG_TARGET_ENV` and `CARGO_CFG_WINDOWS` instead of the
  published script's host-side `cfg!(windows)`.

## Licence and dependency surface

- Licence:
  the published `Cargo.toml:32` declares `license = "Apache-2.0 OR MIT"`;
  crates.io reports the same field.
  `LICENSE-APACHE`,
  `LICENSE-MIT` and `LICENSE.md` are present in the crate.
  `LICENSE-MIT` names Copyright (C) 2022 MaulingMonkey.
  The dual grant is compatible with the repository's
  `LGPL-3.0-or-later` licence,
  as the vet report already records.
- Published direct runtime dependencies
  (`Cargo.toml:44-64` and crates.io dependencies API):
  `abibool` `0.5.3`,
  `abistr` `0.2.0-rc3` with `default-features = false`,
  `bytemuck` `1` with the `derive` feature,
  and `winapi` `0.3` only for `cfg(windows)` with features
  `impl-default`,
  `bcrypt`,
  `sddl`,
  `winerror`,
  `debugapi`,
  `errhandlingapi`,
  `handleapi`,
  `heapapi`,
  `jobapi`,
  `jobapi2`,
  `lsalookup`,
  `memoryapi`,
  `namedpipeapi`,
  `ntlsa`,
  `processthreadsapi`,
  `securitybaseapi`,
  `synchapi`,
  `winbase`,
  `winnt` and
  `winuser`.
  Default feature `std` enables `abistr/std`,
  `abistr/widestring` and `winapi/std`
  (`Cargo.toml:55-61`).
  There are no build-dependencies and no Cargo lifecycle scripts.
- The published crate's `Cargo.lock` resolves the transitive closure to
  `abistr-macros`,
  `bytemuck_derive`,
  `proc-macro2`,
  `quote`,
  `syn`,
  `unicode-ident`,
  `widestring`,
  `winapi-i686-pc-windows-gnu` and
  `winapi-x86_64-pc-windows-gnu`.
  Same-author crates direct to `firehazard` are `abibool` and `abistr`,
  whose crates.io repository fields are under `MaulingMonkey`;
  that is two of the four published direct dependencies.
- The clone at `1b5818d8` has a different manifest:
  `Cargo.toml:9-10` keeps version `0.0.0-2022-09-10` and adds
  `rust-version = "1.87.0"`;
  `Cargo.toml:61-117` moves all runtime dependencies under `cfg(windows)` and
  adds `ialloc` `0.0.0-2025-05-02`,
  `lazy_static` `1`,
  `valrow` `0.0.0-2024-02-13` and
  `winresult` `0.1`.
  Those eight direct dependencies include five same-author crates
  (`abibool`,
  `abistr`,
  `ialloc`,
  `valrow`,
  `winresult`).
  The clone also has dev-dependencies `mcom` `0.1.5` and a git dependency on
  `MaulingMonkey/thindx` at revision `aa03b40980d2170698ffcf89ed9d64bdb69116ef`
  (`Cargo.toml:121-128`);
  dev-dependencies do not enter a consumer's runtime graph.
- Repository policy surface:
  `rust-catalog.toml` has an entry for `windows = ">=0.101.0"` and
  `winapi-util`,
  but no entry for `firehazard` or any of its direct dependencies,
  including `winapi` `0.3`.
  `package/async-prompt/cli/Cargo.lock` contains none of them.
  A later adoption would need catalog entries and `file-enforcer` sync;
  this record makes no adoption change.
- Upstream's own warnings in published `Readme.md:11-29` say
  `0.0.0-yyyy-mm-dd` does not follow semver,
  the author is not subscribed to security lists,
  the crate is probably not 100% sound,
  there are no code reviewers,
  no fuzz testing,
  mediocre test coverage,
  no red team,
  and it is not backed by a team or company.
  These are recorded as upstream quality statements and scoring concerns.

## Production source: job object calls

All line citations in this section are in the published crate root
`firehazard-0.0.0-2022-09-10` unless marked as the clone.
The published job API is a set of safe wrappers over Win32 calls;
it is not a process supervisor and starts no processes.

### Create a job object and close it

```rust
// firehazard@0.0.0-2022-09-10:src/job/job_funcs.rs:57-62
pub fn create_job_object_w(job_attributes: Option<core::convert::Infallible>, name: impl TryIntoAsOptCStr<u16>) -> Result<job::OwnedHandle, Error> {
    let name = name.try_into().map_err(|_| Error(E_STRING_NOT_NULL_TERMINATED as _))?;
    let h = unsafe { CreateJobObjectW(none2null(job_attributes), name.as_opt_cstr()) };
    Error::get_last_if(h.is_null())?;
    unsafe { job::OwnedHandle::from_raw(h) }
}
```

- `create_job_object_w` calls `CreateJobObjectW` with `None` attributes mapped
  to a null pointer,
  so the created handle is non-inheritable per the Windows
  API contract cited in the vet report.
  `create_job_object_a` is the narrow-string sibling at `job_funcs.rs:39-44`.
  The returned `job::OwnedHandle` closes its handle on drop:
  published `src/job/job_handles.rs:27` is
  `impl Drop for OwnedHandle { fn drop(&mut self) { unsafe { drop_close_handle_nn(self) } } }`.
- The clone exposes the same creation function at `src/job/job_funcs.rs:73-82`
  and the same `Drop` at `src/job/job_handles.rs:13`.
  It also wraps `is_process_in_job` (`job_funcs.rs:78-82` published) and
  `terminate_job_object` (`job_funcs.rs:180-182` published),
  which calls `TerminateJobObject`.

### Set kill-on-close

```rust
// firehazard@0.0.0-2022-09-10:src/job/object/limit.rs:64
pub const KILL_ON_JOB_CLOSE            : Flags = Flags(winapi::um::winnt::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE);
```

```rust
// firehazard@0.0.0-2022-09-10:src/job/object/limit_information.rs:12-14,37-54,65
pub struct BasicLimitInformation {
    pub per_process_user_time_limit:    u64,    // 100-nanosecond ticks
    pub per_job_user_time_limit:        u64,    // 100-nanosecond ticks
    pub limit_flags:                    job::object::limit::Flags,
    // ... remaining fields ...
}
pub struct ExtendedLimitInformation {
    pub basic_limit_information:        BasicLimitInformation,
    pub io_info:                        io::Counters,
    pub process_memory_limit:           usize,  // bytes
    pub job_memory_limit:               usize,  // bytes
    pub peak_process_memory_used:       usize,  // bytes
    pub peak_job_memory_used:           usize,  // bytes
}
impl job::SetInformationJobObject for job::object::ExtendedLimitInformation {
    fn set_on(self, job: &job::OwnedHandle) -> Result<(), Error> {
        unsafe { job::set(job, JobObjectExtendedLimitInformation, &self) }
    }
}
```

- `KILL_ON_JOB_CLOSE` is only a typed constant re-exporting
  `winapi::um::winnt::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
  `ExtendedLimitInformation` carries a `BasicLimitInformation` whose
  `limit_flags` field accepts that constant,
  and its `SetInformationJobObject` implementation calls `job::set`
  (`src/job/job_information.rs:71-75` published),
  which calls `SetInformationJobObject`.
  The crate does not set the flag automatically;
  the caller must construct the information struct,
  set `limit_flags` to include `KILL_ON_JOB_CLOSE` and pass it to
  `set_information_job_object` (`job_funcs.rs:164` published).
- The clone carries the same constant at `src/job/object/limit.rs:145`,
  the same structures at `src/job/object/limit_information.rs:11-58`,
  and the same setter implementation at `limit_information.rs:70`.
  `examples/max_sandbox/job.rs:48-64` in the clone shows the intended
  construction with `KILL_ON_JOB_CLOSE` among other limits;
  it is an example and the library does not apply those limits itself.
  No breakaway flag is added by the wrapper;
  the caller controls every flag bit.

### Assign processes

```rust
// firehazard@0.0.0-2022-09-10:src/job/job_funcs.rs:25-27
pub fn assign_process_to_job_object<'a>(job: &job::OwnedHandle, process: impl AsRef<process::PsuedoHandle<'a>>) -> Result<(), Error> {
    Error::get_last_if(FALSE == unsafe { AssignProcessToJobObject(job.as_handle(), process.as_ref().as_handle()) })
}
```

```rust
// firehazard@0.0.0-2022-09-10:src/process/process_funcs.rs:285
pub fn get_current_process() -> process::PsuedoHandle<'static> { unsafe { process::PsuedoHandle::from_raw(GetCurrentProcess()).unwrap() } }
```

- `assign_process_to_job_object` calls `AssignProcessToJobObject` with the
  job handle and a process handle.
  Its documented example passes `get_current_process()`,
  which returns the `GetCurrentProcess` pseudo-handle.
  The process handle types convert between `OwnedHandle`,
  `Handle` and `PsuedoHandle` (`src/process/process_handles.rs:26-31` published),
  and `std::process::Child` converts to `OwnedHandle`
  (`process_handles.rs:34` published),
  so the wrapper accepts the caller's own process or another process handle.
- The clone has the same assignment wrapper at `src/job/job_funcs.rs:20-28`
  and the same `get_current_process` at `src/process/process_funcs.rs:416`.
  Both trees also expose `process::ThreadAttributeRef::job_list`
  (`src/process/process_thread_attribute_list.rs:129` published,
  line 211 in the clone),
  wrapping `PROC_THREAD_ATTRIBUTE_JOB_LIST` for creation-time enrollment when
  the caller uses a `CreateProcess` startup attribute list.
  The crate exposes `CreateProcessA/W` wrappers too
  (`src/process/process_funcs.rs` published),
  but it never invokes them on its own.

## Caller containment and process lifecycle

- The crate can contain the caller itself:
  `assign_process_to_job_object(&job, get_current_process())` assigns the
  running worker to the job,
  so no supervisor process is needed to own the job.
  It does not start children or supervise them.
- Once the worker is assigned to the job with `KILL_ON_JOB_CLOSE` set,
  Windows job-object inheritance puts children and grandchildren in the job by
  default,
  and the wrapper adds no breakaway flag.
  For a child started after assignment,
  assigning the worker before spawning children leaves no assign-after-spawn
  window;
  alternatively `ThreadAttributeRef::job_list` can enroll a created child at
  process creation when the caller builds the startup attribute list.
- The job handle lives in the worker process.
  Dropping `job::OwnedHandle` closes it through `Drop`,
  and dropping the last handle with `KILL_ON_JOB_CLOSE` set is the Windows
  mechanism that ends all associated processes and child jobs.
  `terminate_job_object` calls `TerminateJobObject` for immediate termination.
  No wrapper watches the shell pipe and no wrapper calls these lifecycle steps
  automatically;
  the program must watch the design's pipe,
  then drop the handle or call `terminate_job_object`.
- If the worker is killed abruptly,
  its handle is closed by the kernel,
  and kill-on-close ends the job's descendants.
  No runtime test of these behaviours was run by this record;
  the statements rest on the cited source and the `Job Objects` Win32
  documentation recorded in the vet report.

## What a library consumer would add beyond the job object

- A Rust program can depend on it as a normal Cargo library crate.
  `src/lib.rs:1-6` published marks the crate `#![cfg(windows)]` and
  `#![no_std]` with default feature `std`;
  the manifest declares a library target and docs.rs targets
  `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc`
  (`Cargo.toml:36-42` published).
  It would be a Windows-only dependency in `async-prompt`.
- No supervisor process:
  the crate spawns nothing and holds no background thread or process.
  Its build script runs `rustc --version` at build time only.
- No async runtime:
  all wrappers are synchronous FFI calls;
  the crate depends on no async
  runtime and has no runtime loop.
- No sandbox imposed:
  the crate is described at `Cargo.toml:17` published as
  "Unopinionated low level API bindings focused on soundness,
  safety,
  and stronger types over raw FFI."
  It exposes windows tokens,
  AppContainer,
  process mitigation policies,
  desktops,
  handles,
  pipes,
  files and process creation wrappers,
  and its `examples/max_sandbox` shows one sandbox composition,
  but it does not itself restrict the worker,
  set limits,
  or create an AppContainer.
  Using only the job-object wrappers leaves all sandbox configuration to the
  caller.
- What it adds is therefore a broad low-level Windows binding crate
  (published:
  142 files and 9,198 lines;
  clone:
  269 files and 22,447 lines),
  its build script,
  `winapi` `0.3` with many enabled feature modules,
  and the direct dependency set listed in section
  `Licence and dependency surface`.
  The job-object subset itself is a thin,
  readable wrapper over the same Win32
  calls listed in section `Production source: job object calls`.

## Tests and CI

- Published crate tests and doctests:
  the job modules have unit tests only for processor-group queries in
  `src/job/object/group_information.rs:48-83` published
  (`group_invalid`,
  `group_0`,
  `group_0_affinity`,
  `default_job_groups`).
  Doc examples in `src/job/job_funcs.rs:15-27`,
  `:138-164` and `:170-182` published cover creating,
  assigning the current process,
  setting an information class and terminating a job.
  No test in the published crate creates a child under a job and kills it on
  close,
  and no integration-test directory or fuzz or mutation target exists.
  The clone has the same four group tests (`src/job/object/group_information.rs:50-83`)
  and the same doc examples;
  its `examples/max_sandbox` is an example run by
  CI,
  not a job-tree assertion.
  Upstream's own README states no fuzz testing and mediocre test coverage
  (`Readme.md:20-21` published).
- CI:
  `.github/workflows/rust.yml` is the only workflow.
  It defines jobs `windows-2019-server`,
  `windows-2022-server` and `windows-2025-server` (the last runs on
  `windows-2019` with `actions/checkout@v2`),
  each running `scripts\info.cmd` and `scripts\build.cmd`.
  At the clone,
  `scripts/build.cmd:1-15` optionally builds nightly,
  calls `build-no-features.cmd`,
  `build-basic.cmd` and `build-i686.cmd`;
  those run `cargo test --workspace --no-default-features`,
  `cargo test --workspace`,
  `cargo build --examples`,
  run `max_sandbox.exe`,
  and run `cargo test --workspace --target=i686-pc-windows-msvc`.
  The published crate's `scripts/build.cmd:1-38` runs the same core
  `cargo test --workspace --no-default-features`,
  `cargo test --workspace`,
  `cargo build --examples` and `max_sandbox.exe` sequence.
  GitHub Actions reports no workflow runs for the repository:
  `GET repos/MaulingMonkey/firehazard/actions/runs` returned
  `total_count: 0` at access.
  The workflow file's latest commit is `80ce98d23505` dated 2025-04-15
  ("fix ci").

## Maintenance sample

- Latest publish and releases:
  crates.io latest version is `0.0.0-2022-09-10`,
  published 2022-09-11T05:49:16Z,
  not yanked;
  the crate has four published versions,
  all from 2022.
  No GitHub releases exist;
  the last tag is `2022-09-10`.
- Default branch:
  `master` head is commit `1b5818d8fa6c489addb8cbb133a62ab917cc1715`
  dated 2025-05-24T04:41:36-07:00.
  No commits on the default branch were created or updated in the last
  12 months (2025-12-20 to 2026-12-20).
  The repository `pushed_at` value 2026-02-05T18:40:43Z comes from
  dependabot branches;
  the default branch did not move.
  No maintenance commit in the last 12 months reached a release.
- Issues created or updated in the last 12 months:
  none.
  The repository has 70 issues excluding pull requests,
  38 open,
  all 70 authored by `MaulingMonkey`;
  the latest issue activity is 2025-05-23.
  Because the last-12-month set is empty,
  the sample contains no issues to inspect for maintainer comments,
  triage actions or stale external reports;
  the recorded issue ownership is entirely the maintainer's own account.
- Pull requests updated in the last 12 months:
  all four are by `dependabot[bot]`:
  #78 (`build(deps): bump time from 0.3.41 to 0.3.47`,
  open),
  #77 (`build(deps): bump bytes from 1.4.0 to 1.11.1`,
  open),
  #76 (`build(deps): bump wasmtime from 29.0.1 to 36.0.5`,
  open) and #75 (`build(deps): bump wasmtime from 29.0.1 to 36.0.3`,
  closed 2026-01-27),
  which carries a dependabot comment "Superseded by #76."
  None has a maintainer comment,
  a review,
  a merge or a maintainer label action in the fetched records.
  All eight pull requests in the repository are dependabot PRs;
  none was merged,
  and older PRs #54 (open since 2025),
  #41 and #40 (closed 2025) and #39 (closed 2022) have no maintainer review.
- Maintainer concentration:
  `MaulingMonkey` is the sole crates.io owner,
  all issues are authored by `MaulingMonkey`,
  and all human commits reviewed in the sample are by `MaulingMonkey`.
  Maintenance is dormant over the last 12 months:
  no default-branch commits,
  no issue activity,
  no merged pull requests,
  no release or publish,
  and an open dependabot backlog.
  This is a maintenance concern for scoring,
  not a screening hard-gate failure under the skill's maintenance section.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed on targeted source evidence;
  it becomes a finalist for the Windows guest validation task.
- Why:
  category fit is a Rust library crate the program can depend on;
  the licence `Apache-2.0 OR MIT` is compatible with `LGPL-3.0-or-later`;
  the source is public and inspectable,
  with a crates.io checksum and a `.cargo_vcs_info` commit for the published
  artifact;
  `CreateJobObjectW`,
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and drop-close are all present and can be applied to
  the caller's own process;
  it adds no supervisor process,
  no async runtime and no imposed sandbox;
  and it targets Windows x86-64.
  No screening hard gate failed.
- Recorded validation items:
  pick the validation pin between published crate
  `0.0.0-2022-09-10` at commit `88b446507298a1b8857ef5ce6acc58c4929a89c3`
  and git commit `1b5818d8fa6c489addb8cbb133a62ab917cc1715`,
  because the vet report's version and commit pair does not match the
  published artifact;
  run the crate build and tests in a disposable Windows guest with an
  execution manifest;
  test a worker that creates the job,
  sets kill-on-close,
  assigns itself before spawning `git` and children,
  watches the shell pipe and drops or terminates the job on pipe close;
  test PowerShell 7 host exit and kill in the guest;
  check the crate's upstream soundness and test-coverage disclaimers against
  the used subset;
  and resolve dependency licence and catalog entries before any later
  adoption.
- No rating,
  score,
  ranking or recommendation is produced here.

## Evidence limits and what was not done

- No candidate code was executed:
  no build,
  test,
  binary,
  script or Windows guest run of `firehazard`,
  its examples,
  its build script or its dependencies.
  Every behaviour claim here rests on cited upstream source or crates.io and
  GitHub metadata,
  not on a real invocation.
- The clone was a shallow clone at commit `1b5818d8`;
  it was not switched to tag `2022-09-10`.
  The published crate tarball was extracted separately and compared with the
  clone by manifest,
  file count and job source.
  Both source trees were read as text only.
- No transitive dependency source or licence texts were inspected beyond the
  published `Cargo.lock` package list and the crates.io metadata for the
  direct dependencies;
  `winapi` `0.3` feature modules and the same-author crates' build behaviour
  remain for validation.
- The maintenance sample covers the last 12 months of issues and pull requests
  from GitHub API records;
  it did not walk every historical issue comment or commit.
  GitHub Actions returned zero workflow runs,
  so no CI result exists to cite.
- No second-vendor or second-agent reviewer checked this record.
  The record is unapproved and non-final;
  the project decides completion.
