# Firefox 162.0.2 shows a Tab crash reporter window when a container pids limit refuses thread creation

## Symptom

In the `verify.container` test container capped at 8 GiB,
2 CPUs and 512 tasks,
the Firefox screen reader test timed out after 45 seconds:
`Error: no window with title Orca%20Browser%20Page appeared: ok 1 index=0 app-id=firefox title=Tab%20crash%20reporter%20%E2%80%94%20Mozilla%20Firefox focused=true`.

The session log held the Firefox and GLib failure:

```text
# container session log, Firefox test run of 2026-12-22
[Child 1671, Main Thread] ###!!! ASSERTION: creating thread 'gmain': Error creating thread: Resource temporarily unavailable: 'glib assertion', file toolkit/xre/nsSigHandlers.cpp:234
[Parent 1321, IPC I/O Parent] WARNING: process 1671 exited on signal 11: file ipc/chromium/src/chrome/common/process_watcher_posix_sigchld.cc:161
```

The GTK 4 screen reader test failed in the same concurrent run with
`expected speech did not arrive; transcript: ; last answer: ok 0`.

## Root cause

The test targets set `containerLimitArguments(containerBound)`.
In `package/nested-wayland-session/cli/BUILD:416`,
`_verify.container_step_2` had:
`const containerBound = { memory: '8g', cpus: 2, pidsLimit: 512 }`.
`--pids-limit=512` writes 512 to the container cgroup's `pids.max`.
That counter counts processes and threads,
so two concurrent real-Orca test processes together can exhaust it.

While running the real-Orca tests with nextest's default concurrency,
a sampler reading `/sys/fs/cgroup/pids.current` measured a peak of 572 tasks.
At 512,
Firefox's `gmain` thread creation returned `Resource temporarily unavailable` (`EAGAIN`),
its content process exited on signal 11,
and Firefox mapped its `Tab crash reporter` window instead of the page window.
Raising memory from 2 GiB to 8 GiB did not change the pids limit,
so the test still failed at 8 GiB.

## Verification

Measured on 2026-12-22 in `localhost/monochromatic/nested-wayland-session`:

- Firefox 162.0.2-1.1
- Orca 51.2
- bubblewrap 0.13.1
- podman 6.2.1
- kernel 7.3.9-2-cachyos

Failing catalog:
the `verify.container` test step options with `--memory=8g --cpus=2 --pids-limit=512`,
running `cargo nextest run --run-ignored all -E 'binary(/orca/)'`,
ran 6 of 9 tests,
failed the GTK 4 and Firefox tests,
and cancelled the other 3.
Firefox failed after 45.988 s with the crash reporter window above.

Working catalog:
the same command and container options with `--pids-limit=2048`,
while sampling `/sys/fs/cgroup/pids.current` every 20 ms,
recorded `PIDS_PEAK 572` and passed all 9 tests in 28.956 s.
The fixed test targets use `pidsLimit: 1024`,
above the measured 572-task peak with room for version differences.
`pants --no-pantsd export-codegen //package/nested-wayland-session/cli:verify.container`
ran all 429 tests in 34.495 s with the 1024-task cap,
including `orca_firefox_browser a_real_orca_speaks_a_firefox_page` in 6.994 s.

`package/nested-wayland-session/cli/tests/orca_browser_support/mod.rs`
now sends both session stdout and stderr to the session log,
reports a session that exits while waiting for its window,
and appends the last 120 session-log lines to the failure message.

## Verified workarounds

Raise `pidsLimit` from 512 to 1024 on the container test targets in
`package/nested-wayland-session/cli/BUILD` (`test.container`,
`test.all` and `_verify.container_step_2`).
Tradeoff:
the container may hold up to 1024 tasks instead of 512,
still a bounded HXR limit,
while its CPU and memory limits are unchanged.

Capture the session's stdout and stderr into its log,
and include the log tail in the browser wait error.
Tradeoff:
a failed browser test prints up to 120 extra lines,
and the log file is still removed with the test directory when the test ends.

## What does not work

- Raising the memory cap alone from 2 GiB to 8 GiB:
  the run at 8 GiB still failed with `pidsLimit: 512`.
- Serializing Orca tests with `.config/nextest.toml`:
  it passed,
  but was removed because the project keeps nextest's default concurrency (AGENTS.md RNQ);
  serialization hides the contention instead of fixing it.
- Treating the `atk-bridge` socket warning or the missing pixbuf icon warning in the same log as the cause:
  the process assertion and signal 11 followed the thread-creation failure,
  and the same command passed when only the pids limit was raised.

## Upstream filing decision

Nothing to file upstream.
The refusal comes from the repository's container pids limit,
not from Firefox or Podman:
a cgroup `pids.max` refusal and `pthread_create` returning `EAGAIN` are expected,
and Firefox mapping its crash reporter after a content-process crash is its normal failure mode.
Constraint 1 of the six-constraint upstream check fails,
so no issue or comment draft is kept.
