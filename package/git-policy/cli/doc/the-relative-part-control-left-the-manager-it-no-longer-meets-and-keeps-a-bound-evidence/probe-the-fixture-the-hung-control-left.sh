#!/bin/bash
# What: reads the fixture the hung relative-part control left: the commit it holds, the directories the spelling
#       names, and the addresses that answered.
# Why:  the control's own claims are about a commit that landed and about a directory the spelling folds to, and
#       both are read here rather than taken on the code's word.
set -u
F=/home/ubuntu/git-policy-cli-rented/btrfs-fixture/process-22936/native-binary-22936-0-long-runtime-relative-part
H=/home/ubuntu/temp/agent/relative-part-22936
echo "===== the fixture"
ls -la "$F" 2>&1 | head -20
echo
echo "===== the commit of the fixture's repository"
git -C "$F/repo" log --format='%H %s' 2>&1 | head -5
echo "-- the healthy repo's own heads:"
git -C "$F/repo" rev-list --count HEAD 2>&1
echo "-- the edit the control makes is still waiting:"
git -C "$F/repo" status --short 2>&1
od -c "$F/repo/a.txt" 2>&1 | head -3
echo
echo "===== the holder of the spelling"
ls -la "$H" 2>&1
echo "-- the directory the spelling steps back over:"
ls -la "$H/name" 2>&1
echo "-- the place the spelling names:"
readlink -f "$H/name/missing/../run" 2>&1
ls -la "$H/run" 2>&1
echo
echo "===== what the command's own service wrote where it serves"
ls -la "$F/home/.local/state/monochromatic-git-policy-cli" 2>&1 | head -10
ls -la "$F/home/.local/state/monochromatic-git-policy-cli/service" 2>&1 | head -10
echo
echo "===== the stand-in bus, and whether a client ever queued on it"
ss --unix --listening --processes 2>&1 | grep -E "rt-|abstract|abstract|monochromatic" 2>&1
echo "-- /proc/net/unix rows for this fixture's directories and names:"
grep -E "rt-[0-9]/bus|monochromatic" /proc/net/unix 2>&1
echo
echo "===== the threads of the test binary again, one line each"
for task in /proc/22936/task/*; do
    echo "tid $(basename "$task") comm=$(cat "$task/comm" 2>/dev/null) wchan=$(cat "$task/wchan" 2>/dev/null) state=$(awk '{print $3}' "$task/stat" 2>/dev/null)"
done
echo "PROBE2-DONE"
