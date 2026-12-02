set -eu
# package/git-policy/cli: start the measurement inside the rented machine and return at once, so the `mvm exec`
# call that starts it does not have to stay for the whole run. Its log is /mnt/shared/measurement.log.
# Every deletion takes a path written out, never a variable.

# The folder this round's evidence is pushed into on the machine, which holds the run script beside the patches.
EVIDENCE="${EVIDENCE:-/mnt/shared}"

if test -e /mnt/shared/measurement.log; then
  echo "MEASURE: /mnt/shared/measurement.log stands already, so this starts nothing"
  exit 1
fi
setsid nohup bash "$EVIDENCE/run-the-measurement-on-the-rented-machine.sh" \
  > /mnt/shared/measurement.log 2>&1 < /dev/null &
sleep 5
echo "MEASURE: started, and its log begins with:"
head -5 /mnt/shared/measurement.log
