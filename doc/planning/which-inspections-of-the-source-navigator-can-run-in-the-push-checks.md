# Which inspections of the source navigator can run in the push checks

Status:
unapproved and non-final,
written by Claude on 2026-12-26,
with a guard-run addendum written by Claude on 2026-12-27,
no review by another vendor has read it.

## The question

For each `inspect.*` task of `package/ide/app` in the two groups of [the list][no-job-list]
that begin "runs the source navigator's bundle checks" and "builds the source navigator in a bounded Podman container":
is it green,
red,
or impossible on a machine with no graphics card and no desktop,
and what does its run take.
This page changes no program and no list.

## Method and shared builds

One rented Google Cloud machine ran the tasks,
with 16 vCPUs,
32 GiB of memory,
and no graphics card,
no desktop session,
no `WAYLAND_DISPLAY`,
no `DISPLAY`,
and no `/dev/dri`.
The machine ran Ubuntu 24.04 without a desktop,
with Podman,
Rust nightly `2026-12-26`,
Node,
pnpm,
Pants,
and the locked tools `cargo-about`,
`slint-viewer`,
`monochromatic-nested-wayland-session 0.7.1`,
and `ripgrep`.
The machine also had the Ubuntu packages named for `package/ide/app`
and the nested compositor,
including `libfontconfig-dev`,
`libfreetype-dev`,
`libudev-dev`,
`libwayland-dev`,
`libxkbcommon-dev`,
`libdrm-dev`,
`libvulkan1`,
`mesa-vulkan-drivers`,
`libegl1`,
`libegl-mesa0`,
`libgl1-mesa-dri`,
`libgles2`,
`libgbm1`,
`libinput10`,
`fonts-noto-cjk`,
`fonts-noto-core`,
`fonts-noto-extra`,
`fonts-dejavu-core`,
`strace`,
and `fontconfig` for `fc-match`.

The shared builds ran once apart from the inspections:

- `//package/ide/app:runtime`:
  152 s.
- `//package/ide/app:notices`:
  17 s.
- Release `monochromatic-ide`,
  after `runtime` compiled the release dependencies:
  26 s for `cargo build --release --bin monochromatic-ide`,
  then a copy to `dist/monochromatic-ide`.
- `//package/ide/app:build.debug`:
  231 s.
- The terminal container image:
  85 s.
- The IDE container image:
  100 s.
- `//package/ide/app:linked-crates` with the Cargo volume filled:
  5 s.

Each task was called as the push checks call it,
with `pants --no-pantsd run //package/ide/app:<task>` under `GITHUB_JOB=rust-tests` and `CI=true`,
in the order of the list,
one after another,
and timed from the start of Pants to its exit.
A second run supplied the positionals each task declares,
and repeated the tasks whose first run failed before their program started.
For `inspect.log-stall`,
`inspect.watch-limit`,
`inspect.idle-cost`,
and `inspect.cadence`,
the second run also gave a private tmpfs directory as `XDG_RUNTIME_DIR`,
as their setup requires.
For the guard scripts and the measurements whose scripts copy the package and build it in Podman,
a later run baked the two sibling crates `package/nested-wayland-session/starting-a-program-in-a-test-rust`
and `package/speed-comparison-in-turns/core-rust` into the IDE image at the paths their relative manifest entries name,
because those scripts do not mount crate path dependencies
while `bin/run-bounded.ts` does.
That copy simulated only the missing mount;
no tracked file changed.

Every one of these `BUILD` targets is a `run_shell_command` with no `timeout` field,
so the target sets no time limit.
The only limit on its run is the Rust tests job leg's `timeout-minutes: 90` in `.github/workflows/push-checks.yml`;
the inspection loop also starts no task after its shard deadline.
The definitions of green,
red and impossible here are:
green ends with status 0 and checks what it says it checks;
red ends nonzero because of the task or its program;
impossible cannot pass on this machine because its program asks for `/dev/dri`,
a parent Wayland or X11 display,
or a hardware Vulkan adapter.

Impossible says how a task is written today and not what such a machine can do.
The crate's own window test runs in the push checks with neither a card nor a desktop:
`test.wayland` builds the `cpu-vulkan-for-tests` feature,
which lets the program draw with Mesa's CPU driver (`src/gpu_device/adapter.rs`),
and hosts it in the nested session.
The container image holds that driver too (`Containerfile`),
while `bin/gpu-arguments.ts` passes `/dev/dri` and names the Radeon driver alone.
So a guard inspection that stops at `stat /dev/dri` can go the same way,
because it builds a copy of its own.
Nobody has tried it yet.

## Each task

### `inspect.bundle`

Checks a built executable and the runtime directory it was built from,
without modifying either:
every embedded file byte for byte,
the license texts and `--licenses`,
startup and cache behaviour in an isolated copy,
the concurrent first start,
a damaged embedded part,
old cache folders,
and every linked crate's license text.
Needs `dist/monochromatic-ide`,
`target/release/runtime`,
`target/crate-licenses.json`,
`target/linked-crates.txt` (from `linked-crates`,
which uses the Podman image),
`monochromatic-nested-wayland-session` on PATH,
a Wayland session (`WAYLAND_DISPLAY`),
and the application's hardware Vulkan device for its window checks.

