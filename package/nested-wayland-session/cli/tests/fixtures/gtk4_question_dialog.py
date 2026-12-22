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
import sys

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gio, Gtk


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
            if not window.is_active():
                return
            yes.set_can_focus(True)
            no.set_can_focus(True)
            yes.grab_focus()

        dialog.connect("notify::is-active", focus_yes_when_active)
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
        dialog.present()
        self.window = dialog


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
