# Targeted source evidence: `with-limits` 0.2.0

Unapproved and non-final.
This is one candidate's targeted source evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `with-limits` `0.2.0`,
  source repository [`osteele/with-limits`](https://github.com/osteele/with-limits),
  [crates.io 0.2.0](https://crates.io/crates/with-limits/0.2.0),
  crates.io checksum `f96457da1298a17b7195d690343b4ad6a909ad431d2afe07100440a9b03558c6`,
  published 2026-10-03T00:53:16Z.
- Source revision inspected for citations:
  shallow-clone default-branch HEAD at `376f65dd8bc0afefe605562d5001a143d26e868b`,
  committer date 2026-10-28T02:13:03Z,
  author date 2026-10-22T07:07:33Z,
  subject `docs(readme): generalize memory headroom guidance`.
  The vet report candidate ledger names the same abbreviated commit `376f65dd8bc0`.
- Release tag:
  `v0.2.0` points at commit `3daa38be286a4ddfa2458e81768085794654109c`;
  the published `.crate` records the same revision in `.cargo_vcs_info.json:1-6`.
  The previously released `v0.1.0` tag points at `5a941a7904af57447709e802ab0755f816110a1f`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the prompt worker and shell hook;
  native Win32 FFI boundary through `windows-sys`;
  multi-platform claim because `async-prompt` targets Linux and Windows.
- Started:
  2026-12-20T21:06:00-05:00.
- Last updated:
  2026-12-20T21:34:00-05:00.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  and the vet report;
  cloned `osteele/with-limits` with `--depth 1` under the run scratch folder;
  fetched the published `0.2.0` `.crate`,
  verified its checksum,
  extracted it,
  and compared its files with the clone;
  read the manifest,
  lockfile,
  licence,
  README,
  changelog,
  decisions,
  Windows platform source,
  launch helper,
  supervision loop,
  process-tree sampling,
  reservation store,
  headroom code,
  tests,
  CI workflow,
  and hook example notes;
  searched the tree for job-object calls and for fuzzing or mutation evidence;
  queried crates.io and GitHub metadata,
  releases,
  tags,
  issues,
  pull requests,
  issue comments,
  contributors,
  commit checks,
  and security advisories;
  ran no candidate code and no build,
  test,
  binary,
  script,
  or Windows guest.
- What is open:
  no candidate code ran and no Windows x86-64 guest validation ran;
  the prompt-end,
  host-exit,
  host-kill,
  and abrupt-supervisor-kill paths are unverified at runtime;
  scoring and recommendation are out of scope for this record;
  another session has not reviewed this record.

## Method and evidence status

Every claim below about behaviour rests on cited upstream source lines,
upstream repository documentation,
upstream test source,
or upstream metadata read on 2026-12-20.
No candidate binary,
build,
test,
script,
or probe was executed.
No third-party code ran.
No Windows host or guest was started.

Commands and working directories:

- Clone:
  `gh repo clone osteele/with-limits <run scratch>/with-limits-source -- --depth 1` from `/home/user/Monochromatic`,
  exit status 0.
  `git -C <clone> log -1` printed `376f65dd8bc0afefe605562d5001a143d26e868b`,
  `git -C <clone> rev-parse --abbrev-ref HEAD` printed `main`,
  and `git -C <clone> tag --points-at HEAD` printed nothing,
  so the clone is the post-release default-branch head,
  not the tagged release commit.
- Published package check:
  `curl -sS -L -A 'monochromatic-vet' -o <run scratch>/with-limits-0.2.0.crate https://crates.io/api/v1/crates/with-limits/0.2.0/download`
  then `sha256sum`,
  `mkdir`,
  and `tar -xf`;
  exit status 0.
  The downloaded `.crate` SHA-256 was `f96457da1298a17b7195d690343b4ad6a909ad431d2afe07100440a9b03558c6`,
  matching the crates.io version checksum.
  `cmp -s` showed `src/platform.rs`,
  `src/lib.rs`,
  `src/process_tree.rs`,
  `src/headroom.rs`,
  and `LICENSE` byte-for-byte identical between the published `0.2.0` crate and HEAD `376f65dd8bc0`.
  `diff -u` showed `src/main.rs` differs only in a reservation-warning change around line 568,
  and no Windows launch-helper or job-object code changed.
- Source reads and searches:
  `wc -l`,
  `rg -n`,
  `rg --files`,
  `nl -ba`,
  `cmp`,
  `diff -u`,
  and `sha256sum` in the cloned repository.
  Searches for `CreateJobObjectW`,
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject`,
  `TerminateJobObject`,
  `SetInformationJobObject`,
  `CreateEventW`,
  `SetEvent`,
  `Job Object`,
  and `launch helper` covered `src`,
  `tests`,
  `docs`,
  `README.md`,
  and `CHANGELOG.md`.
  A search for `fuzz|mutant|proptest|quickcheck|nitpick|loom` outside `Cargo.lock` and `.git` returned no matches.
- crates.io API reads:
  `curl -sS -A 'monochromatic-vet' https://crates.io/api/v1/crates/with-limits`
  and `https://crates.io/api/v1/crates/with-limits/0.2.0/dependencies`,
  both exit status 0.
- GitHub API reads:
  `gh api repos/osteele/with-limits`;
  `gh api repos/osteele/with-limits/releases?per_page=100`;
  `gh api repos/osteele/with-limits/tags?per_page=100`;
  `gh api repos/osteele/with-limits/issues/1`;
  `gh api 'repos/osteele/with-limits/issues?state=all&sort=updated&direction=desc&per_page=100'`;
  `gh api 'repos/osteele/with-limits/pulls?state=all&sort=updated&direction=desc&per_page=100'`;
  `gh api repos/osteele/with-limits/issues/comments --paginate`;
  `gh api 'repos/osteele/with-limits/commits?per_page=100'`;
  `gh api repos/osteele/with-limits/contributors`;
  `gh api repos/osteele/with-limits/commits/376f65dd8bc0afefe605562d5001a143d26e868b/check-runs`;
  `gh api repos/osteele/with-limits/security-advisories`;
  all exited 0.
- Repository record search:
  `rg -n -i 'with-limits|with_limits' doc package .agents --glob '!**/node_modules/**' --glob '!**/Cargo.lock'`
  from `/home/user/Monochromatic` returned only the vet report's own ledger and query records,
  so no earlier verdict on this candidate exists in the repository.
- Host environment:
  CachyOS Linux,
  kernel `7.3.9-2-cachyos x86_64`.
  No container or VM image was used.
  Network use was limited to crates.io and GitHub API reads.
  No credentials or environment values were printed.
  Elapsed time was not measured for these read-only commands.

Source checksums of files read,
measured with `sha256sum` on the clone at `376f65dd8bc0`:

- `Cargo.toml`:
  `f3ddc7aab01b9b185fe732eb7cb9aac3af254eede033b31410e4cd86fdb09525`.
- `Cargo.lock`:
  `5df9c8cf91ea0d7f462c643d968ca6a97c953a7143165d4390e11bbd8ac46525`.
- `LICENSE`:
  `331677e51035e3b8791aecebe4561f774d96ac7f26092666a5966038ab4f6c37`.
- `src/lib.rs`:
  `b0b4769ebcf9927c8eb505e790bb6adbc721ae0560298083ceb7e9e2beb2e142`.
- `src/platform.rs`:
  `8a55f6bbc102e9a93f5f2b4e417f5f55ba219c5177fc9d96cc48b70ad13a9bed`.
- `src/main.rs`:
  `c862187fc13cb903195fc618bc7e1c69696b0b7ca1cba58636b7ce445edb44bb`.
- `tests/cli.rs`:
  `f90560c7c5b3dd70ba39ab7173bc5ebb6c3ef0d64f7db1dd52fb9c2ea8d36518`.
- `.github/workflows/ci.yml`:
  `cbcc9cca76a774d4a3f698920438add3ed5eca18952b1fa895dd1c1a4469ee65`.
- `README.md`:
  `342005a721a223b6a8bbec46dc975c73b38929db3b5ae42d343149ffd1ca96a2`.
- `CHANGELOG.md`:
  `7f97001c6c355c36e3b9b0694999895428d0863fc8fd1369267aee798071af8f`.

## Licence and provenance

- Licence:
  `Cargo.toml:8` declares `license = "MIT"`.
  `LICENSE:1-21` is the MIT licence text with `Copyright (c) 2026 Oliver Steele`.
  crates.io reports licence `MIT`,
  and GitHub repository metadata reports licence key `mit`.
  MIT is permissive and compatible with the repository's `LGPL-3.0-or-later` requirement in H4.
- Repository metadata:
  public user-owned repository `osteele/with-limits`,
  created 2026-08-23T12:31:54Z,
  default branch `main`,
  not archived or disabled,
  pushed 2026-11-18T04:38:37Z,
  updated 2026-11-30T10:36:25Z,
  two stars,
  one fork,
  one open issue at query time,
  topics include `process-supervision` and `resource-limits`.
- Release and package mapping:
  GitHub tag `v0.2.0` resolves to `3daa38be286a4ddfa2458e81768085794654109c`.
  crates.io `0.2.0` was published 2026-10-03T00:53:16Z,
  checksum `f96457da1298a17b7195d690343b4ad6a909ad431d2afe07100440a9b03558c6`,
  crate size `74586`,
  `has_lib: true`,
  `bin_names: ["with-limits"]`,
  `rust_version: "1.85"`,
  `edition: "2021"`,
  and `trustpub_data` records GitHub provider,
  repository `osteele/with-limits`,
  run id `37083682479`,
  and commit `3daa38be286a4ddfa2458e81768085794654109c`.
  The downloaded `.crate` checksum matched,
  and its `.cargo_vcs_info.json:1-6` records the same git SHA.
- Post-release head:
  clone HEAD `376f65dd8bc0` is after the `0.2.0` tag and `CHANGELOG.md:8-13` lists the unreleased fixes included there.
  The published `0.2.0` archive is the release artifact checked;
  the cited source lines are in HEAD,
  and `src/platform.rs` is byte-identical in the published archive.
- Build provenance:
  no `build.rs`,
  no generated binding source,
  no prebuilt binary or downloaded artifact,
  and no package lifecycle script exist in the repository or the published crate.
  The native boundary is Rust source calling the public `windows-sys` crate.
  `README.md:29-31` states the project is early-stage and pre-1.0.

## Dependency surface

- Direct runtime dependencies on Windows x86-64 from `Cargo.toml:19-41`:
  `anyhow = "1.0"`,
  `clap` `4.5` with `derive` and `env`,
  `serde` `1.0` with `derive`,
  `serde_json = "1.0"`,
  `sysinfo = "0.33"`,
  and target-gated `windows-sys = "0.59"` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_Storage_FileSystem`,
  `Win32_System_JobObjects`,
  `Win32_System_IO`,
  and `Win32_System_Threading`.
  The crates.io `0.2.0` dependency record matches.
  Dev dependency:
  `serde_json = "1.0"`.
- Unix target dependencies,
  not part of a Windows build graph:
  `libc = "0.2"` and `signal-hook = "0.3"`.
- No async runtime:
  there is no `tokio`,
  `async-std`,
  `futures`,
  or `smol` dependency in the manifest or lockfile.
  The Windows supervisor is synchronous,
  using a thread sleep in its loop (`src/main.rs:1141-1142`);
  the Unix signal forwarding path uses `std` threads and `mpsc`
  (`src/platform.rs:44-133`).
- Lockfile transitive surface:
  `Cargo.lock` resolves `anyhow 1.0.104`,
  `clap 4.6.6` with `clap_builder`,
  `clap_derive`,
  `clap_lex`,
  `anstream`,
  `anstyle`,
  `anstyle-parse`,
  `anstyle-query`,
  `anstyle-wincon`,
  `colorchoice`,
  `is_terminal_polyfill`,
  `once_cell_polyfill`,
  `strsim`,
  `utf8parse`,
  `heck`,
  `serde 1.0.229` with `serde_core` and `serde_derive`,
  `serde_json 1.0.151` with `itoa`,
  `memchr`,
  and `zmij`,
  `sysinfo 0.33.1` with `core-foundation-sys`,
  `libc 0.2.189`,
  `ntapi 0.4.3`,
  `rayon 1.12.0`,
  `rayon-core 1.13.0`,
  `crossbeam-deque 0.8.7`,
  `crossbeam-epoch 0.9.20`,
  `crossbeam-utils 0.8.22`,
  `either 1.18.0`,
  and `winapi 0.3.9` with its PC Windows GNU crates,
  `windows 0.57.0` with `windows-core 0.57.0`,
  `windows-implement 0.57.0`,
  `windows-interface 0.57.0`,
  `windows-result 0.1.2`,
  `windows-targets 0.52.6` and its architecture crates,
  `windows-sys 0.59.0`,
  `windows-sys 0.61.2` and `windows-link 0.2.1`,
  `proc-macro2`,
  `quote`,
  `syn 2.0.119`,
  `syn 3.0.3`,
  and `unicode-ident`.
  The lockfile is the crate's own resolution,
  not a build run here.
- Same-author dependencies:
  no direct dependency is published by `osteele`.
  The crate itself is a standalone CLI and library package.
- Repository catalog fit:
  `rust-catalog.toml` has no `with-limits`,
  `windows-sys`,
  or `signal-hook` entry.
  Its floors are above the candidate's declared or locked versions for several direct dependencies:
  `anyhow = ">=1.0.105"` at `rust-catalog.toml:46`,
  `clap = ">=4.6.10"` at `:55`,
  `libc = ">=0.2.191"` at `:92`,
  `serde = ">=1.0.230"` at `:129`,
  `serde_json = ">=1.0.157"` at `:130`,
  and `sysinfo = ">=0.40.5"` at `:138`.
  The catalog holds `windows = ">=0.101.0"` at `:163`,
  while the crate uses `windows-sys 0.59.0` on Windows and `sysinfo` pulls `windows 0.57.0` and `winapi 0.3.9`.
  `package/async-prompt/cli/Cargo.lock` already contains `windows-sys 0.101.0` and `windows-sys 0.61.2`,
  so `windows-sys 0.59.0` would add a third windows-sys family
  and an older `windows`/`winapi` family to the graph.
  These are dependency policy and scoring concerns,
  not a licence or provenance hard failure.
- Transitive licences were not closed crate by crate;
  only the candidate's own licence and direct crates.io metadata were read.

## Library target and what it adds beyond the job object

- Library target:
  the package has a Rust library target and crates.io reports `has_lib: true`.
  The published `0.2.0` manifest explicitly declares `[lib] name = "with_limits" path = "src/lib.rs"`
  at `Cargo.toml:41-43`,
  and `[[bin]] name = "with-limits" path = "src/main.rs"` at `:45-47`.
  The HEAD manifest declares the binary at `Cargo.toml:15-17`
  and uses the default `src/lib.rs` library target.
- What the library exposes:
  `src/lib.rs:1` exports only `pub mod headroom;`,
  plus `MemorySpec` (`src/lib.rs:5-68`),
  `CpuLimit` (`:71-83`),
  `HumanDuration` (`:85-115`),
  and `format_bytes` (`:127-139`).
  `src/headroom.rs` exposes host readings,
  admission policy,
  verdict,
  reservation summary,
  and backoff helpers (`src/headroom.rs:15-160,277-430`).
  The job-object implementation is not in the library:
  `src/main.rs:1-3` declares `mod platform;`,
  `mod process_tree;`,
  and `mod reservation;` privately in the binary crate,
  and `src/main.rs:17-21` imports only parser and headroom items from `with_limits`.
  There is no `pub` re-export of `platform::Controller` or any job-object function in `src/lib.rs`.
- Consequence for a library consumer:
  a Rust program can depend on the crate as `with_limits`,
  but it cannot create,
  configure,
  assign,
  or terminate a Windows job object through the library API.
  The job object is reachable only by executing the `with-limits` binary as a process supervisor around a command.
  The worker itself cannot call this crate to put its own process into a job,
  and cannot call it to put the worker and its descendants into one shared job.
- Required supervisor arrangement:
  the PowerShell hook would have to start the `with-limits` executable
  as a supervisor in front of the worker,
  for example by passing the worker executable and arguments after `--`,
  or by using `-c`.
  On Windows `build_command` replaces the target command with `wrap_windows_command` (`src/main.rs:798-843`),
  which runs the current executable again with `--internal-windows-launch-helper`,
  the program,
  and its arguments.
  `main` dispatches that hidden argument to `windows_launch_helper`
  (`src/main.rs:189-193,845-900`).
  The supervisor spawns this helper (`src/main.rs:277`),
  assigns the helper process to the job and signals the gate
  (`src/main.rs:295-299`;
  `src/platform.rs:436-450`),
  and the helper then spawns the actual worker and waits for it
  (`src/main.rs:861-899`).
  The job handle lives in the supervisor process,
  not the worker (`src/platform.rs:353-356,503-510`).
  The supervisor is outside the job.
  The helper and the worker and its descendants are in the job.
- Extra processes compared with the accepted design:
  the accepted design starts the worker directly from the PowerShell hook with no supervisor process.
  Using `with-limits` adds the `with-limits` supervisor process and
  its per-invocation Windows launch-helper process in front of the worker.
  That is an extra process the design does not have,
  and the report's H5 requires it to be recorded as a design change
  for the owner before adoption,
  not added silently.
  The report already records an unresolved preference on a supervisor
  or launcher process in front of the worker for `process-wrap`,
  `command-group`,
  and `processkit`;
  this candidate needs the same owner decision and also needs an external binary installed beside the worker.
- Extra behaviour and state beyond the job object:
  `with-limits` is a full resource-guard CLI,
  not a job-object adapter.
  It adds:
  - a default memory cap of 70 percent of available memory when no `--memory`,
    `--cpu`,
    or `--time` is given (`src/main.rs:215-219`),
    with a host-reserve check every second (`src/main.rs:1049-1093`);
  - measured resident-memory sampling through `sysinfo` of the whole
    process table on each poll (`src/process_tree.rs:67-90`),
    with default poll interval `250ms` (`src/main.rs:170-171`);
  - optional native Windows job CPU-rate hard cap
    (`JOB_OBJECT_CPU_RATE_CONTROL_ENABLE` and `JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP` at `src/platform.rs:414-432`);
  - optional wall-clock time limit,
    graceful termination delay,
    and forced termination (`src/main.rs:1095-1107,1266-1337`);
  - default priority lowering to Below Normal through `JOB_OBJECT_LIMIT_PRIORITY_CLASS` on the job
    (`src/platform.rs:403-406`;
    `src/main.rs:682-707`;
    `README.md:282-287`),
    enabled unless `WITH_LIMITS_NICE` is set to `0`,
    `off`,
    `false`,
    or `no`;
  - an admission headroom gate and waiting mode with memory-pressure,
    free-memory,
    swap,
    and load readings (`src/headroom.rs:1-7,15-37,97-132`;
    `src/main.rs:206-253`);
  - a per-account on-disk reservation store with a `.lock` file and JSON records per supervisor process id
    (`src/reservation.rs:14-16,58-70,389-423,532-549`;
    `README.md:307-320`),
    defaulting to the temporary directory on Windows
    (`src/reservation.rs:452-457`);
  - environment variables `WITH_LIMITS_NICE`,
    `WITH_LIMITS_RESERVATION_DIR`,
    `WITH_LIMITS_WINDOWS_GATE`,
    `WITH_LIMITS_ACTIVE`,
    and the admission variables,
    plus a `WITH_LIMITS_ACTIVE=1` marker passed to the command
    (`src/main.rs:258,682-707`;
    `README.md:280-320`).
  These behaviours apply to the wrapped worker unless explicitly configured or disabled;
  they are not part of the requested job-object responsibility.
- No async runtime:
  the supervisor does not pull tokio or another async runtime;
  its Windows loop sleeps on the standard library
  (`src/main.rs:1141-1142`).
- No sandbox:
  `README.md:55-56` states:
  "`with-limits` is intended for trusted local and CI workloads.
  It is a resource guard,
  not a security sandbox for hostile code."
  There is no filesystem,
  network,
  token,
  or privilege isolation in the source;
  the only job interactions are the limits,
  priority,
  assignment,
  termination,
  and handle close cited below.

## Windows job-object source evidence

- Job creation:
  `src/platform.rs:319-356` defines the Windows `imp` module and `Controller` holding `job: HANDLE` and `gate: HANDLE`.
  `Controller::prepare` at `src/platform.rs:359-398` creates the gate name and both kernel objects:

```rust
// osteele/with-limits@376f65dd8bc0:src/platform.rs:377-397
let job = unsafe { CreateJobObjectW(null(), null()) };
if job.is_null() {
    bail!(
        "could not create a Windows Job Object: {}",
        std::io::Error::last_os_error()
    );
}
let gate_name_wide: Vec<u16> = gate_name.encode_utf16().chain(Some(0)).collect();
let gate = unsafe { CreateEventW(null(), 1, 0, gate_name_wide.as_ptr()) };
if gate.is_null() {
    unsafe { CloseHandle(job) };
    bail!(
        "could not create the Windows launch gate: {}",
        std::io::Error::last_os_error()
    );
}
command.env(GATE_ENV, gate_name);

let controller = Self { job, gate };
controller.configure(cpu, nice_adjustment.is_some())?;
Ok(controller)
```

- Kill-on-close and priority:
  `Controller::configure` at `src/platform.rs:400-434` sets
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` unconditionally and optionally
  adds `JOB_OBJECT_LIMIT_PRIORITY_CLASS` with Below Normal:

```rust
// osteele/with-limits@376f65dd8bc0:src/platform.rs:400-413
fn configure(&self, cpu: Option<f64>, lower_priority: bool) -> Result<()> {
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if lower_priority {
        limits.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PRIORITY_CLASS;
        limits.BasicLimitInformation.PriorityClass = BELOW_NORMAL_PRIORITY_CLASS;
    }
    set_job_info(
        self.job,
        JobObjectExtendedLimitInformation,
        &limits as *const _ as *const _,
        size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(),
    )?;
```

No breakaway flag is set.
`set_job_info` at `src/platform.rs:512-526` calls `SetInformationJobObject` and checks the result.
When a CPU limit is requested,
the job also gets `JobObjectCpuRateControlInformation` with hard cap at `src/platform.rs:414-432`.
- Process assignment:
  `Controller::attach` at `src/platform.rs:436-451` assigns the spawned
  helper process handle to the job and then releases the gate:

```rust
// osteele/with-limits@376f65dd8bc0:src/platform.rs:436-451
pub fn attach(&mut self, child: &Child) -> Result<()> {
    let process = child.as_raw_handle() as HANDLE;
    if unsafe { AssignProcessToJobObject(self.job, process) } == 0 {
        bail!(
            "could not assign launch helper to Windows Job Object: {}",
            std::io::Error::last_os_error()
        );
    }
    if unsafe { SetEvent(self.gate) } == 0 {
        bail!(
            "could not release the Windows launch gate: {}",
            std::io::Error::last_os_error()
        );
    }
    Ok(())
}
```

The assigned process is not the worker directly;
it is the launch helper.
The helper opens the gate event and waits before spawning the real program (`src/main.rs:858-877`),
so the real worker is created inside the job and inherits it.
Descendants of the worker inherit the job unless they break away;
no breakaway limit is configured.
- Termination and closure:
  `Controller::terminate` calls `terminate_job(1)` and `kill` calls `terminate_job(137)` at `src/platform.rs:462-470`;
  `terminate_job` calls `TerminateJobObject` at `src/platform.rs:482-490`.
  `impl Drop for Controller` at `src/platform.rs:503-510` closes both the gate and the job handle:

```rust
// osteele/with-limits@376f65dd8bc0:src/platform.rs:503-510
impl Drop for Controller {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.gate);
            CloseHandle(self.job);
        }
    }
}
```

Closing the last job handle with kill-on-close set is documented
Windows behaviour to terminate all associated processes;
this record did not run it.
- Supervisor loop and job lifetime:
  `run` prepares the controller,
  spawns the helper,
  calls `controller.attach(&child)`,
  and enters `supervise` (`src/main.rs:263-309`).
  On Windows `ProcessTree::new` excludes the helper root from usage
  (`src/main.rs:970`;
  `src/process_tree.rs:55-61,579-598`).
  When the helper child exits on Windows,
  `supervise` returns at `src/main.rs:1001-1005` without waiting for the Linux-only process-group finish check,
  and the `Controller` drop closes the job handle.
  The helper itself waits for the real worker and exits with its code
  (`src/main.rs:895-899`),
  so worker exit precedes helper exit and supervisor return.
  A memory,
  host-reserve,
  or time violation calls `stop_command` or `force_command`,
  which terminate the job (`src/main.rs:1049-1107,1266-1337`).
- Can the job contain the caller itself:
  no.
  Only the helper handle obtained from `command.spawn()` is passed to `AssignProcessToJobObject` (`src/main.rs:277`;
  `src/platform.rs:436-438`).
  There is no call to `GetCurrentProcess`,
  no current-process assignment,
  no API to adopt an existing process,
  and no exposed job handle in the library.
  The worker is contained only as a descendant of the helper that the supervisor started.
  The supervisor itself is outside the job.
- What happens on PowerShell host exit or kill:
  the `with-limits` supervisor is a separate process started by the hook and is not in the job.
  When the shell exits or is killed,
  the design's pipe closes;
  the worker must observe that close and exit.
  The helper then sees the worker exit and exits,
  and the supervisor sees the helper exit and drops the controller,
  closing the job handle and ending any remaining job members by kill-on-close.
  If the supervisor itself is killed abruptly,
  the kernel closes its job handle and kill-on-close ends the helper,
  worker,
  and descendants.
  If the worker does not watch the pipe,
  nothing in `with-limits` detects the shell's death or closes the job;
  the job lifetime is tied to supervisor lifetime and supervisor waits on the helper,
  not on the shell process.
- Start-to-assignment gap:
  `command.spawn()` at `src/main.rs:277` starts the helper before `controller.attach` at `:295`.
  The helper is not spawned suspended;
  it blocks on the gate event before spawning the worker
  (`src/main.rs:861-877`).
  If the supervisor dies after the helper opens the event and before `AttachProcessToJobObject` runs,
  the helper is outside the job and holds an open event handle whose event will never be signaled,
  so it can remain blocked indefinitely.
  If the supervisor dies after assignment,
  the job handle close ends the helper.
  This is a source-level crash window to validate under H1 and H3.

## Tests, CI and maintenance

- Unit and integration tests:
  `src/lib.rs:142-272` tests memory,
  CPU,
  and duration parsing and formatting;
  `src/headroom.rs:443-1031` tests headroom decisions and backoff;
  `src/process_tree.rs:249-629` tests process-tree adoption and accounting;
  `src/reservation.rs:688-1402` tests reservation store paths,
  locking,
  warnings,
  and process checks;
  `src/main.rs:1348-1731` tests memory-budget and admission helpers;
  `tests/cli.rs:1-1235` is the integration suite;
  `tests/test_hook_example.py` tests the POSIX agent hook example.
- Windows-relevant test coverage:
  CI runs the whole integration suite on `windows-latest`
  (`.github/workflows/ci.yml:11-33`),
  and on Windows every CLI invocation goes through `wrap_windows_command`,
  the launch helper,
  job creation,
  assignment,
  and gate release.
  Two tests are explicitly Windows-gated:
  `preserves_windows_exit_codes_above_255` at `tests/cli.rs:1050-1058`
  and `accepts_required_native_cpu_enforcement_on_windows` at `tests/cli.rs:1060-1077`;
  the latter runs `--cpu 1 --require-native`,
  exercising job creation and the Windows CPU-rate job path.
  Cross-platform tests exercise time-limit termination
  (`tests/cli.rs:202-220`),
  memory-limit termination (`:322-349`),
  combined limits (`:178-195`),
  and default priority lowering including a descendant
  (`:159-176,291-294`;
  Windows priority checks at `:1226-1235`).
  No test was found that kills the supervisor abruptly and asserts the job's descendants end,
  that kills a PowerShell host,
  or that asserts kill-on-close on an external host kill.
  The test `can_exclude_a_launch_helper_from_usage` at `src/process_tree.rs:579-598` documents the Windows root-helper
  accounting exclusion.
- Fuzzing and mutation:
  no fuzz target,
  fuzz directory,
  property-test framework,
  mutation tool,
  or mutation workflow was found in the repository.
- CI workflow:
  `.github/workflows/ci.yml:3-5` runs on `push` and `pull_request`.
  The `test` job matrix at `:11-33` covers `ubuntu-latest`,
  `macos-latest`,
  and `windows-latest`,
  with `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --all-targets --locked`,
  and `python -m unittest -v tests/test_hook_example.py`.
  The `msrv` job at `:35-43` runs `cargo check --all-targets --locked` on Rust `1.85.0`.
  The `audit` job at `:45-53` installs `cargo-audit` `0.22.2` and runs `cargo audit`.
  The `publish` job at `:55-79` runs on `refs/tags/v*`,
  verifies the tag against the manifest version,
  runs `cargo publish --dry-run --locked`,
  authenticates with `rust-lang/crates-io-auth-action@v1`,
  and runs `cargo publish --locked`.
  Check runs for HEAD `376f65dd8bc0` reported `Test (windows-latest)`,
  `Test (macos-latest)`,
  `Test (ubuntu-latest)`,
  `Minimum supported Rust`,
  and `Dependency audit` as `success`,
  and `Publish to crates.io` as `skipped`.
  This record read those results from the API;
  it did not rerun them.
- Releases:
  GitHub releases are `v0.1.0` published 2026-08-23T17:56:49Z and `v0.2.0` published 2026-10-03T00:56:35Z;
  crates.io lists `0.1.0` and `0.2.0`,
  latest publish `0.2.0` at 2026-10-03T00:53:16Z,
  with no later version.
  `CHANGELOG.md:8-13` carries unreleased fixes,
  so some HEAD commits after `v0.2.0` are not in a released crate.
  The `v0.2.0` GitHub release body duplicates the changelog entry for `0.2.0` (`CHANGELOG.md:14-25`).
- Maintenance sample:
  the repository was created 2026-08-23,
  is not archived,
  default branch `main`,
  last push 2026-11-18T04:38:37Z.
  The issues query for all states returned one item:
  issue 1,
  `Supervisor hangs indefinitely after root process exits if a detached daemon was adopted into process tree`,
  created and updated 2026-10-11T07:00:33Z by `osteele`,
  open,
  zero comments,
  labels `bug` and `component:process-tree`.
  Its body describes a Unix `setsid()` detached daemon adoption loop,
  not a Windows job-object failure.
  The pulls query returned an empty list,
  so there are no pull requests,
  no review history,
  no merge latency sample,
  and no unreviewed external fixes.
  The issue comments query returned no comments.
  The commits query returned history all authored and committed by `osteele`;
  the contributors query returned only `osteele` with 36 contributions.
  The security advisories query returned an empty list.
  Classification:
  a young single-maintainer project with two releases,
  sparse tracker activity,
  no external review or contributor evidence,
  no reported abandonment,
  and open maintenance commitments limited to the self-filed Unix process-tree issue.
  Zero tracker activity and low external review are low-signal concerns
  for later scoring,
  not a screening hard-gate failure.

## Hard-gate outcome and reason

- Outcome:
  hard-gate confirmed at targeted source evidence and becomes a finalist
  for the later Windows guest validation task,
  with the supervisor and launch-helper design change recorded as an open preference for the owner.
  It is not hard-gate confirmed by runtime evidence,
  not validated,
  not scored and not recommended.
- Category fit:
  pass.
  It is an inspectable open-source Rust crate with both a library target
  and a Windows CLI binary that creates a Windows job object through `windows-sys`.
  The library target exports only parsing and headroom APIs and not the job-object controller,
  so job-object use requires the CLI supervisor process;
  that usage limit is recorded under H5 and C3/C4/C5 rather than as a language or runtime category mismatch.
- Licence and repository policy:
  pass at H4.
  MIT is compatible with `LGPL-3.0-or-later`;
  the published `0.2.0` checksum,
  `.cargo_vcs_info.json`,
  and GitHub tag `v0.2.0` map the artifact to source;
  no prebuilt artifact,
  build script,
  or lifecycle script exists.
  Catalog entries and dependency floor alignment for `with-limits`,
  `windows-sys`,
  `sysinfo`,
  and the other direct dependencies are adoption work,
  not a hard-gate failure.
- Source and security inspectability:
  pass at source level.
  The whole implementation is readable Rust with explicit `unsafe` FFI in `src/platform.rs` and `src/main.rs`.
  No network,
  credential,
  or privilege boundary is implemented by the candidate;
  the reservation store writes per-account files under the temporary directory,
  and the README explicitly limits the tool to trusted workloads as a resource guard rather than a security sandbox.
  No security defect was found in the read source.
- Required platform and reproducible validation path:
  pass at source level.
  Windows x86-64 is supported by the `windows-sys` code and `windows-latest` CI.
  The crate has Rust tests and Windows CI,
  but no Windows guest validation ran here.
- H1,
  worker and descendants end at prompt end and host exit or kill:
  pass at source level for the job-object mechanism,
  conditional on the accepted supervisor arrangement.
  The job sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  terminates with `TerminateJobObject`,
  and closes the job handle on `Drop`;
  kill-on-close ends the helper,
  worker,
  and descendants when the supervisor exits,
  is killed,
  or closes the handle.
  The worker must observe the design's pipe close and exit;
  then helper and supervisor exit and the job handle close ends remaining descendants.
  Unverified at runtime:
  prompt end by pipe close,
  PowerShell host exit and kill,
  abrupt supervisor kill,
  and the start-to-assignment helper gap recorded above.
- H2,
  one job object for the worker and every process it starts:
  pass with the supervisor design change.
  The helper,
  worker,
  and inheriting descendants are one job with kill-on-close set and no breakaway flag;
  no per-child jobs are created.
  The job contains only children the supervisor starts;
  the caller itself cannot be assigned,
  and the worker cannot use the library to place itself in the job.
  Meeting H2 therefore requires the hook to start `with-limits` as the supervisor in front of the worker,
  or the owner's rejection of that design change would make the candidate unusable for the accepted worker.
- H3,
  no stored process number,
  no job-control change,
  no process kept between prompts:
  pass with the recorded process-topology caveat.
  The job holds its own handle;
  no shell process number,
  `$!`,
  background-job count,
  or job-control state is part of the crate.
  The supervisor and helper exist only for a prompt's worker if started per prompt,
  but they are extra processes and the helper crash window can leave a blocked helper outside the job.
- H4,
  inspectable source,
  compatible licence and mapped artifact:
  pass.
  MIT is compatible with `LGPL-3.0-or-later`,
  source is public at the cloned commit and in the published crate,
  the checksum matches crates.io,
  and no prebuilt or generated artifact is needed.
- H5,
  accepted design prompt cycle and extra processes:
  open preference for the owner.
  The crate has a library target,
  but the job-object code is private to the binary;
  a worker that runs no supervisor process of its own cannot use it as a library to make and hold the job.
  Using it for the accepted worker requires an external `with-limits` supervisor plus its Windows launch helper,
  and that supervisor must be installed alongside the worker.
  The report treats the supervisor requirement for `process-wrap`,
  `command-group`,
  and `processkit` as an open preference and finalist item,
  and this candidate is recorded the same way.
  The default memory cap,
  priority lowering,
  wall-time and CPU limits,
  admission gate,
  reservation store,
  and environment markers are additional behaviour beyond the job
  object and must be weighed by the owner and later scoring.
- Validation items for the Windows x86-64 guest task:
  build the published `0.2.0` archive with the pinned checksum;
  replay the prompt cycle with `with-limits` as the supervisor in front of the worker;
  verify worker,
  `git` children,
  and grandchildren end on complete Enter,
  multiline Enter,
  empty Enter,
  Ctrl+C,
  new prompt,
  PowerShell host exit,
  and PowerShell host kill;
  verify abrupt supervisor kill closes the job and ends the tree;
  verify the start-to-assignment helper blocked-event gap;
  verify pipe inheritance through the supervisor and launch helper;
  decide whether the supervisor and launch helper are permitted;
  decide how to avoid or accept the default 70 percent memory cap,
  host-reserve kill,
  Below Normal priority,
  and other resource-guard behaviour;
  assess Windows test coverage and the single-maintainer maintenance record for later scoring.
- Score:
  not applicable;
  no finalist validation or scoring ran.

## Evidence limits and what was not done

- No candidate code was executed:
  no cargo build,
  check,
  test,
  benchmark,
  binary,
  script,
  or Windows guest ran.
  All behaviour claims rest on cited upstream source,
  upstream tests,
  upstream documentation,
  crates.io metadata,
  and GitHub API records.
- No Windows host or guest was started;
  runtime kill-on-close,
  host kill timing,
  supervisor abrupt kill,
  pipe closure through the supervisor,
  and nested-job behaviour are unmeasured.
- The candidate's published `0.2.0` archive was verified by checksum
  and compared with the clone;
  HEAD `376f65dd8bc0` has small post-release changes,
  but the cited Windows job source in `src/platform.rs` is identical in both.
- The transitive dependency graph was read from `Cargo.lock` and crates.io metadata,
  not resolved by a build;
  transitive crate licences and build scripts were not closed one by one.
- The maintenance sample read the one open issue,
  zero pull requests,
  all commits returned by the API,
  releases,
  tags,
  CI check runs,
  contributors,
  and security advisories;
  it is not a continuous monitoring window.
- No vulnerability scan ran here;
  GitHub security advisories returned an empty list.
- No second reviewer checked this file.
  It is unapproved and non-final.
