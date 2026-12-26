/**
 Controls for the memory headroom and processor allowance readings, using
 computers held in memory: no case reads this host's `/proc` or `/sys/fs/cgroup`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  availableProcessors,
  memoryHeadroomBytes,
  standInSources,
  type LocalResourceSources,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Bytes in one mebibyte, the unit these cases state sizes in.
 */
const MIB = 1_024 * 1_024;

/**
 An error shaped as the operating system reports a missing file.
 */
function missingError(): Error & { code: string; } {
  return Object.assign(
    new Error('ENOENT: no such file',),
    { code: 'ENOENT', },
  );
}

/**
 Fixture `/proc/meminfo` stating the given available bytes.

 @param availableBytes - available bytes, or `undefined` to leave the field out

 @returns file text
 */
function meminfoOf({ availableBytes, }: { readonly availableBytes?: number; },): string {
  if (availableBytes === undefined)
    return 'MemTotal: 4_194_304 kB\n';
  return `MemTotal: 4_194_304 kB\nMemAvailable: ${String(availableBytes / 1_024,)} kB\nSwapTotal: 0 kB\n`;
}

/**
 Sources that answer the given files on this host's cgroup mount path.

 @param files - path to file text

 @param platform - platform the sources claim

 @returns sources for one case
 */
function sourcesWith({
  files,
  platform = 'linux',
}: {
  readonly files: ReadonlyMap<string, string>;
  readonly platform?: NodeJS.Platform;
},): LocalResourceSources {
  /**
   Stand-in sources supplying the fields a reading needs.
   */
  const base = standInSources({
    computer: { mounts: [], },
    counters: [],
    elapsedMs: 1,
  },);
  return {
    ...base,
    platform,
    readText: async function read(path: string,): Promise<string> {
      /**
       Text of the asked file.
       */
      const text = files.get(path,);
      if (text === undefined)
        throw missingError();
      return text;
    },
  };
}

/**
 One cgroup directory's memory file texts.

 @param max - `memory.max` text

 @param current - `memory.current` text

 @param inactiveFile - bytes of `inactive_file`, or `undefined` to leave the counter out

 @param high - `memory.high` text, or `undefined` to leave the file out

 @returns files of that directory mapping relative name to text
 */
function memoryFiles({
  max,
  current,
  inactiveFile,
  high,
}: {
  readonly max: string;
  readonly current: string;
  readonly inactiveFile?: number;
  readonly high?: string;
},): Readonly<Record<string, string>> {
  return {
    'memory.current': `${current}\n`,
    'memory.max': `${max}\n`,
    'memory.stat': (inactiveFile === undefined)
      ? 'anon 0\n'
      : `anon 0\ninactive_file ${String(inactiveFile,)}\n`,
    ...((high === undefined) ? {} : { 'memory.high': `${high}\n`, }),
  };
}

/**
 Builds a files map with one `/proc/self/cgroup`, `/proc/meminfo` and cgroup
 directories.

 @param memAvailable - available bytes `/proc/meminfo` states

 @param selfCgroup - text of `/proc/self/cgroup`

 @param directories - cgroup directory path to its files

 @returns files map
 */
function computerOf({
  memAvailable,
  selfCgroup = '0::/work/leaf\n',
  directories,
}: {
  readonly memAvailable: number;
  readonly selfCgroup?: string;
  readonly directories: Readonly<Record<string, Readonly<Record<string, string>>>>;
},): Map<string, string> {
  /**
   Cgroup directories with every ancestor of the process up to the root given
   unlimited memory, as a real hierarchy has them.
   */
  const filled: Record<string, Readonly<Record<string, string>>> = { ...directories, };
  if (selfCgroup.startsWith('0::',)) {
    /**
     Path of the process's cgroup.
     */
    const cgroupPath = selfCgroup.slice('0::'.length,)
      .trim();
    /**
     Names between the hierarchy's slashes.
     */
    const segments = cgroupPath.split('/',)
      .filter(function hasName(part,) {
        return part !== '';
      },);
    /**
     Paths of the mount root and every ancestor.
     */
    const ancestors = [
      '/',
      ...segments.map(function prefix(_part, index,) {
        return `/${segments.slice(
          0,
          index + 1,
        )
          .join('/',)}`;
      },),
    ];
    for (const path of ancestors) {
      if (path in filled)
        continue;
      filled[path] = memoryFiles({
        current: '0',
        inactiveFile: 0,
        max: 'max',
      },);
    }
  }
  /**
   Files of the stand-in computer.
   */
  const files = new Map<string, string>([
    ['/proc/meminfo', meminfoOf({ availableBytes: memAvailable, },),],
    ['/proc/self/cgroup', selfCgroup,],
  ],);
  for (const [directory, entries,] of Object.entries(filled,)) {
    for (const [name, text,] of Object.entries(entries,)) {
      files.set(
        `/sys/fs/cgroup${directory === '/' ? '' : directory}/${name}`,
        text,
      );
    }
  }
  return files;
}

