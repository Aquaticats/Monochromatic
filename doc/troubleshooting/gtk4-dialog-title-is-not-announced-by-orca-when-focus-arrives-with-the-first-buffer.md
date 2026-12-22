# Orca 51.2 misses a GTK 4 dialog title when keyboard focus arrives at the first buffer commit

## Symptom

In a nested session,
`zenity --question --title "Question dialogue"` opens,
Orca announces `Yes button`,
`Y`,
and `Alt+Y` from the `a11y` tree,
but the Orca debug log has no `SPEECH OUTPUT: 'Question dialogue ...'` line
and the control-socket speech records omit the dialog title.

The same session started Orca after the window appeared sometimes announced the title,
so the missing title is a race,
not a missing listener.

## Root cause

Orca resolves an incoming AT-SPI event's source while deciding its priority in the
event queue:

- `/usr/lib/python3.14/site-packages/orca/event_manager.py:201-211` gives a
  `window` event and `object:state-changed:active` with a frame or dialog source
  `EventPriority.HIGHEST`;
- `event.source` is queried through `AXObject.get_role`
  (`/usr/lib/python3.14/site-packages/orca/ax_object.py:723-736`),
  which marks a path dead and caches that mark when the application answers
  `Object does not exist at path ...`
  (`/usr/lib/python3.14/site-packages/orca/ax_object.py:340-362`);
- a dead source makes the active event fall to `EventPriority.NORMAL`
  (`/usr/lib/python3.14/site-packages/orca/event_manager.py:241-244`),
  so the focused-event handler (`EventPriority.HIGH`) runs first;
- the focused event makes the focus manager infer the dialog as the active window,
  and when the active event is dequeued,
  `/usr/lib/python3.14/site-packages/orca/scripts/default.py:361-394`
  sees `source_is_active_window` already true and returns without
  `set_active_window(..., notify_script=True)`,
  which is what speaks the window title.

The measured run showed exactly that sequence:
`Object does not exist at path “/org/gnome/Zenity/a11y/...”` at
`04:55:31.389100`,
`object:state-changed:focused` at `31.418294`,
`object:state-changed:active for [DEAD ...]` at `31.422210` with
`priority level: NORMAL`,
and the active event dequeued later as `[DEAD]` without a title speech line.
In a run with a slower gap of about 180 ms between the `showing` event and the active event,
the active event resolved to `[dialog: 'Question dialogue']`,
got `priority level: HIGHEST`,
and Orca spoke `Question dialogue dialogue`.

The session supplied keyboard focus at the client's first buffer commit.
GTK then mapped the window and emitted its active and focused events before its
dialog accessible object answered the first query from Orca.
Waiting a fixed `INITIAL_FOCUS_DELAY` (100 ms) after the mapped window commit before
sending `wl_keyboard.enter` narrowed the race but did not remove it.
The readiness fix waits until the new window's named toplevel appears on the private
accessibility bus,
with a one-second fallback bound for an app that never registers;
see the Verified workarounds section.
It removes the dead-source race,
but a separate Orca focused-before-active queue race can still skip the title,
documented in
[`orca-51-2-dequeues-focused-before-active-skips-window-title.md`](orca-51-2-dequeues-focused-before-active-skips-window-title.md).

## Verification

Versions measured on 2026-12-22:
Orca 51.2 (rev `41ae4a543`),
`zenity` 4.2.2,
GTK 4.24.2,
`at-spi2-core` 2.62.2.

The integration test starts the real session binary with
`--headless --gpu software --screen-reader orca -- zenity --question --title "Question dialogue" --text "Hello?"`
and reads Orca's speech over the control socket:

```sh
pants --no-pantsd export-codegen //package/nested-wayland-session/cli:test
```

Working catalog:
four consecutive runs with the 100 ms focus delay in `focus.rs`
(`pants` test run plus three direct runs of the test binary)
all passed and contained both `Question%20dialogue` and `Yes%20button` in the
speech records,
and the Orca debug log contained `SPEECH OUTPUT` for the title.

A full package test run on 2026-12-22T06:33:46-0500,
with the 100 ms focus delay and the other real-Orca tests running in parallel,
still produced the missing-title transcript:
`Screen reader on.`,
`Yes button`,
`Y`,
and `Alt+Y`.
The Orca debug log showed the active event for the live dialog queued at `06:33:46.756`,
the focused event processed at `06:33:46.773`,
and the active event dequeued at `06:33:46.813`,
after the focus manager had already inferred the dialog as active.
An immediate rerun of the same test target passed all 426 tests,
so the delay narrows the race but does not remove it when the two events arrive together.