Run as the job calls it:
red in 22.7 s.
The inventory,
license texts,
old-cache removal and crate-license checks passed.
Deciding lines:
`{"name":"lone-copy-highlights","passed":false,"detail":"a Wayland session is needed to host the nested compositor"}`
and `Bundle checks failed for ...: lone-copy-highlights`,
which also names `later-start-reuses-cache`,
`damaged-cache-rebuilt`,
`shadowing-query-ignored`,
`concurrent-first-starts`,
and `damaged-embedded-part-reported`.
Verdict:
red on this machine;
the window checks are impossible without a desktop and a graphics card.
The inventory,
license texts,
old-cache and crate-license checks alone are green without either,
and the release workflow already runs inventory,
license-texts and crate-licenses on it.

### `inspect.bundle-guards`

Damages a copy of the built executable for each guard case:
clears its executable bit,
changes one byte inside the embedded SQL query,
SQL parser,
one grammar notice,
one font notice,
the application licence,
Helix's licence,
or the crate licence list,
and requires the matching bundle checks to fail while unrelated checks pass.
The baseline first requires the intact executable to pass every check the cases use.
Needs the same built executable,
runtime,
crate licences,
linked crates,
compositor on PATH,
and Wayland session as `inspect.bundle`.

Run as the job calls it:
red in 14.9 s.
Deciding line:
`Error: The intact executable does not pass its checks; inspect /root/temp/agent/ide-bundle-guard-ZFEv2p`.
Its baseline log holds the same
`a Wayland session is needed to host the nested compositor` failure for `lone-copy-highlights`;
one failed baseline check discards the whole task.
Verdict:
red on this machine;
impossible as written without a desktop and a graphics card.

### `inspect.annotation-guards`

Removes inlay-hint,
diagnostic and annotation guards in a disposable package copy,
runs each named integration or native window test before,
with the guard removed,
and after restoring it,
and requires the test to fail only while the guard is gone.
It runs the named tests in `localhost/monochromatic/ide` under Podman,
with `--device /dev/dri` and the Radeon Vulkan driver,
and takes the required `cache` directory positionally.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With the cache position supplied:
red in 3.9 s on the first baseline case `hint-stamp`,
`Error: Unexpected baseline result for hint-stamp; inspect /root/temp/agent/ide-annotation-guard-XjWuUx`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault,
the job gives no cache argument);
impossible without a graphics card once the argument is given.
The script also lacks the crate path mounts its container build needs.

### `inspect.cadence`

Records how the window picture changes frame by frame
while a scroll or minimap drag runs,
using `record DIR 60 bmp` on the nested compositor,
and prints the motion report.
It is a measurement,
not an assertion with a pass or fail result.
Needs the three positionals `scenario`,
`project` and `file`,
a project inside the private agent scratch root,
a built debug or release executable,
the Podman image for the build,
the nested compositor on PATH,
a parent Wayland display,
and the application's hardware Vulkan device.

Run as the job calls it:
red in 26.0 s,
after its build step spent 17.5 s compiling the executable.
Deciding line:
`missing required argument scenario`.
With `scroll /root/temp/agent/project view.txt`:
red in 17.8 s,
`Error: The compositor ended early; read /root/temp/agent/ide-cadence-naQzdP/run.log`;
its `run.log` carries `Error: winit backend init failed: Failed to initialize an event loop.`
and `No parent display is set (WAYLAND_DISPLAY, WAYLAND_SOCKET and DISPLAY are all empty or unset)`.
Verdict:
red as the job calls it (task fault);
impossible without a desktop and a graphics card.
It stays a measurement by hand:
a software-rendered cadence is not the shipped GPU cadence.

### `inspect.find-guards`

