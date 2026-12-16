# Finding 1, settled by a run: what systemctl mask does to each kind of unit file.
set -u
echo "# systemd version"; systemctl --version | head -1
echo "# the design's own unit, installed exactly as the switch installs it"
install -D -m 0644 /tmp/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
ls -l /etc/systemd/system/iwd-wait-online.service
echo
echo "# control 1: a unit no file provides"
systemctl mask no-such-unit-here.service; echo "exit status: $?"
systemctl unmask no-such-unit-here.service >/dev/null 2>&1
echo
echo "# control 2: a unit whose file is in /usr/lib/systemd/system"
install -D -m 0644 /tmp/iwd-wait-online.service /usr/lib/systemd/system/probe-lib-unit.service
systemctl mask probe-lib-unit.service; echo "exit status: $?"
systemctl unmask probe-lib-unit.service >/dev/null 2>&1
echo
echo "# the test: the design's own regular file under /etc/systemd/system"
systemctl mask iwd-wait-online.service; echo "exit status: $?"
echo
echo "# the same with --force"
systemctl mask --force iwd-wait-online.service; echo "exit status: $?"
echo
echo "# what the way back uses instead: disable, and a runtime mask"
systemctl is-enabled iwd-wait-online.service; echo "(is-enabled exit status: $?)"
systemctl mask --runtime --force iwd-wait-online.service; echo "runtime mask exit status: $?"
ls -l /run/systemd/system/iwd-wait-online.service
systemctl unmask --runtime iwd-wait-online.service >/dev/null 2>&1
