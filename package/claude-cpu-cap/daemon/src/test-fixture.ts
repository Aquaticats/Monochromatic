import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';
import { writeSensors, } from './test-fixture-hwmon.ts';
import type {
  NotifyDesktop,
  Paths,
} from '../dist/final/node/index.mjs';

// The recording logger lives in its own file to keep this one under the line limit; tests keep importing it here.
export {
  recordingLogger,
  type RecordingLogger,
} from './test-fixture-recording-logger.ts';

// The fixtures that write into a host's process table live in their own file to keep this one under the line limit; tests keep
// importing them here.
export {
  FIXTURE_CONTROLLING_TERMINAL,
  notificationRecorder,
  recordingEnding,
  writeMeminfo,
  writeProcess,
  writeProcessProgress,
  writeUptime,
} from './test-fixture-processes.ts';

/**
 Name of the tool cgroup the fixture's cgroup directory stands for, the live one's own name, so a session's tool commands and
 its hook runs are told apart in the fixture exactly as they are on this host.
 */
export const TOOL_CGROUP_LEAF = 'claude-code-bash';

/**
 Seconds since boot the fixture's `proc/uptime` reports, the origin a process's start ticks are counted from.
 */
const FIXTURE_UPTIME_SECONDS = 1_000_000;

/**
 Total memory the fixture's `proc/meminfo` reports, in kB: 64 GiB.
 */
const FIXTURE_MEM_TOTAL_KB = 67_108_864;

/**
 Available memory the fixture reports, in kB: three quarters of the total, so an ordinary fixture host is 25 percent taken.
 */
const FIXTURE_MEM_AVAILABLE_KB = 50_331_648;

/**
 Creates a disposable host: a hwmon tree resembling the 7950X machine, proc files, a cap file, a cgroup `cpu.max`
 with both weight files (`io.weight` and `io.bfq.weight`, each at the kernel default of 100), and a sample directory path
 that `writeSample` creates, so tests never touch the real system.
 Tests of a kernel that offers one weight file only remove the other.

 @param threads - text written to the cap file
 
 @param cpuPressure - `avg10` written to the CPU pressure file

 @returns the fixture paths and the root directory, which removes itself when the
   caller's scope ends

 @example
 ```ts
 await using host = await makeHost({ threads: '28', cpuPressure: 1, },);
 const { paths, } = host;
 ```
 */
export async function makeHost({
  threads,
  cpuPressure,
}: Readonly<{
  threads: string;
  cpuPressure: number;
}>,): Promise<Readonly<{
  root: string;
  paths: Paths
  [Symbol.asyncDispose]: () => Promise<void>;
}>> {
  /**
   Root of the disposable host.
   */
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    'cpu-cap-host-',
  ),);
  /**
   Fixture paths are built from a plain path, so cases pass them on unchanged.
   */
  const root = directory.path;
  await writeSensors({ root, },);
  await mkdir(
    join(
      root,
      'proc',
      'pressure',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'proc',
      'pressure',
      'cpu',
    ),
    `some avg10=${cpuPressure.toFixed(2,)} avg60=0.00 avg300=0.00 total=0\n`
      + 'full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n',
  );
  await writeFile(
    join(
      root,
      'proc',
      'pressure',
      'memory',
    ),
    'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n',
  );
  await writeFile(
    join(
      root,
      'proc',
      'cpuinfo',
    ),
    'cpu MHz\t\t: 4400.0\ncpu MHz\t\t: 4500.0\n',
  );
  await writeFile(
    join(
      root,
      'proc',
      'loadavg',
    ),
    '10.66 9.00 8.00 1/100 12345\n',
  );
  await writeFile(
    join(
      root,
      'proc',
      'uptime',
    ),
    `${FIXTURE_UPTIME_SECONDS.toFixed(2)} 0.00\n`,
  );
  await writeFile(
    join(
      root,
      'proc',
      'meminfo',
    ),
    `MemTotal:       ${String(FIXTURE_MEM_TOTAL_KB,)} kB\n`
      + `MemAvailable:   ${String(FIXTURE_MEM_AVAILABLE_KB,)} kB\n`,
  );
  await mkdir(
    join(
      root,
      'cgroup',
      TOOL_CGROUP_LEAF,
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'cgroup',
      TOOL_CGROUP_LEAF,
      'cpu.max',
    ),
    'max 100000\n',
  );
  await writeFile(
    join(
      root,
      'cgroup',
      TOOL_CGROUP_LEAF,
      'io.weight',
    ),
    'default 100\n',
  );
  await writeFile(
    join(
      root,
      'cgroup',
      TOOL_CGROUP_LEAF,
      'io.bfq.weight',
    ),
    'default 100\n',
  );
  await writeFile(
    join(
      root,
      'threads',
    ),
    `${threads}\n`,
  );
  return {
    root,
    paths: {
      capFile: join(
        root,
        'threads',
      ),
      cgroupFile: join(
        root,
        'cgroup',
        TOOL_CGROUP_LEAF,
        'cpu.max',
      ),
      ioWeightFile: join(
        root,
        'cgroup',
        TOOL_CGROUP_LEAF,
        'io.weight',
      ),
      ioBfqWeightFile: join(
        root,
        'cgroup',
        TOOL_CGROUP_LEAF,
        'io.bfq.weight',
      ),
      hwmonRoot: join(
        root,
        'hwmon',
      ),
      procRoot: join(
        root,
        'proc',
      ),
      sampleDir: join(
        root,
        'samples',
      ),
      hookClaimsDir: join(
        root,
        'hook-run-claims',
      ),
    },
    [Symbol.asyncDispose]: async function removeHostFixture(): Promise<void> {
      await directory.remove();
    },
  };
}
