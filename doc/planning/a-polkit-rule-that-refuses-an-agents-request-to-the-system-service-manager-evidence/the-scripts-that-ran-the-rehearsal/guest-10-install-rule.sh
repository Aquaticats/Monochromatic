#!/bin/bash
# variant: none | page | mended
set -u
v=${1:-none}
install -d -m 0755 /usr/local/libexec
rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
rm -f /usr/local/libexec/an-agent-run-asked-polkit
install -m 0755 /var/tmp/za/spy.sh /usr/local/libexec/za-spy 2>/dev/null || true
case "$v" in
  page)
    helper=/var/tmp/za/helper-as-the-page-states-it.sh
    rule=/var/tmp/za/rule-as-the-page-states-it.js
    ;;
  mended)
    helper=/var/tmp/za/helper-mended.sh
    rule=/var/tmp/za/rule-mended.js
    ;;
  spy)
    helper=
    rule=/var/tmp/za/rule-spy.js
    ;;
esac
case "$v" in
  page|mended)
    install -m 0755 "$helper" /usr/local/libexec/an-agent-run-asked-polkit
    install -m 0644 "$rule" /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
    ;;
  spy)
    install -m 0644 "$rule" /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
    ;;
  none) ;;
  *) echo "unknown variant $v"; exit 2 ;;
esac
sleep 1
{
  echo "INSTALL variant=$v at=$(date --iso-8601=seconds)"
  ls -l /usr/local/libexec/ 2>&1
  ls -l /etc/polkit-1/rules.d/ 2>&1
  sha256sum /var/tmp/za/helper-*.sh /var/tmp/za/rule-*.js 2>&1
} | tee /var/tmp/za/results/install.log
