/**
 Controls for the Beam backend through the built `mvm` and the stand-in `beam`
 command.

 Every case runs with a disposable `HOME`, a `PATH` holding only the sandbox's
 stand-ins, and `MVM_BEAM_COMMAND` naming `fixture.beam-cli-stand-in.ts`: no
 provider is asked anything, and no machine exists anywhere. The stand-in's
 records stand in for Beam's answers and rest on no claim about what Beam really
 answers.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { once, } from 'node:events';
import {
  existsSync,
  watch,
} from 'node:fs';
import {
  access,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BACKENDS,
  DEFAULT_TTL_SECONDS,
  PULL_CHUNK_BYTES,
  resolveBackendKind,
  selectBackend,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { FIXTURE_PRICE_READ_ON, } from '../price-lists/fixture.price-lists.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
  updateBeamWorld,
} from './fixture.beam-world.ts';
import {
  it,
  UNDECIDING_QUOTA_WAIT_SECONDS,
  boundLongEnough,
} from '../../fixture.test-limits.ts';
import { endAtTheLastResort, } from '../../fixture.wait-with-an-end.ts';

//region Helpers

/**
 The backend words every case names.
 */
const BEAM_WORDS: readonly string[] = [
  '--backend',
  'beam',
];

/**
 The shared-tier size refusal Beam gave a real `beam --no-input --json vm new
 --cpu 16 --memory 32768 --cpu-tier shared ...` run on 2026-12-16, recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_SHARED_SIZE_REFUSAL = 'Error: the shared tier supports at most 8 vCPU and 16 GiB RAM\n';

/**
 The account processor quota refusal a real shared-tier create answered on
 2026-12-17 while the account held thirty running spot vCPUs; recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_ACCOUNT_QUOTA_REFUSAL = 'Error: concurrency_limit_reached: cpu quota exceeded\n';

/**
 The message inside Beam's account processor quota refusal, derived from the
 captured line so the scenario's error-state record carries the same words.
 */
const REAL_ACCOUNT_QUOTA_MESSAGE = REAL_ACCOUNT_QUOTA_REFUSAL.slice('Error: '.length,).trim();

/**
 A shared-tier size refusal with a lower ceiling the case makes up, built from
 the shape of the real refusal above; it rests on no provider answer.
 */
const STAND_IN_LOWER_SHARED_REFUSAL = 'Error: the shared tier supports at most 4 vCPU and 8 GiB RAM\n';

/**
 Runs one command of the built `mvm` against the stand-in.

 @param args - words after the backend words
 @param env - variables naming the stand-in and its state
 @param sandbox - sandbox whose home and PATH the child gets
 @returns the exit status and both streams

 @example
 ```ts
 const result = await runBeamCli({ args: ['list'], env, sandbox });
 ```
 */
async function runBeamCli({
  args,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: BEAM_WORDS,
    env,
    sandbox,
  },);
}

/**
 The words after the `vm` subcommand of one recorded call.

 @param call - one recorded call
 @returns the words after `vm` and the subcommand, or none when it names no `vm`

 @example
 ```ts
 const words = afterVmSubcommand({ call });
 ```
 */
function afterVmSubcommand({ call, }: { readonly call: readonly string[]; },): readonly string[] {
  /**
   Where `vm` stands in the recorded call.
   */
  const at = call.indexOf('vm',);
  return (at === (-1)) ? [] : call.slice(at + 2,);
}

/**
 Every invocation of `vm new` the stand-in recorded.

 @param calls - every recorded call
 @returns the calls that are `vm new`, oldest first

 @example
 ```ts
 const creations = newCalls({ calls });
 ```
 */
function newCalls({
  calls,
}: {
  readonly calls: readonly (readonly string[])[];
},): readonly (readonly string[])[] {
  return calls.filter(function isNew(call,) {
    /**
     Index of `vm` in this call.
     */
    const at = call.indexOf('vm',);
    return (at !== (-1)) && (call[at + 1] === 'new');
  },);
}

/**
 The tier word one `vm new` call carries.

 @param call - a recorded `vm new` call
 @returns the word after `--cpu-tier`, or empty text

 @example
 ```ts
 const tier = tierOfNewCall({ call });
 ```
 */
function tierOfNewCall({ call, }: { readonly call: readonly string[]; },): string {
  /**
   Where `--cpu-tier` stands.
   */
  const at = call.indexOf('--cpu-tier',);
  return (at === (-1)) ? '' : (call[at + 1] ?? '');
}

/**
 Spawns one `mvm create` case that the test itself interrupts, waiting until the
 stand-in reports it has created the machine.

 @param args - words after the backend words
 @param env - variables naming the stand-in and its state
 @param sandbox - sandbox whose home and PATH the child gets
 @param state - state directory whose marker shows the create ran
 @returns the child process and a promise of its ending and streams

 @example
 ```ts
 const child = startInterruptedCreate({ args, env, sandbox, state });
 ```
 */
