. /tmp/state-setup.sh
# State B: the switch's masks are applied, iwd alone brought no IPv4 route, the packages are installed.
switch_masks
fake_radio 0
no_route
echo "=== State B, before"; show_state
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
systemctl show --property=Result --value iwd-alone-way-back.service
un_radio
echo "=== State B, after"; show_state
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