Removes find matching,
identity,
painting and navigation guards in a disposable copy,
runs each named library,
integration or native window test before,
removed and restored,
and requires the named failure only while removed.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Unexpected baseline result for identity-file; inspect /root/temp/agent/ide-find-guard-BmLLwf`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.

### `inspect.idle-cost`

Builds two debug executables from a disposable copy,
one with the shipped safety-sweep interval and one with the comparison interval,
then measures CPU time,
read calls,
directory listings and log output of each for 60 s per folder count and run in the nested compositor.
It is a measurement,
and a setting that accepts no sample ends the run red and names the setting.
Needs the `cache` positional,
a private memory-backed `XDG_RUNTIME_DIR` with mode 700,
the Podman image and its build dependencies,
the nested compositor on PATH,
a parent Wayland display,
and the application's hardware Vulkan device.

Run as the job calls it:
red in 4.2 s.
Deciding line:
`missing required argument cache`.
With the cache position it fails in 4.0 s with
`Error: XDG_RUNTIME_DIR must name a private memory-backed directory for the live session logs`.
Before the mend,
with a tmpfs `XDG_RUNTIME_DIR` and the sibling crates baked into the image:
green in 16.0 s,
but every summary read `accepted=0 rejected=0`,
`inotify_watches=none cpu_ms_per_s=none read_calls_per_s=none`,
`listings_per_s=none log_lines_per_s=none`.
`bin/inspect-idle-cost.ts` did not import `bin/inspect-idle-cost.samples-results.ts`,
so no session or measurement ran and no `results.json` was written.
Commit `cd4240f28cb` restored that import on 2026-12-26,
which commit `c9b8fae67f1` had dropped while moving the results list into `bin/inspect-idle-cost.sample-records.ts`.
The stand-in test `bin/inspect-idle-cost.test.ts` runs the script without a desktop
and proves the measurement loop is called and that a run with no accepted sample ends red.
The real measurement has not run since the mend;
it still needs a desktop with a graphics card.
Verdict:
red as the job calls it (task fault);
its earlier green exit without the import was a program fault,
since it measured nothing,
and that fault is mended.
It stays a measurement by hand,
and a real run still needs a desktop with a graphics card.

### `inspect.ignored-guards`

Removes ignored-entry guards in a disposable copy for the dimmed name,
row label,
model flag,
rule files,
nested ignore files,
entry bound,
stale answer drop and notices,
and runs each named library,
integration or window test before,
removed and restored.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Unexpected baseline result for dim-name; inspect /root/temp/agent/ide-ignored-guard-U8XNN3`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.

### `inspect.language-guards`

Removes language fencing,
readiness,
edit-refusal,
lookup,
scratch-lifecycle and stop-naming guards in a disposable copy,
and runs each named library or integration test before,
removed and restored.
It does not pass `--device /dev/dri`;
it runs `cargo test --offline --no-default-features` in the Podman image with the `cache` positional.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position and the sibling crates baked into the image:
red in 26.7 s.
The first three guard cases passed baseline,
removed and restored.
The fourth,
`fence-revision-worker`,
reached its baseline test `requests::reply_overtaken_by_a_reload_or_file_switch_is_dropped`
and the log says `running 0 tests` with
`test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.00s`,
so the runner reported status 0 but no test ran,
and the task stopped with
`Error: Unexpected baseline result for fence-revision-worker; inspect /root/temp/agent/ide-language-guard-X74SI3`.
Verdict:
red as the job calls it (task fault,
missing cache);
red with the argument on this machine because the case no longer matches a test name (program fault).
It needs no graphics card or desktop.

### `inspect.language-lifecycle-guards`

Removes language log relabelling,
log-queue,
shutdown,
wait-for-exit,
stderr-tail and settle guards in a disposable copy,
and runs each named library or integration test before,
removed and restored,
including ignored tests.
It runs `cargo test --offline --no-default-features` in the Podman image with the `cache` positional and no GPU device.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With the cache position and the sibling crates baked into the image:
red in 116.8 s.
Its baseline cases passed,
and the removed and restored checks of the relabelling,
queue and shutdown cases passed.
At `stderr-tail-not-kept-removed` the test failed but with a different text than the case expects:
`timed out waiting for the crash state to carry the server's last lines`
after `20.04s`,
where the case requires `the ended-server record lacks the server's last lines`
and `was_ready=true`.
The task ended with `Error: Unexpected result for stderr-tail-not-kept-removed`,
naming `/root/temp/agent/ide-language-lifecycle-guard-JduJnz`.
Verdict:
red as the job calls it (task fault,
missing cache);
red with the argument on this machine because the expected failure text
no longer matches the test's failure (task or program fault).
It needs no graphics card or desktop.

### `inspect.language-navigation-guards`

Removes language-navigation reply,
repaint,
popup,
virtual-row,
overtaken-request,
location-list,
history,
launch and pointer guards in a disposable copy,
and runs each named window test before,
removed and restored.
It builds the scripted server and runs the window tests in the Podman image
with `--device /dev/dri` and the Radeon Vulkan driver,
and uses the `cache` positional.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.7 s,
`Error: Cannot build the scripted server; inspect /root/temp/agent/ide-language-navigation-guard-hHequY`;
the build log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.

### `inspect.language-reap-rate`

Measured how often a language lifetime test left a child process behind,
in two variants of the worker (the current reaping and the former fixed pause),
over many runs in the Podman image.
It is a measurement,
not a pass or fail assertion.
It needs the `cache` positional,
the Podman image,
and no graphics card or display.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With the cache position and the sibling crates baked into the image:
red in 5.3 s.
Cargo built the language test in 2.4 s and printed
`Executable tests/language.rs (target/debug/build/ide/f2d5c2daff92ac3b/out/language-f2d5c2daff92ac3b)`.
The reader accepts only a path under `target/debug/deps/language-`,
so the task ended with `Error: Cargo did not name the language test executable for reaping-1`.
Verdict:
red as the job calls it (task fault,
missing cache);
red with the argument on this machine because the Cargo executable path differs from the pattern the reader accepts.
It needs no graphics card or desktop.
It stays a measurement by hand,
and its default run is 600 runs with 16 in parallel for two variants and two tests over two rounds.

### `inspect.log-stall`

