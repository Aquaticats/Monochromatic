/**
 Cases for an incomplete Beam listing: readable owned rows survive a broken row,
 foreign rows drop out before their secondary fields are read, and strict
 callers never treat a partial inventory as proof of absence or presence.

 Every case uses the inert stand-in in `fixture.beam-cli-stand-in.ts` with its
 own disposable state folder and no real `beam` command or credential.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  beamDestroy,
  beamDestroyAll,
  beamList,
  discardBeamMachine,
  IncompleteListingError,
  machinesFromListAnswer,
  selectBackend,
  waitUntilBeamGone,
  type BeamAnswer,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
} from './fixture.beam-world.ts';

//region Fixtures

/**
 Longest one case may take that spawns the built CLI, matching the Beam
 backend suite's own bound.
 */
const CLI_CASE_TIMEOUT_MS = 120_000;

/**
 The backend words every command names.
 */
const BEAM_WORDS: readonly string[] = [
  '--backend',
  'beam',
];

/**
 Logger surface the strict wait and discard report through, writing nothing.
 */
const QUIET_LOG = {
  debug() {},
  info() {},
};

/**
 An owned Beam machine record with every size field mvm reads.
 */
const OWNED_MACHINE = {
  name: 'mvm-yd-71',
  spec: {
    cpu: 2_000,
    cpu_tier: 'spot',
    memory: 4_096,
  },
  status: 'running',
} as const;

/**
 A foreign row whose secondary fields are malformed, which must be dropped by
 its name before mvm reads them.
 */
const FOREIGN_MALFORMED_ROW = {
  name: 'other-round-71',
  spec: 'not-a-record',
  status: 42,
} as const;

/**
 A row with no readable name, carrying a provider identifier and a credential
 that no summary or diagnostic may repeat.
 */
const BROKEN_ROW = {
  id: 'vm-secret-0123456789abcdef',
  raw_credential: 'provider-secret-token',
  status: 'running',
} as const;

/**
 Builds a one-row listing answer around a chosen row.

 @param row - row the answer carries

 @returns the answer

 @example
 ```ts
 const answer = listAnswer([OWNED_MACHINE, BROKEN_ROW]);
 ```
 */
function listAnswer(rows: readonly unknown[],): BeamAnswer {
  return {
    status: 0,
    stderr: '',
    stdout: JSON.stringify(rows,),
    timedOut: false,
  };
}

/**
 Runs one operation and returns the thrown value, or empty text when it did not
 throw.

 @param run - operation to run

 @returns caught error text, or empty text

 @example
 ```ts
 const said = await thrownBy(() => beamList());
 ```
 */
async function thrownBy(run: () => unknown,): Promise<string> {
  try {
    await run();
  }
  catch (error: unknown) {
    return caughtValueText(error,);
  }
  return '';
}

/**
 Runs one operation and returns the raw caught value, or undefined when it did
 not throw.

 @param run - operation to run

 @returns the caught value, or undefined

 @example
 ```ts
 const caught = await caughtOf(() => beamList());
 ```
 */
async function caughtOf(run: () => unknown,): Promise<unknown> {
  try {
    await run();
  }
  catch (error: unknown) {
    return error;
  }
  return undefined;
}

/**
 Sets one environment variable for the duration of a `using` scope.

 @param name - variable to set

 @param value - value to set, or nothing to remove it

 @returns disposable restoring the variable

 @example
 ```ts
 using _dir = withEnv({ name: 'MVM_FAKE_BEAM_DIR', value: state });
 ```
 */
