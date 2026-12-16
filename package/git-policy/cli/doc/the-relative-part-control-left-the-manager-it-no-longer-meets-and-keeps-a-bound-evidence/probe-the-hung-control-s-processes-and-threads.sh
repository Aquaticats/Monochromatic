#!/bin/bash
# What: reads the state of the machine while the relative-part control hangs: the fixture the hung test left,
#       the commit that fixture holds, the unix sockets that listen, and one line per thread of every hung process
#       with what that thread waits on.
# Why:  the two waits of the control are told apart only by what the kernel reports for each thread, and the
#       manager's own question is answered by whether a client ever connected to the stand-in bus.
# This file is a probe of one round; it is pushed to a rented machine and run there by its path.
set -u

echo "===== 1. the fixture the hung test left"
ps -eo pid,ppid,stat,etimes,comm,args --sort=start_time | grep -E "native_binary|cli-git-service|monochromatic-git-policy-cli" | grep -v grep
echo
echo "===== 2. the fixture folders"
ls -d /home/ubuntu/btrfs-fixtures/process-*/native-binary-*-long-runtime-relative-part* 2>/dev/null
echo
echo "===== 3. the holders of a relative-part spelling"
ls -d /home/ubuntu/temp/agent/relative-part-* 2>/dev/null
echo
echo "===== 4. the commit of a repository the hung test made"
for repo in /home/ubuntu/btrfs-fixtures/process-*/native-binary-*-long-runtime-relative-part*/repo; do
    if [ -d "$repo/.git" ]; then
        echo "-- $repo"
        git -C "$repo" log --format='%H %s' --all 2>&1 | head -5
        echo "-- the string of the edit this control makes:"
        od -c "$repo/a.txt" 2>&1 | head -3
    fi
done
echo
echo "===== 5. the unix sockets that listen"
ss --unix --listening --processes 2>&1 | head -60
echo
echo "===== 6. every thread of every hung nextest or test process, with what it waits on"
for pid in $(pgrep -f "native_binary" ; pgrep -f "nextest" ); do
    name=$(cat /proc/"$pid"/comm 2>/dev/null)
    echo "-- pid $pid comm=${name:-gone} state=$(awk '{print $3}' /proc/"$pid"/stat 2>/dev/null)"
    for task in /proc/"$pid"/task/*; do
        tid=$(basename "$task")
        comm=$(cat "$task/comm" 2>/dev/null)
        wchan=$(cat "$task/wchan" 2>/dev/null)
        if [ -r "$task/stack" ]; then
            echo "   tid $tid comm=${comm:-?} wchan=${wchan:-?} stack_first=$(head -1 "$task/stack" 2>/dev/null)"
        else
            echo "   tid $tid comm=${comm:-?} wchan=${wchan:-?}"
        fi
    done
done
echo
echo "===== 7. the process tree of the hung run"
for pid in $(pgrep -f "native_binary" ); do
    echo "-- children of $pid"
    cat /proc/"$pid"/task/"$pid"/children 2>/dev/null
    echo
done
echo "===== 8. what the service the fixture holds looks like"
for pid in $(pgrep -f "cli-git-service" ; pgrep -f "monochromatic-git-policy-cli" ); do
    echo "-- pid $pid cwd=$(readlink /proc/"$pid"/cwd 2>/dev/null) args=$(tr '\0' ' ' < /proc/"$pid"/cmdline 2>/dev/null)"
    echo "-- its open unix sockets:"
    ls -l /proc/"$pid"/fd 2>/dev/null | grep socket | head -10
done
echo
echo "===== 9. the directories of the runtime the spelling names"
for d in /home/ubuntu/btrfs-fixtures/process-*/native-binary-*/rt*/; do
    echo "-- $d"
    ls -la "$d" 2>&1 | head -10
    ls -la "$d"/monochromatic-git-policy-cli 2>&1 | head -10
done
echo "PROBE-DONE"
