#!/bin/bash
# Installs one rule that refuses exactly one action id for uid 1000, and nothing
# else, so a request's fate says which action id the login manager asked for.
# usage: guest-11-install-single-refusal.sh <action-id>|none
set -u
id=${1:?an action id, or none}
rm -f /etc/polkit-1/rules.d/09-za-single.rules
rm -f /etc/polkit-1/rules.d/09-za-log-probe.rules
rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
rm -f /usr/local/libexec/an-agent-run-asked-polkit
if [ "$id" != none ]; then
  cat > /etc/polkit-1/rules.d/09-za-single.rules <<RULES
polkit.addRule(function (action, subject) {
  if (subject.uid === 1000 && action.id === "$id") {
    return polkit.Result.NO;
  }
  return polkit.Result.NOT_HANDLED;
});
RULES
fi
sleep 1
ls -l /etc/polkit-1/rules.d/
