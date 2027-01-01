/**
 What one hand-over makes of a `podman` command: the transient service's words, the kill mode that lets the processes a finished podman
 command leaves behind finish their cleanup (`KillMode=process`), the service properties that end a container with its owning unit,
 and the names and waits of the two ways a command starts a container.

 No test here asks a manager or starts a container: `handOverOf` only builds the words the service is given, and each test reads them.
 The kill mode control fails without the `KillMode=process` property on the service words, which is the mend that lets `podman cp`
 from a stopped container find its files again.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  AGENT_WORK_SLICE,
  CONTAINER_LABEL_OF_A_RUN,
  CONTAINER_SERVICE_LABEL,
  CONTAINER_SERVICE_SECONDS,
  type ContainerServiceRequest,
  KILL_MODE_OF_A_CONTAINER_SERVICE,
  LAUNCH_UNIT_CPU_PERCENT,
  LAUNCH_UNIT_MEMORY,
  LAUNCH_UNIT_TASK_COUNT,
  containerCleanupCommandLineOf,
  handOverOf,
} from '../dist/final/node/index.mjs';

/**
 The run unit the handed commands belong to.
 */
const OWN_UNIT = 'pi-copy-route.service';

/**
 The account's own podman, which the service runs.
 */
const ACCOUNT_PODMAN = '/usr/bin/podman';

/**
 The working folder the service is handed.
 */
const WORKING_FOLDER = '/repo/.claude/worktrees/pi-copy-route';

/**
 The unique unit name the caller makes for one hand-over.
 */
const SERVICE_UNIT = 'container-of-copy-route-12345678';

/**
 The environment a hand-over is given unless a test changes it.
 */
const DEFAULT_ENVIRONMENT: Readonly<NodeJS.ProcessEnv> = { HOME: '/fixture/homedir', };

/**
 Builds one request to hand a command over, with every field a test does not name given a sensible value.

 @param words - the words the run gave `podman`, one for one

 @param ownUnit - the run's unit, which a refusal test leaves empty

 @param environment - the variables the run's environment holds

 @returns the request `handOverOf` reads

 @example
 ```ts
 const request = requestOf({ words: ['cp', 'a:/file', '/host/file'], });
 ```
 */
function requestOf({
  words,
  ownUnit = OWN_UNIT,
  environment = DEFAULT_ENVIRONMENT,
}: {
  readonly words: readonly string[];
  readonly ownUnit?: string;
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
},): ContainerServiceRequest {
  return {
    ownUnit,
    words,
    workingFolder: WORKING_FOLDER,
    environment,
    unitName: SERVICE_UNIT,
    podman: ACCOUNT_PODMAN,
  };
}

/**
 Finds the account podman in a hand-over's words and returns it with everything after it.

 @param words - the service's words

 @returns the program and its own words, without the service's own options

 @example
 ```ts
 const tail = podmanWordsOf({ words: ['--property=Type=exec', '/usr/bin/podman', 'cp', 'a:/x', '/y'] });
 ```
 */
function podmanWordsOf({ words, }: { readonly words: readonly string[] },): readonly string[] {
  return words.slice(
    words.indexOf(ACCOUNT_PODMAN,),
  );
}

