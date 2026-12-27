# monochromatic-nested-wayland-session-starting-a-program-in-a-test

Starts a built program inside the repository's nested Wayland compositor
(`package/nested-wayland-session/cli`) for a test,
as a desktop would start it,
and waits for what it does.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

This crate is test support.
The window tests of `package-paused/terminal/app` and `package-paused/file-manager/app` take it as a dev-dependency.

## What a started program gets

The compositor runs with `--headless --gpu software`,
so it needs no display and no graphics card,
and no window appears on any desktop.
The program gets:

- a `HOME` of its own,
  and an `XDG_RUNTIME_DIR` of its own for the compositor's sockets;
- a session bus that only this compositor serves,
  with a settings portal answering "light" (`--color-scheme light`);
- `PATH`,
  `LANG=C.UTF-8`,
  `NO_COLOR=1` and what the test adds,
  and no other variable:
  no `DISPLAY`,
  no `WAYLAND_DISPLAY` of the desktop
  and no `DBUS_SESSION_BUS_ADDRESS` of the desktop.

Its standard output and standard error go into one log,
apart from the compositor's.
Every step has a limit,
and the program and the compositor are ended when the session is dropped.

A program that picks its own graphics card is not held to software rendering by the compositor.
GTK's Vulkan renderer is one;
the file manager's tests set `GDK_DISABLE=vulkan`.

## What it holds

- [`src/program_in_a_headless_compositor.rs`](src/program_in_a_headless_compositor.rs):
  `start`,
  and the `Session` a test asks,
  waits on and ends.
- [`src/folders_a_test_gets.rs`](src/folders_a_test_gets.rs):
  `TestFolder`,
  the folders of one test.
- [`src/lines_reporting_a_failure.rs`](src/lines_reporting_a_failure.rs):
  the lines of a log that report an error or a crash.
- [`src/how_soon_the_first_window_shows.rs`](src/how_soon_the_first_window_shows.rs):
  `CompositorForTimedStarts` and `TimedProgram`,
  the compositor and program a timed test starts.
- [`src/smallest_windows.rs`](src/smallest_windows.rs):
  the smallest window of each toolkit,
  to time the programs against.
- [`src/comparing_first_windows.rs`](src/comparing_first_windows.rs):
  the window tests' assertion,
  which takes its turns and verdict from `package/speed-comparison-in-turns/core-rust`.

## What a failed test keeps

A test that fails while a session is open leaves,
under `target/window-test-evidence/from-the-tests/<the test's folder>` at the top of the checkout:
`program.log`,
`compositor.log`,
and `window.png` when the compositor still ran to make a picture.
CI uploads what a red window test left
(`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-window.ts`).

## Testing

```sh
# What needs no compositor: a compositor that is not built, the failure lines, the test folders.
pants --no-pantsd export-codegen //package/nested-wayland-session/starting-a-program-in-a-test-rust:test
# What a test is told when a program ends without a window, never shows one, ends with a failure or never ends,
# that a dropped session ends its program, and that a failed test keeps its logs and a picture. Builds the compositor first.
pants --no-pantsd export-codegen //package/nested-wayland-session/starting-a-program-in-a-test-rust:test.wayland
```

A program that does what it should is covered by the window tests of the terminal and of the file manager.

## Timing a first window

`CompositorForTimedStarts` hosts only a sleeping script
and starts programs into it one at a time,
as further clients of the same compositor,
so the compositor's own start is in none of the times.
A time runs from a program's start until the compositor lists its window,
which it does once the program has drawn into it.
`expect_first_window_within_times_of` times the program under test and the smallest window
of its toolkit (`smallest_gtk_window`,
`smallest_qt_window`,
`smallest_slint_window`) in turns through `package/speed-comparison-in-turns/core-rust`:
one uncounted warm-up round,
five counted rounds before the first verdict,
fifteen at most,
and a turn near the fastest of each arm as its figure.
The shared crate runs the control twice and says the run says nothing when its two arms differ by more than 1.25.
It prints every turn's time,
so a passing run leaves its numbers in the log.

`CompositorForTimedStarts` also times a turn in processor time:
`time_to_first_window_in_processor_time` until the compositor lists its window,
and `time_to_ready_in_processor_time` until a caller's own readiness check accepts the program.
Both sum the first field of every thread's `/proc/<pid>/task/*/schedstat` while the program still runs,
and `program_log` answers the file the timed programs append their output to for such a check.

A control of the same toolkit is compared with,
because a window of no toolkit,
`wev`,
opened in 4 ms on GitHub's runner (run 51753276083),
where one millisecond of its time is a quarter of it.

## What the host needs

The `test.wayland` task needs what the compositor's build needs (`pkg-config` finding `wayland-server`,
`xkbcommon` and `libdrm`),
and at run time Mesa's EGL with its software renderer and `dbus-daemon`.
The sockets go under `XDG_RUNTIME_DIR`,
and under `~/temp/agent` where that is not set.
The second works only for a short home path,
because D-Bus limits the length of a socket path;
a start that fails for it names `XDG_RUNTIME_DIR`.

## Why it is not the throwaway-folder library

`package/disposable-test-folders/core-rust` makes test folders too.
This crate does not use it.
Each dependency outside the terminal's package needs one more mount in each of the terminal's container tasks,
and that library's watchdog and child-process helpers are more than these tests use.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
