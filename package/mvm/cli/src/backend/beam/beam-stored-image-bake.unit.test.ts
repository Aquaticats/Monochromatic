/**
 Controls for the Beam dev-tools template bake: one small spot plain machine,
 the recipe, the machine-trace clearing script, a sealed template carrying its
 time and digest, machine removal, one bake per backend, cleanup on failure and
 interruption, and a detached unit start that never holds the create up.

 Every case runs against `fixture.beam-cli-stand-in.ts` in a disposable home.

 @module
 */

import {
  access,
  appendFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  bakeBeamDevToolsImage,
  BEAM_BAKE_ROOT_ENV,
  BEAM_BAKE_UNIT,
  beamBakeMachineNameOf,
  beamDevToolsTemplateDescriptionOf,
  beamDevToolsTemplateNameOf,
  startBeamDevToolsImageBake,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  installFakeSystemdRun,
  runCli,
  type Sandbox,
  systemdRunCalls,
} from '../../fixture.cli-harness.ts';
import {
  CLAIM_DELAY_ENV,
  STARTS_ARRIVED_FILE,
  STARTS_TO_MEET_ENV,
} from '../../fixture.fake-systemd-run.ts';
import {
  waitForStandInCalls,
  waitForSystemdRunCalls,
} from '../../fixture.wait-for-systemd-run-calls.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './fixture.beam-world.ts';
import { it, } from '../../fixture.test-limits.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';

//region Fixtures

/**
 Recipe digest every bake case carries.
 */
const DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Fixed time the bake cases judge made-at times against.
 */
const FIXED_NOW_MS = 1_766_500_000_000;

/**
 Repository root holding the lock file a bake reads when no recipe is given,
 found from wherever the test runner started the file.
 */
const REPOSITORY_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Starts the held fake `systemd-run` waits for before it records its own: itself,
 and the one the case stands in for by releasing it.
 */
const STARTS_A_HELD_RECORD_NEEDS = 2;

/**
 A logger that writes nothing, for direct bake calls.
 */
const QUIET_LOG = {
  debug() {},
  info() {},
};

/**
 Sets one environment variable for a `using` scope and restores it after.

 @param name - variable to set

 @param value - value to set, or nothing to remove it

 @returns disposable restoring the variable

 @example
 ```ts
 using _env = withEnvironment({ name: 'MVM_BEAM_DATA_DIR', value: directory });
 ```
 */
