#!/bin/bash
# The remaining arms of the rehearsal, one route at a time, each read by the
# guest's boot id before and after. Output goes to the round's keep folder.
set -u
HERE=/home/user/temp/agent/planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session-scratch/keep
out=$HERE/batch-1.log
exec >>"$out" 2>&1
echo "===== batch-1 start $(date --iso-8601=seconds)"
"$HERE/za.sh" wait-ssh

# arm: the page's rule as it stands, the routes it does not cover
"$HERE/za.sh" install page
"$HERE/routes.sh" page reboot-absolute reboot-dbussend reboot-manager-unit poweroff-typed poweroff-dbussend desktop-reboot
"$HERE/za.sh" probe page-probe2

# arm: the mended rule, the routes the page's rule misses
"$HERE/za.sh" install mended
"$HERE/routes.sh" mended poweroff-typed poweroff-dbussend reboot-shutdown desktop-reboot
echo "===== batch-1 end $(date --iso-8601=seconds)"
