# Targeted source evidence: `sunaba` 0.1.2

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[the job-object vet report][vet].
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

[vet]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
[design]: ../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md

## Report metadata

- Candidate:
  `sunaba` `0.1.2`,
  source repository [`wusyong/sunaba`](https://github.com/wusyong/sunaba),
  tag `v0.1.2`,
  commit `603211cd7176d8a970c6cc758b8fe89817253b5f`,
  commit date 2026-12-20T23:37:32+09:00,
  [crates.io 0.1.2](https://crates.io/crates/sunaba/0.1.2),
  crates.io checksum `0f3ed21517c3d615b38efe1fd7d15032c2620a9b711e399e63dabdc1557d9171`,
  published 2026-12-20T14:41:55Z.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [the accepted design][design],
  section `When a prompt starts and ends`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the prompt worker;
  native Win32 FFI boundary through `windows-sys`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:11:57-05:00.
- What was done and checked:
  cloned the repository at tag `v0.1.2`;
  fetched and extracted the published `.crate`;
  compared all published files with the tag;
  read the manifest,
  lockfile,
  README,
  Windows source,
  Windows tests,
  CI workflow,
  testing notes,
  soundness notes and contributing notes;
  queried crates.io metadata and dependencies;
  queried GitHub repository,
  tag,
  release,
  commit,
  issue,
  pull request,
  contributor and check-run metadata;
  searched the source,
  tests and docs for job creation,
  assignment,
  termination and child processes;
  ran no candidate code and no build,
  test,
  binary,
  script or guest.
- What is open:
  no runtime or Windows guest validation was run;
  no build or test was executed;
  scoring and recommendation are out of scope for this record;
  another session has not reviewed this record.

## Method and evidence status

Every claim below about behavior rests on cited upstream source lines,
the upstream repository documentation,
upstream test source or upstream
metadata read on 2026-12-20.
No candidate binary,
build,
test,
script or probe was executed.
No third-party code ran.
No Windows host or guest was started.

Commands and working directories:

- Clone:
  `gh repo clone wusyong/sunaba sunaba -- --depth 1`,
  run with the clone destination under the run scratch folder;
  the clone's `HEAD`,
  `git log -1` and tag `v0.1.2` all gave
  commit `603211cd7176d8a970c6cc758b8fe89817253b5f`.
- Package fetch and checks:
  `curl -sS -A "monochromatic-vet"` against the crates.io version,
  crate and dependency API endpoints;
  `curl -sS -L -A "monochromatic-vet"` for the `.crate` file;
  `sha256sum` of the downloaded file;
  `tar -xzf` extraction under the run scratch folder;
  `diff -rq` between the clone at tag `v0.1.2` and the extracted crate.
  All commands exited 0.
  The downloaded `.crate` SHA-256 was
  `0f3ed21517c3d615b38efe1fd7d15032c2620a9b711e399e63dabdc1557d9171`,
  matching the crates.io version checksum.
- Source reads and searches:
  `wc -l`,
  `rg -n` and file reads in the cloned repository.
  Searches for `AssignProcess`,
  `TerminateJobObject`,
  `CreateJobObjectW`,
  `SetInformationJobObject`,
  `PROC_THREAD_ATTRIBUTE_JOB_LIST` and `PROCESS_CREATION_CHILD_PROCESS_RESTRICTED` covered `src`,
  `tests`,
  `README.md` and `docs`.
- GitHub API reads:
  `gh api repos/wusyong/sunaba`;
  `gh api repos/wusyong/sunaba/tags?per_page=100`;
  `gh api repos/wusyong/sunaba/releases?per_page=100`;
  `gh api repos/wusyong/sunaba/issues?state=all&per_page=100`;
  `gh api repos/wusyong/sunaba/pulls?state=all&per_page=100`;
  `gh api repos/wusyong/sunaba/commits?per_page=100`;
  `gh api repos/wusyong/sunaba/commits?per_page=100&since=2025-12-20T00:00:00Z`;
  `gh api repos/wusyong/sunaba/contributors`;
  `gh api repos/wusyong/sunaba/commits/603211cd7176d8a970c6cc758b8fe89817253b5f/check-runs`;
  `gh api repos/wusyong/sunaba/releases/tags/v0.1.2`,
  which returned HTTP 404.
  All other queries exited 0.
- Host environment for the read commands:
  Linux 7.3.9-2-cachyos x86_64.
  Elapsed time for these read-only commands was not measured.
  No container or VM image was used.
  Network use was limited to crates.io and GitHub API reads.
  No credentials or environment values were printed.

Source checksums of the files read,
measured with `sha256sum` on the clone:

- `Cargo.toml`:
  `0d938bf4a6829fc780c1197ae7523cd554a5e117f4d5a09a78903d71cb9891cf`.
- `Cargo.lock`:
  `a2ef2edfa1a9472531206b6f3286679e14e8c5de96aa47721bcc1b67700ba06f`.
- `src/windows.rs`:
  `0a61b3f9e32f505b9e03f4e8ba22988fc2dae6f4a5442b07501d069e74ee7108`.
- `tests/it/windows.rs`:
  `c8a9458f83befd9aed77707cad74e957b5038e530c3881fd5268f22e9d658c66`.
- `.github/workflows/ci.yml`:
  `525857408e7aa59ff8973c2c717e32f5931873b04dee3ba1acbd3af6e5d2c196`.

## Licence and provenance

- License:
  manifest declares `license = "MIT OR Apache-2.0"` at `Cargo.toml:11`.
  `LICENSE-MIT` is the MIT text with `Copyright (c) 2026 Wu Yuwei`;
  `LICENSE-APACHE` is the Apache License 2.0 text.
  GitHub repository metadata reports the license detector key `apache-2.0`,
  while the manifest and both license files state the dual license.
  `MIT OR Apache-2.0` is compatible with the repository's
  `LGPL-3.0-or-later` license requirement in H4.
- Repository:
  `wusyong/sunaba`,
  a public user-owned repository,
  created 2026-11-28T00:36:57Z,
  default branch `main`,
  not archived or disabled,
  last push 2026-12-20T14:42:18Z.
  The repository history is a single author's short history:
  all returned commits are by `Wu Yu Wei` or `Wu Yuwei`,
  and the contributors API returns only `wusyong`.
- Pin and release mapping:
  GitHub tag `v0.1.2` points at
  `603211cd7176d8a970c6cc758b8fe89817253b5f`;
  the published `.crate`'s `.cargo_vcs_info.json` records the same
  `sha1`;
  `src/windows.rs` and `Cargo.lock` in the `.crate` match the tag
  byte for byte.
  The `.crate` differs from the tag only by Cargo's normalized
  `Cargo.toml`,
  the added `Cargo.toml.orig` and `.cargo_vcs_info.json`;
  all source,
  test,
  CI and documentation files are identical.
- Origin and consumer:
  `docs/contributing.md:5` says the crate was written as part of the
  `wusyong/machopo` browser's renderer sandbox and moved out to stand
  alone,
  and that `machopo` depends on the crates.io release.
  The repository README line 5 names `machopo` as the program using it.
- Build provenance:
  no `build.rs`,
  no prebuilt binaries,
  no Wasm artifacts,
  no generated source and no package lifecycle scripts exist in the crate.
  The crate builds from Rust source with Cargo.
  This is a source-to-artifact mapping with no native artifact download.

## Dependency surface

- Windows x86-64 runtime dependencies:
  `Cargo.toml:66-85` declares only
  `windows-sys = { version = "0.61", features = [...] }`;
  the lockfile pins `windows-sys` `0.61.2` and its dependency
  `windows-link` `0.2.1`.
  The feature list spans Win32 Foundation,
  Security,
  Isolation,
  JobObjects,
  Threading,
  StationsAndDesktops,
  IO,
  Console,
  FileSystem,
  Kernel,
  LibraryLoader,
  SystemInformation,
  Diagnostics Debug,
  Networking WinSock and Wdk Foundation and Threading.
- Linux runtime dependencies:
  `Cargo.toml:55-58` declares `landlock = "0.4.8"`,
  `seccompiler = "0.5.0"` and `libc = "0.2"`.
  The lockfile resolves them to `landlock` `0.4.8`,
  `seccompiler` `0.5.0`,
  `libc` `0.2.191`,
  `enumflags2` `0.7.12` with `enumflags2_derive`,
  `proc-macro2`,
  `quote`,
  `syn` `2.0.119`,
  `unicode-ident`,
  and `thiserror` `2.0.21` with `thiserror-impl` and `syn` `3.0.10`.
  Linux also has a `libc` dev-dependency at `Cargo.toml:60-61`.
- macOS runtime dependencies:
  `Cargo.toml:63-64` declares `libc = "0.2"`;
  the other platform dependencies are target-gated by `cfg` and are not
  part of a Windows build graph.
- Transitive and same-author surface:
  the direct dependencies are the Windows and OS sandbox crates above,
  none named after the candidate author.
  The same-author consumer `machopo` is outside the dependency graph.
  On Windows the graph is `sunaba` plus `windows-sys` `0.61.2` and
  `windows-link` `0.2.1`.
- Features:
  default feature `delay-load-hook` is empty and is Windows MSVC only;
  it defines the global `__pfnDliFailureHook2` delay-load failure hook
  (`Cargo.toml:47-53`;
  `README.md:197`;
  `src/windows.rs:1660,1685-1687`).
  The README says a program with its own delay-load hook must turn the
  feature off or the program does not link.
- Toolchain:
  `Cargo.toml:9-10` sets edition 2024 and `rust-version = "1.99"`;
  `rust-toolchain.toml` pins channel `1.99.0` with `clippy` and
  `rustfmt`.
- Repository catalog:
  `rust-catalog.toml:92` holds `libc = ">=0.2.191"` and line 163 holds
  `windows = ">=0.101.0"`.
  The catalog holds no `windows-sys`,
  `landlock` or `seccompiler` entry.
  `package/async-prompt/cli/Cargo.lock` already contains
  `windows-sys` `0.61.2` and `windows-sys` `0.101.0`.

## Library fit and what it adds

- Library target:
  the crate is a Rust Cargo library crate with a `[lib]` target at
  `Cargo.toml:25-26` (`doctest = false`) and `src/lib.rs`;
  crates.io reports `has_lib = true` and a binary target named
  `sunaba_probe` used by the tests.
  `src/lib.rs:34-38` exports `sunaba::linux` on Linux,
  `sunaba::macos` on macOS and `sunaba::windows` on Windows.
  On Windows the crate can be depended on as a Rust library.
- Beyond a job object:
  the Windows module is a full process sandbox,
  not a job-object
  adapter.
  `Policy` contains an app-container name,
  win32k and third-party module
  switches,
  and an optional memory limit (`src/windows.rs:268-274`).
  A process started under a policy is given,
  in the same
  `CreateProcessAsUserW` call:
  an app container with no capabilities made from a lockdown restricted
  token;
  a restricted first-thread token with `LoaderThreads` set to 1;
  a one-process job with job UI restrictions;
  an alternate window station and desktop;
  a cleared compatibility shim in the PEB;
  renderer mitigations including no win32k,
  no extension points,
  Microsoft-signed DLLs only,
  no remote or low-integrity images and no
  child processes;
  and a handle inheritance allow-list.
  The started process is expected to call `sunaba::windows::lower()`
  first thing in `main` to lower itself to untrusted integrity and finish
  its lockdown.
  The README's Windows overview is at `README.md:153-203`;
  the promised properties are listed at `docs/soundness.md:30-42`.
- No async runtime and no runtime supervisor binary:
  the manifest has no tokio or other async dependency,
  and the crate
  uses `std` types.
  A program wanting a policy job must be the starter that calls
  `Command::spawn(Some(&policy))`;
  the crate does not expose a call that
  adopts the current process or assigns an existing process.
  Used from the worker,
  it can only sandbox children the worker starts,
  not the worker itself;
  used to contain the worker,
  it requires a
  starter process in front of the worker.
- Extra shell and program requirements if used:
  the started program must call `lower()` and must be started under a
  policy to receive a job;
  `spawn(None)` starts a process with no job and only the crate's
  narrowed handle inheritance (`README.md:174`;
  `src/windows.rs:498-504`).
  A program that defines `__pfnDliFailureHook2` must disable the default
  `delay-load-hook` feature.
  The sandbox blocks all child processes,
  so a worker started under a
  policy cannot start `git` or any other child command.

## Windows job-object source evidence

- Job creation and kill-on-close:
  `lockdown_job` at `src/windows.rs:1213-1255` creates the job with
  `CreateJobObjectW(null(), null())` at lines 1214-1217 and sets
  `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`,
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and
  `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`,
  with `ActiveProcessLimit = 1`,
  at lines 1218-1222.
  It may add `JOB_OBJECT_LIMIT_PROCESS_MEMORY` at lines 1223-1226,
  sets every UI restriction through `JobObjectBasicUIRestrictions` at
  lines 1227-1250,
  and optionally creates a completion port at
  lines 1251-1254.

```rust
// wusyong/sunaba@603211cd7176:src/windows.rs:1213-1222
fn lockdown_job(memory_limit: Option<usize>) -> Result<(OwnedHandle, Option<OwnedHandle>), Error> {
    // SAFETY: no attributes (so it isn't inherited) and no name.
    let job = unsafe { CreateJobObjectW(null(), null()) };
    check("CreateJobObjectW", !job.is_null())?;
    let job = owned(job);
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
```

- Job attachment:
  the job is created only when `Command::spawn(Some(&policy))` is called
  (`src/windows.rs:498-504`);
  `spawn(None)` sets `(job, port)` to `(None, None)` at line 503.
  The job handle is placed in `PROC_THREAD_ATTRIBUTE_JOB_LIST` at
  `src/windows.rs:519`,
  inside the same `CreateProcessAsUserW` call at
  lines 566-578 that starts the child,
  and is stored in the returned
  `Child` at lines 602-608.
  `docs/soundness.md:98` states:
  "The process is put in the job by `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  as it is made,
  not assigned after:
  it never runs outside.
  The job's only
  handle is the `Child`'s."
  There is no `AssignProcessToJobObject` call and no `TerminateJobObject`
  call anywhere in `src`,
  `tests`,
  `README.md` or `docs`.

```rust
// wusyong/sunaba@603211cd7176:src/windows.rs:507-508,519-527
        // `COMPONENT_KTM`, and `PROCESS_CREATION_CHILD_PROCESS_RESTRICTED`.
        let one: u32 = 1;
// ...
            attributes.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, jobs.as_slice())?;
            attributes.add(
                PROC_THREAD_ATTRIBUTE_COMPONENT_FILTER,
                std::slice::from_ref(&one),
            )?;
            attributes.add(
                PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY,
                std::slice::from_ref(&one),
            )?;
```

- What the job can contain:
  only the single child that `Command::spawn(Some(&policy))` starts.
  The job sets `ActiveProcessLimit = 1` at `src/windows.rs:1222`;
  the creation attribute
  `PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY` is given the value 1,
  commented `PROCESS_CREATION_CHILD_PROCESS_RESTRICTED`,
  at `src/windows.rs:507-508,524-527`;
  and the mitigation policy sets no child processes
  (`README.md:189`;
  `docs/soundness.md:36`).
  The upstream test `no_program_is_started` at
  `tests/it/windows.rs:504-515` asserts that starting `cmd.exe` under the
  policy fails with denial before lowering,
  and without lowering fails
  with `ERROR_CHILD_PROCESS_BLOCKED` (367) because of the process
  attribute.
  The upstream test `the_process_has_the_policys_mitigations` at
  `tests/it/windows.rs:535-552` asserts mitigation 13 has its no-child
  bit set.
  The test `a_sandboxed_process_ends_when_its_starter_lets_go_of_it` at
  `tests/it/windows.rs:605-611` asserts that dropping the `Child` under a
  policy ends the process,
  while a process started with `--no-policy`
  runs on.

```rust
// wusyong/sunaba@603211cd7176:tests/it/windows.rs:504-515
#[test]
fn no_program_is_started() {
    let cmd = system32("cmd.exe");
    assert_eq!(outside(&["run", &cmd, "/c", "exit 0"]), Outcome::Ok(0));
    // The program can't be opened.
    assert_eq!(inside(&["run", &cmd, "/c", "exit 0"]), DENIED);
    assert_eq!(inside(&["thread", "run", &cmd, "/c", "exit 0"]), DENIED);
    // And where it can, by the token the first thread starts with:
    // `ERROR_CHILD_PROCESS_BLOCKED`, the process's own attribute.
    assert_eq!(
        outcome(&["--no-lower"], &["run", &cmd, "/c", "exit 0"]),
        Outcome::Error(367)
    );
}
```

- Can it contain the caller itself:
  no.
  `Command::spawn(&self, policy: Option<&Policy>) -> Result<Child, Error>`
  at `src/windows.rs:439` starts a new process and returns a `Child`.
  `Child` holds the started process handle,
  process id,
  an optional private `job: Option<OwnedHandle>` and an optional completion port at
  `src/windows.rs:1523-1535`;
  the only public job-related method is `ends_with_this()` at
  lines 1542-1545,
  which reports whether the job exists.
  There is no method that assigns the current process,
  assigns an arbitrary process or exposes the job handle for assignment.
  `README.md:3` says:
  "On Windows the sandbox is given to a process by whoever starts it,
  so there the crate starts the process."
  `docs/soundness.md:30` scopes its promises to a process that
  `Command::spawn(Some(&policy))` returned `Ok` for.
  `Child::kill` calls `TerminateProcess` on the child handle at
  `src/windows.rs:1585-1590`,
  not `TerminateJobObject`.
  A caller cannot place the running worker itself in this job,
  and no API accepts the worker's parent or an existing process.
- When the job ends:
  the only job handle is the `Child`'s (`docs/soundness.md:98`).
  Dropping `Child`,
  or the starter process exiting,
  closes the last job
  handle and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` ends the one child
  (`src/windows.rs:1219-1220`;
  `src/windows.rs:1523-1525`;
  `README.md:178`;
  `docs/soundness.md:34`).
  The upstream tests verify the drop path with `--abandon`
  (`tests/it/windows.rs:605-611`),
  but no upstream test covers a killed
  starter or a multi-process tree,
  and the child-process restriction means
  no such tree can be created under a policy.

## Tests, CI and maintenance

- Tests:
  the integration suite is one binary at `tests/it/main.rs`,
  with `windows.rs`,
  `linux.rs` and `macos.rs` modules chosen by `cfg`.
  The Windows tests at `tests/it/windows.rs` run the `sunaba_probe`
  binary from inside and outside a policy and cover app container token,
  integrity levels,
  default DACL,
  loader thread count,
  no compatibility shim,
  file denial,
  no socket,
  no child process,
  no other process
  opened,
  mitigations,
  named handle inheritance,
  fatal invalid handle,
  process ending with its starter,
  memory limit,
  desktop,
  command-line and environment handling,
  and separate app containers.
  Job behavior is covered by the starter-drop test and the no-child
  tests;
  no test starts a grandchild under a policy,
  and no test assigns
  the current process because no such API exists.
- Fuzzing and mutation:
  the repository has no fuzz target,
  no fuzz directory,
  no mutation tool and no automated mutation workflow.
  `docs/contributing.md:38` requires a manual mutation test for new
  behavior,
  and `docs/testing.md:60-65` lists two equivalent mutations.
  `docs/testing.md:27-59` lists what tests cannot hold and what is checked
  by review or by hand instead.
- CI:
  `.github/workflows/ci.yml` runs on `push`,
  `pull_request`,
  a daily `schedule` at `30 2 * * *`,
  and `workflow_dispatch`.
  The test job matrix is `ubuntu-latest`,
  `macos-latest` and `windows-latest` with `timeout-minutes: 30`;
  it runs `rustup toolchain install`,
  `cargo test --no-fail-fast`,
  and `cargo clippy --all-targets -- -D warnings`;
  on Windows it also runs `cargo test --no-default-features --no-fail-fast`
  and the no-default-features clippy command.
  A separate Ubuntu lint job runs `cargo fmt --check` and
  `python3 scripts/sanity.py unsafe`,
  `tests` and `numerics`.
  The pinned commit `603211cd7176d8a970c6cc758b8fe89817253b5f` has
  check runs reported for the Ubuntu,
  Windows and macOS test jobs and
  the lint job,
  all with conclusion `success`.
  This record read those results from the API;
  it did not rerun them.
- Releases and publish:
  crates.io lists `0.1.0` published 2026-11-28T02:19:21Z,
  `0.1.1` published 2026-11-30T10:39:56Z and
  `0.1.2` published 2026-12-20T14:41:55Z,
  none yanked.
  GitHub releases exist for `v0.1.0` and `v0.1.1`;
  tag `v0.1.2` points at the pinned commit,
  and `gh api repos/wusyong/sunaba/releases/tags/v0.1.2` returned HTTP 404.
  There is no changelog file in the repository;
  release notes are in the GitHub release bodies for the two older tags.
  `docs/contributing.md:23-30` documents a manual release procedure by
  a person with a crates.io token,
  with no release workflow.
- Maintenance sample:
  the issues API query at `per_page=100` returned an empty array for all
  states,
  the pulls API query returned an empty array for all states,
  and repository `open_issues_count` is 0.
  There are no issue or pull request samples to inspect,
  so there are no
  maintainer comments,
  maintainer actions,
  reviews,
  merge latencies,
  unreviewed external fixes,
  stale unanswered bugs,
  compatibility failures or security reports in the tracker sample.
  The commits API returned a history from 2026-11-28 to 2026-12-20
  containing eight commits,
  all authored and committed by the sole
  maintainer `Wu Yu Wei` or `Wu Yuwei`;
  the contributors API returns only `wusyong` with eight contributions.
  Recent commit dates and releases move together:
  the `v0.1.1` release day has commits on 2026-11-30,
  and `v0.1.2` was tagged and published on 2026-12-20 from the latest commit.
  The repository was created 2026-11-28 and is not archived.
  This is a young single-maintainer project with a low-signal empty
  tracker;
  zero tracker activity is not proof of health,
  and issue responsiveness is unmeasured because no issue exists.

## Hard-gate outcome

- Category fit:
  pass.
  `sunaba` is an inspectable open-source Rust library crate with a
  standard Cargo library target that a Rust worker can depend on.
  Its Windows path is native Win32 FFI through `windows-sys` and is
  documented for `x86_64-pc-windows-msvc`.
- H1,
  worker and descendants end at prompt end and host exit or kill:
  fail.
  The crate's job contains only one child that a starter started under
  `Policy`;
  the job enforces `ActiveProcessLimit = 1` and the child is
  explicitly forbidden to create child processes,
  so the worker's
  `git` child and grandchildren cannot run or join the job.
  The running worker cannot be put in this job at all,
  because there is
  no current-process assignment API.
- H2,
  one job object for the worker and every process it starts:
  fail.
  The job is a one-process lockdown job for a spawned child,
  attached with `PROC_THREAD_ATTRIBUTE_JOB_LIST` at child creation,
  not a job that can hold the caller and its process tree.
  Kill-on-close and UI restrictions do exist,
  but the membership and
  child-process requirements contradict the required worker tree.
- H3,
  no stored process number,
  no job-control change,
  no inter-prompt process:
  the crate stores no shell process number and changes no shell job
  control,
  but any use requires a starter process that spawns the worker
  under a policy,
  which is an extra process in the design.
- H4,
  inspectable source,
  compatible license and mapped artifact:
  pass.
  Source is public at the pinned commit,
  the license is `MIT OR Apache-2.0`,
  the published `.crate` maps to the tag by commit and checksum,
  and no prebuilt or native artifact is involved.
- H5,
  fit to the accepted design:
  fail.
  The accepted design has one Rust worker started directly by the
  PowerShell hook with no supervisor process and runs `git` and tool
  children under the job.
  Using `sunaba` would add a full app-container,
  desktop,
  token and mitigation sandbox with a starter process,
  require `lower()` in the
  started program,
  and prevent the worker from starting `git` or any
  other child process.
  Those are design changes and behavior incompatible with the accepted
  worker tree,
  not a job-object substitution.
- Outcome:
  **exits** before finalist validation.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored and not recommended.
  The deciding evidence is the job creation and attachment code at
  `src/windows.rs:1213-1255` and `src/windows.rs:498-527`,
  the `ActiveProcessLimit = 1` setting,
  the `PROCESS_CREATION_CHILD_PROCESS_RESTRICTED` attribute and
  no-child mitigation,
  the absence of any current-process assignment API,
  and the upstream tests at `tests/it/windows.rs:504-515,605-611`
  asserting child-process blocking and single-starter drop behavior.
  The source confirms the screening note that `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  is set,
  and adds that the job cannot contain the caller or any
  multi-process descendant tree.

## Evidence limits

- No candidate code was executed;
  no build,
  test,
  binary,
  script,
  probe or Windows guest validation ran.
  All behavior claims rest on the cited upstream source,
  upstream documentation and upstream test source as written,
  not on a run.
- Runtime behavior of kill-on-close on starter exit or kill,
  PowerShell host exit or kill,
  and nested jobs was not measured here.
- No Windows host or guest was started.
- Maintenance conclusions rest on the GitHub API responses at
  2026-12-20;
  the project is new and has no issue or pull request
  history to sample.
- The candidate is not scored,
  ranked or recommended.
  Another session has not reviewed this record;
  the report is unapproved and non-final.
