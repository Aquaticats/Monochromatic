. /tmp/state-setup.sh
# State C: the second moment has happened.  networkmanager and wpa_supplicant are removed, the copied
# package files are all the way back has, iwd is enabled, and no interface carries a route.
un_radio
no_link
systemctl unmask iwd.service >/dev/null 2>&1
systemctl enable iwd.service iwd-wait-online.service >/dev/null 2>&1
systemctl enable iwd-alone-way-back.timer >/dev/null 2>&1
install -d -m 0755 /var/cache/iwd-alone-way-back
install -d -m 0755 /var/cache/empty-cache
cp /var/cache/pacman/pkg/networkmanager-*.pkg.tar.zst /var/cache/iwd-alone-way-back/
cp /var/cache/pacman/pkg/wpa_supplicant-*.pkg.tar.zst /var/cache/iwd-alone-way-back/
echo "=== the two copied package files:"; ls -l /var/cache/iwd-alone-way-back | tail -2
echo "=== removing the two packages, as the second moment does"
systemctl disable --now NetworkManager.service >/dev/null 2>&1
pacman --remove --noconfirm --nodeps networkmanager wpa_supplicant >/tmp/remove.log 2>&1
echo "remove rc=$?: $(tail -1 /tmp/remove.log)"
sleep 2
systemctl mask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
echo "--- no default route: $(ip -4 route show default | wc -l); NetworkManager: $(command -v NetworkManager || echo absent); wpa_supplicant: $(command -v wpa_supplicant || echo absent)"
echo "=== the control: networkmanager alone, with the supplicant neither installed nor in a cache to hand"
pacman --upgrade --noconfirm --cachedir /var/cache/empty-cache /var/cache/iwd-alone-way-back/networkmanager-*.pkg.tar.zst >/tmp/control.log 2>&1
echo "control rc=$?"; grep -i 'error\|unable\|cannot\|failed' /tmp/control.log | head -4
echo "NetworkManager after the control: $(command -v NetworkManager || echo absent)"
rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted
echo "=== State C, before"; show_state
M=$(date '+%Y-%m-%d %H:%M:%S')
systemctl start iwd-alone-way-back.service; echo "rc=$?"
echo "=== State C, after"; show_state
echo "--- installed now: $(pacman --query networkmanager wpa_supplicant 2>&1 | tr '\n' ' ')"
journalctl --unit=iwd-alone-way-back.service --output=cat --no-hostname --since "$M"
