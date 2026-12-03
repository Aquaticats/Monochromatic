import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';
import { EXPECTED_CORES, } from './constants.ts';
import type {
  NotifyDesktop,
  Paths,
} from './types.ts';

// The recording logger lives in its own file to keep this one under the line limit; tests keep importing it here.
export {
  recordingLogger,
  type RecordingLogger,
} from './recording-logger.ts';

/**
 Builds the channel a pass tells the desktop through, recording instead of reaching one, so a test reads what the owner would
 have been shown and no suite ever opens a notification on this machine's desktop.

 @returns the channel to hand a pass, and the notifications it sent in order

 @example
 ```ts
 const { notify, sent, } = notificationRecorder();
 notify({ title: 'x', body: 'y', },);
 sent; // [{ title: 'x', body: 'y' }]
 ```
 */
export function notificationRecorder(): Readonly<{
  notify: NotifyDesktop;
  sent: Readonly<{ title: string; body: string }>[];
}> {
  /**
   Notifications sent so far.
   */
  const sent: { title: string; body: string }[] = [];
  return {
    notify: function record(notification: Readonly<{
      title: string;
      body: string;
    }>,): void {
      sent.push({ ...notification, },);
    },
    sent,
  };
}

/**
 Writes one process into a fixture's `/proc`, so a pass reads a process table the test decided.

 The `stat` line holds the program name between parentheses and then the fields a kernel writes, with the state first and
 the start time at `stat` field 22, which is the field a pass reads for a process's age; `status` holds the `VmRSS` line and
 `cgroup` the `0::` line naming the cgroup leaf.

 @param root - root of the fixture host
 @param pid - process id to write
 @param comm - program name the kernel holds for it, at most 15 characters
 @param parentPid - its parent's process id
 @param startTicks - its start time in clock ticks since the fixture's `proc/uptime` origin
 @param residentKb - its resident memory in kB
 @param cgroupLeaf - last component of the cgroup it runs in

 @example
 ```ts
 await writeProcess({ root, pid: 4242, comm: 'claude', parentPid: 1, startTicks: 100_000_000, residentKb: 409_600, cgroupLeaf: TOOL_CGROUP_LEAF, },);
 ```
 */
