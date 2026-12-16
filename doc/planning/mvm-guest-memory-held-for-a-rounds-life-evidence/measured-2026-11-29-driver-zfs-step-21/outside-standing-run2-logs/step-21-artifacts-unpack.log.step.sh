test "$(hostname)" = mvm-yq-out-r2-0652 || { echo "DONE=1" >> /mnt/shared/step-21-artifacts-unpack.log; exit 1; }
sudo --non-interactive -- timeout 540 sh -ec 'set -eu
test -f /mnt/shared/artifacts.tar.gz
cd /opt/step21-arms
tar --extract --gzip --file /mnt/shared/artifacts.tar.gz
find . -maxdepth 6 -name native_binary-\* -type f -print
find . -maxdepth 4 -name monochromatic-git-policy-cli -type f -print' > /mnt/shared/step-21-artifacts-unpack.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-artifacts-unpack.log
