#!/bin/sh
# the-rehearsal-inside-the-container.sh, run as root inside the rehearsal's container by
# the-first-rehearsal.sh.  It is not a file of the design: nothing here is installed on any machine, and no
# claim about this machine's card rests on it.
#
# What it builds:
#   - two network namespaces, `ap` and `station`, which is the topology iwd's own access-point tests use;
#   - one simulated radio in each, created through `mac80211_hwsim`'s generic netlink interface by iwd's own
#     `/usr/bin/hwsim --create`, which creates the radio in the namespace of the process that asks for it;
#   - iwd's access-point mode in `ap`, configured by a `.ap` file, with its own DHCPv4 server on a
#     documentation-range subnet;
#   - dnsmasq in `ap` on the access point's own interface, sending router advertisements for a
#     documentation-range IPv6 prefix and answering DHCPv6, with its DHCPv4 server off;
#   - iwd as a station in `station`, with a network file for the access point.
#
# The passphrase below is made up for this rehearsal and is not this machine's: the access point is a
# simulated one, and the page says the rehearsal cannot show the real one's SAE network.
set -eu

ap_ns=ap
station_ns=station
ssid=the-rehearsal-ap
passphrase=rehearsal-passphrase-1
ap_address=192.0.2.1
ipv6_prefix=2001:db8:1::/64

say() {
	printf '%s\n' "$*"
}

step=0
record() {
	step=$(( step + 1 ))
	say
	say "--- step $step: $*"
}

record "the container's own state"
uname --kernel-release
ip --brief link show
say "resolved: $(systemctl is-active systemd-resolved.service 2>&1)"

record "two namespaces, each with a loopback that is up"
ip netns add "$ap_ns"
ip netns add "$station_ns"
ip netns exec "$ap_ns" ip link set lo up
ip netns exec "$station_ns" ip link set lo up
ip netns list

record "one simulated radio in each namespace, made by iwd's own hwsim"
# The id each create prints is kept, because a radio made on the command line outlives the command:
# `HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` belongs to the D-Bus path and not to this one.
ap_created=$(ip netns exec "$ap_ns" hwsim --create --name rehearsal-ap)
station_created=$(ip netns exec "$station_ns" hwsim --create --name rehearsal-station)
say "ap: $ap_created"
say "station: $station_created"
ap_id=$(printf '%s\n' "$ap_created" | sed --quiet 's/.*id \([0-9][0-9]*\).*/\1/p')
station_id=$(printf '%s\n' "$station_created" | sed --quiet 's/.*id \([0-9][0-9]*\).*/\1/p')
[ -n "$ap_id" ] && [ -n "$station_id" ] || {
	say "no radio id was printed, so nothing can be destroyed by id; the module's own removal is the guarantee"
	ap_id=
	station_id=
}
ip netns exec "$ap_ns" ip --brief link show
ip netns exec "$station_ns" ip --brief link show

record "the wireless device each namespace got, found the way the design's scripts find it"
ap_device=
station_device=
for link in /sys/class/net/*; do
	[ -e "$link/phy80211" ] || continue
	say "a wireless device in the container's own namespace: ${link##*/}"
done
ap_device=$(ip netns exec "$ap_ns" sh -c 'for l in /sys/class/net/*; do [ -e "$l/phy80211" ] && echo "${l##*/}"; done')
station_device=$(ip netns exec "$station_ns" sh -c 'for l in /sys/class/net/*; do [ -e "$l/phy80211" ] && echo "${l##*/}"; done')
say "ap device: ${ap_device:-none}"
say "station device: ${station_device:-none}"
[ -n "$ap_device" ] && [ -n "$station_device" ] || {
	say "no radio appeared in one of the namespaces, which is the first open question this rehearsal was to answer"
	exit 0
}

record "iwd's access point, configured by a .ap file"
install -d -m 0700 /var/lib/iwd/ap
cat >"/var/lib/iwd/ap/$ssid.ap" <<AP
[General]
Enable=true

[IPv4]
Address=$ap_address
Netmask=255.255.255.0
Gateway=$ap_address
DNSList=$ap_address

