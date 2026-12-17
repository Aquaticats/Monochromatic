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
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  containerLimitArguments,
  DISK_WEIGHT_OFF,
  DISK_WEIGHT_SWITCH,
  diskWeightArguments,
  LOWEST_DISK_WEIGHT,
} from './index.ts';

/**
 Expected weight arguments when the machine has the weight.
 */
const bothWeightArguments = [
  `--blkio-weight=${String(LOWEST_DISK_WEIGHT,)}`,
  `--cgroup-conf=io.weight=${String(LOWEST_DISK_WEIGHT,)}`,
];

/**
 Limits differing in every field, so a helper that ignored one would show it.
 */
const fixtureLimits = {
  memory: '512m',
  cpus: 1.5,
  pidsLimit: 64,
};

/**
 A sink collecting the one note written to standard error.
 */
type RecordedStderr = {
  readonly lines: readonly string[];
  readonly sink: { readonly write: (text: string) => boolean; };
};

/**
 Builds a sink that records every write.

 @returns the recorded lines and the sink to pass
 */
function recordingStderr(): RecordedStderr {
  const lines: string[] = [];
  return {
    lines,
    sink: {
      write(text: string,): boolean {
        lines.push(text,);
        return true;
      },
    },
  };
}

/**
 Creates a made-up cgroup hierarchy under the test scratch root.

 @param files - relative paths and file contents to write

 @returns the fixture folder, disposed when the test ends
 */
async function cgroupFixture(
  files: Readonly<Record<string, string>>,
): Promise<{ readonly path: string } & AsyncDisposable> {
  const root = await mkdtempDisposable(join(scratchRoot(), 'disk-weight-support-',),);
  await Promise.all(Object.entries(files,)
    .map(async function writeFixture([relative, content,],) {
      const destination = join(root.path, relative,);
      await mkdir(dirname(destination,), { recursive: true, },);
      await writeFile(destination, content, 'utf8',);
    },),);
  return root;
}

/**
 A v2 root whose controllers include `io` and whose subtree enables every controller.
 */
const v2RootWithIo = {
  'cgroup.controllers': 'cpuset cpu io memory pids\n',
  'cgroup.subtree_control': 'cpuset cpu io memory pids\n',
};

await describe({
  name: 'the disk-weight inspection',
  children: [
    it({
      name: 'keeps both weight arguments for a rootful v2 container whose cgroup has io.weight',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'io.cost.model': '',
          'system.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
          'system.slice/io.weight': 'default 100\n',
          'system.slice/io.bfq.weight': 'default 100\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          rootful: true,
          stderr: recorded.sink,
        },),).toEqual(bothWeightArguments,);
        expect(recorded.lines,).toEqual([],);
      },
    },),
    it({
      name: 'leaves the weight out on a rootful v2 kernel that has io but no io.weight, and says so on standard error once',
      fn: async () => {
        await using rootWithoutWeight = await cgroupFixture({
          ...v2RootWithIo,
          'workload.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: rootWithoutWeight.path,
          rootful: true,
          stderr: recorded.sink,
        },),).toEqual([],);
        expect(recorded.lines,).toHaveLength(1,);
        expect(recorded.lines[0],).toContain('io.weight',);
        expect(recorded.lines[0]?.endsWith('\n',),).toBe(true,);
      },
    },),
    it({
      name: 'keeps both weight arguments for a rootless v2 container whose user manager delegated io and has io.weight',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'user.slice/user-1000.slice/user@1000.service/cgroup.controllers': 'cpuset cpu io memory pids\n',
          'user.slice/user-1000.slice/user@1000.service/user.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
          'user.slice/user-1000.slice/user@1000.service/user.slice/io.weight': 'default 100\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          userId: 1_000,
          stderr: recorded.sink,
        },),).toEqual(bothWeightArguments,);
        expect(recorded.lines,).toEqual([],);
      },
    },),
    it({
      name: 'leaves the weight out for a rootless v2 machine whose user manager was not delegated io',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'io.cost.model': '',
          'system.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
          'system.slice/io.weight': 'default 100\n',
          'user.slice/user-1000.slice/user@1000.service/cgroup.controllers': 'cpu memory pids\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          userId: 1_000,
          stderr: recorded.sink,
        },),).toEqual([],);
        expect(recorded.lines,).toHaveLength(1,);
      },
    },),
    it({
      name: 'leaves the weight out for a rootless v2 machine whose kernel has no io.weight',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'user.slice/user-1000.slice/user@1000.service/cgroup.controllers': 'cpuset cpu io memory pids\n',
          'user.slice/user-1000.slice/user@1000.service/user.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          userId: 1_000,
          stderr: recorded.sink,
        },),).toEqual([],);
        expect(recorded.lines,).toHaveLength(1,);
      },
    },),
    it({
      name: 'leaves the weight out on cgroup v1, which has no io.weight and refuses --cgroup-conf',
      fn: async () => {
        await using root = await cgroupFixture({
          'blkio/blkio.weight': '100\n',
          'blkio/blkio.bfq.weight': '100\n',
          'cpu/cgroup.procs': '',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          rootful: true,
          stderr: recorded.sink,
        },),).toEqual([],);
        expect(recorded.lines,).toHaveLength(1,);
      },
    },),
    it({
      name: 'leaves the weight out for a rootless cgroup v1 machine, whose engine ignores resource limits',
      fn: async () => {
        await using root = await cgroupFixture({
          'blkio/blkio.weight': '100\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          userId: 1_000,
          stderr: recorded.sink,
        },),).toEqual([],);
        expect(recorded.lines,).toHaveLength(1,);
      },
    },),
    it({
      name: 'keeps both weight arguments where the hierarchy cannot be told, as a missing folder does',
      fn: async () => {
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: '/a-folder-that-does-not-exist-for-this-test',
          userId: 1_000,
          stderr: recorded.sink,
        },),).toEqual(bothWeightArguments,);
        expect(recorded.lines,).toEqual([],);
      },
    },),
    it({
      name: 'keeps both weight arguments where a rootless machine has no user manager folder, as today',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'io.cost.model': '',
          'system.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
          'system.slice/io.weight': 'default 100\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: {},
          controlGroupRoot: root.path,
          userId: 1_000,
          stderr: recorded.sink,
        },),).toEqual(bothWeightArguments,);
        expect(recorded.lines,).toEqual([],);
      },
    },),
    it({
      name: 'returns no argument silently when the switch says off, even where the weight is absent',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'workload.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
        },);
        const recorded = recordingStderr();
        expect(diskWeightArguments({
          environment: { [DISK_WEIGHT_SWITCH]: DISK_WEIGHT_OFF, },
          controlGroupRoot: root.path,
          rootful: true,
          stderr: recorded.sink,
        },),).toEqual([],);
        expect(recorded.lines,).toEqual([],);
      },
    },),
    it({
      name: 'keeps memory, CPU and process limits when the machine has no disk weight',
      fn: async () => {
        await using root = await cgroupFixture({
          ...v2RootWithIo,
          'workload.slice/cgroup.controllers': 'cpuset cpu io memory pids\n',
        },);
        const recorded = recordingStderr();
        expect(containerLimitArguments({
          ...fixtureLimits,
          environment: {},
          controlGroupRoot: root.path,
          rootful: true,
          stderr: recorded.sink,
        },),).toEqual([
          '--memory=512m',
          '--cpus=1.5',
          '--pids-limit=64',
        ],);
        expect(recorded.lines,).toHaveLength(1,);
      },
    },),
  ],
},);
