/**
 Controls for what a Google Cloud `run-commit` leaves behind when it is ended:
 an interrupt, a termination, a closed terminal, a second signal and a gone
 reader of its output at every step, and what the next run does with the disk of
 one that was killed outright.

 Every case runs the built `mvm` against the `gcloud` stand-in, in a disposable
 home. No machine or disk is made at any provider, and no claim about what
 Google Cloud answers rests on the stand-in.

 @module
 */

import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkedSandboxEnvironment,
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  disksOf,
  ENDED_RUN_NAME,
  ENDED_RUN_ZONE,
  endedRunOffers,
  prepareEndedRun,
  startEndedRun,
  type EndedRun,
  until,
  untilCommand,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  prepareGcloudWorld,
  readGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';

/**
 Longest one case may take; above the slowest measured case.
 */
const CASE_TIMEOUT_MS = 120_000;

/**
 How long the stand-in holds a command so a signal lands while it runs.
 */
const HOLD_MS = 2_000;

/**
 Signals sent one after another, more than a command is run again for.
 */
const SIGNALS_IN_A_ROW = 8;

/**
 Time between two of those signals, long enough for a command to start again.
 */
const BETWEEN_SIGNALS_MS = 200;

/**
 Name of the disk the run makes.
 */
const DISK = `mvm-${ENDED_RUN_NAME}`;

/**
 The other zone of the two-zone cases.
 */
const OTHER_ZONE = 'northamerica-northeast1-b';

/**
 Whether the run's disk stands.

 @param world - the stand-in's world

 @returns whether it does
 */
function hasDisk(world: GcloudWorld,): boolean {
  return (world.disks ?? []).length > 0;
}

/**
 Whether the run's machine stands.

 @param world - the stand-in's world

 @returns whether it does
 */
function hasMachine(world: GcloudWorld,): boolean {
  return (world.instances ?? []).length > 0;
}

/**
 Whether the disk carries the template label.

 @param world - the stand-in's world

 @returns whether it does
 */
function isLabelled(world: GcloudWorld,): boolean {
  return (world.disks ?? []).some(function labelled(disk,) {
    return disk.labels?.['mvm-template'] !== undefined;
  },);
}

/**
 One step of a run, the world that holds the run at it and the command line
 that shows the run has reached it.
 */
const STEPS: readonly {
  readonly step: string;
  readonly world: GcloudWorld;
  readonly reached: string;
  readonly effect?: (world: GcloudWorld,) => boolean;
}[] = [
  {
    effect: hasDisk,
    reached: 'compute disks create',
    step: 'its disk is created',
    world: {
      holdAfter: 'compute disks create',
      holdAfterMs: HOLD_MS,
    },
  },
  {
    reached: 'compute instances create',
    step: 'it waits for quota',
    world: { createQuotaRefusals: 100_000, },
  },
  {
    effect: hasMachine,
    reached: 'compute instances create',
    step: 'its machine is created',
    world: {
      holdAfter: 'compute instances create',
      holdAfterMs: HOLD_MS,
    },
  },
  {
    reached: 'IOWeight',
    step: 'its command runs',
    world: {
      holdAfter: 'IOWeight',
      holdAfterMs: HOLD_MS,
    },
  },
  {
    reached: 'compute disks update',
    step: 'it saves its disk and the label is not on it yet',
    world: {
      holdAfterMs: HOLD_MS,
      holdBefore: 'compute disks update',
    },
  },
];

/**
 Runs one case to a step, ends it and answers how it ended and what stands.

 @param end - ends the started run

 @param reached - command line that shows the step is reached

 @param world - what holds the run at the step

 @returns the ending, the disks and machines left, and the calls made
 */
