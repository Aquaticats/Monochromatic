/**
 Controls for the end Google Cloud holds over a machine that `run` or
 `run-commit` makes: the create carries it, a killed `run-commit` leaves a
 machine that has it, and the next `run-commit` of the worktree removes that
 machine and no other.

 Compute Engine cannot move the end of a running machine, so there is one end,
 set at the create; what keeps a running command clear of it is its distance,
 which is compared here with the longest mvm lets a command take.

 Every case runs the built `mvm` against the `gcloud` stand-in, in a disposable
 home. No machine or disk is made at any provider, and no claim about what
 Google Cloud does rests on the stand-in.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GCLOUD_EXEC_TIMEOUT_MS,
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  GCLOUD_ONE_COMMAND_DELETE_AFTER,
  gcloudOfferArgs,
  type GcloudPricedOffer,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  ENDED_RUN_NAME,
  endedRunOffers,
  type EndedRunCase,
  prepareEndedRun,
  startEndedRun,
  until,
  untilCommand,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  type GcloudWorld,
  readGcloudWorld,
} from './fixture.gcloud-world.ts';

/**
 Milliseconds in one hour.
 */
const MS_PER_HOUR = 3_600_000;

/**
 The words every case's `mvm` starts with.
 */
const GCLOUD_WORDS: readonly string[] = [
  '--backend',
  'gcloud',
];

/**
 A world whose guest command is held until the case releases it, so the kill
 lands while it runs.
 */
const HELD_COMMAND: GcloudWorld = {
  ...endedRunOffers(),
  holdAfter: 'IOWeight',
};

/**
 The create calls of instances the stand-in recorded.

 @param prepared - prepared case

 @returns each call as one line
 */
async function instanceCreates(prepared: EndedRunCase,): Promise<readonly string[]> {
  return (await gcloudCalls({ state: prepared.state, },))
    .map(function lineOf(call,) {
      return call.join(' ',);
    },)
    .filter(function isCreate(line,) {
      return line.startsWith('compute instances create',);
    },);
}

/**
 Runs one built `mvm --backend gcloud` command in the case's checkout.

 @param args - words after the backend words

 @param env - variables beside the prepared ones

 @param prepared - prepared case

 @param sandbox - sandbox of the case

 @returns the exit status and both streams
 */
async function mvm({
  args,
  env = {},
  prepared,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env?: Readonly<Record<string, string>>;
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: GCLOUD_WORDS,
    cwd: prepared.work,
    env: {
      ...prepared.env,
      ...env,
    },
    sandbox,
  },);
}

/**
 Starts a `run-commit` and ends it with `SIGKILL` while its command runs, so no
 teardown of its own happens.

 @param prepared - prepared case

 @param sandbox - sandbox of the case

 @param commandsBefore - how many guest commands the stand-in had been asked
 before this run
 */
