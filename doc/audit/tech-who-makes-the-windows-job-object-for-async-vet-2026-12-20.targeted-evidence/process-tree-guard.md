# Targeted source evidence: process-tree-guard

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `process-tree-guard`,
  source repository [`WikdSolvemProbler/process-tree-guard`](https://github.com/WikdSolvemProbler/process-tree-guard),
  repository version `1.0.0` at commit `1a22da6927e6423689e91d20f802a1c6fd30e758`,
  commit date 2026-12-13T01:36:54-05:00;
  published crates.io version `0.5.0` at tag `v0.5.0`,
  commit `95305177cb66b2fa95bdb5222a2eb759280e7fc6`,
  crates.io checksum `2cda5a0c5e40fa122306fe57ce8bc3d13a42ad097c5a4fe6d7c0aa83d33a5ce6`,
  published 2026-11-05T02:58:36Z.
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
  native Win32 FFI boundary through hand-written `kernel32` declarations;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:13:00-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned the repository at the recorded commit with
  `gh repo clone WikdSolvemProbler/process-tree-guard <scratch>/process-tree-guard -- --depth 1`;
  read `Cargo.toml`,
  `Cargo.lock`,
  `.cargo/config.toml`,
  `build.rs`,
  `README.md`,
  `CHANGELOG.md`,
  `SECURITY.md`,
  `NOTICE`,
  `POLICY.md`,
  `src/lib.rs`,
  `src/engine.rs`,
  `src/engine/attributes.rs`,
  `src/engine/owners.rs`,
  `src/engine/wait.rs`,
  `src/engine/tests.rs`,
  `src/sys/mod.rs`,
  `src/sys/windows.rs`,
  `tests/guard.rs`,
  `tests/support/shared_process_behavior.rs`,
  `tests/support/testkit.rs`,
  `wiki/Guarantees-and-Limits.md`,
  `wiki/Platform-Support.md`,
  `.github/workflows/ci.yml`,
  `.github/workflows/rust-clippy.yml`,
  and `.github/workflows/release.yml`;
  downloaded the published `0.5.0` `.crate` artifact with
  `curl -sS --fail -A 'monochromatic-vet' -L https://crates.io/api/v1/crates/process-tree-guard/0.5.0/download`,
  matched its SHA-256 to the crates.io checksum,
  read its `Cargo.toml`,
  `Cargo.toml.orig`,
  `.cargo_vcs_info.json`,
  `build.rs`,
  `src/engine.rs`,
  `src/engine/attributes.rs`,
  `src/sys/windows.rs` and `src/lib.rs`;
  queried crates.io and GitHub APIs for version,
  licence,
  dependencies,
  owners,
  repository metadata,
  releases,
  tags,
  commits,
  contributors,
  issues,
  pull requests,
  workflows,
  workflow runs and check runs;
  read `rust-catalog.toml`,
  [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md),
  and the `package/async-prompt/cli` manifest and lockfile;
  ran no candidate code,
  build,
  test,
  binary,
  script,
  Cargo command or Windows guest.
- What is open:
  the supervisor or re-exec process design change is an open preference for the owner;
  every Windows runtime behaviour remains for the Windows guest validation task;
  the `1.0.0` source on `main` is not published to crates.io or tagged as a GitHub release;
  no candidate hard gate was confirmed by runtime evidence;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Candidate and version

- Repository candidate:
  the repository declares `version = "1.0.0"` in `Cargo.toml:4-6`,
  has a library target `process_tree_guard` at `Cargo.toml:41-43`,
  and has a `CHANGELOG.md:17-32` section `1.0.0 (12DEC2026)`.
  GitHub API returned one release,
  `v0.5.0`,
  and a tag `v0.5.0` at commit `95305177cb66b2fa95bdb5222a2eb759280e7fc6`;
  no `v1.0.0` release or tag was returned.
  Repository commit `9e1717be4ed3` has subject `Release 1.0.0`,
  and issue 29,
  `Publish 1.0.0 to crates.io and winget`,
  is open with no comments and says crates.io holds `0.5.0` only.
  The wiki page `wiki/Platform-Support.md:40-41` links to a `v1.0.0` release tag
  that the GitHub releases and tags APIs did not return.
- Published candidate:
  crates.io API returned only version `0.5.0`,
  created and updated 2026-11-05T02:58:36Z,
  with `has_lib: true`,
  `rust_version: "1.88"`,
  `edition: "2021"`,
  `license: "Apache-2.0"`,
  and license metadata `Apache-2.0`.
  The downloaded `.crate` file's SHA-256 is `2cda5a0c5e40fa122306fe57ce8bc3d13a42ad097c5a4fe6d7c0aa83d33a5ce6`,
  matching the crates.io version checksum.
  `.cargo_vcs_info.json:1-6` names commit `95305177cb66b2fa95bdb5222a2eb759280e7fc6`,
  matching tag `v0.5.0`.
- Both versions have the same job-object mechanism:
  the published `0.5.0` source creates the job at `src/engine.rs:417`,
  sets `KILL_ON_JOB_CLOSE` at `src/engine.rs:450-453`,
  updates `PROC_THREAD_ATTRIBUTE_JOB_LIST` at `src/engine/attributes.rs:70-72`,
  creates the child suspended at `src/engine.rs:543-550`,
  and resumes it at `src/engine.rs:584`;
  repository `1.0.0` has the same sequence at `src/engine.rs:431`,
  `src/engine.rs:464-467`,
  `src/engine/attributes.rs:70-72`,
  `src/engine.rs:565-572`,
  and `src/engine.rs:608`.
  Both declare `AssignProcessToJobObject` only under `#[cfg(test)]`
  at `src/sys/windows.rs:239-243` and published `src/sys/windows.rs:222-226`.
  Publication lags the `1.0.0` source on `main`.

## Licence and dependency surface

- Licence:
  `Cargo.toml:11` and published `Cargo.toml.orig:10` declare `license = "Apache-2.0"`.
  `LICENSE` is the Apache License 2.0 text,
  and `NOTICE:1-11` names the Apache-2.0 licence,
  the Rust standard library under MIT or Apache-2.0,
  and the Microsoft C runtime under Microsoft Visual Studio terms.
  crates.io reports `Apache-2.0`.
  No licence term incompatible with the repository's `LGPL-3.0-or-later` requirement was found;
  the vet report screening recorded H4 pass for Apache-2.0 candidates.
- Direct runtime dependencies:
  none.
  `Cargo.toml` has no `[dependencies]` table;
  its only dependency table is `[dev-dependencies]` with a path dependency on itself at `Cargo.toml:102-103`.
  The crates.io dependencies endpoint returned `{"dependencies":[]}`.
  Published `Cargo.toml.orig:54-58` has only the `testkit` feature and the path dev-dependency.
  `Cargo.lock:5-10` lists only package `process-tree-guard` itself.
  The README badge at `README.md:11` states `Third-party crates: 0`,
  and `README.md:24` says it uses no third-party crates.
- Build and artifact surface:
  `build.rs` uses only the standard library.
  On Windows MSVC it writes a `VS_VERSIONINFO` `.res` file itself and prints
  `cargo:rustc-link-arg-bin` entries at `build.rs:346-361`;
  it invokes no resource compiler.
  The Linux opt-in features `linux-ordinary-library` and `linux-separate-service` call `cc`,
  `ar`,
  `gcc` and GNU `ld` from `build.rs`
  when enabled at `build.rs:326-339`;
  a default Windows build does not enter those branches.
  `.cargo/config.toml:9-12` sets `-C target-feature=+crt-static` for Windows MSVC.
  `rg --files` over the clone found no checked-in `.exe`,
  `.dll`,
  `.a`,
  `.so`,
  `.lib` or `.res` file.
  No generated source and no lifecycle script exist in the crate package.
  `CHANGELOG.md:20` notes that `cargo install` from crates.io does not read the
  repository Cargo configuration and links the C runtime dynamically unless `RUSTFLAGS` sets `+crt-static`.
- Published crate contents:
  the `0.5.0` package carries the Rust source under `src/`,
  `build.rs`,
  `Cargo.toml`,
  `Cargo.lock`,
  `README.md`,
  `LICENSE`,
  `NOTICE`,
  `POLICY.md` and `tests/support/testkit.rs`;
  its `include` list at published `Cargo.toml.orig:15` excludes the repository
  integration tests under `tests/guard.rs`,
  `tests/auto.rs`,
  `tests/battery.rs` and `tests/plugins_antigravity.rs`.
- Repository dependency policy:
  `process-tree-guard` is not in `rust-catalog.toml`.
  The crate has no registry dependencies of its own,
  but adding it to `package/async-prompt/cli` as a registry dependency needs a
  catalog entry under [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md).
  `package/async-prompt/cli/Cargo.toml` was not modified.
- Platform gating:
  `src/sys/mod.rs:13-14` emits
  `compile_error!("this build has no proven backend for its target; the proven backend at this version is Windows")`
  on every non-Windows target that does not enable an opt-in Linux feature.
  `async-prompt` targets Linux too,
  so a dependency must be target-gated to Windows.
- Same-author packages:
  none,
  because there are no package dependencies.
  The crates.io owner and sole GitHub contributor is `WikdSolvemProbler`.

## Production source: job creation, kill-on-close and assignment

- Public library surface:
  `src/lib.rs:288-362` exports `run`,
  `run_shell`,
  `run_auto`,
  `extend` and `run_hook` on Windows,
  plus `Shell`,
  `GuardError`,
  `Grant` and `Role`.
  `run` documents its contract at `src/lib.rs:279-286`:
  it runs `command` in a job object,
  ends the whole process tree after `seconds`,
  returns the command's exit code,
  `124` at the deadline,
  or `125` when the owner exits,
  where the owner is the calling process's parent.
  It rejects an empty command and delegates to
  `engine::run_library_job(command, seconds, None, false)` at `src/lib.rs:295`.
  Published `0.5.0` exposes the same entry points at `src/lib.rs:232-300`.
- Job creation and kill-on-close:

```rust
// process-tree-guard@1a22da:src/engine.rs:431,464-467
let job = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
// ...
let mut limits = ExtendedLimitInformation::default();
limits.basic.limit_flags = KILL_ON_JOB_CLOSE; // No breakaway allowed.
checked(SetInformationJobObject(job, EXTENDED_LIMIT_CLASS, &mut limits as *mut _ as *mut c_void,
    std::mem::size_of::<ExtendedLimitInformation>() as u32))?;
```

The flag value is `KILL_ON_JOB_CLOSE: u32 = 0x2000` at `src/sys/windows.rs:419`;
`SetInformationJobObject` and `CreateJobObjectW` declarations are at `src/sys/windows.rs:237-238`.
The comment records that no breakaway flag is set.
The published `0.5.0` source has the same lines at `src/engine.rs:417,450-453`
and constant at published `src/sys/windows.rs:368`.
- Assignment at creation,
  before the child runs:

```rust
// process-tree-guard@1a22da:src/engine/attributes.rs:70-72
checked(UpdateProcThreadAttribute(attributes.as_mut_ptr(), 0, PROC_THREAD_ATTRIBUTE_JOB_LIST,
    attributes.jobs.as_mut_ptr() as *mut c_void, std::mem::size_of::<Handle>(),
    std::ptr::null_mut(), std::ptr::null_mut()))?;
```

```rust
// process-tree-guard@1a22da:src/engine.rs:565-572,608
checked(CreateProcessW(application.as_ptr(), command_line.as_mut_ptr(), std::ptr::null_mut(),
    std::ptr::null_mut(), i32::from(inherited_count > 0),
    CREATE_SUSPENDED | EXTENDED_STARTUPINFO_PRESENT | console_flags | environment_flag,
    environment_pointer, std::ptr::null(), &mut startup.startup, &mut info))?;
// A successful CreateProcessW already placed the child in this Job.
// Set ownership before allocation, observation, or resume can fail.
assigned = true;
drop(attributes); // CreateProcessW has consumed the attributes.
// ...
if ResumeThread(info.thread) == u32::MAX {
```

`PROC_THREAD_ATTRIBUTE_JOB_LIST: usize = 0x0002_000d` and
`CREATE_SUSPENDED: u32 = 0x4` are at `src/sys/windows.rs:424-426`.
The published `0.5.0` source has the same attribute update at `src/engine/attributes.rs:70-72`,
the suspended creation at `src/engine.rs:543-550`,
and the resume at `src/engine.rs:584`.
- No production `AssignProcessToJobObject` call:
  `src/sys/windows.rs:239-243` carries that declaration under `#[cfg(test)]`,
  and its comment says the declaration is retained for unit tests while
  production runs place a process in its job at creation through the attribute list.
  `rg -n 'AssignProcessToJobObject' src --glob '!**/tests.rs'`
  returned only that declaration at `src/sys/windows.rs:243`.
  The published `0.5.0` declaration is likewise `#[cfg(test)]` at published `src/sys/windows.rs:222-226`.
- Termination and close:
  `terminate_and_wait` in `src/engine/wait.rs:435-461` queries job accounting
  and calls `TerminateJobObject(job, code)` at `src/engine/wait.rs:461`
  when the job has active members.
  The engine closes the job handle at `src/engine.rs:700-702` for the CLI
  fallback path and closes all retained handles at `src/engine.rs:727-729` on the returning library path.
  The CLI also calls `TerminateProcess(GetCurrentProcess(), ...)` followed by
  `std::process::abort()` at `src/engine.rs:693-699` when extension cleanup is unconfirmed,
  so the kernel closes the job handle through `KILL_ON_JOB_CLOSE`.
  The documented guarantee at `wiki/Guarantees-and-Limits.md:28-56` says the
  command is created suspended inside the job with `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
  resumed after placement,
  every descendant inherits the job,
  the job carries kill on close and refuses breakaway,
  and cleanup confirms the job is empty within a five-second budget.
- What it watches:
  `src/engine/owners.rs:26-46` obtains the parent process identifier from
  `NtQueryInformationProcess` and opens owner handles;
  `src/engine.rs:512-516` calls `watched_owner_handles`;
  `src/engine/owners.rs:81` lists the system processes that end an automatic ancestor walk.
  The plain library `run` uses `watch_ancestors = false`,
  so it watches the calling process's parent only.
  The guard has no pipe-close input and no API to attach to an existing job or process;
  it ends on child exit,
  deadline,
  or owner exit.

## What it contains: caller itself or only children

- Only children it creates.
  `run`,
  `run_shell`,
  `run_auto` and `run_library_job` all take a command
  argument and create a new job for one child created by `CreateProcessW`;
  no public function takes an existing process handle or job handle,
  and production code never calls `AssignProcessToJobObject`.
  The creation attribute list applies to the one child created at `src/engine.rs:565-568`.
- The crate's own unit test proves the separation:

```rust
// process-tree-guard@1a22da:src/engine/tests.rs:774-796
AFTER_CREATE.with(|hook| *hook.borrow_mut() = Some(Box::new(move |job, child| {
    let mut child_member = 0;
    let mut host_member = 0;
    let before = unsafe { WaitForSingleObject(child, 0) };
    let child_call = unsafe { IsProcessInJob(child, job, &mut child_member) };
    let host_call = unsafe { IsProcessInJob(GetCurrentProcess(), job, &mut host_member) };
    let after = unsafe { WaitForSingleObject(child, 0) };
    recorder.set(Some((before, child_call, child_member, host_call, host_member, after)));
})));
// ...
assert_eq!(observation, Some((WAIT_TIMEOUT, 1, 1, 1, 0, WAIT_TIMEOUT)),
    "{}: the same live child is already in the Job and the calling host is outside it", label);
```

The test name is `the_created_child_is_already_in_its_private_job_before_its_first_resume`
at `src/engine/tests.rs:762-799`.
- Consequences for the async-prompt worker:
  if the worker process itself calls `process_tree_guard::run` for a child command,
  that child and its descendants are in a new job,
  while the worker and its other children stay outside it;
  each call creates a separate job and blocks the calling thread until the command exits,
  the deadline passes,
  or the owner exits.
  To place the worker and every process it starts in one job,
  an extra guard or launcher process must start the worker as its job child,
  for example the `process-tree-guard` command with a `--timeout`,
  or a parent library call that wraps a re-executed worker.
  That extra process is a design change under H5 and an open preference for the owner,
  matching the supervisor requirement recorded for `process-wrap`,
  `command-group` and `processkit`.

## Provenance and release mapping

- Repository:
  `https://github.com/WikdSolvemProbler/process-tree-guard`,
  public,
  not archived,
  default branch `main`,
  created 2026-11-05T01:05:00Z,
  pushed 2026-12-14T02:58:52Z,
  latest commit on `main` at access time `1a22da6927e6423689e91d20f802a1c6fd30e758`
  dated 2026-12-13T01:36:54-05:00 with subject `Move the reference documentation to the wiki`.
  GitHub contributor API lists one contributor,
  `WikdSolvemProbler`.
- Published `0.5.0` artifact:
  downloaded `.crate` SHA-256 matches crates.io checksum
  `2cda5a0c5e40fa122306fe57ce8bc3d13a42ad097c5a4fe6d7c0aa83d33a5ce6`;
  `.cargo_vcs_info.json:1-6` names commit `95305177cb66b2fa95bdb5222a2eb759280e7fc6`,
  matching GitHub tag `v0.5.0`;
  crate metadata reports publisher `WikdSolvemProbler`
  (Peter Shiller) with GitHub username match.
  The job-object source lines in the published package match the same mechanism read in the repository clone.
- Build and release provenance:
  no third-party crates,
  no generated source,
  no prebuilt artifact,
  and `build.rs` only writes version resources on Windows MSVC.
  Workflow actions in `.github/workflows/ci.yml` and `.github/workflows/release.yml` are pinned to full commit hashes;
  `CHANGELOG.md:31` says every released file carries a build provenance attestation,
  and `.github/workflows/release.yml` verifies that a tag names the tagged
  commit on `main` and that the named CI push run passed before drafting a release.
  `SECURITY.md:14-16` states that the programs open no network connection and send no data,
  and that one maintainer handles every report.
  No TCP/IP network API was found in the production source search;
  the extension channel uses local named pipes on Windows and Unix domain sockets in the optional Linux components.
- Release state discrepancy:
  crates.io holds `0.5.0` only and GitHub releases and tags return `v0.5.0` only,
  while `main` declares `1.0.0` and `CHANGELOG.md` has a `1.0.0` section.
  Issue 29 tracks publishing `1.0.0` to crates.io and winget and is open.
  A consumer depending on the registry crate gets `0.5.0`;
  using the `1.0.0` job and cleanup changes requires a pinned Git revision or a later publish.

## Tests and CI

- Test suites in the repository:
  `.github/workflows/ci.yml:275-314` builds `x86_64-pc-windows-msvc`,
  runs library tests with `cargo test --release --locked --lib`,
  and runs four integration test targets:
  `guard`,
  `auto`,
  `battery` and `plugins_antigravity`,
  with feature `testkit` and `--test-threads=1`.
  `.github/workflows/ci.yml:350-428` runs the complete Windows x64 suite through `tests/run_tests.py`,
  including Python test families.
  `.github/workflows/ci.yml:430-508` builds and tests the
  `aarch64-pc-windows-msvc` target on a Windows 11 Arm64 runner.
  `.github/workflows/ci.yml:63-97` runs `cargo check` with `-D warnings`
  for `x86_64-pc-windows-msvc`,
  `aarch64-pc-windows-msvc`,
  `i686-pc-windows-msvc` and `x86_64-pc-windows-gnu`;
  `.github/workflows/ci.yml:98-160` checks the minimum Rust version 1.88
  and exercises the opt-in Linux components.
  `.github/workflows/rust-clippy.yml:17-32` runs
  `cargo clippy --locked --all-targets --all-features --target x86_64-pc-windows-msvc`.
  GitHub API reports a successful `ci` workflow run and `clippy` check on
  commit `1a22da6927e6423689e91d20f802a1c6fd30e758`,
  and successful CodeQL check runs;
  those are GitHub's reports,
  not a run performed by this record.
- Job-object tests read in the repository:
  `tests/guard.rs:5` gates the integration suite on Windows.
  `tests/guard.rs:82-83` and `tests/support/shared_process_behavior.rs:50-69` run
  `g19_g20_descendant_killed_on_timeout_and_normal_exit`,
  which starts a child that records its process identifier and checks it is
  dead on return after timeout and after normal exit.
  `tests/guard.rs:87-107` (`g28`) checks a slow-to-exit child holding memory is gone when the guard returns.
  `tests/guard.rs:110-126` (`g21`) kills the guard and asserts its child does not outlive the killed guard.
  `tests/guard.rs:143-156` (`g25`) exits the owner process and asserts the child is dead.
  `tests/guard.rs:159-164` (`g26`) passes creation flag `0x01000000` to ask for
  job breakaway and asserts the child fails with `WinError 5`.
  `tests/guard.rs:583-596` (`g43`) runs the library call and checks the command code and exit `124` at the deadline.
  `tests/guard.rs:634-648` (`g44`) exits the parent during a library call and
  checks the call returns `125` and the command is dead.
  `src/engine/tests.rs:762-799` checks the child is in the job and the calling host is outside it before first resume.
  Published `0.5.0` packages exclude these integration tests from the crate
  archive except the test helper source at `tests/support/testkit.rs`.
- Fuzzing,
  mutation and coverage:
  `rg -n -i 'fuzz|proptest|mutation|mutants' Cargo.toml .github src tests` found no fuzzing target,
  no property-test dependency,
  no mutation-testing workflow or configuration,
  and no coverage configuration or published coverage report;
  the only matches were comments using the word `mutation`.
  Those absences are reported inline.
- Test gaps for this use:
  no test in the repository exercises the async-prompt design's pipe close,
  the PowerShell host exit or kill,
  the worker as a job child under a separate guard process,
  or a prompt cycle with `git` and its children.
  Those remain for Windows guest validation.

## Maintenance sample

- Repository metadata at access time:
  not archived,
  default branch `main`,
  created 2026-11-05,
  pushed 2026-12-14,
  one star,
  no forks,
  open issues count returned by GitHub is six,
  and crates.io reports twelve downloads.
- Issues created or updated in the last 12 months:
  fewer than 20 exist,
  so all were inspected through the GitHub issues API with `state=all`.
  Every issue is authored by `WikdSolvemProbler` with author association `OWNER`;
  no issue reporter outside the maintainer appears.
  Open issues are owner roadmap or release items:
  `Publish 1.0.0 to crates.io and winget`,
  `Sign Windows release binaries with Authenticode`,
  `Windows speed acceptance and public benchmark package`,
  `Linux backend`,
  `macOS backend`,
  and `Run deferred macOS administrator credential and UID-quota tests`.
  Closed issues are owner tasks from the first days of the repository,
  including `Native ARM64 Windows build`,
  `Per operating system seam`,
  `Short command name: ptg`,
  `Lockout of the password exception across runs`,
  `Timing-dependent library test: deep_owner_expiry_after_existing_timer_preserves_native_last_error`,
  and `Redesign tests G62, G72, G80 and G83`.
  Comment activity in the sample is only on issue 7,
  with five comments,
  and issue 2,
  with three comments;
  every comment author is `WikdSolvemProbler`.
  No external bug report,
  no stale unanswered external report and no public security report appears in the sample.
- Pull-request sample:
  the ten most recently updated pull requests were inspected through the GitHub pulls API:
  numbers 32,
  25,
  31,
  30,
  28,
  27,
  26,
  24,
  23 and 22.
  Every one is authored and merged by `WikdSolvemProbler`,
  has zero issue comments and zero review comments,
  and closed within the same day or within three days of creation.
  No external review,
  external contributor or unmerged external fix appears in the sample.
  All repository contributors returned by the GitHub contributors API are one account,
  `WikdSolvemProbler`.
- Releases,
  publish and changelog:
  latest crates.io version is `0.5.0`,
  published 2026-11-05;
  latest GitHub release is `v0.5.0`,
  published 2026-11-05;
  `CHANGELOG.md` lists `0.5.0` and `1.0.0` and records job-object containing behaviour and the 1.0.0 cleanup changes;
  `main` has `1.0.0` source dated 2026-12-13,
  and issue 29 remains open to publish it.
- Maintenance classification:
  active single-maintainer source development with recent commits and green CI on the recorded commit,
  but low-signal public tracker support because every issue,
  comment and pull request in the sample is from the sole maintainer,
  the repository has no external contributors or reviews,
  and the registry release lags `main`.
  It is not abandoned;
  SECURITY.md states one maintainer with a seven-day acknowledgement target
  and fixes on the latest release only,
  and the sampled owner issues and pull requests show recent owner work.
  Maintenance concentration is total in the sample:
  one author and one merger for the PR sample,
  one issue author,
  and one contributor account.

## What it adds beyond the job object

- Supervisor or re-exec process:
  required to place the async-prompt worker itself in a job.
  The crate cannot assign the caller or an existing process;
  containing the worker and its descendants in one job requires an extra guard
  or launcher process in front of the worker,
  or a re-exec arrangement where a parent call wraps the worker as a child.
  This is the same supervisor design change recorded for `process-wrap`,
  `command-group` and `processkit`.
- Async runtime:
  none.
  The crate has no `tokio`,
  `futures` or other async dependency,
  uses `std::thread` for extension,
  authentication and diagnostics workers,
  and exposes a synchronous `run` that blocks until the child exits,
  the deadline passes,
  or the owner exits.
- Sandbox:
  none.
  `README.md:58-60` states the guard bounds time only,
  sets no process count,
  memory or CPU cap,
  is not a boundary against a hostile process of the same user,
  and does not end remote,
  container or WSL processes.
  `wiki/Guarantees-and-Limits.md:76-92` repeats that the job is set with `KILL_ON_JOB_CLOSE` and no resource caps,
  and that services such as WMI,
  Task Scheduler or COM can create a process outside the job.
  The CLI self-hardening ACL measures at `wiki/Guarantees-and-Limits.md:94-110` are CLI protections,
  not a sandbox,
  and returning library calls do not harden their host.
- Deadline,
  owner watch and extension:
  every library run requires a finite positive `seconds` value and
  documents a maximum from `MAX_SECONDS` at `src/lib.rs:279-286`
  and `src/deadline.rs`;
  `README.md:61` states a plain run ends at its fixed deadline of at most 86400 seconds.
  The engine watches the calling process's parent,
  or in automatic mode every live ancestor,
  and ends the tree with `125` when an owner exits.
  The optional `--extendable` mode adds a local named-pipe hold protocol,
  audit log,
  rate limits,
  eight holds per process,
  and Windows Hello or password approval for caps above the default;
  those are exposed through `extend` and the CLI,
  not used by plain `run`,
  but their modules are compiled into the Windows library.
- Hook and plugin surface:
  `src/lib.rs:357-362` exports `run_hook`,
  and `src/plugins.rs` plus `src/hook/` implement PretoolUse,
  Cursor,
  Antigravity and PowerShell auto hook modes with a policy file.
  `README.md:69-71` and `integrations/README.md:3-5` point to those vendor hook examples.
  Those features are extra surface beyond one job object.
- Installation and platform extras:
  the repository ships PowerShell install and uninstall scripts,
  five Windows binaries,
  version resources,
  and opt-in Linux x64 C components built by `build.rs`.
  The crate's own package includes all `src/` modules under `include` at `Cargo.toml:16-37`,
  including authentication,
  hooks,
  plugins and extension code,
  even when a consumer calls only `run`.

## Screening hard gate outcome

- Category fit:
  pass.
  The package has a Cargo library target `process_tree_guard` at `Cargo.toml:41-43`,
  crates.io metadata reports `has_lib: true`,
  and the job-object engine is in that library.
  It is not a binary-only package.
- H1 worker and descendants end at prompt end and host exit or kill:
  pass at source level with a supervisor process.
  With the worker started as the guard's child,
  the job sets `KILL_ON_JOB_CLOSE`,
  sets no breakaway flag,
  places the child in the job at creation,
  resumes it after placement,
  and terminates the job or closes the handle,
  so descendants end with the tree;
  a killed guard closes its job handle through kill-on-close.
  Prompt end through the design's pipe is not a guard input:
  the worker must observe the pipe close and exit,
  or the shell must stop the guard,
  for the guard's cleanup to run.
  Direct worker-only use leaves the worker outside the job and fails the one-job requirement.
- H2 one job object containing the worker and every process it starts:
  pass only in the supervisor arrangement.
  The crate cannot contain the caller itself;
  the source and the engine unit test show the creating host stays outside the
  job and only the created child is inside.
  With a supervisor or re-exec parent holding the job,
  the worker is that child and all its descendants inherit the job.
- H3 no process number stored by the shell,
  no shell job-control change,
  no inter-prompt process:
  pass with a per-prompt supervisor.
  The guard closes its job by handle close or `TerminateJobObject`;
  it stores no process number for ending;
  it does not change shell `$!` or job control;
  and a per-prompt guard exits with its prompt.
  The extra guard process itself is the design change recorded under H5.
- H4 inspectable source,
  licence compatible with `LGPL-3.0-or-later`,
  prebuilt artifact maps to source:
  pass.
  Source is public at commit `1a22da6927e6423689e91d20f802a1c6fd30e758`;
  licence is `Apache-2.0`;
  the published `0.5.0` crate checksum matches and its `.cargo_vcs_info.json` names tag `v0.5.0` commit;
  the job-object source lines match in both the published crate and the clone;
  no prebuilt artifact is used.
- H5 accepted design prompt cycle:
  open preference for the owner.
  The crate needs an extra supervisor or launcher process to put the worker itself in a job,
  and it adds a fixed per-run deadline and owner watch beside the design's pipe and PowerShell host lifetime.
  The extra process and the deadline choice must be stated to the owner before adoption,
  not added silently;
  this matches the vet report's open preference for the other child-wrapping candidates.
- High-trust inspectability and security boundary:
  pass at source level with a recorded limit.
  The source is public,
  uses no third-party crates,
  and its job path touches Win32 job,
  process creation and owner-watch calls.
  The programs state no network connection and no telemetry at `README.md:65-67` and `SECURITY.md:14-16`;
  the source search found local named pipes and Unix domain sockets for the extension channel,
  not a TCP/IP network API.
  The crate is a lifetime guard,
  not a hostile-process sandbox,
  and it states that limit at `README.md:58-60` and `wiki/Guarantees-and-Limits.md:86-92`.
  Its compiled surface includes authentication,
  hook,
  plugin and extension modules that the plain `run` path does not call,
  which must be weighed in later scoring.
- Required platform:
  pass at source level.
  Windows x86-64 is the crate's proven backend,
  with `README.md:34` saying the programs are tested on Windows 11 and built
  for Windows 10 and later for x64 and Arm64.
  CI builds and runs the library and integration targets on `x86_64-pc-windows-msvc`,
  and GitHub reports a successful `ci` workflow run on the recorded commit;
  this record did not run them.
- Reproducible validation path:
  pass at screening and source level.
  The crate builds from inspectable source with Cargo and Rust 1.88 or later,
  has no third-party registry dependencies,
  and has Windows x64 CI and integration tests.
  The actual Windows guest validation of the supervisor arrangement,
  prompt-end pipe close,
  PowerShell host kill,
  nested job behaviour and the crate's own Windows tests remains to run.

## Outcome and reason

No screening hard gate failed in targeted source evidence.
`process-tree-guard` is hard-gate confirmed at source level and becomes a
finalist for the Windows guest validation task,
not validated,
scored or recommended.
The deciding evidence is that the library creates a Windows job object with `CreateJobObjectW`,
sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `SetInformationJobObject`,
refuses breakaway,
places a suspended child in the job at creation through `PROC_THREAD_ATTRIBUTE_JOB_LIST`,
resumes it after placement,
terminates or closes the job at the end of a run,
and has Windows x64 tests and CI for descendant cleanup,
breakaway refusal,
killed-guard cleanup,
owner exit and library deadline behaviour.
The deciding limit is that it cannot contain the caller itself:
the production source never calls `AssignProcessToJobObject`,
its only assignment is the creation-time job list for the child it starts,
and its own unit test asserts the calling host stays outside the job.
Containing the async-prompt worker and all its descendants therefore requires
an extra supervisor or launcher process under H5,
which is an open preference for the owner,
not an adopted design change.
Items for the Windows guest validation task:
the supervisor arrangement and pipe-close path at prompt end,
PowerShell host exit and kill,
nested job behaviour,
worker and `git` descendants,
the fixed deadline choice,
and the crate's own Windows x64 suite.
Maintenance and surface concerns for later scoring:
single maintainer with no external contributors or reviews,
`1.0.0` source not yet published to crates.io or released on GitHub,
a much larger compiled surface than one job object,
including authentication,
hooks,
plugins and an extension protocol,
and the required repository catalog entry.
Items recorded for later scoring only and not scored here:
crate size and dependency count are zero third-party crates,
and the job-object path is short relative to the full crate surface.

## Open questions and limits

- No candidate code was executed by this run:
  no build,
  test,
  binary,
  Cargo command,
  script or Windows guest run.
  The observed CI and check results are GitHub's reports on the recorded commit,
  not runs performed here.
- No Windows guest validated the supervisor path,
  the design's pipe close,
  PowerShell host exit or kill,
  prompt cycles,
  `git` children,
  or nested job behaviour.
- The published `.crate` is `0.5.0`;
  the `1.0.0` source on `main` is not tagged as a release or published to crates.io at the access date.
  The job-object path was read in both versions,
  but the complete diff between `0.5.0` and `1.0.0` was not reviewed line by line.
  Issue 29 remains open for publishing `1.0.0`.
- The published crate archive contains unit-test source files under `src/`
  but excludes the repository integration test targets from its package;
  the integration tests were read in the repository clone,
  not run from the crate archive.
- The maintenance sample is the GitHub API view at one access date.
  Every issue in the last 12 months and the ten most recently updated pull requests were inspected,
  with no external reporter,
  reviewer or contributor observed;
  low tracker activity is low-signal evidence and not proof of maintenance health.
- The security statement that the programs open no network connection and
  send no data is quoted from `README.md:65-67` and `SECURITY.md:14-16`;
  the production source search found no TCP/IP network API,
  but this was not a network-capture test and no runtime probe ran.
- Dependency resolution and transitive licence closure were not run because
  the crate has no registry dependencies and no candidate build ran;
  manifests,
  lockfile and crates.io dependency metadata show none.
- No second agent or second-vendor reviewer checked this record.
  It is unapproved and non-final.
