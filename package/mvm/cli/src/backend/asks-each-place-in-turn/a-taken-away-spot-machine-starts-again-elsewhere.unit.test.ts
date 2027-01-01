/**
 Controls for `run-commit --again-when-taken-away` under `--backend auto`: a
 command whose spot machine the provider took away runs again from the
 beginning on the next offer, with the taken-away provider's spot offers behind
 the others; after a second loss the next machine is not spot; a command's own
 status runs once and is returned; and without the option status 121 stands.

 Every provider is a stand-in `run-commit` port in the virtual provider, the
 spot log lives in a disposable folder, and no cloud or real machine is reached.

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
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { it, } from '../../fixture.test-limits.ts';
import type {
  GcloudPricedOffer,
  ProviderName,
  RunCommitCreateRequest,
  RunCommitPort,
} from '../../../dist/final/node/index.mjs';
import type { RunCommitMachineGoneReason, } from '../run-commit/machine-gone.ts';

/**
 Home folder for this test process, set before the package loads, so run records
 and provider records resolve under a disposable folder.
 */
const home = await mkdtempDisposable(join(
  scratchRoot(),
  'mvm-again-when-taken-away-home-',
),);
process.env.HOME = home.path;
process.env.XDG_CACHE_HOME = join(home.path, 'cache',);

const {
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  SPOT_MACHINE_LOG_DIR_ENV,
} = await import('../../../dist/final/node/index.mjs',);
const {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} = await import('../price-lists/fixture.price-lists.ts',);

//region Fixtures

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
 One create call a stand-in port received.
 */
type CreateCall = {
  readonly provider: string;
  readonly request: RunCommitCreateRequest;
};

/**
 A provider word this case stands in for.
 */
type ProviderWord = 'beam' | 'gcloud';

/**
 Builds one fake `run-commit` port whose command streams the given outcomes in
 order on its command phase.

 @param kind - provider word this port stands for

 @param outcomes - command phase answers, in order

 @param creates - shared create log

 @param pulls - shared pull log

 @param printOutput - whether the command writes one line of its own output

 @returns the port
 */
function fakePort({
  creates,
  kind,
  outcomes,
  printOutput = false,
  pulls,
}: {
  readonly creates: CreateCall[];
  readonly kind: ProviderWord;
  readonly outcomes: readonly MadeUpOutcome[];
  readonly printOutput?: boolean;
  readonly pulls: string[];
},): RunCommitPort {
  /**
   Outcomes this port has not answered yet.
   */
  const queue = [...outcomes,];
  return {
    claimsGuestPhaseStart: false,
    createMachine: async function createMachine(request,) {
      creates.push({
        provider: kind,
        request,
      },);
      return {
        provider: kind,
        providerName: `mvm-${request.name}`,
        rental: ((request.cpuTier === 'spot') || (request.provisioningModel === 'SPOT'))
          ? 'spot'
          : 'on-demand',
        sizeLine: `${kind} size`,
      };
    },
    createTemplate: async function createTemplate(): Promise<void> {},
    destroyMachine: async function destroyMachine(): Promise<void> {},
    fullNameOf: (name) => `mvm-${name}`,
    isRecoverableCreateFailure: () => false,
    kind,
    listTemplates: async () => [],
    mayStillStandSentence: (name) => `may still stand: ${name}`,
    pullFile: async function pullFile() {
      pulls.push(kind,);
      return Buffer.from(`${kind} result`,);
    },
    removeTemplate: async function removeTemplate(): Promise<void> {},
    streamCommand: async () => 0,
    streamCommandOutcome: async function streamCommandOutcome({ phase, },) {
      if (phase === 'setup') {
        return {
          code: 0,
          kind: 'exited' as const,
        };
      }
      /**
       Next made-up outcome, or a clean exit once the list is spent.
       */
      const next = queue.shift()
        ?? {
          code: 0,
          kind: 'exited' as const,
        };
      if (printOutput) {
        process.stdout
          .write(`${kind} command output\n`,);
      }
      return next;
    },
    templateBeforeCommand: true,
    validateName: () => {},
  };
}

