test "$(hostname)" = mvm-yq-b16-r2-1205 || { echo "DONE=1" >> /mnt/shared/step-21-pool.log; exit 1; }
sudo --non-interactive -- timeout 240 sh -ec 'set -eu
export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin
mkdir --parents /home/step21-fixture
mkdir --parents /root/step21-checkout
if ! zpool list -H -o name zfsstep21 > /dev/null 2>&1; then truncate --size 4G /home/step21-fixture/pool.img; zpool create -f -O mountpoint=none zfsstep21 /home/step21-fixture/pool.img; fi
zpool list -H -o name,size zfsstep21' > /mnt/shared/step-21-pool.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-pool.log
