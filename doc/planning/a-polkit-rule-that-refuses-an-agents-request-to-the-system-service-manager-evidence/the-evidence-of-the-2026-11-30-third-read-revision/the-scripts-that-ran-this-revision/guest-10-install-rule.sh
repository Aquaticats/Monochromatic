#!/bin/bash
# version: none | page | nohelper
#   none      remove the rule and the helper
#   page      install the helper and the rule exactly as the page carries them
#   nohelper  install the rule and remove the helper, so a spawn fails
set -u
v=${1:-none}
install -d -m 0755 /usr/local/libexec
rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
rm -f /usr/local/libexec/an-agent-run-asked-polkit
case "$v" in
  page|nohelper)
    install -m 0644 /var/tmp/zp/rule-as-the-page-carries-it.js.txt \
      /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
    ;;
esac
case "$v" in
  page)
    install -m 0755 /var/tmp/zp/helper-as-the-page-carries-it.sh \
      /usr/local/libexec/an-agent-run-asked-polkit
    ;;
  nohelper) ;;
  none) ;;
  *) echo "unknown version $v"; exit 2 ;;
esac
sleep 2
{
  echo "INSTALL version=$v at=$(date --iso-8601=seconds)"
  ls -l /usr/local/libexec/ 2>&1
  ls -l /etc/polkit-1/rules.d/ 2>&1
  sha256sum /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules \
    /usr/local/libexec/an-agent-run-asked-polkit 2>&1
  echo "--- polkitd's journal, since the install"
  journalctl --unit polkit --since "-1 minute" --no-hostname --output=cat --lines 20 2>&1
} | tee /var/tmp/zp/results/install-$v.log
