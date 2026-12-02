set -eu
# package/git-policy/cli: start the long shape's measurement inside the machine and return at once.
# Its log is /mnt/shared/long-measurement.log, which `mvm pull` brings back.
# Every deletion takes a path written out, never a variable.

if test -e /mnt/shared/long-measurement.log; then
  echo "MEASURE: /mnt/shared/long-measurement.log stands already, so this starts nothing"
  exit 1
fi
setsid nohup bash /mnt/shared/measure-the-long-shape-on-the-rented-machine.sh \
  > /mnt/shared/long-measurement.log 2>&1 < /dev/null &
sleep 5
echo "MEASURE: started, and its log begins with:"
head -5 /mnt/shared/long-measurement.log