export async function writeProcess({
  root,
  pid,
  comm,
  parentPid,
  startTicks,
  residentKb,
  cgroupLeaf,
}: Readonly<{
  root: string;
  pid: number;
  comm: string;
  parentPid: number;
  startTicks: number;
  residentKb: number;
  cgroupLeaf: string;
}>,): Promise<void> {
  /**
   Directory of that process in the fixture's proc tree.
   */
  const dir = join(
    root,
    'proc',
    String(pid,),
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  /**
   The fields a kernel writes after the program name: state first, parent process id at field 4, start time at field 22.
   */
  const fields = [
    'S',
    String(parentPid,),
    String(pid,),
    String(pid,),
    '0',
    '-1',
    '4194560',
    '0',
    '0',
    '0',
    '0',
    '0',
    '0',
    '0',
    '0',
    '20',
    '0',
    '1',
    '0',
    String(startTicks,),
  ];
  await writeFile(
    join(
      dir,
      'stat',
    ),
    `${String(pid,)} (${comm}) ${fields.join(' ',)}\n`,
  );
  await writeFile(
    join(
      dir,
      'status',
    ),
    `Name:\t${comm}\nState:\tS (sleeping)\nVmRSS:\t${String(residentKb,)} kB\n`,
  );
  await writeFile(
    join(
      dir,
      'cgroup',
    ),
    `0::/user.slice/user-1000.slice/user@1000.service/app.slice/${cgroupLeaf}\n`,
  );
}

/**
 Writes the fixture's `proc/uptime`, the origin of every written process's start ticks.

 @param root - root of the fixture host
 @param seconds - seconds since boot the pass is to read

 @example
 ```ts
 await writeUptime({ root, seconds: 1_000_300, },);
 ```
 */
export async function writeUptime({
  root,
  seconds,
}: Readonly<{
  root: string;
  seconds: number;
}>,): Promise<void> {
  await writeFile(
    join(
      root,
      'proc',
      'uptime',
    ),
    `${seconds.toFixed(2)} 0.00\n`,
  );
}

/**
 Writes the fixture's `proc/meminfo`, so a test decides how short the fixture host's memory is.

 @param root - root of the fixture host
 @param totalKb - `MemTotal` in kB
 @param availableKb - `MemAvailable` in kB

 @example
 ```ts
 await writeMeminfo({ root, totalKb: 67_108_864, availableKb: 4_194_304, },);
 ```
 */
export async function writeMeminfo({
  root,
  totalKb,
  availableKb,
}: Readonly<{
  root: string;
  totalKb: number;
  availableKb: number;
}>,): Promise<void> {
  await writeFile(
    join(
      root,
      'proc',
      'meminfo',
    ),
    `MemTotal:       ${String(totalKb,)} kB\nMemAvailable:   ${String(availableKb,)} kB\n`,
  );
}

/**
 Digits in a per-core energy label (`Ecore000`).
 */
const CORE_LABEL_DIGITS = 3;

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
 One file name with its contents, as `Object.entries()` yields it.
 */
type FileEntry = readonly [
  string,
  string
];

/**
 Writes the files of one hwmon entry.

 @param dir - entry directory
 
 @param files - file names with their contents
 */
async function writeEntry({
  dir,
  files,
}: Readonly<{
  dir: string;
  files: Readonly<Record<string, string>>
}>,): Promise<void> {
  await mkdir(
    dir,
    { recursive: true, },
  );
  await Promise.all(Object.entries(files,)
    .map(async function writeOne([name, text,]: FileEntry,) {
      await writeFile(
        join(
          dir,
          name,
        ),
        text,
      );
    },),);
}

/**
 Creates a disposable host: a hwmon tree resembling the 7950X machine, proc files, a cap file, a cgroup `cpu.max`
 with both weight files (`io.weight` and `io.bfq.weight`, each at the kernel default of 100), and a sample directory,
 so tests never touch the real system. Tests of a kernel that offers one weight file only remove the other.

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
  /**
   Per-core energy counter files, one label and one input each.
   */
  const coreFiles: Record<string, string> = Object.fromEntries(
    Array.from(
      { length: EXPECTED_CORES, },
      function coreEntries(
        _unused,
        core,
      ): readonly (readonly [
        string,
        string
      ])[] {
        return [
          [
            `energy${core + 2}_label`,
            `Ecore${String(core,)
              .padStart(
              CORE_LABEL_DIGITS,
              '0',
            )}`,
          ],
          [
            `energy${core + 2}_input`,
            '1000000',
          ],
        ];
      },
    )
      .flat(),
  );
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon0',
    ),
    files: {
      name: 'k10temp\n',
      temp1_input: '61500\n',
      temp3_input: '58000\n',
      temp4_input: '57000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon1',
    ),
    files: {
      name: 'zenergy\n',
      energy1_label: 'Esocket0\n',
      energy1_input: '1000000\n',
      ...coreFiles,
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon2',
    ),
    files: {
      name: 'gigabyte_wmi\n',
      temp1_input: '30000\n',
      temp2_input: '31000\n',
      temp3_input: '32000\n',
      temp4_input: '33000\n',
      temp5_input: '34000\n',
      temp6_input: '35000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon3',
    ),
    files: {
      name: 'acpitz\n',
      temp1_input: '16800\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon4',
    ),
    files: {
      name: 'nvme\n',
      temp1_input: '40000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon5',
    ),
    files: {
      name: 'amdgpu\n',
      fan1_input: '900\n',
      temp1_input: '45000\n',
      power1_average: '12000000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon7',
    ),
    files: {
      name: 'nct6687\n',
      fan1_input: '1500\n',
      fan2_input: '0\n',
      fan3_input: '1540\n',
      fan4_input: '0\n',
      fan5_input: '2050\n',
      fan6_input: '0\n',
      fan7_input: '2020\n',
      fan8_input: '2590\n',
      temp1_input: '78000\n',
      temp2_input: '35000\n',
      temp3_input: '40500\n',
      temp4_input: '35500\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'hwmon',
      'hwmon6',
    ),
    files: {
      name: 'amdgpu\n',
      temp1_input: '50000\n',
      power1_input: '3000000\n',
    },
  },);
  await writeEntry({
    dir: join(
      root,
      'proc',
      'pressure',
    ),
    files: {
      cpu: `some avg10=${cpuPressure.toFixed(2,)} avg60=0.00 avg300=0.00 total=0\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n`,
      memory: 'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n',
    },
  },);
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
    },
    [Symbol.asyncDispose]: async function removeHostFixture(): Promise<void> {
      await directory.remove();
    },
  };
}
