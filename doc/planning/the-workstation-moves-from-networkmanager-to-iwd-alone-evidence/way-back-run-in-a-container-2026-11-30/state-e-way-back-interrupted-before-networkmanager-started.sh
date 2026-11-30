. /tmp/state-setup.sh
# State E: the way back was interrupted after it stopped iwd and before it started NetworkManager.
# iwd is disabled and stopped, NetworkManager is unmasked and enabled but not running, no marker.
un_radio
no_link
systemctl unmask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
systemctl disable --now NetworkManager.service >/dev/null 2>&1
systemctl enable NetworkManager.service NetworkManager-wait-online.service >/dev/null 2>&1
systemctl unmask iwd.service >/dev/null 2>&1
systemctl disable --now iwd.service >/dev/null 2>&1
systemctl enable iwd-wait-online.service iwd-alone-way-back.timer >/dev/null 2>&1
rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted
echo "=== State E, before"; show_state
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
echo "=== State E, after"; show_state
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