async function killWhileItsCommandRuns({
  commandsBefore = 0,
  prepared,
  sandbox,
}: {
  readonly commandsBefore?: number;
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Folder of the provider records of the case.
   */
  const records = join(
    sandbox.home,
    'provider-records',
  );
  await mkdir(
    records,
    { recursive: true, },
  );
  // The run starts a detached cleaner that outlives the kill and removes the left machine.
  // A fresh stamp keeps it away, because these cases look at that machine; the cleaner has a test file of its own.
  await writeFile(
    join(
      records,
      GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
    ),
    '',
  );
  /**
   The run under test.
   */
  const run = startEndedRun({
    prepared,
    sandbox,
  },);
  await until({
    holds: async function commandAsked(): Promise<boolean> {
      return (await gcloudCalls({ state: prepared.state, },)).filter(function isGuestCommand(call,) {
        return call.join(' ',)
          .includes('IOWeight',);
      },)
        .length
        > commandsBefore;
    },
    what: 'the guest command',
  },);
  run.signalGroup('SIGKILL',);
  await run.ended;
  // The killed run's stand-in is gone with it; later runs of the case are not to be held.
  await releaseStandIns(prepared.state,);
}

/**
 Rewrites the stand-in's world.

 @param prepared - prepared case

 @param change - answers the new world from the standing one
 */
async function changeWorld({
  change,
  prepared,
}: {
  readonly change: (world: GcloudWorld,) => GcloudWorld;
  readonly prepared: EndedRunCase;
},): Promise<void> {
  await mkdir(
    prepared.state,
    { recursive: true, },
  );
  /**
   World as it stands now.
   */
  const standing = await readGcloudWorld({ state: prepared.state, },);
  await writeFile(
    join(
      prepared.state,
      'world.json',
    ),
    JSON.stringify(change(standing,),),
  );
}

/**
 Names of the machines the stand-in holds.

 @param prepared - prepared case

 @returns the names
 */
async function machineNames(prepared: EndedRunCase,): Promise<readonly string[]> {
  return ((await readGcloudWorld({ state: prepared.state, },)).instances ?? []).map(function nameOf(instance,) {
    return instance.name;
  },);
}

await describe({
  name: 'a gcloud machine made for one command',
  children: [
    it({
      name: 'has an end far beyond the longest a command may run',
      fn: async () => {
        expect(GCLOUD_ONE_COMMAND_DELETE_AFTER.endsWith('h',),).toBe(true,);
        /**
         The default end in milliseconds.
         */
        const endMs = Number(GCLOUD_ONE_COMMAND_DELETE_AFTER.slice(
          0,
          -1,
        ),) * MS_PER_HOUR;
        // Far beyond, not only past it: the end holds a dozen of the longest commands one after another.
        expect(endMs / GCLOUD_EXEC_TIMEOUT_MS,).toBeGreaterThanOrEqual(12,);
      },
    },),
    ...([
      { env: {}, expected: GCLOUD_ONE_COMMAND_DELETE_AFTER, name: 'the default', },
      { env: { MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER: '3d', }, expected: '3d', name: 'the one the variable names', },
    ] as const).flatMap(function casesOfEnd({
      env,
      expected,
      name,
    },) {
      return (['run', 'run-commit',] as const).map(function caseOf(command,) {
        return it({
          name: `${command} asks Google Cloud to delete its machine after ${name}`,
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Prepared checkout and world.
             */
            const prepared = await prepareEndedRun({
              sandbox,
              world: endedRunOffers(),
            },);
            /**
             What the command did.
             */
            const result = await mvm({
              args: [
                command,
                '--',
                'true',
              ],
              env,
              prepared,
              sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            /**
             The one create of a machine.
             */
            const creates = await instanceCreates(prepared,);
            expect(creates,).toHaveLength(1,);
            expect(creates[0],).toContain(`--max-run-duration=${expected}`,);
            expect(creates[0],).toContain('--instance-termination-action=DELETE',);
            expect(creates[0],).toContain('--provisioning-model=SPOT',);
          },
        },);
      },);
    },),
    it({
      name: 'run --from asks for the end of its clone too',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Prepared case with a machine to clone.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            instances: [{
              disks: ['mvm-base',],
              machineType: 'n4-highcpu-4',
              name: 'mvm-base',
              zone: 'northamerica-northeast1-a',
            },],
            disks: [{
              labels: { mvm: 'true', },
              name: 'mvm-base',
              zone: 'northamerica-northeast1-a',
            },],
          },
        },);
        /**
         What the run did.
         */
        const result = await mvm({
          args: [
            'run',
            '--from',
            'base',
            '--',
            'true',
          ],
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The create of the clone.
         */
        const creates = await instanceCreates(prepared,);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--max-run-duration=24h',);
      },
    },),
    it({
      name: 'keeps being one through the offer the virtual provider takes at Google Cloud',
      fn: async () => {
        /**
         Offer of one machine type, a stand-in carrying the fields the arguments read.
         */
        const offer = {
          custom: false,
          machineType: 'n4-highcpu-4',
          model: 'SPOT',
          zone: 'northamerica-northeast1-a',
        } as GcloudPricedOffer;
        expect(gcloudOfferArgs({ args: { forOneCommand: true, name: 'dev-01', }, offer, },).forOneCommand,).toBe(true,);
        expect(gcloudOfferArgs({ args: { name: 'dev-01', }, offer, },).forOneCommand,).toBeUndefined();
      },
    },),
    it({
      name: 'has its end on a standard machine too, when spot has no room',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Prepared case whose zone refuses spot.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            spotCapacityZones: ['northamerica-northeast1-a',],
          },
        },);
        /**
         What the run did.
         */
        const result = await mvm({
          args: [
            'run-commit',
            '--',
            'true',
          ],
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The create that was accepted.
         */
        const accepted = (await instanceCreates(prepared,)).at(-1,);
        expect(accepted,).toContain('--provisioning-model=STANDARD',);
        expect(accepted,).toContain('--max-run-duration=24h',);
        expect(accepted,).toContain('--instance-termination-action=DELETE',);
      },
    },),
    it({
      name: 'is left with its end by a run-commit killed outright, and list says when it goes',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Prepared case.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: HELD_COMMAND,
        },);
        await killWhileItsCommandRuns({
          prepared,
          sandbox,
        },);
        /**
         The one machine left standing.
         */
        const [left, ...others] = (await readGcloudWorld({ state: prepared.state, },)).instances ?? [];
        expect(others,).toEqual([],);
        expect(left?.terminationTimestamp,).toBeDefined();
        /**
         What the listing printed.
         */
        const listed = await mvm({
          args: ['list',],
          prepared,
          sandbox,
        },);
        expect(listed.stdout,).toContain(`gone at ${String(left?.terminationTimestamp,)}`,);
      },
    },),
    ...([
      { savedTemplate: false, what: 'the disk it had just made', },
      { savedTemplate: true, what: 'the worktree’s kept template', },
    ] as const).map(function takeoverCase({
      savedTemplate,
      what,
    },) {
      return it({
        name: `is removed by the next run-commit when a killed one left it holding ${what}`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           Prepared case.
           */
          const prepared = await prepareEndedRun({
            sandbox,
            world: savedTemplate ? endedRunOffers() : HELD_COMMAND,
          },);
          /**
           Words of every run of this case.
           */
          const words = [
            'run-commit',
            '--name',
            ENDED_RUN_NAME,
            '--',
            'true',
          ];
          if (savedTemplate) {
            expect((await mvm({ args: words, prepared, sandbox, },)).exitCode,).toBe(0,);
            await changeWorld({
              change: function holdTheCommand(world,) {
                return {
                  ...world,
                  holdAfter: 'IOWeight',
                };
              },
              prepared,
            },);
          }
          await killWhileItsCommandRuns({
            commandsBefore: savedTemplate ? 2 : 0,
            prepared,
            sandbox,
          },);
          /**
           Machine the killed run left.
           */
          const [left,] = await machineNames(prepared,);
          expect(left,).toBeDefined();
          /**
           The run after it.
           */
          const next = await mvm({
            args: words,
            prepared,
            sandbox,
          },);
          expect(next.stderr,).toContain(`removing the machine ${String(left,)}`,);
          expect(next.exitCode,).toBe(0,);
          expect(await machineNames(prepared,),).toEqual([],);
          expect((await gcloudCalls({ state: prepared.state, }))
            .some(function removesItsDisk(call,) {
              return (call[0] === 'compute') && (call[1] === 'instances')
                && (call[2] === 'delete') && call.includes('--delete-disks=all',);
            },),).toBe(true,);
        },
      },);
    },),
    ...([
      { label: 'mvm-run-host', whose: 'another computer', },
      { label: 'mvm-run-commit', whose: 'a run of another name', },
    ] as const).map(function otherOwnerCase({
      label,
      whose,
    },) {
      return it({
        name: `is left alone by the next run-commit when it is the machine of ${whose}`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           Prepared case.
           */
          const prepared = await prepareEndedRun({
            sandbox,
            world: HELD_COMMAND,
          },);
          await killWhileItsCommandRuns({
            prepared,
            sandbox,
          },);
          await changeWorld({
            change: function hand(world,) {
              return {
                ...world,
                attachedDiskNames: [`mvm-${ENDED_RUN_NAME}`,],
                instances: (world.instances ?? []).map(function relabel(instance,) {
                  return {
                    ...instance,
                    labels: {
                      ...instance.labels,
                      [label]: 'somebody-else',
                    },
                  };
                },),
              };
            },
            prepared,
          },);
          /**
           Machine that must stay.
           */
          const standing = await machineNames(prepared,);
          /**
           The run after it, which finds the disk in use.
           */
          const next = await mvm({
            args: [
              'run-commit',
              '--name',
              ENDED_RUN_NAME,
              '--',
              'true',
            ],
            prepared,
            sandbox,
          },);
          expect(next.exitCode,).not.toBe(0,);
          expect(await machineNames(prepared,),).toEqual(standing,);
        },
      },);
    },),
  ],
},);
