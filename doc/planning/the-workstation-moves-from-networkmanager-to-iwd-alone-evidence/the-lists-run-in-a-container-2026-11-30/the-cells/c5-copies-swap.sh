#!/bin/sh
# /root/cells/c5-copies-swap.sh
# The refresh's replacement of the copies folder, and what an interruption in it leaves.  Two arms:
#
#   gap      the two renames the fifth draft used, in the order it used them, with a SIGKILL between them,
#            which is the state the read calls M made by the design's own script: no folder where the way back
#            reads.  Then the design's own repair: the refresh's own first step puts the set back.
#   exchange the final text's single rename, traced, which shows one renameat2 of the two folders and no
#            moment in which the folder the way back reads does not exist, and what the folder holds after it.
set -eu

design=/root/iwd-alone
files=/root/iwd-alone-files
copies=/var/cache/iwd-alone-way-back

sh /root/cells/00-reset.sh >/dev/null
install -d -m 0755 "$design"
cp "$files"/* "$design"/
sh "$design"/the-copies | tail --lines=3
printf 'the copies hold %s package files before the arms\n' "$(find "$copies" -name '*.pkg.tar.zst' | wc --lines)"

echo
echo "=== arm gap: the fifth draft's two renames, with a kill between them"
echo "--- the stager: it renames the folder aside, writes a marker, and sleeps where a power cut could land"
cat >/root/cells/the-gap-stager.sh <<'STAGER'
#!/bin/sh
set -eu
install -d -m 0755 /var/cache/iwd-alone-way-back.building
printf 'a new set that was being built beside the folder the way back reads\n' \
	>/var/cache/iwd-alone-way-back.building/a-marker
mv /var/cache/iwd-alone-way-back /var/cache/iwd-alone-way-back.gone
# Here is where the fifth draft's second `mv` runs, and where a kill, a poweroff straight after
# `pacman -Syu && poweroff`, or a power loss leaves the machine.
printf 'between the two renames\n' >/root/cells/between-the-two-renames
sleep 60
mv /var/cache/iwd-alone-way-back.building /var/cache/iwd-alone-way-back
STAGER
chmod 0755 /root/cells/the-gap-stager.sh
/root/cells/the-gap-stager.sh &
stager=$!
waited=0
while [ ! -e /root/cells/between-the-two-renames ]; do
	sleep 1
	waited=$(( waited + 1 ))
	[ "$waited" -lt 30 ] || { echo "the stager never reached the gap" >&2; exit 1; }
done
kill -KILL "$stager"
wait "$stager" 2>/dev/null || true
printf 'the stager was killed in the gap\n'
printf 'the folder the way back reads: %s\n' \
	"$([ -e "$copies" ] && echo present || echo MISSING)"
printf 'what is beside it: %s\n' "$(find /var/cache -maxdepth 1 -mindepth 1 -name 'iwd-alone-way-back.*' -printf '%f\n' 2>/dev/null | tr '\n' ' ')"
echo "--- the old set is in the folder the refresh moved it to, and the new one in the other:"
find /var/cache/iwd-alone-way-back.gone -maxdepth 1 -mindepth 1 -printf '%f\n' | head --lines=3
ls /var/cache/iwd-alone-way-back.building
echo
echo "--- the repair, which is the refresh's own first step now"
set +e
sh -c '
	copies=/var/cache/iwd-alone-way-back
	if [ ! -e "$copies" ] && [ -e /var/cache/iwd-alone-way-back.gone ]; then
		mv /var/cache/iwd-alone-way-back.gone "$copies" &&
			echo "the copies folder was missing, and the set an earlier refresh had moved aside is back in its place"
	fi'
set -e
printf 'the folder the way back reads: %s, holding %s package files\n' \
	"$([ -e "$copies" ] && echo present || echo MISSING)" \
	"$(find "$copies" -name '*.pkg.tar.zst' 2>/dev/null | wc --lines)"
echo "--- and the way back's own first step, run over the same kind of state once more:"
mv "$copies" /var/cache/iwd-alone-way-back.gone
printf 'the folder the way back reads: %s\n' "$([ -e "$copies" ] && echo present || echo MISSING)"
install -D -m 0755 "$design"/way-back /usr/local/lib/iwd-alone/way-back
sh /usr/local/lib/iwd-alone/way-back --packages-only || true
printf 'the folder the way back reads: %s, holding %s package files\n' \
	"$([ -e "$copies" ] && echo present || echo MISSING)" \
	"$(find "$copies" -name '*.pkg.tar.zst' 2>/dev/null | wc --lines)"

echo
echo "=== arm exchange: the final text's single rename"
rm -rf /var/cache/iwd-alone-way-back.building /var/cache/iwd-alone-way-back.gone /root/cells/between-the-two-renames
install -d -m 0755 /var/cache/iwd-alone-way-back.building
printf 'the new set\n' >/var/cache/iwd-alone-way-back.building/a-marker
printf 'before the exchange: the folder holds %s, and .building holds %s\n' \
	"$(find "$copies" -maxdepth 1 -mindepth 1 | wc --lines) files" "$(find /var/cache/iwd-alone-way-back.building -maxdepth 1 -mindepth 1 | wc --lines) file"
set +e
strace --trace=renameat2 --output=/root/cells/the-exchange.strace mv --exchange --no-target-directory \
	/var/cache/iwd-alone-way-back.building "$copies"
rc=$?
set -e
echo "mv --exchange answered $rc, and what it did to the kernel was:"
grep --extended-regexp 'rename' /root/cells/the-exchange.strace || echo "  no renameat2 line, which this arm would have to explain"
printf 'after the exchange: the folder the way back reads holds %s, and .building holds %s\n' \
	"$(find "$copies" -maxdepth 1 -mindepth 1 | wc --lines) file" "$(find /var/cache/iwd-alone-way-back.building -maxdepth 1 -mindepth 1 | wc --lines) files"
printf 'the folder the way back reads: %s\n' "$([ -e "$copies" ] && echo present || echo MISSING)"
