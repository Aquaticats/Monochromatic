# Targeted source evidence: `crabpot-windows` 0.11.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `crabpot-windows` `0.11.0`,
  part of the `crabpot` workspace,
  source repository [`shep-pm/crabpot`](https://github.com/shep-pm/crabpot),
  crates.io checksum `b8fc7128e67f20b6e1bb3fa87b204d4c444a85f341e943005c14945c65c686f5`,
  published 2026-11-10T06:03:39.620563Z.
- Pinned source revision:
  shallow clone of `shep-pm/crabpot` at commit `020c147b798f495846a8c8b209ddc89451f113bb`
  (`chore: release v0.11.0 (#352)`,
  committed 2026-11-10T06:03:03Z),
  whose tree is `89464544b4c49a3a10783ab019f72f873caddce5`.
  GitHub tag `crabpot-windows-v0.11.0` points at commit `01e37042f3a3ac60dfce1edd9ccc1541d009355e`
  (`chore: release v0.11.0`,
  committed 2026-11-10T03:50:14Z),
  whose tree is the same tree;
  the compare API reports the merge commit one commit ahead with no file difference.
  The clone was made with `gh repo clone shep-pm/crabpot <scratch>/crabpot -- --depth 1`;
  the scratch path expires and is not cited as evidence.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends`,
  `Each shell`,
  `How it is built` and `Not decided`;
  hard constraints H1 to H5 come from the vet report section `Context and hard constraints`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a shell hook and prompt worker;
  native Win32 FFI and copied upstream code boundary;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:05:00-05:00.
- Last updated:
  2026-12-20T21:14:35-05:00.
- Access date for every external URL and API read in this record:
  2026-12-20.
- Evidence environment:
  working directory `/home/user/Monochromatic` on Linux x86-64.
- What was done and checked:
  cloned `shep-pm/crabpot` at commit `020c147b798f495846a8c8b209ddc89451f113bb` with `gh repo clone ... -- --depth 1`;
  read the repository tree,
  `Cargo.toml`,
  `Cargo.lock`,
  `NOTICE`,
  the licence files,
  `crates/crabpot-windows/Cargo.toml`,
  `crates/crabpot-windows/src/lib.rs`,
  `crates/crabpot-windows/srt-win/src/job.rs`,
  `launch.rs`,
  `logon.rs`,
  `cli.rs`,
  `runner.rs`,
  `state_db.rs`,
  `PATCHES.md`,
  `CHANGELOG.md`,
  `docs/adr/0005-srt-win-comes-in-under-crabpots-name-not-upstreams.md`,
  `docs/adr/0015-crabpot-windows-is-published-with-upstreams-modules-private-to-it.md`,
  `.github/workflows/test.yml`,
  the other four workflows,
  `srt-win/ci/smoke-kill.ps1`,
  `harness/src/win32.rs`,
  `harness/src/probe/windows.rs`,
  `harness/tests/cases.rs`,
  `crates/crabpot/Cargo.toml`,
  `crates/crabpot/src/lib.rs`,
  `crates/crabpot/src/run.rs`,
  `crates/crabpot/src/windows/mod.rs`,
  `crates/crabpot/tests/windows_sandbox.rs` and `README.md`;
  queried crates.io for the crate,
  its version record,
  checksum and dependencies;
  queried GitHub for repository metadata,
  releases,
  tags,
  issues,
  pull requests,
  their comments,
  reviews and events,
  commits,
  and the upstream `anthropics/sandbox-runtime` commit and repository;
  read `rust-catalog.toml`,
  [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md),
  and the `package/async-prompt/cli` manifest and lockfile;
  ran no candidate code,
  build,
  test,
  script,
  cargo command or Windows guest.
- What is open:
  no Windows runtime behaviour was exercised;
  whether the owner would ever accept a sandbox user,
  WFP firewall filters,
  elevated install,
  restricted-token worker,
  isolated desktop and extra broker and runner processes;
  every finalist validation item;
  scoring,
  sensitivity,
  ranking and recommendation are not done.

## Licence and dependency surface

- Licence:
  `crates/crabpot-windows/Cargo.toml:8-11` declares `license = "Apache-2.0"`.
  It explains that `srt-win/` is upstream's Apache-2.0 source and almost all of the crate,
  so the crate carries that licence alone rather than the workspace's `MIT OR Apache-2.0`.
  `NOTICE:1-18` carries the TurtIeSocks copyright and the Anthropic Sandbox
  Runtime attribution and says `srt-win/` is upstream's source byte for byte
  at commit `aceba124fd725f4a43d7016ed3f5651d61f83115`,
  with changes listed in `crates/crabpot-windows/PATCHES.md`.
  `LICENSE-APACHE` is the Apache License 2.0 text.
  The workspace root `Cargo.toml:12` declares `license = "MIT OR Apache-2.0"`,
  but the crate manifest and crates.io version record report `Apache-2.0` alone.
  The upstream repository `anthropics/sandbox-runtime` reports `Apache-2.0`
  and is not archived.
  Apache-2.0 is permissive and compatible with the repository's `LGPL-3.0-or-later` licence for hard constraint H4;
  the `NOTICE` must be retained on distribution.
- Direct dependencies at `crates/crabpot-windows/Cargo.toml:23-76`:
  on every host,
  `crabpot-core` (workspace path `crates/crabpot-core`,
  same workspace),
  `serde` `1` with `std` and `derive`;
  on `cfg(windows)`,
  `anyhow` `1`,
  `clap` `4` with `derive`,
  `serde` `1` with `derive`,
  `serde_json` `1`,
  `windows` `0.62.2` with twenty-seven features including `Win32_Foundation`,
  `Win32_System_JobObjects`,
  `Win32_System_Threading`,
  `Win32_System_StationsAndDesktops`,
  `Win32_System_Services`,
  `Win32_System_Pipes`,
  `Win32_System_RemoteDesktop`,
  `Win32_Security`,
  `Win32_Security_Authorization`,
  `Win32_NetworkManagement_WindowsFilteringPlatform`,
  `Win32_Networking_WinSock`,
  `Win32_UI_Shell` and `Win32_UI_WindowsAndMessaging`;
  and `rusqlite` `0.40` with `bundled`.
  Dev dependency:
  `serde_json` (workspace).
  Feature:
  `test-hooks`,
  default off,
  exposes test-only CI smoke hooks at `crates/crabpot-windows/Cargo.toml:30-33`.
- Transitive runtime surface recorded from `Cargo.lock` and manifests:
  `crabpot-core` `0.11.0` depends on `serde`,
  `serde_json`,
  `serde_path_to_error`,
  `tokio` `1` with `rt`,
  `net`,
  `io-util`,
  `time` and `sync` features,
  `httparse`,
  `getrandom` `0.4`,
  and on Windows `windows-sys` `0.61` with foundation,
  IP helper,
  NDIS and Winsock features
  (`crates/crabpot-core/Cargo.toml:20-50`).
  It also has optional `schemars` behind its default-off `schema` feature.
  `rusqlite` `0.40.2` with `bundled` brings `libsqlite3-sys` `0.38.2`,
  whose bundled feature compiles the sqlite3 C amalgamation through `cc`;
  `Cargo.lock` records `cc` `1.10.0`,
  `pkg-config` `0.3.34` and `vcpkg` `0.2.15` under `libsqlite3-sys`.
  `windows` `0.62.2` brings `windows-collections`,
  `windows-core`,
  `windows-future`,
  `windows-numerics` and their proc-macro dependencies.
  `Cargo.lock` was resolved with `tokio` `1.54.1`,
  `windows` `0.62.2`,
  `windows-sys` `0.61.2`,
  `rusqlite` `0.40.2` and `libsqlite3-sys` `0.38.2`.
  The crate's own source tree contains no `build.rs`,
  no generated source,
  no Wasm,
  no prebuilt binary and no downloaded artifact;
  the only native build step is the bundled sqlite3 C source compiled by `libsqlite3-sys`'s dependency build script.
  The repository's `Cargo.lock` closure reachable from the `crabpot-windows`
  lock entry contains many more packages when dev dependencies are included;
  no build ran,
  so the minimal dependency-only closure in a dependent was not recomputed.
- Repository dependency policy:
  `crabpot-windows` and `crabpot-core` are not in `rust-catalog.toml`.
  The catalog holds `anyhow = ">=1.0.105"`,
  `clap = ">=4.6.10"`,
  `rusqlite = ">=0.44.0"`,
  `serde = ">=1.0.230"`,
  `serde_json = ">=1.0.157"`,
  `tokio = ">=1.54.2"` and `windows = ">=0.101.0"`
  (`rust-catalog.toml:46,55,118,129-130,141,163`).
  The crate's manifests and lock resolve `windows` `0.62.2` and `rusqlite` `0.40.2`,
  below those catalog floors;
  `anyhow`,
  `clap`,
  `serde`,
  `serde_json` and `tokio` use open `1`/`4` requirements that can resolve above their floors.
  `crabpot-windows` also pulls `crabpot-core`,
  so entering it needs catalog entries for both workspace crates and resolution changes for `windows` and `rusqlite`.
  [`rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md)
  requires every registry dependency to come from the catalog,
  so a later adoption would need that catalog work;
  this record treats that as a later integration concern,
  not a source hard-gate failure.