Builds two debug variants from a disposable copy:
the shipped background log writer and a synchronous writer.
Each runs in the nested compositor with the application's standard output on a FIFO that is never read,
and the check requires the window to keep handling keys and drawing pictures,
the synchronous control to stall,
and no process to outlive the compositor.
Needs the `cache` positional,
a private tmpfs `XDG_RUNTIME_DIR`,
the Podman image,
the nested compositor on PATH,
a parent Wayland display,
and the application's hardware Vulkan device.

Run as the job calls it:
red in 4.1 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 4.1 s with `Error: XDG_RUNTIME_DIR must name a private memory-backed directory for the live session files`.
With a tmpfs `XDG_RUNTIME_DIR` and the sibling crates baked into the image:
red in 45.5 s,
after both variants built in 12.9 s and 3.8 s,
with `Error: background-writer: the compositor exited early`,
naming `/root/temp/agent/ide-log-stall-EkORLH/background-writer`.
The session's `compositor.log` carries `Error: winit backend init failed: Failed to initialize an event loop.`
and `No parent display is set (WAYLAND_DISPLAY, WAYLAND_SOCKET and DISPLAY are all empty or unset)`.
Verdict:
red as the job calls it (task fault,
missing cache);
impossible without a desktop and a graphics card with the argument.
The behavior is covered whole by the library test
`logging::background::tests::a_blocked_output_never_delays_the_logging_thread`,
which logs 5,000 records through the real subscriber while the output stalls for 4 s and fails on any delay,
and `inspect.language-lifecycle-guards` case `log-queue-waits-when-full`
shows that test fails when the guard is removed.

### `inspect.native`

Starts a real debug source navigator in the nested compositor with accessibility on,
on a generated or given disposable project,
after checking that system font fallback is isolated,
and leaves the window running for a person or a driver to inspect.
It is an interactive inspection,
not an assertion with a pass or fail result,
and takes optional `scheme` and `fixture` positionals.
Needs a built debug executable,
the Podman image for its build,
the runtime and notices artifacts,
`fc-match` from the `fontconfig` package,
the nested compositor on PATH,
a parent Wayland display,
and the application's hardware Vulkan device.

Run as the job calls it:
red in 15.5 s before `fc-match` was installed,
`Error: spawnSync fc-match ENOENT`.
With `fontconfig` installed:
red in 5.3 s,
`Error: winit backend init failed: Failed to initialize an event loop.`
and `No parent display is set (WAYLAND_DISPLAY, WAYLAND_SOCKET and DISPLAY are all empty or unset)`,
led by the command line naming `--accessibility` and `target/debug/monochromatic-ide`.
Verdict:
red on this machine because no parent display is set;
impossible without a desktop and a graphics card.
It stays by hand because it is an interactive window and accessibility harness.

### `inspect.refresh-latency`

Times external writes until the tree row or displayed source changes,
over repeated trials and runs of the ignored native measurement,
in disposable package copies and the Podman image,
and prints median and tail latencies.
It is a measurement,
not a pass or fail assertion.
Needs the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Latency run 1 failed; inspect /root/temp/agent/ide-refresh-latency-OoeybQ/run-1.log`;
the run log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.
It stays a measurement by hand.

### `inspect.search-guards`

Removes combined-search guards in a disposable copy:
result identity,
paint inputs,
scope containment,
count and record limits,
selection,
clear cell,
focus and accessibility guards,
and runs each named library,
integration or window test before,
removed and restored.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Unexpected baseline result for reply-generation; inspect /root/temp/agent/ide-search-guard-rLR7mM`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.

### `inspect.sidebar-guards`

Removes sidebar width bounds,
pointer zone edges,
focus ink and handle,
and accessible divider and tree-row guards in a disposable copy,
and runs each named window test before,
removed and restored.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Unexpected baseline result for drag-upper-bound; inspect /root/temp/agent/ide-sidebar-guard-L4H2GZ`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.

### `inspect.source-guards`

Removes source-view guards in a disposable copy across reading,
selection,
wrapping,
minimap,
tile slices,
texture limits and pointer cases,
and runs each named library,
integration or window test before,
removed and restored.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Unexpected baseline result for clip-chosen; inspect /root/temp/agent/ide-source-guard-81b45Q`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.
Its many native cases make it a hand run on a GPU machine in any case.

### `inspect.theme-guards`

Removes theme repaint,
scheme input,
selected ink,
row ink and tint and accent guards in a disposable copy,
and runs each named window test before,
removed and restored.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.7 s,
`Error: Unexpected baseline result for`
`unmodified-live_color_scheme_repaints_source_overlays_tree_find_bar_and_divider`;
the artifact is `/root/temp/agent/ide-theme-guard-35Yqp1`;
the baseline log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the argument.

### `inspect.watch-guards`