function withEnv({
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
    [Symbol.dispose]() {
      if (prior === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = prior;
    },
  };
}

/**
 Runs the built `mvm` executable against the stand-in command.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns exit status and both streams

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

//endregion Fixtures

await describe({
  name: 'Beam incomplete listing isolation',
  concurrency: 1,
  children: [
    it({
      name: 'keeps readable owned rows and reports unreadable rows without disclosing names, identifiers or raw text',
      fn: async () => {
        /**
         What reading the partial listing threw.
         */
        const caught = await caughtOf(() => machinesFromListAnswer({
          answer: listAnswer([
            OWNED_MACHINE,
            FOREIGN_MALFORMED_ROW,
            BROKEN_ROW,
          ],),
        },),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
        if (!(caught instanceof IncompleteListingError))
          return;
        expect(caught.machines,).toEqual([
          {
            memoryGiB: 4,
            name: 'yd-71',
            state: 'running',
            vcpus: 2,
          },
        ],);
        expect(caught.summary,).toContain('incomplete',);
        for (const hidden of [
          'yd-71',
          FOREIGN_MALFORMED_ROW.name,
          BROKEN_ROW.id,
          BROKEN_ROW.raw_credential,
        ]) {
          expect(caught.summary,).not.toContain(hidden,);
        }
        expect(caught.message,).not.toContain(BROKEN_ROW.raw_credential,);
      },
    },),
    it({
      name: 'drops a known foreign name before its malformed secondary fields and keeps the owned row',
      fn: async () => {
        expect(machinesFromListAnswer({
          answer: listAnswer([
            FOREIGN_MALFORMED_ROW,
            OWNED_MACHINE,
          ],),
        },),).toEqual([
          {
            fullName: 'mvm-yd-71',
            memoryGiB: 4,
            status: 'running',
            tier: 'spot',
            vcpus: 2,
          },
        ],);
      },
    },),
    it({
      name: 'keeps the existing failure when no readable owned row is known',
      fn: async () => {
        /**
         What reading the total failure threw.
         */
        const caught = await caughtOf(() => machinesFromListAnswer({
          answer: listAnswer([
            null,
            BROKEN_ROW,
          ],),
        },),);
        expect(caught,).not.toBeInstanceOf(IncompleteListingError,);
        expect(caughtValueText(caught,),).toContain('not an object',);
        expect(caughtValueText(caught,),).not.toContain(BROKEN_ROW.raw_credential,);
      },
    },),
    it({
      name: 'lists readable owned machines and carries them on the incomplete listing error',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one readable machine and one broken row.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-71': standInMachine({
              memoryGiB: 4,
              name: 'mvm-yd-71',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          scenario: {
            extraListRows: [
              FOREIGN_MALFORMED_ROW,
              BROKEN_ROW,
            ],
          },
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, },).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        /**
         What the normal backend listing threw.
         */
        const caught = await caughtOf(() => beamList(),);
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
        if (!(caught instanceof IncompleteListingError))
          return;
        expect(caught.machines,).toEqual([
          {
            memoryGiB: 4,
            name: 'yd-71',
            state: 'running',
            vcpus: 2,
          },
        ],);
        expect(caught.summary,).not.toContain('yd-71',);
        expect(caught.summary,).not.toContain(BROKEN_ROW.id,);
      },
    },),
    it({
      name: 'keeps destroy, destroy all, cleanup and presence blocked by an incomplete listing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with a readable machine and a broken row.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-71': standInMachine({
              memoryGiB: 4,
              name: 'mvm-yd-71',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          scenario: { extraListRows: [BROKEN_ROW,], },
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, },).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        expect(await thrownBy(() => beamDestroy({ word: 'yd-71', },),),).toContain('incomplete',);
        expect(await thrownBy(() => beamDestroyAll(),),).toContain('incomplete',);
        /**
         What discarding the readable machine reported.
         */
        const discard = await discardBeamMachine({
          fullName: 'mvm-yd-71',
          rl: QUIET_LOG,
        },);
        expect(discard.removed,).toBe(false,);
        expect(discard.failure,).toContain('incomplete',);
        expect(await thrownBy(() => waitUntilBeamGone({
          name: 'yd-71',
          pollMs: 1,
          rl: QUIET_LOG,
          timeoutMs: 20,
        },),),).toContain('incomplete',);
        /**
         Calls the stand-in recorded, none of which may be `vm rm`.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.some(function isRemove(call,) {
          /**
           Words after `vm`.
           */
          const after = call.slice(call.indexOf('vm',),);
          return after[1] === 'rm';
        },),).toBe(false,);
        /**
         World after the blocked strict callers.
         */
        const world = await readBeamWorld({ state, },);
        expect(world.machines['mvm-yd-71'],).toBeDefined();
      },
    },),
    it({
      name: 'keeps a template removal blocked while the machine listing cannot show whether a machine uses it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one readable machine, one kept template and a
         broken listing row.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-71': standInMachine({
              memoryGiB: 4,
              name: 'mvm-yd-71',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          scenario: {
            extraListRows: [BROKEN_ROW,],
            templates: { 'wt-0123456789ab': true, },
          },
          sandbox,
        },);
        using _env = withEnv({
          name: 'MVM_BEAM_COMMAND',
          value: beamEnv({ state, },).MVM_BEAM_COMMAND,
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_BEAM_DIR',
          value: state,
        },);
        /**
         The loaded Beam backend whose template removal must stay blocked.
         */
        const backend = await selectBackend('beam',);
        expect(await thrownBy(() => backend.removeTemplate?.({ name: 'wt-0123456789ab', },),),).toContain('incomplete',);
        expect((await readBeamWorld({ state, },)).templates?.['wt-0123456789ab'],).toBe(true,);
      },
    },),
    it({
      name: 'reports an incomplete listing at the CLI boundary without disclosing broken row details',
      timeout: CLI_CASE_TIMEOUT_MS,
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with a readable machine and a broken row.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-71': standInMachine({
              memoryGiB: 4,
              name: 'mvm-yd-71',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          scenario: { extraListRows: [BROKEN_ROW,], },
          sandbox,
        },);
        /**
         What the CLI printed.
         */
        const result = await runBeamCli({
          args: ['list',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('incomplete',);
        expect(result.stderr,).not.toContain(BROKEN_ROW.id,);
        expect(result.stderr,).not.toContain(BROKEN_ROW.raw_credential,);
      },
    },),
    it({
      name: 'prints the readable owned machine and hides a malformed foreign row on a complete listing',
      timeout: CLI_CASE_TIMEOUT_MS,
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with one readable machine and one malformed foreign row.
         */
        const state = await prepareBeamWorld({
          machines: {
            'mvm-yd-71': standInMachine({
              memoryGiB: 4,
              name: 'mvm-yd-71',
              tier: 'spot',
              vcpus: 2,
            },),
          },
          scenario: { extraListRows: [FOREIGN_MALFORMED_ROW,], },
          sandbox,
        },);
        /**
         What the CLI printed.
         */
        const result = await runBeamCli({
          args: ['list',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('yd-71',);
        expect(result.stdout,).toContain('running',);
        expect(result.stdout,).toContain('2 vCPUs, 4 GiB',);
        expect(result.stdout,).not.toContain(FOREIGN_MALFORMED_ROW.name,);
        expect(result.stdout,).not.toContain(BROKEN_ROW.id,);
      },
    },),
    it({
      name: 'continues a successful create that does not read the broken listing row',
      timeout: CLI_CASE_TIMEOUT_MS,
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with a broken listing row and no machines.
         */
        const state = await prepareBeamWorld({
          machines: {},
          scenario: { extraListRows: [BROKEN_ROW,], },
          sandbox,
        },);
        /**
         What the CLI printed.
         */
        const result = await runBeamCli({
          args: ['create', 'yd-new',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect((await readBeamWorld({ state, },)).machines['mvm-yd-new'],).toBeDefined();
      },
    },),
  ],
},);