- Same-author packages:
  `crabpot-core` is in the same workspace and authored by the same project;
  the other direct dependencies are external projects.
  The only crates.io publisher listed for `crabpot-windows` `0.11.0` is `TurtIeSocks`.
- Source size:
  `wc -l` over `crates/crabpot-windows` `.rs` files reports 33,541 lines,
  almost all of it copied upstream `srt-win` code;
  `srt-win/src/job.rs` is 123 lines,
  `launch.rs` 986,
  `logon.rs` 1,274,
  `cli.rs` 3,996,
  `acl.rs` 3,141,
  `profile.rs` 3,887 and `state_db.rs` 2,783.
  The crate's own `src/lib.rs` is 149 lines and re-exports private upstream modules.

## Public library surface and additions beyond the job object

- The published crate is a Cargo library crate:
  crates.io reports `has_lib = true`,
  `bin_names = []` and source repository `shep-pm/crabpot`;
  `PATCHES.md:146-150` says upstream's `main.rs` is copied but not built.
  A program can add `crabpot-windows` as a dependency and link its public API.
- But the job object is not in that public API.
  `crates/crabpot-windows/src/lib.rs:37-38,50-61,67-72` exports only:

```rust
// crabpot@020c147b798f:crates/crabpot-windows/src/lib.rs:37-38,50-54,56-61,67-72
pub mod env;
pub mod fs_access;
...
#[cfg(windows)]
#[allow(dead_code)]
#[path = "../srt-win/src/lib.rs"]
mod srt_win;
...
#[cfg(windows)]
pub use srt_win::logon::sandbox_can_read;

// What the facade links: upstream's multicall entry point and its sentinel.
#[cfg(windows)]
pub use srt_win::{SRT_WIN_DISPATCH_ARG1, run_from_args};
...
#[cfg(windows)]
pub(crate) use srt_win::{
    acl, ambient, cert_store, cli, dpapi, install, job, launch, logon, path_id, persist, probe,
    profile, profile_plan, reg, runner, sam, self_protect, sid, state_db, token, user, util, wfp,
    winsta,
};
```

