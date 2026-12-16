. /tmp/state-setup.sh
# State A: the switch's masks are applied and iwd alone brought the link.
switch_masks
fake_radio 1
ip route replace default via 192.0.2.1 dev wlan0
echo "=== State A, before"; show_state
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
systemctl show --property=Result --value iwd-alone-way-back.service
echo "=== State A, after"; show_state
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
