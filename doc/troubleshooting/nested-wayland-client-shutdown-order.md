# Nested Wayland quit must close the client before the compositor

Note 2026-12-16T23:25:58-05:00:
`package/cli/nested-wayland-session/src/control.rs` is now `package/nested-wayland-session/cli/src/control.rs`,
moved 2026-10-29 in `592d78b143`.

## Symptom

After a successful screenshot,
the `quit` control command returns `ok` and the nested compositor exits with status zero,
but stderr contains client shutdown failures:

```txt
Io error: Broken pipe (os error 32)
ERROR winit::platform_impl::linux::wayland::event_loop:
Error dispatching event loop: other error during loop operation
Error: Error running winit event loop: Exit Failure: 1
```

The emitting toolkit is winit in the hosted client.
The top-level nested-session process can still report success because it stopped independently of the client.

## Root cause

At commit `8fd089b6a9^`,
`package/cli/nested-wayland-session/src/control.rs:395-400` handled `Command::Quit` by immediately calling
`state.loop_signal.stop()`.
That ended the compositor event loop and destroyed the hosted client's Wayland connection while the client was running.
Winit correctly reported the unexpected broken transport as an event-loop failure.
The package now lives at `package/nested-wayland-session/cli/`;
it moved on 2026-10-29 in `592d78b143`.

Stopping a compositor first is not a graceful way to stop its client.
A zero fixture status does not make the client-side error harmless,
and filtering the log would hide the lifecycle defect.

## Verification

Version under test:
`monochromatic-nested-wayland-session` 0.6.3 in this tree.
The fix landed in commit `8fd089b6a9`,
when the crate declared 0.1.1.

Harness:

```sh
# doc/troubleshooting/nested-wayland-client-shutdown-order.md
monochromatic-nested-wayland-session --socket /path/control.sock -- my-app
printf 'screenshot /path/before.png\n' | nc -U /path/control.sock
printf 'quit\n' | nc -U /path/control.sock
```

Capture the complete compositor and child stderr.

What has to hold:

- A real hosted GUI client given `quit` through the control socket exits without `Broken pipe`,
  `Error dispatching event loop`,
  or winit `Exit Failure` messages.
- `mise run //package/nested-wayland-session/cli:test` runs the focused deadline tests
  (`shutdown_deadline_expires_only_at_or_after_deadline`),
  covering absent,
  future,
  and reached deadlines.

What failed:

- Before the fix,
  `quit` stopped the compositor first,
  and the client's stderr showed `Io error: Broken pipe (os error 32)`,
  `Error dispatching event loop: other error during loop operation`,
  and `Error: Error running winit event loop: Exit Failure: 1`.

## Verified workarounds

The quit handler is a delegate:
`package/nested-wayland-session/cli/src/control.rs:581-585` calls
`child::request_hosted_client_shutdown(state)` at line 583.
The behavior lives in `package/nested-wayland-session/cli/src/child.rs:204-220`:

1.  `quit` sends each xdg-toplevel close event with `ToplevelSurface::send_close()`
    (line 217,
    over the toplevels collected at lines 205-210).
2.  A monotonic shutdown deadline is recorded (line 211,
    `Instant::now() + SHUTDOWN_GRACE`;
    `SHUTDOWN_GRACE` is 2 seconds at line 98).
3.  The existing child-exit poll at `poll_child` in lines 295-343 observes normal client exit
    and stops the compositor (line 334).
4.  If the client ignores close past the deadline,
    the poll force-stops it with `child.kill()` before compositor teardown
    (lines 337-341).
    When no toplevel is hosted,
    line 213 logs a warning and schedules forced shutdown.

This ordering lets winit receive its normal close event while the Wayland transport remains valid,
and a bounded fallback prevents an unresponsive client from hanging the fixture.
Tradeoff:
a client that ignores the close event is killed after the grace period instead of exiting on its own.

## What does not work

- Stopping the compositor first (`state.loop_signal.stop()` before the client closes)
  destroys the client's Wayland connection and makes winit report an event-loop failure.
- Filtering `Broken pipe` or winit lines from stderr hides the lifecycle defect;
  it does not fix the shutdown order.
- Waiting without a deadline for an unresponsive client hangs the fixture;
  the 2-second grace period and forced kill bound the wait.

## Upstream filing decision

`.out-of-scope/` was checked;
no matching exemption applies.
The compositor is this repository's own package,
so "upstream" is this repo and constraint 1 resolves internally.

1.  Is it really upstream's fault?
    No;
    the compositor is this repository's own package.
2.  Can upstream fix it?
    Not applicable;
    the fix is in this repository's own code.
3.  Are they supporting this use case?
    Not applicable;
    the nested compositor exists to host GUI clients for these tests.
4.  Would the repo welcome a contribution?
    Not applicable;
    the change stays in this repository.
5.  Will they likely fix it?
    Not applicable;
    there is no external maintainer.
6.  Have we prototyped a minimal fix?
    Not applicable;
    the fix is this repository's own change described under `Verified workarounds`.

No external issue or comment is filed,
so no upstream duplicate search applies.
