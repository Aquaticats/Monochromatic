. /tmp/state-setup.sh
# State G: the second moment has happened and the copied package files are gone (or could not be
# written).  The way back cannot reinstall NetworkManager, so it must leave iwd alone.
un_radio
no_link
systemctl unmask iwd.service >/dev/null 2>&1
systemctl enable iwd.service iwd-wait-online.service >/dev/null 2>&1
systemctl enable iwd-alone-way-back.timer >/dev/null 2>&1
systemctl disable --now NetworkManager.service >/dev/null 2>&1
pacman --remove --noconfirm --nodeps networkmanager wpa_supplicant >/tmp/remove.log 2>&1
echo "remove rc=$?: $(tail -1 /tmp/remove.log)"
rm /var/cache/iwd-alone-way-back/*
systemctl mask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted
echo "--- copies left: $(ls /var/cache/iwd-alone-way-back | wc -l); NetworkManager: $(command -v NetworkManager || echo absent)"
echo "=== State G, before"; show_state
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
systemctl show --property=Result --value iwd-alone-way-back.service
echo "=== State G, after"; show_state
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
