test "$(hostname)" = mvm-yq-ins-r2-1400 || { echo "DONE=1" >> /mnt/shared/step-21-arms-step.log; exit 1; }
sudo --non-interactive -- timeout 3540 sh -ec 'set -eu
export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin
export CLI_GIT_ZFS_STEP21_GUEST=mvm-yq-ins-r2-1400
export CLI_GIT_ZFS_STEP21_POOL=zfsstep21
export CLI_GIT_ZFS_STEP21_SBIN=/opt/openzfs-2.4.4/sbin
export CLI_GIT_ZFS_STEP21_ROOT=/root/step21-checkout
cd /opt/step21-arms/package/git-policy/cli
if cargo nextest run --release --locked --test native_binary --no-capture --status-level all --filterset "test(the_step_21_guest_arms)" > /root/step-21-arms.log 2>&1; then status=0; else status=$?; fi
cp /root/step-21-arms.log /mnt/shared/step-21-arms.log || true
tail --lines=200 /root/step-21-arms.log
test "$status" = 0' > /mnt/shared/step-21-arms-step.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-arms-step.log
