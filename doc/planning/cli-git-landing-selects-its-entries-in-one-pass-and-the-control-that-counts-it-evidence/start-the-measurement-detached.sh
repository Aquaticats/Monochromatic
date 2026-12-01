set -eu
# package/git-policy/cli: start the measurement inside the rented machine and return at once, so the `mvm exec`
# call that starts it does not have to stay for the whole run. Its log is /home/ubuntu/measurement.log.
# Every deletion takes a path written out, never a variable.

EVIDENCE=/home/ubuntu/git-policy-cli-rented/repository/doc/planning/cli-git-landing-selects-its-entries-in-one-pass-and-the-control-that-counts-it-evidence

if test -e /home/ubuntu/measurement.log; then
  echo "MEASURE: /home/ubuntu/measurement.log stands already, so this starts nothing"
  exit 1
fi
setsid nohup bash "$EVIDENCE/run-the-measurement-on-the-rented-machine.sh" \
  > /home/ubuntu/measurement.log 2>&1 < /dev/null &
sleep 5
echo "MEASURE: started, and its log begins with:"
head -5 /home/ubuntu/measurement.log
