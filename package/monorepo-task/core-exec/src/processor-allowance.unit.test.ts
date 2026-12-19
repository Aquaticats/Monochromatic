import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { availableProcessors, } from '../dist/final/node/testing.mjs';

//region Fixture helpers

/**
 Paths of one throwaway cgroup v2 hierarchy and the process's membership file.
 */
type CgroupFixture = {
  readonly cgroupMount: string;
  readonly selfCgroupPath: string;
};

/**
 Writes a `cpu.max` file into one cgroup directory of a throwaway hierarchy.
 */
async function writeCpuMax({
  directory,
  text,
}: {
  readonly directory: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(
    directory,
    { recursive: true, },
  );
  await writeFile(
    join(
      directory,
      'cpu.max',
    ),
    text,
  );
}

/**
 Creates a throwaway cgroup hierarchy, runs one check against it, and removes it.
 */
async function withCgroupFixture({
  cgroupPath,
  selfCgroupText,
}: {
  readonly cgroupPath?: string;
  readonly selfCgroupText?: string;
}, run: (fixture: CgroupFixture,) => Promise<void>,): Promise<void> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'processor-allowance-',),);
  const cgroupMount = join(
    directory.path,
    'cgroup',
  );
  const selfCgroupPath = join(
    directory.path,
    'self-cgroup',
  );
  await mkdir(
    cgroupMount,
    { recursive: true, },
  );
  if (selfCgroupText !== undefined) {
    await writeFile(
      selfCgroupPath,
      selfCgroupText,
    );
  }
  if (cgroupPath !== undefined) {
    await mkdir(
      join(
        cgroupMount,
        `.${cgroupPath}`,
      ),
      { recursive: true, },
    );
  }
  await run({
    cgroupMount,
    selfCgroupPath,
  },);
}

//endregion Fixture helpers

await describe({
  name: availableProcessors.name,
  children: [
    it({
      name: 'reads the smallest finite quota from the cgroup and every ancestor above it',
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText: '0::/work/leaf\n',
        }, async (fixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: '400000 100000\n',
          },);
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
            ),
            text: '300000 100000\n',
          },);
          await writeCpuMax({
            directory: fixture.cgroupMount,
            text: '200000 100000\n',
          },);
          expect(await availableProcessors({
            available: 32,
            ...fixture,
          },),).toBe(2,);
        },);
      },
    },),
    it({
      name: 'ignores a cpu.max whose quota is max and reads the quota above it',
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText: '0::/work/leaf\n',
        }, async (fixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: 'max 100000\n',
          },);
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
            ),
            text: '300000 100000\n',
          },);
          expect(await availableProcessors({
            available: 32,
            ...fixture,
          },),).toBe(3,);
        },);
      },
    },),
    ...([
      {
        label: 'a quota below one processor still allows one',
        quota: '50000 100000',
        expected: 1,
      },
      {
        label: 'a fractional quota is floored to whole processors',
        quota: '150000 100000',
        expected: 1,
      },
      {
        label: 'three and a half processors allow three',
        quota: '350000 100000',
        expected: 3,
      },
    ] as const).map(({ label, quota, expected, },) => it({
      name: label,
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText: '0::/work/leaf\n',
        }, async (fixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: `${quota}\n`,
          },);
          expect(await availableProcessors({
            available: 32,
            ...fixture,
          },),).toBe(expected,);
        },);
      },
    },)),
    ...([
      {
        label: 'every cpu.max line above the cgroup is max',
        setup: async (fixture: CgroupFixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: 'max 100000\n',
          },);
          await writeCpuMax({
            directory: fixture.cgroupMount,
            text: 'max 100000\n',
          },);
        },
      },
      {
        label: 'no cpu.max file exists in the hierarchy',
        setup: async () => {},
      },
      {
        label: 'the cpu.max files are malformed',
        setup: async (fixture: CgroupFixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: 'not-a-quota 100000\n',
          },);
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
            ),
            text: '100000 0\n',
          },);
          await writeCpuMax({
            directory: fixture.cgroupMount,
            text: '100000 100000 extra\n',
          },);
        },
      },
    ] as const).map(({ label, setup, },) => it({
      name: `returns the affinity-mask answer when ${label}`,
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText: '0::/work/leaf\n',
        }, async (fixture,) => {
          await setup(fixture,);
          expect(await availableProcessors({
            available: 12,
            ...fixture,
          },),).toBe(12,);
        },);
      },
    },)),
    it({
      name: 'returns the affinity-mask answer when the self cgroup file is absent',
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
        }, async (fixture,) => {
          expect(await availableProcessors({
            available: 7,
            ...fixture,
          },),).toBe(7,);
        },);
      },
    },),
    ...([
      {
        label: 'only a cgroup v1 hierarchy line is present',
        selfCgroupText: '1:cpu:/work/leaf\n',
      },
      {
        label: 'the cgroup v2 line holds no path',
        selfCgroupText: '0::\n',
      },
    ] as const).map(({ label, selfCgroupText, },) => it({
      name: `returns the affinity-mask answer when ${label}`,
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText,
        }, async (fixture,) => {
          expect(await availableProcessors({
            available: 7,
            ...fixture,
          },),).toBe(7,);
        },);
      },
    },)),
    it({
      name: 'caps a quota larger than the affinity mask at the affinity mask',
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText: '0::/work/leaf\n',
        }, async (fixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: '800000 100000\n',
          },);
          expect(await availableProcessors({
            available: 3,
            ...fixture,
          },),).toBe(3,);
        },);
      },
    },),
    it({
      name: 'never answers below one when the affinity mask is not positive',
      fn: async () => {
        await withCgroupFixture({
          cgroupPath: '/work/leaf',
          selfCgroupText: '0::/work/leaf\n',
        }, async (fixture,) => {
          await writeCpuMax({
            directory: join(
              fixture.cgroupMount,
              'work',
              'leaf',
            ),
            text: '400000 100000\n',
          },);
          expect(await availableProcessors({
            available: 0,
            ...fixture,
          },),).toBe(1,);
        },);
      },
    },),
  ],
},);

//endregion
