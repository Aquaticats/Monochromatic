#!/bin/sh
# The state, in the words of the table in the design: which packages are installed, what form each unit
# is in, which are enabled, whether a daemon runs, whether the guard is armed, and whether the link is up.
nm=$(pacman --query networkmanager 2>/dev/null | cut -d' ' -f2)
ws=$(pacman --query wpa_supplicant 2>/dev/null | cut -d' ' -f2)
iw=$(pacman --query iwd 2>/dev/null | cut -d' ' -f2)
printf 'packages: networkmanager=%s wpa_supplicant=%s iwd=%s\n' "${nm:-absent}" "${ws:-absent}" "${iw:-absent}"
printf 'NetworkManager.service: %s / %s\n' \
	"$(systemctl is-enabled NetworkManager.service 2>&1)" "$(systemctl is-active NetworkManager.service 2>&1)"
printf 'NetworkManager-wait-online.service: %s\n' "$(systemctl is-enabled NetworkManager-wait-online.service 2>&1)"
printf 'NetworkManager-dispatcher.service: %s\n' "$(systemctl is-enabled NetworkManager-dispatcher.service 2>&1)"
printf 'iwd.service: %s / %s; enable link %s; runtime mask %s\n' \
	"$(systemctl is-enabled iwd.service 2>&1)" "$(systemctl is-active iwd.service 2>&1)" \
	"$([ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] && echo present || echo absent)" \
	"$([ -L /run/systemd/system/iwd.service ] && echo present || echo absent)"
printf 'iwd-wait-online.service: %s / %s\n' \
	"$(systemctl is-enabled iwd-wait-online.service 2>&1)" "$(systemctl is-active iwd-wait-online.service 2>&1)"
printf 'iwd-alone-way-back.timer: %s / %s\n' \
	"$(systemctl is-enabled iwd-alone-way-back.timer 2>&1)" "$(systemctl is-active iwd-alone-way-back.timer 2>&1)"
printf 'guard: boots-judged=%s reverted=%s progress=%s\n' \
	"$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)" \
	"$(cat /var/lib/iwd-alone/reverted 2>/dev/null || echo absent)" \
	"$([ -e /var/lib/iwd-alone/way-back-in-progress ] && echo present || echo absent)"
printf 'link: wlan0 carrier=%s ipv4-default-routes-on-wlan0=%s\n' \
	"$(cat /sys/class/net/wlan0/carrier 2>/dev/null || echo no-device)" \
	"$(ip -4 route show default dev wlan0 2>/dev/null | wc --lines)"
printf 'files: main.conf=%s iwd-network-files=%s resolv.conf-is-link=%s copies=%s\n' \
	"$([ -e /etc/iwd/main.conf ] && echo present || echo absent)" \
	"$(find /var/lib/iwd -maxdepth 1 -name '*.psk' 2>/dev/null | wc --lines)" \
	"$([ -L /etc/resolv.conf ] && echo yes || echo no)" \
	"$(find /var/cache/iwd-alone-way-back -maxdepth 1 -name '*.pkg.tar.zst' 2>/dev/null | wc --lines)"