Removes change-watch guards in a disposable copy for the event filter,
root containment,
reread schedules,
watch limit,
server watches,
language forwarding,
highlighting warning and native wiring,
and runs each named library,
integration or window test before,
removed and restored.
It uses the `cache` positional,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.3 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 2.6 s,
`Error: Mutation source anchor is absent: if watches.limit.is_some() && watches.limited.is_empty() {`
from `bin/inspect-watch-guards.replace-one.ts`.
Verdict:
red as the job calls it (task fault,
missing cache);
red with the argument because the mutation anchor no longer occurs in the source (program fault).
Its window cases also need a graphics card.

### `inspect.watch-limit`

Builds a debug executable in the Podman image,
starts the real IDE in the nested compositor inside a disposable user namespace with a lowered inotify watch limit,
expands folders with keys,
counts failed watch calls with `strace`,
and checks one limit warning,
listing of a file created in an unwatched folder,
retry on scroll,
and the line when watches become available.
Needs the `cache` positional,
a private tmpfs `XDG_RUNTIME_DIR`,
the Podman image,
`unshare`,
`nsenter`,
`strace`,
the nested compositor on PATH,
a parent Wayland display,
and the application's hardware Vulkan device.

Run as the job calls it:
red in 4.0 s.
Deciding line:
`missing required argument cache`.
With the cache position:
red in 4.0 s with `Error: XDG_RUNTIME_DIR must name a private memory-backed directory for the live session log`.
With a tmpfs `XDG_RUNTIME_DIR` and the sibling crates baked into the image:
red in 11.3 s,
`Error: The compositor exited early; inspect /run/ide-runtime/ide-watch-limit-ZsAL1b/ide.log`;
its `ide.log` carries `Error: winit backend init failed: Failed to initialize an event loop.`
and `No parent display is set (WAYLAND_DISPLAY, WAYLAND_SOCKET and DISPLAY are all empty or unset)`.
Verdict:
red as the job calls it (task fault,
missing cache);
impossible without a desktop and a graphics card with the argument.
It stays a positive control by hand:
the watch-limit state,
backoff,
message,
retry and timers are covered by unit tests with a fake kernel.

### `inspect.watch-scope`

Compares the shipped watcher scope with a viewport-only scope in two disposable package copies,
alternating runs of the ignored native measurement `watch_scope_reveal_staleness`,
and reports watches and staleness at reveal.
It is a measurement,
not a pass or fail assertion.
Needs both required cache positions,
the Podman image,
`--device /dev/dri` and the Radeon Vulkan driver.

Run as the job calls it:
red in 2.4 s.
Deciding line:
`missing required argument cache`.
With both cache positions:
red in 2.8 s,
`Error: Run 1 of the shipped scope failed; inspect /root/temp/agent/ide-watch-scope-Ayptqa/shipped-run-1.log`;
the run log line is `Error: stat /dev/dri: no such file or directory`.
Verdict:
red as the job calls it (task fault);
impossible without a graphics card with the arguments.
It stays a measurement by hand,
and its decision to watch every expanded folder is already recorded in the package README.

## Guard inspections with the shared runner on 2026-12-27

A second session,
written by Claude,
ran on one rented Google Cloud machine with 8 vCPUs,
32 GiB of memory,
no desktop and no `/dev/dri`,
with the images prepared by `pants --no-pantsd export-codegen`,
and with `target/debug/runtime` and `target/crate-licenses.json`.
The guard scripts share `bin/guard-inspection-container.ts`,
which mounts the crate path dependencies with `pathDependencyVolumeArguments`,
chooses the hardware GPU arguments only when the `/dev/dri/renderD128` render node exists
and the `MONOCHROMATIC_GUARD_RENDER_MODE` environment variable does not force `cpu-vulkan-for-tests`,
and otherwise builds `cpu-vulkan-for-tests` with `VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json`.
Each script prints `GUARD_RENDER_MODE=...`;
these runs printed `GUARD_RENDER_MODE=cpu-vulkan-for-tests (Mesa CPU Vulkan, no /dev/dri)`.
With a card the shared runner takes `bin/gpu-arguments.ts` and builds no feature.
An omitted `cache` argument defaults to `target/guard-inspection-cache` under the package's target folder,
seeded from `target/debug/runtime` and `target/crate-licenses.json`.
The first cases of the other guards were selected with `-- '' '' <case>`,
where the empty cache and cargo positionals use the default cache and `only` names the case.
The two guard scripts that name no window test pass `none` and get no render driver or feature.

### `inspect.theme-guards`

Ran whole without arguments:
green.
The first run with a cold guard cache took 478 s,
and the final run with the cache warm took 170 s.
All three named tests passed at baseline and restored with status 0,
all seven guard removals failed with status 100 and were accepted,
and the last line was `Theme guard controls passed: ... (7 of 7 guards)` with the artifact
`/root/temp/agent/ide-theme-guard-24Vzkn`.
Verdict:
green on a machine with no graphics card and no desktop.

### `inspect.annotation-guards`

First window case `hint-stamp-native`:
its baseline passed with status 0,
then the script ended with `Error: Mutation source anchor is absent: let labelled = self.labelled == Some(displayed);`.
The window test now runs without a card;
the case's anchor no longer occurs in `src/annotation/blocks.rs` (stale case).

### `inspect.find-guards`

