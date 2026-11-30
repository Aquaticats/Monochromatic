. /tmp/state-setup.sh
# State H: iwd brought no route and NetworkManager cannot start, so the way back must put iwd back.
install -d -m 0755 /usr/local/lib/iwd-alone
install -D -m 0755 /tmp/way-back /usr/local/lib/iwd-alone/way-back
install -D -m 0644 /tmp/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 /tmp/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
install -D -m 0644 /tmp/main.conf /etc/iwd/main.conf
install -D -m 0644 /tmp/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
install -D -m 0755 /tmp/wait-online /usr/local/lib/iwd-alone/wait-online
# NetworkManager's own unit, replaced by one whose program exits at once, is the state "NetworkManager
# cannot start" as the way back would meet it: the unit is there, the daemon is not.
install -D -m 0644 /usr/lib/systemd/system/NetworkManager.service /etc/systemd/system/NetworkManager.service
sed -i 's|^ExecStart=.*|ExecStart=/bin/false|' /etc/systemd/system/NetworkManager.service
systemctl daemon-reload
switch_masks
un_radio
no_link
echo "=== State H, before"; show_state
echo "--- NetworkManager's unit now runs: $(systemctl cat NetworkManager.service | sed -n 's/^ExecStart=//p')"
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
systemctl show --property=Result --value iwd-alone-way-back.service
echo "=== State H, after"; show_state
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
