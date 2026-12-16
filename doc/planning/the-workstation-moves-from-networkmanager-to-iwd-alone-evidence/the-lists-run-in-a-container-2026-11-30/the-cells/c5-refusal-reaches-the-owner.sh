#!/bin/sh
# /root/cells/c5-refusal-reaches-the-owner.sh
# How a refused dry run reaches the owner, in its final text: the refusal file is not emptied at the start of a
# run, the hook's own program prints it at the end of every later pacman transaction, and a refresh that ends
# ready empties it.  One run, four steps:
#
#   1. the copy step writes the set, and the five files go where the design puts them
#   2. the container's own link is taken down and one copy is taken out of the folder, so the refusal cannot be
#      mended inside the same run: the fetch fails, and the marker stays
#   3. a second refresh in the same state: the first refusal must still be in the file, which is what a file
#      emptied at the start of every run cannot show
#   4. a pacman transaction, at whose end the hook's own program prints the refusal in pacman's output
#   5. the link, the copy and the package cache put back, and one refresh that ends ready: the file is empty and
#      the hook's program has nothing to say
set -eu

design=/root/iwd-alone
files=/root/iwd-alone-files
copies=/var/cache/iwd-alone-way-back
state=/var/lib/iwd-alone

sh /root/cells/00-reset.sh >/dev/null
install -d -m 0755 "$design"
cp "$files"/* "$design"/
install -D -m 0755 "$design"/mark-copies /usr/local/lib/iwd-alone/mark-copies
install -D -m 0755 "$design"/refresh-copies /usr/local/lib/iwd-alone/refresh-copies
install -D -m 0644 "$design"/iwd-alone-copies.hook /etc/pacman.d/hooks/iwd-alone-copies.hook
install -D -m 0644 "$design"/iwd-alone-copies.path /etc/systemd/system/iwd-alone-copies.path
install -D -m 0644 "$design"/iwd-alone-copies.service /etc/systemd/system/iwd-alone-copies.service
systemctl daemon-reload

echo "=== 1. the copy step, and the five files where the design puts them"
sh "$design"/the-copies | tail --lines=4
printf 'the copies hold %s package files\n' "$(find "$copies" -name '*.pkg.tar.zst' | wc --lines)"
for file in /etc/pacman.d/hooks/iwd-alone-copies.hook /etc/systemd/system/iwd-alone-copies.path \
	/etc/systemd/system/iwd-alone-copies.service /usr/local/lib/iwd-alone/mark-copies \
	/usr/local/lib/iwd-alone/refresh-copies; do
	printf '  %s %s\n' "$(stat --format '%a' "$file")" "$file"
done
printf 'the copies-refused file exists before any refresh: %s\n' \
	"$([ -e "$state"/copies-refused ] && echo yes || echo no)"
printf 'the marker the path unit watches: %s\n' \
	"$([ -e "$state"/copies-wanted ] && echo present || echo absent)"

echo
echo "=== 2. the link down, one copy taken out of the folder, and its package file out of the cache"
name=$(head --lines=1 "$copies"/the-set)
printf 'the name this arm takes away (a name of the set, printed here because it is not a secret): %s\n' "$name"
copy=$(find "$copies" -maxdepth 1 -name "$name-*.pkg.tar.zst" | head --lines=1)
cached=/var/cache/pacman/pkg/$(basename "$copy")
printf 'its file in the folder: %s\n' "$(basename "$copy")"
printf 'its file in the package cache: %s\n' "$cached"
printf 'the cache still holds it, so it is taken out too: a fetch is what this arm needs to be impossible\n'
mv "$copy" /root/cells/the-copy-taken-out.bin
mv "$cached" /root/cells/the-cache-file-taken-out.bin
printf 'the container link before: %s\n' "$(ip -4 route show default | wc --lines) default route(s)"
ip link set dev eth0 down
printf 'the container link after: %s default route(s); a fetch now has nowhere to go\n' \
	"$(ip -4 route show default | wc --lines)"
# The marker the path unit watches is written by the hook, inside a transaction, so one transaction is run here
# for it: what the refresh does with the marker is the rest of this step.
printf '%s\n' "$name" | /usr/local/lib/iwd-alone/mark-copies
printf 'the marker after a transaction: %s\n' \
	"$([ -e "$state"/copies-wanted ] && echo present || echo absent)"
set +e
systemctl start iwd-alone-copies.service
echo "the refresh answered $?"
set -e
echo "--- the service's own words, from its journal:"
journalctl --unit=iwd-alone-copies.service --output=cat --no-hostname --lines=30
echo "--- the line a person reads:"
cat "$state"/copies-readiness
echo "--- the refusal file:"
cat "$state"/copies-refused
printf -- '--- the marker is still there for the next boot: %s\n' \
	"$([ -e "$state"/copies-wanted ] && echo present || echo absent)"

echo
echo "=== 3. a second refresh in the same state: the file is not emptied at the start of a run"
systemctl reset-failed iwd-alone-copies.service >/dev/null 2>&1 || true
set +e
systemctl start iwd-alone-copies.service
echo "the second refresh answered $?"
set -e
echo "--- the refusal file now holds $(grep --count . "$state"/copies-refused) refusals:"
cat "$state"/copies-refused

echo
echo "=== 4. a pacman transaction, at whose end the hook's program prints the refusal"
# A real transaction that needs no network: a package file of the set, reinstalled from the copies themselves,
# at the version it already has, so the machine's files and the folder both come out as they went in.  `--dbonly`
# is not used: it skips the post-transaction hooks, and the hook is what this step is about.
set +e
pacman --upgrade --noconfirm "$copies"/libnewt-*.pkg.tar.zst 2>&1 | tail --lines=22
set -e
echo "--- and the hook's own program, which is the part of that output that is this design's:"
printf 'libnewt\n' | /usr/local/lib/iwd-alone/mark-copies

echo
echo "=== 5. the link, the copy and the cache put back, and one refresh that ends ready"
ip link set dev eth0 up
mv /root/cells/the-cache-file-taken-out.bin "$cached"
mv /root/cells/the-copy-taken-out.bin "$copy"
printf 'the folder and the cache hold %s again\n' "$(basename "$copy")"
systemctl reset-failed iwd-alone-copies.service >/dev/null 2>&1 || true
set +e
systemctl start iwd-alone-copies.service
echo "the refresh answered $?"
set -e
echo "--- the line a person reads:"
cat "$state"/copies-readiness
printf 'the refusal file holds %s lines after a refresh that ended ready\n' \
	"$(grep --count . "$state"/copies-refused || true)"
echo "--- the hook's program, with nothing to say:"
printf 'libnewt\n' | /usr/local/lib/iwd-alone/mark-copies
printf -- '--- the folder the way back reads is whole: %s package files\n' \
	"$(find "$copies" -name '*.pkg.tar.zst' | wc --lines)"
