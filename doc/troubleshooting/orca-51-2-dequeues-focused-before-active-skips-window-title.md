# Orca 51.2 dequeues a focused event before the active event and skips a GTK 4 dialog title

## Symptom

A `--screen-reader orca` session hosting
`zenity --question --title "Question dialogue" --text "Hello?"`
sometimes records this speech transcript:

```text
Screen reader on.
Yes button
Y
Alt+Y
```

The dialog title `Question dialogue` is absent,
and the kept Orca debug log has no `SPEECH OUTPUT: 'Question dialogue dialog'` line.
The transcript differs from the dead-source failure in
[`gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md`](gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md):
the dialog's active event resolves to a live `[dialog: 'Question dialogue']`
object and receives `HIGHEST` priority,
so the accessible object existed before Orca received the event.

The failure appeared in the full `verify.container` run on 2026-12-22
after the named-toplevel readiness wait had been merged.
It reproduced in three of twelve paired GTK 4 probe sessions in a 2 CPU,
8 GiB container,
while a single running session passed.
The kept failing-run artifacts are in
[`orca-51-2-focused-before-active-evidence-2026-12-22/`](orca-51-2-focused-before-active-evidence-2026-12-22/):
`session-log.txt`,
`orca-debug-log.txt`,
and `speech-and-accessibility-tree.txt`.
The accessibility tree has `role=dialog name=Question%20dialogue`
and `role=push%20button name=Yes states=focusable,focused,sensitive,showing,visible`.

## Root cause

The cause is in Orca 51.2's event queue and focus bookkeeping.
GTK 4 emits the focused button event before the dialog's active state event
when the dialog opens with a focused child.
Orca gives the active event `HIGHEST` priority and the focused event `HIGH`,
but the priority queue only orders events that are already queued.
If Orca's idle dequeue callback runs before the active event arrives,
the focused event is processed first.

The failing run's Orca debug log shows that sequence:

```text
# doc/troubleshooting/orca-51-2-focused-before-active-evidence-2026-12-22/orca-debug-log.txt
14:11:12.128292 - EVENT MANAGER: object:state-changed:focused for [button: 'Yes' ...] in zenity (GTK 4.24.2) (1, 0, 0)
14:11:12.136068 - EVENT MANAGER: Queued object:state-changed:focused ... priority: HIGH, counter: 2
14:11:12.136792 - EVENT MANAGER: Dequeued object:state-changed:focused ... priority: HIGH, counter: 2
14:11:12.137745 - EVENT MANAGER: object:state-changed:active for [dialog: 'Question dialogue' ...] in zenity (GTK 4.24.2) (1, 0, 0)
14:11:12.139567 - EVENT MANAGER: Queued object:state-changed:active ... priority: HIGHEST, counter: 3
14:11:12.167640 - FOCUS MANAGER: Changing locus of focus from None to [button: 'Yes' ...]. Notify: True
14:11:12.232185 - EVENT MANAGER: Dequeued object:state-changed:active ... priority: HIGHEST, counter: 3
14:11:12.236687 - FOCUS MANAGER: Active window is [dialog: 'Question dialogue' ...]
```

The active event was queued 1.8 ms after the focused event was already dequeued.
The next paragraphs trace the source code at Orca 51.2 rev `41ae4a543`.

Orca's priority assignment gives a window active state `HIGHEST`
and a focused state `HIGH`
(`/usr/lib/python3.14/site-packages/orca/event_manager.py:201-220`):

```python
    def _get_priority(self, event: Atspi.Event) -> EventPriority:
        event_type = event.type
        if event_type.startswith("window") or (
            event_type == "object:state-changed:active"
            and (AXUtilities.is_frame(event.source) or AXUtilities.is_dialog_or_alert(event.source))
        ):
            priority = EventPriority.HIGHEST
        # ...
        elif event_type.startswith(
            ("object:state-changed:focused", "object:active-descendant-changed"),
        ):
            priority = EventPriority.HIGH
```

The queue schedules one idle dequeue callback after the first queued event
(`/usr/lib/python3.14/site-packages/orca/event_manager.py:763-770`):

```python
            self._event_queue.put((priority, counter, e))
            if e.type.startswith(EventManager._SKIPPABLE_SAME_TYPE_PREFIXES):
                self._latest_event[(e.type, hash(e.source))] = counter
            if not self._gidle_id:
                self._gidle_id = GLib.idle_add(self._dequeue_object_event)
```

