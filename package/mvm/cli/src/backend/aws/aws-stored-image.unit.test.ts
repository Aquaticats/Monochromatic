/**
 Controls for the AWS stored dev-tools image: a fresh image is booted, a region
 without one installs as before and says so, an expired image and its snapshot
 are removed, leftovers name it with its removing command, and a cut-off bake
 leaves neither image, snapshot nor machine behind.

 Every provider answer comes from the stand-ins of `backend/aws`; nothing here
 is a claim about what Amazon or its guest do.

 @module
 */

import {
  spawn as startProcess,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  devToolsRecipeOf,
  withVirtualizationTools,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  MVM_UNDER_TEST,
  type CliResult,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  filesIn,
  putStandInAwsImage,
  standInMachines,
} from './fixture.aws-machines-stand-in.ts';
import {
  awsRunCommitCase,
  awsWorldOf,
  type AwsRunCommitCase,
} from './fixture.aws-run-commit.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import { it, LAST_RESORT_MS, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 Digest of another recipe, made up, hexadecimal so it can stand in a tag value.
 */
const OTHER_DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Repository root holding the lock file the dev-tools recipe reads, found from
 wherever the test runner started the file.
 */
const REPOSITORY_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Digest of the Ubuntu recipe this checkout makes, with the virtualization tools
 the AWS bake adds.
 */
const CURRENT_DIGEST = withVirtualizationTools({
  recipe: await devToolsRecipeOf({ root: REPOSITORY_ROOT, }),
  system: 'ubuntu',
},).digest;

/**
 The tags one stored image and its snapshot carry.
 */
function imageTags(
  madeAtMs: number,
  base = 'ubuntu-resolute-26.04-amd64',
  digest = CURRENT_DIGEST,
): readonly { readonly Key: string; readonly Value: string; }[] {
  return [
    {
      Key: 'mvm',
      Value: 'true',
    },
    {
      Key: 'mvm-image-base',
      Value: base,
    },
    {
      Key: 'mvm-image-made-at',
      Value: String(madeAtMs,),
    },
    {
      Key: 'mvm-image-digest',
      Value: digest,
    },
  ];
}

/**
 Both streams of one CLI run as one text, since a create writes its lines there.

 @param result - result of one CLI run

 @returns both streams joined
 */
function outputOf(result: CliResult,): string {
  return `${result.stdout}\n${result.stderr}`;
}

/**
 The `ImageId` of the first launch template a run made.
 */
async function launchedImageIdOf(made: AwsRunCommitCase,): Promise<string> {
  /**
   The first template call.
   */
  const call = (await made.calls()).find(function isTemplate(candidate,) {
    return (candidate[0] === 'ec2') && (candidate[1] === 'create-launch-template');
  },) ?? [];
  /**
   Its template data.
   */
  const data = JSON.parse(call[call.indexOf('--launch-template-data',) + 1] ?? '{}',) as {
    readonly ImageId?: string;
  };
  return data.ImageId ?? '';
}

/**
 Whether one recorded call is a call of an operation.
 */
async function callsOperation(
  made: AwsRunCommitCase,
  operation: string,
): Promise<readonly (readonly string[])[]> {
  return (await made.calls()).filter(function isOperation(call,) {
    return (call[0] === 'ec2') && (call[1] === operation);
  },);
}

/**
 Waits until a condition holds, failing after a deadline.
 */
async function until({
  holds,
  what,
}: {
  readonly holds: () => boolean | Promise<boolean>;
  readonly what: string;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    if (await holds())
      return;
    // oxlint-disable-next-line no-await-in-loop -- the pause between looks
    await delay(20,);
  }
  throw new Error(`never seen: ${what}`,);
}

//endregion Fixtures

