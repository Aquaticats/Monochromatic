/**
 The container a run's podman hand-over starts, against this machine's real manager and Podman: a container started through a
 hand-over ends when the unit named to the hand-over ends, and the time bound the hand-over gives its service reaches the
 container too.

 Every container here is named by this test, carries this test's labels, and is removed by this test in its own cleanup if it
 remains. A machine without an answering user manager, without an account podman, or without the image the container runs fails
 here with what is missing, and is passed over only when the run states that it knows, through that need's variable of
 `fail-or-skip-a-test-whose-need-is-absent-fixture.ts`.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  access,
  constants as fileSystemConstants,
  mkdtemp,
  realpath,
  rm,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
  type NeedProbe,
  realHomePath,
  realRuntimeDirectory,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  CONTAINER_SERVICE_SECONDS,
  type CommandOutput,
  errorCodeOf,
  handOverOf,
  runCommandWithChildProcess,
} from '../dist/final/node/index.mjs';
import {
  CONTAINER_IMAGE_ABSENT_VARIABLE,
  PODMAN_ABSENT_VARIABLE,
  USER_MANAGER_ABSENT_VARIABLE,
  howToGoOnWithoutAnAbsentNeed,
} from './fail-or-skip-a-test-whose-need-is-absent-fixture.ts';

// This test asks the real user manager, whose socket stands in the real runtime folder,
// and starts a container from an image of this account's Podman store, which stands in the real home.
process.env.XDG_RUNTIME_DIR = realRuntimeDirectory();
process.env.HOME = dirname(realHomePath('.local',),);

/**
 The image the test container runs, which was present in this machine's Podman image store on 2026-12-18. A machine that lacks it
 fails this test with the reason podman gave rather than pulling an image.
 */
const IMAGE_OF_THE_CONTAINER = 'docker.io/library/node:26-slim';

/**
 The command the test container runs, which keeps it alive until the test removes it or its bound ends it.
 */
const CONTAINER_COMMAND = '/bin/sleep';

/**
 Seconds the test container would sleep if nothing ended it, long enough that only the hand-over's cleanup can end it during
 this test.
 */
const CONTAINER_SLEEP_SECONDS = 120;

/**
 Seconds the unit named to the hand-over lives, which this test ends itself after the container is seen running.
 */
const OWN_UNIT_SLEEP_SECONDS = 120;

/**
 What the test container is capped at, so the test container cannot take the host on its own.
 */
const CONTAINER_CPUS = '1';
const CONTAINER_MEMORY = '512m';
const CONTAINER_PIDS_LIMIT = '64';

/**
 How long a question to this machine's manager or Podman may take, in seconds.
 */
const QUESTION_PATIENCE_SECONDS = 60;

/**
 How long a question to this machine's manager or Podman may take, in milliseconds.
 */
const QUESTION_PATIENCE_MILLISECONDS = QUESTION_PATIENCE_SECONDS * 1_000;

/**
 How long the test waits for the container to appear running, in milliseconds.
 */
const CONTAINER_START_PATIENCE_MILLISECONDS = 120_000;

/**
 How long the test waits for the container to be gone after the unit named to the hand-over ended, in milliseconds.
 */
const CONTAINER_GONE_PATIENCE_MILLISECONDS = 120_000;

/**
 How long to wait between two looks at the container list, in milliseconds.
 */
const POLL_MILLISECONDS = 200;

/**
 How long the whole test may take, in milliseconds, which covers the bounded waits above.
 */
const TEST_TIMEOUT_MILLISECONDS = 300_000;

/**
 A folder this test may write in, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder for this test, under the harness's scratch root.

 @returns the folder, removed when disposed

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder's path, with symbolic links resolved so that paths Podman sees match this test's own.
   */
  const path = await realpath(
    await mkdtemp(join(scratchRoot(), 'container-ends-when-its-run-ends-',),),
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
        maxRetries: 5,
        retryDelay: 200,
      },);
    },
  };
}

/**
 One command this test asked, with its status and what it printed.

 @param request - the program, its words and its bound

 @returns what the program printed and how it ended

 @example
 ```ts
 const answer = await ask({ command: 'systemctl', words: ['--user', 'is-active', 'a.service'], timeoutMilliseconds: 60_000, });
 ```
 */
