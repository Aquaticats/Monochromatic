#!/bin/sh
# The switch list, killed the moment it first reaches this point: the machine goes down mid-list,
# as a power cut would leave it, and nothing of the list runs after that.
set -u
sh /root/cells/00-reset.sh
echo "=== killed the moment the iwd.service enable link exists, after step 7"
sh /root/cells/kill-at.sh iwd-enabled