await describe({
  name: '',
  children: [
    describe({
      name: handOverOf.name,
      children: [
        //region The service keeps podman's cleanup alive

        it({
          name: 'hands a copy from a stopped container to a service with KillMode=process and the command\'s own words',
          fn: async () => {
            expect(KILL_MODE_OF_A_CONTAINER_SERVICE,).toBe('process',);
            /**
             What the copy command becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['cp', 'a-container:/file', '/host/file',], },),);
            expect(handOver.command,).toBe('systemd-run',);
            expect(handOver.words,).toContain(`--slice=${AGENT_WORK_SLICE}`,);
            expect(handOver.words,).toContain(`--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,);
            expect(handOver.words,).toContain(`--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,);
            expect(handOver.words,).toContain('--wait',);
            expect(handOver.words,).toContain('--pipe',);
            expect(handOver.words,).not.toContain(`--property=BindsTo=${OWN_UNIT}`,);
            expect(handOver.words,).not.toContain(`--property=ExecStop=${containerCleanupCommandLineOf({
              podman: ACCOUNT_PODMAN,
              unitName: SERVICE_UNIT,
            },)}`,);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              'cp',
              'a-container:/file',
              '/host/file',
            ],);
            expect(handOver.waits,).toBe(true,);
            expect(handOver.containerName,).toBe('',);
          },
        },),
        it({
          name: 'writes the whole words of an attached run service in the recorded order',
          fn: async () => {
            /**
             The cleanup command the service runs when it stops.
             */
            const cleanup = containerCleanupCommandLineOf({
              podman: ACCOUNT_PODMAN,
              unitName: SERVICE_UNIT,
            },);
            /**
             What the attached run becomes.
             */
            const handOver = handOverOf(requestOf({
              words: ['run', '--rm', 'alpine', '/bin/true',],
              environment: {
                HOME: '/fixture/homedir',
                PATH: '/usr/bin:/bin',
                TMPDIR: '/fixture/homedir/tmp',
                XDG_RUNTIME_DIR: '/run/user/1000',
              },
            },),);
            expect(handOver.words,).toEqual([
              '--user',
              `--slice=${AGENT_WORK_SLICE}`,
              '--quiet',
              '--collect',
              `--unit=${SERVICE_UNIT}`,
              `--property=RuntimeMaxSec=${String(CONTAINER_SERVICE_SECONDS,)}`,
              `--property=MemoryMax=${LAUNCH_UNIT_MEMORY}`,
              `--property=MemorySwapMax=${LAUNCH_UNIT_MEMORY}`,
              `--property=CPUQuota=${String(LAUNCH_UNIT_CPU_PERCENT,)}%`,
              `--property=TasksMax=${String(LAUNCH_UNIT_TASK_COUNT,)}`,
              '--property=Type=exec',
              `--property=KillMode=${KILL_MODE_OF_A_CONTAINER_SERVICE}`,
              `--property=BindsTo=${OWN_UNIT}`,
              `--property=After=${OWN_UNIT}`,
              `--property=ExecStop=${cleanup}`,
              `--property=ExecStopPost=${cleanup}`,
              '--wait',
              '--pipe',
              `--working-directory=${WORKING_FOLDER}`,
              '--setenv=HOME=/fixture/homedir',
              '--setenv=PATH=/usr/bin:/bin',
              '--setenv=TMPDIR=/fixture/homedir/tmp',
              '--setenv=XDG_RUNTIME_DIR=/run/user/1000',
              ACCOUNT_PODMAN,
              'run',
              `--label=${CONTAINER_LABEL_OF_A_RUN}=${OWN_UNIT}`,
              `--label=${CONTAINER_SERVICE_LABEL}=${SERVICE_UNIT}`,
              `--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,
              '--rm',
              'alpine',
              '/bin/true',
            ],);
          },
        },),
        it({
          name: 'binds a container service to the unit that owns the command and removes the container in both stop commands',
          fn: async () => {
            expect(CONTAINER_SERVICE_LABEL,).toBe('pi-container-service',);
            /**
             What the run command becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['run', '--rm', 'alpine', '/bin/true',], },),);
            /**
             The cleanup command the service runs when it stops.
             */
            const cleanup = containerCleanupCommandLineOf({
              podman: ACCOUNT_PODMAN,
              unitName: SERVICE_UNIT,
            },);
            expect(cleanup,).toBe([
              `"${ACCOUNT_PODMAN}"`,
              '"rm"',
              '"--force"',
              '"--time=0"',
              '"--ignore"',
              '"--filter"',
              `"label=${CONTAINER_SERVICE_LABEL}=${SERVICE_UNIT}"`,
            ].join(' ',),);
            expect(handOver.words,).toContain(`--property=BindsTo=${OWN_UNIT}`,);
            expect(handOver.words,).toContain(`--property=After=${OWN_UNIT}`,);
            expect(handOver.words,).toContain(`--property=ExecStop=${cleanup}`,);
            expect(handOver.words,).toContain(`--property=ExecStopPost=${cleanup}`,);
          },
        },),

        //endregion The service keeps podman's cleanup alive

        //region Starting containers, detached and attached

        it({
          name: 'labels an attached run with the run\'s unit and keeps its own words in order',
          fn: async () => {
            /**
             What the attached run becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['run', '--rm', 'alpine', '/bin/true',], },),);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              'run',
              `--label=${CONTAINER_LABEL_OF_A_RUN}=${OWN_UNIT}`,
              `--label=${CONTAINER_SERVICE_LABEL}=${SERVICE_UNIT}`,
              `--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,
              '--rm',
              'alpine',
              '/bin/true',
            ],);
            expect(handOver.waits,).toBe(true,);
            expect(handOver.containerName,).toBe('',);
          },
        },),
        it({
          name: 'gives a detached unnamed run a fresh container name, drops the detach flag, adds the label and does not wait',
          fn: async () => {
            /**
             What the detached run becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['run', '-d', 'alpine', 'sleep', '30',], },),);
            expect(handOver.waits,).toBe(false,);
            expect(handOver.containerName.startsWith('copy-route-container-',),).toBe(true,);
            expect(handOver.containerName.length,).toBeGreaterThan('copy-route-container-'.length,);
            expect(handOver.words,).not.toContain('--wait',);
            expect(handOver.words,).not.toContain('--pipe',);
            expect(handOver.words,).not.toContain('-d',);
            expect(handOver.words,).not.toContain('--detach',);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              'run',
              `--label=${CONTAINER_LABEL_OF_A_RUN}=${OWN_UNIT}`,
              `--label=${CONTAINER_SERVICE_LABEL}=${SERVICE_UNIT}`,
              `--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,
              'alpine',
              'sleep',
              '30',
            ],);
          },
        },),
        it({
          name: 'gives a detached create with a caller\'s name no generated name, and labels the create',
          fn: async () => {
            /**
             What the named detached create becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['create', '--detach', '--name=mine', 'alpine',], },),);
            expect(handOver.waits,).toBe(false,);
            expect(handOver.containerName,).toBe('',);
            expect(handOver.words,).not.toContain('--detach',);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              'create',
              `--label=${CONTAINER_LABEL_OF_A_RUN}=${OWN_UNIT}`,
              `--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,
              '--name=mine',
              'alpine',
            ],);
            expect(handOver.words,).toContain(`--property=BindsTo=${OWN_UNIT}`,);
            expect(handOver.words,).not.toContain(`--property=ExecStop=${containerCleanupCommandLineOf({
              podman: ACCOUNT_PODMAN,
              unitName: SERVICE_UNIT,
            },)}`,);
          },
        },),
        it({
          name: 'binds a start --attach service to the owning unit without a stop removal, so a copy from the stopped container still works after the attached start exits',
          fn: async () => {
            /**
             What the attached start becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['start', '--attach', 'own-created',], },),);
            /**
             The cleanup command a run service would carry, which a start service must not carry.
             */
            const cleanup = containerCleanupCommandLineOf({
              podman: ACCOUNT_PODMAN,
              unitName: SERVICE_UNIT,
            },);
            expect(handOver.words,).toContain(`--property=BindsTo=${OWN_UNIT}`,);
            expect(handOver.words,).toContain(`--property=After=${OWN_UNIT}`,);
            expect(handOver.words,).not.toContain(`--property=ExecStop=${cleanup}`,);
            expect(handOver.words,).not.toContain(`--property=ExecStopPost=${cleanup}`,);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              'start',
              '--attach',
              'own-created',
            ],);
            expect(handOver.waits,).toBe(true,);
            expect(handOver.containerName,).toBe('',);
          },
        },),
        it({
          name: 'does not treat a non-run command that carries -d as a detached container',
          fn: async () => {
            /**
             What a command whose subcommand is not run or create becomes.
             */
            const handOver = handOverOf(requestOf({ words: ['version', '-d',], },),);
            expect(handOver.waits,).toBe(true,);
            expect(handOver.containerName,).toBe('',);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              'version',
            ],);
          },
        },),

        //endregion Starting containers, detached and attached

        //region Variables, folder and refusals

        it({
          name: 'hands the service only the four variables that are set and the folder the run asked for',
          fn: async () => {
            /**
             What a command with all four variables and one extra becomes.
             */
            const handOver = handOverOf(requestOf({
              words: ['version',],
              environment: {
                HOME: '/fixture/homedir',
                PATH: '/usr/bin:/bin',
                TMPDIR: '/fixture/homedir/tmp',
                XDG_RUNTIME_DIR: '/run/user/1000',
                EXTRA: 'not handed on',
              },
            },),);
            expect(handOver.words,).toContain('--setenv=HOME=/fixture/homedir',);
            expect(handOver.words,).toContain('--setenv=PATH=/usr/bin:/bin',);
            expect(handOver.words,).toContain('--setenv=TMPDIR=/fixture/homedir/tmp',);
            expect(handOver.words,).toContain('--setenv=XDG_RUNTIME_DIR=/run/user/1000',);
            expect(handOver.words,).not.toContain('--setenv=EXTRA=not handed on',);
            expect(handOver.words,).toContain(`--working-directory=${WORKING_FOLDER}`,);
            expect(handOver.words,).toContain(`--unit=${SERVICE_UNIT}`,);
          },
        },),
        it({
          name: 'refuses a container hand-over when the run\'s unit cannot be read',
          fn: async () => {
            /**
             What the refusal threw, which the assertions below read.
             */
            let caught: unknown;
            try {
              handOverOf(requestOf({
                words: ['run', '--rm', 'alpine', '/bin/true',],
                ownUnit: '',
              },),);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('outside any unit of a run',);
          },
        },),
        it({
          name: 'answers its version without a run\'s unit, because it starts no container',
          fn: async () => {
            /**
             What the version question becomes without a run's unit.
             */
            const handOver = handOverOf(requestOf({
              words: ['--version',],
              ownUnit: '',
            },),);
            expect(podmanWordsOf({ words: handOver.words, },),).toStrictEqual([
              ACCOUNT_PODMAN,
              '--version',
            ],);
            expect(handOver.words,).not.toContain(`--property=BindsTo=${OWN_UNIT}`,);
            expect(handOver.words,).not.toContain(`--label=${CONTAINER_LABEL_OF_A_RUN}=`,);
          },
        },),
        it({
          name: 'refuses a command that is not a version or help question when the run\'s unit cannot be read',
          fn: async () => {
            /**
             What the refusal threw, which the assertions below read.
             */
            let caught: unknown;
            try {
              handOverOf(requestOf({
                words: ['ps', '--all',],
                ownUnit: '',
              },),);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('outside any unit of a run',);
          },
        },),

        //endregion Variables, folder and refusals
      ],
    },),
  ],
},);