async function ask({
  command,
  words,
  timeoutMilliseconds = QUESTION_PATIENCE_MILLISECONDS,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly timeoutMilliseconds?: number;
},): Promise<CommandOutput> {
  return await runCommandWithChildProcess({
    command,
    words,
    timeoutMilliseconds,
  },);
}

/**
 Asks this machine's manager whether it answers at all, with one bounded unit of this probe's own name.

 @param unit - the probe unit's name

 @returns the lack of a manager when it did not answer, and nothing when it did

 @example
 ```ts
 const { lack } = await probeTheManager({ unit: 'probe-manager-1.service' });
 ```
 */
async function probeTheManager({ unit, }: { readonly unit: string },): Promise<NeedProbe> {
  /**
   What the manager answered to the probe unit.
   */
  const answered = await ask({
    command: 'systemd-run',
    words: [
      '--user',
      '--slice=agent-work.slice',
      '--quiet',
      '--collect',
      '--wait',
      `--unit=${unit}`,
      '--property=RuntimeMaxSec=30',
      '--property=CPUQuota=100%',
      '--property=MemoryMax=256M',
      '--property=TasksMax=64',
      '/bin/true',
    ],
  },);
  if (answered.status !== 0) {
    /**
     What the manager said, or what its ending says when it printed nothing.
     */
    let detail = `${answered.stdout}${answered.stderr}`.trim();
    if (detail === '') {
      detail = answered.problem ?? '';
    }
    if (detail === '') {
      detail = `status ${String(answered.status,)}`;
    }
    return {
      lack: {
        reason: `no systemd user manager answered systemd-run --user: ${detail}`,
        variable: USER_MANAGER_ABSENT_VARIABLE,
      },
    };
  }
  return {};
}

/**
 No account podman was found on the search path, as a symbol so no path can be mistaken for it.
 */
const NO_ACCOUNT_PODMAN: unique symbol = Symbol('account podman absent from the search path',);

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Finds the account podman in one search path folder, skipping the run's hand-over link.

 @param folder - the folder to look in

 @returns the candidate's path, or empty text when this folder holds no account podman
 */
async function accountPodmanInFolder({ folder, }: { readonly folder: string },): Promise<string> {
  if (folder === '') {
    return '';
  }
  /**
   A candidate podman in this folder.
   */
  const candidate = join(folder, 'podman',);
  try {
    await access(
      candidate,
      fileSystemConstants.X_OK,
    );
    /**
     What the candidate resolves to, which is this package's hand-over entry for the run's own podman link.
     */
    const resolved = await realpath(candidate,);
    return resolved.includes('hand-a-podman-command-to-the-manager',) ? '' : candidate;
  }
  catch (error) {
    if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
      throw error;
    }
    return '';
  }
}

/**
 Finds the account's own podman on the search path, skipping the run's podman link that points at this package's hand-over entry.

 @param path - the search path to look through

 @returns the account podman's path, or the no-podman symbol when no other podman is on the path
 */
async function accountPodmanOn({ path, }: { readonly path: string },): Promise<string | typeof NO_ACCOUNT_PODMAN> {
  /**
   What each search path folder found, in the search path's order.
   */
  const candidates = await Promise.all(path.split(':',)
    .map(function candidateIn(folder,) {
      return accountPodmanInFolder({ folder, },);
    },),);
  return candidates.find(function isFound(candidate,) {
    return candidate !== '';
  },) ?? NO_ACCOUNT_PODMAN;
}

/**
 Runs one account Podman command in a transient service of the manager, so no rootless container state is made from inside this
 run's user namespace.

 @param request - the account podman, its words, the unit's name and the folder it runs in

 @returns what the manager and Podman answered

 @example
 ```ts
 const listed = await askPodman({ podman: '/usr/bin/podman', words: ['ps', '--all'], unit: 'probe-podman-1.service', folder: '/tmp/x' });
 ```
 */
