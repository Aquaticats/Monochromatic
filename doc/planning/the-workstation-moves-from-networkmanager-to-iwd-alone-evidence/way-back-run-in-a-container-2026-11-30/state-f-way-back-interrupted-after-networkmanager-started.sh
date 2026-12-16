. /tmp/state-setup.sh
# State F: the way back was interrupted after it handed the radio over and before it wrote its marker.
# NetworkManager is up with a default route, iwd is disabled but not masked, the timer still enabled.
un_radio
fake_link
systemctl unmask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
systemctl enable --now NetworkManager.service NetworkManager-wait-online.service >/dev/null 2>&1
systemctl unmask iwd.service >/dev/null 2>&1
systemctl disable --now iwd.service >/dev/null 2>&1
systemctl enable iwd-wait-online.service iwd-alone-way-back.timer >/dev/null 2>&1
rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted
echo "=== State F, before"; show_state
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
echo "=== State F, after"; show_state
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