async function endAt({
  effect,
  end,
  reached,
  world,
}: {
  readonly effect?: (world: GcloudWorld,) => boolean;
  readonly end: (run: EndedRun,) => Promise<void>;
  readonly reached: string;
  readonly world: GcloudWorld;
},) {
  await using sandbox = await createSandbox({},);
  /**
   Prepared checkout and world.
   */
  const prepared = await prepareEndedRun({
    sandbox,
    world: {
      ...endedRunOffers(),
      ...world,
    },
  },);
  /**
   The run under test.
   */
  const run = startEndedRun({
    prepared,
    sandbox,
  },);
  await untilCommand({
    state: prepared.state,
    text: reached,
  },);
  // The stand-in records a command before it acts, so a step is reached only once its effect stands.
  if (effect !== undefined) {
    await until({
      holds: async function acted(): Promise<boolean> {
        return effect(await readGcloudWorld({ state: prepared.state, },),);
      },
      what: `the effect of ${reached}`,
    },);
  }
  if (world.createQuotaRefusals !== undefined) {
    await until({
      holds: function waiting(): boolean {
        return run.said
          .stderr
          .includes('waiting for room',);
      },
      what: 'the waiting line',
    },);
  }
  await end(run,);
  /**
   How the run ended.
   */
  const ended = await run.ended;
  return {
    ...ended,
    calls: (await gcloudCalls({ state: prepared.state, },)).map(function lineOf(call,) {
      return call.join(' ',);
    },),
    disks: await disksOf(prepared.state,),
    machines: ((await readGcloudWorld({ state: prepared.state, },)).instances ?? []).length,
  };
}