Failing catalog:
with immediate focus at the first buffer commit,
the speech transcript held `Screen reader on.`,
`Yes button`,
`Y`,
and `Alt+Y` but no title,
and the debug log's active event source was `[DEAD]` with priority `NORMAL`.

On 2026-12-22T06:56:42-0500 a full package test run with the accessibility readiness wait
passed all 430 tests,
including the real-Orca GTK 4 dialog test,
Slint and Qt tests and the new delayed-object fixture tests.
The new unit tests in
`package/nested-wayland-session/cli/src/toplevel_accessibility_readiness_tests.rs`
start the real private accessibility bus and a fake application whose dialog accessible
object appears only after 150 ms,
longer than the former fixed 100 ms delay:
`a_delayed_accessible_toplevel_holds_first_focus_past_the_fixed_delay` asserts
`first_focus_is_due` is false at the former delay while the object is hidden and true
once it appears;
`a_registered_app_without_a_named_toplevel_becomes_due_at_the_readiness_bound` and
`an_unregistered_application_becomes_due_at_the_readiness_bound` assert the one-second
bound still releases focus when no matching accessible toplevel appears.
No repeated full test runs or synthetic host load were used.

On 2026-12-22 a `verify.container` run after merging the browser tests and the readiness
fix failed the GTK 4 dialog test again with the missing-title transcript.
Twelve paired GTK 4 probes in the same 2 CPU container missed the title in three sessions,
with the dialog's live active event queued after Orca had already dequeued the focused
event;
see
[`orca-51-2-dequeues-focused-before-active-skips-window-title.md`](orca-51-2-dequeues-focused-before-active-skips-window-title.md)
for the kept logs,
accessibility tree and test fixture change.

## Verified workarounds

In screen reader sessions only,
the compositor schedules the first keyboard focus of a mapped toplevel after its first
buffer commit,
once per window (`package/nested-wayland-session/cli/src/focus.rs`,
`schedule_mapped_focus` and `on_initial_focus_timer`),
then gives focus once a background probe
(`package/nested-wayland-session/cli/src/toplevel_accessibility_readiness.rs`)
reports a named frame or dialog or window or alert or file chooser toplevel on the private
accessibility bus whose accessible name matches the Wayland title
(or any named toplevel when the title is empty),
or at the one-second `WINDOW_READINESS_BOUND` fallback.
The probe runs on its own thread with bounded D-Bus steps and the compositor timer only
reads its ready flag,
so the event loop is never blocked.
The configure is still sent before focus,
and the keyboard focus still precedes focus handoff to other windows.
Tradeoff:
a newly mapped window waits until its accessible toplevel appears or up to one second
for keyboard focus,
so a client that waits for `wl_keyboard.enter` before drawing its first buffer
waits that long;
the clients tested here draw their first buffer before waiting for focus.
The former fixed 100 ms delay (`INITIAL_FOCUS_DELAY`) is removed because it still lost
the title under concurrent load.
The GTK 4 dialog test now hosts
`package/nested-wayland-session/cli/tests/fixtures/gtk4_question_dialog.py`,
which focuses Yes from `notify::is-active` so GTK emits the active event before the
focused event;
this addresses the separate focused-before-active queue race without weakening the
test's title and focused-button assertions.

## What does not work

- Sending keyboard focus immediately after the initial configure on the first commit
  (the previous behavior) reproduced the dead active-event source and the missing title.
- Waiting a fixed 100 ms `INITIAL_FOCUS_DELAY` after the first buffer commit failed once
  in the concurrent package test run recorded in Verification and is superseded by the
  accessibility readiness wait.
- Polling `a11y` while the toolkit is still mapping its first window can hold the
  compositor thread for the tree read budget while GTK waits for Wayland events,
  which also stalls Orca event processing;
  the integration test waits for speech first and reads `a11y` afterwards.
- Waiting only for the named accessible toplevel before keyboard focus does not prevent
  Orca from dequeuing GTK's focused-button event before the active-dialog event;
  see
  [`orca-51-2-dequeues-focused-before-active-skips-window-title.md`](orca-51-2-dequeues-focused-before-active-skips-window-title.md).

## Upstream filing decision

Nothing to file.
The behavior is a race between GTK 4's accessibility object exposure and Orca's
dead-object cache;
no upstream issue or patch was opened,
and the workaround is kept at this repository's focus boundary.
