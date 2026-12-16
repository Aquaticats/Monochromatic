. /tmp/state-setup.sh
# State D: the switch was interrupted before its masks.  NetworkManager carries a link and iwd is
# enabled but nothing started it.
un_radio
fake_link
systemctl unmask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
systemctl enable --now NetworkManager.service NetworkManager-wait-online.service >/dev/null 2>&1
systemctl unmask iwd.service >/dev/null 2>&1
systemctl enable iwd.service iwd-wait-online.service >/dev/null 2>&1
systemctl enable iwd-alone-way-back.timer >/dev/null 2>&1
rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted
echo "=== State D, before"; show_state; echo "--- default routes on any device: $(ip -4 route show default | wc -l)"
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
echo "=== State D, after"; show_state; echo "--- default routes on any device: $(ip -4 route show default | wc -l)"
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