await describe({
  name: 'mvm --backend aws stored dev-tools image',
  concurrency: 1,
  children: [
    it({
      name: 'boots a fresh stored image in the region and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Time the image was made, an hour before now.
         */
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-fresh',
            name: 'mvm-devtools-fresh',
            snapshotIds: ['snap-fresh',],
            state: 'available',
            tags: imageTags(madeAtMs,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        /**
         Run in the region that holds the image.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--prefix',
          'ai',
          '--vcpus',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('booting the stored AWS dev-tools image mvm-devtools-fresh in us-east-1',);
        expect(await launchedImageIdOf(made,),).toBe('ami-fresh',);
        expect(await callsOperation(made, 'create-image'),).toEqual([],);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual(['ami-fresh',],);
      },
    },),
    it({
      name: 'boots an image of another recipe, says why, and starts an image bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-other-recipe',
            name: 'mvm-devtools-other-recipe',
            snapshotIds: ['snap-other-recipe',],
            state: 'available',
            tags: imageTags(madeAtMs, 'ubuntu-resolute-26.04-amd64', OTHER_DIGEST,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--prefix',
          'ai',
          '--vcpus',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('booting the stored AWS dev-tools image mvm-devtools-other-recipe in us-east-1',);
        expect(result.stderr,).toContain('made from another recipe',);
        expect(result.stderr,).toContain('starts an AWS dev-tools image bake beside itself',);
        expect(await launchedImageIdOf(made,),).toBe('ami-other-recipe',);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual(['ami-other-recipe',],);
      },
    },),
    it({
      name: 'the AWS bake ends at once with one line and bakes nothing when the newest stored image is already from its recipe',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Time the stored image was made, an hour before now.
         */
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-fresh',
            name: 'mvm-devtools-fresh',
            snapshotIds: ['snap-fresh',],
            state: 'available',
            tags: imageTags(madeAtMs,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        /**
         Worker run in its own process.
         */
        const child: ChildProcess = startProcess(
          MVM_UNDER_TEST.program,
          [
            ...MVM_UNDER_TEST.words,
            '--internal-aws-bake',
            JSON.stringify({ region: 'us-east-1', },),
          ],
          {
            env: checkedSandboxEnvironment({
              env: made.env,
              home: made.sandbox.home,
            },),
            stdio: [
              'ignore',
              'pipe',
              'pipe',
            ],
          },
        );
        /**
         Both streams the worker wrote.
         */
        let output = '';
        child.stdout?.on('data', (chunk: Buffer,) => {
          output += chunk.toString('utf8',);
        },);
        child.stderr?.on('data', (chunk: Buffer,) => {
          output += chunk.toString('utf8',);
        },);
        const closed = once(child, 'close',);
        const result: readonly unknown[] = await closed;
        expect(result[0],).toBe(0,);
        expect(output,).toContain('no bake is needed');
        expect(await callsOperation(made, 'create-image',),).toEqual([],);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual(['ami-fresh',],);
      },
    },),
    it({
      name: 'create boots the stored image of this recipe and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-fresh',
            name: 'mvm-devtools-fresh',
            snapshotIds: ['snap-fresh',],
            state: 'available',
            tags: imageTags(madeAtMs,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        const result = await made.mvm([
          'create',
          'dev',
          '--location',
          'us-east-1',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(outputOf(result,),).toContain('booting the stored AWS dev-tools image mvm-devtools-fresh in us-east-1',);
        expect(outputOf(result,),).not.toContain('starts an AWS dev-tools image bake beside itself',);
        expect(await launchedImageIdOf(made,),).toBe('ami-fresh',);
      },
    },),
    it({
      name: 'create takes the image of this recipe before a newer one of another recipe and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const nowMs = Date.now();
        await putStandInAwsImage({
          image: {
            imageId: 'ami-other-recipe',
            name: 'mvm-devtools-other-recipe',
            snapshotIds: ['snap-other-recipe',],
            state: 'available',
            tags: imageTags(nowMs - 1_800_000, 'ubuntu-resolute-26.04-amd64', OTHER_DIGEST,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        await putStandInAwsImage({
          image: {
            imageId: 'ami-current-recipe',
            name: 'mvm-devtools-current-recipe',
            snapshotIds: ['snap-current-recipe',],
            state: 'available',
            tags: imageTags(nowMs - 3_600_000,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        const result = await made.mvm([
          'create',
          'dev',
          '--location',
          'us-east-1',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(outputOf(result,),).toContain('booting the stored AWS dev-tools image mvm-devtools-current-recipe in us-east-1',);
        expect(outputOf(result,),).not.toContain('booting the stored AWS dev-tools image mvm-devtools-other-recipe',);
        expect(outputOf(result,),).not.toContain('starts an AWS dev-tools image bake beside itself',);
        expect(await launchedImageIdOf(made,),).toBe('ami-current-recipe',);
      },
    },),
    it({
      name: 'create boots the newest image of another recipe, says why, and starts an image bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-other-recipe',
            name: 'mvm-devtools-other-recipe',
            snapshotIds: ['snap-other-recipe',],
            state: 'available',
            tags: imageTags(madeAtMs, 'ubuntu-resolute-26.04-amd64', OTHER_DIGEST,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        const result = await made.mvm([
          'create',
          'dev',
          '--location',
          'us-east-1',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(outputOf(result,),).toContain('booting the stored AWS dev-tools image mvm-devtools-other-recipe in us-east-1',);
        expect(outputOf(result,),).toContain('made from another recipe',);
        expect(outputOf(result,),).toContain('starts an AWS dev-tools image bake beside itself',);
        expect(await launchedImageIdOf(made,),).toBe('ami-other-recipe',);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual(['ami-other-recipe',],);
      },
    },),
    it({
      name: 'installs as before and says so in a region without a stored image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Run in an empty region.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--prefix',
          'ai',
          '--vcpus',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('no stored AWS dev-tools image for Ubuntu 26.04 is stored in us-east-1',);
        expect(result.stderr,).toContain('starts an image bake beside itself',);
        expect(await launchedImageIdOf(made,),).toBe('ami-newest',);
      },
    },),
    it({
      name: 'installs as before and says so when the only stored image was baked from the old Ubuntu family',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Time the image was made, an hour before now.
         */
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-old-family',
            name: 'mvm-devtools-old-family',
            snapshotIds: ['snap-old-family',],
            state: 'available',
            tags: imageTags(madeAtMs, 'ubuntu-noble-24.04-amd64',),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        /**
         Run in the region holding the old-family image.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--prefix',
          'ai',
          '--vcpus',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).not.toContain('booting the stored AWS dev-tools image mvm-devtools-old-family',);
        expect(result.stderr,).toContain('no stored AWS dev-tools image for Ubuntu 26.04 is stored in us-east-1',);
        expect(await launchedImageIdOf(made,),).toBe('ami-newest',);
      },
    },),
    it({
      name: 'removes an expired image and its snapshot and boots Ubuntu in its place',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Image made a day and an hour ago.
         */
        const madeAtMs = Date.now() - 90_000_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-expired',
            name: 'mvm-devtools-expired',
            snapshotIds: ['snap-expired',],
            state: 'available',
            tags: imageTags(madeAtMs,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        /**
         Run meeting the expired image.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--prefix',
          'ai',
          '--vcpus',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('removed the expired AWS dev-tools image mvm-devtools-expired and its snapshot in us-east-1',);
        expect(result.stderr,).toContain('every stored AWS dev-tools image is 24 hours old or older in us-east-1',);
        expect(await launchedImageIdOf(made,),).toBe('ami-newest',);
        /**
         The deregister call the sweep made.
         */
        const deregistered = await callsOperation(made, 'deregister-image');
        expect(deregistered.some(function namesImage(call,) {
          return call.includes('ami-expired',);
        },),).toBe(true,);
        /**
         The delete-snapshot call the sweep made.
         */
        const deleted = await callsOperation(made, 'delete-snapshot');
        expect(deleted.some(function namesSnapshot(call,) {
          return call.includes('snap-expired',);
        },),).toBe(true,);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual([],);
        expect(
          await filesIn(join(made.state, 'snapshots', 'us-east-1',)),
        ).toEqual([],);
      },
    },),
    it({
      name: 'leftovers names a stored image with its remove-image command and removes nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Image made an hour ago.
         */
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-leftover',
            name: 'mvm-devtools-leftover',
            snapshotIds: ['snap-leftover',],
            state: 'available',
            tags: imageTags(madeAtMs,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        /**
         Leftovers listing.
         */
        const leftovers = await made.mvm(['leftovers',],);
        expect(leftovers.exitCode,).toBe(0,);
        expect(leftovers.stdout,).toContain('stored dev-tools image mvm-devtools-leftover in us-east-1',);
        expect(leftovers.stdout,).toContain('mvm --backend aws remove-image mvm-devtools-leftover',);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual(['ami-leftover',],);
      },
    },),
    it({
      name: 'removes one named stored image and its snapshot',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Image made an hour ago.
         */
        const madeAtMs = Date.now() - 3_600_000;
        await putStandInAwsImage({
          image: {
            imageId: 'ami-remove',
            name: 'mvm-devtools-remove',
            snapshotIds: ['snap-remove',],
            state: 'available',
            tags: imageTags(madeAtMs,),
          },
          region: 'us-east-1',
          stateDirectory: made.state,
        },);
        /**
         Removal command.
         */
        const removed = await made.mvm(['remove-image', 'mvm-devtools-remove',],);
        expect(removed.exitCode,).toBe(0,);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual([],);
        expect(
          await filesIn(join(made.state, 'snapshots', 'us-east-1',)),
        ).toEqual([],);
      },
    },),
    it({
      name: 'a cut-off bake leaves no image, snapshot or machine behind',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({
            machines: { imageWaitHeld: true, },
          },),
        },);
        /**
         Worker run in its own process so the case can interrupt it.
         */
        const child: ChildProcess = startProcess(
          MVM_UNDER_TEST.program,
          [
            ...MVM_UNDER_TEST.words,
            '--internal-aws-bake',
            JSON.stringify({
              region: 'us-east-1',
            },),
          ],
          {
            env: checkedSandboxEnvironment({
              env: made.env,
              home: made.sandbox.home,
            },),
            stdio: [
              'ignore',
              'pipe',
              'pipe',
            ],
          },
        );
        /**
         Child's ending.
         */
        const closed = once(
          child,
          'close',
        );
        await until({
          holds: async () => (await filesIn(join(made.state, 'images', 'us-east-1',))).length > 0,
          what: 'the bake to create its image before waiting',
        },);
        expect(
          await filesIn(join(made.state, 'snapshots', 'us-east-1',)),
        ).not.toEqual([],);
        child.kill('SIGINT',);
        await releaseStandIns(made.state,);
        await closed;
        await until({
          holds: async () => (await standInMachines(made.state,)).every(function gone(machine,) {
            return (machine.state === 'terminated') || (machine.state === 'shutting-down');
          },),
          what: 'the bake machine to be terminated',
        },);
        expect(
          await filesIn(join(made.state, 'images', 'us-east-1',)),
        ).toEqual([],);
        expect(
          await filesIn(join(made.state, 'snapshots', 'us-east-1',)),
        ).toEqual([],);
        expect(
          await filesIn(join(made.state, 'schedules', 'us-east-1',)),
        ).toEqual([],);
      },
    },),
  ],
},);
