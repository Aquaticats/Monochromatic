import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';

import type { DiskWeightOptions, } from '@monochromatic-dev/container-limit-core/ts';
import {
  writeControlGroupsWithDiskWeight,
  writeControlGroupsWithoutDiskWeight,
} from '@monochromatic-dev/container-limit-core/ts/fixture.control-groups.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildShardArgs,
  diskWeightArguments,
  isShardReport,
  LOWEST_DISK_WEIGHT,
} from '../../dist/final/node/index.mjs';

/**
 Image reference the fixture argv runs; the last podman option precedes it.
 */
const fixtureImage = 'localhost/mutation-test-runtime:fixture';

/**
 Made-up control groups whose containers can carry the disk weight, so no case depends on what this machine offers.
 */
await using weightedControlGroups = await mkdtempDisposable(join(scratchRoot(), 'mutation-test-weighted-',),);
await writeControlGroupsWithDiskWeight({ folder: weightedControlGroups.path, },);

/**
 Made-up control groups whose containers can carry no disk weight.
 */
await using unweightedControlGroups = await mkdtempDisposable(join(scratchRoot(), 'mutation-test-unweighted-',),);
await writeControlGroupsWithoutDiskWeight({ folder: unweightedControlGroups.path, },);

/**
 The options that answer the disk weight from one made-up hierarchy, whatever account runs the test.

 @param folder - the hierarchy's root

 @returns the options

 @example
 ```ts
 diskWeightArguments(weightedDiskWeight,);
 ```
 */
function diskWeightFrom(folder: string,): DiskWeightOptions {
  return {
    environment: {},
    controlGroupRoot: folder,
    rootful: true,
  };
}

/**
 The options that read the hierarchy with the disk weight.
 */
const weightedDiskWeight: DiskWeightOptions = diskWeightFrom(weightedControlGroups.path,);

/**
 The argv of a fixture shard container.

 @param controlGroups - root of the hierarchy the disk weight is read from

 @returns Podman argv built from fixed fixture resources.

 @example
 ```ts
 const args = fixtureArgs();
 ```
 */
function fixtureArgs(controlGroups: string = weightedControlGroups.path,): readonly string[] {
  return buildShardArgs({
    diskWeight: diskWeightFrom(controlGroups,),
    repoRoot: '/repo',
    image: fixtureImage,
    manifestDir: '/manifest',
    reportDir: '/report',
    resources: {
      memory: '1g',
      cpus: '1',
      pidsLimit: 1,
      sessionTimeoutSeconds: 1,
      workTmpfsSize: '1g',
    },
    selinuxRelabel: false,
  },);
}

await describe({
  name: isShardReport.name,
  children: [
    it({
      name: 'accepts a report with baseline fields and rejects one missing baseline',
      fn: async () => {
        expect(isShardReport({
          schemaVersion: 1,
          shardId: 'src__a.ts-0',
          baseline: {
            green: true,
            testsMs: 1,
            tsrsMs: 1,
            detail: '',
          },
          results: [],
          unrun: [],
          anomaly: '',
        },),).toBe(true,);
        expect(isShardReport({
          schemaVersion: 1,
          shardId: 'src__a.ts-0',
          results: [],
          unrun: [],
          anomaly: '',
        },),).toBe(false,);
        expect(isShardReport({
          schemaVersion: 1,
          shardId: 'src__a.ts-0',
          baseline: {
            green: 'yes',
          },
          results: [],
          unrun: [],
          anomaly: '',
        },),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: diskWeightArguments.name,
  children: [
    it({
      name: 'sets both block-layer weight files from the one named weight',
      fn: async () => {
        expect(diskWeightArguments(weightedDiskWeight,),).toEqual([
          `--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,
          `--cgroup-conf=io.weight=${String(LOWEST_DISK_WEIGHT,)}`,
        ],);
      },
    },),
    describe({
      name: buildShardArgs.name,
      children: [
        it({
          name: 'gives the shard container both disk-weight options before its image',
          fn: async () => {
            /**
             Argv of the fixture container.
             */
            const args = fixtureArgs();
            /**
             Where the image sits; options after it would belong to the container command.
             */
            const imageIndex = args.indexOf(fixtureImage,);
            expect(imageIndex,).toBeGreaterThan(0,);
            for (const option of diskWeightArguments(weightedDiskWeight,)) {
              /**
               Where the option sits; -1 means the argv lacks it.
               */
              const optionIndex = args.indexOf(option,);
              expect(optionIndex,).toBeGreaterThanOrEqual(0,);
              expect(optionIndex,).toBeLessThan(imageIndex,);
            }
          },
        },),
        it({
          name: 'passes each disk-weight option exactly once',
          fn: async () => {
            /**
             Argv of the fixture container.
             */
            const args = fixtureArgs();
            for (const option of diskWeightArguments(weightedDiskWeight,))
              expect(args.filter((argument,) => argument === option,),).toHaveLength(1,);
          },
        },),
        it({
          name: 'gives the shard container no disk-weight option where the control groups offer no disk weight',
          fn: async () => {
            /**
             Argv of the fixture container on such a machine.
             */
            const args = fixtureArgs(unweightedControlGroups.path,);
            for (const option of diskWeightArguments(weightedDiskWeight,))
              expect(args,).not.toContain(option,);
          },
        },),
        it({
          name: 'disables SELinux label separation only when no relabel was asked, so --selinux-relabel is coherent',
          fn: async () => {
            /**
             Argv with relabeling off.
             */
            const off = fixtureArgs();
            /**
             Argv with relabeling on.
             */
            const on = buildShardArgs({
              diskWeight: weightedDiskWeight,
              repoRoot: '/repo',
              image: fixtureImage,
              manifestDir: '/manifest',
              reportDir: '/report',
              resources: {
                memory: '1g',
                cpus: '1',
                pidsLimit: 1,
                sessionTimeoutSeconds: 1,
                workTmpfsSize: '1g',
              },
              selinuxRelabel: true,
            },);
            /**
             Values that follow a `--volume` flag.
             */
            const volumesOf = (args: readonly string[]): readonly string[] => args.filter(function followsVolume(
              _argument: string,
              index: number,
            ): boolean {
              return args[index - 1] === '--volume';
            },);
            expect(off,).toContain('--security-opt=label=disable',);
            expect(volumesOf(off,),).toEqual([
              '/repo:/src-ro:ro',
              '/manifest:/manifest:ro',
              '/report:/out:rw',
            ],);
            expect(on,).not.toContain('--security-opt=label=disable',);
            expect(volumesOf(on,),).toEqual([
              '/repo:/src-ro:ro,z',
              '/manifest:/manifest:ro,z',
              '/report:/out:rw,z',
            ],);
          },
        },),
      ],
    },),
  ],
},);
