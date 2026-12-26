/**
 Controls for a Google Cloud `run-commit` whose kept template disk goes away
 before its machine is made: the leftover machine whose boot disk is the kept
 template is removed before the kept disk is chosen, a kept disk that vanishes
 after the choice falls back to the stored dev-tools image with one line saying
 the disk is gone, and another 400 refusal still ends the run.

 Every case runs the built `mvm` against the `gcloud` stand-in in a disposable
 home. No provider is reached and no machine exists anywhere.

 @module
 */

import {
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RUN_COMMIT_SETUP_MARKER,
} from '../../../dist/final/node/index.mjs';
import { createSandbox, } from '../../fixture.cli-harness.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  ENDED_RUN_NAME,
  ENDED_RUN_ZONE,
  endedRunOffers,
  prepareEndedRun,
  startEndedRun,
  untilCommand,
  type EndedRunCase,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  readGcloudWorld,
  type GcloudWorld,
  type WorldDisk,
  type WorldImage,
} from './fixture.gcloud-world.ts';

//region Constants

/**
 Mark this case's data folder carries, planted before every run.
 */
const HOST_MARK = '0123456789abcdef';

/**
 Name of this case's worktree template and run.
 */
const TEMPLATE_NAME = ENDED_RUN_NAME;

/**
 Zone the case offers.
 */
const ZONE = ENDED_RUN_ZONE;

/**
 Full name of the kept template disk.
 */
const DISK_NAME = `mvm-${TEMPLATE_NAME}`;

/**
 Machine an earlier run of the name left holding the template disk.
 */
const LEFTOVER_MACHINE = 'mvm-old-attempt';

/**
 Name of the stored dev-tools image the fresh disk boots.
 */
const STORED_IMAGE = 'mvm-devtools-fresh';

/**
 Recipe digest the stored image carries.
 */
const IMAGE_DIGEST = '0123456789abcdef0123456789abcdef';

//endregion Constants

//region Fixtures

/**
 A fresh stored dev-tools image record.

 @returns the image record the stand-in world holds
 */
function devToolsImage(): WorldImage {
  return {
    diskSizeGb: 50,
    labels: {
      mvm: 'true',
      'mvm-image-made-at': String(Date.now() - 3_600_000,),
      'mvm-image-digest': IMAGE_DIGEST,
    },
    name: STORED_IMAGE,
  };
}

/**
 A kept template disk standing in the case's zone.

 @param labels - labels the disk carries

 @returns the disk record the stand-in world holds
 */
function keptDisk(labels: Readonly<Record<string, string>>,): WorldDisk {
  return {
    labels,
    name: DISK_NAME,
    zone: ZONE,
  };
}

/**
 Writes the mark of this case's data folder where `runCommitHostMark` reads it.

 @param sandbox - sandbox whose home holds the data folder
 */
async function plantHostMark(sandbox: {
  readonly home: string;
},): Promise<void> {
  /**
   Folder holding the mark and the run locks.
   */
  const directory = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'run-commit-locks',
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  await symlink(
    HOST_MARK,
    join(
      directory,
      'disk-host-mark',
    ),
  );
}

/**
 Removes every disk from the stand-in's world, as another run or a person would.

 @param prepared - prepared case
 */
async function removeEveryDisk(prepared: EndedRunCase,): Promise<void> {
  /**
   World as it stands now.
   */
  const standing: GcloudWorld = await readGcloudWorld({ state: prepared.state, },);
  await writeFile(
    join(
      prepared.state,
      'world.json',
    ),
    JSON.stringify({
      ...standing,
      disks: [],
    },),
  );
}

/**
 Every recorded call as one line.

 @param state - stand-in state directory

 @returns the call lines, oldest first
 */
async function callLines(state: string,): Promise<readonly string[]> {
  return (await gcloudCalls({ state, },)).map(function lineOf(call,) {
    return call.join(' ',);
  },);
}

//endregion Fixtures

