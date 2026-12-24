/**
 The wait for a guest to shut down, and what a Windows bake does when its guest
 hangs: a slow shutdown is waited for while the guest writes, a lost request is
 sent again, a quiet guest is given up, and a Windows bake switches a hanging
 machine off and ends on a clean power-off.

 The host tool is the package's stand-in `virsh` (`fixture.fake-virsh.ts`). The
 waits are counted in looks at the guest, not in time: a stall window of 1 ms has
 passed by every second look, and one of an hour never has. No libvirt domain or
 guest exists. HOME points at a disposable directory.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process, set before the package loads.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-shutdown-wait-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

// The CLI harness also imports the built package, which reads the home on first load.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit used when a guest is started again.
 */
await using _session = await templateSession(home,);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  process.execPath,
  join(
    import.meta.dirname,
    'fixture.fake-virsh.ts',
  ),
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  createLibvirtRunCommitPort,
  DEFAULT_SHUTDOWN_WAIT_LIMITS,
  GuestDidNotShutDownError,
  SHUTDOWN_LEAST_WAIT_MS,
  shutDownOrSwitchOff,
  shutDownVm,
  shutDownWithOneMoreBoot,
  waitForShutdown,
} = mvm;

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Machine name every case waits on.
 */
const NAME = 'bake';

/**
 Bytes that count as progress in these cases.
 */
const PROGRESS_BYTES = 100;

/**
 A stall window every second look is past.
 */
const PASSED_WINDOW_MS = 1;

/**
 A window no case reaches.
 */
const OPEN_WINDOW_MS = 3_600_000;

/**
 Looks a slow shutdown takes in these cases, well past a passed stall window.
 */
const SLOW_LOOKS = 6;

/**
 Milliseconds one case may take; each look runs stand-in processes.
 */
const CASE_DEADLINE_MS = 120_000;

/**
 Limits counted in looks, with no least wait.
 */
const LIMITS = {
  askAgainMs: 1,
  leastMs: 0,
  pollIntervalMs: 1,
  progressBytes: PROGRESS_BYTES,
  stallMs: PASSED_WINDOW_MS,
};

/**
 Totals of a guest that writes enough between every two looks.
 */
const WRITING = Array.from(
  { length: SLOW_LOOKS * 2, },
  function total(_unused, index,) {
    return (index + 1) * PROGRESS_BYTES;
  },
);

/**
 State directory of the case now running.
 */
const current: { state: string; } = { state: '', };

/**
 Gives the stand-in a fresh state directory and this case's scenario.

 @param machineState - state `domstate` answers while the guest is not off

 @param scenario - scenario keys of this case
 */
