# Targeted source evidence: leptoskit_plugin_shell

Status:
agent-written on 2026-12-20 by the targeted-evidence run
`target-evidence-job-object-leptoskit-plugin-shell-1`;
written in the main checkout on branch `main`;
read-only against the candidate;
incomplete,
not approved by the owner,
not final.
No third-party code was built,
tested,
installed or run.
This file records evidence for one candidate named in
[the Windows job-object vet report](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md),
under `Serious alternatives after category screening`.
It records no score,
no ranking and no recommendation,
and it does not edit the vet report.
All claims below rest on repository source,
the published crate archive,
or GitHub and crates.io API responses read on 2026-12-20
from a Linux x86-64 host.
No runtime Windows behaviour was measured.
No second reviewer checked this file.

## Candidate identity and provenance

- Candidate:
  `leptoskit_plugin_shell` `0.5.1`,
  [crates.io](https://crates.io/crates/leptoskit_plugin_shell/0.5.1),
  source repository [`leptoskit/leptoskit`](https://github.com/leptoskit/leptoskit),
  path `crates/leptoskit_plugin_shell`.
- Clone:
  made with `gh repo clone leptoskit/leptoskit <scratch>/leptoskit -- --depth 1`
  into the run's scratch folder;
  this document cites no scratch path.
  Clone HEAD:
  commit `5ebda724f6a8abfcbbf23e329168ff15e4ecd97c`,
  dated 2026-12-20T21:44:57Z,
  subject `feat(cloud): let operators edit plan prices and per-organisation limits (#1507)`.
- Release tag:
  `v0.5.1` points at commit
  `45e37b927d564d284fc8180c322a728c6410dde2`,
  dated 2026-12-14T02:18:09Z.
  GitHub release `v0.5.1` was published 2026-12-14T11:50:07Z.
- Source mapping:
  `git diff --stat v0.5.1 HEAD -- crates/leptoskit_plugin_shell`
  printed no difference.
  The crate directory at clone HEAD is byte-identical to tag `v0.5.1`.
- crates.io publish:
  version `0.5.1` was created 2026-12-14T11:24:40.315Z,
  not yanked,
  license `Unlicense`,
  checksum `81ce2e4438f0d8902bcbd4295e1e73826988e36891eabe4d181f572896649ae1`.
  Earlier versions:
  `0.0.0` on 2026-10-24,
  `0.3.0` on 2026-11-07,
  `0.4.0` on 2026-12-03,
  `0.5.0` on 2026-12-13.
- Published archive check:
  `https://static.crates.io/crates/leptoskit_plugin_shell/leptoskit_plugin_shell-0.5.1.crate`
  was downloaded and its SHA-256 recomputed as
  `81ce2e4438f0d8902bcbd4295e1e73826988e36891eabe4d181f572896649ae1`,
  matching the crates.io checksum.
  The archive's `.cargo_vcs_info.json` records
  `git.sha1 = "45e37b927d564d284fc8180c322a728c6410dde2"`
  and `path_in_vcs = "crates/leptoskit_plugin_shell"`.
  `diff -rq` between the extracted archive's `src` and `tests` directories
  and the clone's matching directories printed no difference.
  The published archive is source,
  not a prebuilt artifact.
  It carries `Cargo.toml.orig`,
  a normalized `Cargo.toml`,
  a `Cargo.lock`,
  source and tests,
  and no `LICENSE` file.
  The normalized manifest declares `license = "Unlicense"` and
  `[lib] name = "leptoskit_plugin_shell" path = "src/lib.rs"`,
  with `build = false`.
- Release provenance workflow:
  `.github/workflows/publish.yml:1-22` says the tag trigger starts the publish,
  with provenance attestations for release assets and trusted publishing for crates.
  `.github/workflows/publish.yml:28-32` triggers on `v*` tags.
  `.github/workflows/publish.yml:114-138` verifies every publishable manifest carries
  the release tag version.
  `.github/workflows/publish.yml:2107-2246` runs the `publish-crates` job:
  it packages the workspace archives,
  checks consumer evidence,
  requests a crates.io OIDC credential with a token fallback,
  then runs `cargo publish --workspace --locked --allow-dirty --no-verify`.
- Repository metadata at access:
  created 2023-02-08T08:28:44Z,
  not archived,
  not disabled,
  default branch `main`,
  pushed 2026-12-21T00:07:19Z,
  4 stars,
  0 forks,
  1 subscriber,
  `open_issues_count` 12 at the API,
  of which 7 are open issues and 5 are open pull requests.
- Workspace layout:
  root `Cargo.toml:82-91` sets workspace `version = "0.5.1"`,
  `edition = "2024"`,
  `license = "Unlicense"` and `rust-version = "1.95.0"`.
  `crates/leptoskit_plugin_shell/Cargo.toml:1-11` declares the candidate package,
  version `0.5.1`,
  inherits the workspace fields,
  and describes it as
  `Scoped, bounded, cancellable desktop child processes for LeptosKit.`

## Licence and dependency surface

### Licence

- Repository licence file:
  root `license:1-24` is the full Unlicense text,
  beginning `This is free and unencumbered software released into the public domain.`
- Manifest declarations:
  root `Cargo.toml:87` sets `license = "Unlicense"`,
  and `crates/leptoskit_plugin_shell/Cargo.toml:7` inherits `license.workspace = true`.
- Published crate and GitHub metadata:
  crates.io version `0.5.1` reports `license = "Unlicense"`,
  the normalized archive manifest declares `license = "Unlicense"`,
  and GitHub repository metadata reports `Unlicense`.
- Compatibility with `LGPL-3.0-or-later`:
  repository `LICENSE:1-5` is GNU Lesser General Public License version 3.
  Repository record `doc/decision/music-player-third-party-licenses.md:234`
  records the Free Software Foundation listing CC0 and the Unlicense as lax permissive
  licences compatible with the GPL,
  and `doc/decision/music-player-third-party-licenses.md:588-589` records that a licence
  combinable with GPL version 3 is combinable with LGPL version 3.
  The Unlicense grants use,
  modification and redistribution without conditions,
  so it is compatible with `LGPL-3.0-or-later` for this vet report's treatment.
- Packaging observation:
  the published `leptoskit_plugin_shell-0.5.1.crate` archive omits a `LICENSE` copy;
  the manifest and repository carry the licence.
  This is a packaging observation and not an incompatible licence.

### Direct dependencies

`crates/leptoskit_plugin_shell/Cargo.toml:37-60` declares:

- `leptoskit_bridge.workspace = true` (line 38):
  workspace crate `0.5.1` in the same repository.
- `thiserror.workspace = true` (line 39):
  workspace requirement `thiserror = "2"` at root `Cargo.toml:208`.
- desktop targets,
  `cfg(any(target_os = "macos", all(target_os = "linux", not(target_env = "ohos")), target_os = "windows"))`,
  lines 41-46:
  `regex.workspace = true`;
  `process-wrap` requirement `10.0.1` with `default-features = false` and features
  `tokio1`,
  `process-group` and `kill-on-drop`;
  `tokio` workspace requirement with features
  `process`,
  `io-util`,
  `time`,
  `rt`,
  `sync`,
  `macros` and `signal`;
  optional `serde` with `derive`;
  optional `serde_json`.
- Unix desktop targets,
  macOS and non-ohos Linux,
  lines 53-54:
  `rustix` workspace requirement with feature `process`.
- Windows target,
  lines 59-60:
  `windows-sys` requirement `0.61` with features
  `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_Diagnostics_ToolHelp`,
  `Win32_System_JobObjects` and
  `Win32_System_Threading`.
- Dev dependencies,
  lines 48-51 and 56-57:
  `tempfile = "3"`,
  `tokio` with `macros`,
  `rt` and `time`,
  `toml.workspace = true`,
  and Unix `libc = "0.2"`.
- Features,
  lines 33-35:
  `guest = ["leptoskit_bridge/guest"]`
  and `async-host = ["leptoskit_bridge/async-host", "dep:serde", "dep:serde_json"]`.
  No default feature set is declared.
- Lints:
  lines 62-63 set `[lints] workspace = true`.

### Resolved dependency closure and policy fit

- Resolved direct versions from the clone's `Cargo.lock`:
  `leptoskit_bridge 0.5.1`,
  `thiserror 2.0.21`,
  `process-wrap 10.0.2`,
  `regex 1.13.2`,
  `rustix 1.1.6`,
  `serde 1.0.229`,
  `serde_json 1.0.157`,
  `tokio 1.54.1`,
  `windows-sys 0.61.2`,
  `tempfile 3.27.0`,
  `toml 0.9.12+spec-1.1.0`,
  `libc 0.2.191`.
- Transitive closure:
  walking `Cargo.lock` dependencies from package `leptoskit_plugin_shell 0.5.1`
  reached 94 package entries across all targets,
  features and dev-dependencies.
  The closure includes same-repository workspace crates
  `leptoskit_bridge 0.5.1`,
  `leptoskit_log 0.5.1`,
  `leptoskit_reactive 0.5.1` and
  `leptoskit_devtools_protocol 0.5.1`;
  Unix-only packages such as `nix 0.31.4` and `rustix 1.1.6`;
  and wasm and web packages such as `wasm-bindgen 0.2.129`,
  `js-sys 0.3.106`,
  `web-sys 0.3.106` and `gloo-events 0.2.0`.
  This is a lockfile closure across all targets and features,
  not a minimal built graph;
  no build was run.
- Lifecycle scripts and artifacts:
  the candidate crate directory has no `build.rs`,
  no lifecycle script,
  no executable or library binary,
  and no generated or downloaded artifact.
  On Windows the crate uses `windows-sys` generated FFI declarations through its manifest
  dependency.
  The source tree has one `unsafe` module,
  `src/desktop/process_tree/windows_job.rs`,
  which starts with `#![allow(unsafe_code)]` and carries `SAFETY` comments on its calls.
- Repository catalog and lock fit:
  root `rust-catalog.toml` holds
  `regex` at line 113,
  `rustix` at line 117,
  `serde` at line 129,
  `serde_json` at line 130,
  `tempfile` at line 140 and
  `tokio` at line 141.
  It has no entry for `leptoskit_plugin_shell`,
  `leptoskit_bridge`,
  `process-wrap`,
  `windows-sys` or
  `thiserror`.
  `package/async-prompt/cli/Cargo.lock` already has
  `windows-sys`,
  `regex`,
  `rustix`,
  `serde`,
  `serde_json` and
  `tempfile`,
  but not `leptoskit_plugin_shell`,
  `leptoskit_bridge`,
  `process-wrap`,
  `thiserror` or
  `tokio`.
  The candidate manifest also uses literal version requirements for
  `process-wrap`,
  `windows-sys`,
  `tempfile` and `libc`,
  while the repository decision `doc/decision/rust-dependency-catalog.md:53-60`
  requires every registry dependency to come from the catalog.
  These are dependency-policy concerns for later scoring,
  not the deciding hard-gate failure.

## Production source: job object creation, kill-on-close and assignment

The Windows job wrapper is implemented in
`crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs`.
It is attached to each spawned command by
`ProcessTree::spawn` in
`crates/leptoskit_plugin_shell/src/desktop/process_tree.rs:24-47`:

```rust
// leptoskit/leptoskit@5ebda724f6a8:crates/leptoskit_plugin_shell/src/desktop/process_tree.rs:24-34
impl ProcessTree {
	pub(super) fn spawn(command: Command, permit: OwnedSemaphorePermit) -> io::Result<Self> {
		let mut command = CommandWrap::from(command);
		command.wrap(KillOnDrop);
		#[cfg(unix)]
		command.wrap(process_wrap::tokio::ProcessGroup::leader());
		// Suspend until assignment, then retain process-handle witnesses until
		// every job member's termination is proven. Closing the job kills it.
		#[cfg(windows)]
		command.wrap(windows_job::JobObject);
		let child = command.spawn()?;
```

The `JobObject` wrapper's `pre_spawn` and `wrap_child` create a new job per spawned child,
assign the suspended child's process handle,
and then resume the child
(`windows_job.rs:57-84`):

```rust
// leptoskit/leptoskit@5ebda724f6a8:crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:57-83
impl CommandWrapper for JobObject {
	fn pre_spawn(&mut self, command: &mut Command, _: &CommandWrap) -> io::Result<()> {
		command.creation_flags(CREATE_SUSPENDED);
		Ok(())
	}

	fn wrap_child(
		&mut self,
		child: Box<dyn ChildWrapper>,
		_: &CommandWrap,
	) -> io::Result<Box<dyn ChildWrapper>> {
		let job = Job::new()?;
		let pid = child.id().expect("new suspended child has a PID");
		let process = child.process_handle().expect("native child has a handle");
		// SAFETY: both handles remain owned and open through assignment. The
		// child's primary thread cannot run before resume below.
		check(unsafe { AssignProcessToJobObject(job.0.as_raw_handle(), process.as_raw_handle()) })?;
		let processes = BTreeMap::from([(pid, process.try_clone_to_owned()?)]);
		let snapshot = vec![0; MAX_TRACKED + 2];
		resume(pid)?;
		Ok(Box::new(JobChild {
			child,
			job,
			processes,
			snapshot,
		}))
	}
}
```

`Job::new` creates an unnamed,
non-inheritable job and sets
`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
(`windows_job.rs:89-106`):

```rust
// leptoskit/leptoskit@5ebda724f6a8:crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:89-106
impl Job {
	fn new() -> io::Result<Self> {
		// SAFETY: null attributes create a non-inheritable, unnamed owned job.
		let job = owned(unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) })?;
		let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
		limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
		// SAFETY: this information class matches the initialized buffer and
		// exact size. The job handle stays open throughout the call.
		check(unsafe {
			SetInformationJobObject(
				job.as_raw_handle(),
				JobObjectExtendedLimitInformation,
				std::ptr::from_ref(&limits).cast(),
				u32::try_from(size_of_val(&limits)).expect("job limits fit DWORD"),
			)
		})?;
		Ok(Self(job))
	}
```

No breakaway limit is set.
By the Windows job-object behaviour recorded in the vet report's section
`Context and hard constraints`,
children created by a process in the job join the job by default unless a breakaway limit
is set.
`Job` is an `OwnedHandle`,
so closing the last handle closes the job;
with kill-on-close set,
that terminates associated processes.

Termination and cleanup are explicit.
`JobChild::start_kill` calls `TerminateJobObject`
(`windows_job.rs:255-260`):

```rust
// leptoskit/leptoskit@5ebda724f6a8:crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:255-260
	fn start_kill(&mut self) -> io::Result<()> {
		let observed = self.observe();
		// SAFETY: this handle identifies only the invocation's owned job.
		check(unsafe { TerminateJobObject(self.job.0.as_raw_handle(), 1) })?;
		observed
	}
```

`JobChild::wait` waits for the leader,
tracks job members through `QueryInformationJobObject`
and owned process handles,
waits on each witness with a zero timeout,
and fails closed if the job's lifetime process total does not match the tracked witness
count (`windows_job.rs:262-303`):

```rust
// leptoskit/leptoskit@5ebda724f6a8:crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:262-303
	fn wait(&mut self) -> Pin<Box<dyn Future<Output = io::Result<ExitStatus>> + Send + '_>> {
		Box::pin(async {
			let status = self.child.wait().await?;

			loop {
				self.observe()?;
				let mut complete = true;

				for process in self.processes.values() {
					// SAFETY: every witness is an owned process handle opened
					// for synchronization, and a zero timeout cannot block.
					match unsafe { WaitForSingleObject(process.as_raw_handle(), 0) } {
						WAIT_OBJECT_0 => {}
						WAIT_TIMEOUT => complete = false,

						WAIT_FAILED => return Err(io::Error::last_os_error()),
						_ => return Err(io::Error::other("unexpected shell process wait status")),
					}
				}

				if complete {
					// Handles pin unique identities. Their signaled state
					// proves termination; matching the monotonic lifetime total
					// proves that no job member was missed. Accounting zero
					// alone does not provide this guarantee.
					let tracked =
						u32::try_from(self.processes.len()).expect("bounded witness count");

					if self.job.total_processes()? != tracked {
						return Err(io::Error::other(
							"shell cleanup could not witness every job member",
						));
					}

					return Ok(status);
				}

				tokio::time::sleep(Duration::from_millis(5)).await;
			}
		})
	}