/**
 Builds one Google Cloud offer of the given provisioning model and price.

 @param model - provisioning model

 @param priceUsdPerHour - hourly price in USD

 @returns the offer
 */
function gcloudOffer({
  model,
  priceUsdPerHour,
}: {
  readonly model: 'SPOT' | 'STANDARD';
  readonly priceUsdPerHour: number;
},): GcloudPricedOffer {
  return {
    custom: false,
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    model,
    priceReadOn: FIXTURE_PRICE_READ_ON,
    priceStatus: 'current',
    priceUsdPerHour,
    region: 'stand-in-region',
    vcpus: 4,
    zone: `stand-in-zone-${model.toLowerCase()}`,
  };
}

/**
 Builds one case's world over two stand-in ports and a disposable spot log.

 @param beamOutcomes - command phase answers of the Beam stand-in

 @param gcloudOutcomes - command phase answers of the Google Cloud stand-in

 @param printOutput - whether commands write output lines

 @returns the world
 */
async function buildWorld({
  beamOutcomes,
  gcloudOutcomes,
  printOutput = false,
}: {
  readonly beamOutcomes: readonly MadeUpOutcome[];
  readonly gcloudOutcomes: readonly MadeUpOutcome[];
  readonly printOutput?: boolean;
},) {
  /**
   Disposable case folder.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-again-when-taken-away-',
  ),);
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
   Shared pull log.
   */
  const pulls: string[] = [];
  /**
   Provider record store in the case folder.
   */
  const records = createProviderRecordStore({ dir: join(root, 'provider-records',), },);
  /**
   Stand-in ports by provider word.
   */
  const ports = new Map<ProviderName, RunCommitPort>([
    ['beam', fakePort({
      creates,
      kind: 'beam',
      outcomes: beamOutcomes,
      printOutput,
      pulls,
    },),],
    ['gcloud', fakePort({
      creates,
      kind: 'gcloud',
      outcomes: gcloudOutcomes,
      printOutput,
      pulls,
    },),],
  ],);
  /**
   Both Google Cloud models the case may offer, narrowed to the rental kind the
   request asks for as the real lister does.
   */
  function gcloudOffersOf(rental?: 'spot' | 'on-demand',): readonly GcloudPricedOffer[] {
    /**
     Spot offer.
     */
    const spot = gcloudOffer({
      model: 'SPOT',
      priceUsdPerHour: 0.05,
    },);
    /**
     On-demand offer.
     */
    const standard = gcloudOffer({
      model: 'STANDARD',
      priceUsdPerHour: 0.1,
    },);
    if (rental === 'spot')
      return [spot,];
    if (rental === 'on-demand')
      return [standard,];
    return [
      spot,
      standard,
    ];
  }
  /**
   Virtual provider over the stand-ins.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async () => ({
      platform: 'linux' as const,
      podman: false,
      reason: 'stand-in container toolchain unavailable',
      usable: false,
    }),
    listAwsOffers: async () => ({ offers: [], }),
    listCloudRunOffers: async () => [],
    listGcloudOffers: async function listGcloudOffers({ args, },) {
      return gcloudOffersOf(args.rental,);
    },
    logReadings: function noReadings(): void {},
    probeResources: async () => ({
      atOrAboveThreshold: false,
      readings: [],
    }),
    readBeamPriceList: async () => fixtureBeamPriceListRead(),
    readCloudRunPriceList: async () => fixtureCloudRunPriceListRead(),
    readGcloudPriceList: async () => fixtureGcloudPriceListRead(),
    records,
    runCommitPorts: ports,
    toolchain: async () => ({
      kvm: false,
      platform: 'linux' as const,
      qemuImg: false,
      reason: 'stand-in local toolchain unavailable',
      usable: false,
      virsh: false,
    }),
  },);
  return {
    backend,
    creates,
    fixture,
    logDir,
    pulls,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 Runs one case's `run-commit` in its fixture checkout with its own spot log.

 @param world - case world

 @param again - whether the option is passed

 @param pull - guest paths to bring back, when any

 @param rental - rental kind the caller asks for, when any

 @returns the backend's answer
 */
async function runAgainCase({
  again,
  pull,
  rental,
  world,
}: {
  readonly again: boolean;
  readonly pull?: readonly string[];
  readonly rental?: 'spot' | 'on-demand';
  readonly world: Awaited<ReturnType<typeof buildWorld>>;
},) {
  /**
   Working folder before entering the fixture checkout.
   */
  const priorCwd = process.cwd();
  /**
   Spot log folder override before this case.
   */
  const priorLogDir = process.env[SPOT_MACHINE_LOG_DIR_ENV];
  process.chdir(world.fixture.work,);
  process.env[SPOT_MACHINE_LOG_DIR_ENV] = world.logDir;
  using _restore = {
    [Symbol.dispose](): void {
      process.chdir(priorCwd,);
      if (priorLogDir === undefined)
        Reflect.deleteProperty(
          process.env,
          SPOT_MACHINE_LOG_DIR_ENV,
        );
      else
        process.env[SPOT_MACHINE_LOG_DIR_ENV] = priorLogDir;
    },
  };
  return await world.backend.runCommit?.({
    ...(again ? { againWhenTakenAway: true, } : {}),
    needs: ['own-kernel',],
    prefix: 'qt',
    ...(pull === undefined ? {} : { pull, }),
    quietReport: true,
    ...(rental === undefined ? {} : { rental, }),
    words: ['true',],
  },);
}

//endregion Fixtures

await describe({
  name: 'run-commit --again-when-taken-away',
  concurrency: 1,
  children: [
    it({
      name: 'runs again on another provider when the spot machine is taken away, says one line, keeps output and returns its own status',
      fn: async (ctx,) => {
        await using world = await buildWorld({
          beamOutcomes: [{
            code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
            detail: 'the spot machine was taken away',
            goneReason: { kind: 'spot-taken-back', },
            kind: 'connection-lost',
          },],
          gcloudOutcomes: [{
            code: COMMAND_OWN_STATUS,
            kind: 'exited',
          },],
          printOutput: true,
        },);
        /**
         Standard output chunks the run wrote.
         */
        const stdout: string[] = [];
        ctx.sinon.stub(
          process.stdout,
          'write',
        )
          .callsFake(function captureStdout(chunk: unknown,): boolean {
            stdout.push(String(chunk,),);
            return true;
          },);
        /**
         Standard error chunks the run wrote.
         */
        const stderr: string[] = [];
        ctx.sinon.stub(
          process.stderr,
          'write',
        )
          .callsFake(function captureStderr(chunk: unknown,): boolean {
            stderr.push(String(chunk,),);
            return true;
          },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: true,
          pull: ['report.txt',],
          world,
        },);
        expect(outcome?.exitCode,).toBe(COMMAND_OWN_STATUS,);
        expect(outcome?.machineGone,).toBe(true,);
        expect(
          world.creates.map(function providerOf(call,) {
            return call.provider;
          },),
        ).toEqual(['beam', 'gcloud',],);
        expect(world.creates[0]?.request.cpuTier,).toBe('spot',);
        expect(world.pulls,).toEqual(['gcloud',],);
        expect(stdout.join('',),).toContain('beam command output',);
        expect(stdout.join('',),).toContain('gcloud command output',);
        /**
         All standard error text.
         */
        const said = stderr.join('',);
        expect(said,).toContain(`mvm: the machine mvm-${world.creates[0]?.request.name} on the beam provider was taken away after`,);
        expect(said,).toContain(`running the command again on mvm-${world.creates[1]?.request.name} on the gcloud provider`,);
      },
    },),
    it({
      name: 'asks a non-spot machine after a second machine is taken away',
      fn: async () => {
        await using world = await buildWorld({
          beamOutcomes: [{
            code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
            detail: 'the spot machine was taken away',
            goneReason: { kind: 'spot-taken-back', },
            kind: 'connection-lost',
          },],
          gcloudOutcomes: [
            {
              code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
              detail: 'the spot machine was taken away',
              goneReason: { kind: 'spot-taken-back', },
              kind: 'connection-lost',
            },
            {
              code: 0,
              kind: 'exited',
            },
          ],
        },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: true,
          world,
        },);
        expect(outcome?.exitCode,).toBe(0,);
        expect(
          world.creates.map(function providerOf(call,) {
            return call.provider;
          },),
        ).toEqual(['beam', 'gcloud', 'beam',],);
        expect(world.creates[0]?.request.cpuTier,).toBe('spot',);
        expect(world.creates[1]?.request.provisioningModel,).toBe('SPOT',);
        expect(world.creates[2]?.request.rental,).toBe('on-demand',);
        expect(world.creates[2]?.request.cpuTier,).toBe('shared',);
      },
    },),
    it({
      name: 'ends with status 121 when the machine that was not spot is lost too',
      fn: async () => {
        await using world = await buildWorld({
          beamOutcomes: [
            TAKEN_AWAY,
            TAKEN_AWAY,
          ],
          gcloudOutcomes: [TAKEN_AWAY,],
        },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: true,
          world,
        },);
        expect(outcome?.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(world.creates[2]?.request.rental,).toBe('on-demand',);
        expect(
          world.creates
            .length,
        ).toBe(3,);
      },
    },),
    it({
      name: 'ends by itself when only spot is asked for and a provider takes a second machine',
      fn: async () => {
        await using world = await buildWorld({
          beamOutcomes: [
            TAKEN_AWAY,
            TAKEN_AWAY,
            TAKEN_AWAY,
          ],
          gcloudOutcomes: [
            TAKEN_AWAY,
            TAKEN_AWAY,
            TAKEN_AWAY,
          ],
        },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: true,
          rental: 'spot',
          world,
        },);
        expect(outcome?.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        /**
         Providers asked, in order.
         */
        const asked = world.creates.map(function providerOf(call,) {
          return call.provider;
        },);
        expect(asked.slice(0, 2,),).toEqual(['beam', 'gcloud',],);
        expect(asked.length,).toBe(3,);
      },
    },),
    it({
      name: 'runs once when the machine shut itself down',
      fn: async () => {
        await using world = await buildWorld({
          beamOutcomes: [{
            code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
            detail: 'the machine is gone',
            goneReason: {
              kind: 'because',
              words: 'the machine shut itself down from inside',
            },
            kind: 'connection-lost',
          },],
          gcloudOutcomes: [{
            code: 0,
            kind: 'exited',
          },],
        },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: true,
          world,
        },);
        expect(outcome?.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(
          world.creates
            .length,
        ).toBe(1,);
      },
    },),
    it({
      name: 'runs once when the command itself ends with status 121',
      fn: async () => {
        await using world = await buildWorld({
          beamOutcomes: [{
            code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
            kind: 'exited',
          },],
          gcloudOutcomes: [{
            code: 0,
            kind: 'exited',
          },],
        },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: true,
          world,
        },);
        expect(outcome?.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(
          world.creates.map(function providerOf(call,) {
            return call.provider;
          },),
        ).toEqual(['beam',],);
      },
    },),
    it({
      name: 'ends with status 121 without the option as before',
      fn: async () => {
        await using world = await buildWorld({
          beamOutcomes: [{
            code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
            detail: 'the spot machine was taken away',
            goneReason: { kind: 'spot-taken-back', },
            kind: 'connection-lost',
          },],
          gcloudOutcomes: [{
            code: 0,
            kind: 'exited',
          },],
        },);
        /**
         Outcome of the run.
         */
        const outcome = await runAgainCase({
          again: false,
          world,
        },);
        expect(outcome?.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(
          world.creates.map(function providerOf(call,) {
            return call.provider;
          },),
        ).toEqual(['beam',],);
      },
    },),
  ],
},);