The `srt_win` module is private,
and its `job`,
`launch`,
`logon` and `cli` modules are `pub(crate)` re-exports only.
A dependent program cannot name `Job`,
`Job::new`,
`Job::assign`,
`launch::run_lockdown` or `logon::spawn_runner`.
`ADR-0015:5` states the published surface is exactly `env`,
`fs_access`,
`sandbox_can_read`,
`run_from_args` and `SRT_WIN_DISPATCH_ARG1`,
with upstream's 25 modules private.
`docs/adr/0005-srt-win-comes-in-under-crabpots-name-not-upstreams.md:10`
records the objection to putting upstream's internal API on crates.io.
- The only public Windows route to the job object is `run_from_args`,
  the full `srt-win` CLI dispatcher.
  `crates/crabpot-windows/srt-win/src/cli.rs:77-106` parses the CLI,
  accepts `install`,
  `uninstall`,
  `status`,
  `user`,
  `wfp`,
  `acl`,
  `profile`,
  `exec` and hidden `runner` and `probe` subcommands
  (`cli.rs:115-374`),
  and can call `std::process::exit` from inside dispatch
  (`cli.rs:32-37`).
  Its `exec` arm is a two-hop sandbox launch:
  it reads the credential and setup marker and exits 15 if the sandbox is not provisioned
  (`cli.rs:2762-2775`),
  checks the Secondary Logon service (`cli.rs:2778-2789`),
  creates a per-exec isolated desktop and pipes,
  starts `runner` as the `srt-sandbox` user through `CreateProcessWithLogonW` (`cli.rs:2955-2972`;
  `logon.rs:1-9,545-564`),
  and the runner builds a restricted token,
  self-protects,
  spawns the target under the job and waits
  (`logon.rs:118-141`;
  `launch.rs:113-141`).
- What using it would add beyond the job object:
  - a broker process (the caller of `run_from_args exec`) and a runner process
    launched under a separate local `srt-sandbox` account through the Secondary Logon service;
  - a one-time elevated `windows-install` step creating the sandbox user,
    WFP network filters and profile read grants,
    with a UAC prompt
    (`README.md:182-203`;
    `cli.rs:117-164`);
  - a restricted token,
    process and thread self-protection,
    a non-interactive per-exec desktop,
    process-mitigation policies and a handle whitelist
    (`launch.rs:139-154,198-243,263-293`);
  - UI restrictions inside every job:
    clipboard read and write,
    cross-job USER/GDI handles,
    global atoms,
    system parameters,
    display settings,
    desktop switching and `ExitWindows`
    (`job.rs:61-86`);
  - persistent ACL and placeholder state in a SQLite database through
    `rusqlite` with the bundled sqlite3 C amalgamation
    (`job.rs` does not use it;
    `state_db.rs:1-50` and `Cargo.toml:70-76`);
  - an async runtime in the build graph through `crabpot-core`'s `tokio` dependency,
    although the job path itself is synchronous;
  - a WFP firewall and network proxy surface around the worker and every command it starts.
  This is not a job-object library with a small wrapper;
  it is the Windows sandbox backend of `crabpot`,
    whose job object is an internal containment detail.
