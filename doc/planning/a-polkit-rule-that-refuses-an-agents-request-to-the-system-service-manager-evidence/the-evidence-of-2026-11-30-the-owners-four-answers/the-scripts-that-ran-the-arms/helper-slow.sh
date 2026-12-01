#!/bin/sh
# A helper that outlives polkit's own bound: `man polkit` says a helper still running
# after ten seconds is killed, which `polkit.spawn` turns into a thrown error.
sleep 20
printf '%s\n' leave
exit 0
