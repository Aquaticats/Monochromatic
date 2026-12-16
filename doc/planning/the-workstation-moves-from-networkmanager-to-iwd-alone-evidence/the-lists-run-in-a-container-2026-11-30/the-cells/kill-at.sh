#!/bin/sh
# Run the design's own switch list and kill it the moment the named condition first holds.  SIGKILL, so
# nothing of the list runs after that point: this is the power cut, not a failure the list handles.
set -u
condition=$1
sh /root/iwd-alone/the-switch &
pid=$!
i=0
while [ "$i" -lt 900 ]; do
	if sh /root/cells/check.sh "$condition"; then
		kill -9 "$pid" 2>/dev/null
		echo "--- killed the switch's list the moment this first held: $condition"
		break
	fi
	sleep 0.2
	i=$((i + 1))
done
wait "$pid" 2>/dev/null
echo "--- state after the kill"
sh /root/cells/state.sh