The dequeue callback removes the focused event before the active event is queued
(`/usr/lib/python3.14/site-packages/orca/event_manager.py:785-790`):

```python
    def _dequeue_object_event(self) -> bool:
        """Handles all object events destined to scripts."""

        rerun = True
        try:
            priority, counter, event = self._event_queue.get_nowait()
```

Processing the focused event reaches
Orca's `_on_focused_changed`
(`/usr/lib/python3.14/site-packages/orca/scripts/default.py:729-755`),
which calls `set_locus_of_focus`
(`/usr/lib/python3.14/site-packages/orca/scripts/default.py:754`).
The focus change sets the dialog as active without telling the script to announce it
(`/usr/lib/python3.14/site-packages/orca/scripts/default.py:256-257`):

```python
        active_window = self.utilities.top_level_object(new_focus)
        focus_manager.get_manager().set_active_window(active_window)
```

`set_active_window` defaults `notify_script` to false
(`/usr/lib/python3.14/site-packages/orca/focus_manager.py:390-396`):

```python
    def set_active_window(
        self,
        frame: Atspi.Accessible | None,
        app: Atspi.Accessible | None = None,
        set_window_as_focus: bool = False,
        notify_script: bool = False,
    ) -> None:
```

When the active event is later queued and dequeued,
`_on_active_changed` only updates the active window when it is not already active
(`/usr/lib/python3.14/site-packages/orca/scripts/default.py:369-388`),
so it does not speak the title:

```python
            source_is_active_window = window == focus_manager.get_manager().get_active_window()
            # ...
            if not source_is_active_window and event.detail1:
                focus_manager.get_manager().set_active_window(
                    window,
                    set_window_as_focus=True,
                    notify_script=True,
                )
```

This is the same focused-before-active queue race documented for a Qt Quick startup button in
[`qt-quick-startup-focus-skips-orca-window-title.md`](qt-quick-startup-focus-skips-orca-window-title.md).
In the GTK 4 failure,
unlike the earlier dead-source failure,
the focused and active event sources are live,
the active event gets `HIGHEST`,
and no `Object does not exist at path` line precedes them.

The compositor's named-toplevel readiness wait fixes the dead-source race only.
It waits until the dialog's named accessible object exists before sending keyboard focus,
so the active event resolves live,
but GTK still emits the focused button event before the active dialog state event.
The outcome then depends on whether Orca's idle callback dequeues the focused event
before the active event arrives.

## Verification

Measured on 2026-12-22 with:

- Orca 51.2 (rev `41ae4a543`),
- `zenity` 4.2.2-1.1,
- GTK 4.24.2,
- `at-spi2-core` 2.62.2,
- `monochromatic-nested-wayland-session` 0.7.1.

The reproducer starts a headless session with the failing client command:

```sh
# package/nested-wayland-session/cli/README.md
monochromatic-nested-wayland-session --headless --gpu software --screen-reader orca \
  --socket /run/user/0/probe-control.sock \
  -- zenity --question --title "Question dialogue" --text "Hello?"
```

It reads `speech --since 0 --quiet-ms 300 --timeout-ms 4000` until the transcript contains
`Question%20dialogue%20dialog` and `Yes%20button`,
then reads `a11y` and keeps the session log,
Orca debug log,
and control answers.

Failing catalog:
three of twelve paired sessions in the 2 CPU,
8 GiB container missed `Question%20dialogue%20dialog`.
The kept run in
[`orca-51-2-focused-before-active-evidence-2026-12-22/`](orca-51-2-focused-before-active-evidence-2026-12-22/)
is one of them.
A full `verify.container` run of 433 tests on 2026-12-22,
log `/home/user/temp/agent/orca-verify.container.log`,
failed the GTK 4 dialog test with the same missing-title transcript.

Working catalog:
with the test fixture
`package/nested-wayland-session/cli/tests/fixtures/gtk4_question_dialog.py`,
the dialog keeps both buttons unfocusable until `notify::is-active`,
then makes them focusable and focuses Yes.
The active event is emitted before the focused event,
so Orca queues the active event first and speaks the title before the button.
One debug-logged probe and four pairs of concurrent probe sessions
(eight paired sessions,
two at a time in the 2 CPU container)
all contained both `Question%20dialogue%20dialog` and `Yes%20button`.
The debug-logged probe log shows the active event queued before the focused event:

```text
14:25:08.927601 - EVENT MANAGER: Queued object:state-changed:active ... priority: HIGHEST, counter: 3
14:25:08.928822 - EVENT MANAGER: Queued object:state-changed:focused ... priority: HIGH, counter: 4
14:25:08.934534 - EVENT MANAGER: Dequeued object:state-changed:active ... priority: HIGHEST, counter: 3
14:25:08.988491 - SPEECH OUTPUT: 'Question dialogue dialog'
14:25:09.015756 - SPEECH OUTPUT: 'Yes button'
```

The focused GTK 4 dialog test passed alone with the fixture as its hosted client.

## Verified workarounds

### Focus the GTK 4 fixture button after window activation

`package/nested-wayland-session/cli/tests/fixtures/gtk4_question_dialog.py`
creates the same dialog title,
message,
and No/Yes buttons with both buttons initially `can_focus(false)`.
On `notify::is-active` it enables focus and calls `yes.grab_focus()`.
`package/nested-wayland-session/cli/tests/orca_screen_reader.rs`
hosts this fixture instead of `zenity --question`.
The test still asserts the dialog title and focused Yes button are spoken,
the accessibility tree has the focused Yes push button,
and `Tab` moves focus to No.
Tradeoff:
the hosted fixture delays the focused button event until the window is active,
so it does not exercise Orca receiving GTK's startup-focused button event before activation;
the product's named-toplevel readiness wait still runs on all real applications.

### Patch Orca's focused handler announcement

The candidate upstream patch in
[`qt-quick-startup-focus-skips-orca-window-title.md`](qt-quick-startup-focus-skips-orca-window-title.md)
makes `_on_focused_changed` set a not-yet-active frame as active with
`notify_script=True` before setting focus.
It addresses the same focused-before-active queue race for GTK 4 and Qt.
Tradeoff:
this treats any focused object inside a not-yet-active frame as window activation,
which could speak an extra title for toolkits that emit focused events for inactive frames.
The patch was not run in a real session because the Orca sandbox binds `/usr` read-only.

## What does not work

- Waiting only for the named accessible toplevel before keyboard focus
  (the merged readiness fix):
  the failing run kept the live dialog object and `HIGHEST` active event,
  but Orca still dequeued the focused button event first.
- Waiting for the dialog's accessible `active` state after sending an activated
  `xdg_toplevel.configure` and before keyboard focus:
  a probe using that two-stage wait showed GTK did not set the AT-SPI active state before
  `wl_keyboard.enter`;
  the wait hit its one-second fallback and the focused event still preceded the active event.
- Running the same test alone:
  single-session runs passed while paired sessions and the full suite failed,
  so serialization would hide the race rather than fix the event order.

## Upstream filing decision

No new issue or merge request was filed.
The defect and suggested code fix are the same Orca event-queue race recorded in
[`qt-quick-startup-focus-skips-orca-window-title.md`](qt-quick-startup-focus-skips-orca-window-title.md),
whose duplicate search on 2026-12-22 found no matching upstream issue or merge request.
The only new evidence is the GTK 4 symptom and the fixture workaround.
The existing draft already carries the candidate patch,
so no additional filing artifact is added here.

The six constraints match the recorded Qt entry:

1. **Is it upstream's fault?**
   Yes.
   GTK and Qt emit a focused event before window activation for a startup-focused control,
   and Orca dequeues the focused event before the higher-priority active event arrives.
2. **Can upstream fix it?**
   Yes.
   The candidate patch in Orca's default script handles the focused event before the active
   event and passed the recorded replay harness.
3. **Are they supporting this use case?**
   Yes.
   Orca announces window titles for GTK and Qt applications.
4. **Would the repo welcome our contribution?**
   Yes,
   with process.
   Orca's `CONTRIBUTING.md` asks for an issue first for non-trivial changes and has no AI ban;
   the earlier check found no issue template or separate AI policy.
5. **Will they likely fix it?**
   Plausibly.
   No open matching issue,
   no documented won't-fix,
   and maintainers are active on the event-queue and focus paths.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Yes.
   The recorded patch in the Qt document sits in Orca's existing focused-event handler
   and moves the replay harness from `spoken=['button']` to
   `spoken=['window title', 'button']`.

Filing is not recommended without a poster who accepts the publicity risk,
and any posting is the poster's decision.