First window case `reload-recompute`:
baseline status 0,
removed status 100,
restored status 0,
and `Find guard controls passed: ... (1 of 39 guards)`.
Verdict:
green without a graphics card.

### `inspect.ignored-guards`

First window case `dim-name`:
baseline status 0,
removed status 100 with `drew #FFFFFF, expected about #CCCCCC`,
restored status 0,
and `Ignored-entry guard controls passed: ... (1 of 28 guards)`.
Verdict:
green without a graphics card.

### `inspect.language-navigation-guards`

First case `reply-request`:
baseline status 0,
removed status 100,
restored status 0,
and `Language navigation guard controls passed: ... (1 of 16 guards)`.
Verdict:
green without a graphics card.

### `inspect.search-guards`

First case that names a window test,
`model-replacement-click`,
is a lifecycle control with no removal:
its baseline passed with status 0 and the task ended `Search guard controls passed: ... (1 of 17 guards)`.
The next window guard,
`pending-open-focus`,
passed baseline with status 0,
failed with status 100 while removed,
and passed restored with status 0.
Verdict:
green without a graphics card.

### `inspect.sidebar-guards`

First window case `drag-upper-bound`:
baseline status 0,
removed status 100,
restored status 0,
and `Sidebar guard controls passed: ... (1 of 18 guards)`.
Verdict:
green without a graphics card.

### `inspect.source-guards`

First window case `clip-chosen`:
baseline status 0,
removed status 100,
restored status 0,
and `Source guard controls passed: ... (1 of 267 guards)`.
Verdict:
green without a graphics card.

### `inspect.watch-guards`

The script checks every case anchor before its first build and ended before any run with
`Error: Mutation source anchor is absent: if watches.limit.is_some() && watches.limited.is_empty() {`
from `bin/inspect-watch-guards.replace-one.ts`.
No baseline or guard removal ran (stale case).

## Guard cases checked on every push on 2026-12-27

`//package/ide/app:test.bin` runs `bin/inspect-guard-cases.test.ts` beside every guard script
on every push that changes the package.
The test goes over all cases of the eleven guard inspections
and finds each source anchor through the same `findGuardCaseAnchor` helper the scripts use,
including every extra `also` edit of `inspect.source-guards`.
It also checks that the test filter each case names matches a test defined in the crate
that script's cargo command runs:
`src/main.rs` for `--bin monochromatic-ide`,
`src/lib.rs` for `--lib`,
and `tests/<integration>.rs` for `--test <integration>`,
exact where the command passes `--exact` or nextest `test(=name)` and as a substring otherwise.
A case whose anchor is absent or repeats without `occurrence`,
or whose test filter finds no test,
is stale.
Stale cases stand by script and name only in `bin/inspect-guard-cases.stale.data.ts`.
The test is red for a stale case not in that file and for a listed case that was mended,
so mending a case removes its name from the file.

On 2026-12-26 the scan found 64 cases with an absent anchor and 6 with an ambiguous anchor.
The test also found 6 cases whose named test filter runs no test,
one in `inspect.watch-guards` and five in `inspect.language-guards`.
The mended cases are `overflow-rereads` and `limit-left` of `inspect.watch-guards`,
`launch-refused-explained` of `inspect.language-navigation-guards`,
`empty-query` and `closed-bar-edit` of `inspect.find-guards`,
and `same-file-focus` of `inspect.search-guards`.
Their anchors now match the current source or name the repeated occurrence,
and `overflow-rereads` names its renamed test `recovery::a_queue_overflow_event_requests_a_full_reread`.
The 23 stale cases of `inspect.annotation-guards` found their safeguards again the same day:
all 23 were still there,
in files the source had been split into,
and each test turned red without its safeguard on a rented machine with no graphics card.
The others followed by the next day the same way,
and `bin/inspect-guard-cases.stale.data.ts` is empty.
Two of them were findings:
`empty-tail-not-a-row` is gone,
because no text makes Parley 0.14 leave the empty line its safeguard looks for,
and five cases of `inspect.language-guards` stayed green without their safeguard,
because their tests start themselves again by name and the name was the one from before their file was split.
Fifteen tests had run nothing that way since 2026-11-26;
`run_child` in `tests/language/support/child_process.rs` asks for a sign that the test ran now.
The check holds the line and test of every remaining case while those mends continue,
and a new stale case fails `//package/ide/app:test.bin` at once instead of waiting for the hours-long inspection.

## Rank

### Put into the job as they are

None.
The job gives no task arguments,
so every task with a required positional fails its wrapper's argument check before its program starts.
The two remaining bundle tasks and the interactive native inspection fail at once on the missing parent display.

### After which change

Passing the required arguments and giving the guard scripts a default disposable cache is the first change.
The cache must hold `debug/runtime` and `crate-licenses.json`,
as the package handover records.
The second change is to mount the crate path dependencies into the Podman builds,
as `bin/run-bounded.ts` does with `pathDependencyVolumeArguments`;
without it the builds fail on `/nested-wayland-session/starting-a-program-in-a-test-rust/Cargo.toml`.
The third change is to add `tool:nested-wayland-session` and `apt:fontconfig`
to the runner needs of `package/ide/app` for the compositor tasks and `fc-match`.