/**
 Writes one `cpu.max` file for a cgroup directory.

 @param directories - map being filled

 @param directory - cgroup path

 @param text - `cpu.max` text
 */
function withCpuMax(
  directories: Record<string, Record<string, string>>,
  directory: string,
  text: string,
): void {
  directories[directory] = {
    ...directories[directory],
    'cpu.max': `${text}\n`,
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Memory headroom

    describe({
      name: memoryHeadroomBytes.name,
      children: [
        it({
          name: 'takes the least room left by a nested cgroup and its ancestors',
          fn: async () => {
            /**
             Files of a computer with a leaf, a parent and the mount root.
             */
            const files = computerOf({
              directories: {
                '/': memoryFiles({
                  current: String(100 * MIB,),
                  inactiveFile: 0,
                  max: 'max',
                },),
                '/work': memoryFiles({
                  current: String(420 * MIB,),
                  inactiveFile: 0,
                  max: String(500 * MIB,),
                },),
                '/work/leaf': memoryFiles({
                  current: String(100 * MIB,),
                  high: String(400 * MIB,),
                  inactiveFile: 20 * MIB,
                  max: String(600 * MIB,),
                },),
              },
              memAvailable: 4 * 1_024 * MIB,
            },);
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(80 * MIB,);
          },
        },),
        it({
          name: 'skips an ancestor whose memory files do not exist',
          fn: async () => {
            /**
             Files of a computer whose ancestors hold no memory controller files.
             */
            const files = new Map<string, string>([
              ['/proc/meminfo', meminfoOf({ availableBytes: 4 * 1_024 * MIB, },),],
              ['/proc/self/cgroup', '0::/work/leaf\n',],
              ['/sys/fs/cgroup/work/leaf/memory.current', `${String(10 * MIB,)}\n`,],
              ['/sys/fs/cgroup/work/leaf/memory.max', `${String(100 * MIB,)}\n`,],
              ['/sys/fs/cgroup/work/leaf/memory.stat', 'inactive_file 0\n',],
            ],);
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(90 * MIB,);
          },
        },),
        it({
          name: 'counts reclaimable inactive_file as free',
          fn: async () => {
            /**
             Files of a computer whose only cgroup has reclaimable file cache.
             */
            const files = computerOf({
              directories: {
                '/': memoryFiles({
                  current: String(250 * MIB,),
                  inactiveFile: 60 * MIB,
                  max: String(300 * MIB,),
                },),
              },
              memAvailable: 4 * 1_024 * MIB,
              selfCgroup: '0::/\n',
            },);
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(110 * MIB,);
          },
        },),
        it({
          name: 'caps the answer at MemAvailable when the cgroup leaves more',
          fn: async () => {
            /**
             Files of a computer whose cgroup limit is larger than available memory.
             */
            const files = computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: '0',
                  inactiveFile: 0,
                  max: String(2 * 1_024 * MIB,),
                },),
              },
              memAvailable: 300 * MIB,
            },);
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(300 * MIB,);
          },
        },),
        it({
          name: 'never answers below zero when use is over the limit',
          fn: async () => {
            /**
             Files of a computer whose cgroup is already past its limit.
             */
            const files = computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: String(150 * MIB,),
                  inactiveFile: 0,
                  max: String(100 * MIB,),
                },),
              },
              memAvailable: 4 * 1_024 * MIB,
            },);
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(0,);
          },
        },),
        ...([
          {
            label: 'no cgroup v2 line is present',
            files: computerOf({
              directories: {},
              memAvailable: 512 * MIB,
              selfCgroup: '1:cpu:/work/leaf\n',
            },),
          },
          {
            label: 'the self cgroup file is absent',
            files: new Map<string, string>([
              ['/proc/meminfo', meminfoOf({ availableBytes: 512 * MIB, },),],
            ],),
          },
          {
            label: 'a required memory file is unreadable',
            files: computerOf({
              directories: {
                '/work/leaf': { 'memory.max': `${String(100 * MIB,)}\n`, },
              },
              memAvailable: 512 * MIB,
            },),
          },
          {
            label: 'memory.max is malformed',
            files: computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: '0',
                  inactiveFile: 0,
                  max: 'not-a-number',
                },),
              },
              memAvailable: 512 * MIB,
            },),
          },
          {
            label: 'inactive_file is missing from memory.stat',
            files: computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: '0',
                  max: String(100 * MIB,),
                },),
              },
              memAvailable: 512 * MIB,
            },),
          },
          {
            label: 'memory.current is malformed',
            files: computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: 'many',
                  inactiveFile: 0,
                  max: String(100 * MIB,),
                },),
              },
              memAvailable: 512 * MIB,
            },),
          },
          {
            label: 'memory.stat is absent',
            files: computerOf({
              directories: {
                '/work/leaf': {
                  'memory.current': '0\n',
                  'memory.max': `${String(100 * MIB,)}\n`,
                },
              },
              memAvailable: 512 * MIB,
            },),
          },
          {
            label: 'the system is not Linux',
            files: computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: String(90 * MIB,),
                  inactiveFile: 0,
                  max: String(100 * MIB,),
                },),
              },
              memAvailable: 256 * MIB,
            },),
            platform: 'darwin' as const,
          },
        ] as readonly {
          readonly label: string;
          readonly files: Map<string, string>;
          readonly platform?: NodeJS.Platform;
        }[]).map(({ label, files, platform, },) => it({
          name: `answers MemAvailable when ${label}`,
          fn: async () => {
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({
              files,
              ...((platform === undefined) ? {} : { platform, }),
            },),);
            expect(answer,).toBe(
              label === 'the system is not Linux' ? 256 * MIB : 512 * MIB,
            );
          },
        },)),
        it({
          name: 'ignores memory.high when it states max',
          fn: async () => {
            /**
             Files of a computer whose leaf soft limit is unlimited.
             */
            const files = computerOf({
              directories: {
                '/work/leaf': memoryFiles({
                  current: String(10 * MIB,),
                  high: 'max',
                  inactiveFile: 0,
                  max: String(100 * MIB,),
                },),
              },
              memAvailable: 512 * MIB,
            },);
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(90 * MIB,);
          },
        },),
        ...([
          {
            label: '/proc/meminfo is absent',
            files: new Map<string, string>(),
          },
          {
            label: 'MemAvailable is missing',
            files: new Map<string, string>([['/proc/meminfo', meminfoOf({},),],],),
          },
        ] as const).map(({ label, files, },) => it({
          name: `answers zero when ${label}`,
          fn: async () => {
            /**
             Answer of the reading.
             */
            const answer = await memoryHeadroomBytes(sourcesWith({ files, },),);
            expect(answer,).toBe(0,);
          },
        },)),
      ],
    },),

    //endregion Memory headroom

    //region Processor allowance

    describe({
      name: availableProcessors.name,
      children: [
        it({
          name: 'reads the smallest finite quota from the cgroup and every ancestor above it',
          fn: async () => {
            /**
             Cgroup directories with nested CPU quotas.
             */
            const directories: Record<string, Record<string, string>> = {};
            withCpuMax(
              directories,
              '/work/leaf',
              '400000 100000',
            );
            withCpuMax(
              directories,
              '/work',
              '300000 100000',
            );
            withCpuMax(
              directories,
              '/',
              '200000 100000',
            );
            expect(await availableProcessors({
              available: 32,
              sources: sourcesWith({ files: computerOf({
                directories,
                memAvailable: 1_024 * MIB,
              },), },),
            },),).toBe(2,);
          },
        },),
        it({
          name: 'ignores a max quota and reads the quota above it',
          fn: async () => {
            /**
             Cgroup directories whose leaf quota is unlimited.
             */
            const directories: Record<string, Record<string, string>> = {};
            withCpuMax(
              directories,
              '/work/leaf',
              'max 100000',
            );
            withCpuMax(
              directories,
              '/work',
              '300000 100000',
            );
            expect(await availableProcessors({
              available: 32,
              sources: sourcesWith({ files: computerOf({
                directories,
                memAvailable: 1_024 * MIB,
              },), },),
            },),).toBe(3,);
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
          {
            label: 'malformed quota text falls back',
            quota: 'not-a-quota 100000',
            expected: 12,
          },
          {
            label: 'a zero period falls back',
            quota: '100000 0',
            expected: 12,
          },
        ] as const).map(({ label, quota, expected, },) => it({
          name: label,
          fn: async () => {
            /**
             Cgroup directories with only the leaf quota.
             */
            const directories: Record<string, Record<string, string>> = {};
            withCpuMax(
              directories,
              '/work/leaf',
              quota,
            );
            expect(await availableProcessors({
              available: 12,
              sources: sourcesWith({ files: computerOf({
                directories,
                memAvailable: 1_024 * MIB,
              },), },),
            },),).toBe(expected,);
          },
        },)),
        ...([
          {
            label: 'every quota is max',
            directories: () => {
              /**
               Directories with unlimited quotas.
               */
              const directories: Record<string, Record<string, string>> = {};
              withCpuMax(
                directories,
                '/work/leaf',
                'max 100000',
              );
              withCpuMax(
                directories,
                '/',
                'max 100000',
              );
              return directories;
            },
          },
          {
            label: 'no cpu.max exists',
            directories: () => ({}),
          },
          {
            label: 'the self cgroup file has no v2 line',
            directories: () => ({}),
            selfCgroup: '1:cpu:/work/leaf\n',
          },
          {
            label: 'the system is not Linux',
            directories: () => ({}),
            platform: 'darwin' as const,
          },
        ] as readonly {
          readonly label: string;
          readonly directories: () => Record<string, Record<string, string>>;
          readonly selfCgroup?: string;
          readonly platform?: NodeJS.Platform;
        }[]).map(({ label, directories, selfCgroup, platform, },) => it({
          name: `returns the affinity-mask answer when ${label}`,
          fn: async () => {
            expect(await availableProcessors({
              available: 12,
              sources: sourcesWith({
                files: computerOf({
                  directories: directories(),
                  memAvailable: 1_024 * MIB,
                  ...((selfCgroup === undefined) ? {} : { selfCgroup, }),
                },),
                ...((platform === undefined) ? {} : { platform, }),
              },),
            },),).toBe(12,);
          },
        },)),
        it({
          name: 'caps a quota larger than the affinity mask at the affinity mask',
          fn: async () => {
            /**
             Cgroup directories with one large quota.
             */
            const directories: Record<string, Record<string, string>> = {};
            withCpuMax(
              directories,
              '/work/leaf',
              '800000 100000',
            );
            expect(await availableProcessors({
              available: 3,
              sources: sourcesWith({ files: computerOf({
                directories,
                memAvailable: 1_024 * MIB,
              },), },),
            },),).toBe(3,);
          },
        },),
        it({
          name: 'never answers below one when the affinity mask is not positive',
          fn: async () => {
            /**
             Cgroup directories with a four-processor quota.
             */
            const directories: Record<string, Record<string, string>> = {};
            withCpuMax(
              directories,
              '/work/leaf',
              '400000 100000',
            );
            expect(await availableProcessors({
              available: 0,
              sources: sourcesWith({ files: computerOf({
                directories,
                memAvailable: 1_024 * MIB,
              },), },),
            },),).toBe(1,);
          },
        },),
      ],
    },),

    //endregion Processor allowance
  ],
},);

//endregion
