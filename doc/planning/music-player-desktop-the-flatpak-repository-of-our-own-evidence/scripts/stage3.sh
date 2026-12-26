#!/bin/bash
set -euxo pipefail
run_con() {
  sudo --non-interactive --user=consumer --set-home -- env HOME=/home/consumer XDG_RUNTIME_DIR=/home/consumer/runtime XDG_DATA_HOME=/home/consumer/.local/share XDG_CACHE_HOME=/home/consumer/.cache XDG_CONFIG_HOME=/home/consumer/.config "$@"
}
mkdir -p /home/consumer/.local/share /home/consumer/.cache /home/consumer/.config /home/consumer/runtime
chmod 700 /home/consumer/runtime
chown -R consumer:consumer /home/consumer
rotate_log() {
  name="$1"
  if [ -f /var/log/nginx/flatpak.access.log ]; then
    mv /var/log/nginx/flatpak.access.log "/root/report/$name"
  fi
  nginx -s reopen
  sleep 0.5
}

rotate_log setup-log.access.log
run_con flatpak remote-add --user --if-not-exists music-player http://127.0.0.1:8080/music-player.flatpakrepo > /root/report/remote-add-v1.out 2>&1
rotate_log remote-add-v1.access.log
run_con flatpak remotes --user --show-disabled --columns=name,url,options > /root/report/remotes-v1.out 2>&1 || true

rotate_log install-v1.access.log
set +e
run_con flatpak install --user --noninteractive music-player dev.monochromatic.musicplayer > /root/report/install-v1.out 2>&1
INSTALL_STATUS=$?
set -e
echo "install_status=$INSTALL_STATUS" > /root/report/install-v1.status
rotate_log run-v1.access.log
if [ "$INSTALL_STATUS" -eq 0 ]; then
  run_con flatpak run --user dev.monochromatic.musicplayer --version > /root/report/run-v1-version.out 2>&1 || true
  run_con flatpak info --user dev.monochromatic.musicplayer > /root/report/info-v1.out 2>&1 || true
  run_con flatpak list --user > /root/report/list-v1.out 2>&1 || true
  run_con flatpak remotes --user --show-disabled --columns=name,url,options > /root/report/remotes-v1-after.out 2>&1 || true
fi
echo stage3-done status=$INSTALL_STATUS