async function askPodman({
  podman,
  words,
  unit,
  folder,
}: {
  readonly podman: string;
  readonly words: readonly string[];
  readonly unit: string;
  readonly folder: string;
},): Promise<CommandOutput> {
  /**
   The manager's environment words this service needs for the account's Podman storage and sockets.
   */
  const environmentWords: string[] = [
    `--setenv=HOME=${process.env.HOME ?? ''}`,
    '--setenv=PATH=/usr/bin:/bin',
  ];
  if (process.env.XDG_RUNTIME_DIR !== undefined) {
    environmentWords.push(`--setenv=XDG_RUNTIME_DIR=${process.env.XDG_RUNTIME_DIR}`,);
  }
  if (process.env.TMPDIR !== undefined) {
    environmentWords.push(`--setenv=TMPDIR=${process.env.TMPDIR}`,);
  }
  return await ask({
    command: 'systemd-run',
    words: [
      '--user',
      '--slice=agent-work.slice',
      '--quiet',
      '--collect',
      '--wait',
      '--pipe',
      `--unit=${unit}`,
      `--property=RuntimeMaxSec=${String(QUESTION_PATIENCE_SECONDS,)}`,
      '--property=Type=exec',
      `--working-directory=${folder}`,
      ...environmentWords,
      podman,
      ...words,
    ],
  },);
}

/**
 Reads the state Podman reports for the one container this test named.

 @param request - the account podman, the container's name, the probe unit's name and the working folder

 @returns the state text Podman printed, trimmed, or empty text when no such container exists

 @example
 ```ts
 const state = await containerStateOf({ podman: '/usr/bin/podman', containerName: 'probe-container', unit: 'probe-podman-2.service', folder: '/tmp/x' });
 ```
 */
async function containerStateOf({
  podman,
  containerName,
  unit,
  folder,
}: {
  readonly podman: string;
  readonly containerName: string;
  readonly unit: string;
  readonly folder: string;
},): Promise<string> {
  /**
   What Podman answered when asked for this one named container.
   */
  const listed = await askPodman({
    podman,
    words: [
      'ps',
      '--all',
      '--format',
      '{{.State}}',
      '--filter',
      `name=^${containerName}$`,
    ],
    unit,
    folder,
  },);
  if (listed.status !== 0) {
    return '';
  }
  return listed.stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function holdsText(line,) {
      return line !== '';
    },)
    .join(',');
}

/**
 Waits, bounded, for the container this test named to reach a state, looking at Podman's answer between waits.

 @param request - the account podman, the container's name, the state's predicate, the probe unit's name, the folder and the patience

 @returns the last state text read when the state was reached, or when the patience ran out

 @example
 ```ts
 const running = await waitForContainerState({ podman: '/usr/bin/podman', containerName: 'probe-container', reached: state => state === 'running', unit: 'probe-podman-3.service', folder: '/tmp/x', patienceMilliseconds: 30_000 });
 ```
 */
async function waitForContainerState({
  podman,
  containerName,
  reached,
  unit,
  folder,
  patienceMilliseconds,
}: {
  readonly podman: string;
  readonly containerName: string;
  readonly reached: (state: string) => boolean;
  readonly unit: string;
  readonly folder: string;
  readonly patienceMilliseconds: number;
},): Promise<string> {
  /**
   The instant after which this wait gives up.
   */
  const deadline = Date.now() + patienceMilliseconds;
  /**
   The last state Podman reported.
   */
  let state = '';
  do {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a look at the container, then one wait, then the next look until the bound; see doc/lint/sequential-awaits.md
    state = await containerStateOf({
      podman,
      containerName,
      unit,
      folder,
    },);
    if (reached(state,)) {
      return state;
    }
    if (Date.now() >= deadline) {
      return state;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait between two looks is what makes this a wait rather than a sleep; see doc/lint/sequential-awaits.md
    await wait(POLL_MILLISECONDS,);
  } while (Date.now() < deadline);
  return state;
}

/**
 A fresh suffix for one test's unit, container and probe names, derived from the test process and a fresh identifier so two runs
 never share a name.

 @returns the suffix, which names this test's own units and container

 @example
 ```ts
 const suffix = freshSuffix();
 ```
 */
function freshSuffix(): string {
  return `${String(process.pid,)}-${randomUUID()
    .slice(
      0,
      8,
    )}`;
}

/**
 Stops one unit this test started, resetting it from any failed state afterwards; a unit that already ended answers non-zero and
 that is not a test failure.

 @param unit - the unit this test started

 @example
 ```ts
 await stopOurUnit({ unit: 'probe-container-run-1.service' });
 ```
 */
async function stopOurUnit({ unit, }: { readonly unit: string },): Promise<void> {
  await ask({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'stop',
      unit,
    ],
  },);
  await ask({
    command: 'systemctl',
    words: [
      '--user',
      '--no-ask-password',
      'reset-failed',
      unit,
    ],
  },);
}

