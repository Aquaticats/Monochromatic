#!/usr/bin/env node

/**
 Trial diagnostic of the control group tree of a Namespace machine.

 Prints `/proc/self/cgroup`, how `/sys/fs/cgroup` is mounted, the controllers it offers, who may write its files with
 and without `sudo`, which processes stand above this step, and what a trial folder under the tree accepts. It is used
 once to decide whether `.github/actions/namespace-machine-setup` can hand the job a control group of its own, and is
 removed again.

 @module
 */

import {
  execFileSync,
} from 'node:child_process';

/**
 The shell program the diagnostic runs: each section writes one headed answer, and no section stops the next because
 the program uses `set +e`.
 */
const LOOK_SCRIPT = String.raw`set +e
echo "=== identity ==="
id
sudo -n id
echo "RUNNER_NAME=$RUNNER_NAME"
uname -a
echo "=== proc self cgroup ==="
cat /proc/self/cgroup
echo "=== proc parent cgroup ==="
cat /proc/$PPID/cgroup
echo "=== mountinfo cgroup ==="
grep cgroup /proc/self/mountinfo
echo "=== ls root ==="
ls -la /sys/fs/cgroup
echo "=== controllers ==="
cat /sys/fs/cgroup/cgroup.controllers
echo "=== subtree_control root ==="
cat /sys/fs/cgroup/cgroup.subtree_control
echo "=== files stat ==="
stat -c '%a %U %G %n' /sys/fs/cgroup /sys/fs/cgroup/cgroup.procs /sys/fs/cgroup/cgroup.subtree_control /sys/fs/cgroup/cgroup.threads /sys/fs/cgroup/cgroup.controllers
echo "=== writable without sudo ==="
for f in /sys/fs/cgroup /sys/fs/cgroup/cgroup.procs /sys/fs/cgroup/cgroup.subtree_control /sys/fs/cgroup/cgroup.threads; do
  if [ -w "$f" ]; then echo "W $f"; else echo "NOTW $f"; fi
done
echo "=== writable with sudo ==="
for f in /sys/fs/cgroup /sys/fs/cgroup/cgroup.procs /sys/fs/cgroup/cgroup.subtree_control /sys/fs/cgroup/cgroup.threads; do
  if sudo -n test -w "$f"; then echo "SUDO-W $f"; else echo "SUDO-NOTW $f"; fi
done
echo "=== root cgroup.procs ==="
cat /sys/fs/cgroup/cgroup.procs
echo "=== processes ==="
ps -eo pid,ppid,user,cgroup,args --sort=pid | head -100
echo "=== self ancestry ==="
p=$$
while [ -n "$p" ] && [ "$p" != "0" ] && [ "$p" != "1" ]; do
  ps -o pid=,ppid=,user=,args= -p "$p"
  p=$(ps -o ppid= -p "$p" | tr -d ' ')
done
echo "=== attempt remount rw ==="
sudo -n mount -o remount,rw /sys/fs/cgroup 2>&1
echo "remount_status=$?"
grep cgroup /proc/self/mountinfo
echo "=== capabilities ==="
grep -E 'Cap(Eff|Bnd)' /proc/self/status
sudo -n grep -E 'Cap(Eff|Bnd)' /proc/self/status
echo "=== attempt mkdir ==="
sudo -n mkdir /sys/fs/cgroup/agent-look
echo "mkdir_status=$?"
ls -la /sys/fs/cgroup/agent-look
echo "=== attempt subtree root ==="
sudo -n sh -c 'echo "+cpu +memory +io +pids" > /sys/fs/cgroup/cgroup.subtree_control'
echo "subtree_root_status=$?"
cat /sys/fs/cgroup/cgroup.subtree_control
echo "=== attempt subtree child ==="
sudo -n sh -c 'echo "+cpu +memory +io +pids" > /sys/fs/cgroup/agent-look/cgroup.subtree_control'
echo "subtree_child_status=$?"
cat /sys/fs/cgroup/agent-look/cgroup.subtree_control 2>&1
echo "=== move a sleep into a child of it ==="
sudo -n mkdir /sys/fs/cgroup/agent-look/worker
echo "worker_mkdir_status=$?"
sudo -n chown "$(id -u):$(id -g)" /sys/fs/cgroup/agent-look /sys/fs/cgroup/agent-look/worker /sys/fs/cgroup/agent-look/cgroup.procs /sys/fs/cgroup/agent-look/cgroup.threads /sys/fs/cgroup/agent-look/cgroup.subtree_control /sys/fs/cgroup/agent-look/worker/cgroup.procs
echo "chown_status=$?"
sleep 60 &
spid=$!
echo "$spid" | sudo -n tee /sys/fs/cgroup/agent-look/worker/cgroup.procs
echo "move_status=$?"
echo "sleep cgroup: $(cat /proc/$spid/cgroup)"
kill "$spid"
echo "=== files in agent-look ==="
ls -la /sys/fs/cgroup/agent-look
ls -la /sys/fs/cgroup/agent-look/worker
echo "=== uid_map, cgroup ns, pids.max ==="
cat /proc/self/uid_map
readlink /proc/self/ns/cgroup
cat /sys/fs/cgroup/pids.max 2>&1
sudo -n true
echo "sudo_status=$?"
echo "=== cleanup ==="
sudo -n rmdir /sys/fs/cgroup/agent-look/worker 2>&1
sudo -n rmdir /sys/fs/cgroup/agent-look 2>&1
`;

try {
  process.stdout.write(execFileSync(
    'bash',
    [
      '-c',
      LOOK_SCRIPT,
    ],
    {
      encoding: 'utf8',
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  ),);
}
catch (error) {
  process.stdout.write(String((error as { stdout?: string }).stdout ?? '',),);
  process.stderr.write(String((error as { stderr?: string }).stderr ?? '',),);
  process.exitCode = 1;
}
