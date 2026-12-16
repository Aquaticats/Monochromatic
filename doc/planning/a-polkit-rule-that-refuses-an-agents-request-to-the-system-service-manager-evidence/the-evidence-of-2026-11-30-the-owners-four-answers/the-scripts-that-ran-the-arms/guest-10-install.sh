#!/bin/bash
# Places or removes the three files in the guest's own /etc and /usr/local/libexec,
# and says what stands afterwards.
# usage: guest-10-install.sh shipped|counting|slow|shipped-helper-again|no-helper|no-rule|status
set -u
mode=${1:?the mode}
rule=/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
helper=/usr/local/libexec/an-agent-run-asked-polkit
echo "INSTALL mode=$mode at=$(date --iso-8601=seconds)"
case "$mode" in
  shipped)
    install -d -m 0755 /usr/local/libexec
    install -m 0755 -o root -g root /var/tmp/zp/helper-shipped.sh /usr/local/libexec/an-agent-run-asked-polkit.new
    mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
    install -m 0640 -o root -g polkitd /var/tmp/zp/rule-shipped.rules /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new
    mv --no-target-directory /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
    ;;
  shipped-helper-again)
    install -m 0755 -o root -g root /var/tmp/zp/helper-shipped.sh /usr/local/libexec/an-agent-run-asked-polkit.new
    mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  counting)
    install -m 0755 -o root -g root /var/tmp/zp/helper-counting.sh /usr/local/libexec/an-agent-run-asked-polkit.new
    mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  early-run-slow)
    install -m 0755 -o root -g root /var/tmp/zp/helper-early-run-slow.sh /usr/local/libexec/an-agent-run-asked-polkit.new
    mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  slow-counting)
    install -m 0755 -o root -g root /var/tmp/zp/helper-slow-counting.sh /usr/local/libexec/an-agent-run-asked-polkit.new
    mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  slow)
    install -m 0755 -o root -g root /var/tmp/zp/helper-slow.sh /usr/local/libexec/an-agent-run-asked-polkit.new
    mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  no-helper)
    rm -f /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  no-rule)
    rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
    ;;
  status) : ;;
  *)
    echo "unknown mode $mode"
    exit 2
    ;;
esac
sleep 1
echo "INSTALL standing rule=$(ls -l "$rule" 2>&1) helper=$(ls -l "$helper" 2>&1)"
echo "INSTALL hashes $(sha256sum /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules 2>&1) $(sha256sum /usr/local/libexec/an-agent-run-asked-polkit 2>&1)"