- Caller containment:
  `Job` creates an unnamed kill-on-close job and has only `assign(&self, proc: HANDLE)`;
  it has no current-process assignment method
  (`crates/crabpot-windows/srt-win/src/job.rs:34-100`).
  The only callers assign child process handles:
  `logon.rs:528,649` assigns the runner child to the broker-to-runner job,
  and `launch.rs:169,307` assigns the spawned target child to the runner-to-child job.
  It cannot contain the caller itself;
  it contains only children its own broker or runner starts.

## Production source: job creation, kill-on-close and assignment

- Primary URL:
  `https://github.com/shep-pm/crabpot/tree/020c147b798f495846a8c8b209ddc89451f113bb`;
  the relevant path is `crates/crabpot-windows/srt-win/src/job.rs`
  at commit `020c147b798f495846a8c8b209ddc89451f113bb`.
- `Job::new` creates the job with `CreateJobObjectW`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` through `SetInformationJobObject(JobObjectExtendedLimitInformation)`,
  conditionally adds `JOB_OBJECT_LIMIT_BREAKAWAY_OK` when `breakaway_ok` is true,
  and then sets `JOBOBJECT_BASIC_UI_RESTRICTIONS`:

```rust
// crabpot@020c147b798f:crates/crabpot-windows/srt-win/src/job.rs:43-59
    pub fn new(breakaway_ok: bool) -> Result<Self> {
        // Wrap the raw handle in `Self` immediately so a `?` from
        // either `SetInformationJobObject` below still closes it.
        let job = unsafe { Self(CreateJobObjectW(None, None).context("CreateJobObjectW")?) };
        unsafe {
            let mut ext: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            ext.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if breakaway_ok {
                ext.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_BREAKAWAY_OK;
            }
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &ext as *const _ as *const c_void,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .context("SetInformationJobObject(KILL_ON_JOB_CLOSE)")?;
```

```rust
// crabpot@020c147b798f:crates/crabpot-windows/srt-win/src/job.rs:96-99,117-122
    /// Assign a (suspended) process to the job.
    pub fn assign(&self, proc: HANDLE) -> Result<()> {
        unsafe { AssignProcessToJobObject(self.0, proc).context("AssignProcessToJobObject") }
    }
...
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
```

- The broker-to-runner job at `logon.rs:519-529` uses `Job::new(true)`,
  so its job allows the runner to break away when starting the target child.
  The runner-to-child job at `launch.rs:167-169` uses `Job::new(false)`,
  so the target cannot break away.
  The runner creates the target suspended with
  `CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | breakaway`
  (`launch.rs:263-293`),
  where `breakaway` is `CREATE_BREAKAWAY_FROM_JOB` when the caller is in a job
  (`launch.rs:171-185`),
  then assigns the child handle and resumes the thread:

```rust
// crabpot@020c147b798f:crates/crabpot-windows/srt-win/src/launch.rs:296-320,330-335
    // The child exists, suspended, NOT yet in the job. Wrap it
    // in a guard so any `?` from here to `defuse()` terminates
    // it — `KILL_ON_JOB_CLOSE` can't help until after `assign`.
    let mut child = SpawnedChild::new(pi);

    // 10) Assign to job → resume. ...
    if let Err(e) = job.assign(child.process()) {
        ...
        return Err(e).with_context(|| {
            format!(
                "AssignProcessToJobObject(child) — \
                 caller_in_job={caller_in_job} breakaway={} \
                 child_in_any_job={in_any} child_in_our_job={in_ours}",
                breakaway.0 != 0,
            )
        });
    }
    ...
    let prev_suspend = unsafe { ResumeThread(child.thread()) };
    if prev_suspend == u32::MAX {
        return Err(anyhow!("ResumeThread: {}", std::io::Error::last_os_error()));
    }
    // From here the job owns lifetime; disarm terminate-on-drop.
    child.defuse();
```

The broker-to-runner launch does the same suspended-assign-resume pattern
(`logon.rs:545-565,629,645-671`),
ignoring only `ERROR_NOT_SUPPORTED` from the broker-to-runner assignment and
logging that it relies on the runner-to-child job for the kill chain
(`logon.rs:645-665`).
- Children of the target inherit the runner-to-child job by documented Windows
  behavior because its job does not set a breakaway limit;
  the source comments say the child must not break away
  (`job.rs:39-42`).
- Cleanup is by `CloseHandle` in `Job::drop`;
  there is no `TerminateJobObject` call in the crate's job path
  (`rg` found none in `srt-win/src`);
  when the broker is killed,
  the broker job closes and kills the runner,
  whose job closes and kills the target tree
  (`logon.rs:519-529,725-741`;
  `job.rs:117-122`).
- The target is spawned suspended before assignment,
  and a terminate-on-drop guard covers in-process errors
  (`launch.rs:44-81,296-299`),
  but an external kill of the runner between `CreateProcessAsUserW` and
  `job.assign` leaves a suspended child outside the job;
  the source comment says `KILL_ON_JOB_CLOSE` cannot help until after assign
  (`launch.rs:296-299`).
  The broker-to-runner launch has the same suspended-then-assign window
  (`logon.rs:545-565,629-650`).
- No prompt pipe watcher exists in this crate.
  `exec` has an optional `--held-by <PID>` argument
  (`cli.rs:295-296,2845-2848`) that watches a process recorded in the sandbox state database
  (`state_db.rs` session and holder tables),
  not the PowerShell prompt pipe and not an arbitrary process handle.
  When the holder ends first,
  `spawn_runner` drops `child` and `job` and returns `HolderGone`
  (`logon.rs:725-741`).
  The PowerShell hook's pipe and async result route are not implemented here.

## Provenance

- `crabpot-windows` `0.11.0` is published from `shep-pm/crabpot` at
  commit `01e37042f3a3ac60dfce1edd9ccc1541d009355e` (tree `89464544b4c49a3a10783ab019f72f873caddce5`),
  with crates.io checksum `b8fc7128e67f20b6e1bb3fa87b204d4c444a85f341e943005c14945c65c686f5`;
  the clone at merge commit `020c147b798f495846a8c8b209ddc89451f113bb` has the same tree.
  GitHub release `crabpot-windows-v0.11.0` was published 2026-11-10T06:03:42Z;
  crates.io published it 2026-11-10T06:03:39.620563Z.
- Most of the crate is upstream `srt-win` copied byte for byte from `anthropics/sandbox-runtime` at commit
  `aceba124fd725f4a43d7016ed3f5651d61f83115`
  (`NOTICE:12-18`;
  `PATCHES.md:3-6`).
  That upstream commit exists in GitHub,
  dated 2026-10-21T15:04:25Z,
  and `anthropics/sandbox-runtime` reports Apache-2.0 and not archived.
  `PATCHES.md:12-153` lists the complete local differences:
  a certificate fixture path fix,
  one alias line added to each of two upstream tests,
  metadata-grant support in `acl.rs` and `cli.rs`,
  a runner access check in `logon.rs` and `logon_access_tests.rs`,
  a session-0 fix in `winsta.rs`,
  and notes that `main.rs` and `ci/*.ps1` are copied but not built or wired.
  `tests/data/ca.crt` is the copied certificate fixture.
- Source hashes read at the cloned commit:
  `crates/crabpot-windows/Cargo.toml` SHA-256 `4351f6463fcf54aa91753bcbfaf430460b70ecbe9e5eb5c836cb4cc267fe00a9`,
  `crates/crabpot-windows/src/lib.rs` SHA-256 `6ea20bdabe160daa8215331e58bb7db77c001cb59ffe1f8897b3516acfd78f7f`,
  `crates/crabpot-windows/srt-win/src/job.rs` SHA-256
  `a4c729c97e67cdf055a9f664da63c54edec73446e666cdfd45519c3ecd36c37c`,
  `launch.rs` SHA-256 `7c2223eb7ca852cc1048d78d9ab9be5bd7888a1fb4d966983b5c3211c4e9034f`,
  `logon.rs` SHA-256 `6c35546e990b4c5d9273433f16a48acc95448c504d678af03bc4d5be443a9805`,
  `cli.rs` SHA-256 `352d1cd66092f5fd587225871990e994af0768b03fcee9f311ced167dfd37a45`.
- GitHub repository metadata at access time:
  created 2026-10-22T17:59:10Z,
  not archived,
  not disabled,
  default branch `main`,
  last push 2026-12-10T21:14:11Z,
  three stars,
  one fork,
  no subscribers,
  detected licence `Apache-2.0`.
- Release and publish:
  crates.io lists 38 versions from `0.2.0` (2026-10-25) through `0.11.0` (2026-11-10),
  none yanked for `0.11.0`;
  GitHub releases list 189 workspace release tags,
  latest `crabpot-windows-v0.11.0` on 2026-11-10.
  `crates/crabpot-windows/CHANGELOG.md` has release headings from `0.2.0` through `0.11.0`,
  with the entries for `0.11.0`,
  `0.10.8` and many earlier versions empty;
  detailed notes appear only at some older versions such as `0.5.8` and `0.5.3`.
  Release-plz workflows exist in `.github/workflows/release-plz-pr.yml` and `release-plz-release.yml`,
  with jobs gated on repository variable `RELEASES == 'on'`.

## Tests and CI

- Unit tests in `crabpot-windows`:
  many unit tests exist across `acl.rs`,
  `profile.rs`,
  `profile_plan.rs`,
  `state_db.rs`,
  `logon.rs`,
  `logon_access_tests.rs`,
  `launch.rs`,
  `cli.rs`,
  `wfp.rs`,
  `token.rs`,
  `probe.rs`,
  `env` and `fs_access`,
  and the two copied upstream integration test files are compiled as
  library test modules on Windows (`src/lib.rs:74-86`;
  `PATCHES.md:23-43`).
  No test mentions `Job` or exercises job creation,
  assignment or kill-on-close:
  `rg` over the crate's tests and source found no job test,
  and `job.rs` has no `#[cfg(test)]` module.
  `launch.rs` tests cover argument quoting,
  command-line construction and environment merging
  (`launch.rs:727-986`).
  `logon.rs` tests cover seclogon classification,
  `sandbox_can_read`,
  stdin pipe shape and an event-based test of `wait_for_child_or_holder` (`logon.rs:1009-1117`),
  not real jobs.
- The copied Windows smoke script `srt-win/ci/smoke-kill.ps1:1-19,138-155` tests the kill chain on Windows:
  K1 hard-kills the broker with `Stop-Process -Force` and asserts the whole
  broker-runner-cmd-ping tree is gone within five seconds;
  K2 lets the child finish and asserts no survivors.
  It is present in the tree but no checked-in workflow references any `srt-win/ci/*.ps1` script:
  a search of `.github` and the whole tree found no workflow invocation.
  `PATCHES.md:151-152` still says the scripts are upstream's and that an issue wires the Windows CI leg that runs them.
- The workspace harness has a Windows job probe:
  `harness/src/probe/windows.rs:80-116` checks `IsProcessInJob` for the sandboxed command and its child and
  `this_job_kills_on_close` through `QueryInformationJobObject`
  (`harness/src/win32.rs:208-292`),
  and kills only the probe child.
  `harness/tests/cases.rs:862-881` records that both Windows CI runners hold the harness itself in a kill-on-close job,
  so that test cannot catch a `crabpot` that dropped its own job.
  It runs in the `windows-harness` workflow job
  (`.github/workflows/test.yml:189-225`).
- CI workflows at the pinned commit:
  `.github/workflows/test.yml:112-187` runs a `windows` job on `windows-latest` and `windows-11-arm`;
  it runs `cargo test --locked -p crabpot-windows`,
  selects core and facade tests,
  builds `crabpot` and runs a real `windows-install` and `windows-uninstall` round trip,
  then the `windows_installed`,
  `windows_sandbox` and `network_lists` facade tests.
  `.github/workflows/test.yml:17-53` runs clippy for
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` with stub C compiler
  and archiver because `rusqlite`'s bundled build needs an MSVC toolchain.
  `.github/workflows/test.yml:65-110` runs tests on Ubuntu and macOS.
  `.github/workflows/test.yml:227-247` checks MSRV 1.88 including cross-target Windows check.
  The workflows set `timeout-minutes` on every job.
- No fuzzing,
  property testing or mutation harness was found in the repository;
  a search for `fuzz`,
  `proptest`,
  `mutants`,
  `mutation`,
  `quickcheck` and `arbitrary` returned only ordinary source comments.
- The workflow runs API at access time shows recent runs for `test`,
  `file size` and `commits`;
  `test` failed on PR head `23fa4fc8c21d` on 2026-12-01 and succeeded on `1b1222803a21` on 2026-12-10.
  The job assertions were read from source;
  no workflow was run by this record.

## Maintenance sample

- Commands run on 2026-12-20 from `/home/user/Monochromatic`:
  `gh api repos/shep-pm/crabpot`;
  `gh api 'repos/shep-pm/crabpot/issues?state=all&per_page=100' --paginate`;
  `gh api 'repos/shep-pm/crabpot/pulls?state=all&per_page=100&sort=updated&direction=desc' --paginate`;
  `gh api repos/shep-pm/crabpot/issues/<n>/comments` and `/events` for the ten most recently updated issues;
  `gh api repos/shep-pm/crabpot/pulls/<n>`,
  `/reviews` and `repos/shep-pm/crabpot/issues/<n>/comments` for the ten most recently updated pull requests;
  `gh api repos/shep-pm/crabpot/commits?per_page=100 --paginate`;
  `gh api repos/shep-pm/crabpot/releases --paginate` and `/tags --paginate`;
  `gh api repos/shep-pm/crabpot/actions/runs`;
  crates.io API for `crabpot` and `crabpot-windows` and their version records.
- Issues:
  167 issues exist,
  all created or updated within the last 12 months
  (repository created 2026-10-22);
  166 are closed and one is open.
  Authors:
  161 by `TurtIeSocks`,
  6 by the bot `kelpie-shep-pm[bot]`;
  no external human issue author appears.
  Because more than 20 exist,
  the ten most recently updated were inspected:
  `#353`,
  `#350`,
  `#347`,
  `#343`,
  `#317`,
  `#335`,
  `#329`,
  `#338`,
  `#328`,
  `#326`.
  In that sample the only maintainer comments on issues are zero:
  comments come from `kelpie-shep-pm[bot]` or none.
  Maintainer actions are present throughout:
  `TurtIeSocks` applied labels,
  closed issues,
  linked sub-issues and set blocking relations;
  the bot applied triage and `in-progress` labels.
  The one open issue,
  `#353`,
  was opened by `TurtIeSocks` on 2026-11-10,
  has no comments and is a docs note about the Linux profile.
  No stale unanswered bug,
  security report or abandonment comment appears in the issue sample.
- Pull requests:
  188 pull requests exist,
  186 closed and 2 open,
  184 merged (all merged within the last 12 months).
  Authors:
  181 by `TurtIeSocks` and 7 by `dependabot[bot]`.
  The ten most recently updated were inspected:
  `#355`,
  `#354`,
  `#352`,
  `#351`,
  `#349`,
  `#348`,
  `#346`,
  `#345`,
  `#344`,
  `#342`.
  Reviews in that sample are bot submissions only
  (`coderabbitai[bot]`,
  `cubic-dev-ai[bot]`,
  `kelpie-shep-pm[bot]`,
  `chatgpt-codex-connector[bot]`);
  no maintainer review submission appears.
  Maintainer comments appeared on `#348`
  (`@codex review`) and `#346` (closing a dependabot bump because the `windows-harness (windows-latest)` check failed).
  `#351` had 14 review comments and six comments from bots over five rounds,
  then was merged by `TurtIeSocks` 2h19m after creation.
  `#352` release PR was merged 2h12m after creation;
  `#349` 11m,
  `#348` 18m,
  `#344` 21m,
  `#342` 8m;
  `#345` release PR merged about 24h after creation.
  The two open pull requests are both dependabot:
  `#354` created 2026-12-01 and updated 2026-12-01,
  `#355` created 2026-12-10 and updated 2026-12-17;
  neither has a maintainer comment or review.
  `#346`,
  an external dependabot PR,
  was closed unmerged after CI failure.
- Commits and contributor concentration:
  the commits API over the full history returned 779 commits;
  776 are authored by `TurtIeSocks` and 3 by `dependabot[bot]`.
  The latest commit is `020c147b798f` at 2026-11-10T06:03:03Z;
  no commit is newer than 2026-11-10 in the response.
  Repository metadata reports a push on 2026-12-10,
  but no new default-branch commit after 2026-11-10 appears in the API sample.
- Releases and age:
  the repository was created 2026-10-22 and published 38 versions of
  `crabpot-windows` between 2026-10-25 and 2026-11-10;
  the latest release is 2026-11-10.
  All human commits,
  issues and pull requests in the sample come from `TurtIeSocks`;
  triage and review automation comes from `kelpie-shep-pm[bot]` and other bots.
- Assessment:
  this is a young project with an intense first three weeks,
  high maintainer concentration,
  very weak public issue or external human contribution support
  (no external human issue author or non-dependabot external pull request),
  and no maintainer commit or release in the six weeks before access.
  Two dependabot pull requests remain open.
  The record classifies it as a recently active,
  single-maintainer project with low external support signal;
  six weeks without a commit is not enough to prove abandonment,
  and zero external activity is low-signal rather than proof of health.

## Hard-gate outcome

- Category fit:
  fail for the required job-object library role,
  although the package is a published Rust Cargo library crate.
  `crates/crabpot-windows/src/lib.rs:37-38,50-61,67-72` keeps `job`,
  `launch` and `logon` crate-private and exports only `env`,
  `fs_access`,
  `sandbox_can_read`,
  `run_from_args` and `SRT_WIN_DISPATCH_ARG1`.
  A dependent program cannot create a job,
  set kill-on-close or assign a process through the public API;
  the only public route is the full sandbox CLI dispatch.
  This is a sandbox runtime's internal job,
  not a job-object library.
- H1,
  worker and descendants end at prompt end and host exit or kill:
  fail for the worker that depends on the crate.
  The kill-on-close job and broker-to-runner cascade exist inside the crate
  (`job.rs:43-59,117-122`;
  `logon.rs:519-529,725-741`),
  and a target child started by the runner is assigned suspended and resumed
  (`launch.rs:263-335`).
  But the caller cannot put itself in the job,
  the crate has no prompt-pipe watcher,
  and its only end-watch is the sandbox database's optional session holder
  (`cli.rs:295-296,2845-2848`),
  not the PowerShell pipe.
  A caller used as the broker is outside the job,
  and an external kill between spawn and assignment leaves a suspended child outside the job (`launch.rs:296-299`).
- H2,
  one job object for the worker and every process it starts:
  fail.
  The job object is created and assigned only by internal code to handles of
  children its own broker and runner spawned:
  `Job::assign` takes a process handle and has no current-process method
  (`job.rs:96-99`);
  `logon.rs:649` assigns the runner child;
  `launch.rs:307` assigns the target child.
  There is no public job API and no way for the worker itself to join the job.
  The job contains only children the sandbox starts,
  not the caller.
- H3,
  no stored process number,
  no shell job-control change,
  no inter-prompt process:
  pass on its face for a plain `exec`,
  because no shell process number is required and no shell job control is touched.
  Any use still requires the broker and runner processes,
  and `--held-by` optionally takes a PID for the sandbox session database.
  The sandbox's persistent account,
  WFP filters and ACL state remain on the machine.
- H4,
  inspectable source,
  compatible license and mapped artifact:
  pass.
  The source is public at the pinned commit;
  the crate is `Apache-2.0`,
  compatible with the repository's `LGPL-3.0-or-later`,
  with upstream attribution in `NOTICE`;
  the published crate checksum maps to the release tag tree;
  no prebuilt artifact is involved;
  the bundled sqlite3 C source is provided by a dependency and built from source.
- H5,
  fit to the accepted design:
  fail.
  The accepted design has one worker per prompt started directly by the
  PowerShell hook with asynchronous output and no supervisor process,
  and no sandbox account or desktop around the worker.
  Using `crabpot-windows` would require a one-time elevated `windows-install` creating a local sandbox user,
  WFP filters and profile grants,
  a broker process and a runner process under that user,
  a restricted token,
  a non-interactive desktop,
  UI restrictions on the job,
  SQLite ACL state and a firewall/proxy surface
  (`README.md:182-203`;
  `cli.rs:117-164,2762-2775`;
  `logon.rs:1-9,545-564`;
  `launch.rs:113-154,198-243`).
  That is a machine-level sandbox and process topology change,
  not a job-object substitution,
  and the worker would run under a different account and token with different file and network access.
- Outcome:
  **exits** before finalist validation.
  It is not hard-gate confirmed,
  not a finalist,
  not validated,
  not scored and not recommended.
  The deciding evidence is the crate-private job module and public API at
  `crates/crabpot-windows/src/lib.rs:37-38,50-61,67-72`,
  the handle-only assignment and child-only callers at `srt-win/src/job.rs:96-99`,
  `logon.rs:528,649` and `launch.rs:169,307`,
  the absence of any current-process assignment API,
  the two-hop sandbox and elevated install requirement at `cli.rs:117-164,2762-2775,2955-2972`,
  and the machine-level sandbox additions listed under H5.
  The source does set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` and assigns
  suspended child processes before resume inside its own sandbox,
  so the crate does contain a kill-on-close job object for children it starts;
  that internal implementation is not exposed to a dependent program and
  cannot contain the caller or form the accepted worker's job-object library.

## Evidence limits

- No candidate code was executed;
  no build,
  test,
  binary,
  script,
  cargo command or Windows guest validation ran.
  All behaviour claims rest on the cited upstream source,
  upstream documentation and upstream test source as written,
  not on a run.
- The published `.crate` archive was not downloaded for a file-by-file checksum comparison;
  the clone at the release tag tree and the crates.io checksum are recorded,
  and crates.io version metadata plus the GitHub release tag map the artifact to the repository commit.
- Runtime behaviour of the two-hop job cascade,
  the suspended-before-assign window,
  Windows host kill timing,
  nested jobs and the WFP/proxy sandbox was not measured here.
- The dependency closure was read from `Cargo.toml` and `Cargo.lock`;
  no dependency resolution or minimal build ran,
  so transitive license closure and exact dependent-only package count are not recomputed.
- The maintenance sample is limited to the ten most recently updated issues and
  ten most recently updated pull requests plus the full API counts and commit sample above;
  the project is under two months old,
  so maintenance history is short and the six-week quiet period is not proof of abandonment.
- No Windows host or guest was started.
- The candidate is not scored,
  ranked or recommended.
  No second session has reviewed this record;
  the record is unapproved and non-final.
