#!/bin/sh
# Says which display and session bus the compositor gave the program it hosts,
# then waits while the test starts programs of its own as further clients of the same compositor.
# The file appears whole, because it is written beside its name and then renamed.
printf '%s\n%s\n' "$WAYLAND_DISPLAY" "$DBUS_SESSION_BUS_ADDRESS" >"$HOME/session-variables.new"
mv "$HOME/session-variables.new" "$HOME/session-variables"
exec sleep 3600