await describe({
  name: 'a gcloud run-commit that is ended early',
  children: [
    ...STEPS.flatMap(function casesOf({
      effect,
      reached,
      step,
      world,
    },) {
      return (['SIGINT', 'SIGTERM', 'SIGHUP',] as const).map(function caseOf(signal,) {
        return it({
          name: `removes what it made on ${signal} while ${step}`,
          fn: async () => {
            /**
             What the ended run left.
             */
            const left = await endAt({
              ...((effect === undefined) ? {} : { effect, }),
              end: async function signalOnce(run,) {
                run.signalGroup(signal,);
              },
              reached,
              world,
            },);
            expect(left.disks,).toEqual([],);
            expect(left.machines,).toBe(0,);
            expect(left.code,).not.toBe(0,);
            expect(left.stderr,).toContain(`received ${signal}`,);
          },
          timeout: CASE_TIMEOUT_MS,
        },);
      },);
    },),
    ...STEPS.map(function secondSignalCase({
      effect,
      reached,
      step,
      world,
    },) {
      return it({
        name: `keeps removing on a second signal, and says so, while ${step}`,
        fn: async () => {
          /**
           What the twice-signalled run left.
           */
          const left = await endAt({
            ...((effect === undefined) ? {} : { effect, }),
            end: async function signalTwice(run,) {
              run.signalGroup('SIGINT',);
              await until({
                holds: function heard(): boolean {
                  return run.said
                    .stderr
                    .includes('received SIGINT',);
                },
                what: 'the first signal heard',
              },);
              run.signalGroup('SIGINT',);
            },
            reached,
            world,
          },);
          expect(left.disks,).toEqual([],);
          expect(left.machines,).toBe(0,);
          expect(left.stderr,).toContain('received SIGINT again: still removing what this run made',);
        },
        timeout: CASE_TIMEOUT_MS,
      },);
    },),
    ...STEPS.map(function goneReaderCase({
      effect,
      reached,
      step,
      world,
    },) {
      return it({
        name: `removes what it made when the reader of its output is gone while ${step}`,
        fn: async () => {
          /**
           What the run left after its reader went and the interrupt came.
           */
          const left = await endAt({
            ...((effect === undefined) ? {} : { effect, }),
            end: async function loseReaderAndInterrupt(run,) {
              run.child
                .stderr
                ?.destroy();
              run.signalGroup('SIGINT',);
            },
            reached,
            world,
          },);
          expect(left.disks,).toEqual([],);
          expect(left.machines,).toBe(0,);
        },
        timeout: CASE_TIMEOUT_MS,
      },);
    },),
    it({
      name: 'hands a disk it made to the delete of its machine, so Google Cloud removes both once asked',
      fn: async () => {
        /**
         What a run terminated while its command ran left.
         */
        const left = await endAt({
          end: async function terminate(run,) {
            run.signalGroup('SIGTERM',);
          },
          reached: 'IOWeight',
          world: {
            holdAfter: 'IOWeight',
            holdAfterMs: HOLD_MS,
          },
        },);
        expect(left.calls
          .find(function isDelete(line,) {
            return line.startsWith('compute instances delete',);
          },),).toContain('--delete-disks=all',);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'waits for a disk create under way rather than letting the signal end it',
      fn: async () => {
        /**
         What a run interrupted before Google Cloud recorded its disk left.
         */
        const left = await endAt({
          end: async function interrupt(run,) {
            run.signalGroup('SIGINT',);
          },
          reached: 'compute disks create',
          world: {
            holdAfterMs: HOLD_MS,
            holdBefore: 'compute disks create',
          },
        },);
        // The create answered, so there was a disk to remove; an ended create would have left the answer unknown.
        expect(left.calls
          .some(function isDelete(line,) {
            return line.startsWith(`compute disks delete ${DISK}`,);
          },),).toBe(true,);
        expect(left.disks,).toEqual([],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'lets a save under way finish before it decides whether the disk is the template',
      fn: async () => {
        /**
         What a run left when the signal reached `mvm` alone, its save still running.
         */
        const left = await endAt({
          end: async function interruptMvmOnly(run,) {
            run.child
              .kill('SIGINT',);
          },
          reached: 'compute disks update',
          world: {
            holdAfterMs: HOLD_MS,
            holdBefore: 'compute disks update',
          },
        },);
        expect(left.disks,).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
        expect(left.machines,).toBe(0,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'keeps its removal running through signal after signal',
      fn: async () => {
        /**
         What a run left that was interrupted again and again while its machine was deleted.
         */
        const left = await endAt({
          end: async function interruptAgainAndAgain(run,) {
            run.signalGroup('SIGINT',);
            await until({
              holds: function deleting(): boolean {
                /**
                 What the run has said so far.
                 */
                const { stderr, } = run.said;
                return stderr.includes('destroying mvm-',) && stderr.includes(' in northamerica',);
              },
              what: 'the delete of the machine',
            },);
            for (let sent = 0; sent < SIGNALS_IN_A_ROW; sent += 1) {
              // oxlint-disable-next-line no-await-in-loop -- one signal after another
              await delay(BETWEEN_SIGNALS_MS,);
              run.signalGroup('SIGINT',);
            }
          },
          reached: 'IOWeight',
          world: {
            holdAfter: 'IOWeight',
            holdAfterMs: HOLD_MS,
            holdBefore: 'compute instances delete',
          },
        },);
        expect(left.disks,).toEqual([],);
        expect(left.machines,).toBe(0,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'runs a removal again when a signal ended it as it started',
      fn: async () => {
        /**
         What a run terminated while its command ran left, the first disk delete ended by a signal.
         */
        const left = await endAt({
          end: async function terminate(run,) {
            run.signalGroup('SIGTERM',);
          },
          reached: 'IOWeight',
          world: {
            holdAfter: 'IOWeight',
            holdAfterMs: HOLD_MS,
            signalledOnce: 'compute instances delete',
          },
        },);
        expect(left.disks,).toEqual([],);
        expect(left.machines,).toBe(0,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'says so, and names both commands, when it cannot remove what it made',
      fn: async () => {
        /**
         What a run interrupted while its machine was created left, the delete refused.
         */
        const left = await endAt({
          effect: hasMachine,
          end: async function interrupt(run,) {
            run.signalGroup('SIGINT',);
          },
          reached: 'compute instances create',
          world: {
            deleteFails: 'refused by the stand-in',
            holdAfter: 'compute instances create',
            holdAfterMs: HOLD_MS,
          },
        },);
        expect(left.code,).not.toBe(0,);
        expect(left.stderr,).toContain('removing what it made failed',);
        expect(left.stderr,).toContain(`mvm --backend gcloud remove-template ${ENDED_RUN_NAME}`,);
        // The machine still uses the disk, so both stand.
        expect(left.disks,).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
        expect(left.machines,).toBe(1,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'ends an interrupted create with a kind no chain of providers goes on from',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A create that will wait for quota.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createQuotaRefusals: 100_000,
          },
        },);
        /**
         The port's create in a child, which prints the kind of its failure.
         */
        const creating = spawn(
          process.execPath,
          [join(
            import.meta.dirname,
            'fixture.gcloud-run-commit-refusal-kind.ts',
          ),],
          {
            env: {
              ...checkedSandboxEnvironment({
                env: prepared.env,
                home: sandbox.home,
              },),
              PATH: sandbox.bin,
            },
          },
        );
        await untilCommand({
          state: prepared.state,
          text: 'compute instances create',
        },);
        (await creating.nodeChildProcess).kill('SIGTERM',);
        expect((await creating).stdout,).toContain('failure kind: interrupted',);
        expect(await disksOf(prepared.state,),).toEqual([],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    ...(['compute instances create', 'IOWeight',] as const).map(function keptDiskCase(reached,) {
      return it({
        name: `leaves the kept template disk when ended at ${reached} of a run that boots from it`,
        fn: async () => {
          /**
           What an interrupted run that attached the kept disk left.
           */
          const left = await endAt({
            effect: hasMachine,
            end: async function terminate(run,) {
              run.signalGroup('SIGTERM',);
            },
            reached,
            world: {
              disks: [
                {
                  labels: {
                    mvm: 'true',
                    'mvm-template': ENDED_RUN_NAME,
                  },
                  name: DISK,
                  zone: ENDED_RUN_ZONE,
                },
              ],
              holdAfter: reached,
              holdAfterMs: HOLD_MS,
            },
          },);
          expect(left.disks,).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
          expect(left.machines,).toBe(0,);
        },
        timeout: CASE_TIMEOUT_MS,
      },);
    },),
    it({
      name: 'keeps the disk already labelled as the template when ended during the rest of the save',
      fn: async () => {
        /**
         What a run ended just after its disk got the template label left.
         */
        const left = await endAt({
          end: async function interrupt(run,) {
            run.signalGroup('SIGINT',);
          },
          effect: isLabelled,
          reached: 'compute disks update',
          world: {
            holdAfter: 'compute disks update',
            holdAfterMs: HOLD_MS,
          },
        },);
        expect(left.disks,).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
        expect(left.machines,).toBe(0,);
        expect(left.stderr,).toContain('already saved as the worktree\'s template',);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'takes over the disk a killed run of the name left, and is not refused',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A run that will wait for quota.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createQuotaRefusals: 100_000,
          },
        },);
        /**
         The run that is killed outright.
         */
        const killed = startEndedRun({
          prepared,
          sandbox,
        },);
        await until({
          holds: function waiting(): boolean {
            return killed.said
              .stderr
              .includes('waiting for room',);
          },
          what: 'the waiting line',
        },);
        killed.signalGroup('SIGKILL',);
        await killed.ended;
        expect(await disksOf(prepared.state,),).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
        /**
         Labels the killed run's disk carries from its creation.
         */
        const [leftDisk,] = (await readGcloudWorld({ state: prepared.state, },)).disks ?? [];
        expect(leftDisk?.labels?.['mvm-run-commit'],).toBe(ENDED_RUN_NAME,);
        // Room is free again for the next run.
        await prepareGcloudWorld({
          sandbox,
          world: {
            ...await readGcloudWorld({ state: prepared.state, },),
            createQuotaRefusals: 0,
          },
        },);
        /**
         The later run of the same name.
         */
        const next = await startEndedRun({
          prepared,
          sandbox,
        },).ended;
        expect(next.code,).toBe(0,);
        expect(next.stderr,).toContain(`removing the disk ${DISK} in ${ENDED_RUN_ZONE}`,);
        expect(await disksOf(prepared.state,),).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'names every other unused disk with its removal command and removes none, nor a used disk or a template',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Disks of others, a disk in use and a kept template.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers([ENDED_RUN_ZONE, OTHER_ZONE,],),
            disks: [
              {
                labels: {
                  mvm: 'true',
                  'mvm-run-commit': 'wt-other',
                  'mvm-run-host': 'ffffffffffffffff',
                },
                name: 'mvm-wt-other',
                zone: ENDED_RUN_ZONE,
              },
              {
                labels: {
                  mvm: 'true',
                  'mvm-run-commit': ENDED_RUN_NAME,
                  'mvm-run-host': 'ffffffffffffffff',
                },
                name: DISK,
                zone: ENDED_RUN_ZONE,
              },
              {
                labels: { mvm: 'true', },
                name: 'mvm-bare',
                zone: ENDED_RUN_ZONE,
              },
              {
                labels: { mvm: 'true', },
                name: 'mvm-used',
                zone: ENDED_RUN_ZONE,
              },
              {
                labels: {
                  mvm: 'true',
                  'mvm-template': 'wt-kept',
                },
                name: 'mvm-wt-kept',
                zone: ENDED_RUN_ZONE,
              },
              {
                labels: {},
                name: 'not-mvm',
                zone: ENDED_RUN_ZONE,
              },
            ],
            instances: [
              {
                disks: ['mvm-used',],
                name: 'mvm-user',
                zone: ENDED_RUN_ZONE,
              },
            ],
          },
        },);
        /**
         The run that looks at them.
         */
        const result = await startEndedRun({
          prepared,
          sandbox,
        },).ended;
        expect(result.code,).toBe(0,);
        expect(result.stderr,).toContain('`mvm --backend gcloud remove-template wt-other`',);
        expect(result.stderr,).toContain(`\`mvm --backend gcloud remove-template ${ENDED_RUN_NAME}\``,);
        expect(result.stderr,).toContain(`\`gcloud compute disks delete mvm-bare --zone=${ENDED_RUN_ZONE}\``,);
        for (const untouched of ['mvm-used', 'mvm-wt-kept', 'not-mvm',])
          expect(result.stderr,).not.toContain(`the disk ${untouched}`,);
        // Another computer's disk of this name stays, so the run takes the other zone and its disk stands there.
        expect([...await disksOf(prepared.state,),].toSorted(),).toEqual([
          `mvm-bare ${ENDED_RUN_ZONE}`,
          `mvm-used ${ENDED_RUN_ZONE}`,
          `${DISK} ${ENDED_RUN_ZONE}`,
          `${DISK} ${OTHER_ZONE}`,
          `mvm-wt-kept ${ENDED_RUN_ZONE}`,
          `mvm-wt-other ${ENDED_RUN_ZONE}`,
          `not-mvm ${ENDED_RUN_ZONE}`,
        ].toSorted(),);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'refuses by naming the disk when another disk of the name stands in every zone it could use',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A disk of the name, made elsewhere, in the only zone.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            disks: [
              {
                labels: { mvm: 'true', },
                name: DISK,
                zone: ENDED_RUN_ZONE,
              },
            ],
          },
        },);
        /**
         The refused run.
         */
        const result = await startEndedRun({
          prepared,
          sandbox,
        },).ended;
        expect(result.code,).not.toBe(0,);
        expect(result.stderr,).toContain(`a disk named ${DISK} stands in every zone this run could use`,);
        expect(await disksOf(prepared.state,),).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'lets remove-template remove a killed run\'s disk, but not one of a run that still works',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         A run that will wait for quota.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createQuotaRefusals: 100_000,
          },
        },);
        /**
         The waiting run.
         */
        const run = startEndedRun({
          prepared,
          sandbox,
        },);
        await until({
          holds: function waiting(): boolean {
            return run.said
              .stderr
              .includes('waiting for room',);
          },
          what: 'the waiting line',
        },);
        /**
         Removes the name's disks the way a person does.

         @returns the command's ending
         */
        async function removeTemplate() {
          return await runCli({
            args: ['remove-template', ENDED_RUN_NAME,],
            backendWords: ['--backend', 'gcloud',],
            env: prepared.env,
            sandbox,
          },);
        }
        /**
         The removal while the run works.
         */
        const busy = await removeTemplate();
        expect(busy.exitCode,).not.toBe(0,);
        expect(await disksOf(prepared.state,),).toEqual([`${DISK} ${ENDED_RUN_ZONE}`,],);
        run.signalGroup('SIGKILL',);
        await run.ended;
        /**
         The removal after the run was killed.
         */
        const removed = await removeTemplate();
        expect(removed.exitCode,).toBe(0,);
        expect(await disksOf(prepared.state,),).toEqual([],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
  ],
},);