async function scenario({
  machineState = 'running',
  ...keys
}: {
  readonly machineState?: string;
  readonly shutdownHangsUntilStart?: number;
  readonly shutdownRequestsLost?: number;
  readonly statesBeforeOff?: number;
  readonly stopFailure?: string;
  readonly writtenBytes?: readonly number[];
},): Promise<void> {
  const state = await mkdtemp(join(
    home,
    'virsh-state-',
  ),);
  current.state = state;
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify({
      ...keys,
      domains: [
        {
          name: `mvm-${NAME}`,
          state: machineState,
        },
      ],
    },),
  );
  // The definition `start` reads when a case boots the machine again.
  await mkdir(join(
    state,
    'defined',
  ),);
  await writeFile(
    join(
      state,
      'defined',
      `mvm-${NAME}.xml`,
    ),
    '<domain />',
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

/**
 Calls of one kind the stand-in recorded.

 @param word - subcommand or guest agent command

 @returns how many calls carried it
 */
async function calls(word: string,): Promise<number> {
  /**
   The log's lines.
   */
  const lines = (await readFile(
    join(
      current.state,
      'calls.jsonl',
    ),
    'utf8',
  )).split('\n',);
  return lines.filter(function carries(line,) {
    return line.includes(word,);
  },)
    .length;
}

/**
 Runs a wait and answers what it threw.

 @param wait - the wait under test

 @returns the thrown error's message, or empty text when it returned
 */
async function failure(wait: () => Promise<unknown>,): Promise<string> {
  try {
    await wait();
    return '';
  }
  catch (error) {
    expect(error,).toBeInstanceOf(GuestDidNotShutDownError,);
    return (error as Error).message;
  }
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: shutDownVm.name,
      children: [
        it({
          name: 'waits for a slow shutdown while the guest writes',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({
              statesBeforeOff: SLOW_LOOKS,
              writtenBytes: WRITING,
            },);
            await shutDownVm({
              limits: LIMITS,
              name: NAME,
            },);
            expect(await calls('domstate',),).toBe(SLOW_LOOKS + 1,);
          },
        },),
        it({
          name: 'gives up a guest that goes on running and writes nothing',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ shutdownHangsUntilStart: 1, },);
            expect(await failure(async () => {
              await shutDownVm({
                limits: LIMITS,
                name: NAME,
              },);
            },),).toContain('its guest had written 0 bytes',);
          },
        },),
        it({
          name: 'sends a lost request again',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ shutdownRequestsLost: 2, },);
            await shutDownVm({
              limits: {
                ...LIMITS,
                stallMs: OPEN_WINDOW_MS,
              },
              name: NAME,
            },);
            expect(await calls('guest-shutdown',),).toBe(3,);
            // Each request is bounded, so a guest that answers nothing does not hold the look that follows.
            expect(await calls('"--timeout","10","mvm-bake"',),).toBe(3,);
          },
        },),
        it({
          name: 'does not call a quiet guest hanging before the least wait',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ statesBeforeOff: SLOW_LOOKS, },);
            await shutDownVm({
              limits: {
                ...LIMITS,
                leastMs: OPEN_WINDOW_MS,
              },
              name: NAME,
            },);
            expect(await calls('domstate',),).toBe(SLOW_LOOKS + 1,);
          },
        },),
        it({
          name: 'ends at once when the machine crashed',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({
              machineState: 'crashed',
              shutdownHangsUntilStart: 1,
            },);
            expect(await failure(async () => {
              await shutDownVm({
                limits: LIMITS,
                name: NAME,
              },);
            },),).toContain('its machine crashed',);
          },
        },),
        it({
          name: 'waits by default longer than systemd takes to force a power-off',
          fn: async () => {
            /**
             Minutes after which systemd's `poweroff.target` forces the power-off.
             */
            const forcedAfterMinutes = 30;
            expect(DEFAULT_SHUTDOWN_WAIT_LIMITS.leastMs,).toBe(SHUTDOWN_LEAST_WAIT_MS,);
            expect(SHUTDOWN_LEAST_WAIT_MS,).toBeGreaterThan(forcedAfterMinutes * 60_000,);
          },
        },),
      ],
    },),
    describe({
      name: waitForShutdown.name,
      children: [
        it({
          name: 'sends no request to a guest that powers itself off',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ writtenBytes: WRITING, },);
            expect(await failure(async () => {
              await waitForShutdown({
                deadlineMs: PASSED_WINDOW_MS,
                limits: LIMITS,
                name: NAME,
              },);
            },),).toContain('did not shut down within 0.001s',);
            expect(await calls('guest-shutdown',),).toBe(0,);
          },
        },),
        it({
          name: 'gives up a quiet one without a deadline',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({},);
            expect(await failure(async () => {
              await waitForShutdown({
                limits: LIMITS,
                name: NAME,
              },);
            },),).toContain('so it hangs',);
          },
        },),
      ],
    },),
    describe({
      name: shutDownWithOneMoreBoot.name,
      children: [
        it({
          name: 'switches a hanging machine off, boots it once more and ends on a clean power-off',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ shutdownHangsUntilStart: 1, },);
            await shutDownWithOneMoreBoot({
              limits: LIMITS,
              name: NAME,
            },);
            expect(await calls('"destroy"',),).toBe(1,);
            expect(await calls('"start"',),).toBe(1,);
            expect(await calls('guest-ping',),).toBe(1,);
          },
        },),
        it({
          name: 'gives the disk up when the guest hangs again',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ shutdownHangsUntilStart: 2, },);
            expect(await failure(async () => {
              await shutDownWithOneMoreBoot({
                limits: LIMITS,
                name: NAME,
              },);
            },),).toContain('so it hangs',);
            expect(await calls('"destroy"',),).toBe(1,);
          },
        },),
        it({
          name: 'boots nothing again after a clean shutdown',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({},);
            await shutDownWithOneMoreBoot({
              limits: LIMITS,
              name: NAME,
            },);
            expect(await calls('"destroy"',),).toBe(0,);
            expect(await calls('"start"',),).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: shutDownOrSwitchOff.name,
      children: [
        ...['crashed', 'paused',].map(function keptOn(machineState,) {
          return it({
            name: `neither switches off nor boots again a machine that is ${machineState}`,
            timeout: CASE_DEADLINE_MS,
            fn: async () => {
              await scenario({
                machineState,
                shutdownHangsUntilStart: 1,
              },);
              expect(await failure(async () => {
                await shutDownOrSwitchOff({
                  limits: LIMITS,
                  name: NAME,
                },);
              },),).toContain('did not shut down',);
              expect(await calls('"destroy"',),).toBe(0,);
            },
          },);
        },),
        it({
          name: 'goes on when the guest powered off before the force-stop reached it',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            // The wait's one look finds it running; the look after the refused force-stop finds it off.
            await scenario({
              statesBeforeOff: 1,
              stopFailure: 'error: Requested operation is not valid: domain is not running',
            },);
            expect(await shutDownOrSwitchOff({
              limits: LIMITS,
              name: NAME,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'says when the force-stop of a hanging machine failed',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({
              shutdownHangsUntilStart: 1,
              stopFailure: 'error: the stand-in does not stop this domain',
            },);
            /**
             What was thrown.
             */
            let caught = '';
            try {
              await shutDownOrSwitchOff({
                limits: LIMITS,
                name: NAME,
              },);
            }
            catch (error) {
              caught = String(error,);
            }
            expect(caught,).toContain('the stand-in does not stop this domain',);
          },
        },),
      ],
    },),
    describe({
      name: createLibvirtRunCommitPort.name,
      children: [
        it({
          name: 'sends the request again before saving a template when the first one was lost',
          timeout: CASE_DEADLINE_MS,
          fn: async () => {
            await scenario({ shutdownRequestsLost: 1, },);
            /**
             Port whose machine operations and conversion are stand-ins, and whose stop is its own.
             */
            const port = createLibvirtRunCommitPort({
              diskPathOf: () => join(
                current.state,
                'disk.qcow2',
              ),
              operations: {
                create: async () => ({ fileTransfer: 'agent', }),
                destroy: async () => undefined,
                exec: async () => ({
                  exitCode: 0,
                  stderr: '',
                  stdout: '',
                }),
                pullFile: async () => undefined,
              } as never,
              qemuImg: async function convert(args,) {
                await writeFile(
                  String(args.at(-1,),),
                  'saved',
                );
                return '';
              },
              templatesDirectory: join(
                current.state,
                'templates',
              ),
            },);
            await mkdir(join(
              current.state,
              'templates',
            ),);
            await port.createMachine({
              name: NAME,
              templateName: 'wt-0123456789ab',
              templatePresent: false,
            },);
            await port.createTemplate({
              machineName: NAME,
              templateName: 'wt-0123456789ab',
              templatePresent: false,
            },);
            expect(await calls('guest-shutdown',),).toBe(2,);
          },
        },),
      ],
    },),
  ],
},);
