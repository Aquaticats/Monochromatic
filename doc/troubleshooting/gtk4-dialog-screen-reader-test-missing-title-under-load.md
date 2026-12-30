# GTK 4 screen reader test missed the dialog title under container load

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-30,
and its report cites no owner acceptance.
What is done:
the red run's transcript,
the package versions both nights installed,
the 404 package question,
and the reproduction attempts on a rented x86-64-v4 container are recorded.
What is open:
the red was not reproduced,
no cause is proven,
and no code or test change was made.

## Symptom

In run 52520269677,
job `container tests (6/6)`,
task `//package/nested-wayland-session/cli:verify.container` failed the test
`orca_screen_reader::a_real_orca_speaks_a_gtk4_dialog_and_no_helper_outlives_the_session`
after 30.513 s,
with the other 447 tests passed.

The kept job log for run 52520269677,
job `162531365250` (`container tests (6/6)`),
has this failure block:

```text
Error: expected speech did not arrive; transcript: Screen%20reader%20on.
Yes%20button
; last answer: ok 0
```

The title `Question%20dialogue` is absent while `Screen%20reader%20on.` and `Yes%20button` arrived.
The same test passed in the same run's `test.all` and `test.container` tasks
(11.126 s and 11.113 s),
and in the previous night's run 52300014268,
job `161827444906` (`container tests (6/6)`),
(10.350 s).

## What the two nights' containers installed

Both pacman transactions installed the same versions:

- `orca` `51.2-1` (red `installing orca...` and green `installing orca...`),
- `gtk4` `1:4.24.2-1.1`
  (red `gtk4-1:4.24.2-1.1` and green `gtk4-1:4.24.2-1.1-x86_64_v4 downloading...`),
- `at-spi2-core` `2.62.2-1.1` (red and green `at-spi2-core 2.62.2-1.1` rows),
- `speech-dispatcher` `0.12.1-3.1`
  (red `speech-dispatcher-0.12.1-3.1`
  and green `speech-dispatcher-0.12.1-3.1-x86_64_v4 downloading...`).

The installed package versions therefore do not explain the difference.
Two other differences were found and remain untested:

- the red run's container image came from `docker.io/cachyos/cachyos-v3:latest`
  and the green run's from `cachyos-v4:latest`;
  the red log prints `cachyos-v3:latest: the loader reports x86-64-v3`
  and the green log prints `cachyos-v4:latest: the loader reports x86-64-v4`;
- between the two commits the package's `Containerfile` gained
  `ENV CARGO_BUILD_BUILD_DIR=/cargo/build` (commit `33142e71df4`),
  and the pinned Rust toolchain moved from `nightly-2026-12-28` to `nightly-2026-12-29`.

The brief's statement that nothing in the package changed is therefore not exact,
though the change is one environment line in the build recipe.

## The 404 packages were installed

The red and green logs both report 404 from `cdn77.cachyos.org`
for `libpulse` and `libasyncns` while stderr is printed after the same image build.
Both were installed in that transaction:

- `installing libasyncns...` in the red log,
- `installing libpulse...` in the red log.

The same two 404 lines also appear in the green run.
Their absence in the final image is ruled out.

## Reproduction attempts on a rented machine

All probes ran on rented Beam x86-64-v4 machines,
in `localhost/monochromatic/nested-wayland-session` containers capped at 8 GiB,
2 CPUs and 1024 tasks,
with the job's same package versions.

- Twelve paired GTK 4 dialog sessions at 2 CPUs passed.
- One full 448-test suite at 2 CPUs passed in 68.281 s.
- Four rounds of the 9 Orca tests across 7 binaries at 2 CPUs passed.
- A 1-CPU experiment was abandoned because the rented command timed out during compilation,
  before the suite started.
- Two later probes that patched the fixture inside the rented machine
  failed with `err compositor dropped the request` and
  `Orca did not register its accessibility event listeners on the accessibility bus within 20s`,
  which is not the red run's transcript;
  they are not a control red and no cause is taken from them.

No run on the x86-64-v3 image shape was completed.
No run reproduced the missing-title transcript outside the nightly log.

## Source facts that candidates must fit

The GTK 4.24.2 source reads two relevant orders:

- `_gtk_window_set_is_active` calls `synthesize_focus_change_events` and
  `gtk_widget_set_has_focus` on an existing `priv->focus_widget` before
  `gtk_accessible_update_platform_state(ACTIVE)` and before
  `g_object_notify_by_pspec(..., PROP_IS_ACTIVE)`,
  which is what the fixture's `notify::is-active` handler listens to
  (`gtk/gtkwindow.c:6151-6185` at tag `4.24.2`);
- every `emit_state_changed` returns early when
  `gtk_at_spi_root_has_event_listeners` is false,
  and that becomes true only after the application's own
  `GetRegisteredEvents` reply fills the listener table
  (`gtk/a11y/gtkatspicontext.c:910` and
  `gtk/a11y/gtkatspiroot.c:693-715, 1137-1146` at tag `4.24.2`).

The fixture focuses Yes in `notify::is-active`
(`focus_yes_when_active` and its connection in
`package/nested-wayland-session/cli/tests/fixtures/gtk4_question_dialog.py`).
Whether another focus widget can exist before activation,
or whether GTK's listener list can still be empty while the dialog activates,
was not measured successfully.

The readiness fallback is one second
(`WINDOW_READINESS_BOUND` in
`package/nested-wayland-session/cli/src/first_focus_when_accessible.rs`),
and late recovery re-sends keyboard focus through `refocus_surface`
without toggling the toplevel's activated configure.
The old troubleshooting record for the focused-before-active race is
[`orca-51-2-dequeues-focused-before-active-skips-window-title.md`](
orca-51-2-dequeues-focused-before-active-skips-window-title.md).

## Next step

Force the x86-64-v3 image with
`--build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v3:latest`,
compile the test once,
and run the Orca test group there with failure evidence that prints Orca's
queued active and focused events,
GTK's `window.get_focus()` inside `focus_yes_on_active`,
and the session and Orca log timestamps.
Until a run produces the red transcript,
no source or test change is justified.
