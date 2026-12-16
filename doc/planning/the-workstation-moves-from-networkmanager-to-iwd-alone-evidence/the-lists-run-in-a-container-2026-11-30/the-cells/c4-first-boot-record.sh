#!/bin/sh
# /root/cells/c4-first-boot-record.sh
# The guard's first-boot record: the fourth gate read's Fix 1 as a run.
#
# The finding was that the record was written on the second boot the guard judged and never on a failed
# first one, because the script tested `[ "$judged" -eq 1 ]` after incrementing the counter, so on the first
# judged boot it read 0, and a first boot that fails is never judged again (the way back masks iwd).
#
# Two arms, each starting from the state the switch's own boot leaves (state C or D):
#   1. the first boot brings the link: the record is written, and the second boot does not overwrite it;
#   2. the first boot brings nothing: the guard waits its bound, acts, and has already written the record.
set -u

design=/root/iwd-alone
fixtures=/usr/local/lib/iwd-alone-fixtures

install -d -m 0755 /etc/iwd-alone-fixtures

# The design's three unit files, where the switch puts them, so the states here are the machine's states.
install -D -m 0644 "$design"/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
install -D -m 0644 "$design"/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 "$design"/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload

printf '%s\n' 1 >/etc/iwd-alone-fixtures/carrier
printf '%s\n' 1 >/etc/iwd-alone-fixtures/route
printf '%s\n' up >/etc/iwd-alone-fixtures/ethernet
sh "$fixtures"/wireless-device
printf 'the device: %s\n' "$(ip -4 route show default)"

state_c() {
	systemctl unmask iwd.service iwd-wait-online.service 2>/dev/null || true
	systemctl mask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service >/dev/null
	systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer >/dev/null 2>&1
	rm -f /var/lib/iwd-alone/boots-judged
	rm -f /var/lib/iwd-alone/first-boot
	install -d -m 0700 /var/lib/iwd-alone
}

echo "=== arm 1: the first boot the guard judges brings the link"
state_c
printf 'before: boots-judged %s, first-boot %s\n' \
	"$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)" \
	"$([ -e /var/lib/iwd-alone/first-boot ] && echo present || echo absent)"
sh "$design"/way-back
echo "the way back answered $?"
printf 'after the first judged boot: boots-judged %s, first-boot %s\n' \
	"$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)" \
	"$([ -e /var/lib/iwd-alone/first-boot ] && echo present || echo absent)"
echo "the record:"
cat /var/lib/iwd-alone/first-boot 2>&1 || true
first=$(sed -n 's/^recorded //p' /var/lib/iwd-alone/first-boot 2>/dev/null)

# The first of the two changed nothing, so this second one is still the switch's own boot.
sleep 1
echo
echo "the second boot the guard judges, by hand and from the same state:"

sh "$design"/way-back
echo "the way back answered $?"
printf 'after the second judged boot: boots-judged %s; the record still reads recorded %s\n' \
	"$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)" \
	"$(sed -n 's/^recorded //p' /var/lib/iwd-alone/first-boot 2>/dev/null)"
printf 'the second boot left the record as the first wrote it: %s\n' \
	"$([ "$first" = "$(sed -n 's/^recorded //p' /var/lib/iwd-alone/first-boot 2>/dev/null)" ] &&
		echo yes || echo no)"

echo
echo "=== arm 2: the first boot the guard judges brings nothing, which is the case the finding named"
state_c
printf '%s\n' 0 >/etc/iwd-alone-fixtures/carrier
printf '%s\n' 0 >/etc/iwd-alone-fixtures/route
sh "$fixtures"/wireless-device
# The fixture adds a route when it is asked to and never takes one away, and arm 1 left one behind.
ip route flush default dev wlan0
printf 'the device: %s\n' "$(ip -4 route show default dev wlan0 || echo 'no default route on wlan0')"
printf 'before: first-boot %s\n' \
	"$([ -e /var/lib/iwd-alone/first-boot ] && echo present || echo absent)"
echo "the guard waits its 90 s bound and then acts, which is what a failed first boot does:"
sh "$design"/way-back
echo "the way back answered $?"
printf 'after it: boots-judged %s, first-boot %s\n' \
	"$(cat /var/lib/iwd-alone/boots-judged 2>/dev/null || echo absent)" \
	"$([ -e /var/lib/iwd-alone/first-boot ] && echo present || echo absent)"
echo "the record a failed first boot leaves:"
cat /var/lib/iwd-alone/first-boot 2>&1 || true
printf 'iwd.service after the way back: %s\n' "$(systemctl is-enabled iwd.service 2>&1)"
printf 'the next boot judges nothing, because iwd is masked: the record above is the only one there is\n'
