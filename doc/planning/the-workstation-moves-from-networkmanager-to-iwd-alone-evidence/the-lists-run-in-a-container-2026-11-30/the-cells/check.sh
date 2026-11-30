#!/bin/sh
# Has the switch's list reached the named step?  Used to kill the list at a point, which is what a power
# cut does to it.
case $1 in
timer-enabled) [ "$(systemctl is-enabled iwd-alone-way-back.timer 2>&1)" = enabled ] ;;
timer-armed-and-nothing-masked-yet)
	[ "$(systemctl is-enabled iwd-alone-way-back.timer 2>&1)" = enabled ] &&
		[ "$(systemctl is-enabled NetworkManager.service 2>&1)" != masked ]
	;;
nm-masked) [ "$(systemctl is-enabled NetworkManager.service 2>&1)" = masked ] ;;
nm-masked-all)
	[ "$(systemctl is-enabled NetworkManager.service 2>&1)" = masked ] &&
		[ "$(systemctl is-enabled NetworkManager-wait-online.service 2>&1)" = masked ] &&
		[ "$(systemctl is-enabled NetworkManager-dispatcher.service 2>&1)" = masked ]
	;;
iwd-enabled) [ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] ;;
runtime-mask) [ -L /run/systemd/system/iwd.service ] ;;
iwd-file) [ -n "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' -print -quit 2>/dev/null)" ] ;;
main-conf) [ -e /etc/iwd/main.conf ] ;;
*)
	echo "check: $1 is not a condition this script knows" >&2
	exit 2
	;;
esac
