#!/usr/bin/env python3
"""A small GTK 4 dialog fixture that focuses its Yes button after window activation.

What: Gtk is the toolkit zenity uses; this fixture builds the same Question dialogue
      title, Hello? message, and No/Yes buttons, but keeps both buttons unfocusable
      until the window reports it is active.
Why:  GTK emits the focused-button event before the active-dialog event when a button
      starts focused; Orca 51.2 can dequeue the focused event before the active event
      arrives and skip the title. Focusing Yes from the active notification keeps the
      active event ahead of the focused event while the dialog still opens with Yes
      focused.
In TS you'd write (pseudocode):
```ts
// A GTK 4 dialog test client that defers Yes focus until the window is active.
```
"""
import os
import sys
import threading
from datetime import datetime, timezone


def _utc_now():
    """What: the current UTC time in ISO 8601 with microseconds.
    Why: the failure message orders the fixture's events against the session log's UTC times.
    In TS you'd write (pseudocode):
    ```ts
    const utcNow = () => new Date().toISOString();
    ```
    """
    return datetime.now(timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z")


def _install_timestamped_stderr():
    """What: pipes this process's stderr through a thread that prefixes each line with UTC time.
    Why: GTK's accessibility debug lines go straight to stderr without a timestamp.
    In TS you'd write (pseudocode):
    ```ts
    function installTimestampedStderr() {
      const original = fs.openSync('/dev/stderr', 'a');
      const pipe = spawn('cat');
      // prefix every chunk with new Date().toISOString() and write it to original
    }
    ```
    """
    original_stderr = os.dup(2)
    read_end, write_end = os.pipe()
    os.dup2(write_end, 2)
    os.close(write_end)
    output = os.fdopen(original_stderr, "w", encoding="utf-8", errors="replace", buffering=1)

    def pump():
        # `line` already ends in a newline except a final partial line at process exit.
        with os.fdopen(read_end, "r", encoding="utf-8", errors="replace") as source:
            for line in source:
                output.write(f"{_utc_now()} {line}")
                output.flush()

    threading.Thread(target=pump, name="stderr-timestamp", daemon=True).start()


_install_timestamped_stderr()

# What: GTK's AT-SPI debug output names each listener it registered on the accessibility bus.
# Why: the failure message needs to say whether GTK saw a listener before it activated the dialog.
existing_gtk_debug = os.environ.get("GTK_DEBUG", "")
os.environ["GTK_DEBUG"] = ",".join(filter(None, [existing_gtk_debug, "accessibility"]))

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gio, Gtk

TRACE_PREFIX = "NWS_GTK4_DIALOG"


def _flag(value):
    """What: a boolean as the lowercase word the evidence reader expects.
    Why: every trace line uses the same token shape.
    In TS you'd write (pseudocode):
    ```ts
    const flag = (value: boolean) => value ? "true" : "false";
    ```
    """
    return "true" if value else "false"


def _widget_description(widget):
    """What: one focused widget as a single token naming its type and label or title.
    Why: the failure message must say which widget had focus at each moment.
    In TS you'd write (pseudocode):
    ```ts
    const widgetDescription = (widget: Gtk.Widget | null) => widget === null ? "none" : widget.constructor.name;
    ```
    """
    if widget is None:
        return "none"
    if isinstance(widget, Gtk.Button):
        name = widget.get_label()
    elif isinstance(widget, Gtk.Window):
        name = widget.get_title()
    else:
        name = widget.get_name()
    if not name:
        name = "unnamed"
    return f"{type(widget).__name__}:{str(name).replace(' ', '_')}"


def trace(event, **details):
    """What: prints one timestamped fixture event line to stderr.
    Why: the session log captures the fixture's stderr and the failure message quotes these lines.
    In TS you'd write (pseudocode):
    ```ts
    const trace = (event: string, details: object) => console.error("NWS_GTK4_DIALOG", event, details);
    ```
    """
    fields = " ".join(f"{key}={value}" for key, value in details.items())
    suffix = f" {fields}" if fields else ""
    print(f"{TRACE_PREFIX} event={event}{suffix}", file=sys.stderr, flush=True)


class QuestionDialog(Gtk.Application):
    """What: the GTK application that owns the one dialog window.
    Why: Gtk.Application keeps GTK initialized and the main loop running until a response.
    In TS you'd write (pseudocode):
    ```ts
    class QuestionDialog extends Gtk.Application {}
    ```
    """

    def do_activate(self):
        """What: builds and presents the Question dialogue.
        Why: the test hosts this process instead of zenity so focus arrives after activation.
        In TS you'd write (pseudocode):
        ```ts
        activate() { const dialog = new Gtk.Dialog(...); dialog.present(); }
        ```
        """
        # What: Gtk.Dialog gives the accessible role dialog and the content area for Hello?.
        # Why: the test expects a dialog named Question dialogue with a Hello? label.
        # In TS you'd write (pseudocode):
        # const dialog = new Gtk.Dialog({ title: 'Question dialogue', modal: true });
        dialog = Gtk.Dialog(title="Question dialogue", modal=True)
        # What: Gtk.Label is the message text in the dialog's content area.
        # Why: keeps the fixture's accessibility tree close to zenity's question dialog.
        # In TS you'd write (pseudocode):
        # dialog.contentArea.append(new Gtk.Label({ label: 'Hello?' }));
        dialog.get_content_area().append(Gtk.Label(label="Hello?"))
        # What: add_button returns the created button widget.
        # Why: the fixture toggles these buttons' focusability and checks Yes focus.
        # In TS you'd write (pseudocode):
        # const no = dialog.addButton('No', Gtk.ResponseType.NO);
        no = dialog.add_button("No", Gtk.ResponseType.NO)
        # What: Yes is the button the test expects focused after the dialog opens.
        # Why: the test asserts Orca speaks Yes button and the tree marks it focused.
        # In TS you'd write (pseudocode):
        # const yes = dialog.addButton('Yes', Gtk.ResponseType.YES);
        yes = dialog.add_button("Yes", Gtk.ResponseType.YES)
        # What: set_can_focus(false) keeps either button from taking startup focus.
        # Why: no focused event is emitted before the window activation event.
        # In TS you'd write (pseudocode):
        # yes.setCanFocus(false); no.setCanFocus(false);
        yes.set_can_focus(False)
        no.set_can_focus(False)
        # What: trace has-focus changes on the window and both buttons with the current focus widget.
        # Why: the failure message must show which widget had focus when the window became active.
        # In TS you'd write (pseudocode):
        # const traceHasFocus = (widget) => trace('notify_has_focus', widget, focus: dialog.get_focus());
        def trace_has_focus(widget, _parameter):
            """What: logs one has-focus notification with the active state and current focus widget.
            Why: the order of focus and activation in GTK is the candidate cause of a missed title.
            In TS you'd write (pseudocode):
            ```ts
            function traceHasFocus(widget, _parameter) {
              trace("notify_has_focus", { widget: describe(widget), has_focus: widget.hasFocus(),
                active: dialog.isActive(), window_has_focus: dialog.hasFocus(), focus: describe(dialog.getFocus()) });
            }
            ```
            """
            trace(
                "notify_has_focus",
                widget=_widget_description(widget),
                has_focus=_flag(widget.has_focus()),
                active=_flag(dialog.is_active()),
                window_has_focus=_flag(dialog.has_focus()),
                focus=_widget_description(dialog.get_focus()),
            )

        def trace_focus_widget(_window, _parameter):
            """What: logs one focus-widget property change with the active state.
            Why: it records the exact moment GTK made a widget the window's focus.
            In TS you'd write (pseudocode):
            ```ts
            const traceFocusWidget = (_window, _parameter) => trace("notify_focus_widget", { focus: describe(dialog.getFocus()) });
            ```
            """
            trace(
                "notify_focus_widget",
                active=_flag(dialog.is_active()),
                window_has_focus=_flag(dialog.has_focus()),
                focus=_widget_description(dialog.get_focus()),
            )

        # What: the notify::is-active callback enables focus and focuses Yes once active.
        # Why: the active AT-SPI event is emitted before this callback's focused event.
        # In TS you'd write (pseudocode):
        # dialog.on('notify::is-active', () => { if (dialog.isActive()) { ...; yes.grabFocus(); } });
        def focus_yes_when_active(window, _parameter):
            """What: enables focus on both buttons and grabs Yes when the window is active.
            Why: reads as an opened dialog with Yes focused without emitting focused first.
            In TS you'd write (pseudocode):
            ```ts
            function focusYesWhenActive(window, _parameter) {
              if (!window.isActive()) return;
              yes.setCanFocus(true); no.setCanFocus(true); yes.grabFocus();
            }
            ```
            """
            trace(
                "notify_is_active_enter",
                active=_flag(window.is_active()),
                window_has_focus=_flag(window.has_focus()),
                focus=_widget_description(window.get_focus()),
            )
            if not window.is_active():
                return
            trace(
                "before_enable_focus",
                active=_flag(window.is_active()),
                focus=_widget_description(window.get_focus()),
            )
            yes.set_can_focus(True)
            no.set_can_focus(True)
            trace(
                "before_grab_focus",
                active=_flag(window.is_active()),
                focus=_widget_description(window.get_focus()),
            )
            yes.grab_focus()
            trace(
                "after_grab_focus",
                active=_flag(window.is_active()),
                window_has_focus=_flag(window.has_focus()),
                focus=_widget_description(window.get_focus()),
            )

        dialog.connect("notify::is-active", focus_yes_when_active)
        dialog.connect("notify::focus-widget", trace_focus_widget)
        for focus_widget in (dialog, yes, no):
            focus_widget.connect("notify::has-focus", trace_has_focus)
        # What: response closes the application when a button is activated by a key.
        # Why: keeps the hosted process alive until the test sends keys or stops the session.
        # In TS you'd write (pseudocode):
        # dialog.on('response', () => app.quit());
        dialog.connect("response", lambda _dialog, _response: self.quit())
        # What: add_window registers the dialog as an application window.
        # Why: Gtk.Application.run returns immediately when it owns no open window.
        # In TS you'd write (pseudocode):
        # application.addWindow(dialog);
        self.add_window(dialog)
        # What: present maps and shows the dialog first.
        # Why: the compositor receives the first buffer only after present.
        # In TS you'd write (pseudocode):
        # dialog.present();
        trace(
            "before_present",
            active=_flag(dialog.is_active()),
            focus=_widget_description(dialog.get_focus()),
        )
        dialog.present()
        self.window = dialog
        trace(
            "after_present",
            active=_flag(dialog.is_active()),
            focus=_widget_description(dialog.get_focus()),
        )


if __name__ == "__main__":
    # What: NON_UNIQUE lets two sessions run the fixture at once without DBus name refusal.
    # Why: concurrent Orca tests must each host their own dialog process.
    # In TS you'd write (pseudocode):
    # const app = new QuestionDialog({ flags: Gio.ApplicationFlags.NON_UNIQUE });
    application = QuestionDialog(
        application_id="org.monochromatic.QuestionDialog",
        flags=Gio.ApplicationFlags.NON_UNIQUE,
    )
    # What: run keeps GTK's main loop until the dialog responds or the session stops it.
    # Why: the dialog must remain open while the test reads speech and sends keys.
    # In TS you'd write (pseudocode):
    # process.exitCode = application.run([process.argv[0]]);
    sys.exit(application.run(sys.argv[:1]))
