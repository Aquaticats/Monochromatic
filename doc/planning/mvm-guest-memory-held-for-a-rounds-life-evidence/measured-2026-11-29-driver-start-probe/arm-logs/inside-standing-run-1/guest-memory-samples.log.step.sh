sudo --non-interactive -- timeout 5940 sh -ec 'set -eu
while :; do
  if test -f /mnt/shared/stop-the-sampler; then break; fi
  now=$(date --iso-8601=seconds)
  anon=$(awk '\''/^AnonPages:/ { print $2 }'\'' /proc/meminfo)
  avail=$(awk '\''/^MemAvailable:/ { print $2 }'\'' /proc/meminfo)
  swapfree=$(awk '\''/^SwapFree:/ { print $2 }'\'' /proc/meminfo)
  swaptotal=$(awk '\''/^SwapTotal:/ { print $2 }'\'' /proc/meminfo)
  echo "sample $now AnonPages=$anon MemAvailable=$avail SwapFree=$swapfree SwapTotal=$swaptotal"
  sleep 5
done
echo "sampler ended"' > /mnt/shared/guest-memory-samples.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/guest-memory-samples.log
