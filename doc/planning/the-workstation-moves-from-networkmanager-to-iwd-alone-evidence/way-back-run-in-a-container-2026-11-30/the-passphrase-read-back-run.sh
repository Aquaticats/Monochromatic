set -u
ls -l /usr/include/ell/settings.h
gcc -o /tmp/read-passphrase-back /tmp/read-passphrase-back.c -lell; echo "build rc=$?"
install -D -m 0755 /tmp/nmcli /usr/local/bin/nmcli
install -D -m 0755 /tmp/move-secret /usr/local/lib/iwd-alone/move-secret
rm -f /var/lib/iwd/probe-network.psk
echo "=== the mover, against the stand-in nmcli"
sh /usr/local/lib/iwd-alone/move-secret; echo "mover rc=$?"
echo "=== the file it wrote, byte for byte (the passphrase is a made-up probe value)"
cat -A /var/lib/iwd/probe-network.psk
ls -l /var/lib/iwd/probe-network.psk
echo "=== what iwd's own reader makes of it (ell 0.83, l_settings)"
/tmp/read-passphrase-back /var/lib/iwd/probe-network.psk
echo "expected hex: $(printf '%s' ' \probe\ path9' | od -An -tx1 | tr -d ' \n')"
echo "=== the control: the same passphrase written the way the first design's mover wrote it"
printf '[Security]\nPassphrase=%s\n' ' \probe\ path9' >/tmp/control.psk
cat -A /tmp/control.psk
/tmp/read-passphrase-back /tmp/control.psk