[Security]
Passphrase=$passphrase
AP
ip netns exec "$ap_ns" iwd --version
ip netns exec "$ap_ns" iwd --nointeractive >/tmp/iwd-ap.log 2>&1 &
ap_pid=$!
sleep 10
say "the access point's iwd is $(kill -0 "$ap_pid" 2>/dev/null && echo running || echo not running), log:"
sed --quiet '1,40p' /tmp/iwd-ap.log || true
ip netns exec "$ap_ns" iwctl station "$ap_device" show || true

record "dnsmasq in the access point's namespace: router advertisements and DHCPv6, no DHCPv4"
cat >/tmp/dnsmasq.conf <<DNSMASQ
interface=$ap_device
bind-dynamic
dhcp-range=$ipv6_prefix:2001:db8:1::ff,64
dhcp-option=option6:dns-server,[2001:db8:1::1]
dhcp-option=option6:domain-search,rehearsal.invalid
enable-ra
ra-param=$ap_device,10,600
no-resolv
log-dhcp
DNSMASQ
ip netns exec "$ap_ns" dnsmasq --conf-file=/tmp/dnsmasq.conf --pid-file=/tmp/dnsmasq.pid
sleep 2
say "dnsmasq: $(kill -0 "$(cat /tmp/dnsmasq.pid)" 2>/dev/null && echo running || echo not running)"

record "iwd's station, with the network's file"
install -d -m 0700 /var/lib/iwd
cat >"/var/lib/iwd/$ssid.psk" <<NETWORK
[Security]
Passphrase=$passphrase
NETWORK
chmod 0600 "/var/lib/iwd/$ssid.psk"
ip netns exec "$station_ns" iwd --nointeractive >/tmp/iwd-station.log 2>&1 &
station_pid=$!
sleep 15
ip netns exec "$station_ns" iwctl station "$station_device" connect "$ssid" || true
sleep 20
say "the station's iwd is $(kill -0 "$station_pid" 2>/dev/null && echo running || echo not running)"
ip netns exec "$station_ns" iwctl station "$station_device" show || true

record "the checks the page lists"
say "the addresses on the station's device:"
ip netns exec "$station_ns" ip address show dev "$station_device" || true
say "the IPv4 default route through it:"
ip netns exec "$station_ns" ip -4 route show default dev "$station_device" || true
say "the IPv6 default route through it:"
ip netns exec "$station_ns" ip -6 route show default dev "$station_device" || true
say "the four /proc IPv6 settings ell writes:"
for setting in accept_ra disable_ipv6 addr_gen_mode optimistic_dad; do
	printf '%s %s\n' "$setting" "$(cat "/proc/sys/net/ipv6/conf/$station_device/$setting" 2>/dev/null || echo unreadable)"
done
say "what the resolver holds for the device:"
resolvectl status "$station_device" || true
say "a ping across the simulated radio, from the station to the access point:"
ip netns exec "$station_ns" ping -c 3 -W 2 "$ap_address" || true
say "a ping over IPv6, which is what the router advertisement is for:"
ip netns exec "$station_ns" ping -6 -c 3 -W 2 2001:db8:1::1 || true

record "the media access control change, which is what the access point and the router see"
say "the station device's address before iwd is asked to change it:"
ip netns exec "$station_ns" cat "/sys/class/net/$station_device/address" || true
say "the page does not change it here; the address question is answered by the design and not by this run"

record "the radios go, and the module's removal is the guarantee"
if [ -n "$ap_id" ]; then
	ip netns exec "$ap_ns" hwsim --destroy "$ap_id" || say "the access point's radio was not destroyed by id"
fi
if [ -n "$station_id" ]; then
	ip netns exec "$station_ns" hwsim --destroy "$station_id" || say "the station's radio was not destroyed by id"
fi
ip netns exec "$ap_ns" ip --brief link show
ip netns exec "$station_ns" ip --brief link show

step=$(( step + 1 ))
say
say "--- step $step: the rehearsal inside the container is over"
say "the radios are destroyed by id where an id was printed, and the session's own rmmod ends the module,"
say "the device named hwsim0, and anything a destroy by id missed."
