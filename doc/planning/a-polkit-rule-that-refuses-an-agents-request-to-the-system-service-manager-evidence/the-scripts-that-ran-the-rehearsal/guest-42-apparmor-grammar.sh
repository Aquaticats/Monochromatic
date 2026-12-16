#!/bin/bash
# Does `r,` on an interpreted script's own path let a confined program execute it,
# and does `rix,`? The confined program is a copy of dash, and it is the one that
# execs the script, so the profile is in force at the exec that matters.
set -u
out=/var/tmp/za/results/apparmor-grammar.log
mkdir -p /var/tmp/za/aa
cp /bin/dash /var/tmp/za/aa/confined-shell
printf '#!/bin/sh\necho SCRIPT-RAN\n' > /var/tmp/za/aa/test-script
chmod 755 /var/tmp/za/aa/confined-shell /var/tmp/za/aa/test-script
run_arm() {
  local grant=$1
  cat > /var/tmp/za/aa/za-confined.profile <<PROFILE
#include <tunables/global>
profile za-confined /var/tmp/za/aa/confined-shell {
  #include <abstractions/base>
  /var/tmp/za/aa/test-script $grant,
  /{usr/,}bin/dash rix,
  /{usr/,}bin/sh rix,
  /bin/dash rix,
}
PROFILE
  apparmor_parser -r -W /var/tmp/za/aa/za-confined.profile
  echo "== grant on the script's own path: $grant"
  echo "-- the confined shell execs the script as a command of its own:"
  aa-exec -p za-confined -- /var/tmp/za/aa/confined-shell -c /var/tmp/za/aa/test-script 2>&1 | head -3
  echo "-- and reads it as an argument, which is not an exec:"
  aa-exec -p za-confined -- /var/tmp/za/aa/confined-shell /var/tmp/za/aa/test-script 2>&1 | head -2
  echo "exit=$?"
  echo "-- the kernel's record of a denial naming the script:"
  dmesg | grep -i 'apparmor.*DENIED' | grep -i 'test-script' | tail -2
}
{
  echo "at=$(date --iso-8601=seconds)"
  echo "apparmor: $(cat /sys/module/apparmor/parameters/enabled)"
  run_arm r
  run_arm rix
  apparmor_parser -R /var/tmp/za/aa/za-confined.profile 2>/dev/null || true
} >"$out" 2>&1
cat "$out"