await describe({
  name: 'a gcloud kept disk that is gone does not end a run',
  children: [
    it({
      name: 'chooses the kept disk after removing the leftover machine and its disk, then boots the stored image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await plantHostMark(sandbox,);
        /**
         Prepared checkout and world with a leftover machine whose boot disk is the template.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            disks: [keptDisk({
              'mvm-template': TEMPLATE_NAME,
              'mvm-run-commit': TEMPLATE_NAME,
              'mvm-run-host': HOST_MARK,
              mvm: 'true',
            },),],
            images: [devToolsImage(),],
            instances: [{
              disks: [DISK_NAME,],
              labels: {
                'mvm-run-commit': TEMPLATE_NAME,
                'mvm-run-host': HOST_MARK,
                mvm: 'true',
              },
              machineType: 'n4-highcpu-4',
              name: LEFTOVER_MACHINE,
              status: 'RUNNING',
              zone: ZONE,
            },],
          },
        },);
        /**
         What the run did.
         */
        const result = await startEndedRun({
          prepared,
          sandbox,
        },).ended;
        expect((result.code === 0) ? '' : result.stderr,).toBe('');
        expect(result.stderr,).toContain('was listed but its disk is gone; making a new template disk');
        /**
         Every recorded call as one line.
         */
        const lines = await callLines(prepared.state,);
        /**
         Where the leftover machine and its disk are removed.
         */
        const leftoverDeleteAt = lines.findIndex(function removesLeftover(line,) {
          return line.startsWith('compute instances delete',)
            && line.includes('--delete-disks=all',);
        },);
        /**
         Where this run makes its fresh template disk.
         */
        const diskCreateAt = lines.findIndex(function createsDisk(line,) {
          return line.startsWith('compute disks create',);
        },);
        /**
         Where this run asks for its machine.
         */
        const instanceCreateAt = lines.findIndex(function createsInstance(line,) {
          return line.startsWith('compute instances create',);
        },);
        expect(leftoverDeleteAt,).toBeGreaterThanOrEqual(0,);
        /**
         Disk listings before the leftover machine is removed: the template listing and the takeover listing alone.
         */
        const diskListsBeforeRemoval = lines
          .slice(
            0,
            leftoverDeleteAt,
          )
          .filter(function isDiskList(line,) {
            return line.startsWith('compute disks list',);
          },)
          .length;
        expect(diskListsBeforeRemoval,).toBe(2,);
        expect(diskCreateAt,).toBeGreaterThan(leftoverDeleteAt,);
        expect(instanceCreateAt,).toBeGreaterThan(diskCreateAt,);
        expect(lines.filter(function createsDisk(line,) {
          return line.startsWith('compute disks create',);
        },),).toHaveLength(1,);
        expect(lines[diskCreateAt],).toContain(`--image=${STORED_IMAGE}`,);
        expect(lines[instanceCreateAt],).toContain(`--disk=name=${DISK_NAME},boot=yes,auto-delete=no`,);
        /**
         World after the run.
         */
        const world = await readGcloudWorld({ state: prepared.state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toHaveLength(1,);
        expect(world.disks?.[0]?.labels?.['mvm-template'],).toBe(TEMPLATE_NAME,);
      },
    },),
    it({
      name: 'falls back to the stored image with one line when the chosen disk disappears before the instance create',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Prepared checkout and world whose instance create waits for the disk to vanish.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            disks: [keptDisk({
              'mvm-template': TEMPLATE_NAME,
              mvm: 'true',
            },),],
            holdBefore: 'compute instances create',
            images: [devToolsImage(),],
          },
        },);
        /**
         The run whose kept disk goes away after its choice.
         */
        const run = startEndedRun({
          prepared,
          sandbox,
        },);
        await untilCommand({
          state: prepared.state,
          text: 'compute instances create',
        },);
        await removeEveryDisk(prepared,);
        await releaseStandIns(prepared.state,);
        /**
         What the run did.
         */
        const result = await run.ended;
        expect((result.code === 0) ? '' : result.stderr,).toBe('');
        expect(result.stderr,).toContain(`the kept template disk ${DISK_NAME} in ${ZONE} is gone`);
        expect(result.stderr,).toContain(STORED_IMAGE);
        /**
         Every recorded call as one line.
         */
        const lines = await callLines(prepared.state,);
        /**
         Where the instance create attaches the kept disk that went away.
         */
        const firstInstanceCreateAt = lines.findIndex(function createsInstance(line,) {
          return line.startsWith('compute instances create',);
        },);
        /**
         Where this run makes its fresh template disk.
         */
        const diskCreateAt = lines.findIndex(function createsDisk(line,) {
          return line.startsWith('compute disks create',);
        },);
        /**
         Where the instance create retries on the fresh disk.
         */
        const secondInstanceCreateAt = lines.findIndex(function retriesInstance(line, index,) {
          return (index > diskCreateAt) && line.startsWith('compute instances create',);
        },);
        expect(firstInstanceCreateAt,).toBeGreaterThanOrEqual(0,);
        expect(diskCreateAt,).toBeGreaterThan(firstInstanceCreateAt,);
        expect(secondInstanceCreateAt,).toBeGreaterThan(diskCreateAt,);
        expect(lines.filter(function createsDisk(line,) {
          return line.startsWith('compute disks create',);
        },),).toHaveLength(1,);
        expect(lines[diskCreateAt],).toContain(`--image=${STORED_IMAGE}`,);
        /**
         Where setup ends and the caller's command begins.
         */
        const setupAt = lines.findIndex(function isSetup(line,) {
          return line.startsWith('compute ssh',) && line.includes(RUN_COMMIT_SETUP_MARKER,);
        },);
        /**
         Where the caller's command runs, after setup.
         */
        const commandAt = lines.findIndex(function isCommand(line,) {
          return line.startsWith('compute ssh',)
            && line.includes('systemd-run',)
            && (!line.includes(RUN_COMMIT_SETUP_MARKER,));
        },);
        expect(setupAt,).toBeGreaterThan(secondInstanceCreateAt,);
        expect(commandAt,).toBeGreaterThan(setupAt,);
        /**
         Where this run marks its fresh disk as the template.
         */
        const templateLabelAt = lines.findIndex(function labelsTemplate(line, index,) {
          return (index > setupAt)
            && line.startsWith('compute disks update',);
        },);
        expect(templateLabelAt,).toBeGreaterThan(setupAt,);
        expect(templateLabelAt,).toBeLessThan(commandAt,);
        /**
         World after the run.
         */
        const world = await readGcloudWorld({ state: prepared.state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toHaveLength(1,);
        expect(world.disks?.[0]?.labels?.['mvm-template'],).toBe(TEMPLATE_NAME,);
      },
    },),
    it({
      name: 'still ends the run when a 400 refusal names another disk or another reason',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Prepared checkout whose instance create refuses with another disk's missing-disk 400.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            ...endedRunOffers(),
            createFails: `Invalid value for field 'resource.disks[0].source': 'projects/invented-project/zones/${ZONE}/disks/someone-elses-disk'. The referenced disk resource cannot be found.`,
            disks: [keptDisk({
              'mvm-template': TEMPLATE_NAME,
              mvm: 'true',
            },),],
            images: [devToolsImage(),],
          },
        },);
        /**
         What the run did.
         */
        const result = await startEndedRun({
          prepared,
          sandbox,
        },).ended;
        expect(result.code,).not.toBe(0,);
        expect(result.stderr,).toContain(`creating mvm-${TEMPLATE_NAME} failed in ${ZONE}`);
        expect(result.stderr,).toContain('resource.disks[0].source',);
        expect((await callLines(prepared.state,)).filter(function createsDisk(line,) {
          return line.startsWith('compute disks create',);
        },),).toEqual([],);
      },
    },),
  ],
},);
