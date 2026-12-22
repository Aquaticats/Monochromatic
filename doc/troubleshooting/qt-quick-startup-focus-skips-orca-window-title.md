# Qt Quick startup focus skips the window title in Orca 51.2

## Symptom

In a `--screen-reader orca` session hosting a Qt Quick window whose first `Button` has `focus: true`,
Orca 51.2 sometimes speaks `Firefox button` without first speaking `Qt Browser Picker`.
The window title is missing from the control-socket speech records and from Orca's debug log.

The failure is intermittent with the session's former first-focus delay
(`package/nested-wayland-session/cli/src/focus.rs`,
`INITIAL_FOCUS_DELAY`,
100 ms;
on 2026-12-22 it was replaced by the accessibility readiness wait
`WINDOW_READINESS_BOUND` and `schedule_mapped_focus`,
and the measurements below were taken with the former constant):
12 of 13 fresh runs on 2026-12-22 announced `Qt Browser Picker` and then `Firefox button`,
and one run (Orca debug log timestamps `06:02:47`,
UTC-05:00) announced `Firefox button` without the title.
The repository Qt fixture,
`package/nested-wayland-session/cli/tests/fixtures/qt_browser_picker.qml`,
leaves startup focus unset because of this.

## Root cause

The cause is in Orca's event queue and focus bookkeeping,
not in the session or Qt.
When `focus: true` gives Qt's first button startup focus,
Qt 6.12.1 emits `object:state-changed:focused` for the button before `window:activate`
and `object:state-changed:active` for the frame.
In the failing run,
Orca received the focused event first and dequeued it before the window event arrived:

```text
# /run/user/1000/nws-orca-log-848586-0/orca-debug.log, Orca 51.2 failing run
06:02:47.304202 - EVENT MANAGER: object:state-changed:focused for [button: 'Firefox' (0x7f2a85e59f40)] in Qml Runtime (Qt 6.12.1) (1, 0, [button: 'Firefox' (0x7f2a85b374c0)])
06:02:47.309889 - EVENT MANAGER: object:state-changed:focused for [button: 'Firefox' (0x7f2a85af0b40)] in Qml Runtime (Qt 6.12.1) (1, 0, [button: 'Firefox' (0x7f2a85b38b40)]) has priority level: HIGH
06:02:47.309969 - EVENT MANAGER: Queued object:state-changed:focused for [button: 'Firefox' (0x7f2a85af0b40)] in Qml Runtime (Qt 6.12.1) (1, 0, [button: 'Firefox' (0x7f2a85e48b40)]) priority: HIGH, counter: 2
06:02:47.310045 - EVENT MANAGER: Dequeueing object:state-changed:focused for [button: 'Firefox' (0x7f2a85af0b40)] in Qml Runtime (Qt 6.12.1) (1, 0, [button: 'Firefox' (0x7f2a85b38b40)])
06:02:47.310459 - EVENT MANAGER: window:activate for [frame: 'Qt Browser Picker' (0x7f2a85e642c0)] in Qml Runtime (Qt 6.12.1) (0, 0, Qt Browser Picker)
06:02:47.310760 - EVENT MANAGER: window:activate for [frame: 'Qt Browser Picker' (0x7f2a85e649c0)] in Qml Runtime (Qt 6.12.1) (0, 0, Qt Browser Picker) has priority level: HIGHEST
06:02:47.310825 - EVENT MANAGER: Queued window:activate for [frame: 'Qt Browser Picker' (0x7f2a85e64ac0)] in Qml Runtime (Qt 6.12.1) (0, 0, Qt Browser Picker) priority: HIGHEST, counter: 3
06:02:47.348762 - FOCUS MANAGER: Changing locus of focus from None to [button: 'Firefox' (0x7f2a85e66000)]. Notify: True
06:02:47.369576 - SPEECH OUTPUT: 'Firefox button'{'established': 'False', 'voice-type': 'system'}
06:02:47.383476 - EVENT MANAGER: Dequeueing window:activate for [frame: 'Qt Browser Picker' (0x7f2a85e66440)] in Qml Runtime (Qt 6.12.1) (0, 0, Qt Browser Picker)
06:02:47.387039 - DEFAULT: Event is for active window.
```