On a machine with no graphics card and no desktop,
the tasks that need no GPU or display are the language guard inspections and the language reap-rate measurement.
Even with the arguments,
the path mounts and the cache,
each stops at a real finding found in its first run:
`inspect.language-guards` at a test filter that runs 0 tests,
`inspect.language-lifecycle-guards` at an expected failure text that no longer matches,
and `inspect.language-reap-rate` at a Cargo executable path its reader rejects.
They need those findings mended before they can be put in the job.
No task among these becomes green on this machine without further changes.

The bundle tasks look at the shipped executable,
which refuses a CPU adapter on purpose,
so their window checks need a graphics card.
The guard inspections build their own copy and can build it with `cpu-vulkan-for-tests`,
which changes nothing about the shipped application:
the shared runner now does this where no card exists,
as the 2026-12-27 section records,
and `inspect.theme-guards` ran whole green while six other first window cases ran green.
`inspect.annotation-guards` and `inspect.watch-guards` no longer stop at stale mutation anchors,
since their stale cases are mended,
and `bin/inspect-guard-cases.test.ts` checks every case's anchor and test on every push.
The non-window checks of `inspect.bundle` already pass on this machine,
and the release workflow already runs them against the release artifact.

### Covered by a test

`inspect.log-stall` is covered whole by `logging::background::tests::a_blocked_output_never_delays_the_logging_thread`
in `src/logging/background_tests.rs`.
That test logs 5,000 records through the real subscriber while the output stalls for 4 s,
requires every call to return in under 1 s and the whole burst in under 3 s,
requires records to be counted as lost rather than blocking,
and accounts for every record.
`inspect.language-lifecycle-guards` case `log-queue-waits-when-full`
mutates the queue to wait for room and observes that test fail,
so the guard control is covered too.
The inspection adds only the same guard driven through the real window and its synchronous-writer control;
the task and its `BUILD` target can be removed.

### Stay by hand and why

- `inspect.cadence`,
  `inspect.idle-cost`,
  `inspect.refresh-latency`,
  `inspect.watch-scope`
  and `inspect.language-reap-rate` are measurements with no pass or fail assertion;
  their outputs are numbers for a decision,
  and the first four need a desktop and a hardware GPU for their measurements to mean anything.
- `inspect.native` is an interactive window and accessibility harness with no assertion;
  it waits for the program to exit and needs a desktop and a GPU.
- `inspect.watch-limit` is a positive control on the real kernel limit and the window,
  while its state,
  backoff,
  message,
  retry and timers are covered by the fake-kernel unit tests;
  run it by hand when that code changes on a GPU machine.
- `inspect.annotation-guards`,
  `inspect.find-guards`,
  `inspect.ignored-guards`,
  `inspect.language-navigation-guards`,
  `inspect.search-guards`,
  `inspect.sidebar-guards`,
  `inspect.source-guards`,
  `inspect.theme-guards`
  and `inspect.watch-guards` run their tests in Podman with the shared runner;
  where no `/dev/dri/renderD128` render node exists it builds `cpu-vulkan-for-tests` and passes Mesa's CPU Vulkan driver,
  and with a card it keeps `--device /dev/dri` and the Radeon driver.
  The eleven guard inspections run at night in the `guard-inspections` check of `push-checks.yml`,
  for the cases whose code or test changed.
  Their cases are checked for line and test on every push by `bin/inspect-guard-cases.test.ts`.
- `inspect.bundle` and `inspect.bundle-guards`
  need the nested compositor on a Wayland session and the application's hardware GPU for their window checks;
  the release workflow already checks the built release executable's inventory,
  license texts and crate licences.

### Time against three minutes

`inspect.bundle`'s four non-window checks passed inside its 22.7 s run,
so that subset fits under three minutes without GPU or desktop,
although the release workflow already runs it.
The language inspections do not fit within the measured time:
`inspect.language-lifecycle-guards` took 116.8 s to reach its failure before the last cases,
and `inspect.language-guards` took 26.7 s to reach its fourth case;
neither full run was reached,
so their remaining cost is unmeasured.
`inspect.language-reap-rate` starts 600 runs with 16 in parallel for two tests,
two variants and two rounds,
4,800 test processes in all,
so its default run does not fit under three minutes either.
`inspect.log-stall` costs nothing new because its test already runs in the crate's suite.
The guard inspections that now run without a card are measured in the 2026-12-27 section:
`inspect.theme-guards` whole took 478 s cold and 170 s warm,
so it does not fit under three minutes,
and eight other guard runs together took 208 s.
Tasks that still ask for a hardware adapter or a parent display are impossible on this machine,
so their run time here is not the time a GPU machine would pay.

## Ten container tasks measured on a rented machine on 2026-12-28

Status:
unapproved and non-final,
written by Claude on 2026-12-28,
no review by another vendor has read it.