async function startInterruptedCreate({
  args,
  env,
  readyText,
  sandbox,
  state,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly readyText?: string;
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<{
  readonly child: ReturnType<typeof startProcess>;
  readonly ended: Promise<{
    readonly signal: unknown;
    readonly status: unknown;
    readonly stdout: string;
    readonly stderr: string;
  }>;
}> {
  /**
   The child process running `mvm create`.
   */
  const child = startProcess(
    process.execPath,
    [
      join(
        import.meta.dirname,
        '..',
        '..',
        '..',
        'dist',
        'final',
        'node',
        'cli.mjs',
      ),
      '--backend',
      'beam',
      ...args,
    ],
    {
      env: {
        ...process.env,
        PATH: sandbox.bin,
        ...checkedSandboxEnvironment({
          env,
          home: sandbox.home,
        },),
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Ends the child should it never close.
   */
  const bound = endAtTheLastResort({ child, },);
  /**
   Both streams collected as the child writes them.
   */
  const stdout: Buffer[] = [];
  /**
   Standard error chunks.
   */
  const stderr: Buffer[] = [];
  child.stdout?.on(
    'data',
    function collectStdout(chunk: Buffer,) {
      stdout.push(chunk,);
    },
  );
  child.stderr?.on(
    'data',
    function collectStderr(chunk: Buffer,) {
      stderr.push(chunk,);
    },
  );
  /**
   Promise of the child's close event, taken before the marker wait so an early
   ending is never missed.
   */
  const closed = once(
    child,
    'close',
  );
  if (readyText !== undefined) {
    await new Promise<void>(function waitForReadyText(resolve, reject,) {
      /**
       Both streams seen so far and whether the wait already ended.
       */
      const waitState = {
        finished: false,
        seen: '',
      };
      const cleanup = (): void => {
        child.stdout?.off('data', onData,);
        child.stderr?.off('data', onData,);
        child.off('close', onClose,);
      };
      const onData = (chunk: Buffer,): void => {
        waitState.seen += chunk.toString('utf8',);
        if ((!waitState.finished) && waitState.seen.includes(readyText,)) {
          waitState.finished = true;
          cleanup();
          resolve();
        }
      };
      const onClose = (): void => {
        if (waitState.finished)
          return;
        waitState.finished = true;
        cleanup();
        reject(new Error(`the create ended before it said "${readyText}": ${waitState.seen}`,),);
      };
      child.stdout?.on('data', onData,);
      child.stderr?.on('data', onData,);
      child.once('close', onClose,);
    },);
  }
  else {
    /**
     File the stand-in writes when the create reached its hanging point.
     */
    const marker = join(
      state,
      'new-started',
    );
    if (!existsSync(marker,)) {
      await new Promise<void>(function waitForMarker(resolve, reject,) {
        /**
         Whether this wait already finished.
         */
        const stateObject = { finished: false, };
        /**
         Directory watcher for the marker file.
         */
        const watcher = watch(state,);
        watcher.unref();
        /**
         Closes the watcher and child listener once the outcome is known.
         */
        const cleanup = (): void => {
          watcher.close();
          child.off('close', onClose,);
        };
        const finish = (): void => {
          if (stateObject.finished)
            return;
          stateObject.finished = true;
          cleanup();
          resolve();
        };
        const fail = (error: Error,): void => {
          if (stateObject.finished)
            return;
          stateObject.finished = true;
          cleanup();
          reject(error,);
        };
        const onClose = (): void => {
          fail(new Error('the create ended before the stand-in reported one started',),);
        };
        watcher.on('error', fail,);
        watcher.on('change', function checkMarker(): void {
          if (existsSync(marker,))
            finish();
        },);
        watcher.on('rename', function checkRenamedMarker(): void {
          if (existsSync(marker,))
            finish();
        },);
        child.once('close', onClose,);
        if (existsSync(marker,))
          finish();
      },);
    }
  }
  /**
   Resolves when the child ends with its status, signal and streams.
   */
  const ended = (async function waitForEnding() {
    /**
     Exit status and signal the child ended with.
     */
    const closedResult: readonly unknown[] = await closed;
    bound.throwIfEnded();
    const [status, signal,] = closedResult;
    return {
      signal,
      status,
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return { child, ended, };
}

//endregion Helpers

/**
 Milliseconds in the second `--quota-wait-seconds` counts in.
 */
const MS_PER_SECOND = 1_000;

/**
 Deadline of the first try at a wait for quota room that must run out after a
 retry.
 */
const FIRST_QUOTA_DEADLINE_MS = 2_000;

await describe({
  name: 'Beam backend registry',
  concurrency: 8,
  children: [
    it({
      name: 'is a registered kind, resolves from a word and loads a full backend',
      fn: async () => {
        expect(resolveBackendKind('beam',),).toBe('beam',);
        expect(typeof BACKENDS.beam.load,).toBe('function',);
        /**
         Loaded Beam backend.
         */
        const backend = await selectBackend('beam',);
        for (const member of [
          'clone',
          'create',
          'destroy',
          'destroyAll',
          'exec',
          'leftovers',
          'list',
          'pullFile',
          'pushFile',
          'run',
          'shell',
          'sizes',
          'update',
        ] as const) {
          expect(typeof backend[member],).toBe('function',);
        }
      },
    },),
  ],
},);

await describe({
  name: 'Beam create',
  concurrency: 8,
  children: [
    it({
      name: 'asks for spot first, prints the tier and hourly cost, and keeps provider ids and addresses out of its output',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '2',
            '--memory',
            '4',
            'dev-01',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s spot tier',);
        expect(result.stdout,).toContain('0.0180 USD per hour',);
        expect(result.stdout,).not.toContain('vm-standin',);
        expect(result.stdout,).not.toContain('2001:db8',);
        expect(result.stderr,).not.toContain('vm-standin',);
        expect(result.stderr,).not.toContain('2001:db8',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        /**
         The create call.
         */
        const [createCall] = newCalls({ calls, },);
        expect(createCall,).toBeDefined();
        expect(tierOfNewCall({ call: createCall ?? [], },),).toBe('spot',);
        expect(createCall,).toContain('--no-ssh',);
        expect(createCall,).toContain('--no-desktop',);
        expect(createCall,).toContain('--ttl',);
        expect(createCall,).toContain('--cpu',);
        expect(createCall,).toContain('--memory',);
        expect(createCall?.at(-1),).toBe('mvm-dev-01',);
        /**
         Where `--idle-action` stands in the create call.
         */
        const idleAt = createCall?.indexOf('--idle-action',) ?? (-1);
        expect(idleAt,).toBeGreaterThanOrEqual(0,);
        expect(createCall?.[idleAt + 1],).toBe('pause',);
        expect(createCall,).toContain('--auto-resume',);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-01']?.spec.cpu_tier,).toBe('spot',);
        expect(world.machines['mvm-dev-01']?.spec.cpu,).toBe(2_000,);
        expect(world.machines['mvm-dev-01']?.spec.memory,).toBe(4_096,);
        expect(world.machines['mvm-dev-01']?.spec.idle_action,).toBe('pause',);
        expect(world.machines['mvm-dev-01']?.spec.auto_resume,).toBe(true,);
        expect(world.machines['mvm-dev-01']?.spec.idle_timeout,).toBe(DEFAULT_TTL_SECONDS,);
      },
    },),
    it({
      name: 'a create without numbers names the default floors',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         What this default create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev-default',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number)',);
        expect(result.stdout,).toContain('on Beam\'s spot tier',);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-default']?.spec.cpu,).toBe(4_000,);
        expect(world.machines['mvm-dev-default']?.spec.memory,).toBe(8_192,);
      },
    },),
    it({
      name: 'takes shared when spot is unavailable and Beam accepts the size there, and says so',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory where spot is unavailable.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            unavailableTiers: ['spot',],
          },
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '4',
            '--memory',
            '8',
            'dev-shared',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s shared tier',);
        expect(result.stdout,).toContain('spot was unavailable, so shared, which cannot be interrupted, was taken',);
        expect(result.stdout,).toContain('0.0880 USD per hour',);
        expect(result.stdout,).toContain(`read on ${FIXTURE_PRICE_READ_ON}`,);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
        ],);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-shared']?.spec.cpu_tier,).toBe('shared',);
      },
    },),
    it({
      name: 'learns a raised shared ceiling from Beam instead of skipping shared at a written size',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory where spot is unavailable and shared accepts the large size.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            unavailableTiers: ['spot',],
          },
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '16',
            '--memory',
            '32',
            'dev-raised',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s shared tier',);
        expect(result.stdout,).not.toContain('on Beam\'s performance tier',);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
        ],);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-raised']?.spec.cpu_tier,).toBe('shared',);
      },
    },),
    it({
      name: 'learns a lowered shared ceiling from Beam and takes performance when shared refuses the size',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory where spot is unavailable and shared refuses the size
         with the stand-in's lower ceiling.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            tierFailures: {
              shared: STAND_IN_LOWER_SHARED_REFUSAL,
            },
            unavailableTiers: ['spot',],
          },
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '8',
            '--memory',
            '16',
            'dev-lowered',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s performance tier',);
        expect(result.stdout,).toContain('spot was unavailable, so performance, which cannot be interrupted, was taken',);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
          'performance',
        ],);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-lowered']?.spec.cpu_tier,).toBe('performance',);
      },
    },),
    it({
      name: 'takes performance when spot is unavailable and Beam refuses the size on shared',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory where spot is unavailable and shared refuses the size
         with the real captured answer.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            tierFailures: {
              shared: REAL_SHARED_SIZE_REFUSAL,
            },
            unavailableTiers: ['spot',],
          },
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '16',
            '--memory',
            '32',
            'dev-large',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s performance tier',);
        expect(result.stdout,).toContain('1.1200 USD per hour',);
        expect(result.stdout,).not.toContain('shared\'s 8 vCPUs and 16 GiB',);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
          'performance',
        ],);
      },
    },),
    it({
      name: 'refuses a name over Beam\'s limit before asking Beam, saying how many characters remain after the prefix',
      fn: async () => {
        // Beam's answer to the ZFS guest create on December 21. A different limit tests a provider change.
        const observed = 24;
        const prefix = 'mvm-';
        await Promise.all([observed, observed + prefix.length,].map(async function refused(length,) {
          await using sandbox = await createSandbox({},);
          const state = await prepareBeamWorld({
            machines: {},
            sandbox,
          },);
          const result = await runBeamCli({
            args: ['create', 'a'.repeat(length,),],
            env: beamEnv({ state, }),
            sandbox,
          },);
          expect(result.exitCode,).not.toBe(0,);
          expect(result.stderr,).toContain('exceeds Beam\'s name limit',);
          expect(result.stderr,).toContain(`Beam allows at most ${String(observed,)} characters`,);
          expect(result.stderr,).toContain(`mvm adds the ${prefix} prefix`,);
          expect(result.stderr,).toContain(`at most ${String(observed - prefix.length,)} characters`,);
          expect(newCalls({ calls: await beamCalls({ state, },), },),).toHaveLength(0,);
        },),);
      },
    },),
    it({
      name: 'names an account, network or wrong-image refusal on spot or shared and asks for no dearer tier',
      fn: async () => {
        /**
         Stand-in refusal lines for the three failures, written for this fixture
         and resting on no real provider answer.
         */
        const refusals = [
          {
            message: 'Error: unauthorized: the account token was refused\n',
            words: 'unauthorized',
          },
          {
            message: 'Error: name must begin with a letter and contain at most an unknown count of characters\n',
            words: 'an unknown count of characters',
          },
          {
            message: 'Error: name must begin with a letter and contain at most many lowercase letters, digits or hyphens.\n',
            words: 'many lowercase letters, digits or hyphens',
          },
          {
            message: 'Error: network unreachable while contacting the gateway\n',
            words: 'network unreachable',
          },
          {
            message: 'Error: image not found: nope\n',
            words: 'image not found',
          },
        ];
        /**
         Spot alone, and spot unavailable with shared refusing, for each failure.
         */
        const scenarios = refusals.flatMap(function twoTiers(refusal,) {
          return [
            {
              refusal,
              scenario: {
                tierFailures: {
                  spot: refusal.message,
                },
              },
              tiers: ['spot',],
            },
            {
              refusal,
              scenario: {
                tierFailures: {
                  shared: refusal.message,
                },
                unavailableTiers: ['spot',],
              },
              tiers: [
                'spot',
                'shared',
              ],
            },
          ];
        },);
        await Promise.all(scenarios.map(async function oneRefusal(entry,) {
          await using sandbox = await createSandbox({},);
          /**
           State directory for this refusal on this tier sequence.
           */
          const state = await prepareBeamWorld({
            machines: {},
            scenario: entry.scenario,
            sandbox,
          },);
          /**
           What this create printed.
           */
          const result = await runBeamCli({
            args: [
              'create',
              '--vcpus',
              '4',
              '--memory',
              '8',
              'dev-refused',
            ],
            env: beamEnv({ state, }),
            sandbox,
          },);
          expect(result.exitCode,).not.toBe(0,);
          expect(result.stderr,).toContain(entry.refusal.words,);
          expect(result.stderr,).not.toContain('mvm adds the mvm- prefix',);
          /**
           Tiers this create tried, in order.
           */
          const tiers = newCalls({ calls: await beamCalls({ state, },), },)
            .map(function tierOf(call,) {
              return tierOfNewCall({ call, },);
            },);
          expect(tiers,).toEqual(entry.tiers,);
          expect(tiers,).not.toContain('performance',);
          /**
           World after the refused create.
           */
          const world = await readBeamWorld({ state, },);
          expect(Object.values(world.machines,),).toHaveLength(0,);
        },),);
      },
    },),
    it({
      name: 'takes performance when shared also refuses',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory where both spot and shared are unavailable.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            unavailableTiers: [
              'spot',
              'shared',
            ],
          },
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '2',
            '--memory',
            '4',
            'dev-fallback',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s performance tier',);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
          'performance',
        ],);
      },
    },),
    it({
      name: 'stops at an account processor quota refusal and counts the running machines under the caller\'s prefix',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding machines of this caller's prefix, another
         round's prefix, a paused machine and a non-mvm machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-01': standInMachine({
              memoryGiB: 8,
              name: 'mvm-yd-01',
              tier: 'spot',
              vcpus: 4,
            },),
            'mvm-yd-02': standInMachine({
              memoryGiB: 8,
              name: 'mvm-yd-02',
              tier: 'shared',
              vcpus: 4,
            },),
            'mvm-yd-paused': standInMachine({
              memoryGiB: 8,
              name: 'mvm-yd-paused',
              status: 'paused',
              tier: 'spot',
              vcpus: 4,
            },),
            'mvm-yz-01': standInMachine({
              memoryGiB: 8,
              name: 'mvm-yz-01',
              tier: 'spot',
              vcpus: 2,
            },),
            'foreign-machine': standInMachine({
              memoryGiB: 8,
              name: 'foreign-machine',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          scenario: {
            tierFailures: {
              spot: REAL_ACCOUNT_QUOTA_REFUSAL,
            },
          },
          sandbox,
        },);
        /**
         What this refused create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '4',
            '--memory',
            '8',
            '--quota-wait-seconds',
            '0',
            'yd-new',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('the account\'s processors are all in use',);
        expect(result.stderr,).toContain('2 machines stand under the caller\'s prefix "yd-"',);
        expect(result.stderr,).toContain('3 machines stand under the mvm- prefix',);
        expect(result.stderr,).toContain('works again when one of them ends',);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual(['spot',],);
        /**
         World after the refused create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-yd-new'],).toBeUndefined();
      },
    },),
    it({
      name: 'stops at an account processor quota refusal on shared after spot is unavailable',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose spot tier is unavailable and shared answers the
         account quota refusal.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-01': standInMachine({
              memoryGiB: 8,
              name: 'mvm-yd-01',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: {
            tierFailures: {
              shared: REAL_ACCOUNT_QUOTA_REFUSAL,
            },
            unavailableTiers: ['spot',],
          },
          sandbox,
        },);
        /**
         What this refused create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '4',
            '--memory',
            '8',
            '--quota-wait-seconds',
            '0',
            'yd-new',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('the account\'s processors are all in use',);
        expect(result.stderr,).toContain('1 machine stands under the caller\'s prefix "yd-"',);
        expect(result.stderr,).toContain('works again when one of them ends',);
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
        ],);
        /**
         World after the refused create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-yd-new'],).toBeUndefined();
      },
    },),
    it({
      name: 'removes the error-state machine a create Beam refused left on the account quota refusal',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create records an error-state machine before
         answering the real account quota refusal.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            newEndsInError: { message: REAL_ACCOUNT_QUOTA_MESSAGE, },
          },
        },);
        /**
         What this refused create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '4',
            '--memory',
            '8',
            '--quota-wait-seconds',
            '0',
            'dev-refused',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('the account\'s processors are all in use',);
        /**
         World after the refused create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-refused'],).toBeUndefined();
        /**
         Calls the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function removed(call,) {
          /**
           The words after `vm`.
           */
          const after = call.slice(call.indexOf('vm',),);
          return (after[1] === 'rm') && (after[2] === 'mvm-dev-refused');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'waits for room under the account processor quota and retries the same request until Beam accepts it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first create answers the account processor quota
         refusal and whose next create has room.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { quotaRefusalsBeforeRoom: 2, },
        },);
        /**
         What this waiting create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--vcpus',
            '2',
            '--memory',
            '4',
            '--quota-wait-seconds',
            UNDECIDING_QUOTA_WAIT_SECONDS,
            'dev-quota-room',
          ],
          env: {
            ...beamEnv({ state, }),
            MVM_BEAM_QUOTA_RETRY_MS: '1',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        console.log('BEAM-REAL-OUTPUT\n' + result.stdout + '\nBEAM-REAL-END',);
        expect(result.stdout,).toContain('waiting for room on Beam',);
        expect(result.stdout,).toContain('--backend auto asks every place',);
        expect(result.stdout,).toContain('the account holds 30 vCPUs',);
        expect(result.stdout,).toContain('this create asks for 2 vCPUs',);
        expect(result.stdout,).toContain('1 try in',);
        expect(result.stdout,).toContain('Beam holds 0 vCPUs (0 under caller\'s prefix "dev-")',);
        expect(result.stdout,).toContain('a smaller --vcpus than 2 finds room sooner',);
        expect(result.stdout,).toContain('--quota-wait-seconds',);
        expect(result.stdout,).toContain('Beam accepted mvm-dev-quota-room',);
        /**
         Tiers this create tried, in order, which keeps retrying the same tier.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'spot',
          'spot',
        ],);
        /**
         World after the create got room.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-quota-room']?.spec.cpu,).toBe(2_000,);
        expect(world.machines['mvm-dev-quota-room']?.spec.memory,).toBe(4_096,);
      },
    },),
    it({
      name: 'stops at its deadline when the account processor quota stays full',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: FIRST_QUOTA_DEADLINE_MS,
          reached: async function stoppedAfterARetry(deadlineMs,) {
            await using sandbox = await createSandbox({},);
            /**
             State directory whose creates keep answering the account processor
             quota refusal.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: { quotaRefusalsBeforeRoom: 100, },
            },);
            /**
             What this create printed when its deadline passed.
             */
            const result = await runBeamCli({
              args: [
                'create',
                '--vcpus',
                '2',
                '--memory',
                '4',
                '--quota-wait-seconds',
                String(deadlineMs / MS_PER_SECOND,),
                'dev-quota-deadline',
              ],
              env: beamEnv({ state, }),
              sandbox,
            },);
            /**
             Creates tried: the first refusal, then at least one retry before the
             deadline.
             */
            const attempts = newCalls({ calls: await beamCalls({ state, },), },);
            // The deadline is to run out after a retry, so a run too slow to retry
            // under it is repeated under a longer one.
            if (attempts.length < 2)
              return false;
            expect(result.exitCode,).not.toBe(0,);
            expect(result.stderr,).toContain('the account\'s processors are all in use',);
            expect(result.stderr,).toContain('deadline',);
            /**
             World after the deadline: no machine was made.
             */
            const world = await readBeamWorld({ state, },);
            expect(world.machines['mvm-dev-quota-deadline'],).toBeUndefined();
            return true;
          },
        },);
      },
    },),
    it({
      name: 'ends a wait for quota room on SIGTERM',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose creates keep refusing for the account processor
         quota until the wait is signalled.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { quotaRefusalsBeforeRoom: 100, },
        },);
        /**
         Child process while it waits for room, and its ending.
         */
        const { child, ended, } = await startInterruptedCreate({
          args: [
            'create',
            '--vcpus',
            '2',
            '--memory',
            '4',
            '--quota-wait-seconds',
            UNDECIDING_QUOTA_WAIT_SECONDS,
            'dev-quota-sigterm',
          ],
          env: beamEnv({ state, }),
          readyText: 'waiting for room on Beam',
          sandbox,
          state,
        },);
        child.kill('SIGTERM',);
        /**
         How the waiting child ended.
         */
        const ending = await ended;
        expect(ending.signal,).toBe('SIGTERM',);
        expect(ending.stderr,).toContain('interrupted by SIGTERM',);
        /**
         World after the interrupted wait: no machine was made.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-quota-sigterm'],).toBeUndefined();
      },
    },),
    it({
      name: 'passes --quota-wait-seconds through a run that creates an ephemeral Beam machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first ephemeral create answers the quota
         refusal and whose next has room.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { quotaRefusalsBeforeRoom: 1, },
        },);
        /**
         What this waiting run printed.
         */
        const result = await runBeamCli({
          args: [
            'run',
            '--quota-wait-seconds',
            UNDECIDING_QUOTA_WAIT_SECONDS,
            '--',
            'true',
          ],
          env: {
            ...beamEnv({ state, }),
            MVM_BEAM_DESTROY_POLL_MS: '1',
            MVM_BEAM_QUOTA_RETRY_MS: '1',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('waiting for room on Beam',);
        expect(result.stderr,).toContain('Beam accepted mvm-',);
        /**
         Creates tried: the refusal then the retry that got room.
         */
        const attempts = newCalls({ calls: await beamCalls({ state, },), },);
        expect(attempts,).toHaveLength(2,);
        /**
         World after the run: the ephemeral machine was destroyed.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
      },
    },),
    it({
      name: 'removes the error-state machine a generic refused create left and says when that removal failed',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create records an error-state machine and fails
         with a generic message.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            newEndsInError: { message: 'VM failed to start', },
          },
        },);
        /**
         What this refused create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev-failed',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('VM failed to start',);
        /**
         World after the refused create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-failed'],).toBeUndefined();
        /**
         State directory whose rm also refuses, so the error-state machine stays.
         */
        const stuckState = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            newEndsInError: { message: 'VM failed to start', },
            rmFails: true,
          },
        },);
        /**
         What this create whose removal failed printed.
         */
        const stuck = await runBeamCli({
          args: [
            'create',
            'dev-stuck',
          ],
          env: beamEnv({ state: stuckState, }),
          sandbox,
        },);
        expect(stuck.exitCode,).not.toBe(0,);
        expect(stuck.stderr,).toContain('Removing mvm-dev-stuck also failed',);
        expect(stuck.stderr,).toContain('mvm --backend beam list',);
        expect(stuck.stderr,).toContain('mvm --backend beam destroy dev-stuck',);
        /**
         World after the create whose removal failed.
         */
        const stuckWorld = await readBeamWorld({ state: stuckState, },);
        expect(stuckWorld.machines['mvm-dev-stuck']?.status,).toBe('error',);
      },
    },),
    it({
      name: 'removes the error-state machine a create answer reports on a zero status',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create answers a JSON record whose state is error.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            newEndsInError: {
              exitStatus: 0,
              message: 'VM failed to start',
            },
          },
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev-error-answer',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('state error',);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-error-answer'],).toBeUndefined();
      },
    },),
    it({
      name: 'removes the machine a capacity refusal left before trying the next tier',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose every tier records an error-state machine and
         answers a capacity refusal.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            newEndsInError: { message: 'no spare capacity', },
          },
        },);
        /**
         What this refused create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev-capacity',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('no Beam tier could take a machine',);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-capacity'],).toBeUndefined();
        /**
         Tiers this create tried, in order.
         */
        const tiers = newCalls({ calls: await beamCalls({ state, },), },)
          .map(function tierOf(call,) {
            return tierOfNewCall({ call, },);
          },);
        expect(tiers,).toEqual([
          'spot',
          'shared',
          'performance',
        ],);
      },
    },),
    it({
      name: 'refuses a location before any Beam call, because Beam places machines itself',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            '--location',
            'bhs5',
            'dev-located',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('drop --location "bhs5"',);
        expect(await beamCalls({ state, },),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a guest with no network device and a named size before any Beam call',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         The network refusal.
         */
        const network = await runBeamCli({
          args: [
            'create',
            '--network',
            'none',
            'dev-quiet',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(network.exitCode,).not.toBe(0,);
        expect(network.stderr,).toContain('network',);
        /**
         The named-size refusal.
         */
        const named = await runBeamCli({
          args: [
            'create',
            '--server-type',
            'b3-8',
            'dev-named',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(named.exitCode,).not.toBe(0,);
        expect(named.stderr,).toContain('Beam has no server types to name',);
        expect(await beamCalls({ state, },),).toEqual([],);
      },
    },),
    it({
      name: 'leaves a standing machine alone when a same-name create is refused',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine already under the requested name.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev-taken': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev-taken',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         What this refused create printed.
         */
        const result = await runBeamCli({
          args: [
            'create',
            'dev-taken',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('name already exists',);
        expect(result.stderr,).toContain('mvm --backend beam list',);
        expect(result.stderr,).toContain('mvm --backend beam destroy dev-taken',);
        /**
         World after the refused create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-taken'],).toBeDefined();
        /**
         Every recorded call.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function removed(call,) {
          /**
           The words after `vm`.
           */
          const after = call.slice(call.indexOf('vm',),);
          return after[1] === 'rm';
        },),).toBe(false,);
      },
    },),
    it({
      name: 'removes the machine it made when a create is ended by SIGTERM midway',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create never answers.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: { newHangs: true, },
          sandbox,
        },);
        /**
         Child process and its ending.
         */
        const { child, ended, } = await startInterruptedCreate({
          args: [
            'create',
            'dev-sigterm',
          ],
          env: beamEnv({ state, }),
          sandbox,
          state,
        },);
        child.kill('SIGTERM',);
        /**
         How the child ended.
         */
        const ending = await ended;
        expect((ending.status === 0) && (ending.signal === null),).toBe(false,);
        expect(ending.stderr,).toContain('mvm-dev-sigterm was removed',);
        /**
         World after the interrupted create.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-sigterm'],).toBeUndefined();
        /**
         Calls recorded after the interruption.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function removed(call,) {
          /**
           The words after `vm`.
           */
          const after = call.slice(call.indexOf('vm',),);
          return (after[1] === 'rm') && (after[2] === 'mvm-dev-sigterm');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'asks Beam for a TTL on every create, so a machine whose maker is killed stops by itself',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create never answers.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: { newHangs: true, },
          sandbox,
        },);
        /**
         Child process and its ending.
         */
        const { child, ended, } = await startInterruptedCreate({
          args: [
            'create',
            'dev-sigkill',
          ],
          env: beamEnv({ state, }),
          sandbox,
          state,
        },);
        child.kill('SIGKILL',);
        await ended;
        /**
         World after the maker was killed without a chance to clean up.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev-sigkill'],).toBeDefined();
        /**
         The create call the stand-in recorded.
         */
        const [createCall] = newCalls({ calls: await beamCalls({ state, },), },);
        expect(createCall,).toBeDefined();
        /**
         Where `--ttl` stands in that call.
         */
        const at = createCall?.indexOf('--ttl',) ?? (-1);
        expect(at,).toBeGreaterThanOrEqual(0,);
        /**
         The TTL the create asked for.
         */
        const ttl = Number(createCall?.[at + 1] ?? '0',);
        expect(ttl,).toBeGreaterThan(0,);
        expect(world.machines['mvm-dev-sigkill']?.spec.idle_timeout,).toBe(ttl,);
      },
    },),
  ],
},);

