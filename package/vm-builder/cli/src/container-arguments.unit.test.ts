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
  DISK_WEIGHT_OFF,
  DISK_WEIGHT_SWITCH,
  LOWEST_DISK_WEIGHT,
} from '@monochromatic-dev/container-limit-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  bootcConverterArguments,
  IMAGE_BUILD_LIMITS,
  IMAGE_CHECK_LIMITS,
  imageBuildArguments,
  imageCheckLimitArguments,
} from '../dist/final/node/container-arguments.mjs';

/**
 A made-up rootful cgroup hierarchy where the kernel offers `io.weight`.
 */
await using weightFixture = await mkdtempDisposable(join(scratchRoot(), 'vm-builder-container-limits-',),);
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

/**
 Inputs of the converter container, spelled as fixture paths.
 */
const fixtureConverter = {
  outputDirectory: '/out',
  diskConfigDirectory: '/config-dir',
  imageTag: 'localhost/fixture:latest',
};

await describe({
  name: 'the rootful containers of the build pipeline',
  children: [
    describe({
      name: bootcConverterArguments.name,
      children: [
        it({
          name: 'puts the privileged converter at the lowest disk weight',
          fn: async () => {
            const args = bootcConverterArguments(fixtureConverter,);
            expect(args,).toContain(`--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,);
            expect(args,).toContain(`--cgroup-conf=io.weight=${String(LOWEST_DISK_WEIGHT,)}`,);
          },
        },),
        it({
          name: 'gives the privileged converter CPU, memory and process limits',
          fn: async () => {
            const args = bootcConverterArguments(fixtureConverter,);
            expect(args.some((argument,) => argument.startsWith('--cpus=',),),).toBe(true,);
            expect(args.some((argument,) => argument.startsWith('--memory=',),),).toBe(true,);
            expect(args.some((argument,) => argument.startsWith('--pids-limit=',),),).toBe(true,);
          },
        },),
        it({
          name: 'keeps every limit before the image the converter runs',
          fn: async () => {
            const args = bootcConverterArguments(fixtureConverter,);
            const converterImage = args.findIndex((argument,) => argument.includes('bootc-image-builder',),);
            expect(converterImage,).toBeGreaterThan(0,);
            for (const flag of [
              '--cpus=',
              '--memory=',
              '--pids-limit=',
              '--blkio-weight=',
              '--cgroup-conf=',
            ]) {
              const position = args.findIndex((argument,) => argument.startsWith(flag,),);
              expect(position,).toBeGreaterThan(-1,);
              expect(position,).toBeLessThan(converterImage,);
            }
          },
        },),
        it({
          name: 'still runs privileged with the bootc-image-builder image and the disk config',
          fn: async () => {
            const args = bootcConverterArguments(fixtureConverter,);
            expect(args,).toContain('--privileged',);
            expect(args,).toContain('/config/disk.toml',);
            expect(args.at(-1,),).toBe(fixtureConverter.imageTag,);
          },
        },),
      ],
    },),
    describe({
      name: imageBuildArguments.name,
      children: [
        it({
          name: 'bounds the rootful image build with memory and the CFS quota',
          fn: async () => {
            const args = imageBuildArguments({
              imageTag: fixtureConverter.imageTag,
              containerfile: '/p/Containerfile',
              ignorefile: '/p/.containerignore',
              contextDirectory: '/repo',
            },);
            expect(args.slice(0, 2,),).toEqual(['podman', 'build',],);
            expect(args,).toContain(`--memory=${IMAGE_BUILD_LIMITS.memory}`,);
            expect(args.some((argument,) => argument.startsWith('--cpu-quota=',),),).toBe(true,);
            expect(args.at(-1,),).toBe('/repo',);
            expect(args.indexOf('--file',),).toBeLessThan(args.indexOf('--ignorefile',),);
            expect(args[args.indexOf('--ignorefile',) + 1],).toBe('/p/.containerignore',);
            expect(args.indexOf('--ignorefile',),).toBeLessThan(args.length - 1,);
          },
        },),
        it({
          name: 'carries no option `podman build` lacks',
          fn: async () => {
            const args = imageBuildArguments({
              imageTag: fixtureConverter.imageTag,
              containerfile: '/p/Containerfile',
              ignorefile: '/p/.containerignore',
              contextDirectory: '/repo',
            },);
            expect(args.some((argument,) => argument.startsWith('--blkio-weight',),),).toBe(false,);
            expect(args.some((argument,) => argument.startsWith('--pids-limit',),),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: imageCheckLimitArguments.name,
      children: [
        it({
          name: 'bounds an image:check container with memory, CPUs, processes and the shared disk weight',
          fn: async () => {
            expect(imageCheckLimitArguments({
              controlGroupRoot: weightFixture.path,
            },),).toEqual([
              `--memory=${IMAGE_CHECK_LIMITS.memory}`,
              `--cpus=${String(IMAGE_CHECK_LIMITS.cpus,)}`,
              `--pids-limit=${String(IMAGE_CHECK_LIMITS.pidsLimit,)}`,
              `--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,
              `--cgroup-conf=io.weight=${String(LOWEST_DISK_WEIGHT,)}`,
            ],);
          },
        },),
        it({
          name: 'keeps memory, CPUs and processes with no weight when the disk-weight switch says off',
          fn: async () => {
            expect(imageCheckLimitArguments({
              environment: { [DISK_WEIGHT_SWITCH]: DISK_WEIGHT_OFF, },
            },),).toEqual([
              `--memory=${IMAGE_CHECK_LIMITS.memory}`,
              `--cpus=${String(IMAGE_CHECK_LIMITS.cpus,)}`,
              `--pids-limit=${String(IMAGE_CHECK_LIMITS.pidsLimit,)}`,
            ],);
          },
        },),
      ],
    },),
  ],
},);
