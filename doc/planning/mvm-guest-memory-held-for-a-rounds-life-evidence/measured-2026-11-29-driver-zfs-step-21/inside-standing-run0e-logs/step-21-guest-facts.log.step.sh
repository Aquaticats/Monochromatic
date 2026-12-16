test "$(hostname)" = mvm-yq-ins-r2-0939 || { echo "DONE=1" >> /mnt/shared/step-21-guest-facts.log; exit 1; }
sudo --non-interactive -- timeout 340 sh -ec 'set -eu
echo "hostname=$(hostname)"
. /etc/os-release
echo "release=$PRETTY_NAME"
echo "kernel=$(uname --kernel-release)"
echo "vcpus=$(nproc)"
grep --extended-regexp "^(MemTotal|SwapTotal):" /proc/meminfo
LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin zfs version || echo '\''openzfs=none'\''
df --human-readable / | tail --lines=1' > /mnt/shared/step-21-guest-facts.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-guest-facts.log
