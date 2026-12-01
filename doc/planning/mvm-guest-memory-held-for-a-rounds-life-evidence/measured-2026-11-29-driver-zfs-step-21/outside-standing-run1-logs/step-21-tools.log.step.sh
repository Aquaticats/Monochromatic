test "$(hostname)" = mvm-yq-out-r1-0625 || { echo "DONE=1" >> /mnt/shared/step-21-tools.log; exit 1; }
sudo --non-interactive -- timeout 840 sh -ec 'set -eu
export DEBIAN_FRONTEND=noninteractive
timeout 600 sh -c '\''while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done'\''
if test ! -x /usr/bin/node; then apt-get --option Acquire::Retries=2 update > /root/step21-tools.log 2>&1; apt-get --option Acquire::Retries=2 --yes install nodejs npm >> /root/step21-tools.log 2>&1; fi
if test ! -x /usr/local/bin/pnpm; then npm install --global pnpm >> /root/step21-tools.log 2>&1; fi
/usr/bin/node --version
/usr/local/bin/pnpm --version
tail --lines=5 /root/step21-tools.log' > /mnt/shared/step-21-tools.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-tools.log
