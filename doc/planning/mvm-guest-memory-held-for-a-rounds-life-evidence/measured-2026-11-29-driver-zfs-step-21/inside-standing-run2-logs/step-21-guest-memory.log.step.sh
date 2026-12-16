test "$(hostname)" = mvm-yq-ins-r2-1400 || { echo "DONE=1" >> /mnt/shared/step-21-guest-memory.log; exit 1; }
sudo --non-interactive -- timeout 5340 sh -ec 'set -eu
if test -f /mnt/shared/step-21-sampler-stop; then mv /mnt/shared/step-21-sampler-stop /mnt/shared/step-21-sampler-stop.stale; fi
echo "sampler-started $(date --iso-8601=seconds)"
while test ! -f /mnt/shared/step-21-sampler-stop; do
  printf '\''%s '\'' "$(date --iso-8601=seconds)"
  grep --extended-regexp '\''^(AnonPages|MemAvailable|SwapFree|SwapTotal|MemTotal):'\'' /proc/meminfo | tr '\''\n'\'' '\'' '\''
  printf '\''\n'\''
  sleep 5
done
echo "sampler-stopped $(date --iso-8601=seconds)"' > /mnt/shared/step-21-guest-memory.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-guest-memory.log