/**
 The account's own podman, found beside the run's hand-over link on this process's search path.
 */
const ACCOUNT_PODMAN = await accountPodmanOn({ path: process.env.PATH ?? '', },);

/**
 The status `podman image exists` ends with when the store has no such image, as `podman-image-exists(1)` gives it.
 */
const IMAGE_NOT_IN_THE_STORE_STATUS = 1;

/**
 What the test needs: a manager that answers, an account podman that answers, and the image in its store.

 @returns the first of them that is missing, or nothing when all are there

 @example
 ```ts
 const { lack, } = await probeWhatTheContainerTestNeeds();
 ```
 */
async function probeWhatTheContainerTestNeeds(): Promise<NeedProbe> {
  /**
   A fresh suffix for the probe units' names.
   */
  const suffix = freshSuffix();
  /**
   What the manager answered.
   */
  const manager = await probeTheManager({ unit: `probe-container-manager-${suffix}.service`, },);
  if (manager.lack !== undefined) {
    return manager;
  }
  if (ACCOUNT_PODMAN === NO_ACCOUNT_PODMAN) {
    return {
      lack: {
        reason: 'no podman program other than a hand-over link is in any folder of this test process\'s PATH',
        variable: PODMAN_ABSENT_VARIABLE,
      },
    };
  }
  await using folder = await makeFolder();
  /**
   Whether the image store holds the image the container runs.
   */
  const image = await askPodman({
    podman: ACCOUNT_PODMAN,
    words: [
      'image',
      'exists',
      IMAGE_OF_THE_CONTAINER,
    ],
    unit: `probe-container-image-${suffix}.service`,
    folder: folder.path,
  },);
  if (image.status === 0) {
    return {};
  }
  /**
   What the question printed, or how it ended when it printed nothing.
   */
  const printed = `${image.stdout}${image.stderr}`.trim();
  /**
   How the question ended, in words for the reason.
   */
  const ending = `podman image exists ${IMAGE_OF_THE_CONTAINER} exited ${String(image.status,)}${
    (printed === '') ? '' : `: ${printed}`
  }`;
  return {
    lack: (image.status === IMAGE_NOT_IN_THE_STORE_STATUS)
      ? {
        reason: `the image ${IMAGE_OF_THE_CONTAINER} is not in this account's Podman store (${ending}); this test pulls no image`,
        variable: CONTAINER_IMAGE_ABSENT_VARIABLE,
      }
      : {
        reason: `the account podman ${ACCOUNT_PODMAN} did not answer: ${ending}`,
        variable: PODMAN_ABSENT_VARIABLE,
      },
  };
}

/**
 Whether the test has what it needs, asked before the test is named.
 */
const WHAT_THE_CONTAINER_TEST_NEEDS = await probeWhatTheContainerTestNeeds();