Orca gives `window:activate` and an active-state change on a frame the highest priority,
and a focused-state change the next priority down
([`event_manager.py:201-220`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/event_manager.py#L201-L220)
at Orca commit `41ae4a5434841b5495bb695e2472029c8c2d19a5`):

```python
# src/orca/event_manager.py:201-220, Orca commit 41ae4a543
    def _get_priority(self, event: Atspi.Event) -> EventPriority:
        """Returns the priority associated with event."""

        event_type = event.type
        if event_type.startswith("window") or (
            event_type == "object:state-changed:active"
            and (AXUtilities.is_frame(event.source) or AXUtilities.is_dialog_or_alert(event.source))
        ):
            priority = EventPriority.HIGHEST
        elif (
            # ...
        ):
            priority = EventPriority.HIGHER
        elif event_type.startswith(
            ("object:state-changed:focused", "object:active-descendant-changed"),
        ):
            priority = EventPriority.HIGH
```

The priority queue only orders events already in the queue.
[`_enqueue_object_event`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/event_manager.py#L762-L770)
schedules one `GLib.idle_add` dequeue callback after the first queued event:

```python
# src/orca/event_manager.py:762-770, Orca commit 41ae4a543
        priority = self._get_priority(e)
        with self._gidle_lock:
            counter = next(self._counter)
            self._event_queue.put((priority, counter, e))
            if e.type.startswith(EventManager._SKIPPABLE_SAME_TYPE_PREFIXES):
                self._latest_event[(e.type, hash(e.source))] = counter
            if not self._gidle_id:
                self._gidle_id = GLib.idle_add(self._dequeue_object_event)
```

In the failing run,
[`_dequeue_object_event`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/event_manager.py#L785-L792)
removed the `HIGH` focused event at `06:02:47.310045`
before the `HIGHEST` window event arrived at `06:02:47.310459`:

```python
# src/orca/event_manager.py:785-792, Orca commit 41ae4a543
    def _dequeue_object_event(self) -> bool:
        """Handles all object events destined to scripts."""

        rerun = True
        try:
            priority, counter, event = self._event_queue.get_nowait()
            self._queue_println(event, is_enqueue=False)
```

Processing that focused event reaches
[`default.py:729-755`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/scripts/default.py#L729-L755),
which sets the locus of focus to the button:

```python
# src/orca/scripts/default.py:744-755, Orca commit 41ae4a543
        obj = event.source
        window, dialog = self.utilities.frame_and_dialog(obj)
        if window and not AXUtilities.can_be_active_window(window) and not dialog:
            return True

        if AXObject.get_child_count(obj) and not AXUtilities.is_combo_box(obj):
            selected_children = AXUtilities.selected_children(obj)
            if selected_children:
                obj = selected_children[0]

        focus_manager.get_manager().set_locus_of_focus(event, obj)
        return True
```

The locus-of-focus notification then sets the active window to the frame
through [`default.py:256-257`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/scripts/default.py#L256-L257),
without asking for the window title to be spoken:

```python
# src/orca/scripts/default.py:256-257, Orca commit 41ae4a543
        active_window = self.utilities.top_level_object(new_focus)
        focus_manager.get_manager().set_active_window(active_window)
```

`set_active_window` defaults to `notify_script=False`
([`focus_manager.py:390-396`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/focus_manager.py#L390-L452)):

```python
# src/orca/focus_manager.py:390-396, Orca commit 41ae4a543
    def set_active_window(
        self,
        frame: Atspi.Accessible | None,
        app: Atspi.Accessible | None = None,
        set_window_as_focus: bool = False,
        notify_script: bool = False,
    ) -> None:
```

When the queued `window:activate` event is later processed,
[`default.py:1114-1146`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/scripts/default.py#L1114-L1146)
finds the frame already recorded as the active window and returns before the
`manager.set_locus_of_focus(event, event.source)` call that speaks the title:

```python
# src/orca/scripts/default.py:1120-1126, Orca commit 41ae4a543
        manager = focus_manager.get_manager()
        active_window = manager.get_active_window()
        if event.source == active_window:
            msg = "DEFAULT: Event is for active window."
            debug.print_message(debug.LEVEL_INFO, msg, True)
            spellcheck_presenter.get_presenter().handle_window_event(event, self)
            return True
```

```python
# src/orca/scripts/default.py:1144-1146, Orca commit 41ae4a543
        if not spellcheck_presenter.get_presenter().handle_window_event(event, self):
            manager.set_locus_of_focus(event, event.source)
        return True
```

The later `object:state-changed:active` event is ignored for the same reason:
[`default.py:361-391`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/scripts/default.py#L361-L391)
only updates an active window when `not source_is_active_window and event.detail1`.
In working runs,
the window event reached the queue before `GLib.idle_add` ran,
so the `HIGHEST` window event was dequeued before the `HIGH` focused event,
`_on_window_activated` reached `manager.set_locus_of_focus(event, event.source)`,
and Orca spoke `Qt Browser Picker` and then `Firefox button`.

This differs from
[`gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md`](gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md).
In the GTK 4 failure,
Orca marked the active event's source dead with `Object does not exist at path`
and lowered the active event to `NORMAL`.
Here the focused,
active and window event sources resolved to live objects,
the window event received `HIGHEST`,
and no `Object does not exist at path` or known-dead line appears near the startup events.
The focused event was already being processed before the higher-priority event arrived.

## Verification

Measured on 2026-12-22 with:

- Orca 51.2 rev `41ae4a543`
  (commit `41ae4a5434841b5495bb695e2472029c8c2d19a5`).
- Qt 6.12.1:
  `qt6-base` 6.12.1-2,
  `qt6-declarative` 6.12.1-1.1,
  `qt6-wayland` 6.12.1-1.1.
- `at-spi2-core` 2.62.2 and `speech-dispatcher` 0.12.1.
- Session branch `fix/nested-wayland-session-cli-orca-qt-window-title`
  at commit `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.

Runnable harness:
save this file as `~/temp/agent/qt-startup-focus/qt_browser_picker_focus.qml`:

```qml
// qt_browser_picker_focus.qml
import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Window 2.15

ApplicationWindow {
    width: 400
    height: 300
    visible: true
    title: "Qt Browser Picker"

    Column {
        anchors.centerIn: parent
        spacing: 16

        Label {
            text: "Choose a browser"
        }

        Button {
            text: "Firefox"
            focus: true
        }

        Button {
            text: "Chromium"
        }
    }
}
```

Start the headless screen reader session with the fixture as its hosted client:

```sh
# Start the session and keep its socket and logs in scratch.
mkdir --parents ~/temp/agent/qt-startup-focus
monochromatic-nested-wayland-session --headless --gpu software --screen-reader orca \
  --socket ~/temp/agent/qt-startup-focus/control.sock \
  -- qml6 ~/temp/agent/qt-startup-focus/qt_browser_picker_focus.qml
```

In another shell,
read the speech records from the control socket:

```sh
# Read all speech records after they settle.
printf 'speech --since 0 --quiet-ms 500 --timeout-ms 15000\n' | nc -U ~/temp/agent/qt-startup-focus/control.sock
```

The session stderr log prints the kept `orca_debug_log=` path.
The harness must poll or retry the speech read until the window's startup speech has settled.

Working catalog:
12 of 13 fresh runs with the 100 ms focus delay announced both `Qt%20Browser%20Picker`
and `Firefox%20button`;
the Orca debug log contains `SPEECH OUTPUT: 'Qt Browser Picker'` followed by
`SPEECH OUTPUT: 'Firefox button'`.

Failing catalog:
1 of 13 fresh runs announced `Firefox%20button` without the title.
The Orca debug log contains `SPEECH OUTPUT: 'Firefox button'`,
contains no `SPEECH OUTPUT: 'Qt Browser Picker'`,
and ends the window event with `DEFAULT: Event is for active window.`,
as quoted in the Root cause section.

The same Qt fixture in `package/nested-wayland-session/cli/tests/fixtures/qt_browser_picker.qml`
without `focus: true` announces `Qt Browser Picker`,
and `Tab` then moves focus to and announces `Firefox button`.

Prototype harness:
`prototype_event_order_test.py` in the scratch directory loaded the real Orca
`src/orca/scripts/default.py` with stubbed AT-SPI objects and replayed the failing event order.
Before the candidate patch it printed `spoken=['button']` and exited 1;
after the candidate patch it printed `spoken=['window title', 'button']` and exited 0.
The same pre-patch and post-patch result was checked against Orca main at
`ed64ae987ba0959b41dbd138d856f332a9ce1d47`.
The patched Orca was not run in a real session because the session sandbox binds `/usr` read-only.

## Verified workarounds

### Leave startup focus unset in the Qt fixture

The repository fixture already does this:
Orca announces the window title first,
and pressing `Tab` focuses and announces the first button.
Tradeoff:
the focused button is not announced at window open until the user presses a key.

### Candidate upstream patch for Orca's default script

In a disposable Orca clone at commit `41ae4a543`,
announce the window before closing the focused-event path when focus precedes activation:

```diff
--- a/src/orca/scripts/default.py
+++ b/src/orca/scripts/default.py
@@ -746,6 +746,13 @@ class Script(script.Script):
         if window and not AXUtilities.can_be_active_window(window) and not dialog:
             return True
 
+        if window and window != focus_manager.get_manager().get_active_window():
+            focus_manager.get_manager().set_active_window(
+                window,
+                set_window_as_focus=True,
+                notify_script=True,
+            )
+
         if AXObject.get_child_count(obj) and not AXUtilities.is_combo_box(obj):
             selected_children = AXUtilities.selected_children(obj)
             if selected_children:
```

Tradeoff:
this treats a focused object inside an active-capable frame as window activation and
speaks the title before the control.
Frames whose focus arrives before a real activation,
or toolkits that emit focused events for inactive frames,
could gain an extra title announcement and need integration coverage upstream.

## What does not work

- Increasing or removing the session's former `INITIAL_FOCUS_DELAY`
  (removed on 2026-12-22 in favor of the accessibility readiness wait):
  the 100 ms delay still failed 1 of 13 runs,
  and temporarily setting the delay to 0 ms announced the title in both probe runs.
  The delay controls when keyboard focus is sent,
  not Qt's order of its focused and window activation events.
- Reusing the GTK 4 dead-object diagnosis:
  the failing Qt run has live focused,
  active and window event sources,
  the window event has priority `HIGHEST`,
  and no `Object does not exist at path` appears before the startup events.
- Merely giving `window:activate` higher priority:
  Orca already gives it `HIGHEST`;
  the focused event was dequeued before the window event was in the queue.

## Upstream filing decision

No issue or merge request was filed.
The repository default policy is not to file.
The draft artifact below is kept for a future filer;
posting it is the poster's decision and carries the usual publicity risk
that a maintainer reads an AI-assisted report as low effort,
and that trust or blocklist systems can affect the poster's account.

### Out-of-scope and duplicate checks

- `.out-of-scope/` was checked on 2026-12-22;
  it has no Orca,
  Qt or AT-SPI exemption.
- GitLab project `GNOME/orca` searches on 2026-12-22 at main
  `ed64ae987ba0959b41dbd138d856f332a9ce1d47`:
  - issues `search=window title`,
    `state=all`,
    `scope=all`:
    16 results,
    none about focused-before-activate startup focus
    (near misses #255,
    #250,
    #175,
    #400 concern other title or Qt-name cases);
  - issues `search=startup focus`,
    `state=all`,
    `scope=all`:
    2 results,
    neither matches;
  - issues `search=title not spoken focus`,
    `state=all`,
    `scope=all`:
    1 result,
    not a match;
  - issues `search=focused before window`,
    `state=all`,
    `scope=all`:
    47 results,
    no match in the titles;
  - merge requests `search=_on_window_activated`,
    `state=all`,
    `scope=all`:
    0 results;
  - merge requests `search=window title`,
    `state=all`,
    `scope=all`:
    4 results,
    none at these functions.
- GitHub mirror `GNOME/orca` has issues disabled;
  `gh search issues --repo GNOME/orca` and `gh search prs --repo GNOME/orca`
  returned no results on 2026-12-22.
- The same focused-before-activate code pattern is still present on
  Orca main `ed64ae987ba0959b41dbd138d856f332a9ce1d47`
  at
  [`src/orca/scripts/default.py`](https://github.com/GNOME/orca/blob/ed64ae987ba0959b41dbd138d856f332a9ce1d47/src/orca/scripts/default.py#L827-L856),
  and the prototype harness fails there before the candidate patch.

### Six constraints

1. **Is it upstream's fault?**
   Yes.
   Qt emits focused before window activation for the startup-focus button,
   and Orca's queue loses the title when it dequeues focused first.
   The session only delays keyboard focus and sends ordinary Wayland activation and keyboard focus.
2. **Can upstream fix it?**
   Yes.
   The candidate patch in `_on_focused_changed` changes only Orca's default script
   and makes the prototype harness pass on 51.2 and on current main.
3. **Are they supporting this use case?**
   Yes.
   Orca supports Qt 6 through its
   [`Qt` toolkit script](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/scripts/toolkits/Qt/script.py#L58-L90)
   and announces window titles.
4. **Would the repo welcome our contribution?**
   Yes,
   with process.
   [`CONTRIBUTING.md`](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/CONTRIBUTING.md#L33-L58)
   asks for an issue first for non-trivial changes and for an integration test,
   and states no ban on AI-assisted reports;
   no issue form or separate AI policy was found in the repository tree.
5. **Will they likely fix it?**
   Plausibly.
   No matching open issue,
   no documented won't-fix and no assignee work on the path were found;
   the queue and focus code is actively maintained.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Yes.
   The patch above sits in the existing default script focus path,
   was applied in a disposable clone at `41ae4a543`,
   and moved the prototype harness from `spoken=['button']` to
   `spoken=['window title', 'button']`.
   Real-session verification of the patched Orca remains unrun because
   the session sandbox mounts only the host `/usr` read-only.

### Draft issue artifact

~~~markdown
Title: Qt Quick startup focus can skip the window title

Orca 51.2 sometimes announces the focused button but not the window title
when a Qt Quick window opens with `focus: true` on its first `Button`.
This reproduces intermittently in a headless `--screen-reader orca` session
with Qt 6.12.1 and a minimal `ApplicationWindow` with two buttons.

Orca gives `window:activate` priority `HIGHEST` and
`object:state-changed:focused` priority `HIGH`.
Qt emits the focused event before the window activation event,
and the queued focused event can be dequeued before the higher-priority window event arrives.
The focused handler sets the frame as the active window without notifying the script,
so the later `window:activate` returns at `DEFAULT: Event is for active window.`
without speaking the title.

Root cause source points at Orca commit 41ae4a543:
- `src/orca/event_manager.py:201-220` assigns the priorities.
- `src/orca/event_manager.py:763-770` queues and schedules one idle dequeue.
- `src/orca/event_manager.py:785-792` dequeues the queued event.
- `src/orca/scripts/default.py:729-755` handles the focused event.
- `src/orca/scripts/default.py:256-257` sets the active window without notifying the script.
- `src/orca/focus_manager.py:390-396` defaults `notify_script` to false.
- `src/orca/scripts/default.py:1114-1146` returns early for the already-active window.

Suggested fix:
in `src/orca/scripts/default.py`, `_on_focused_changed`, before calling
`set_locus_of_focus`, set a not-yet-active frame as active with
`set_window_as_focus=True` and `notify_script=True`.
A local prototype passed a replay harness that failed before the patch.

Reproduction:
start the session with a Qt Quick window whose first button has `focus: true`
under Orca 51.2 and Qt 6.12.1,
then read the control-socket speech records and the Orca debug log.
In 13 runs, 12 spoke `Qt Browser Picker` and `Firefox button`;
one spoke `Firefox button` with no title and logged `Event is for active window.`
~~~
