import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CFS_PERIOD_MICROSECONDS,
  DISK_WEIGHT_OFF,
  DISK_WEIGHT_SWITCH,
  LOWEST_DISK_WEIGHT,
} from '@monochromatic-dev/container-limit-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  PNPR_CONTAINER_LIMITS,
  PNPR_IMAGE_BUILD_LIMITS,
  pnprContainerLimitArguments,
  pnprImageBuildArguments,
} from '../dist/final/node/index.mjs';

/**
 A made-up rootful cgroup hierarchy where the kernel offers `io.weight`.
 */
await using weightFixture = await mkdtempDisposable(join(scratchRoot(), 'pnpr-container-limits-',),);
await Promise.all(Object.entries({
  'cgroup.controllers': 'cpuset cpu io memory pids\n',
  'cgroup.subtree_control': 'cpuset cpu io memory pids\n',
  'io.cost.model': '',
  'system.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
  'system.slice/io.weight': 'default 100\n',
  'system.slice/io.bfq.weight': 'default 100\n',
},).map(async function writeFixture([relative, content,],) {
  /**
   Path of one fixture file.
   */
  const destination = join(weightFixture.path, relative,);
  await mkdir(dirname(destination,), { recursive: true, },);
  await writeFile(destination, content, 'utf8',);
},),);

await describe({
  name: 'the local pnpr container commands',
  children: [
    describe({
      name: pnprContainerLimitArguments.name,
      children: [
        it({
          name: 'carries memory, CPUs, processes and the shared disk weight on a machine with io.weight',
          fn: async () => {
            expect(pnprContainerLimitArguments({
              controlGroupRoot: weightFixture.path,
              // A machine may turn the disk weight off for everything that runs on it.
              environment: {},
              rootful: true,
            },),).toEqual([
              `--memory=${PNPR_CONTAINER_LIMITS.memory}`,
              `--cpus=${String(PNPR_CONTAINER_LIMITS.cpus,)}`,
              `--pids-limit=${String(PNPR_CONTAINER_LIMITS.pidsLimit,)}`,
              `--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,
              `--cgroup-conf=io.weight=${String(LOWEST_DISK_WEIGHT,)}`,
            ],);
          },
        },),
        it({
          name: 'keeps memory, CPUs and processes with no weight when the disk-weight switch says off',
          fn: async () => {
            expect(pnprContainerLimitArguments({
              environment: { [DISK_WEIGHT_SWITCH]: DISK_WEIGHT_OFF, },
            },),).toEqual([
              `--memory=${PNPR_CONTAINER_LIMITS.memory}`,
              `--cpus=${String(PNPR_CONTAINER_LIMITS.cpus,)}`,
              `--pids-limit=${String(PNPR_CONTAINER_LIMITS.pidsLimit,)}`,
            ],);
          },
        },),
      ],
    },),
    describe({
      name: pnprImageBuildArguments.name,
      children: [
        it({
          name: 'bounds the image build with memory and the CFS period and quota podman build accepts',
          fn: async () => {
            expect(pnprImageBuildArguments(),).toEqual([
              `--memory=${PNPR_IMAGE_BUILD_LIMITS.memory}`,
              `--cpu-period=${String(CFS_PERIOD_MICROSECONDS,)}`,
              `--cpu-quota=${String(Math.round(PNPR_IMAGE_BUILD_LIMITS.cpus * CFS_PERIOD_MICROSECONDS,),)}`,
            ],);
          },
        },),
      ],
    },),
  ],
},);
