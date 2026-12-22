/**
 The disposable machine a reload proof runs on: a container with a system manager as its init, a private session bus, a
 user manager, and thousands of transient units.

 Every manager here lives inside the container this file starts, so a wrapper started in it can reach nothing of the
 account's own manager. The container is removed by whoever holds one, through `Symbol.asyncDispose`, whatever it found.
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as pause, } from 'node:timers/promises';

import { containerLimitArguments, } from './container-limits.ts';
import { nativeScratchBase, } from '@monochromatic-dev/test-container-core/ts/native-container-scratch.ts';
import { NativeVerificationError, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import {
  type Machine,
  type RunningMachine,
  containerUser,
  containerRuntimeDirectory,
  managerLogPath,
  releasePaths,
  readinessAttempts,
  readinessPauseMilliseconds,
  memoryLimit,
  millisecondsPerSecond,
  kept,
  run,
  inside,
  askedOrNothing,
} from './service-manager-machine-the-machine-commands.ts';

export {
  type Machine,
  type RunningMachine,
  containerUser,
  containerRuntimeDirectory,
  managerLogPath,
  containerGit,
  releasePaths,
  worktreePaths,
  removeKeptMachines,
  run,
  inside,
  isTransportFailure,
  askedOrNothing,
  stopMachine,
} from './service-manager-machine-the-machine-commands.ts';

/**
 What:
  Starts the container with a system manager as its init, a private session bus, a user manager, and thousands of units.

 Why:
  The wrapper asks a user manager through a session bus, so the fixture needs both; and the cost of a reload is what the
  manager holds, so the machine holds what a host full of agents holds.

 @param image - the gate's image, which carries systemd, Git and dbus

 @param units - how many transient units the manager may hold

 @returns the started machine and the removal that ends it

 @example
 ```ts
 await using machine = await startMachine({ image: 'localhost/x', units: 4000 });
 ```
 */
export async function startMachine({
  image,
  units,
}: {
  readonly image: string;
  readonly units: number;
}): Promise<RunningMachine> {
  await mkdir(
    nativeScratchBase,
    { recursive: true, },
  );
  /**
   The container's name, unique to this run so two runs never share a manager.
   */
  const container = `gpc-reload-proof-${String(process.pid)}-${String(Math.trunc(Date.now() / millisecondsPerSecond))}`;
  /**
   The file the container reads as `/etc/machine-id`, which a manager as PID 1 needs and the gate's image does not carry.
   It lives as long as the container does, because the container reads it through a bind mount for its whole life.
   */
  const identity = join(
    nativeScratchBase,
    `machine-id-${container}`,
  );
  await writeFile(
    identity,
    '0123456789abcdef0123456789abcdef\n',
  );
  await run({
    args: [
      'podman',
      'run',
      '--detach',
      '--name',
      container,
      `--user=${containerUser}`,
      ...containerLimitArguments({
        memory: memoryLimit,
        cpus: 2,
        pidsLimit: 1_024,
      },),
      '--network=none',
      '--systemd=always',
      '--security-opt=label=disable',
      `--mount=type=bind,source=${identity},destination=/etc/machine-id,readonly`,
      '--entrypoint=/usr/lib/systemd/systemd',
      image,
    ],
  });
  /**
   The machine this function hands back, which every later step names.
   */
  const machine: Machine = {
    container,
    units,
  };
  // What: The container is this run's from the moment it exists, and is removed at the end of the run even when a step
  //       below throws.
  // Why:  A container whose init is a system manager keeps a manager and its units running on the host, and the steps
  //       between its start and its own loading are where a machine has twice been left behind: the caller keeps a machine
  //       only when this function returns, so a throw here left a container nobody removed.
  kept.push({
    machine,
    identity,
  });
  await waitForSystemManager({
    machine,
    attempt: 0,
  });
  await inside({
    machine,
    script: [
      `mkdir --parents ${containerRuntimeDirectory}/systemd/user ${releasePaths.first} ${releasePaths.second} ${releasePaths.seed}`,
      `chmod 700 ${containerRuntimeDirectory}`,
      'ulimit -n 65536',
      `/usr/sbin/dbus-daemon --session --address=unix:path=${containerRuntimeDirectory}/bus --nofork --nopidfile --syslog-only --fork`,
      `DBUS_SESSION_BUS_ADDRESS=unix:path=${containerRuntimeDirectory}/bus /usr/lib/systemd/systemd --user >${managerLogPath} 2>&1 &`,
      `for _ in $(seq 1 200); do [ -S ${containerRuntimeDirectory}/systemd/private ] && break; sleep 0.1; done`,
      'systemctl --user is-system-running --wait 2>/dev/null || true',
    ].join('\n',),
  });
  /**
   How many units the manager holds after the fixture loaded them, printed so a run says what it proved against.
   */
  const loaded = await inside({
    machine,
    script: [
      'i=0',
      `while [ "$i" -lt ${String(units)} ]; do`,
      '  busctl --user call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager \\',
      '    StartTransientUnit "ssa(sv)a(sa(sv))" "bulk-$i.service" replace 3 Type s oneshot RemainAfterExit b true \\',
      '    ExecStart "a(sasb)" 1 /bin/true 1 /bin/true 0 0 >/dev/null 2>&1 || true',
      '  i=$((i+1))',
      'done',
      'systemctl --user daemon-reload',
      'systemctl --user list-units --all --no-legend --no-pager | wc -l',
    ].join('\n',),
  });
  console.log(`machine ${container}: holding ${loaded.trim()} units, so a reload of it costs what a loaded host's costs`);
  return Object.freeze({
    machine,
    // What: The removal this machine's holder calls when its block ends.
    // Why:  `await using` disposes the value even when the steps threw, and a container whose init is a system manager does
    //       not end when the `podman run` that started it is signalled.
    // What: The removal this machine's holder calls when its block ends hands the container to the run's own cleanup.
    // Why:  `await using` disposes the value even when the steps threw, so nothing is left running; the removal itself waits
    //       for the end of the run, because removing a container whose init is a system manager keeps this host's container
    //       storage busy long enough that the next machine's sessions are refused.
    async [Symbol.asyncDispose](): Promise<void> {
      await Promise.resolve();
    },
  });
}

/**
 What:
  Waits until the container's system manager has finished coming up.

 Why:
  A manager that is still starting cannot start a user manager, and every step here needs one; the wait is bounded so a
  container that never comes up fails the run instead of hanging it.

 @param machine - the machine to wait for

 @param attempt - how many waits this step has already made

 @example
 ```ts
 await waitForSystemManager({ machine, attempt: 0 });
 ```
 */
async function waitForSystemManager({
  machine,
  attempt,
}: {
  readonly machine: Machine;
  readonly attempt: number;
}): Promise<void> {
  if (attempt >= readinessAttempts) {
    throw new NativeVerificationError(`the container ${machine.container} never brought its system manager up`);
  }
  /**
   What the container's system manager says about itself, or nothing when it cannot be asked yet.
   */
  const state = await askedOrNothing({
    machine,
    script: 'systemctl is-system-running || true',
  });
  if ((state === 'running') || (state === 'degraded')) return;
  await pause(readinessPauseMilliseconds,);
  return waitForSystemManager({
    machine,
    attempt: attempt + 1,
  });
}
