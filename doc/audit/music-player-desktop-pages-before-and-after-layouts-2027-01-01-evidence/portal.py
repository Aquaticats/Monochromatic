#!/usr/bin/env python3
# Stand-in desktop settings portal for the page pictures: answers the system
# text scale, the color scheme and a KDE font size of 10 points over a private
# session bus, so the player multiplies GNOME's factor by one and reaches the
# asked scale once.
import sys

import dbus
import dbus.service
import dbus.mainloop.glib
from gi.repository import GLib

# What: argv[1] is the GNOME text-scaling-factor (1 or 2) and argv[2] is light or dark.
# Why: capture.ts starts one portal per scale and scheme, so the window is drawn
# at exactly that factor and scheme without touching the host desktop.
scale = float(sys.argv[1])
scheme = sys.argv[2]
# What: the XDG portal color-scheme value: 1 prefers dark, 2 prefers light.
# Why: the player reads this portal key instead of the host theme.
scheme_value = 1 if scheme == "dark" else 2

# What: registers GLib as the D-Bus main loop.
# Why: dbus-python and the GLib loop then deliver method calls on one thread.
dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
# What: a connection to the private bus named by DBUS_SESSION_BUS_ADDRESS.
# Why: the player and gdbus talk to this bus; the host session bus is untouched.
bus = dbus.SessionBus()
# What: claims org.freedesktop.portal.Desktop on that private bus.
# Why: the player looks the settings portal up by this well-known name.
bus_name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus)


class Settings(dbus.service.Object):
    @dbus.service.method(
        "org.freedesktop.portal.Settings",
        in_signature="ss",
        out_signature="v",
    )
    # What: ReadOne answers one namespace/key pair as a D-Bus variant.
    # Why: the player calls this for the text scale, the KDE font and the color scheme.
    def ReadOne(self, namespace, key):
        # What: GNOME's text-scaling-factor is the requested 100 or 200 percent.
        # Why: sending it only here, with KDE's font at 10 pt, makes the product 1 or 2.
        if namespace == "org.gnome.desktop.interface" and key == "text-scaling-factor":
            return dbus.Double(scale, variant_level=1)
        # What: KDE's General font stays at its 10 pt default (100 percent).
        # Why: the player multiplies both settings, so a second 200 percent here would make 400.
        if namespace == "org.kde.kdeglobals.General" and key == "font":
            return dbus.String("Roboto Flex,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,,0,0", variant_level=1)
        # What: the appearance color-scheme preference.
        # Why: this selects the light or dark theme in the picture.
        if namespace == "org.freedesktop.appearance" and key == "color-scheme":
            return dbus.UInt32(scheme_value, variant_level=1)
        # What: a font-name answer as some GTK widgets ask.
        # Why: keeping it fixed makes text metrics independent of the host desktop.
        if namespace == "org.gnome.desktop.interface" and key == "font-name":
            return dbus.String("Roboto Flex 10", variant_level=1)
        raise dbus.exceptions.DBusException(
            "setting not provided",
            name="org.freedesktop.portal.Error.NotFound",
        )

    @dbus.service.method(
        "org.freedesktop.portal.Settings",
        in_signature="ss",
        out_signature="v",
    )
    # What: Read is an older spelling of ReadOne that some clients call.
    # Why: answering it the same way lets either spelling reach the same values.
    def Read(self, namespace, key):
        return self.ReadOne(namespace, key)

    @dbus.service.signal("org.freedesktop.portal.Settings", signature="ssv")
    # What: SettingChanged is the portal's change signal.
    # Why: it is declared so clients that subscribe to it are satisfied; this
    # capture sets the values at startup and never changes them.
    def SettingChanged(self, namespace, key, value):
        pass


# What: exports the object at the settings portal's object path.
# Why: every portal method the player calls sits at this path.
Settings(bus, "/org/freedesktop/portal/desktop")
# What: prints ready once the bus name and object are exported.
# Why: capture.ts waits for this word before it starts the player.
print("ready", flush=True)
# What: runs the GLib event loop until capture.ts ends this process.
# Why: the portal has to keep answering while the player runs.
GLib.MainLoop().run()