function withEnvironment({
  name,
  value,
}: {
  readonly name: string;
  readonly value?: string;
},): Disposable {
  /**
   Value the variable held before this scope.
   */
  const prior = process.env[name];
  if (value === undefined)
    Reflect.deleteProperty(process.env, name,);
  else
    process.env[name] = value;
  return {
    [Symbol.dispose](): void {
      if (prior === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = prior;
    },
  };
}

/**
 Sets several environment variables for a `using` scope and restores them after.

 @param values - variables to set, with absent values removing the variable

 @returns disposable restoring every variable it set

 @example
 ```ts
 using _env = withEnvironments({ values: { MVM_BEAM_COMMAND: 'stand-in' } });
 ```
 */
function withEnvironments({ values, }: { readonly values: Readonly<Record<string, string>>; },): Disposable {
  /**
   Disposables restoring each variable.
   */
  const disposables = Object.entries(values,)
    .map(function setOne([name, value,],) {
      return withEnvironment({
        name,
        value,
      },);
    },);
  return {
    [Symbol.dispose](): void {
      for (const disposable of disposables.toReversed())
        disposable[Symbol.dispose]();
    },
  };
}

/**
 Sets every process variable a direct bake call needs to reach the stand-in and
 restores them when the scope ends.

 @param sandbox - sandbox holding the disposable data folder

 @param state - stand-in state directory

 @returns disposable restoring every variable it set

 @example
 ```ts
 using _env = withBakeEnvironment({ sandbox, state });
 ```
 */
function withBakeEnvironment({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Disposable {
  /**
   Directory holding the bake lock.
   */
  const dataDir = join(
    sandbox.home,
    'beam-data',
  );
  /**
   Variables to set from the stand-in and this case's data folder.
   */
  const values: Record<string, string> = {
    ...beamEnv({ state, }),
    MVM_BEAM_DATA_DIR: dataDir,
  };
  /**
   Disposables restoring each variable.
   */
  const disposables = Object.entries(values,)
    .map(function setOne([name, value,],) {
      return withEnvironment({
        name,
        value,
      },);
    },);
  return {
    [Symbol.dispose](): void {
      for (const disposable of disposables.toReversed())
        disposable[Symbol.dispose]();
    },
  };
}

/**
 Whether a recorded Beam call starts the named `vm` subcommand words.

 @param call - one recorded argument vector

 @param words - subcommand words after `vm`

 @returns whether the vector has those words in order after `vm`
 */
function isBeamVmCommand({
  call,
  words,
}: {
  readonly call: readonly string[];
  readonly words: readonly string[];
},): boolean {
  /**
   Position of the `vm` subcommand word in this vector.
   */
  const at = call.indexOf('vm',);
  if (at === (-1))
    return false;
  return words.every(function matchesWord(word, index,) {
    return call[at + 1 + index] === word;
  },);
}

/**
 Whether one path exists.

 @param path - path to check

 @returns whether the path can be reached

 @example
 ```ts
 await fileExists('/some/path');
 ```
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

//endregion Fixtures

await describe({
  name: 'Beam dev-tools template bake',
  concurrency: 1,
  children: [
    it({
      name: 'bakes a small spot plain machine, runs recipe then clearing, saves a sealed template, removes the machine and releases the lock',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Recipe this bake runs.
         */
        const recipe = {
          digest: DIGEST,
          script: 'echo direct-recipe-marker',
        };
        /**
         State directory holding no machine.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        using _env = withBakeEnvironment({
          sandbox,
          state,
        },);
        /**
         What the bake answered.
         */
        const outcome = await bakeBeamDevToolsImage({
          nowMs: FIXED_NOW_MS,
          recipe,
          rl: QUIET_LOG,
        },);
        /**
         Expected sealed template name.
         */
        const expectedName = beamDevToolsTemplateNameOf({
          digest: DIGEST,
          madeAtMs: FIXED_NOW_MS,
        },);
        /**
         Expected bake machine full name.
         */
        const expectedMachine = beamBakeMachineNameOf({
          digest: DIGEST,
          nowMs: FIXED_NOW_MS,
        },);
        expect(outcome,).toEqual({
          digest: DIGEST,
          state: 'baked',
          templateName: expectedName,
        },);
        /**
         World after the bake.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
        expect(Object.keys(world.templates ?? {},),).toEqual([expectedName,],);
        /**
         Saved template record.
         */
        const saved = world.templates?.[expectedName];
        expect(typeof saved,).toBe('object',);
        if ((typeof saved) === 'object') {
          expect(saved.description,).toContain(DIGEST,);
          expect(saved.createdAtMs,).toBeGreaterThan(0,);
        }
        /**
         Every call the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        /**
         The temporary machine create call.
         */
        const createCall = calls.find(function isCreate(call,) {
          return isBeamVmCommand({ call, words: ['new'], },);
        },);
        expect(createCall,).toContain('--cpu',);
        expect(createCall,).toContain('2',);
        expect(createCall,).toContain('--memory',);
        expect(createCall,).toContain('4096',);
        expect(createCall,).toContain('--cpu-tier',);
        expect(createCall,).toContain('spot',);
        expect(createCall,).toContain('--no-desktop',);
        expect(createCall,).toContain('--no-ssh',);
        expect(createCall,).toContain(expectedMachine,);
        expect(createCall,).not.toContain('--template',);
        expect(createCall,).not.toContain('--image',);
        expect(expectedMachine.length,).toBe(24,);
        /**
         Guest exec calls, in order.
         */
        const execCalls = calls.filter(function isExec(call,) {
          return isBeamVmCommand({ call, words: ['exec'], },);
        },);
        expect(execCalls,).toHaveLength(2,);
        expect(execCalls[0]?.join('\n',),).toContain(recipe.script,);
        expect(execCalls[1]?.join('\n',),).toContain('/etc/machine-id',);
        expect(execCalls[1]?.join('\n',),).toContain('sync',);
        /**
         Template create call.
         */
        const templateCall = calls.find(function isTemplateCreate(call,) {
          return isBeamVmCommand({ call, words: ['template', 'create'], },);
        },);
        expect(templateCall,).toContain(expectedName,);
        expect(templateCall,).toContain('--description',);
        expect(templateCall?.join('\n',),).toContain(DIGEST,);
        /**
         Machine removal call.
         */
        const removeCall = calls.find(function isRemove(call,) {
          return isBeamVmCommand({ call, words: ['rm'], },);
        },);
        expect(removeCall,).toContain(expectedMachine,);
        expect(
          await fileExists(join(
            sandbox.home,
            'beam-data',
            'stored-image-bake-beam.lock',
          ),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'ends at once with one line and bakes nothing when the newest stored template is already from this bake\'s recipe',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Time the stored template and the bake are judged at.
         */
        const nowMs = Date.now();
        /**
         Time the stored template was made.
         */
        const madeAtMs = nowMs - 3_600_000;
        /**
         Name of the fresh template of this bake's recipe.
         */
        const templateName = beamDevToolsTemplateNameOf({ digest: DIGEST, madeAtMs, },);
        /**
         State directory holding one fresh template of this bake's recipe.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            templates: {
              [templateName]: {
                createdAtMs: madeAtMs,
                description: beamDevToolsTemplateDescriptionOf({ digest: DIGEST, madeAtMs, },),
              },
            },
          },
        },);
        using _env = withBakeEnvironment({ sandbox, state, },);
        /**
         Lines the bake logged.
         */
        const lines: string[] = [];
        /**
         What the bake answered.
         */
        const outcome = await bakeBeamDevToolsImage({
          nowMs,
          recipe: {
            digest: DIGEST,
            script: 'echo direct-recipe-marker',
          },
          rl: {
            debug() {},
            info(message: string,) {
              lines.push(message,);
            },
          },
        },);
        expect(outcome,).toEqual({ state: 'already-baked', },);
        expect(lines.filter(function saysNoBake(line,) {
          return line.includes('no bake is needed',);
        },),).toHaveLength(1,);
        const calls = await beamCalls({ state, },);
        expect(calls.some(function isCreate(call,) {
          return isBeamVmCommand({ call, words: ['new'], },);
        },),).toBe(false,);
        expect(Object.keys((await readBeamWorld({ state, },)).templates ?? {},),).toEqual([templateName,],);
      },
    },),
    it({
      name: 'answers already-running for a second bake while the first holds the lock, and makes one template',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Recipe with a distinct script.
         */
        const recipe = {
          digest: DIGEST,
          script: 'echo first-bake-marker',
        };
        /**
         State whose guest exec waits long enough for a second call to meet the lock.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { execHeld: true, },
        },);
        using _env = withBakeEnvironment({
          sandbox,
          state,
        },);
        /**
         First bake, running in the background.
         */
        const first = bakeBeamDevToolsImage({
          nowMs: FIXED_NOW_MS,
          recipe,
          rl: QUIET_LOG,
        },);
        await waitForStandInCalls({
          check: function hasMachine(calls,) {
            return calls.some(function isCreate(call,) {
              return isBeamVmCommand({ call, words: ['new'], },);
            },);
          },
          missing: 'vm new call',
          readCalls: function readBeamCalls() {
            return beamCalls({ state, },);
          },
        },);
        /**
         Second bake meeting the standing lock.
         */
        const second = await bakeBeamDevToolsImage({
          nowMs: FIXED_NOW_MS,
          recipe,
          rl: QUIET_LOG,
        },);
        await releaseStandIns(state,);
        expect(second,).toEqual({ state: 'already-running', },);
        /**
         Outcome of the first bake.
         */
        const outcome = await first;
        expect(outcome.state,).toBe('baked',);
        /**
         World after both calls.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
        expect(Object.keys(world.templates ?? {},),).toHaveLength(1,);
        expect(
          await fileExists(join(
            sandbox.home,
            'beam-data',
            'stored-image-bake-beam.lock',
          ),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'a recipe failure removes the machine, leaves no template, and releases the lock',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Recipe script the stand-in refuses.
         */
        const failingScript = 'echo failing-recipe-marker';
        /**
         State whose guest refuses that exact recipe script.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { execFailsOn: failingScript, },
        },);
        using _env = withBakeEnvironment({
          sandbox,
          state,
        },);
        /**
         Error the bake threw.
         */
        let caught: unknown;
        try {
          await bakeBeamDevToolsImage({
            nowMs: FIXED_NOW_MS,
            recipe: {
              digest: DIGEST,
              script: failingScript,
            },
            rl: QUIET_LOG,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught,),).toContain('running the dev-tools recipe failed',);
        /**
         World after the failed bake.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
        expect(Object.keys(world.templates ?? {},),).toEqual([],);
        expect(
          await fileExists(join(
            sandbox.home,
            'beam-data',
            'stored-image-bake-beam.lock',
          ),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'a template creation failure removes the machine and lock and leaves no template',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State whose template creation fails after the machine was made.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { templateCreateFails: 'template store is full', },
        },);
        using _env = withBakeEnvironment({
          sandbox,
          state,
        },);
        /**
         Error the bake threw.
         */
        let caught: unknown;
        try {
          await bakeBeamDevToolsImage({
            nowMs: FIXED_NOW_MS,
            recipe: {
              digest: DIGEST,
              script: 'echo template-failure-marker',
            },
            rl: QUIET_LOG,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught,),).toContain('template store is full',);
        /**
         Every call the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        /**
         Expected sealed template name for this bake time.
         */
        const expectedName = beamDevToolsTemplateNameOf({
          digest: DIGEST,
          madeAtMs: FIXED_NOW_MS,
        },);
        expect(calls.some(function isTemplateRemove(call,) {
          return isBeamVmCommand({ call, words: ['template', 'rm', expectedName,], },);
        },),).toBe(true,);
        /**
         World after the failed bake.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
        expect(Object.keys(world.templates ?? {},),).toEqual([],);
        expect(
          await fileExists(join(
            sandbox.home,
            'beam-data',
            'stored-image-bake-beam.lock',
          ),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'an interrupted bake removes the machine, leaves no template, and releases the lock',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State whose guest exec runs long enough to interrupt.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { execHeld: true, },
        },);
        using _env = withBakeEnvironment({
          sandbox,
          state,
        },);
        /**
         Abort signal this case fires.
         */
        const abort = new AbortController();
        /**
         Bake waiting on its long guest command.
         */
        const bake = bakeBeamDevToolsImage({
          nowMs: FIXED_NOW_MS,
          recipe: {
            digest: DIGEST,
            script: 'echo interrupted-bake-marker',
          },
          rl: QUIET_LOG,
          signal: abort.signal,
        },);
        await waitForStandInCalls({
          check: function hasExec(calls,) {
            return calls.some(function isExec(call,) {
              return isBeamVmCommand({ call, words: ['exec'], },);
            },);
          },
          missing: 'vm exec call',
          readCalls: function readBeamCalls() {
            return beamCalls({ state, },);
          },
        },);
        abort.abort();
        /**
         Error the interrupted bake threw.
         */
        let caught: unknown;
        try {
          await bake;
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught,),).toContain('was interrupted',);
        /**
         World after the interrupt.
         */
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
        expect(Object.keys(world.templates ?? {},),).toEqual([],);
        expect(
          await fileExists(join(
            sandbox.home,
            'beam-data',
            'stored-image-bake-beam.lock',
          ),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'starts a detached unit and returns without waiting for a slow systemd-run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRun({ sandbox, },);
        using _env = withEnvironments({ values: {
          PATH: sandbox.bin,
          MVM_FAKE_VIRSH_DIR: sandbox.state,
          [STARTS_TO_MEET_ENV]: String(STARTS_A_HELD_RECORD_NEEDS,),
          [BEAM_BAKE_ROOT_ENV]: '/stand-in/root',
        }, },);
        /**
         Whether the start spawned a unit.
         */
        const started = await startBeamDevToolsImageBake({
          rl: QUIET_LOG,
          root: '/stand-in/root',
        },);
        expect(started,).toBe(true,);
        // The stand-in records nothing until it is released, so a start that had
        // waited for systemd-run to answer would have its record by now.
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
        await appendFile(
          join(
            sandbox.state,
            STARTS_ARRIVED_FILE,
          ),
          '.',
        );
        /**
         The recorded call's arguments once the detached stand-in wrote them.
         */
        const unitArgs = await waitForSystemdRunCalls({
          sandbox,
          unitName: BEAM_BAKE_UNIT,
        },);
        expect(unitArgs,).toContain(`--unit=${BEAM_BAKE_UNIT}`,);
        expect(unitArgs,).toContain('--user',);
        expect(unitArgs,).toContain('--collect',);
        expect(unitArgs,).toContain('--expand-environment=no',);
        expect(unitArgs,).toContain(`--setenv=${BEAM_BAKE_ROOT_ENV}=/stand-in/root`,);
        expect(unitArgs,).toContain('bake-stored-image',);
        expect(unitArgs,).toContain('beam',);
      },
    },),
    it({
      name: 'reads the repository recipe from the root environment when no recipe is given, and the next create recognizes its template digest',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory for a direct root-reading bake.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        using _env = withBakeEnvironment({
          sandbox,
          state,
        },);
        using _root = withEnvironment({
          name: BEAM_BAKE_ROOT_ENV,
          value: REPOSITORY_ROOT,
        },);
        /**
         Outcome of the bake reading the repository lock.
         */
        const outcome = await bakeBeamDevToolsImage({
          nowMs: Date.now(),
          rl: QUIET_LOG,
        },);
        expect(outcome.state,).toBe('baked',);
        if (outcome.state === 'baked') {
          expect(outcome.digest.length,).toBe(32,);
          /**
           Whether every digest character is lower-case hexadecimal.
           */
          let allHex = true;
          for (const c of outcome.digest) {
            if (!('0123456789abcdef'.includes(c,)))
              allHex = false;
          }
          expect(allHex,).toBe(true,);
          /**
           World after the bake.
           */
          const world = await readBeamWorld({ state, },);
          expect(Object.keys(world.machines,),).toEqual([],);
          expect(Object.keys(world.templates ?? {},),).toEqual([outcome.templateName,],);
          await installFakeSystemdRun({ sandbox, },);
          const after = await runCli({
            args: ['create', 'dev-after',],
            backendWords: ['--backend', 'beam',],
            env: {
              ...beamEnv({ state, }),
              MVM_DEV_TOOLS_LOCK_ROOT: REPOSITORY_ROOT,
              MVM_FAKE_VIRSH_DIR: sandbox.state,
              [CLAIM_DELAY_ENV]: '10',
            },
            sandbox,
          },);
          expect(after.exitCode,).toBe(0,);
          expect(after.stdout,).toContain(`booting the stored Beam dev-tools template ${outcome.templateName}`,);
          expect(after.stdout,).not.toContain('starts a dev-tools template bake beside itself',);
          expect(await systemdRunCalls(sandbox,),).toEqual([],);
        }
      },
    },),
  ],
},);

//endregion Fixtures
