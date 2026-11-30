test "$(hostname)" = mvm-yq-out-r1-0520 || { echo "DONE=1" >> /mnt/shared/step-21-arms-step.log; exit 1; }
sudo --non-interactive -- timeout 3540 sh -ec 'set -eu
export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin
export CLI_GIT_ZFS_STEP21_GUEST=mvm-yq-out-r1-0520
export CLI_GIT_ZFS_STEP21_POOL=zfsstep21
export CLI_GIT_ZFS_STEP21_SBIN=/opt/openzfs-2.4.4/sbin
export CLI_GIT_ZFS_STEP21_ROOT=/root/step21-checkout
cd /opt/step21-arms/package/git-policy/cli
echo "binary=/opt/step21-arms/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/7922706ad1a59687/out/native_binary-7922706ad1a59687"
echo "binary-sha256=$(sha256sum '\''/opt/step21-arms/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/7922706ad1a59687/out/native_binary-7922706ad1a59687'\'' | cut --delimiter='\'' '\'' --fields=1)"
echo "cargo-on-path=$(command -v cargo || echo none)"
echo "arm-started $(date --iso-8601=seconds)"
status=0
'\''/opt/step21-arms/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/7922706ad1a59687/out/native_binary-7922706ad1a59687'\'' --nocapture --test-threads=1 --exact the_step_21_guest_arms > /root/step-21-arms.log 2>&1 || status=$?
echo "arm-ended $(date --iso-8601=seconds)"
cp /root/step-21-arms.log /mnt/shared/step-21-arms.log || true
tail --lines=200 /root/step-21-arms.log
test "$status" = 0' > /mnt/shared/step-21-arms-step.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-arms-step.log
