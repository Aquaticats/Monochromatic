#!/usr/bin/env python3
"""A real GTK 4 text entry for the input-method test.

What: shows one Gtk.Entry in a Gtk.ApplicationWindow and prints every text change to stdout.
Why:  a real toolkit speaks text-input-v3 itself when GTK_IM_MODULE is unset; the test checks
      that composed Chinese reaches the entry, not only the small test client.
In TS you'd write (pseudocode):
```ts
import Gtk from 'gi://Gtk?version=4.0';
const app = new Gtk.Application({ applicationId: 'dev.monochromatic.NwsImeEntry' });
app.connect('activate', () => { const entry = new Gtk.Entry(); ... });
app.run([]);
```
"""
import gi
gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk


class EntryApplication(Gtk.Application):
    """What: the one GTK application owning the entry window.
    Why:  Gtk.Application keeps GTK running and delivers text-input focus.
    In TS you'd write (pseudocode):
    ```ts
    class EntryApplication extends Gtk.Application { activate() { ... } }
    ```
    """

    def __init__(self):
        """What: builds the application for the fixture's own id.
        Why:  a unique id keeps it from talking to a desktop application instance.
        In TS you'd write (pseudocode):
        ```ts
        super({ applicationId: 'dev.monochromatic.NwsImeEntry' });
        ```
        """
        super().__init__(application_id="dev.monochromatic.NwsImeEntry")

    def do_activate(self):
        """What: creates the window with one focused entry and prints its text.
        Why:  the test waits for the committed text to appear as a `TEXT` line.
        In TS you'd write (pseudocode):
        ```ts
        const window = new Gtk.ApplicationWindow({ application: this, title: 'Text Entry' });
        const entry = new Gtk.Entry();
        entry.on('changed', () => print('TEXT ' + entry.getText()));
        window.setChild(entry);
        window.present();
        entry.grabFocus();
        ```
        """
        window = Gtk.ApplicationWindow(application=self, title="Text Entry")
        window.set_default_size(400, 200)
        entry = Gtk.Entry()
        entry.set_hexpand(True)

        def changed(widget):
            """What: prints the entry's current text on every change.
            Why:  the test reads committed text from stdout without reading a picture.
            In TS you'd write (pseudocode):
            ```ts
            () => console.log('TEXT ' + widget.getText())
            ```
            """
            print("TEXT " + widget.get_text(), flush=True)

        entry.connect("changed", changed)
        window.set_child(entry)
        window.present()
        print("TEXT ", flush=True)
        GLib.idle_add(lambda: entry.grab_focus() or False)


application = EntryApplication()
application.run([])