await describe({
  name: 'Beam exec, file transfer and list',
  concurrency: 8,
  children: [
    it({
      name: 'returns the guest command\'s exit code and both streams',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one machine and an exec reply.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: {
            execReply: {
              exit_code: 7,
              stderr: 'err-line\n',
              stdout: 'out-line\n',
            },
          },
          sandbox,
        },);
        /**
         What this exec printed and its status.
         */
        const result = await runBeamCli({
          args: [
            'exec',
            'dev',
            '--',
            'uname -a',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(7,);
        expect(result.stdout,).toContain('out-line',);
        expect(result.stderr,).toContain('err-line',);
        /**
         Calls this exec made.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function isExec(call,) {
          /**
           The words after `vm exec`.
           */
          const after = afterVmSubcommand({ call, },);
          return (after[0] === '--cwd')
            && (after[2] === 'mvm-dev')
            && (after[4] === 'sh')
            && (after[5] === '-c')
            && (after[6] === 'uname -a');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'wakes a paused machine for mvm exec, so a command works as on a running one',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one paused machine that resumes on access.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              status: 'paused',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'awake\n',
            },
          },
          sandbox,
        },);
        /**
         What this exec printed and its status.
         */
        const result = await runBeamCli({
          args: [
            'exec',
            'dev',
            '--',
            'echo awake',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('awake',);
        /**
         World after the command ran.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev']?.status,).toBe('running',);
      },
    },),
    it({
      name: 'lets a command wake a machine mvm created after it pauses',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory this case creates its machine in.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'awake-after-create\n',
            },
          },
          sandbox,
        },);
        /**
         What this create printed.
         */
        const created = await runBeamCli({
          args: [
            'create',
            'dev',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(created.exitCode,).toBe(0,);
        /**
         World after the create.
         */
        const world = await readBeamWorld({ state, },);
        /**
         The machine the create wrote.
         */
        const machine = world.machines['mvm-dev'];
        if (machine === undefined)
          throw new Error('the create wrote no machine for mvm-dev',);
        await updateBeamWorld({
          change: function pauseMachine(current,) {
            /**
             Machine record as it stands under the lock.
             */
            const held = current.machines['mvm-dev'] ?? machine;
            return {
              ...current,
              machines: {
                ...current.machines,
                'mvm-dev': {
                  ...held,
                  status: 'paused',
                },
              },
            };
          },
          state,
        },);
        /**
         What this exec printed and its status.
         */
        const result = await runBeamCli({
          args: [
            'exec',
            'dev',
            '--',
            'echo awake',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('awake-after-create',);
        /**
         World after the command woke the paused machine.
         */
        const after = await readBeamWorld({ state, },);
        expect(after.machines['mvm-dev']?.status,).toBe('running',);
      },
    },),
    it({
      name: 'wakes a paused machine for mvm push and mvm pull alike',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one paused machine that resumes on access.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              status: 'paused',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         Bytes pushed and expected back.
         */
        const payload = Buffer.from('paused-machine-bytes',);
        /**
         Host path the bytes are read from.
         */
        const hostPath = join(
          sandbox.home,
          'paused-in.bin',
        );
        /**
         Host path the bytes are written to.
         */
        const outPath = join(
          sandbox.home,
          'paused-out.bin',
        );
        await writeFile(
          hostPath,
          payload,
        );
        /**
         The push's result.
         */
        const pushed = await runBeamCli({
          args: [
            'push',
            'dev',
            hostPath,
            '/root/paused.bin',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pushed.exitCode,).toBe(0,);
        /**
         World after the push woke the machine.
         */
        const afterPush = await readBeamWorld({ state, },);
        expect(afterPush.machines['mvm-dev']?.status,).toBe('running',);
        await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              status: 'paused',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         The pull's result.
         */
        const pulled = await runBeamCli({
          args: [
            'pull',
            'dev',
            '/root/paused.bin',
            outPath,
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect(await readFile(outPath,),).toEqual(payload,);
        /**
         World after the pull woke the machine.
         */
        const afterPull = await readBeamWorld({ state, },);
        expect(afterPull.machines['mvm-dev']?.status,).toBe('running',);
      },
    },),
    it({
      name: 'refuses an interactive shell, which would need SSH, before any Beam call',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         What this shell printed.
         */
        const result = await runBeamCli({
          args: [
            'shell',
            'dev',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('interactive shell',);
        expect(result.stderr,).toContain('--no-ssh',);
        expect(await beamCalls({ state, },),).toEqual([],);
      },
    },),
    it({
      name: 'pushes a binary file into the guest and pulls the same bytes back',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         Bytes pushed and expected back.
         */
        const payload = Buffer.from([
          0x00,
          0x01,
          0x7F,
          0x80,
          0xFF,
          0x0A,
        ],);
        /**
         Host path the bytes are read from.
         */
        const hostPath = join(
          sandbox.home,
          'in.bin',
        );
        /**
         Host path the bytes are written to.
         */
        const outPath = join(
          sandbox.home,
          'out.bin',
        );
        await writeFile(
          hostPath,
          payload,
        );
        /**
         The push's result.
         */
        const pushed = await runBeamCli({
          args: [
            'push',
            'dev',
            hostPath,
            '/root/in.bin',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pushed.exitCode,).toBe(0,);
        /**
         The pull's result.
         */
        const pulled = await runBeamCli({
          args: [
            'pull',
            'dev',
            '/root/in.bin',
            outPath,
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect(await readFile(outPath,),).toEqual(payload,);
      },
    },),
    it({
      name: 'pushes a file above the compression floor as one gzip stream and pulls it back',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         Bytes above the compression floor but below the range target, so the
         push uses one compressed stream.
         */
        const payload = Buffer.alloc(1_500_000, 0x5A,);
        payload[0] = 0x11;
        payload[payload.length - 1] = 0xEE;
        /**
         Host path the bytes are read from.
         */
        const hostPath = join(
          sandbox.home,
          'compressed-in.bin',
        );
        /**
         Host path the bytes are written to.
         */
        const outPath = join(
          sandbox.home,
          'compressed-out.bin',
        );
        await writeFile(
          hostPath,
          payload,
        );
        /**
         The push's result.
         */
        const pushed = await runBeamCli({
          args: [
            'push',
            'dev',
            hostPath,
            '/root/compressed.bin',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pushed.exitCode,).toBe(0,);
        /**
         The pull's result.
         */
        const pulled = await runBeamCli({
          args: [
            'pull',
            'dev',
            '/root/compressed.bin',
            outPath,
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect(await readFile(outPath,),).toEqual(payload,);
      },
    },),
    it({
      name: 'pulls a file larger than one chunk back as the same bytes, without overlap or loss',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         Bytes larger than one returned chunk, with distinct values at both edges.
         */
        const payload = Buffer.alloc(PULL_CHUNK_BYTES + 1_024, 0x5A,);
        payload[0] = 0x01;
        payload[payload.length - 1] = 0xFE;
        /**
         Host path the bytes are read from.
         */
        const hostPath = join(
          sandbox.home,
          'chunked-in.bin',
        );
        /**
         Host path the bytes are written to.
         */
        const outPath = join(
          sandbox.home,
          'chunked-out.bin',
        );
        await writeFile(
          hostPath,
          payload,
        );
        /**
         The push's result.
         */
        const pushed = await runBeamCli({
          args: [
            'push',
            'dev',
            hostPath,
            '/root/chunked.bin',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pushed.exitCode,).toBe(0,);
        /**
         The pull's result.
         */
        const pulled = await runBeamCli({
          args: [
            'pull',
            'dev',
            '/root/chunked.bin',
            outPath,
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect(await readFile(outPath,),).toEqual(payload,);
      },
    },),
    it({
      name: 'removes the temporary ranges when one compressed push range fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose compressed range guest command refuses.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: { execFailsOn: 'exec gzip -dc > "$1"', },
          sandbox,
        },);
        /**
         Host path larger than the compression floor and split into ranges.
         */
        const hostPath = join(
          sandbox.home,
          'failing-range-in.bin',
        );
        await writeFile(
          hostPath,
          Buffer.alloc(5_000_000, 0x5A,),
        );
        /**
         The push's result.
         */
        const pushed = await runBeamCli({
          args: [
            'push',
            'dev',
            hostPath,
            '/root/failing-range.bin',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pushed.exitCode,).not.toBe(0,);
        expect(pushed.stderr,).toContain('guest command failed',);
        /**
         Recorded calls, which include the range removal after the failure.
         */
        const calls = await beamCalls({ state, });
        expect(calls.some(function isRangeRemoval(call,) {
          /**
           The words after `vm exec`.
           */
          const command = afterVmSubcommand({ call, });
          return (command[6] === 'rm --force -- "$@"')
            && (command[7] === 'mvm-push-ranges');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'removes the temporary ranges when joining a compressed push fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose join guest command refuses.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: {
            execFailsOn: 'dest=$1; shift; cat -- "$@" > "$dest" && rm --force -- "$@"',
          },
          sandbox,
        },);
        /**
         Host path larger than the compression floor and split into ranges.
         */
        const hostPath = join(
          sandbox.home,
          'failing-join-in.bin',
        );
        await writeFile(
          hostPath,
          Buffer.alloc(5_000_000, 0x5A,),
        );
        /**
         The push's result.
         */
        const pushed = await runBeamCli({
          args: [
            'push',
            'dev',
            hostPath,
            '/root/failing-join.bin',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(pushed.exitCode,).not.toBe(0,);
        expect(pushed.stderr,).toContain('guest command failed',);
        /**
         Recorded calls, which include the range removal after the failed join.
         */
        const calls = await beamCalls({ state, });
        expect(calls.some(function isRangeRemoval(call,) {
          /**
           The words after `vm exec`.
           */
          const command = afterVmSubcommand({ call, });
          return (command[6] === 'rm --force -- "$@"')
            && (command[7] === 'mvm-push-ranges');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'lists mvm machines with their size and state and prints no foreign machine, id or address',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one mvm machine, one paused mvm machine and one foreign machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
            'mvm-idle': standInMachine({
              memoryGiB: 8,
              name: 'mvm-idle',
              status: 'paused',
              tier: 'spot',
              vcpus: 4,
            },),
            'foreign-machine': standInMachine({
              memoryGiB: 2,
              name: 'foreign-machine',
              tier: 'shared',
              vcpus: 1,
            },),
          },
          sandbox,
        },);
        /**
         What this listing printed.
         */
        const result = await runBeamCli({
          args: ['list',],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        expect(result.stdout,).toContain('running',);
        expect(result.stdout,).toContain('4 vCPUs, 8 GiB',);
        expect(result.stdout,).toContain('idle',);
        expect(result.stdout,).toContain('paused',);
        expect(result.stdout,).not.toContain('foreign-machine',);
        expect(result.stdout,).not.toContain('vm-standin',);
        expect(result.stdout,).not.toContain('2001:db8',);
      },
    },),
  ],
},);

await describe({
  name: 'Beam destroy',
  concurrency: 8,
  children: [
    it({
      name: 'ends the machine and confirms it gone from two listing reads after the rm',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine to end.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         What this destroy printed.
         */
        const result = await runBeamCli({
          args: [
            'destroy',
            'dev',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('VM dev destroyed',);
        /**
         World after the destroy.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev'],).toBeUndefined();
        /**
         Calls recorded after the rm, which show the confirmation read.
         */
        const calls = await beamCalls({ state, },);
        /**
         Where the rm call stands.
         */
        const rmAt = calls.findIndex(function isRm(call,) {
          /**
           The words after `vm`.
           */
          const after = call.slice(call.indexOf('vm',),);
          return (after[1] === 'rm') && (after[2] === 'mvm-dev');
        },);
        expect(rmAt,).toBeGreaterThanOrEqual(0,);
        /**
         Listing calls after the rm.
         */
        const listsAfter = calls.slice(rmAt + 1,)
          .filter(function isList(call,) {
            /**
             The words after `vm`.
             */
            const after = call.slice(call.indexOf('vm',),);
            return after[1] === 'list';
          },);
        expect(listsAfter.length,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'destroys a paused machine whole and confirms it gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one paused machine to end.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              status: 'paused',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         What this destroy printed.
         */
        const result = await runBeamCli({
          args: [
            'destroy',
            'dev',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('VM dev destroyed',);
        /**
         World after the destroy.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev'],).toBeUndefined();
      },
    },),
    it({
      name: 'a destroy whose rm fails says so and leaves the machine and its host folder',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose rm refuses.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          scenario: { rmFails: true, },
          sandbox,
        },);
        /**
         Folder this host kept under the machine's name.
         */
        const folder = join(
          sandbox.vms,
          'dev',
        );
        await mkdir(
          folder,
          { recursive: true, },
        );
        await writeFile(
          join(
            folder,
            'kept.txt',
          ),
          'kept',
        );
        /**
         What this destroy printed and its status.
         */
        const result = await runBeamCli({
          args: [
            'destroy',
            'dev',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('did not confirm it gone',);
        expect(result.stderr,).toContain('mvm --backend beam destroy dev',);
        expect(await readFile(
          join(
            folder,
            'kept.txt',
          ),
          'utf8',
        ),).toBe('kept',);
        /**
         World after the failed destroy.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev'],).toBeDefined();
      },
    },),
    it({
      name: 'refuses the identifier reading and does not remove anything',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         What this destroy printed.
         */
        const result = await runBeamCli({
          args: [
            'destroy',
            '--by',
            'id',
            'dev',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('looks no machine up by an identifier',);
        /**
         World after the refusal.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dev'],).toBeDefined();
      },
    },),
    it({
      name: 'refuses a name no machine and no folder carries',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding no machines.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         Folder this host would keep under the missing machine's name.
         */
        const folder = join(
          sandbox.vms,
          'missing',
        );
        /**
         What this destroy printed.
         */
        const result = await runBeamCli({
          args: [
            'destroy',
            'missing',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('no mvm-managed Beam machine named missing',);
        expect(result.stderr,).toContain(folder,);
      },
    },),
    it({
      name: 'destroy --all ends every mvm machine, leaves a foreign one standing and sweeps the host folders',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding two mvm machines and one foreign machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-a': standInMachine({
              memoryGiB: 4,
              name: 'mvm-a',
              tier: 'spot',
              vcpus: 2,
            },),
            'mvm-b': standInMachine({
              memoryGiB: 4,
              name: 'mvm-b',
              tier: 'spot',
              vcpus: 2,
            },),
            'foreign-c': standInMachine({
              memoryGiB: 4,
              name: 'foreign-c',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          sandbox,
        },);
        /**
         Folder this host kept under one machine's name.
         */
        const folder = join(
          sandbox.vms,
          'a',
        );
        await mkdir(
          folder,
          { recursive: true, },
        );
        await writeFile(
          join(
            folder,
            'kept.txt',
          ),
          'kept',
        );
        /**
         What this sweep printed.
         */
        const result = await runBeamCli({
          args: [
            'destroy',
            '--all',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         World after the sweep.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-a'],).toBeUndefined();
        expect(world.machines['mvm-b'],).toBeUndefined();
        expect(world.machines['foreign-c'],).toBeDefined();
        /**
         Whether the folder under the machine's name is still there.
         */
        let folderError = '';
        try {
          await access(folder,);
        }
        catch (error: unknown) {
          folderError = caughtValueText(error,);
        }
        expect(folderError,).not.toBe('',);
      },
    },),
  ],
},);

await describe({
  name: 'Beam one-shot run, clone, sizes and update',
  concurrency: 8,
  children: [
    it({
      name: 'runs one command in a fresh machine and destroys it after',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with an exec reply.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'guest-said-hello\n',
            },
          },
          sandbox,
        },);
        /**
         What this one-shot run printed.
         */
        const result = await runBeamCli({
          args: [
            'run',
            '--',
            'echo hello',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('guest-said-hello',);
        /**
         World after the run.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
      },
    },),
    it({
      name: 'a run whose destroy is not confirmed says so on standard error and ends 3',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose rm refuses.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: {
            execReply: {
              exit_code: 0,
              stderr: '',
              stdout: 'guest-said-hello\n',
            },
            rmFails: true,
          },
          sandbox,
        },);
        /**
         What this one-shot run printed and its status.
         */
        const result = await runBeamCli({
          args: [
            'run',
            '--',
            'echo hello',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(3,);
        expect(result.stdout,).toContain('guest-said-hello',);
        expect(result.stderr,).toContain('did not confirm it gone',);
        expect(result.stderr,).toContain('mvm --backend beam destroy',);
        /**
         World after the run.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,).length,).toBe(1,);
      },
    },),
    it({
      name: 'clones by Beam fork and refuses a named size or no-network clone before any call',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding a source machine.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-source': standInMachine({
              memoryGiB: 4,
              name: 'mvm-source',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          sandbox,
        },);
        /**
         The clone's result.
         */
        const cloned = await runBeamCli({
          args: [
            'create',
            '--from',
            'source',
            'dest',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(cloned.exitCode,).toBe(0,);
        /**
         World after the clone.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-dest'],).toBeDefined();
        /**
         The clone refused for no network device.
         */
        const noNetwork = await runBeamCli({
          args: [
            'create',
            '--from',
            'source',
            '--network',
            'none',
            'dest-quiet',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(noNetwork.exitCode,).not.toBe(0,);
        /**
         The clone refused for a named size.
         */
        const named = await runBeamCli({
          args: [
            'create',
            '--from',
            'source',
            '--server-type',
            'b3-8',
            'dest-named',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(named.exitCode,).not.toBe(0,);
        expect(named.stderr,).toContain('clone',);
      },
    },),
    it({
      name: 'sizes prints the allocation and each tier\'s hourly cost without asking Beam anything, and refuses a named size',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         What sizes printed for an explicit size.
         */
        const result = await runBeamCli({
          args: [
            'sizes',
            '--vcpus',
            '4',
            '--memory',
            '8',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('* on Beam\'s spot tier',);
        expect(result.stdout,).toContain('<- the one a create would take',);
        expect(result.stdout,).toContain('on Beam\'s shared tier',);
        expect(result.stdout,).toContain('on Beam\'s performance tier',);
        expect(result.stdout,).toContain(`read on ${FIXTURE_PRICE_READ_ON}`,);
        /**
         What sizes printed with no numbers.
         */
        const defaulted = await runBeamCli({
          args: ['sizes',],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(defaulted.stdout,).toContain('the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number)',);
        /**
         The named-size refusal.
         */
        const named = await runBeamCli({
          args: [
            'sizes',
            '--server-type',
            'b3-8',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(named.exitCode,).not.toBe(0,);
        expect(named.stderr,).toContain('Beam has no server types to name',);
        /**
         The location refusal.
         */
        const located = await runBeamCli({
          args: [
            'sizes',
            '--location',
            'bhs5',
          ],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(located.exitCode,).not.toBe(0,);
        expect(located.stderr,).toContain('drop --location "bhs5"',);
        expect(await beamCalls({ state, },),).toEqual([],);
      },
    },),
    it({
      name: 'update reads the listing and reports that Beam manages images server-side',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of this case.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-dev': standInMachine({
              memoryGiB: 8,
              name: 'mvm-dev',
              tier: 'spot',
              vcpus: 4,
            },),
          },
          sandbox,
        },);
        /**
         What update printed.
         */
        const result = await runBeamCli({
          args: ['update',],
          env: beamEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Beam manages images server-side',);
      },
    },),
  ],
},);
