#!/bin/sh
# Wait for this boot's guard run to finish, then print what it did.  The timer fires half a minute after
# the boot; a run that has to judge the link waits its own 90 s bound before it acts.
set -u
# `Result` is "success" even for a unit that has never run, so the answer that it has run at this boot is
# an invocation id, which /run loses at every boot.
i=0
while [ "$i" -lt 400 ]; do
	invocation=$(systemctl show --property=InvocationID --value iwd-alone-way-back.service 2>/dev/null)
	active=$(systemctl is-active iwd-alone-way-back.service 2>/dev/null)
	if [ -n "$invocation" ] && [ "$active" != active ] && [ "$active" != activating ]; then
		break
	fi
	sleep 1
	i=$((i + 1))
done
result=$(systemctl show --property=Result --value iwd-alone-way-back.service 2>/dev/null)
echo "--- the guard's unit: result=$result, active=$(systemctl is-active iwd-alone-way-back.service 2>/dev/null), after $i s"
journalctl --unit=iwd-alone-way-back.service --boot --output=cat --no-hostname --lines=40
