#!/bin/sh
# Bring the wireless device's stand-in up or down inside the running container, without a boot: the
# fixture writes the carrier and the route, and this puts the same two things in place now.
case $1 in
up)
	ip route replace default via 192.0.2.1 dev wlan0
	printf '1\n' >/sys/class/net/wlan0/carrier
	;;
down)
	ip route flush dev wlan0 2>/dev/null || true
	printf '0\n' >/sys/class/net/wlan0/carrier
	;;
esac
ip -4 route show default dev wlan0 | wc --lines