One rented Google Cloud machine ran the ten tasks of `package/ide/app` one after another,
with 4 vCPUs,
16 GiB of memory,
and a 50 GiB disk (39.8 GiB free at the start).
It was a `c3-standard-4` running the mvm dev-tools image,
with the Rust toolchain the lock pins,
`bubblewrap`,
`ripgrep`,
`rust-analyzer`,
and `/run/user/0` as `XDG_RUNTIME_DIR`.
The image built cold in 213 s,
`fetch` took 19 s,
and `runtime` took 681 s (263,956 KiB peak RSS);
the tasks ran after those shared needs.
The mvm command ran as root;
the GitHub container-tests job runs as the non-root runner user,
so the root-only remount probe of `inspect.language-confinement` needs the GitHub run to confirm its verdict.

The GitHub run 52202846482 of 2026-12-28 was green for `inspect.find-regex`,
`inspect.language-lifecycle`,
`inspect.search-runtime`,
`lint.release` and `test.nextest-config`,
which run at night since then.
It was red for two,
each with one check that saw nothing there:

- `inspect.language`:
  "rust:
  dependency definition is flagged outside project",
  because the job installed no source of the standard library,
  which the definition lies in;
- `inspect.language-confinement`:
  "the acquisition check can see type acquisition when it is not switched off",
  because the check used `tsrs`,
  which acquires no types.

The job installs `rust-src` since then,
and the second inspection copies the TypeScript compiler,
which does acquire types.
Both were green in run 52221402755 of 2026-12-28,
the second one with its remount probe refused for the non-root user,
and both run at night.
All ten together used about 12.4 GiB of disk,
leaving 26.0 GiB free.

- `inspect.find-regex`:
green,
8 s after cold `runtime` (4 s on a warm template),
204,800 KiB peak RSS,
about 54 MiB of disk;
it ran one `find_reference` nextest test and passed.
Put in the nightly check.
- `inspect.language`:
green after the mend in `bin/inspect-language.leftovers-and-summary.ts`,
38 s,
206,320 KiB peak RSS,
about 46 MiB of disk.
Before the mend it ended red with `Language inspection FAILED` and every case's `no process is left in the fixture` failed because `leftovers()` returned an array of promises rather than strings.
Put in the nightly check.
- `inspect.language-confinement`:
158 s on the root-run rented machine,
647,572 KiB peak RSS,
about 97 MiB of disk.
Its `undo.direct-remount-rw` probe succeeded because the mvm command runs as root,
which changed the project mount and caused the later write probes to pass;
on a non-root runner the same probe is expected to fail.
Put in the nightly check.
- `inspect.language-lifecycle`:
green after a 10 s bounded wait for processes still ending after a quiet shutdown,
30 s,
207,088 KiB peak RSS,
about 46 MiB of disk.
Before the mend the TypeScript quiet shutdown failed `no server or sandbox process is left` on three lingering processes.
Put in the nightly check.
- `inspect.language-toolchain`:
red in 4 s with `This check needs the installed chromapm link at .../.cache/chromapm-bin/chromapm`.
With `chromapm install` run by hand it then fails `the provisioned toolchain has no node`,
because the node row is a `systemPackage` row and `chromapm bin --json` lists no node link.
`chromapm install` also installs every locked tool (about four and a half minutes on the rented machine).
Left out with that reason.
- `inspect.listview-algorithm`:
red in 2 s with `missing required argument source`;
it needs the path of Slint's repeater source.
Left out with that reason.
- `inspect.search-runtime`:
green in 3 s with `rg` on `PATH`,
203,868 KiB peak RSS,
about 56 MiB of disk;
it ran `rg --version` in the image and judges its exit status.
Put in the nightly check,
  with `tool:ripgrep` for its root `rg` system binary.
- `inspect.server-watches`:
green in 209 s,
216,388 KiB peak RSS,
about 168 MiB of disk;
it writes measurements only and asserts nothing.
Left out with that reason.
- `lint.release`:
green in 193 s cold (18 s on a warm template),
230,180 KiB peak RSS,
about 1.05 GiB of disk;
`cargo clippy --release --bin monochromatic-ide -- --deny warnings` passed.
Put in the nightly check.
- `test.nextest-config`:
red in 3 s with `invalid container path "--volume", must be an absolute path` because the script wrapped the already flag-bearing `pathDependencyVolumeArguments` in another `--volume`;
after the mend it is green in 15.2 s,
204,536 KiB peak RSS.
Put in the nightly check.

The seven tasks put in the nightly check add 1,358,210 ms (about 22.6 minutes) to the planner's estimate,
from 232.9 to 255.6 minutes.
The ide/app package's estimate rises from 33.9 to 56.6 minutes;
the package still fits in one leg.
The shard count stays 6 (below the limit of 12 machines) because 15,333,636 ms over the 2,580,000 ms budget after setup still rounds to 6.
The cold image build (213 s),
`fetch` (19 s) and `runtime` (681 s) are 913 s of that addition.
The peak task memory is 647,572 KiB,
well inside 16 GiB;
the fresh run used about 12.4 GiB of disk against GitHub's about 20 GiB free.

[no-job-list]: ../../package/monorepo-task/core-exec/src/ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts
