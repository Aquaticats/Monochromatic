# Helium 0.20.2.1 launcher sessions stall on disk-backed diagnostic metrics writes

## Status at 2026-11-17T17:41:51-05:00, reapplied on the CachyOS machine

The workaround is reapplied on a new machine
and now also covers starts that skip the launcher.
Helium is `0.21.3.1` (Chromium `157.0.8103.78`) from the Arch `helium-browser-bin` package,
and the home directory is on ZFS (`zpcachyos/ROOT/cos/home`),
not Btrfs.
Before the change,
the user's running Helium (PID `27925`) mapped
`BrowserMetrics/BrowserMetrics-6AFCB14B-6D15.pma (deleted)`,
so the same mapped-metrics path is live on this version.
That browser was not restarted,
because the last automated restart lost the user's session
(see "Session restoration failure");
it keeps its mapping until the user next starts Helium.
(The user restarted it at `2026-11-17T17:57:06-05:00`;
the new browser has no mapping,
see "Next action".)

The stalls in "Metrics write faults block the main thread" were captured on Btrfs.
No stall has been captured on this ZFS machine,
so this removes the same mapping without a measured freeze reduction here.

### What changed on 2026-11-17

- [`launcher.ts`](helium-window-freezes/launcher.ts) now execs `/usr/bin/helium-browser`,
  the package's wrapper script,
  which still reads `helium-browser-flags.conf` and sets `LD_LIBRARY_PATH`.
  The AppImage path it used before does not exist on this machine.
- The launcher now writes `read-only-so-helium-keeps-diagnostic-metrics-in-memory.txt`
  inside `BrowserMetrics` before making the folder `0500`.
  Helium deletes an empty `BrowserMetrics` folder within seconds of startup,
  so with the empty folder alone an in-browser relaunch mapped the file again
  (see "Verification on Chromium 157").
  A read-only folder that still holds a file cannot be deleted,
  so every later start of that profile takes the local-memory fallback,
  whether or not it goes through the launcher.
  Tested:
  a plain `/usr/bin/helium-browser` start of a prepared profile and `chrome://restart`.
  Inferred from the folder persisting,
  not run:
  the relaunch Helium offers after a flag change or a package update,
  web-app shortcuts (their `Exec=` calls `/opt/helium-browser-bin/helium-wrapper` directly),
  and `helium-browser` typed in a terminal.
- `${HOME}/.local/share/applications/helium.desktop` is a copy of the package's
  `/usr/share/applications/helium.desktop`
  with only its three `Exec=` lines changed to
  `/usr/bin/node /home/user/.local/lib/helium/launcher.ts`,
  keeping `%U` and `--incognito`.
  `/usr/bin/node` comes from the Arch `nodejs` package (`26.13.1`);
  the old exposure path `${HOME}/.local/share/monochromatic-dev/toolchain-global/exposure/node`
  does not exist here.
  `desktop-file-validate` passed,
  and `kbuildsycoca6 --menutest` lists `helium.desktop` under `Internet/`.
- The user's real profile folder `${HOME}/.config/net.imput.helium/BrowserMetrics`
  was prepared the same way at `2026-11-17T17:40:15-05:00` while Helium ran,
  so the next start through any path is covered.

Tradeoffs beyond those in "Verified workarounds":
the local desktop entry does not follow later package changes to
`/usr/share/applications/helium.desktop` (new actions or translations),
so compare the two after a Helium update that changes it.
Deleting the local entry restores the package's entry.
To undo the folder,
make it writable (`chmod u+w`) and delete it.
A profile directory that has never been started through the launcher,
such as a new `--user-data-dir`,
still maps the file until its first launcher start.

### Source check on Chromium 157

The installed Chromium `157.0.8103.78` is tag commit `4b3d0dabb8250b6f152d2d85d79e7706e309d087`,
resolved through GitHub's ref API.
Its [`components/metrics/persistent_histograms.cc:183-189`][mapped-init-157]
still creates the upload folder and then tries the mapped file:

```cpp
// chromium/components/metrics/persistent_histograms.cc
base::FilePath upload_dir = metrics_dir.AppendASCII(kBrowserMetricsName);
base::CreateDirectory(upload_dir);

result = InitWithMappedFile(metrics_dir, upload_dir);
```

Its [`components/metrics/persistent_histograms.cc:212-221`][memory-fallback-157]
still falls back to local memory when no allocator was created:

```cpp
// chromium/components/metrics/persistent_histograms.cc
if (!allocator) {
  // If no allocator was created above, try to create a LocalMemory one here.
  // This avoids repeating the call many times above. In the case where
  // persistence is disabled, an early return is done above.
  base::GlobalHistogramAllocator::CreateWithLocalMemory(kAllocSize, kAllocId,
                                                        kBrowserMetricsName);
```

The early call in `chrome/app/chrome_main_delegate.cc` was not reread at `157`:
the GitHub contents API refused that request with HTTP `429`.
The positive control in "Verification on Chromium 157" shows the mapping is still created at startup.

The spare file `BrowserMetrics-spare.pma` in the profile root is still written:
[`persistent_histograms.cc:274-285`][spare-file-157]
schedules its creation as a delayed,
lowest-priority worker task.
With `BrowserMetrics` read-only,
`InitWithMappedFile` cannot move it into the folder,
so it stays in the profile root.
That write happens on a worker,
not through a mapping the browser main thread keeps writing to.

### Verification on Chromium 157

The harness is
[`check-metrics-mapping-on-throwaway-profile.ts`](helium-window-freezes/check-metrics-mapping-on-throwaway-profile.ts).
It starts Helium on a throwaway profile in its own systemd user unit,
with `--ozone-platform=headless` so no window opens,
and reads the browser main process's `/proc/<pid>/maps` after startup and 30 s later.
With `restart`,
it also opens `chrome://restart` over DevTools and checks the relaunched process.

```sh
# From doc/troubleshooting/helium-window-freezes; arms: control, launcher, desktop, sentinel
node check-metrics-mapping-on-throwaway-profile.ts "${HOME}/temp/agent/<scratch-folder>" control restart
```

Arms with a disk-backed mapping:

- `control`,
  plain `/usr/bin/helium-browser`:
  one `BrowserMetrics/*.pma (deleted)` mapping after startup,
  30 s later,
  after `chrome://restart`,
  and 20 s after that.
  This is the positive control.
- `launcher` before the file-inside change:
  no mapping after startup or 30 s later,
  but `BrowserMetrics` was already gone 3 s after start,
  and after `chrome://restart` the relaunched browser mapped `BrowserMetrics-6AFCD6EF-46B75.pma`.

Arms without one:

- `sentinel`,
  plain `/usr/bin/helium-browser` on a profile whose `BrowserMetrics` was made `0500` with a file inside beforehand:
  no mapping at any of the four checks,
  and the folder and file survived.
- `launcher` after the change,
  on a fresh profile:
  no mapping at any of the four checks.
  A second launcher run on the same profile also had none,
  which shows the launcher can rewrite its file inside the read-only folder.
- `desktop`,
  the installed `helium.desktop` main `Exec=` line:
  no mapping at any of the four checks.
- `prepared-mid-session`,
  which mirrors how the user's real profile was prepared:
  plain Helium mapped `BrowserMetrics-6AFCD9C7-4B642.pma` after startup and 30 s later;
  its 4,194,304-byte `BrowserMetrics-spare.pma` appeared 90 s after start;
  the folder was then made read-only with a file inside while that browser ran,
  and it kept its existing mapping.
  After `chrome://restart`,
  the relaunched browser had no mapping,
  was still running 20 s later,
  and the folder was intact.
  `coredumpctl` recorded no Helium core dump during the run.

Every browser stayed running through its checks and was then stopped by the harness.
The `prepared-mid-session` run used the committed harness;
the other arms ran in a scratch predecessor with the same checks,
before the harness was committed.
Logs are in `${HOME}/temp/agent/helium-metrics-launcher-check-on-chromium-157-2026-11-17/keep`
and `${HOME}/temp/agent/helium-metrics-prepared-mid-session-check-2026-11-17/keep`.
No crash report appeared in Helium's crash database during the runs,
which the throwaway browsers share with the real profile
(`${HOME}/.config/net.imput.helium/Crash Reports`;
only its `settings.dat` changed).
The harness and the launcher pass `mise run lint:types` from the companion folder.

#### Probe errors caught before trusting a result

The first three rounds reported no browser process in any arm,
so their results were discarded:

- Chromium moves its browser main process out of the launching unit
  into its own `app-org.chromium.Chromium-<pid>.scope`,
  so the unit's `cgroup.procs` lists only its children.
  Stopping the unit also leaves the browser running:
  two relaunched throwaway browsers survived and were stopped by scope.
- Chromium rewrites its process title into one space-joined string,
  so splitting `/proc/<pid>/cmdline` on NUL bytes finds no `--user-data-dir=` argument.
- A missing `BrowserMetrics` folder proves nothing:
  Helium deletes the folder and the active file soon after startup,
  and the mapping stays live as `(deleted)`.
  Only `/proc/<pid>/maps` shows it.

During the third round,
direct reads of the running browsers' `/proc/<pid>/maps` gave the same split as the final rounds
(control mapped,
launcher not,
relaunch mapped);
they are kept as `run3-direct-maps-readings.txt` in the same log folder.

## Status at 2026-11-03T02:27:03-05:00

Captured main-thread stalls include writes to Chromium's `BrowserMetrics` memory mapping.
A launcher workaround now forces the verified memory-only fallback.
The user's subsequent manual launcher invocation has no `.pma` mapping.
This removes an observed blocking path;
it does not establish that every reported freeze has the same cause or fix the underlying filesystem latency.
The user reports whole-window freezes despite the existing I/O-weight mitigations,
and says Firefox does not show the problem.
The user specifically suspects excessive `fsync` calls
and requested a comparison with ordinary Chromium.
Browser restarts are authorized.

## Symptom

The entire Helium window becomes unresponsive,
including browser controls.
This is distinct from the historical Plasma and Helium incidents in
[`bazzite-desktop-input-stalls.md`](bazzite-desktop-input-stalls.md).
The user confirmed a normal-profile Helium freeze around `2026-11-03T01:59:00-05:00`.
During the same interval,
the normal browser main thread appeared in `wait_current_trans` across repeated samples.

## Root cause

### Metrics write faults block the main thread

At `2026-11-03T02:05:04-05:00`,
the original main thread faulted while writing address `0x7f453a1b61cc`.
The event's instruction pointer `0x55a645c36a65` matched the blocked thread's current instruction pointer.
The address fell inside its mapped
`BrowserMetrics/BrowserMetrics-6AE8D6B5-2176.pma` file.
The kernel stack showed:

```text
# /proc/8566/stack during the matching write fault
folio_wait_bit_common
folio_wait_writeback
btrfs_page_mkwrite
do_page_mkwrite
do_wp_page
__handle_mm_fault
handle_mm_fault
do_user_addr_fault
exc_page_fault
asm_exc_page_fault
```

Later matching faults in the same mapping showed
`wait_current_trans`,
`start_transaction`,
`btrfs_dirty_inode`,
`file_update_time_flags`,
and `btrfs_page_mkwrite`.
A captured metrics-write wait occupied `6,622 ms` of observed blocked time
from `02:13:58` to `02:14:04` local time.
These intervals were sampled at `100 ms`,
not measured as exact fault latency.

The observer recorded write faults only.
A later read fault can retain a stale preceding write event.
Attribute a mapping only when the instruction pointer matches
and the kernel stack shows the corresponding write-fault path.
The unmatched `filemap_fault` samples are not attributed to metrics.
Raw evidence is in
`${HOME}/temp/agent/helium-fsync-capture-20261103/pagefaults.jsonl`.

### Scope beyond Helium checked at 2026-11-03T02:42:31-05:00

The later [fresh upstream reproduction](chromium-disk-responsiveness/live-histogram-reproduction.md)
establishes mapping attribution in official Chromium `159.0.8141.0`.
It is a separate run from the historical Chromium observation described in this section.

The captured storage-wait behavior is not exclusive to Helium.
The retained main-thread observer also recorded ordinary Chromium PID `2972354`
in `folio_wait_writeback` through `btrfs_page_mkwrite`,
including a sample at `2026-11-03T02:08:41.068-05:00`.
Its process name was `chromium-browse`,
and the observer selected browser main processes while excluding `--type=` subprocesses.
Evidence is in
`${HOME}/temp/agent/helium-fsync-capture-20261103/main-thread.jsonl`.

This establishes the same class of main-thread filesystem wait in ordinary Chromium.
It does not establish a matching user-visible freeze or identify Chromium's faulting file:
only Helium had the fault address correlated with its `BrowserMetrics` mapping.
The metrics initialization itself is shared upstream Chromium code,
as shown in "Chromium creates mapped metrics before feature flags".
Other Chromium-derived browsers and operating systems were not tested for this failure.

### Electron scope checked at 2026-11-03T02:48:10-05:00

The specific Chrome browser startup path is not automatically inherited by Electron.
Electron `45.2.1`,
commit `f81ca3d4f09f57667238120adacb01239d5ecd89`,
uses its own delegate.
[`shell/app/electron_main_delegate.h:24-28`][electron-delegate] declares:

```cpp
// electron/shell/app/electron_main_delegate.h
class ElectronMainDelegate : public content::ContentMainDelegate {
```

The Linux entry point in
[`shell/app/electron_main_linux.cc:61-65`][electron-entry] passes that delegate to Chromium's content layer:

```cpp
// electron/shell/app/electron_main_linux.cc
electron::ElectronMainDelegate delegate;
content::ContentMainParams params{&delegate};
params.argc = argc;
params.argv = original_argv;
return content::ContentMain(std::move(params));
```

The complete `BasicStartupComplete` and `PreSandboxStartup` implementations were read.
A search of the release clone,
including hidden and ignored source paths but excluding Git internals,
found no references to `InstantiatePersistentHistograms`,
`GlobalHistogramAllocator`,
`PersistentHistogramAllocator`,
`BrowserMetrics`,
`kPersistentHistograms`,
or `ChromeMainDelegate`.
The external Chromium dependency tree was not included in that source-search scope.

The running Goofcord main process,
PID `2730112`,
had no `BrowserMetrics` or `.pma` mapping in its complete procfs maps snapshot.
The same matcher recognized the retained Helium metrics mapping as a positive control.
Goofcord did have writable disk-backed `GPUCache`,
`DawnWebGPUCache`,
and `DawnGraphiteCache` mappings.
Their presence does not establish a stall or identify a faulting file.
The installed Goofcord Electron version was not established;
the live mapping observation is separate from the current-release source check.

Electron's [performance guidance][electron-blocking]
states that blocking its main UI thread freezes the app
and recommends asynchronous I/O in the main process.
Therefore,
other storage-related freezes remain possible,
but no Electron freeze was attributed to the Helium metrics mechanism here.
Do not apply the metrics-directory workaround to an Electron app solely because it embeds Chromium.

### Firefox comparison qualified at 2026-11-03T02:58:32-05:00

The checked Glean counter path separates metric recording from the worker's storage work.
The corresponding Firefox ESR `153.6.0` release source is
`FIREFOX_153_6_0esr_RELEASE`,
Git commit `a34c4160e3f75ab9918fbe4669ff7ae56f1977c8`.
Installed `platform.ini` reports version `153.6.0`,
build `20261022211647`,
and Mercurial source stamp `d63de7b9609253a860fbb0050f678700f4cdc492`.
The source check uses the matching release tag,
not an asserted equivalence between the Git and Mercurial hashes.

The vendored Glean counter's
[`third_party/rust/glean-core/src/metrics/counter.rs:113-116`][firefox-counter]
queues the update:

```rust
// firefox/third_party/rust/glean-core/src/metrics/counter.rs
pub fn add(&self, amount: i32) {
    let metric = self.clone();
    crate::launch_with_glean(move |glean| metric.add_sync(glean, amount))
}
```

[`third_party/rust/glean-core/src/lib.rs:180-183`][firefox-dispatch]
forwards that work to the dispatcher:

```rust
// firefox/third_party/rust/glean-core/src/lib.rs
fn launch_with_glean(callback: impl FnOnce(&Glean) + Send + 'static) {
    dispatcher::launch(|| core::with_glean(callback));
}
```

[`third_party/rust/glean-core/src/dispatcher/mod.rs:281-310`][firefox-worker]
creates the worker that receives and invokes queued tasks:

```rust
// firefox/third_party/rust/glean-core/src/dispatcher/mod.rs
let worker = crate::thread::spawn("glean.dispatcher", move || {
```

This is a narrower design finding than an audit of every Firefox telemetry or I/O path.
It supports crediting the checked counter path for deferring its work,
without claiming that all Firefox diagnostics are nonblocking.

The syscall capture also records Firefox main-thread storage waits.
Each completed fresh-profile run had `34` main-thread `fsync` calls,
with a longest call of `1,352.868 ms` and `2,262.376 ms`,
respectively.
Every one preceded the local page's first ready marker.
The later idle and storage-exercise phases had no recorded main-thread flush calls;
their flushes ran on worker threads.
The startup main-thread calls provide a positive control for that same thread-specific filter.
The incomplete attempt also had `34` main-thread flushes before readiness,
but remains excluded from completed-run comparisons.

This does not measure all main-thread reads,
mapped-file faults,
lock waits,
or interactive latency.
The fast stack observer had an additional coverage error:
its name filter included `firefox` and `firefox-esr` but omitted the actual `firefox-bin` name.
Silence from that observer is not evidence of Firefox responsiveness.
The separate syscall recorder used executable identity,
did include `firefox-bin`,
and captured its main and worker threads.
Its slower process sampler also recorded Firefox main-thread storage wait channels.

The retrospective audit is retained at
`${HOME}/temp/agent/helium-freeze-source-files/firefox-audit.json`.
Phase attribution uses each syscall's monotonic start time and the recorded page markers.
The user reported better Firefox responsiveness in normal use;
the experiments do not establish an overall responsiveness ranking.

### Chromium creates mapped metrics before feature flags

The installed Chromium revision is `2f9a11097447f226133bc1a31c787291a5eeab98`.
Its [`chrome/app/chrome_main_delegate.cc:1745-1765`][early-init]
explicitly initializes mapped histograms before field trials:

```cpp
// chromium/chrome/app/chrome_main_delegate.cc
InstantiatePersistentHistograms(
    metrics_dir,
    /*persistent_histograms_enabled=*/true,
    /*storage=*/kPersistentHistogramStorageMappedFile);
```

The source comment explicitly says the `kPersistentHistogramsFeature`
and `kPersistentHistogramsStorage` values will not be used at this point.

[`components/metrics/persistent_histograms.cc:124-164`][mapped-init]
constructs an active file inside `BrowserMetrics`,
moves the spare file into place,
and attempts a mapped allocator:

```cpp
// chromium/components/metrics/persistent_histograms.cc
base::ReplaceFile(spare_file, active_file, nullptr);
```

The verified fallback is in
[`components/metrics/persistent_histograms.cc:212-222`][memory-fallback]:

```cpp
// chromium/components/metrics/persistent_histograms.cc
base::GlobalHistogramAllocator* allocator =
    base::GlobalHistogramAllocator::Get();
if (!allocator) {
  // If no allocator was created above, try to create a LocalMemory one here.
  // This avoids repeating the call many times above. In the case where
  // persistence is disabled, an early return is done above.
  base::GlobalHistogramAllocator::CreateWithLocalMemory(kAllocSize, kAllocId,
                                                      kBrowserMetricsName);
}
```

### Filesystem latency and flush counts are separate observations

The confirmed incident includes a Btrfs transaction wait on the normal Helium main thread.
The initial syscall tracer covered flush calls only;
it did not identify the main thread's blocking syscall.
The normal browser did not have a flush lasting over a second in the preserved incident interval.
Do not replace this evidence with an unproven claim that its main thread called `fsync`.

Meanwhile,
a disposable Helium profile on the same filesystem had a `fdatasync` lasting `40,900.204 ms`.
The blocked worker's kernel stack repeatedly showed:

```text
# Captured disposable Helium worker stack
wait_log_commit
btrfs_sync_log
btrfs_sync_file
do_fsync
__x64_sys_fdatasync
```

Other disposable-profile flushes completed after `37,851.815 ms` and `12,620.263 ms`.
Those waits overlapped;
their sum is not elapsed stall time.
These observations support investigating shared filesystem transaction latency,
but do not establish excessive flush frequency or identify the transaction's initiating workload.

The launcher is `${HOME}/.local/share/applications/helium.desktop`.
Its original main `Exec` started `${HOME}/AppImages/helium.appimage` directly.
The live service had no explicit `IOWeight`,
CPU quota,
or memory cap.
Helium reports `0.20.2.1`,
using Chromium `156.0.8078.73`.
The distribution Chromium reports the same Chromium version.

The persisted Helium flags include `enable-vulkan@1`,
`default-angle-vulkan@1`,
`skia-graphite@1`,
and `force-enable-webgpu-interop@1`.
The GPU command line contained `--gpu-recent-crash-count=3`.
The session journal records repeated GPU initialization warnings:

```text
# Original Helium session journal
ui/ozone/platform/wayland/gpu/wayland_surface_factory.cc:249
'--ozone-platform=wayland' is not compatible with Vulkan. Consider switching to '--ozone-platform=x11' or disabling Vulkan
```

These are leads,
not an explanation of the reported window freezes.
Graphics configuration remains unchanged while storage is measured.

## Verification

The kernel is `7.2.15-ogc1.1.fc45.x86_64`.
The NVMe scheduler is BFQ.
The first host I/O PSI snapshot had `some avg10=34.32` and `full avg10=25.91`.
That snapshot was not tied to a user-marked freeze.

A private tracefs instance records `fsync` and `fdatasync` entry and exit events
for Helium and comparison-browser threads.
The collector uses kernel timestamps,
resolves file descriptors where they remain available,
and records procfs state and host I/O pressure.
It does not attach with `ptrace`.

The diagnostic source is retained at
`${HOME}/.local/state/helium-freeze-workaround/diagnostics/fsync-trace.ts`.
The capture directory is
`${HOME}/temp/agent/helium-fsync-capture-20261103`.
The system service is `helium-fsync-trace.service`,
bounded to a day,
one CPU,
512 MiB of memory,
64 tasks,
and `IOWeight=10`.
Each log retains its current file and bounded rotations at a `16 MiB` threshold.
The kernel buffer size is `8,256 KiB` across this host's CPUs.
The recorder expires at `2026-11-04T02:24:45-05:00`.
The kernel instance is removed on normal service shutdown.
The updated process sampler also captures kernel stacks and current syscalls of blocked main threads.
File-descriptor names are best-effort observations after event delivery;
descriptors may close or be reused.
The updated collector marks whether resolution preceded the syscall return.
Do not treat delayed names as definitive call-site attribution.
Private paths occur in the local evidence;
no trace was uploaded.

The collector emits a single real disk flush as a positive control.
The initial parser rejected the kernel's rendered `sys_fsync(...)` syntax;
this was caught before trusting the empty count and corrected.
The first root service launch also failed with `status=203/EXEC`.
The verified `/usr/bin/env` workaround from
[`selinux-denies-system-service-exec-of-home-files.md`](selinux-denies-system-service-exec-of-home-files.md)
allowed it to start.

### Confirmed incident capture at 2026-11-03T01:59:00-05:00

Preserved evidence is in
`${HOME}/temp/agent/helium-fsync-capture-20261103/incident-20261103T065900Z`.
It includes syscall events,
blocked-worker stacks,
process state,
and host pressure for `06:59:00Z` to `07:00:10Z`.
The normal browser main PID was `8566`.
Its `wait_current_trans` state appeared in `34` samples,
interspersed with normal `poll` waits.
Do not interpret that sample count as a continuous measured duration.

Temporary main-thread and write-fault observers captured the metrics mapping.
Those observers and the comparison browsers have stopped.
The current browser and the requested bounded recorder remain active.

### Comparison scope

Firefox ESR is the user's comparison browser;
its installed version is `153.6.0esr`.
The matched browser profiles live in
`${HOME}/.config/helium-browser-comparison-20261103`,
on the same Btrfs filesystem as the normal Helium profile.
The first disposable probe under `${HOME}/temp/agent` used a different encrypted SATA filesystem
and is excluded from the matched comparison.

The comparison separates startup,
idle,
default-durability IndexedDB transactions,
strict-durability IndexedDB transactions,
local-storage writes,
and settling.
Fresh profiles do not reproduce the user's extensions,
tabs,
history,
or experimental flags.
The browser order was reversed for the repeated pass.

Each completed run reported `20` IndexedDB transactions and `10` local-storage writes.
Completed-run flush counts were:

- Helium:
  `300` and `291`,
  all `fdatasync`.
- Chromium:
  `298` and `297`,
  all `fdatasync`.
- Firefox ESR:
  `3,824` and `4,359`,
  all `fsync`.

These counts include fresh-profile initialization and browser background activity.
They are not steady-state browsing rates,
and `fsync` and `fdatasync` have different contracts.
They do not support Helium uniquely issuing more flushes than Chromium for this workload.
They do not establish that Firefox is less efficient in the user's normal use.

Latency varied within unchanged configurations:
the longest Helium flush was `40,900.204 ms` in one completed run and `5,712.352 ms` in the other.
Do not rank browser storage latency from those maxima.
Existing host work continued throughout;
no synthetic host load was generated.

A Firefox attempt exceeded the original `120 s` harness deadline during settling.
It is excluded from completed-run counts.
The replacement used a `300 s` deadline and completed.
The phase markers and computed results are `phases.jsonl` and `analysis.json`
inside the comparison directory.
The comparison capture's final kernel statistics reported no overruns or dropped events.

### Workaround checks

The failing catalog includes the original live mapped-metrics stalls
and a disposable launch where `--disable-features=PersistentHistograms` still created the mapping.

The working catalog includes a non-writable metrics directory in a disposable profile,
a subsequent launch through the committed helper,
and the user's manual launch through the modified desktop entry.
Each had no `.pma` mapping after initialization.
The manually launched browser PID was `3074508` and remained running in repeated checks.

The helper's TypeScript check passed:

```sh
# Run from doc/troubleshooting/helium-window-freezes
mise run lint:types
```

Root task discovery only includes `package/*/*`.
The owning-directory invocation works;
the attempted fully qualified invocation from the root did not discover this diagnostic task.
See [`mise-excluded-research-task-discovery.md`](mise-excluded-research-task-discovery.md).

## Verified workarounds

The committed [launcher helper](helium-window-freezes/launcher.ts)
prepares the profile's `BrowserMetrics` directory with mode `0500`,
then replaces itself with the Helium AppImage and the supplied arguments.
(Since 2026-11-17 it execs the Arch package's `/usr/bin/helium-browser` instead;
see "What changed on 2026-11-17".)
The failed disk-mapping initialization takes Chromium's built-in local-memory fallback.
Helium cleanup removes that directory,
so the helper prepares it on every invocation.
A one-time permission change is insufficient across launches.
(Since 2026-11-17 the helper first writes a file inside the directory,
which stops that removal;
the directory then persists and covers starts that skip the helper.)

Installed locations are `${HOME}/.local/lib/helium/launcher.ts`
and `${HOME}/.local/share/applications/helium.desktop`.
The main,
new-window,
and private-window desktop commands use the helper through the stable installed Node exposure path.
(On the CachyOS machine since 2026-11-17 they use `/usr/bin/node`,
because the exposure path does not exist there.)
`desktop-file-validate` passed.

The tradeoff is loss of on-disk persistence for diagnostic histograms.
Database flush behavior is unchanged.
Other filesystem waits remain possible,
including writes to the remaining GPU-cache mappings.
An AppImage integration update may replace the desktop entry;
verify the launch command after such an update.
(Since 2026-11-17 Helium is an Arch package,
which never writes to `${HOME}/.local/share/applications`;
the opposite risk applies,
that the local entry misses later package changes.)

The original desktop entry is retained at
`${HOME}/.local/state/helium-freeze-workaround/20261103T071500Z/helium.desktop`.
Restoring its original commands removes the helper from the launch path.
(That backup is from the old machine.
On the CachyOS machine there was no earlier local entry,
so deleting `${HOME}/.local/share/applications/helium.desktop` restores the package's entry.)

### Session restoration failure

The automated restart did not restore the user's session.
The user launched Helium themselves and accepted continuing with a new session.
Do not claim that session restoration passed.
Additional automated launches exited;
a service log includes a startup core dump whose cause was not established here.

Original preferences and session files were backed up before termination in
`${HOME}/.local/state/helium-freeze-workaround/20261103T071500Z`.
The session files total `2,065,088` bytes and have `SNSS` version `3` headers.
They remain available for possible recovery;
they have not been copied over the user's new session.

## What does not work

- A normal `poll` wait in a single browser-main-thread snapshot cannot establish UI responsiveness.
- Host I/O pressure alone cannot identify the operation blocking Helium.
- GPU initialization errors alone cannot identify the cause of a later window freeze.
- Comparing a populated Helium profile with a fresh Chromium profile cannot isolate browser implementation differences.
- `--disable-features=PersistentHistograms` does not prevent the installed startup path from creating mapped metrics.
- An early process-start mapping check is insufficient;
  initialization and continued execution must also be checked.
- An empty read-only `BrowserMetrics` directory alone does not last on Helium `0.21.3.1`:
  Helium deletes it within seconds of startup,
  so a relaunch through `chrome://restart`,
  which skips the launcher,
  maps the file again.
  A file inside the directory prevents the deletion.
- `grep --count '\.pma' "/proc/$(pgrep --oldest --exact helium)/maps"` does not reliably check the user's browser:
  at `2026-11-17T17:57` the oldest `helium` process was another session's automation browser
  with its own `--user-data-dir`,
  so the check read the wrong process and its `0` said nothing about the real profile.
- Matching the browser by the launching systemd unit's cgroup,
  or by NUL-separated `/proc/<pid>/cmdline` arguments,
  finds no Chromium browser main process;
  see "Probe errors caught before trusting a result".

## Upstream filing decision

No upstream report or generated issue draft was sent.

- Responsibility:
  the synchronous mapped-metrics write is observed;
  the initiating cause of the filesystem latency remains unknown.
- Fixability:
  the tested local-memory fallback removes the observed mapping.
- Supported use:
  ordinary desktop browsing on the installed Linux build.
- Contribution policy:
  Helium's [inspected policy][helium-policy] forbids AI-generated issue and pull-request descriptions.
- No maintainer decision about this incident has been established.
- The consumer-side workaround was implemented and exercised;
  no upstream source patch is claimed.

## Next action

The user restarted Helium with `helium://restart`.
The new default-profile browser main process (PID `320152`,
started `2026-11-17T17:57:06-05:00` with `--restart`)
has no metrics mapping,
and `BrowserMetrics` still holds its file,
so the workaround is in effect on the real profile.
Helium `0.21.3.1`'s menu has no Exit item;
typing `helium://restart` in the address bar relaunches it.
On a throwaway profile at `2026-11-17T17:54:56-05:00`,
that restart brought back every open tab (a `data:` page,
an `about:blank#` page,
and the New Tab page).
A plain quit and reopen follows the profile's "On startup" setting instead,
which the user's profile leaves at Helium's default.
The relaunch skips the launcher,
and the read-only folder still keeps the metrics in memory
(the `prepared-mid-session` arm in "Verification on Chromium 157").
This prints the metrics-mapping count of the default-profile browser main process;
`0` means the workaround is in effect:

```sh
# Skips child processes (--type=) and other profiles (--user-data-dir=), such as automation browsers
pgrep --exact helium --list-full | grep --invert-match --regexp=--type= --regexp=--user-data-dir= | cut --delimiter=' ' --fields=1 | xargs -I{} grep --count '\.pma' /proc/{}/maps
```

It was tested in zsh and fish,
and selected PID `320152`.

The next useful evidence is a recurrence in the current launcher session,
correlated with the retained syscall and blocked-main-thread capture.
(That capture is on the old machine;
no recorder runs on the CachyOS machine.)
The lost old session means ordinary pre-change and post-change browsing workloads are not identical.
Do not claim an end-to-end freeze-rate reduction from the mapping check alone.

[early-init]: https://github.com/chromium/chromium/blob/2f9a11097447f226133bc1a31c787291a5eeab98/chrome/app/chrome_main_delegate.cc#L1745-L1765
[mapped-init]: https://github.com/chromium/chromium/blob/2f9a11097447f226133bc1a31c787291a5eeab98/components/metrics/persistent_histograms.cc#L124-L164
[memory-fallback]: https://github.com/chromium/chromium/blob/2f9a11097447f226133bc1a31c787291a5eeab98/components/metrics/persistent_histograms.cc#L212-L222
[mapped-init-157]: https://github.com/chromium/chromium/blob/4b3d0dabb8250b6f152d2d85d79e7706e309d087/components/metrics/persistent_histograms.cc#L183-L189
[memory-fallback-157]: https://github.com/chromium/chromium/blob/4b3d0dabb8250b6f152d2d85d79e7706e309d087/components/metrics/persistent_histograms.cc#L212-L221
[spare-file-157]: https://github.com/chromium/chromium/blob/4b3d0dabb8250b6f152d2d85d79e7706e309d087/components/metrics/persistent_histograms.cc#L274-L285
[helium-policy]: https://github.com/imputnet/helium/blob/2f81b9cafa38a95071e20de3f9cd6b0aca6d3c65/CONTRIBUTING.md#L17-L21
[electron-delegate]: https://github.com/electron/electron/blob/f81ca3d4f09f57667238120adacb01239d5ecd89/shell/app/electron_main_delegate.h#L24-L28
[electron-entry]: https://github.com/electron/electron/blob/f81ca3d4f09f57667238120adacb01239d5ecd89/shell/app/electron_main_linux.cc#L61-L65
[electron-blocking]: https://github.com/electron/electron/blob/f81ca3d4f09f57667238120adacb01239d5ecd89/docs/tutorial/performance.md#L236-L275
[firefox-counter]: https://github.com/mozilla-firefox/firefox/blob/a34c4160e3f75ab9918fbe4669ff7ae56f1977c8/third_party/rust/glean-core/src/metrics/counter.rs#L113-L116
[firefox-dispatch]: https://github.com/mozilla-firefox/firefox/blob/a34c4160e3f75ab9918fbe4669ff7ae56f1977c8/third_party/rust/glean-core/src/lib.rs#L180-L183
[firefox-worker]: https://github.com/mozilla-firefox/firefox/blob/a34c4160e3f75ab9918fbe4669ff7ae56f1977c8/third_party/rust/glean-core/src/dispatcher/mod.rs#L281-L310