```

The suspended child is resumed by enumerating system threads with
`CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)`,
`Thread32First` and `Thread32Next`,
opening threads owned by the child PID,
and calling `ResumeThread`
(`windows_job.rs:305-352`):

```rust
// leptoskit/leptoskit@5ebda724f6a8:crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:305-331
fn resume(pid: u32) -> io::Result<()> {
	// SAFETY: the returned snapshot is validated and owned by this function.
	let snapshot = owned(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) })?;
	let mut entry = THREADENTRY32 {
		dwSize: u32::try_from(size_of::<THREADENTRY32>()).expect("thread entry fits DWORD"),
		..Default::default()
	};
	// SAFETY: the snapshot is open and entry declares its exact buffer size.
	check(unsafe { Thread32First(snapshot.as_raw_handle(), &raw mut entry) })?;
	let mut resumed = false;

	loop {
		if entry.th32OwnerProcessID == pid {
			// SAFETY: the suspended owned child still holds this PID; only
			// threads belonging to that process are opened for resumption.
			let thread =
				owned(unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) })?;

			// SAFETY: the owned thread handle is valid until after this call.
			let count = unsafe { ResumeThread(thread.as_raw_handle()) };
```

This closes the child-runs-before-assignment race for a spawned child:
`pre_spawn` adds `CREATE_SUSPENDED`,
`wrap_child` assigns the suspended child handle,
and only then calls `resume`.
The assignment is to the freshly spawned child's handle,
not to the calling process.

`ProcessTree::stop` always terminates the container,
including after a normal leader exit,
waits for cleanup with a five-second timeout,
and releases the capacity permit only after cleanup succeeds
(`process_tree.rs:88-147`).
If cleanup fails,
the error is returned and the capacity permit is retained.
`ProcessTree::Drop` calls `start_kill` if still armed
and deliberately forgets the capacity permit
(`process_tree.rs:150-161`),
so runtime shutdown or an I/O error does not advertise the slot as free.
`ProcessTree::exited` on Windows calls
`windows_job::exited(self.child.as_mut()).await`
(`process_tree.rs:83-86`),
which downcasts the wrapper to `JobChild` and polls `observe` and `try_wait` every 5 ms
(`windows_job.rs:222-236`).

## Whether it can contain the caller itself or only children it starts

It can contain only children it starts,
not the caller itself.

- `windows_job` is a private module under `process_tree`
  (`src/desktop/process_tree.rs:11-12`),
  and `JobObject` is `pub(super)` (`windows_job.rs:54-55`).
  It is not exported from `src/lib.rs`.
  `src/lib.rs:245-286` exports `Shell`,
  `RunningChild`,
  `Cancellation`,
  `CommandPolicy`,
  `ArgumentPolicy` and `Limits`,
  with no job-object type and no process-assignment function.
- The only `AssignProcessToJobObject` call in the crate is at
  `windows_job.rs:73`.
  Its `process` argument comes from `child.process_handle()` at line 70,
  where `child` is the child passed to `wrap_child` from `CommandWrap::spawn`.
  The job itself is created at line 68 by `Job::new()`,
  one new job per `wrap_child` call.
- A search of the crate source for `GetCurrentProcess`,
  `assign_current_process`,
  `adopt`,
  `from_existing`
  and `process_handle` found only the child-handle usage in `windows_job.rs`.
  There is no API that takes an existing process,
  a current-process handle,
  or a parent's job.
- The only public spawn path is `Shell::spawn`
  (`src/desktop.rs:195-238`),
  which takes a `Request` with a command name and arguments,
  looks up a host-defined `CommandPolicy`,
  creates a `tokio::process::Command`,
  and calls `ProcessTree::spawn`.
  It always starts a new child;
  it cannot enroll the worker that calls it.
- Each spawned command gets its own `Job`,
  not a shared job.
  `JobObject::wrap_child` constructs `Job::new()` for each `CommandWrap` spawn,
  and `ProcessTree::spawn` wraps a fresh command each time.
  A worker that used `Shell` for `git` and tool commands would hold one separate job per
  child command and would itself remain outside every job.

Consequently,
used by the Rust worker,
this crate cannot satisfy the design's one-job requirement.
The worker stays outside every job object,
and each child it spawns through this crate is in its own job.
To put the worker itself inside a job with this crate,
a separate supervisor or launcher process would have to call `Shell`
and spawn the worker as its child.
That adds a supervisor process the accepted design does not have,
and H5 requires that design change to be stated for the owner before adoption
rather than added silently.

A supervisor built on this crate would also face an output-shape mismatch:
`Shell::spawn` creates a `tokio::process::Command` with piped stdout and stderr
(`src/desktop.rs:216-225`),
`run` reads both pipes into bounded `Vec` buffers,
and `RunningChild::wait` returns the captured `Output` only after the child and cleanup finish
(`src/desktop.rs:289-303,311-387`).
There is no public streaming stdout or stderr accessor on `RunningChild`,
so it cannot itself forward a worker's standard output to the PowerShell hook's
`BeginOutputReadLine` loop as the accepted design does.

## What it adds beyond the job object

- No supervisor process of its own:
  `Shell::spawn` spawns an in-process Tokio task with
  `runtime.spawn(run(tree, policy.limits, deadline, receiver))`
  (`src/desktop.rs:232`).
  The child process and its job handle are held by the caller's task and
  `RunningChild`.
  The crate does not start a separate supervisor process.
  Containing the worker would nevertheless require adding one in front of the worker,
  as described in the preceding section.
- An async runtime requirement:
  `Shell::spawn` calls `tokio::runtime::Handle::try_current()`
  and returns `Error::NoRuntime` when there is no running runtime
  (`src/desktop.rs:208`).
  Its doc comment says it requires a live Tokio runtime with I/O and time enabled
  and can panic if the runtime lacks those drivers
  (`src/desktop.rs:188-194`).
  The manifest requires `tokio` features
  `process`,
  `io-util`,
  `time`,
  `rt`,
  `sync`,
  `macros` and `signal`,
  and `process-wrap` features `tokio1`,
  `process-group` and `kill-on-drop`.
- A command-capability policy layer:
  `Shell::new` requires a non-empty map of `CommandPolicy` values and a `max_children`
  limit from 1 to 64 (`src/desktop.rs:150-173`).
  Each `CommandPolicy` fixes a canonicalized absolute executable and working directory,
  per-position argument slots (`Exact`,
  `OneOf` or anchored `Pattern`),
  an exact environment with the parent environment cleared,
  stdin null,
  output byte limits,
  and a deadline up to one hour
  (`src/desktop.rs:25-140,216-225`).
  Windows batch scripts are rejected because they run through `cmd.exe`
  (`src/desktop.rs:127-138`).
  Requests are capped at 64 KiB and 128 arguments,
  and combined output at 4 MiB
  (`src/lib.rs:28-32`).
  The readme calls this
  `process-tree supervision, not a sandbox` (`readme.md:42`),
  and it does not restrict filesystem,
  network,
  credentials or privileges.
  It is still a host-defined command-policy layer that constrains how every child is started,
  beyond owning a job object.
- Cancellation,
  deadline and output semantics:
  `RunningChild` exposes cancellation and waiting,
  and dropping it cancels its worker task
  (`src/desktop.rs:264-309`).
  Output capture is bounded and returned after termination,
  with explicit `Finish` reasons
  (`src/lib.rs:106-205`;
  `src/desktop.rs:311-387`).
  A failed cleanup retains capacity until the problem is resolved.
- Plugin and bridge surface:
  `src/lib.rs` implements a binary request and output codec,
  and optional `async-host` adds `ShellPlugin`,
  JSON configuration parsing,
  a cancellation registry,
  reply limits and shutdown
  (`src/host/desktop.rs:24-269`).
  Optional `guest` adds a wasm guest client
  (`src/lib.rs:304-320`).
  This pulls in `leptoskit_bridge` and its workspace dependencies,
  plus optional `serde` and `serde_json` for `async-host`.
- A `process-wrap` dependency:
  `ProcessTree::spawn` uses `process_wrap::tokio::CommandWrap` and `CommandWrapper`
  and wraps `KillOnDrop` plus the crate's own `windows_job::JobObject`
  (`src/desktop/process_tree.rs:5-33`).
  The job-object creation,
  kill-on-close and assignment for Windows are implemented in the candidate crate itself,
  not supplied by `process-wrap`.
- Source size:
  `src` has 6 Rust files and 1,859 lines by `wc -l`;
  the job-object module `src/desktop/process_tree/windows_job.rs` is 431 lines,
  `src/desktop.rs` is 415,
  `src/desktop/process_tree.rs` is 162,
  `src/lib.rs` is 501,
  `src/host/desktop.rs` is 270 and
  `src/host.rs` is 80.
  `tests` has 3 Rust files and 1,161 lines.

## Tests and CI

- Unit test in the job module:
  `windows_job.rs:371-430` contains
  `an_unobserved_member_cannot_be_reported_as_clean`.
  It creates a `tokio::process::Command` for `cmd.exe` that starts another `cmd.exe`,
  wraps it with `process_wrap::tokio::KillOnDrop` and `JobObject`,
  waits for the root to finish,
  asserts the job's total process count is greater than one,
  calls `start_kill`,
  then asserts `child.wait()` returns the error
  `shell cleanup could not witness every job member`.
- Integration process-tree tests:
  `tests/process_trees.rs:1-528` is compiled for macOS,
  non-ohos Linux and Windows.
  The fixture executes the test binary itself with a helper mode that spawns a branch child
  and leaf grandchild,
  writes their PIDs,
  and sleeps (`tests/process_trees.rs:30-108`).
  Windows-specific code pins descendant handles before the leader may exit
  (`observe_process` at lines 260-278 and
  `process_alive` at lines 280-326)
  and checks each descendant is alive before supervision and gone afterward.
  Tests at lines 328-527 cover:
  `normal_exit_timeout_and_output_limits_clean_descendants_before_returning_capacity`;
  `shutdown_joins_descendants_of_live_and_dropped_invocations` under `async-host`;
  `failed_spawn_returns_the_unused_capacity`;
  `runtime_shutdown_kills_the_container_without_releasing_unjoined_capacity`;
  `failed_cleanup_reports_an_error_and_forfeits_its_capacity` (Unix only);
  and
  `cancellation_drop_and_dropped_wait_clean_descendants_before_signalling_completion`.
- Other crate tests:
  `tests/children.rs:99-249` covers nonzero exit,
  binary output,
  no-runtime error,
  cancellation,
  owner drop,
  aborted wait,
  timeout and output limits,
  descendant cleanup,
  and scope denial.
  `tests/async_host.rs:121-382` covers typed RPC,
  binary output,
  cancellation and reaping,
  dropped invocations,
  shutdown,
  pre-cancelled and malformed calls,
  factory validation and required options.
- CI configuration:
  `.github/workflows/main-verification.yml:540-573` defines the
  `windows-tests` job,
  named `Windows Win32 and plugin tests`,
  running on `windows-latest` with
  `bash setup/scripts/test-shard.sh windows --no-fail-fast`.
  `setup/scripts/test-shard.sh:91-111` lists `leptoskit_plugin_shell` in the `windows` shard
  at line 104,
  and lines 265-289 build package arguments and run
  `cargo test --locked --all-features --package ...` for that shard.
  `.github/workflows/main-verification.yml:501-538` defines `windows-clippy`
  on `windows-latest`,
  running `bash setup/scripts/clippy.sh --shard "$SHARD"`;
  `setup/scripts/clippy.sh:103-128` resolves the `data-and-plugins` shard to include every
  `leptoskit_plugin_*` package,
  so it includes this crate.
- CI result at the recorded commit:
  GitHub Actions workflow run metadata for commit
  `5ebda724f6a8abfcbbf23e329168ff15e4ecd97c`
  shows the `main verification` run,
  started 2026-12-20T21:45:01Z,
  concluded `success` at 2026-12-20T22:51:26Z.
  Its check runs include
  `Windows Win32 and plugin tests` with conclusion `success`,
  `Windows Clippy (data-and-plugins)` with conclusion `success`,
  and `Windows Clippy (core-and-examples)` and `(cloud-and-cli)` with `success`.
  The run selection is controlled by the `monochange` gatekeeper,
  so not every future change need select every job.
  No test was run by this report.
- Fuzzing and mutation:
  no fuzz target or mutation workflow was found for this crate.
  `.github/workflows` and `setup/scripts` contain no `cargo-mutants`,
  `mutmut` or fuzz workflow entry;
  the only repository fuzz directory is under `crates/leptoskit_auth/fuzz` for SAML targets.
  The crate uses no property-test dependency and has no property-test module.
- Coverage:
  no crate-specific coverage configuration or published coverage report was found.
  Root `Cargo.toml:474` lists `cargo-llvm-cov`,
  and repository scripts under `setup/coverage_gate` exist,
  but no report for this crate was found.

## Maintenance audit

### Repository and release activity

- Repository:
  one human contributor `ifiokjr` with 1,415 contributions and one bot
  `monochange[bot]` with 6 contributions in the contributors API response.
  Repository created 2023-02-08,
  default branch `main`,
  last push 2026-12-21T00:07:19Z,
  not archived.
- Releases:
  GitHub releases are `v0.3.0` on 2026-11-07,
  `v0.4.0` on 2026-12-03,
  `v0.5.0` on 2026-12-13 and
  `v0.5.1` on 2026-12-14.
  crates.io has five versions from 2026-10-24 to 2026-12-14.
  The latest crates.io publish is `0.5.1`,
  matching the latest tag and release.
- Crate changelog:
  `crates/leptoskit_plugin_shell/changelog.md:7-17` records `0.5.1` and `0.5.0`
  with no package-specific changes,
  part of group `release`.
  Lines 19-49 record the `0.4.0` plugin-option fix,
  and lines 51-62 record `0.3.0`,
  which introduced the shell plugin's child processes and job-object cleanup.
- Crate history:
  GitHub commits touching `crates/leptoskit_plugin_shell` include
  `21f0e5522227` on 2026-10-28,
  `fix(shell): supervise descendant process lifetimes (#237)`,
  which added `windows_job.rs` and `tests/process_trees.rs`;
  `a0b19266760a` on 2026-10-30,
  clippy warning fixes;
  `b8a1d65a8a4e` on 2026-11-01,
  style changes;
  `da4763e98326` on 2026-11-09,
  plugin-option validation fix;
  and release commits through `45e37b927d56` on 2026-12-14.
  PR 237 was opened 2026-10-27 and merged 2026-10-28 by `ifiokjr`,
  with 6 commits,
  1,174 additions and 76 deletions,
  and no submitted reviews returned.
  There have been no crate path changes after the `v0.5.1` release commit,
  and the crate directory at HEAD matches that tag.
  Maintenance merges therefore reach a published release for this crate.

### Issue sample

- Issues updated in the last 12 months:
  the GitHub search API reported 43 issues updated since 2025-12-20.
  Because that exceeds 20,
  the 10 most recently updated were inspected without cherry-picking.
- Open issues at access:
  7 open issues.
  All 7 have zero comments,
  no labels,
  no assignee and no milestone.
  Six are owner-created backlog items from 2026-12-07 about `leptoskit_agent_ui` or
  `leptoskit_mcp`;
  the newest is issue 1509 by external user `gtayhutch`,
  created 2026-12-21T01:43:22Z,
  about a Win32 text view question,
  with zero comments at access.
- Ten most recently updated issues:
  issues 1509,
  1436,
  1435,
  1434,
  1433,
  1432 and 1431 are open;
  issues 1305,
  767 and 766 are closed.
  No issue in the sample has any comments,
  so maintainer comments number zero.
  Maintainer actions in the sample are closures of 1305,
  767 and 766 by `ifiokjr` and cross-references by `ifiokjr`;
  no labels,
  assignment or milestone events appear.
  No issue in the sample is about `leptoskit_plugin_shell` or its job object.
- Issue and pull-request search:
  a search for `leptoskit_plugin_shell` returned 4 items,
  all pull requests:
  release PRs 1471,
  6 and 1464,
  and feature PR 62 `feat(plugins): add scoped core, foreground and desktop services`.
  A search for `"job object"` returned 5 closed pull requests,
  including PR 237,
  and no open issue or pull request.
  A search for `JobObject` returned zero items.
- The tracker is low-signal:
  no open bug report,
  compatibility failure,
  security report or abandonment comment was found for this crate.
  The owner's open backlog items receive zero public comments.

### Pull-request sample

- Pull requests updated in the last 12 months:
  the GitHub search API reported 1,425.
  Five pull requests are open at access:
  owner-authored 1508,
  1493,
  1120 and 1086,
  and bot-authored release PR 1471.
  Because the updated count exceeds 20,
  the 10 most recently updated pull requests were inspected:
  1508,
  1471,
  1507,
  1506,
  1504,
  1503,
  1502,
  1501,
  1500 and 1499.
- Authors and states:
  nine of the 10 were authored by `ifiokjr` and one,
  release PR 1471,
  by `monochange[bot]`.
  PRs 1508 and 1471 are open;
  the other eight are merged by `ifiokjr`.
- Review and comment activity:
  the GitHub reviews endpoint returned no reviews for any of the 10 PRs.
  Review comment counts are zero for all 10.
  Human issue comments are zero.
  Issue comments are automated bot comments only:
  six PRs have one or two bot comments,
  including `lk` CLI compatibility and rendering performance reports.
- Merge latency:
  PR 1507 was created 2026-12-20T19:42:58Z and merged 2026-12-20T21:44:58Z,
  about two hours.
  PR 1506 was created 2026-12-20T19:06:29Z and merged 2026-12-20T19:57:09Z,
  about 51 minutes.
  PRs 1504,
  1503,
  1502,
  1501,
  1500 and 1499 were created 2026-12-19T02:06Z and merged 2026-12-20T01:36Z,
  about 23.5 hours.
  PR 1508 was open for about 17 minutes at access;
  PR 1471 was open since 2026-12-14.
- Maintainer concentration and external work:
  the contributors API lists only `ifiokjr` and `monochange[bot]`.
  All sampled merges were performed by `ifiokjr` without submitted reviews.
  No external contributor fix appears in the 10-item sample,
  so no unreviewed external fix was observed in that sample.
  CI checks run bot reports on the PRs,
  but no human review records appear.
- Security:
  the GitHub repository security-advisories endpoint returned an empty list.
  No security report appears in the issue sample.

### Maintenance classification

This is active maintenance with frequent releases from a single human maintainer
and weak public issue support.
The repository and crate were busy in late 2026,
the latest crate source is the `v0.5.1` release source,
and recent crate work reached a published release.
The owner merges own PRs without recorded reviews,
has no external contributors in the sample or contributor list,
and leaves public issues without comments or labels,
although the sampled open issues are mostly owner backlog and one recent external
question had only minutes of age at access.
The project is not abandoned.
The single-maintainer concentration,
unreviewed owner merges and low issue engagement are maintenance concerns for later
scoring,
not a screening hard-gate failure.

## Hard-gate outcomes

- Category fit:
  pass.
  It is a published Rust Cargo library crate with a `src/lib.rs` target,
  so a Rust program can depend on it.
  The PowerShell hook cannot link it directly;
  only the Rust worker or another Rust program can use it.
- H1,
  worker and every descendant end at prompt end and host exit or kill:
  fail as the accepted design requires the worker in the job.
  The source creates one job per child spawned through `Shell::spawn`
  and never assigns the worker.
  The worker stays outside every job and relies only on the shell pipe and its own exit path;
  each spawned child's job handle lives in the worker and closes when the worker exits or
  is killed,
  which can end that child's descendants,
  but the worker and all its descendants are not covered as one tree.
- H2,
  one job object containing the worker and every process it starts,
  ending its processes when closed:
  fail.
  `JobObject::wrap_child` creates `Job::new()` for each spawned child and calls
  `AssignProcessToJobObject` with that spawned child's process handle
  (`windows_job.rs:57-83`);
  no current-process assignment exists,
  and `JobObject` is private.
  The crate cannot enroll the caller worker,
  and each spawned command gets a separate job.
  Used by the worker,
  the worker and every process it starts are not one job object.
- H3,
  no stored process number,
  no shell job-control change,
  no inter-prompt process:
  pass at source for the crate's own behaviour.
  The crate stores no shell process number,
  does not change `$!` or the background-job count,
  and spawns no process between prompts.
  It still requires a Tokio runtime and a command policy for each child.
- H4,
  inspectable source,
  compatible licence and prebuilt artifact mapped to source:
  pass.
  Public source at tag `v0.5.1` and commit `5ebda724f6a8` is readable,
  the published crate checksum matches,
  `.cargo_vcs_info.json` maps the archive to the tag commit,
  the crate directory at HEAD matches the tag,
  the licence is Unlicense,
  compatible with `LGPL-3.0-or-later`,
  and there is no prebuilt or generated artifact that needs mapping.
- H5,
  fits the accepted design's prompt cycle:
  fail as the accepted design stands.
  The accepted design starts one worker directly from the PowerShell hook with no supervisor
  process and reads its standard output asynchronously.
  The crate cannot contain the existing worker.
  Containing the worker requires a supervisor or launcher process in front of it,
  which the design does not have,
  and if a supervisor used `Shell::spawn` it would only receive the worker's output
  after exit through `RunningChild::wait`,
  not as a stream.
  The crate also adds a Tokio runtime and a host-defined command policy layer
  that changes how the worker starts its children.
  These changes would need owner authorization,
  not silent addition.
- High-trust inspectability and security boundary:
  pass at source level.
  The Win32 job path is readable Rust with explicit `unsafe` blocks and `SAFETY` comments.
  The crate opens no network connection,
  reads no credential and writes no file in the job path.
  The broader command-policy and bridge surfaces are inspectable but add review weight.
  No security defect was found in the read source.
- Required platform:
  pass at source level.
  Windows x86-64 is supported through the `windows-sys` target dependency and Win32 job calls.
  The `windows-tests` and `windows-clippy` checks for commit `5ebda724f6a8`
  concluded success on GitHub.
  No runtime Windows validation ran in this task.
- Reproducible validation path:
  pass at screening and source level.
  The crate is inspectable source with a committed `Cargo.lock` in the published archive,
  and its Windows shard runs in GitHub CI.
  Finalist validation is not reached because the candidate exits on H2 and H5.

## Outcome and reason

Outcome:
**exit before finalist validation**,
not hard-gate confirmed and not a finalist.
The deciding evidence is at
`crates/leptoskit_plugin_shell/src/desktop/process_tree.rs:11-12` and `:25-34`,
`crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:54-83`,
`crates/leptoskit_plugin_shell/src/desktop/process_tree/windows_job.rs:89-106`,
`crates/leptoskit_plugin_shell/src/desktop.rs:195-238` and
`crates/leptoskit_plugin_shell/src/lib.rs:245-286`:
the crate's only job object is private and is created per spawned child,
and its only assignment call takes the handle of a freshly spawned child.
It cannot contain the calling worker,
and a worker that used it for its children would have each child in its own job while
the worker stayed outside every job.
That fails hard constraint H2.
A supervisor process in front of the worker could put the worker in one child job,
but the accepted design has no supervisor process,
so that is a design change under H5,
and it would also add a Tokio runtime,
a command-capability policy layer and output capture that has no streaming public accessor.
Since the worker runs no supervisor process of its own,
the candidate cannot satisfy the accepted design's job membership.
Its licence,
provenance,
tests,
Windows CI,
active release cadence and source provenance pass,
but soft evidence cannot rescue a hard-gate failure.
This file scores nothing and recommends nothing.

## Evidence records and commands

All reads ran on a CachyOS Linux x86-64 host,
kernel `Linux 7.3.9-2-cachyos x86_64`,
with no container or VM.
No candidate code was built,
tested,
installed or executed.
The clone command ran from the run's scratch setup:
`gh repo clone leptoskit/leptoskit <scratch>/leptoskit -- --depth 1`,
exit 0.
Source reads ran in the clone of `leptoskit/leptoskit` at
commit `5ebda724f6a8abfcbbf23e329168ff15e4ecd97c`.
Repository-record reads ran in `~/Monochromatic` at branch `main`.

- Source and provenance commands:
  `git log -1 --format='%H%n%cI%n%s'` returned clone HEAD and date;
  `git fetch --depth 1 origin tag v0.5.1` exited 0;
  `git rev-list -n 1 v0.5.1` returned `45e37b927d564d284fc8180c322a728c6410dde2`;
  `git diff --stat v0.5.1 HEAD -- crates/leptoskit_plugin_shell` printed no difference;
  `sha256sum` on cited source files recorded hashes;
  `wc -l` measured source and test lines.
- Published archive commands:
  `curl -sS -L -A 'monochromatic-vet' -o leptoskit_plugin_shell-0.5.1.crate
  https://static.crates.io/crates/leptoskit_plugin_shell/leptoskit_plugin_shell-0.5.1.crate`
  exited 0;
  `sha256sum` matched the crates.io checksum;
  `tar -xOzf leptoskit_plugin_shell-0.5.1.crate
  leptoskit_plugin_shell-0.5.1/.cargo_vcs_info.json` printed the git SHA and path;
  `tar -xzf` into the run scratch folder and `diff -rq` of `src` and `tests` exited 0.
- crates.io commands:
  `curl -sS -A 'monochromatic-vet'
  https://crates.io/api/v1/crates/leptoskit_plugin_shell/0.5.1`,
  `https://crates.io/api/v1/crates/leptoskit_plugin_shell` and
  `https://crates.io/api/v1/crates/leptoskit_plugin_shell/0.5.1/dependencies`
  returned version,
  checksum,
  licence,
  features and dependency rows.
- GitHub API commands:
  `gh api repos/leptoskit/leptoskit` returned repository metadata;
  `gh api repos/leptoskit/leptoskit/releases?per_page=100` and tags returned release and tag rows;
  `gh api repos/leptoskit/leptoskit/contributors?per_page=100&anon=0` returned contributors;
  `gh api repos/leptoskit/leptoskit/commits?path=crates/leptoskit_plugin_shell&per_page=20`
  and the same path query for `windows_job.rs` returned commit rows;
  `gh api -X GET search/issues` queries returned issue and pull-request counts and samples
  for updated dates,
  `leptoskit_plugin_shell`,
  `"job object"`,
  `JobObject` and open PRs;
  `gh api repos/leptoskit/leptoskit/pulls?state=all&sort=updated&direction=desc&per_page=10`
  returned the sampled PR rows;
  `gh api` calls for each sampled PR,
  its reviews and its issue comments returned the sample details;
  `gh api` calls for each sampled issue,
  its comments and its timeline returned issue details;
  `gh api repos/leptoskit/leptoskit/security-advisories` returned an empty list;
  `gh api repos/leptoskit/leptoskit/commits/5ebda724f6a8abfcbbf23e329168ff15e4ecd97c/check-runs?per_page=100`
  and the actions runs query returned check and workflow conclusions.
  All exited 0.
- Repository record commands:
  `rg`,
  `sed -n` and
  `nl -ba` read
  `LICENSE`,
  `rust-catalog.toml`,
  `package/async-prompt/cli/Cargo.lock`,
  `doc/decision/rust-dependency-catalog.md`,
  `doc/decision/music-player-third-party-licenses.md` and the vet report.
- Local lockfile parse:
  a Python 3 one-liner using `tomllib` walked `Cargo.lock` dependencies from
  `leptoskit_plugin_shell 0.5.1` and printed the closure size and names;
  exit 0.
- Elapsed times were not recorded for these read-only commands.
- No failure output needed to be kept in `keep/`.

## Evidence limits and what was not done

- No candidate code was built,
  tested,
  installed or run.
  No Windows host or guest was started.
  Windows runtime behaviour,
  prompt-end pipe close,
  host exit or kill,
  nested job membership and the suspended-child assignment path were not exercised.
- The dependency closure is derived from the repository `Cargo.lock` across all targets,
  features and dev-dependencies;
  no minimal build or dependency resolution ran,
  and transitive crate licence texts were not enumerated in this task.
- The maintenance sample covers 43 updated issues and 1,425 updated pull requests
  only through the 10 most recently updated of each,
  not every item.
  Issue comment and timeline reads covered the 10 sampled issues;
  review and comment reads covered the 10 sampled pull requests.
  Contributor concentration comes from the contributors API and the sampled PRs.
- The published archive omits a `LICENSE` copy;
  the manifest and repository carry the Unlicense text.
- There is no second reviewer and no owner approval for this file.
  The vet report owns the candidate ledger,
  scoring,
  sensitivity,
  ranking and any later recommendation.
- No product code,
  dependency,
  configuration or decision record was changed.
