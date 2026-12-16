# The machine each state starts from is built here, with nothing assumed about the container's own
# interfaces beyond eth0 being the one that reaches the world.

# the wireless device the guard looks for, with the carrier the state says it has
fake_radio() {
	carrier=$1
	umount /sys/class/net 2>/dev/null || true
	ip link show wlan0 >/dev/null 2>&1 || ip link add dev probe0 type dummy
	ip link set dev probe0 name wlan0 2>/dev/null || true
	ip link set dev wlan0 up
	ip address replace 192.0.2.10/24 dev wlan0
	mount --types tmpfs tmpfs /sys/class/net
	mkdir --parents /sys/class/net/wlan0/phy80211
	printf '%s\n' "$carrier" >/sys/class/net/wlan0/carrier
}

no_route() {
	ip route flush dev wlan0 2>/dev/null || true
	ip -6 route flush dev wlan0 2>/dev/null || true
	ip link set dev wlan0 down 2>/dev/null || true
}

un_radio() {
	umount /sys/class/net 2>/dev/null || true
	ip link set dev wlan0 down 2>/dev/null || true
	ip link delete dev wlan0 2>/dev/null || true
}

switch_masks() {
	systemctl disable --now iwd-alone-way-back.timer >/dev/null 2>&1
	systemctl enable iwd-alone-way-back.timer >/dev/null 2>&1
	systemctl unmask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
	systemctl disable --now NetworkManager.service >/dev/null 2>&1
	systemctl unmask iwd.service >/dev/null 2>&1
	systemctl enable iwd.service iwd-wait-online.service >/dev/null 2>&1
	systemctl mask NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service >/dev/null 2>&1
	rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted
}

show_state() {
	echo "--- iwd: $(systemctl is-enabled iwd.service) / $(systemctl is-active iwd.service); NetworkManager: $(systemctl is-enabled NetworkManager.service) / $(systemctl is-active NetworkManager.service); iwd-wait-online: $(systemctl is-enabled iwd-wait-online.service); timer: $(systemctl is-enabled iwd-alone-way-back.timer)"
	echo "--- IPv4 default routes on wlan0: $(ip -4 route show default dev wlan0 2>/dev/null | wc -l); IPv6 default routes on wlan0: $(ip -6 route show default dev wlan0 2>/dev/null | wc -l); boots-judged: $(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent); marker: $(cat /var/lib/iwd-alone/reverted 2>/dev/null || echo absent)"
}

# A link under NetworkManager: a second dummy device with an address and a default route, standing in
# for the carrier NetworkManager would have.  Stated as a stand-in wherever the runs are reported.
fake_link() {
	ip link show eth9 >/dev/null 2>&1 || ip link add dev eth9 type dummy
	ip link set dev eth9 up
	ip address replace 192.0.2.20/24 dev eth9
	ip route replace default via 192.0.2.21 dev eth9
}

no_link() {
	ip route del default dev eth9 2>/dev/null || true
	ip link set dev eth9 down 2>/dev/null || true
}