await describe({
  name: '',
  children: [
    describe({
      name: 'container lifetime through the podman hand-over',
      children: [
        it({
          name: 'ends the named container when the unit named to the hand-over ends, and gives the container the service time bound',
          timeout: TEST_TIMEOUT_MILLISECONDS,
          ...testWithItsNeeds({ ...WHAT_THE_CONTAINER_TEST_NEEDS, howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
            /**
             A fresh suffix shared by every name this test makes.
             */
            const suffix = freshSuffix();
            /**
             The account's own podman, which the probe of this test's needs found.
             */
            const podman = ACCOUNT_PODMAN;
            if (podman === NO_ACCOUNT_PODMAN) {
              throw new Error('the probe of this test\'s needs passed without an account podman',);
            }
            await using folder = await makeFolder();
            /**
             The manager service name prefix shared by the Podman questions this test asks.
             */
            const questionUnitPrefix = `probe-container-question-${suffix}`;
            /**
             The unit the hand-over is told its command belongs to, which this test stops while the container runs.
             */
            const ownUnit = `probe-container-run-${suffix}.service`;
            /**
             The unit name the hand-over gives its transient service.
             */
            const serviceUnit = `container-of-probe-container-run-${suffix}`;
            /**
             The service unit's whole name as the manager writes it.
             */
            const serviceUnitName = `${serviceUnit}.service`;
            /**
             The container's name, which this test chooses and removes only by this name.
             */
            const containerName = `probe-container-${suffix}`;
            /**
             What the package's hand-over builds for this test's words.
             */
            const handOver = handOverOf({
              ownUnit,
              words: [
                'run',
                '--detach',
                '--pull=never',
                `--name=${containerName}`,
                `--cpus=${CONTAINER_CPUS}`,
                `--memory=${CONTAINER_MEMORY}`,
                `--pids-limit=${CONTAINER_PIDS_LIMIT}`,
                IMAGE_OF_THE_CONTAINER,
                CONTAINER_COMMAND,
                String(CONTAINER_SLEEP_SECONDS,),
              ],
              workingFolder: folder.path,
              environment: {
                HOME: process.env.HOME ?? '',
                PATH: `${dirname(podman,)}:/usr/bin:/bin`,
                ...((process.env.TMPDIR === undefined) ? {} : { TMPDIR: process.env.TMPDIR, }),
                ...((process.env.XDG_RUNTIME_DIR === undefined) ? {} : { XDG_RUNTIME_DIR: process.env.XDG_RUNTIME_DIR, }),
              },
              unitName: serviceUnit,
              podman,
            },);
            // The bound the service is given reaches the container too, so a container that outlives the service cannot outlive
            // it by more than the same time. This is a property of the words built here; the container's own check of the bound is
            // podman's --timeout option, read from podman-run(1).
            expect(handOver.words,).toContain(`--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,);
            await using containerCleanup = {
              async [Symbol.asyncDispose]() {
                await stopOurUnit({ unit: ownUnit, },);
                await askPodman({
                  podman,
                  words: [
                    'rm',
                    '--force',
                    '--time=0',
                    '--ignore',
                    containerName,
                  ],
                  unit: `${questionUnitPrefix}-cleanup.service`,
                  folder: folder.path,
                },);
                await stopOurUnit({ unit: serviceUnitName, },);
              },
            };
            /**
             What starting the unit this test named to the hand-over answered.
             */
            const ownUnitStarted = await ask({
              command: 'systemd-run',
              words: [
                '--user',
                '--slice=agent-work.slice',
                '--quiet',
                '--collect',
                `--unit=${ownUnit}`,
                `--property=RuntimeMaxSec=${String(OWN_UNIT_SLEEP_SECONDS,)}`,
                CONTAINER_COMMAND,
                String(OWN_UNIT_SLEEP_SECONDS,),
              ],
            },);
            expect(ownUnitStarted.status,).toBe(0,);
            /**
             What starting the hand-over's service answered.
             */
            const serviceStarted = await ask({
              command: handOver.command,
              words: handOver.words,
            },);
            expect(serviceStarted.status,).toBe(0,);
            /**
             The state of this test's container while the unit named to the hand-over is still active, which must be running
             before this test ends that unit.
             */
            const running = await waitForContainerState({
              podman,
              containerName,
              reached: function isRunning(state,) {
                return state === 'running';
              },
              unit: `${questionUnitPrefix}-running.service`,
              folder: folder.path,
              patienceMilliseconds: CONTAINER_START_PATIENCE_MILLISECONDS,
            },);
            expect({ containerStateWhileOwnUnitRuns: running, },).toEqual({ containerStateWhileOwnUnitRuns: 'running', },);
            await stopOurUnit({ unit: ownUnit, },);
            /**
             The state of this test's container after the unit named to the hand-over ended, which must be gone.
             */
            const afterOwnUnitEnded = await waitForContainerState({
              podman,
              containerName,
              reached: function isGone(state,) {
                return state === '';
              },
              unit: `${questionUnitPrefix}-gone.service`,
              folder: folder.path,
              patienceMilliseconds: CONTAINER_GONE_PATIENCE_MILLISECONDS,
            },);
            expect({ containerStateAfterTheRunUnitEnded: afterOwnUnitEnded, },).toEqual({ containerStateAfterTheRunUnitEnded: '', },);
          }, },),
        },),
      ],
    },),
  ],
},);
