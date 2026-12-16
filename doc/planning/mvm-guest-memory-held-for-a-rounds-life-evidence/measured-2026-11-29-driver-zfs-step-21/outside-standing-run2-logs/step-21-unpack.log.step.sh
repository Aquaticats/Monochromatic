test "$(hostname)" = mvm-yq-out-r2-0652 || { echo "DONE=1" >> /mnt/shared/step-21-unpack.log; exit 1; }
sudo --non-interactive -- timeout 540 sh -ec 'set -eu
test -f /mnt/shared/subject.tar.gz
cp /mnt/shared/subject.tar.gz /root/subject.tar.gz
mkdir --parents /opt/step21-arms
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/step21-arms
ls /opt/step21-arms/package/git-policy/cli/Cargo.toml' > /mnt/shared/step-21-unpack.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-unpack.log
