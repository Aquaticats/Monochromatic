#!/usr/bin/env node

/**
 Trial diagnostic of the control group tree of a Namespace machine.

 Prints `/proc/self/cgroup`, how `/sys/fs/cgroup` is mounted, which controllers it offers, who may write its files with
 and without `sudo`, which processes stand above this step, and whether a trial folder under the tree can take the
 controllers once every process has left the root group. It decides whether `.github/actions/namespace-machine-setup`
 can hand the job a control group of its own, and is removed again.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';

/**
 The shell program the diagnostic runs: each section writes one headed answer, and no section stops the next because
 the program uses `set +e`. Standard error goes to standard output so every refusal appears where it happened.
 */
const LOOK_SCRIPT = String.raw`exec 2>&1
set +e
echo "=== identity ==="
id
sudo -n id
echo "RUNNER_NAME=$RUNNER_NAME"
echo "=== mountinfo cgroup ==="
grep cgroup /proc/self/mountinfo
echo "=== proc self cgroup ==="
cat /proc/self/cgroup
echo "=== controllers and subtree_control root ==="
cat /sys/fs/cgroup/cgroup.controllers
echo "root subtree_control: [$(cat /sys/fs/cgroup/cgroup.subtree_control)]"
echo "=== attempt mkdir ==="
sudo -n mkdir /sys/fs/cgroup/agent-look
echo "mkdir_status=$?"
echo "agent-look controllers: [$(cat /sys/fs/cgroup/agent-look/cgroup.controllers)]"
echo "=== attempt subtree root while root is populated ==="
sudo -n sh -c 'echo "+cpu +memory +io +pids" > /sys/fs/cgroup/cgroup.subtree_control'
echo "subtree_root_status=$?"
echo "root subtree_control: [$(cat /sys/fs/cgroup/cgroup.subtree_control)]"
echo "=== attempt subtree child while root offers none ==="
sudo -n sh -c 'echo "+cpu +memory +io +pids" > /sys/fs/cgroup/agent-look/cgroup.subtree_control'
echo "subtree_child_status=$?"
echo "agent-look subtree_control: [$(cat /sys/fs/cgroup/agent-look/cgroup.subtree_control)]"
echo "=== prepare worker group ==="
sudo -n mkdir /sys/fs/cgroup/agent-look/worker
echo "worker_mkdir_status=$?"
sudo -n chown "$(id -u):$(id -g)" /sys/fs/cgroup/agent-look /sys/fs/cgroup/agent-look/worker /sys/fs/cgroup/agent-look/cgroup.procs /sys/fs/cgroup/agent-look/cgroup.threads /sys/fs/cgroup/agent-look/cgroup.subtree_control /sys/fs/cgroup/agent-look/worker/cgroup.procs /sys/fs/cgroup/agent-look/worker/cgroup.threads /sys/fs/cgroup/agent-look/worker/cgroup.subtree_control
echo "chown_status=$?"
echo "=== move every process of the root group into worker ==="
for pid in $(sudo -n cat /sys/fs/cgroup/cgroup.procs); do
  sudo -n sh -c "echo $pid > /sys/fs/cgroup/agent-look/worker/cgroup.procs" || echo "move $pid failed"
done
echo "root cgroup.procs now: [$(sudo -n cat /sys/fs/cgroup/cgroup.procs | tr '\n' ' ')]"
echo "self cgroup now: $(cat /proc/self/cgroup)"
echo "=== attempt subtree root while root is empty ==="
sudo -n sh -c 'echo "+cpu +memory +io +pids" > /sys/fs/cgroup/cgroup.subtree_control'
echo "subtree_root_status=$?"
echo "root subtree_control: [$(cat /sys/fs/cgroup/cgroup.subtree_control)]"
echo "agent-look controllers now: [$(cat /sys/fs/cgroup/agent-look/cgroup.controllers)]"
echo "=== attempt subtree agent-look and worker as the job user ==="
echo "+cpu +memory +io +pids" > /sys/fs/cgroup/agent-look/cgroup.subtree_control
echo "subtree_look_status=$?"
echo "agent-look subtree_control: [$(cat /sys/fs/cgroup/agent-look/cgroup.subtree_control)]"
echo "+cpu +memory +io +pids" > /sys/fs/cgroup/agent-look/worker/cgroup.subtree_control
echo "subtree_worker_status=$?"
echo "worker subtree_control: [$(cat /sys/fs/cgroup/agent-look/worker/cgroup.subtree_control)]"
echo "worker controllers: [$(cat /sys/fs/cgroup/agent-look/worker/cgroup.controllers)]"
echo "=== try making a grandchild as the job user ==="
mkdir /sys/fs/cgroup/agent-look/worker/job
echo "grandchild_mkdir_status=$?"
echo "grandchild controllers: [$(cat /sys/fs/cgroup/agent-look/worker/job/cgroup.controllers 2>&1)]"
rmdir /sys/fs/cgroup/agent-look/worker/job
echo "=== final layout ==="
ls -la /sys/fs/cgroup/agent-look
ls -la /sys/fs/cgroup/agent-look/worker
echo "=== done ==="
`;

/**
 Runs the diagnostic and prints its whole output and status.

 @example
 ```ts
 node package/monorepo-task/core-exec/src/namespace-cgroup-look-trial.ts
 ```
 */
function main(): void {
  const result = spawnSync(
    'bash',
    [
      '-c',
      LOOK_SCRIPT,
    ],
    { stdio: 'inherit', },
  );
  process.exitCode = result.status ?? 1;
}

main();
