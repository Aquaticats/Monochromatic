/**
 Controls for `run-commit --again-when-taken-away` with one named provider: a
 command whose machine its provider took away starts again on that provider in
 another zone when one is offered; after a second loss the next machine is not
 spot; a third loss ends with status 121; a command's own 121 and a machine
 that shut itself down are not started again; and the option is refused on the
 backends whose machines nobody takes away.

 Every provider is a stand-in `run-commit` port over a disposable checkout and
 spot log, and no cloud or real machine is reached.

 @module
 */

import {
  mkdir,
  mkdtemp,
  mkdtempDisposable,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { it, } from '../../fixture.test-limits.ts';
import type {
  Backend,
  CreatedMachine,
  RunCommitCreateRequest,
  RunCommitMachineGoneReason,
  RunCommitPort,
} from '../../../dist/final/node/index.mjs';

/**
 Home folder for this test process, set before the package loads, so run records
 and provider records resolve under a disposable folder.
 */
const home = await mkdtempDisposable(join(
  scratchRoot(),
  'mvm-named-again-home-',
),);
process.env.HOME = home.path;
process.env.XDG_CACHE_HOME = join(home.path, 'cache',);

const {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  SPOT_MACHINE_LOG_DIR_ENV,
  runCommitInAMachine,
  runCommitWithPorts,
} = await import('../../../dist/final/node/index.mjs',);

//region Fixtures

/**
 Named provider words that rent a machine a provider can take away.
 */
const NAMED_PROVIDERS = ['gcloud', 'aws', 'beam',] as const;

/**
 Provider word whose machine a case runs on.
 */
type NamedProvider = typeof NAMED_PROVIDERS[number];

/**
 Zones each provider offers; Beam names no place.
 */
const ZONES_OF_PROVIDER: Readonly<Record<NamedProvider, readonly string[]>> = {
  aws: ['us-east-1a', 'us-west-2a', 'eu-west-1a',],
  beam: [],
  gcloud: ['us-central1-a', 'us-central1-b', 'us-central1-c',],
};

/**
 Command's own exit status a case returns, distinct from the gone-machine status.
 */
const COMMAND_OWN_STATUS = 7;

/**
 What one made-up command stream answers.
 */
type MadeUpOutcome =
  | {
    readonly code: number;
    readonly kind: 'exited';
  }
    | {
      readonly code: number;
      readonly detail: string;
      readonly goneReason?: RunCommitMachineGoneReason;
      readonly kind: 'connection-lost';
    };

/**
 A machine its provider took away while the command ran.
 */
const TAKEN_AWAY: MadeUpOutcome = {
  code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  detail: 'the spot machine was taken away',
  goneReason: { kind: 'spot-taken-back', },
  kind: 'connection-lost',
};

/**
 One create call a stand-in port received and the zone it made.
 */
type CreateCall = {
  readonly request: RunCommitCreateRequest;
  readonly zone?: string;
};

/**
 Builds one stand-in port for a named provider, choosing the first zone other
 than the lost one when the provider knows zones.

 @param kind - provider word this port stands for

 @param outcomes - command phase answers, in order

 @param creates - create log

 @returns the port
 */
function fakePort({
  creates,
  kind,
  outcomes,
}: {
  readonly creates: CreateCall[];
  readonly kind: NamedProvider;
  readonly outcomes: readonly MadeUpOutcome[];
},): RunCommitPort {
  /**
   Outcomes this port has not answered yet.
   */
  const queue = [...outcomes,];
  return {
    claimsGuestPhaseStart: false,
    createMachine: async function createMachine(request,): Promise<CreatedMachine> {
      /**
       Zones this provider offers, none when it names no place.
       */
      const zones = ZONES_OF_PROVIDER[kind];
      /**
       Zone of this machine: another one than the lost machine's where it can.
       */
      const zone = (zones.length === 0)
        ? undefined
        : (zones.find(function notLost(candidate,) {
          return candidate !== request.lostPlace;
        },) ?? zones[0]);
      creates.push({
        request,
        ...(zone === undefined ? {} : { zone, }),
      },);
      return {
        provider: kind,
        providerName: `mvm-${request.name}`,
        rental: (request.rental === 'on-demand') ? 'on-demand' : 'spot',
        sizeLine: `${kind} size`,
        ...(zone === undefined ? {} : { zone, }),
      };
    },
    createTemplate: async function createTemplate(): Promise<void> {},
    destroyMachine: async function destroyMachine(): Promise<void> {},
    fullNameOf: function fullNameOf(name,) {
      return `mvm-${name}`;
    },
    isRecoverableCreateFailure: function isRecoverableCreateFailure() {
      return false;
    },
    kind,
    listTemplates: async function listTemplates() {
      return [];
    },
    mayStillStandSentence: function mayStillStandSentence(name,) {
      return `may still stand: ${name}`;
    },
    pullFile: async function pullFile() {
      return Buffer.from('',);
    },
    removeTemplate: async function removeTemplate(): Promise<void> {},
    streamCommand: async function streamCommand() {
      return 0;
    },
    streamCommandOutcome: async function streamCommandOutcome({ phase, },) {
      if (phase === 'setup') {
        return {
          code: 0,
          kind: 'exited' as const,
        };
      }
      return queue.shift()
        ?? {
          code: 0,
          kind: 'exited' as const,
        };
    },
    templateBeforeCommand: true,
    validateName: function validateName(): void {},
  };
}

/**
 One case's run of a named provider through `runCommitInAMachine`.

 @param ctx - test context holding the stubbing sandbox

 @param kind - provider word the command line names

 @param outcomes - command phase answers, in order

 @param rental - rental kind the caller asks for, when any

 @returns the create calls, the command's status and the standard error text
 */
async function runNamedCase({
  ctx,
  kind,
  outcomes,
  rental,
}: {
  readonly ctx: TestContext;
  readonly kind: NamedProvider;
  readonly outcomes: readonly MadeUpOutcome[];
  readonly rental?: 'spot' | 'on-demand';
},): Promise<{
  readonly creates: readonly CreateCall[];
  readonly said: string;
  readonly status: number;
}> {
  /**
   Disposable case folder.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-named-again-',
  ),);
  await using _root = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        { force: true, recursive: true, },
      );
    },
  };
  /**
   Spot log folder.
   */
  const logDir = join(root, 'spot-log',);
  await mkdir(logDir, { recursive: true, },);
  /**
   Pushed fixture checkout.
   */
  const fixture = await copyGitRepository({ root: join(root, 'git',), },);
  /**
   Shared create log.
   */
  const creates: CreateCall[] = [];
  /**
   Stand-in port of the named provider.
   */
  const port = fakePort({
    creates,
    kind,
    outcomes,
  },);
  /**
   Stand-in backend running the core over that port as the named provider.
   */
  const backend = {
    runCommit: async function runCommit(args: Parameters<NonNullable<Backend['runCommit']>>[0],) {
      return await runCommitWithPorts({
        args: {
          ...((args.againWhenTakenAway === undefined) ? {} : { againWhenTakenAway: args.againWhenTakenAway, }),
          ...((args.rental === undefined) ? {} : { rental: args.rental, }),
          quietReport: true,
          words: args.words,
        },
        attemptsFor: function namedAttempts(input,) {
          return [{
            create: {
              ...((input.args.rental === undefined) ? {} : { rental: input.args.rental, }),
              ...((input.lostPlace === undefined) ? {} : { lostPlace: input.lostPlace, }),
            },
            port,
            provider: kind,
          },];
        },
        root: fixture.work,
        validateName: function validateName(): void {},
      },);
    },
  } as unknown as Backend;
  /**
   Standard error chunks the run wrote.
   */
  const stderr: string[] = [];
  ctx.sinon.stub(
    process.stderr,
    'write',
  )
    .callsFake(function capture(chunk: unknown,) {
      stderr.push(String(chunk,),);
      return true;
    },);
  /**
   Spot log folder override before this case.
   */
  const previousLogDir = process.env[SPOT_MACHINE_LOG_DIR_ENV];
  process.env[SPOT_MACHINE_LOG_DIR_ENV] = logDir;
  using _restore = {
    [Symbol.dispose](): void {
      process.exitCode = undefined;
      if (previousLogDir === undefined)
        Reflect.deleteProperty(
          process.env,
          SPOT_MACHINE_LOG_DIR_ENV,
        );
      else
        process.env[SPOT_MACHINE_LOG_DIR_ENV] = previousLogDir;
    },
  };
  process.exitCode = undefined;
  await runCommitInAMachine({
    args: {
      againWhenTakenAway: true,
      cmd: 'runCommit',
      ...((rental === undefined) ? {} : { rental, }),
      words: ['true',],
    },
    backend,
    kind,
  },);
  /**
   Command's status the run left in the process.
   */
  const status = process.exitCode ?? 0;
  return {
    creates,
    said: stderr.join('',),
    status,
  };
}

/**
 One scenario each named provider runs through.

 @param name - what the scenario shows

 @param outcomes - command phase answers, in order

 @param check - assertions on the case

 @param rental - rental kind the caller asks for, when any

 @returns one test per named provider
 */
function scenario({
  check,
  name,
  outcomes,
  rental,
}: {
  readonly check: (result: Awaited<ReturnType<typeof runNamedCase>>, kind: NamedProvider,) => void;
  readonly name: string;
  readonly outcomes: readonly MadeUpOutcome[];
  readonly rental?: 'spot' | 'on-demand';
},) {
  return NAMED_PROVIDERS.map(function oneProvider(kind,) {
    return it({
      name: `${name} on ${kind}`,
      fn: async (ctx,) => {
        /**
         Outcome of this named provider's run.
         */
        const result = await runNamedCase({
          ctx,
          kind,
          outcomes,
          ...((rental === undefined) ? {} : { rental, }),
        },);
        check(result, kind,);
      },
    },);
  },);
}

//endregion Fixtures

await describe({
  name: 'a taken-away machine of one named provider starts again',
  concurrency: 1,
  children: [
    ...scenario({
      name: 'runs again on another zone and names both zones after a loss',
      outcomes: [TAKEN_AWAY, {
        code: COMMAND_OWN_STATUS,
        kind: 'exited',
      },],
      check(result, kind,) {
        expect(result.status,).toBe(COMMAND_OWN_STATUS,);
        expect(result.creates.length,).toBe(2,);
        expect(result.creates[0]?.request.lostPlace,).toBeUndefined();
        expect(result.creates[1]?.request.lostPlace,).toBe(result.creates[0]?.zone,);
        if (ZONES_OF_PROVIDER[kind].length === 0) {
          expect(result.creates[1]?.zone,).toBeUndefined();
        }
        else {
          expect(result.creates[1]?.zone,).not.toBe(result.creates[0]?.zone,);
          expect(result.said,).toContain(`in zone ${result.creates[0]?.zone ?? ''}`,);
          expect(result.said,).toContain(`in zone ${result.creates[1]?.zone ?? ''}`,);
        }
        expect(result.said,).toContain(`mvm: the machine mvm-${result.creates[0]?.request.name ?? ''} on the ${kind} provider was taken away after`,);
        expect(result.said,).toContain(`running the command again on mvm-${result.creates[1]?.request.name ?? ''} on the ${kind} provider`,);
      },
    },),
    ...scenario({
      name: 'ends at a second loss when only spot is asked for',
      outcomes: [
        TAKEN_AWAY,
        TAKEN_AWAY,
        {
          code: 0,
          kind: 'exited',
        },
      ],
      rental: 'spot',
      check(result,) {
        expect(result.status,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.creates.length,).toBe(2,);
        expect(result.creates[1]?.request.rental,).toBe('spot',);
      },
    },),
    ...scenario({
      name: 'asks a non-spot machine after a second loss',
      outcomes: [
        TAKEN_AWAY,
        TAKEN_AWAY,
        {
          code: 0,
          kind: 'exited',
        },
      ],
      check(result, kind,) {
        expect(result.status,).toBe(0,);
        expect(result.creates.length,).toBe(3,);
        expect(result.creates[1]?.request.rental,).toBeUndefined();
        expect(result.creates[2]?.request.rental,).toBe('on-demand',);
        if (ZONES_OF_PROVIDER[kind].length > 0) {
          expect(result.creates[1]?.zone,).not.toBe(result.creates[0]?.zone,);
        }
      },
    },),
    ...scenario({
      name: 'ends with status 121 after a third loss',
      outcomes: [
        TAKEN_AWAY,
        TAKEN_AWAY,
        TAKEN_AWAY,
      ],
      check(result,) {
        expect(result.status,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.creates.length,).toBe(3,);
        expect(result.creates[2]?.request.rental,).toBe('on-demand',);
      },
    },),
    ...scenario({
      name: 'runs once when the command itself ends with status 121',
      outcomes: [{
        code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
        kind: 'exited',
      },],
      check(result,) {
        expect(result.status,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.creates.length,).toBe(1,);
      },
    },),
    ...scenario({
      name: 'runs once when the machine shut itself down',
      outcomes: [{
        code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
        detail: 'the machine is gone',
        goneReason: {
          kind: 'because',
          words: 'the machine shut itself down from inside',
        },
        kind: 'connection-lost',
      },],
      check(result,) {
        expect(result.status,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.creates.length,).toBe(1,);
      },
    },),
    ...(['libvirt', 'utm', 'hyper-v',] as const).map(function oneLocalBackend(kind,) {
      return it({
        name: `refuses --again-when-taken-away on ${kind} because nobody takes its machines away`,
        fn: async () => {
          /**
           Refusal the command threw.
           */
          let caught: unknown;
          try {
            await runCommitInAMachine({
              args: {
                againWhenTakenAway: true,
                cmd: 'runCommit',
                words: ['true',],
              },
              backend: {
                runCommit: async function runCommit() {
                  return {
                    exitCode: 0,
                    machineGone: true,
                  };
                },
              } as unknown as Backend,
              kind,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain('nobody takes away its machines',);
          expect((caught as Error).message,).toContain(kind,);
        },
      },);
    },),
  ],
},);
